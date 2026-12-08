export type NoticeLevel = "info" | "error";

export interface Notice {
  readonly level: NoticeLevel;
  readonly message: string;
}

const INFO_MS: number = 3500;

/** The message shown over the workspace. Errors stay until dismissed. */
class NoticeStore {
  current: Notice | null = $state.raw(null);
  private timer: ReturnType<typeof setTimeout> | undefined;

  info(message: string): void {
    this.set({ level: "info", message });
    this.timer = setTimeout((): void => this.clear(), INFO_MS);
  }

  error(message: string): void {
    this.set({ level: "error", message });
  }

  clear(): void {
    this.set(null);
  }

  private set(notice: Notice | null): void {
    clearTimeout(this.timer);
    this.current = notice;
  }
}

export const notices: NoticeStore = new NoticeStore();
