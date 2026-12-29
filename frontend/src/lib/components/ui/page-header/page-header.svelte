<!--
@component
Le titre d'une page (Story 98-3, #1973) : un seul `<h1>`, de même forme partout, avec l'aide
facultative dessous et le bouton principal à droite, sur la même ligne.

**À employer** en tête de chaque écran : `title` est le texte déjà traduit, `description` une
phrase d'aide sous le titre, l'emplacement `actions` le seul bouton principal (« + Nouvelle
facture »). Le bloc du titre se resserre (son texte passe à la ligne) avant de pousser le bouton.

**À ne pas employer** pour un titre de section ou de dialogue (`<h2>`), ni pour des filtres ou une
recherche : ceux-ci vivent dans la page, sous le titre. Pas de fil d'Ariane, pas de second niveau, pas
d'option de niveau de titre. Pas de retour non plus : la fiche d'une chose, qui en a un, emploie
`DetailHeader`. Une classe reçue est ignorée : la forme est la même partout.

**`status`** (facultatif, Story 80-3) : la pastille d'état d'une fiche, à côté du titre, hors du `<h1>`.

```svelte
<PageHeader title={i18nMsg('invoices-page-title', 'Factures')}>
	{#snippet actions()}
		<Button href="/invoices/new"><Plus aria-hidden="true" /> Nouvelle facture</Button>
	{/snippet}
</PageHeader>
```
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLElement>, 'class' | 'children'> & {
		/** Le titre de la page, déjà traduit. */
		title: string;
		/** L'aide sous le titre, déjà traduite. */
		description?: string;
		/** La pastille d'état, à côté du titre. */
		status?: Snippet;
		/** Le bouton principal, à droite du titre. */
		actions?: Snippet;
		[attribut: `data-${string}`]: unknown;
	};

	let { title, description, status, actions, ...attributs }: Props = $props();
</script>

{#snippet titre()}
	<h1 class="text-2xl font-semibold text-text">{title}</h1>
{/snippet}

<header {...attributs} class="mb-6 flex items-center justify-between gap-4">
	<!-- `break-words` : un nom saisi, long et sans espace, se coupe au lieu de déborder. -->
	<div class="min-w-0 break-words">
		{#if status}
			<div class="flex flex-wrap items-center gap-x-3 gap-y-1">
				<!-- `max-w-full` : un titre long passe à la ligne au lieu de déborder du bloc. -->
				<div class="max-w-full">{@render titre()}</div>
				{@render status()}
			</div>
		{:else}
			{@render titre()}
		{/if}
		{#if description}
			<p class="text-sm text-text-muted">{description}</p>
		{/if}
	</div>
	{#if actions}
		<div class="shrink-0">{@render actions()}</div>
	{/if}
</header>
