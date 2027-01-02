<!--
@component
L'en-tête d'une fiche (Story 80-3, #2236, charte TE3) : le lien de retour vers la liste, puis le titre,
sa pastille d'état, l'aide et les gestes, rendus par `PageHeader`.

**À employer** en tête de la page d'une chose (`/x/[id]`). Le retour mène à une adresse fixe : l'état de
la liste quittée (filtres, page) se retrouve par le retour du navigateur.

**Sans `title`**, seul le retour est rendu : à employer pendant le chargement et après une lecture en
échec, pour ne jamais enfermer l'utilisateur dans une page vide.

**À ne pas employer** en tête d'une liste (`PageHeader`). Pas encore de menu « Plus » : il viendra avec
la première fiche qui a plusieurs gestes secondaires. Les autres attributs vont à l'en-tête ; une classe
reçue est ignorée.

```svelte
<DetailHeader backHref="/leases" backLabel="Retour aux baux" title={lease ? 'Fiche de bail' : undefined}>
	{#snippet status()}<StatusBadge tone="info" label="En cours" />{/snippet}
	{#snippet actions()}<Button variant="outline">Archiver</Button>{/snippet}
</DetailHeader>
```
-->
<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { ArrowLeft } from '@lucide/svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { PageHeader } from '../page-header';

	type Props = Omit<ComponentProps<typeof PageHeader>, 'title'> & {
		/** L'adresse de la liste. */
		backHref: string;
		/** « Retour aux baux », déjà traduit. */
		backLabel: string;
		/** Le `data-testid` du lien de retour. */
		backTestid?: string;
		/** Le titre de la fiche, déjà traduit ; absent, seul le retour est rendu. */
		title?: string;
		[attribut: `data-${string}`]: unknown;
	};

	let { backHref, backLabel, backTestid, title, ...entete }: Props = $props();
</script>

<p class="mb-2 text-sm">
	<a href={backHref} class="{LINK_CLASS} inline-flex items-center gap-1" data-testid={backTestid}>
		<ArrowLeft class="h-4 w-4" aria-hidden="true" />
		{backLabel}
	</a>
</p>
{#if title !== undefined}
	<PageHeader {title} {...entete} />
{/if}
