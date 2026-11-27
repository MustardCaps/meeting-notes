export type GraphKind = "note" | "meeting" | "person" | "tag";

export interface GraphNode {
  /** `note:<id>`, `meeting:<id>`, `person:<id>` or `tag:<name>`. */
  id: string;
  kind: GraphKind;
  label: string;
}

export interface GraphEdge {
  source: string;
  target: string;
}

export interface Graph {
  nodes: GraphNode[];
  edges: GraphEdge[];
}

export interface Canvas {
  noteId: string;
  sceneJson: string;
  updatedAt: string;
}
