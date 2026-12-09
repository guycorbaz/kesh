/**
 * Story 99-3 (#1584) — le filtre de statut de la liste des factures fournisseurs.
 *
 * Fonctions pures : l'adresse (`?status=draft,open`, `?cancelled=1`) est la source de vérité, la
 * page les appelle pour lire la sélection, l'écrire et décider de ce qui part au serveur. Le
 * serveur accepte déjà une liste de statuts séparés par des virgules ; rien n'y change.
 */
import type { SupplierInvoiceStatus } from './supplier-invoices.types';

/** Les statuts, dans l'ordre canonique (affichage des cases et écriture de l'adresse). Une seule définition. */
export const STATUSES: readonly SupplierInvoiceStatus[] = ['draft', 'open', 'paid', 'cancelled'];

/** La sélection d'ouverture : tout, sauf les annulées. */
export const DEFAULT_SELECTION: readonly SupplierInvoiceStatus[] = ['draft', 'open', 'paid'];

/** Remet une sélection dans l'ordre canonique, sans doublon. */
function canonical(selection: readonly SupplierInvoiceStatus[]): SupplierInvoiceStatus[] {
	return STATUSES.filter((s) => selection.includes(s));
}

/**
 * Lit la sélection de l'adresse. `status` : valeurs de l'API séparées par des virgules (blancs
 * ignorés, doublons fondus, inconnues écartées, la casse compte) ; sans valeur valable, il compte
 * comme absent. Alors `cancelled=1` donne les quatre statuts, sinon le défaut. `status` l'emporte
 * sur `cancelled`.
 */
export function parseStatusFilter(
	statusParam: string | null,
	cancelledParam: string | null,
): SupplierInvoiceStatus[] {
	const valid = (statusParam ?? '')
		.split(',')
		.map((v) => v.trim())
		.filter((v): v is SupplierInvoiceStatus => (STATUSES as readonly string[]).includes(v));
	if (valid.length > 0) return canonical(valid);
	return cancelledParam === '1' ? [...STATUSES] : [...DEFAULT_SELECTION];
}

/** La sélection de départ ne s'écrit pas : `null` (adresse nue) ; sinon la liste canonique jointe par des virgules. */
export function statusFilterParam(selection: readonly SupplierInvoiceStatus[]): string | null {
	return isDefaultSelection(selection) ? null : canonical(selection).join(',');
}

/** Les statuts à envoyer au serveur : aucun quand les quatre sont cochés (toutes les factures). */
export function statusesToRequest(
	selection: readonly SupplierInvoiceStatus[],
): SupplierInvoiceStatus[] | undefined {
	return isEverySelection(selection) ? undefined : canonical(selection);
}

/** Bascule un statut ; la dernière case cochée ne se décoche pas (une sélection vide ne dit rien). */
export function toggleStatus(
	selection: readonly SupplierInvoiceStatus[],
	status: SupplierInvoiceStatus,
): SupplierInvoiceStatus[] {
	if (!selection.includes(status)) return canonical([...selection, status]);
	if (selection.length <= 1) return canonical(selection);
	return canonical(selection.filter((s) => s !== status));
}

/** Vrai pour le défaut (Brouillon, Validée, Payée), quel que soit l'ordre reçu. */
export function isDefaultSelection(selection: readonly SupplierInvoiceStatus[]): boolean {
	const c = canonical(selection);
	return c.length === DEFAULT_SELECTION.length && c.every((s, i) => s === DEFAULT_SELECTION[i]);
}

/** Vrai quand les quatre statuts sont cochés. */
export function isEverySelection(selection: readonly SupplierInvoiceStatus[]): boolean {
	return canonical(selection).length === STATUSES.length;
}

/** Vrai quand une seule case reste cochée (elle est alors désactivée). */
export function isLastChecked(selection: readonly SupplierInvoiceStatus[]): boolean {
	return canonical(selection).length === 1;
}
