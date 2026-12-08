<script lang="ts">
  import type { Snippet } from "svelte";
  import { onMount } from "svelte";
  import { device } from "$lib/stores/device.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    title: string;
    width?: number;
    children: Snippet;
    actions?: Snippet;
  }

  const { title, width = 380, children, actions }: Props = $props();
  let element: HTMLDialogElement;

  onMount((): (() => void) => {
    element.showModal();
    return (): void => element.close();
  });
</script>

<dialog
  bind:this={element}
  style:width="{width}px"
  aria-label={title}
  oncancel={(event: Event): void => {
    event.preventDefault();
    dialogs.close();
  }}
>
  <header>
    <h1>{title}</h1>
    <!-- A dialog must never put the stop button out of reach. -->
    {#if device.jobActive}
      <button class="stop" onclick={(): Promise<void> => device.act("stop")}><Icon name="stop" /> STOP</button>
    {/if}
    <button class="icon" aria-label="Close" onclick={(): void => dialogs.close()}><Icon name="close" /></button>
  </header>
  <div class="body">{@render children()}</div>
  {#if actions}
    <footer>{@render actions()}</footer>
  {/if}
</dialog>

<style>
  dialog {
    max-width: calc(100vw - 48px);
    padding: 0;
    color: var(--text);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.55);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 10px 10px 16px;
    border-bottom: 1px solid var(--border);
  }
  .stop {
    margin-left: auto;
    margin-right: 8px;
    background: #c62828;
    border-color: #ff6b60;
    font-weight: 700;
  }
  h1 {
    margin: 0;
    font-size: 13px;
  }
  .body {
    padding: 14px 16px;
    max-height: 70vh;
    overflow-y: auto;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px 16px 14px;
  }
</style>
