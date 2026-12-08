// The only module that talks to Tauri, so every IPC call is typed in one place.
import { invoke } from "@tauri-apps/api/core";
import { listen, type Event, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview, type DragDropEvent } from "@tauri-apps/api/webview";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { DeviceAction, DeviceEvent, PortInfo } from "$lib/types/device";
import type { ImportedObject } from "$lib/types/geometry";
import type { JobPreview, JobRequest } from "$lib/types/job";
import type { MachineProfile } from "$lib/types/machine";

const IMPORT_EXTENSIONS: string[] = ["svg", "png", "jpg", "jpeg", "bmp", "gif", "webp"];

export function listMachineProfiles(): Promise<MachineProfile[]> {
  return invoke<MachineProfile[]>("list_machine_profiles");
}

export function importFile(path: string): Promise<ImportedObject> {
  return invoke<ImportedObject>("import_file", { path });
}

export async function pickImportFiles(): Promise<string[]> {
  const selection: string[] | null = await open({
    multiple: true,
    filters: [{ name: "Artwork", extensions: IMPORT_EXTENSIONS }],
  });
  return selection ?? [];
}

export function onFilesDropped(handler: (paths: string[]) => void): Promise<UnlistenFn> {
  return getCurrentWebview().onDragDropEvent((event: { payload: DragDropEvent }): void => {
    if (event.payload.type === "drop") {
      handler(event.payload.paths);
    }
  });
}

export function previewJob(job: JobRequest): Promise<JobPreview> {
  return invoke<JobPreview>("preview_job", { job });
}

export function pickGcodeDestination(): Promise<string | null> {
  return save({
    defaultPath: "job.gcode",
    filters: [{ name: "G-code", extensions: ["gcode", "nc"] }],
  });
}

export function exportGcode(job: JobRequest, path: string): Promise<void> {
  return invoke<void>("export_gcode", { job, path });
}

export function listSerialPorts(): Promise<PortInfo[]> {
  return invoke<PortInfo[]>("list_serial_ports");
}

export function connectDevice(path: string, baudRate: number): Promise<void> {
  return invoke<void>("device_connect", { path, baudRate });
}

export function disconnectDevice(): Promise<void> {
  return invoke<void>("device_disconnect");
}

export function deviceAction(action: DeviceAction): Promise<void> {
  return invoke<void>("device_action", { action });
}

export function sendDeviceLine(line: string): Promise<void> {
  return invoke<void>("device_send", { line });
}

export function jogDevice(dx: number, dy: number, feed: number): Promise<void> {
  return invoke<void>("device_jog", { dx, dy, feed });
}

export function startDeviceJob(job: JobRequest): Promise<void> {
  return invoke<void>("device_start_job", { job });
}

export function frameDeviceJob(job: JobRequest, pointerPercent: number): Promise<void> {
  return invoke<void>("device_frame", { job, pointerPercent });
}

export function onDeviceEvent(handler: (event: DeviceEvent) => void): Promise<UnlistenFn> {
  return listen<DeviceEvent>("device", (event: Event<DeviceEvent>): void => handler(event.payload));
}
