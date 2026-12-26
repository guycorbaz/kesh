<!--
  Story 84-5 (AC-21, AC-22) — la section « Concordance annuelle » de la vue « année » de l'écran du
  décompte (montée par `VatFilingSection`, propriétaire de la liste de l'année). Elle lit
  `GET …/annual-reconciliation?year=` à chaque changement d'année et à chaque relecture demandée
  (`refreshToken`), et rend, dans l'ordre : les délais, ce qui manque, les notices, le tableau par
  chiffre (Déposé, Grand livre, Différence ; *Déclaré par la concordance* une fois déposée), les
  différences par période (repliées), les lignes du delta (repliées), puis les gestes.

  Le serveur est seul juge : l'écran ne calcule aucun montant (chaînes décimales, formateur suisse),
  n'emploie aucun `@html`, et chaque état se dit en texte (jamais par la couleur seule). Les gestes
  d'écriture ne paraissent que pour `canWriteVatReturns` ; le XML se télécharge pour tous les rôles,
  comme dans le panneau de la période (84-3b). Une réponse dont l'année n'est plus celle de l'état
  est ignorée (jeton de requête).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { buildVatFormSearch } from '$lib/features/vat-form/vat-form-url';
	import {
		vatFormActivityLineLabel,
		vatFormBoxLabelFor,
		vatFormNetRateText,
		vatFormRateLineLabel,
		vatFormUnavailableLabel,
		VAT_FORM_UNAVAILABLE_LABELS,
	} from '$lib/features/vat-form/vat-form-labels';
	import VatReturnXmlButton from './VatReturnXmlButton.svelte';
	import VatReturnFileDialog from './VatReturnFileDialog.svelte';
	import VatReturnDeleteDialog from './VatReturnDeleteDialog.svelte';
	import VatReturnDocumentsPanel from './VatReturnDocumentsPanel.svelte';
	import VatReturnSettlementPanel from './VatReturnSettlementPanel.svelte';
	import VatReturnPaymentPanel from './VatReturnPaymentPanel.svelte';
	import { createAnnualReconciliation, getAnnualReconciliation, getVatReturn } from './vat-returns.api';
	import { canWriteVatReturns } from './vat-returns-access';
	import { vatReturnStatusLabel } from './vat-returns-labels';
	import {
		nonZeroRateLines,
		splitByDifference,
		vatAnnualBlockingItems,
		vatAnnualDeadlineFiscalYear,
		vatAnnualDeadlineStatusLabel,
		vatAnnualDeadlineText,
		vatAnnualLineKey,
		vatAnnualNoticeLabel,
		vatAnnualPeriodLabel,
		vatAnnualStaleBasisChangedLabel,
		vatAnnualStaleBlockingLabels,
	} from './vat-annual';
	import type {
		VatAnnualFigure,
		VatAnnualReconciliation,
		VatAnnualTotal,
		VatReturnDetail,
		VatReturnStaleDetails,
	} from './vat-returns.types';

	interface Props {
		/** L'année affichée. */
		year: number;
		/** Change à chaque relecture de la liste de l'année : la section se relit aussi. */
		refreshToken?: number;
		/** Un geste de la section a réussi : la liste de l'année se relit (statuts des périodes). */
		onChanged?: () => void;
	}

	let { year, refreshToken = 0, onChanged }: Props = $props();

	let data = $state<VatAnnualReconciliation | null>(null);
	let loadError = $state<string | null>(null);
	let unavailable = $state<string | null>(null);
	let draft = $state<VatReturnDetail | null>(null);
	let draftError = $state<string | null>(null);
	let preparing = $state(false);
	let prepareError = $state<string | null>(null);
	/** Message d'un refus qui a fermé un dialogue (la section est relue). */
	let message = $state<string | null>(null);
	let fileOpen = $state(false);
	let deleteOpen = $state(false);

	let seq = 0;
	let draftSeq = 0;

	const canWrite = $derived(canWriteVatReturns(authState.currentUser?.role));
	const shown = $derived(data !== null && data.year === year ? data : null);
	const filedId = $derived(shown?.annual?.filedId ?? null);
	const draftId = $derived(shown?.annual?.draftId ?? null);
	const isFiled = $derived(filedId !== null);
	const periodicity = $derived(shown ? String(shown.periodicity) : '');
	const blockingItems = $derived(shown ? vatAnnualBlockingItems(shown.blocking, shown.year, periodicity) : []);
	const figuresSplit = $derived(shown ? splitByDifference(shown.figures) : { different: [], same: [] });
	const supplies = $derived(shown ? nonZeroRateLines(shown.suppliesPerRate) : []);
	const acquisitions = $derived(shown ? nonZeroRateLines(shown.acquisitions) : []);
	/** Story 86-5b (AC-15) — les lignes par activité qui diffèrent (méthode simple). */
	const activites = $derived(shown ? nonZeroRateLines(shown.suppliesPerActivity ?? []) : []);
	/** Story 86-5b (passe P2, M1) — la méthode de l'année est simple : les totaux parlent de crédit d'impôt. */
	const simple = $derived(shown !== null && isSimpleVatMethod(shown.method));

	/**
	 * Story 86-5b (AC-15) — les lignes du tableau, **une seule forme** : libellé et taux déjà
	 * calculés (taux par la règle unique, AC-26 ; rendu d'un bloc, revue P1 T2-L1), ventes par taux,
	 * puis activités, puis acquisitions.
	 */
	const lignesDuTableau = $derived([
		...supplies.map((l, i) => ({
			key: `supply-${l.box}-${l.category}-${l.rate}-${i}`,
			testId: `vat-returns-annual-rate-supply-${l.box}`,
			label: `${l.box} ${vatFormRateLineLabel('supply', l.category)}`,
			taux: libelleTaux(l.rate, i18nLocale()),
			l,
		})),
		...activites.map((l, i) => ({
			key: `activity-${l.activityId}-${l.rate}-${i}`,
			testId: `vat-returns-annual-activity-${l.activityId}`,
			label: vatFormActivityLineLabel(l),
			taux: vatFormNetRateText(l.rate),
			l,
		})),
		...acquisitions.map((l, i) => ({
			key: `acquisition-${l.box}-${l.category}-${l.rate}-${i}`,
			testId: `vat-returns-annual-rate-acquisition-${l.box}`,
			label: `${l.box} ${vatFormRateLineLabel('acquisition', l.category)}`,
			taux: libelleTaux(l.rate, i18nLocale()),
			l,
		})),
	]);

	/** Lit la concordance de l'année ; une réponse tardive est ignorée. */
	async function load(y: number): Promise<void> {
		const s = ++seq;
		loadError = null;
		unavailable = null;
		try {
			const r = await getAnnualReconciliation(y);
			if (s !== seq || y !== year) return;
			data = r ?? null;
		} catch (e) {
			if (s !== seq || y !== year) return;
			data = null;
			const reason = isApiError(e) && e.status === 409 ? (e.details as { reason?: unknown } | undefined)?.reason : undefined;
			if (typeof reason === 'string' && reason in VAT_FORM_UNAVAILABLE_LABELS) unavailable = vatFormUnavailableLabel(reason);
			else loadError = errorMessageOf(e);
		}
	}

	/** Lit le brouillon de la concordance (sa `version` sert au dépôt et à la suppression). */
	async function loadDraft(id: number): Promise<void> {
		const s = ++draftSeq;
		draftError = null;
		try {
			const d = await getVatReturn(id);
			if (s !== draftSeq || draftId !== id) return;
			draft = d;
		} catch (e) {
			if (s !== draftSeq || draftId !== id) return;
			if (isApiError(e) && e.status === 404) {
				void relire();
				return;
			}
			draftError = errorMessageOf(e);
		}
	}

	/** Relit la section et la liste de l'année après un geste. */
	function relire(): void {
		void load(year);
		onChanged?.();
	}

	let lastKey: string | null = null;
	// La concordance : à chaque changement d'année ou de jeton de relecture.
	$effect(() => {
		const key = `${year}/${refreshToken}`;
		untrack(() => {
			if (key === lastKey) return;
			const memeAnnee = lastKey !== null && lastKey.startsWith(`${year}/`);
			lastKey = key;
			if (!memeAnnee) {
				data = null;
				draft = null;
			}
			void load(year);
		});
	});

	let lastDraftId: number | null = null;
	// Le brouillon : quand la réponse en désigne un autre.
	$effect(() => {
		const id = draftId;
		untrack(() => {
			if (id === lastDraftId) return;
			lastDraftId = id;
			draft = null;
			if (id !== null) void loadDraft(id);
		});
	});

	const RELIRE_APRES_REFUS = new Set([
		'VAT_RETURN_DRAFT_EXISTS',
		'VAT_RETURN_ALREADY_FILED',
		'VAT_ANNUAL_RECONCILIATION_NOT_READY',
	]);

	async function preparer(): Promise<void> {
		if (preparing || !shown?.ready) return;
		preparing = true;
		prepareError = null;
		message = null;
		try {
			await createAnnualReconciliation(year);
			relire();
		} catch (e) {
			prepareError = errorMessageOf(e);
			if (isApiError(e) && RELIRE_APRES_REFUS.has(e.code)) relire();
		} finally {
			preparing = false;
		}
	}

	function surDepot(): void {
		fileOpen = false;
		relire();
	}

	function surSuppression(): void {
		deleteOpen = false;
		relire();
	}

	function surConflit(m: string): void {
		fileOpen = false;
		deleteOpen = false;
		message = m;
		relire();
	}

	function montant(v: string | null | undefined): string {
		return v === null || v === undefined ? '—' : formatReportAmount(String(v));
	}

	function adresse(n: number): string {
		return `?${buildVatFormSearch({ year, period: n, box: null, rate: null })}`;
	}

	function aller(e: MouseEvent, n: number): void {
		if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
		e.preventDefault();
		void goto(adresse(n), { keepFocus: true, noScroll: true });
	}


	function staleLabels(blocking: NonNullable<VatReturnStaleDetails['blocking']>): string[] {
		return vatAnnualStaleBlockingLabels(blocking, year, periodicity);
	}

	/** Imprime le tableau des différences seul (feuille de style d'impression). */
	function imprimer(): void {
		const body = document.body;
		body.classList.add('vat-annual-printing');
		const fin = () => {
			body.classList.remove('vat-annual-printing');
			window.removeEventListener('afterprint', fin);
		};
		window.addEventListener('afterprint', fin);
		try {
			window.print();
		} finally {
			// Certains navigateurs n'émettent pas `afterprint` : la classe ne reste pas.
			setTimeout(fin, 0);
		}
	}
</script>

{#snippet ligneDeChiffre(f: VatAnnualFigure)}
	<tr data-testid="vat-returns-annual-figure-{f.box}" data-box={f.box}>
		<th scope="row" class="px-2 py-1 text-left font-normal">{f.box} {vatFormBoxLabelFor(f.box, shown?.method ?? '')}</th>
		<td class="px-2 py-1 text-right tabular-nums">{montant(f.filed)}</td>
		<td class="px-2 py-1 text-right tabular-nums">{montant(f.ledger)}</td>
		<td class="px-2 py-1 text-right tabular-nums font-medium">{montant(f.delta)}</td>
		{#if isFiled}
			<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-returns-annual-figure-{f.box}-declared">{montant(f.declared)}</td>
		{/if}
	</tr>
{/snippet}

{#snippet ligneDeTotal(testId: string, label: string, t: VatAnnualTotal, declared: boolean)}
	<tr data-testid={testId}>
		<th scope="row" class="px-2 py-1 text-left">{label}</th>
		<td class="px-2 py-1 text-right tabular-nums">{montant(t.filed)}</td>
		<td class="px-2 py-1 text-right tabular-nums">{montant(t.ledger)}</td>
		<td class="px-2 py-1 text-right tabular-nums font-medium">{montant(t.delta)}</td>
		{#if isFiled}
			<td class="px-2 py-1 text-right tabular-nums">{declared ? montant(t.declared) : ''}</td>
		{/if}
	</tr>
{/snippet}

{#snippet entetes()}
	<thead>
		<tr class="border-b">
			<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-box', 'Chiffre')}</th>
			<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-filed', 'Déposé')}</th>
			<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-ledger', 'Grand livre')}</th>
			<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-delta', 'Différence')}</th>
			{#if isFiled}
				<th scope="col" class="px-2 py-1 text-right" data-testid="vat-returns-annual-col-declared"
					>{i18nMsg('vat-returns-annual-col-declared', 'Déclaré par la concordance')}</th
				>
			{/if}
		</tr>
	</thead>
{/snippet}

{#snippet lignesParTaux(lines: typeof lignesDuTableau)}
	{#each lines as { key, testId, label, taux, l } (key)}
		<tr data-testid={testId}>
			<th scope="row" class="px-2 py-1 text-left font-normal"
				>{label} <span class="whitespace-nowrap" data-testid="vat-returns-annual-line-rate">{taux}</span></th
			>
			<td class="px-2 py-1 text-right tabular-nums">{montant(l.filedBase)}</td>
			<td class="px-2 py-1 text-right tabular-nums">{montant(l.ledgerBase)}</td>
			<td class="px-2 py-1 text-right tabular-nums font-medium">{montant(l.deltaBase)}</td>
			<td class="px-2 py-1 text-right tabular-nums">{montant(l.filedTax)}</td>
			<td class="px-2 py-1 text-right tabular-nums">{montant(l.ledgerTax)}</td>
			<td class="px-2 py-1 text-right tabular-nums font-medium">{montant(l.deltaTax)}</td>
		</tr>
	{/each}
{/snippet}

<section class="space-y-4 rounded border p-4" data-testid="vat-returns-annual" aria-labelledby="vat-returns-annual-title">
	<h2 id="vat-returns-annual-title" class="text-lg font-semibold">
		{i18nMsg('vat-returns-annual-title', 'Concordance annuelle { $year }', { year })}
	</h2>
	<!-- Story 86-5b (passe P2, M2) : l'année civile entière, non la période affichée plus bas. -->
	<p class="text-sm text-muted-foreground" data-testid="vat-returns-annual-span">
		{i18nMsg('vat-returns-annual-span', 'Année civile entière, toutes les périodes : du { $from } au { $till }.', {
			from: formatSwissDate(`${year}-01-01`),
			till: formatSwissDate(`${year}-12-31`),
		})}
	</p>

	{#if message}
		<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-annual-message">{message}</p>
	{/if}

	{#if unavailable}
		<p class="text-sm" data-testid="vat-returns-annual-unavailable">
			{i18nMsg('vat-returns-annual-unavailable', 'La concordance annuelle ne s’établit pas pour cette année : { $reason }.', {
				reason: unavailable,
			})}
		</p>
	{:else if loadError}
		<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-annual-error">{loadError}</p>
	{:else if !shown}
		<p class="text-sm" data-testid="vat-returns-annual-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else}
		<!-- (1) Les délais. -->
		<div class="space-y-1" data-testid="vat-returns-annual-deadlines">
			<h3 class="font-medium">{i18nMsg('vat-returns-annual-deadlines-title', 'Délais de correction')}</h3>
			{#if shown.deadlines.length === 0}
				<p class="text-sm text-muted-foreground" data-testid="vat-returns-annual-deadlines-none">
					{i18nMsg('vat-returns-annual-deadlines-none', 'Aucun exercice ne couvre l’année : le délai de correction ne se calcule pas.')}
				</p>
			{:else}
				<ul class="space-y-1 text-sm">
					{#each shown.deadlines as d, i (`${d.fiscalYearId ?? 'x'}-${i}`)}
						<li data-testid="vat-returns-annual-deadline" data-status={d.status}>
							<span class="font-medium">{vatAnnualDeadlineFiscalYear(d)}</span> : {vatAnnualDeadlineText(d)}.
							<span data-testid="vat-returns-annual-deadline-status"
								>{i18nMsg('vat-returns-annual-deadline-status', 'État : { $status }.', {
									status: vatAnnualDeadlineStatusLabel(String(d.status)),
								})}</span
							>
						</li>
					{/each}
				</ul>
			{/if}
		</div>

		<!-- (2) Ce qui manque. -->
		{#if blockingItems.length > 0}
			<div class="space-y-1" data-testid="vat-returns-annual-missing">
				<h3 class="font-medium">{i18nMsg('vat-returns-annual-missing-title', 'Ce qui manque pour préparer la concordance annuelle')}</h3>
				<ul class="list-disc space-y-1 pl-5 text-sm">
					{#each blockingItems as b (b.key)}
						<li data-testid="vat-returns-annual-blocking" data-code={b.code}>
							{b.text}
							{#if b.period !== null && b.code === 'period_not_filed'}
								<a
									class="underline"
									href={adresse(b.period)}
									data-testid="vat-returns-annual-blocking-link-{b.period}"
									onclick={(e) => aller(e, b.period ?? 0)}
									>{i18nMsg('vat-returns-annual-blocking-prepare-link', 'Préparer le dépôt')}</a
								>
							{:else if b.period !== null}
								<a
									class="underline"
									href={adresse(b.period)}
									data-testid="vat-returns-annual-blocking-link-{b.period}"
									onclick={(e) => aller(e, b.period ?? 0)}
									>{i18nMsg('vat-returns-annual-blocking-open-draft', 'Ouvrir le brouillon')}</a
								>
							{/if}
						</li>
					{/each}
				</ul>
			</div>
		{/if}

		<!-- (3) Les notices. -->
		{#if shown.notices.length > 0}
			<!-- Le rôle `status` porte sur un conteneur : sur un `li` (ou sur la liste), il en romprait la
			     sémantique de liste (axe, règle `list`). -->
			<div role="status">
			<ul class="space-y-2 text-sm" data-testid="vat-returns-annual-notices">
				{#each shown.notices as n, i (`${n.code}-${i}`)}
					<li class="rounded border p-3" data-code={n.code} data-testid="vat-returns-annual-notice">
						{vatAnnualNoticeLabel(n)}
					</li>
				{/each}
			</ul>
			</div>
		{/if}

		<!-- (4) Le tableau par chiffre (zone imprimée). -->
		<div class="space-y-2" data-print-area="vat-annual" data-testid="vat-returns-annual-figures">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<h3 class="font-medium">{i18nMsg('vat-returns-annual-figures-title', 'Différences par chiffre')}</h3>
				<button type="button" class="print-hidden rounded border px-3 py-1 text-sm" data-testid="vat-returns-annual-print" onclick={imprimer}
					>{i18nMsg('vat-returns-annual-print', 'Imprimer le tableau')}</button
				>
			</div>
			{#if shown.provisional}
				<p class="rounded border border-warning bg-warning-soft p-3 text-sm" role="status" data-testid="vat-returns-annual-provisional">
					{i18nMsg(
						'vat-returns-annual-provisional',
						'Chiffres provisoires : une période sans décompte déposé compte pour zéro, ou l’année n’est pas finie ; la différence changera.',
					)}
				</p>
			{/if}
			{#if isFiled}
				<p class="text-sm" data-testid="vat-returns-annual-declared-note">
					{i18nMsg(
						'vat-returns-annual-declared-note',
						'La différence se lit contre la dernière version déposée de chaque période ; la concordance a déjà déclaré la colonne « Déclaré par la concordance ». Une période rectifiée depuis la concordance (repérée) reprend la période entière.',
					)}
				</p>
			{/if}
			<div class="overflow-x-auto">
				<table class="w-full text-sm" data-testid="vat-returns-annual-figures-table">
					{@render entetes()}
					<tbody>
						{#each figuresSplit.different as f (f.box)}
							{@render ligneDeChiffre(f)}
						{/each}
						{#if figuresSplit.different.length === 0}
							<tr>
								<td colspan={isFiled ? 5 : 4} class="px-2 py-1 text-muted-foreground" data-testid="vat-returns-annual-figures-none"
									>{i18nMsg('vat-returns-annual-figures-none', 'Aucun chiffre ne diffère.')}</td
								>
							</tr>
						{/if}
					</tbody>
					<tbody class="border-t">
						{@render ligneDeTotal('vat-returns-annual-total-tax-due', i18nMsg('vat-returns-annual-total-tax-due', 'Impôt dû'), shown.totals.taxDue, false)}
						<!-- Story 86-5b (passe P2, M1) : en méthode simple, le crédit d'impôt du 479, jamais « impôt préalable ». -->
						{@render ligneDeTotal(
							'vat-returns-annual-total-input-tax',
							simple
								? i18nMsg('vat-returns-annual-total-input-tax-simple', 'Total du crédit d’impôt')
								: i18nMsg('vat-returns-annual-total-input-tax', 'Impôt préalable'),
							shown.totals.inputTax,
							false,
						)}
						{@render ligneDeTotal(
							'vat-returns-annual-total-payable',
							simple
								? i18nMsg('vat-returns-annual-total-payable-simple', 'Solde (impôt dû moins total du crédit d’impôt)')
								: i18nMsg('vat-returns-annual-total-payable', 'Solde (impôt dû moins impôt préalable)'),
							shown.totals.payable,
							true,
						)}
						<tr data-testid="vat-returns-annual-total-payable-rounded">
							<th scope="row" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-total-payable-rounded', 'Différence du solde, arrondie')}</th>
							<td></td>
							<td></td>
							<td class="px-2 py-1 text-right tabular-nums font-medium">{montant(shown.totals.payableRounded.delta)}</td>
							{#if isFiled}<td></td>{/if}
						</tr>
					</tbody>
				</table>
			</div>
			{#if figuresSplit.same.length > 0}
				<details class="print-hidden rounded border p-2" data-testid="vat-returns-annual-figures-same">
					<summary class="cursor-pointer text-sm"
						>{i18nMsg('vat-returns-annual-figures-same', 'Chiffres sans différence ({ $count })', { count: figuresSplit.same.length })}</summary
					>
					<table class="mt-2 w-full text-sm">
						{@render entetes()}
						<tbody>
							{#each figuresSplit.same as f (f.box)}
								{@render ligneDeChiffre(f)}
							{/each}
						</tbody>
					</table>
				</details>
			{/if}
			{#if lignesDuTableau.length > 0}
				<div class="overflow-x-auto">
					<table class="w-full text-sm" data-testid="vat-returns-annual-rates">
						<caption class="py-1 text-left font-medium">{i18nMsg('vat-returns-annual-rates-title', 'Lignes par taux')}</caption>
						<thead>
							<tr class="border-b">
								<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-rate-line', 'Ligne')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-filed-base', 'Base déposée')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-ledger-base', 'Base du grand livre')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-delta-base', 'Différence de base')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-filed-tax', 'Impôt déposé')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-ledger-tax', 'Impôt du grand livre')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-delta-tax', 'Différence d’impôt')}</th>
							</tr>
						</thead>
						<tbody>
							{@render lignesParTaux(lignesDuTableau)}
						</tbody>
					</table>
				</div>
			{/if}
		</div>

		<!-- (5) Les différences par période (repliées). -->
		{#if shown.periods.length > 0}
			<details class="rounded border p-2" data-testid="vat-returns-annual-periods">
				<summary class="cursor-pointer text-sm font-medium">{i18nMsg('vat-returns-annual-periods-title', 'Différences par période')}</summary>
				<ul class="mt-2 space-y-3 text-sm">
					{#each shown.periods as p (p.period)}
						<li data-testid="vat-returns-annual-period-{p.period}" data-status={p.filing.status}>
							<p>
								<span class="font-medium">{vatAnnualPeriodLabel(periodicity, p.period, shown.year)}</span> —
								{#if !p.required}
									{i18nMsg('vat-returns-annual-period-not-required', 'hors de l’inscription')}
								{:else if p.filing.currentReturnId === null}
									{i18nMsg('vat-returns-annual-period-no-base', 'aucune version déposée')}
								{:else}
									{i18nMsg('vat-returns-annual-period-base', 'version { $revision }, { $status }', {
										revision: p.filing.revision ?? 1,
										status: vatReturnStatusLabel(p.filing.status),
									})}
								{/if}
								{#if p.changedSinceAnnual}
									<span class="font-medium" data-testid="vat-returns-annual-period-{p.period}-changed"
										>— {i18nMsg('vat-returns-annual-period-changed', 'modifiée depuis la concordance')}</span
									>
								{/if}
							</p>
							{#if p.figures.length === 0}
								<p class="text-muted-foreground">{i18nMsg('vat-returns-annual-period-no-difference', 'Aucune différence.')}</p>
							{:else}
								<ul class="list-disc pl-5">
									{#each p.figures as f (f.box)}
										<li data-testid="vat-returns-annual-period-{p.period}-figure-{f.box}">
											{i18nMsg(
												'vat-returns-annual-period-figure',
												'{ $box } { $label } : déposé { $filed }, grand livre { $ledger }, différence { $delta }',
												{ box: f.box, label: vatFormBoxLabelFor(f.box, shown?.method ?? ''), filed: montant(f.filed), ledger: montant(f.ledger), delta: montant(f.delta) },
											)}
										</li>
									{/each}
								</ul>
							{/if}
							{#if (p.declaredDelta ?? []).length > 0}
								<p data-testid="vat-returns-annual-period-{p.period}-declared">
									{i18nMsg('vat-returns-annual-period-declared', 'Déclaré par la concordance annuelle : { $amounts }', {
										amounts: (p.declaredDelta ?? []).map((d) => `${d.box} ${montant(d.amount)}`).join(' ; '),
									})}
								</p>
							{/if}
						</li>
					{/each}
				</ul>
			</details>
		{/if}

		<!-- (6) Les lignes du delta (repliées). -->
		<details class="rounded border p-2" data-testid="vat-returns-annual-lines">
			<summary class="cursor-pointer text-sm font-medium"
				>{i18nMsg('vat-returns-annual-lines-title', 'Lignes du delta ({ $count })', { count: shown.lines.length })}</summary
			>
			{#if shown.lines.length === 0}
				<p class="mt-2 text-sm text-muted-foreground">{i18nMsg('vat-returns-annual-lines-none', 'Aucune ligne du delta.')}</p>
			{:else}
				<div class="mt-2 overflow-x-auto">
					<table class="w-full text-sm">
						<thead>
							<tr class="border-b">
								<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-date', 'Date')}</th>
								<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-entry', 'Écriture')}</th>
								<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-account', 'Compte')}</th>
								<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-code', 'Code')}</th>
								<th scope="col" class="px-2 py-1 text-left">{i18nMsg('vat-returns-annual-col-box', 'Chiffre')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-rate', 'Taux')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-delta-base', 'Différence de base')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-returns-annual-col-delta-tax', 'Différence d’impôt')}</th>
							</tr>
						</thead>
						<tbody>
							{#each shown.lines as l, i (vatAnnualLineKey(l, i))}
								<tr data-testid="vat-returns-annual-line">
									<td class="px-2 py-1">{formatSwissDate(l.entryDate)}</td>
									<td class="px-2 py-1"
										><EntryLink
											entryId={l.journalEntryId}
											lineId={l.journalEntryLineId}
											label={String(l.entryNumber)}
											testId="vat-returns-annual-line-entry-{l.journalEntryId}"
										/></td
									>
									<td class="px-2 py-1">{l.accountNumber}</td>
									<td class="px-2 py-1">{l.vatCode || '—'}</td>
									<td class="px-2 py-1">{l.formBox ?? '—'}</td>
									<td class="px-2 py-1 text-right tabular-nums whitespace-nowrap" data-testid="vat-returns-annual-delta-line-rate">{l.rate === null ? '—' : libelleTaux(String(l.rate), i18nLocale())}</td>
									<td class="px-2 py-1 text-right tabular-nums">{montant(l.baseAmount)}</td>
									<td class="px-2 py-1 text-right tabular-nums">{montant(l.amount)}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</details>

		<!-- (7) Les gestes. -->
		{#if isFiled && filedId !== null}
			<div class="space-y-2" data-testid="vat-returns-annual-filed">
				<p class="rounded border border-success/40 bg-success/10 p-3 text-sm font-medium" role="status" data-testid="vat-returns-annual-filed-banner">
					{i18nMsg('vat-returns-annual-filed-banner', 'Concordance annuelle déposée le { $filedAt } : elle ne se corrige plus ; une période de { $year } peut encore être rouverte, avec un avertissement.', {
						filedAt: formatSwissDate(shown.annual?.filedAt ?? ''),
						year: shown.year,
					})}
				</p>
				<!-- 84-6b : pièces (concordance) -->
				<VatReturnXmlButton vatReturnId={filedId} onGone={relire} />
				<VatReturnDocumentsPanel returnId={filedId} status="filed" onStale={relire} />
				<!-- tva4b-5 : comptabiliser et payer la concordance (C-5-2 (b)) -->
				<VatReturnSettlementPanel returnId={filedId} {canWrite} onStale={relire} method={shown.method ?? 'effective'} deltaOnly />
				<VatReturnPaymentPanel returnId={filedId} {canWrite} onStale={relire} />
			</div>
		{:else if draftId !== null}
			<div class="space-y-2" data-testid="vat-returns-annual-draft">
				<h3 class="font-medium">{i18nMsg('vat-returns-annual-draft-title', 'Brouillon de la concordance annuelle')}</h3>
				{#if draftError}
					<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-annual-draft-error">{draftError}</p>
				{/if}
				<!-- 84-6b : pièces (concordance) -->
				<VatReturnDocumentsPanel returnId={draftId} status="draft" onStale={relire} />
				<div class="flex flex-wrap items-start gap-2">
					<VatReturnXmlButton vatReturnId={draftId} onGone={relire} />
					{#if canWrite}
						<button
							type="button"
							class="rounded border bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-50"
							data-testid="vat-returns-annual-file"
							disabled={draft === null}
							onclick={() => (fileOpen = true)}>{i18nMsg('vat-returns-annual-file', 'J’ai déposé cette concordance')}</button
						>
						<button
							type="button"
							class="rounded border px-3 py-1 text-sm disabled:opacity-50"
							data-testid="vat-returns-annual-delete"
							disabled={draft === null}
							onclick={() => (deleteOpen = true)}>{i18nMsg('vat-returns-annual-delete', 'Supprimer le brouillon')}</button
						>
					{/if}
				</div>
			</div>
		{:else if canWrite}
			<div class="space-y-1" data-testid="vat-returns-annual-prepare-block">
				<button
					type="button"
					class="rounded border bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-50"
					data-testid="vat-returns-annual-prepare"
					disabled={!shown.ready || preparing}
					aria-describedby={shown.ready ? undefined : 'vat-returns-annual-prepare-reason'}
					onclick={preparer}>{i18nMsg('vat-returns-annual-prepare', 'Préparer la concordance annuelle')}</button
				>
				{#if !shown.ready}
					<p id="vat-returns-annual-prepare-reason" class="text-sm text-muted-foreground" data-testid="vat-returns-annual-prepare-reason">
						{i18nMsg(
							'vat-returns-annual-prepare-not-ready',
							'La concordance annuelle se prépare quand plus rien ne manque et qu’une différence existe.',
						)}
					</p>
				{/if}
				{#if prepareError}
					<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-annual-prepare-error">{prepareError}</p>
				{/if}
			</div>
		{/if}
	{/if}
</section>

{#snippet irreversible()}
	<p data-testid="vat-returns-annual-file-irreversible">
		{i18nMsg(
			'vat-returns-annual-file-irreversible',
			'Une concordance annuelle ne se corrige plus, ni à l’AFC ni dans Kesh. Après ce geste, une seconde concordance de { $year } n’est plus possible ; les périodes encore rouvertes sont regelées, leurs corrections étant déclarées par la concordance ; rouvrir ensuite une période de { $year } reste permis, mais son rectificatif pourrait redéclarer ce que cette concordance déclare. Le paiement d’une différence porte le motif « J{ $year } ».',
			{ year },
		)}
	</p>
	<p data-testid="vat-returns-annual-file-portal">{vatAnnualNoticeLabel({ code: 'PORTAL_IMPORT_UNCONFIRMED', params: {} })}</p>
{/snippet}

{#if fileOpen && draft}
	<VatReturnFileDialog
		vatReturn={draft}
		onCancel={() => (fileOpen = false)}
		onFiled={surDepot}
		onConflict={surConflit}
		confirmTitle={i18nMsg('vat-returns-annual-file-title', 'Déposer la concordance annuelle { $year }', { year })}
		confirmBody={irreversible}
		confirmAckLabel={i18nMsg('vat-returns-annual-file-ack', 'J’ai compris')}
		confirmButtonLabel={i18nMsg('vat-returns-annual-file-confirm', 'Confirmer')}
		acknowledgeIrreversible={true}
		staleWarning={i18nMsg(
			'vat-returns-annual-stale-rectificatif-probable',
			'Ces chiffres diffèrent de vos livres. Une concordance ne se corrige plus : ce qui manque se déclarera par le décompte rectificatif de sa période. Gardez une copie du fichier que vous avez envoyé à l’AFC.',
		)}
		staleBasisChangedLabel={vatAnnualStaleBasisChangedLabel()}
		staleBlockingLabels={staleLabels}
		noticeLabel={vatAnnualNoticeLabel}
	/>
{/if}
{#if deleteOpen && draft}
	<VatReturnDeleteDialog vatReturn={draft} onCancel={() => (deleteOpen = false)} onDeleted={surSuppression} onConflict={surConflit} />
{/if}

<style>
	@media print {
		:global(body.vat-annual-printing *) {
			visibility: hidden;
		}
		:global(body.vat-annual-printing [data-print-area='vat-annual']),
		:global(body.vat-annual-printing [data-print-area='vat-annual'] *) {
			visibility: visible;
		}
		:global(body.vat-annual-printing [data-print-area='vat-annual']) {
			position: absolute;
			left: 0;
			top: 0;
			width: 100%;
		}
		:global(body.vat-annual-printing [data-print-area='vat-annual'] .print-hidden) {
			display: none;
		}
	}
</style>
