// Mirrors src-tauri/src/models.rs.

export interface ModelStatus {
  name: string;
  label: string;
  approxMb: number;
  installed: boolean;
  bytes: number | null;
}

export interface DownloadProgress {
  name: string;
  received: number;
  total: number | null;
}
