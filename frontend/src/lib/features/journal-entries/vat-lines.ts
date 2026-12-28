/**
 * Lignes d'écriture codées TVA — fonctions pures (Stories 81-5a, 81-5b).
 *
 * Posé par 81-5b avec le seul prédicat dont l'écran des comptes a besoin
 * (`isVatAccountRole`, C-5-26) ; 81-5a y ajoute les fonctions du formulaire d'écriture :
 *
 * - les prédicats de rôle de compte (`isVatTaxRole`, `isVatDeferredRole`,
 *   `isVatRecoverableSide`) — jamais une comparaison de chaînes dans un composant ;
 * - la pose d'un code sur une ligne (`applyCode`, `groupFor`, `rederiveRole`) : rôle dérivé
 *   du compte, groupe recalculé à la **seule** pose d'un code (AC-4, AC-7) ;
 * - le bouton « Ajouter la ligne de TVA » (`taxLineOffer`) : offert ou non, et le plan
 *   d'insertion calculé **une fois** (AC-4, AC-5) ;
 * - l'écart averti à l'écran (`vatDeviations`), règle de 81-4b AC-5 telle que fusionnée
 *   (`avertissements_du_groupe`, `kesh-core/src/accounting/vat_lines.rs`) : côté par côté ;
 * - le corps envoyé (`vatToPayload`, AC-7).
 *
 * Sans texte ni appel : les motifs sont des codes, que le formulaire traduit.
 */

import Big from 'big.js';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import { CHIFFRE_EXONEREES } from '$lib/features/vat-codes/vat-codes.rules';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import { journalAmountPayload, readJournalAmount } from './balance';
import type { LineDraft } from './form-helpers';
import type { VatLineRequest, VatLineRole } from './journal-entries.types';
import { lineVatAmount } from './vat-amount';

/**
 * Les six rôles de compte de TVA — miroir de `AccountRole::is_vat_account`
 * (`kesh-db`) : TVA due, impôt préalable, leurs variantes différées et, Story 81-1c, la
 * TVA étrangère due et récupérable. Classement par le rôle, jamais par le numéro.
 */
const VAT_ACCOUNT_ROLES: ReadonlySet<string> = new Set([
	'VatRecoverable',
	'VatPayable',
	'VatPayableDeferred',
	'VatRecoverableDeferred',
	'ForeignVatPayable',
	'ForeignVatRecoverable',
]);

/**
 * `true` pour un rôle de compte de TVA : un tel compte ne porte jamais de code TVA par
 * défaut (conception § 1.2). Paramètre élargi à `string | null` : « Aucun » (`null`, ou la
 * sentinelle `''` d'un sélecteur) et une chaîne inconnue rendent `false`.
 */
export function isVatAccountRole(role: string | null): boolean {
	return role !== null && VAT_ACCOUNT_ROLES.has(role);
}

/** Les rôles qui portent une ligne `tax` posée par le formulaire (AC-4, C-5-11). */
const VAT_TAX_ROLES: ReadonlySet<string> = new Set([
	'VatRecoverable',
	'VatPayable',
	'ForeignVatPayable',
	'ForeignVatRecoverable',
]);

/** Les deux rôles de la TVA différée (contre-prestations reçues, TVA-7). */
const VAT_DEFERRED_ROLES: ReadonlySet<string> = new Set(['VatPayableDeferred', 'VatRecoverableDeferred']);

/** Le côté de l'impôt préalable (81-1c AC-7.8 : l'étranger récupérable compris). */
const VAT_RECOVERABLE_SIDE: ReadonlySet<string> = new Set([
	'VatRecoverable',
	'VatRecoverableDeferred',
	'ForeignVatRecoverable',
]);

/** `true` si une ligne codée sur un compte de ce rôle est une ligne `tax` (sinon `base`). */
export function isVatTaxRole(role: string | null): boolean {
	return role !== null && VAT_TAX_ROLES.has(role);
}

/** `true` pour un compte de TVA différée : pas de code TVA jusqu'à TVA-7 (AC-4). */
export function isVatDeferredRole(role: string | null): boolean {
	return role !== null && VAT_DEFERRED_ROLES.has(role);
}

/**
 * `true` pour le côté de l'impôt préalable, miroir de `est_cote_impot_prealable`
 * (`kesh-core`) ; tout autre rôle d'une ligne `tax` est du côté de la TVA due (AC-6).
 */
export function isVatRecoverableSide(role: string | null): boolean {
	return role !== null && VAT_RECOVERABLE_SIDE.has(role);
}

/** Vrai si la part déductible du code est inférieure à 100 % (comparaison décimale, AC-5). */
export function isPartlyDeductible(code: Pick<VatCodeResponse, 'deductiblePct'>): boolean {
	try {
		return new Big(code.deductiblePct).lt(100);
	} catch {
		return false;
	}
}

// ---------------------------------------------------------------------------
// État d'une ligne codée
// ---------------------------------------------------------------------------

/**
 * D'où vient le code d'une ligne : `read` (relu de l'écriture : aucune proposition ne le
 * touche), `chosen` (geste de l'utilisateur, « Aucune » compris, ou ligne ajoutée par le
 * bouton), `proposed` (proposition du compte, qui suit son compte et sa date, AC-3).
 */
export type VatCodeSource = 'read' | 'chosen' | 'proposed';

/**
 * Provenance d'un code proposé (`GET /vat-codes/proposal`, `source`). Story 85-4b (AC-2) : le type
 * de la réponse admet `article` (contexte d'un document de vente) ; l'écran d'écriture, qui ne
 * demande jamais ce contexte, ne la reçoit pas, mais son type suit celui de la réponse.
 */
export type VatProposalProvenance = 'article' | 'account' | 'equivalence' | null;

/**
 * `vat` d'une ligne du brouillon (AC-7) : les quatre attributs envoyés, plus l'état
 * d'écran du code. `codeId = null` : ligne sans code (rien n'est envoyé), mais dont l'état
 * (« choisie ») compte encore pour les propositions.
 */
export interface LineVatDraft {
	codeId: number | null;
	/** Les quatre valeurs de l'API : une ligne relue renvoie la sienne telle quelle. */
	role: VatLineRole | null;
	group: number | null;
	/** Base déclarée, saisie libre (lue par `readJournalAmount`) ; `''` : aucune. */
	baseAmount: string;
	source: VatCodeSource;
	/** Provenance d'un code proposé, passée au sélecteur ; `null` sinon. */
	provenance: VatProposalProvenance;
	/** Le code relu de la ligne (`stored` du sélecteur) ; `null` pour une ligne neuve. */
	storedCodeId: number | null;
	/**
	 * Story 86-3b (AC-10) — l'activité d'une ligne d'exportation ; `null` = non ventilée. Retirée
	 * quand le code change ou que la ligne n'est plus `base` (`applyCode`, `rederiveRole`).
	 */
	activityId: number | null;
}

/** Vrai pour un rôle de ligne `tax` (différé compris). */
function isTaxLineRole(role: VatLineRole | null): boolean {
	return role === 'tax' || role === 'tax_deferred';
}

/** Vrai pour un rôle de ligne `base` (différé compris). */
function isBaseLineRole(role: VatLineRole | null): boolean {
	return role === 'base' || role === 'base_deferred';
}

function roleOfAccount(accounts: readonly AccountResponse[], accountId: number | null): string | null {
	if (accountId === null) return null;
	return accounts.find((a) => a.id === accountId)?.role ?? null;
}

/** Le rôle d'une ligne codée, dérivé du rôle de son compte (C-5-11). */
function deriveRole(accountRole: string | null): VatLineRole {
	return isVatTaxRole(accountRole) ? 'tax' : 'base';
}

function indexOfUid(lines: readonly LineDraft[], uid: number): number {
	return lines.findIndex((l) => l.uid === uid);
}

/**
 * Le groupe d'une ligne qui reçoit le code `codeId` (AC-4, C-5-3) :
 *
 * - `null` sans code ;
 * - le groupe actuel si le code ne change pas (une ligne relue garde son groupe) ;
 * - sinon le **plus petit** groupe des autres lignes `base` de ce code ;
 * - sinon le plus petit groupe **orphelin** de ce code : celui d'une ligne `tax` de ce code
 *   dont le groupe n'a aucune ligne `base`, que cette ligne porte ou non une base déclarée
 *   (revue de code P1, H-1 ; P3, M-1, choix C-0-12 : la base qui la rejoint efface sa base
 *   déclarée, `clearDeclaredBases`) ;
 * - sinon le plus petit numéro (1 à 999) porté par **aucune** autre ligne du tableau,
 *   ligne `tax` comprise, quel que soit son code (C-5-29 c).
 */
export function groupFor(lines: readonly LineDraft[], uid: number, codeId: number | null): number | null {
	if (codeId === null) return null;
	const i = indexOfUid(lines, uid);
	const self = i >= 0 ? lines[i] : undefined;
	if (self?.vat && self.vat.codeId === codeId && self.vat.group !== null) return self.vat.group;
	const others = lines.filter((_, k) => k !== i);
	const sameCode = others
		.filter((l) => l.vat?.codeId === codeId && l.vat.group !== null && isBaseLineRole(l.vat.role))
		.map((l) => l.vat!.group!);
	if (sameCode.length > 0) return Math.min(...sameCode);
	// Groupe orphelin du code (revue de code P1, H-1) : une ligne `tax` de ce code dont le
	// groupe n'a plus aucune base. Une base qui reprend le code le rejoint, sans quoi la
	// ligne de TVA restée seule et la ligne offerte au nouveau groupe doubleraient la TVA.
	const withBase = new Set(
		others.filter((l) => l.vat?.group != null && isBaseLineRole(l.vat.role)).map((l) => l.vat!.group!),
	);
	// Une ligne `tax` à base déclarée l'est aussi (revue de code P3, M-1, C-0-12) : un groupe
	// neuf offrirait un second bouton et doublerait la TVA.
	const orphans = others
		.filter(
			(l) =>
				l.vat?.codeId === codeId &&
				l.vat.group != null &&
				isTaxLineRole(l.vat.role) &&
				!withBase.has(l.vat.group),
		)
		.map((l) => l.vat!.group!);
	if (orphans.length > 0) return Math.min(...orphans);
	const taken = new Set(others.map((l) => l.vat?.group).filter((g): g is number => g !== null && g !== undefined));
	for (let g = 1; g <= 999; g++) if (!taken.has(g)) return g;
	return null;
}

/**
 * Pose le code `codeId` (ou « Aucune », `null`) sur la ligne `uid` : rôle dérivé du compte,
 * groupe par `groupFor`, marque `mark`. Le point d'arrivée unique de `chooseCode` et de
 * `proposeCode` (AC-1). Rend un tableau neuf.
 */
export function applyCode(
	lines: readonly LineDraft[],
	uid: number,
	codeId: number | null,
	accounts: readonly AccountResponse[],
	mark: { source: VatCodeSource; provenance: VatProposalProvenance },
): LineDraft[] {
	const i = indexOfUid(lines, uid);
	if (i < 0) return [...lines];
	const line = lines[i];
	const group = groupFor(lines, uid, codeId);
	const vat: LineVatDraft = {
		codeId,
		role: codeId === null ? null : deriveRole(roleOfAccount(accounts, line.accountId)),
		group,
		baseAmount: codeId === null ? '' : (line.vat?.baseAmount ?? ''),
		source: mark.source,
		provenance: mark.provenance,
		storedCodeId: line.vat?.storedCodeId ?? null,
		// Story 86-3b : l'activité ne suit que son code, sur une ligne `base`.
		activityId: null,
	};
	if (codeId !== null && line.vat?.codeId === codeId && vat.role === 'base') {
		vat.activityId = line.vat.activityId;
	}
	const out = [...lines];
	out[i] = { ...line, vat };
	return joinsGroup(line.vat, vat) ? clearDeclaredBases(out, vat.group!) : out;
}

/**
 * Vrai si la ligne, de `before` à `after`, **entre** comme base dans le groupe de `after` :
 * elle n'y était pas, ou n'y était pas base. Une ligne relue dont le code est rechoisi tel
 * quel n'entre nulle part (sa base déclarée relue reste telle quelle).
 */
function joinsGroup(before: LineVatDraft | undefined, after: LineVatDraft): boolean {
	if (after.group === null || !isBaseLineRole(after.role)) return false;
	return before?.group !== after.group || !isBaseLineRole(before?.role ?? null);
}

/**
 * Efface la base déclarée des lignes du groupe `group` (revue de code P3, M-1, choix
 * C-0-12) : quand une base rejoint un groupe dont la ligne de TVA portait une base déclarée,
 * le groupe redevient ordinaire — comparé à la somme de ses bases, avec son écart s'il y a
 * lieu — et le champ, masqué dès que le groupe a une base, n'envoie plus rien que l'écran ne
 * montre pas. Une ligne `tax` devenue base perd aussi la sienne (le champ ne s'affiche que
 * sur une ligne `tax`).
 */
function clearDeclaredBases(lines: LineDraft[], group: number): LineDraft[] {
	return lines.map((l) =>
		l.vat?.group === group && l.vat.baseAmount !== ''
			? { ...l, vat: { ...l.vat, baseAmount: '' } }
			: l,
	);
}

/**
 * Le compte de la ligne `index` a changé : son rôle se re-dérive, son groupe ne bouge pas
 * (AC-7 ; validation P8, M-1). Sans code, rien. Une ligne `tax` devenue base efface la base
 * déclarée de son groupe (C-0-12).
 */
export function rederiveRole(lines: readonly LineDraft[], index: number, accounts: readonly AccountResponse[]): LineDraft[] {
	const line = lines[index];
	if (!line?.vat || line.vat.codeId === null) return [...lines];
	const out = [...lines];
	const role = deriveRole(roleOfAccount(accounts, line.accountId));
	// Story 86-3b : une ligne devenue `tax` perd son activité.
	const vat = { ...line.vat, role, activityId: role === 'base' ? line.vat.activityId : null };
	out[index] = { ...line, vat };
	return joinsGroup(line.vat, vat) ? clearDeclaredBases(out, vat.group!) : out;
}

/** Décale les clés d'une table par ligne quand `count` lignes s'insèrent au rang `at`. */
export function shiftAfterInsertion<V>(table: Record<number, V>, at: number, count: number): Record<number, V> {
	const out: Record<number, V> = {};
	for (const [k, v] of Object.entries(table)) {
		const i = Number(k);
		out[i >= at ? i + count : i] = v;
	}
	return out;
}

/**
 * Le symétrique de `shiftAfterInsertion` : décale les clés quand la ligne `index` est
 * retirée — un refus reste sur sa ligne, jamais sur la suivante (revue de code P1,
 * 37-3b-CR-P1-8 ; déplacé du formulaire à la revue de code P1 de 81-5a, L-5).
 */
export function shiftAfterRemoval<V>(table: Record<number, V>, index: number): Record<number, V> {
	const out: Record<number, V> = {};
	for (const [k, v] of Object.entries(table)) {
		const i = Number(k);
		if (i < index) out[i] = v;
		else if (i > index) out[i - 1] = v;
	}
	return out;
}

// ---------------------------------------------------------------------------
// Montants
// ---------------------------------------------------------------------------

/**
 * Scinde une TVA d'achat en part déductible et part non déductible (conception § 3.1),
 * parité avec `scinder_tva` (`kesh-core`) : déductible = `lineVatAmount(montant, pct)`,
 * non déductible = le reste. Somme exacte.
 */
export function scinderTva(montant: string, pct: string): [string, string] {
	const deductible = lineVatAmount(montant, pct);
	return [deductible, new Big(montant).minus(deductible).toFixed(2)];
}

/**
 * L'attendu de l'avertissement (81-4b AC-5, `tva_attendue`) : `lineVatAmount(base, taux)`,
 * puis sa part déductible si `pct` est donné et inférieur à 100.
 */
export function tvaAttendue(base: string, taux: string, pct: string | null): string {
	const attendu = lineVatAmount(base, taux);
	return pct !== null && new Big(pct).lt(100) ? scinderTva(attendu, pct)[0] : attendu;
}

/**
 * Le CHF signé d'une ligne (débit − crédit), `null` si un montant n'est pas lisible
 * (ambigu ou illisible), ou pour une ligne en devise dont le CHF n'est pas encore dérivé.
 */
function lineChf(line: LineDraft): Big | null {
	if (line.foreign && line.debit.trim() === '' && line.credit.trim() === '') return null;
	const read = (raw: string): Big | null => {
		const r = readJournalAmount(raw);
		return r.kind === 'empty' ? new Big(0) : r.kind === 'clear' ? r.value : null;
	};
	const d = read(line.debit);
	const c = read(line.credit);
	return d === null || c === null ? null : d.minus(c);
}

/** Somme signée des lignes, `null` si l'une n'est pas lisible. */
function sumChf(lines: readonly LineDraft[]): Big | null {
	let s = new Big(0);
	for (const l of lines) {
		const v = lineChf(l);
		if (v === null) return null;
		s = s.plus(v);
	}
	return s;
}

// ---------------------------------------------------------------------------
// Contexte : statut et liste datée de la date courante
// ---------------------------------------------------------------------------

/** État d'une lecture asynchrone : reçue, en échec, ou pas encore reçue pour cette date. */
export type LoadState = 'ok' | 'error' | 'pending';

/** Ce que le bouton et l'écart lisent (AC-2) : le statut et la liste datée de la date. */
export interface TaxLineContext {
	/** La date courante de l'écriture. */
	date: string;
	status: VatStatusResponse | null;
	statusState: LoadState;
	/** La liste datée (`atDate`) ; seule celle de `date` est lue. */
	codes: readonly VatCodeResponse[] | null;
	codesState: LoadState;
	accounts: readonly AccountResponse[];
	/** Compte d'impôt préalable désigné par le réglage de facturation (assistant). */
	recoverableAccountId: number | null;
}

/** Le statut de la date courante, ou l'état qui l'empêche d'être lu. */
function statusAtDate(ctx: TaxLineContext): { status: VatStatusResponse } | { state: 'error' | 'pending' } {
	if (ctx.statusState === 'error') return { state: 'error' };
	if (ctx.statusState !== 'ok' || ctx.status === null || ctx.status.date !== ctx.date) return { state: 'pending' };
	return { status: ctx.status };
}

/** La liste datée de la date courante, ou l'état qui l'empêche d'être lue. */
function codesAtDate(ctx: TaxLineContext): { codes: readonly VatCodeResponse[] } | { state: 'error' | 'pending' } {
	if (ctx.codesState === 'error') return { state: 'error' };
	if (ctx.codesState !== 'ok' || ctx.codes === null) return { state: 'pending' };
	if (ctx.codes.some((c) => c.atDate !== undefined && c.atDate.date !== ctx.date)) return { state: 'pending' };
	if (ctx.codes.length > 0 && ctx.codes.every((c) => c.atDate === undefined)) return { state: 'pending' };
	return { codes: ctx.codes };
}

/** Le taux d'un code à la date courante (`atDate.rate`), `null` sans taux lu. */
function rateAtDate(code: VatCodeResponse, date: string): string | null {
	return code.atDate && code.atDate.date === date ? code.atDate.rate : null;
}

/** La juridiction suisse (un code qui ne la rend pas est suisse, fixtures antérieures). */
const SUISSE = 'CH';

// ---------------------------------------------------------------------------
// Bouton « Ajouter la ligne de TVA » (AC-4, AC-5)
// ---------------------------------------------------------------------------

/**
 * Motif de l'absence du bouton. Affichés sous le tableau : `method` (phrase TDFN, affichée
 * à part), `no_rate`, `no_account`, `unreadable`, `untagged_line` ; les autres sont muets.
 */
export type TaxLineAbsence =
	| 'has_tax'
	| 'no_code'
	| 'kind'
	| 'no_category'
	| 'foreign'
	| 'unreadable'
	| 'pending'
	| 'not_subject'
	| 'method'
	| 'no_rate'
	| 'no_account'
	| 'untagged_line'
	| 'base_unreadable'
	| 'zero';

/** Le bouton d'un groupe : offert avec son plan d'insertion, ou absent avec son motif. */
export type TaxLineOffer =
	| { offered: true; group: number; at: number; lines: LineDraft[] }
	| {
			offered: false;
			group: number;
			reason: TaxLineAbsence;
			/** `no_account` : le rôle du compte manquant. */
			role?: 'VatPayable' | 'VatRecoverable';
			/** `untagged_line` : le numéro du compte qui porte la ligne sans code. */
			accountNumber?: string;
			/** `no_rate` : la catégorie du code. */
			category?: string;
	  };

/**
 * Le bouton « Ajouter la ligne de TVA » du groupe `group` (AC-4) : offert si **tout**
 * tient, et alors avec le plan d'insertion calculé une fois — la ligne `tax` (même code,
 * même groupe, même côté que la base nette, au compte du rôle), et, pour un code
 * partiellement déductible, la part non déductible sans code au compte de la première base
 * (AC-5). Le clic insère ce plan tel quel, au rang `at` (après la dernière base du groupe).
 */
export function taxLineOffer(lines: readonly LineDraft[], group: number, ctx: TaxLineContext): TaxLineOffer {
	const absent = (reason: TaxLineAbsence, extra: Partial<Extract<TaxLineOffer, { offered: false }>> = {}): TaxLineOffer => ({
		offered: false,
		group,
		reason,
		...extra,
	});
	const members = lines.map((l, i) => ({ l, i })).filter(({ l }) => l.vat?.codeId != null && l.vat.group === group);
	if (members.some(({ l }) => isTaxLineRole(l.vat!.role))) return absent('has_tax');
	const bases = members.filter(({ l }) => isBaseLineRole(l.vat!.role));
	if (bases.length === 0) return absent('no_code');
	const st = statusAtDate(ctx);
	if ('state' in st) return absent(st.state === 'error' ? 'unreadable' : 'pending');
	const cl = codesAtDate(ctx);
	if ('state' in cl) return absent(cl.state === 'error' ? 'unreadable' : 'pending');
	const codeId = bases[0].l.vat!.codeId!;
	const code = cl.codes.find((c) => c.id === codeId);
	if (!code) return absent('no_code');
	if (code.kind !== 'sale' && code.kind !== 'purchase') return absent('kind');
	if (code.rateCategory === null) return absent('no_category');
	if ((code.jurisdiction ?? SUISSE) !== SUISSE) return absent('foreign');
	if (!st.status.subject) return absent('not_subject');
	if (st.status.setting?.method !== 'effective') return absent('method');
	const rate = rateAtDate(code, ctx.date);
	if (rate === null) return absent('no_rate', { category: code.rateCategory });
	const role = code.kind === 'sale' ? 'VatPayable' : 'VatRecoverable';
	const target = ctx.accounts.find((a) => a.role === role);
	if (!target || !(target.active && target.postable)) return absent('no_account', { role });
	const blocking = new Set<number>([target.id]);
	if (code.kind === 'purchase' && ctx.recoverableAccountId !== null) blocking.add(ctx.recoverableAccountId);
	const untagged = lines.find((l) => l.accountId !== null && blocking.has(l.accountId) && (l.vat?.codeId ?? null) === null);
	if (untagged) {
		const number = ctx.accounts.find((a) => a.id === untagged.accountId)?.number ?? `#${untagged.accountId}`;
		return absent('untagged_line', { accountNumber: number });
	}
	const net = sumChf(bases.map(({ l }) => l));
	if (net === null) return absent('base_unreadable');
	if (net.eq(0)) return absent('zero');
	const amount = lineVatAmount(net.abs().toFixed(), rate);
	const [deductible, nonDeductible] =
		code.kind === 'purchase' && isPartlyDeductible(code) ? scinderTva(amount, code.deductiblePct) : [amount, '0.00'];
	if (new Big(deductible).eq(0)) return absent('zero');
	// La part non déductible va au compte de la première base : sans lui, le plan serait
	// incomplet (revue de code P1, L-4) — pas de bouton, plutôt qu'une part omise en silence.
	if (!new Big(nonDeductible).eq(0) && bases[0].l.accountId === null) return absent('base_unreadable');
	const side: 'debit' | 'credit' = net.gt(0) ? 'debit' : 'credit';
	const onSide = (accountId: number, value: string): LineDraft => ({
		accountId,
		debit: side === 'debit' ? value : '',
		credit: side === 'credit' ? value : '',
		projectId: null,
	});
	const plan: LineDraft[] = [
		{
			...onSide(target.id, deductible),
			vat: {
				codeId,
				role: 'tax',
				group,
				baseAmount: '',
				source: 'chosen',
				provenance: null,
				storedCodeId: null,
				activityId: null,
			},
		},
	];
	if (!new Big(nonDeductible).eq(0) && bases[0].l.accountId !== null) {
		plan.push(onSide(bases[0].l.accountId, nonDeductible));
	}
	return { offered: true, group, at: bases[bases.length - 1].i + 1, lines: plan };
}

/** Les groupes du tableau qui ont au moins une ligne `base` codée, dans l'ordre. */
export function baseGroups(lines: readonly LineDraft[]): number[] {
	const out: number[] = [];
	for (const l of lines) {
		const g = l.vat?.group;
		if (l.vat?.codeId != null && g != null && isBaseLineRole(l.vat.role) && !out.includes(g)) out.push(g);
	}
	return out;
}

// ---------------------------------------------------------------------------
// Écart averti à l'écran (AC-6 a)
// ---------------------------------------------------------------------------

/** Un écart sous une ligne : « TVA attendue X, saisie Y (écart Z) ». */
export interface VatDeviation {
	expected: string;
	found: string;
	diff: string;
}

/** Les écarts : par rang de ligne, et la TVA attendue d'un groupe sans ligne de TVA. */
export interface VatDeviations {
	lines: Record<number, VatDeviation>;
	missing: Record<number, { expected: string; at: number }>;
}

/**
 * L'écart à l'écran, règle de 81-4b AC-5 (`avertissements_du_groupe`) : une ligne `tax` à
 * base déclarée se compare seule à sa base (tolérance 0,01) ; les autres **côté par côté**
 * (TVA due, impôt préalable), chaque côté à la somme des bases avec sa part déductible
 * (impôt préalable seul), tolérance 0,01 × max(1, bases), écart porté par la première ligne
 * du côté. Un groupe imposable sans ligne `tax`, en méthode effective : l'attendu du seul
 * côté de l'impôt préalable, s'il n'est pas nul. Sans taux lu à la date : rien.
 */
export function vatDeviations(lines: readonly LineDraft[], ctx: TaxLineContext): VatDeviations {
	const out: VatDeviations = { lines: {}, missing: {} };
	const cl = codesAtDate(ctx);
	if ('state' in cl) return out;
	const st = statusAtDate(ctx);
	const effective = !('state' in st) && st.status.subject && st.status.setting?.method === 'effective';
	const groups = new Map<number, { l: LineDraft; i: number }[]>();
	lines.forEach((l, i) => {
		if (l.vat?.codeId == null || l.vat.group === null) return;
		const g = groups.get(l.vat.group) ?? [];
		g.push({ l, i });
		groups.set(l.vat.group, g);
	});
	for (const [group, members] of groups) {
		const code = cl.codes.find((c) => c.id === members[0].l.vat!.codeId);
		if (!code || code.rateCategory === null) continue;
		const rate = rateAtDate(code, ctx.date);
		if (rate === null) continue;
		const amounts = members.map(({ l }) => lineChf(l));
		if (amounts.some((a) => a === null)) continue;
		const bases = members.filter(({ l }) => isBaseLineRole(l.vat!.role));
		const taxes = members.filter(({ l }) => isTaxLineRole(l.vat!.role));
		const baseSum = sumChf(bases.map(({ l }) => l))!.abs().toFixed();
		const pct = (recoverable: boolean) => (recoverable && isPartlyDeductible(code) ? code.deductiblePct : null);
		const compare = (at: number, expected: string, found: Big, tolerance: Big) => {
			const diff = new Big(expected).minus(found).abs();
			if (diff.gt(tolerance)) out.lines[at] = { expected, found: found.toFixed(2), diff: diff.toFixed(2) };
		};
		if (taxes.length === 0) {
			if (!effective || bases.length === 0) continue;
			const expected = tvaAttendue(baseSum, rate, pct(true));
			if (!new Big(expected).eq(0)) out.missing[group] = { expected, at: bases[bases.length - 1].i };
			continue;
		}
		const side = (l: LineDraft) => isVatRecoverableSide(roleOfAccount(ctx.accounts, l.accountId));
		for (const { l, i } of taxes) {
			const declared = l.vat!.baseAmount.trim();
			if (declared === '') continue;
			const r = readJournalAmount(declared);
			if (r.kind !== 'clear') continue;
			compare(i, tvaAttendue(r.payload, rate, pct(side(l))), lineChf(l)!.abs(), new Big('0.01'));
		}
		const tolerance = new Big('0.01').times(Math.max(1, bases.length));
		for (const recoverable of [false, true]) {
			const sideLines = taxes.filter(({ l }) => l.vat!.baseAmount.trim() === '' && side(l) === recoverable);
			if (sideLines.length === 0) continue;
			const found = sumChf(sideLines.map(({ l }) => l))!.abs();
			compare(sideLines[0].i, tvaAttendue(baseSum, rate, pct(recoverable)), found, tolerance);
		}
	}
	return out;
}

// ---------------------------------------------------------------------------
// Corps envoyé (AC-7)
// ---------------------------------------------------------------------------

/**
 * `vat` d'une ligne du corps (`POST` / `PUT`), `undefined` sans code — une ligne sans code
 * n'envoie pas de clé `vat` (corps identique à celui d'avant). Une ligne relue renvoie ses
 * attributs à l'identique ; la base déclarée part normalisée (ou brute si elle n'est pas
 * lisible : le serveur la refuse en nommant le champ).
 */
export function vatToPayload(line: { vat?: LineVatDraft }): VatLineRequest | undefined {
	const v = line.vat;
	if (!v || v.codeId === null || v.role === null || v.group === null) return undefined;
	const out: VatLineRequest = { codeId: v.codeId, role: v.role, group: v.group };
	const declared = v.baseAmount.trim();
	if (declared !== '') out.baseAmount = journalAmountPayload(declared) ?? declared;
	// Story 86-3b : l'activité d'une ligne `base` seulement (le serveur la refuserait ailleurs).
	if (v.activityId !== null && v.role === 'base') out.activityId = v.activityId;
	return out;
}

/**
 * Story 86-3b (AC-10) — le champ « Activité » d'une ligne d'exportation est-il offert ? Une
 * ligne `base`, dont le code est une vente suisse au chiffre des prestations exonérées
 * (`CHIFFRE_EXONEREES`, lu par le genre et le chiffre, jamais par le nom), à une date en TDFN ou
 * au taux forfaitaire (`impotAuDecompte`, le prédicat `methodeTdfn` de l'appelant). Même règle que
 * le serveur (`controler_activites_d_exportation`).
 */
export function activiteDExportationOfferte(
	role: VatLineRole | null,
	code: Pick<VatCodeResponse, 'kind' | 'formBox' | 'jurisdiction'> | undefined,
	impotAuDecompte: boolean,
): boolean {
	return (
		impotAuDecompte &&
		role === 'base' &&
		code !== undefined &&
		code.kind === 'sale' &&
		code.formBox === CHIFFRE_EXONEREES &&
		(code.jurisdiction ?? 'CH') === 'CH'
	);
}
