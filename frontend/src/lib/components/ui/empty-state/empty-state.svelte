<!--
@component
Le message d'une liste vide (Story 98-3, #1973) : un bloc calme à bord pointillé, qui se lit comme
un état et non comme une erreur.

**À employer** quand une liste n'a rien à montrer : la page garde le choix du texte (cause du vide :
recherche, état, rien d'enregistré), le composant ne le connaît pas et le rend à l'octet.

**À ne pas employer** pour le chargement ni pour une erreur de chargement (ils restent des lignes de
texte de la page). Ni titre, ni icône, ni bouton. Une classe reçue est ignorée : la forme est la
même partout.

```svelte
<EmptyState data-testid="projects-empty">{i18nMsg('projects-empty', 'Aucun compte analytique.')}</EmptyState>
```
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLDivElement>, 'class' | 'children'> & {
		/** Le texte du message, déjà traduit. */
		children?: Snippet;
		[attribut: `data-${string}`]: unknown;
	};

	let { children, ...attributs }: Props = $props();
</script>

<div
	{...attributs}
	class="rounded-lg border border-dashed border-border bg-surface-alt px-6 py-10 text-center text-sm text-text-muted"
>
	{@render children?.()}
</div>
