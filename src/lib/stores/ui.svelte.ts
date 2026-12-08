export type View = "prepare" | "preview" | "device";
export type Tool = "select" | "move" | "rotate" | "scale";

class UiStore {
  view: View = $state("prepare");
  tool: Tool = $state("select");
  /** Resizing keeps proportions; Shift inverts this while dragging. */
  lockAspect: boolean = $state(true);
  /** Dragged objects line up with the bed and each other. */
  snap: boolean = $state(true);
  /** The card on an empty bed, until the user clicks elsewhere. */
  startCard: boolean = $state(true);
}

export const ui: UiStore = new UiStore();
