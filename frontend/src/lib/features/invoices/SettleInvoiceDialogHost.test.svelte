<!--
  Doublure de test (Story 15-6b, test 18) — hôte de `SettleInvoiceDialog` qui lui passe ses props
  UNE À UNE, comme un vrai parent, et ne change que `accounts` (bouton `host-load-accounts`)
  ou `open` (bouton `host-toggle-open` — réouverture, revue de code P1, finding L7), la facture
  (`host-reread`, objet remplacé comme par une relecture de la fiche) ou la liste des comptes
  bancaires (`host-load-banks`) — Story 118-7, revue de code P2, finding M1.

  ⚠️ Pourquoi pas `rerender` : celui de @testing-library/svelte remplace l'objet de props entier
  (`$state.raw`), si bien que CHAQUE prop paraît changée et que l'effet de réinitialisation du
  dialogue se rejoue — ce qu'un parent réel ne provoque pas. Le test serait rouge sur un
  composant juste. Le suffixe `.test.` tient ce fichier hors des relevés i18n et hors du build.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import SettleInvoiceDialog from './SettleInvoiceDialog.svelte';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

	type Props = {
		lateAccounts: AccountResponse[];
		bankAccounts: BankAccountSummary[];
		lateBankAccounts?: BankAccountSummary[];
		amountDue?: string | null;
		rereadDue?: string | null;
	};
	let {
		lateAccounts,
		bankAccounts,
		lateBankAccounts = [],
		amountDue = '100.00',
		rereadDue = '100.00',
	}: Props = $props();
	let invoice = $state(untrack(() => ({ amountDue })));
	let banks = $state(untrack(() => bankAccounts));
	let accounts = $state<AccountResponse[]>([]);
	let open = $state(true);
</script>

<button type="button" data-testid="host-load-accounts" onclick={() => (accounts = lateAccounts)}>
	charger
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
<SettleInvoiceDialog
	{open}
	onOpenChange={() => {}}
	invoiceDate="2026-01-01"
	amountDue={invoice.amountDue}
	{accounts}
	bankAccounts={banks}
	onConfirm={() => {}}
/>
