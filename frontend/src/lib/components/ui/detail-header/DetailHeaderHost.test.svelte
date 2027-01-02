<script lang="ts">
	import { DetailHeader } from './index';

	let props: Record<string, unknown> & { backHref: string; backLabel: string } = $props();
</script>

<DetailHeader {...props}>
	{#snippet status()}<span data-testid="statut">En cours</span>{/snippet}
	{#snippet actions()}<button type="button" data-testid="geste">Archiver</button>{/snippet}
</DetailHeader>
