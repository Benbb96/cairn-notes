<script lang="ts">
	import type { NotesListing } from "./notes";

	let {
		listing,
		onopen,
		oncreate,
		onsettings,
	}: {
		listing: NotesListing;
		onopen: (file: string) => void;
		oncreate: () => void;
		onsettings: () => void;
	} = $props();

	const openCount = (items: { done: boolean }[]) => items.filter((i) => !i.done).length;
	const today = new Date().toISOString().slice(0, 10);
</script>

<header class="bar">
	<h1>Notes</h1>
	<button class="icon" aria-label="Réglages" onclick={onsettings}>⚙</button>
</header>

{#if listing.conflicts.length > 0}
	<p class="banner">
		{listing.conflicts.length > 1 ? `${listing.conflicts.length} copies en conflit` : "Une copie en conflit"} laissée{listing.conflicts.length > 1 ? "s" : ""} par la synchronisation : résolvez-la{listing.conflicts.length > 1 ? "s" : ""} dans Cairn.
	</p>
{/if}

{#if listing.groups.length === 0}
	<p class="empty">Aucun groupe pour l'instant. Créez celui de votre prochaine réunion.</p>
{:else}
	<ul class="groups">
		{#each listing.groups as g (g.file)}
			{@const open = openCount(g.items)}
			<li>
				<button class="group" onclick={() => onopen(g.file)}>
					<span class="title">{g.title}</span>
					<span class="meta">
						{g.date === today ? "Aujourd'hui" : g.date}{g.project ? ` · ${g.project}` : ""}
					</span>
					<span class="count" class:zero={open === 0}>{open}</span>
				</button>
			</li>
		{/each}
	</ul>
{/if}

<button class="fab" onclick={oncreate}>+ Nouveau groupe</button>

<style>
	.bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: calc(env(safe-area-inset-top) + 14px) 18px 10px;
	}
	h1 {
		margin: 0;
		font-size: 26px;
		font-weight: 700;
	}
	.icon {
		width: 40px;
		height: 40px;
		font-size: 20px;
		border: 0;
		border-radius: 50%;
		background: transparent;
		color: var(--fg-2);
	}
	.banner {
		margin: 4px 18px 10px;
		padding: 10px 12px;
		font-size: 14px;
		border-radius: 10px;
		background: var(--warn-bg);
		color: var(--warn-fg);
	}
	.empty {
		margin: 40px 24px;
		text-align: center;
		color: var(--fg-2);
	}
	.groups {
		list-style: none;
		margin: 0;
		padding: 0 10px calc(env(safe-area-inset-bottom) + 96px);
	}
	.group {
		display: grid;
		grid-template-columns: 1fr auto;
		grid-template-areas: "title count" "meta count";
		width: 100%;
		gap: 2px 12px;
		padding: 14px 12px;
		text-align: left;
		border: 0;
		border-radius: 12px;
		background: transparent;
		color: inherit;
		font: inherit;
	}
	.group:active {
		background: var(--bg-2);
	}
	.title {
		grid-area: title;
		font-size: 17px;
		font-weight: 600;
	}
	.meta {
		grid-area: meta;
		font-size: 13px;
		color: var(--fg-2);
	}
	.count {
		grid-area: count;
		align-self: center;
		min-width: 28px;
		padding: 3px 8px;
		box-sizing: border-box;
		text-align: center;
		font-size: 14px;
		font-weight: 600;
		border-radius: 14px;
		background: var(--accent-bg);
		color: var(--accent);
	}
	.count.zero {
		background: transparent;
		color: var(--fg-3);
	}
	.fab {
		position: fixed;
		right: 18px;
		bottom: calc(env(safe-area-inset-bottom) + 20px);
		padding: 14px 20px;
		font: inherit;
		font-size: 16px;
		font-weight: 600;
		border: 0;
		border-radius: 16px;
		background: var(--accent);
		color: var(--on-accent);
		box-shadow: 0 6px 18px rgb(0 0 0 / 0.3);
	}
</style>
