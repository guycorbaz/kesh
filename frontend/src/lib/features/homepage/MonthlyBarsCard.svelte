<script lang="ts">
	// Story 33-3b (#918) — les revenus et les dépenses de chaque mois de l'exercice.
	// Le SVG est une image (`role="img"`), sans aucun élément focalisable ; le clavier
	// et le lecteur d'écran passent par le vrai tableau voisin (C-e332-16).
	// Story 34-10 (#970) : couleurs unies, revenus en vert à gauche, dépenses en rouge à
	// droite ; la position et la légende portent ce que la couleur ne porte pas.
	import { goto } from '$app/navigation';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		BAR_EXPENSE,
		BAR_REVENUE,
		FULL_WIDTH_ABOVE_MONTHS,
		axisLabels,
		chartAmount,
		chartWidth,
		followMark,
		monthHref,
		monthLabel,
		monthYearLabel,
		monthlyBars,
		totalBars,
		TOTAL_LABEL_SIZE,
		type ChartBox,
		type TotalsBox,
	} from './homepage-charts';
	import type { HomepageSummary } from './homepage-summary.api';

	interface Props {
		summary: Extract<HomepageSummary, { state: 'open' }>;
		/** Le libellé de l'exercice dans la liste de l'accueil (95-5) ; à défaut, son nom. */
		fiscalYearLabel?: string;
	}
	let { summary, fiscalYearLabel }: Props = $props();
	let yearName = $derived(fiscalYearLabel ?? summary.fiscalYear.name);

	let n = $derived(summary.months.length);
	let wide = $derived(n > FULL_WIDTH_ABOVE_MONTHS);
	let width = $derived(chartWidth(n));
	let box = $derived.by((): ChartBox => {
		const base: ChartBox = {
			width,
			height: wide ? 360 : 320,
			marginTop: 12,
			marginBottom: wide ? 34 : 36,
			marginLeft: 0,
			// Une étiquette centrée sur le dernier groupe ne déborde pas.
			marginRight: wide ? 36 : 8,
		};
		// La marge suit la plus longue graduation.
		const longest = Math.max(...monthlyBars(summary.months, base).ticks.map((t) => t.label.length));
		return { ...base, marginLeft: longest * (wide ? 10 : 11) + 14 };
	});
	let chart = $derived(monthlyBars(summary.months, box));
	let labels = $derived(axisLabels(summary.months, i18nLocale()));

	// Le total de l'exercice (95-6, #1273) : deux colonnes sur leur propre échelle, à droite
	// du graphique (sous lui sur un écran étroit). Hauteur fixe : le graphique, lui, se met à
	// l'échelle de sa carte.
	const TOTALS_BOX: TotalsBox = { width: 224, height: 264, marginTop: 28, marginBottom: 28 };
	let totals = $derived(totalBars(summary.totalRevenues, summary.totalExpenses, TOTALS_BOX));

	// Le survol d'une barre (95-6, #1155) : la moitié gauche d'un mois est celle des revenus,
	// la moitié droite celle des dépenses. L'état repart à vide quand le résumé change
	// (un autre exercice : rien n'est visé sur lui).
	type Kind = 'revenue' | 'expense';
	let active = $state<{ month: string; kind: Kind } | null>(null);
	$effect.pre(() => {
		void summary;
		active = null;
	});
	let hoverLine = $derived.by(() => {
		if (!active) return '';
		const m = summary.months.find((x) => x.month === active!.month);
		if (!m) return '';
		const month = monthYearLabel(m.month, i18nLocale());
		return active.kind === 'revenue'
			? i18nMsg('homepage-charts-month-revenues', '{ $month } : revenus { $amount }', { month, amount: chartAmount(m.revenues) })
			: i18nMsg('homepage-charts-month-expenses', '{ $month } : dépenses { $amount }', { month, amount: chartAmount(m.expenses) });
	});

	/** Au doigt, un toucher ouvre le mois : aucune mise en évidence (C-2). */
	function aim(event: PointerEvent, month: string, kind: Kind) {
		if (event.pointerType === 'touch') return;
		active = { month, kind };
	}
	function leave() {
		active = null;
	}
	/** Une barre existe-t-elle sous la zone visée ? Sinon rien à accentuer ni à estomper. */
	let aimedBar = $derived(
		active
			? chart.groups.find((g) => g.month.month === active!.month)?.[active.kind === 'revenue' ? 'revenue' : 'expense'] !==
					null
			: false,
	);
	const barState = (month: string, kind: Kind): { 'data-highlighted'?: 'true'; 'data-dimmed'?: 'true' } => {
		if (!active || !aimedBar) return {};
		return active.month === month && active.kind === kind ? { 'data-highlighted': 'true' } : { 'data-dimmed': 'true' };
	};
</script>

<div
	class="rounded-lg border border-border bg-white p-6 shadow-sm {wide ? 'min-[1440px]:col-span-3' : 'min-[1440px]:col-span-2'}"
	data-testid="homepage-card-monthly-bars"
>
	<h2 class="text-lg font-semibold text-text">
		{i18nMsg('homepage-charts-bars-title', 'Revenus et dépenses par mois')}
	</h2>
	<p class="text-sm text-text-muted">{yearName}</p>

	<ul class="mt-3 flex flex-wrap gap-4 text-sm text-text">
		<li class="flex items-center gap-2">
			<svg aria-hidden="true" width="14" height="14"><rect width="14" height="14" fill={BAR_REVENUE.color} /></svg>
			{i18nMsg('homepage-charts-legend-revenues', 'Revenus')}
		</li>
		<li class="flex items-center gap-2">
			<svg aria-hidden="true" width="14" height="14"><rect width="14" height="14" fill={BAR_EXPENSE.color} /></svg>
			{i18nMsg('homepage-charts-legend-expenses', 'Dépenses')}
		</li>
	</ul>

	<!-- Une ligne à hauteur réservée : le montant de la barre visée, sans que rien ne bouge. -->
	<p class="mt-2 h-6 text-sm font-medium text-text" data-testid="homepage-chart-hover-amount">{hoverLine}</p>

	<div class="mt-1 flex flex-col gap-4 lg:flex-row lg:items-start">
	<!-- Un seul écouteur sur l'image : le clavier passe par le tableau. -->
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
	<svg
		class="chart h-auto w-full lg:min-w-0 lg:flex-1 {wide ? 'wide max-w-[1200px]' : 'max-w-3xl'}"
		role="img"
		aria-labelledby="homepage-bars-title homepage-bars-desc"
		viewBox="0 0 {width} {box.height}"
		onclick={(event) => followMark(event, goto)}
	>
		<!-- `<desc>` et non `<title>` : un `<title>` enfant direct du svg est l'infobulle native du navigateur (C-3). -->
		<desc id="homepage-bars-title">{i18nMsg('homepage-charts-bars-title', 'Revenus et dépenses par mois')}</desc>
		<desc id="homepage-bars-desc">
			{n === 1
				? i18nMsg('homepage-charts-bars-desc-one', '{ $year } : revenus { $revenues }, dépenses { $expenses }, sur un mois.', {
						year: yearName,
						revenues: chartAmount(summary.totalRevenues),
						expenses: chartAmount(summary.totalExpenses),
					})
				: i18nMsg('homepage-charts-bars-desc', '{ $year } : revenus { $revenues }, dépenses { $expenses }, sur { $months } mois.', {
						year: yearName,
						revenues: chartAmount(summary.totalRevenues),
						expenses: chartAmount(summary.totalExpenses),
						months: n,
					})}
		</desc>

		{#each chart.ticks as tick (tick.value.toString())}
			<line x1={box.marginLeft} x2={width - box.marginRight} y1={tick.y} y2={tick.y} stroke="var(--color-border)" />
			<text class="axis" x={box.marginLeft - 8} y={tick.y} text-anchor="end" dominant-baseline="middle">{tick.label}</text>
		{/each}

		{#each chart.groups as group (group.month.month)}
			<g
				class="mark"
				data-href={monthHref(group.month)}
				data-testid="homepage-chart-month-mark"
				data-month={group.month.month}
			>
				<!-- Deux demi-zones sur toute la hauteur : une barre minuscule ou absente se vise quand même. -->
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<rect class="zone" data-zone="revenue" x={group.x} y={chart.plotTop} width={group.width / 2} height={chart.plotBottom - chart.plotTop} fill="transparent" pointer-events="all" onpointerenter={(e) => aim(e, group.month.month, 'revenue')} onpointerleave={leave} />
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<rect class="zone" data-zone="expense" x={group.x + group.width / 2} y={chart.plotTop} width={group.width / 2} height={chart.plotBottom - chart.plotTop} fill="transparent" pointer-events="all" onpointerenter={(e) => aim(e, group.month.month, 'expense')} onpointerleave={leave} />
				{#if group.revenue}
					<rect data-bar="revenue" {...barState(group.month.month, 'revenue')} x={group.revenue.x} y={group.revenue.y} width={group.revenue.width} height={group.revenue.height} fill={BAR_REVENUE.color} pointer-events="none" />
				{/if}
				{#if group.expense}
					<rect data-bar="expense" {...barState(group.month.month, 'expense')} x={group.expense.x} y={group.expense.y} width={group.expense.width} height={group.expense.height} fill={BAR_EXPENSE.color} pointer-events="none" />
				{/if}
			</g>
		{/each}

		<line x1={box.marginLeft} x2={width - box.marginRight} y1={chart.zeroY} y2={chart.zeroY} stroke="var(--color-text-muted)" stroke-width="1.5" />

		{#each labels as label (label.index)}
			<text
				class="axis"
				x={chart.groups[label.index].x + chart.groups[label.index].width / 2}
				y={box.height - 8}
				text-anchor="middle"
			>{label.text}</text>
		{/each}
	</svg>

	<!-- Le total de l'exercice : sa propre échelle, un trait le sépare du graphique. -->
	<div class="shrink-0 border-t border-border pt-4 lg:border-l lg:border-t-0 lg:pl-4 lg:pt-0">
		<!-- L'intitulé visible nomme aussi l'image (aria-labelledby) : caché aux lecteurs d'écran, il n'est lu qu'une fois. -->
		<p id="homepage-total-heading" class="mx-auto w-56 text-center text-sm font-semibold text-text" aria-hidden="true" data-testid="homepage-total-heading">
			{i18nMsg('homepage-charts-total-title', 'Total de l’exercice')}
		</p>
		<svg
			class="total mx-auto h-auto w-56"
			role="img"
			data-testid="homepage-total-summary"
			aria-labelledby="homepage-total-heading homepage-total-desc"
			viewBox="0 0 {TOTALS_BOX.width} {TOTALS_BOX.height}"
		>
			<desc id="homepage-total-desc">
				{i18nMsg('homepage-charts-total-desc', '{ $year } : total de l’exercice, revenus { $revenues }, dépenses { $expenses }.', {
					year: yearName,
					revenues: chartAmount(summary.totalRevenues),
					expenses: chartAmount(summary.totalExpenses),
				})}
			</desc>
			<line x1="0" x2={TOTALS_BOX.width} y1={totals.zeroY} y2={totals.zeroY} stroke="var(--color-text-muted)" stroke-width="1.5" />
			{#each [{ kind: 'revenue', col: totals.revenue, color: BAR_REVENUE.color, amount: summary.totalRevenues }, { kind: 'expense', col: totals.expense, color: BAR_EXPENSE.color, amount: summary.totalExpenses }] as c (c.kind)}
				{#if c.col.bar}
					<rect data-testid="homepage-total-column-{c.kind}" x={c.col.bar.x} y={c.col.bar.y} width={c.col.bar.width} height={c.col.bar.height} fill={c.color} />
				{/if}
				<text
					class="total-amount"
					data-testid="homepage-total-amount-{c.kind}"
					x={c.col.x + c.col.width / 2}
					y={c.col.labelY}
					font-size={TOTAL_LABEL_SIZE}
					text-anchor="middle"
				>{chartAmount(c.amount)}</text>
			{/each}
		</svg>
	</div>
	</div>

	{#if chart.isEmpty}
		<p class="mt-2 text-sm text-text-muted" data-testid="homepage-charts-empty">
			{i18nMsg('homepage-charts-empty', 'Aucun mouvement net de produits ou de charges dans cet exercice.')}
		</p>
	{/if}

	<details class="mt-3 text-sm" data-testid="homepage-chart-months-details">
		<summary class="cursor-pointer text-primary">
			{i18nMsg('homepage-charts-months-summary', 'Détail par mois')}
		</summary>
		<table class="mt-2 w-full">
			<caption class="sr-only">{i18nMsg('homepage-charts-bars-title', 'Revenus et dépenses par mois')}</caption>
			<thead>
				<tr class="border-b border-border text-left text-text-muted">
					<th scope="col" class="py-1 font-medium">{i18nMsg('homepage-charts-th-month', 'Mois')}</th>
					<th scope="col" class="py-1 text-right font-medium">{i18nMsg('homepage-charts-legend-revenues', 'Revenus')}</th>
					<th scope="col" class="py-1 text-right font-medium">{i18nMsg('homepage-charts-legend-expenses', 'Dépenses')}</th>
				</tr>
			</thead>
			<tbody>
				{#each summary.months as m (m.month)}
					<tr class="border-b border-border last:border-0" data-month={m.month} data-revenues={m.revenues} data-expenses={m.expenses}>
						<th scope="row" class="py-1 text-left font-normal">
							<a class="text-primary underline" href={monthHref(m)} data-testid="homepage-chart-month-link">{monthYearLabel(m.month, i18nLocale())}</a>
						</th>
						<td class="py-1 text-right font-mono">{chartAmount(m.revenues)}</td>
						<td class="py-1 text-right font-mono">{chartAmount(m.expenses)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</details>
</div>

<style>
	/* Corps en unités du `viewBox`, un par largeur, sans adaptation au téléphone. La page
	   ne descend pas sous 1280 px (`min-w-[1280px]`, `(app)/+layout.svelte`) : une fenêtre
	   plus étroite la parcourt de côté. Sous 1440 px, les deux cartes s'empilent : la carte
	   s'élargit, et `max-w-*` borne le dessin (C-e332-30) ; `lg:` ne place plus que le résumé
	   à droite du graphique. */
	.chart :global(.axis) {
		fill: var(--color-text-muted);
		font-size: 18px;
	}
	.chart.wide :global(.axis) {
		font-size: 18px;
	}
	.mark {
		cursor: pointer;
	}
	.zone:hover {
		fill: var(--color-surface-alt);
	}
	/* La barre visée : un contour ; les autres s'estompent. Les couleurs de la légende ne changent pas. */
	[data-highlighted='true'] {
		stroke: var(--color-text);
		stroke-width: 1.5;
	}
	[data-dimmed='true'] {
		opacity: 0.35;
	}
	.total-amount {
		fill: var(--color-text);
		font-weight: 600;
	}
</style>
