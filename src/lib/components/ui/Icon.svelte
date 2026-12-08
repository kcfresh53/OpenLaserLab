<script lang="ts" module>
  // Material Symbols (Apache 2.0). Only the icons imported here end up in the app.
  import add from "@material-symbols/svg-400/outlined/add.svg?raw";
  import alignBottom from "@material-symbols/svg-400/outlined/align_vertical_bottom.svg?raw";
  import alignCenterX from "@material-symbols/svg-400/outlined/align_horizontal_center.svg?raw";
  import alignCenterY from "@material-symbols/svg-400/outlined/align_vertical_center.svg?raw";
  import alignLeft from "@material-symbols/svg-400/outlined/align_horizontal_left.svg?raw";
  import alignRight from "@material-symbols/svg-400/outlined/align_horizontal_right.svg?raw";
  import alignTop from "@material-symbols/svg-400/outlined/align_vertical_top.svg?raw";
  import chevron from "@material-symbols/svg-400/outlined/keyboard_arrow_down.svg?raw";
  import circle from "@material-symbols/svg-400/outlined/circle.svg?raw";
  import close from "@material-symbols/svg-400/outlined/close.svg?raw";
  import down from "@material-symbols/svg-400/outlined/arrow_downward.svg?raw";
  import exportFile from "@material-symbols/svg-400/outlined/file_export.svg?raw";
  import eye from "@material-symbols/svg-400/outlined/visibility.svg?raw";
  import fit from "@material-symbols/svg-400/outlined/fit_screen.svg?raw";
  import grid from "@material-symbols/svg-400/outlined/grid_on.svg?raw";
  import help from "@material-symbols/svg-400/outlined/help.svg?raw";
  import hidden from "@material-symbols/svg-400/outlined/visibility_off.svg?raw";
  import importFile from "@material-symbols/svg-400/outlined/upload_file.svg?raw";
  import left from "@material-symbols/svg-400/outlined/arrow_back.svg?raw";
  import line from "@material-symbols/svg-400/outlined/diagonal_line.svg?raw";
  import minus from "@material-symbols/svg-400/outlined/remove.svg?raw";
  import mirror from "@material-symbols/svg-400/outlined/flip.svg?raw";
  import move from "@material-symbols/svg-400/outlined/drag_pan.svg?raw";
  import newFile from "@material-symbols/svg-400/outlined/note_add.svg?raw";
  import open from "@material-symbols/svg-400/outlined/folder_open.svg?raw";
  import pause from "@material-symbols/svg-400/outlined/pause.svg?raw";
  import play from "@material-symbols/svg-400/outlined/play_arrow.svg?raw";
  import polygon from "@material-symbols/svg-400/outlined/hexagon.svg?raw";
  import rectangle from "@material-symbols/svg-400/outlined/square.svg?raw";
  import redo from "@material-symbols/svg-400/outlined/redo.svg?raw";
  import refresh from "@material-symbols/svg-400/outlined/refresh.svg?raw";
  import right from "@material-symbols/svg-400/outlined/arrow_forward.svg?raw";
  import rotate from "@material-symbols/svg-400/outlined/rotate_right.svg?raw";
  import rounded from "@material-symbols/svg-400/outlined/crop_square.svg?raw";
  import save from "@material-symbols/svg-400/outlined/save.svg?raw";
  import scale from "@material-symbols/svg-400/outlined/open_in_full.svg?raw";
  import select from "@material-symbols/svg-400/outlined/arrow_selector_tool.svg?raw";
  import shapes from "@material-symbols/svg-400/outlined/shapes.svg?raw";
  import snap from "@material-symbols/svg-400/outlined/point_scan.svg?raw";
  import star from "@material-symbols/svg-400/outlined/star.svg?raw";
  import stop from "@material-symbols/svg-400/outlined/stop.svg?raw";
  import target from "@material-symbols/svg-400/outlined/my_location.svg?raw";
  import text from "@material-symbols/svg-400/outlined/title.svg?raw";
  import trash from "@material-symbols/svg-400/outlined/delete.svg?raw";
  import undo from "@material-symbols/svg-400/outlined/undo.svg?raw";
  import up from "@material-symbols/svg-400/outlined/arrow_upward.svg?raw";
  import warning from "@material-symbols/svg-400/outlined/warning.svg?raw";
  import wifi from "@material-symbols/svg-400/outlined/wifi.svg?raw";

  function pathOf(svg: string): string {
    return / d="([^"]+)"/.exec(svg)?.[1] ?? "";
  }

  const SOURCES: Readonly<Record<string, string>> = {
    alignBottom, alignCenterX, alignCenterY, alignLeft, alignRight, alignTop, chevron, circle, close,
    down, export: exportFile, eye, fit, grid, help, hidden, import: importFile, left, line, minus,
    mirrorX: mirror, mirrorY: mirror, move, new: newFile, open, pause, play, plus: add, polygon,
    rectangle, redo, refresh, right, rotate, rounded, save, scale, select, shapes, snap, star, stop,
    target, text, trash, undo, up, warning, wifi,
  };

  const PATHS: Readonly<Record<string, string>> = Object.fromEntries(
    Object.entries(SOURCES).map(([name, svg]: [string, string]): [string, string] => [name, pathOf(svg)]),
  );

  /** Icons that reuse a symbol turned a quarter turn. */
  const TURNED: readonly string[] = ["mirrorY"];
</script>

<script lang="ts">
  interface Props {
    name: string;
    size?: number;
  }

  const { name, size = 18 }: Props = $props();
</script>

<svg width={size} height={size} viewBox="0 -960 960 960" class:turned={TURNED.includes(name)} aria-hidden="true">
  <path d={PATHS[name]} />
</svg>

<style>
  svg {
    flex: none;
    fill: currentColor;
    vertical-align: middle;
  }
  .turned {
    transform: rotate(90deg);
  }
</style>
