<!--
@component
Le **panneau de page** (Story 85-4b, AC-19 ; charte d'interface, TE5, FO10, DE3) : un formulaire de
quatre champs ou plus s'ouvre **dans la page**, sous l'en-tête, la liste restant montée et visible
dessous — non dans une fenêtre.

- Rendu dans le flux, largeur bornée à 48 rem ; titre en `<h2>` (le `<h1>` reste à la page).
- À l'ouverture : la page défile jusqu'au panneau et **le focus va au premier champ** ; à la
  fermeture, il revient à l'élément qui l'avait (le bouton qui a ouvert).
- **Échap ferme** sans enregistrer, comme « Annuler » (décision du 2026-12-11) — sauf si un champ
  l'a déjà consommé (liste d'un sélecteur ouverte : `defaultPrevented`).
- Le contenu (le `<form>` de l'appelant, ses boutons `type="submit"` et ses gardes d'Entrée) est
  rendu tel quel : le panneau ne traite ni Entrée ni l'envoi.

```svelte
{#if formOpen}
	<PagePanel title={…} testid="product-form-panel" onclose={() => (formOpen = false)}>
		<form …>…</form>
	</PagePanel>
{/if}
```
-->
<script lang="ts">
	import { onMount, tick, type Snippet } from 'svelte';

	interface Props {
		/** Le titre du panneau, déjà traduit. */
		title: string;
		/** `data-testid` du panneau. */
		testid: string;
		/** Fermer sans enregistrer (Échap) : l'appelant remet son état d'ouverture à faux. */
		onclose: () => void;
		children: Snippet;
	}

	let { title, testid, onclose, children }: Props = $props();

	let panneau = $state<HTMLElement | null>(null);
	const titreId = $derived(`${testid}-title`);

	/** Les champs focalisables, dans l'ordre du document. */
	const CHAMPS = 'input:not([type="hidden"]):not([disabled]), textarea:not([disabled]), select:not([disabled])';

	onMount(() => {
		const precedent = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		void tick().then(() => {
			panneau?.scrollIntoView?.({ block: 'start', behavior: 'smooth' });
			panneau?.querySelector<HTMLElement>(CHAMPS)?.focus();
		});
		return () => {
			if (precedent && precedent.isConnected) precedent.focus();
		};
	});

	function onKeydown(e: KeyboardEvent) {
		if (e.key !== 'Escape' || e.defaultPrevented) return;
		e.preventDefault();
		onclose();
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<!-- `scroll-margin-top` : l'en-tête de l'application est collant ; sans cette marge, le défilement vers le
     panneau en cachait le titre, et la phrase que la page pose au-dessus. -->
<section
	bind:this={panneau}
	class="max-w-3xl break-words rounded-md border border-border bg-background shadow-sm"
	style="margin-block-end: var(--kesh-section-margin); padding: var(--kesh-padding); scroll-margin-top: 7rem;"
	aria-labelledby={titreId}
	data-testid={testid}
	onkeydown={onKeydown}
>
	<!-- Charte DE2 : titre de section en 20 px, demi-gras ; DE1 : espacements des variables du
	     mode (revue P1, M3). -->
	<h2 id={titreId} class="text-xl font-semibold" style="margin-block-end: var(--kesh-gap);">{title}</h2>
	{@render children()}
</section>
