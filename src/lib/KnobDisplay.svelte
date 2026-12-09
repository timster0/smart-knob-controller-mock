<script lang="ts">
  // The knob's round screen. Used large in the stage and tiny as a list preview.
  import type { DisplayModel } from "./api";
  import { arcPath, polar, GAUGE_START, GAUGE_END } from "./geometry";
  import Icon from "./Icon.svelte";
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";

  let {
    display,
    size = 240,
    placeholder = "No profile",
  }: { display: DisplayModel | null; size?: number; placeholder?: string } = $props();

  const compact = $derived(size < 90);
  // Animate the value, not the SVG path: interpolating path data breaks when the
  // arc crosses 180° (large-arc flag flips) and makes the gauge bulge outwards.
  const fraction = Tween.of(() => display?.fraction ?? 0, { duration: 120, easing: cubicOut });
  const sweepTo = $derived(GAUGE_START + (GAUGE_END - GAUGE_START) * Math.min(1, Math.max(0, fraction.current)));
  const C = 50; // viewBox centre
  const R = 42; // gauge radius

  const segments = $derived.by(() => {
    if (display?.style.type !== "segments") return [];
    const { count, index } = display.style;
    const gap = 0.07;
    const span = (GAUGE_END - GAUGE_START) / count;
    return Array.from({ length: count }, (_, i) => ({
      d: arcPath(C, C, R, GAUGE_START + i * span + gap / 2, GAUGE_START + (i + 1) * span - gap / 2),
      state: i === index ? "on" : i < index ? "lit" : "off",
    }));
  });

  const marker = $derived(polar(C, C, R, sweepTo));
  const toggleOn = $derived(display?.style.type === "toggle" && display.style.on);
</script>

<div
  class="screen"
  class:compact
  style:width="{size}px"
  style:height="{size}px"
  style:--accent={display?.accent ?? "#6b7280"}
>
  <svg viewBox="0 0 100 100" class="gauge">
    {#if display}
      {#if display.style.type === "arc"}
        <path class="track" d={arcPath(C, C, R, GAUGE_START, GAUGE_END)} />
        {#if sweepTo > GAUGE_START + 0.002}
          <path class="fill" d={arcPath(C, C, R, GAUGE_START, sweepTo)} />
        {/if}
        <circle class="marker" cx={marker[0]} cy={marker[1]} r={compact ? 4 : 3} />
      {:else if display.style.type === "segments"}
        {#each segments as s}
          <path class="seg {s.state}" d={s.d} />
        {/each}
      {:else}
        <circle class="ring" class:on={toggleOn} cx={C} cy={C} r={R} />
      {/if}
    {/if}
  </svg>

  <div class="content" class:glow={toggleOn}>
    {#if display}
      {#if !compact}
        <span class="icon"><Icon name={display.icon} size={size * 0.1} /></span>
      {/if}
      <span class="value" class:long={display.valueText.length > 3}>
        {display.valueText}{#if display.unit}<small>{display.unit}</small>{/if}
      </span>
      {#if !compact}
        <span class="caption">{display.caption}</span>
      {/if}
    {:else if !compact}
      <span class="placeholder">{placeholder}</span>
    {/if}
  </div>
</div>

<style>
  .screen {
    position: relative;
    border-radius: 50%;
    background: radial-gradient(circle at 50% 35%, #20242c 0%, #0b0d10 75%);
    box-shadow:
      inset 0 0 0 1px #2a2f39,
      inset 0 2px 12px rgba(0, 0, 0, 0.6);
    container-type: size;
    flex-shrink: 0;
  }
  .gauge {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  path,
  .ring {
    fill: none;
    stroke-linecap: round;
  }
  .track {
    stroke: #262b34;
    stroke-width: 5;
  }
  .fill {
    stroke: var(--accent);
    stroke-width: 5;
    filter: drop-shadow(0 0 2px color-mix(in srgb, var(--accent) 60%, transparent));
  }
  .marker {
    fill: #fff;
  }
  .compact .track,
  .compact .fill {
    stroke-width: 9;
  }
  .seg {
    stroke-width: 5;
    stroke-linecap: butt;
    transition: stroke 150ms;
  }
  .compact .seg {
    stroke-width: 9;
  }
  .seg.off {
    stroke: #262b34;
  }
  .seg.lit {
    stroke: color-mix(in srgb, var(--accent) 35%, #262b34);
  }
  .seg.on {
    stroke: var(--accent);
  }
  .ring {
    stroke: #262b34;
    stroke-width: 5;
    transition: stroke 200ms;
  }
  .compact .ring {
    stroke-width: 9;
  }
  .ring.on {
    stroke: var(--accent);
  }
  .content {
    position: absolute;
    inset: 18%;
    border-radius: 50%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2cqw;
    text-align: center;
    color: #e6e8ec;
    transition: background 250ms;
  }
  .content.glow {
    background: radial-gradient(circle, color-mix(in srgb, var(--accent) 22%, transparent) 0%, transparent 70%);
  }
  .icon {
    color: var(--accent);
    display: flex;
  }
  .value {
    font-size: 17cqw;
    font-weight: 600;
    line-height: 1;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }
  .value small {
    font-size: 0.45em;
    font-weight: 500;
    margin-left: 0.1em;
    color: #9aa1ad;
  }
  .value.long {
    font-size: 12cqw;
  }
  .compact .value {
    font-size: 24cqw;
  }
  .compact .value.long {
    font-size: 15cqw;
  }
  .caption {
    font-size: 6.5cqw;
    color: #9aa1ad;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }
  .placeholder {
    font-size: 7cqw;
    color: #6b7280;
  }
</style>
