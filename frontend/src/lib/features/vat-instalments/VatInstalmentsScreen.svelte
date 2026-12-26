<!--
  Story 87-5b (AC-1 à AC-5, AC-14) — l'écran *Acomptes TVA* (`/vat/instalments`) : les acomptes de
  l'année, leur statut servi, le lien vers l'écriture de paiement, les acomptes légaux attendus non
  saisis, le résumé (reste à payer, avertissement de révocation), et la saisie, la modification et
  la suppression pour le Comptable et l'Administrateur (`canWrite`, C-5b-2 ; le serveur reste juge).

  **Aucun calcul** d'échéance, de statut, d'intérêt, de reste ni de révocation (mutation M-1) : tout
  est servi par `GET /vat-instalments?year=`. `todayInZurich()` ne choisit que l'année lue quand
  l'adresse n'en porte pas (C-5b-8). L'année vit dans l'adresse (`?year=`), `?highlight=<id>` met une
  ligne en évidence (lien de l'échéancier, du rapprochement, et après un enregistrement, NA7).

  **Charte** : `PageHeader` (EP1-EP2 ; EP3 dérogé, pas d'entrée de menu, C-5b-1), `ui/table`,
  `Amount`, `StatusBadge`, `EmptyState` (TA5), `LINK_CLASS`, panneau de la page `PagePanel` (TE5) —
  un seul à la fois, son remplacement sur une saisie non enregistrée confirmé (C-5b-11).
-->
<script lang="ts">
	import { onMount, tick, untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { Amount } from '$lib/components/ui/amount';
	import { Button } from '$lib/components/ui/button';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import * as Table from '$lib/components/ui/table';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import { periodicityLabel } from '$lib/features/vat-settings/vat-settings-labels';
	import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
	import {
		formatRfReference,
		vatPaymentEntryLinkLabel,
		vatPaymentOverduePhrase,
		vatReturnHref,
		vatReturnPayablePhrase,
		vatReturnPaymentStatusLabel,
	} from '$lib/features/vat-returns/vat-returns-labels';
	import { vatPaymentStatusTone } from '$lib/features/vat-returns/vat-return-status-tone';
	import { vatInstalmentExpectedLabel } from '$lib/features/vat-calendar/vat-calendar-labels';
	import { listVatInstalments } from './vat-instalments.api';
	import type { VatInstalment, VatInstalmentExpected, VatInstalmentsOfYear } from './vat-instalments.types';
	import VatInstalmentPanel from './VatInstalmentPanel.svelte';
	import VatInstalmentDeleteDialog from './VatInstalmentDeleteDialog.svelte';

	interface Props {
		/** Le rôle peut saisir, modifier et supprimer (`canWriteVatReturns`). */
		canWrite: boolean;
	}

	let { canWrite }: Props = $props();

	/** Le panneau ouvert : une saisie (séquence proposée) ou une modification. */
	type Panneau = { kind: 'create'; sequence: number; key: number } | { kind: 'edit'; instalment: VatInstalment; key: number };
	/**
	 * Le panneau qui attend la confirmation d'abandon d'une saisie non enregistrée (C-5b-11). Le changement
	 * d'année, *Retour* et les liens passent, eux, par la garde commune du panneau (revue de code P1, M-1).
	 */
	type Suite = { kind: 'panel'; panneau: Panneau };

	let settledYears = $state<number[] | null>(null);
	let year = $state<number | null>(null);
	let data = $state<VatInstalmentsOfYear | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);
	let message = $state<string | null>(null);
	let highlight = $state<number | null>(null);
	let panneau = $state<Panneau | null>(null);
	let dirty = $state(false);
	let suite = $state<Suite | null>(null);
	let aSupprimer = $state<VatInstalment | null>(null);
	let cle = 0;
	let token: object | null = null;

	function anneeDeLAdresse(search: URLSearchParams): number {
		const brut = search.get('year');
		const n = brut !== null && /^\d{4}$/.test(brut) ? Number(brut) : NaN;
		return Number.isInteger(n) && n >= 1000 ? n : Number(todayInZurich().slice(0, 4));
	}

	function highlightDeLAdresse(search: URLSearchParams): number | null {
		const brut = search.get('highlight');
		return brut !== null && /^\d+$/.test(brut) ? Number(brut) : null;
	}

	const years = $derived.by(() => {
		const s = new Set(settledYears ?? []);
		s.add(Number(todayInZurich().slice(0, 4)));
		if (year !== null) s.add(year);
		return [...s].sort((a, b) => b - a);
	});

	function load(y: number): Promise<void> {
		const moi = {};
		token = moi;
		loading = true;
		error = null;
		return listVatInstalments(y).then(
			(r) => {
				if (token !== moi) return;
				data = r;
				loading = false;
			},
			(e: unknown) => {
				if (token !== moi) return;
				data = null;
				error = errorMessageOf(e);
				loading = false;
			},
		);
	}

	$effect(() => {
		const y = anneeDeLAdresse(page.url.searchParams);
		const h = highlightDeLAdresse(page.url.searchParams);
		untrack(() => {
			highlight = h;
			if (y === year && (data !== null || loading)) return;
			if (year !== null && y !== year) {
				// Changer d'année ferme le panneau (la garde commune a confirmé l'abandon d'une saisie).
				fermerPanneau();
				message = null;
			}
			year = y;
			void load(y);
		});
	});

	onMount(() => {
		getVatSettings().then(
			(r) => {
				settledYears = [...new Set(r.years.map((x) => x.year))];
			},
			() => {
				settledYears = [];
			},
		);
	});

	function allerA(y: number): void {
		void goto(`?year=${y}`, { keepFocus: true, noScroll: true });
	}

	/**
	 * L'année du sélecteur (`NativeSelect`, liée) : elle suit l'année affichée, qui suit l'adresse.
	 * Reprise de l'Epic 85 : la liaison remplace l'écriture directe du `<select>` natif.
	 */
	let anneeChoisie = $state('');
	$effect(() => {
		anneeChoisie = year === null ? '' : String(year);
	});

	function onYearChange(e: Event): void {
		const select = e.currentTarget as HTMLSelectElement;
		const y = Number(select.value);
		// Le sélecteur garde l'année affichée tant que la navigation n'a pas eu lieu : la garde commune du
		// panneau peut la retenir (saisie non enregistrée, FO11) ; l'année affichée suit l'adresse. La valeur
		// liée revient à l'année affichée, et la liste aussi (un `<select>` qui a le focus n'est pas
		// resynchronisé par sa liaison).
		anneeChoisie = String(year ?? '');
		select.value = anneeChoisie;
		allerA(y);
	}

	function fermerPanneau(): void {
		panneau = null;
		dirty = false;
	}

	/** Ouvrir un panneau : remplacement immédiat, sauf saisie non enregistrée (C-5b-11). */
	function ouvrir(p: Panneau): void {
		if (panneau && dirty) {
			suite = { kind: 'panel', panneau: p };
			return;
		}
		dirty = false;
		panneau = p;
	}

	function premiereSequenceLibre(d: VatInstalmentsOfYear): number {
		const prises = new Set(d.instalments.map((i) => i.sequence));
		return [1, 2, 3].find((s) => !prises.has(s)) ?? 1;
	}

	function saisir(sequence?: number): void {
		if (!data) return;
		ouvrir({ kind: 'create', sequence: sequence ?? premiereSequenceLibre(data), key: ++cle });
	}

	function modifier(i: VatInstalment): void {
		ouvrir({ kind: 'edit', instalment: i, key: ++cle });
	}

	function confirmerAbandon(): void {
		const s = suite;
		suite = null;
		if (!s) return;
		dirty = false;
		panneau = s.panneau;
	}

	async function surEnregistre(i: VatInstalment): Promise<void> {
		fermerPanneau();
		message = null;
		notifySuccess(i18nMsg('vat-instalments-saved-toast', 'Acompte enregistré.'));
		highlight = i.id;
		if (year !== null) await load(year);
		await tick();
		document.querySelector(`[data-testid="vat-instalment-row"][data-id="${i.id}"]`)?.scrollIntoView?.({ block: 'nearest' });
	}

	function surRelecture(texte: string): void {
		fermerPanneau();
		aSupprimer = null;
		message = texte;
		if (year !== null) void load(year);
	}

	function surSupprime(): void {
		// Revue de code P1 (L-4) : le panneau de modification de l'acompte supprimé se ferme.
		if (panneau?.kind === 'edit' && panneau.instalment.id === aSupprimer?.id) fermerPanneau();
		aSupprimer = null;
		message = null;
		if (year !== null) void load(year);
	}

	function retry(): void {
		if (year !== null) void load(year);
	}

	/** Les acomptes attendus dont la séquence n'est pas saisie (C-5b-3). */
	function attendusNonSaisis(d: VatInstalmentsOfYear): VatInstalmentExpected[] {
		const prises = new Set(d.instalments.map((i) => i.sequence));
		return d.expected.filter((e) => !prises.has(e.sequence));
	}

	function estPaye(i: VatInstalment): boolean {
		return i.status === 'paid' || i.paymentEntryId !== null;
	}
</script>

<div class="space-y-4">
	<PageHeader title={i18nMsg('vat-instalments-title', 'Acomptes TVA')}>
		{#snippet actions()}
			{#if canWrite && data}
				<Button onclick={() => saisir()} data-testid="vat-instalments-create">
					{i18nMsg('vat-instalments-create', 'Saisir un acompte')}
				</Button>
			{/if}
		{/snippet}
	</PageHeader>

	<div class="flex flex-wrap items-end gap-4">
		<div class="flex flex-col gap-1">
			<label for="vat-instalments-year" class="text-sm font-medium">{i18nMsg('vat-instalments-year', 'Année')}</label>
			<!-- Reprise de l'Epic 85 (règle D1) : `NativeSelect`. -->
			<NativeSelect
				id="vat-instalments-year"
				class="w-32"
				data-testid="vat-instalments-year-select"
				bind:value={anneeChoisie}
				onchange={onYearChange}
			>
				{#each years as y (y)}
					<option value={String(y)}>{y}</option>
				{/each}
			</NativeSelect>
		</div>
		{#if data}
			<p class="text-sm text-text-muted" data-testid="vat-instalments-setting">
				{#if data.setting}
					{vatMethodLabel(data.setting.method)} · {periodicityLabel(data.setting.periodicity as VatPeriodicity)}
				{:else}
					{i18nMsg('vat-instalments-no-setting', 'Année sans réglage TVA')}
				{/if}
			</p>
		{/if}
	</div>

	{#if message}
		<p class="rounded border border-warning bg-warning-soft p-2 text-sm" role="status" data-testid="vat-instalments-message">{message}</p>
	{/if}

	{#if error}
		<div class="rounded border border-destructive p-3" role="alert" data-testid="vat-instalments-error">
			<p class="text-destructive">{error}</p>
			<Button class="mt-2" variant="outline" onclick={retry} data-testid="vat-instalments-retry"
				>{i18nMsg('vat-instalments-retry', 'Réessayer')}</Button
			>
		</div>
	{:else if !data}
		<p data-testid="vat-instalments-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else}
		{@const d = data}
		{@const attendus = attendusNonSaisis(d)}
		<div class="space-y-4 {loading ? 'opacity-60' : ''}" aria-busy={loading ? 'true' : undefined} data-testid="vat-instalments-content">
			{#if d.setting === null || d.setting.periodicity !== 'yearly'}
				<p class="rounded border border-info bg-muted p-2 text-sm" role="status" data-testid="vat-instalments-not-yearly">
					{i18nMsg(
						'vat-instalments-not-yearly',
						'Les acomptes ne concernent que le décompte annuel (art. 86a LTVA) ; vous pouvez tout de même saisir un acompte facturé par l’AFC.',
					)}
				</p>
			{/if}

			<section class="space-y-1 rounded border p-3 text-sm" data-testid="vat-instalments-summary">
				<dl class="grid grid-cols-[max-content_1fr] gap-x-3 gap-y-1">
					<dt class="text-text-muted">{i18nMsg('vat-instalments-summary-invoiced', 'Total facturé')}</dt>
					<dd class="tabular-nums" data-testid="vat-instalments-invoiced">{formatReportAmount(d.summary.invoicedTotal)}</dd>
					<dt class="text-text-muted">{i18nMsg('vat-instalments-summary-paid', 'Total payé')}</dt>
					<dd class="tabular-nums" data-testid="vat-instalments-paid">{formatReportAmount(d.summary.paidTotal)}</dd>
					{#if d.summary.annualReturnId !== null}
						{#if d.summary.annualTax !== null}
							<dt class="text-text-muted">{i18nMsg('vat-instalments-summary-annual-tax', 'Impôt du décompte')}</dt>
							<dd class="tabular-nums" data-testid="vat-instalments-annual-tax">{vatReturnPayablePhrase(d.summary.annualTax)}</dd>
						{/if}
						{#if d.summary.remainingToPay !== null}
							<dt class="text-text-muted">{i18nMsg('vat-instalments-summary-remaining', 'Reste à payer')}</dt>
							<dd class="font-medium tabular-nums" data-testid="vat-instalments-remaining">
								{vatReturnPayablePhrase(d.summary.remainingToPay)}
							</dd>
						{/if}
					{/if}
				</dl>
				{#if d.summary.annualReturnId !== null}
					<p>
						<a class={LINK_CLASS} href={vatReturnHref(d.summary.annualReturnId)} data-testid="vat-instalments-annual-return-link"
							>{i18nMsg('vat-instalments-annual-return-link', 'Voir le décompte annuel')}</a
						>
					</p>
				{:else}
					<p class="text-text-muted" data-testid="vat-instalments-remaining-pending">
						{i18nMsg('vat-instalments-remaining-pending', 'Le reste à payer s’affiche une fois le décompte annuel déposé.')}
					</p>
				{/if}
				{#each d.notices as n, i (i)}
					<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-instalments-notice" data-code={n.code}>
						{n.message ?? n.code}
					</p>
				{/each}
			</section>

			{#if panneau && canWrite}
				{#key panneau.key}
					<VatInstalmentPanel
						year={d.year}
						instalment={panneau.kind === 'edit' ? panneau.instalment : null}
						proposedSequence={panneau.kind === 'create' ? panneau.sequence : undefined}
						expected={d.expected}
						ondirtychange={(v) => (dirty = v)}
						onsaved={(i) => void surEnregistre(i)}
						oncancel={fermerPanneau}
						onreload={surRelecture}
					/>
				{/key}
			{/if}

			{#if d.instalments.length === 0 && attendus.length === 0}
				<EmptyState data-testid="vat-instalments-empty">
					{i18nMsg('vat-instalments-empty', 'Aucun acompte saisi pour { $year }.', { year: d.year })}
				</EmptyState>
				{#if canWrite}
					<Button onclick={() => saisir()} data-testid="vat-instalments-empty-create">
						{i18nMsg('vat-instalments-create', 'Saisir un acompte')}
					</Button>
				{/if}
			{:else}
				<Table.Root data-testid="vat-instalments-table">
					<Table.Header>
						<Table.Row>
							<Table.Head scope="col">{i18nMsg('vat-instalments-col-sequence', 'N°')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-instalments-col-due-date', 'Échéance')}</Table.Head>
							<Table.Head scope="col" class="text-right">{i18nMsg('vat-instalments-col-amount', 'Montant')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-instalments-col-rf', 'Référence RF')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-instalments-col-note', 'Note')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-instalments-col-status', 'Statut')}</Table.Head>
							{#if canWrite}
								<Table.Head scope="col"><span class="sr-only">{i18nMsg('vat-instalments-col-actions', 'Actions')}</span></Table.Head>
							{/if}
						</Table.Row>
					</Table.Header>
					<Table.Body>
						{#each d.instalments as i (i.id)}
							<Table.Row
								class="align-top {highlight === i.id ? 'bg-primary/10' : ''}"
								data-testid="vat-instalment-row"
								data-id={i.id}
								data-sequence={i.sequence}
								data-status={i.status}
								data-highlighted={highlight === i.id ? 'true' : undefined}
							>
								<Table.Cell>{i.sequence}</Table.Cell>
								<Table.Cell>{formatSwissDate(i.dueDate)}</Table.Cell>
								<Table.Cell class="text-right"><Amount value={formatReportAmount(i.amount)} /></Table.Cell>
								<Table.Cell class="font-mono" data-testid="vat-instalment-rf-cell" data-value={i.rfReference ?? ''}>
									{i.rfReference ? formatRfReference(i.rfReference) : ''}
								</Table.Cell>
								<Table.Cell class="whitespace-normal" data-testid="vat-instalment-note-cell">{i.note ?? ''}</Table.Cell>
								<Table.Cell class="whitespace-normal">
									<StatusBadge
										tone={vatPaymentStatusTone(i.status)}
										label={vatReturnPaymentStatusLabel(i.status, false)}
										data-testid="vat-instalment-status"
									/>
									{#if i.status === 'overdue'}
										<p class="mt-1 max-w-72 text-xs" data-testid="vat-instalment-interest">
											{vatPaymentOverduePhrase('payment', i.dueDate, i.interestFrom)}
										</p>
									{/if}
									{#if i.status === 'paid' && i.paymentEntryId !== null}
										<div>
											<a class="{LINK_CLASS} text-xs" href={`/journal-entries/${i.paymentEntryId}`} data-testid="vat-instalment-payment-entry"
												>{vatPaymentEntryLinkLabel()}</a
											>
										</div>
									{/if}
								</Table.Cell>
								{#if canWrite}
									<Table.Cell class="whitespace-nowrap">
										<Button variant="outline" size="sm" onclick={() => modifier(i)} data-testid="vat-instalment-edit">
											{i18nMsg('vat-instalments-edit', 'Modifier')}
										</Button>
										{#if !estPaye(i)}
											<Button variant="outline" size="sm" onclick={() => (aSupprimer = i)} data-testid="vat-instalment-delete">
												{i18nMsg('vat-instalments-delete', 'Supprimer')}
											</Button>
										{/if}
									</Table.Cell>
								{/if}
							</Table.Row>
							{#if i.notices.length > 0}
								<Table.Row data-testid="vat-instalment-notices-row" data-sequence={i.sequence}>
									<Table.Cell colspan={canWrite ? 7 : 6} class="whitespace-normal">
										{#each i.notices as n, k (k)}
											<p
												class="rounded border border-warning bg-warning-soft p-2 text-xs"
												role="status"
												data-testid="vat-instalment-notice"
												data-code={n.code}
											>
												{n.message ?? n.code}
											</p>
										{/each}
									</Table.Cell>
								</Table.Row>
							{/if}
						{/each}
						{#each attendus as a (a.sequence)}
							<Table.Row class="text-text-muted" data-testid="vat-instalment-expected-row" data-sequence={a.sequence} data-status="expected">
								<Table.Cell>{a.sequence}</Table.Cell>
								<Table.Cell>{formatSwissDate(a.dueDate)}</Table.Cell>
								<Table.Cell class="text-right">—</Table.Cell>
								<Table.Cell colspan={2}>{i18nMsg('vat-instalments-expected-not-recorded', 'Échéance légale — non saisi')}</Table.Cell>
								<Table.Cell><StatusBadge tone="neutral" label={vatInstalmentExpectedLabel()} /></Table.Cell>
								{#if canWrite}
									<Table.Cell>
										<Button variant="outline" size="sm" onclick={() => saisir(a.sequence)} data-testid="vat-instalment-expected-create">
											{i18nMsg('vat-instalments-expected-create', 'Saisir')}
										</Button>
									</Table.Cell>
								{/if}
							</Table.Row>
						{/each}
					</Table.Body>
				</Table.Root>
			{/if}
		</div>
	{/if}
</div>

{#if aSupprimer}
	<VatInstalmentDeleteDialog
		mode="delete"
		instalment={aSupprimer}
		onCancel={() => (aSupprimer = null)}
		onDeleted={surSupprime}
		onReload={surRelecture}
	/>
{/if}
{#if suite}
	<VatInstalmentDeleteDialog mode="abandon" onCancel={() => (suite = null)} onConfirm={confirmerAbandon} />
{/if}
