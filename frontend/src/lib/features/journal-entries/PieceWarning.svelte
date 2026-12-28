<!--
  Story 41-5 (#235) — ce qu'il reste à vérifier ou à joindre de nouveau, gardé à l'écran jusqu'à *Fermer*, au
  prochain envoi, au prochain effacement ou rattachement qui fait relire la liste, ou au remontage du bloc
  (*Modifier* puis *Annuler*, page relue) : une réponse jamais arrivée, un envoi arrêté. L'avis est en tête du
  bloc : une longue liste peut le laisser hors de la vue. Une notification s'efface après 6 s ; gardée, elle
  pourrait couvrir *Enregistrer*. La région existe avant son texte, pour être lue à voix haute quand il arrive.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { PieceWarningContent } from './entry-pieces';

	interface Props {
		warning: PieceWarningContent | null;
		onDismiss: () => void;
	}
	let { warning, onDismiss }: Props = $props();
</script>

<div aria-live="polite" class={warning ? undefined : 'sr-only'}>
	{#if warning}
		<div
			class="flex items-start gap-3 rounded-md border border-warning bg-warning-soft px-4 py-3 text-sm"
			data-testid="entry-pieces-warning"
		>
			<div class="min-w-0 flex-1 wrap-anywhere">
				<p>{warning.message}</p>
				{#if warning.detail}<p class="mt-1">{warning.detail}</p>{/if}
			</div>
			<Button variant="outline" size="sm" onclick={onDismiss} data-testid="entry-pieces-warning-close">
				{i18nMsg('common-close', 'Fermer')}
			</Button>
		</div>
	{/if}
</div>
