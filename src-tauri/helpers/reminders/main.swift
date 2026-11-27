// Apple Reminders helper for Meeting Notes. Uses EventKit on this Mac; nothing goes online
// except through the user's own iCloud sync of Reminders.
//
//   reminders-helper lists     prints the Reminders lists as JSON: [{"id": "...", "title": "..."}]
//   reminders-helper create    reads {"title", "notes", "due" (YYYY-MM-DD or null), "listId"
//                              (or null for the default list)} as JSON on stdin and prints
//                              {"id": "..."} for the new reminder
//
// Exit codes: 0 ok, 3 access to Reminders is not allowed, 1 anything else. Errors go to stderr
// as one line.

import EventKit
import Foundation

let store = EKEventStore()

func fail(_ message: String, code: Int32 = 1) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(code)
}

func printJSON(_ value: Any) {
    guard let data = try? JSONSerialization.data(withJSONObject: value) else {
        fail("could not write the reply")
    }
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write(Data("\n".utf8))
}

/// Asks for access the first time (macOS shows its prompt), then reports whether it is allowed.
func requestAccess() -> Bool {
    let done = DispatchSemaphore(value: 0)
    var granted = false
    let finish: (Bool, Error?) -> Void = { ok, _ in
        granted = ok
        done.signal()
    }
    if #available(macOS 14.0, *) {
        store.requestFullAccessToReminders(completion: finish)
    } else {
        store.requestAccess(to: .reminder, completion: finish)
    }
    done.wait()
    return granted
}

func listCalendars() {
    let lists = store.calendars(for: .reminder).map { ["id": $0.calendarIdentifier, "title": $0.title] }
    printJSON(lists)
}

func create() {
    let input = FileHandle.standardInput.readDataToEndOfFile()
    guard let fields = (try? JSONSerialization.jsonObject(with: input)) as? [String: Any],
        let title = fields["title"] as? String, !title.isEmpty
    else {
        fail("the reminder needs a title")
    }
    let reminder = EKReminder(eventStore: store)
    reminder.title = title
    if let notes = fields["notes"] as? String, !notes.isEmpty {
        reminder.notes = notes
    }
    if let listId = fields["listId"] as? String, !listId.isEmpty {
        guard let list = store.calendar(withIdentifier: listId) else {
            fail("the Reminders list chosen in Settings no longer exists")
        }
        reminder.calendar = list
    } else {
        guard let list = store.defaultCalendarForNewReminders() else {
            fail("there is no default Reminders list")
        }
        reminder.calendar = list
    }
    if let due = fields["due"] as? String {
        let parts = due.split(separator: "-").compactMap { Int($0) }
        guard parts.count == 3 else { fail("the due date must look like 2026-11-20") }
        // A date with no time: Reminders shows it as due that day, without an alert.
        reminder.dueDateComponents = DateComponents(
            calendar: Calendar(identifier: .gregorian), year: parts[0], month: parts[1], day: parts[2])
    }
    do {
        try store.save(reminder, commit: true)
    } catch {
        fail("could not save the reminder: \(error.localizedDescription)")
    }
    printJSON(["id": reminder.calendarItemIdentifier])
}

let command = CommandLine.arguments.dropFirst().first ?? ""
guard command == "lists" || command == "create" else {
    fail("usage: reminders-helper lists | create")
}
guard requestAccess() else {
    fail("permission: Reminders access is not allowed for Meeting Notes.", code: 3)
}
if command == "lists" { listCalendars() } else { create() }
