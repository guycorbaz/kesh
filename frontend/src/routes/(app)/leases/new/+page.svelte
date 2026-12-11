<script lang="ts">
	import { goto } from '$app/navigation';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import LeaseForm, { type LeaseFailure } from '$lib/features/leases/LeaseForm.svelte';
	import LeaseBanner from '$lib/features/leases/LeaseBanner.svelte';
	import type { LeaseResponse } from '$lib/features/leases/leases.types';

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
	<LeaseBanner message={banner.message} />
{/if}

<LeaseForm {onSaved} onFailure={(f) => (banner = f)} onSubmitStart={() => (banner = null)} />
