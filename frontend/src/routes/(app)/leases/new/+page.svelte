<script lang="ts">
	// La création d'un bail : le refus général est un `Notice` (charte ME4, Story 80-1d).
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { parsePositiveSafeInt } from '$lib/shared/navigation/positive-int';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import LeaseForm, { type LeaseFailure } from '$lib/features/leases/LeaseForm.svelte';
	import type { LeaseResponse } from '$lib/features/leases/leases.types';

	// L'objet que propose la fiche de l'immeuble (« Nouveau bail ») ; illisible ou inconnu, il est ignoré.
	const unitId = parsePositiveSafeInt(page.url.searchParams.get('unitId'));

	let banner = $state<LeaseFailure | null>(null);

	function onSaved(saved: LeaseResponse) {
		void goto(`/leases/${saved.id}`);
	}
</script>

<svelte:head>
	<title>{i18nMsg('leases-new-title', 'Nouveau bail')} — Kesh</title>
</svelte:head>

<PageHeader title={i18nMsg('leases-new-title', 'Nouveau bail')} />

{#if banner}
	<div class="mb-4">
		<Notice tone="erreur" data-testid="lease-banner">{banner.message}</Notice>
	</div>
{/if}

<LeaseForm
	proposedUnitId={unitId}
	{onSaved}
	onFailure={(f) => (banner = f)}
	onSubmitStart={() => (banner = null)}
/>
