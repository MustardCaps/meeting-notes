# Tags Added from Transcripts Plan

**Goal:** When a meeting gets a transcript (recording transcribed, pasted, or imported), existing
tags named in it are added to the meeting. Tags are never created or removed.

**How:** `tags::add_from_transcript(pool, meeting_id) -> Result<Vec<String>>` in
`src-tauri/src/storage/tags.rs` reads the whole transcript and every tag. Both are lowercased and
anything but letters and digits becomes a space. A tag matches as whole words, or with an "s" on
the end; tags with fewer than two letters or digits are skipped. Called after the transcript is
saved; an error is logged and never fails the save.

**Not in this plan (suggested later, owner to decide):** per-tag on/off switch, remembering
removed tags, tagging past meetings, other words per tag, marking auto-added tags.

- [x] Tests in `storage/tags.rs`: matching rules; existing tags kept, none created, second run
      adds nothing; unrelated meetings untouched.
- [x] `add_from_transcript`, called from `transcribe.rs` and `save_pasted_transcript`.
- [x] `save_pasted_transcript` also returns `tagsAdded`; paste / import message lists them.
- [x] `TagEditor` refreshes on `transcript-changed` and `transcription-done` (meetings only).
- [x] All eight checks pass; AGENTS.md status row.

## Weak spots 1 and 2 (owner asked 2026-12-03)

Migration `0022_auto_tags.sql`: `tags.auto_add` (default 1) and `removed_meeting_tags`
(meeting_id, tag_id; rows go away with the meeting or tag).

- "Add automatically" checkbox on the tag page. Off: transcripts never add that tag. Meetings
  that already have it keep it. The "mentioned at least twice" extra is not built.
- Removing a tag from a meeting by hand is remembered; transcripts don't add it back to that
  meeting. Adding it back by hand forgets the removal.
- Merging two tags (rename): the remaining tag keeps its own switch; remembered removals move to
  it, except on meetings that carry it.

- [x] Tests: switch off; removal remembered, other meetings unaffected, re-adding forgets it;
      merge moves removals; meeting and tag deletes still work.
- [x] Migration and storage; `set_tag_auto_add` command; `autoAdd` on `TagCount`.
- [x] Checkbox on `TagPage`.
- [x] All eight checks pass; AGENTS.md and README migration/feature text.
