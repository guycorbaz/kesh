<script lang="ts">
	import { PageHeader } from './index';

	let { title, description, avecActions = false, avecStatut = false, ...reste }: Record<string, unknown> & {
		title: string;
		description?: string;
		avecActions?: boolean;
		avecStatut?: boolean;
	} = $props();
</script>

{#if avecActions}
	<PageHeader {title} {description} {...reste}>
		{#snippet actions()}<button type="button" data-testid="action-principale">Nouvelle facture</button>{/snippet}
	</PageHeader>
{:else if avecStatut}
	<PageHeader {title} {description} {...reste}>
		{#snippet status()}<span data-testid="statut">En cours</span>{/snippet}
	</PageHeader>
{:else}
	<PageHeader {title} {description} {...reste} />
{/if}
