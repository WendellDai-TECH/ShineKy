/**
 * Grid drag reordering core, free of Vue and the DOM.
 *
 * The model is a fixed-column grid where every tile occupies exactly one
 * cell. A drag session has a *source* (the tile being dragged, which keeps
 * its cell but is hidden) and an *insertion index* — the gap the other tiles
 * open up for it. Everything else is derived from those two numbers, so the
 * shift, the placeholder and the final drop agree by construction.
 *
 * This is the part worth borrowing from dashboard libraries such as
 * Gridstack: the placeholder is a first-class cell and neighbours slide by
 * exactly one cell to make room. What is deliberately *not* borrowed is the
 * "push everything I collide with" collision strategy, which cascades tiles
 * across rows and makes a one-step move look like a stampede. Here the
 * insertion point comes from the cell under the pointer, and only the tiles
 * between the source and that point move.
 */

export interface GridMetrics {
  /** Columns in the current layout. */
  cols: number;
  /** Horizontal pitch between two cells (tile width + gap). */
  stepX: number;
  /** Vertical pitch between two cells (tile height + gap). */
  stepY: number;
  /** Left edge of the grid's border box, in viewport coordinates. */
  left: number;
  /** Top edge of the grid's border box, in viewport coordinates. */
  top: number;
  /** Width of one cell. */
  cellW: number;
  /** Height of one cell. */
  cellH: number;
  /** Offset from the grid's border box to cell 0 (its padding). */
  inset: number;
}

export interface DragGeometry {
  /** Index of the dragged tile in the list. */
  from: number;
  /** Insertion index currently previewed. */
  to: number;
  /** Total number of tiles, including the dragged one. */
  count: number;
}

/**
 * Display index of every tile once the dragged one is inserted at `to`.
 *
 * The dragged tile keeps its cell in the DOM (it is only hidden), so the
 * neighbours do not "fill" its old cell; instead they shift by one cell
 * between `from` and `to`. This is what produces the single empty slot.
 */
export function shiftMap({ from, to, count }: DragGeometry): number[] {
  const result = new Array<number>(count);
  for (let i = 0; i < count; i += 1) {
    if (i === from) result[i] = to;
    else if (from < to && i > from && i <= to) result[i] = i - 1;
    else if (from > to && i >= to && i < from) result[i] = i + 1;
    else result[i] = i;
  }
  return result;
}

/**
 * Insertion index for a pointer position, with hysteresis so the preview
 * does not flicker when the pointer sits on a cell boundary.
 *
 * A cell maps to two possible gaps: before it (its own index) or after it
 * (index + 1). The pointer's horizontal position inside the cell picks the
 * side; once a side is chosen it takes extra travel to flip, so hovering
 * near the middle of a tile does not make the placeholder jump.
 *
 * The result is a gap index in the *unpacked* list (the dragged tile still
 * counts), i.e. the index the tile would have after the drop. The caller
 * treats "same as the source" as "no move".
 *
 * @param offset  Position of the pointer inside that cell, 0..1 on each axis.
 * @param under   Index of the tile that originally occupies that cell.
 * @param prev    Insertion index shown in the previous frame.
 * @param from    Index of the dragged tile.
 */
export function insertionIndex(
  offset: { x: number; y: number },
  under: number,
  prev: number | null,
  from: number,
): number {
  // Hysteresis band, as a fraction of a cell. Without it the preview would
  // flip sides whenever the pointer crosses the middle of a cell.
  const band = 0.18;
  let side: "before" | "after";
  if (prev === null) {
    side = offset.x < 0.5 ? "before" : "after";
  } else {
    // Which cell does the current preview correspond to? A gap index `p` is
    // the gap before tile `p`, so it belongs to cell `p` ("before") or cell
    // `p - 1` ("after").
    const sameCell = prev === under || prev === under + 1;
    if (!sameCell) {
      side = offset.x < 0.5 ? "before" : "after";
    } else if (prev === under) {
      side = offset.x < 0.5 + band ? "before" : "after";
    } else {
      side = offset.x < 0.5 - band ? "before" : "after";
    }
  }
  return side === "before" ? under : under + 1;
}

/** Where to draw the empty slot, in the grid's own coordinate space. */
export function placeholderRect(
  m: GridMetrics,
  index: number,
): { left: number; top: number; width: number; height: number } {
  const col = index % m.cols;
  const row = Math.floor(index / m.cols);
  return {
    left: col * m.stepX,
    top: row * m.stepY,
    width: m.cellW,
    height: m.cellH,
  };
}

/** Translate a list index to an (x, y) translation inside the grid. */
export function cellTranslate(
  m: GridMetrics,
  fromIndex: number,
  toIndex: number,
): { x: number; y: number } {
  const dx = ((toIndex % m.cols) - (fromIndex % m.cols)) * m.stepX;
  const dy = (Math.floor(toIndex / m.cols) - Math.floor(fromIndex / m.cols)) * m.stepY;
  return { x: dx, y: dy };
}

function clamp(value: number, min: number, max: number): number {
  return value < min ? min : value > max ? max : value;
}

/**
 * Which state a press is in. The order matters: a press must be *held* before
 * it can become a drag, and it must *move* after being held to actually
 * start one. Anything that is held but never moved falls back to a click, so
 * a slow click never lifts the icon.
 */
export type PressPhase = "pressing" | "armed" | "dragging";

export interface PressSample {
  /** Milliseconds since the pointer went down. */
  elapsedMs: number;
  /** Distance travelled since the pointer went down, in px. */
  distancePx: number;
}

export interface PressThresholds {
  holdMs: number;
  slopPx: number;
}

/**
 * Advance the press phase. Pure, so the click/drag boundary can be unit
 * tested without a pointer device.
 *
 * - `pressing`: before the hold elapses. Moving past the slop cancels the
 *   gesture entirely (it is a scroll or a changed mind), so the result is
 *   `null`.
 * - `armed`: the hold elapsed but the pointer has not moved yet. The icon is
 *   highlighted in place; releasing here is still a click.
 * - `dragging`: the pointer moved after the hold. Only now is the press a
 *   real drag and the click suppressed.
 */
export function nextPressPhase(
  phase: PressPhase,
  sample: PressSample,
  thresholds: PressThresholds,
): PressPhase | null {
  const moved = sample.distancePx > thresholds.slopPx;
  if (phase === "pressing") {
    if (moved) return null;
    return sample.elapsedMs >= thresholds.holdMs ? "armed" : "pressing";
  }
  if (phase === "armed") {
    return moved ? "dragging" : "armed";
  }
  return "dragging";
}

/** True when releasing in this phase should launch the item (i.e. a click). */
export function releaseIsClick(phase: PressPhase | null): boolean {
  // A cancelled gesture (null) must not launch anything either.
  return phase === "pressing" || phase === "armed";
}
