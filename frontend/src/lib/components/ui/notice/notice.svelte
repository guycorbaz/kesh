<!--
@component
L'avis standard de la charte d'interface (Story 101-3, #1987 ; règles TA7, AC4, AC7, ME4) : une
icône, une phrase et, au plus, une action.

**Un seul ton pour l'instant : `erreur`.** Les trois autres de la charte (attention, information,
réussite ; ME4) viennent avec la story de socle qui en aura un premier emploi, chacun avec son `role`
(`alert` est réservé aux erreurs, AC7).

**À employer** à la place d'une liste ou d'un tableau qui n'a pas pu être chargé : l'avis dit ce qui
s'est passé et propose *Réessayer* par l'`action`. Jamais un `EmptyState` pour une erreur.

L'icône est décorative (`aria-hidden`) ; c'est le texte qui porte le sens, à voix haute comme à l'écran
(AC4). Une classe reçue est ignorée : la forme est la même partout.

```svelte
<Notice tone="erreur" data-testid="invoice-list-load-error">
	{message}
	{#snippet action()}<Button variant="outline" size="sm" onclick={reessayer}>Réessayer</Button>{/snippet}
</Notice>
```
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';
	import { CircleAlert } from '@lucide/svelte';

	type Props = Omit<HTMLAttributes<HTMLDivElement>, 'class' | 'children' | 'role'> & {
		/** Le ton de l'avis. Seul `erreur` existe pour l'instant. */
		tone: 'erreur';
		/** La phrase de l'avis, déjà traduite. */
		children?: Snippet;
		/** L'action unique de l'avis (ME4), p. ex. le bouton *Réessayer*. */
		action?: Snippet;
		[attribut: `data-${string}`]: unknown;
	};

	let { tone, children, action, ...attributs }: Props = $props();
</script>

<div
	{...attributs}
	role="alert"
	data-tone={tone}
	class="flex items-start gap-3 rounded-md border border-error bg-error-soft px-4 py-3 text-sm text-error"
>
	<CircleAlert class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
	<p class="min-w-0 flex-1">{@render children?.()}</p>
	{#if action}
		<div class="shrink-0 text-foreground">{@render action()}</div>
	{/if}
</div>
