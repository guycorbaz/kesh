<!--
  Story 87-5b (AC-8, C-5b-6) — le panneau des acomptes du décompte annuel, monté **hors** des
  panneaux de 104-5 (après eux) dans la branche de la version courante de `VatFilingPanel` et dans
  la vue d'une version passée de `VatFilingSection`, en lecture seule. Monté **seulement** quand le
  détail porte `instalments` non `null` (version initiale de la période unique d'une année annuelle,
  remplacée comprise, 87-5a AC-10) : aucun test de périodicité ici (mutation M-6).

  Tout vient du détail du décompte (aucune seconde lecture, aucun calcul) : nombre, impôt (omis s'il
  est absent), total facturé, total payé, reste à payer (`vatReturnPayablePhrase`), notices servies,
  lien « Gérer les acomptes », et la phrase qui dit que le montant calculé du panneau *Paiement* est
  ce reste à payer.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { vatReturnPayablePhrase } from '$lib/features/vat-returns/vat-returns-labels';
	import { vatInstalmentsHref } from './vat-instalments-labels';
	import type { VatReturnInstalments } from './vat-instalments.types';

	interface Props {
		/** L'année du décompte (lien vers l'écran des acomptes). */
		year: number;
		instalments: VatReturnInstalments;
		/**
		 * Story 87-6a2 (AC-6, 87-5a L-6) — le statut de la version lue, facultatif. `superseded` (initiale
		 * remplacée par un rectificatif) : la mention « la différence du rectificatif se paie à part ».
		 * Passé par la vue d'une version passée (`VatFilingSection`) ; non passé par la version courante
		 * (`VatFilingPanel`) : pas de mention.
		 */
		status?: string;
	}

	let { year, instalments, status }: Props = $props();
</script>

<section class="space-y-2 rounded border p-3 text-sm" data-testid="vat-return-instalments" aria-labelledby="vat-return-instalments-title">
	<h3 class="font-medium" id="vat-return-instalments-title">{i18nMsg('vat-instalments-summary-title', 'Acomptes TVA')}</h3>
	<dl class="grid grid-cols-[max-content_1fr] gap-x-3 gap-y-1">
		<dt class="text-muted-foreground">{i18nMsg('vat-instalments-summary-count', 'Acomptes saisis')}</dt>
		<dd data-testid="vat-return-instalments-count">{instalments.count}</dd>
		{#if instalments.annualTax !== undefined && instalments.annualTax !== null}
			<dt class="text-muted-foreground">{i18nMsg('vat-instalments-summary-annual-tax', 'Impôt du décompte')}</dt>
			<dd class="tabular-nums" data-testid="vat-return-instalments-annual-tax">{vatReturnPayablePhrase(instalments.annualTax)}</dd>
		{/if}
		<dt class="text-muted-foreground">{i18nMsg('vat-instalments-summary-invoiced', 'Total facturé')}</dt>
		<dd class="tabular-nums" data-testid="vat-return-instalments-invoiced">{formatReportAmount(instalments.invoicedTotal)}</dd>
		<dt class="text-muted-foreground">{i18nMsg('vat-instalments-summary-paid', 'Total payé')}</dt>
		<dd class="tabular-nums" data-testid="vat-return-instalments-paid">{formatReportAmount(instalments.paidTotal)}</dd>
		<dt class="text-muted-foreground">{i18nMsg('vat-instalments-summary-remaining', 'Reste à payer')}</dt>
		<dd class="tabular-nums font-medium" data-testid="vat-return-instalments-remaining">
			{vatReturnPayablePhrase(instalments.remainingToPay)}
		</dd>
	</dl>
	{#each instalments.notices as n, i (i)}
		<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-return-instalments-notice" data-code={n.code}>
			{n.message ?? n.code}
		</p>
	{/each}
	{#if status === 'superseded'}
		<p data-testid="vat-return-instalments-superseded-note">
			{i18nMsg(
				'vat-instalments-summary-superseded-note',
				'Ce décompte initial est remplacé par un rectificatif : la différence du rectificatif se paie à part.',
			)}
		</p>
	{/if}
	<p class="text-muted-foreground" data-testid="vat-return-instalments-computed-note">
		{i18nMsg(
			'vat-instalments-summary-computed-note',
			'Le montant calculé du panneau Paiement est ce reste à payer : les acomptes payés en sont déduits.',
		)}
	</p>
	<p>
		<a class={LINK_CLASS} href={vatInstalmentsHref(year)} data-testid="vat-return-instalments-link"
			>{i18nMsg('vat-instalments-summary-link', 'Gérer les acomptes')}</a
		>
	</p>
</section>
