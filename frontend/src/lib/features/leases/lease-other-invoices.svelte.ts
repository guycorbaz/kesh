/**
 * « Loyer peut-être déjà facturé », sur la facture elle-même (Story 80-5c, AC-15) : c'est le seul
 * endroit où un brouillon signalé se valide. La remarque se lit dans l'état du mois de la facture, à
 * l'ouverture de la page et de la fenêtre de validation. Elle n'empêche rien.
 */
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';
import { getLeaseMonth } from './leases.api';
import { moisDe } from './lease-month';
import type { MonthOtherInvoice } from './leases.types';

type FactureLue = Pick<InvoiceResponse, 'id' | 'status' | 'leaseId' | 'leasePeriodStart'>;

/** Un brouillon né des loyers du mois : la seule facture que la remarque concerne. */
export function estBrouillonDeLoyer(f: FactureLue | null): f is FactureLue & { leasePeriodStart: string } {
	return f !== null && f.status === 'draft' && (f.leaseId ?? null) !== null && !!f.leasePeriodStart;
}

export class RemarqueDeLoyer {
	/** Les factures qui semblent payer le même loyer. */
	autres = $state.raw<MonthOtherInvoice[]>([]);
	/** La lecture a échoué, et aucune remarque n'est affichée : les deux ne se disent jamais ensemble. */
	inconnue = $state(false);
	#seq = 0;

	/** Relit la remarque. Pendant la lecture, ce qui est affiché reste ; un échec le laisse aussi. */
	async lire(facture: FactureLue | null): Promise<void> {
		const seq = ++this.#seq;
		if (!estBrouillonDeLoyer(facture)) {
			this.autres = [];
			this.inconnue = false;
			return;
		}
		try {
			const etat = await getLeaseMonth(moisDe(facture.leasePeriodStart));
			if (seq !== this.#seq) return;
			const ligne = etat.leases.find((l) => l.invoice?.id === facture.id);
			this.autres = ligne?.otherInvoices ?? [];
			// Une facture absente de son mois n'a pas été vérifiée.
			this.inconnue = ligne === undefined;
		} catch {
			if (seq === this.#seq) this.inconnue = this.autres.length === 0;
		}
	}
}
