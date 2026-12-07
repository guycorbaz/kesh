<script lang="ts">
	// Story 95-5 (#1951) — la liste unique des exercices de l'accueil, au-dessus des
	// deux graphiques : tous les exercices de la société, clos compris, du plus récent
	// au plus ancien (l'ordre de l'API). Elle ne fait que **choisir** : le défaut est
	// décidé par le serveur, et la valeur affichée est celle de la réponse reçue.
		import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { homepageFiscalYearLabels } from './fiscal-year-labels';

	interface Props {
		fiscalYears: readonly FiscalYearResponse[];
		/** L'exercice affiché, ou `null` tant qu'aucune synthèse n'a abouti. */
		selectedId: number | null;
		onSelect: (id: number) => void;
	}
	let { fiscalYears, selectedId, onSelect }: Props = $props();

	let labels = $derived(
		homepageFiscalYearLabels(fiscalYears, i18nMsg('homepage-fiscal-year-closed', 'Clôturé')),
	);

	function onChange(event: Event) {
		const id = Number((event.currentTarget as HTMLSelectElement).value);
		if (Number.isInteger(id) && id > 0) onSelect(id);
	}
</script>

<div class="mt-2 flex flex-wrap items-center gap-2">
	<label for="homepage-fiscal-year" class="text-sm font-medium text-text">
		{i18nMsg('homepage-fiscal-year-label', 'Exercice affiché')}
	</label>
	<select
		id="homepage-fiscal-year"
		class="rounded-md border border-border bg-white px-3 py-1.5 text-sm text-text"
		data-testid="homepage-fiscal-year-select"
		value={selectedId === null ? '' : String(selectedId)}
		onchange={onChange}
	>
		{#if selectedId === null}
			<option value="" disabled>{i18nMsg('homepage-fiscal-year-placeholder', 'Choisir un exercice')}</option>
		{/if}
		{#each fiscalYears as fy (fy.id)}
			<option value={String(fy.id)} selected={fy.id === selectedId}>
				{labels.get(fy.id)}
			</option>
		{/each}
	</select>
</div>
