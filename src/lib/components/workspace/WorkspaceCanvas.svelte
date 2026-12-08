<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { drawBed, drawRulers } from "$lib/canvas/drawBed";
  import { drawObjects } from "$lib/canvas/drawObjects";
  import { moveBy, rotateBy, scaleBy, type Patches } from "$lib/canvas/gestures";
  import { drawGizmo, handleCursor, hitHandle, type Handle } from "$lib/canvas/gizmo";
  import { snapMove, snapTargets, type Guides, type SnapResult } from "$lib/canvas/snapping";
  import { attachSurface, localPoint, prepareContext } from "$lib/canvas/surface";
  import { hitTest, objectExtent, selectionFrame, unionExtent, type Extent, type Frame } from "$lib/canvas/transforms";
  import { viewport } from "$lib/canvas/viewport.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Point } from "$lib/types/geometry";
  import type { MachineProfile } from "$lib/types/machine";
  import type { SceneObject } from "$lib/types/project";
  import ContextMenu from "./ContextMenu.svelte";
  import EmptyState from "./EmptyState.svelte";
  import ToolStrip from "./ToolStrip.svelte";
  import ViewControls from "./ViewControls.svelte";

  /** Extra grab area around objects, in screen pixels. */
  const HIT_SLACK_PX: number = 4;
  /** Movement below this is a click, not a drag. */
  const DRAG_THRESHOLD_PX: number = 3;
  /** How close an edge must be to snap, in screen pixels. */
  const SNAP_PX: number = 7;

  type Drag =
    | { readonly kind: "pan"; lastX: number; lastY: number }
    | { readonly kind: "box"; readonly start: Point; end: Point; readonly keep: readonly string[] }
    | {
        readonly kind: "transform";
        readonly handle: Handle | null;
        readonly start: Point;
        readonly startScreen: Point;
        readonly originals: readonly SceneObject[];
        readonly frame: Frame;
        moved: boolean;
      };

  let container: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let drag: Drag | null = null;
  let guides: Guides = { x: null, y: null };
  let menu: Point | null = $state.raw(null);
  /** Where a right button press started; a click without dragging opens the menu. */
  let rightPress: Point | null = null;
  let spaceHeld: boolean = false;
  let cursor: string = $state("default");
  /** Bumped to repaint for changes outside reactive state. */
  let repaint: number = $state(0);

  function startTransform(handle: Handle | null, screen: Point): void {
    const originals: readonly SceneObject[] = project.selected;
    const frame: Frame | null = selectionFrame(originals);
    if (frame) {
      drag = {
        kind: "transform",
        handle,
        start: viewport.toMachine(screen[0], screen[1]),
        startScreen: screen,
        originals,
        frame,
        moved: false,
      };
    }
  }

  function onPointerDown(event: PointerEvent): void {
    const screen: Point = localPoint(canvas, event);
    canvas.setPointerCapture(event.pointerId);
    menu = null;
    rightPress = event.button === 2 ? screen : null;
    if (event.button !== 0 || spaceHeld) {
      drag = { kind: "pan", lastX: screen[0], lastY: screen[1] };
      return;
    }
    const frame: Frame | null = selectionFrame(project.selected);
    const handle: Handle | null = frame ? hitHandle(viewport, frame, ui.tool, screen) : null;
    if (handle) {
      startTransform(handle, screen);
      return;
    }
    const point: Point = viewport.toMachine(screen[0], screen[1]);
    const hit: SceneObject | null = hitTest(project.objects, point, HIT_SLACK_PX / viewport.zoom);
    if (hit && event.shiftKey) {
      project.toggleSelected(hit.id);
    } else if (hit) {
      if (!project.selectedIds.includes(hit.id)) {
        project.select([hit.id]);
      }
      startTransform(null, screen);
    } else {
      drag = { kind: "box", start: screen, end: screen, keep: event.shiftKey ? project.selectedIds : [] };
      project.select(drag.keep);
    }
  }

  function transformPatches(active: Drag & { kind: "transform" }, point: Point, event: PointerEvent): Patches {
    const handle: Handle | null = active.handle;
    if (handle?.kind === "rotate") {
      return rotateBy(active.originals, active.frame, active.start, point, event.shiftKey);
    }
    if (handle?.kind === "scale") {
      return scaleBy(active.originals, active.frame, handle, point, {
        uniform: ui.lockAspect !== event.shiftKey,
        fromCenter: event.altKey,
      });
    }
    let dx: number = point[0] - active.start[0];
    let dy: number = point[1] - active.start[1];
    // An axis handle, or Shift, keeps the move on one axis.
    const axis: "x" | "y" | null =
      handle?.kind === "axis" ? handle.axis : event.shiftKey ? (Math.abs(dx) > Math.abs(dy) ? "x" : "y") : null;
    if (axis === "x") {
      dy = 0;
    } else if (axis === "y") {
      dx = 0;
    }
    const profile: MachineProfile | null = machine.profile;
    guides = { x: null, y: null };
    if (ui.snap && !event.metaKey && profile) {
      const ids: Set<string> = new Set(active.originals.map((object: SceneObject): string => object.id));
      const snapped: SnapResult = snapMove(
        unionExtent(active.originals),
        dx,
        dy,
        snapTargets(
          project.objects.filter((object: SceneObject): boolean => !ids.has(object.id)),
          profile,
        ),
        SNAP_PX / viewport.zoom,
      );
      // An axis lock wins over snapping on the locked axis.
      dx = axis === "y" ? dx : snapped.dx;
      dy = axis === "x" ? dy : snapped.dy;
      guides = { x: axis === "y" ? null : snapped.guides.x, y: axis === "x" ? null : snapped.guides.y };
    }
    return moveBy(active.originals, dx, dy);
  }

  function updateBox(active: Drag & { kind: "box" }): void {
    const a: Point = viewport.toMachine(active.start[0], active.start[1]);
    const b: Point = viewport.toMachine(active.end[0], active.end[1]);
    const inside: string[] = project.objects
      .filter((object: SceneObject): boolean => {
        const extent: Extent = objectExtent(object);
        // Anything the box touches is selected.
        return (
          object.visible &&
          extent.maxX >= Math.min(a[0], b[0]) &&
          extent.minX <= Math.max(a[0], b[0]) &&
          extent.maxY >= Math.min(a[1], b[1]) &&
          extent.minY <= Math.max(a[1], b[1])
        );
      })
      .map((object: SceneObject): string => object.id);
    project.select([...new Set([...active.keep, ...inside])]);
  }

  function hoverCursor(screen: Point): string {
    if (spaceHeld) {
      return "grab";
    }
    const frame: Frame | null = selectionFrame(project.selected);
    const handle: Handle | null = frame ? hitHandle(viewport, frame, ui.tool, screen) : null;
    if (handle) {
      return handleCursor(handle);
    }
    const point: Point = viewport.toMachine(screen[0], screen[1]);
    return hitTest(project.objects, point, HIT_SLACK_PX / viewport.zoom) ? "move" : "default";
  }

  function onPointerMove(event: PointerEvent): void {
    const screen: Point = localPoint(canvas, event);
    const point: Point = viewport.toMachine(screen[0], screen[1]);
    viewport.cursor = point;

    if (drag?.kind === "pan") {
      viewport.panBy(screen[0] - drag.lastX, screen[1] - drag.lastY);
      drag.lastX = screen[0];
      drag.lastY = screen[1];
    } else if (drag?.kind === "box") {
      drag.end = screen;
      updateBox(drag);
      repaint += 1;
    } else if (drag?.kind === "transform") {
      const distance: number = Math.hypot(screen[0] - drag.startScreen[0], screen[1] - drag.startScreen[1]);
      if (!drag.moved && distance < DRAG_THRESHOLD_PX) {
        return;
      }
      if (!drag.moved) {
        drag.moved = true;
        project.checkpoint();
      }
      project.apply(transformPatches(drag, point, event));
    } else {
      cursor = hoverCursor(screen);
    }
  }

  function onPointerUp(event: PointerEvent): void {
    const screen: Point = localPoint(canvas, event);
    drag = null;
    guides = { x: null, y: null };
    repaint += 1;
    if (rightPress && Math.hypot(screen[0] - rightPress[0], screen[1] - rightPress[1]) < DRAG_THRESHOLD_PX) {
      const point: Point = viewport.toMachine(screen[0], screen[1]);
      const hit: SceneObject | null = hitTest(project.objects, point, HIT_SLACK_PX / viewport.zoom);
      if (hit && !project.selectedIds.includes(hit.id)) {
        project.select([hit.id]);
      }
      menu = screen;
    }
    rightPress = null;
  }

  function onDoubleClick(event: MouseEvent): void {
    const screen: Point = localPoint(canvas, event);
    const point: Point = viewport.toMachine(screen[0], screen[1]);
    const hit: SceneObject | null = hitTest(project.objects, point, HIT_SLACK_PX / viewport.zoom);
    if (hit?.text) {
      dialogs.show({ kind: "text", objectId: hit.id });
    }
  }

  function onKey(event: KeyboardEvent): void {
    if (dialogs.current) {
      return;
    }
    if (event.code === "Space" && !(event.target instanceof HTMLInputElement)) {
      spaceHeld = event.type === "keydown";
      cursor = spaceHeld ? "grab" : "default";
      event.preventDefault();
    } else if (event.type === "keydown" && event.key === "Escape" && drag?.kind === "transform" && drag.moved) {
      project.undo();
      drag = null;
      event.preventDefault();
    }
  }

  function draw(profile: MachineProfile): void {
    const context: CanvasRenderingContext2D | null = prepareContext(canvas, viewport);
    if (!context) {
      return;
    }
    drawBed(context, viewport, profile);
    drawObjects(context, viewport, profile, project.objects, project.operations, project.selectedIds, (): void => {
      repaint += 1;
    });
    const frame: Frame | null = selectionFrame(project.selected);
    if (frame) {
      drawGizmo(context, viewport, frame, ui.tool);
    }
    if (drag?.kind === "box") {
      context.fillStyle = "rgba(18, 201, 176, 0.12)";
      context.strokeStyle = "#12c9b0";
      context.lineWidth = 1;
      const width: number = drag.end[0] - drag.start[0];
      const height: number = drag.end[1] - drag.start[1];
      context.fillRect(drag.start[0], drag.start[1], width, height);
      context.strokeRect(drag.start[0], drag.start[1], width, height);
    }
    drawGuides(context, profile);
    drawRulers(context, viewport);
  }

  function drawGuides(context: CanvasRenderingContext2D, profile: MachineProfile): void {
    context.save();
    context.strokeStyle = "#ff5fd2";
    context.lineWidth = 1;
    context.setLineDash([4, 4]);
    context.beginPath();
    if (guides.x !== null) {
      context.moveTo(...(viewport.toScreen(guides.x, -profile.bedHeightMm) as [number, number]));
      context.lineTo(...(viewport.toScreen(guides.x, 2 * profile.bedHeightMm) as [number, number]));
    }
    if (guides.y !== null) {
      context.moveTo(...(viewport.toScreen(-profile.bedWidthMm, guides.y) as [number, number]));
      context.lineTo(...(viewport.toScreen(2 * profile.bedWidthMm, guides.y) as [number, number]));
    }
    context.stroke();
    context.restore();
  }

  $effect((): void => {
    const profile: MachineProfile | null = machine.profile;
    const size: number = viewport.width * viewport.height;
    if (profile && size > 0) {
      untrack((): void => viewport.autoFit(profile.bedWidthMm, profile.bedHeightMm));
    }
  });

  $effect((): void => {
    void repaint;
    if (machine.profile) {
      draw(machine.profile);
    }
  });

  onMount((): (() => void) => attachSurface(container, canvas, viewport));
</script>

<!-- Capture phase, so Escape can cancel a drag before the global shortcut sees it. -->
<svelte:window onkeydowncapture={onKey} onkeyupcapture={onKey} />

<div class="workspace" bind:this={container}>
  <canvas
    bind:this={canvas}
    style:cursor
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
    onpointercancel={onPointerUp}
    ondblclick={onDoubleClick}
    oncontextmenu={(event: MouseEvent): void => event.preventDefault()}
    onpointerleave={(): void => {
      viewport.cursor = null;
    }}
  ></canvas>
  {#if project.objects.length === 0 && ui.startCard}
    <EmptyState />
  {/if}
  <ToolStrip />
  <ViewControls />
  {#if menu}
    <ContextMenu
      x={menu[0]}
      y={menu[1]}
      onclose={(): void => {
        menu = null;
      }}
    />
  {/if}
</div>

<style>
  .workspace {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    background: var(--canvas);
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    touch-action: none;
  }
</style>
