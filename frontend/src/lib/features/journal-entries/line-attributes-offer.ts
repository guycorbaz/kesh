/**
 * Story 82-2b (AC-1, C-82-2-20, C-82-2-21, C-82-2-26) — **le** prédicat « bouton offert » de
 * *Modifier les attributs* sur la fiche d'une écriture, partagé par le bouton et
 * `editPermissionNotice` (C-82-2-31) : une seule règle.
 *
 * Le bouton s'offre quand le `PUT` ne couvre pas le besoin (`modifiable` faux, ou montants
 * gelés), qu'au moins un champ du dialogue serait modifiable, et que l'écriture n'est pas une
 * réévaluation. ⚠️ **L'écran conseille, le serveur tranche** : un bouton offert à tort mène à
 * un refus du serveur, affiché dans le dialogue.
 *
 * - `vatAttributes` ne compte que si le dialogue montrerait des cellules de TVA
 *   (`showVatCodeField` de 81-5a, statut de la **date de l'écriture**) ;
 * - `otherAttributes` (libellé, projets) ne compte que sans garde de propriété ;
 * - `needsAcknowledgement` compte comme modifiable pour tout rôle d'écriture (un Comptable
 *   ouvre un dialogue informatif, C-82-2-24).
 *
 * Sans texte ni appel : fonctions pures.
 */

import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import { showVatCodeField, type VatRegistrationState } from '$lib/features/vat-codes/vat-code-visibility';
import type { JournalEntryDetailResponse, ModificationBlocker } from './journal-entries.types';

/** Ce que le prédicat lit de l'écriture (le détail du `GET /journal-entries/{id}`). */
export type LineAttributesEntry = Pick<
	JournalEntryDetailResponse,
	'modifiable' | 'modificationBlockedBy' | 'reversalBlockedBy' | 'editPermission' | 'lines' | 'vatSettlementCancelledOf'
>;

export interface LineAttributesOfferInput {
	entry: LineAttributesEntry;
	/** Le rôle de l'utilisateur (`authState.currentUser?.role`). */
	role: string | null | undefined;
	/** Les codes de la société (liste de la fiche) : seul `active` est lu. */
	vatCodes: readonly Pick<VatCodeResponse, 'active'>[];
	/** L'inscription à la date de l'écriture, telle que `showVatCodeField` la lit. */
	registration: VatRegistrationState;
}

/** Les motifs de modification qui sont une garde de propriété (libellé et projet gardés). */
const OWNERSHIP_BLOCKERS: ReadonlySet<ModificationBlocker> = new Set<ModificationBlocker>([
	'OWNED_BY_INVOICE',
	'OWNED_BY_CREDIT_NOTE',
	'OWNED_BY_SUPPLIER_INVOICE',
	'OWNED_BY_SETTLEMENT',
	// Story tva4b-6 (AC-10) — l'écriture de décompte d'un décompte de TVA.
	'OWNED_BY_VAT_RETURN',
	'IS_A_REVERSAL',
	'ALREADY_REVERSED',
	'MATCHED_BANK_TRANSACTION',
	'DETACHED_SUPPLIER_SETTLEMENT'
]);

/**
 * Vrai si l'écriture porte une garde de propriété (pièce, contre-passation, transaction
 * rapprochée, règlement détaché) : son libellé et ses projets ne se changent pas par le geste.
 *
 * `modificationBlockedBy` ne porte que le **premier** motif (un exercice clos tait la pièce) :
 * la garde se lit donc aussi sur `reversalBlockedBy`, calculé sans les gels, où tout motif
 * autre que `ACCOUNT_ARCHIVED` est une garde de propriété (`modification_guard`,
 * `kesh-db`). Limite écrite (C-82-2-20) : un règlement détaché d'une période close n'est pas
 * reconnu ici ; le serveur le refuse.
 */
export function hasOwnershipGuard(entry: Pick<LineAttributesEntry, 'modificationBlockedBy' | 'reversalBlockedBy'>): boolean {
	if (entry.reversalBlockedBy !== null && entry.reversalBlockedBy !== 'ACCOUNT_ARCHIVED') return true;
	return entry.modificationBlockedBy !== null && OWNERSHIP_BLOCKERS.has(entry.modificationBlockedBy);
}

/**
 * Story tva4b-6 (AC-10, C-6-22) — vrai pour l'écriture de décompte d'un décompte de TVA (motif
 * `OWNED_BY_VAT_RETURN`) : jamais de bouton. Son libellé et ses projets sont gardés (garde de
 * propriété) et le serveur refuse aussi tout attribut de TVA (`409 OWNED_BY_VAT_RETURN`,
 * `line_attributes.rs`, rang 5 bis) : aucun champ du dialogue ne serait modifiable. Revue de
 * code P1 (M1) : la **paire** d'une comptabilisation annulée (l'écriture annulée et sa
 * contre-passation), que le serveur refuse de même (même rang), est nommée par le détail
 * (`vatSettlementCancelledOf`) et n'offre pas davantage le bouton ; ses motifs
 * `ALREADY_REVERSED` / `IS_A_REVERSAL` gardent déjà libellé et projets.
 */
export function isVatSettlementEntry(
	entry: Pick<LineAttributesEntry, 'modificationBlockedBy' | 'reversalBlockedBy' | 'vatSettlementCancelledOf'>
): boolean {
	return (
		entry.modificationBlockedBy === 'OWNED_BY_VAT_RETURN' ||
		entry.reversalBlockedBy === 'OWNED_BY_VAT_RETURN' ||
		(entry.vatSettlementCancelledOf ?? null) !== null
	);
}

/**
 * Story 87-3b (revue P1, L-1) — vrai pour une écriture de transition TVA ou sa contre-passation
 * (`VAT_TRANSITION_ENTRY`, 87-3a D-18) : ses codes TVA ne se changent pas (le serveur le refuse,
 * `line_attributes.rs`, rang 5 bis) ; libellé et projets restent permis. ⚠️ `modificationBlockedBy`
 * ne porte que le premier motif : un exercice clos le masque (le serveur refuse alors de même).
 */
export function isVatTransitionEntry(entry: Pick<LineAttributesEntry, 'modificationBlockedBy'>): boolean {
	return entry.modificationBlockedBy === 'VAT_TRANSITION_ENTRY';
}

/** Vrai pour une réévaluation reconnue (motif `ENTRY_IS_FX_REVALUATION`) : jamais de bouton. */
export function isRevaluation(entry: Pick<LineAttributesEntry, 'modificationBlockedBy'>): boolean {
	return entry.modificationBlockedBy === 'ENTRY_IS_FX_REVALUATION';
}

/** Vrai pour un rôle d'écriture (Administrateur, Comptable). */
function canWrite(role: string | null | undefined): boolean {
	return role === 'Admin' || role === 'Comptable';
}

/** Vrai si l'une des lignes porte un code TVA. */
export function entryCarriesCode(entry: Pick<LineAttributesEntry, 'lines'>): boolean {
	return entry.lines.some((l) => l.vat !== undefined);
}

/** La partie du prédicat qui ne dépend pas du statut : `null` si le bouton est exclu d'emblée. */
function preliminary(i: Omit<LineAttributesOfferInput, 'registration'>): { vatOpen: boolean; otherEditable: boolean } | null {
	const { entry } = i;
	const permission = entry.editPermission;
	if (!canWrite(i.role) || !permission || isRevaluation(entry) || isVatSettlementEntry(entry)) return null;
	// Le `PUT` couvre le besoin : le formulaire existant est le seul chemin.
	if (entry.modifiable && permission.amounts.verdict === 'allowed') return null;
	return {
		vatOpen: permission.vatAttributes.verdict !== 'refused' && !isVatTransitionEntry(entry),
		otherEditable: permission.otherAttributes.verdict !== 'refused' && !hasOwnershipGuard(entry)
	};
}

/** Vrai si *Modifier les attributs* s'offre sur la fiche (voir l'en-tête du module). */
export function lineAttributesOffered(i: LineAttributesOfferInput): boolean {
	const p = preliminary(i);
	if (p === null) return false;
	if (p.otherEditable) return true;
	return (
		p.vatOpen &&
		showVatCodeField({
			carriesCode: entryCarriesCode(i.entry),
			hasActiveCode: i.vatCodes.some((c) => c.active),
			registration: i.registration
		})
	);
}

/**
 * Vrai si la décision dépend du statut TVA de la date : aucune ligne codée, un code actif,
 * TVA non refusée, et libellé ou projet ne suffisant pas à offrir le bouton. La fiche ne lit
 * `getVatStatus(entry.entryDate)` que dans ce cas.
 */
export function lineAttributesNeedsVatStatus(i: Omit<LineAttributesOfferInput, 'registration'>): boolean {
	const p = preliminary(i);
	if (p === null || p.otherEditable || !p.vatOpen) return false;
	return !entryCarriesCode(i.entry) && i.vatCodes.some((c) => c.active);
}
