// Mirrors src-tauri/src/device and src-tauri/src/commands/device.rs.

export interface PortInfo {
  readonly path: string;
  readonly description: string;
  readonly usbVendorId: number | null;
}

export interface Position {
  readonly x: number;
  readonly y: number;
}

export type JobState = "running" | "paused" | "done" | "stopped" | "failed";

export type DeviceEvent =
  | { readonly type: "status"; readonly state: string; readonly position: Position | null }
  | { readonly type: "machineName"; readonly name: string }
  | { readonly type: "setting"; readonly id: number; readonly value: number }
  | { readonly type: "log"; readonly outgoing: boolean; readonly text: string }
  | {
      readonly type: "job";
      readonly state: JobState;
      readonly done: number;
      readonly total: number;
      readonly message: string | null;
    }
  | { readonly type: "homed"; readonly homed: boolean }
  | { readonly type: "disconnected"; readonly reason: string | null };

export type DeviceAction =
  | "home"
  | "unlock"
  | "setOrigin"
  | "clearOrigin"
  | "goToOrigin"
  | "enableLaserMode"
  | "pause"
  | "resume"
  | "stop"
  | "jogCancel";

export type ConnectionKind = "serial" | "network";
