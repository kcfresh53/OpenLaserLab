<script lang="ts">
  import { onMount } from "svelte";
  import { listFonts } from "$lib/api/backend";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberField from "$lib/components/ui/NumberField.svelte";
  import { applyText } from "$lib/stores/create";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { project } from "$lib/stores/project.svelte";
  import type { SceneObject, TextSpec } from "$lib/types/project";

  interface Props {
    objectId: string | null;
  }

  const { objectId }: Props = $props();

  const initial: TextSpec = $derived(
    project.objects.find((item: SceneObject): boolean => item.id === objectId)?.text ?? {
      text: "",
      fontFamily: "Helvetica",
      sizeMm: 8,
      bold: false,
      italic: false,
    },
  );

  let spec: TextSpec = $state({ text: "", fontFamily: "Helvetica", sizeMm: 8, bold: false, italic: false });
  let fonts: readonly string[] = $state.raw([]);
  let error: string = $state("");
  let busy: boolean = $state(false);
  let input: HTMLTextAreaElement;

  onMount((): void => {
    spec = { ...initial };
    input.focus();
    listFonts()
      .then((names: string[]): void => {
        fonts = names;
      })
      .catch((reason: unknown): void => {
        error = String(reason);
      });
  });

  async function submit(): Promise<void> {
    if (!spec.text.trim() || busy) {
      return;
    }
    busy = true;
    try {
      await applyText($state.snapshot(spec), objectId);
      dialogs.close();
    } catch (reason: unknown) {
      error = String(reason);
    }
    busy = false;
  }
</script>

<Modal title={objectId ? "Edit text" : "Add text"}>
  <textarea
    bind:this={input}
    rows="3"
    placeholder="Type your text"
    value={spec.text}
    oninput={(event: Event & { currentTarget: HTMLTextAreaElement }): void => {
      spec = { ...spec, text: event.currentTarget.value };
    }}
    onkeydown={(event: KeyboardEvent): void => {
      if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
        void submit();
      }
    }}
  ></textarea>
  <label class="field">
    <span>Font</span>
    <select
      value={spec.fontFamily}
      onchange={(event: Event & { currentTarget: HTMLSelectElement }): void => {
        spec = { ...spec, fontFamily: event.currentTarget.value };
      }}
    >
      {#if !fonts.includes(spec.fontFamily)}<option>{spec.fontFamily}</option>{/if}
      {#each fonts as font (font)}
        <option>{font}</option>
      {/each}
    </select>
  </label>
  <NumberField
    label="Size"
    unit="mm"
    min={1}
    max={500}
    value={spec.sizeMm}
    onchange={(sizeMm: number): void => {
      spec = { ...spec, sizeMm };
    }}
  />
  <div class="styles">
    <label>
      <input type="checkbox" checked={spec.bold} onchange={(): void => void (spec = { ...spec, bold: !spec.bold })} />
      Bold
    </label>
    <label>
      <input
        type="checkbox"
        checked={spec.italic}
        onchange={(): void => void (spec = { ...spec, italic: !spec.italic })}
      />
      Italic
    </label>
  </div>
  <p class="sample" style:font-family={spec.fontFamily} class:bold={spec.bold} class:italic={spec.italic}>
    {spec.text || "Preview"}
  </p>
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet actions()}
    <button onclick={(): void => dialogs.close()}>Cancel</button>
    <button class="primary" disabled={!spec.text.trim() || busy} onclick={submit} title="⌘Return">
      {objectId ? "Update" : "Add"}
    </button>
  {/snippet}
</Modal>

<style>
  textarea {
    box-sizing: border-box;
    width: 100%;
    margin-bottom: 10px;
    resize: vertical;
  }
  .styles {
    display: flex;
    gap: 16px;
    margin: 4px 0 10px;
  }
  .sample {
    margin: 0;
    padding: 10px;
    min-height: 28px;
    overflow: hidden;
    font-size: 24px;
    text-align: center;
    white-space: pre;
    background: var(--canvas);
    border-radius: 6px;
  }
  .bold {
    font-weight: bold;
  }
  .italic {
    font-style: italic;
  }
  .error {
    color: var(--danger);
  }
</style>
