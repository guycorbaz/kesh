<!--
  Le bandeau d'un refus qui ne tient pas à un champ (Story 80-1b) : `role="alert"`, avec, après
  une modification concurrente, le bouton « Recharger » (la fiche n'est rechargée qu'au clic).
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Props = {
		message: string;
		/** Montre le bouton « Recharger ». */
		showReload?: boolean;
		onReload?: () => void;
	};
	let { message, showReload = false, onReload }: Props = $props();
</script>

<div
	role="alert"
	class="mb-4 flex items-center justify-between gap-4 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
	data-testid="lease-banner"
>
	<span>{message}</span>
	{#if showReload}
		<Button variant="outline" size="sm" onclick={onReload} data-testid="lease-banner-reload">
			{i18nMsg('leases-banner-reload', 'Recharger')}
		</Button>
	{/if}
</div>
