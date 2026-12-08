// Which dialog is open. At most one at a time.

export interface Choice {
  readonly id: string;
  readonly label: string;
  readonly style?: "primary" | "danger";
}

export interface Question {
  readonly title: string;
  readonly message: string;
  readonly choices: readonly Choice[];
}

export type Dialog =
  | { readonly kind: "question"; readonly question: Question; readonly answer: (id: string | null) => void }
  | { readonly kind: "text"; readonly objectId: string | null }
  | { readonly kind: "trace"; readonly objectId: string }
  | { readonly kind: "testGrid" }
  | { readonly kind: "shortcuts" }
  | { readonly kind: "wifi" }
  | { readonly kind: "gcode"; readonly path: string };

class DialogStore {
  current: Dialog | null = $state.raw(null);

  show(dialog: Exclude<Dialog, { kind: "question" }>): void {
    this.close();
    this.current = dialog;
  }

  close(): void {
    const open: Dialog | null = this.current;
    this.current = null;
    if (open?.kind === "question") {
      open.answer(null);
    }
  }

  /** Resolves with the chosen id, or null if dismissed. */
  ask(question: Question): Promise<string | null> {
    this.close();
    return new Promise((resolve: (id: string | null) => void): void => {
      this.current = {
        kind: "question",
        question,
        answer: (id: string | null): void => {
          this.current = null;
          resolve(id);
        },
      };
    });
  }
}

export const dialogs: DialogStore = new DialogStore();
