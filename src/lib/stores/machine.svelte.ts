import { listMachineProfiles } from "$lib/api/backend";
import type { MachineProfile, ProfileOverride } from "$lib/types/machine";

const STORAGE_KEY: string = "openlaserlab.machine";

interface Saved {
  readonly selectedId: string;
  readonly overrides: Readonly<Record<string, ProfileOverride>>;
}

function readSaved(): Saved {
  try {
    const parsed: Partial<Saved> = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") as Partial<Saved>;
    return { selectedId: parsed.selectedId ?? "", overrides: parsed.overrides ?? {} };
  } catch {
    return { selectedId: "", overrides: {} };
  }
}

class MachineStore {
  profiles: readonly MachineProfile[] = $state.raw([]);
  selectedId: string = $state("");
  private overrides: Readonly<Record<string, ProfileOverride>> = $state.raw({});

  profile: MachineProfile | null = $derived.by((): MachineProfile | null => {
    const base: MachineProfile | undefined = this.profiles.find(
      (item: MachineProfile): boolean => item.id === this.selectedId,
    );
    return base ? { ...base, ...this.overrides[base.id] } : null;
  });

  async load(): Promise<void> {
    const saved: Saved = readSaved();
    this.profiles = await listMachineProfiles();
    this.overrides = saved.overrides;
    this.selectedId = this.profiles.some((item: MachineProfile): boolean => item.id === saved.selectedId)
      ? saved.selectedId
      : (this.profiles[0]?.id ?? "");
  }

  select(id: string): void {
    this.selectedId = id;
    this.persist();
  }

  update(patch: ProfileOverride): void {
    this.overrides = {
      ...this.overrides,
      [this.selectedId]: { ...this.overrides[this.selectedId], ...patch },
    };
    this.persist();
  }

  private persist(): void {
    const saved: Saved = { selectedId: this.selectedId, overrides: this.overrides };
    localStorage.setItem(STORAGE_KEY, JSON.stringify(saved));
  }
}

export const machine: MachineStore = new MachineStore();
