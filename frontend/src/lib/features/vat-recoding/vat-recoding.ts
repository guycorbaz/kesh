/**
 * Story 82-3c — fonctions pures de l'écran « Recoder la TVA des écritures ».
 *
 * L'écran n'ajoute **aucune règle** : verdicts, propositions, groupes et contrôles viennent
 * du serveur (82-3b), qui rejuge tout à l'application. Il ne calcule ici que :
 *
 * - l'**état d'affichage** d'une écriture (`etatEcriture`, seule source de la désactivation) ;
 * - le **code effectif** d'une ligne, selon le choix à trois états (`codeEffectif`) ;
 * - le **corps** envoyé et son découpage en lots (`corpsApplication`, `decouperEnLots`) ;
 * - les **phrases** de ce que le serveur rend en codes : trois tables closes (`motifRefus`,
 *   `raisonSansProposition`, `remedeGel`), l'adaptateur des gels du lot (`causeDeRefus`) et
 *   la note d'aperçu (`avertissementApercu`).
 *
 * ⚠️ **Forme imposée par les gardes i18n** (patron de `vat-settings-labels.ts` et de
 * `vat-entry-warnings.ts`) : chaque table est un seul objet littéral, une entrée par ligne,
 * `[suffixe de clé, repli français]`, résolue par **un seul** site de gabarit, et exportée
 * pour la garde de cardinalité de `i18n-keys.test.ts`.
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { freezeCauseLabel } from '$lib/features/journal-entries/edit-permission-messages';
import { formatSwissAmount } from '$lib/features/journal-entries/balance';
import { vatWarningText } from '$lib/features/journal-entries/vat-entry-warnings';
import { VAT_LINE_REFUSAL_CODES } from '$lib/features/journal-entries/vat-refusals';
import type { FreezeCause, VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
import {
	MAX_ECRITURES_PAR_LOT,
	MAX_LIGNES_PAR_LOT,
	type CorpsApplication,
	type EcritureAEnvoyer,
	type EcritureJugee,
	type EcritureRecodage,
	type LigneRecodage,
	type RaisonSansProposition,
} from './vat-recoding.types';

// ---------------------------------------------------------------------------
// Choix et état d'une écriture
// ---------------------------------------------------------------------------

/** Rôle d'un utilisateur de l'écran (session web ; la Consultation n'y entre pas). */
export type RoleRecodage = 'Admin' | 'Comptable';

/**
 * Le choix tenu par l'écran : `ligne → identifiant | null`. Une ligne **absente** de la table
 * n'a « aucun choix » (le code effectif est la proposition) ; `null` est « Aucune » choisie.
 * Les deux ne se confondent jamais (C-82-3c-16).
 */
export type Choix = ReadonlyMap<number, number | null>;

/** Ce qu'il faut d'une ligne pour son code effectif. */
export interface LigneProposee {
	lineId: number;
	proposal?: { vatCodeId: number | null } | null;
}

/** Le code proposé d'une ligne, `null` sans proposition. */
function propose(ligne: LigneProposee): number | null {
	return ligne.proposal?.vatCodeId ?? null;
}

/** Le code effectif d'une ligne : son choix s'il existe (`null` compris), sinon la proposition. */
export function codeEffectif(ligne: LigneProposee, choix?: Choix): number | null {
	if (choix?.has(ligne.lineId)) return choix.get(ligne.lineId) ?? null;
	return propose(ligne);
}

/** Vrai si un code d'une de ces lignes a été changé au sélecteur (« Aucune » comprise). */
export function codeChange(lignes: readonly LigneProposee[], choix: Choix): boolean {
	return lignes.some((l) => choix.has(l.lineId) && (choix.get(l.lineId) ?? null) !== propose(l));
}

/** L'état d'affichage d'une écriture (précédence de l'AC-3). */
export type EtatAffichage = 'refused' | 'checkRefused' | 'needsAcknowledgement' | 'allowed';

/** L'état d'une écriture : ce qu'elle montre, si elle se sélectionne, si elle exige l'accusé. */
export interface EtatEcriture {
	etat: EtatAffichage;
	selectionnable: boolean;
	/** L'aperçu annonce un verrou de période (`needsAcknowledgement`). */
	accuse: boolean;
}

/**
 * L'état d'une écriture — **seule source** de la désactivation de ses cases et sélecteurs.
 * Précédence : réévaluation ou gel refusé, puis refus à blanc, puis verrou, puis permis.
 *
 * `choix` est facultatif : **absent, un refus à blanc ne se libère jamais** (82-4b). Présent,
 * le refus se libère dès qu'un code de l'écriture a été changé — `entry.lines` porte alors
 * les propositions à comparer (C-82-3c-17 ; `EcritureJugee` reste sans `proposal`). Un refus
 * à blanc libéré reste soumis au verrou : un Comptable n'y recode pas.
 */
export function etatEcriture(
	entry: EcritureJugee & { lines?: readonly LigneProposee[] },
	role: RoleRecodage,
	choix?: Choix,
): EtatEcriture {
	const verdict = entry.vatAttributes.verdict;
	const accuse = verdict === 'needsAcknowledgement';
	const verrouPermis = !accuse || role === 'Admin';
	if (entry.fxRevaluation || verdict === 'refused') {
		return { etat: 'refused', selectionnable: false, accuse: false };
	}
	if (entry.check.refusal) {
		const libere = choix !== undefined && codeChange(entry.lines ?? [], choix);
		return { etat: 'checkRefused', selectionnable: libere && verrouPermis, accuse };
	}
	if (accuse) return { etat: 'needsAcknowledgement', selectionnable: verrouPermis, accuse };
	return { etat: 'allowed', selectionnable: true, accuse: false };
}

// ---------------------------------------------------------------------------
// Raisons d'écriture
// ---------------------------------------------------------------------------

/** Les raisons qui valent pour toute l'écriture (82-3b : aucune de ses lignes n'est proposée). */
const RAISONS_D_ECRITURE: ReadonlySet<string> = new Set([
	'RECEIVED_MODE',
	'NET_RATE_VAT_LINE',
	'VAT_LINE_TO_PAIR',
	'ENTRY_PARTLY_CODED',
]);

/** Les raisons d'écriture qui n'offrent aucun sélecteur (l'application les refuserait). */
const SANS_SELECTEUR: ReadonlySet<string> = new Set(['RECEIVED_MODE', 'NET_RATE_VAT_LINE']);

/** La raison sans proposition d'une ligne, ou `null`. */
export function raisonDeLigne(l: LigneRecodage): string | null {
	const p = l.proposal;
	return p && p.vatCodeId === null ? p.reason : null;
}

/** La raison d'écriture (dite une fois), lue sur la première candidate qui la porte ; `null` sinon. */
export function raisonDEcriture(e: { lines: readonly LigneRecodage[] }): RaisonSansProposition | null {
	for (const l of e.lines) {
		const r = l.candidate ? raisonDeLigne(l) : null;
		if (r !== null && RAISONS_D_ECRITURE.has(r)) return r as RaisonSansProposition;
	}
	return null;
}

/** Vrai si l'écriture n'offre aucun sélecteur ni case (`RECEIVED_MODE`, `NET_RATE_VAT_LINE`). */
export function sansSelecteur(e: { lines: readonly LigneRecodage[] }): boolean {
	const r = raisonDEcriture(e);
	return r !== null && SANS_SELECTEUR.has(r);
}

/** Vrai si la ligne d'une écriture porte un sélecteur (candidate, écriture recodable ici). */
export function aUnSelecteur(e: { lines: readonly LigneRecodage[] }, l: LigneRecodage): boolean {
	return l.candidate && !sansSelecteur(e);
}

/**
 * Vrai si la case d'une ligne est activable : écriture sélectionnable, ligne à sélecteur,
 * codes de sa date prêts (`codesPrets`) et **code effectif non `null`** (AC-3).
 */
export function caseActivable(
	e: EcritureRecodage,
	l: LigneRecodage,
	etat: EtatEcriture,
	choix: Choix,
	codesPrets: boolean,
): boolean {
	return etat.selectionnable && aUnSelecteur(e, l) && codesPrets && codeEffectif(l, choix) !== null;
}

/** L'écriture partenaire d'une paire contre-passée (une paire, jamais une chaîne). */
export function partenaireDe(e: EcritureJugee): number | null {
	return e.reversedByEntryId ?? e.reversesEntryId ?? null;
}

/**
 * Les lignes de la partenaire à cocher quand une ligne de `e` est cochée (C-82-3c-10) : ses
 * lignes dont la case est activable, si elle est sur la page et sélectionnable ; `[]` sinon.
 */
export function lignesAPropager(
	e: EcritureRecodage,
	page: readonly EcritureRecodage[],
	role: RoleRecodage,
	choix: Choix,
	codesPrets: (date: string) => boolean,
): number[] {
	const id = partenaireDe(e);
	const autre = id === null ? undefined : page.find((x) => x.entryId === id);
	if (!autre) return [];
	const etat = etatEcriture(autre, role, choix);
	const prets = codesPrets(autre.entryDate);
	return autre.lines.filter((l) => caseActivable(autre, l, etat, choix, prets)).map((l) => l.lineId);
}

// ---------------------------------------------------------------------------
// Sélection et envoi
// ---------------------------------------------------------------------------

/** La sélection d'une page : les lignes cochées et le choix. */
export interface Selection {
	coches: ReadonlySet<number>;
	choix: Choix;
}

/** Les lignes d'une écriture qui partiraient : cochées, à code effectif non `null`. */
function lignesEnvoyees(e: EcritureRecodage, s: Selection): { lineId: number; vatCodeId: number }[] {
	const out: { lineId: number; vatCodeId: number }[] = [];
	for (const l of e.lines) {
		if (!l.candidate || !s.coches.has(l.lineId)) continue;
		const code = codeEffectif(l, s.choix);
		if (code !== null) out.push({ lineId: l.lineId, vatCodeId: code });
	}
	return out;
}

/** Le compteur de sélection : N lignes de M écritures, dont K à avertissement (C-82-3c-11). */
export function compteurDeSelection(
	s: Selection,
	entries: readonly EcritureRecodage[],
): { lignes: number; ecritures: number; avecAvertissement: number } {
	let lignes = 0;
	let ecritures = 0;
	let avecAvertissement = 0;
	for (const e of entries) {
		const n = lignesEnvoyees(e, s).length;
		if (n === 0) continue;
		lignes += n;
		ecritures += 1;
		if ((e.check.warnings?.length ?? 0) > 0) avecAvertissement += 1;
	}
	return { lignes, ecritures, avecAvertissement };
}

/** Options de `decouperEnLots`. */
export interface OptionsDeDecoupage<E> {
	/** Clé de l'élément (écriture, groupe…). */
	cle: (e: E) => string | number;
	/** Lignes comptées par l'élément pour la borne. */
	nbLignes: (e: E) => number;
	/** Clé de l'élément à garder dans le même lot, l'un derrière l'autre ; `null` sans partenaire. */
	partenaire: (e: E) => string | number | null;
	/** Éléments au plus par lot (défaut : `MAX_ECRITURES_PAR_LOT`). */
	maxElements?: number;
	/** Lignes au plus par lot (défaut : `MAX_LIGNES_PAR_LOT`). */
	maxLignes?: number;
}

/**
 * Découpe des éléments en lots bornés, **générique sur l'élément** (réemployé par 82-4b), en
 * gardant un élément et son partenaire dans le même lot, l'un derrière l'autre. L'ordre est
 * celui des éléments ; une paire prend la place de son premier élément.
 */
export function decouperEnLots<E>(elements: readonly E[], o: OptionsDeDecoupage<E>): E[][] {
	const maxE = o.maxElements ?? MAX_ECRITURES_PAR_LOT;
	const maxL = o.maxLignes ?? MAX_LIGNES_PAR_LOT;
	const parCle = new Map<string | number, E>();
	for (const e of elements) parCle.set(o.cle(e), e);
	const places = new Set<string | number>();
	const groupes: E[][] = [];
	for (const e of elements) {
		const k = o.cle(e);
		if (places.has(k)) continue;
		places.add(k);
		const g = [e];
		const p = o.partenaire(e);
		const autre = p === null ? undefined : parCle.get(p);
		if (autre !== undefined && p !== null && !places.has(p)) {
			places.add(p);
			g.push(autre);
		}
		groupes.push(g);
	}
	const lots: E[][] = [];
	let courant: E[] = [];
	let lignes = 0;
	for (const g of groupes) {
		const n = g.reduce((s, e) => s + o.nbLignes(e), 0);
		if (courant.length > 0 && (courant.length + g.length > maxE || lignes + n > maxL)) {
			lots.push(courant);
			courant = [];
			lignes = 0;
		}
		courant.push(...g);
		lignes += n;
	}
	if (courant.length > 0) lots.push(courant);
	return lots;
}

/**
 * Le corps de l'application, en lots : par écriture de la page, `entryId`, la `version` **de
 * l'aperçu** et ses lignes cochées avec leur code effectif ; une écriture sans ligne n'est pas
 * envoyée ; une écriture et sa contre-passation cochées partent dans le même lot.
 */
export function corpsApplication(
	selection: Selection,
	entries: readonly EcritureRecodage[],
	acknowledge = false,
): CorpsApplication[] {
	const aEnvoyer: (EcritureAEnvoyer & { partenaire: number | null })[] = [];
	for (const e of entries) {
		const lines = lignesEnvoyees(e, selection);
		if (lines.length > 0) aEnvoyer.push({ entryId: e.entryId, version: e.version, lines, partenaire: partenaireDe(e) });
	}
	return decouperEnLots(aEnvoyer, {
		cle: (x) => x.entryId,
		nbLignes: (x) => x.lines.length,
		partenaire: (x) => x.partenaire,
	}).map((lot) => ({
		entries: lot.map(({ entryId, version, lines }) => ({ entryId, version, lines })),
		acknowledgeClosedPeriods: acknowledge,
	}));
}

// ---------------------------------------------------------------------------
// Motifs de refus (failed[] et check.refusal)
// ---------------------------------------------------------------------------

/**
 * Motif → `[suffixe de clé, repli français]`. Les clés sont les `errorCode` de l'ensemble clos
 * de 82-3b, plus deux variantes (`…_YEAR_NOT_SET`, `…_NO_YEAR`) choisies par `motifRefus`.
 */
export const VAT_RECODING_REFUSAL_LABELS: Record<string, [string, string]> = {
	NOT_FOUND: ['not-found', 'L’écriture n’existe plus : rechargez la page.'],
	OPTIMISTIC_LOCK_CONFLICT: ['optimistic-lock-conflict', 'L’écriture a changé depuis l’affichage : rechargez la page.'],
	FISCAL_YEAR_CLOSED: ['fiscal-year-closed', 'L’exercice de cette écriture est clôturé.'],
	LATER_FISCAL_YEAR_CLOSED: ['later-fiscal-year-closed', 'Un exercice postérieur clôturé reprend cette écriture.'],
	ACCOUNT_FROZEN: ['account-frozen', 'Un compte de l’écriture est gelé.'],
	ENTRY_IS_FX_REVALUATION: ['fx-revaluation', 'Une écriture de réévaluation de change ne se recode pas.'],
	OWNED_BY_VAT_RETURN: ['owned-by-vat-return', 'Cette écriture appartient à un décompte de TVA : elle ne se recode pas.'],
	LINE_ATTRIBUTES_CLOSED_PERIOD: ['closed-period', 'La période est verrouillée : un Administrateur doit confirmer le recodage.'],
	LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY: ['closed-period-admin-only', 'Seul un Administrateur peut recoder une écriture d’une période verrouillée.'],
	LINE_ATTRIBUTES_UNKNOWN_LINE: ['unknown-line', 'Une ligne n’appartient plus à l’écriture : rechargez la page.'],
	VAT_CODE_NOT_FOUND: ['code-not-found', 'Ligne { $line } : code TVA inconnu dans la société.'],
	VAT_CODE_INACTIVE: ['code-inactive', 'Ligne { $line } : ce code TVA est désactivé.'],
	VAT_CODE_NOT_REGISTERED: ['code-not-registered', 'Ligne { $line } : la société n’est pas inscrite à la TVA à cette date.'],
	VAT_CODE_NOT_REGISTERED_YEAR_NOT_SET: ['code-not-registered-year-not-set', 'Ligne { $line } : aucune année de TVA n’est réglée pour cette date.'],
	VAT_CODE_NOT_VALID_FOR_METHOD: ['code-not-valid-for-method', 'Ligne { $line } : ce code TVA n’est pas valide pour la méthode de décompte de l’année.'],
	VAT_TAX_LINE_NOT_ALLOWED: ['tax-line-not-allowed', 'Ligne { $line } : la méthode de décompte de l’année n’admet pas de ligne de TVA.'],
	VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT: ['tax-line-not-on-vat-account', 'Ligne { $line } : une ligne de TVA se passe sur un compte de TVA de la juridiction de son code.'],
	VAT_TAX_LINE_JURISDICTION_MISMATCH: ['tax-line-jurisdiction-mismatch', 'Ligne { $line } : une ligne de TVA se passe sur un compte de TVA de la même juridiction que son code.'],
	VAT_BASE_LINE_ON_VAT_ACCOUNT: ['base-line-on-vat-account', 'Ligne { $line } : une ligne de base ne se passe pas sur un compte de TVA.'],
	VAT_SALE_CODE_ON_EXPENSE_DEBIT: ['sale-code-on-expense-debit', 'Ligne { $line } : un code de vente ne s’emploie pas au débit d’un compte de charges.'],
	VAT_GROUP_MIXED_CODES: ['group-mixed-codes', 'Groupe { $group }, ligne { $line } : les lignes d’un même groupe portent le même code TVA.'],
	VAT_TAX_LINE_WITHOUT_BASE: ['tax-line-without-base', 'Groupe { $group }, ligne { $line } : la ligne de TVA d’un groupe sans ligne de base doit déclarer sa base.'],
	VAT_ROLE_DEFERRED_NOT_SUPPORTED: ['role-deferred-not-supported', 'Ligne { $line } : la TVA différée n’est pas encore prise en charge.'],
	VAT_RECODING_BEFORE_FIRST_YEAR: ['before-first-year', 'Le recodage commence au 1er janvier { $year }, première année de TVA réglée.'],
	VAT_RECODING_BEFORE_FIRST_YEAR_NO_YEAR: ['before-first-year-no-year', 'Aucune année de TVA réglée n’est couverte par une inscription : le recodage ne s’applique qu’aux périodes où la société est assujettie.'],
	VAT_RECODING_LINE_ALREADY_CODED: ['line-already-coded', 'Une ligne porte déjà un code TVA : rechargez la page.'],
	VAT_RECODING_RECEIVED_MODE: ['received-mode', 'L’année est décomptée selon les contre-prestations reçues : pas encore pris en charge par Kesh.'],
	VAT_RECODING_NET_RATE_VAT_LINE: ['net-rate-vat-line', 'En TDFN ou au taux forfaitaire, une écriture ne porte pas de ligne de TVA : ses lignes de TVA sont à revoir dans l’écriture.'],
	// Story 82-4b (AC-4, AC-6) — le seul code d'élément propre à l'appariement (82-4a), sous le
	// gabarit unique de cette table, et sa variante sans rang quand la ligne de TVA n'est pas dans
	// l'aperçu (`details.line` absent après l'adaptation de l'onglet, `adapterReponse`).
	VAT_PAIRING_NO_LONGER_MATCHES: ['pairing-no-longer-matches', 'Ligne de TVA { $line } : la proposition a changé depuis l’affichage : rechargez la page.'],
	VAT_PAIRING_NO_LONGER_MATCHES_NO_LINE: ['pairing-no-longer-matches-no-line', 'La proposition a changé depuis l’affichage : rechargez la page.'],
};

/** Les codes de TVA dont le motif porte le rang de la ligne (refus de fond de 81-4b). */
const CODES_DE_LIGNE: ReadonlySet<string> = new Set(VAT_LINE_REFUSAL_CODES);

/** Une chaîne non vide, ou `null`. */
function texte(v: unknown): string | null {
	return typeof v === 'string' && v.trim() !== '' ? v : null;
}

/** Un entier, ou `null`. */
function entier(v: unknown): number | null {
	return typeof v === 'number' && Number.isInteger(v) ? v : null;
}

/**
 * L'adaptateur des `details` d'un refus du lot vers une `FreezeCause` de 88-2, pour que la
 * phrase du fait vienne de `freezeCauseLabel` : `LATER_FISCAL_YEAR_CLOSED` (`fiscalYearName`),
 * `ACCOUNT_FROZEN` (`accountNumber`, `frozenThrough`, `level` `full` | `amounts`), depuis la
 * Story 84-2, `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` (`periodStart`, `periodEnd`) et, depuis
 * l'Epic 84 (le code TVA figé sous verrou), `PERIOD_LOCKED` (`lockedThrough`). Rend
 * `null` dès qu'un champ employé par la phrase manque, et pour tout autre code (C-82-3c-13).
 */
export function causeDeRefus(code: string, details: Record<string, unknown> | null | undefined): FreezeCause | null {
	const d = details ?? {};
	if (code === 'LATER_FISCAL_YEAR_CLOSED') {
		const name = texte(d.fiscalYearName);
		return name === null ? null : { code, label: null, details: { fiscalYearName: name } };
	}
	if (code === 'ACCOUNT_FROZEN') {
		const account = texte(d.accountNumber);
		const through = texte(d.frozenThrough);
		const level = d.level;
		if (account === null || through === null || (level !== 'full' && level !== 'amounts')) return null;
		return {
			code: level === 'full' ? 'ACCOUNT_FROZEN_FULL' : 'ACCOUNT_FROZEN_AMOUNTS',
			label: null,
			details: { accountNumber: account, through },
		};
	}
	// Epic 84, décision du mainteneur — le verrou de période fige le code TVA : le refus
	// `PERIOD_LOCKED` d'un élément, quand `details` porte la borne.
	if (code === 'PERIOD_LOCKED') {
		const through = texte(d.lockedThrough);
		return through === null ? null : { code, label: through, details: { through } };
	}
	// Story 84-2 (AC-10) — les deux gels d'un décompte de TVA déposé, quand
	// `details` porte la période.
	if (code === 'VAT_RETURN_FROZEN' || code === 'VAT_PERIOD_FILED') {
		const periodStart = texte(d.periodStart);
		const periodEnd = texte(d.periodEnd);
		if (periodStart === null || periodEnd === null) return null;
		const vatReturnId = entier(d.vatReturnId);
		return {
			code,
			label: null,
			details: { periodStart, periodEnd, ...(vatReturnId === null ? {} : { vatReturnId }) },
		};
	}
	return null;
}

/** La clé de table d'un code, variantes comprises. */
function motifDe(code: string, d: Record<string, unknown>): string {
	if (code === 'VAT_CODE_NOT_REGISTERED' && d.reason === 'year_not_set') return 'VAT_CODE_NOT_REGISTERED_YEAR_NOT_SET';
	if (code === 'VAT_RECODING_BEFORE_FIRST_YEAR' && entier(d.firstAssessedYear) === null) {
		return 'VAT_RECODING_BEFORE_FIRST_YEAR_NO_YEAR';
	}
	if (code === 'VAT_PAIRING_NO_LONGER_MATCHES' && entier(d.line) === null) return 'VAT_PAIRING_NO_LONGER_MATCHES_NO_LINE';
	return code;
}

/**
 * Le motif traduit d'un refus — d'un élément du lot (`errorCode`, `details`) ou du contrôle à
 * blanc (`check.refusal`, adapté par l'appelant en `{ line, group, reason }`). Les gels
 * délèguent à `freezeCauseLabel` quand leurs détails sont complets ; un code inconnu (bundle
 * périmé) s'affiche par son code, jamais vide.
 */
export function motifRefus(code: string, details: Record<string, unknown> | null | undefined): string {
	const d = details ?? {};
	const cause = causeDeRefus(code, d);
	if (cause !== null) {
		const phrase = freezeCauseLabel(cause);
		if (phrase !== '') return phrase;
	}
	const entry = VAT_RECODING_REFUSAL_LABELS[motifDe(code, d)];
	if (!entry) return code;
	const line = entier(d.line);
	const group = entier(d.group);
	const year = entier(d.firstAssessedYear);
	return i18nMsg(`vat-recoding-refusal-${entry[0]}`, entry[1], {
		line: line ?? (CODES_DE_LIGNE.has(code) ? '?' : ''),
		group: group ?? '?',
		year: year ?? '',
	});
}

/**
 * La phrase de la cause d'une écriture refusée (aperçu) : `freezeCauseLabel` telle quelle,
 * sauf quand un champ qu'elle interpole manque — la ligne de table de `motifRefus` du même
 * fait, jamais une phrase à trou ; une cause inconnue (phrase vide) s'affiche par son code.
 */
export function phraseDeGel(cause: FreezeCause | null): string {
	if (cause === null) return '';
	const d = cause.details ?? {};
	const nom = texte(d.fiscalYearName) ?? texte(cause.label);
	const compte = texte(d.accountNumber) ?? texte(cause.label);
	switch (cause.code) {
		case 'FISCAL_YEAR_CLOSED':
		case 'LATER_FISCAL_YEAR_CLOSED':
			if (nom === null) return motifRefus(cause.code, null);
			break;
		case 'ACCOUNT_FROZEN_FULL':
		case 'ACCOUNT_FROZEN_AMOUNTS':
			if (compte === null || texte(d.through) === null) return motifRefus('ACCOUNT_FROZEN', null);
			break;
		// Story 84-2 — sans sa période, la cause s'affiche par son code (jamais
		// une phrase à trou).
		case 'VAT_RETURN_FROZEN':
		case 'VAT_PERIOD_FILED':
			if (texte(d.periodStart) === null || texte(d.periodEnd) === null) return cause.code;
			break;
	}
	const phrase = freezeCauseLabel(cause);
	return phrase === '' ? cause.code : phrase;
}

// ---------------------------------------------------------------------------
// Raisons sans proposition, remèdes, note d'aperçu
// ---------------------------------------------------------------------------

/** Raison sans proposition → `[suffixe de clé, repli français]` (les sept de 82-3b). */
export const VAT_RECODING_REASON_LABELS: Record<string, [string, string]> = {
	NO_DEFAULT: ['no-default', 'Compte sans code par défaut.'],
	NOT_ASSESSED: ['not-assessed', 'Date hors assujettissement : les codes hors du champ de l’impôt sont proposés en tête.'],
	DEFAULT_NOT_VALID: ['default-not-valid', 'Défaut non valide pour la méthode de l’année : choisissez le code à la main.'],
	RECEIVED_MODE: ['received-mode', 'Année en contre-prestations reçues : pas encore pris en charge par Kesh.'],
	NET_RATE_VAT_LINE: ['net-rate-vat-line', 'En TDFN ou au taux forfaitaire, une écriture ne porte pas de ligne de TVA : ses lignes de TVA sont à revoir dans l’écriture.'],
	VAT_LINE_TO_PAIR: ['vat-line-to-pair', 'Sa ligne de TVA se rattache par l’appariement.'],
	ENTRY_PARTLY_CODED: ['entry-partly-coded', 'L’écriture porte déjà des lignes codées : choisissez le code à la main.'],
};

/** La phrase d'une raison sans proposition ; une raison inconnue s'affiche par son code. */
export function raisonSansProposition(reason: string): string {
	const entry = VAT_RECODING_REASON_LABELS[reason];
	return entry ? i18nMsg(`vat-recoding-reason-${entry[0]}`, entry[1]) : reason;
}

/** Cause de gel → `[suffixe de clé, repli français]` : le remède que l'écran ajoute au fait. */
export const VAT_RECODING_REMEDY_LABELS: Record<string, [string, string]> = {
	FISCAL_YEAR_CLOSED: [
		'fiscal-year-closed',
		'Pour recoder cette écriture, un administrateur doit rouvrir les exercices clôturés jusqu’à celui-ci, en commençant par le plus récent.',
	],
	LATER_FISCAL_YEAR_CLOSED: [
		'later-fiscal-year-closed',
		'Pour recoder cette écriture, un administrateur doit rouvrir les exercices postérieurs clôturés, en commençant par le plus récent.',
	],
	ACCOUNT_FROZEN_FULL: ['account-frozen-full', 'Levez le gel du compte pour la recoder.'],
	// Story 84-4b (AC-15) — un décompte de TVA déposé : le rouvrir.
	VAT_RETURN_FROZEN: [
		'vat-return-frozen',
		'Pour recoder cette écriture, un administrateur doit rouvrir le décompte de TVA de sa période, et lever le verrou de période s’il la couvre aussi.',
	],
	VAT_PERIOD_FILED: [
		'vat-period-filed',
		'Pour recoder cette écriture, un administrateur doit rouvrir le décompte de TVA de sa période, et lever le verrou de période s’il la couvre aussi.',
	],
	// Epic 84, décision du mainteneur — sous verrou de période, le code TVA est figé, même accusé.
	PERIOD_LOCKED: [
		'period-locked',
		'Pour recoder cette écriture, un administrateur doit d’abord lever le verrou de période ou le reculer avant sa date.',
	],
};

/**
 * Le remède d'une cause de gel (décompte de TVA déposé compris depuis la Story 84-4b : le rouvrir) ;
 * `null` pour une cause sans remède ou inconnue.
 */
export function remedeGel(code: string): string | null {
	const entry = VAT_RECODING_REMEDY_LABELS[code];
	return entry ? i18nMsg(`vat-recoding-remedy-${entry[0]}`, entry[1]) : null;
}

/** Un avertissement mis en texte : `note` pour la note neutre d'aperçu. */
export interface Avertissement {
	texte: string;
	note: boolean;
}

/** Vrai pour une chaîne décimale nulle (`"0.00"`, `"-0"`), sans passer par `Number`. */
function decimalNul(v: string | undefined): boolean {
	return v !== undefined && /^-?0+(\.0+)?$/.test(v.trim());
}

/** Un montant décimal au format suisse ; la chaîne telle quelle si elle n'est pas lisible. */
function montant(v: string | undefined): string {
	if (v === undefined) return '';
	try {
		return formatSwissAmount(new Big(v));
	} catch {
		return v;
	}
}

/** La note neutre de cet écran : la ligne de base codée, sans ligne de TVA dans l'écriture. */
function noteSansLigneDeTva(line: number, expected: string): string {
	return i18nMsg(
		'vat-recoding-note-no-tax-line',
		'Ligne { $line } : l’écriture ne porte pas de ligne de TVA (attendue : { $expected }). Le code ne la crée pas : passez-la si elle est due.',
		{ line, expected },
	);
}

/**
 * Un avertissement de l'aperçu ou du compte rendu. En méthode effective, un code imposable sur
 * une écriture sans ligne de TVA rend `VAT_AMOUNT_DEVIATION` à `found` nul : c'est attendu, et
 * l'écran le dit en **note** neutre ; tout autre avertissement passe par `vat-entry-warnings.ts`,
 * le rang étant celui du serveur.
 *
 * `phraseDeNote` (Story 82-4b, C-82-4b-10) : le constructeur de la phrase de la note neutre,
 * par défaut celui de cet écran. L'appariement passe le sien (une écriture de cet onglet porte
 * toujours une ligne de TVA) ; une **fonction**, jamais une clé — un `i18nMsg` à clé variable
 * serait un site non résolu de la garde de clés. Elle reçoit le rang et l'attendu au format
 * suisse.
 */
export function avertissementApercu(
	w: VatEntryWarning,
	phraseDeNote: (line: number, expected: string) => string = noteSansLigneDeTva,
): Avertissement {
	if (w.code === 'VAT_AMOUNT_DEVIATION' && decimalNul(w.found)) {
		return { texte: phraseDeNote(w.line, montant(w.expected)), note: true };
	}
	const rangs = Array.from({ length: Math.max(0, Math.trunc(Number(w.line)) || 0) }, (_, i) => i);
	return { texte: vatWarningText(w, rangs), note: false };
}
