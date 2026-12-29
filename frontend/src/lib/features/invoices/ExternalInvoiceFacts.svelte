<!--
  Story 115-4 (#1609) — l'original d'une facture émise ailleurs, en lecture : son numéro, ses montants, son arrondi, sa
  référence ; et, avec `differences`, ce qui sépare ses montants du calcul de Kesh.
-->
<script lang="ts">
	import Big from 'big.js';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		comparedText,
		numberLabel,
		referenceLabel,
		roundingLabel,
		roundingRuleLabel,
		totalLabel,
		vatLabel,
	} from './external-invoice';
	import type { ExternalInvoiceResponse, InvoiceResponse } from './invoices.types';

	interface Props {
		invoice: InvoiceResponse;
		original: ExternalInvoiceResponse;
		differences?: boolean;
	}
	let { invoice, original, differences = false }: Props = $props();

	/** Un montant de l'original, suivi de sa différence si elle n'est pas nulle. */
	function amount(value: string, difference: string): string {
		const text = comparedText(value);
		if (!differences || new Big(difference).eq(0)) return text;
		return i18nMsg('invoices-external-difference', '{ $amount } (différence avec le calcul de Kesh : { $difference })', {
			amount: text,
			difference: comparedText(difference, true),
		});
	}

	const facts = $derived([
		[numberLabel(), invoice.invoiceNumber ?? '—'],
		[totalLabel(), amount(original.totalInclVat, original.totalDifference)],
		[vatLabel(), amount(original.vatTotal, original.vatDifference)],
		[roundingLabel(), roundingRuleLabel(invoice.vatRounding ?? 'per_rate')],
		[referenceLabel(), original.paymentReference ?? '—'],
	]);
</script>

<dl class="grid grid-cols-1 gap-3 text-sm md:grid-cols-2">
	{#each facts as [label, value] (label)}
		<div>
			<dt class="text-text-muted">{label}</dt>
			<dd class="wrap-anywhere tabular-nums">{value}</dd>
		</div>
	{/each}
</dl>
