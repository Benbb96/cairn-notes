<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type NoteItem = { line: number; raw: string; text: string; detail: string; done: boolean };
  type NoteGroup = { file: string; title: string; date: string; items: NoteItem[] };
  type Listing = { dir: string; groups: NoteGroup[]; conflicts: string[] };

  const DEFAULT_DIR = "/storage/emulated/0/Documents/Notes";
  let dir = $state(localStorage.getItem("notes-dir") ?? DEFAULT_DIR);
  let listing = $state<Listing | null>(null);
  let openFile = $state<string | null>(null);
  let point = $state("");
  let error = $state("");

  const opened = $derived(listing?.groups.find((g) => g.file === openFile) ?? null);

  async function refresh() {
    error = "";
    localStorage.setItem("notes-dir", dir);
    try {
      listing = await invoke<Listing>("notes_list", { dir });
    } catch (e) {
      listing = null;
      error = String(e);
    }
  }

  async function run(action: () => Promise<unknown>) {
    try {
      await action();
    } catch (e) {
      error = String(e);
    }
    await refresh();
  }

  function append() {
    if (!opened || !point.trim()) return;
    const texts = [point];
    point = "";
    return run(() => invoke("notes_add", { dir, file: opened.file, title: "", texts }));
  }

  function toggle(item: NoteItem) {
    if (!opened) return;
    return run(() => invoke("notes_set_done", { dir, file: opened.file, line: item.line, raw: item.raw, done: !item.done }));
  }

  $effect(() => {
    void refresh();
    const onVisible = () => document.visibilityState === "visible" && void refresh();
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  });
</script>

<main>
  <h1>cairn-notes · spike</h1>
  <label>Dossier <input bind:value={dir} /></label>
  <button onclick={refresh}>Relire</button>

  {#if listing}
    <p class="ok">{listing.groups.length} groupe(s){listing.conflicts.length ? `, ${listing.conflicts.length} copie(s) en conflit` : ""}</p>
    <ul>
      {#each listing.groups as g (g.file)}
        <li><button class="link" onclick={() => (openFile = g.file)}>{g.title}</button> <small>{g.date} · {g.items.filter((i) => !i.done).length} à traiter</small></li>
      {/each}
    </ul>
  {:else if error}
    <p>Autorisez « Accès à tous les fichiers » pour cairn-notes dans les paramètres Android, puis revenez.</p>
  {/if}

  {#if opened}
    <h2>{opened.title}</h2>
    <ul class="items">
      {#each opened.items.filter((i) => !i.done) as item (item.raw)}
        <li><button class="box" aria-label="Marquer comme traité" onclick={() => toggle(item)}></button> {item.text}{#if item.detail}<small> — {item.detail}</small>{/if}</li>
      {/each}
    </ul>
    <form onsubmit={(e) => { e.preventDefault(); void append(); }}>
      <input bind:value={point} placeholder="Un point" />
      <button type="submit">Ajouter</button>
    </form>
  {/if}

  {#if error}<p class="ko">{error}</p>{/if}
</main>

<style>
  :global(body) { margin: 0; font-family: system-ui, sans-serif; background: #161412; color: #eee; }
  main { padding: calc(env(safe-area-inset-top) + 16px) 16px 32px; }
  h1 { font-size: 18px; }
  h2 { font-size: 15px; margin-top: 20px; }
  label { display: block; font-size: 13px; margin-bottom: 8px; }
  input { width: 100%; box-sizing: border-box; padding: 8px; font-size: 15px; background: #222; color: #eee; border: 1px solid #444; border-radius: 6px; }
  button { margin-top: 6px; padding: 8px 12px; font-size: 14px; border-radius: 6px; border: 1px solid #555; background: #2a2622; color: #eee; }
  .link { background: none; border: 0; color: #8ab4ff; padding: 4px 0; text-align: left; }
  pre { white-space: pre-wrap; font-size: 12px; background: #1f1c19; padding: 10px; border-radius: 6px; }
  .ok { color: #7fd17f; }
  .ko { color: #ff8a80; }
  ul { padding-left: 18px; }
  .items { list-style: none; padding: 0; }
  .items li { display: flex; gap: 8px; align-items: baseline; padding: 6px 0; }
  .box { flex: none; width: 18px; height: 18px; padding: 0; margin: 0; border-radius: 50%; }
  form { display: flex; flex-direction: column; gap: 6px; }
</style>
