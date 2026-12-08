// Basic shapes, built as outlines centred on (0, 0) with Y up.
import type { Point, Polyline } from "$lib/types/geometry";

export type ShapeKind = "rectangle" | "rounded" | "circle" | "polygon" | "star" | "line";

export interface Shape {
  readonly name: string;
  readonly widthMm: number;
  readonly heightMm: number;
  readonly polylines: readonly Polyline[];
}

export const SHAPE_NAMES: Readonly<Record<ShapeKind, string>> = {
  rectangle: "Rectangle",
  rounded: "Rounded rectangle",
  circle: "Circle",
  polygon: "Hexagon",
  star: "Star",
  line: "Line",
};

const SIZE_MM: number = 20;
const CORNER_MM: number = 3;

/** Points around a circle, counter-clockwise from `startDeg`. */
function ring(cx: number, cy: number, radius: number, startDeg: number, sweepDeg: number, steps: number): Point[] {
  return Array.from({ length: steps + 1 }, (_: unknown, index: number): Point => {
    const angle: number = ((startDeg + (sweepDeg * index) / steps) * Math.PI) / 180;
    return [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)];
  });
}

function outline(kind: ShapeKind): Point[] {
  const half: number = SIZE_MM / 2;
  const inner: number = half - CORNER_MM;
  switch (kind) {
    case "rectangle":
      return [[-half, -half], [half, -half], [half, half], [-half, half], [-half, -half]];
    case "rounded": {
      const points: Point[] = [
        ...ring(inner, -inner, CORNER_MM, -90, 90, 12),
        ...ring(inner, inner, CORNER_MM, 0, 90, 12),
        ...ring(-inner, inner, CORNER_MM, 90, 90, 12),
        ...ring(-inner, -inner, CORNER_MM, 180, 90, 12),
      ];
      return [...points, points[0]];
    }
    case "circle":
      return ring(0, 0, half, 0, 360, 180);
    case "polygon":
      return ring(0, 0, half, 0, 360, 6);
    case "star":
      return Array.from({ length: 11 }, (_: unknown, index: number): Point => {
        const radius: number = index % 2 === 0 ? half : half * 0.45;
        const angle: number = Math.PI / 2 + (index * Math.PI) / 5;
        return [radius * Math.cos(angle), radius * Math.sin(angle)];
      });
    case "line":
      return [[-half, 0], [half, 0]];
  }
}

export function createShape(kind: ShapeKind): Shape {
  const points: Point[] = outline(kind);
  const xs: number[] = points.map((point: Point): number => point[0]);
  const ys: number[] = points.map((point: Point): number => point[1]);
  const middle: Point = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2];
  return {
    name: SHAPE_NAMES[kind],
    widthMm: Math.max(...xs) - Math.min(...xs),
    heightMm: Math.max(...ys) - Math.min(...ys),
    polylines: [
      {
        points: points.map((point: Point): Point => [point[0] - middle[0], point[1] - middle[1]]),
        closed: kind !== "line",
      },
    ],
  };
}
