import { HashRouter, Navigate, Route, Routes } from "react-router";
import { Layout } from "./components/Layout";
import { MeetingsPage } from "./pages/MeetingsPage";
import { NotesPage } from "./pages/NotesPage";
import { PeoplePage } from "./pages/PeoplePage";
import { TasksPage } from "./pages/TasksPage";
import { GraphPage } from "./pages/GraphPage";
import { PersonPage } from "./pages/PersonPage";
import { TaskPage } from "./pages/TaskPage";
import { TagPage } from "./pages/TagPage";
import { TagsPage } from "./pages/TagsPage";
import { ReportsPage } from "./pages/ReportsPage";
import { SettingsPage } from "./pages/SettingsPage";
import { ProjectsPage } from "./pages/ProjectsPage";

// HashRouter: the packaged app is served from a custom scheme, where a reload on a deep
// path such as /notes/abc is not reliably served. Hash routes always load index.html.
export default function App() {
  return (
    <HashRouter>
      <Routes>
        <Route element={<Layout />}>
          <Route index element={<Navigate to="/notes" replace />} />
          <Route path="notes" element={<NotesPage />} />
          <Route path="notes/:noteId" element={<NotesPage />} />
          <Route path="meetings" element={<MeetingsPage />} />
          <Route path="meetings/:meetingId" element={<MeetingsPage />} />
          <Route path="projects" element={<ProjectsPage />} />
          <Route path="projects/:projectId" element={<ProjectsPage />} />
          <Route path="people" element={<PeoplePage />} />
          <Route path="people/:personId" element={<PersonPage />} />
          <Route path="tasks" element={<TasksPage />} />
          <Route path="tasks/:taskId" element={<TaskPage />} />
          <Route path="reports" element={<ReportsPage />} />
          <Route path="tags" element={<TagsPage />} />
          <Route path="tags/:name" element={<TagPage />} />
          <Route path="graph" element={<GraphPage />} />
          <Route path="settings" element={<SettingsPage />} />
          <Route path="*" element={<Navigate to="/notes" replace />} />
        </Route>
      </Routes>
    </HashRouter>
  );
}
