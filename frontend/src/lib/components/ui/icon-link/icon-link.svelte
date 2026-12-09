<!--
@component
Un lien réduit à son icône, dans une ligne de tableau, avec une bulle d'aide (Story 98-4, #1976, règle D3).

**À employer** pour les gestes courants qui mènent ailleurs : *Voir*, *Modifier*. C'est une ancre : clic
du milieu et « ouvrir dans un onglet » marchent. `label` est à la fois son nom pour le lecteur d'écran et
le texte de la bulle, montrée au survol et au focus du clavier (`title` ne s'affiche pas au focus).

La bulle s'ouvre après une demi-seconde de survol, tout de suite au focus. Elle ne se survole pas et laisse
passer les clics : elle s'ouvre sur l'action de la ligne du dessus, qu'elle masquerait sinon. Contrepartie :
son texte ne se sélectionne pas et elle se ferme dès que la souris quitte l'icône ; elle ne répète que le
nom du lien.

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

<Tooltip.Root delayDuration={500} disableHoverableContent>
	<Tooltip.Trigger>
		{#snippet child({ props })}
			<!-- `aria-describedby` ferait lire deux fois le nom. (`Button` ne rend pas `type` sur une ancre.) -->
			<Button
				{...props}
				{href}
				variant="ghost"
				size="icon-sm"
				aria-describedby={undefined}
				aria-label={label}
				data-testid={testid}
			>
				{@render children()}
			</Button>
		{/snippet}
	</Tooltip.Trigger>
	<Tooltip.Content collisionPadding={8} data-icon-link-tooltip>{label}</Tooltip.Content>
</Tooltip.Root>

<style>
	/* `disableHoverableContent` rend la bulle transparente aux clics, non l'enveloppe de même taille que
	   `bits-ui` pose autour d'elle : ouverte au clavier, elle prendrait le clic de la ligne du dessus.
	   `!important` : `bits-ui` écrit `pointer-events: auto` dans l'attribut `style` de l'enveloppe. */
	:global([data-bits-floating-content-wrapper]:has(> [data-icon-link-tooltip])) {
		pointer-events: none !important;
	}
</style>
