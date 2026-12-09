<script lang="ts">
  // Scrollable side list. Clicking a profile activates it; each row previews its display.
  import type { KindInfo, ProfileKind, ProfileView } from "./api";
  import { api } from "./api";
  import Icon from "./Icon.svelte";
  import KnobDisplay from "./KnobDisplay.svelte";

  let {
    profiles,
    activeId,
    connected,
    kinds,
    onerror,
  }: {
    profiles: ProfileView[];
    activeId: number | null;
    connected: boolean;
    kinds: KindInfo[];
    onerror: (msg: string) => void;
  } = $props();

  let adding = $state(false);
  let renaming = $state<number | null>(null);
  let draft = $state("");

  const kindLabel: Record<ProfileKind, string> = {
    volume: "Volume",
    brightness: "Brightness",
    lightSwitch: "Switch",
    fanMode: "Mode select",
  };

  async function run(p: Promise<unknown>) {
    try {
      await p;
    } catch (e) {
      onerror(String(e));
    }
  }

  function activate(p: ProfileView) {
    if (!connected || renaming === p.id) return;
    run(p.id === activeId ? api.deactivateProfile() : api.activateProfile(p.id));
  }

  async function add(kind: ProfileKind) {
    adding = false;
    try {
      const id = await api.createProfile(kind);
      if (connected) await api.activateProfile(id);
    } catch (e) {
      onerror(String(e));
    }
  }

  function startRename(p: ProfileView) {
    renaming = p.id;
    draft = p.name;
  }

  function commitRename() {
    if (renaming !== null && draft.trim()) run(api.renameProfile(renaming, draft));
    renaming = null;
  }

  function remove(p: ProfileView) {
    if (confirm(`Delete profile "${p.name}"?`)) run(api.deleteProfile(p.id));
  }

  function focusSelect(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<aside class="sidebar">
  <header>
    <h1>Profiles</h1>
    <div class="add">
      <button class="icon-btn" title="Add profile" onclick={() => (adding = !adding)} aria-expanded={adding}>
        <Icon name="plus" />
      </button>
      {#if adding}
        <div class="menu" role="menu">
          {#each kinds as k}
            <button role="menuitem" onclick={() => add(k.kind)}>
              <strong>{k.defaultName}</strong>
              <span>{k.description}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </header>

  <ul class:disabled={!connected}>
    {#each profiles as p (p.id)}
      {@const active = p.id === activeId}
      <li class:active style:--accent={p.display.accent}>
        <div
          class="row"
          role="button"
          tabindex={connected ? 0 : -1}
          aria-pressed={active}
          aria-disabled={!connected}
          onclick={() => activate(p)}
          onkeydown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), activate(p))}
        >
          <div class="text">
            {#if active}<span class="pill">active</span>{/if}
            {#if renaming === p.id}
              <input
                bind:value={draft}
                use:focusSelect
                onclick={(e) => e.stopPropagation()}
                onkeydown={(e) => {
                  e.stopPropagation();
                  if (e.key === "Enter") commitRename();
                  if (e.key === "Escape") renaming = null;
                }}
                onblur={commitRename}
              />
            {:else}
              <span class="name" title={p.name}>{p.name}</span>
            {/if}
            <span class="kind">
              <Icon name={p.display.icon} size={12} />
              {kindLabel[p.kind]} · {p.display.valueText}{p.display.unit}
            </span>
          </div>
          <KnobDisplay display={p.display} size={46} />
        </div>
        <div class="actions">
          <button class="icon-btn small" title="Rename" onclick={() => startRename(p)}><Icon name="pencil" size={13} /></button>
          <button class="icon-btn small danger" title="Delete" onclick={() => remove(p)}><Icon name="trash" size={13} /></button>
        </div>
      </li>
    {:else}
      <li class="empty">No profiles yet. Add one with <strong>+</strong>.</li>
    {/each}
  </ul>
</aside>

<svelte:window onclick={(e) => adding && !(e.target as Element).closest(".add") && (adding = false)} />

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--panel);
    border-right: 1px solid var(--border);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 14px 10px 18px;
  }
  h1 {
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
    margin: 0;
  }
  .add {
    position: relative;
  }
  .menu {
    position: absolute;
    right: 0;
    top: calc(100% + 6px);
    z-index: 10;
    width: 240px;
    background: #20242c;
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 4px;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.5);
  }
  .menu button {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    width: 100%;
    padding: 8px 10px;
    border-radius: 7px;
    text-align: left;
  }
  .menu button:hover {
    background: #2a2f39;
  }
  .menu strong {
    font-weight: 500;
  }
  .menu span {
    font-size: 11.5px;
    color: var(--muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 8px 12px;
    overflow-y: auto;
    flex: 1;
  }
  li {
    position: relative;
    border-bottom: 1px dashed var(--border);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 10px;
    border-radius: 10px;
    cursor: pointer;
    outline: none;
    transition: background 120ms;
  }
  .row:hover,
  .row:focus-visible {
    background: #1f232a;
  }
  li.active .row {
    background: color-mix(in srgb, var(--accent) 9%, #1b1f26);
    box-shadow: inset 3px 0 0 var(--accent);
  }
  ul.disabled .row {
    cursor: not-allowed;
    opacity: 0.55;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }
  .pill {
    align-self: flex-start;
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    padding: 1px 7px;
    border-radius: 99px;
    color: var(--accent);
    border: 1px solid color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .name {
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  input {
    font: inherit;
    font-weight: 500;
    color: inherit;
    background: #0f1115;
    border: 1px solid var(--accent);
    border-radius: 5px;
    padding: 1px 5px;
    width: 100%;
  }
  .kind {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    color: var(--muted);
  }
  .actions {
    position: absolute;
    right: 64px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    gap: 2px;
    opacity: 0;
    transition: opacity 120ms;
  }
  li:hover .actions,
  .actions:focus-within {
    opacity: 1;
  }
  .empty {
    padding: 24px 10px;
    color: var(--muted);
    font-size: 13px;
    border: none;
  }
</style>
