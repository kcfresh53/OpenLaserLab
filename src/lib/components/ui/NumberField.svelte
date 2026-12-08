<script lang="ts">
  interface Props {
    label: string;
    value: number;
    unit?: string;
    min?: number;
    max?: number;
    step?: number;
    onchange: (value: number) => void;
  }

  const { label, value, unit = "", min, max, step = 1, onchange }: Props = $props();

  function commit(event: Event & { currentTarget: HTMLInputElement }): void {
    const input: HTMLInputElement = event.currentTarget;
    const parsed: number = input.valueAsNumber;
    if (Number.isFinite(parsed)) {
      const clamped: number = Math.min(max ?? parsed, Math.max(min ?? parsed, parsed));
      onchange(clamped);
      input.value = format(clamped);
    } else {
      input.value = format(value);
    }
  }

  function format(number: number): string {
    return String(Math.round(number * 1000) / 1000);
  }
</script>

<label class="field">
  <span>{label}</span>
  <input type="number" value={format(value)} {min} {max} {step} onchange={commit} />
  <em>{unit}</em>
</label>

<style>
  em {
    font-style: normal;
    color: var(--text-muted);
  }
</style>
