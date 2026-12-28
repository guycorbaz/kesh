<script lang="ts">
	import { Notice } from './index';

	let {
		texte,
		avecAction = false,
		tone = 'erreur',
		...reste
	}: Record<string, unknown> & { texte: string; avecAction?: boolean; tone?: 'erreur' | 'attention' } = $props();
</script>

{#if avecAction}
	<Notice {tone} {...reste}>
		{texte}
		{#snippet action()}<button type="button" data-testid="notice-action">Réessayer</button>{/snippet}
	</Notice>
{:else}
	<Notice {tone} {...reste}>{texte}</Notice>
{/if}
