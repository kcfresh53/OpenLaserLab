// The only module that talks to Tauri, so every IPC call is typed in one place.
import { invoke } from "@tauri-apps/api/core";
import { listen, type Event, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview, type DragDropEvent } from "@tauri-apps/api/webview";
import { getCurrentWindow, type CloseRequestedEvent } from "@tauri-apps/api/window";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { DeviceAction, DeviceEvent, PortInfo } from "$lib/types/device";
import type { ImportedObject, VectorGeometry } from "$lib/types/geometry";
import type { JobPreview, JobRequest } from "$lib/types/job";
import type { MachineProfile } from "$lib/types/machine";
import type { TextSpec } from "$lib/types/project";

const IMPORT_EXTENSIONS: string[] = ["svg", "dxf", "png", "jpg", "jpeg", "bmp", "gif", "webp"];
export const PROJECT_EXTENSION: string = "olp";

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

export function renderText(spec: TextSpec): Promise<ImportedObject> {
  return invoke<ImportedObject>("render_text", { spec });
}

export function listFonts(): Promise<string[]> {
  return invoke<string[]>("list_fonts");
}

export function traceImage(
  dataUrl: string,
  threshold: number,
  invert: boolean,
  widthMm: number,
  heightMm: number,
): Promise<VectorGeometry> {
  return invoke<VectorGeometry>("trace_image", { dataUrl, threshold, invert, widthMm, heightMm });
}

export function pickProjectToOpen(): Promise<string | null> {
  return open({ filters: [{ name: "OpenLaserLab project", extensions: [PROJECT_EXTENSION] }] });
}

export function pickProjectDestination(defaultPath: string): Promise<string | null> {
  return save({ defaultPath, filters: [{ name: "OpenLaserLab project", extensions: [PROJECT_EXTENSION] }] });
}

export function saveProject(path: string, contents: string): Promise<void> {
  return invoke<void>("save_project", { path, contents });
}

export function loadProject(path: string): Promise<string> {
  return invoke<string>("load_project", { path });
}

export function saveRecovery(contents: string | null): Promise<void> {
  return invoke<void>("save_recovery", { contents });
}

export function loadRecovery(): Promise<string | null> {
  return invoke<string | null>("load_recovery");
}

export function setWindowTitle(title: string): Promise<void> {
  return getCurrentWindow().setTitle(title);
}

/** `mayClose` is asked before the window closes. */
export function onCloseRequested(mayClose: () => Promise<boolean>): Promise<UnlistenFn> {
  return getCurrentWindow().onCloseRequested(async (event: CloseRequestedEvent): Promise<void> => {
    if (!(await mayClose())) {
      event.preventDefault();
    }
  });
}

export function pickGcodeFile(): Promise<string | null> {
  return open({ filters: [{ name: "G-code", extensions: ["gcode", "nc", "gc", "ngc"] }] });
}

export function previewFile(path: string, profile: MachineProfile): Promise<JobPreview> {
  return invoke<JobPreview>("preview_file", { path, profile });
}

export function runDeviceFile(path: string): Promise<void> {
  return invoke<void>("device_run_file", { path });
}

export function connectNetworkDevice(host: string): Promise<void> {
  return invoke<void>("device_connect_network", { host });
}

export function setupDeviceWifi(ssid: string, password: string): Promise<void> {
  return invoke<void>("device_setup_wifi", { ssid, password });
}

export function onMenu(handler: (id: string) => void): Promise<UnlistenFn> {
  return listen<string>("menu", (event: Event<string>): void => handler(event.payload));
}
