<script lang="ts">
	// Story 33-3b (#918) — les deux graphiques de l'accueil et leurs états. Un échec
	// se DIT, une seule fois : prétendre qu'il n'y a rien est le défaut même de #388.
	// Story 95-5 (#1951) — la liste des exercices passe au-dessus des deux graphiques ;
	// elle reste en place à chaque état de la synthèse (chargement et échec compris).
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
	import ExpensePieCard from './ExpensePieCard.svelte';
	import FiscalYearPicker from './FiscalYearPicker.svelte';
	import { FULL_WIDTH_ABOVE_MONTHS } from './homepage-charts';
	import MonthlyBarsCard from './MonthlyBarsCard.svelte';
	import { homepageFiscalYearLabels } from './fiscal-year-labels';
	import type { HomepageSummary } from './homepage-summary.api';

	interface Props {
		state: 'loading' | 'ready' | 'error';
		summary: HomepageSummary | null;
		/** La liste des exercices de la société, quand elle est arrivée. */
		fiscalYears?: readonly FiscalYearResponse[] | null;
		fiscalYearsState?: 'loading' | 'ready' | 'error';
		/** L'exercice affiché : celui de la dernière réponse, ou le choix tenté. */
		selectedId?: number | null;
		onSelect?: (id: number) => void;
	}
	let {
		state,
		summary,
		fiscalYears = null,
		fiscalYearsState = 'loading',
		selectedId = null,
		onSelect = () => {},
	}: Props = $props();

	const messageClass = 'mt-6 rounded-lg border border-border bg-white p-6 text-sm text-text-muted shadow-sm';

	let labels = $derived(
		homepageFiscalYearLabels(fiscalYears ?? [], i18nMsg('homepage-fiscal-year-closed', 'Clôturé')),
	);
</script>

{#if fiscalYearsState === 'ready' && fiscalYears && fiscalYears.length > 0}
	<FiscalYearPicker {fiscalYears} {labels} {selectedId} {onSelect} />
{:else if fiscalYearsState === 'error'}
	<p class="mt-2 text-sm text-text-muted" data-testid="homepage-fiscal-years-unavailable">
		{i18nMsg('homepage-fiscal-years-unavailable', 'La liste des exercices est indisponible.')}
	</p>
{/if}

{#if state === 'loading'}
	<p class={messageClass} aria-busy="true" data-testid="homepage-charts-loading">
		{i18nMsg('homepage-charts-loading', 'Chargement des graphiques…')}
	</p>
{:else if state === 'error' || summary === null}
	<p class={messageClass} data-testid="homepage-charts-unavailable">
		{i18nMsg('homepage-charts-unavailable', 'Graphiques indisponibles pour le moment.')}
	</p>
{:else if summary.state === 'noOpenFiscalYear'}
	<p class={messageClass} data-testid="homepage-charts-no-fiscal-year">
		{i18nMsg('homepage-charts-no-fiscal-year', 'Aucun exercice en cours ni terminé à afficher.')}
	</p>
{:else}
	<div class="mt-6 grid grid-cols-1 gap-6 min-[1440px]:grid-cols-3">
		<MonthlyBarsCard {summary} fiscalYearLabel={labels.get(summary.fiscalYear.id)} />
		<ExpensePieCard
			{summary}
			fiscalYearLabel={labels.get(summary.fiscalYear.id)}
			fullWidth={summary.months.length > FULL_WIDTH_ABOVE_MONTHS}
		/>
	</div>
{/if}
