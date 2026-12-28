<script lang="ts">
	import { onDestroy, onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Pagination from '$lib/components/ui/pagination/pagination.svelte';
	import { openFromRow } from '$lib/shared/navigation/open-from-row';
	import { Eye } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { IconLink } from '$lib/components/ui/icon-link';
	import { Notice } from '$lib/components/ui/notice';
	import {
		createPaymentBatch,
		listPaymentBatches,
	} from '$lib/features/payment-batches/payment-batches.api';
	import {
		canDebitPaymentBatch,
		blockedByCreditorName,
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
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { DATE_MIN, DATE_MAX } from '$lib/shared/utils/date-filtre';
	import { todayLocal } from '$lib/shared/utils/local-date';

	let batches = $state<PaymentBatchListItemResponse[]>([]);
	let openInvoices = $state<SupplierInvoiceListItemResponse[]>([]);
	let bankAccounts = $state<BankAccountSummary[]>([]);
	let loading = $state(true);
	// 105-4 (#2130) : l'avis d'une lecture en échec (la liste, les factures à payer ou les comptes), `''` sinon.
	let loadError = $state('');

	/** Story 106-4 (#906) : cinquante lots par page (charte TA4), sans réglage. */
	const PAGE_SIZE = 50;
	/** Le rang du premier lot de la page affichée ; ne change qu'à la lecture réussie. */
	let offset = $state(0);
	let total = $state(0);
	/**
	 * La lecture d'un changement de page et son échec, à part de celles du montage (105-4) : le
	 * bouton et le formulaire restent, seule la liste dit la lecture ou son échec (fusion des
	 * Epics 105 et 106 dans release/2026-12-18).
	 */
	let pageLoading = $state(false);
	let pageError = $state('');
	/** La page dont la lecture a échoué : *Réessayer* la relit (M3 de la revue d'intégration). */
	let pageErrorOffset = $state(0);
	/** La liste, qui reçoit le focus quand *Réessayer* disparaît. */
	let tableEl = $state<HTMLTableElement>();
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

	/** Story 106-4 (#906) — une page de la liste des lots. */
	function fetchBatches(off: number) {
		return listPaymentBatches({ limit: PAGE_SIZE, offset: off });
	}

	/**
	 * Story 106-4 (#906) — pose la page lue : les lots, le total, `offset` (l'argument) et
	 * l'adresse (`replaceState`, motif de `contacts`), sauf si la page a été quittée.
	 */
	function poserPage(res: Awaited<ReturnType<typeof fetchBatches>>, off: number) {
		batches = res.items;
		total = res.total;
		offset = off;
		if (!detruit) {
			void goto('/payment-batches' + (off ? `?offset=${off}` : ''), {
				replaceState: true,
				keepFocus: true,
				noScroll: true,
			});
		}
	}

	/**
	 * Story 106-4 (#906) — la lecture de la liste seule, appelée explicitement : changement de
	 * page, création d'un lot, réponse perdue. Elle ne pose la page que **si elle est la plus
	 * récente** ; une lecture périmée, qu'elle réussisse ou rejette, se résout sans rien poser ni
	 * signaler. Un échec non périmé rejette.
	 */
	async function load(off: number) {
		const seq = ++requestSeq;
		let res;
		try {
			res = await fetchBatches(off);
		} catch (err) {
			if (seq !== requestSeq) return;
			throw err;
		}
		if (seq !== requestSeq) return;
		poserPage(res, off);
		pageError = '';
	}

	/** L'avis d'une relecture en échec après une réponse perdue (#2139). */
	function rereadErrorText(): string {
		return i18nMsg(
			'payment-batches-reread-error',
			'La liste des lots n’a pas pu être relue : un lot créé peut ne pas y figurer.',
		);
	}

	/**
	 * *Réessayer* : le bouton reste affiché pendant la lecture, sans l'attribut `disabled`, qui lui
	 * retirerait le focus. La lecture réussie retire l'avis et son bouton : le focus passe à la liste,
	 * sauf si l'utilisateur l'a porté ailleurs entre-temps.
	 */
	async function retryPage() {
		if (pageLoading) return;
		await goToPage(pageErrorOffset);
		await tick();
		if (pageError === '' && document.activeElement === document.body) {
			// Sans défilement : l'en-tête fixe cacherait les premiers lots, dont le lot éventuel.
			tableEl?.focus({ preventScroll: true });
		}
	}

	/**
	 * Changement de page : la page précédente reste affichée, `aria-busy`, le temps de la lecture
	 * (« Chargement… » seulement si la liste est vide) ; levé sans condition.
	 */
	async function goToPage(o: number) {
		// L'avis d'un échec précédent reste affiché pendant la lecture ; `load` le lève s'il réussit.
		pageLoading = true;
		try {
			await load(o);
		} catch (err) {
			// L'avis garde la liste et la pagination affichées, avec *Réessayer* (R1720, charte TA7).
			// Formulaire figé : c'est encore le lot éventuel qui manque à la liste, et l'avis le redit.
			pageError =
				etat === 'fige'
					? rereadErrorText()
					: errorMessageOf(
							err,
							i18nMsg(
								'payment-batches-load-error',
								"Les lots de paiement et les données du formulaire n'ont pas pu être chargés.",
							),
						);
			pageErrorOffset = o;
		} finally {
			pageLoading = false;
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
	async function fetchOpenInvoices() {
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
		return [...byId.values()].filter((i) => i.status === 'open');
	}

	async function loadOpenInvoices() {
		openInvoices = await fetchOpenInvoices();
	}

	/**
	 * 105-4 (#2130) : les trois lectures du montage (la liste, les factures à payer, les comptes
	 * sources du formulaire) sont couplées : un seul avis, *Réessayer* les relit toutes. `allSettled` :
	 * l'avis et *Réessayer* n'apparaissent qu'une fois les trois terminées, si bien qu'aucune lecture sœur
	 * ne résout ensuite sur un écran déjà en erreur. Leurs résultats se posent d'un bloc, seulement si
	 * les trois ont réussi : un formulaire sans factures ni comptes ne dirait pas « Aucune facture… » à tort.
	 * Story 106-4 (#906) : la liste se lit à la page `off` (au montage, celle de l'adresse ; à
	 * *Réessayer*, la page affichée) ; une lecture de page encore en vol est périmée.
	 */
	async function loadAll(off: number = offset) {
		loadError = '';
		pageError = '';
		loading = true;
		++requestSeq;
		try {
			const [listed, invoices, accounts] = await Promise.allSettled([
				fetchBatches(off),
				fetchOpenInvoices(),
				listBankAccounts(),
			]);
			if (
				listed.status === 'fulfilled' &&
				invoices.status === 'fulfilled' &&
				accounts.status === 'fulfilled'
			) {
				poserPage(listed.value, off);
				openInvoices = invoices.value;
				// Story 34-11a1 (#972, AC-5) — un compte sans IBAN ne peut pas débiter
				// un `pain.001` : il n'est pas proposé (le serveur le refuse en 409
				// PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN).
				// Story 101-1 (#1843) — ni un compte à IBAN étranger, ni un QR-IBAN (409
				// PAYMENT_BATCH_ACCOUNT_NOT_SWISS / PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN) :
				// `canDebitPaymentBatch` porte la règle.
				// Story 38-11d (AC-1) — ni un compte de prestataire (PayPal), même porteur d'un
				// IBAN : le serveur refuse le lot (409 BANK_ACCOUNT_IS_PROVIDER, 38-11b).
				bankAccounts = withoutProviders(accounts.value).filter(canDebitPaymentBatch);
			} else {
				const failed = [listed, invoices, accounts].find((x) => x.status === 'rejected');
				loadError = errorMessageOf(
					failed?.status === 'rejected' ? failed.reason : undefined,
					i18nMsg(
						'payment-batches-load-error',
						"Les lots de paiement et les données du formulaire n'ont pas pu être chargés.",
					),
				);
				batches = [];
				openInvoices = [];
				bankAccounts = [];
			}
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		// Story 106-4 : la page se lit de l'adresse une seule fois, au montage (aucun effet réactif) ;
		// `?limit=` est ignoré.
		const start = Math.max(0, parseInt(page.url.searchParams.get('offset') ?? '0', 10) || 0);
		void loadAll(start);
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
				// Le lot, s'il existe, apparaît dans la liste ; si la relecture échoue, la liste est
				// périmée et l'avis de page le dit (#2139). *Réessayer* relit la première page.
				// Story 106-4 : retour à la première page, où se trouve le lot éventuel (tri du plus
				// récent). L'adresse perd son `offset` tout de suite : si la relecture échoue, recharger
				// la page (geste du manuel) ramène à la page 1, où se trouve le lot éventuel.
				if (!detruit) {
					void goto('/payment-batches', { replaceState: true, keepFocus: true, noScroll: true });
				}
				// Un avis de page déjà affiché garde son *Réessayer* pendant cette relecture : lui aussi relit la page 1.
				pageErrorOffset = 0;
				void load(0).catch(() => {
					pageError = rereadErrorText();
				});
			} else {
				etat = 'saisie';
				if (isApiError(err)) formError = err.message;
			}
			return;
		}
		lastResult = created;
		// #2297 : aucun lot à cause d'un nom trop long ; la même demande se renvoie une fois le nom corrigé.
		if (!blockedByCreditorName(created)) fSelected = new Set();
		try {
			await load(0);
			// Recharger les factures validées (celles incluses sont maintenant verrouillées).
			await loadOpenInvoices();
			// #2297 : la sélection gardée perd les factures payées ou prises par un autre lot entre-temps,
			// dont la case a disparu ou ne se décoche plus.
			const reglables = new Set(
				openInvoices.filter((i) => !i.openPaymentBatchId).map((i) => i.id),
			);
			fSelected = new Set([...fSelected].filter((id) => reglables.has(id)));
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
	<!-- 105-4 : ni bouton ni formulaire pendant le chargement ni sous l'avis (ils s'appuient sur les lectures
	     qui viennent d'échouer) ; la saisie reste en `$state`. -->
	{#if !loading && !loadError}
		<button
			class="rounded bg-primary px-4 py-2 text-sm text-primary-foreground"
			data-testid="payment-batch-new"
			onclick={() => (showForm = !showForm)}
		>
			{showForm
				? i18nMsg('payment-batches-form-close', 'Fermer')
				: i18nMsg('payment-batches-new', 'Créer un lot de virements')}
		</button>
	{/if}
</div>

{#if showForm && !loading && !loadError}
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
			<div role={blockedByCreditorName(lastResult) ? 'alert' : undefined}>
				<p class="mt-2 text-sm font-medium text-destructive">
					{#if blockedByCreditorName(lastResult)}
						{i18nMsg(
							'payment-batches-none-created-name-too-long',
							"Aucun lot n'a été créé. Raccourcissez d'abord chaque nom signalé ci-dessous, puis créez le lot.",
						)}
					{:else}
						{i18nMsg('payment-batches-rejected', 'Factures non incluses :')}
					{/if}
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
			</div>
		{/if}
	</div>
{/if}

{#if pageError && !loading && !loadError}
	<!-- M3 : l'échec d'un changement de page ne remplace ni la liste ni la pagination. -->
	<Notice tone="erreur" data-testid="payment-batches-page-error">
		{pageError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				class="aria-disabled:cursor-not-allowed aria-disabled:opacity-50"
				data-testid="payment-batches-page-retry"
				aria-disabled={pageLoading}
				aria-busy={pageLoading}
				onclick={() => void retryPage()}
			>
				{i18nMsg('payment-batches-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{/if}

<!-- #2229 : pendant un changement de page, la page précédente et sa pagination restent affichées
     (`aria-busy`) : démonter le bouton cliqué ferait perdre le focus au clavier. -->
{#if loading || (pageLoading && batches.length === 0)}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<!-- 105-4 (#2130, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="payment-batches-load-error">
		{loadError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				data-testid="payment-batches-retry"
				onclick={() => void loadAll()}
			>
				{i18nMsg('payment-batches-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if batches.length === 0}
	<p class="text-sm text-text-muted">
		{i18nMsg('payment-batches-empty', 'Aucun lot de paiement.')}
	</p>
{:else}
	<table
		class="w-full border-collapse text-sm"
		data-testid="payment-batches-table"
		bind:this={tableEl}
		tabindex="-1"
		aria-label={i18nMsg('payment-batches-title', 'Paiements fournisseurs')}
		aria-busy={pageLoading}
	>
		<thead>
			<tr class="border-b text-left text-text-muted">
				<th class="py-2">{i18nMsg('payment-batches-col-id', 'Lot')}</th>
				<th class="py-2">{i18nMsg('payment-batches-col-date', "Exécution")}</th>
				<th class="py-2">{i18nMsg('payment-batches-col-status', 'Statut')}</th>
				<th class="py-2 text-right">{i18nMsg('payment-batches-col-total', 'Total')}</th>
				<th class="py-2 text-right">{i18nMsg('common-actions', 'Actions')}</th>
			</tr>
		</thead>
		<tbody>
			{#each batches as b (b.id)}
				<tr
					class="cursor-pointer border-b hover:bg-surface-hover"
					data-testid="payment-batch-row"
					onclick={(e: MouseEvent) => openFromRow(e, `/payment-batches/${b.id}`)}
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
					<td class="py-2">
						<div class="flex justify-end">
							<IconLink
								href={`/payment-batches/${b.id}`}
								label={i18nMsg('payment-batches-view-aria', 'Voir le lot { $ref }', {
									ref: `#${b.id}`,
								})}
								data-testid="payment-batch-open"
							>
								<Eye class="h-4 w-4" aria-hidden="true" />
							</IconLink>
						</div>
					</td>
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
