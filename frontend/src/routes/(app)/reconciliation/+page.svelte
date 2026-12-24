<!--
  Story 8-4 (FR44) — Page de réconciliation : Kesh propose, l'utilisateur accepte.
  Sélection du compte bancaire + liste des propositions de rapprochement.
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
	import { Notice } from '$lib/components/ui/notice';
	import { Button } from '$lib/components/ui/button';
	import { errorMessageOf } from '$lib/shared/utils/error-message';

	// Story 26-2b (#622, C-26-2-18) — type partagé : `description` obligatoire.
	let bankAccounts = $state<Array<BankAccountOptionSource & { id: number }>>([]);
	let selectedId = $state<number | null>(null);
	let loading = $state(true);
	// Story 105-5 (#2125, charte TA7) : texte de l'avis de lecture, '' si aucune erreur. Pas de jeton : un seul
	// déclencheur (le montage), et *Réessayer* disparaît sous le chargement dès le clic ; deux lectures ne se
	// croisent pas.
	let loadError = $state('');

	async function load(): Promise<void> {
		loadError = '';
		loading = true;
		try {
			const company = await apiClient.get<CompanyCurrentResponse>('/api/v1/companies/current');
			// Story 38-11d (AC-1) — un compte de prestataire (PayPal, Wise, Stripe) se
			// rapproche par sa page. Depuis la Story 74-1 (#1468), le serveur refuse aussi
			// la réconciliation générique d'un tel compte : ce filtre n'est plus la seule
			// barrière, il évite à l'écran d'offrir un compte que le serveur refuserait.
			bankAccounts = withoutProviders(company.bankAccounts ?? []);
			if (bankAccounts.length > 0) selectedId = bankAccounts[0].id;
		} catch (err) {
			// Une erreur de lecture n'est jamais « aucun compte » : un avis, avec *Réessayer*.
			loadError = errorMessageOf(
				err,
				i18nMsg('reconciliation-load-error', "Les comptes bancaires n'ont pas pu être chargés."),
			);
		} finally {
			loading = false;
		}
	}

	onMount(load);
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
		'Propositions de rapprochement entre transactions et factures : rien n’est écrit tant que vous n’acceptez pas.',
	)}
</p>

{#if loading}
	<p class="mt-4 text-text-muted" data-testid="reconciliation-page-loading">…</p>
{:else if loadError}
	<div class="mt-4">
		<Notice tone="erreur" data-testid="reconciliation-load-error">
			{loadError}
			{#snippet action()}
				<Button variant="outline" size="sm" data-testid="reconciliation-retry" onclick={() => load()}>
					{i18nMsg('reconciliation-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	</div>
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
