<!--
@component
L'en-tête d'une colonne que l'on trie (Story 98-4, #1975) : un vrai bouton dans le `<th>`, donc *Tab*,
*Entrée* et *Espace*, et le sens du tri dit au lecteur d'écran par `aria-sort`.

Toute la cellule réagit au clic : la zone du bouton s'étend au `<th>` (`after:inset-0`), sans `onclick` sur lui.

**À employer** pour toute colonne triable, dans `Table.Row`, à la place d'un `Table.Head` à `onclick`.
Le composant ne trie rien et ne choisit pas le sens : la page reçoit `onsort` et rend `direction`
(`null` : la liste n'est pas triée sur cette colonne). La page garde le tableau affiché pendant la
relecture, sinon le bouton disparaît et le focus avec lui ; une page qui masque son tableau pendant la
relecture (l'échéancier) rend le focus au bouton trié une fois la liste relue.

`align="right"` pour une colonne de montants : l'icône passe avant le libellé, qui reste au-dessus des
chiffres. Les attributs (`data-testid`…) vont au bouton. Aucune classe reçue : la forme est la même partout.

```svelte
<Table.SortHead direction={sens} onsort={() => trier('Date')} data-testid="invoices-sort-date">Date</Table.SortHead>
```
-->
<script lang="ts">
	import { ArrowDown, ArrowUp, ArrowUpDown } from '@lucide/svelte';
	import type { Snippet } from 'svelte';
	import Head from './table-head.svelte';

	type Props = {
		/** Le sens du tri sur cette colonne, `null` si la liste est triée autrement. */
		direction: 'asc' | 'desc' | null;
		/** Appelé quand on demande le tri sur cette colonne. */
		onsort: () => void;
		align?: 'left' | 'right';
		/** Le libellé de la colonne, déjà traduit. */
		children: Snippet;
		'data-testid'?: string;
	};

	let { direction, onsort, align = 'left', children, 'data-testid': testid }: Props = $props();

	const ariaSort = $derived(direction === null ? 'none' : direction === 'asc' ? 'ascending' : 'descending');
</script>

<Head aria-sort={ariaSort} class={['relative', align === 'right' && 'text-right']}>
	<button
		type="button"
		class={[
			'inline-flex cursor-pointer items-center gap-1 rounded-sm align-middle underline-offset-2 after:absolute after:inset-0 hover:underline',
			align === 'right' && 'flex-row-reverse',
		]}
		data-testid={testid}
		onclick={onsort}
	>
		{@render children()}
		{#if direction === 'asc'}
			<ArrowUp class="size-3.5 shrink-0" aria-hidden="true" />
		{:else if direction === 'desc'}
			<ArrowDown class="size-3.5 shrink-0" aria-hidden="true" />
		{:else}
			<ArrowUpDown class="size-3.5 shrink-0 opacity-40" aria-hidden="true" />
		{/if}
	</button>
</Head>
