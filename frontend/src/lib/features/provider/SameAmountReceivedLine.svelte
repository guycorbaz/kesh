<!--
@component
Story 110-4 (#1850) — la ligne à pastille bleue d'une proposition de prestataire : un montant identique est
déjà comptabilisé sur un autre compte bancaire. Une **information** : un `StatusBadge` de ton
`info` (le mot écrit) et une phrase ; le montant s'écrit au format suisse suivi de la devise de la
proposition (prop `currency`, comme la colonne « Montant ») ; rien ne bloque l'acceptation, rien ne demande de
confirmation. Rendue une fois par `ProviderReviewPage`, pour Stripe, PayPal et Wise.

Repères de test : `{testId}-same-amount-{id}` (la ligne), `{testId}-same-amount-badge-{id}`
(la pastille), `id` étant la transaction de la proposition.
-->
<script lang="ts">
	import Big from 'big.js';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissAmount } from '$lib/shared/utils/amount-format';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import type { SameAmountReceived } from './provider-review.types';

	interface Props {
		view: SameAmountReceived;
		testId: string;
		/** Devise de la proposition (celle de la colonne voisine) : la réception est « de même devise » par construction du critère. */
		currency: string;
	}

	let { view, testId, currency }: Props = $props();
</script>

<div
	class="mt-1 flex flex-wrap items-center gap-2 text-sm text-text"
	data-testid="{testId}-same-amount-{view.proposedTransactionId}"
>
	<StatusBadge
		tone="info"
		label={i18nMsg('provider-review-same-amount-badge', 'Montant identique')}
		data-testid="{testId}-same-amount-badge-{view.proposedTransactionId}"
	/>
	<span>
		{i18nMsg(
			'provider-review-same-amount-received',
			'Un montant identique ({ $amount }), du { $date }, est déjà comptabilisé sur { $account } (écriture n° { $entry }). Vérifiez qu’il ne s’agit pas de cette opération avant de l’accepter.',
			{
				amount: `${formatSwissAmount(new Big(view.amount))} ${currency}`,
				date: formatSwissDate(view.bookingDate),
				account: view.bankAccountLabel,
				entry: String(view.entryNumber),
			},
		)}
	</span>
</div>
