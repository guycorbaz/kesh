<!--
@component
Le nombre d'éléments d'une liste et le passage d'une page à l'autre (Story 98-3, #1973).

**À employer** sous une liste paginée par `offset` et `limit`. `count` est le texte du nombre
d'éléments, déjà traduit : chaque liste a ses clés au singulier et au pluriel, et le pluriel reste
choisi par la page (le frontend reçoit les messages sans sélecteur Fluent). Le composant porte ses
quatre textes fixes : « Précédent », « Suivant », le nom de la navigation et la plage « 51–100 sur 120 »,
pour qu'aucune liste ne les réécrive.

**Une seule page** (`offset` 0 et `total` au plus `limit`) : le nombre d'éléments seul, ni plage ni
boutons. Au-delà : la plage et la navigation, boutons éteints (attribut `disabled`) aux extrémités ;
quand le bouton qui a le focus s'éteint, le focus passe sur l'autre bouton (Story 114-5, #2063), ce qui
ne tient que si la page garde la pagination montée pendant le chargement.
La plage se masque aussi quand elle serait fausse (`total` 0, ou `offset` au-delà du total) ; les
boutons restent alors, pour revenir. Les deux pages pilotes ne montrent la pagination que sous une liste
non vide : le cas ne s'y présente pas aujourd'hui.

**À ne pas employer** pour un défilement continu ni pour une liste non paginée. `data-testid` donne
`-count`, `-prev` et `-next`. Aucune classe reçue : la forme est la même partout.

```svelte
<Pagination {total} {offset} {limit} count={compteur} onoffset={(o) => (offset = o)} data-testid="invoices" />
```
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Props = {
		/** Le nombre total d'éléments de la liste, tous filtres posés. */
		total: number;
		/** Le rang du premier élément de la page (0 pour la première). */
		offset: number;
		/** La taille d'une page. */
		limit: number;
		/** Le texte du nombre d'éléments, déjà traduit (le pluriel est choisi par la page). */
		count: string;
		/** Reçoit le nouvel `offset` quand on change de page. */
		onoffset: (nouvelOffset: number) => void;
		/** Donne `<id>-count`, `<id>-prev` et `<id>-next`. */
		'data-testid'?: string;
	};

	let { total, offset, limit, count, onoffset, 'data-testid': id }: Props = $props();

	/** Une seule page : rien à parcourir, ni plage ni boutons. */
	const uneSeulePage = $derived(offset === 0 && total <= limit);
	/** La plage n'est dite que si elle est vraie : jamais « 51–0 sur 0 ». */
	const avecPlage = $derived(total > 0 && offset < total);
	const from = $derived(offset + 1);
	const to = $derived(Math.min(offset + limit, total));

	// #2063 — le bouton focalisé qui s'éteint (`disabled`) perd le focus, qui retombe
	// sur la page. Motif d'`AccountAutocomplete` (bouton « Réessayer ») : un
	// `$effect.pre` note, DOM encore d'avant la mise à jour, quel bouton avait le
	// focus ; le `$effect` le passe à l'autre si celui-là est éteint et l'autre non.
	// Un `onclick` ne suffit pas : une page qui change d'`offset` par la navigation
	// le fait plus tard.
	let prevEl = $state<HTMLButtonElement | null>(null);
	let nextEl = $state<HTMLButtonElement | null>(null);
	let focusAvant: HTMLButtonElement | null = null;
	$effect.pre(() => {
		void offset;
		void total;
		void limit;
		const actif = document.activeElement;
		focusAvant = actif === prevEl || actif === nextEl ? (actif as HTMLButtonElement) : null;
	});
	$effect(() => {
		void offset;
		void total;
		void limit;
		const avant = focusAvant;
		focusAvant = null;
		if (!avant || !avant.disabled) return;
		const autre = avant === prevEl ? nextEl : prevEl;
		if (autre && !autre.disabled) autre.focus();
	});
</script>

<div class="mt-4 flex items-center justify-between gap-4 text-sm text-text-muted">
	<div class="flex items-center gap-3">
		<span data-testid={id ? `${id}-count` : undefined}>{count}</span>
		{#if !uneSeulePage && avecPlage}
			<span role="status">{i18nMsg('common-pagination-range', '{ $from }–{ $to } sur { $total }', { from, to, total })}</span>
		{/if}
	</div>
	{#if !uneSeulePage}
		<nav class="flex gap-2" aria-label={i18nMsg('common-pagination', 'Pagination')}>
			<Button
				variant="outline"
				size="sm"
				data-testid={id ? `${id}-prev` : undefined}
				bind:ref={prevEl}
				disabled={offset === 0}
				onclick={() => onoffset(Math.max(0, offset - limit))}
			>
				{i18nMsg('common-previous', 'Précédent')}
			</Button>
			<Button
				variant="outline"
				size="sm"
				data-testid={id ? `${id}-next` : undefined}
				bind:ref={nextEl}
				disabled={offset + limit >= total}
				onclick={() => onoffset(offset + limit)}
			>
				{i18nMsg('common-next', 'Suivant')}
			</Button>
		</nav>
	{/if}
</div>
