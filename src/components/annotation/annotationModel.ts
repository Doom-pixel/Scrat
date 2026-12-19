export type AnnotationTool =
  | 'arrow'
  | 'rect'
  | 'text'
  | 'pen'
  | 'highlighter'
  | 'blur';

export interface Point {
  x: number;
  y: number;
}

export type AnnotationOp =
  | {
      id: string;
      tool: 'arrow';
      color: string;
      strokeWidth: number;
      start: Point;
      end: Point;
    }
  | {
      id: string;
      tool: 'rect';
      color: string;
      strokeWidth: number;
      x: number;
      y: number;
      width: number;
      height: number;
    }
  | {
      id: string;
      tool: 'text';
      color: string;
      strokeWidth: number;
      x: number;
      y: number;
      text: string;
    }
  | {
      id: string;
      tool: 'pen' | 'highlighter';
      color: string;
      strokeWidth: number;
      points: Point[];
    }
  | {
      id: string;
      tool: 'blur';
      x: number;
      y: number;
      width: number;
      height: number;
    };

export interface AnnotationHistoryState {
  ops: AnnotationOp[];
  redoStack: AnnotationOp[];
}

export function createHistory(initialOps: AnnotationOp[] = []): AnnotationHistoryState {
  return { ops: initialOps, redoStack: [] };
}

export function pushAnnotationOp(
  state: AnnotationHistoryState,
  op: AnnotationOp
): AnnotationHistoryState {
  return {
    ops: [...state.ops, op],
    redoStack: [],
  };
}

export function undoAnnotation(state: AnnotationHistoryState): AnnotationHistoryState {
  if (state.ops.length === 0) return state;
  const last = state.ops[state.ops.length - 1];
  return {
    ops: state.ops.slice(0, -1),
    redoStack: [...state.redoStack, last],
  };
}

export function redoAnnotation(state: AnnotationHistoryState): AnnotationHistoryState {
  if (state.redoStack.length === 0) return state;
  const next = state.redoStack[state.redoStack.length - 1];
  return {
    ops: [...state.ops, next],
    redoStack: state.redoStack.slice(0, -1),
  };
}

export function parseAnnotationsJson(raw: string | null | undefined): AnnotationOp[] {
  if (!raw || !raw.trim()) return [];
  try {
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? (parsed as AnnotationOp[]) : [];
  } catch {
    return [];
  }
}

export function serializeAnnotations(ops: AnnotationOp[]): string {
  return JSON.stringify(ops);
}
