<script lang="ts">
	import { Notice } from './index';

	let { texte, avecAction = false, ...reste }: Record<string, unknown> & { texte: string; avecAction?: boolean } =
		$props();
</script>

{#if avecAction}
	<Notice tone="erreur" {...reste}>
		{texte}
		{#snippet action()}<button type="button" data-testid="notice-action">Réessayer</button>{/snippet}
	</Notice>
{:else}
	<Notice tone="erreur" {...reste}>{texte}</Notice>
{/if}
