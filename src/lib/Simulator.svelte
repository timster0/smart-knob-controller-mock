<script lang="ts">
  // Mock-only controls standing in for the USB cable, the hand on the knob and the OS.
  import type { Snapshot } from "./api";
  import { api } from "./api";
  import Icon from "./Icon.svelte";

  let { state, onerror }: { state: Snapshot; onerror: (msg: string) => void } = $props();
  let open = $state(true);

  const deg = (r: number) => `${((r * 180) / Math.PI).toFixed(1)}°`;

  async function external(steps: number) {
    try {
      await api.mockExternalChange(steps);
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

<section class="sim" class:open>
  <button class="head" onclick={() => (open = !open)} aria-expanded={open}>
    <span class="dot" class:on={state.connected}></span>
    Simulator
    <span class="chev"><Icon name="chevron" size={14} /></span>
  </button>
  {#if open}
    <div class="body">
      <label class="switch" title="Plug the simulated knob in or out">
        <input
          type="checkbox"
          checked={state.mock.pluggedIn}
          onchange={(e) => api.mockSetPluggedIn(e.currentTarget.checked)}
        />
        <span class="track"></span>
        <Icon name="usb" size={14} /> USB cable
      </label>

      <div class="group" title="Change the value on the PC side, e.g. via keyboard media keys. The motor follows.">
        <span>PC changes value</span>
        <button class="icon-btn small" disabled={state.activeProfileId === null} onclick={() => external(-1)}>
          <Icon name="minus" size={13} />
        </button>
        <button class="icon-btn small" disabled={state.activeProfileId === null} onclick={() => external(1)}>
          <Icon name="plus" size={13} />
        </button>
      </div>

      <dl>
        <dt>pos</dt>
        <dd>{deg(state.knob.current)}</dd>
        <dt>target</dt>
        <dd>{deg(state.knob.target)}</dd>
        <dt>detents</dt>
        <dd>{state.knob.lockPoints.length || "free"}</dd>
        <dt>updates</dt>
        <dd>{state.mock.profileUpdates}</dd>
      </dl>
    </div>
  {/if}
</section>

<style>
  .sim {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 14px;
    border-top: 1px solid var(--border);
    background: var(--panel);
    font-size: 12px;
    color: var(--muted);
    min-height: 40px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 7px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    font-size: 11px;
    color: var(--muted);
  }
  .chev {
    display: flex;
    transform: rotate(-90deg);
    transition: transform 150ms;
  }
  .open .chev {
    transform: none;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #ef4444;
  }
  .dot.on {
    background: #22c55e;
  }
  .body {
    display: flex;
    align-items: center;
    gap: 18px;
    flex: 1;
    flex-wrap: wrap;
  }
  .switch {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    color: var(--text);
  }
  .switch input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .track {
    width: 28px;
    height: 16px;
    border-radius: 99px;
    background: #323844;
    position: relative;
    transition: background 150ms;
  }
  .track::after {
    content: "";
    position: absolute;
    left: 2px;
    top: 2px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #e6e8ec;
    transition: transform 150ms;
  }
  .switch input:checked + .track {
    background: #22c55e;
  }
  .switch input:checked + .track::after {
    transform: translateX(12px);
  }
  .switch input:focus-visible + .track {
    outline: 2px solid #5eead4;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .group span {
    margin-right: 4px;
  }
  dl {
    display: grid;
    grid-auto-flow: column;
    grid-template-rows: auto auto;
    column-gap: 14px;
    margin: 0 0 0 auto;
    font-variant-numeric: tabular-nums;
  }
  dt {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  dd {
    margin: 0;
    color: var(--text);
    min-width: 46px;
  }
</style>
