<script lang="ts">
  // The big knob: bezel with lock-point ticks, a position indicator, and the round
  // display in the middle. Scrolling or dragging the bezel turns the simulated knob.
  import type { ProfileView, Snapshot } from "./api";
  import { api } from "./api";
  import { polar } from "./geometry";
  import KnobDisplay from "./KnobDisplay.svelte";

  let {
    knob,
    profile,
    interactive,
  }: { knob: Snapshot["knob"]; profile: ProfileView | null; interactive: boolean } = $props();

  const SIZE = 360;
  const C = SIZE / 2;
  const OUTER = 172;
  const INNER = 140;
  const DISPLAY = 236;

  const ticks = $derived.by(() => {
    const pts = knob.lockPoints;
    const dense = pts.length > 24;
    return pts.map((a, i) => {
      const end = i === 0 || i === pts.length - 1;
      const len = end ? 14 : dense ? 6 : 10;
      const [x1, y1] = polar(C, C, OUTER - 4, a);
      const [x2, y2] = polar(C, C, OUTER - 4 - len, a);
      return { x1, y1, x2, y2, end, target: Math.abs(a - knob.target) < 1e-4 };
    });
  });

  const indicator = $derived(polar(C, C, INNER + 8, knob.current));

  let el: SVGSVGElement;
  let dragAngle = $state<number | null>(null);

  function angleOf(e: PointerEvent) {
    const r = el.getBoundingClientRect();
    return Math.atan2(e.clientX - (r.left + r.width / 2), -(e.clientY - (r.top + r.height / 2)));
  }

  function onWheel(e: WheelEvent) {
    if (!interactive) return;
    e.preventDefault();
    // One notch ≈ 3.5°, finer with Shift.
    const step = e.shiftKey ? 0.015 : 0.06;
    api.mockTurn(Math.sign(e.deltaY || e.deltaX) * -step);
  }

  function onPointerDown(e: PointerEvent) {
    if (!interactive) return;
    el.setPointerCapture(e.pointerId);
    dragAngle = angleOf(e);
  }

  function onPointerMove(e: PointerEvent) {
    if (dragAngle === null) return;
    const a = angleOf(e);
    let delta = a - dragAngle;
    if (delta > Math.PI) delta -= 2 * Math.PI;
    if (delta < -Math.PI) delta += 2 * Math.PI;
    dragAngle = a;
    if (Math.abs(delta) > 1e-4) api.mockTurn(delta);
  }

  function onPointerUp() {
    dragAngle = null;
  }

  function onKey(e: KeyboardEvent) {
    if (!interactive) return;
    if (e.key === "ArrowRight" || e.key === "ArrowUp") api.mockTurn(0.06);
    else if (e.key === "ArrowLeft" || e.key === "ArrowDown") api.mockTurn(-0.06);
    else return;
    e.preventDefault();
  }
</script>

<div class="stage" style:--accent={profile?.display.accent ?? "#6b7280"}>
  <svg
    bind:this={el}
    class="bezel"
    class:dragging={dragAngle !== null}
    class:interactive
    width={SIZE}
    height={SIZE}
    viewBox="0 0 {SIZE} {SIZE}"
    role="slider"
    tabindex={interactive ? 0 : -1}
    aria-label="Smart Knob (scroll, drag or use arrow keys to turn)"
    aria-valuenow={Math.round((knob.current * 180) / Math.PI)}
    aria-valuetext={profile?.display.valueText ?? "free spinning"}
    onwheel={onWheel}
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
    onpointercancel={onPointerUp}
    onkeydown={onKey}
  >
    <defs>
      <radialGradient id="bezel-grad" cx="50%" cy="30%" r="75%">
        <stop offset="0%" stop-color="#3a404b" />
        <stop offset="100%" stop-color="#1a1d23" />
      </radialGradient>
    </defs>
    <circle cx={C} cy={C} r={OUTER} fill="url(#bezel-grad)" stroke="#323844" />
    <circle cx={C} cy={C} r={INNER} fill="#0b0d10" />
    {#each ticks as t}
      <line class="tick" class:end={t.end} class:target={t.target} x1={t.x1} y1={t.y1} x2={t.x2} y2={t.y2} />
    {/each}
    <circle class="indicator" cx={indicator[0]} cy={indicator[1]} r="5" />
  </svg>
  <div class="display">
    <KnobDisplay display={profile?.display ?? null} size={DISPLAY} placeholder="Select a profile" />
  </div>
</div>

<style>
  .stage {
    position: relative;
    width: 360px;
    height: 360px;
    flex-shrink: 0;
  }
  .bezel {
    display: block;
    border-radius: 50%;
    outline: none;
    filter: drop-shadow(0 18px 30px rgba(0, 0, 0, 0.45));
  }
  .bezel.interactive {
    cursor: grab;
  }
  .bezel.dragging {
    cursor: grabbing;
  }
  .bezel:focus-visible {
    box-shadow: 0 0 0 2px var(--accent);
  }
  .tick {
    stroke: #6b7280;
    stroke-width: 2;
    stroke-linecap: round;
  }
  .tick.end {
    stroke: #9aa1ad;
    stroke-width: 3;
  }
  .tick.target {
    stroke: var(--accent);
    stroke-width: 3;
  }
  .indicator {
    fill: var(--accent);
    stroke: #0b0d10;
    stroke-width: 2;
    filter: drop-shadow(0 0 4px var(--accent));
  }
  .display {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
</style>
