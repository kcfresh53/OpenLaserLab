<script lang="ts">
  import { dialogs, type Dialog } from "$lib/stores/dialogs.svelte";
  import GcodeDialog from "./GcodeDialog.svelte";
  import QuestionDialog from "./QuestionDialog.svelte";
  import ShortcutsDialog from "./ShortcutsDialog.svelte";
  import TestGridDialog from "./TestGridDialog.svelte";
  import TextDialog from "./TextDialog.svelte";
  import TraceDialog from "./TraceDialog.svelte";
  import WifiDialog from "./WifiDialog.svelte";

  const dialog: Dialog | null = $derived(dialogs.current);
</script>

{#if dialog?.kind === "question"}
  <QuestionDialog question={dialog.question} answer={dialog.answer} />
{:else if dialog?.kind === "text"}
  <TextDialog objectId={dialog.objectId} />
{:else if dialog?.kind === "trace"}
  <TraceDialog objectId={dialog.objectId} />
{:else if dialog?.kind === "testGrid"}
  <TestGridDialog />
{:else if dialog?.kind === "shortcuts"}
  <ShortcutsDialog />
{:else if dialog?.kind === "wifi"}
  <WifiDialog />
{:else if dialog?.kind === "gcode"}
  <GcodeDialog path={dialog.path} />
{/if}
