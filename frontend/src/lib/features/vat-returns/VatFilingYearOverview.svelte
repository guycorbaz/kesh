<!--
  Story 84-3b (AC-3, C-3b-2) — la vue d'ensemble de l'année : chaque période, dans l'ordre de la
  réponse, avec son statut de dépôt (repère visuel **et** texte), la date du dépôt, la révision au-delà
  de 1, la mention « brouillon en cours » d'une période rouverte, le motif d'une période
  indisponible. Chaque ligne mène à l'adresse de sa période (même adresse que le sélecteur de
  83-2b, entrée d'historique poussée).
-->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { buildVatFormSearch } from '$lib/features/vat-form/vat-form-url';
	import { vatFormPeriodLabel, vatFormUnavailableLabel } from '$lib/features/vat-form/vat-form-labels';
	import { vatReturnStatusLabel } from './vat-returns-labels';
	import type { VatReturnsOfYear } from './vat-returns.types';

	interface Props {
		data: VatReturnsOfYear;
		/** La période choisie, marquée `aria-current`. */
		period: number | null;
	}

	let { data, period }: Props = $props();

	function libelle(n: number): string {
		return data.periodicity ? vatFormPeriodLabel(data.periodicity, n, data.year) : `${data.year} / ${n}`;
	}

	function adresse(n: number): string {
		return `?${buildVatFormSearch({ year: data.year, period: n, box: null, rate: null })}`;
	}

	function aller(e: MouseEvent, n: number): void {
		if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
		e.preventDefault();
		void goto(adresse(n), { keepFocus: true, noScroll: true });
	}

	/** La classe du repère visuel d'un statut (le texte porte toujours l'information). */
	function repere(status: string): string {
		switch (status) {
			case 'filed':
				return 'bg-success';
			case 'draft':
				return 'bg-warning';
			case 'reopened':
				return 'bg-orange-600';
			default:
				return 'bg-gray-300';
		}
	}
</script>

<section class="space-y-2" data-testid="vat-returns-overview">
	<h2 class="text-lg font-semibold">{i18nMsg('vat-returns-overview-title', 'Dépôts de l’année')}</h2>
	{#if data.periods.length === 0}
		<p class="text-sm" data-testid="vat-returns-overview-empty">
			{i18nMsg('vat-returns-overview-empty', 'Aucune période à déposer pour cette année.')}
		</p>
	{:else}
		<ul class="divide-y rounded border text-sm">
			{#each data.periods as p (p.number)}
				<li
					class="flex flex-wrap items-center gap-x-4 gap-y-1 px-3 py-2 {p.number === period ? 'bg-muted font-medium' : ''}"
					data-testid="vat-returns-overview-row-{p.number}"
					data-status={p.filing.status}
				>
					<a
						class="min-w-40 underline"
						href={adresse(p.number)}
						aria-current={p.number === period ? 'true' : undefined}
						data-testid="vat-returns-overview-link-{p.number}"
						onclick={(e) => aller(e, p.number)}>{libelle(p.number)}</a
					>
						<span class="inline-flex items-center gap-1" data-testid="vat-returns-overview-status-{p.number}">
							<span class="inline-block h-2 w-2 rounded-full {repere(p.filing.status)}" aria-hidden="true"></span>
							{vatReturnStatusLabel(p.filing.status)}
						</span>
						{#if (p.filing.status === 'filed' || p.filing.status === 'reopened') && p.filing.filedAt}
							<span class="text-muted-foreground">{formatSwissDate(p.filing.filedAt)}</span>
						{/if}
						{#if p.filing.revision !== null && p.filing.revision > 1}
							<span data-testid="vat-returns-overview-revision-{p.number}">
								{i18nMsg('vat-returns-overview-revision', 'version { $revision }', { revision: p.filing.revision })}
							</span>
						{/if}
						{#if p.filing.status === 'reopened' && p.filing.draftId !== null}
							<span data-testid="vat-returns-overview-draft-{p.number}">
								{i18nMsg('vat-returns-overview-draft-in-progress', 'brouillon en cours')}
							</span>
						{/if}
						{#if !p.available && p.unavailableReason}
							<span class="text-muted-foreground" data-testid="vat-returns-overview-unavailable-{p.number}"
								>{vatFormUnavailableLabel(p.unavailableReason)}</span
							>
						{/if}
				</li>
			{/each}
		</ul>
	{/if}
</section>
