<script lang="ts">
  // Small stroke icon set (24×24 grid), resolved by name.
  let { name, size = 16, stroke = 2 }: { name: string; size?: number; stroke?: number } = $props();

  const paths: Record<string, string> = {
    volume: "M11 5 6 9H2v6h4l5 4V5z M15.5 8.5a5 5 0 0 1 0 7 M19 5a10 10 0 0 1 0 14",
    sun: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8z M12 2v2 M12 20v2 M4.9 4.9l1.4 1.4 M17.7 17.7l1.4 1.4 M2 12h2 M20 12h2 M4.9 19.1l1.4-1.4 M17.7 6.3l1.4-1.4",
    bulb: "M9 18h6 M10 22h4 M12 2a7 7 0 0 0-4 12.7c.6.5 1 1.3 1 2.1V17h6v-.2c0-.8.4-1.6 1-2.1A7 7 0 0 0 12 2z",
    fan: "M12 12c-3-1.5-4-4.5-2.5-7.5C11 2 15 3 15 6c0 2-1.5 4-3 6z M12 12c1.5 3 4.5 4 7.5 2.5C22 13 21 9 18 9c-2 0-4 1.5-6 3z M12 12c-1.5 3-4.5 4-7.5 2.5C2 13 3 9 6 9c2 0 4 1.5 6 3z M12 12h.01",
    plus: "M12 5v14 M5 12h14",
    trash: "M3 6h18 M8 6V4h8v2 M19 6l-1 14H6L5 6",
    pencil: "M17 3a2.8 2.8 0 0 1 4 4L7.5 20.5 2 22l1.5-5.5z",
    warning: "M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z M12 9v4 M12 17h.01",
    usb: "M12 2v14 M8 6l4-4 4 4 M7 11v2a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-2 M12 16v2 M10 20a2 2 0 1 0 4 0 2 2 0 0 0-4 0",
    knob: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z M12 7v5",
    chevron: "M6 9l6 6 6-6",
    minus: "M5 12h14",
  };
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={paths[name] ?? paths.knob} />
</svg>
