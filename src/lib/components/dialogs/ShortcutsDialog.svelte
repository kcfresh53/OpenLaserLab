<script lang="ts">
  import Modal from "$lib/components/ui/Modal.svelte";

  type Row = readonly [string, string];

  const groups: readonly { readonly title: string; readonly rows: readonly Row[] }[] = [
    {
      title: "Tools",
      rows: [
        ["V", "Select"],
        ["M or G", "Move"],
        ["R", "Rotate"],
        ["S", "Scale"],
        ["T", "Add text"],
      ],
    },
    {
      title: "While dragging",
      rows: [
        ["Shift", "One axis, 15° steps, or toggle proportions"],
        ["Option", "Scale from the centre"],
        ["⌘", "Ignore snapping"],
        ["Esc", "Cancel"],
      ],
    },
    {
      title: "Editing",
      rows: [
        ["⌘Z / ⇧⌘Z", "Undo / redo"],
        ["⌘C ⌘X ⌘V", "Copy, cut, paste"],
        ["⌘D", "Duplicate"],
        ["⌘A", "Select all"],
        ["Delete", "Remove"],
        ["Arrows", "Nudge 1 mm (Shift 10, Option 0.1)"],
        ["Double-click", "Edit text"],
        ["Right-click", "Object menu"],
      ],
    },
    {
      title: "View and files",
      rows: [
        ["Scroll", "Pan"],
        ["⌘ + scroll or pinch", "Zoom"],
        ["Space + drag", "Pan"],
        ["F", "Fit the bed"],
        ["⌘N ⌘O ⌘S ⇧⌘S", "New, open, save, save as"],
        ["⌘I", "Import artwork"],
        ["⌘E", "Export G-code"],
        ["?", "This list"],
      ],
    },
  ];
</script>

<Modal title="Keyboard and mouse" width={640}>
  <div class="groups">
    {#each groups as group (group.title)}
      <section>
        <h3>{group.title}</h3>
        <dl>
          {#each group.rows as [keys, action] (keys)}
            <dt><kbd>{keys}</kbd></dt>
            <dd>{action}</dd>
          {/each}
        </dl>
      </section>
    {/each}
  </div>
</Modal>

<style>
  .groups {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px 24px;
  }
  h3 {
    margin: 4px 0 8px;
    font-size: 12px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 5px 10px;
    margin: 0;
  }
  dd {
    margin: 0;
    color: var(--text-muted);
  }
  kbd {
    font: 11px ui-monospace, monospace;
    padding: 1px 5px;
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 4px;
    white-space: nowrap;
  }
</style>
