<!--
  Story 115-2b (#1609) — le dialogue qui joint à une facture le PDF que le client a reçu : *Joindre*,
  *Remplacer* et *Joindre de nouveau*. Rendu une fois par page, ouvert par `openFor(cible, bouton)`. Il appelle
  la route, dit le résultat, et fait relire la page AVANT de se fermer : le bouton d'origine a pu disparaître,
  et le focus va alors au titre.

  Ce que chaque réponse entraîne : la fiche 115-2b, AC3 à AC5.
-->
<script lang="ts" module>
	export type OriginalPdfGesture = 'attach' | 'replace' | 'reattach';
	export interface OriginalPdfTarget {
		gesture: OriginalPdfGesture;
		/** Le téléchargement a rendu `410` : le fichier du PDF actuel a disparu. */
		gone: boolean;
		/** Le PDF actuel est déjà un original. */
		external: boolean;
		/** Story 115-4 : le brouillon d'une facture émise ailleurs, dont le PDF ne se remplace pas. */
		draft?: boolean;
	}
</script>

<script lang="ts">
	import { onDestroy, tick } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { pieceFileError } from '$lib/features/journal-entries/entry-pieces';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { attachOriginalPdf } from './invoices.api';
	import { originalPdfGestureLabel } from './original-pdf';
	import type { OriginalPdfResponse } from './invoices.types';

	interface Props {
		invoiceId: number;
		/**
		 * Relit la page ; un échec ne se lève pas. `attached` : le PDF est en place. Rend `true` si la facture a
		 * changé de PDF depuis l'affichage, `null` si elle n'a pas pu être relue.
		 */
		onReread: (attached: boolean) => Promise<boolean | null>;
		/** Où va le focus quand le bouton d'origine a disparu. */
		fallbackFocus: () => HTMLElement | null | undefined;
	}
	let { invoiceId, onReread, fallbackFocus }: Props = $props();

	/** Les refus qui disent que la page montrait un état périmé. */
	const STALE_CODES = ['INVOICE_ORIGINAL_PDF_DIFFERENT', 'INVOICE_ORIGINAL_PDF_EMAILED', 'INVOICE_NOT_VALIDATED'];

	let open = $state(false);
	let sending = $state(false);
	let target = $state<OriginalPdfTarget>({ gesture: 'attach', gone: false, external: false });
	let file = $state<File | null>(null);
	let error = $state('');
	/** L'état affiché était périmé : le dialogue n'offre plus que *Fermer*. */
	let stale = $state(false);
	let fileInput = $state<HTMLInputElement | null>(null);
	let chooseButton = $state<HTMLElement | null>(null);
	let confirmButton = $state<HTMLElement | null>(null);
	let closeButton = $state<HTMLElement | null>(null);
	let trigger: HTMLElement | null = null;
	/** La page est quittée pendant un envoi : la réponse se dit en notification, et rien ne se relit. */
	let left = false;
	onDestroy(() => (left = true));

	/** Ouvre le dialogue pour ce geste ; `from` reprend le focus à la fermeture. */
	export function openFor(next: OriginalPdfTarget, from: HTMLElement): void {
		target = next;
		trigger = from;
		file = null;
		error = '';
		stale = false;
		open = true;
	}

	function sendingText(): string {
		return i18nMsg('invoices-external-sending-pdf', 'Envoi du PDF…');
	}

	function onFileChosen(e: Event): void {
		const input = e.currentTarget as HTMLInputElement;
		const chosen = input.files?.[0];
		// Vidé, sans quoi choisir deux fois le même fichier ne dirait rien.
		input.value = '';
		if (!chosen) return;
		error = pieceFileError(chosen) ?? '';
		file = error === '' ? chosen : null;
	}

	function doneText(r: OriginalPdfResponse): string {
		if (r.duplicate) {
			return target.gone && target.external
				? i18nMsg('invoices-original-pdf-restored', 'Le PDF d’origine est remis en place.')
				: i18nMsg('invoices-original-pdf-duplicate', 'La facture a déjà ce PDF : son fichier est en place.');
		}
		if (!r.replaced) return i18nMsg('invoices-original-pdf-attached', 'PDF d’origine joint.');
		return r.replacedDocumentId !== null
			? i18nMsg(
					'invoices-original-pdf-replaced',
					'PDF d’origine joint. L’ancien PDF est parmi les pièces de l’écriture.',
				)
			: i18nMsg(
					'invoices-original-pdf-replaced-lost',
					'PDF d’origine joint. L’ancien fichier manquait ou était altéré : il n’a pas pu être conservé.',
				);
	}

	async function confirm(): Promise<void> {
		if (file === null || sending) return;
		sending = true;
		error = '';
		try {
			if (target.gesture === 'reattach' && !(await stillTheSame())) return;
			const response = await attachOriginalPdf(invoiceId, file, target.gesture === 'replace');
			if (!left) await onReread(true);
			notifySuccess(doneText(response));
			open = false;
		} catch (err) {
			await refused(err);
		} finally {
			sending = false;
			// Un bouton retiré, ou désactivé faute de fichier, a perdu le focus.
			await tick();
			if (open) (stale ? closeButton : file ? confirmButton : chooseButton)?.focus();
		}
	}

	/**
	 * *Joindre de nouveau* ne vaut que pour l'original perdu que la page montre. Une correction faite entre-temps
	 * l'a détaché : l'ancien fichier se joindrait alors à la facture corrigée.
	 */
	async function stillTheSame(): Promise<boolean> {
		const changed = await onReread(false);
		if (changed === null) {
			fail(
				i18nMsg(
					'invoices-original-pdf-not-reread',
					'La facture n’a pas pu être relue : rien n’a été envoyé. Réessayez.',
				),
			);
		} else if (changed) {
			stale = true;
			fail(
				i18nMsg(
					'invoices-original-pdf-changed',
					'Le PDF de la facture a changé entre-temps : rien n’a été envoyé. Vérifiez la facture.',
				),
			);
		}
		return changed === false;
	}

	/** Dit un échec dans le dialogue, ou en notification si la page est quittée. */
	function fail(message: string): void {
		if (left) notifyError(message);
		else error = message;
	}

	async function refused(err: unknown): Promise<void> {
		if (isSettlementOutcomeUnknown(err)) {
			if (!left) await onReread(false);
			fail(
				i18nMsg(
					'invoices-original-pdf-unknown',
					'La réponse n’est pas arrivée : le PDF est peut-être joint. Renvoyer le même fichier est sans danger.',
				),
			);
			return;
		}
		const code = isApiError(err) ? err.code : '';
		if (left || !STALE_CODES.includes(code)) {
			fail(errorMessageOf(err));
			return;
		}
		const changed = await onReread(false);
		if (target.gesture === 'reattach' && code !== 'INVOICE_NOT_VALIDATED' && !changed) {
			// L'original attendu est toujours le même : c'est le fichier choisi qui n'est pas le bon.
			file = null;
			error = i18nMsg(
				'invoices-original-pdf-not-the-same',
				'Ce fichier n’est pas celui d’origine : choisissez le même.',
			);
			return;
		}
		stale = true;
		// Story 115-4 : un brouillon émis ailleurs a reçu un autre PDF entre-temps ; « pas validée » n'aiderait pas.
		error =
			target.draft && changed
				? i18nMsg(
						'invoices-external-pdf-changed',
						'La facture a reçu un autre PDF entre-temps : rien n’a été changé. Vérifiez la facture.',
					)
				: errorMessageOf(err);
	}

	function restoreFocus(e: Event): void {
		e.preventDefault();
		(trigger?.isConnected ? trigger : fallbackFocus())?.focus();
	}
</script>

<!-- Pendant l'envoi, ni Échap ni clic extérieur ne ferment : la garde est ici, la seule. -->
<Dialog.Root bind:open={() => open, (v) => { if (v || !sending) open = v; }}>
	<Dialog.Content
		class="grid-cols-[minmax(0,1fr)] sm:max-w-md"
		showCloseButton={false}
		onCloseAutoFocus={restoreFocus}
		data-testid="original-pdf-dialog"
	>
		<Dialog.Header>
			<Dialog.Title class="leading-snug">{originalPdfGestureLabel(target.gesture)}</Dialog.Title>
			<Dialog.Description>
				{#if target.gesture === 'reattach'}
					{i18nMsg(
						'invoices-original-pdf-reattach-message',
						'Choisissez le même fichier qu’à l’origine : Kesh le reconnaît et le remet en place.',
					)}
				{:else if target.draft}
					{i18nMsg(
						'invoices-external-pdf-message',
						'Kesh gardera ce fichier tel quel et ne produira plus de PDF pour cette facture. Vérifiez que c’est le bon : avant la validation, il ne se remplace pas.',
					)}
				{:else}
					{i18nMsg(
						'invoices-original-pdf-message',
						'Kesh gardera ce fichier tel quel et ne produira plus de PDF pour cette facture. Vérifiez que c’est le bon : il ne se remplace que si les livres ne sont pas arrêtés à sa date et que Kesh n’a pas envoyé la facture.',
					)}
					{#if target.gesture === 'replace' && !target.gone}
						{i18nMsg('invoices-original-pdf-old-kept', 'S’il est différent, le PDF actuel restera parmi les pièces de l’écriture.')}
					{/if}
				{/if}
			</Dialog.Description>
		</Dialog.Header>
		{#if !stale}
			<div class="flex flex-wrap items-center gap-2">
				<input
					bind:this={fileInput}
					type="file"
					accept="application/pdf"
					class="hidden"
					data-testid="original-pdf-input"
					onchange={onFileChosen}
				/>
				<Button
					variant="outline"
					bind:ref={chooseButton}
					disabled={sending}
					onclick={() => fileInput?.click()}
					aria-describedby="original-pdf-file"
					data-testid="original-pdf-choose"
				>
					{i18nMsg('invoices-original-pdf-choose', 'Choisir le PDF')}
				</Button>
				<span id="original-pdf-file" class="min-w-0 wrap-anywhere" aria-live="polite" data-testid="original-pdf-file">
					{file ? isolateName(file.name) : i18nMsg('invoices-original-pdf-no-file', 'Aucun fichier choisi')}
				</span>
			</div>
		{/if}
		<p class="sr-only" role="status" data-testid="original-pdf-sending-status">{sending ? sendingText() : ''}</p>
		{#if error}
			<p class="wrap-anywhere text-sm text-destructive" role="alert" data-testid="original-pdf-error">{error}</p>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" bind:ref={closeButton} disabled={sending} onclick={() => (open = false)} data-testid="original-pdf-cancel">
				{stale ? i18nMsg('common-close', 'Fermer') : i18nMsg('common-cancel', 'Annuler')}
			</Button>
			{#if !stale}
				<!-- `aria-disabled` pendant l'envoi : désactivé, le bouton perdrait le focus ; `confirm` s'en garde. -->
				<Button
					bind:ref={confirmButton}
					disabled={file === null}
					aria-disabled={sending}
					class="aria-disabled:opacity-50"
					onclick={confirm}
					data-testid="original-pdf-confirm"
				>
					{sending
						? sendingText()
						: target.gesture === 'replace'
							? i18nMsg('invoices-original-pdf-confirm-replace', 'Remplacer')
							: i18nMsg('invoices-original-pdf-confirm-attach', 'Joindre')}
				</Button>
			{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
