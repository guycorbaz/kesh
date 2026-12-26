<!--
  Story 87-4 (AC-13, AC-14) — l'écran *Mensuel → Échéancier TVA* : pour l'année choisie, chaque
  période (remise, paiement, statuts), les délais de correction de l'exercice, les acomptes, le
  chiffre d'affaires approché et les notices servies.

  **Charte d'interface** (revue de code P1, M8) : tableaux par `ui/table` (en-têtes `scope="col"`),
  montants à droite par `Amount`, liens par `LINK_CLASS`, pastilles `StatusBadge` ; chargement suivant
  grisé (`aria-busy`, TA6) ; erreur avec « Réessayer » (TA7) ; liste vide dite (TA5). Écart restant :
  les notices sont des encadrés faits main (le composant `Notice` de ME4/EP5 n'existe pas encore).

  **Lecture seule** (règle d'interface du 2026-12-10) : aucun formulaire ni dialogue, seul le
  sélecteur d'année est un champ. **Aucun calcul de date ni de statut** : tout vient du serveur,
  la date du jour comprise (`today`, C-4-6) ; `todayInZurich()` ne sert qu'à choisir l'année lue
  quand l'adresse n'en porte pas. L'année vit dans l'adresse (`?year=`, entrée d'historique
  poussée au choix) ; une réponse tardive d'une autre année est ignorée (jeton de requête).
-->
<script lang="ts">
	import { PageHeader } from '$lib/components/ui/page-header';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { Amount } from '$lib/components/ui/amount';
	import { Button } from '$lib/components/ui/button';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import * as Table from '$lib/components/ui/table';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { onMount, untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import { considerationLabel, periodicityLabel } from '$lib/features/vat-settings/vat-settings-labels';
	import type { VatConsideration, VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
	import { buildVatFormSearch } from '$lib/features/vat-form/vat-form-url';
	import { vatFormPeriodLabel } from '$lib/features/vat-form/vat-form-labels';
	import {
		unsignedAmountString,
		vatPaymentOverduePhrase,
		vatReturnPaymentStatusLabel,
	} from '$lib/features/vat-returns/vat-returns-labels';
	import { isNonZeroDelta } from '$lib/features/vat-returns/vat-returns-correction';
	import { vatPaymentStatusTone } from '$lib/features/vat-returns/vat-return-status-tone';
	import { fetchVatCalendar } from './vat-calendar.api';
	import {
		vatCorrectionStatusLabel,
		vatDeadlineStatusLabel,
		vatDeadlineStatusTone,
		vatInstalmentExpectedLabel,
		vatInstalmentShareLabel,
		vatTurnoverBasisLabel,
	} from './vat-calendar-labels';
	import type { VatCalendar, VatCalendarPeriod } from './vat-calendar.types';
	import { vatInstalmentsHref } from '$lib/features/vat-instalments/vat-instalments-labels';

	interface Props {
		/** L'utilisateur est Administrateur : le lien vers *Paramètres → TVA* lui est rendu. */
		isAdmin: boolean;
		/**
		 * Story 87-5b (AC-10) — le rôle saisit les acomptes (`canWriteVatReturns`) : le lien des
		 * échéances légales dit « Saisir les acomptes », sinon « Voir les acomptes ».
		 */
		canWriteInstalments?: boolean;
	}

	let { isAdmin, canWriteInstalments = false }: Props = $props();

	/** Les années réglées ; `null` avant la lecture des réglages. */
	let settledYears = $state<number[] | null>(null);
	let year = $state<number | null>(null);
	let data = $state<VatCalendar | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);
	let token: object | null = null;

	/** L'année de l'adresse (1000 à 9999), sinon celle du jour de Zurich. */
	function anneeDeLAdresse(search: URLSearchParams): number {
		const brut = search.get('year');
		const n = brut !== null && /^\d{4}$/.test(brut) ? Number(brut) : NaN;
		return Number.isInteger(n) && n >= 1000 ? n : Number(todayInZurich().slice(0, 4));
	}

	const years = $derived.by(() => {
		const s = new Set(settledYears ?? []);
		s.add(Number(todayInZurich().slice(0, 4)));
		if (year !== null) s.add(year);
		return [...s].sort((a, b) => b - a);
	});

	function load(y: number): void {
		const moi = {};
		token = moi;
		loading = true;
		error = null;
		fetchVatCalendar(y).then(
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
		untrack(() => {
			if (y === year && (data !== null || loading)) return;
			year = y;
			load(y);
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

	function onYearChange(e: Event): void {
		const y = Number((e.currentTarget as HTMLSelectElement).value);
		void goto(`?year=${y}`, { keepFocus: true, noScroll: true });
	}

	function libelle(d: VatCalendar, p: VatCalendarPeriod): string {
		return d.setting
			? vatFormPeriodLabel(d.setting.periodicity as VatPeriodicity, p.number, d.year)
			: `${d.year} / ${p.number}`;
	}

	function lienPeriode(d: VatCalendar, p: VatCalendarPeriod): string {
		return `/vat?${buildVatFormSearch({ year: d.year, period: p.number, box: null, rate: null })}`;
	}

	/** Le montant utilisé : confirmé, sinon le montant calculé de la comparaison. */
	function montantUtilise(p: VatCalendarPeriod): string | null {
		return p.payment?.amountDue ?? p.payment?.comparison?.computedAmountDue ?? null;
	}

	/** Vrai si la chaîne signée est négative et non nulle (aucun calcul, jamais `Number`). */
	function negatif(v: string): boolean {
		return v.trim().startsWith('-') && isNonZeroDelta(v);
	}

	/** Relit l'année courante (« Réessayer », TA7). */
	function retry(): void {
		if (year !== null) load(year);
	}

	/**
	 * Revue de code P1 (M3) : sans réglage, le bloc de l'écran dit déjà ce que dit la notice
	 * `VAT_CALENDAR_YEAR_NOT_SET` ; elle n'est pas répétée.
	 */
	function noticesAffichees(d: VatCalendar) {
		return d.setting === null ? d.notices.filter((n) => n.code !== 'VAT_CALENDAR_YEAR_NOT_SET') : d.notices;
	}

	function date(d: string | null | undefined): string {
		return d ? formatSwissDate(d) : '—';
	}
</script>

<div class="space-y-4">
	<PageHeader title={i18nMsg('vat-calendar-title', 'Échéancier TVA')} />

	<div class="flex flex-wrap items-end gap-4">
		<div class="flex flex-col gap-1">
			<label for="vat-calendar-year" class="text-sm font-medium">{i18nMsg('vat-calendar-year', 'Année')}</label>
			<!-- Reprise de l'Epic 85 (règle D1) : `NativeSelect`. L'année affichée suit l'adresse (`year`). -->
			<NativeSelect
				id="vat-calendar-year"
				class="w-32"
				data-testid="vat-calendar-year-select"
				value={year === null ? '' : String(year)}
				onchange={onYearChange}
			>
				{#each years as y (y)}
					<option value={String(y)}>{y}</option>
				{/each}
			</NativeSelect>
		</div>
		{#if data}
			<p class="text-muted-foreground text-sm" data-testid="vat-calendar-today">
				{i18nMsg('vat-calendar-as-of', 'au { $date }', { date: formatSwissDate(data.today) })}
			</p>
		{/if}
	</div>

	{#if error}
		<div class="border-destructive rounded border p-3" role="alert" data-testid="vat-calendar-error">
			<p class="text-destructive">{error}</p>
			<Button class="mt-2" variant="outline" onclick={retry} data-testid="vat-calendar-retry"
				>{i18nMsg('vat-calendar-retry', 'Réessayer')}</Button
			>
		</div>
	{:else if !data}
		<p data-testid="vat-calendar-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else}
		{@const d = data}
		<div
			class="space-y-4 {loading ? 'opacity-60' : ''}"
			aria-busy={loading ? 'true' : undefined}
			data-testid="vat-calendar-content"
		>
			{#if d.setting}
				<p data-testid="vat-calendar-setting">
					{vatMethodLabel(d.setting.method)} · {periodicityLabel(d.setting.periodicity as VatPeriodicity)} ·
					{considerationLabel(d.setting.consideration as VatConsideration)}
				</p>
			{/if}
			<!-- Revue de code P2 (L-e) : une année sans aucun jour inscrit le dit, réglée ou non. -->
			{#if !d.registered}
				<p class="rounded border p-4" data-testid="vat-calendar-not-registered">
					{i18nMsg(
						'vat-calendar-not-registered',
						'La société n’est inscrite au registre de la TVA pour aucun jour de cette année : aucune échéance de TVA n’y court. Seul le seuil de libération est suivi.',
					)}
				</p>
			{:else if !d.setting}
				<div class="rounded border p-4" data-testid="vat-calendar-no-setting">
					<p>
						{i18nMsg(
							'vat-calendar-no-setting',
							'L’année n’est pas réglée dans les paramètres TVA : ses périodes et leurs échéances ne sont pas connues.',
						)}
					</p>
					{#if isAdmin}
						<p class="mt-2">
							<a class={LINK_CLASS} href="/settings/vat" data-testid="vat-calendar-settings-link"
								>{i18nMsg('vat-calendar-settings-link', 'Ouvrir Paramètres → TVA')}</a
							>
						</p>
					{:else}
						<p class="mt-2">
							{i18nMsg('vat-calendar-ask-admin', 'Demandez à l’administrateur de régler l’année dans Paramètres → TVA.')}
						</p>
					{/if}
				</div>
			{/if}

			{#if noticesAffichees(d).length > 0}
				<ul class="space-y-2" data-testid="vat-calendar-notices">
					{#each noticesAffichees(d) as n, i (i)}
						<li
							class="rounded border p-2 text-sm {n.code === 'VAT_CALENDAR_THRESHOLD_REACHED' ||
							n.code === 'VAT_CALENDAR_BELOW_THRESHOLD'
								? 'border-warning bg-warning-soft'
								: 'border-info bg-muted'}"
							role="status"
							data-testid="vat-calendar-notice"
							data-code={n.code}
						>
							{n.message}
						</li>
					{/each}
				</ul>
			{/if}

			{#if d.periods.length > 0}
				<section class="space-y-2">
					<h2 class="text-lg font-semibold">{i18nMsg('vat-calendar-periods-title', 'Périodes')}</h2>
					<Table.Root data-testid="vat-calendar-periods">
						<Table.Header>
							<Table.Row>
								<Table.Head scope="col" class="min-w-44">{i18nMsg('vat-calendar-col-period', 'Période')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-filing-due', 'Remise')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-deadline-status', 'Statut')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-payment-due', 'Paiement')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-payment', 'État du paiement')}</Table.Head>
								<Table.Head scope="col" class="text-right">{i18nMsg('vat-calendar-col-amount', 'Montant')}</Table.Head>
							</Table.Row>
						</Table.Header>
						<Table.Body>
							{#each d.periods as p (p.number)}
								{@const montant = montantUtilise(p)}
								<Table.Row
									class="align-top"
									data-testid="vat-calendar-period"
									data-period={p.number}
									data-deadline-status={p.deadlineStatus}
									data-payment-status={p.payment?.status ?? ''}
								>
									<Table.Cell class="align-top">
										<a class={LINK_CLASS} href={lienPeriode(d, p)} data-testid="vat-calendar-period-link"
											>{libelle(d, p)}</a
										>
										{#if p.filing.currentReturnId !== null}
											<div>
												<a
													class="{LINK_CLASS} text-xs"
													href={`/vat?returnId=${p.filing.currentReturnId}`}
													data-testid="vat-calendar-return-link"
													>{i18nMsg('vat-calendar-open-return', 'Ouvrir le décompte déposé')}</a
												>
											</div>
										{/if}
									</Table.Cell>
									<!-- Revue de code P3 (LOW-1) : aucune échéance ne court pour une période non inscrite. -->
									<Table.Cell class="align-top" data-testid="vat-calendar-filing-due"
										>{p.deadlineStatus === 'not_registered' ? '—' : date(p.filingDue)}</Table.Cell
									>
									<Table.Cell class="align-top whitespace-normal">
										<StatusBadge
											tone={vatDeadlineStatusTone(p.deadlineStatus)}
											label={vatDeadlineStatusLabel(p.deadlineStatus)}
											data-testid="vat-calendar-deadline-status"
										/>
										{#if p.deadlineStatus === 'overdue' && p.filingInterestFrom}
											<p class="mt-1 max-w-64 text-xs" data-testid="vat-calendar-filing-interest">
												{i18nMsg(
													'vat-calendar-filing-interest',
													'Si un impôt est dû, l’intérêt moratoire court depuis le { $date } (art. 87 LTVA) ; Kesh ne le calcule pas, l’AFC le facture.',
													{ date: formatSwissDate(p.filingInterestFrom) },
												)}
											</p>
										{/if}
									</Table.Cell>
									<Table.Cell class="align-top" data-testid="vat-calendar-payment-due"
										>{p.deadlineStatus === 'not_registered' ? '—' : date(p.paymentDueDate)}</Table.Cell
									>
									<Table.Cell class="align-top whitespace-normal" data-testid="vat-calendar-payment">
										{#if p.payment}
											{@const pay = p.payment}
											<StatusBadge
												tone={vatPaymentStatusTone(pay.status)}
												label={vatReturnPaymentStatusLabel(pay.status, pay.direction === 'refund')}
												data-testid="vat-calendar-payment-status"
											/>
											{#if pay.comparison?.basis === 'delta'}
												<div class="text-muted-foreground text-xs" data-testid="vat-calendar-payment-delta">
													{i18nMsg('vat-calendar-delta', 'différence avec la version remplacée')}
													{#if pay.comparison.periodTotal !== null}
														· {i18nMsg('vat-calendar-period-total', 'total de la période : { $amount }', {
															amount: formatReportAmount(pay.comparison.periodTotal),
														})}
													{/if}
												</div>
											{/if}
											{#if pay.status === 'overdue'}
												<p class="mt-1 max-w-72 text-xs" data-testid="vat-calendar-payment-interest">
													{vatPaymentOverduePhrase(pay.direction, p.paymentDueDate, pay.interestFrom)}
												</p>
											{/if}
										{:else}
											—
										{/if}
									</Table.Cell>
									<Table.Cell class="text-right align-top" data-testid="vat-calendar-payment-amount">
										{#if p.payment && montant !== null && p.payment.status !== 'nothing_due'}
											<Amount value={formatReportAmount(unsignedAmountString(montant))} />
											<!-- Revue de code P2 (L-d) : le sens n'est dit que s'il est servi (`direction`),
											     comme le panneau Paiement ; un rectificatif non confirmé n'en a pas. -->
											<div class="text-muted-foreground text-xs" data-testid="vat-calendar-payment-direction">
												{#if p.payment.direction !== null}
													{negatif(montant)
														? i18nMsg('vat-calendar-to-receive', 'à recevoir de l’AFC')
														: i18nMsg('vat-calendar-to-pay', 'à payer à l’AFC')}
												{/if}
												{#if p.payment.amountDue === null}
													{#if p.payment.direction !== null}·{/if}
													{i18nMsg('vat-calendar-amount-unconfirmed', 'montant à confirmer')}
												{/if}
											</div>
										{:else}
											—
										{/if}
									</Table.Cell>
								</Table.Row>
							{/each}
						</Table.Body>
					</Table.Root>
				</section>
			{/if}

			{#if d.registered}
				<section class="space-y-2" data-testid="vat-calendar-corrections">
					<h2 class="text-lg font-semibold">{i18nMsg('vat-calendar-corrections-title', 'Corrections de l’exercice')}</h2>
					{#if d.correctionDeadlines.length === 0}
						<p class="text-sm" data-testid="vat-calendar-corrections-empty">
							{i18nMsg('vat-calendar-corrections-empty', 'Aucun délai de correction pour cette année.')}
						</p>
					{:else}
						<Table.Root>
							<Table.Header>
								<Table.Row>
									<Table.Head scope="col">{i18nMsg('vat-calendar-col-fiscal-year', 'Exercice')}</Table.Head>
									<Table.Head scope="col">{i18nMsg('vat-calendar-col-deadline-period', 'Période de dépôt')}</Table.Head>
									<Table.Head scope="col">{i18nMsg('vat-calendar-col-filing-due', 'Remise')}</Table.Head>
									<Table.Head scope="col">{i18nMsg('vat-calendar-col-finalized-on', 'Finalisation')}</Table.Head>
									<Table.Head scope="col">{i18nMsg('vat-calendar-col-correction-status', 'Statut')}</Table.Head>
								</Table.Row>
							</Table.Header>
							<Table.Body>
								{#each d.correctionDeadlines as c, i (i)}
									<Table.Row data-testid="vat-calendar-correction" data-status={c.status}>
										<Table.Cell>
											{c.fiscalYearName ?? i18nMsg('vat-calendar-fiscal-year-assumed', 'fin d’exercice supposée au 31.12')}
										</Table.Cell>
										<Table.Cell>
											{date(c.deadlinePeriod.from)} – {date(c.deadlinePeriod.till)}
											{#if c.deadlinePeriod.periodicityAssumed}
												<span class="text-muted-foreground text-xs"
													>({i18nMsg('vat-calendar-periodicity-assumed', 'périodicité supposée')})</span
												>
											{/if}
										</Table.Cell>
										<Table.Cell>{date(c.filingDue)}</Table.Cell>
										<Table.Cell>{date(c.finalizedOn)}</Table.Cell>
										<Table.Cell>{vatCorrectionStatusLabel(c.status)}</Table.Cell>
									</Table.Row>
								{/each}
							</Table.Body>
						</Table.Root>
					{/if}
					<p class="text-sm">
						<a class={LINK_CLASS} href={`/vat?year=${d.year}`} data-testid="vat-calendar-annual-link"
							>{i18nMsg('vat-calendar-annual-link', 'Voir la concordance annuelle')}</a
						>
					</p>
				</section>
			{/if}

			{#if d.instalments}
				{@const inst = d.instalments}
				<section class="space-y-2" data-testid="vat-calendar-instalments" data-source={inst.source}>
					<h2 class="text-lg font-semibold">{i18nMsg('vat-calendar-instalments-title', 'Acomptes')}</h2>
					{#if inst.source === 'legal'}
						<p class="text-sm" data-testid="vat-calendar-instalments-legal">
							{i18nMsg(
								'vat-calendar-instalments-legal',
								'Échéances légales : saisissez les acomptes facturés par l’AFC pour suivre leur paiement.',
							)}
							<!-- Story 87-5b (AC-10) — vers l'écran des acomptes de l'année. -->
							<a class={LINK_CLASS} href={vatInstalmentsHref(d.year)} data-testid="vat-calendar-instalments-link"
								>{canWriteInstalments
									? i18nMsg('vat-calendar-instalments-enter-link', 'Saisir les acomptes')
									: i18nMsg('vat-calendar-instalments-view-link', 'Voir les acomptes')}</a
							>
						</p>
					{/if}
					<Table.Root>
						<Table.Header>
							<Table.Row>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-sequence', 'Acompte')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-due-date', 'Échéance')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-share', 'Part')}</Table.Head>
								<Table.Head scope="col" class="text-right">{i18nMsg('vat-calendar-col-amount', 'Montant')}</Table.Head>
								<Table.Head scope="col">{i18nMsg('vat-calendar-col-instalment-status', 'Statut')}</Table.Head>
							</Table.Row>
						</Table.Header>
						<Table.Body>
							{#each inst.items as a (a.sequence)}
								<Table.Row data-testid="vat-calendar-instalment" data-status={a.status}>
									<Table.Cell>
										{#if inst.source === 'recorded' && a.instalmentId !== null}
											<!-- Story 87-5b (AC-10) — la ligne saisie, mise en évidence à l'écran des acomptes. -->
											<a
												class={LINK_CLASS}
												href={vatInstalmentsHref(d.year, a.instalmentId)}
												data-testid="vat-calendar-instalment-link">{a.sequence}</a
											>
										{:else}
											{a.sequence}
										{/if}
									</Table.Cell>
									<Table.Cell>{date(a.dueDate)}</Table.Cell>
									<Table.Cell>{a.share === null ? '' : vatInstalmentShareLabel(a.share)}</Table.Cell>
									<Table.Cell class="text-right">
										{#if a.amount !== null}
											<Amount value={formatReportAmount(a.amount)} />
										{:else}
											{i18nMsg('vat-calendar-instalment-billed', 'facturé par l’AFC')}
										{/if}
									</Table.Cell>
									<Table.Cell>
										{#if a.status === 'expected'}
											<StatusBadge tone="neutral" label={vatInstalmentExpectedLabel()} />
										{:else}
											<StatusBadge
												tone={vatPaymentStatusTone(a.status)}
												label={vatReturnPaymentStatusLabel(a.status, false)}
											/>
										{/if}
									</Table.Cell>
								</Table.Row>
							{/each}
						</Table.Body>
					</Table.Root>
				</section>
			{/if}

			<section class="space-y-2" data-testid="vat-calendar-threshold">
				<h2 class="text-lg font-semibold">{i18nMsg('vat-calendar-threshold-title', 'Seuil de libération')}</h2>
				{#if d.turnover}
					<p data-testid="vat-calendar-turnover">
						{i18nMsg('vat-calendar-turnover', 'Chiffre d’affaires { $year } : { $amount } ({ $basis }) ; seuil : { $threshold }', {
							year: d.year,
							amount: formatReportAmount(d.turnover.amount),
							basis: vatTurnoverBasisLabel(d.turnover.basis),
							threshold: formatReportAmount(d.turnover.threshold),
						})}
					</p>
				{:else}
					<p data-testid="vat-calendar-turnover-none">
						{i18nMsg('vat-calendar-turnover-none', 'Aucun chiffre d’affaires lu pour cette année.')}
					</p>
				{/if}
				<p class="text-muted-foreground text-sm">
					{i18nMsg(
						'vat-calendar-threshold-disclaimer',
						'Chiffre approché, hors TVA, prestations exclues non comptées : il ne remplace pas votre propre calcul (art. 10 LTVA).',
					)}
				</p>
			</section>
		</div>
	{/if}
</div>
