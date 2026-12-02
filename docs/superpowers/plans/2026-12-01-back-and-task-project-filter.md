# Back Arrow and Task Project Filter Implementation Plan

**Goal:** Go back to the previous screen with an arrow or ⌘[ (⌘] forward), and filter the Tasks
page by project.

**Architecture:** The app uses `HashRouter` (react-router), which stores the position in the
history as `window.history.state.idx`. A pure helper reads it; the arrow sits in the shared
`Breadcrumb` component, so every detail page gets it. Shortcuts join the existing ⌘F / ⌘T handler
in `Layout.tsx`. A task's project is its meeting's project (tasks link to meetings only).

## Decisions (owner)

- Back arrow at the left of the breadcrumbs; hidden when there is no previous screen.
- ⌘[ back, ⌘] forward. No forward arrow on screen.
- Tasks page: a **Project** menu next to **Show**: All projects, No project, each project by name.
  Works together with Show. Applies to the list, the Done block, and the matrix view.

## Steps

- [x] Test `src/lib/history.test.ts`: `canGoBack({ idx: 2 })` true; `canGoBack({ idx: 0 })`,
      `canGoBack(null)`, `canGoBack({})` false.
- [x] `canGoBack(state: unknown): boolean` in `src/lib/history.ts`.
- [x] `Breadcrumb`: left-arrow icon button "Go back" (same style as other icon buttons), calls
      `navigate(-1)`, shown only when `canGoBack(window.history.state)`; re-checked on each
      location change (`useLocation`).
- [x] `Layout.tsx`: ⌘[ → `navigate(-1)` when `canGoBack`, ⌘] → `navigate(1)`. Works while
      typing too (text boxes and the note editor don't use ⌘[ / ⌘]; lists indent with Tab).
- [x] Test `src/lib/taskProject.test.ts`: `taskProjectId(task, meetings)` gives the meeting's
      project, null for no meeting or a meeting with no project; `matchesProject(task, meetings,
      choice)` for "all", "none", and a project id.
- [x] `src/lib/taskProject.ts` with those two functions; `ProjectChoice = "all" | "none" | string`.
- [x] `TasksPage.tsx`: load projects (`api.listProjects`), **Project** select (`aria-label`
      "Filter by project"), apply `matchesProject` before the Show filter and to the Done block
      and the matrix.
- [x] All eight checks pass; AGENTS.md status row.
