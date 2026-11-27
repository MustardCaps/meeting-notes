import { ClearIconButton } from "../components/ClearIconButton";
import { useEffect, useMemo, useRef, useState } from "react";
import { useNavigate } from "react-router";
import {
  forceCenter,
  forceCollide,
  forceLink,
  forceManyBody,
  forceSimulation,
  type SimulationLinkDatum,
  type SimulationNodeDatum,
} from "d3-force";
import { api } from "../services/api";
import { pathFor } from "../lib/links";
import type { Graph, GraphEdge, GraphKind, GraphNode } from "../types/graph";

const WIDTH = 900;
const HEIGHT = 600;
const MIN_ZOOM = 0.25;
const MAX_ZOOM = 4;

const KINDS: { kind: GraphKind; label: string; color: string }[] = [
  { kind: "note", label: "Notes", color: "var(--color-graph-note)" },
  { kind: "meeting", label: "Meetings", color: "var(--color-graph-meeting)" },
  { kind: "person", label: "People", color: "var(--color-graph-person)" },
  { kind: "tag", label: "Tags", color: "var(--color-graph-tag)" },
];

type Point = { x: number; y: number };
type View = { k: number; x: number; y: number };
type Placed = GraphNode & SimulationNodeDatum;

/** Force-directed layout of the visible nodes. Runs to rest once; users may then drag nodes. */
function layout(nodes: GraphNode[], edges: GraphEdge[]): Map<string, Point> {
  const placed: Placed[] = nodes.map((n) => ({ ...n }));
  const links: SimulationLinkDatum<Placed>[] = edges.map((e) => ({
    source: e.source,
    target: e.target,
  }));
  const sim = forceSimulation<Placed>(placed)
    .force(
      "link",
      forceLink<Placed, SimulationLinkDatum<Placed>>(links)
        .id((d) => d.id)
        .distance(70),
    )
    .force("charge", forceManyBody<Placed>().strength(-180))
    .force("center", forceCenter(WIDTH / 2, HEIGHT / 2))
    .force("collide", forceCollide<Placed>(18))
    .stop();
  for (let i = 0; i < 300; i++) sim.tick();
  return new Map(placed.map((n) => [n.id, { x: n.x ?? 0, y: n.y ?? 0 }]));
}

/** The page for a graph node: `note:<id>` becomes `/notes/<id>`, and so on. */
function pageFor(node: GraphNode): string {
  const at = node.id.indexOf(":");
  return pathFor(node.kind, node.id.slice(at + 1));
}

export function GraphPage() {
  const navigate = useNavigate();
  const svgRef = useRef<SVGSVGElement>(null);
  const [graph, setGraph] = useState<Graph | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [visible, setVisible] = useState<Record<GraphKind, boolean>>({
    note: true,
    meeting: true,
    person: true,
    tag: true,
  });
  // Positions the user dragged. They override the calculated layout.
  const [moved, setMoved] = useState<Map<string, Point>>(new Map());
  const [view, setView] = useState<View>({ k: 1, x: 0, y: 0 });
  const [selected, setSelected] = useState<string | null>(null);
  // What the pointer is doing: dragging one node, panning the background, or nothing.
  const gesture = useRef<
    | { type: "node"; id: string; moved: boolean }
    | { type: "pan"; last: Point; moved: boolean }
    | null
  >(null);

  useEffect(() => {
    api
      .getGraph()
      .then(setGraph)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  const visibleNodes = useMemo(
    () => (graph ? graph.nodes.filter((n) => visible[n.kind]) : []),
    [graph, visible],
  );
  const visibleEdges = useMemo(() => {
    const ids = new Set(visibleNodes.map((n) => n.id));
    return (graph?.edges ?? []).filter((e) => ids.has(e.source) && ids.has(e.target));
  }, [graph, visibleNodes]);

  const laidOut = useMemo(() => layout(visibleNodes, visibleEdges), [visibleNodes, visibleEdges]);
  const positions = useMemo(() => {
    const merged = new Map(laidOut);
    moved.forEach((p, id) => {
      if (merged.has(id)) merged.set(id, p);
    });
    return merged;
  }, [laidOut, moved]);

  const nodeById = useMemo(() => new Map((graph?.nodes ?? []).map((n) => [n.id, n])), [graph]);
  const selectedNode = selected ? nodeById.get(selected) : undefined;
  // Everything directly connected to the selected node, from all edges (even hidden types).
  const connected = useMemo(() => {
    if (!graph || !selected) return [];
    const ids = new Set<string>();
    for (const e of graph.edges) {
      if (e.source === selected) ids.add(e.target);
      if (e.target === selected) ids.add(e.source);
    }
    return [...ids].map((id) => nodeById.get(id)).filter((n): n is GraphNode => n !== undefined);
  }, [graph, selected, nodeById]);

  const colorOf = (kind: GraphKind) =>
    KINDS.find((k) => k.kind === kind)?.color ?? "var(--color-slate-500)";

  /** Converts a pointer position to graph coordinates (before zoom and pan). */
  const toGraph = (clientX: number, clientY: number): Point => {
    const svg = svgRef.current;
    const ctm = svg?.getScreenCTM();
    if (!svg || !ctm) return { x: 0, y: 0 };
    const pt = svg.createSVGPoint();
    pt.x = clientX;
    pt.y = clientY;
    const p = pt.matrixTransform(ctm.inverse());
    return { x: (p.x - view.x) / view.k, y: (p.y - view.y) / view.k };
  };

  const onPointerDown = (e: React.PointerEvent<SVGSVGElement>) => {
    const id = (e.target as Element).closest("[data-node-id]")?.getAttribute("data-node-id");
    if (id) gesture.current = { type: "node", id, moved: false };
    else gesture.current = { type: "pan", last: { x: e.clientX, y: e.clientY }, moved: false };
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const onPointerMove = (e: React.PointerEvent<SVGSVGElement>) => {
    const g = gesture.current;
    if (!g) return;
    g.moved = true;
    if (g.type === "node") {
      const p = toGraph(e.clientX, e.clientY);
      setMoved((prev) => new Map(prev).set(g.id, p));
    } else {
      const svg = svgRef.current;
      if (!svg) return;
      const scale = WIDTH / svg.clientWidth;
      const dx = (e.clientX - g.last.x) * scale;
      const dy = (e.clientY - g.last.y) * scale;
      g.last = { x: e.clientX, y: e.clientY };
      setView((v) => ({ ...v, x: v.x + dx, y: v.y + dy }));
    }
  };

  const onPointerUp = () => {
    const g = gesture.current;
    gesture.current = null;
    // A click without a drag selects the dot. Its page opens from the panel.
    if (g?.type === "node" && !g.moved) setSelected(g.id);
  };

  const zoom = (factor: number) =>
    setView((v) => {
      const k = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, v.k * factor));
      const ratio = k / v.k;
      // Zoom around the middle of the drawing.
      return {
        k,
        x: WIDTH / 2 - (WIDTH / 2 - v.x) * ratio,
        y: HEIGHT / 2 - (HEIGHT / 2 - v.y) * ratio,
      };
    });

  const buttonClass =
    "rounded-md border border-slate-300 px-2.5 py-1 text-sm text-slate-700 hover:bg-slate-100";

  return (
    <div className="flex w-full flex-col gap-4 p-6">
      <h1 className="text-lg font-semibold text-slate-900">Graph</h1>

      <div className="flex flex-wrap items-center justify-between gap-4 text-sm">
        <div className="flex flex-wrap items-center gap-4">
          {KINDS.map((k) => (
            <label key={k.kind} className="flex items-center gap-1.5">
              <input
                type="checkbox"
                checked={visible[k.kind]}
                onChange={(e) => {
                  // A new set of visible nodes gets a fresh layout and a reset view.
                  setMoved(new Map());
                  setView({ k: 1, x: 0, y: 0 });
                  setVisible({ ...visible, [k.kind]: e.target.checked });
                }}
              />
              <span
                className="inline-block h-2.5 w-2.5 rounded-full"
                style={{ background: k.color }}
              />
              {k.label}
            </label>
          ))}
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            className={buttonClass}
            onClick={() => zoom(1.25)}
            aria-label="Zoom in"
          >
            +
          </button>
          <button
            type="button"
            className={buttonClass}
            onClick={() => zoom(0.8)}
            aria-label="Zoom out"
          >
            −
          </button>
          <button
            type="button"
            className={buttonClass}
            onClick={() => setView({ k: 1, x: 0, y: 0 })}
          >
            Reset view
          </button>
        </div>
      </div>

      {error && <p className="text-sm text-red-600">{error}</p>}
      {graph && visibleNodes.length === 0 && (
        <p className="text-sm text-slate-400">
          Nothing to show yet. Add notes, meetings, people, or tags.
        </p>
      )}

      {visibleNodes.length > 0 && (
        <>
          <p className="text-xs text-slate-400">
            Click a dot to see what it connects to. Drag a dot to move it. Drag the background to
            move the view.
          </p>
          <svg
            ref={svgRef}
            viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
            className="w-full touch-none select-none rounded-md border border-slate-200 bg-white"
            role="img"
            aria-label="Knowledge graph"
            onPointerDown={onPointerDown}
            onPointerMove={onPointerMove}
            onPointerUp={onPointerUp}
            onPointerCancel={() => (gesture.current = null)}
          >
            <g transform={`translate(${view.x} ${view.y}) scale(${view.k})`}>
              {visibleEdges.map((e) => {
                const a = positions.get(e.source);
                const b = positions.get(e.target);
                if (!a || !b) return null;
                const lit = selected !== null && (e.source === selected || e.target === selected);
                return (
                  <line
                    key={`${e.source}-${e.target}`}
                    x1={a.x}
                    y1={a.y}
                    x2={b.x}
                    y2={b.y}
                    style={{ stroke: `var(--color-slate-${lit ? 700 : 300})` }}
                    strokeWidth={lit ? 2 : 1}
                  />
                );
              })}
              {visibleNodes.map((n) => {
                const p = positions.get(n.id);
                if (!p) return null;
                const isSelected = n.id === selected;
                return (
                  <g key={n.id} data-node-id={n.id} className="cursor-pointer">
                    <circle
                      cx={p.x}
                      cy={p.y}
                      r={isSelected ? 12 : 9}
                      style={{
                        fill: colorOf(n.kind),
                        stroke: isSelected ? "var(--color-slate-900)" : "none",
                      }}
                      strokeWidth={3}
                    >
                      <title>{`${n.label} (${n.kind})`}</title>
                    </circle>
                    <text
                      x={p.x + 12}
                      y={p.y + 4}
                      fontSize={11}
                      style={{ fill: "var(--color-slate-700)" }}
                      pointerEvents="none"
                    >
                      {n.label}
                    </text>
                  </g>
                );
              })}
            </g>
          </svg>
        </>
      )}

      {selectedNode && (
        <section className="flex flex-col gap-3 rounded-md border border-slate-200 bg-white p-4">
          <div className="flex items-center justify-between gap-4">
            <div className="min-w-0">
              <h2 className="truncate text-sm font-semibold text-slate-900">
                {selectedNode.kind === "tag"
                  ? `#${selectedNode.label.replace(/^#/, "")}`
                  : selectedNode.label}
              </h2>
              <p className="text-xs capitalize text-slate-500">{selectedNode.kind}</p>
            </div>
            <div className="flex items-center gap-2">
              <ClearIconButton onClick={() => setSelected(null)} />
              <button
                type="button"
                className="rounded-md bg-accent px-2.5 py-1 text-sm font-medium text-on-accent"
                onClick={() => navigate(pageFor(selectedNode))}
              >
                Open
              </button>
            </div>
          </div>
          <div className="flex flex-col gap-1">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              Connected to ({connected.length})
            </h3>
            {connected.length === 0 && (
              <p className="text-sm text-slate-400">Nothing connected yet.</p>
            )}
            <ul className="flex flex-col">
              {connected.map((n) => (
                <li key={n.id} className="even:bg-slate-50">
                  <button
                    type="button"
                    onClick={() => setSelected(n.id)}
                    className="flex w-full items-center gap-2 rounded px-2 py-1 text-left text-sm hover:bg-slate-100"
                  >
                    <span
                      className="inline-block h-2 w-2 shrink-0 rounded-full"
                      style={{ background: colorOf(n.kind) }}
                    />
                    <span className="min-w-0 flex-1 truncate text-slate-800">{n.label}</span>
                    <span className="shrink-0 text-xs capitalize text-slate-400">{n.kind}</span>
                  </button>
                </li>
              ))}
            </ul>
          </div>
        </section>
      )}
    </div>
  );
}
