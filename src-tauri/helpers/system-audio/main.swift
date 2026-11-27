// System audio helper for Meeting Notes.
//
// Captures what the Mac is playing (for example, other people on a call) with ScreenCaptureKit.
// Audio only: no video frames are used. Output goes to stdout as mono 32-bit float PCM at 48 kHz,
// little-endian, with no header.
//
// Status lines go to stderr:
//   "ready"              capture is running
//   "permission: ..."    Screen & System Audio Recording is not allowed for the parent app (exit 3)
//   "error: ..."         anything else (exit 1 or 2)
//
// `--check` exits 0 when access is allowed and 3 when it is not. It captures nothing.
//
// Stops cleanly when stdin reaches end-of-file (the parent closed it) or stdout closes.

import CoreGraphics
import CoreMedia
import Foundation
@preconcurrency import ScreenCaptureKit

let stdoutHandle = FileHandle.standardOutput

func status(_ line: String) {
    FileHandle.standardError.write(Data((line + "\n").utf8))
}

if CommandLine.arguments.contains("--check") {
    exit(CGPreflightScreenCaptureAccess() ? 0 : 3)
}

guard CGPreflightScreenCaptureAccess() else {
    // Shows the system prompt the first time. The user may need to restart the app after allowing.
    _ = CGRequestScreenCaptureAccess()
    status("permission: Screen & System Audio Recording is not allowed for Meeting Notes.")
    exit(3)
}

// If the parent goes away while we are writing, exit instead of crashing on SIGPIPE.
signal(SIGPIPE, SIG_IGN)

final class AudioSink: NSObject, SCStreamOutput, SCStreamDelegate {
    func stream(
        _ stream: SCStream,
        didOutputSampleBuffer sampleBuffer: CMSampleBuffer,
        of type: SCStreamOutputType
    ) {
        guard type == .audio, CMSampleBufferDataIsReady(sampleBuffer) else { return }

        if let description = CMSampleBufferGetFormatDescription(sampleBuffer),
            let asbd = CMAudioFormatDescriptionGetStreamBasicDescription(description)?.pointee,
            asbd.mChannelsPerFrame != 1 || asbd.mBitsPerChannel != 32
                || (asbd.mFormatFlags & kAudioFormatFlagIsFloat) == 0
        {
            status("error: unexpected system audio format (channels \(asbd.mChannelsPerFrame), bits \(asbd.mBitsPerChannel))")
            exit(2)
        }

        guard let block = CMSampleBufferGetDataBuffer(sampleBuffer) else { return }
        var length = 0
        var pointer: UnsafeMutablePointer<CChar>?
        let status = CMBlockBufferGetDataPointer(
            block,
            atOffset: 0,
            lengthAtOffsetOut: nil,
            totalLengthOut: &length,
            dataPointerOut: &pointer
        )
        guard status == kCMBlockBufferNoErr, let pointer, length > 0 else { return }

        do {
            try stdoutHandle.write(contentsOf: Data(bytes: pointer, count: length))
        } catch {
            exit(0)  // parent closed the pipe
        }
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) {
        status("error: system audio stopped: \(error.localizedDescription)")
        exit(1)
    }
}

let sink = AudioSink()
var runningStream: SCStream?

Task {
    do {
        let content = try await SCShareableContent.excludingDesktopWindows(
            false,
            onScreenWindowsOnly: true
        )
        guard let display = content.displays.first else {
            status("error: no display found")
            exit(2)
        }

        let filter = SCContentFilter(display: display, excludingWindows: [])
        let config = SCStreamConfiguration()
        config.capturesAudio = true
        config.excludesCurrentProcessAudio = true  // never record our own sounds
        config.sampleRate = 48_000
        config.channelCount = 1
        // The stream needs a video size even though only audio is used. Keep it tiny and slow.
        config.width = 2
        config.height = 2
        config.minimumFrameInterval = CMTime(value: 1, timescale: 1)

        let stream = SCStream(filter: filter, configuration: config, delegate: sink)
        runningStream = stream
        try stream.addStreamOutput(
            sink,
            type: .audio,
            sampleHandlerQueue: DispatchQueue(label: "system-audio.samples")
        )
        try await stream.startCapture()
        status("ready")

        // Wait for the parent to close stdin, then stop cleanly.
        DispatchQueue.global().async {
            var chunk = Data()
            repeat {
                chunk = FileHandle.standardInput.availableData
            } while !chunk.isEmpty
            Task {
                try? await runningStream?.stopCapture()
                exit(0)
            }
        }
    } catch {
        status("error: \(error.localizedDescription)")
        exit(1)
    }
}

dispatchMain()
