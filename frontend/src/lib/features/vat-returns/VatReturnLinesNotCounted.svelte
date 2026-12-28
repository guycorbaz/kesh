<!--
  Story 86-9 — les lignes d'un décompte que Kesh ne compte pas : l'écriture, le montant, ce qu'est la ligne et ce
  que son omission fait au chiffre d'affaires déclaré (`lineNotServedWhat`), puis le total. `why` ajoute ce qui
  empêche de la corriger : avant la confirmation (dépôt, fichier XML), non sur une version déposée.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { lineNotServedTotals, lineNotServedWhat } from '$lib/features/vat-form/line-not-served';
	import type { VatReturnLineNotCounted, VatReturnLinesNotCountedTotals } from './vat-returns.types';

	interface Props {
		lines: VatReturnLineNotCounted[];
		/** La méthode du décompte, si la ligne ne la porte pas (`expected`). */
		method: string;
		totals?: VatReturnLinesNotCountedTotals;
		why?: boolean;
	}

	let { lines, method, totals, why = false }: Props = $props();
</script>

<ul class="list-disc pl-5 text-sm">
	{#each lines as l, i (`${l.lineId ?? ''}-${i}`)}
		<li data-testid="vat-returns-line-not-counted">
			{i18nMsg('vat-returns-line-not-counted', 'Écriture { $entry }, { $amount } : { $detail }', {
				entry: l.entryNumber ?? '—',
				amount: l.amount === undefined ? '—' : formatReportAmount(l.amount),
				detail: lineNotServedWhat({ ...l, expected: l.expected ?? method }, vatMethodLabel(l.expected ?? method), why),
			})}
		</li>
	{/each}
</ul>
{#each lineNotServedTotals(totals, method) as total (total)}
	<p class="text-sm font-medium" data-testid="vat-returns-lines-not-counted-total">{total}</p>
{/each}
