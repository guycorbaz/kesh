<!--
  L'avis d'un formulaire d'immeuble ou d'objet (Story 80-4c) : le refus qui ne vise aucun champ, avec
  *Recharger* après une modification concurrente. La saisie n'est remplacée qu'au clic.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	interface Props {
		alert: { message: string; reload: boolean } | null;
		/** `data-testid` de l'avis : `<testid>-alert`, et de *Recharger* : `<testid>-reload`. */
		testid: string;
		onreload: () => void;
	}
	let { alert, testid, onreload }: Props = $props();
</script>

{#snippet recharger()}
	<Button variant="outline" size="sm" onclick={onreload} data-testid="{testid}-reload">
		{i18nMsg('buildings-reload', 'Recharger')}
	</Button>
{/snippet}

{#if alert}
	<Notice tone="erreur" data-testid="{testid}-alert" action={alert.reload ? recharger : undefined}>
		{alert.message}
	</Notice>
{/if}
