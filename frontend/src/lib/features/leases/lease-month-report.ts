/**
 * Le compte rendu d'un geste du mois, bail par bail (Story 80-5c, AC-10, AC-12) : ce qui a réussi,
 * ce qui a été refusé, ce qui est laissé de côté, ce qui est à contrôler. Les noms viennent de l'état
 * du mois, relu après le geste ; un bail qui n'y est plus se nomme par son numéro.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';
import { lieuDeCorrection, texteDAvertissementDuMois, texteDeRefus } from './lease-batch-labels';
import type { LigneBrouillon } from './lease-month';
import type {
	LeaseBatchRefusal,
	MonthLease,
	PrepareLeaseInvoicesResponse,
	ValidateLeaseInvoicesResponse
} from './leases.types';

/** Une ligne du compte rendu : le nom mène où l'on corrige, `autres` aux factures en cause. */
export interface LigneDeCompteRendu {
	nom: string;
	href: string;
	texte: string;
	autres: { id: number; label: string }[];
}

export interface CompteRendu {
	genre: 'prepare' | 'validate';
	reussites: number;
	/** Les locataires dont la validation vient de cocher la case « Client ». */
	clientsCoches: string[];
	refusees: LigneDeCompteRendu[];
	deCote: LigneDeCompteRendu[];
	aControler: LigneDeCompteRendu[];
	dejaFactures: LigneDeCompteRendu[];
	pasDeFacture: LigneDeCompteRendu[];
}

/** Ce que l'écran sait au moment d'écrire le compte rendu. */
export interface ContexteDuCompteRendu {
	baux: readonly MonthLease[];
	locale: string;
	/** Les paramètres TVA ne s'ouvrent qu'à l'Administrateur : sinon, la ligne mène au bail. */
	peutReglerLaTva: boolean;
}

/** Le numéro d'une facture, ou « Brouillon ». */
export function referenceDeFacture(f: { invoiceNumber: string | null }): string {
	return f.invoiceNumber ?? i18nMsg('leases-month-state-draft', 'Brouillon');
}

/** La fiche d'un contact se corrige dans la liste des contacts, cherchée par son nom. */
export function adresseDuContact(nom: string, archive = false): string {
	return `/contacts?search=${encodeURIComponent(nom)}${archive ? '&includeArchived=true' : ''}`;
}

export function nomDuBail(b: Pick<MonthLease, 'contact' | 'unitLabel'>): string {
	return `${b.contact.name}, ${b.unitLabel}`;
}

const nombre = (v: unknown): number | null => (typeof v === 'number' ? v : null);

/** Une ligne pour un bail, dont le lien suit le lieu où l'on corrige `code`. */
function ligneDe(
	ctx: ContexteDuCompteRendu,
	leaseId: number,
	texte: string,
	o: { code?: string; invoiceId?: number | null; autres?: unknown } = {}
): LigneDeCompteRendu {
	const bail = ctx.baux.find((b) => b.leaseId === leaseId);
	const lieu = o.code === undefined ? 'invoice' : lieuDeCorrection(o.code);
	let href = o.invoiceId ? `/invoices/${o.invoiceId}` : `/leases/${leaseId}`;
	if (lieu === 'contact') {
		href = bail ? adresseDuContact(bail.contact.name, o.code === 'LEASE_TENANT_ARCHIVED') : `/leases/${leaseId}`;
	} else if (lieu === 'vat' && ctx.peutReglerLaTva) {
		href = '/settings/vat';
	}
	const ids = Array.isArray(o.autres) ? o.autres.filter((i): i is number => typeof i === 'number') : [];
	return {
		nom: bail ? nomDuBail(bail) : i18nMsg('leases-report-lease-number', 'Bail n° { $id }', { id: String(leaseId) }),
		href,
		texte,
		autres: ids.map((id) => {
			const connue = bail?.otherInvoices.find((x) => x.id === id);
			return { id, label: connue ? referenceDeFacture(connue) : `#${id}` };
		})
	};
}

const vide = (genre: CompteRendu['genre'], reussites: number): CompteRendu => ({
	genre,
	reussites,
	clientsCoches: [],
	refusees: [],
	deCote: [],
	aControler: [],
	dejaFactures: [],
	pasDeFacture: []
});

function avertissements(
	ctx: ContexteDuCompteRendu,
	leaseId: number,
	invoiceId: number,
	warnings: readonly DocumentWarning[]
): LigneDeCompteRendu[] {
	return warnings.map((w) =>
		ligneDe(ctx, leaseId, texteDAvertissementDuMois(w, ctx.locale), {
			code: w.code,
			invoiceId,
			autres: w.details?.invoiceIds
		})
	);
}

export function compteRenduDePreparation(
	res: PrepareLeaseInvoicesResponse,
	ctx: ContexteDuCompteRendu
): CompteRendu {
	const cr = vide('prepare', res.accepted.length);
	for (const a of res.accepted) cr.aControler.push(...avertissements(ctx, a.leaseId, a.invoiceId, a.warnings));
	for (const f of res.failed) {
		const invoiceId = nombre(f.details?.invoiceId);
		const ligne = ligneDe(ctx, f.leaseId, texteDeRefus(f), { code: f.errorCode, invoiceId });
		(f.errorCode === 'LEASE_PERIOD_ALREADY_INVOICED' ? cr.dejaFactures : cr.refusees).push(ligne);
	}
	cr.pasDeFacture = res.notDue.map((n) =>
		ligneDe(
			ctx,
			n.leaseId,
			n.nextPeriodStart
				? i18nMsg('leases-report-not-due-next', 'Prochaine période : { $date }', {
						date: formatSwissDate(n.nextPeriodStart)
					})
				: i18nMsg('leases-report-not-due-end', 'Le bail se termine avant une nouvelle période.')
		)
	);
	return cr;
}

const DE_COTE: LeaseBatchRefusal = { errorCode: 'LEASE_INVOICE_SET_ASIDE', message: null, details: null };

/** `envoyees` et `deCote` sont ceux de la confirmation ; le serveur ne rend que des factures. */
export function compteRenduDeValidation(
	res: ValidateLeaseInvoicesResponse,
	envoyees: readonly LigneBrouillon[],
	deCote: readonly LigneBrouillon[],
	ctx: ContexteDuCompteRendu
): CompteRendu {
	const cr = vide('validate', res.accepted.length);
	const bailDe = new Map(envoyees.map((l) => [l.etat.facture.id, l.bail.leaseId]));
	const locataire = new Map(envoyees.map((l) => [l.etat.facture.id, l.bail.contact.name]));
	for (const a of res.accepted) {
		cr.aControler.push(...avertissements(ctx, bailDe.get(a.invoiceId) ?? 0, a.invoiceId, a.warnings));
		if (a.contactMarkedClient) cr.clientsCoches.push(locataire.get(a.invoiceId) ?? '');
	}
	cr.deCote = deCote.map((l) =>
		ligneDe(ctx, l.bail.leaseId, texteDeRefus(DE_COTE), {
			invoiceId: l.etat.facture.id,
			autres: l.bail.otherInvoices.map((x) => x.id)
		})
	);
	for (const f of res.failed) {
		const ligne = ligneDe(ctx, bailDe.get(f.invoiceId) ?? 0, texteDeRefus(f), {
			code: f.errorCode,
			invoiceId: f.invoiceId,
			autres: f.details?.invoiceIds
		});
		(f.errorCode === DE_COTE.errorCode ? cr.deCote : cr.refusees).push(ligne);
	}
	return cr;
}
