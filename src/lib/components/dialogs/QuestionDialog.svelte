<script lang="ts">
  import Modal from "$lib/components/ui/Modal.svelte";
  import type { Choice, Question } from "$lib/stores/dialogs.svelte";

  interface Props {
    question: Question;
    answer: (id: string) => void;
  }

  const { question, answer }: Props = $props();
</script>

<Modal title={question.title}>
  <p>{question.message}</p>
  {#snippet actions()}
    {#each question.choices as choice (choice.id)}
      <button class={(choice as Choice).style} onclick={(): void => answer(choice.id)}>{choice.label}</button>
    {/each}
  {/snippet}
</Modal>

<style>
  p {
    margin: 0;
    line-height: 1.5;
  }
</style>
