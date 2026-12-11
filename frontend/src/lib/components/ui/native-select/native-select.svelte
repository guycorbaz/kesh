<!--
@component
La liste déroulante d'un formulaire (Story 98-5, #1977, règle D1) : le `<select>` **natif**, habillé
comme `Input` (même hauteur, même bord, même rayon, même focus, même état `aria-invalid`), avec un
chevron à droite.

**À employer pour tout choix dans une liste de formulaire** : lisible au clavier et par les lecteurs
d'écran sans travail, et `selectOption` de Playwright la pilote. `value` se lie (`bind:value`), y compris
à `null` (`<option value={null}>`) ; `children` sont les `<option>`. Se pose dans `FormField`, dont elle
reçoit `id`, `aria-describedby` et `aria-invalid` par étalement.

**À ne pas employer** pour un filtre sans libellé de formulaire dont la largeur serait libre : donner
alors une classe de largeur (`w-48`), **fusionnée sur l'enveloppe**. `ui/select` (bits-ui) est en voie de
retrait des formulaires : ses importeurs sont inscrits à la garde `formulaires-inventory.test.ts`, chacun
« à migrer vers `NativeSelect` ».

```svelte
<FormField label="Parent" optional>
	{#snippet children(control)}
		<NativeSelect bind:value={parentId} {...control}>
			<option value={null}>— Aucun</option>
			{#each racines as r (r.id)}<option value={r.id}>{r.code}</option>{/each}
		</NativeSelect>
	{/snippet}
</FormField>
```
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLSelectAttributes } from 'svelte/elements';
	import { ChevronDown } from '@lucide/svelte';
	import { cn } from '$lib/utils.js';
	import { INPUT_CLASSES } from '../input/input-classes';

	type Props = Omit<HTMLSelectAttributes, 'children'> & {
		ref?: HTMLSelectElement | null;
		children?: Snippet;
	};

	let {
		ref = $bindable(null),
		value = $bindable(),
		class: className,
		'data-slot': dataSlot = 'native-select',
		children,
		...restProps
	}: Props = $props();
</script>

<div class={cn('relative w-full', className)}>
	<select
		bind:this={ref}
		bind:value
		data-slot={dataSlot}
		class={cn(INPUT_CLASSES, 'appearance-none pr-8')}
		{...restProps}
	>
		{@render children?.()}
	</select>
	<ChevronDown
		class="pointer-events-none absolute right-2 top-1/2 h-4 w-4 -translate-y-1/2 text-text-muted"
		aria-hidden="true"
	/>
</div>
