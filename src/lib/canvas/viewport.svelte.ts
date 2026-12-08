import type { Point } from "$lib/types/geometry";

export const MIN_ZOOM: number = 1;
export const MAX_ZOOM: number = 200;
const FIT_MARGIN_PX: number = 56;

/** Maps machine millimetres (Y up) to canvas CSS pixels (Y down). */
export class Viewport {
  /** Pixels per millimetre. */
  zoom: number = $state(6);
  /** Screen position of the machine origin. */
  originX: number = $state(0);
  originY: number = $state(0);
  /** Cursor position in machine millimetres, for the status bar. */
  cursor: Point | null = $state.raw(null);

  width: number = $state(0);
  height: number = $state(0);
  /** False while the bed is auto-fitted, so window resizes keep it fitted. */
  adjusted: boolean = $state(false);
  private fittedKey: string = "";

  toScreen(x: number, y: number): Point {
    return [this.originX + x * this.zoom, this.originY - y * this.zoom];
  }

  toMachine(screenX: number, screenY: number): Point {
    return [(screenX - this.originX) / this.zoom, (this.originY - screenY) / this.zoom];
  }

  panBy(deltaX: number, deltaY: number): void {
    this.adjusted = true;
    this.originX += deltaX;
    this.originY += deltaY;
  }

  /** Zooms while keeping the machine point under (screenX, screenY) fixed. */
  zoomAt(factor: number, screenX: number = this.width / 2, screenY: number = this.height / 2): void {
    const next: number = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, this.zoom * factor));
    const ratio: number = next / this.zoom;
    this.originX = screenX - (screenX - this.originX) * ratio;
    this.originY = screenY - (screenY - this.originY) * ratio;
    this.zoom = next;
    this.adjusted = true;
  }

  /** Fits a new bed size, and keeps it fitted until the user pans or zooms. */
  autoFit(bedWidthMm: number, bedHeightMm: number): void {
    const key: string = `${bedWidthMm}x${bedHeightMm}`;
    if (this.width > 0 && this.height > 0 && (key !== this.fittedKey || !this.adjusted)) {
      this.fittedKey = key;
      this.fit(bedWidthMm, bedHeightMm);
    }
  }

  fit(bedWidthMm: number, bedHeightMm: number): void {
    if (this.width === 0 || this.height === 0) {
      return;
    }
    this.adjusted = false;
    this.zoom = Math.max(
      MIN_ZOOM,
      Math.min(
        (this.width - 2 * FIT_MARGIN_PX) / bedWidthMm,
        (this.height - 2 * FIT_MARGIN_PX) / bedHeightMm,
      ),
    );
    this.originX = (this.width - bedWidthMm * this.zoom) / 2;
    this.originY = (this.height + bedHeightMm * this.zoom) / 2;
  }
}

export const viewport: Viewport = new Viewport();
