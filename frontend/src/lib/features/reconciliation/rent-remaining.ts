/**
 * Story 116-2b (#223) — quel loyer un paiement règle, et lesquels resteront dus.
 *
 * Le serveur rend sur chaque candidate de loyer tous les loyers ouverts du même locataire
 * (`openRents`). La ligne se compte **seule**, sans les autres paiements de la liste, et le dit.
 *
 * **Une définition par règle** : ce que la ligne annonce (`rentSummary`), la période et l'objet d'un
 * loyer (`rentPeriod`), et les lignes cochées qui paieraient trop un même loyer (`overpaidRents`).
 */
import { formatSwissDate } from '$lib/features/reports/reports.api';
import { formatAmountString } from '$lib/features/open-items/open-items-labels';
import { formatUnits, isRent, parseUnits, paymentDateOf } from './group-settlement';
import { proposalGap, rentRest, type GapTreatmentChoice, type RentSettings } from './proposal-gap';
import type { OpenRent, ReconciliationCandidate, ReconciliationProposal } from './reconciliation.types';

/** Combien de mois la ligne nomme ; les suivants se comptent. */
const MAX_LISTED = 6;

/** Un loyer qui restera dû, prêt à afficher. */
export interface RemainingRent {
	invoiceId: number;
	period: string;
	due: string;
	dueDate: string;
}

/** Ce que la ligne d'un loyer annonce. */
export interface RentSummary {
	/** Le loyer que le paiement règle, et s'il ne le règle qu'en partie. */
	period: string;
	partly: boolean;
	/** Les plus anciens loyers restants, échus puis à échoir à la date du paiement. */
	overdue: RemainingRent[];
	notYetDue: RemainingRent[];
	/** Les autres : leur nombre et leur total. */
	more: { count: number; total: string } | null;
}

/** Des loyers de plusieurs baux ? L'objet et l'immeuble accompagnent alors la période. */
export function severalLeases(leaseIds: readonly (number | null | undefined)[]): boolean {
	return new Set(leaseIds).size > 1;
}

/** « , immeuble, objet » si plusieurs baux sont affichés ; vide sinon. */
export function unitSuffix(rent: OpenRent | undefined, several: boolean): string {
	return several && rent ? `, ${rent.buildingName}, ${rent.unitLabel}` : '';
}

/** « 01.09.2026 – 30.09.2026 », suivi de l'immeuble et de l'objet si plusieurs baux sont affichés. */
export function rentPeriod(rent: OpenRent, several: boolean): string {
	return `${formatSwissDate(rent.periodStart)} – ${formatSwissDate(rent.periodEnd)}${unitSuffix(rent, several)}`;
}

/** Le loyer ouvert que règle la candidate, parmi ceux du locataire. */
export function openRentOf(c: ReconciliationCandidate | undefined): OpenRent | undefined {
	return c && isRent(c.leaseKind) ? c.openRents?.find((r) => r.invoiceId === c.invoiceId) : undefined;
}

/**
 * Ce que la ligne annonce : le loyer réglé et ceux qui resteront dus ; `null` si le locataire n'en doit
 * qu'un, ou hors loyer. Payé en moins, le loyer visé y figure pour son reste, sauf tant que Kesh demande
 * qu'en faire, ou si la différence est abandonnée.
 */
export function rentSummary(
	p: ReconciliationProposal,
	settings: RentSettings,
	treatment: GapTreatmentChoice | undefined,
): RentSummary | null {
	const settled = openRentOf(p.candidates[0]);
	const rents = p.candidates[0]?.openRents ?? [];
	if (!settled || rents.length < 2) return null;
	const several = severalLeases(rents.map((r) => r.leaseId));

	const rest = rentRest(p, settings);
	const keepsRest = rest === 'partial' || (rest === 'ask' && treatment?.kind === 'partial');
	const gap = proposalGap(p);
	const restUnits = keepsRest && gap?.kind === 'less' ? -gap.difference : 0n;

	const remaining = rents.flatMap((r) => {
		const units = r === settled ? restUnits : (parseUnits(r.amountDue) ?? 0n);
		return units > 0n ? [{ rent: r, units }] : [];
	});
	const paidOn = paymentDateOf(p.transaction);
	const listed = remaining.slice(0, MAX_LISTED);
	const others = remaining.slice(MAX_LISTED);
	const notYet = (r: OpenRent) => r.dueDate !== null && r.dueDate > paidOn;
	const show = ({ rent, units }: { rent: OpenRent; units: bigint }): RemainingRent => ({
		invoiceId: rent.invoiceId,
		period: rentPeriod(rent, several),
		due: formatAmountString(formatUnits(units)),
		dueDate: rent.dueDate ? formatSwissDate(rent.dueDate) : '—',
	});
	return {
		period: rentPeriod(settled, several),
		partly: rest !== null && treatment?.kind !== 'account',
		overdue: listed.filter((x) => !notYet(x.rent)).map(show),
		notYetDue: listed.filter((x) => notYet(x.rent)).map(show),
		more:
			others.length === 0
				? null
				: {
						count: others.length,
						total: formatAmountString(formatUnits(others.reduce((sum, x) => sum + x.units, 0n))),
					},
	};
}

/**
 * Les loyers que **deux lignes ou plus** de `rows` (les lignes cochées, telles qu'affichées) paieraient
 * au-delà du reste dû et des frais de rappel : leur période, et l'une des lignes, dont l'appelant tire le
 * locataire. Une ligne seule n'est jamais retenue.
 */
export function overpaidRents(
	rows: readonly ReconciliationProposal[],
): { invoiceId: number; period: string; line: ReconciliationProposal }[] {
	const byRent = new Map<number, ReconciliationProposal[]>();
	for (const p of rows) {
		const rent = openRentOf(p.candidates[0]);
		if (rent) byRent.set(rent.invoiceId, [...(byRent.get(rent.invoiceId) ?? []), p]);
	}
	return [...byRent].flatMap(([invoiceId, lines]) => {
		const c = lines[0].candidates[0];
		const rent = openRentOf(c);
		const due = (parseUnits(c.invoiceAmount) ?? 0n) + (parseUnits(c.unpaidReminderFees ?? '0') ?? 0n);
		const paid = lines.reduce((sum, p) => sum + (parseUnits(p.transaction.amount) ?? 0n), 0n);
		if (lines.length < 2 || paid <= due || !rent) return [];
		const several = severalLeases((c.openRents ?? []).map((r) => r.leaseId));
		return [{ invoiceId, period: rentPeriod(rent, several), line: lines[0] }];
	});
}
