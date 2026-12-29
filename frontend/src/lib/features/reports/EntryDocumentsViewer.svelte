<script lang="ts">
	/**
	 * Story 55-3b (D11, AC-2, AC-3, AC-5) — la visionneuse des justificatifs d'une écriture : la liste
	 * **en haut**, à partir de deux justificatifs seulement, et `DocumentPreview` dessous sur l'élément
	 * choisi (le premier par défaut) ; une facture pas encore émise est signalée « PDF pas encore émis »
	 * à la place de `DocumentPreview`, **sans rien lire** (D12). La liste peut dater : la lecture ne fige
	 * jamais non plus (`freeze: false`, Story 115-2a), et le refus du serveur montre la même phrase.
	 *
	 * ⚠️ **Lecture unique** : le justificatif affiché est tenu par deux primitives (`kind`, `id`), et la
	 * fonction `load` n'est dérivée que d'elles. Une liste remplacée par des objets égaux (rapport rechargé,
	 * 55-1a AC-24) ne change ni l'une ni l'autre : `DocumentPreview` ne relit pas le document.
	 */
	import DocumentPreview from '$lib/features/imported-supplier-invoices/DocumentPreview.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import {
		entryDocumentErrorMessage,
		entryDocumentFileName,
		entryDocumentItemLabel,
		entryDocumentLoader,
		isMissingOriginal,
		isNotIssuedInvoice,
		missingOriginalText,
		notIssuedInvoiceText,
		preferredDocument,
	} from './entry-documents';
	import type { EntryDocument, EntryDocumentKind } from './reports.types';

	interface Props {
		/** Les justificatifs de l'écriture, lus à l'ouverture (au moins un). */
		documents: readonly EntryDocument[];
	}
	let { documents }: Props = $props();

	// Le choix de l'utilisateur, par primitives ; `null` = le premier de la liste.
	let chosenKind = $state<EntryDocumentKind | null>(null);
	let chosenId = $state<number | null>(null);

	// Story tva4b-6 (C-6-9) — sans choix, le justificatif attendu : le PDF du portail d'un décompte de TVA,
	// sinon le premier (`preferredDocument`).
	const current = $derived(
		documents.find((d) => d.kind === chosenKind && d.id === chosenId) ?? preferredDocument(documents),
	);
	// Primitives dérivées : leur valeur seule compte (égalité stricte), un objet égal ne les change pas.
	// Story tva4b-6 (AC-11, b) — `vatReturnId` en est une : la pièce du dépôt se lit par son décompte.
	const kind = $derived(current.kind);
	const id = $derived(current.id);
	const vatReturnId = $derived(current.vatReturnId);
	const pdfStatus = $derived(current.pdfStatus);
	const fileName = $derived(entryDocumentFileName(current));
	const notIssued = $derived(isNotIssuedInvoice(kind, pdfStatus));
	const load = $derived(entryDocumentLoader({ kind, id, vatReturnId }));
	const errorMessage = (err: unknown) => entryDocumentErrorMessage(kind, err);

	function choose(doc: EntryDocument) {
		chosenKind = doc.kind;
		chosenId = doc.id;
	}
</script>

<div class="space-y-3" data-testid="entry-documents-viewer">
	{#if documents.length >= 2}
		<ul
			class="max-h-24 space-y-1 overflow-y-auto"
			aria-label={i18nMsg('reports-nav-documents-list', "Justificatifs de l'écriture")}
			data-testid="entry-documents-list"
		>
			{#each documents as doc (doc.kind + '-' + doc.id)}
				{@const selected = doc.kind === kind && doc.id === id}
				<li>
					<button
						type="button"
						class="w-full rounded px-2 py-1 text-left text-sm hover:bg-gray-50"
						class:font-semibold={selected}
						class:bg-gray-100={selected}
						aria-current={selected ? 'true' : undefined}
						data-testid="entry-documents-item-{doc.kind}-{doc.id}"
						onclick={() => choose(doc)}>{isolateName(entryDocumentItemLabel(doc))}</button
					>
				</li>
			{/each}
		</ul>
	{/if}

	{#if notIssued}
		<p class="rounded border border-border bg-surface p-3 text-sm" role="status" data-testid="entry-documents-not-issued">
			{isMissingOriginal(kind, pdfStatus) ? missingOriginalText() : notIssuedInvoiceText()}
		</p>
	{:else}
		<DocumentPreview {load} {fileName} {errorMessage} />
	{/if}
</div>
