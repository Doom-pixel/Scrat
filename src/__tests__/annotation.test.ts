import { describe, expect, it } from 'vitest';
import {
  createHistory,
  parseAnnotationsJson,
  pushAnnotationOp,
  redoAnnotation,
  serializeAnnotations,
  undoAnnotation,
  type AnnotationOp,
} from '../components/annotation/annotationModel';

describe('Non-destructive Annotation History', () => {
  const arrow: AnnotationOp = {
    id: 'a1',
    tool: 'arrow',
    color: '#EF4444',
    strokeWidth: 4,
    start: { x: 10, y: 10 },
    end: { x: 80, y: 60 },
  };
  const blur: AnnotationOp = {
    id: 'b1',
    tool: 'blur',
    x: 20,
    y: 20,
    width: 100,
    height: 30,
  };

  it('supports push, undo, redo, and clears redo stack on new op', () => {
    let h = createHistory();
    h = pushAnnotationOp(h, arrow);
    h = pushAnnotationOp(h, blur);
    expect(h.ops).toHaveLength(2);

    h = undoAnnotation(h);
    expect(h.ops).toHaveLength(1);
    expect(h.redoStack).toHaveLength(1);

    h = redoAnnotation(h);
    expect(h.ops).toHaveLength(2);
    expect(h.redoStack).toHaveLength(0);

    h = undoAnnotation(h);
    h = pushAnnotationOp(h, arrow);
    expect(h.redoStack).toHaveLength(0);
  });

  it('serializes and parses annotations JSON safely', () => {
    const json = serializeAnnotations([arrow, blur]);
    const parsed = parseAnnotationsJson(json);
    expect(parsed).toEqual([arrow, blur]);
    expect(parseAnnotationsJson('invalid-json')).toEqual([]);
  });
});
