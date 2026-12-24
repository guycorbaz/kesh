<!--
  Story 25-3-a-1 (#414) — Les règlements d'une facture, et leur annulation.

  Présentationnel : reçoit `settlements` déjà triés serveur (du plus ancien au
  plus récent) et délègue l'annulation au parent (`onCancel`), qui confirme,
  appelle l'API et relit la facture.

  ⛔ **Le bouton ne s'affiche que si le serveur a dit `cancellable`** — calculé
  par la fonction même qui refuserait le clic. Sinon, le MOTIF prend sa place :
  un bouton qui échoue au clic est le défaut que la Story 24-4a a déjà payé.
  ⚠️ Le rôle n'entre pas dans `cancellable` : c'est `canManage` qui masque le
  bouton pour un rôle en lecture seule, le serveur refusant de toute façon.

  Story 25-3-b (#418) — un règlement refusé parce que RAPPROCHÉ porte, à côté
  de son motif, le bouton « Annuler le rapprochement » : le parent ouvre le
  dialogue partagé (`features/reconciliation/CancelReconciliationDialog`) sur
  la transaction bancaire que le serveur nomme (`cancelBlockedDocumentId`).

  Namespace i18n : clés `invoices-*` (composant sous `features/invoices/`,
  contrainte lint #30) ; les motifs communs viennent du module partagé.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatExactAmount } from './invoice-helpers';
	import { invoiceSettlementCancelMessage } from './settlement-cancel';
	import { writeOffNatureLabel } from './write-off';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import type { InvoiceSettlementResponse } from './invoices.types';
	import VatCodeLabel from '$lib/features/vat-codes/VatCodeLabel.svelte';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';

	let {
		settlements,
		canManage,
		onCancel,
		onCancelReconciliation,
		codes = [],
	}: {
		settlements: InvoiceSettlementResponse[];
		canManage: boolean;
		onCancel: (settlement: InvoiceSettlementResponse) => void;
		/** Story 25-3-b — ouvre l'annulation du rapprochement de la transaction nommée. */
		onCancelReconciliation?: (bankTransactionId: number) => void;
		/** Story 85-5 (AC-11 b) — les codes de la facture, pour nommer le code de chaque part. */
		codes?: readonly VatCodeResponse[];
	} = $props();

	function typeLabel(s: InvoiceSettlementResponse): string {
		// Story 25-4-d2b : un solde se nomme par sa nature.
		if (s.settlementType === 'write_off') {
			const nature = s.writeOffNature ? writeOffNatureLabel(s.writeOffNature) : '';
			return i18nMsg('invoices-settlements-type-write-off', 'Solde — { $nature }', { nature });
		}
		return s.settlementType === 'bank_transfer'
			? i18nMsg('invoices-settlements-type-bank', 'Virement bancaire')
			: i18nMsg('invoices-settlements-type-internal', 'Espèces ou autre compte');
	}
</script>

{#if settlements.length > 0}
	<section class="space-y-2" data-testid="invoice-settlements">
		<h2 class="text-lg font-semibold">
			{i18nMsg('invoices-settlements-title', 'Règlements')}
		</h2>
		<table class="w-full border-collapse text-sm">
			<thead>
				<tr class="border-b border-border text-left">
					<th class="py-2 pr-2">{i18nMsg('invoices-settlements-col-date', 'Date')}</th>
					<th class="py-2 pr-2 text-right">
						{i18nMsg('invoices-settlements-col-amount', 'Montant')}
					</th>
					<th class="py-2 pr-2">{i18nMsg('invoices-settlements-col-mode', 'Mode')}</th>
					<th class="py-2 pr-2">{i18nMsg('invoices-settlements-col-entry', 'Écriture')}</th>
					<th class="py-2 pr-2"></th>
				</tr>
			</thead>
			<tbody>
				{#each settlements as s (s.id)}
					<tr class="border-b border-border align-top" data-testid="invoice-settlement-row">
						<!-- Story v0171 (#879) : date en forme suisse. -->
						<td class="py-2 pr-2" data-testid="invoice-settlement-date">
							{formatSwissDate(s.settledOn)}
						</td>
						<td class="py-2 pr-2 text-right font-mono">{formatExactAmount(s.amount)}</td>
						<td class="py-2 pr-2" data-testid="invoice-settlement-mode">
							{typeLabel(s)}
							{#if (s.vatShares ?? []).length > 0}
								<!-- Story 85-5 (AC-11 b) : la TVA corrigée par part (code, taux, montant),
								     lue sur la ventilation figée ; aucun calcul à l'écran (C-5-5). -->
								<ul class="mt-1 text-xs text-text-muted" data-testid="invoice-settlement-vat-shares">
									{#each s.vatShares ?? [] as part, i (i)}
										<li data-testid="invoice-settlement-vat-share">
											{i18nMsg('invoices-settlements-vat-share', 'TVA corrigée')} —
											<!-- Revue de code P1 (L1) : le taux s'écrit une fois — dans le libellé
											     du code, ou seul pour une part sans code ; le montant après « : ».
											     Revue de code P3 (L7) : « — » sépare le libellé du code. -->
											{#if part.vatCodeId !== null}
												<VatCodeLabel codeId={part.vatCodeId} {codes} testid="invoice-settlement-vat-share-code" />
											{:else}
												<span data-testid="invoice-settlement-vat-share-rate">
													{libelleTaux(part.ratePercent, i18nLocale())}
												</span>
											{/if}
											:
											<span class="font-mono" data-testid="invoice-settlement-vat-share-amount">
												{formatExactAmount(part.vatAmount)}
											</span>
										</li>
									{/each}
								</ul>
							{/if}
						</td>
						<td class="py-2 pr-2">
							<a class="underline" href="/journal-entries/{s.journalEntryId}">
								{i18nMsg('invoices-settlements-entry-link', "Voir l'écriture")}
							</a>
						</td>
						<td class="py-2 pr-2 text-right">
							{#if s.cancellable}
								{#if canManage}
									<Button
										variant="outline"
										size="sm"
										onclick={() => onCancel(s)}
										data-testid="invoice-settlement-cancel"
									>
										{s.settlementType === 'write_off'
											? i18nMsg('invoices-write-off-cancel-button', 'Annuler le solde')
											: i18nMsg('invoices-settlement-cancel-button', 'Annuler le règlement')}
									</Button>
								{/if}
							{:else if s.cancelBlockedBy}
								<span
									class="text-xs text-text-muted"
									data-testid="invoice-settlement-cancel-blocked"
								>
									{invoiceSettlementCancelMessage(s.cancelBlockedBy, s.cancelBlockedLabel)}
								</span>
								{#if s.cancelBlockedBy === 'MATCHED_BANK_TRANSACTION' && s.cancelBlockedDocumentId !== null && canManage && onCancelReconciliation}
									{@const bankTransactionId = s.cancelBlockedDocumentId}
									<Button
										variant="outline"
										size="sm"
										class="mt-1"
										onclick={() => onCancelReconciliation(bankTransactionId)}
										data-testid="invoice-settlement-cancel-reconciliation"
									>
										{i18nMsg(
											'invoices-settlement-cancel-reconciliation',
											'Annuler le rapprochement',
										)}
									</Button>
								{/if}
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</section>
{/if}
