<!--
  Story 41-5 (#235, AC1 à AC7, AC16) — les pièces justificatives d'une écriture, sous le tableau de ses
  lignes : les justificatifs que Kesh déduit (facture, avoir, document fournisseur, pièce de TVA) et les
  fichiers joints, dans la seule liste du serveur (`GET /journal-entries/{id}/documents`).

  Tout rôle lit et voit. Joindre et effacer suivent le rôle ET les deux verdicts des gels
  (`editPermission.attachDocument`, `deleteDocument`), jamais `modifiable` ni une liste de gels ; un verdict
  absent de la réponse (serveur plus ancien) n'offre ni bouton ni phrase.

  Les fichiers partent un à un, vers l'écriture du clic. La page démonte ce bloc à chaque relecture de
  l'écriture, à *Modifier* et en partant : le fichier en cours finit, les suivants ne partent pas. Ce qui
  réussit ou est refusé se dit en notification, qui survit au bloc ; ce qu'il reste à vérifier (réponse
  jamais arrivée, envoi arrêté) se garde dans l'avis du bloc (`PieceWarning`), ou dans le prochain bloc de
  cette écriture, avec une notification, s'il n'est plus affiché.
-->
<script lang="ts" module>
	import { notifyError, notifySuccess, notifyWarning } from '$lib/shared/utils/notify';
	import type { PieceWarningContent } from './entry-pieces';

	/**
	 * Les blocs affichés. Un envoi finit parfois après le démontage de son bloc (*Modifier* puis *Annuler*) :
	 * le bloc remonté a lu la liste trop tôt, l'envoi la lui fait relire, ou la page si l'écriture a changé.
	 */
	const mounted = new Set<{
		entryId: () => number;
		reread: (page: boolean) => void;
		warn: (warning: PieceWarningContent) => void;
	}>();
	/** Ce qu'aucun bloc n'a pu montrer, par écriture : le prochain bloc de cette écriture le montre. */
	const unseen = new Map<number, PieceWarningContent>();

	/** Garde `warning` dans le bloc de cette écriture ; s'il n'est plus affiché, une notification le dit aussi. */
	function warnOn(entryId: number, warning: PieceWarningContent): void {
		const blocks = [...mounted].filter((b) => b.entryId() === entryId);
		for (const b of blocks) b.warn(warning);
		if (blocks.length > 0) return;
		unseen.set(entryId, warning);
		notifyWarning(warning.message, warning.detail);
	}
</script>

<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import EntryDocumentsViewer from '$lib/features/reports/EntryDocumentsViewer.svelte';
	import { entryDocumentFileName, entryDocumentItemLabel } from '$lib/features/reports/entry-documents';
	import { fetchEntryDocuments } from '$lib/features/reports/reports.api';
	import type { EntryDocument } from '$lib/features/reports/reports.types';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import DeletePieceDialog from './DeletePieceDialog.svelte';
	import PieceWarning from './PieceWarning.svelte';
	import { freezeCauseLabel } from './edit-permission-messages';
	import { checkPieceFile, keepFocus, pieceRefusalOf } from './entry-pieces';
	import { ENTRY_PIECE_MAX_BYTES, addEntryPiece } from './entry-pieces.api';
	import type { EditPermission } from './journal-entries.types';

	interface Props {
		entryId: number;
		editPermission: EditPermission | undefined;
		/** Le rôle saisit des écritures (Comptable, Administrateur). */
		canWrite: boolean;
		/** Relit toute la page : l'écriture est gelée, ou n'existe plus. */
		onStale: () => void;
	}
	let { entryId, editPermission, canWrite, onStale }: Props = $props();

	type Phase =
		| { kind: 'loading' }
		| { kind: 'ready'; documents: EntryDocument[] }
		| { kind: 'error'; message: string };

	const uid = $props.id();
	const deleteReasonId = `${uid}-delete-reason`;

	let phase = $state<Phase>({ kind: 'loading' });
	/** Numéro de lecture : une liste arrivée pour une lecture antérieure est ignorée. */
	let readSeq = 0;
	/** Le bloc est encore à l'écran. */
	let alive = true;
	onMount(() => {
		const block = {
			entryId: () => entryId,
			reread: (page: boolean) => (page ? onStale() : load(true)),
			warn: (w: PieceWarningContent) => (warning = w),
		};
		mounted.add(block);
		return () => {
			alive = false;
			mounted.delete(block);
		};
	});

	/** Le document ouvert (`genre-identifiant`) : un seul à la fois. */
	let openKey = $state<string | null>(null);
	let warning = $state<PieceWarningContent | null>(null);
	let progress = $state<{ current: number; total: number } | null>(null);
	let fileInput = $state<HTMLInputElement | null>(null);
	let heading = $state<HTMLElement | null>(null);
	let attachButton = $state<HTMLElement | null>(null);
	let section = $state<HTMLElement | null>(null);
	let deleteDialog = $state<ReturnType<typeof DeletePieceDialog>>();

	const keyOf = (d: EntryDocument) => `${d.kind}-${d.id}`;

	const attach = $derived(canWrite ? editPermission?.attachDocument : undefined);
	const remove = $derived(canWrite ? editPermission?.deleteDocument : undefined);
	const canAttach = $derived(attach?.verdict === 'allowed');
	const canDelete = $derived(remove?.verdict === 'allowed');
	const hasPiece = $derived(phase.kind === 'ready' && phase.documents.some((d) => d.kind === 'entryDocument'));
	/** AC7, phrase 1 — à la place du bouton. */
	const attachRefusal = $derived(attach && !canAttach && attach.cause ? freezeCauseLabel(attach.cause) : null);
	/** AC7, phrase 2 — avant le premier envoi ; si joindre est refusé aussi, seulement s'il y a une pièce jointe. */
	const deleteRefusal = $derived(
		remove && !canDelete && remove.cause && (canAttach || hasPiece) ? freezeCauseLabel(remove.cause) : null,
	);

	/** Lit la liste ; `quiet` garde celle qui est affichée pendant la relecture. */
	function load(quiet = false): void {
		if (!alive) return;
		const mySeq = ++readSeq;
		if (!quiet || phase.kind !== 'ready') {
			const refocus = keepFocus(section, () => heading);
			phase = { kind: 'loading' };
			void refocus();
		}
		fetchEntryDocuments(entryId).then(
			(documents) => {
				if (mySeq !== readSeq) return;
				const refocus = keepFocus(section, () => heading);
				phase = { kind: 'ready', documents };
				if (!documents.some((d) => keyOf(d) === openKey)) openKey = null;
				void refocus();
			},
			(err: unknown) => {
				if (mySeq !== readSeq) return;
				const refocus = keepFocus(section, () => heading);
				phase = { kind: 'error', message: errorMessageOf(err) };
				void refocus();
			},
		);
	}

	$effect(() => {
		void entryId;
		untrack(() => {
			openKey = null;
			warning = unseen.get(entryId) ?? null;
			unseen.delete(entryId);
			load();
		});
	});

	/** « Fichiers non envoyés : a.pdf, b.pdf », ou rien. */
	function notSentText(files: File[]): string | undefined {
		if (files.length === 0) return undefined;
		return i18nMsg('journal-entries-pieces-not-sent', 'Fichiers non envoyés : { $files }', {
			files: files.map((f) => isolateName(f.name)).join(', '),
		});
	}

	/** « ticket.pdf » n'est pas joint, et pourquoi. */
	function refusalText(file: File, reason: string): string {
		return i18nMsg('journal-entries-pieces-refused', '« { $file } » n’est pas joint : { $reason }', {
			file: isolateName(file.name),
			reason,
		});
	}

	/** Les fichiers que l'écran refuse lui-même, chacun avec sa notification. */
	function sendable(files: File[]): File[] {
		return files.filter((f) => {
			const check = checkPieceFile(f);
			if (check === 'empty') {
				notifyError(refusalText(f, i18nMsg('journal-entries-pieces-empty-file', 'le fichier est vide.')));
			} else if (check === 'tooLarge') {
				notifyError(
					refusalText(
						f,
						i18nMsg('journal-entries-pieces-too-large', 'il dépasse la taille maximale de { $mib } Mio.', {
							mib: ENTRY_PIECE_MAX_BYTES / 1_048_576,
						}),
					),
				);
			}
			return check === 'ok';
		});
	}

	/** Envoie les fichiers l'un après l'autre vers l'écriture du clic, puis rend compte (AC3 à AC5). */
	async function send(chosen: File[]): Promise<void> {
		if (progress !== null) return;
		const target = entryId;
		const files = sendable(chosen);
		if (files.length === 0) return;
		warning = null;
		// *Joindre*, désactivé pendant l'envoi, perd le focus : il lui revient ensuite.
		const refocus = keepFocus(section, () => attachButton ?? heading);
		let attached = 0;
		let already = 0;
		let reload: 'list' | 'page' | 'none' = 'list';
		for (const [i, file] of files.entries()) {
			const rest = files.slice(i + 1);
			if (!alive) {
				warnOn(target, {
					message: i18nMsg(
						'journal-entries-pieces-interrupted',
						'L’envoi s’est arrêté : la page de l’écriture a été quittée ou relue.',
					),
					detail: notSentText(files.slice(i)),
				});
				break;
			}
			progress = { current: i + 1, total: files.length };
			try {
				const r = await addEntryPiece(target, file);
				attached += 1;
				if (r.duplicate) already += 1;
			} catch (err) {
				const refusal = pieceRefusalOf(err);
				if (refusal === 'unknown') {
					warnOn(target, {
						message: i18nMsg(
							'journal-entries-pieces-send-unknown',
							'La réponse n’est pas arrivée pour « { $file } » : vérifiez la liste. S’il n’y figure pas, joignez-le de nouveau ; un même fichier n’est jamais joint deux fois.',
							{ file: isolateName(file.name) },
						),
						detail: notSentText(rest),
					});
					break;
				}
				const stops = refusal === 'frozen' || refusal === 'limit' || refusal === 'entryGone' || refusal === 'access';
				notifyError(refusalText(file, errorMessageOf(err)), stops ? notSentText(rest) : undefined);
				if (stops) {
					if (refusal === 'frozen' || refusal === 'entryGone') reload = 'page';
					else if (refusal === 'access' && attached === 0) reload = 'none';
					break;
				}
			}
		}
		progress = null;
		await refocus();
		if (attached > 0) {
			notifySuccess(
				already === 0
					? i18nMsg('journal-entries-pieces-attached', '{ $count } pièce(s) jointe(s)', { count: attached })
					: i18nMsg('journal-entries-pieces-attached-some-already', '{ $count } pièce(s) jointe(s), dont { $already } déjà jointe(s)', {
							count: attached,
							already,
						}),
			);
		}
		if (reload !== 'none') for (const b of [...mounted]) if (b.entryId() === target) b.reread(reload === 'page');
	}

	/** *Fermer* disparaît avec l'avis : le focus va au titre. */
	function dismissWarning(): void {
		const refocus = keepFocus(section, () => heading);
		warning = null;
		void refocus();
	}

	function onFilesChosen(e: Event): void {
		const input = e.currentTarget as HTMLInputElement;
		const files = Array.from(input.files ?? []);
		// Remis à vide : le même fichier se choisit de nouveau.
		input.value = '';
		void send(files);
	}
</script>

<section id="pieces" class="mt-8 scroll-mt-20 space-y-3" aria-labelledby="{uid}-title" data-testid="entry-pieces" bind:this={section}>
	<h2 id="{uid}-title" class="text-lg font-semibold text-text" tabindex="-1" bind:this={heading}>
		{i18nMsg('journal-entries-pieces-title', 'Pièces justificatives')}
	</h2>

	<PieceWarning {warning} onDismiss={dismissWarning} />

	{#if phase.kind === 'loading'}
		<p class="text-sm text-text-muted" role="status" data-testid="entry-pieces-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if phase.kind === 'error'}
		<Notice tone="erreur" data-testid="entry-pieces-error">
			{phase.message}
			{#snippet action()}
				<Button variant="outline" size="sm" onclick={() => load()} data-testid="entry-pieces-retry">
					{i18nMsg('journal-entries-pieces-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	{:else if phase.documents.length === 0}
		<p class="text-sm text-text-muted" data-testid="entry-pieces-none">
			{i18nMsg('journal-entries-pieces-none', 'Aucune pièce justificative.')}
		</p>
	{:else}
		<ul class="divide-y divide-border border-y border-border" data-testid="entry-pieces-list">
			{#each phase.documents as doc (keyOf(doc))}
				{@const key = keyOf(doc)}
				{@const name = entryDocumentItemLabel(doc)}
				{@const opened = openKey === key}
				<li class="space-y-2 py-2" data-testid="entry-pieces-item-{key}">
					<div class="flex items-center gap-2">
						<span class="min-w-0 flex-1 text-sm wrap-anywhere">{isolateName(name)}</span>
						<Button
							variant="outline"
							size="sm"
							aria-expanded={opened}
							aria-label={opened
								? i18nMsg('journal-entries-pieces-view-named-close', 'Fermer l’aperçu : { $file }', { file: name })
								: i18nMsg('journal-entries-pieces-view-named', 'Voir : { $file }', { file: name })}
							data-testid="entry-pieces-view-{key}"
							onclick={() => (openKey = opened ? null : key)}
						>
							{opened
								? i18nMsg('journal-entries-pieces-view-close', 'Fermer l’aperçu')
								: i18nMsg('journal-entries-pieces-view', 'Voir')}
						</Button>
						{#if remove && doc.kind === 'entryDocument'}
							<Button
								variant="outline"
								size="sm"
								disabled={!canDelete}
								aria-describedby={!canDelete && deleteRefusal ? deleteReasonId : undefined}
								aria-label={i18nMsg('journal-entries-pieces-delete-named', 'Effacer : { $file }', {
									file: entryDocumentFileName(doc),
								})}
								data-testid="entry-pieces-delete-{key}"
								onclick={(e: MouseEvent) =>
									deleteDialog?.openFor(
										{ id: doc.id, fileName: entryDocumentFileName(doc) },
										e.currentTarget as HTMLElement,
									)}
							>
								{i18nMsg('journal-entries-pieces-delete', 'Effacer')}
							</Button>
						{/if}
					</div>
					{#if opened}
						<EntryDocumentsViewer documents={[doc]} />
					{/if}
				</li>
			{/each}
		</ul>
	{/if}

	{#if attachRefusal}
		<p class="text-sm text-text-muted" data-testid="entry-pieces-attach-refused">
			{i18nMsg('journal-entries-pieces-attach-refused', 'On ne peut pas joindre de pièce : { $cause }', {
				cause: attachRefusal,
			})}
		</p>
	{/if}
	{#if deleteRefusal}
		<p id={deleteReasonId} class="text-sm text-text-muted" data-testid="entry-pieces-delete-refused">
			{i18nMsg(
				'journal-entries-pieces-delete-refused',
				'Une pièce jointe à cette écriture ne peut pas être effacée : { $cause }',
				{ cause: deleteRefusal },
			)}
		</p>
	{/if}
	{#if canAttach}
		<input
			bind:this={fileInput}
			type="file"
			multiple
			class="hidden"
			data-testid="entry-pieces-input"
			onchange={onFilesChosen}
		/>
		<Button
			variant="outline"
			bind:ref={attachButton}
			disabled={progress !== null}
			onclick={() => fileInput?.click()}
			data-testid="entry-pieces-attach"
		>
			{i18nMsg('journal-entries-pieces-attach', 'Joindre des pièces')}
		</Button>
	{/if}
	<!-- Toujours présente, sans `role` : une région insérée avec son texte ne serait pas lue de façon sûre. -->
	<p class="text-sm text-text-muted" aria-live="polite" data-testid="entry-pieces-progress">
		{progress
			? i18nMsg('journal-entries-pieces-progress', 'Envoi de { $current } sur { $total }', {
					current: progress.current,
					total: progress.total,
				})
			: ''}
	</p>
</section>

<DeletePieceDialog
	bind:this={deleteDialog}
	onReload={(message) => {
		if (message) warnOn(entryId, { message });
		else warning = null;
		load(true);
	}}
	onFrozen={() => {
		if (alive) onStale();
	}}
	fallbackFocus={() => heading}
/>
