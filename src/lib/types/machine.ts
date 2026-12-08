// Mirrors src-tauri/src/machine/mod.rs.

export interface MachineProfile {
  readonly id: string;
  readonly name: string;
  readonly bedWidthMm: number;
  readonly bedHeightMm: number;
  readonly baudRate: number;
  readonly maxFeedMmPerMin: number;
  readonly maxSpindleValue: number;
  readonly airAssist: boolean;
  /** Name the board reports in `$I`, if known. */
  readonly reportedName: string | null;
}

/** The profile fields a user may change. */
export type ProfileOverride = Partial<
  Pick<MachineProfile, "bedWidthMm" | "bedHeightMm" | "maxFeedMmPerMin" | "airAssist">
>;
