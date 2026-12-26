<!--
@component
Story 87-7a (AC-8) — l'avis d'une contre-passation à confirmer : la facture de cette écriture de
transition TVA a été réglée, soldée, annulée ou reprise depuis (`409 VAT_TRANSITION_ENTRY_SETTLED`).
`message` est la phrase du serveur, déjà traduite ; `details`, ce que la transition a déplacé et ce
qui a été fait depuis, du plus récent au plus ancien.
-->
<script lang="ts">
	import Big from 'big.js';
	import Notice from '$lib/components/ui/notice/notice.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatSwissAmount } from './balance';
	import type { SettledTransitionDetails, SettledTransitionGesture } from './journal-entries.types';

	let { message, details }: { message: string; details: SettledTransitionDetails } = $props();

	function vatSentence(v: SettledTransitionDetails['vat'][number]): string {
		const amount = formatSwissAmount(new Big(v.amount));
		const account = `${v.accountNumber} ${v.accountName}`;
		return details.direction === 'received_to_agreed'
			? i18nMsg('journal-entries-reverse-settled-vat-added', 'TVA portée au décompte par cette transition : { $amount } ({ $account })', { amount, account })
			: i18nMsg('journal-entries-reverse-settled-vat-removed', 'TVA retirée du décompte par cette transition : { $amount } ({ $account })', { amount, account });
	}

	function kindLabel(kind: SettledTransitionGesture['kind']): string {
		switch (kind) {
			case 'settlement':
				return i18nMsg('journal-entries-reverse-settled-kind-settlement', 'Encaissement');
			case 'write_off':
				return i18nMsg('journal-entries-reverse-settled-kind-write-off', 'Escompte, perte ou autre solde');
			case 'payment':
				return i18nMsg('journal-entries-reverse-settled-kind-payment', 'Paiement');
			case 'credit_note':
				return i18nMsg('journal-entries-reverse-settled-kind-credit-note', 'Avoir');
			default:
				return i18nMsg('journal-entries-reverse-settled-kind-transition', 'Autre transition');
		}
	}

	let hasCreditNote = $derived(details.since.some((g) => g.kind === 'credit_note'));
</script>

<div class="mb-4 flex flex-col gap-2 text-sm" data-testid="reverse-settled-transition">
	<Notice tone="attention" data-testid="reverse-settled-transition-notice">{message}</Notice>
	{#each details.vat as v (v.accountNumber)}
		<p data-testid="reverse-settled-transition-vat">{vatSentence(v)}</p>
	{:else}
		<p data-testid="reverse-settled-transition-no-vat">
			{i18nMsg('journal-entries-reverse-settled-no-vat', "Cette transition n'a déplacé que le montant hors TVA.")}
		</p>
	{/each}
	<p>
		{#if details.period}
			{i18nMsg('journal-entries-reverse-settled-period', 'Période : du { $from } au { $to }', {
				from: formatSwissDate(details.period.from),
				to: formatSwissDate(details.period.to)
			})}
		{:else}
			{i18nMsg('journal-entries-reverse-settled-date', 'Date de la transition : { $date }', {
				date: formatSwissDate(details.entryDate)
			})}
		{/if}
	</p>
	<p>{i18nMsg('journal-entries-reverse-settled-since', 'Fait depuis :')}</p>
	<ul class="list-disc pl-5">
		{#each details.since as g (g.journalEntryId)}
			<li>
				<a
					class={LINK_CLASS}
					href={`/journal-entries/${g.journalEntryId}`}
					data-testid="reverse-settled-transition-since"
					>{i18nMsg('journal-entries-reverse-settled-item', '{ $kind } du { $date }, écriture n° { $number }', {
						kind: kindLabel(g.kind),
						date: formatSwissDate(g.date),
						number: String(g.entryNumber)
					})}</a
				>
			</li>
		{/each}
	</ul>
	<p data-testid="reverse-settled-transition-remedy">
		{#if hasCreditNote}
			{i18nMsg(
				'journal-entries-reverse-settled-remedy-credit-note',
				"Un avoir émis ne s'annule pas : faites vérifier ce point avant de contre-passer."
			)}
		{:else}
			{i18nMsg(
				'journal-entries-reverse-settled-remedy',
				"Défaites d'abord tout ce qui a été fait depuis, en commençant par le plus récent. Contre-passez ensuite cette écriture, puis enregistrez de nouveau les paiements à leur date."
			)}
		{/if}
	</p>
</div>
