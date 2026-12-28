<!--
  Story 115-4 (#1609) — à la modification d'un brouillon : l'original d'une facture émise ailleurs, en lecture, et
  l'avertissement qu'une correction détache le PDF d'origine. Ce dernier vaut aussi pour un brouillon de Kesh qui a
  reçu son original. Rien ne paraît pour un brouillon ordinaire.
-->
<script lang="ts">
	import { authState } from '$lib/app/stores/auth.svelte';
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import ExternalInvoiceFacts from './ExternalInvoiceFacts.svelte';
	import { externalTitle } from './external-invoice';
	import type { InvoiceResponse } from './invoices.types';

	interface Props {
		invoice: InvoiceResponse;
	}
	let { invoice }: Props = $props();

	const canDelete = $derived(authState.currentUser?.role === 'Admin');
	const hasOriginalPdf = $derived(invoice.pdfOrigin === 'external' && !!invoice.pdfFrozenAt);
</script>

{#if invoice.external}
	<section class="space-y-3 rounded-md border border-border p-4" data-testid="invoice-external-readonly">
		<h2 class="text-lg font-semibold">{externalTitle()}</h2>
		<ExternalInvoiceFacts {invoice} original={invoice.external} />
		<p class="text-sm text-text-muted" data-testid="invoice-external-readonly-help">
			{canDelete
				? i18nMsg(
						'invoices-external-readonly-help',
						'Le numéro et les montants de l’original ne se corrigent pas ici. S’ils sont faux, supprimez ce brouillon et saisissez-le de nouveau.',
					)
				: i18nMsg(
						'invoices-external-readonly-help-ask',
						'Le numéro et les montants de l’original ne se corrigent pas ici. S’ils sont faux, demandez à un administrateur de supprimer ce brouillon, puis saisissez-le de nouveau.',
					)}
		</p>
	</section>
{/if}
{#if hasOriginalPdf}
	<Notice tone="attention" data-testid="invoice-external-detach-warning">
		{invoice.external
			? i18nMsg(
					'invoices-external-detach-warning',
					'Changer le client, la date ou un montant détache le PDF d’origine : vous le joindrez de nouveau depuis la page de la facture.',
				)
			: i18nMsg(
					'invoices-external-detach-warning-kesh',
					'Changer le client, la date ou un montant détache le PDF d’origine : vous le joindrez de nouveau depuis la page de la facture, après la validation.',
				)}
	</Notice>
{/if}
