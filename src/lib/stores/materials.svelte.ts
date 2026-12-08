// The user's own saved settings, kept on this computer.
import type { Operation, OperationMode } from "$lib/types/project";

const STORAGE_KEY: string = "openlaserlab.materials";

export interface Material {
  readonly id: string;
  readonly name: string;
  readonly mode: OperationMode;
  readonly speedMmPerMin: number;
  readonly powerPercent: number;
  readonly passes: number;
  readonly lineIntervalMm: number;
}

function read(): readonly Material[] {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
    return Array.isArray(parsed) ? (parsed as Material[]) : [];
  } catch {
    return [];
  }
}

class MaterialStore {
  items: readonly Material[] = $state.raw(typeof localStorage === "undefined" ? [] : read());

  /** Saving under an existing name for the same mode replaces it. */
  add(name: string, operation: Operation): void {
    const material: Material = {
      id: crypto.randomUUID(),
      name,
      mode: operation.mode,
      speedMmPerMin: operation.speedMmPerMin,
      powerPercent: operation.powerPercent,
      passes: operation.passes,
      lineIntervalMm: operation.lineIntervalMm,
    };
    this.store([
      ...this.items.filter((item: Material): boolean => item.name !== name || item.mode !== operation.mode),
      material,
    ]);
  }

  remove(id: string): void {
    this.store(this.items.filter((item: Material): boolean => item.id !== id));
  }

  private store(items: readonly Material[]): void {
    this.items = [...items].sort((a: Material, b: Material): number => a.name.localeCompare(b.name));
    localStorage.setItem(STORAGE_KEY, JSON.stringify(this.items));
  }
}

export const materials: MaterialStore = new MaterialStore();
