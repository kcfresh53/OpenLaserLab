// Making new objects inside the app: shapes, text, outlines and test grids.
import { renderText, traceImage } from "$lib/api/backend";
import { rotate } from "$lib/canvas/transforms";
import { createShape, type Shape, type ShapeKind } from "$lib/model/shapes";
import { gridSize, LABEL_MARGIN_MM, LABEL_SIZE_MM, spread, type GridSpec } from "$lib/model/testGrid";
import type { ImportedObject, Point, Polyline, VectorGeometry } from "$lib/types/geometry";
import type { MachineProfile } from "$lib/types/machine";
import type { SceneObject, TextSpec } from "$lib/types/project";
import { machine } from "./machine.svelte";
import { newObject, project, type ObjectPatch } from "./project.svelte";
import { ui } from "./ui.svelte";

export function addShape(kind: ShapeKind): void {
  const profile: MachineProfile | null = machine.profile;
  if (!profile) {
    return;
  }
  const shape: Shape = createShape(kind);
  ui.view = "prepare";
  project.add([
    newObject({
      name: shape.name,
      x: profile.bedWidthMm / 2,
      y: profile.bedHeightMm / 2,
      widthMm: shape.widthMm,
      heightMm: shape.heightMm,
      baseWidthMm: shape.widthMm,
      baseHeightMm: shape.heightMm,
      operationId: "line",
      geometry: { kind: "vector", polylines: shape.polylines },
    }),
  ]);
}

/** Creates a text object, or rewrites `objectId` while keeping its placement. */
export async function applyText(spec: TextSpec, objectId: string | null): Promise<void> {
  const profile: MachineProfile | null = machine.profile;
  const rendered: ImportedObject = await renderText(spec);
  const existing: SceneObject | undefined = project.objects.find(
    (item: SceneObject): boolean => item.id === objectId,
  );
  if (existing) {
    const scaleX: number = existing.widthMm / (existing.baseWidthMm || 1);
    const scaleY: number = existing.heightMm / (existing.baseHeightMm || 1);
    const patch: ObjectPatch = {
      name: rendered.name,
      text: spec,
      geometry: rendered.geometry,
      baseWidthMm: rendered.widthMm,
      baseHeightMm: rendered.heightMm,
      widthMm: rendered.widthMm * scaleX,
      heightMm: rendered.heightMm * scaleY,
    };
    project.updateObject(existing.id, patch);
  } else if (profile) {
    ui.view = "prepare";
    project.add([
      newObject({
        name: rendered.name,
        x: profile.bedWidthMm / 2,
        y: profile.bedHeightMm / 2,
        widthMm: rendered.widthMm,
        heightMm: rendered.heightMm,
        baseWidthMm: rendered.widthMm,
        baseHeightMm: rendered.heightMm,
        operationId: "fill",
        text: spec,
        geometry: rendered.geometry,
      }),
    ]);
  }
}

/** Outlines of a bitmap object, in its own millimetres before mirroring and rotation. */
export function traceOutlines(object: SceneObject, threshold: number, invert: boolean): Promise<VectorGeometry> {
  if (object.geometry.kind !== "raster") {
    return Promise.reject(new Error("Only images can be traced."));
  }
  return traceImage(object.geometry.dataUrl, threshold, invert, object.widthMm, object.heightMm);
}

/** Adds traced outlines as a cut-ready object lying exactly over the image. */
export function addTrace(source: SceneObject, traced: VectorGeometry): void {
  const points: Point[] = traced.polylines.flatMap((line: Polyline): readonly Point[] => line.points);
  let [minX, minY, maxX, maxY]: number[] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const [x, y] of points) {
    [minX, minY, maxX, maxY] = [Math.min(minX, x), Math.min(minY, y), Math.max(maxX, x), Math.max(maxY, y)];
  }
  const center: Point = [(minX + maxX) / 2, (minY + maxY) / 2];
  const offset: Point = rotate(
    source.mirrorX ? -center[0] : center[0],
    source.mirrorY ? -center[1] : center[1],
    source.rotationDeg,
  );
  project.add([
    newObject({
      name: `${source.name} outline`,
      x: source.x + offset[0],
      y: source.y + offset[1],
      widthMm: maxX - minX,
      heightMm: maxY - minY,
      baseWidthMm: maxX - minX,
      baseHeightMm: maxY - minY,
      rotationDeg: source.rotationDeg,
      mirrorX: source.mirrorX,
      mirrorY: source.mirrorY,
      operationId: "line",
      geometry: {
        kind: "vector",
        polylines: traced.polylines.map(
          (line: Polyline): Polyline => ({
            closed: line.closed,
            points: line.points.map((point: Point): Point => [point[0] - center[0], point[1] - center[1]]),
          }),
        ),
      },
    }),
  ]);
}

/** A label rendered as outlines, centred on (x, y). */
async function label(text: string, x: number, y: number, rotationDeg: number = 0): Promise<SceneObject> {
  const rendered: ImportedObject = await renderText({
    text,
    fontFamily: "Helvetica",
    sizeMm: LABEL_SIZE_MM,
    bold: false,
    italic: false,
  });
  return newObject({
    name: `Label ${text}`,
    x,
    y,
    rotationDeg,
    widthMm: rendered.widthMm,
    heightMm: rendered.heightMm,
    baseWidthMm: rendered.widthMm,
    baseHeightMm: rendered.heightMm,
    operationId: "line",
    geometry: rendered.geometry,
  });
}

/** Columns are speeds, rows are powers, labelled along the bottom and left. */
export async function addTestGrid(spec: GridSpec): Promise<void> {
  const profile: MachineProfile | null = machine.profile;
  if (!profile) {
    return;
  }
  const { width, height }: { width: number; height: number } = gridSize(spec);
  const left: number = (profile.bedWidthMm - width) / 2 + LABEL_MARGIN_MM;
  const bottom: number = (profile.bedHeightMm - height) / 2 + LABEL_MARGIN_MM;
  const pitch: number = spec.cellMm + spec.gapMm;
  const speeds: number[] = spread(spec.speedMin, spec.speedMax, spec.speedSteps);
  const powers: number[] = spread(spec.powerMin, spec.powerMax, spec.powerSteps);
  const square: Shape = createShape("rectangle");
  const objects: SceneObject[] = [];

  for (const [column, speed] of speeds.entries()) {
    for (const [row, power] of powers.entries()) {
      objects.push(
        newObject({
          name: `Test ${speed} mm/min ${power}%`,
          x: left + column * pitch + spec.cellMm / 2,
          y: bottom + row * pitch + spec.cellMm / 2,
          widthMm: spec.cellMm,
          heightMm: spec.cellMm,
          baseWidthMm: square.widthMm,
          baseHeightMm: square.heightMm,
          operationId: spec.mode,
          settingsOverride: { speedMmPerMin: speed, powerPercent: power },
          geometry: { kind: "vector", polylines: square.polylines },
        }),
      );
    }
  }
  const middle: number = spec.cellMm / 2;
  for (const [column, speed] of speeds.entries()) {
    objects.push(await label(String(speed), left + column * pitch + middle, bottom - 3));
  }
  for (const [row, power] of powers.entries()) {
    objects.push(await label(`${power}%`, left - 4, bottom + row * pitch + middle));
  }
  objects.push(await label("mm/min", left + (width - LABEL_MARGIN_MM) / 2, bottom - 8));
  objects.push(await label("power", left - 9.5, bottom + (height - LABEL_MARGIN_MM) / 2, 90));
  ui.view = "prepare";
  project.add(objects);
}
