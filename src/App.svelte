<script lang="ts">
  import { onMount } from "svelte";
  import { api, type KindInfo, type Snapshot } from "./lib/api";
  import Icon from "./lib/Icon.svelte";
  import KnobStage from "./lib/KnobStage.svelte";
  import ProfileList from "./lib/ProfileList.svelte";
  import Simulator from "./lib/Simulator.svelte";

  let snap = $state<Snapshot | null>(null);
  let kinds = $state<KindInfo[]>([]);
  let error = $state<string | null>(null);
  let errorTimer: ReturnType<typeof setTimeout>;

  const active = $derived(snap?.profiles.find((p) => p.id === snap?.activeProfileId) ?? null);

  function showError(msg: string) {
    error = msg;
    clearTimeout(errorTimer);
    errorTimer = setTimeout(() => (error = null), 3500);
  }

  onMount(() => {
    const unlisten = api.onState((s) => (snap = s));
    api.getState().then((s) => (snap ??= s), (e) => showError(String(e)));
    api.listProfileKinds().then((k) => (kinds = k));
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

{#if snap}
  <div class="app">
    <ProfileList
      profiles={snap.profiles}
      activeId={snap.activeProfileId}
      connected={snap.connected}
      {kinds}
      onerror={showError}
    />

    <main>
      <section class="stage-area" class:offline={!snap.connected} style:--accent={active?.display.accent}>
        <div class="content" inert={!snap.connected}>
          <KnobStage knob={snap.knob} profile={active} interactive={snap.connected} />
          <div class="label">
            {#if active}
              <h2>{active.name}</h2>
              <p>Scroll, drag or use the arrow keys on the knob to turn it</p>
            {:else}
              <h2 class="muted">No active profile</h2>
              <p>Pick a profile on the left. The knob spins freely until then.</p>
            {/if}
          </div>
        </div>

        {#if !snap.connected}
          <div class="overlay">
            <div class="badge">
              <span class="warn"><Icon name="warning" size={22} /></span>
              <strong>Not Connected</strong>
              <span>
                {snap.mock.pluggedIn ? "Waiting for the Smart Knob to respond…" : "Plug in the Smart Knob via USB-C"}
              </span>
            </div>
          </div>
        {/if}

        {#if error}
          <div class="toast" role="alert">{error}</div>
        {/if}
      </section>

      <Simulator state={snap} onerror={showError} />
    </main>
  </div>
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: 280px 1fr;
    height: 100vh;
  }
  main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .stage-area {
    position: relative;
    flex: 1;
    overflow: hidden;
    background:
      radial-gradient(circle at 50% 42%, color-mix(in srgb, var(--accent, #5eead4) 6%, transparent), transparent 55%),
      var(--bg);
  }
  .content {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 22px;
    transition: filter 300ms;
  }
  .offline .content {
    filter: blur(6px) grayscale(0.8);
  }
  .label {
    text-align: center;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 18px;
    font-weight: 600;
  }
  h2.muted {
    color: var(--muted);
  }
  p {
    margin: 0;
    font-size: 12.5px;
    color: var(--muted);
  }
  .overlay {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(70, 74, 82, 0.55);
    animation: fade 250ms ease-out;
  }
  .badge {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 18px 26px;
    border-radius: 14px;
    background: rgba(18, 20, 24, 0.75);
    border: 1px solid rgba(255, 255, 255, 0.08);
    box-shadow: 0 10px 40px rgba(0, 0, 0, 0.4);
  }
  .badge strong {
    font-size: 17px;
  }
  .badge span {
    font-size: 12.5px;
    color: var(--muted);
  }
  .badge .warn {
    color: #f59e0b;
    display: flex;
  }
  .toast {
    position: absolute;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    padding: 8px 14px;
    border-radius: 8px;
    background: #3b1d1d;
    border: 1px solid #7f2a2a;
    color: #fecaca;
    font-size: 12.5px;
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
</style>
