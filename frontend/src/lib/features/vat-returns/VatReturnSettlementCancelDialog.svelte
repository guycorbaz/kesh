<!--
  Story tva4b-5 (AC-5, AC-7, C-5-10) — la confirmation d'annulation de la comptabilisation : une
  phrase, aucun champ de saisie (tva4b-1 retient une annulation sans motif). Le refus d'un gel s'y
  affiche, et la confirmation reste ouverte avec son seul bouton *Fermer* actif : rien n'y est
  modifiable, renvoyer le même geste rendrait le même refus.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	interface Props {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		/** Le numéro de l'écriture de décompte à contre-passer. */
		entryNumber: number;
		submitting: boolean;
		/** Le refus du serveur (message traduit) : *Confirmer* reste alors inactif. */
		errorMsg: string | null;
		onConfirm: () => void;
	}

	let { open, onOpenChange, entryNumber, submitting, errorMsg, onConfirm }: Props = $props();
</script>

<Dialog.Root {open} {onOpenChange}>
	<Dialog.Content
		data-testid="vat-return-settlement-cancel-dialog"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-returns-settlement-cancel-title', 'Annuler la comptabilisation')}</Dialog.Title>
			<Dialog.Description>
				{i18nMsg(
					'vat-returns-settlement-cancel-body',
					'L’écriture n° { $number } sera contre-passée : elle reste au journal avec son écriture inverse, et le décompte pourra être comptabilisé à nouveau.',
					{ number: entryNumber },
				)}
			</Dialog.Description>
		</Dialog.Header>
		{#if errorMsg}
			<div class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert" data-testid="vat-return-settlement-cancel-error">
				{errorMsg}
			</div>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={() => onOpenChange(false)} disabled={submitting} data-testid="vat-return-settlement-cancel-close">
				{i18nMsg('vat-returns-close', 'Fermer')}
			</Button>
			<Button
				variant="destructive"
				onclick={onConfirm}
				disabled={submitting || errorMsg !== null}
				data-testid="vat-return-settlement-cancel-confirm"
			>
				{i18nMsg('vat-returns-settlement-cancel-confirm', 'Annuler la comptabilisation')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
