<!--
  Story 84-3b (AC-1, AC-2, C-3b-1, C-3b-3) — le dépôt dans l'écran du décompte : **seul
  propriétaire** de la liste de l'année (`GET /vat-returns?year=`), il rend la vue d'ensemble puis
  le panneau de la période choisie, hors de la branche du formulaire servi (un décompte déposé reste
  lisible même si le formulaire ne l'est plus).

  Lectures : la liste à chaque changement d'**année** (jamais au changement de période seule), et
  après chaque geste ; le décompte de la période (`currentReturnId`, `draftId`) quand la période
  change ou après un geste. Une réponse dont l'année ou la période n'est plus celle de l'état est
  ignorée (jetons de requête, patron `listSeq` d'`OpenItemsScreen`).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import { vatFormPeriodLabel } from '$lib/features/vat-form/vat-form-labels';
	import VatFilingYearOverview from './VatFilingYearOverview.svelte';
	import VatFilingPanel from './VatFilingPanel.svelte';
	import VatAnnualReconciliation from './VatAnnualReconciliation.svelte';
	import VatReturnFiledView from './VatReturnFiledView.svelte';
	import VatReturnDelta from './VatReturnDelta.svelte';
	import VatReturnHistory from './VatReturnHistory.svelte';
	import VatReturnDocumentsPanel from './VatReturnDocumentsPanel.svelte';
	import VatReturnSettlementPanel from './VatReturnSettlementPanel.svelte';
	import VatReturnPaymentPanel from './VatReturnPaymentPanel.svelte';
	import VatInstalmentsSummary from '$lib/features/vat-instalments/VatInstalmentsSummary.svelte';
	import { getVatReturn, listVatReturns } from './vat-returns.api';
	import { canWriteVatReturns } from './vat-returns-access';
	import { vatReturnStatusLabel } from './vat-returns-labels';
	import type { VatFilingFormState, VatReturnDetail, VatReturnsOfYear } from './vat-returns.types';

	interface Props {
		year: number;
		period: number | null;
		formState: VatFilingFormState;
		onShowUncounted?: () => void;
		/** Story 84-4b (AC-14) — la version lue (`returnId` de l'adresse), ou `null`. */
		returnId?: number | null;
		/**
		 * Story 84-4b (AC-14) — écrit `returnId` dans l'adresse (`null` le retire) ; `replace` vrai :
		 * sans entrée d'historique.
		 */
		onReturnIdChange?: (id: number | null, replace: boolean) => void;
		/**
		 * Story 87-3b (revue P1, L-2) — après chaque geste de la section (dépôt, réouverture,
		 * comptabilisation…) : la page relit ce qui en dépend (le panneau de transition, dont un
		 * blocage `period_filed` peut naître ou tomber).
		 */
		onChanged?: () => void;
	}

	let { year, period, formState, onShowUncounted, returnId = null, onReturnIdChange, onChanged }: Props = $props();

	let data = $state<VatReturnsOfYear | null>(null);
	let listError = $state<string | null>(null);
	/** Les décomptes lus, par identifiant. */
	let details = $state<Record<number, VatReturnDetail>>({});
	let detailError = $state<string | null>(null);

	let listSeq = 0;
	let detailSeq = 0;
	/** La clé des décomptes dont la dernière lecture a été lancée. */
	let lastDetailKey: string | null = null;

	const canWrite = $derived(canWriteVatReturns(authState.currentUser?.role));
	const shown = $derived(data !== null && data.year === year ? data : null);
	const filingPeriod = $derived(shown?.periods.find((p) => p.number === period) ?? null);
	const currentId = $derived(filingPeriod?.filing.currentReturnId ?? null);
	const draftId = $derived(filingPeriod?.filing.draftId ?? null);
	const detailKey = $derived(filingPeriod ? `${year}/${period}/${currentId}/${draftId}` : null);

	/** Lit la liste de l'année ; une réponse tardive (autre année, lecture plus récente) est ignorée. */
	async function loadList(y: number): Promise<boolean> {
		const seq = ++listSeq;
		listError = null;
		try {
			const r = await listVatReturns(y);
			if (seq !== listSeq || y !== year) return false;
			data = r;
			return true;
		} catch (e) {
			if (seq !== listSeq || y !== year) return false;
			listError = errorMessageOf(e);
			return false;
		}
	}

	/** Lit le décompte courant et le brouillon de la période ; réponse tardive ignorée. */
	function loadDetails(): void {
		const key = detailKey;
		lastDetailKey = key;
		const seq = ++detailSeq;
		detailError = null;
		const ids = [currentId, draftId].filter((x): x is number => x !== null);
		for (const id of ids) {
			getVatReturn(id).then(
				(d) => {
					if (seq !== detailSeq || detailKey !== key) return;
					details[id] = d;
				},
				(e: unknown) => {
					if (seq !== detailSeq || detailKey !== key) return;
					if (isApiError(e) && e.status === 404) {
						// Décompte disparu (supprimé dans un autre onglet) : la liste se relit.
						void reload();
						return;
					}
					detailError = errorMessageOf(e);
				},
			);
		}
	}

	/** Relit la liste de l'année, puis le décompte de la période (et l'historique, 84-4b). */
	async function reload(): Promise<void> {
		// Story 84-5 : un geste sur une période relit aussi la concordance annuelle.
		annualToken += 1;
		await reloadList();
		onChanged?.();
	}

	/** Relit la liste et le décompte de la période, sans relire la concordance annuelle. */
	async function reloadList(): Promise<void> {
		const y = year;
		if (await loadList(y)) {
			// Revue de code P1 de 84-4b (M2) : les décomptes lus restent affichés jusqu'à l'arrivée des
			// nouveaux (aucun vidage) — vider démontait le panneau et son dialogue de réouverture,
			// et le motif saisi se perdait sur un conflit de version (AC-11).
			loadDetails();
			historyKey += 1;
		}
	}

	/** Story 84-5 — le jeton de relecture de la concordance annuelle. */
	let annualToken = $state(0);

	// ------------------------------------------------------------------ Story 84-4b

	/** Change après chaque relecture : l'historique se relit (AC-12). */
	let historyKey = $state(0);
	/** La version lue par `returnId` quand elle n'est ni la courante ni le brouillon (AC-13, AC-14). */
	let version = $state<VatReturnDetail | null>(null);
	let versionError = $state<string | null>(null);
	let versionNotFound = $state(false);
	let versionSeq = 0;

	const role = $derived(authState.currentUser?.role ?? null);
	const periodLabel = $derived(
		shown?.periodicity && period !== null ? vatFormPeriodLabel(shown.periodicity, period, shown.year) : '',
	);

	/** Vrai si l'identifiant est la version courante ou le brouillon d'une période de la liste. */
	function estDeLaPeriode(id: number, d: VatReturnsOfYear): boolean {
		return d.periods.some((p) => p.filing.currentReturnId === id || p.filing.draftId === id);
	}

	/** La vue d'une version passée remplace le panneau (AC-14). */
	const showsVersion = $derived(returnId !== null && shown !== null && !estDeLaPeriode(returnId, shown));
	/** L'historique est monté dès qu'une version de la période est déposée (AC-12). */
	const hasFiledVersion = $derived(
		filingPeriod !== null &&
			(filingPeriod.filing.status === 'filed' ||
				filingPeriod.filing.status === 'reopened' ||
				(shown?.returns ?? []).some((r) => r.period === period && r.status !== 'draft')),
	);

	async function loadVersion(id: number): Promise<void> {
		const s = ++versionSeq;
		versionError = null;
		version = null;
		try {
			const d = await getVatReturn(id);
			if (s !== versionSeq) return;
			version = d;
		} catch (e) {
			if (s !== versionSeq) return;
			if (isApiError(e) && e.status === 404) {
				versionNotFound = true;
				onReturnIdChange?.(null, true);
				return;
			}
			versionError = errorMessageOf(e);
		}
	}

	// La version désignée par l'adresse : courante ou brouillon → vue de la période, `returnId`
	// retiré sans entrée d'historique ; sinon la vue de la version, lue.
	$effect(() => {
		const id = returnId;
		const s = shown;
		untrack(() => {
			if (id === null) {
				versionSeq++;
				version = null;
				versionError = null;
				return;
			}
			versionNotFound = false;
			if (s === null) return;
			if (estDeLaPeriode(id, s)) {
				onReturnIdChange?.(null, true);
				return;
			}
			if (version?.id !== id) void loadVersion(id);
		});
	});

	/** *Lire* depuis l'historique : la version courante ou le brouillon est déjà affiché. */
	function ouvrirVersion(id: number): void {
		if (shown && estDeLaPeriode(id, shown)) {
			// Revue de code P2 (L-4) : depuis la vue d'une version passée, la version courante ou le
			// brouillon se lit dans la vue de la période.
			if (showsVersion) onReturnIdChange?.(null, false);
			return;
		}
		onReturnIdChange?.(id, false);
	}

	/**
	 * Revue de code P2 (L-1) — le détail lu d'une version, seulement s'il concorde avec ce que la
	 * liste relue en dit (même statut, même révision) : entre l'arrivée de la liste et celle du
	 * détail, l'ancien détail n'est jamais rendu sous le nouveau statut. Un conflit de version ne
	 * change ni l'un ni l'autre : le panneau et son dialogue restent montés (M2 de la P1).
	 */
	function detailConcordant(id: number | null): VatReturnDetail | null {
		if (id === null) return null;
		const d = details[id];
		if (!d) return null;
		const r = shown?.returns.find((x) => x.id === id);
		return r && (r.status !== d.status || r.revision !== d.revision) ? null : d;
	}

	function onUpdated(v: VatReturnDetail): void {
		details[v.id] = v;
	}

	/** L'année dont la liste a été demandée par l'effet (une mise à jour des propriétés à la même année ne relit rien). */
	let lastYear: number | null = null;

	// La liste : à chaque changement d'année, et seulement alors.
	$effect(() => {
		const y = year;
		untrack(() => {
			if (y === lastYear) return;
			lastYear = y;
			data = null;
			details = {};
			lastDetailKey = null;
			void loadList(y);
		});
	});

	// Le décompte : quand la période (ou ce que la liste en dit) change.
	$effect(() => {
		const key = detailKey;
		untrack(() => {
			if (key !== null && key !== lastDetailKey) loadDetails();
		});
	});
</script>

<div class="space-y-4" data-testid="vat-returns-section">
	{#if listError}
		<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-list-error">{listError}</p>
		<!-- Story 84-4b (AC-11) : une relecture qui échoue laisse *Relire* offert. -->
		<button type="button" class="rounded border px-3 py-1 text-sm" data-testid="vat-return-reload" onclick={() => void reload()}
			>{i18nMsg('vat-returns-reload', 'Relire')}</button
		>
	{:else if shown}
		<VatFilingYearOverview data={shown} {period} />
		{#if versionNotFound}
			<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-version-not-found">
				{i18nMsg('vat-returns-version-not-found', 'Ce décompte est introuvable : il a pu être supprimé. La période a été relue.')}
			</p>
		{/if}
		{#if showsVersion}
			<!-- Story 84-4b (AC-13) : une version passée, en lecture seule (aucun geste d'écriture sur le
			     décompte) ; seules ses pièces peuvent s'y joindre (Story 84-6b, D-6b-1). -->
			<section class="space-y-3 rounded border p-4" data-testid="vat-return-version">
				<div class="flex flex-wrap items-center justify-between gap-2">
					{#if version}
						<h3 class="text-lg font-semibold" data-testid="vat-return-version-title">
							{i18nMsg('vat-returns-version-title', 'Version { $revision } — { $status }', {
								revision: version.revision,
								status: vatReturnStatusLabel(version.status),
							})}
						</h3>
					{/if}
					<button
						type="button"
						class="rounded border px-3 py-1 text-sm"
						data-testid="vat-return-version-back"
						onclick={() => onReturnIdChange?.(null, false)}>{i18nMsg('vat-returns-version-back', 'Retour à la période')}</button
					>
				</div>
				{#if versionError}
					<p class="text-sm text-destructive" role="alert" data-testid="vat-return-version-error">{versionError}</p>
				{:else if version}
					{#if version.reopenedAt}
						<p class="text-sm" data-testid="vat-return-version-reopened">
							{#if version.reopenedByLabel}
								{i18nMsg('vat-returns-reopened-on-by', 'Rouverte le { $date } par { $author } : { $reason }', {
									date: formatSwissDateTime(version.reopenedAt),
									author: version.reopenedByLabel,
									reason: version.reopenReason ?? '',
								})}
							{:else}
								{i18nMsg('vat-returns-reopened-on', 'Rouverte le { $date } : { $reason }', {
									date: formatSwissDateTime(version.reopenedAt),
									reason: version.reopenReason ?? '',
								})}
							{/if}
						</p>
					{/if}
					{#if version.kind === 'correction' && version.delta}
						<VatReturnDelta delta={version.delta} method={version.method} />
					{/if}
					<VatReturnFiledView vatReturn={version} onGone={() => void reload()} />
					<!-- Story 84-6b (AC-1) : les pièces de la version lue (remplacée, le plus souvent). -->
					<VatReturnDocumentsPanel returnId={version.id} status={version.status} onStale={() => void reload()} />
					<!-- tva4b-5 (C-5-2 (c), C-5-13) : comptabilisation en lecture seule, paiement modifiable. -->
					<VatReturnSettlementPanel returnId={version.id} {canWrite} readOnly onStale={() => void reload()} method={version.method} deltaOnly={version.kind !== 'initial'} />
					<VatReturnPaymentPanel returnId={version.id} {canWrite} onStale={() => void reload()} />
					<!-- 87-5b : acomptes (lecture seule) -->
					{#if version.instalments}
						<!-- 87-6a2 (AC-6) : le statut de la version, pour la mention d'une initiale remplacée. -->
						<VatInstalmentsSummary year={version.year} instalments={version.instalments} status={version.status} />
					{/if}
				{:else}
					<p class="text-sm" data-testid="vat-returns-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
				{/if}
			</section>
		{:else if filingPeriod}
			{#if detailError}
				<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-detail-error">{detailError}</p>
			{/if}
			{#key `${year}/${period}`}
				<VatFilingPanel
					{year}
					{filingPeriod}
					current={detailConcordant(currentId)}
					draft={detailConcordant(draftId)}
					{formState}
					{canWrite}
					{onUpdated}
					onStale={() => void reload()}
					{onShowUncounted}
					{role}
					{periodLabel}
					yearReturns={shown.returns}
				/>
			{/key}
		{/if}
		{#if filingPeriod && period !== null && hasFiledVersion}
			<VatReturnHistory
				{year}
				{period}
				refreshKey={historyKey}
				onOpen={ouvrirVersion}
				shownIds={showsVersion ? [] : [currentId, draftId]}
			/>
		{/if}
		{#if shown.periodicity !== null}
			<!-- Story 84-5 (AC-21) — la concordance annuelle de l'année réglée, après le panneau et
			     l'historique de la période (84-4b). -->
			<VatAnnualReconciliation {year} refreshToken={annualToken} onChanged={() => void reloadList()} />
		{/if}
	{:else}
		<p class="text-sm" data-testid="vat-returns-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{/if}
</div>
