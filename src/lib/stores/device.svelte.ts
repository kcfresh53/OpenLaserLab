import {
  connectDevice,
  deviceAction,
  disconnectDevice,
  frameDeviceJob,
  jogDevice,
  listSerialPorts,
  sendDeviceLine,
  startDeviceJob,
} from "$lib/api/backend";
import type { DeviceAction, DeviceEvent, JobState, PortInfo, Position } from "$lib/types/device";
import type { JobRequest } from "$lib/types/job";
import type { MachineProfile } from "$lib/types/machine";
import { buildJobRequest } from "./job.svelte";
import { machine } from "./machine.svelte";
import { notices } from "./notices.svelte";

/** WCH, maker of the CH340 serial chip in these engravers. */
const WCH_VENDOR_ID: number = 0x1a86;
const LOG_LIMIT: number = 300;

export interface LogEntry {
  readonly id: number;
  readonly outgoing: boolean;
  readonly text: string;
}

export interface JobProgress {
  readonly state: JobState;
  readonly done: number;
  readonly total: number;
  readonly message: string | null;
}

class DeviceStore {
  ports: readonly PortInfo[] = $state.raw([]);
  portPath: string = $state("");
  connected: boolean = $state(false);
  connecting: boolean = $state(false);
  status: string = $state("");
  position: Position | null = $state.raw(null);
  settings: Readonly<Record<number, number>> = $state.raw({});
  reportedName: string | null = $state(null);
  homed: boolean = $state(false);
  progress: JobProgress | null = $state.raw(null);
  log: readonly LogEntry[] = $state.raw([]);
  private nextLogId: number = 0;

  jobActive: boolean = $derived(this.progress?.state === "running" || this.progress?.state === "paused");

  async refreshPorts(): Promise<void> {
    await this.attempt(async (): Promise<void> => {
      this.ports = await listSerialPorts();
      if (!this.ports.some((port: PortInfo): boolean => port.path === this.portPath)) {
        const likely: PortInfo | undefined = this.ports.find(
          (port: PortInfo): boolean => port.usbVendorId === WCH_VENDOR_ID,
        );
        this.portPath = (likely ?? this.ports[0])?.path ?? "";
      }
    });
  }

  async connect(): Promise<void> {
    const profile: MachineProfile | null = machine.profile;
    if (!profile || !this.portPath) {
      return;
    }
    this.reset();
    this.connecting = true;
    await this.attempt(async (): Promise<void> => {
      await connectDevice(this.portPath, profile.baudRate);
      this.connected = true;
    });
    this.connecting = false;
  }

  async disconnect(): Promise<void> {
    await this.attempt(disconnectDevice);
  }

  act(action: DeviceAction): Promise<void> {
    return this.attempt((): Promise<void> => deviceAction(action));
  }

  send(line: string): Promise<void> {
    return this.attempt((): Promise<void> => sendDeviceLine(line));
  }

  jog(dx: number, dy: number, feed: number): Promise<void> {
    return this.attempt((): Promise<void> => jogDevice(dx, dy, feed));
  }

  start(): Promise<void> {
    return this.withJob(startDeviceJob);
  }

  frame(pointerPercent: number): Promise<void> {
    return this.withJob((request: JobRequest): Promise<void> => frameDeviceJob(request, pointerPercent));
  }

  private async withJob(run: (request: JobRequest) => Promise<void>): Promise<void> {
    const request: JobRequest | null = buildJobRequest();
    if (request) {
      await this.attempt((): Promise<void> => run(request));
    }
  }

  private async attempt(task: () => Promise<void>): Promise<void> {
    try {
      await task();
    } catch (error: unknown) {
      notices.error(String(error));
    }
  }

  private reset(): void {
    this.status = "";
    this.position = null;
    this.settings = {};
    this.reportedName = null;
    this.homed = false;
    this.progress = null;
  }

  handle(event: DeviceEvent): void {
    switch (event.type) {
      case "status":
        this.status = event.state;
        this.position = event.position;
        break;
      case "setting":
        this.settings = { ...this.settings, [event.id]: event.value };
        break;
      case "machineName":
        this.reportedName = event.name;
        break;
      case "homed":
        this.homed = event.homed;
        break;
      case "job":
        this.progress = event;
        if (event.state === "failed") {
          notices.error(`Job failed: ${event.message ?? "unknown error"}`);
        }
        break;
      case "log":
        this.nextLogId += 1;
        this.log = [
          ...this.log.slice(1 - LOG_LIMIT),
          { id: this.nextLogId, outgoing: event.outgoing, text: event.text },
        ];
        break;
      case "disconnected":
        this.connected = false;
        this.status = "";
        this.position = null;
        this.homed = false;
        if (event.reason) {
          notices.error(`Connection lost: ${event.reason}`);
        }
        break;
    }
  }
}

export const device: DeviceStore = new DeviceStore();
