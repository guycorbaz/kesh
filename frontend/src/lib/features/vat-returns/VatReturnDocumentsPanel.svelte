<!--
  Story 84-6b (AC-1 à AC-12) — les pièces d'un décompte de TVA déposé : le XML envoyé, le PDF rendu
  par le portail de l'AFC, toute autre pièce (conception § 6.2). Monté par `VatFilingPanel` (période
  déposée ou rouverte, brouillon), par la vue d'une version passée de `VatFilingSection` et par
  `VatAnnualReconciliation` (concordance déposée, brouillon de concordance) ; il lit ses propres
  données.

  - brouillon : une phrase, ni liste ni formulaire ;
  - déposé, rouvert, remplacé : la liste (lecture numérotée : une réponse arrivée pour un décompte
    précédent est ignorée), le téléchargement, la note de conservation et, pour le Comptable et
    l'Administrateur, le formulaire d'ajout.

  Aucune suppression (art. 70 LTVA). Les refus du serveur s'affichent par son message traduit, sous
  le formulaire ; une issue inconnue relit la liste.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { notifyError, notifyInfo, notifySuccess, notifyWarning } from '$lib/shared/utils/notify';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import { formatSwissAmount } from '$lib/shared/utils/amount-format';
	import Big from 'big.js';
	import { formatBackupSize } from '$lib/features/admin-backup/backup-format';
	import { authState } from '$lib/app/stores/auth.svelte';
	import * as Table from '$lib/components/ui/table';
	import { canWriteVatReturns } from './vat-returns-access';
	import { shortHash } from './vat-returns-labels';
	import {
		VAT_DOCUMENT_MAX_BYTES,
		VAT_RETURN_DOCUMENT_KINDS,
		acceptFor,
		checkDocumentFile,
		defaultKind,
		vatDocumentWarningLabel,
		vatReturnDocumentKindLabel,
	} from './vat-return-documents';
	import { addVatReturnDocument, downloadVatReturnDocument, listVatReturnDocuments } from './vat-return-documents.api';
	import type { AddVatReturnDocumentResponse, VatReturnDocument, VatReturnDocumentKind } from './vat-return-documents.types';

	interface Props {
		/** Le décompte affiché (jamais le brouillon qui surmonte un décompte rouvert). */
		returnId: number;
		/** Son statut : `draft`, `filed`, `reopened` ou `superseded`. */
		status: string;
		/** Relit le décompte chez l'hôte (refus `VAT_RETURN_NOT_FILED`). */
		onStale: () => void;
	}

	let { returnId, status, onStale }: Props = $props();

	const XML_DIFFERS = 'VAT_XML_SENT_DIFFERS';
	const ALREADY_ATTACHED = 'VAT_DOCUMENT_ALREADY_ATTACHED';

	type Phase =
		| { kind: 'loading' }
		| { kind: 'ready'; documents: VatReturnDocument[] }
		| { kind: 'error'; message: string };

	const isDraft = $derived(status === 'draft');
	const canWrite = $derived(canWriteVatReturns(authState.currentUser?.role));
	const locale = $derived(i18nLocale());
	const inputId = $derived(`vat-return-documents-file-input-${returnId}`);

	let phase = $state<Phase>({ kind: 'loading' });
	/** Numéro de lecture : une liste arrivée pour une lecture antérieure est ignorée. */
	let readSeq = 0;
	/** Numéro du formulaire : un envoi parti pour un décompte précédent ne le touche plus. */
	let formSeq = 0;

	let kind = $state<VatReturnDocumentKind | null>(null);
	/** Le genre a été choisi à la main : la présélection ne l'écrase plus. */
	let kindTouched = false;
	let file = $state<File | null>(null);
	let sending = $state(false);
	let formError = $state<string | null>(null);
	let invalidTypeHint = $state(false);
	let dragActive = $state(false);
	let downloading = $state<number[]>([]);
	let fileInput = $state<HTMLInputElement | null>(null);

	const fileCheck = $derived(file ? checkDocumentFile(file) : null);
	const canSubmit = $derived(kind !== null && file !== null && fileCheck === 'ok' && !sending);
	/** Le refus de l'écran (vide, trop grand), affiché à la place d'un refus du serveur. */
	const localError = $derived.by(() => {
		if (fileCheck === 'empty')
			return i18nMsg('vat-returns-documents-empty-file', 'Ce fichier est vide : choisissez la pièce elle-même.');
		if (fileCheck === 'tooLarge')
			// Revue de code P1 (L1) : la borne en Mio et en octets exacts — en unités décimales, elle
			// s'arrondirait à la taille d'un fichier refusé de peu (« 10,5 Mo » des deux côtés).
			return i18nMsg(
				'vat-returns-documents-too-large',
				'Ce fichier dépasse la taille maximale de { $mib } Mio ({ $max } octets) : Kesh n’accepte pas de pièce plus grande.',
				{
					mib: VAT_DOCUMENT_MAX_BYTES / 1_048_576,
					// Le formateur suisse de Kesh, jamais `Intl` pour un nombre (garde #1953).
					max: formatSwissAmount(new Big(VAT_DOCUMENT_MAX_BYTES), 0),
				},
			);
		return null;
	});
	const shownError = $derived(localError ?? formError);
	/** Le texte de la zone de dépôt. */
	const dropZoneLabel = $derived(i18nMsg('vat-returns-documents-drop-zone', 'Glissez la pièce ici ou cliquez pour choisir un fichier'));
	/** Revue de code P1 (L3) : le nom accessible de la zone dit le fichier choisi. */
	const dropZoneName = $derived(
		file
			? i18nMsg('vat-returns-documents-file-chosen', 'Fichier choisi : { $name }. Cliquez pour en choisir un autre.', { name: isolateName(file.name) })
			: dropZoneLabel,
	);

	/** Lit la liste du décompte `id` ; `quiet` garde la liste affichée pendant la relecture. */
	function load(id: number, quiet = false): void {
		const mySeq = ++readSeq;
		if (!quiet || phase.kind !== 'ready') phase = { kind: 'loading' };
		listVatReturnDocuments(id).then(
			(documents) => {
				if (mySeq !== readSeq) return;
				phase = { kind: 'ready', documents };
				if (!kindTouched) kind = defaultKind(documents);
			},
			(err: unknown) => {
				if (mySeq === readSeq) phase = { kind: 'error', message: errorMessageOf(err) };
			},
		);
	}

	function resetForm(): void {
		kind = phase.kind === 'ready' ? defaultKind(phase.documents) : null;
		kindTouched = false;
		file = null;
		formError = null;
		invalidTypeHint = false;
		if (fileInput) fileInput.value = '';
	}

	// Un décompte neuf (période, version, société) : formulaire remis à zéro, liste relue.
	$effect(() => {
		const id = returnId;
		const draft = isDraft;
		untrack(() => {
			formSeq += 1;
			readSeq += 1;
			sending = false;
			phase = { kind: 'loading' };
			kind = null;
			kindTouched = false;
			file = null;
			formError = null;
			invalidTypeHint = false;
			if (fileInput) fileInput.value = '';
			if (!draft) load(id);
		});
	});

	function chooseKind(k: VatReturnDocumentKind): void {
		kind = k;
		kindTouched = true;
		invalidTypeHint = false;
	}

	function chooseFile(f: File | null | undefined): void {
		if (!f) return;
		file = f;
		formError = null;
		invalidTypeHint = false;
	}

	function onDrop(e: DragEvent): void {
		e.preventDefault();
		dragActive = false;
		chooseFile(e.dataTransfer?.files?.[0]);
	}

	/** Les notifications d'une réponse réussie (AC-9). */
	function notifyResponse(r: AddVatReturnDocumentResponse): void {
		const already = r.warnings.find((w) => w.code === ALREADY_ATTACHED);
		if (!r.duplicate) notifySuccess(i18nMsg('vat-returns-documents-added', 'Pièce jointe.'));
		else if (already) notifyWarning(vatDocumentWarningLabel(already));
		else notifyInfo(i18nMsg('vat-returns-documents-duplicate', 'Cette pièce est déjà jointe à ce dépôt.'));
		const xml = r.warnings.find((w) => w.code === XML_DIFFERS);
		if (xml || r.xmlMatchesSnapshot === false) notifyWarning(vatDocumentWarningLabel(xml ?? { code: XML_DIFFERS, message: '' }));
		for (const w of r.warnings) {
			if (w.code !== ALREADY_ATTACHED && w.code !== XML_DIFFERS) notifyWarning(vatDocumentWarningLabel(w));
		}
	}

	async function submit(): Promise<void> {
		if (!kind || !file || checkDocumentFile(file) !== 'ok' || sending) return;
		const id = returnId;
		const mySeq = formSeq;
		sending = true;
		formError = null;
		invalidTypeHint = false;
		try {
			const r = await addVatReturnDocument(id, kind, file);
			notifyResponse(r);
			if (mySeq !== formSeq) return;
			resetForm();
			load(id, true);
		} catch (err) {
			// Revue de code P2 (issue 14) : délai, coupure ET tout 5xx — l'envoi a pu aboutir ; relire la liste, ne pas annoncer d'échec.
			const unknown = isSettlementOutcomeUnknown(err);
			const message = unknown
				? i18nMsg(
						'vat-returns-documents-unknown-outcome',
						'La réponse n’est pas arrivée. Vérifiez la liste : si la pièce n’y figure pas, joignez-la de nouveau (un même fichier ne se joint jamais deux fois).',
					)
				: errorMessageOf(err);
			// L'envoi d'un décompte précédent : une notification, rien d'autre (AC-2).
			if (mySeq !== formSeq) {
				notifyError(message);
				return;
			}
			formError = message;
			if (unknown) {
				load(id, true);
				return;
			}
			if (isApiError(err) && err.code === 'VAT_DOCUMENT_INVALID_TYPE') invalidTypeHint = true;
			if (isApiError(err) && err.code === 'VAT_RETURN_NOT_FILED') onStale();
		} finally {
			if (mySeq === formSeq) sending = false;
		}
	}

	async function download(doc: VatReturnDocument): Promise<void> {
		const id = returnId;
		downloading = [...downloading, doc.id];
		try {
			await downloadVatReturnDocument(id, doc);
		} catch (err) {
			notifyError(errorMessageOf(err));
			if (isApiError(err) && err.code === 'VAT_RETURN_DOCUMENT_NOT_FOUND' && id === returnId) load(id, true);
		} finally {
			downloading = downloading.filter((d) => d !== doc.id);
		}
	}
</script>

<section class="space-y-3 rounded border p-3" data-testid="vat-return-documents" aria-labelledby="vat-return-documents-title-{returnId}">
	<h3 class="font-medium" id="vat-return-documents-title-{returnId}">{i18nMsg('vat-returns-documents-title', 'Pièces du dépôt')}</h3>
	{#if isDraft}
		<p class="text-sm text-muted-foreground" data-testid="vat-return-documents-after-filing">
			{i18nMsg('vat-returns-documents-after-filing', 'Les pièces se joignent une fois le décompte déposé.')}
		</p>
	{:else}
		{#if phase.kind === 'loading'}
			<p class="text-sm" role="status" data-testid="vat-return-documents-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
		{:else if phase.kind === 'error'}
			<div class="space-y-1">
				<p class="text-sm text-destructive" role="alert" data-testid="vat-return-documents-error">{phase.message}</p>
				<!-- Revue de code P1 (L4) : relire la liste sans recharger la page. -->
				<button
					type="button"
					class="rounded border px-2 py-1 text-sm"
					data-testid="vat-return-documents-retry"
					onclick={() => load(returnId)}>{i18nMsg('vat-returns-documents-retry', 'Réessayer')}</button
				>
			</div>
		{:else if phase.documents.length === 0}
			<p class="text-sm" data-testid="vat-return-documents-none">{i18nMsg('vat-returns-documents-none', 'Aucune pièce jointe pour ce dépôt.')}</p>
		{:else}
			<div class="overflow-x-auto">
				<Table.Root data-testid="vat-return-documents-table">
					<Table.Header>
						<Table.Row>
							<Table.Head>{i18nMsg('vat-returns-documents-col-kind', 'Genre')}</Table.Head>
							<Table.Head>{i18nMsg('vat-returns-documents-col-name', 'Nom')}</Table.Head>
							<Table.Head class="text-right">{i18nMsg('vat-returns-documents-col-size', 'Taille')}</Table.Head>
							<Table.Head>{i18nMsg('vat-returns-documents-col-date', 'Date')}</Table.Head>
							<Table.Head>{i18nMsg('vat-returns-documents-col-author', 'Auteur')}</Table.Head>
							<Table.Head>{i18nMsg('vat-returns-documents-col-sha', 'Empreinte')}</Table.Head>
							<Table.Head><span class="sr-only">{i18nMsg('vat-returns-documents-col-actions', 'Actions')}</span></Table.Head>
						</Table.Row>
					</Table.Header>
					<Table.Body>
						{#each phase.documents as doc (doc.id)}
							<Table.Row data-testid="vat-return-documents-row-{doc.id}">
								<Table.Cell>{vatReturnDocumentKindLabel(doc.kind)}</Table.Cell>
								<Table.Cell class="wrap-anywhere">
									<span data-testid="vat-return-documents-name">{isolateName(doc.originalFilename)}</span>
									{#if doc.kind === 'xml_sent' && doc.xmlMatchesSnapshot === false}
										<span
											class="mt-1 block rounded border border-warning bg-warning-soft px-2 py-1 text-xs font-medium text-warning"
											data-testid="vat-return-documents-xml-differs"
										>
											<span aria-hidden="true">⚠</span>
											{vatDocumentWarningLabel({ code: XML_DIFFERS, message: '' })}
										</span>
									{:else if doc.kind === 'xml_sent' && doc.xmlMatchesSnapshot === true}
										<span class="mt-1 block text-xs text-muted-foreground" data-testid="vat-return-documents-xml-matches">
											{i18nMsg('vat-returns-documents-xml-matches', 'Identique au XML du dépôt')}
										</span>
									{/if}
								</Table.Cell>
								<Table.Cell class="text-right tabular-nums">{formatBackupSize(doc.sizeBytes, locale)}</Table.Cell>
								<Table.Cell class="whitespace-nowrap">{formatSwissDateTime(doc.uploadedAt)}</Table.Cell>
								<Table.Cell><span data-testid="vat-return-documents-author">{doc.uploadedBy.username ?? '—'}</span></Table.Cell>
								<Table.Cell>
									<span
										class="font-mono text-xs"
										title={doc.sha256}
										aria-label={i18nMsg('vat-returns-documents-sha-label', 'Empreinte SHA-256 : { $sha }', { sha: doc.sha256 })}
										data-testid="vat-return-documents-sha">{shortHash(doc.sha256)}</span
									>
								</Table.Cell>
								<Table.Cell>
									<button
										type="button"
										class="rounded border px-2 py-1 text-sm disabled:opacity-50"
										data-testid="vat-return-documents-download-{doc.id}"
										disabled={downloading.includes(doc.id)}
										aria-label={i18nMsg('vat-returns-documents-download-label', 'Télécharger { $name }', { name: isolateName(doc.originalFilename) })}
										onclick={() => void download(doc)}>{i18nMsg('vat-returns-documents-download', 'Télécharger')}</button
									>
								</Table.Cell>
							</Table.Row>
						{/each}
					</Table.Body>
				</Table.Root>
			</div>
		{/if}
		<p class="text-xs text-muted-foreground" data-testid="vat-return-documents-retention">
			{i18nMsg(
				'vat-returns-documents-retention',
				'Les pièces d’un dépôt ne se suppriment pas : la loi impose de les conserver dix ans (vingt pour les pièces relatives aux immeubles, art. 70 al. 2-3 LTVA). Une pièce jointe par erreur reste ; joignez la bonne à côté.',
			)}
		</p>

		<!-- Revue de code P1 (L4) : le formulaire après la lecture de la liste seulement. -->
		{#if canWrite && phase.kind === 'ready'}
			<form
				class="space-y-2 border-t pt-3"
				data-testid="vat-return-documents-form"
				onsubmit={(e) => {
					e.preventDefault();
					void submit();
				}}
			>
				<h4 class="text-sm font-medium">{i18nMsg('vat-returns-documents-add-title', 'Joindre une pièce')}</h4>
				<fieldset class="flex flex-wrap gap-4">
					<legend class="mb-1 text-sm">{i18nMsg('vat-returns-documents-kind-legend', 'Genre de la pièce')}</legend>
					{#each VAT_RETURN_DOCUMENT_KINDS as k (k)}
						<label class="flex items-center gap-1 text-sm">
							<input
								type="radio"
								name="vat-return-document-kind-{returnId}"
								value={k}
								checked={kind === k}
								data-testid="vat-return-documents-kind-{k}"
								onchange={() => chooseKind(k)}
							/>
							{vatReturnDocumentKindLabel(k)}
						</label>
					{/each}
				</fieldset>
				<div
					data-testid="vat-return-documents-drop-zone"
					role="button"
					tabindex="0"
					aria-label={dropZoneName}
					class="flex min-h-20 cursor-pointer items-center justify-center rounded border-2 border-dashed p-3 text-sm transition-colors"
					class:border-border={!dragActive}
					class:border-primary={dragActive}
					ondragover={(e) => {
						e.preventDefault();
						dragActive = true;
					}}
					ondragleave={() => (dragActive = false)}
					ondrop={onDrop}
					onclick={() => fileInput?.click()}
					onkeydown={(e) => {
						if (e.key === 'Enter' || e.key === ' ') {
							e.preventDefault();
							fileInput?.click();
						}
					}}
				>
					<input
						bind:this={fileInput}
						id={inputId}
						data-testid="vat-return-documents-file-input"
						type="file"
						accept={acceptFor(kind)}
						class="hidden"
						onchange={(e) => chooseFile((e.currentTarget as HTMLInputElement).files?.[0])}
					/>
					{#if file}
						<span data-testid="vat-return-documents-file-name">{isolateName(file.name)} ({formatBackupSize(file.size, locale)})</span>
					{:else}
						<span class="text-muted-foreground">{dropZoneLabel}</span>
					{/if}
				</div>
				{#if shownError}
					<div class="space-y-1 text-sm text-destructive" role="alert" data-testid="vat-return-documents-form-error">
						<p>{shownError}</p>
						{#if invalidTypeHint && !localError}
							<p data-testid="vat-return-documents-invalid-type-hint">
								{i18nMsg(
									'vat-returns-documents-invalid-type-hint',
									'Vérifiez le genre choisi : un PDF du portail doit être un PDF, un XML envoyé un fichier XML.',
								)}
							</p>
						{/if}
					</div>
				{/if}
				<button
					type="submit"
					class="rounded border bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-50"
					data-testid="vat-return-documents-submit"
					disabled={!canSubmit}>{i18nMsg('vat-returns-documents-submit', 'Joindre')}</button
				>
			</form>
		{/if}
	{/if}
</section>
