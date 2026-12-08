import type { Point, Polyline, RasterGeometry, VectorGeometry } from "$lib/types/geometry";
import type { MachineProfile } from "$lib/types/machine";
import type { Operation, SceneObject } from "$lib/types/project";
import { isOutsideBed } from "./transforms";
import type { Viewport } from "./viewport.svelte";

// Keyed by geometry, which is immutable, so each shape is converted only once.
const pathCache: WeakMap<VectorGeometry, Path2D> = new WeakMap();
const imageCache: WeakMap<RasterGeometry, HTMLImageElement> = new WeakMap();

function localPath(geometry: VectorGeometry): Path2D {
  const cached: Path2D | undefined = pathCache.get(geometry);
  if (cached) {
    return cached;
  }
  const path: Path2D = new Path2D();
  geometry.polylines.forEach((line: Polyline): void => {
    line.points.forEach((point: Point, index: number): void => {
      if (index === 0) {
        path.moveTo(point[0], point[1]);
      } else {
        path.lineTo(point[0], point[1]);
      }
    });
    if (line.closed) {
      path.closePath();
    }
  });
  pathCache.set(geometry, path);
  return path;
}

function bitmap(geometry: RasterGeometry, onLoad: () => void): HTMLImageElement {
  let image: HTMLImageElement | undefined = imageCache.get(geometry);
  if (!image) {
    image = new Image();
    image.onload = onLoad;
    image.src = geometry.dataUrl;
    imageCache.set(geometry, image);
  }
  return image;
}

/** Object-local millimetres (centre origin, Y up) to canvas pixels. */
function objectMatrix(object: SceneObject, view: Viewport): DOMMatrix {
  const [centerX, centerY]: Point = view.toScreen(object.x, object.y);
  return new DOMMatrix()
    .translateSelf(centerX, centerY)
    .rotateSelf(-object.rotationDeg)
    .scaleSelf(view.zoom, -view.zoom);
}

export function drawObjects(
  context: CanvasRenderingContext2D,
  view: Viewport,
  profile: MachineProfile,
  objects: readonly SceneObject[],
  operations: readonly Operation[],
  selectedIds: readonly string[],
  requestRedraw: () => void,
): void {
  for (const object of objects) {
    if (!object.visible) {
      continue;
    }
    const color: string =
      operations.find((operation: Operation): boolean => operation.id === object.operationId)?.color ??
      "#ffffff";
    const outside: boolean = isOutsideBed(object, profile);
    const scaleX: number = object.widthMm / (object.baseWidthMm || 1);
    const scaleY: number = object.heightMm / (object.baseHeightMm || 1);

    if (object.geometry.kind === "vector") {
      // Transform the path, not the canvas, so stroke width stays constant.
      const screenPath: Path2D = new Path2D();
      screenPath.addPath(
        localPath(object.geometry),
        objectMatrix(object, view).scaleSelf(
          object.mirrorX ? -scaleX : scaleX,
          object.mirrorY ? -scaleY : scaleY,
        ),
      );
      context.strokeStyle = outside ? "#ff3b30" : color;
      context.lineWidth = 1.25;
      context.stroke(screenPath);
    } else {
      const image: HTMLImageElement = bitmap(object.geometry, requestRedraw);
      if (image.complete && image.naturalWidth > 0) {
        context.save();
        const matrix: DOMMatrix = objectMatrix(object, view).scaleSelf(
          object.mirrorX ? -1 : 1,
          object.mirrorY ? 1 : -1,
        );
        context.transform(matrix.a, matrix.b, matrix.c, matrix.d, matrix.e, matrix.f);
        context.drawImage(image, -object.widthMm / 2, -object.heightMm / 2, object.widthMm, object.heightMm);
        context.restore();
      }
    }

    // A group shows each member's outline inside the gizmo's overall box.
    if (selectedIds.length > 1 && selectedIds.includes(object.id)) {
      const box: Path2D = new Path2D();
      box.rect(-object.widthMm / 2, -object.heightMm / 2, object.widthMm, object.heightMm);
      const outline: Path2D = new Path2D();
      outline.addPath(box, objectMatrix(object, view));
      context.strokeStyle = "rgba(18, 201, 176, 0.5)";
      context.lineWidth = 1;
      context.stroke(outline);
    }
  }
}
