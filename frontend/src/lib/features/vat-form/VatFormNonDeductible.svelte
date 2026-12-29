<!--
  Story 83-3b (AC-8, C-4-9, C-4-11, C-4-13) — la section « Part non déductible (information) » de
  l'écran *Décompte TVA*, sous la section II : une ligne par entrée de `nonDeductible` (code et
  taux), dans l'ordre de la réponse. Information **sans effet sur les chiffres**, part déductible
  du code **aujourd'hui**. Absente sans contenu.

  Un taux inconnu (`rate: null`) s'affiche « taux inconnu à la date », sans montants attendus ; un
  total d'affichage par colonne (Q-4-5), somme décimale exacte, masqué (tiret) pour les trois
  colonnes d'attendus si une entrée en porte un `null`.
-->
<script lang="ts">
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { sumAmounts } from './vat-form-sum';
	import type { VatFormNonDeductible } from './vat-form.types';

	interface Props {
		entries: VatFormNonDeductible[] | undefined;
	}

	let { entries }: Props = $props();

	const liste = $derived(entries ?? []);

	type Colonne = 'base' | 'expectedTax' | 'expectedDeductible' | 'expectedNonDeductible' | 'deductedTax';
	const COLONNES: readonly Colonne[] = ['base', 'expectedTax', 'expectedDeductible', 'expectedNonDeductible', 'deductedTax'];

	/** Le total d'une colonne ; `null` si une valeur manque (attendu sans taux) ou est illisible. */
	function total(c: Colonne): string | null {
		const valeurs = liste.map((e) => e[c]);
		if (valeurs.some((v) => v === null)) return null;
		return sumAmounts(valeurs as string[]);
	}

	function montant(v: string | null): string {
		return v === null ? '—' : formatReportAmount(v);
	}

	function entete(c: Colonne): string {
		switch (c) {
			case 'base':
				return i18nMsg('vat-form-non-deductible-column-base', 'Base');
			case 'expectedTax':
				return i18nMsg('vat-form-non-deductible-column-expected-tax', 'TVA attendue');
			case 'expectedDeductible':
				return i18nMsg('vat-form-non-deductible-column-expected-deductible', 'Part déductible attendue');
			case 'expectedNonDeductible':
				return i18nMsg('vat-form-non-deductible-column-expected-non-deductible', 'Part non déductible attendue');
			case 'deductedTax':
				return i18nMsg('vat-form-non-deductible-column-deducted-tax', 'Impôt préalable déduit');
		}
	}
</script>

{#if liste.length > 0}
	<section class="mb-6" data-testid="vat-form-non-deductible">
		<h3 class="mb-1 font-semibold">{i18nMsg('vat-form-non-deductible-title', 'Part non déductible (information)')}</h3>
		<p class="mb-2 text-sm text-muted-foreground">
			{i18nMsg('vat-form-non-deductible-note', 'Information sans effet sur les chiffres du décompte. La part déductible est celle du code aujourd’hui : la changer modifie cette information pour les périodes passées, jamais leurs chiffres.')}
		</p>
		<div class="overflow-x-auto">
			<table class="w-full text-sm">
				<thead>
					<tr class="border-b text-left">
						<th class="px-2 py-1">{i18nMsg('vat-form-column-code', 'Code TVA')}</th>
						<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-rate', 'Taux')}</th>
						<th class="px-2 py-1 text-right">{i18nMsg('vat-form-non-deductible-column-pct', 'Part déductible du code')}</th>
						{#each COLONNES as c (c)}
							<th class="px-2 py-1 text-right">{entete(c)}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each liste as e, i (i)}
						<tr class="border-b" data-testid="vat-form-non-deductible-row">
							<td class="px-2 py-1">{e.vatCode}</td>
							<td class="px-2 py-1 text-right tabular-nums {e.rate === null ? '' : 'whitespace-nowrap'}"
								>{e.rate === null
									? i18nMsg('vat-form-non-deductible-unknown-rate', 'taux inconnu à la date')
									: libelleTaux(e.rate, i18nLocale())}</td
							>
							<td class="px-2 py-1 text-right tabular-nums whitespace-nowrap">{libelleTaux(e.deductiblePct, i18nLocale())}</td>
							{#each COLONNES as c (c)}
								<td class="px-2 py-1 text-right tabular-nums">{e[c] === null ? '' : montant(e[c])}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
				<tfoot>
					<tr class="border-t font-semibold">
						<td class="px-2 py-1" colspan="3">{i18nMsg('vat-form-detail-total', 'Total')}</td>
						{#each COLONNES as c (c)}
							{@const t = total(c)}
							<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-form-non-deductible-total-{c}" data-value={t ?? ''}
								>{montant(t)}</td
							>
						{/each}
					</tr>
				</tfoot>
			</table>
		</div>
	</section>
{/if}
