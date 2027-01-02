/**
 * Story 116-6 (#223) — la ligne en attente d'un geste : choisir une facture, confirmer un client.
 *
 * Le serveur dit quand il ne tranche pas (`review`, `row_review` de `routes/reconciliation.rs`) ;
 * l'écran retient la réponse par transaction, avec la **clé** de la facture qu'elle vise
 * (`candidateKey` : transaction, facture, reste dû et frais). Une réponse ne vaut que pour cette
 * facture inchangée ; une confirmation, que pour la question alors posée (`questionOf`).
 *
 * **Une définition par règle** : ce que la ligne attend (`awaitingGesture`, que le bouton grisé, la
 * phrase et la garde d'`onAccept` emploient), la facture choisie mise en tête (`withChoice`, dont
 * suivent le rendu, l'écart, l'envoi et le compte rendu), et le sort des réponses au rechargement
 * (`carryAnswers` : jamais effacées en silence).
 */
import { formatSwissDate } from '$lib/features/reports/reports.api';
import { formatAmountString } from '$lib/features/open-items/open-items-labels';
import type { ReconciliationCandidate, ReconciliationProposal } from './reconciliation.types';
import {
	candidateKey,
	isUntreatedGap,
	treatmentKey,
	type GapTreatmentChoice,
	type RentSettings,
} from './proposal-gap';
import { isRent } from './group-settlement';
import { openRentOf, severalLeases, unitSuffix } from './rent-remaining';

/** La réponse à une ligne : une facture choisie, ou la première confirmée. */
export interface ReviewAnswer {
	kind: 'choice' | 'confirmation';
	invoiceId: number;
	key: string;
	/** Story 116-2c — la question confirmée (`questionOf`) ; un choix de facture vaut pour toutes. */
	question: string;
}

/** Les réponses, par transaction. */
export type ReviewAnswers = ReadonlyMap<number, ReviewAnswer>;

/** Ce que l'écran a retenu : les réponses et les écarts traités. */
export interface GestureState {
	answers: ReviewAnswers;
	treatments: ReadonlyMap<string, GapTreatmentChoice>;
	/** Story 116-2a — les réglages lus pour un loyer payé en moins ; absents : la ligne les attend. */
	settings?: RentSettings;
}

/** Le geste qu'attend une ligne. */
export type AwaitedGesture = 'choose' | 'confirm' | 'gap';

/** La réponse `kind` pour la facture client `invoiceId` de la ligne ; `null` si elle n'est pas candidate. */
export function answerFor(
	p: ReconciliationProposal,
	invoiceId: number,
	kind: ReviewAnswer['kind'],
): ReviewAnswer | null {
	const c = p.candidates.find((x) => x.candidateType === 'invoice' && x.invoiceId === invoiceId);
	const key = c ? candidateKey(p.bankTransactionId, c) : null;
	return key === null ? null : { kind, invoiceId, key, question: questionOf(p) };
}

/** Ce qu'une ligne demande de confirmer : la raison du serveur et les noms que sa phrase montre. */
function questionOf(p: ReconciliationProposal): string {
	return JSON.stringify([p.review?.reason, p.payerCustomerName, p.candidates[0]?.contactName].map((v) => v ?? null));
}

/** La réponse vaut-elle pour la question que la ligne pose ? Une ligne qui ne demande pas de confirmer n'en pose pas. */
function answersQuestion(p: ReconciliationProposal, a: ReviewAnswer): boolean {
	return a.kind === 'choice' || p.review?.kind !== 'confirm' || a.question === questionOf(p);
}

/**
 * La ligne, la facture client `invoiceId` en tête ; la même ligne si elle y est déjà ou n'est pas
 * candidate. L'ordre des autres ne change pas.
 */
export function withChoice(p: ReconciliationProposal, invoiceId: number): ReconciliationProposal {
	const i = p.candidates.findIndex((c) => c.candidateType === 'invoice' && c.invoiceId === invoiceId);
	if (i <= 0) return p;
	return { ...p, candidates: [p.candidates[i], ...p.candidates.filter((_, k) => k !== i)] };
}

/** Les lignes servies, chacune avec la facture choisie en tête. */
export function displayedProposals(
	served: readonly ReconciliationProposal[],
	answers: ReviewAnswers,
): ReconciliationProposal[] {
	return served.map((p) => {
		const a = answers.get(p.bankTransactionId);
		return a?.kind === 'choice' ? withChoice(p, a.invoiceId) : p;
	});
}

/** La réponse retenue pour la facture en tête de la ligne **affichée**, s'il y en a une. */
export function currentAnswer(p: ReconciliationProposal, answers: ReviewAnswers): ReviewAnswer | null {
	const a = answers.get(p.bankTransactionId);
	return a !== undefined && a.key === treatmentKey(p) && answersQuestion(p, a) ? a : null;
}

/**
 * **Le mécanisme unique** : le geste qu'attend une ligne **affichée** (`displayedProposals`) avant
 * de partir dans un lot, ou `null`. Le geste sur la facture d'abord — un choix vaut confirmation,
 * une confirmation ne vaut pas choix —, puis l'écart de la facture retenue (`isUntreatedGap`).
 */
export function awaitingGesture(p: ReconciliationProposal, state: GestureState): AwaitedGesture | null {
	const answer = currentAnswer(p, state.answers);
	if (p.review?.kind === 'choose' && answer?.kind !== 'choice') return 'choose';
	if (p.review?.kind === 'confirm' && answer === null) return 'confirm';
	return isUntreatedGap(p, state.treatments, state.settings) ? 'gap' : null;
}

/**
 * Au rechargement : les réponses qui valent encore, et les lignes dont la réponse est tombée, que
 * l'écran dit (`lost`, gardées jusqu'au geste suivant). Un choix se cherche parmi **toutes** les
 * candidates, une confirmation sur la première seule, pour la même question. Une transaction partie de la liste s'oublie.
 */
export function carryAnswers(
	served: readonly ReconciliationProposal[],
	answers: ReviewAnswers,
	lost: ReadonlySet<number>,
): { answers: Map<number, ReviewAnswer>; lost: Set<number> } {
	const kept = new Map<number, ReviewAnswer>();
	const dropped = new Set<number>();
	for (const p of served) {
		const tx = p.bankTransactionId;
		if (lost.has(tx)) dropped.add(tx);
		const a = answers.get(tx);
		if (a === undefined) continue;
		const candidates = a.kind === 'choice' ? p.candidates : p.candidates.slice(0, 1);
		if (answersQuestion(p, a) && candidates.some((c) => candidateKey(tx, c) === a.key)) kept.set(tx, a);
		else dropped.add(tx);
	}
	return { answers: kept, lost: dropped };
}

/** Une facture de la liste de choix, prête à afficher. */
export interface InvoiceOption {
	invoiceId: number;
	/** Le nom du client ; pour des homonymes, suivi du numéro de client et de la localité. */
	client: string;
	number: string;
	date: string;
	due: string;
	dueDate: string;
	/** Story 116-2b — la période d'un loyer, et « , immeuble, objet » si la liste en montre plusieurs baux. */
	rent: { start: string; end: string; unit: string } | null;
}

/**
 * Le client d'une facture client de la ligne ; si un autre client de même nom y a une facture, suivi
 * du numéro de client et de la localité, s'ils existent. La liste de choix et la ligne l'emploient.
 */
export function clientLabel(p: ReconciliationProposal, c: ReconciliationCandidate): string {
	const nameOf = (x: ReconciliationCandidate) => (x.contactName ?? '').trim();
	const name = nameOf(c);
	const homonym = p.candidates.some(
		(o) =>
			o.candidateType === 'invoice' &&
			nameOf(o).toLowerCase() === name.toLowerCase() &&
			o.contactId !== c.contactId,
	);
	const details = homonym ? [c.clientNumber, c.contactCity].filter(Boolean).join(', ') : '';
	return details ? `${name} (${details})` : name;
}

/** Combien de factures client la ligne propose. */
export function clientInvoiceCount(p: ReconciliationProposal): number {
	return p.candidates.filter((c) => c.candidateType === 'invoice' && c.invoiceId !== null).length;
}

/**
 * Ce que la liste de choix montre : `all`, toutes les factures client de la ligne ; `rents`, les seuls
 * loyers du client de la facture en tête (Story 116-2b, *Choisir un autre loyer*).
 */
export type ChoiceScope = 'all' | 'rents';

/** Un loyer du client de la facture en tête ? */
function isRentOfFirstClient(p: ReconciliationProposal, c: ReconciliationCandidate): boolean {
	return c.candidateType === 'invoice' && isRent(c.leaseKind) && c.contactId === p.candidates[0].contactId;
}

/**
 * Le bouton de choix d'une ligne **affichée** qui n'attend pas de choix, et ce qu'il montre ; `null` :
 * pas de bouton. Une ligne que le serveur met en doute offre toutes ses factures ; sinon, un loyer dont le
 * même client a un autre loyer candidat offre ces loyers-là, et la ligne n'attend rien.
 */
export function choiceScope(p: ReconciliationProposal, answers: ReviewAnswers): ChoiceScope | null {
	const several = clientInvoiceCount(p) > 1;
	if (p.review) return several ? 'all' : null;
	const first = p.candidates[0];
	if (first && isRent(first.leaseKind) && p.candidates.filter((c) => isRentOfFirstClient(p, c)).length > 1) {
		return 'rents';
	}
	return several && currentAnswer(p, answers)?.kind === 'choice' ? 'all' : null;
}

/** Les factures d'une liste de choix, par nom, date, identifiant : jamais par ordre d'imputation. */
export function clientInvoiceOptions(p: ReconciliationProposal, scope: ChoiceScope = 'all'): InvoiceOption[] {
	const invoices = p.candidates.flatMap((c) =>
		c.candidateType === 'invoice' && c.invoiceId !== null && (scope === 'all' || isRentOfFirstClient(p, c))
			? [{ ...c, invoiceId: c.invoiceId, name: (c.contactName ?? '').trim() }]
			: [],
	);
	const several = severalLeases(invoices.filter((c) => isRent(c.leaseKind)).map((c) => c.leaseId));
	return invoices
		.toSorted(
			(a, b) =>
				a.name.localeCompare(b.name) ||
				(a.invoiceDate ?? '').localeCompare(b.invoiceDate ?? '') ||
				a.invoiceId - b.invoiceId,
		)
		.map((c) => ({
			invoiceId: c.invoiceId,
			client: clientLabel(p, c),
			number: c.invoiceNumber ?? `#${c.invoiceId}`,
			date: c.invoiceDate ? formatSwissDate(c.invoiceDate) : '—',
			due: formatAmountString(c.invoiceAmount ?? ''),
			dueDate: c.dueDate ? formatSwissDate(c.dueDate) : '—',
			rent:
				isRent(c.leaseKind) && c.leasePeriodStart && c.leasePeriodEnd
					? {
							start: formatSwissDate(c.leasePeriodStart),
							end: formatSwissDate(c.leasePeriodEnd),
							unit: unitSuffix(openRentOf(c), several),
						}
					: null,
		}));
}
