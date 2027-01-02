<script lang="ts">
	import { EmptyState } from './index';

	let {
		texte,
		avecAction = false,
		...reste
	}: Record<string, unknown> & { texte: string; avecAction?: boolean } = $props();
</script>

{#if avecAction}
	<EmptyState {...reste}>
		{texte}
		{#snippet action()}<button type="button" data-testid="vide-action">Nouveau</button>{/snippet}
	</EmptyState>
{:else}
	<EmptyState {...reste}>{texte}</EmptyState>
{/if}
