<script lang="ts">
	import { onMount } from 'svelte';
	import BankImportUpload from '$lib/features/bank-import/BankImportUpload.svelte';
	import BankImportList from '$lib/features/bank-import/BankImportList.svelte';
	import { listBankImports } from '$lib/features/bank-import/bank-import.api';
	import { apiClient } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { BankImportResponse } from '$lib/features/bank-import/bank-import.types';
	import type { BankAccountOptionSource } from '$lib/features/bank-accounts/format';
	import type { CompanyCurrentResponse } from '$lib/features/settings/settings.types';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { Notice } from '$lib/components/ui/notice';
	import { Button } from '$lib/components/ui/button';
	import { Pagination } from '$lib/components/ui/pagination';
	import { errorMessageOf } from '$lib/shared/utils/error-message';

	// Story v016-2b (#816, AC-19) puis 111-5 (#2182) — l'écriture (zone de dépôt, lien de saisie), pour
	// l'Admin et le Comptable seulement (critère de `require_comptable_role`) ; `/bank-import/manual`
	// renvoie les autres rôles (`+page.ts`). Le Consultation garde la liste des imports.
	let canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);

	// Story 26-2b (#622, C-26-2-18) — type partagé : `description` obligatoire.
	let bankAccounts = $state<Array<BankAccountOptionSource & { id: number }>>([]);
	let imports = $state<BankImportResponse[]>([]);

	/** La taille d'une page (120-7b, #2301) : la liste s'arrêtait au vingtième import sans le dire. */
	const PAR_PAGE = 50;
	let total = $state(0);
	let offset = $state(0);

	// Story 105-5 (#2128, charte TA7, variante B décidée par Guy le 2026-12-16) — deux lectures indépendantes,
	// chacune avec son chargement et son avis : la société (les comptes du formulaire d'envoi) et la liste des
	// imports précédents. Le lien de saisie à la main ne dépend d'aucune des deux.
	let companyLoading = $state(true);
	let companyError = $state('');
	let listLoading = $state(true);
	let listError = $state('');
	// Jeton de la liste : ses quatre déclencheurs (montage, changement de page, *Réessayer*, relecture d'après un
	// import) peuvent se croiser, la liste et le formulaire restant rendus pendant la lecture. La société n'en a pas besoin : montage et
	// *Réessayer* seulement, et le bouton disparaît sous le chargement.
	let listSeq = 0;

	// `/api/v1/companies/current` porte les comptes bancaires (Story 1-9).
	async function loadCompany(): Promise<void> {
		companyError = '';
		companyLoading = true;
		try {
			const company = await apiClient.get<CompanyCurrentResponse>('/api/v1/companies/current');
			bankAccounts = company.bankAccounts ?? [];
		} catch (err) {
			companyError = errorMessageOf(
				err,
				i18nMsg('bank-import-company-load-error', "Les comptes bancaires n'ont pas pu être chargés."),
			);
		} finally {
			companyLoading = false;
		}
	}

	/** Le repli de l'avis de la liste, lu à chaque erreur (jamais figé au montage : la langue peut changer). */
	function messageChargementListe(): string {
		return i18nMsg('bank-import-list-load-error', "Les imports précédents n'ont pas pu être chargés.");
	}

	/**
	 * Lit la page de rang `off` des imports précédents, retenue aussitôt : *Réessayer* relit la page demandée en
	 * dernier. La page affichée reste pendant la lecture ; après un échec, plus rien n'est affiché, et la
	 * relecture montre le chargement.
	 */
	async function loadImports(off = 0): Promise<void> {
		const seq = ++listSeq;
		offset = off;
		listError = '';
		listLoading = true;
		try {
			const list = await listBankImports(undefined, PAR_PAGE, off);
			if (seq !== listSeq) return;
			// Des imports supprimés entre-temps ont vidé la page : lire la dernière qui reste.
			const derniere = Math.floor((list.total - 1) / PAR_PAGE) * PAR_PAGE;
			if (list.items.length === 0 && list.total > 0 && derniere < off) {
				await loadImports(derniere);
				return;
			}
			imports = list.items;
			total = list.total;
		} catch (err) {
			if (seq !== listSeq) return;
			listError = errorMessageOf(err, messageChargementListe());
			imports = [];
			total = 0;
		} finally {
			if (seq === listSeq) listLoading = false;
		}
	}

	onMount(() => {
		// Les deux lectures partent ensemble : aucune n'attend l'autre.
		if (canWrite) void loadCompany();
		void loadImports();
	});

	/** Le nouvel import est en tête de la première page. */
	function onSuccess(): void {
		void loadImports();
	}
</script>

<svelte:head>
	<title>{i18nMsg('bank-import-labels-page-title', 'Import de relevés bancaires')} — Kesh</title>
</svelte:head>

<h1 class="text-2xl font-semibold text-text" data-testid="bank-import-page-title">
	{i18nMsg('bank-import-labels-page-title', 'Import de relevés bancaires')}
</h1>

{#if canWrite}
<div class="mt-6">
	{#if companyLoading}
		<p class="text-text-muted" data-testid="bank-import-company-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if companyError}
		<Notice tone="erreur" data-testid="bank-import-company-load-error">
			{companyError}
			{#snippet action()}
				<Button variant="outline" size="sm" data-testid="bank-import-company-retry" onclick={() => loadCompany()}>
					{i18nMsg('bank-import-company-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	{:else}
		<BankImportUpload {bankAccounts} {onSuccess} />
	{/if}
</div>
{/if}

{#if canWrite}
	<p class="mt-4 text-sm">
		<a href="/bank-import/manual" class="text-primary underline" data-testid="bank-import-manual-link">
			{i18nMsg('bank-import-manual-link', 'Saisir un relevé à la main')}
		</a>
	</p>
{/if}

<section class="mt-10">
	<h2 class="text-lg font-semibold">
		{i18nMsg('bank-import-labels-list-title', 'Imports précédents')}
	</h2>
	<!-- La liste et la pagination restent montées pendant une lecture : le bouton actionné garde le focus. -->
	{#if listLoading && imports.length === 0}
		<p class="text-text-muted" data-testid="bank-import-list-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if listError}
		<Notice tone="erreur" data-testid="bank-import-list-load-error">
			{listError}
			{#snippet action()}
				<Button variant="outline" size="sm" data-testid="bank-import-list-retry" onclick={() => loadImports(offset)}>
					{i18nMsg('bank-import-list-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	{:else}
		<BankImportList {imports} />
		{#if imports.length > 0}
			<Pagination
				{total}
				{offset}
				limit={PAR_PAGE}
				count={total > 1
					? i18nMsg('bank-import-list-count-other', '{ $count } imports', { count: total })
					: i18nMsg('bank-import-list-count-one', '{ $count } import', { count: total })}
				onoffset={(o) => void loadImports(o)}
				data-testid="bank-imports"
			/>
		{/if}
	{/if}
</section>
