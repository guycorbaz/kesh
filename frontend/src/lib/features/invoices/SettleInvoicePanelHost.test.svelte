<!--
  Doublure de test (Story 15-6b, test 18) — hôte de `SettleInvoicePanel` qui lui passe ses props
  UNE À UNE, comme un vrai parent, et ne change que `accounts` (bouton `host-load-accounts`)
  ou l'ouverture (bouton `host-toggle-open` — réouverture, revue de code P1, finding L7), la facture
  (`host-reread`, objet remplacé comme par une relecture de la fiche) ou la liste des comptes
  bancaires (`host-load-banks`) — Story 118-7, revue de code P2, finding M1. Story 116-4a : retirer
  les comptes (`host-drop-accounts`) et refuser (`host-refuse`).

  ⚠️ Pourquoi pas `rerender` : celui de @testing-library/svelte remplace l'objet de props entier
  (`$state.raw`), si bien que CHAQUE prop paraît changée — ce qu'un parent réel ne provoque pas. Le
  suffixe `.test.` tient ce fichier hors des relevés i18n et hors du build.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import SettleInvoicePanel from './SettleInvoicePanel.svelte';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

	type Props = {
		lateAccounts: AccountResponse[];
		bankAccounts: BankAccountSummary[];
		lateBankAccounts?: BankAccountSummary[];
		amountDue?: string | null;
		rereadDue?: string | null;
		onclose?: () => void;
		onConfirm?: () => void;
	};
	let {
		lateAccounts,
		bankAccounts,
		lateBankAccounts = [],
		amountDue = '100.00',
		rereadDue = '100.00',
		onclose = () => {},
		onConfirm = () => {},
	}: Props = $props();
	let invoice = $state(untrack(() => ({ amountDue })));
	let banks = $state(untrack(() => bankAccounts));
	let accounts = $state<AccountResponse[]>([]);
	let open = $state(true);
	let submitting = $state(false);
	let errorMsg = $state('');
</script>

<button type="button" data-testid="host-load-accounts" onclick={() => (accounts = lateAccounts)}>
	charger
</button>
<button type="button" data-testid="host-drop-accounts" onclick={() => (accounts = lateAccounts.slice(1))}>
	retirer
</button>
<button type="button" data-testid="host-toggle-open" onclick={() => (open = !open)}>
	basculer
</button>
<button type="button" data-testid="host-reread" onclick={() => (invoice = { amountDue: rereadDue })}>
	relire
</button>
<button type="button" data-testid="host-load-banks" onclick={() => (banks = lateBankAccounts)}>
	banques
</button>
<button
	type="button"
	data-testid="host-refuse"
	onclick={() => {
		errorMsg = 'Refus du serveur';
		submitting = false;
	}}
>
	refuser
</button>
{#if open}
	<SettleInvoicePanel
		{onclose}
		invoiceDate="2026-01-01"
		amountDue={invoice.amountDue}
		{accounts}
		bankAccounts={banks}
		{submitting}
		{errorMsg}
		onConfirm={() => {
			errorMsg = '';
			submitting = true;
			onConfirm();
		}}
	/>
{/if}
