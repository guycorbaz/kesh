<script lang="ts">
	import BankProfileList from '$lib/features/bank-import/BankProfileList.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';

	// #2112 : ces mutations sont Comptable+ ; le masquage ne protège rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);
</script>

<svelte:head>
	<title>{i18nMsg('bank-import-profile-labels-page-title', 'Profils bancaires CSV')} — Kesh</title>
</svelte:head>

<h1 data-testid="bank-import-profile-page-title" class="text-2xl font-semibold">
	{i18nMsg('bank-import-profile-labels-page-title', 'Profils bancaires CSV')}
</h1>

{#if canWrite}
	<div class="mt-4">
		<a
			href="/bank-import/profiles/new"
			data-testid="bank-import-profile-new-link"
			class="rounded bg-primary px-4 py-2 text-white"
		>
			{i18nMsg('bank-import-profile-labels-new-profile', 'Nouveau profil')}
		</a>
	</div>
{/if}

<div class="mt-6">
	<BankProfileList {canWrite} />
</div>
