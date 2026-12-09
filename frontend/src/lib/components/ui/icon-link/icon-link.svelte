<!--
@component
Un lien réduit à son icône, dans une ligne de tableau, avec une bulle d'aide (Story 98-4, #1976, règle D3).

**À employer** pour les gestes courants qui mènent ailleurs : *Voir*, *Modifier*. C'est une ancre : clic
du milieu et « ouvrir dans un onglet » marchent. `label` est à la fois son nom pour le lecteur d'écran et
le texte de la bulle, montrée au survol et au focus du clavier (`title` ne s'affiche pas au focus).

**À ne pas employer** pour un geste rare, irréversible ou réservé à un rôle : un bouton texte. Dans une
ligne qui s'ouvre au clic, le gestionnaire de la ligne doit ignorer les clics venus d'un lien.

```svelte
<IconLink href={`/invoices/${id}`} label={nom}><Eye class="h-4 w-4" aria-hidden="true" /></IconLink>
```
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Tooltip from '$lib/components/ui/tooltip';

	type Props = {
		href: string;
		/** Le nom du lien et le texte de la bulle, déjà traduit : « Voir la facture F-2026-001 ». */
		label: string;
		/** L'icône, décorative (`aria-hidden`). */
		children: Snippet;
		'data-testid'?: string;
	};

	let { href, label, children, 'data-testid': testid }: Props = $props();
</script>

<Tooltip.Root>
	<Tooltip.Trigger>
		{#snippet child({ props })}
			<!-- `aria-describedby` ferait lire deux fois le nom ; une ancre ne porte pas `type="button"`. -->
			<Button
				{...props}
				{href}
				variant="ghost"
				size="icon-sm"
				type={undefined}
				aria-describedby={undefined}
				aria-label={label}
				data-testid={testid}
			>
				{@render children()}
			</Button>
		{/snippet}
	</Tooltip.Trigger>
	<Tooltip.Content collisionPadding={8}>{label}</Tooltip.Content>
</Tooltip.Root>
