// Plumbing shared by the workspace and preview canvases.
import type { Point } from "$lib/types/geometry";
import type { Viewport } from "./viewport.svelte";

const WHEEL_ZOOM_SENSITIVITY: number = 0.01;

export function localPoint(canvas: HTMLCanvasElement, event: MouseEvent): Point {
  const rect: DOMRect = canvas.getBoundingClientRect();
  return [event.clientX - rect.left, event.clientY - rect.top];
}

/** Tracks the size and handles wheel pan and zoom. Returns the cleanup. */
export function attachSurface(
  container: HTMLElement,
  canvas: HTMLCanvasElement,
  view: Viewport,
): () => void {
  // Two-finger scroll pans; pinch (reported as ctrl + wheel) or ⌘ + wheel zooms.
  const onWheel: (event: WheelEvent) => void = (event: WheelEvent): void => {
    event.preventDefault();
    if (event.ctrlKey || event.metaKey) {
      const [x, y]: Point = localPoint(canvas, event);
      view.zoomAt(Math.exp(-event.deltaY * WHEEL_ZOOM_SENSITIVITY), x, y);
    } else {
      view.panBy(-event.deltaX, -event.deltaY);
    }
  };
  const observer: ResizeObserver = new ResizeObserver((): void => {
    view.width = container.clientWidth;
    view.height = container.clientHeight;
  });
  observer.observe(container);
  // Registered by hand because it must be non-passive to stop page scrolling.
  canvas.addEventListener("wheel", onWheel, { passive: false });
  return (): void => {
    observer.disconnect();
    canvas.removeEventListener("wheel", onWheel);
  };
}

/** A cleared context in CSS pixels, sized for the display's pixel density. */
export function prepareContext(canvas: HTMLCanvasElement, view: Viewport): CanvasRenderingContext2D | null {
  const context: CanvasRenderingContext2D | null = canvas.getContext("2d");
  const ratio: number = window.devicePixelRatio || 1;
  const width: number = Math.round(view.width * ratio);
  const height: number = Math.round(view.height * ratio);
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
  }
  context?.setTransform(ratio, 0, 0, ratio, 0, 0);
  context?.clearRect(0, 0, view.width, view.height);
  return context;
}
