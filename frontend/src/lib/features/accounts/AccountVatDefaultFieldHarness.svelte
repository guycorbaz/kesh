<script lang="ts">
	/**
	 * Banc de test de `AccountVatDefaultField` (Story 81-5b ; valeur numérique depuis 81-1d) :
	 * lie `value` comme le fait la page, montre son type (`number:<id>` ou `null`), et expose
	 * un bouton qui bascule `disabled` (rôle de TVA choisi). Non utilisé en production.
	 */
	import AccountVatDefaultField from './AccountVatDefaultField.svelte';
	import type { AccountType } from './accounts.types';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

	let {
		codes,
		current = null,
		initial = null,
		accountType = 'Expense',
	}: { codes: VatCodeResponse[]; current?: number | null; initial?: number | null; accountType?: AccountType } =
		$props();
	// svelte-ignore state_referenced_locally
	let value = $state<number | null>(initial);
	let disabled = $state(false);
</script>

<AccountVatDefaultField bind:value {codes} {current} {accountType} {disabled} idPrefix="h" />
<output data-testid="h-state">{value === null ? 'null' : `${typeof value}:${value}`}</output>
<button type="button" data-testid="h-vat-role" onclick={() => (disabled = !disabled)}>rôle</button>
