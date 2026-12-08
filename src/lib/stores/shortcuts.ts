import { viewport } from "$lib/canvas/viewport.svelte";
import type { SceneObject } from "$lib/types/project";
import { importFromDialog } from "./importer";
import { job } from "./job.svelte";
import { machine } from "./machine.svelte";
import { project, type ObjectPatch } from "./project.svelte";
import { ui, type Tool } from "./ui.svelte";

const ARROW_DIRECTIONS: Readonly<Record<string, readonly [number, number]>> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, 1],
  ArrowDown: [0, -1],
};

/** V selects; M or G moves (Orca and Blender habits); R rotates; S scales. */
const TOOL_KEYS: Readonly<Record<string, Tool>> = {
  v: "select",
  m: "move",
  g: "move",
  r: "rotate",
  s: "scale",
};

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLSelectElement ||
    (target instanceof HTMLInputElement && target.type !== "checkbox" && target.type !== "range")
  );
}

/** Shortcuts that edit the project only work where the project is visible. */
function editShortcut(event: KeyboardEvent, key: string, command: boolean): boolean {
  if (command) {
    switch (key) {
      case "z":
        if (event.shiftKey) {
          project.redo();
        } else {
          project.undo();
        }
        return true;
      case "y":
        project.redo();
        return true;
      case "a":
        project.selectAll();
        return true;
      case "c":
        project.copySelected();
        return true;
      case "x":
        project.copySelected();
        project.remove(project.selectedIds);
        return true;
      case "v":
        project.paste();
        return true;
      case "d":
        project.duplicateSelected();
        return true;
      default:
        return false;
    }
  }
  if (key in TOOL_KEYS) {
    ui.tool = TOOL_KEYS[key];
  } else if (event.key === "Escape") {
    project.select([]);
  } else if (event.key === "Delete" || event.key === "Backspace") {
    project.remove(project.selectedIds);
  } else if (event.key in ARROW_DIRECTIONS && project.selected.length > 0) {
    const step: number = event.shiftKey ? 10 : event.altKey ? 0.1 : 1;
    const [dx, dy]: readonly [number, number] = ARROW_DIRECTIONS[event.key];
    project.updateSelected((object: SceneObject): ObjectPatch => ({ x: object.x + dx * step, y: object.y + dy * step }));
  } else {
    return false;
  }
  return true;
}

export function handleShortcut(event: KeyboardEvent): void {
  // A canvas drag may already have used the key (Escape cancels it).
  if (event.defaultPrevented || isTyping(event.target)) {
    return;
  }
  const command: boolean = event.metaKey || event.ctrlKey;
  const key: string = event.key.toLowerCase();

  if (command && key === "o") {
    void importFromDialog();
  } else if (command && key === "e") {
    void job.export();
  } else if (!command && key === "f" && machine.profile) {
    viewport.fit(machine.profile.bedWidthMm, machine.profile.bedHeightMm);
  } else if (ui.view !== "prepare" || !editShortcut(event, key, command)) {
    return;
  }
  event.preventDefault();
}
