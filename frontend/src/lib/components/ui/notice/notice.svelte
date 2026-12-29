<!--
@component
L'avis standard de la charte d'interface (Story 101-3, #1987 ; règles TA7, AC4, AC7, ME4) : une
icône, une phrase et, au plus, une action.

**Deux tons : `erreur` et `attention`** (ce dernier depuis la Story 87-3b, son premier emploi). Les deux
autres de la charte (information, réussite ; ME4) viennent avec la story qui en aura un premier emploi,
chacun avec son `role` (`alert` est réservé aux erreurs, AC7 ; `attention` est un `status`).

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
	import { CircleAlert, TriangleAlert } from '@lucide/svelte';

	type Props = Omit<HTMLAttributes<HTMLDivElement>, 'class' | 'children' | 'role'> & {
		/**
		 * Le ton de l'avis : `erreur` (`role="alert"`) ou, depuis la Story 87-3b (premier emploi),
		 * `attention` (`role="status"` : un état à connaître avant d'agir, non une erreur).
		 */
		tone: 'erreur' | 'attention';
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
	role={tone === 'erreur' ? 'alert' : 'status'}
	data-tone={tone}
	class={tone === 'erreur'
		? 'flex items-start gap-3 rounded-md border border-error bg-error-soft px-4 py-3 text-sm text-error'
		: 'flex items-start gap-3 rounded-md border border-warning bg-warning-soft px-4 py-3 text-sm text-warning'}
>
	{#if tone === 'erreur'}
		<CircleAlert class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
	{:else}
		<TriangleAlert class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
	{/if}
	<p class="min-w-0 flex-1">{@render children?.()}</p>
	{#if action}
		<div class="shrink-0 text-foreground">{@render action()}</div>
	{/if}
</div>
