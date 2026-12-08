import type { Position } from "$lib/types/device";
import type { Point } from "$lib/types/geometry";
import type { Operation } from "$lib/types/project";
import type { Viewport } from "./viewport.svelte";

/** Power is drawn as opacity in a few steps so moves can be batched. */
const SHADES: number = 6;

export function drawToolpath(
  context: CanvasRenderingContext2D,
  view: Viewport,
  moves: readonly number[],
  count: number,
  operations: readonly Operation[],
  showTravel: boolean,
): void {
  const travel: Path2D = new Path2D();
  const burns: Map<string, { path: Path2D; color: string; alpha: number }> = new Map();
  let from: Point = view.toScreen(0, 0);

  for (let index: number = 0; index < count * 4; index += 4) {
    const to: Point = view.toScreen(moves[index], moves[index + 1]);
    const power: number = moves[index + 2];
    let path: Path2D = travel;
    if (power > 0) {
      const operation: number = moves[index + 3];
      const shade: number = Math.ceil(power * SHADES);
      const key: string = `${operation}:${shade}`;
      let batch: { path: Path2D; color: string; alpha: number } | undefined = burns.get(key);
      if (!batch) {
        batch = {
          path: new Path2D(),
          color: operations[operation]?.color ?? "#ffffff",
          alpha: 0.3 + (0.7 * shade) / SHADES,
        };
        burns.set(key, batch);
      }
      path = batch.path;
    }
    path.moveTo(from[0], from[1]);
    path.lineTo(to[0], to[1]);
    from = to;
  }

  context.save();
  context.lineWidth = 1;
  if (showTravel) {
    context.strokeStyle = "rgba(160, 170, 180, 0.3)";
    context.stroke(travel);
  }
  context.lineWidth = 1.25;
  for (const batch of burns.values()) {
    context.globalAlpha = batch.alpha;
    context.strokeStyle = batch.color;
    context.stroke(batch.path);
  }
  context.globalAlpha = 1;
  // Where the head is at this point of the job.
  context.fillStyle = "#ffffff";
  context.beginPath();
  context.arc(from[0], from[1], 3, 0, Math.PI * 2);
  context.fill();
  context.restore();
}

/** The live position reported by the machine. */
export function drawHead(context: CanvasRenderingContext2D, view: Viewport, position: Position): void {
  const [x, y]: Point = view.toScreen(position.x, position.y);
  context.save();
  context.strokeStyle = "#ff3b30";
  context.lineWidth = 1.5;
  context.beginPath();
  context.arc(x, y, 7, 0, Math.PI * 2);
  context.moveTo(x - 12, y);
  context.lineTo(x + 12, y);
  context.moveTo(x, y - 12);
  context.lineTo(x, y + 12);
  context.stroke();
  context.restore();
}
