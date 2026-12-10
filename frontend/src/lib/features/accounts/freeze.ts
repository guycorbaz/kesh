/**
 * Story 88-1a (AC-9) — le gel de compte à l'écran du plan comptable : les marques
 * de la liste, les droits des deux actions, les bornes des champs de date et les corps
 * envoyés. Fonctions pures ; le refus qui fait autorité reste celui du serveur.
 */
import { dayAfter, dayBefore } from '$lib/shared/utils/local-date';
import type {
	AccountResponse,
	FreezeAccountRequest,
	UnfreezeAccountRequest,
} from './accounts.types';

/** Une marque de gel : le niveau et la borne (`AAAA-MM-JJ`). */
export interface FreezeMark {
	kind: 'full' | 'amounts';
	through: string;
}

/** Les marques d'un compte, gel complet d'abord ; aucune pour un compte non gelé. */
export function freezeMarks(account: AccountResponse): FreezeMark[] {
	const marks: FreezeMark[] = [];
	if (account.frozenFullThrough) marks.push({ kind: 'full', through: account.frozenFullThrough });
	if (account.frozenAmountsThrough) {
		marks.push({ kind: 'amounts', through: account.frozenAmountsThrough });
	}
	return marks;
}

/** *Geler…* : Administrateur et Comptable, compte imputable (C-1a-1). */
export function canFreeze(role: string | undefined, account: AccountResponse): boolean {
	return (role === 'Admin' || role === 'Comptable') && account.postable;
}

/** *Lever le gel…* : Administrateur seul, compte qui porte au moins une borne. */
export function canUnfreeze(role: string | undefined, account: AccountResponse): boolean {
	return role === 'Admin' && freezeMarks(account).length > 0;
}

/** Les bornes d'un champ de la pose. */
export interface FreezeFieldBounds {
	/** Le lendemain de la borne courante ; absent sans borne. */
	min: string | undefined;
	/** La veille du jour de Zurich : la borne doit être strictement passée. */
	max: string;
	/** Plus rien à avancer (`min` au-delà de `max`). */
	disabled: boolean;
}

/** Les bornes d'un champ de date de la pose, depuis la borne courante et le jour de Zurich. */
export function freezeFieldBounds(current: string | undefined, today: string): FreezeFieldBounds {
	const min = current ? dayAfter(current) : undefined;
	const max = dayBefore(today);
	return { min, max, disabled: min !== undefined && min > max };
}

/**
 * La date saisie est-elle hors de ses limites `[min, max]` (comparaison de chaînes
 * `AAAA-MM-JJ`) ? Un champ vide n'est jamais hors limites : « rien saisi » se juge ailleurs.
 */
export function dateOutOfRange(
	value: string,
	min: string | undefined,
	max: string | undefined,
): boolean {
	if (value === '') return false;
	if (min !== undefined && value < min) return true;
	if (max !== undefined && value > max) return true;
	return false;
}

/** La saisie du dialogue de pose : `''` = champ laissé vide. */
export interface FreezeForm {
	fullThrough: string;
	amountsThrough: string;
}

/** Le corps de la pose : seuls les champs saisis. */
export function buildFreezeRequest(form: FreezeForm): FreezeAccountRequest {
	const req: FreezeAccountRequest = {};
	if (form.fullThrough) req.fullThrough = form.fullThrough;
	if (form.amountsThrough) req.amountsThrough = form.amountsThrough;
	return req;
}

/** Le choix pour une borne à la levée. */
export interface UnfreezeChoice {
	mode: 'keep' | 'moveBack' | 'remove';
	/** La nouvelle borne, pour `moveBack`. */
	date: string;
}

/** Le champ d'un choix : `undefined` = garder (absent du corps), `null` = retirer. */
function unfreezeField(choice: UnfreezeChoice): string | null | undefined {
	if (choice.mode === 'remove') return null;
	if (choice.mode === 'moveBack') return choice.date;
	return undefined;
}

/** Le corps de la levée : garder = absent, retirer = `null`, reculer = la date. */
export function buildUnfreezeRequest(
	full: UnfreezeChoice,
	amounts: UnfreezeChoice,
	motif: string,
): UnfreezeAccountRequest {
	const req: UnfreezeAccountRequest = { motif: motif.trim() };
	const f = unfreezeField(full);
	const a = unfreezeField(amounts);
	if (f !== undefined) req.fullThrough = f;
	if (a !== undefined) req.amountsThrough = a;
	return req;
}

/** Un choix de levée est-il complet (une date pour reculer) ? */
export function unfreezeChoiceReady(choice: UnfreezeChoice): boolean {
	return choice.mode !== 'moveBack' || choice.date !== '';
}

/**
 * La date la plus tardive d'un recul : la veille de la borne courante, et au plus tard
 * la veille du jour de Zurich.
 */
export function moveBackMax(current: string, today: string): string {
	const veilleBorne = dayBefore(current);
	const veilleJour = dayBefore(today);
	return veilleBorne < veilleJour ? veilleBorne : veilleJour;
}
