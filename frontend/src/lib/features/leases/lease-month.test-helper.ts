/** Fabriques de l'état d'un mois, pour les tests de la Story 80-5c. Données inventées. */
import type { MonthInvoice, MonthLease } from './leases.types';

export function facture(id: number, over: Partial<MonthInvoice> = {}): MonthInvoice {
	return {
		id,
		version: 1,
		status: 'draft',
		invoiceNumber: null,
		periodStart: '2027-01-01',
		periodEnd: '2027-01-31',
		totalNet: '1500.0000',
		...over
	};
}

/** Un bail mensuel dû en janvier 2027, à préparer. */
export function bail(leaseId: number, over: Partial<MonthLease> = {}): MonthLease {
	const invoice = over.invoice ?? null;
	return {
		leaseId,
		unitLabel: `Objet ${leaseId}`,
		buildingName: 'Tilleuls',
		contact: { id: 100 + leaseId, name: `Locataire ${leaseId}` },
		due: true,
		periodStart: '2027-01-01',
		periodEnd: '2027-01-31',
		nextPeriodStart: '2027-02-01',
		netAmount: invoice ? null : '1500.0000',
		standingOrder: false,
		archived: false,
		tenantAddressIncomplete: false,
		otherInvoices: [],
		vatCodeIssue: null,
		...over,
		invoice
	};
}

/** Le trimestre de janvier, vu dans un mois qui n'est pas le premier. */
export function trimestreVuPlusTard(leaseId: number, over: Partial<MonthInvoice> = {}): MonthLease {
	return bail(leaseId, {
		due: false,
		periodStart: '2027-01-01',
		periodEnd: '2027-03-31',
		nextPeriodStart: '2027-04-01',
		invoice: facture(leaseId * 10, { periodEnd: '2027-03-31', totalNet: '4500.0000', ...over })
	});
}

export const AUTRE = { id: 57, invoiceNumber: 'F-2027-0009', status: 'validated' as const };
