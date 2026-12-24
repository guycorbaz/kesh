/**
 * Story 84-4b (AC-1, AC-8, AC-10, AC-16) — les règles pures de la correction d'un décompte déposé, à
 * l'écran :
 *
 * - `periodCorrectionActions` : quels gestes de correction le panneau offre (Rouvrir, Préparer le
 *   rectificatif, déposer le rectificatif, la phrase « un administrateur doit le rouvrir ») selon le
 *   statut de la période, la version courante et le rôle ;
 * - `correctionRefusalAction` : l'**action** qui suit un refus du serveur (le message, lui, reste
 *   celui du serveur : `errorMessageOf`) ;
 * - `formatSignedAmount` : un écart signé, écrit sur la chaîne décimale (aucun `Number`).
 *
 * Le serveur reste juge : ces règles décident de ce qui est **offert**, jamais de ce qui est permis.
 * Les gestes du Comptable passent par `canWriteVatReturns` (seule condition d'écriture du dossier) ;
 * seul *Rouvrir* exige en plus le rôle d'Administrateur.
 */

import { isApiError } from '$lib/shared/utils/api-error';
import { formatReportAmount } from '$lib/features/reports/reports.api';
import { canWriteVatReturns } from './vat-returns-access';
import type { VatPeriodFiling, VatReturnSummary } from './vat-returns.types';

/** Les gestes de correction qu'offre le panneau d'une période. */
export interface PeriodCorrectionActions {
	/** *Rouvrir…* (Administrateur, version déposée initiale ou rectificative). */
	reopen: boolean;
	/** *Préparer le rectificatif* (période rouverte sans brouillon). */
	prepareCorrection: boolean;
	/** Le brouillon rectificatif se dépose (période rouverte avec brouillon). */
	fileCorrection: boolean;
	/** La phrase « un administrateur doit le rouvrir » (Comptable, version déposée). */
	askAdmin: boolean;
	/** État incohérent (version courante introuvable) : aucun geste, bouton *Relire*. */
	reload: boolean;
}

const AUCUN: PeriodCorrectionActions = {
	reopen: false,
	prepareCorrection: false,
	fileCorrection: false,
	askAdmin: false,
	reload: false,
};

/** Genres d'une version qui se rouvrent (une concordance `annual` ne se rouvre jamais, C-0-12). */
const GENRES_ROUVRABLES = new Set(['initial', 'correction']);

/**
 * Les gestes offerts pour une période. `filing` est `periods[].filing` ; `current` l'entrée de
 * `returns[]` d'identifiant `filing.currentReturnId` (`null` si elle est introuvable ou s'il n'y en
 * a pas) ; `role` celui de la session.
 */
export function periodCorrectionActions(
	filing: VatPeriodFiling,
	current: Pick<VatReturnSummary, 'kind'> | null,
	role: string | null | undefined,
): PeriodCorrectionActions {
	const statut = filing.status;
	if (statut !== 'filed' && statut !== 'reopened') return AUCUN;
	if (current === null) return filing.currentReturnId !== null ? { ...AUCUN, reload: true } : AUCUN;
	const ecrit = canWriteVatReturns(role);
	if (statut === 'filed') {
		if (!GENRES_ROUVRABLES.has(current.kind)) return AUCUN;
		if (role === 'Admin') return { ...AUCUN, reopen: true };
		return ecrit ? { ...AUCUN, askAdmin: true } : AUCUN;
	}
	if (!ecrit) return AUCUN;
	return filing.draftId === null ? { ...AUCUN, prepareCorrection: true } : { ...AUCUN, fileCorrection: true };
}

/** L'action qui suit un refus (AC-10) ; `null` : le message du serveur seul. */
export type CorrectionRefusalAction =
	| { kind: 'open-current' }
	| { kind: 'reload'; closeDialog: boolean }
	| { kind: 'show-draft'; draftId: number }
	| { kind: 'conflict' }
	| { kind: 'reload-user' }
	| { kind: 'not-found' };

/** L'entier positif d'un champ de `details`, sinon `null`. */
function identifiant(v: unknown): number | null {
	return typeof v === 'number' && Number.isSafeInteger(v) && v > 0 ? v : null;
}

/**
 * L'action de l'écran après un refus de la réouverture, de la création du rectificatif ou de son
 * dépôt. Une raison absente du tableau de l'AC-10 rend `null` (jamais d'exception) ; le libellé de
 * la raison n'est jamais recopié : seul le message du serveur dit pourquoi.
 */
export function correctionRefusalAction(err: unknown): CorrectionRefusalAction | null {
	if (!isApiError(err)) return null;
	const details = (err.details ?? {}) as Record<string, unknown>;
	if (err.status === 403) return { kind: 'reload-user' };
	if (err.status === 404 && err.code === 'VAT_RETURN_NOT_FOUND') return { kind: 'not-found' };
	switch (err.code) {
		case 'VAT_RETURN_NOT_REOPENABLE':
			switch (details.reason) {
				case 'superseded':
					return { kind: 'open-current' };
				case 'already_reopened':
					return { kind: 'reload', closeDialog: true };
				case 'not_filed':
					return { kind: 'reload', closeDialog: false };
				default:
					// `annual_not_correctable` (défense : le bouton n'est jamais offert) et toute raison
					// inconnue : le message du serveur seul.
					return null;
			}
		case 'VAT_RETURN_DRAFT_EXISTS': {
			const draftId = identifiant(details.existingId);
			return draftId !== null ? { kind: 'show-draft', draftId } : { kind: 'reload', closeDialog: true };
		}
		case 'VAT_RETURN_NOT_CORRECTABLE':
			return details.reason === 'not_reopened' ? { kind: 'reload', closeDialog: true } : null;
		case 'VAT_RETURN_ALREADY_FILED':
			return { kind: 'reload', closeDialog: true };
		case 'OPTIMISTIC_LOCK_CONFLICT':
			return { kind: 'conflict' };
		default:
			return null;
	}
}

/** Vrai pour une chaîne décimale nulle (`0`, `-0.00`). */
function estNul(v: string): boolean {
	return /^[-+]?0*(?:\.0*)?$/.test(v) && /\d/.test(v);
}

/**
 * Un écart signé en forme suisse : `+` explicite pour un écart positif, le `-` du formateur pour un
 * négatif, aucun signe pour un écart nul. Travaille sur la chaîne (`formatReportAmount`, big.js) :
 * aucune perte au-delà de quinze chiffres.
 */
export function formatSignedAmount(amount: string): string {
	const brut = amount.trim();
	if (estNul(brut)) return formatReportAmount(brut.replace(/^[-+]/, ''));
	if (brut.startsWith('-')) return formatReportAmount(brut);
	return `+${formatReportAmount(brut.replace(/^\+/, ''))}`;
}

/** Vrai si l'écart (chaîne décimale) n'est pas nul. */
export function isNonZeroDelta(amount: string): boolean {
	return !estNul(amount.trim());
}
