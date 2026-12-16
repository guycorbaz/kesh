<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Pagination from '$lib/components/ui/pagination/pagination.svelte';
	import {
		createPaymentBatch,
		listPaymentBatches,
	} from '$lib/features/payment-batches/payment-batches.api';
	import {
		failedItemLabel,
		formatBatchTotal,
		paymentBatchStatusLabel,
	} from '$lib/features/payment-batches/payment-batch-helpers';
	import type {
		CreatePaymentBatchResponse,
		PaymentBatchListItemResponse,
	} from '$lib/features/payment-batches/payment-batches.types';
	import { listSupplierInvoices } from '$lib/features/supplier-invoices/supplier-invoices.api';
	import type { SupplierInvoiceListItemResponse } from '$lib/features/supplier-invoices/supplier-invoices.types';
	import {
		supplierInvoiceLongLabel,
		supplierInvoiceShortLabel,
	} from '$lib/features/supplier-invoices/supplier-invoice-label';
	import { listBankAccounts } from '$lib/features/bank-accounts/bank-accounts.api';
	import { withoutProviders } from '$lib/features/bank-accounts/provider';
	import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
	import { bankAccountOptionLabel } from '$lib/features/bank-accounts/format';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { DATE_MIN, DATE_MAX } from '$lib/shared/utils/date-filtre';
	import { todayLocal } from '$lib/shared/utils/local-date';

	let batches = $state<PaymentBatchListItemResponse[]>([]);
	let openInvoices = $state<SupplierInvoiceListItemResponse[]>([]);
	let bankAccounts = $state<BankAccountSummary[]>([]);
	let loading = $state(true);
	let errorMsg = $state('');

	/** Story 106-4 (#906) : cinquante lots par page (charte TA4), sans réglage. */
	const PAGE_SIZE = 50;
	/** Le rang du premier lot de la page affichée ; ne change qu'à la lecture réussie. */
	let offset = $state(0);
	let total = $state(0);
	/** Le jeton de la dernière lecture : seule la réponse de la plus récente se pose. */
	let requestSeq = 0;
	/**
	 * Vrai une fois la page quittée : `goto` est global, une lecture qui revient après le
	 * départ de l'utilisateur ne doit pas le ramener à la liste en écrivant l'adresse.
	 */
	let detruit = false;
	onDestroy(() => {
		detruit = true;
	});

	let showForm = $state(false);
	/**
	 * Story 73-1b (#1356, D4) — état d'envoi de l'écran, porté par la page (il survit à la
	 * fermeture du formulaire) : `saisie` (formulaire modifiable), `en-vol` (la requête est
	 * partie), `fige` (réponse perdue : le lot a peut-être été créé ; rien ne part avant
	 * « J'ai vérifié… »). Un succès ne fige rien : un autre lot reste possible aussitôt.
	 */
	let etat = $state<'saisie' | 'en-vol' | 'fige'>('saisie');
	let formError = $state('');
	let lastResult = $state<CreatePaymentBatchResponse | null>(null);

	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
	let fBankAccountId = $state<number | null>(null);
	let fExecutionDate = $state(todayLocal());
	let fSelected = $state<Set<number>>(new Set());

	/**
	 * Story 106-4 (#906) — l'unique lecture de la liste, appelée explicitement : montage,
	 * changement de page, création d'un lot, réponse perdue. Elle pose la page, le total,
	 * `offset` (l'argument) et l'adresse (`replaceState`, motif de `contacts`) **seulement si
	 * elle est la plus récente** ; une lecture périmée, qu'elle réussisse ou rejette, se
	 * résout sans rien poser ni signaler. Un échec non périmé rejette.
	 */
	async function load(off: number) {
		const seq = ++requestSeq;
		let res;
		try {
			res = await listPaymentBatches({ limit: PAGE_SIZE, offset: off });
		} catch (err) {
			if (seq !== requestSeq) return;
			throw err;
		}
		if (seq !== requestSeq) return;
		batches = res.items;
		total = res.total;
		offset = off;
		errorMsg = '';
		if (!detruit) {
			void goto('/payment-batches' + (off ? `?offset=${off}` : ''), {
				replaceState: true,
				keepFocus: true,
				noScroll: true,
			});
		}
	}

	/** Changement de page : « Chargement… » le temps de la lecture, `loading` levé sans condition. */
	async function goToPage(o: number) {
		errorMsg = '';
		loading = true;
		try {
			await load(o);
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
	}

	/**
	 * Story v017-4b (#849, AC-27) : le serveur ne rend que les factures validées
	 * (`status=open`, AC-15) — sans quoi brouillons et annulées prendraient la place de
	 * factures à payer dans la fenêtre de 200 ; le filtre client reste en défense. Un seul
	 * site pour la lecture au montage et la relecture après un lot (revue P1, A-5).
	 *
	 * Story v0174-correctifs-3 (#888) : **toutes** les factures validées, non les 200
	 * premières — les pages de 200 (le plafond du serveur) se lisent jusqu'à `total`, et
	 * la lecture s'arrête sur une page vide. Les factures s'accumulent **dédupliquées par
	 * `id`** : une facture validée ou payée par une autre session entre deux pages décale
	 * l'offset et ferait sinon paraître deux fois la même facture (clé de l'`#each`). Une
	 * facture peut alors manquer jusqu'à la relecture suivante — ce qu'aucune lecture par
	 * pages n'évite.
	 */
	async function loadOpenInvoices() {
		const PAGE = 200;
		const byId = new Map<number, SupplierInvoiceListItemResponse>();
		let offset = 0;
		for (;;) {
			const res = await listSupplierInvoices({ limit: PAGE, offset, status: ['open'] });
			for (const inv of res.items) if (!byId.has(inv.id)) byId.set(inv.id, inv);
			offset += res.items.length;
			// `!(offset < total)` plutôt que `offset >= total` : un `total` absent arrête aussi.
			if (res.items.length === 0 || !(offset < res.total)) break;
		}
		openInvoices = [...byId.values()].filter((i) => i.status === 'open');
	}

	onMount(async () => {
		// La page se lit de l'adresse une seule fois, au montage (aucun effet réactif) ; `?limit=` est ignoré.
		const start = Math.max(0, parseInt(page.url.searchParams.get('offset') ?? '0', 10) || 0);
		try {
			const [, , banks] = await Promise.all([load(start), loadOpenInvoices(), listBankAccounts()]);
			// Story 34-11a1 (#972, AC-5) — un compte sans IBAN ne peut pas débiter
			// un `pain.001` : il n'est pas proposé (le serveur le refuse en 409
			// PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN).
			// Story 38-11d (AC-1) — ni un compte de prestataire (PayPal), même porteur d'un
			// IBAN : le serveur refuse le lot (409 BANK_ACCOUNT_IS_PROVIDER, 38-11b).
			bankAccounts = withoutProviders(banks).filter(
				(b) => b.journalAccountId !== null && b.iban !== null,
			);
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
	});

	function toggle(id: number) {
		const next = new Set(fSelected);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		fSelected = next;
	}

	/** « J'ai vérifié, il n'existe pas » : retour à la saisie, sans rien envoyer ; saisie gardée. */
	function resumeEntry() {
		etat = 'saisie';
	}

	async function submit() {
		// Garde synchrone, avant tout `await` (subsume « déjà en vol ») : Entrée, double
		// clic ou écran figé n'envoient rien.
		if (etat !== 'saisie') return;
		formError = '';
		lastResult = null;
		if (!fBankAccountId) {
			formError = i18nMsg('payment-batches-err-bank', 'Sélectionnez un compte bancaire source.');
			return;
		}
		if (fSelected.size === 0) {
			formError = i18nMsg('payment-batches-err-invoices', 'Sélectionnez au moins une facture.');
			return;
		}
		etat = 'en-vol';
		let created: CreatePaymentBatchResponse;
		// L'issue inconnue ne se juge que sur l'échec de l'envoi lui-même (revue P1, V1-1) :
		// les relectures qui suivent un succès sortent de ce `try`.
		try {
			created = await createPaymentBatch({
				bankAccountId: fBankAccountId,
				requestedExecutionDate: fExecutionDate,
				supplierInvoiceIds: [...fSelected],
			});
		} catch (err) {
			if (isSettlementOutcomeUnknown(err)) {
				etat = 'fige';
				// Le lot, s'il existe, apparaît dans la liste ; un échec de la relecture
				// laisse l'avis et la liste telle quelle.
				// Retour à la première page, où se trouve le lot éventuel (tri du plus récent).
				// L'adresse perd son `offset` tout de suite : si la relecture échoue, recharger la page
				// (geste du manuel) ramène à la page 1, où se trouve le lot éventuel.
				if (!detruit) {
					void goto('/payment-batches', { replaceState: true, keepFocus: true, noScroll: true });
				}
				void load(0).catch(() => {});
			} else {
				etat = 'saisie';
				if (isApiError(err)) formError = err.message;
			}
			return;
		}
		lastResult = created;
		fSelected = new Set();
		try {
			await load(0);
			// Recharger les factures validées (celles incluses sont maintenant verrouillées).
			await loadOpenInvoices();
		} catch (err) {
			// Le lot est créé et affiché : l'échec d'une relecture ne fige rien.
			if (isApiError(err)) formError = err.message;
		} finally {
			etat = 'saisie';
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('payment-batches-title', 'Paiements fournisseurs')} — Kesh</title>
</svelte:head>

<div class="mb-6 flex items-center justify-between">
	<h1 class="text-2xl font-semibold">
		{i18nMsg('payment-batches-title', 'Paiements fournisseurs')}
	</h1>
	<button
		class="rounded bg-primary px-4 py-2 text-sm text-primary-foreground"
		data-testid="payment-batch-new"
		onclick={() => (showForm = !showForm)}
	>
		{showForm
			? i18nMsg('payment-batches-form-close', 'Fermer')
			: i18nMsg('payment-batches-new', 'Créer un lot de virements')}
	</button>
</div>

{#if showForm}
	<form
		class="mb-8 space-y-4 rounded border border-border p-4"
		data-testid="payment-batch-form"
		onsubmit={(e) => {
			e.preventDefault();
			submit();
		}}
	>
		<!-- Figé après une issue inconnue (D4). L'avis et la reprise sont HORS du fieldset :
		     un fieldset désactivé désactive aussi les boutons qu'il contient. -->
		<fieldset class="min-w-0 space-y-4" disabled={etat !== 'saisie'}>
		<div class="grid grid-cols-2 gap-4">
			<label class="block text-sm">
				{i18nMsg('payment-batches-field-bank', 'Compte bancaire source')}
				<select
					class="mt-1 w-full rounded border px-2 py-1"
					bind:value={fBankAccountId}
					data-testid="payment-batch-bank-select"
				>
					<option value={null}>—</option>
					{#each bankAccounts as b (b.id)}
						<option value={b.id}>{bankAccountOptionLabel(b)}</option>
					{/each}
				</select>
			</label>
			<label class="block text-sm">
				{i18nMsg('payment-batches-field-date', "Date d'exécution souhaitée")}
				<input
					type="date"
					data-testid="payment-batch-execution-date"
					min={DATE_MIN}
					max={DATE_MAX}
					required
					class="mt-1 w-full rounded border px-2 py-1"
					bind:value={fExecutionDate}
				/>
			</label>
		</div>

		<div>
			<div class="mb-2 text-sm font-medium">
				{i18nMsg('payment-batches-select-invoices', 'Factures à régler par virement')}
			</div>
			{#if openInvoices.length === 0}
				<p class="text-sm text-text-muted">
					{i18nMsg('payment-batches-no-open', 'Aucune facture fournisseur validée à payer.')}
				</p>
			{:else}
				<div class="max-h-64 overflow-y-auto rounded border">
					{#each openInvoices as inv (inv.id)}
						<!-- Story 96-9 (#1879) : une facture déjà dans un lot créé reste visible, sa case
						     est inactive, et la phrase entière renvoie au lot. Le serveur reste le seul
						     juge (`ALREADY_IN_GENERATED_BATCH`) : la liste peut être antérieure au lot. -->
						<label
							class="flex items-center gap-2 border-b px-2 py-1 text-sm last:border-0"
							class:text-text-muted={inv.openPaymentBatchId != null}
						>
							<input
								type="checkbox"
								checked={fSelected.has(inv.id)}
								disabled={inv.openPaymentBatchId != null}
								onchange={() => toggle(inv.id)}
								data-testid="payment-batch-invoice-checkbox"
							/>
							<span class="flex-1">{supplierInvoiceLongLabel(inv)} — {inv.contactName}</span>
							{#if inv.openPaymentBatchId != null}
								<a
									class="text-primary underline"
									href={`/payment-batches/${inv.openPaymentBatchId}`}
									data-testid="payment-batch-invoice-in-batch"
								>
									{i18nMsg('payment-batches-invoice-in-batch', 'Déjà dans le lot n° { $batch }', {
										batch: inv.openPaymentBatchId,
									})}
								</a>
							{/if}
							<span class="tabular-nums">{formatBatchTotal(inv.totalAmount)}</span>
						</label>
					{/each}
				</div>
			{/if}
		</div>
		</fieldset>

		{#if etat === 'fige'}
			<div class="space-y-2" data-testid="payment-batch-unknown-outcome" role="alert">
				<p class="text-sm text-destructive">
					{i18nMsg(
						'payment-batches-unknown-outcome',
						'Le lot a peut-être été créé : vérifiez dans la liste ci-dessous avant de recommencer.',
					)}
				</p>
				<button
					type="button"
					class="rounded border border-border px-3 py-1 text-sm"
					data-testid="payment-batch-resume-entry"
					onclick={resumeEntry}
				>
					{i18nMsg(
						'payment-batches-resume-entry',
						'J’ai vérifié, il n’existe pas — reprendre la saisie',
					)}
				</button>
			</div>
		{:else if formError}
			<p class="text-sm text-destructive" data-testid="payment-batch-form-error">{formError}</p>
		{/if}

		<button
			type="submit"
			class="rounded bg-primary px-4 py-2 text-sm text-primary-foreground disabled:cursor-not-allowed disabled:opacity-50"
			data-testid="payment-batch-submit"
			disabled={etat !== 'saisie'}
		>
			{etat === 'en-vol' ? '…' : i18nMsg('payment-batches-generate', 'Créer le lot')}
		</button>
	</form>
{/if}

{#if lastResult}
	<div class="mb-6 rounded border border-border p-4" data-testid="payment-batch-result">
		{#if lastResult.batch}
			<p class="text-sm">
				{i18nMsg('payment-batches-created', 'Lot créé')} —
				<a class="text-primary underline" href={`/payment-batches/${lastResult.batch.id}`}>
					{i18nMsg('payment-batches-open', 'ouvrir et télécharger le fichier')}
				</a>
			</p>
		{/if}
		{#if lastResult.failed.length > 0}
			<p class="mt-2 text-sm font-medium text-destructive">
				{i18nMsg('payment-batches-rejected', 'Factures non incluses :')}
			</p>
			<ul class="ml-4 list-disc text-sm text-destructive">
				{#each lastResult.failed as f (f.supplierInvoiceId)}
					<li>
						{supplierInvoiceShortLabel(
							openInvoices.find((i) => i.id === f.supplierInvoiceId) ?? { id: f.supplierInvoiceId },
						)} — {failedItemLabel(f.errorCode, f.details)}
					</li>
				{/each}
			</ul>
		{/if}
	</div>
{/if}

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if errorMsg}
	<p class="text-sm text-destructive">{errorMsg}</p>
{:else if batches.length === 0}
	<p class="text-sm text-text-muted">
		{i18nMsg('payment-batches-empty', 'Aucun lot de paiement.')}
	</p>
{:else}
	<table class="w-full border-collapse text-sm" data-testid="payment-batches-table">
		<thead>
			<tr class="border-b text-left text-text-muted">
				<th class="py-2">{i18nMsg('payment-batches-col-id', 'Lot')}</th>
				<th class="py-2">{i18nMsg('payment-batches-col-date', "Exécution")}</th>
				<th class="py-2">{i18nMsg('payment-batches-col-status', 'Statut')}</th>
				<th class="py-2 text-right">{i18nMsg('payment-batches-col-total', 'Total')}</th>
			</tr>
		</thead>
		<tbody>
			{#each batches as b (b.id)}
				<tr
					class="cursor-pointer border-b hover:bg-surface-hover"
					data-testid="payment-batch-row"
					onclick={() => goto(`/payment-batches/${b.id}`)}
				>
					<td class="py-2 font-mono">#{b.id}</td>
					<!-- Story v0171 (#871) : date en forme suisse. -->
					<td class="py-2">{formatSwissDate(b.requestedExecutionDate)}</td>
					<td class="py-2">
						{paymentBatchStatusLabel(b.status)}
						<!-- Story 89-1 (AC 14) — la marque de l'état du fichier. -->
						{#if b.pain001FileState === 'downloaded'}
							<span
								class="ml-2 text-xs text-text-muted"
								data-testid="payment-batch-row-file-state"
								data-state="downloaded"
							>
								{i18nMsg('payment-batches-mark-downloaded', 'fichier téléchargé')}
							</span>
						{:else if b.pain001FileState === 'unknown'}
							<span
								class="ml-2 text-xs text-text-muted"
								data-testid="payment-batch-row-file-state"
								data-state="unknown"
							>
								{i18nMsg('payment-batches-mark-unknown', 'téléchargement inconnu')}
							</span>
						{/if}
					</td>
					<td class="py-2 text-right">{formatBatchTotal(b.totalAmount)}</td>
				</tr>
			{/each}
		</tbody>
	</table>
	<!-- Story 106-4 (D4) : sous l'avis « réponse perdue », la pagination est bloquée (un
	     `fieldset` désactivé désactive ses boutons) : passer en page 2 ferait perdre de vue la
	     tête de la liste, où se trouve le lot éventuel. -->
	<fieldset class="contents" disabled={etat === 'fige'}>
		<Pagination
			{total}
			{offset}
			limit={PAGE_SIZE}
			count={total > 1
				? i18nMsg('payment-batches-count-other', '{ $count } lots', { count: total })
				: i18nMsg('payment-batches-count-one', '{ $count } lot', { count: total })}
			onoffset={(o) => goToPage(o)}
			data-testid="payment-batches"
		/>
	</fieldset>
{/if}
