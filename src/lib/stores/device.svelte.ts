import {
  connectDevice,
  connectNetworkDevice,
  deviceAction,
  disconnectDevice,
  frameDeviceJob,
  jogDevice,
  listSerialPorts,
  runDeviceFile,
  sendDeviceLine,
  setupDeviceWifi,
  startDeviceJob,
} from "$lib/api/backend";
import type { ConnectionKind, DeviceAction, DeviceEvent, JobState, PortInfo, Position } from "$lib/types/device";
import type { JobRequest } from "$lib/types/job";
import type { MachineProfile } from "$lib/types/machine";
import { buildJobRequest } from "./job.svelte";
import { machine } from "./machine.svelte";
import { notices } from "./notices.svelte";

/** WCH, maker of the CH340 serial chip in these engravers. */
const WCH_VENDOR_ID: number = 0x1a86;
const LOG_LIMIT: number = 300;
const STORAGE_KEY: string = "openlaserlab.connection";

interface Remembered {
  readonly kind: ConnectionKind;
  readonly portPath: string;
  readonly host: string;
}

function remembered(): Remembered {
  const fallback: Remembered = { kind: "serial", portPath: "", host: "" };
  try {
    return { ...fallback, ...(JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") as Partial<Remembered>) };
  } catch {
    return fallback;
  }
}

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
  kind: ConnectionKind = $state("serial");
  host: string = $state("");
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

  /** Restores the last way of connecting. */
  recall(): void {
    const last: Remembered = remembered();
    this.kind = last.kind;
    this.portPath = last.portPath;
    this.host = last.host;
  }

  private remember(): void {
    const last: Remembered = { kind: this.kind, portPath: this.portPath, host: this.host };
    localStorage.setItem(STORAGE_KEY, JSON.stringify(last));
  }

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
    const target: string = this.kind === "serial" ? this.portPath : this.host.trim();
    if (!profile || !target) {
      return;
    }
    this.reset();
    this.connecting = true;
    await this.attempt(async (): Promise<void> => {
      if (this.kind === "serial") {
        await connectDevice(target, profile.baudRate);
      } else {
        await connectNetworkDevice(target);
      }
      this.connected = true;
      this.remember();
    });
    this.connecting = false;
  }

  setupWifi(ssid: string, password: string): Promise<void> {
    return this.attempt((): Promise<void> => setupDeviceWifi(ssid, password));
  }

  runFile(path: string): Promise<void> {
    return this.attempt((): Promise<void> => runDeviceFile(path));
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
      case "log": {
        // The board reports its address after joining a network.
        const address: string | undefined = /\bIP=(\d{1,3}(?:\.\d{1,3}){3})\b/.exec(event.text)?.[1];
        if (address && address !== "0.0.0.0" && this.kind === "serial") {
          this.host = address;
          this.remember();
        }
        this.nextLogId += 1;
        this.log = [
          ...this.log.slice(1 - LOG_LIMIT),
          { id: this.nextLogId, outgoing: event.outgoing, text: event.text },
        ];
        break;
      }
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
