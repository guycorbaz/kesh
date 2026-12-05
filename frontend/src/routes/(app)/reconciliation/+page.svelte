<!--
  Story 8-4 (FR44) — Page de réconciliation automatique.
  Sélection du compte bancaire + liste des propositions matching.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import ReconciliationProposals from '$lib/features/reconciliation/ReconciliationProposals.svelte';
	import { apiClient } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		bankAccountOptionLabel,
		type BankAccountOptionSource,
	} from '$lib/features/bank-accounts/format';
	import type { CompanyCurrentResponse } from '$lib/features/settings/settings.types';
	import { withoutProviders } from '$lib/features/bank-accounts/provider';

	// Story 26-2b (#622, C-26-2-18) — type partagé : `description` obligatoire.
	let bankAccounts = $state<Array<BankAccountOptionSource & { id: number }>>([]);
	let selectedId = $state<number | null>(null);
	let loading = $state(true);

	onMount(async () => {
		try {
			const company = await apiClient.get<CompanyCurrentResponse>('/api/v1/companies/current');
			// Story 38-11d (AC-1) — un compte de prestataire (PayPal, Wise, Stripe) se
			// rapproche par sa page. Depuis la Story 74-1 (#1468), le serveur refuse aussi
			// la réconciliation générique d'un tel compte : ce filtre n'est plus la seule
			// barrière, il évite à l'écran d'offrir un compte que le serveur refuserait.
			bankAccounts = withoutProviders(company.bankAccounts ?? []);
			if (bankAccounts.length > 0) selectedId = bankAccounts[0].id;
		} catch {
			bankAccounts = [];
		}
		loading = false;
	});
</script>

<svelte:head>
	<title>{i18nMsg('reconciliation-page-title', 'Réconciliation')} - Kesh</title>
</svelte:head>

<h1 class="text-2xl font-semibold text-text">
	{i18nMsg('reconciliation-page-title', 'Réconciliation')}
</h1>
<p class="mt-2 text-sm text-text-muted">
	{i18nMsg(
		'reconciliation-page-subtitle',
		'Propositions automatiques de matching transaction ↔ facture.',
	)}
</p>

{#if loading}
	<p class="mt-4 text-text-muted">…</p>
{:else if bankAccounts.length === 0}
	<p class="mt-4 text-text-muted" data-testid="reconciliation-no-account">
		{i18nMsg(
			'reconciliation-labels-no-account',
			'Aucun compte bancaire configuré.',
		)}
	</p>
{:else}
	<div class="mt-4 mb-6">
		<label class="mb-1 block text-sm" for="bank-account-select">
			{i18nMsg('reconciliation-labels-account-select', 'Compte bancaire')}
		</label>
		<select
			id="bank-account-select"
			class="rounded border border-text px-3 py-2"
			bind:value={selectedId}
			data-testid="bank-account-select"
		>
			{#each bankAccounts as ba (ba.id)}
				<option value={ba.id}>{bankAccountOptionLabel(ba)}</option>
			{/each}
		</select>
	</div>
	{#if selectedId}
		{#key selectedId}
			<ReconciliationProposals bankAccountId={selectedId} />
		{/key}
	{/if}
{/if}
