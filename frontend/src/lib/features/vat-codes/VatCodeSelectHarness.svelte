<script lang="ts">
	/**
	 * Banc de test de `VatCodeSelect` (Story 81-1d, AC-3) : lie `value` comme un appelant,
	 * compte les appels d'`onchoose`, et peut placer le sélecteur **dans le dialogue de
	 * l'application** (`dansUnDialogue`), celui de `VatCodeDialog`, pour éprouver *Échap* et
	 * le choix à la souris. Non utilisé en production.
	 */
	import * as Dialog from '$lib/components/ui/dialog';
	import VatCodeSelect from './VatCodeSelect.svelte';
	import type { AccountType } from '$lib/features/accounts/accounts.types';
	import type { ProvenanceDuCode } from './vat-code-select';
	import type { VatCodeKind, VatCodeResponse, VatMethod } from './vat-codes.types';

	let {
		codes,
		initial = null,
		stored = null,
		accountType = null,
		kind = null,
		method = null,
		jurisdiction = null,
		provenance = null,
		accountDefault = null,
		exclude = null,
		disabled = false,
		hint = undefined,
		dansUnDialogue = false,
	}: {
		codes: VatCodeResponse[];
		initial?: number | null;
		stored?: number | null;
		accountType?: AccountType | null;
		kind?: VatCodeKind | null;
		method?: VatMethod | null;
		jurisdiction?: string | null;
		provenance?: ProvenanceDuCode;
		accountDefault?: number | null;
		exclude?: number | null;
		disabled?: boolean;
		hint?: string;
		dansUnDialogue?: boolean;
	} = $props();

	// svelte-ignore state_referenced_locally
	let value = $state<number | null>(initial);
	let choix = $state<(number | null)[]>([]);
	let ouvert = $state(true);
</script>

{#snippet selecteur()}
	<VatCodeSelect
		bind:value
		{codes}
		{stored}
		{accountType}
		{kind}
		{method}
		{jurisdiction}
		{provenance}
		{accountDefault}
		{exclude}
		{disabled}
		{hint}
		idPrefix="h"
		label="Code TVA"
		onchoose={(id) => (choix = [...choix, id])}
	/>
{/snippet}

{#if dansUnDialogue}
	<Dialog.Root bind:open={ouvert}>
		<Dialog.Content data-testid="h-dialog">
			<div class="grid max-h-[60vh] gap-3 overflow-y-auto pr-1">
				{@render selecteur()}
			</div>
		</Dialog.Content>
	</Dialog.Root>
	<output data-testid="h-dialog-open">{ouvert}</output>
{:else}
	{@render selecteur()}
{/if}
<output data-testid="h-state">{value === null ? 'null' : value}</output>
<output data-testid="h-chosen">{JSON.stringify(choix)}</output>
