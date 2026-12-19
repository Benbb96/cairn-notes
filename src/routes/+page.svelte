<script lang="ts">
	import GroupList from "$lib/GroupList.svelte";
	import GroupView from "$lib/GroupView.svelte";
	import Sheet from "$lib/Sheet.svelte";
	import {
		addNotes,
		DEFAULT_DIR,
		isStale,
		lastGroup,
		listNotes,
		type NotesListing,
		notesStamp,
		rememberGroup,
		saveDir,
		savedDir,
		takeCaptureRequest,
	} from "$lib/notes";

	let dir = $state(savedDir());
	let listing = $state<NotesListing | null>(null);
	let unreadable = $state("");
	let openFile = $state<string | null>(null);
	let captureAt = $state(0);
	let toast = $state("");
	let toastTimer: ReturnType<typeof setTimeout> | undefined;

	let creating = $state(false);
	let newTitle = $state("");
	let settingsOpen = $state(false);
	let dirDraft = $state("");

	const opened = $derived(listing?.groups.find((g) => g.file === openFile) ?? null);

	const POLL_MS = 2000;
	let stamp = "";

	async function poll() {
		if (document.visibilityState !== "visible" || unreadable) return;
		try {
			const next = await notesStamp(dir);
			if (next !== stamp) await refresh();
		} catch {
			// The next refresh reports it.
		}
	}

	async function refresh() {
		try {
			stamp = await notesStamp(dir);
			listing = await listNotes(dir);
			unreadable = "";
		} catch (e) {
			listing = null;
			unreadable = String(e);
		}
	}

	function say(message: string) {
		toast = message;
		clearTimeout(toastTimer);
		toastTimer = setTimeout(() => (toast = ""), 3500);
	}

	async function run(action: () => Promise<unknown>): Promise<boolean> {
		let ok = true;
		try {
			await action();
		} catch (e) {
			ok = false;
			say(isStale(e) ? "La note a changé ailleurs : elle vient d'être relue." : `Échec : ${e}`);
		}
		await refresh();
		return ok;
	}

	// The Android back button walks the webview history: opening a group pushes an entry.
	function openGroup(file: string) {
		rememberGroup(file);
		if (openFile === file) return;
		if (openFile) history.replaceState({ file }, "");
		else history.pushState({ file }, "");
		openFile = file;
		window.scrollTo(0, 0);
	}

	function back() {
		if (history.state?.file) history.back();
		else openFile = null;
	}

	async function createGroup() {
		const title = newTitle.trim();
		creating = false;
		newTitle = "";
		let file = "";
		if (await run(async () => (file = await addNotes(dir, null, title, [])))) {
			openGroup(file);
			captureAt = Date.now();
		}
	}

	/** The tile: straight to the last group used, ready to type; a new group when there is none. */
	async function capture() {
		if (!takeCaptureRequest()) return;
		if (!listing) await refresh();
		const last = lastGroup();
		const file = listing?.groups.some((g) => g.file === last) ? last : listing?.groups[0]?.file;
		if (file) {
			openGroup(file);
			captureAt = Date.now();
		} else if (listing) {
			creating = true;
		}
	}

	function openSettings() {
		dirDraft = dir;
		settingsOpen = true;
	}

	function saveSettings() {
		dir = dirDraft.trim() || DEFAULT_DIR;
		saveDir(dir);
		settingsOpen = false;
		openFile = null;
		void refresh();
	}

	$effect(() => {
		void refresh().then(capture);
		const onVisible = () => document.visibilityState === "visible" && void refresh().then(capture);
		const onPop = (e: PopStateEvent) => (openFile = e.state?.file ?? null);
		document.addEventListener("visibilitychange", onVisible);
		window.addEventListener("popstate", onPop);
		const timer = setInterval(poll, POLL_MS);
		return () => {
			clearInterval(timer);
			document.removeEventListener("visibilitychange", onVisible);
			window.removeEventListener("popstate", onPop);
		};
	});
</script>

<main>
	{#if unreadable}
		<section class="blocked">
			<h1>Notes</h1>
			<p>Le dossier des notes est illisible :</p>
			<code>{dir}</code>
			<p class="why">{unreadable}</p>
			<p>Autorisez « Accès à tous les fichiers » pour cairn-notes dans les paramètres Android, ou choisissez un autre dossier.</p>
			<button onclick={refresh}>Réessayer</button>
			<button onclick={openSettings}>Changer de dossier</button>
		</section>
	{:else if opened}
		<GroupView group={opened} {dir} {captureAt} onback={back} {run} />
	{:else if listing}
		<GroupList {listing} onopen={openGroup} oncreate={() => (creating = true)} onsettings={openSettings} />
	{/if}
</main>

{#if creating}
	<Sheet title="Nouveau groupe" onclose={() => (creating = false)}>
		<!-- svelte-ignore a11y_autofocus -->
		<input
			class="field"
			placeholder="Daily, Point archi, Démo client..."
			bind:value={newTitle}
			autofocus
			enterkeyhint="done"
			onkeydown={(e) => e.key === "Enter" && void createGroup()}
		/>
		<p class="hint">Daté d'aujourd'hui. Sans titre, il s'appelle « Notes ».</p>
		<div class="actions"><button class="primary" onclick={createGroup}>Créer</button></div>
	</Sheet>
{/if}

{#if settingsOpen}
	<Sheet title="Réglages" onclose={() => (settingsOpen = false)}>
		<label class="label" for="dir">Dossier des notes</label>
		<input id="dir" class="field" bind:value={dirDraft} />
		<p class="hint">Le dossier que Syncthing partage avec Cairn. Par défaut : {DEFAULT_DIR}</p>
		<div class="actions"><button class="primary" onclick={saveSettings}>Enregistrer</button></div>
	</Sheet>
{/if}

{#if toast}<div class="toast" role="status">{toast}</div>{/if}

<style>
	:global(:root) {
		color-scheme: light dark;
		--bg-0: #faf8f5;
		--bg-1: #ffffff;
		--bg-2: #efebe5;
		--fg-0: #1d1b18;
		--fg-1: #2e2b27;
		--fg-2: #6d665d;
		--fg-3: #a39b90;
		--line: #e4ded5;
		--accent: #4f6bed;
		--accent-bg: #e6ebfd;
		--on-accent: #ffffff;
		--danger: #d0453a;
		--warn-bg: #fbeed3;
		--warn-fg: #7a5410;
	}
	@media (prefers-color-scheme: dark) {
		:global(:root) {
			--bg-0: #161412;
			--bg-1: #211e1b;
			--bg-2: #2b2723;
			--fg-0: #f2eee8;
			--fg-1: #e2ddd5;
			--fg-2: #a49c91;
			--fg-3: #6f685f;
			--line: #2f2b27;
			--accent: #7d93ff;
			--accent-bg: #262c45;
			--on-accent: #10131f;
			--danger: #ff6b5e;
			--warn-bg: #3b2f17;
			--warn-fg: #f4cf85;
		}
	}
	:global(body) {
		margin: 0;
		min-height: 100vh;
		font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
		background: var(--bg-0);
		color: var(--fg-0);
		-webkit-tap-highlight-color: transparent;
	}
	main {
		min-height: 100vh;
		display: flex;
		flex-direction: column;
	}
	.blocked {
		padding: calc(env(safe-area-inset-top) + 24px) 22px;
	}
	.blocked code {
		display: block;
		margin: 6px 0 12px;
		font-size: 13px;
		overflow-wrap: anywhere;
	}
	.blocked .why {
		font-size: 13px;
		color: var(--danger);
	}
	.blocked button {
		margin: 8px 8px 0 0;
		padding: 10px 14px;
		font: inherit;
		border: 1px solid var(--line);
		border-radius: 10px;
		background: var(--bg-1);
		color: inherit;
	}
	.field {
		width: 100%;
		box-sizing: border-box;
		padding: 11px 12px;
		font: inherit;
		font-size: 16px;
		border: 1px solid var(--line);
		border-radius: 10px;
		background: var(--bg-0);
		color: inherit;
		outline: none;
	}
	.field:focus {
		border-color: var(--accent);
	}
	.label {
		display: block;
		margin-bottom: 6px;
		font-size: 13px;
		color: var(--fg-2);
	}
	.hint {
		margin: 6px 0 0;
		font-size: 12px;
		color: var(--fg-2);
		overflow-wrap: anywhere;
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		margin-top: 16px;
	}
	.primary {
		padding: 11px 18px;
		font: inherit;
		font-size: 15px;
		font-weight: 600;
		border: 0;
		border-radius: 10px;
		background: var(--accent);
		color: var(--on-accent);
	}
	.toast {
		position: fixed;
		left: 16px;
		right: 16px;
		bottom: calc(env(safe-area-inset-bottom) + 84px);
		z-index: 40;
		padding: 12px 14px;
		font-size: 14px;
		border-radius: 12px;
		background: var(--fg-0);
		color: var(--bg-0);
		box-shadow: 0 6px 18px rgb(0 0 0 / 0.3);
	}
</style>
