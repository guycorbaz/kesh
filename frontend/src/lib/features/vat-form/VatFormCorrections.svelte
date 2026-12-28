<!--
  Story 83-3b (AC-7, C-4-7, C-4-12) — le tableau « Corrections » du détail d'un chiffre : une ligne
  par entrée de `corrections` de ce chiffre (une par écriture, chiffre et code), dans l'ordre de la
  réponse — date, écriture liée, code, motif (le libellé de l'écriture, en entier et en texte),
  montant — et le total, somme décimale exacte (`sumAmounts`), égale au chiffre.

  Le chiffre « de correction » se reconnaît **à la réponse** (un `box` présent dans
  `corrections`) : aucun numéro de chiffre n'est écrit ici. Sans entrée pour ce chiffre, rien.
-->
<script lang="ts">
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import { sumAmounts } from './vat-form-sum';
	import type { VatFormCorrection } from './vat-form.types';

	interface Props {
		/** Les corrections du formulaire (`FormulaireTva.corrections`). */
		corrections: VatFormCorrection[] | undefined;
		/** Le chiffre du détail ouvert. */
		box: number;
		/**
		 * Story 86-5b (passes P3, P4) — la méthode de la période : en méthode simple, le tableau a un
		 * titre court (« Corrections »), jamais « Corrections de l'impôt préalable », et ne répète pas
		 * l'intitulé du 415 du formulaire TDFN, que porte déjà le titre du détail.
		 */
		method?: string;
	}

	let { corrections, box, method = 'effective' }: Props = $props();

	const entrees = $derived((corrections ?? []).filter((c) => c.box === box));
	const total = $derived(sumAmounts(entrees.map((c) => c.amount)));
</script>

{#if entrees.length > 0}
	<div class="mb-4 overflow-x-auto" data-testid="vat-form-corrections">
		<h3 class="mb-1 font-semibold" data-testid="vat-form-corrections-title">
			{isSimpleVatMethod(method)
				? i18nMsg('vat-form-corrections-title-simple', 'Corrections')
				: i18nMsg('vat-form-corrections-title', 'Corrections de l’impôt préalable')}
		</h3>
		<table class="w-full text-sm">
			<thead>
				<tr class="border-b text-left">
					<th class="px-2 py-1">{i18nMsg('vat-form-column-date', 'Date')}</th>
					<th class="px-2 py-1">{i18nMsg('vat-form-column-entry', 'Écriture')}</th>
					<th class="px-2 py-1">{i18nMsg('vat-form-column-code', 'Code TVA')}</th>
					<th class="px-2 py-1">{i18nMsg('vat-form-corrections-column-reason', 'Motif')}</th>
					<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-contribution', 'Contribution')}</th>
				</tr>
			</thead>
			<tbody>
				{#each entrees as c, i (i)}
					<tr class="border-b align-top" data-testid="vat-form-correction-row">
						<td class="px-2 py-1 whitespace-nowrap">{formatSwissDate(c.entryDate)}</td>
						<td class="px-2 py-1"
							><EntryLink entryId={c.entryId} label={String(c.entryNumber)} testId="vat-form-correction-entry-{c.entryId}" /></td
						>
						<td class="px-2 py-1">{c.vatCode}</td>
						<td class="px-2 py-1 break-words whitespace-pre-wrap" data-testid="vat-form-correction-reason">{c.reason}</td>
						<td class="px-2 py-1 text-right tabular-nums">{formatReportAmount(c.amount)}</td>
					</tr>
				{/each}
			</tbody>
			<tfoot>
				<tr class="border-t font-semibold">
					<td class="px-2 py-1" colspan="4">{i18nMsg('vat-form-detail-total', 'Total')}</td>
					<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-form-corrections-total" data-value={total ?? ''}
						>{total === null ? '—' : formatReportAmount(total)}</td
					>
				</tr>
			</tfoot>
		</table>
	</div>
{/if}
