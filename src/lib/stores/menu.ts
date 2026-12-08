// What the items of the macOS menu bar do. Ids come from src-tauri/src/menu.rs.
import { viewport } from "$lib/canvas/viewport.svelte";
import { dialogs } from "./dialogs.svelte";
import { newProject, openFromDialog, save } from "./files.svelte";
import { importFromDialog } from "./importer";
import { job } from "./job.svelte";
import { machine } from "./machine.svelte";
import { project } from "./project.svelte";
import { isTyping } from "./shortcuts";
import { ui } from "./ui.svelte";

/** Items that make sense inside a text field, and the browser command for each. */
const TEXT_COMMANDS: Readonly<Record<string, string>> = {
  undo: "undo",
  redo: "redo",
  delete: "delete",
  selectAll: "selectAll",
};

const PROJECT_COMMANDS: Readonly<Record<string, () => void>> = {
  undo: (): void => project.undo(),
  redo: (): void => project.redo(),
  duplicate: (): void => project.duplicateSelected(),
  delete: (): void => project.remove(project.selectedIds),
  selectAll: (): void => project.selectAll(),
};

const COMMANDS: Readonly<Record<string, () => void>> = {
  new: (): void => void newProject(),
  open: (): void => void openFromDialog(),
  save: (): void => void save(),
  saveAs: (): void => void save(true),
  import: (): void => void importFromDialog(),
  export: (): void => void job.export(),
  addText: (): void => dialogs.show({ kind: "text", objectId: null }),
  testGrid: (): void => dialogs.show({ kind: "testGrid" }),
  shortcuts: (): void => dialogs.show({ kind: "shortcuts" }),
  viewPrepare: (): void => void (ui.view = "prepare"),
  viewPreview: (): void => void (ui.view = "preview"),
  viewDevice: (): void => void (ui.view = "device"),
  zoomIn: (): void => viewport.zoomAt(1.25),
  zoomOut: (): void => viewport.zoomAt(0.8),
  fit: (): void => {
    if (machine.profile) {
      viewport.fit(machine.profile.bedWidthMm, machine.profile.bedHeightMm);
    }
  },
};

export function handleMenu(id: string): void {
  if (id in TEXT_COMMANDS && isTyping(document.activeElement)) {
    document.execCommand(TEXT_COMMANDS[id]);
  } else if (dialogs.current) {
    return;
  } else if (id in PROJECT_COMMANDS) {
    if (ui.view === "prepare") {
      PROJECT_COMMANDS[id]();
    }
  } else {
    COMMANDS[id]?.();
  }
}
