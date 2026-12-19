<script lang="ts">
	import { tick } from "svelte";
	import Sheet from "./Sheet.svelte";
	import { addNotes, showKeyboard, type NoteGroup, type NoteItem, moveNote, removeNote, renameGroup, setDone, updateNote, deleteGroup } from "./notes";

	let {
		group,
		dir,
		captureAt = 0,
		onback,
		run,
	}: {
		group: NoteGroup;
		dir: string;
		/** Bumped to put the cursor in the composer with the keyboard up. */
		captureAt?: number;
		onback: () => void;
		/** Runs a write, then rereads the folder; reports a failure itself. */
		run: (action: () => Promise<unknown>) => Promise<boolean>;
	} = $props();

	let showDone = $state(false);
	let draft = $state("");
	let input: HTMLTextAreaElement | undefined = $state();
	let editing = $state<NoteItem | null>(null);
	let editText = $state("");
	let confirmDelete = $state(false);
	let groupSheet = $state(false);
	let titleDraft = $state("");
	let confirmGroupDelete = $state(false);

	const shown = $derived(group.items.filter((i) => showDone || !i.done));
	const doneCount = $derived(group.items.filter((i) => i.done).length);

	async function add() {
		const text = draft.trim();
		if (!text) return;
		draft = "";
		fit();
		await run(() => addNotes(dir, group.file, "", [text]));
		input?.focus();
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
			e.preventDefault();
			void add();
		}
	}

	function fit() {
		if (!input) return;
		input.style.height = "auto";
		input.style.height = `${Math.min(input.scrollHeight, 160)}px`;
	}

	function openEdit(item: NoteItem) {
		editing = item;
		editText = item.source;
		confirmDelete = false;
	}

	async function saveEdit() {
		if (!editing) return;
		const item = editing;
		const text = editText.trim();
		editing = null;
		if (text && text !== item.source) await run(() => updateNote(dir, group.file, item, text));
	}

	async function remove() {
		if (!editing) return;
		const item = editing;
		editing = null;
		await run(() => removeNote(dir, group.file, item));
	}

	function openGroupSheet() {
		titleDraft = group.title;
		confirmGroupDelete = false;
		groupSheet = true;
	}

	async function saveTitle() {
		const title = titleDraft.trim();
		groupSheet = false;
		if (title && title !== group.title) await run(() => renameGroup(dir, group.file, title));
	}

	async function removeGroup() {
		groupSheet = false;
		if (await run(() => deleteGroup(dir, group.file))) onback();
	}

	// Reordering: a grip per point, pointer events only (no HTML5 drag in a webview).
	let drag = $state<{ item: NoteItem; startY: number; active: boolean } | null>(null);
	let dropBefore = $state<string | null | undefined>(undefined);

	function gripDown(e: PointerEvent, item: NoteItem) {
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
		drag = { item, startY: e.clientY, active: false };
	}

	function gripMove(e: PointerEvent) {
		if (!drag) return;
		if (!drag.active && Math.abs(e.clientY - drag.startY) < 6) return;
		drag.active = true;
		const row = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("li[data-raw]");
		if (!row) return;
		const rect = row.getBoundingClientRect();
		const after = e.clientY > rect.top + rect.height / 2;
		const next = after ? row.nextElementSibling?.closest<HTMLElement>("li[data-raw]") : row;
		dropBefore = next ? next.dataset.raw : null;
	}

	async function gripUp() {
		const d = drag;
		const target = dropBefore;
		drag = null;
		dropBefore = undefined;
		if (!d?.active || target === undefined || target === d.item.raw) return;
		const before = target === null ? null : (group.items.find((i) => i.raw === target) ?? null);
		await run(() => moveNote(dir, group.file, d.item, before));
	}

	$effect(() => {
		void tick().then(fit);
	});

	$effect(() => {
		if (!captureAt) return;
		void tick().then(() => {
			input?.focus();
			showKeyboard();
		});
	});
</script>

<header class="bar">
	<button class="icon" aria-label="Retour" onclick={onback}>‹</button>
	<button class="heading" onclick={openGroupSheet}>
		<span class="title">{group.title}</span>
		<span class="date">{group.date}</span>
	</button>
</header>

<ul class="items">
	{#each shown as item (item.raw)}
		<li
			data-raw={item.raw}
			class:done={item.done}
			class:dragged={drag?.active && drag.item.raw === item.raw}
			class:drop={drag?.active && dropBefore === item.raw}
		>
			<span
				class="grip"
				aria-hidden="true"
				onpointerdown={(e) => gripDown(e, item)}
				onpointermove={gripMove}
				onpointerup={gripUp}
				onpointercancel={gripUp}>⋮⋮</span
			>
			<button
				class="box"
				class:checked={item.done}
				aria-label={item.done ? "Remettre à traiter" : "Marquer comme traité"}
				onclick={() => run(() => setDone(dir, group.file, item, !item.done))}
			>{item.done ? "✓" : ""}</button>
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
			<div
				class="body"
				oncontextmenu={(e) => {
					e.preventDefault();
					openEdit(item);
				}}
				ondblclick={() => openEdit(item)}
			>
				<span class="text">{item.text}</span>
				{#if item.tags.length}<span class="tags">{item.tags.map((t) => `#${t}`).join(" ")}</span>{/if}
				{#if item.detail}<span class="detail">{item.detail}</span>{/if}
			</div>
		</li>
	{/each}
	{#if drag?.active && dropBefore === null}<li class="end-drop" aria-hidden="true"></li>{/if}
</ul>

{#if shown.length === 0}
	<p class="empty">{group.items.length ? "Tous les points sont traités." : "Aucun point : ajoutez le premier en bas."}</p>
{/if}

{#if doneCount > 0}
	<button class="toggle-done" onclick={() => (showDone = !showDone)}>
		{showDone ? "Masquer" : "Afficher"} les points traités ({doneCount})
	</button>
{/if}

<form class="composer" onsubmit={(e) => { e.preventDefault(); void add(); }}>
	<textarea
		bind:this={input}
		bind:value={draft}
		rows="1"
		placeholder="Un point, puis Entrée"
		enterkeyhint="send"
		oninput={fit}
		onkeydown={onKey}
	></textarea>
	<button type="submit" class="send" disabled={!draft.trim()} aria-label="Ajouter">↑</button>
</form>

{#if editing}
	<Sheet title="Modifier le point" onclose={saveEdit}>
		<textarea class="field" rows="4" bind:value={editText}></textarea>
		<p class="hint">Les lignes après la première forment le détail du point.</p>
		<div class="actions">
			{#if confirmDelete}
				<button class="danger" onclick={remove}>Supprimer définitivement</button>
			{:else}
				<button class="ghost danger-text" onclick={() => (confirmDelete = true)}>Supprimer</button>
			{/if}
			<button class="primary" onclick={saveEdit}>Enregistrer</button>
		</div>
	</Sheet>
{/if}

{#if groupSheet}
	<Sheet title="Groupe" onclose={() => (groupSheet = false)}>
		<label class="label" for="group-title">Titre</label>
		<input id="group-title" class="field" bind:value={titleDraft} />
		<div class="actions">
			{#if confirmGroupDelete}
				<button class="danger" onclick={removeGroup}>Supprimer le fichier</button>
			{:else}
				<button class="ghost danger-text" onclick={() => (confirmGroupDelete = true)}>Supprimer le groupe</button>
			{/if}
			<button class="primary" onclick={saveTitle}>Enregistrer</button>
		</div>
	</Sheet>
{/if}

<style>
	.bar {
		position: sticky;
		top: 0;
		z-index: 5;
		display: flex;
		align-items: center;
		gap: 4px;
		padding: calc(env(safe-area-inset-top) + 8px) 10px 8px;
		background: var(--bg-0);
	}
	.icon {
		width: 44px;
		height: 44px;
		font-size: 30px;
		line-height: 1;
		border: 0;
		background: transparent;
		color: var(--fg-1);
	}
	.heading {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		min-width: 0;
		padding: 2px 6px;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
	}
	.title {
		max-width: 100%;
		overflow: hidden;
		font-size: 19px;
		font-weight: 700;
		white-space: nowrap;
		text-overflow: ellipsis;
	}
	.date {
		font-size: 12px;
		color: var(--fg-2);
	}
	.items {
		list-style: none;
		margin: 0;
		padding: 0 10px;
	}
	.items li {
		position: relative;
		display: flex;
		align-items: flex-start;
		gap: 6px;
		padding: 10px 4px;
		border-bottom: 1px solid var(--line);
	}
	.items li.dragged {
		opacity: 0.4;
	}
	.items li.drop::before,
	.end-drop::before {
		content: "";
		position: absolute;
		left: 0;
		right: 0;
		top: -1px;
		height: 3px;
		border-radius: 2px;
		background: var(--accent);
	}
	.end-drop {
		border: 0 !important;
		padding: 0 !important;
	}
	.grip {
		flex: none;
		width: 22px;
		padding-top: 3px;
		font-size: 14px;
		letter-spacing: -3px;
		color: var(--fg-3);
		touch-action: none;
	}
	.box {
		flex: none;
		display: grid;
		place-items: center;
		width: 24px;
		height: 24px;
		margin-top: 0;
		padding: 0;
		font-size: 14px;
		border: 2px solid var(--fg-3);
		border-radius: 50%;
		background: transparent;
		color: var(--on-accent);
	}
	.box.checked {
		border-color: var(--accent);
		background: var(--accent);
	}
	.body {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding-left: 4px;
		-webkit-user-select: none;
		user-select: none;
		-webkit-touch-callout: none;
	}
	.text {
		font-size: 16px;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}
	li.done .text {
		color: var(--fg-3);
		text-decoration: line-through;
	}
	.tags {
		font-size: 12px;
		color: var(--accent);
	}
	.detail {
		font-size: 14px;
		color: var(--fg-2);
		white-space: pre-wrap;
	}
	.empty {
		margin: 32px 24px;
		text-align: center;
		color: var(--fg-2);
	}
	.toggle-done {
		display: block;
		margin: 14px auto 0;
		padding: 8px 14px;
		font: inherit;
		font-size: 14px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--fg-2);
	}
	.composer {
		position: sticky;
		bottom: 0;
		display: flex;
		align-items: flex-end;
		gap: 8px;
		margin-top: 16px;
		padding: 10px 12px calc(env(safe-area-inset-bottom) + 10px);
		background: var(--bg-0);
		border-top: 1px solid var(--line);
	}
	.composer textarea {
		flex: 1;
		resize: none;
		box-sizing: border-box;
		padding: 10px 12px;
		font: inherit;
		font-size: 16px;
		border: 1px solid var(--line);
		border-radius: 20px;
		background: var(--bg-1);
		color: inherit;
		outline: none;
	}
	.composer textarea:focus {
		border-color: var(--accent);
	}
	.send {
		flex: none;
		width: 42px;
		height: 42px;
		font-size: 20px;
		font-weight: 700;
		border: 0;
		border-radius: 50%;
		background: var(--accent);
		color: var(--on-accent);
	}
	.send:disabled {
		opacity: 0.4;
	}
	.field {
		width: 100%;
		box-sizing: border-box;
		padding: 10px 12px;
		font: inherit;
		font-size: 16px;
		border: 1px solid var(--line);
		border-radius: 10px;
		background: var(--bg-0);
		color: inherit;
		outline: none;
		resize: vertical;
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
	}
	.actions {
		display: flex;
		justify-content: space-between;
		gap: 10px;
		margin-top: 16px;
	}
	.actions button {
		padding: 11px 16px;
		font: inherit;
		font-size: 15px;
		font-weight: 600;
		border: 0;
		border-radius: 10px;
	}
	.primary {
		background: var(--accent);
		color: var(--on-accent);
	}
	.ghost {
		background: transparent;
	}
	.danger-text {
		color: var(--danger);
	}
	.danger {
		background: var(--danger);
		color: #fff;
	}
</style>
