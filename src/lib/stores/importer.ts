import { importFile, pickImportFiles, PROJECT_EXTENSION } from "$lib/api/backend";
import type { ImportedObject } from "$lib/types/geometry";
import type { MachineProfile } from "$lib/types/machine";
import { fileName, openPath, settleChanges } from "./files.svelte";
import { machine } from "./machine.svelte";
import { notices } from "./notices.svelte";
import { project } from "./project.svelte";
import { ui } from "./ui.svelte";

export async function importPaths(paths: readonly string[]): Promise<void> {
  const saved: string | undefined = paths.find((path: string): boolean =>
    path.toLowerCase().endsWith(`.${PROJECT_EXTENSION}`),
  );
  if (saved) {
    if (await settleChanges()) {
      await openPath(saved);
    }
    return;
  }
  const profile: MachineProfile | null = machine.profile;
  if (!profile || paths.length === 0) {
    return;
  }
  const problems: string[] = [];
  let imported: number = 0;
  for (const path of paths) {
    try {
      const result: ImportedObject = await importFile(path);
      project.addImported(result, profile);
      problems.push(...result.warnings.map((warning: string): string => `${result.name}: ${warning}`));
      imported += 1;
    } catch (error: unknown) {
      problems.push(`${fileName(path)}: ${String(error)}`);
    }
  }
  if (imported > 0) {
    ui.view = "prepare";
  }
  if (problems.length > 0) {
    notices.error(problems.join("  •  "));
  } else {
    notices.info(`Imported ${imported} file${imported === 1 ? "" : "s"}`);
  }
}

export async function importFromDialog(): Promise<void> {
  try {
    await importPaths(await pickImportFiles());
  } catch (error: unknown) {
    notices.error(String(error));
  }
}
