/**
 * Story 101-9c (#2050) — les lignes à écart de la liste des propositions.
 *
 * Une ligne dont le montant diffère de la facture proposée — une fois les frais de rappel
 * imputés — porte la marque « Écart à traiter » (Q-b, Q-h) ; tant qu'elle est cochée et non
 * traitée, *Accepter* reste grisé (Q-k). Traitée dans le panneau (`GapTreatmentPanel`), elle
 * perd sa marque et part avec les autres : en règlement d'une pièce avec le compte confirmé, ou,
 * pour une perte, en paiement `invoice` suivi du solde `bad_debt` après le lot.
 *
 * **Une définition par règle** : la marque (`proposalGap`), le cas du panneau (`gapPanelCase`),
 * la clé d'un traitement (`treatmentKey`), le prédicat « ligne marquée non traitée »
 * (`isUntreatedGap`, que le bouton grisé, la phrase et le dernier rempart d'`onAccept`
 * emploient), l'élément du lot d'une ligne (`acceptItemOf`) et le solde des pertes après le lot
 * (`settleLossesAfterBatch`). Le calcul de l'écart, son traitement, le compte proposé, la date de
 * paiement et le solde viennent de la 101-9b (`decompose`, `gapTreatment`, `prefillAccount`,
 * `paymentDateOf`, `writeOffAfterPayment`), sans copie. **Jamais `settleWithLoss`** : la ligne est
 * payée dans le lot, un second paiement compterait la banque deux fois.
 *
 * Ces règles sont celles de l'écran : le serveur ne contrôle pas la marque (Q-n), et ne lit
 * jamais le seuil (101-9a, Q-d).
 *
 * Story 116-2a (#223) — **un loyer payé en moins** suit la règle de `gapTreatment` : Kesh demande
 * (`ask`), et la ligne porte la marque ; ou le reste demeure dû (`partial`), et la ligne n'a rien à
 * traiter. `gapToTreat` est le seul prédicat de la marque et du bouton ; il lit les réglages, que la
 * page donne (`RentSettings`).
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatAmountString } from '$lib/features/open-items/open-items-labels';
import type { AcceptProposalInput, ReconciliationCandidate, ReconciliationProposal } from './reconciliation.types';
import {
	decompose,
	formatUnits,
	gapTreatment,
	isUnderpaidRent,
	parseUnits,
	paymentDateOf,
	writeOffAfterPayment,
	type Decomposition,
	type DifferenceAccountContext,
	type GroupFamily,
} from './group-settlement';

/**
 * La marque d'une ligne : `less` (payé moins que dû), `more` (payé plus), avec le payé, le dû
 * et la différence `payé − dû`, en unités de 1/10 000 ; `unreadable` si un montant ne se lit
 * pas (la ligne est marquée : on ne valide pas sans regard ce qu'on ne sait pas lire).
 */
export type ProposalGap =
	| { kind: 'less' | 'more'; paid: bigint; due: bigint; difference: bigint }
	| { kind: 'unreadable' };

/** Une facture, client ou fournisseur ? */
function isInvoice(c: ReconciliationCandidate): boolean {
	return c.candidateType === 'invoice' || c.candidateType === 'supplier_invoice';
}

/** La candidate en tête, si c'est une facture (client ou fournisseur). */
function invoiceCandidate(p: ReconciliationProposal) {
	const c = p.candidates[0];
	return c && isInvoice(c) ? c : null;
}

/** La valeur absolue d'un `bigint`. */
function abs(u: bigint): bigint {
	return u < 0n ? -u : u;
}

/**
 * **La seule définition** de la ligne à écart. Pas de marque (`null`) si et seulement si
 * l'acceptation unitaire règle la ligne exactement : le payé égale le reste dû, ou, avec des
 * frais de rappel non encaissés, le reste dû plus ces frais **entiers** (`SettlesWithFees` ; des
 * frais payés en partie sont refusés par le serveur, la ligne est marquée). Candidate de règle,
 * ligne sans candidate : `null`. Le reste dû est `invoiceAmount` (au centime) ; les frais,
 * `unpaidReminderFees` (`"0.00"`, `null` ou absent : zéro).
 */
export function proposalGap(p: ReconciliationProposal): ProposalGap | null {
	const c = invoiceCandidate(p);
	if (c === null) return null;
	const signed = parseUnits(p.transaction.amount);
	const due = parseUnits(c.invoiceAmount);
	const rawFees = c.unpaidReminderFees;
	const fees = rawFees === null || rawFees === undefined ? 0n : parseUnits(rawFees);
	if (signed === null || due === null || fees === null) return { kind: 'unreadable' };
	const paid = abs(signed);
	if (paid === due || (fees > 0n && paid === due + fees)) return null;
	const difference = paid - due;
	return { kind: difference < 0n ? 'less' : 'more', paid, due, difference };
}

/** Un montant en unités, à l'affichage suisse de la liste (séparateur de milliers). */
function amountText(units: bigint): string {
	return formatAmountString(formatUnits(units));
}

/**
 * La mention neutre d'une ligne marquée : « 99.97 payé pour 100.00 dû (écart de 0.03). » ;
 * `null` pour une ligne illisible (la marque seule le dit) ou sans écart.
 */
export function gapNoticeText(mark: ProposalGap | null): string | null {
	if (mark === null || mark.kind === 'unreadable') return null;
	return i18nMsg(
		'reconciliation-gap-notice',
		'{ $paid } payé pour { $due } dû (écart de { $difference }).',
		{
			paid: amountText(mark.paid),
			due: amountText(mark.due),
			difference: amountText(abs(mark.difference)),
		},
	);
}

/** Le payé, le dû et le reste d'un loyer payé en moins, pour les phrases de la Story 116-2a. */
export function restArgs(mark: ProposalGap | null): { paid: string; due: string; rest: string } | null {
	if (mark === null || mark.kind === 'unreadable') return null;
	return { paid: amountText(mark.paid), due: amountText(mark.due), rest: amountText(abs(mark.difference)) };
}

/** « 1’400.00 payé pour 1’500.00 dû ; il restera 100.00 à payer. » ; `null` si les montants ne se lisent pas. */
export function rentPartialText(mark: ProposalGap | null): string | null {
	const args = restArgs(mark);
	return args === null
		? null
		: i18nMsg(
				'reconciliation-rent-partial',
				'{ $paid } payé pour { $due } dû ; il restera { $rest } à payer.',
				{ paid: args.paid, due: args.due, rest: args.rest },
			);
}

/**
 * Ce qu'une ligne traitée montre : « Écart de 0.03 au compte 6960 … », la perte, ou, pour un loyer
 * dont le reste est gardé dû, la phrase du reste (`mark` : la marque de la ligne).
 */
export function treatedText(t: GapTreatmentChoice, mark: ProposalGap | null = null): string {
	if (t.kind === 'partial') return rentPartialText(mark) ?? '';
	const difference = amountText(abs(t.gap));
	return t.kind === 'account'
		? i18nMsg('reconciliation-gap-treated', 'Écart de { $difference } au compte { $account }.', {
				difference,
				account: t.accountLabel,
			})
		: i18nMsg('reconciliation-gap-treated-loss', 'Écart de { $difference } en perte sur débiteur.', {
				difference,
			});
}

/** La famille de la ligne : fournisseur pour une facture fournisseur, client sinon. */
export function proposalFamily(p: ReconciliationProposal): GroupFamily {
	return invoiceCandidate(p)?.candidateType === 'supplier_invoice' ? 'supplier' : 'client';
}

/**
 * L'écart **résiduel** de la ligne et les frais imputés, par `decompose` de la 101-9b — la règle
 * du serveur pour le règlement d'une pièce que la ligne traitée emprunte (frais d'abord, à
 * concurrence de l'excédent). `null` : montants illisibles, ou pas une facture.
 */
export function proposalGapDecomposition(p: ReconciliationProposal): Decomposition | null {
	const c = invoiceCandidate(p);
	if (c === null || c.invoiceAmount === null) return null;
	const fees =
		c.candidateType === 'invoice' && c.invoiceId !== null
			? [{ invoiceId: c.invoiceId, unpaidReminderFees: c.unpaidReminderFees ?? null }]
			: [];
	return decompose(p.transaction.amount, [c.invoiceAmount], fees);
}

/**
 * Les réglages de facturation que la page a lus pour la règle du loyer : `undefined`, pas encore ;
 * `null`, illisibles (le reste demeure dû).
 */
export type RentSettings = DifferenceAccountContext | null | undefined;

/** La ligne propose-t-elle un loyer payé en moins (Story 116-2a, AC-7) ? */
export function isUnderpaidRentRow(p: ReconciliationProposal): boolean {
	const dec = proposalGapDecomposition(p);
	return dec !== null && isUnderpaidRent(proposalFamily(p), dec.gap, 1, p.candidates[0].leaseKind);
}

/**
 * Le sort du reste d'un loyer payé en moins, par `gapTreatment` : `ask`, `partial`, ou `pending` tant
 * que les réglages ne sont pas lus ; `null` pour toute autre ligne.
 */
export function rentRest(p: ReconciliationProposal, settings: RentSettings): 'ask' | 'partial' | 'pending' | null {
	const dec = proposalGapDecomposition(p);
	if (dec === null || !isUnderpaidRentRow(p)) return null;
	if (settings === undefined) return 'pending';
	const t = gapTreatment(proposalFamily(p), dec.gap, 1, settings?.threshold, {
		leaseKind: p.candidates[0].leaseKind,
		maxDifference: settings?.maxDifference,
	});
	return t.kind === 'ask' ? 'ask' : 'partial';
}

/**
 * **Le prédicat unique** de la marque et du bouton : l'écart de la ligne (`proposalGap`) s'il attend
 * un traitement. Un loyer dont le reste demeure dû n'en attend aucun, quel que soit l'écart.
 */
export function gapToTreat(p: ReconciliationProposal, settings: RentSettings): ProposalGap | null {
	return rentRest(p, settings) === 'partial' ? null : proposalGap(p);
}

/**
 * Ce que le panneau peut faire de la ligne : un **compte** (jusqu'au seuil, ou sans compte
 * proposé au-delà), la **perte** (client payé moins au-delà du seuil, une facture), **trop
 * grand** (l'écart dépasse le plafond lu), ou **hors du panneau** (`window` : montants
 * illisibles, ou écart nul après les frais — frais payés en partie). Un plafond illisible ne
 * retient rien ici : le serveur le contrôle pour le compte, et la perte suppose un seuil lu.
 * Un loyer payé en moins a son propre panneau (`RentRestPanel`), jamais celui-ci.
 */
export type GapPanelCase =
	| { kind: 'account' | 'loss' | 'too-large'; gap: bigint }
	| { kind: 'window' };

export function gapPanelCase(
	p: ReconciliationProposal,
	threshold: string | null | undefined,
	maxDifference: string | null | undefined,
): GapPanelCase {
	const mark = proposalGap(p);
	const dec = proposalGapDecomposition(p);
	if (mark === null || mark.kind === 'unreadable' || dec === null || dec.gap === 0n || isUnderpaidRentRow(p)) {
		return { kind: 'window' };
	}
	const max = parseUnits(maxDifference);
	if (max !== null && abs(dec.gap) > max) return { kind: 'too-large', gap: dec.gap };
	const t = gapTreatment(proposalFamily(p), dec.gap, 1, threshold);
	return { kind: t.kind === 'loss' ? 'loss' : 'account', gap: dec.gap };
}

/**
 * Le traitement retenu d'une ligne (Confirmer) : un compte, la perte, ou, pour un loyer, le reste
 * gardé dû (`partial`, Story 116-2a). `gap` : l'écart résiduel, que la ligne traitée affiche.
 */
export type GapTreatmentChoice =
	| { kind: 'account'; gap: bigint; accountId: number; accountLabel: string }
	| { kind: 'loss'; gap: bigint }
	| { kind: 'partial'; gap: bigint };

/**
 * La clé d'une facture de la ligne : la transaction, la facture, le reste dû et les frais. Ce que
 * l'utilisateur a répondu ne vaut que pour cette clé (Story 116-6 : un choix se cherche ainsi parmi
 * toutes les candidates). `null` : pas une facture.
 */
export function candidateKey(bankTransactionId: number, c: ReconciliationCandidate): string | null {
	if (!isInvoice(c)) return null;
	const id = c.candidateType === 'invoice' ? c.invoiceId : c.supplierInvoiceId;
	return [bankTransactionId, c.candidateType, id, c.invoiceAmount, c.unpaidReminderFees ?? ''].join('|');
}

/**
 * **La clé d'un traitement** : celle de la candidate en tête (`candidateKey`). Qu'elle change (autre
 * facture, autre reste dû, autres frais) et la marque revient. `null` : pas une facture.
 */
export function treatmentKey(p: ReconciliationProposal): string | null {
	const c = invoiceCandidate(p);
	return c === null ? null : candidateKey(p.bankTransactionId, c);
}

/**
 * Le traitement retenu pour la ligne, s'il y en a un pour sa candidate courante. Pour un loyer payé
 * en moins (Story 116-2a, AC-8), il ne sert que si Kesh **demande encore**, et un abandon, que si son
 * compte est toujours celui des différences d'arrondi : un seuil abaissé entre-temps ne laisse partir
 * aucun abandon.
 */
export function treatmentOf(
	p: ReconciliationProposal,
	treatments: ReadonlyMap<string, GapTreatmentChoice>,
	settings?: RentSettings,
): GapTreatmentChoice | undefined {
	const key = treatmentKey(p);
	const t = key === null ? undefined : treatments.get(key);
	const rest = t === undefined ? null : rentRest(p, settings);
	if (rest === null) return t;
	if (rest !== 'ask') return undefined;
	return t?.kind === 'account' && t.accountId !== settings?.designated.roundingAccountId ? undefined : t;
}

/**
 * **Le prédicat unique** « ligne marquée non traitée » : marquée (`gapToTreat`), sans
 * traitement pour sa candidate courante. Une ligne que le panneau ne traite pas (illisible,
 * frais payés en partie, écart trop grand) n'a jamais de traitement : elle le reste. Sans les
 * réglages (`undefined`), un loyer payé en moins compte comme non traité : *Accepter* les attend.
 */
export function isUntreatedGap(
	p: ReconciliationProposal,
	treatments: ReadonlyMap<string, GapTreatmentChoice>,
	settings?: RentSettings,
): boolean {
	return gapToTreat(p, settings) !== null && treatmentOf(p, treatments, settings) === undefined;
}

/** Les traitements gardés, et les lignes (transactions) d'un loyer dont la réponse est tombée. */
export interface CarriedTreatments {
	treatments: Map<string, GapTreatmentChoice>;
	lost: Set<number>;
}

/**
 * Au rechargement (Story 101-9c, AC5) : un traitement ne survit qu'à sa candidate inchangée
 * (`treatmentKey`). Pour un loyer, la réponse tombée se dit (Story 116-2a, AC-8), si la transaction
 * est toujours dans la liste. `before` et `after` : les lignes affichées, avant et après.
 */
export function carryTreatments(
	before: readonly ReconciliationProposal[],
	after: readonly ReconciliationProposal[],
	treatments: ReadonlyMap<string, GapTreatmentChoice>,
): CarriedTreatments {
	const keys = new Set(after.map(treatmentKey));
	const listed = new Set(after.map((p) => p.bankTransactionId));
	const lost = before.filter((p) => {
		const key = treatmentKey(p);
		return (
			key !== null &&
			treatments.has(key) &&
			!keys.has(key) &&
			listed.has(p.bankTransactionId) &&
			isUnderpaidRentRow(p)
		);
	});
	return {
		treatments: new Map([...treatments].filter(([k]) => keys.has(k))),
		lost: new Set(lost.map((p) => p.bankTransactionId)),
	};
}

/** Les réglages relus : les réponses d'un loyer que `treatmentOf` n'admet plus tombent, et se disent. */
export function standingTreatments(
	rows: readonly ReconciliationProposal[],
	treatments: ReadonlyMap<string, GapTreatmentChoice>,
	settings: RentSettings,
): CarriedTreatments {
	const kept = new Map(treatments);
	const lost = new Set<number>();
	for (const p of rows) {
		const key = treatmentKey(p);
		if (key === null || !kept.has(key) || treatmentOf(p, treatments, settings) !== undefined) continue;
		kept.delete(key);
		lost.add(p.bankTransactionId);
	}
	return { treatments: kept, lost };
}

/** L'élément « règle » du lot. */
type RuleAcceptItem = Extract<AcceptProposalInput, { type: 'rule' }>;

/**
 * Les champs de l'élément « règle » au-delà de ceux qu'`acceptItemOf` tire de la
 * candidate — `vatCodeId`, obligatoire depuis l'intégration de la PR #1997 (release/2026-12-18).
 */
export type RuleItemExtras = Omit<RuleAcceptItem, 'type' | 'bankTransactionId' | 'ruleId' | 'counterpartyAccountId'>;

/** Les options d'`acceptItemOf`. */
export interface AcceptItemOptions {
	ruleExtras?: RuleItemExtras;
}

/**
 * **L'élément du lot** d'une ligne cochée (une définition) : sans traitement, la candidate en
 * tête comme avant (`invoice`, `supplier_invoice`, `rule`, `vat_liability`) ; traitée « compte », le règlement
 * d'une pièce avec le compte confirmé (`invoice_group` ou `supplier_invoice_group`) ; traitée
 * « perte », `invoice` (paiement partiel), le solde suivant après le lot ; loyer dont le reste est
 * gardé dû (Story 116-2a), `invoice` aussi, sans rien après. Lève une erreur pour une ligne sans
 * candidate exploitable.
 *
 * `options.ruleExtras` : les champs propres à l'élément « règle » que le composant calcule
 * (revue de code P1, M3). À l'intégration de la PR #1997, `vatCodeId` passe par lui
 * (`{ ruleExtras: { vatCodeId: bodyVatCodeId(…) } }`), jamais par un `map` à côté : la fiche
 * 101-9c, section des recoupements, le dit.
 */
export function acceptItemOf(
	p: ReconciliationProposal,
	treatment: GapTreatmentChoice | undefined,
	options: AcceptItemOptions = {},
): AcceptProposalInput {
	const txId = p.bankTransactionId;
	const c = p.candidates[0];
	if (!c) throw new Error(`No candidate for txId=${txId}`);
	if (c.candidateType === 'rule' && c.ruleId !== null && c.counterpartyAccountId !== null) {
		// `vatCodeId` est obligatoire dans l'élément « règle » (Story 82-5b, AC-3) : sans
		// `ruleExtras`, pas d'élément (fusion de l'Epic 101 dans release/2026-12-18).
		if (!options.ruleExtras) throw new Error(`Missing ruleExtras for txId=${txId}`);
		return {
			type: 'rule',
			bankTransactionId: txId,
			ruleId: c.ruleId,
			counterpartyAccountId: c.counterpartyAccountId,
			...options.ruleExtras,
		};
	}
	if (c.candidateType === 'invoice' && c.invoiceId !== null) {
		if (treatment?.kind === 'account') {
			return {
				type: 'invoice_group',
				bankTransactionId: txId,
				invoiceIds: [c.invoiceId],
				differenceAccountId: treatment.accountId,
			};
		}
		return { type: 'invoice', bankTransactionId: txId, invoiceId: c.invoiceId };
	}
	// Story 30-1b (#686) — une facture fournisseur, pour un débit.
	if (c.candidateType === 'supplier_invoice' && c.supplierInvoiceId !== null) {
		if (treatment?.kind === 'account') {
			return {
				type: 'supplier_invoice_group',
				bankTransactionId: txId,
				supplierInvoiceIds: [c.supplierInvoiceId],
				differenceAccountId: treatment.accountId,
			};
		}
		return { type: 'supplier_invoice', bankTransactionId: txId, supplierInvoiceId: c.supplierInvoiceId };
	}
	// Story tva4b-6 (AC-3) — le paiement d'une dette de TVA : la cible RECOPIÉE de la candidate,
	// jamais saisie ni reconstruite (un `kind` inconnu passe tel quel, C-6-12). Sans écart traitable
	// (`proposalGap` ne lit que les factures) ; fusion de l'Epic 101 dans release/2026-12-18.
	if (c.candidateType === 'vat_liability' && c.vatLiability) {
		return { type: 'vat_liability', bankTransactionId: txId, target: { ...c.vatLiability.target } };
	}
	throw new Error(`Invalid candidate for txId=${txId}`);
}

/** Une ligne « perte » du lot, relevée avant l'envoi. */
export interface LossLine {
	bankTransactionId: number;
	invoiceId: number;
	/** La transaction relevée avant l'envoi : sa date de paiement fait la date du solde. */
	transaction: { valueDate?: string | null; bookingDate: string };
	/**
	 * Le reste que la ligne laisse ouvert (dû − payé), au centime : l'écart que l'utilisateur a
	 * confirmé. Le solde n'a lieu que si le reste dû relu après le paiement lui est égal.
	 */
	remaining: string;
}

/** Un solde qui n'a pas abouti après le paiement : refusé, non confirmé, ou reste dû changé. */
export interface LossFailure {
	bankTransactionId: number;
	invoiceId: number;
	status: 'write-off-failed' | 'unconfirmed' | 'amount-changed';
	/** La raison d'un refus net ; vide sinon. */
	reason: string;
	remaining: string;
	/** Le reste dû relu, pour `amount-changed` seulement. */
	amountDue?: string;
}

/**
 * Après le lot et avant la relecture : solde, **une ligne après l'autre**, chaque ligne « perte »
 * **acceptée** par `writeOffAfterPayment` (101-9b : relecture de la version et du reste dû, comparé
 * à `remaining` ; `write-off` `bad_debt` à la date de paiement). Rend les soldes refusés, non
 * confirmés ou retenus parce que le reste dû a changé, que le bilan du lot dit ; aucune
 * annulation, aucun nouvel essai.
 */
export async function settleLossesAfterBatch(
	lines: readonly LossLine[],
	acceptedTxIds: ReadonlySet<number>,
): Promise<LossFailure[]> {
	const failures: LossFailure[] = [];
	for (const l of lines) {
		if (!acceptedTxIds.has(l.bankTransactionId)) continue;
		const r = await writeOffAfterPayment(l.invoiceId, paymentDateOf(l.transaction), l.remaining);
		if (r.status === 'done') continue;
		failures.push({
			bankTransactionId: l.bankTransactionId,
			invoiceId: l.invoiceId,
			status: r.status,
			reason: r.status === 'write-off-failed' ? r.reason : '',
			remaining: l.remaining,
			...(r.status === 'amount-changed' ? { amountDue: r.amountDue } : {}),
		});
	}
	return failures;
}
