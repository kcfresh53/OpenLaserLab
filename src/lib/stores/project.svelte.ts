import type { ImportedObject } from "$lib/types/geometry";
import type { MachineProfile } from "$lib/types/machine";
import type { Operation, SceneObject } from "$lib/types/project";
import { DEFAULT_OPERATIONS } from "./operations";

const FIT_FRACTION: number = 0.9;
const DUPLICATE_OFFSET_MM: number = 3;
const HISTORY_LIMIT: number = 100;

export type ObjectPatch = Partial<Omit<SceneObject, "id">>;

interface Snapshot {
  readonly objects: readonly SceneObject[];
  readonly operations: readonly Operation[];
  readonly selectedIds: readonly string[];
}

// State is replaced, never mutated, so geometry is never proxied or copied and
// an undo step is just three references.
class ProjectStore {
  objects: readonly SceneObject[] = $state.raw([]);
  operations: readonly Operation[] = $state.raw(DEFAULT_OPERATIONS);
  selectedIds: readonly string[] = $state.raw([]);
  selectedOperationId: string = $state("line");

  private past: readonly Snapshot[] = $state.raw([]);
  private future: readonly Snapshot[] = $state.raw([]);
  private clipboard: readonly SceneObject[] = [];

  selected: readonly SceneObject[] = $derived(
    this.objects.filter((object: SceneObject): boolean => this.selectedIds.includes(object.id)),
  );

  selectedOperation: Operation = $derived(
    this.operations.find((operation: Operation): boolean => operation.id === this.selectedOperationId) ??
      this.operations[0],
  );

  canUndo: boolean = $derived(this.past.length > 0);
  canRedo: boolean = $derived(this.future.length > 0);

  operationById(id: string): Operation | undefined {
    return this.operations.find((operation: Operation): boolean => operation.id === id);
  }

  private snapshot(): Snapshot {
    return { objects: this.objects, operations: this.operations, selectedIds: this.selectedIds };
  }

  private restore(state: Snapshot): void {
    this.objects = state.objects;
    this.operations = state.operations;
    this.selectedIds = state.selectedIds;
  }

  /** Records the current state as an undo step. Call before changing anything. */
  checkpoint(): void {
    this.past = [...this.past.slice(1 - HISTORY_LIMIT), this.snapshot()];
    this.future = [];
  }

  undo(): void {
    const previous: Snapshot | undefined = this.past.at(-1);
    if (previous) {
      this.future = [...this.future, this.snapshot()];
      this.past = this.past.slice(0, -1);
      this.restore(previous);
    }
  }

  redo(): void {
    const next: Snapshot | undefined = this.future.at(-1);
    if (next) {
      this.past = [...this.past, this.snapshot()];
      this.future = this.future.slice(0, -1);
      this.restore(next);
    }
  }

  /** Places an import at the bed centre. Vectors keep their real size. */
  addImported(imported: ImportedObject, profile: MachineProfile): void {
    const isRaster: boolean = imported.geometry.kind === "raster";
    // A bitmap has no intrinsic physical size, so shrinking it to fit loses nothing.
    const scale: number = isRaster
      ? Math.min(
          1,
          (profile.bedWidthMm * FIT_FRACTION) / imported.widthMm,
          (profile.bedHeightMm * FIT_FRACTION) / imported.heightMm,
        )
      : 1;
    this.add([
      {
        id: crypto.randomUUID(),
        name: imported.name,
        sourcePath: imported.sourcePath,
        x: profile.bedWidthMm / 2,
        y: profile.bedHeightMm / 2,
        widthMm: imported.widthMm * scale,
        heightMm: imported.heightMm * scale,
        baseWidthMm: imported.widthMm,
        baseHeightMm: imported.heightMm,
        rotationDeg: 0,
        operationId: isRaster ? "image" : "line",
        visible: true,
        geometry: imported.geometry,
      },
    ]);
  }

  private add(objects: readonly SceneObject[]): void {
    this.checkpoint();
    this.objects = [...this.objects, ...objects];
    this.select(objects.map((object: SceneObject): string => object.id));
  }

  select(ids: readonly string[]): void {
    this.selectedIds = ids;
    const first: SceneObject | undefined = this.objects.find((object: SceneObject): boolean => object.id === ids[0]);
    if (first) {
      this.selectedOperationId = first.operationId;
    }
  }

  toggleSelected(id: string): void {
    this.select(
      this.selectedIds.includes(id)
        ? this.selectedIds.filter((item: string): boolean => item !== id)
        : [...this.selectedIds, id],
    );
  }

  selectAll(): void {
    this.select(
      this.objects
        .filter((object: SceneObject): boolean => object.visible)
        .map((object: SceneObject): string => object.id),
    );
  }

  /** Applies a change without an undo step, for live dragging. */
  apply(patches: ReadonlyMap<string, ObjectPatch>): void {
    this.objects = this.objects.map((object: SceneObject): SceneObject => {
      const patch: ObjectPatch | undefined = patches.get(object.id);
      return patch ? { ...object, ...patch } : object;
    });
  }

  updateObject(id: string, patch: ObjectPatch): void {
    this.checkpoint();
    this.apply(new Map([[id, patch]]));
  }

  updateSelected(change: (object: SceneObject) => ObjectPatch): void {
    if (this.selected.length === 0) {
      return;
    }
    this.checkpoint();
    this.apply(
      new Map(this.selected.map((object: SceneObject): [string, ObjectPatch] => [object.id, change(object)])),
    );
  }

  remove(ids: readonly string[]): void {
    if (ids.length === 0) {
      return;
    }
    this.checkpoint();
    this.objects = this.objects.filter((object: SceneObject): boolean => !ids.includes(object.id));
    this.selectedIds = this.selectedIds.filter((id: string): boolean => !ids.includes(id));
  }

  copySelected(): void {
    if (this.selected.length > 0) {
      this.clipboard = this.selected;
    }
  }

  private clones(objects: readonly SceneObject[]): SceneObject[] {
    return objects.map(
      (object: SceneObject): SceneObject => ({
        ...object,
        id: crypto.randomUUID(),
        x: object.x + DUPLICATE_OFFSET_MM,
        y: object.y - DUPLICATE_OFFSET_MM,
      }),
    );
  }

  paste(): void {
    if (this.clipboard.length > 0) {
      // Offsetting the clipboard itself makes repeated pastes cascade.
      this.clipboard = this.clones(this.clipboard);
      this.add(this.clipboard);
    }
  }

  duplicateSelected(): void {
    if (this.selected.length > 0) {
      this.add(this.clones(this.selected));
    }
  }

  updateOperation(id: string, patch: Partial<Omit<Operation, "id">>): void {
    this.checkpoint();
    this.operations = this.operations.map(
      (operation: Operation): Operation => (operation.id === id ? { ...operation, ...patch } : operation),
    );
  }

  /** Moves an operation earlier (-1) or later (+1) in the burn order. */
  reorderOperation(id: string, offset: -1 | 1): void {
    const from: number = this.operations.findIndex((operation: Operation): boolean => operation.id === id);
    const to: number = from + offset;
    if (from < 0 || to < 0 || to >= this.operations.length) {
      return;
    }
    this.checkpoint();
    const next: Operation[] = [...this.operations];
    [next[from], next[to]] = [next[to], next[from]];
    this.operations = next;
  }
}

export const project: ProjectStore = new ProjectStore();
