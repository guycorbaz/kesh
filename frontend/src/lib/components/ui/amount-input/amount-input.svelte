<!--
@component
Un champ de montant (Story 80-3, #2237, charte FO7) : le texte à droite et, à la **sortie** du champ,
une saisie claire d'au plus deux décimales réécrite `1’250.00` (`formatAmountInput`).

Une saisie vide, ambiguë (« 1.250 »), illisible, négative ou à plus de deux décimales reste **telle
quelle** : c'est le contrôle de la page qui la refuse. Rien ne se réécrit pendant la frappe.

`value` (liée) est le **texte** du champ, apostrophes comprises : `new Big(value)` lèverait une
exception. La page le lit par la lecture commune (`readJournalAmount` et ce qui en dérive) avant de
calculer ou d'envoyer. Une page qui ouvre une valeur enregistrée la met d'abord sous cette forme par
`formatAmountInput`, sinon traverser le champ la « modifierait ».

**À ne pas employer** pour un taux, une quantité ou un prix à plus de deux décimales. Le composant ne
porte ni message ni `aria-invalid` : la page les pose (`FormField`).

```svelte
<FormField label="Montant (CHF)" error={errors.montant}>
	{#snippet children(control)}<AmountInput bind:value={montant} {...control} />{/snippet}
</FormField>
```
-->
<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { cn } from '$lib/utils.js';
	import { formatAmountInput } from '$lib/shared/utils/amount-reading';
	import { Input } from '../input';

	type Props = Omit<HTMLInputAttributes, 'type' | 'value' | 'files' | 'inputmode'> & {
		/** Le texte du champ (lié). */
		value?: string;
		ref?: HTMLInputElement | null;
		[attribut: `data-${string}`]: unknown;
	};

	let {
		ref = $bindable(null),
		value = $bindable(''),
		onblur,
		class: className,
		...restProps
	}: Props = $props();
</script>

<Input
	bind:ref
	bind:value
	type="text"
	inputmode="decimal"
	class={cn('text-right tabular-nums', className)}
	{...restProps}
	onblur={(e) => {
		value = formatAmountInput(value);
		onblur?.(e);
	}}
/>
