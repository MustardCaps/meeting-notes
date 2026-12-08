// Typed wrappers around Tauri commands. Each function maps 1:1 to a `#[tauri::command]`.
// Tauri converts Rust snake_case argument names to camelCase for JS callers.
import { invoke } from "@tauri-apps/api/core";
import type { DataPaths } from "../types/app";
import type { Meeting, MeetingInput } from "../types/meeting";
import type { Note, NoteSummary, NoteInput } from "../types/note";
import type { Attachment, NoteImageUpload } from "../types/attachment";
import type { SearchHit } from "../types/search";
import type { RecordingInfo, StopResult, SystemAudioAccess } from "../types/recording";
import type { TranscriptSegment } from "../types/transcript";
import type { PastedTranscript, SavedPaste } from "../types/pasted";
import type { ProposedTask } from "../types/actions";
import type { ModelStatus } from "../types/models";
import type { RecordingTitle } from "../types/recording";
import type { Person, PersonInput } from "../types/people";
import type { TagCount, TaggableKind, TaggedItem } from "../types/tags";
import type { AiAccount, ProjectSummaryPreview } from "../types/summary";
import type { Project } from "../types/projects";
import type { CalendarEvent, ImportResult } from "../types/calendar";
import type { SearchPreview, SourcesStatus, ThreadHit } from "../types/sources";
import type { Task, TaskInput } from "../types/tasks";
import type { JiraDraft, RemindersList, SendReview, SendTarget } from "../types/send";
import type { Canvas, Graph } from "../types/graph";
import type { RelatedSection } from "../types/related";

export const api = {
  getDataPaths: () => invoke<DataPaths>("get_data_paths"),
  connectorCommand: () => invoke<string>("connector_command"),

  listMeetings: () => invoke<Meeting[]>("list_meetings"),
  getMeeting: (id: string) => invoke<Meeting>("get_meeting", { id }),
  createMeeting: (input: MeetingInput) => invoke<Meeting>("create_meeting", { input }),
  updateMeeting: (id: string, input: MeetingInput) =>
    invoke<Meeting>("update_meeting", { id, input }),
  deleteMeeting: (id: string) => invoke<void>("delete_meeting", { id }),
  setMeetingArchived: (id: string, archived: boolean) =>
    invoke<Meeting>("set_meeting_archived", { id, archived }),
  setMeetingProject: (id: string, projectId: string | null) =>
    invoke<Meeting>("set_meeting_project", { id, projectId }),
  setMeetingSummary: (id: string, summary: string) =>
    invoke<Meeting>("set_meeting_summary", { id, summary }),
  setMeetingAiInstructions: (id: string, instructions: string) =>
    invoke<Meeting>("set_meeting_ai_instructions", { id, instructions }),
  listProjects: () => invoke<Project[]>("list_projects"),
  createProject: (name: string) => invoke<Project>("create_project", { name }),
  renameProject: (id: string, name: string) => invoke<void>("rename_project", { id, name }),
  deleteProject: (id: string) => invoke<void>("delete_project", { id }),

  setNoteArchived: (id: string, archived: boolean) =>
    invoke<Note>("set_note_archived", { id, archived }),
  listNotes: (meetingId?: string | null) =>
    invoke<NoteSummary[]>("list_notes", { meetingId: meetingId ?? null }),
  getNote: (id: string) => invoke<Note>("get_note", { id }),
  createNote: (input: NoteInput) => invoke<Note>("create_note", { input }),
  updateNote: (id: string, input: NoteInput) => invoke<Note>("update_note", { id, input }),
  deleteNote: (id: string) => invoke<void>("delete_note", { id }),
  createProjectNote: (projectId: string) => invoke<Note>("create_project_note", { projectId }),
  setNoteProject: (id: string, projectId: string | null) =>
    invoke<Note>("set_note_project", { id, projectId }),

  searchAll: (query: string) => invoke<SearchHit[]>("search_all", { query }),

  saveNoteImage: (input: NoteImageUpload) => invoke<Attachment>("save_note_image", { input }),

  startRecording: (meetingId: string, systemAudio: boolean) =>
    invoke<RecordingInfo>("start_recording", { meetingId, systemAudio }),
  systemAudioAccess: () => invoke<SystemAudioAccess>("system_audio_access"),
  stopRecording: () => invoke<StopResult>("stop_recording"),
  recordingStatus: () => invoke<RecordingInfo | null>("recording_status"),
  listPeople: () => invoke<Person[]>("list_people"),
  createPerson: (input: PersonInput) => invoke<Person>("create_person", { input }),
  updatePerson: (id: string, input: PersonInput) => invoke<Person>("update_person", { id, input }),
  deletePerson: (id: string) => invoke<void>("delete_person", { id }),
  listAttendees: (meetingId: string) => invoke<Person[]>("list_attendees", { meetingId }),
  setAttendees: (meetingId: string, personIds: string[]) =>
    invoke<void>("set_attendees", { meetingId, personIds }),
  listNotePeople: (noteId: string) => invoke<Person[]>("list_note_people", { noteId }),
  setNotePeople: (noteId: string, personIds: string[]) =>
    invoke<void>("set_note_people", { noteId, personIds }),

  listTags: () => invoke<TagCount[]>("list_tags"),
  tagsForItem: (kind: TaggableKind, id: string) => invoke<string[]>("tags_for_item", { kind, id }),
  setTagsForItem: (kind: TaggableKind, id: string, names: string[]) =>
    invoke<void>("set_tags_for_item", { kind, id, names }),
  itemsWithTag: (name: string) => invoke<TaggedItem[]>("items_with_tag", { name }),
  createTag: (name: string) => invoke<void>("create_tag", { name }),
  setTagDescription: (name: string, description: string) =>
    invoke<void>("set_tag_description", { name, description }),
  setTagAutoAdd: (name: string, on: boolean) => invoke<void>("set_tag_auto_add", { name, on }),
  renameTag: (old: string, next: string) => invoke<void>("rename_tag", { old, new: next }),
  deleteTag: (name: string) => invoke<void>("delete_tag", { name }),
  aiAccount: () => invoke<AiAccount>("ai_account"),
  copilotModels: () => invoke<string[]>("copilot_models"),
  writeMeetingSummary: (meetingId: string) =>
    invoke<Meeting>("write_meeting_summary", { meetingId }),
  previewProjectSummary: (projectId: string, includeTranscripts: boolean) =>
    invoke<ProjectSummaryPreview>("preview_project_summary", { projectId, includeTranscripts }),
  summarizeProject: (projectId: string, instructions: string, includeTranscripts: boolean) =>
    invoke<string>("summarize_project", { projectId, instructions, includeTranscripts }),

  getCanvas: (noteId: string) => invoke<Canvas | null>("get_canvas", { noteId }),
  saveCanvas: (noteId: string, sceneJson: string) =>
    invoke<void>("save_canvas", { noteId, sceneJson }),

  getGraph: () => invoke<Graph>("get_graph"),

  getRelated: (kind: string, id: string) => invoke<RelatedSection[]>("get_related", { kind, id }),

  listTasks: () => invoke<Task[]>("list_tasks"),
  createTask: (input: TaskInput) => invoke<Task>("create_task", { input }),
  updateTask: (id: string, input: TaskInput) => invoke<Task>("update_task", { id, input }),
  deleteTask: (id: string) => invoke<void>("delete_task", { id }),
  reviewTaskSend: (taskIds: string[], target: SendTarget) =>
    invoke<SendReview>("review_task_send", { taskIds, target }),
  draftJiraTicket: (taskId: string, title: string, description: string, instructions: string) =>
    invoke<JiraDraft>("draft_jira_ticket", { taskId, title, description, instructions }),
  sendTaskToJira: (taskId: string, title: string, description: string) =>
    invoke<Task>("send_task_to_jira", { taskId, title, description }),
  checkJiraStatus: (taskId: string) => invoke<Task>("check_jira_status", { taskId }),
  sendTaskToReminders: (taskId: string) => invoke<Task>("send_task_to_reminders", { taskId }),
  remindersLists: () => invoke<RemindersList[]>("reminders_lists"),

  listRecordingTitles: (meetingId: string) =>
    invoke<RecordingTitle[]>("list_recording_titles", { meetingId }),
  setRecordingTitle: (recordingId: string, title: string) =>
    invoke<void>("set_recording_title", { recordingId, title }),
  listDeletedAudio: (meetingId: string) => invoke<string[]>("list_deleted_audio", { meetingId }),
  deleteRecordingAudio: (meetingId: string, recordingId: string) =>
    invoke<void>("delete_recording_audio", { meetingId, recordingId }),
  listMeetingAudio: (meetingId: string) =>
    invoke<Attachment[]>("list_meeting_audio", { meetingId }),

  savePastedTranscript: (
    meetingId: string,
    title: string,
    lines: { startMs: number; speaker: string | null; text: string }[],
  ) => invoke<SavedPaste>("save_pasted_transcript", { meetingId, title, lines }),
  listPastedTranscripts: (meetingId: string) =>
    invoke<PastedTranscript[]>("list_pasted_transcripts", { meetingId }),
  renamePastedTranscript: (id: string, title: string) =>
    invoke<void>("rename_pasted_transcript", { id, title }),
  deletePastedTranscript: (id: string) => invoke<void>("delete_pasted_transcript", { id }),
  readImportFile: (path: string) => invoke<number[]>("read_import_file", { path }),
  extractActionItems: (meetingId: string) =>
    invoke<ProposedTask[]>("extract_action_items", { meetingId }),
  fetchCalendarDay: (date: string, timeZone: string) =>
    invoke<CalendarEvent[]>("fetch_calendar_day", { date, timeZone }),
  importCalendarEvents: (events: CalendarEvent[]) =>
    invoke<ImportResult>("import_calendar_events", { events }),
  sourcesStatus: () => invoke<SourcesStatus>("sources_status"),
  sourcesClaudeAccount: () => invoke<AiAccount>("sources_claude_account"),
  emailSearchPreview: (meetingId: string) =>
    invoke<SearchPreview>("email_search_preview", { meetingId }),
  emailSearch: (query: string) => invoke<ThreadHit[]>("email_search", { query }),
  emailSummarize: (threads: ThreadHit[]) => invoke<string>("email_summarize", { threads }),
  startDictation: () => invoke<void>("start_dictation"),
  stopDictation: () => invoke<string>("stop_dictation"),
  transcribeMeeting: (meetingId: string, recordingId: string) =>
    invoke<void>("transcribe_meeting", { meetingId, recordingId }),
  getTranscript: (meetingId: string) =>
    invoke<TranscriptSegment[]>("get_transcript", { meetingId }),
  transcriptionRunning: (meetingId: string) =>
    invoke<boolean>("transcription_running", { meetingId }),

  listModels: () => invoke<ModelStatus[]>("list_models"),
  downloadModel: (name: string) => invoke<void>("download_model", { name }),

  getSetting: (key: string) => invoke<string | null>("get_setting", { key }),
  setSetting: (key: string, value: string) => invoke<void>("set_setting", { key, value }),
};
