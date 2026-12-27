<!--
  La confirmation d'une suppression, d'un immeuble ou d'un objet (Story 80-4c, AC-4, AC-6 ; charte ME5,
  BO4) : une question, sa conséquence, *Annuler* puis le bouton rouge plein. Un refus du serveur
  s'affiche ici, avec son message.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	interface Props {
		/** La question, déjà traduite. */
		title: string;
		/** Le refus du serveur, ou `null`. */
		error: string | null;
		busy: boolean;
		/** Préfixe des `data-testid` : `<testid>-dialog`, `-confirm`, `-cancel`, `-error`. */
		testid: string;
		onconfirm: () => void;
		onclose: () => void;
		/** Ce qui suit le refus, par exemple un lien vers ce qui le cause. */
		detail?: Snippet;
	}
	let { title, error, busy, testid, onconfirm, onclose, detail }: Props = $props();
</script>

<Dialog.Root open onOpenChange={(o) => !o && !busy && onclose()}>
	<Dialog.Content
		data-testid="{testid}-dialog"
		showCloseButton={!busy}
		onEscapeKeydown={(e) => {
			if (busy) e.preventDefault();
		}}
		onInteractOutside={(e) => {
			if (busy) e.preventDefault();
		}}
	>
		<!-- Pendant l'envoi, rien ne ferme la fenêtre : sans `preventDefault`, `bits-ui` la fermerait avant
		     `onOpenChange`, et le refus se perdrait (patron de `VatReturnFileDialog`). -->
		<Dialog.Header class="[overflow-wrap:anywhere]">
			<Dialog.Title>{title}</Dialog.Title>
			<Dialog.Description>{i18nMsg('buildings-delete-body', 'La suppression est définitive.')}</Dialog.Description>
		</Dialog.Header>
		{#if error}
			<Notice tone="erreur" data-testid="{testid}-error">{error} {@render detail?.()}</Notice>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={onclose} disabled={busy} data-testid="{testid}-cancel">
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" onclick={onconfirm} disabled={busy} data-testid="{testid}-confirm">
				{i18nMsg('buildings-delete', 'Supprimer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
