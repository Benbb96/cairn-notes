<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type NoteFile = { name: string; lines: number };
  type Probe = { dir: string; readable: boolean; error: string | null; files: NoteFile[] };

  const DEFAULT_DIR = "/storage/emulated/0/Documents/Notes";
  let dir = $state(localStorage.getItem("notes-dir") ?? DEFAULT_DIR);
  let probe = $state<Probe | null>(null);
  let opened = $state<{ name: string; content: string } | null>(null);
  let point = $state("");
  let error = $state("");

  async function refresh() {
    error = "";
    localStorage.setItem("notes-dir", dir);
    probe = await invoke<Probe>("probe", { dir });
    if (opened) await open(opened.name);
  }

  async function open(name: string) {
    try {
      opened = { name, content: await invoke<string>("read_note", { dir, name }) };
    } catch (e) {
      error = String(e);
    }
  }

  async function append() {
    if (!opened || !point.trim()) return;
    try {
      await invoke("append_point", { dir, name: opened.name, text: point });
      point = "";
      await refresh();
    } catch (e) {
      error = String(e);
    }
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

  {#if probe}
    {#if probe.readable}
      <p class="ok">Lisible : {probe.files.length} fichier(s)</p>
      <ul>
        {#each probe.files as f (f.name)}
          <li><button class="link" onclick={() => open(f.name)}>{f.name}</button> <small>{f.lines} lignes</small></li>
        {/each}
      </ul>
    {:else}
      <p class="ko">Illisible : {probe.error}</p>
      <p>Autorisez « Accès à tous les fichiers » pour cairn-notes dans les paramètres Android, puis revenez.</p>
    {/if}
  {/if}

  {#if opened}
    <h2>{opened.name}</h2>
    <pre>{opened.content}</pre>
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
  form { display: flex; flex-direction: column; gap: 6px; }
</style>
