<!--
  « Ce loyer est peut-être déjà facturé », avec un lien par facture, ou « Kesh n'a pas pu vérifier »
  (Story 80-5c, AC-15). Rendu sur la page d'une facture de loyer et dans sa fenêtre de validation.

  `data-sveltekit-reload` : le lien va d'une facture à une autre, même route. SvelteKit garderait la page,
  qui ne lit sa facture qu'au montage : l'adresse changerait sous la facture de départ.
-->
<script lang="ts">
	import MessageLinks from '$lib/shared/navigation/MessageLinks.svelte';
	import { linkMarker } from '$lib/shared/utils/message-links';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { RemarqueDeLoyer } from '$lib/features/leases/lease-other-invoices.svelte';

	interface Props {
		remarque: RemarqueDeLoyer;
		/** Préfixe des `data-testid` : `-other-invoice` et `-other-unknown`. */
		testid: string;
	}
	let { remarque, testid }: Props = $props();

	const links = $derived(
		remarque.autres.map((o, i) => ({
			marker: linkMarker(i),
			href: `/invoices/${o.id}`,
			label: o.invoiceNumber ?? i18nMsg('invoice-status-draft', 'Brouillon'),
			testid: `${testid}-other-invoice-${o.id}`
		}))
	);
	const CLASSE = 'rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm';
</script>

{#if links.length > 0}
	<p class={CLASSE} role="status" data-testid="{testid}-other-invoice" data-sveltekit-reload>
		<MessageLinks
			text={i18nMsg(
				'invoice-lease-other-invoice',
				'Ce loyer est peut-être déjà facturé : { $list }. Contrôlez avant de valider.',
				{ list: links.map((l) => l.marker).join(', ') }
			)}
			{links}
		/>
	</p>
{:else if remarque.inconnue}
	<p class={CLASSE} role="status" data-testid="{testid}-other-unknown">
		{i18nMsg('invoice-lease-other-unknown', 'Kesh n’a pas pu vérifier si ce loyer est déjà facturé.')}
	</p>
{/if}
