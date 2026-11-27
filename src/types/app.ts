// Mirrors src-tauri/src/paths.rs `DataPaths` (serde camelCase). Paths are absolute strings.

export interface DataPaths {
  root: string;
  db: string;
  audio: string;
  attachments: string;
  models: string;
  temp: string;
}
