/**
 * Story 55-3b (D9 à D12) — les règles des justificatifs d'une écriture, sans composant : quel lecteur lit
 * quel genre, sous quel nom, quand une facture n'est **pas** lue, et quel texte rend une erreur.
 *
 * ⚠️ **Afficher n'est pas figer** (D12) : le PDF d'une facture n'est lu que pour `pdfStatus === 'frozen'` ;
 * `'missing'` dit que l'original manque ; toute autre valeur — `'notFrozen'`, champ absent, valeur future de l'énumération ouverte — ne lit rien
 * (« PDF pas encore émis »). La liste peut dater : la lecture se fait donc avec `freeze: false` (Story
 * 115-2a, #1713), et le serveur refuse plutôt que de figer.
 */
import { authState } from '$lib/app/stores/auth.svelte';
import { fetchSupplierInvoiceSourceDocument } from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.api';
import { isApiError } from '$lib/shared/utils/api-client';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { pdfErrorMessage } from '$lib/shared/utils/pdf-error';
import { fetchCreditNotePdf } from '$lib/features/credit-notes/credit-notes.api';
import { fetchInvoicePdf } from '$lib/features/invoices/invoices.api';
// Story tva4b-6 (AC-11) — la pièce du dépôt d'un décompte de TVA : son lecteur et les libellés de ses
// genres (84-6b, une seule table).
import { fetchVatReturnDocument } from '$lib/features/vat-returns/vat-return-documents.api';
import { vatReturnDocumentKindLabel } from '$lib/features/vat-returns/vat-return-documents';
// Story 41-5 (#235) — la pièce jointe à l'écriture : sa route de lecture (41-4a).
import { fetchEntryPiece } from '$lib/features/journal-entries/entry-pieces.api';
import type { EntryDocument, EntryDocumentKind } from './reports.types';

/**
 * Story tva4b-6 (AC-11, b) — ce qu'il faut pour lire un justificatif : le genre, l'identifiant et, pour
 * une pièce du dépôt, son décompte (`(kind, id)` ne suffit pas).
 */
export type EntryDocumentRef = Pick<EntryDocument, 'kind' | 'id' | 'vatReturnId'>;

/** Le nom de l'erreur « document vide » (une `Error` nommée, pas de classe : garde des libellés en dur). */
const EMPTY_DOCUMENT = 'EmptyDocumentError';

/**
 * Un document reçu vide (0 octet) : `DocumentPreview` ne contrôle pas la taille, le lecteur le refuse
 * donc lui-même (AC-3) ; `entryDocumentErrorMessage` le reconnaît avant tout autre cas.
 */
export function emptyDocumentError(): Error {
	const err = new Error('document vide');
	err.name = EMPTY_DOCUMENT;
	return err;
}

/** Vrai pour l'erreur « document vide » d'`entryDocumentLoader` (classée par son nom, garde des erreurs en texte). */
export function isEmptyDocumentError(err: unknown): boolean {
	return typeof err === 'object' && err !== null && (err as { name?: unknown }).name === EMPTY_DOCUMENT;
}

/** Vrai pour une facture dont le PDF n'est pas encore émis : elle n'est pas lue (AC-5). */
export function isNotIssuedInvoice(kind: EntryDocumentKind, pdfStatus: string | undefined): boolean {
	return kind === 'invoice' && pdfStatus !== 'frozen';
}

/**
 * Le lecteur brut d'un justificatif (route de la pièce). Story tva4b-6 (AC-11, b) : il reçoit le
 * justificatif et non plus `(kind, id)`, la pièce du dépôt se lisant par son décompte **et** son
 * identifiant ; une pièce sans `vatReturnId` (serveur incohérent) rejette, sans rien lire.
 */
function readerOf(doc: EntryDocumentRef): () => Promise<Blob> {
	switch (doc.kind) {
		case 'invoice':
			return () => fetchInvoicePdf(doc.id, { freeze: false });
		case 'creditNote':
			return () => fetchCreditNotePdf(doc.id);
		case 'supplierDocument':
			return () => fetchSupplierInvoiceSourceDocument(doc.id);
		case 'vatReturnDocument': {
			const returnId = doc.vatReturnId;
			return returnId === undefined
				? () => Promise.reject(new Error('pièce du décompte sans vatReturnId'))
				: () => fetchVatReturnDocument(returnId, doc.id);
		}
		case 'entryDocument':
			return () => fetchEntryPiece(doc.id);
	}
}

/**
 * La fonction `load` passée à `DocumentPreview` pour un justificatif : elle lit la pièce et **rejette** un
 * `Blob` vide par `emptyDocumentError()`. Ne s'appelle jamais pour une facture non émise (voir
 * `isNotIssuedInvoice`) — l'appelant ne monte alors pas `DocumentPreview`.
 */
export function entryDocumentLoader(doc: EntryDocumentRef): () => Promise<Blob> {
	const read = readerOf(doc);
	return async () => {
		const blob = await read();
		if (blob.size === 0) throw emptyDocumentError();
		return blob;
	};
}

/**
 * Story tva4b-6 (AC-11, C-6-9) — le justificatif sélectionné d'office : le PDF du portail d'un décompte
 * de TVA quand la liste en porte un (le justificatif attendu s'affiche sans clic, l'ordre du serveur
 * restant celui de la liste), sinon le premier — le comportement d'avant. Fonction pure.
 */
export function preferredDocument<T extends EntryDocument>(documents: readonly T[]): T {
	return documents.find((d) => d.kind === 'vatReturnDocument' && d.documentKind === 'portal_pdf') ?? documents[0];
}

/**
 * Le nom passé à `DocumentPreview` (titre du cadre, nom téléchargé) : `facture-<numéro>.pdf`,
 * `avoir-<numéro>.pdf`, à défaut du numéro l'identifiant ; le nom importé d'un document fournisseur, à
 * défaut `justificatif-<id>`.
 */
export function entryDocumentFileName(doc: EntryDocument): string {
	const ref = doc.number !== null && doc.number.trim() !== '' ? doc.number : String(doc.id);
	switch (doc.kind) {
		case 'invoice':
			return `facture-${ref}.pdf`;
		case 'creditNote':
			return `avoir-${ref}.pdf`;
		case 'supplierDocument':
			return doc.fileName && doc.fileName.trim() !== '' ? doc.fileName : `justificatif-${doc.id}`;
		// Story tva4b-6 (AC-11, c) — le nom d'origine de la pièce, à défaut `decompte-tva-<id>`.
		case 'vatReturnDocument':
			return doc.fileName && doc.fileName.trim() !== '' ? doc.fileName : `decompte-tva-${doc.id}`;
		// Story 41-5 — le nom d'origine, que le serveur rend toujours ; à défaut `piece-<id>`.
		case 'entryDocument':
			return doc.fileName && doc.fileName.trim() !== '' ? doc.fileName : `piece-${doc.id}`;
	}
}

/**
 * Le libellé de l'icône d'une écriture, qui est aussi le titre du dialogue (une clé pour les deux, T0) :
 * « Justificatifs de l'écriture n° N » — `N` est le numéro affiché (au grand livre, préfixé de l'exercice
 * quand la période en traverse plusieurs).
 */
export function entryDocumentsTitle(number: string | number): string {
	return i18nMsg('reports-nav-documents-title', "Justificatifs de l'écriture n° { $number }", {
		number: String(number),
	});
}

/** Le libellé du genre — un appel littéral par clé, que lisent les gardes i18n. */
export function entryDocumentKindLabel(kind: EntryDocumentKind): string {
	switch (kind) {
		case 'invoice':
			return i18nMsg('reports-nav-documents-kind-invoice', 'Facture');
		case 'creditNote':
			return i18nMsg('reports-nav-documents-kind-credit-note', 'Avoir');
		case 'supplierDocument':
			return i18nMsg('reports-nav-documents-kind-supplier-document', 'Document fournisseur');
		case 'vatReturnDocument':
			return i18nMsg('reports-nav-documents-kind-vat-return', 'Pièce du décompte TVA');
		case 'entryDocument':
			return i18nMsg('reports-nav-documents-kind-entry-document', 'Pièce jointe');
	}
}

/**
 * Story tva4b-6 (AC-11, d) — le genre d'une pièce du dépôt, précisé par son genre de pièce (table de
 * 84-6b : « XML envoyé », « PDF du portail », « Autre pièce ») ; le genre seul sans `documentKind`.
 */
function vatReturnDocumentPreciseLabel(doc: EntryDocument): string {
	const kind = entryDocumentKindLabel(doc.kind);
	if (!doc.documentKind) return kind;
	return i18nMsg('reports-nav-documents-kind-vat-return-precise', '{ $kind } ({ $documentKind })', {
		kind,
		documentKind: vatReturnDocumentKindLabel(doc.documentKind),
	});
}

/**
 * Le libellé d'un élément de la liste : genre et numéro (l'identifiant à défaut), suivi du nom du fichier
 * d'un document fournisseur. Story 74-5 (#1724) — assemblé par un message à variables de chaque locale
 * (`kind`, `number`, `fileName`), non par concaténation : l'ordre et la ponctuation se règlent par langue.
 */
export function entryDocumentItemLabel(doc: EntryDocument): string {
	// Story tva4b-6 (AC-11, e) — une pièce du dépôt n'a pas de numéro (`number` nul) : le repli `#id`
	// montrerait l'identifiant interne ; le genre précisé, puis le nom du fichier.
	if (doc.kind === 'vatReturnDocument') {
		const precise = vatReturnDocumentPreciseLabel(doc);
		return doc.fileName && doc.fileName.trim() !== ''
			? i18nMsg('reports-nav-documents-item-vat-return-document', '{ $kind } — { $fileName }', {
					kind: precise,
					fileName: doc.fileName,
				})
			: precise;
	}
	const kind = entryDocumentKindLabel(doc.kind);
	// Story 41-5 (AC1) — une pièce jointe n'a pas de numéro : son nom, jamais l'identifiant interne.
	if (doc.kind === 'entryDocument') {
		return doc.fileName && doc.fileName.trim() !== ''
			? i18nMsg('reports-nav-documents-item-entry-document', '{ $kind } — { $fileName }', {
					kind,
					fileName: doc.fileName,
				})
			: kind;
	}
	const number = doc.number !== null && doc.number.trim() !== '' ? doc.number : `#${doc.id}`;
	if (doc.kind === 'supplierDocument' && doc.fileName) {
		return i18nMsg('reports-nav-documents-item-file', '{ $kind } { $number } — { $fileName }', {
			kind,
			number,
			fileName: doc.fileName,
		});
	}
	return i18nMsg('reports-nav-documents-item', '{ $kind } { $number }', { kind, number });
}

/** « PDF pas encore émis » : ce que dit la liste, ou le serveur quand la liste date (Story 115-2a). */
export function notIssuedInvoiceText(): string {
	return i18nMsg(
		'reports-nav-documents-not-issued',
		"PDF pas encore émis : cette facture n'a pas encore de PDF figé ; son prochain téléchargement, ou son prochain envoi par e-mail, le figera.",
	);
}

/** Story 115-3a (#1609) — la facture a été émise hors de Kesh, et son original manque : rien à lire. */
export function isMissingOriginal(kind: EntryDocumentKind, pdfStatus: string | undefined): boolean {
	return kind === 'invoice' && pdfStatus === 'missing';
}

/** Ce que dit la visionneuse d'un original manquant ; à la Consultation, qui ne peut pas le joindre, l'état seul. */
export function missingOriginalText(): string {
	const role = authState.currentUser?.role;
	if (role !== 'Admin' && role !== 'Comptable') {
		return i18nMsg('reports-nav-documents-original-missing-read', "L'original de cette facture manque.");
	}
	return i18nMsg(
		'reports-nav-documents-original-missing',
		"L'original de cette facture manque : joignez-le depuis la facture.",
	);
}

/**
 * Le texte d'erreur d'une lecture (propriété `errorMessage` de `DocumentPreview`, AC-4) : document vide →
 * `reports-nav-documents-empty` ; facture ou avoir refusés par l'API → `pdfErrorMessage` (le `410
 * INVOICE_PDF_GONE` nomme le fichier à restaurer), dont le repli d'un code sans message propre est, ici,
 * « Le document n’a pas pu être affiché. » (Story 74-5, #1725 : la visionneuse affiche, elle ne télécharge
 * pas), et une facture que la liste croyait figée (`INVOICE_PDF_NOT_FROZEN`) → « PDF pas encore émis »,
 * ou qui a perdu son original (`INVOICE_ORIGINAL_PDF_MISSING`) → l'original manque ;
 * sinon `undefined`, le texte de `DocumentPreview`.
 */
export function entryDocumentErrorMessage(kind: EntryDocumentKind, err: unknown): string | undefined {
	if (isEmptyDocumentError(err)) {
		return i18nMsg('reports-nav-documents-empty', 'Le document reçu est vide.');
	}
	if (kind === 'invoice' && isApiError(err) && err.code === 'INVOICE_PDF_NOT_FROZEN') {
		return notIssuedInvoiceText();
	}
	if (kind === 'invoice' && isApiError(err) && err.code === 'INVOICE_ORIGINAL_PDF_MISSING') {
		return missingOriginalText();
	}
	if ((kind === 'invoice' || kind === 'creditNote') && isApiError(err)) {
		return pdfErrorMessage(
			err,
			i18nMsg('reports-nav-documents-error-generic', 'Le document n’a pas pu être affiché.'),
		);
	}
	// Story tva4b-6 (AC-11, f) — une pièce du dépôt refusée par l'API : le message du serveur (le `410
	// VAT_RETURN_DOCUMENT_GONE` a sa seule traduction, celle de 84-6a, C-6b-2), aucun texte neuf.
	// Story 41-5 (AC2) — de même pour une pièce jointe (`JOURNAL_ENTRY_DOCUMENT_GONE`, `…_NOT_FOUND`).
	if ((kind === 'vatReturnDocument' || kind === 'entryDocument') && isApiError(err)) {
		return err.message;
	}
	return undefined;
}
