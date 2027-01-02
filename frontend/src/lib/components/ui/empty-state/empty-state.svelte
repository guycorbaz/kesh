<!--
@component
Le message d'une liste vide (Story 98-3, #1973) : un bloc calme à bord pointillé, qui se lit comme
un état et non comme une erreur.

**À employer** quand une liste n'a rien à montrer : la page garde le choix du texte (cause du vide :
recherche, état, rien d'enregistré), le composant ne le connaît pas et le rend à l'octet.

**À ne pas employer** pour le chargement ni pour une erreur de chargement (ils restent des lignes de
texte de la page). Ni titre, ni icône. Une classe reçue est ignorée : la forme est la même partout.

**`action`** (facultatif, Story 80-3, charte TA5) : l'action de création, sous le texte, au même
libellé que celle de l'en-tête. Seulement quand rien n'est enregistré et que le rôle peut créer ;
jamais sous un filtre.

```svelte
<EmptyState data-testid="projects-empty">{i18nMsg('projects-empty', 'Aucun compte analytique.')}</EmptyState>
<EmptyState>
	Aucun bail.
	{#snippet action()}<Button href="/leases/new">Nouveau bail</Button>{/snippet}
</EmptyState>
```
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLDivElement>, 'class' | 'children'> & {
		/** Le texte du message, déjà traduit. */
		children?: Snippet;
		/** L'action de création, sous le texte. */
		action?: Snippet;
		[attribut: `data-${string}`]: unknown;
	};

	let { children, action, ...attributs }: Props = $props();
</script>

<div
	{...attributs}
	class="rounded-lg border border-dashed border-input bg-surface-alt px-6 py-10 text-center text-sm text-text-muted"
>
	{@render children?.()}{#if action}<div class="mt-4">{@render action()}</div>{/if}
</div>
