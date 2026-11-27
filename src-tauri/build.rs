use std::path::Path;
use std::process::Command;

/// Swift helpers and where each binary goes: the ScreenCaptureKit helper that records system
/// audio, and the EventKit helper that adds Apple Reminders.
const HELPERS: &[(&str, &str)] = &[
    (
        "helpers/system-audio/main.swift",
        "resources/system-audio-capture",
    ),
    ("helpers/reminders/main.swift", "resources/reminders-helper"),
];

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    for (source, binary) in HELPERS {
        build_helper(source, binary);
    }
    tauri_build::build()
}

/// Compiles one Swift helper. Tauri bundles the result from `bundle.resources`, so it must
/// exist before `tauri_build::build()` runs.
fn build_helper(source: &str, binary: &str) {
    // Only the source is watched. Watching the binary too would rerun this script every time it
    // writes the binary.
    println!("cargo:rerun-if-changed={source}");

    let out = Path::new(binary);
    std::fs::create_dir_all(out.parent().expect("resources dir")).expect("create resources dir");
    if is_up_to_date(out, Path::new(source)) {
        return;
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        // The helpers only exist on macOS. Keep the bundled path present so the build still runs.
        if !out.exists() {
            std::fs::write(out, b"").expect("write placeholder helper");
        }
        return;
    }

    let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        other => panic!("unsupported macOS architecture for {source}: {other:?}"),
    };
    let status = Command::new("swiftc")
        .args(["-O", "-swift-version", "5", "-target"])
        .arg(format!("{arch}-apple-macos13.0"))
        .arg(source)
        .arg("-o")
        .arg(binary)
        .status()
        .expect("swiftc was not found; install Xcode Command Line Tools (xcode-select --install)");
    assert!(status.success(), "swiftc failed to build {source}");
}

/// True when `out` exists and is at least as new as `source`.
fn is_up_to_date(out: &Path, source: &Path) -> bool {
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    match (modified(out), modified(source)) {
        (Some(built), Some(src)) => {
            built >= src && std::fs::metadata(out).map(|m| m.len() > 0).unwrap_or(false)
        }
        _ => false,
    }
}
