/**
 * Story 43-3 (#823) — les grandeurs de l'écran du règlement groupé, en entiers.
 *
 * Une transaction règle plusieurs factures. L'écran montre le montant du relevé, le total
 * imputé et l'**écart** ; il dit, s'il y a lieu, l'**arrondi** sous le centime. Ce module
 * calcule ces grandeurs sans aucun `Number` sur un montant (fiche, D3) : chaque montant se lit
 * en **unités de 1/10 000**, dans un `bigint` (choix C-e433-5). `0.10 + 0.20` y vaut `0.30`.
 *
 * La règle est celle du serveur (`group_difference`, Story 43-1a ; décision de Guy et de
 * l'orchestrateur du 2026-11-17, `kesh-gate-logs/e43/decision-difference.md`, C-43-25) :
 *
 * - `d = |montant| − Σ restes dus bruts` (`amountDueRaw`), quatre décimales, signé ;
 * - **écart** `e` = `d` arrondi au centime, demi-centime arrondi en s'éloignant de zéro —
 *   en unités : `e = signe(d) × ⌊(|d| + 50) / 100⌋ × 100`, comme `amount_due_to_centime` ;
 * - **arrondi** `r = d − e` (`|r| ≤ 50` unités), passé au compte d'arrondi ;
 * - l'**arrondi automatique** est le cas `e = 0`, soit `|d| < 50` : aucun compte demandé.
 *
 * Seul `|e|` se compare au plafond (`maxDifference`, réglage de la société lu dans la réponse
 * de la recherche, jamais écrit ici). Le compte de l'écart est obligatoire dès que `e ≠ 0` ;
 * un compte d'arrondi désigné l'est dès que `r ≠ 0`.
 *
 * Story 101-9b (#2050) — **une facture seule** se règle par ce geste quand elle porte un écart
 * non nul dans le plafond, ou des frais de rappel qui absorbent tout l'écart (`enoughInvoices`,
 * seule définition). `gapTreatment` choisit comment l'écart se traite (un compte, ou la perte
 * sur débiteur d'une facture client payée en moins au-delà du seuil) ; `prefillAccount` le
 * compte proposé ; `settleWithLoss` enchaîne les gestes existants de la perte. Le seuil ne
 * joue qu'ici : le serveur ne le lit jamais.
 *
 * Story 116-2a (#223) — **un loyer seul, payé en moins**, suit une autre règle (`gapTreatment`) :
 * Kesh demande s'il faut garder ou abandonner une petite différence (`ask`), et laisse dû le reste
 * au-delà (`partial`). `settleKeepingRest` enregistre le paiement et garde le reste dû.
 *
 * #2370 (D5) — le règlement d'une facture ne connaît pas la transaction : avant de payer,
 * `settleKeepingRest` relit donc les écritures semblables et s'arrête (`already-booked`) si l'une
 * d'elles n'était pas sur la ligne.
 */
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import {
	getInvoice,
	getInvoiceSettings,
	settleInvoice,
	writeOffInvoice,
} from '$lib/features/invoices/invoices.api';
import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';
import { formatAmountString } from '$lib/features/open-items/open-items-labels';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { isApiError, SESSION_RENEWAL_TIMEOUT } from '$lib/shared/utils/api-error';
import { getLinkCandidates, linkTransaction } from './reconciliation.api';
import { counterpartyAccounts, keepOfferedCounterparty } from './reconciliation-counterparties';

/** Unités par franc : un montant se lit en 1/10 000. */
export const UNITS_PER_UNIT = 10_000n;

/** Unités d'un centime. */
const CENTIME = 100n;

/** Le demi-centime, borne de l'arrondi automatique (`|d| < 50`). */
const HALF_CENTIME = 50n;

/**
 * Un montant décimal (`"-1250.00"`, `"10.0050"`) en unités de 1/10 000, ou `null` s'il est
 * illisible : forme `-?\d+(\.\d{1,4})?`, plus de quatre décimales refusées.
 */
export function parseUnits(value: string | null | undefined): bigint | null {
	if (typeof value !== 'string') return null;
	const m = /^(-?)(\d+)(?:\.(\d{1,4}))?$/.exec(value.trim());
	if (!m) return null;
	const [, sign, whole, frac = ''] = m;
	const units = BigInt(whole) * UNITS_PER_UNIT + BigInt(frac.padEnd(4, '0'));
	return sign === '-' ? -units : units;
}

/** La valeur absolue d'un `bigint`. */
function abs(u: bigint): bigint {
	return u < 0n ? -u : u;
}

/**
 * Des unités en texte, à `decimals` décimales (2 ou 4), sans signe pour un montant positif ou
 * nul, `-` devant un montant négatif. À deux décimales, la fraction sous le centime est
 * **arrondie** (demi en s'éloignant de zéro) — l'appelant n'y passe que des multiples de 100.
 */
export function formatUnits(units: bigint, decimals: 2 | 4 = 2): string {
	const negative = units < 0n;
	let a = abs(units);
	if (decimals === 2) a = ((a + HALF_CENTIME) / CENTIME) * CENTIME;
	const whole = a / UNITS_PER_UNIT;
	const frac = (a % UNITS_PER_UNIT).toString().padStart(4, '0').slice(0, decimals);
	return `${negative && a !== 0n ? '-' : ''}${whole.toString()}.${frac}`;
}

/** Comme `formatUnits`, avec `+` devant un montant strictement positif (l'arrondi signé). */
export function formatSignedUnits(units: bigint, decimals: 2 | 4 = 4): string {
	return units > 0n ? `+${formatUnits(units, decimals)}` : formatUnits(units, decimals);
}

/**
 * Le reste dû d'une facture tel que l'écran l'affiche : **brut** (quatre décimales) s'il porte
 * une fraction de centime, au centime sinon — la somme affichée est alors celle qui est
 * comparée (fiche, D3). Avec le séparateur de milliers : un texte d'écran, jamais relu.
 */
export function displayDue(raw: string): string {
	const u = parseUnits(raw);
	return u === null ? raw : displayUnits(u);
}

/** `displayDue` pour un montant déjà en unités. */
export function displayUnits(units: bigint): string {
	return formatAmountString(formatTotal(units));
}

/** Un montant en unités, au centime s'il n'a pas de fraction de centime, brut sinon. */
export function formatTotal(units: bigint): string {
	return units % CENTIME === 0n ? formatUnits(units, 2) : formatUnits(units, 4);
}

/** `d` décomposé : frais de rappel encaissés, écart au centime `e` et arrondi `r = d − e`. */
export interface Decomposition {
	/** `|montant|`, en unités. */
	transaction: bigint;
	/** `Σ amountDueRaw`, en unités. */
	total: bigint;
	/**
	 * Story 67-1b (#401, AC 7) — les frais de rappel que l'excédent encaisse, au centime
	 * (multiple de 100) ; `0` sans excédent, ou pour un groupe fournisseur.
	 */
	fees: bigint;
	/** Story 67-1b — la part de chaque facture (identifiant → unités), sans les parts nulles. */
	feesByInvoice: Map<number, bigint>;
	/** `d = transaction − total − fees` : la différence **nette** des frais. */
	difference: bigint;
	/** `e`, multiple de 100. */
	gap: bigint;
	/** `r = d − e`, `|r| ≤ 50`. */
	rounding: bigint;
}

/** `e` = `d` arrondi au centime, demi-centime en s'éloignant de zéro. */
export function gapOf(difference: bigint): bigint {
	const e = ((abs(difference) + HALF_CENTIME) / CENTIME) * CENTIME;
	return difference < 0n ? -e : e;
}

/** Story 67-1b — les frais de rappel non encaissés d'une facture imputée. */
export interface InvoiceReminderFees {
	invoiceId: number;
	/** `unpaidReminderFees` de la candidate, au centime ; absent ou `null` : zéro. */
	unpaidReminderFees?: string | null;
}

/**
 * Décompose l'écart d'un groupe. `null` si un montant est illisible (l'écran n'envoie rien
 * qu'il ne sait pas calculer).
 *
 * Story 67-1b (#401, AC 7) — la règle des frais du serveur (`allocate_group_fees`,
 * `group_difference`, 67-1a ; `docs/api-external.md`, « Les frais de rappel du groupe ») :
 * l'excédent `e₀ = |montant| − Σ restes dus bruts`, arrondi **une fois** au centime (comme
 * `gapOf`), **sans plafond** ; s'il est positif, `frais = min(e₀, Σ frais non encaissés)`,
 * répartis dans l'ordre des identifiants de facture croissants, chacune à concurrence de ses
 * frais ; puis `d = |montant| − Σ restes dus bruts − frais`, dont se tirent l'écart et
 * l'arrondi. Seul cet écart **résiduel** passe le plafond et demande un compte.
 */
export function decompose(
	transactionAmount: string,
	rawDues: readonly string[],
	invoiceFees: readonly InvoiceReminderFees[] = [],
): Decomposition | null {
	const signed = parseUnits(transactionAmount);
	if (signed === null) return null;
	let total = 0n;
	for (const raw of rawDues) {
		const u = parseUnits(raw);
		if (u === null) return null;
		total += u;
	}
	const transaction = abs(signed);
	const owed: { invoiceId: number; units: bigint }[] = [];
	for (const f of invoiceFees) {
		if (f.unpaidReminderFees === null || f.unpaidReminderFees === undefined) continue;
		const u = parseUnits(f.unpaidReminderFees);
		if (u === null) return null;
		if (u > 0n) owed.push({ invoiceId: f.invoiceId, units: u });
	}
	const excess = gapOf(transaction - total);
	const feesByInvoice = new Map<number, bigint>();
	let fees = 0n;
	if (excess > 0n) {
		let left = excess;
		for (const o of owed.sort((a, b) => a.invoiceId - b.invoiceId)) {
			if (left === 0n) break;
			const take = o.units < left ? o.units : left;
			feesByInvoice.set(o.invoiceId, take);
			fees += take;
			left -= take;
		}
	}
	const difference = transaction - total - fees;
	const gap = gapOf(difference);
	return { transaction, total, fees, feesByInvoice, difference, gap, rounding: difference - gap };
}

/** La famille du règlement : clients pour un crédit, fournisseurs pour un débit (C-43-15). */
export type GroupFamily = 'client' | 'supplier';

/** Le sens de l'écart, qui choisit le libellé et le préremplissage (C-43-26). */
export type GapSense = 'client-under' | 'client-over' | 'supplier-over' | 'supplier-under';

/**
 * Le sens d'un écart non nul : client, `e < 0` moins-payé, `e > 0` trop-perçu ; fournisseur,
 * `e > 0` débit supérieur aux factures, `e < 0` débit inférieur. `null` si `e = 0`.
 */
export function gapSense(family: GroupFamily, gap: bigint): GapSense | null {
	if (gap === 0n) return null;
	if (family === 'client') return gap < 0n ? 'client-under' : 'client-over';
	return gap > 0n ? 'supplier-over' : 'supplier-under';
}

/** Les comptes désignés qui préremplissent le compte de l'écart. */
export interface DesignatedAccounts {
	roundingAccountId: number | null;
	bankFeesAccountId: number | null;
	/** Le compte de pertes sur créances : sert la phrase de la perte (Story 101-9b). */
	badDebtAccountId?: number | null;
}

/**
 * Ce que le traitement d'un écart lit des réglages de facturation : les comptes désignés, les
 * réglages entiers (pour `missingAccount`), le seuil et le plafond de l'écart.
 */
export interface DifferenceAccountContext {
	designated: DesignatedAccounts;
	settings: InvoiceSettingsResponse;
	threshold: string | null;
	maxDifference: string | null;
}

/**
 * Story 101-9c — **une lecture** des réglages pour la fenêtre du règlement groupé et le panneau
 * de la liste : relus à chaque ouverture (101-9a), jamais envoyés. Illisibles : `null` (aucun
 * compte proposé, jamais la perte).
 */
export async function loadDifferenceAccountContext(): Promise<DifferenceAccountContext | null> {
	try {
		const s = await getInvoiceSettings();
		return {
			designated: {
				roundingAccountId: s.defaultRoundingAccountId,
				bankFeesAccountId: s.defaultBankFeesAccountId,
				badDebtAccountId: s.defaultBadDebtAccountId,
			},
			settings: s,
			threshold: s.differenceRoundingThreshold ?? null,
			maxDifference: s.groupSettlementMaxDifference ?? null,
		};
	} catch {
		return null;
	}
}

/**
 * Comment l'écart résiduel se traite : par un compte, par la perte sur débiteur, ou, pour un loyer
 * seul payé en moins (Story 116-2a), en demandant (`ask`) ou en laissant le reste dû (`partial`).
 */
export type GapTreatment = { kind: 'account' } | { kind: 'loss' } | { kind: 'ask' } | { kind: 'partial' };

/** Ce que la règle du loyer lit de plus : le genre de la facture seule, et le plafond de l'écart. */
export interface RentGap {
	/** `leaseKind` de la candidate ; `rent` pour un loyer. */
	leaseKind: string | null | undefined;
	/** `null` : illisible. */
	maxDifference: string | null | undefined;
}

/** Une facture née d'un bail est-elle un loyer ? Un décompte de charges n'en est pas un. */
export function isRent(leaseKind: string | null | undefined): boolean {
	return leaseKind === 'rent';
}

/** Le seul cas de la règle du loyer (Story 116-2a, AC-7) : **une** facture, de loyer, payée en moins. */
export function isUnderpaidRent(
	family: GroupFamily,
	gap: bigint,
	count: number,
	leaseKind: string | null | undefined,
): boolean {
	return isRent(leaseKind) && family === 'client' && gap < 0n && count === 1;
}

/** `|e| ≤ seuil` (borne incluse, en plus ou en moins) ; `null` si le seuil est illisible. */
function withinThreshold(gap: bigint, threshold: string | null | undefined): boolean | null {
	const t = parseUnits(threshold);
	return t === null ? null : abs(gap) <= t;
}

/**
 * Story 101-9b (Q-e, Q-f, Q-j) — **la seule définition** du traitement de l'écart résiduel `e`
 * (après les frais de rappel) : la **perte sur débiteur** pour **une seule** facture client
 * payée en moins au-delà du seuil ; un **compte** dans tous les autres cas. Un seuil illisible
 * donne toujours un compte : la perte suppose de savoir que l'écart dépasse le seuil.
 *
 * Story 116-2a (AC-7) — un loyer seul payé en moins ne va jamais en perte : `ask` si l'écart ne
 * dépasse ni le seuil ni le plafond (bornes comprises), `partial` sinon, ou si l'un des deux est
 * illisible.
 */
export function gapTreatment(
	family: GroupFamily,
	gap: bigint,
	count: number,
	threshold: string | null | undefined,
	rent: RentGap | null = null,
): GapTreatment {
	const within = withinThreshold(gap, threshold);
	if (rent !== null && isUnderpaidRent(family, gap, count, rent.leaseKind)) {
		const max = parseUnits(rent.maxDifference);
		return within === true && max !== null && abs(gap) <= max ? { kind: 'ask' } : { kind: 'partial' };
	}
	if (within === false && family === 'client' && gap < 0n && count === 1) return { kind: 'loss' };
	return { kind: 'account' };
}

/**
 * Le compte proposé quand le traitement est un compte (C-43-26, Q-a, Q-g, Q-j) : l'**arrondi**
 * jusqu'au seuil (borne incluse) ; au-delà, les **frais bancaires** pour un fournisseur payé plus,
 * **aucun** compte ailleurs (client dans les deux sens, fournisseur payé moins). Seulement si le
 * compte figure dans la liste du sélecteur (actif, imputable, hors banque, #1000) ; sinon, ou
 * si un réglage est illisible, `null` : champ vide, **jamais de repli** sur un autre compte.
 *
 * Story 116-2a (AC-9) — `severalWithRent` : plusieurs factures, dont un loyer. Payées en moins, aucun
 * compte n'est proposé, à l'utilisateur de le choisir.
 */
export function prefillAccount(
	family: GroupFamily,
	gap: bigint,
	designated: DesignatedAccounts | null,
	threshold: string | null | undefined,
	accounts: readonly AccountResponse[],
	bankLedgerAccountId: number | null,
	severalWithRent = false,
): number | null {
	if (gap === 0n || designated === null) return null;
	if (severalWithRent && family === 'client' && gap < 0n) return null;
	const within = withinThreshold(gap, threshold);
	if (within === null) return null;
	let id: number | null = null;
	if (within) id = designated.roundingAccountId;
	else if (family === 'supplier' && gap > 0n) id = designated.bankFeesAccountId;
	if (id === null) return null;
	return counterpartyAccounts(accounts, bankLedgerAccountId).some((a) => a.id === id) ? id : null;
}

/**
 * Le choix de l'utilisateur dans le sélecteur du compte de l'écart. `byUser` se pose à toute
 * sélection (même du compte prérempli) et au vidage du champ ; tant qu'il est posé, le choix
 * reste — un compte, ou le champ vide —, quel que soit le signe de l'écart (fiche, D2 bis ;
 * le vidage, revue P1, C-e433-13).
 */
export interface AccountChoice {
	byUser: boolean;
	accountId: number | null;
}

/** Aucun choix : le préremplissage s'applique. */
export const NO_CHOICE: AccountChoice = { byUser: false, accountId: null };

/**
 * Le choix après un geste dans le sélecteur ; `null` = champ vidé par l'utilisateur, qui reste
 * vide (le « × » a un effet réel, revue P1, C-e433-13) jusqu'à ce qu'il choisisse un compte.
 */
export function selectAccount(id: number | null): AccountChoice {
	return { byUser: true, accountId: id };
}

/** Le plafond du nombre de factures d'un règlement groupé (43-1a, `too_many`). */
export const MAX_GROUP_INVOICES = 50;

/**
 * Le compte effectivement montré et envoyé (choix C-e433-3) : le choix de l'utilisateur s'il
 * en a fait un — retiré s'il est sorti de la liste (`keepOfferedCounterparty`, #1000) —,
 * sinon le préremplissage du sens courant.
 */
export function effectiveDifferenceAccount(
	choice: AccountChoice,
	prefill: number | null,
	accounts: readonly AccountResponse[],
	bankLedgerAccountId: number | null,
): number | null {
	if (!choice.byUser) return prefill;
	return keepOfferedCounterparty(choice.accountId, accounts, bankLedgerAccountId);
}

/** Ce qui retient *Enregistrer*, dans l'ordre où l'écran le dit. */
export type SubmitBlock =
	| 'too-few'
	| 'unreadable'
	| 'rounding-not-configured'
	| 'gap-too-large'
	| 'account-required'
	| 'loss-missing-bad-debt-account'
	| 'loss-missing-rounding-account'
	| 'rest-settings-pending'
	| 'rest-answer-required';

/** La réponse à la question du loyer payé en moins (Story 116-2a) : garder le reste dû, ou l'abandonner. */
export type RestAnswer = 'keep' | 'drop';

/** Les entrées de `submitBlock`. */
export interface SubmitInput {
	/** Le nombre de factures imputées. */
	count: number;
	decomposition: Decomposition | null;
	/** Le plafond lu de la réponse de la recherche ; `null` tant qu'aucune n'est arrivée. */
	maxDifference: string | null;
	/**
	 * Le compte d'arrondi désigné : `true` désigné, `false` non désigné, `null` inconnu
	 * (réglages illisibles — le serveur tranche, choix C-e433-2).
	 */
	roundingDesignated: boolean | null;
	/** Le compte de l'écart effectif. */
	differenceAccountId: number | null;
	/**
	 * Le serveur a refusé l'envoi faute de compte de l'écart (`difference_account_required`) :
	 * le compte est demandé même si l'écart calculé à l'écran est nul (montants changés entre la
	 * recherche et l'envoi, relecture impossible — revue P2, L-1).
	 */
	serverWantsAccount?: boolean;
	/** Story 101-9b — le traitement de l'écart ; absent : un compte. */
	treatment?: GapTreatment['kind'];
	/** Story 101-9b — ce que `missingAccount` dit manquer pour la perte (réglages lus). */
	lossMissing?: 'nature' | 'rounding' | null;
	/** Story 116-2a — un loyer seul est payé en moins et les réglages ne sont pas encore lus. */
	restSettingsPending?: boolean;
	/** Story 116-2a — la réponse, quand `treatment` vaut `ask` ; `null` : rien de coché. */
	restAnswer?: RestAnswer | null;
}

/**
 * Story 101-9b — **la seule définition** de la pièce seule dont les frais de rappel absorbent
 * tout l'écart (`e = 0`, `fees > 0`) : elle se règle sans compte, et aucun compte n'est envoyé
 * (revue de code P2, H1, décision de Guy du 2026-12-13 ; le serveur l'admet sans compte et
 * demande un compte si un écart réapparaît).
 */
function isFeesOnlyPiece(count: number, decomposition: Decomposition | null): boolean {
	return (
		count === 1 && decomposition !== null && decomposition.gap === 0n && decomposition.fees > 0n
	);
}

/**
 * Story 101-9b — **la seule définition** de « assez de factures » : deux au moins ; **une seule**
 * quand l'écart résiduel est non nul **et** dans le plafond (le plafond lu), ou nul avec des frais
 * de rappel qui absorbent tout l'écart. Le plafond ne joue pas quand `e = 0`, comme le serveur, ni
 * pour un loyer dont le reste demeure dû (`partial`, Story 116-2a) : rien n'y va à un compte d'écart.
 */
export function enoughInvoices(
	count: number,
	decomposition: Decomposition | null,
	maxDifference: string | null,
	treatment: GapTreatment['kind'] = 'account',
): boolean {
	if (count >= 2) return true;
	if (count !== 1 || decomposition === null) return false;
	if (treatment === 'partial') return true;
	if (decomposition.gap === 0n) return isFeesOnlyPiece(count, decomposition);
	const max = parseUnits(maxDifference);
	return max !== null && abs(decomposition.gap) <= max;
}

/**
 * **Toutes** les causes qui empêchent l'envoi, dans l'ordre où l'écran les dit ; vide si
 * *Enregistrer* est actif (fiche, D3) : assez de factures (`enoughInvoices`) ; si `r ≠ 0`, un
 * compte d'arrondi désigné ; si `e ≠ 0`, `|e| ≤ maxDifference` et un compte choisi (ou, pour la
 * perte, les comptes de `missingAccount`). Avec `e = 0`, le plafond ne joue pas, même réglé à
 * 0.00, comme le serveur. Une cause n'en masque aucune autre (revue P1, A M-1, E-M1), sauf
 * deux cas où rien d'autre ne peut se calculer : une facture seule qui n'a pas assez de raisons
 * d'être réglée ici ne dit que `too-few` (l'écran n'annonce alors aucun écart), et une
 * décomposition illisible ne dit que `unreadable`. Le compte de produit des frais de rappel ne
 * retient jamais *Enregistrer* : non désigné, le serveur refuse et l'écran le dit.
 *
 * Story 116-2a (AC-8) — un loyer seul payé en moins : *Enregistrer* attend les réglages, puis, si
 * Kesh demande, la réponse. Gardé dû, le reste ne connaît ni plafond, ni compte, ni arrondi ;
 * abandonné, il suit la règle du compte.
 */
export function submitBlocks(input: SubmitInput): SubmitBlock[] {
	const blocks: SubmitBlock[] = [];
	const dec = input.decomposition;
	if (input.restSettingsPending) return ['rest-settings-pending'];
	if (input.treatment === 'partial') return [];
	if (input.treatment === 'ask' && input.restAnswer !== 'drop') {
		return input.restAnswer === 'keep' ? [] : ['rest-answer-required'];
	}
	const enough = enoughInvoices(input.count, dec, input.maxDifference, input.treatment);
	if (!enough) blocks.push('too-few');
	if (input.count === 1 && !enough) return blocks;
	if (dec === null) return [...blocks, 'unreadable'];
	if (dec.rounding !== 0n && input.roundingDesignated === false) blocks.push('rounding-not-configured');
	if (dec.gap !== 0n) {
		const max = parseUnits(input.maxDifference);
		// Revue P2 (M-1) : un plafond encore non lu (`null` pendant le chargement) n'est pas un
		// montant illisible ; sous deux factures, l'écran n'annonce rien de l'écart.
		if (max === null) {
			if (enough) blocks.push('unreadable');
		} else if (abs(dec.gap) > max) blocks.push('gap-too-large');
		else if (enough) {
			if (input.treatment === 'loss') {
				if (input.lossMissing === 'nature') blocks.push('loss-missing-bad-debt-account');
				else if (input.lossMissing === 'rounding') blocks.push('loss-missing-rounding-account');
			} else if (input.differenceAccountId === null) blocks.push('account-required');
		}
	} else if (input.serverWantsAccount && input.differenceAccountId === null && enough) {
		blocks.push('account-required');
	}
	return blocks;
}

/** La première cause qui empêche l'envoi, ou `null` si *Enregistrer* est actif. */
export function submitBlock(input: SubmitInput): SubmitBlock | null {
	return submitBlocks(input)[0] ?? null;
}

/** Le numéro affichable d'une candidate : numéro client, numéro interne, à défaut celui du fournisseur. */
export function candidateNumber(c: {
	kind: 'invoice' | 'supplier_invoice';
	id: number;
	number?: string | null;
	internalNumber?: string | null;
	supplierInvoiceNumber?: string | null;
}): string {
	const n =
		c.kind === 'invoice' ? c.number : (c.internalNumber ?? c.supplierInvoiceNumber ?? null);
	return n !== null && n !== undefined && n.trim() !== '' ? n : `#${c.id}`;
}

// ---------------------------------------------------------------------------
// Story 101-9b (#2050, Q-e, Q-f, Q-m) — la perte d'un client qui paie moins
// ---------------------------------------------------------------------------

/**
 * La date de paiement d'une transaction : sa date de valeur, à défaut sa date de comptabilisation
 * — la règle de `payment_date` du serveur (`repositories/reconciliation.rs`), **une** définition
 * pour la fenêtre et la liste des propositions.
 */
export function paymentDateOf(transaction: {
	valueDate?: string | null;
	bookingDate: string;
}): string {
	return transaction.valueDate ?? transaction.bookingDate;
}

/** Ce que rend un enchaînement : réussi, ou l'issue qui dit où il s'est arrêté. */
export type LossOutcome =
	| { status: 'done' }
	| { status: 'unconfirmed' }
	/** #2370 (D5) — une écriture semblable que la ligne n'a pas montrée : rien n'est écrit. */
	| { status: 'already-booked' }
	| { status: 'payment-refused'; reason: string }
	| { status: 'link-already-reconciled'; remaining: string }
	| { status: 'link-failed'; reason: string; remaining: string }
	| { status: 'write-off-failed'; reason: string; remaining: string }
	/**
	 * Revue de code P1 de la 101-9c (H1) — le paiement est écrit, mais le reste dû relu avant le
	 * solde n'est plus celui qu'on attendait (`remaining`) : rien n'est passé en perte. `amountDue` :
	 * le reste dû relu, tel que le serveur l'a rendu.
	 */
	| { status: 'amount-changed'; remaining: string; amountDue: string };

/**
 * Un refus **sûr** du serveur, ou `null` : l'issue est alors non confirmée, le serveur ayant pu
 * écrire.
 *
 * Est sûre toute réponse 4xx **structurée** (`{ error: { code, … } }`), quel que soit son code :
 * le règlement, le rattachement et le solde écrivent chacun dans **une** transaction, dont le
 * commit est la dernière opération ; une erreur d'après le commit, ou du commit lui-même, est un
 * 5xx. Aucun code 4xx n'est donc ambigu, et il n'y a pas de liste à tenir (Story 87-7c, revue P2 :
 * deux listes de codes cachaient des refus). Restent non confirmés : réseau, délai, 5xx, et un 4xx
 * sans code (`UNKNOWN_ERROR`), qui peut venir d'un relais.
 *
 * Est sûre aussi, malgré son statut 0, l'erreur `SESSION_RENEWAL_TIMEOUT` (Story 120-5b, #2288) :
 * la requête a reçu un 401, rien n'a été exécuté ; seule la session n'a pas été prolongée à temps.
 */
export function netRefusal(e: unknown): { code: string; reason: string } | null {
	if (!isApiError(e)) return null;
	const renewalTimeout = e.code === SESSION_RENEWAL_TIMEOUT;
	if (!renewalTimeout && (e.status < 400 || e.status >= 500 || e.code === 'UNKNOWN_ERROR')) return null;
	return { code: e.code, reason: typeof e.message === 'string' ? e.message : e.code };
}

/** Ce que rend la relecture d'une facture contre le reste dû attendu. */
type DueReading =
	| { kind: 'same'; version: number }
	| { kind: 'changed'; amountDue: string }
	| { kind: 'unreadable' };

/**
 * **La relecture unique** d'une facture avant un geste qui suppose son reste dû : sa `version`, et
 * son `amountDue` comparé **numériquement** (`parseUnits`, jamais le texte) par `same`. Toute
 * réponse sans `version` ou sans reste dû lisible, et tout échec de lecture, sont `unreadable` :
 * aucun refus net à la relecture. Employée avant le paiement (`settleWithLoss`, étape 1) et avant
 * le solde (`writeOffAfterPayment`).
 */
async function readInvoiceDue(invoiceId: number, same: (due: bigint) => boolean): Promise<DueReading> {
	try {
		const inv = await getInvoice(invoiceId);
		const due = parseUnits(inv?.amountDue);
		if (typeof inv?.version !== 'number' || due === null) return { kind: 'unreadable' };
		return same(due) ? { kind: 'same', version: inv.version } : { kind: 'changed', amountDue: inv.amountDue as string };
	} catch {
		return { kind: 'unreadable' };
	}
}

/**
 * Les étapes 5 et 6 : relit la facture (sa `version` a monté avec le règlement), **compare son
 * reste dû à `remaining`**, puis la solde « perte sur débiteur » au compte désigné, TVA corrigée par
 * le serveur. Exportée pour la liste des propositions (101-9c), qui paie dans son lot puis solde :
 * jamais un second paiement.
 *
 * `remaining` : le reste que le paiement devait laisser ouvert — l'écart que l'utilisateur a vu et
 * confirmé. Le serveur solde **tout** le reste dû, sans le borner : s'il diffère de `remaining`
 * (un règlement annulé ailleurs entre l'affichage et le solde, revue de code P1 de la 101-9c, H1),
 * rien n'est soldé et l'issue est `amount-changed`. La comparaison se fait **au centime**, arrondi
 * comme le serveur arrondit le reste dû qu'il propose (demi-centime en s'éloignant de zéro) : le
 * reste d'une ligne de la liste est au centime, celui d'une facture peut porter une fraction.
 */
export async function writeOffAfterPayment(
	invoiceId: number,
	settledOn: string,
	remaining: string,
): Promise<Extract<LossOutcome, { status: 'done' | 'unconfirmed' | 'write-off-failed' | 'amount-changed' }>> {
	const expected = parseUnits(remaining);
	if (expected === null) return { status: 'unconfirmed' };
	const reading = await readInvoiceDue(invoiceId, (due) => gapOf(due) === gapOf(expected));
	if (reading.kind === 'unreadable') return { status: 'unconfirmed' };
	if (reading.kind === 'changed') {
		return { status: 'amount-changed', remaining, amountDue: reading.amountDue };
	}
	const version = reading.version;
	try {
		const r = await writeOffInvoice(invoiceId, { nature: 'bad_debt', settledOn, version });
		if (r === undefined || r === null || typeof r !== 'object') return { status: 'unconfirmed' };
		return { status: 'done' };
	} catch (e) {
		const refus = netRefusal(e);
		if (refus === null) return { status: 'unconfirmed' };
		return { status: 'write-off-failed', reason: refus.reason, remaining };
	}
}

/** Les entrées de `settleWithLoss`. */
export interface SettleWithLossInput {
	/** Le compte bancaire de la fenêtre (le compte de la transaction). */
	bankAccountId: number;
	bankTransactionId: number;
	/** `amount` signé du relevé ; `valueDate` et `bookingDate` pour la date de paiement. */
	transaction: { amount: string; valueDate?: string | null; bookingDate: string };
	invoiceId: number;
	/** Le reste dû que la fenêtre a affiché (`amountDueRaw` de la facture imputée). */
	displayedAmountDue: string;
	/** #2370 (D5) — les écritures semblables que la ligne a montrées (`seenEntryIds`). */
	seenEntryIds: number[];
}

/**
 * Story 101-9b (Q-f, Q-m) — la perte d'un client qui paie moins, **par des gestes qui existent
 * déjà et où l'utilisateur a désigné la facture** (la garde de score de l'acceptation n'est pas
 * touchée), dans cet ordre : (1) relecture de la facture (`version`) et **comparaison numérique**
 * de son reste dû à l'affiché ; (1 bis) relecture des écritures semblables à la transaction, #2370 ;
 * (2) règlement par virement ; (3) candidates du rattachement,
 * celle du règlement neuf par `journalEntryId` ; (4) rattachement ; (5, 6) `writeOffAfterPayment`,
 * dont la relecture compare à son tour le reste dû au reste attendu (affiché − payé).
 *
 * Aucune compensation, aucun nouvel essai ; chaque issue qui n'est pas un refus sûr (`netRefusal`)
 * est `unconfirmed`. **Jamais** `acceptProposals` dans ce chemin.
 */
export async function settleWithLoss(input: SettleWithLossInput): Promise<LossOutcome> {
	const paid = await settleKeepingRest(input);
	if (paid.status !== 'done') return paid;
	// (5, 6) Le solde du reste.
	return writeOffAfterPayment(input.invoiceId, paymentDateOf(input.transaction), paid.remaining);
}

/** Ce que rend le paiement seul : réussi, avec ce qui reste dû, ou l'issue qui dit où il s'est arrêté. */
export type PartialOutcome =
	| { status: 'done'; remaining: string }
	| Exclude<LossOutcome, { status: 'done' | 'write-off-failed' | 'amount-changed' }>;

/**
 * Story 116-2a (AC-8) — les étapes 1 à 4 de `settleWithLoss`, **sans la perte** : le paiement
 * s'enregistre en règlement partiel et se rattache à la transaction ; le reste demeure dû.
 */
export async function settleKeepingRest(input: SettleWithLossInput): Promise<PartialOutcome> {
	const { bankAccountId, bankTransactionId, invoiceId } = input;
	const settledOn = paymentDateOf(input.transaction);
	const paid = parseUnits(input.transaction.amount);
	const shown = parseUnits(input.displayedAmountDue);
	if (paid === null || shown === null) return { status: 'unconfirmed' };
	const amount = formatUnits(abs(paid));
	const remaining = formatTotal(shown - abs(paid));

	// (1) Relecture : `version` et reste dû, égal à l'affiché à l'unité près.
	const reading = await readInvoiceDue(invoiceId, (due) => due === shown);
	if (reading.kind !== 'same') return { status: 'unconfirmed' };
	const version = reading.version;

	// (1 bis) #2370 (D5) — une écriture semblable passée depuis la lecture de la liste ? Rien n'est
	// encore écrit : un refus net se dit comme un paiement refusé.
	try {
		const c = await getLinkCandidates(bankTransactionId);
		if (!Array.isArray(c?.similarEntryIds)) return { status: 'unconfirmed' };
		if (c.similarEntryIds.some((id) => !input.seenEntryIds.includes(id))) {
			return { status: 'already-booked' };
		}
	} catch (e) {
		return paymentFailure(e);
	}

	// (2) Le paiement s'enregistre en règlement partiel.
	let journalEntryId: number;
	try {
		const r = await settleInvoice(invoiceId, {
			settlementType: 'bank_transfer',
			bankAccountId,
			amount,
			settledOn,
			version,
		});
		if (typeof r?.journalEntryId !== 'number') return { status: 'unconfirmed' };
		journalEntryId = r.journalEntryId;
	} catch (e) {
		return paymentFailure(e);
	}

	// (3) La candidate du rattachement : celle de l'écriture du règlement.
	let settlementId: number;
	try {
		const c = await getLinkCandidates(bankTransactionId);
		if (!Array.isArray(c?.candidates)) return { status: 'unconfirmed' };
		const mine = c.candidates.find((x) => x.journalEntryId === journalEntryId);
		if (mine === undefined) {
			return { status: 'link-failed', reason: NO_CANDIDATE_REASON(), remaining };
		}
		settlementId = mine.settlementId;
	} catch (e) {
		return linkFailure(e, remaining);
	}

	// (4) Le rattachement, sans écriture.
	try {
		const l = await linkTransaction(bankTransactionId, settlementId);
		if (l === undefined || l === null || typeof l !== 'object') return { status: 'unconfirmed' };
	} catch (e) {
		return linkFailure(e, remaining);
	}
	return { status: 'done', remaining };
}

/**
 * La phrase de l'issue `amount-changed` (revue de code P1 de la 101-9c, H1), une définition pour
 * la fenêtre de la 9b et le bilan de la liste des propositions : le reste dû relu (`amountDue`,
 * affiché comme l'écran affiche un reste dû) et le reste attendu.
 */
export function amountChangedText(remaining: string, amountDue: string): string {
	return i18nMsg(
		'reconciliation-group-loss-amount-changed',
		'Paiement enregistré, mais le reste dû de la facture a changé : { $amountDue } au lieu de { $amount }. Rien n’a été passé en perte ; vérifiez ses règlements depuis sa fiche avant de solder le reste.',
		{ amountDue: displayDue(amountDue), amount: displayDue(remaining) },
	);
}

/**
 * Un motif d'échec sans son point final (revue de code P2, L1). Le motif vient du serveur ou d'un
 * message d'erreur, qui finit ou non par un point : les phrases de bilan qui l'enchâssent
 * (`reconciliation-group-loss-failed`, `…-link-failed`) portent leur propre point, et sans cette
 * normalisation il se doublait (« … . ») ou manquait.
 */
export function reasonWithoutFinalPeriod(reason: string): string {
	const t = reason.trimEnd();
	// Un seul point, et seulement s'il clôt une phrase : « etc.. » garde « etc. », des points de
	// suspension restent tels quels, et un motif réduit à « . » ne devient jamais vide (revue P3, L1).
	return t.length > 1 && t.endsWith('.') && !t.endsWith('..') ? t.slice(0, -1) : t;
}

/**
 * Un compte nommé « numéro nom », `#id` s'il n'est pas dans la liste, `—` sans compte : une
 * définition pour la fenêtre de la 9b et le panneau de la 9c (revue de code P1 de la 9c, L6).
 */
export function accountLabelOf(accounts: readonly AccountResponse[], id: number | null | undefined): string {
	if (id === null || id === undefined) return '—';
	const a = accounts.find((x) => x.id === id);
	return a ? `${a.number} ${a.name}` : `#${id}`;
}

/** L'issue d'un échec du paiement, ou de la lecture qui le précède (#2370). */
function paymentFailure(e: unknown): Exclude<PartialOutcome, { status: 'done' }> {
	const refus = netRefusal(e);
	return refus === null ? { status: 'unconfirmed' } : { status: 'payment-refused', reason: refus.reason };
}

/** L'issue d'un échec du rattachement ou de la lecture de ses candidates. */
function linkFailure(e: unknown, remaining: string): Exclude<PartialOutcome, { status: 'done' }> {
	const refus = netRefusal(e);
	if (refus === null) return { status: 'unconfirmed' };
	if (refus.code === 'RECONCILIATION_TRANSACTION_NOT_PENDING') {
		return { status: 'link-already-reconciled', remaining };
	}
	return { status: 'link-failed', reason: refus.reason, remaining };
}

/** Le motif quand aucune candidate ne porte l'écriture du règlement (texte du domaine). */
function NO_CANDIDATE_REASON(): string {
	return i18nMsg(
		'reconciliation-group-loss-no-candidate',
		'le règlement n’est pas proposé au rattachement',
	);
}
