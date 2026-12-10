<!--
  Story 5.4 — la pastille d'état de paiement d'une facture. Depuis la Story 98-2 (#1972), elle passe
  par la pastille commune `StatusBadge` : payée verte, en retard jaune, partiellement payée bleue,
  impayée grise. Le mot est toujours écrit.
-->
<script lang="ts">
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { PaymentStatus } from './invoice-helpers';
	import { PAYMENT_STATUS_TONES } from './payment-status-tone';

	/**
	 * ⚠️ `partial` (Story 24-2, #371) est **dérivé**, comme les trois autres :
	 * aucun état nouveau en base. `chk_invoices_status` n'autorise toujours que
	 * `draft / validated / cancelled` — « payée » se lit déjà sur `paidAt`, et
	 * « partielle » se lit sur « réglé > 0 alors que le solde n'est pas nul ».
	 */
	let { status }: { status: PaymentStatus } = $props();

	const LABEL_KEY: Record<PaymentStatus, string> = {
		paid: 'payment-status-paid',
		unpaid: 'payment-status-unpaid',
		overdue: 'payment-status-overdue',
		partial: 'payment-status-partial',
	};
	const LABEL_FALLBACK: Record<PaymentStatus, string> = {
		paid: 'Payée',
		unpaid: 'Impayée',
		overdue: 'En retard',
		partial: 'Partiellement payée',
	};

	let label = $derived(i18nMsg(LABEL_KEY[status], LABEL_FALLBACK[status]));
</script>

<StatusBadge tone={PAYMENT_STATUS_TONES[status]} {label} />
