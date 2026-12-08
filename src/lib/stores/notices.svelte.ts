export type NoticeLevel = "info" | "error";

export interface Notice {
  readonly level: NoticeLevel;
  readonly message: string;
}

/** The one-line message shown in the status bar. */
class NoticeStore {
  current: Notice | null = $state.raw(null);

  info(message: string): void {
    this.current = { level: "info", message };
  }

  error(message: string): void {
    this.current = { level: "error", message };
  }

  clear(): void {
    this.current = null;
  }
}

export const notices: NoticeStore = new NoticeStore();
