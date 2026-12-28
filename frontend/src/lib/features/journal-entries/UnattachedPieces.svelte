<!--
  Story 41-5 (#235, AC8 à AC10) — le bandeau « Pièces à rattacher » de la liste des écritures : les fichiers
  joints à une écriture qui a disparu depuis (supprimée, ou facture repassée en brouillon). Absent s'il n'y
  en a pas. Tout rôle le voit et télécharge ; rattacher et effacer suivent `canWrite` — une pièce sans
  écriture n'a pas de gel.
-->
<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import { notifyError, notifyWarning } from '$lib/shared/utils/notify';
	import AttachPieceDialog from './AttachPieceDialog.svelte';
	import DeletePieceDialog from './DeletePieceDialog.svelte';
	import PieceWarning from './PieceWarning.svelte';
	import { keepFocus, pieceOriginLabel, pieceRefusalOf, type PieceWarningContent } from './entry-pieces';
	import { downloadEntryPiece, listUnattachedPieces, type EntryPiece } from './entry-pieces.api';

	interface Props {
		/** Le rôle saisit des écritures (Comptable, Administrateur). */
		canWrite: boolean;
		/** Où va le focus quand le bandeau, vidé, disparaît avec le bouton ou le titre qui le tenait. */
		fallbackFocus?: () => HTMLElement | null | undefined;
	}
	let { canWrite, fallbackFocus }: Props = $props();

	const uid = $props.id();
	let pieces = $state<EntryPiece[]>([]);
	let loadError = $state('');
	let warning = $state<PieceWarningContent | null>(null);
	let readSeq = 0;
	let alive = true;
	let downloading = $state<number[]>([]);
	let heading = $state<HTMLElement | null>(null);
	let section = $state<HTMLElement | null>(null);
	/** Le titre du bandeau, ou ce que la page désigne s'il n'est plus là. */
	const focusTarget = () => heading ?? fallbackFocus?.();
	let attachDialog = $state<ReturnType<typeof AttachPieceDialog>>();
	let deleteDialog = $state<ReturnType<typeof DeletePieceDialog>>();

	/** Lit les pièces à rattacher ; une réponse dépassée est ignorée. */
	function load(): void {
		if (!alive) return;
		const mySeq = ++readSeq;
		listUnattachedPieces().then(
			(list) => {
				if (mySeq !== readSeq) return;
				const refocus = keepFocus(section, focusTarget);
				pieces = list;
				loadError = '';
				void refocus();
			},
			(err: unknown) => {
				if (mySeq !== readSeq) return;
				const refocus = keepFocus(section, focusTarget);
				pieces = [];
				loadError = errorMessageOf(err);
				void refocus();
			},
		);
	}

	onMount(load);
	onDestroy(() => {
		alive = false;
	});

	/** Après un geste : relit, et garde à l'écran ce qu'il reste à vérifier. */
	function reload(message?: string): void {
		if (message && !alive) notifyWarning(message);
		warning = message ? { message } : null;
		load();
	}

	/** *Fermer* disparaît avec l'avis : le focus va au titre. */
	function dismissWarning(): void {
		const refocus = keepFocus(section, focusTarget);
		warning = null;
		void refocus();
	}

	/** Le navigateur retire le focus au bouton désactivé : il lui revient ensuite, avant toute relecture. */
	async function download(piece: EntryPiece, button: HTMLElement): Promise<void> {
		const refocus = keepFocus(section, () => (button.isConnected ? button : focusTarget()));
		let gone = false;
		downloading = [...downloading, piece.id];
		try {
			await downloadEntryPiece(piece);
		} catch (err) {
			notifyError(errorMessageOf(err));
			gone = pieceRefusalOf(err) === 'pieceGone';
		}
		downloading = downloading.filter((id) => id !== piece.id);
		await refocus();
		if (gone) load();
	}
</script>

{#if loadError || pieces.length > 0 || warning}
	<div class="space-y-3" bind:this={section}>
		<PieceWarning {warning} onDismiss={dismissWarning} />
		{#if loadError}
			<Notice tone="erreur" data-testid="unattached-pieces-error">
				{i18nMsg('journal-entries-pieces-unattached-error', 'Les pièces à rattacher n’ont pas pu être lues : { $reason }', {
					reason: loadError,
				})}
				{#snippet action()}
					<Button variant="outline" size="sm" onclick={load} data-testid="unattached-pieces-retry">
						{i18nMsg('journal-entries-pieces-retry', 'Réessayer')}
					</Button>
				{/snippet}
			</Notice>
		{:else if pieces.length > 0}
			<section
				class="space-y-2 rounded-md border border-warning bg-warning-soft px-4 py-3"
				aria-labelledby="{uid}-title"
				data-testid="unattached-pieces"
			>
				<h2 id="{uid}-title" class="text-sm font-semibold" tabindex="-1" bind:this={heading}>
					{i18nMsg('journal-entries-pieces-unattached-title', 'Pièces à rattacher ({ $count })', { count: pieces.length })}
				</h2>
				<p class="text-xs text-text-muted">
					{i18nMsg(
						'journal-entries-pieces-unattached-help',
						'L’écriture qui portait ces fichiers n’existe plus : rattachez-les à une autre écriture.',
					)}
				</p>
				<ul
					class="divide-y divide-border {pieces.length > 5 ? 'max-h-72 overflow-y-auto pr-2' : ''}"
					data-testid="unattached-pieces-list"
				>
					{#each pieces as piece (piece.id)}
						<li class="flex items-center gap-2 py-2" data-testid="unattached-piece-{piece.id}">
							<div class="min-w-0 flex-1 text-sm wrap-anywhere">
								<span class="font-medium">{isolateName(piece.fileName)}</span>
								{#if piece.formerEntry}
									<span class="block text-xs text-text-muted">{pieceOriginLabel(piece.formerEntry)}</span>
								{/if}
							</div>
							<Button
								variant="outline"
								size="sm"
								disabled={downloading.includes(piece.id)}
								aria-label={i18nMsg('journal-entries-pieces-download-named', 'Télécharger : { $file }', { file: isolateName(piece.fileName) })}
								data-testid="unattached-piece-download-{piece.id}"
								onclick={(e: MouseEvent) => void download(piece, e.currentTarget as HTMLElement)}
							>
								{i18nMsg('journal-entries-pieces-download', 'Télécharger')}
							</Button>
							{#if canWrite}
								<Button
									variant="outline"
									size="sm"
									aria-label={i18nMsg('journal-entries-pieces-link-named', 'Rattacher : { $file }', { file: isolateName(piece.fileName) })}
									data-testid="unattached-piece-attach-{piece.id}"
									onclick={(e: MouseEvent) => attachDialog?.openFor(piece, e.currentTarget as HTMLElement)}
								>
									{i18nMsg('journal-entries-pieces-link', 'Rattacher')}
								</Button>
								<Button
									variant="outline"
									size="sm"
									aria-label={i18nMsg('journal-entries-pieces-delete-named', 'Effacer : { $file }', { file: isolateName(piece.fileName) })}
									data-testid="unattached-piece-delete-{piece.id}"
									onclick={(e: MouseEvent) => deleteDialog?.openFor(piece, e.currentTarget as HTMLElement)}
								>
									{i18nMsg('journal-entries-pieces-delete', 'Effacer')}
								</Button>
							{/if}
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	</div>
{/if}

{#if canWrite}
	<AttachPieceDialog bind:this={attachDialog} onReload={reload} fallbackFocus={focusTarget} />
	<DeletePieceDialog bind:this={deleteDialog} onReload={reload} fallbackFocus={focusTarget} />
{/if}
