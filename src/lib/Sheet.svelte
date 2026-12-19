<script lang="ts">
	import type { Snippet } from "svelte";

	let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="backdrop" onclick={onclose}>
	<div class="sheet" role="dialog" tabindex="-1" aria-modal="true" aria-label={title} onclick={(e) => e.stopPropagation()}>
		<div class="grabber" aria-hidden="true"></div>
		<h2>{title}</h2>
		{@render children()}
	</div>
</div>

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: 30;
		display: flex;
		align-items: flex-end;
		background: rgb(0 0 0 / 0.45);
	}
	.sheet {
		width: 100%;
		max-height: 85vh;
		overflow: auto;
		box-sizing: border-box;
		padding: 8px 18px calc(env(safe-area-inset-bottom) + 18px);
		background: var(--bg-1);
		border-radius: 16px 16px 0 0;
		box-shadow: 0 -8px 24px rgb(0 0 0 / 0.25);
	}
	.grabber {
		width: 40px;
		height: 4px;
		margin: 4px auto 12px;
		border-radius: 2px;
		background: var(--fg-3);
	}
	h2 {
		margin: 0 0 14px;
		font-size: 17px;
		font-weight: 600;
	}
</style>
