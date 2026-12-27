<!--
  Story 41-5 (#235, AC6) — la confirmation d'effacement d'une pièce, employée par le bloc d'une écriture et
  par le bandeau « Pièces à rattacher ». Rendue une fois par écran, ouverte par `openFor(pièce, bouton)` ;
  elle appelle elle-même la route, dit le résultat en notification et laisse l'écran se relire. Une réponse
  jamais arrivée n'a pas de notification : son texte passe à l'écran (`onReload`), qui le garde dans son avis.

  Ce que chaque réponse entraîne : la fiche 41-5, « Réponses du serveur ».
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import { notifyError, notifyInfo, notifySuccess } from '$lib/shared/utils/notify';
	import { pieceGoneMessage, pieceRefusalOf } from './entry-pieces';
	import { deleteEntryPiece } from './entry-pieces.api';

	interface Props {
		/** Relit la liste où figurait la pièce. */
		onReload: (warning?: string) => void;
		/** L'écriture est gelée : relit ce qui dit si l'on peut effacer (la page) ; à défaut, la liste. */
		onFrozen?: () => void;
		/** Où va le focus quand la pièce, et son bouton avec elle, a disparu. */
		fallbackFocus?: () => HTMLElement | null | undefined;
	}
	let { onReload, onFrozen, fallbackFocus }: Props = $props();

	let open = $state(false);
	let deleting = $state(false);
	/** La pièce visée ; gardée à la fermeture, le temps que le dialogue s'efface. */
	let piece = $state<{ id: number; fileName: string } | null>(null);
	let trigger: HTMLElement | null = null;
	/** La pièce n'existe plus : son bouton va disparaître, le focus ne peut pas y revenir. */
	let gone = false;

	/** Demande confirmation pour `target` ; `from` reprend le focus à la fermeture. */
	export function openFor(target: { id: number; fileName: string }, from: HTMLElement): void {
		piece = target;
		trigger = from;
		gone = false;
		open = true;
	}

	async function confirm(): Promise<void> {
		if (piece === null || deleting) return;
		const target = piece;
		deleting = true;
		try {
			await deleteEntryPiece(target.id);
			gone = true;
			notifySuccess(i18nMsg('journal-entries-pieces-deleted', 'Pièce effacée : { $file }', { file: isolateName(target.fileName) }));
			onReload();
		} catch (err) {
			switch (pieceRefusalOf(err)) {
				case 'pieceGone':
					gone = true;
					notifyInfo(pieceGoneMessage(target.fileName));
					onReload();
					break;
				case 'unknown':
					onReload(
						i18nMsg(
							'journal-entries-pieces-delete-unknown',
							'La réponse n’est pas arrivée : la pièce « { $file } » est peut-être effacée. Vérifiez la liste.',
							{ file: isolateName(target.fileName) },
						),
					);
					break;
				case 'frozen':
					notifyError(errorMessageOf(err));
					(onFrozen ?? onReload)();
					break;
				case 'conflict':
					notifyError(
						i18nMsg(
							'journal-entries-pieces-delete-conflict',
							'La pièce « { $file } » a changé d’écriture au même moment : elle n’a pas été effacée. La liste a été relue.',
							{ file: isolateName(target.fileName) },
						),
					);
					onReload();
					break;
				default:
					notifyError(errorMessageOf(err));
			}
		} finally {
			deleting = false;
			open = false;
		}
	}

	function restoreFocus(e: Event): void {
		// bits-ui rendrait le focus à l'élément actif avant l'ouverture, qui n'est pas toujours le bouton.
		e.preventDefault();
		(gone || !trigger?.isConnected ? fallbackFocus?.() : trigger)?.focus();
	}
</script>

<Dialog.Root bind:open={() => open, (v) => { if (v || !deleting) open = v; }}>
	<Dialog.Content
		class="grid-cols-[minmax(0,1fr)] sm:max-w-md"
		showCloseButton={false}
		onCloseAutoFocus={restoreFocus}
		data-testid="entry-piece-delete-dialog"
	>
		<Dialog.Header>
			<Dialog.Title class="wrap-anywhere leading-snug">
				{i18nMsg('journal-entries-pieces-delete-title', 'Effacer « { $file } » ?', { file: isolateName(piece?.fileName ?? '') })}
			</Dialog.Title>
			<Dialog.Description>
				{i18nMsg(
					'journal-entries-pieces-delete-message',
					'Kesh ne sait pas distinguer une pièce jointe par erreur d’une vraie pièce : gardez toute pièce qui prouve une écriture. Effacée, elle n’est plus dans Kesh ni dans les prochaines sauvegardes, sauf si le même fichier est joint ailleurs ; le fichier reste sur le disque du serveur et dans les sauvegardes déjà faites.',
				)}
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button variant="outline" disabled={deleting} onclick={() => (open = false)} data-testid="entry-piece-delete-cancel">
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" disabled={deleting} onclick={confirm} data-testid="entry-piece-delete-confirm">
				{i18nMsg('journal-entries-pieces-delete', 'Effacer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
