<!--
  Story 115-4 (#1609) — sous le pied d'une facture émise ailleurs : la TVA et le total de l'original, ceux que Kesh
  calcule, et leur différence. Il montre, il ne juge pas : les bornes d'un écart sont au serveur.
-->
<script lang="ts">
	import { Amount } from '$lib/components/ui/amount';
	import * as Table from '$lib/components/ui/table';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { comparedText, totalLabel, vatLabel, type ComparedAmount } from './external-invoice';

	interface Props {
		vat: ComparedAmount;
		total: ComparedAmount;
	}
	let { vat, total }: Props = $props();
</script>

{#snippet row(label: string, amounts: ComparedAmount, testid: string)}
	<Table.Row data-testid={testid}>
		<Table.Head scope="row" class="font-normal">{label}</Table.Head>
		<Table.Cell class="text-right"><Amount value={comparedText(amounts.original)} data-testid="{testid}-original" /></Table.Cell>
		<Table.Cell class="text-right"><Amount value={comparedText(amounts.kesh)} data-testid="{testid}-kesh" /></Table.Cell>
		<Table.Cell class="text-right">
			<Amount value={comparedText(amounts.difference, true)} data-testid="{testid}-difference" />
		</Table.Cell>
	</Table.Row>
{/snippet}

<div class="ml-auto mt-4 max-w-xl" data-testid="invoice-external-comparison">
	<Table.Root>
		<Table.Header>
			<Table.Row>
				<Table.Head>{i18nMsg('invoices-external-compare-title', 'Comparaison')}</Table.Head>
				<Table.Head class="text-right">{i18nMsg('invoices-external-compare-original', 'Original')}</Table.Head>
				<Table.Head class="text-right">{i18nMsg('invoices-external-compare-kesh', 'Calcul de Kesh')}</Table.Head>
				<Table.Head class="text-right">{i18nMsg('invoices-external-compare-difference', 'Différence')}</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{@render row(vatLabel(), vat, 'invoice-external-compare-vat')}
			{@render row(totalLabel(), total, 'invoice-external-compare-total')}
		</Table.Body>
	</Table.Root>
</div>
