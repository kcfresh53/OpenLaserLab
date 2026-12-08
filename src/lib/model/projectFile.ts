// The .olp project format: plain JSON, with images embedded.
import { DEFAULT_OPERATIONS } from "$lib/stores/operations";
import type { Operation, SceneObject } from "$lib/types/project";

const FORMAT: string = "openlaserlab";
const VERSION: number = 1;

export interface ProjectContents {
  readonly machineId: string;
  readonly operations: readonly Operation[];
  readonly objects: readonly SceneObject[];
}

interface ProjectFile extends ProjectContents {
  readonly format: string;
  readonly version: number;
}

export function serializeProject(contents: ProjectContents): string {
  const file: ProjectFile = { format: FORMAT, version: VERSION, ...contents };
  return JSON.stringify(file);
}

function isObject(value: unknown): value is SceneObject {
  const item: Partial<SceneObject> = (value ?? {}) as Partial<SceneObject>;
  return (
    typeof item.id === "string" &&
    [item.x, item.y, item.widthMm, item.heightMm, item.baseWidthMm, item.baseHeightMm].every(
      (number: number | undefined): boolean => Number.isFinite(number),
    ) &&
    (item.geometry?.kind === "vector" || item.geometry?.kind === "raster")
  );
}

/** Throws with a readable message if the text is not a usable project. */
export function parseProject(text: string): ProjectContents {
  let file: Partial<ProjectFile>;
  try {
    file = JSON.parse(text) as Partial<ProjectFile>;
  } catch {
    throw new Error("The file is not an OpenLaserLab project.");
  }
  if (file.format !== FORMAT || !Array.isArray(file.objects) || !Array.isArray(file.operations)) {
    throw new Error("The file is not an OpenLaserLab project.");
  }
  if ((file.version ?? 0) > VERSION) {
    throw new Error("This project was saved by a newer version of OpenLaserLab.");
  }
  if (!file.objects.every(isObject)) {
    throw new Error("The project file is damaged.");
  }
  // Fields added later fall back to their defaults.
  const operations: Operation[] = file.operations.map((saved: Operation): Operation => {
    const base: Operation =
      DEFAULT_OPERATIONS.find((item: Operation): boolean => item.id === saved.id) ?? DEFAULT_OPERATIONS[0];
    return { ...base, ...saved };
  });
  return {
    machineId: file.machineId ?? "",
    operations: operations.length > 0 ? operations : DEFAULT_OPERATIONS,
    objects: file.objects.map(
      (saved: SceneObject): SceneObject => ({
        ...saved,
        mirrorX: saved.mirrorX ?? false,
        mirrorY: saved.mirrorY ?? false,
        settingsOverride: saved.settingsOverride ?? null,
        text: saved.text ?? null,
      }),
    ),
  };
}
