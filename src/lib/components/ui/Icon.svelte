<script lang="ts" module>
  // 24x24 stroke icons.
  const PATHS: Readonly<Record<string, string>> = {
    select: "M5 3l14 8-6 1.6L9.5 19z",
    move: "M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3",
    rotate: "M20 11a8 8 0 1 0-2.3 6.3M20 4v7h-7",
    scale: "M14 4h6v6M20 4l-7 7M4 4h7M4 4v16h16v-7M4 14h6v6",
    undo: "M9 7L4 12l5 5M4 12h10a6 6 0 0 1 6 6",
    redo: "M15 7l5 5-5 5M20 12H10a6 6 0 0 0-6 6",
    text: "M5 6V4h14v2M12 4v16M9 20h6",
    shapes: "M4 4h8v8H4zM16.5 21a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9z",
    rectangle: "M4 6h16v12H4z",
    rounded: "M8 6h8a4 4 0 0 1 4 4v4a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4v-4a4 4 0 0 1 4-4z",
    circle: "M12 20a8 8 0 1 0 0-16 8 8 0 0 0 0 16z",
    polygon: "M12 3l8 4.5v9L12 21l-8-4.5v-9z",
    star: "M12 3l2.6 5.8 6.4.6-4.8 4.2 1.4 6.3L12 16.6l-5.6 3.3 1.4-6.3L3 9.4l6.4-.6z",
    line: "M5 19L19 5",
    grid: "M4 4h16v16H4zM4 9.3h16M4 14.6h16M9.3 4v16M14.6 4v16",
    new: "M7 3h7l5 5v13H7zM14 3v5h5",
    open: "M3 6h6l2 3h10v10H3z",
    save: "M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6",
    import: "M12 3v12M7 10l5 5 5-5M4 20h16",
    export: "M12 15V3M7 8l5-5 5 5M4 20h16",
    help: "M9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 1-1 1.7M12 17h.01M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z",
    plus: "M12 5v14M5 12h14",
    minus: "M5 12h14",
    fit: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5",
    refresh: "M20 12a8 8 0 1 1-2.3-5.6M20 3v5h-5",
    trash: "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13",
    close: "M6 6l12 12M18 6L6 18",
    eye: "M2 12s3.6-6 10-6 10 6 10 6-3.6 6-10 6S2 12 2 12zM12 14.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z",
    hidden: "M4 4l16 16M9.5 6.4A10 10 0 0 1 12 6c6.4 0 10 6 10 6a17 17 0 0 1-3 3.5M6 8a17 17 0 0 0-4 4s3.6 6 10 6a10 10 0 0 0 3.2-.5",
    chevron: "M8 10l4 4 4-4",
    warning: "M12 4l9 16H3zM12 10v4M12 17h.01",
    play: "M7 4l13 8-13 8z",
    pause: "M8 5v14M16 5v14",
    stop: "M6 6h12v12H6z",
    up: "M12 19V5M6 11l6-6 6 6",
    down: "M12 5v14M6 13l6 6 6-6",
    left: "M19 12H5M11 6l-6 6 6 6",
    right: "M5 12h14M13 6l6 6-6 6",
    target: "M12 19a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM12 2v5M12 17v5M2 12h5M17 12h5",
    snap: "M6 4v8a6 6 0 0 0 12 0V4h-4v8a2 2 0 0 1-4 0V4zM6 8h4M14 8h4",
    mirrorX: "M12 3v18M8 7l-5 5 5 5zM16 7l5 5-5 5z",
    mirrorY: "M3 12h18M7 8l5-5 5 5zM7 16l5 5 5-5z",
    alignLeft: "M4 3v18M8 7h12v3H8zM8 14h7v3H8z",
    alignCenterX: "M12 3v4M12 10v4M12 17v4M5 7h14v3H5zM8 14h8v3H8z",
    alignRight: "M20 3v18M4 7h12v3H4zM9 14h7v3H9z",
    alignTop: "M3 4h18M7 8h3v12H7zM14 8h3v7h-3z",
    alignCenterY: "M3 12h4M10 12h4M17 12h4M7 5h3v14H7zM14 8h3v8h-3z",
    alignBottom: "M3 20h18M7 4h3v12H7zM14 9h3v7h-3z",
  };
</script>

<script lang="ts">
  interface Props {
    name: string;
    size?: number;
  }

  const { name, size = 16 }: Props = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  <path d={PATHS[name]} />
</svg>

<style>
  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
    vertical-align: middle;
  }
</style>
