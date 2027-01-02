/**
 * Les loyers d'un mois, sans écran (Story 80-5c) : à quel mois appartient une facture, ce qui se
 * compte, ce qui se prépare, se valide et s'imprime.
 *
 * **Une facture n'appartient qu'à un mois : celui où sa période commence** (D9). Une facture
 * commencée plus tôt se voit pour information : elle n'entre dans aucun total, aucun nombre, aucun
 * geste. Tout l'écran passe par `lignesDuMois`, qui le juge une fois.
 *
 * Les montants restent les chaînes du serveur ; les sommes se font en `Big`, jamais en `number`.
 */
import Big from 'big.js';
import { todayInZurich } from '$lib/shared/utils/local-date';
import { monthName } from './lease-helpers';
import type { InvoiceStatus } from '$lib/features/invoices/invoices.types';
import type { MonthInvoice, MonthLease } from './leases.types';

/** Le nombre de brouillons qu'un clic valide au plus (borne du serveur). */
export const VALIDATE_MAX = 500;

// ---------------------------------------------------------------------------------------------
// Le mois
// ---------------------------------------------------------------------------------------------

const MOIS_RE = /^\d{4}-(0[1-9]|1[0-2])$/;

/** Le mois courant à Zurich, `AAAA-MM` : le pendant de l'horloge du serveur. */
export function moisCourant(now: Date = new Date()): string {
	return todayInZurich(now).slice(0, 7);
}

/** Le mois de l'adresse ; absent ou illisible, le mois courant (D8). Le serveur juge ses bornes. */
export function moisDeLAdresse(params: URLSearchParams, now: Date = new Date()): string {
	const brut = params.get('month') ?? '';
	return MOIS_RE.test(brut) ? brut : moisCourant(now);
}

/** Le mois d'une date `AAAA-MM-JJ`. */
export function moisDe(date: string): string {
	return date.slice(0, 7);
}

/** Le mois décalé de `n` mois. */
export function moisDecale(mois: string, n: number): string {
	const [a, m] = mois.split('-').map(Number);
	const rang = a * 12 + (m - 1) + n;
	return `${String(Math.floor(rang / 12)).padStart(4, '0')}-${String((rang % 12) + 1).padStart(2, '0')}`;
}

/** « Mois suivant » s'arrête au mois qui suit le mois courant. */
export function moisSuivantAdmis(mois: string, now: Date = new Date()): boolean {
	return mois < moisDecale(moisCourant(now), 1);
}

/** « janvier 2027 », dans la langue de l'interface. */
export function moisEnLettres(mois: string, locale: string): string {
	const [a, m] = mois.split('-').map(Number);
	return `${monthName(m, locale)} ${a}`;
}

/** L'adresse de l'écran pour un mois, et une page. */
export function adresseDuMois(mois: string, offset = 0): string {
	return `/leases/invoices?month=${mois}${offset > 0 ? `&offset=${offset}` : ''}`;
}

// ---------------------------------------------------------------------------------------------
// Les lignes
// ---------------------------------------------------------------------------------------------

/** L'état d'un bail dans un mois. `other-month` et `missed` sont pour information. */
export type EtatDeLigne =
	| { genre: 'due' }
	| { genre: InvoiceStatus; facture: MonthInvoice }
	| { genre: 'other-month'; facture: MonthInvoice; mois: string }
	| { genre: 'missed'; depuis: string; mois: string }
	| { genre: 'none' };

/** L'état d'un bail dans le mois affiché (AC-3). L'appartenance se juge sur la facture, jamais sur `due`. */
export function etatDeLigne(
	bail: Pick<MonthLease, 'due' | 'invoice' | 'periodStart'>,
	mois: string
): EtatDeLigne {
	const facture = bail.invoice;
	if (facture) {
		const sien = moisDe(facture.periodStart);
		return sien === mois ? { genre: facture.status, facture } : { genre: 'other-month', facture, mois: sien };
	}
	if (bail.due) return { genre: 'due' };
	if (bail.periodStart) return { genre: 'missed', depuis: bail.periodStart, mois: moisDe(bail.periodStart) };
	return { genre: 'none' };
}

/** Une ligne du tableau : le bail, son état, et ce qu'on en compte. */
export interface LigneDuMois {
	bail: MonthLease;
	etat: EtatDeLigne;
	/** La ligne appartient au mois ; sinon, elle est pour information. */
	duMois: boolean;
	/** Le montant affiché **et** compté, celui du serveur ; `null` s'affiche « — » et ne compte pas. */
	montant: string | null;
	/** « Loyer peut-être déjà facturé » : à préparer ou en brouillon, du mois seulement (D11). */
	peutEtreFacture: boolean;
	adresseIncomplete: boolean;
}

export function lignesDuMois(baux: readonly MonthLease[], mois: string): LigneDuMois[] {
	return baux.map((bail) => {
		const etat = etatDeLigne(bail, mois);
		const enCours = etat.genre === 'due' || etat.genre === 'draft';
		const duMois = enCours || etat.genre === 'validated' || etat.genre === 'cancelled';
		return {
			bail,
			etat,
			duMois,
			montant: montantDe(bail, etat),
			peutEtreFacture: enCours && bail.otherInvoices.length > 0,
			adresseIncomplete: duMois && bail.tenantAddressIncomplete
		};
	});
}

function montantDe(bail: MonthLease, etat: EtatDeLigne): string | null {
	switch (etat.genre) {
		case 'due':
			return bail.netAmount;
		case 'draft':
		case 'validated':
			return etat.facture.totalNet;
		default:
			return null;
	}
}

// ---------------------------------------------------------------------------------------------
// Le total
// ---------------------------------------------------------------------------------------------

/** Un nombre de lignes et leur somme, exacte. */
export interface Cumul {
	nombre: number;
	somme: Big;
}

export interface TotauxDuMois {
	due: Cumul;
	draft: Cumul;
	validated: Cumul;
	total: Cumul;
}

/** Nombre et somme par état, sur les seules lignes dont un montant s'affiche. */
export function totauxDuMois(lignes: readonly LigneDuMois[]): TotauxDuMois {
	const zero = (): Cumul => ({ nombre: 0, somme: new Big(0) });
	const t: TotauxDuMois = { due: zero(), draft: zero(), validated: zero(), total: zero() };
	for (const l of lignes) {
		const g = l.etat.genre;
		if (l.montant === null || (g !== 'due' && g !== 'draft' && g !== 'validated')) continue;
		for (const c of [t[g], t.total]) {
			c.nombre += 1;
			c.somme = c.somme.plus(l.montant);
		}
	}
	return t;
}

// ---------------------------------------------------------------------------------------------
// Les gestes
// ---------------------------------------------------------------------------------------------

/** Une ligne dont la facture est un brouillon du mois. */
export type LigneBrouillon = LigneDuMois & { etat: { genre: 'draft'; facture: MonthInvoice } };

/** Les brouillons du mois, signalés compris. */
export function brouillonsDuMois(lignes: readonly LigneDuMois[]): LigneBrouillon[] {
	return lignes.filter((l): l is LigneBrouillon => l.etat.genre === 'draft');
}

/** Les brouillons que *Valider* envoie : ceux du mois, sans les signalés (D11), 500 au plus. */
export function brouillonsAEnvoyer(lignes: readonly LigneDuMois[]): LigneBrouillon[] {
	return brouillonsDuMois(lignes)
		.filter((l) => !l.peutEtreFacture)
		.slice(0, VALIDATE_MAX);
}

/** Les brouillons que *Valider* laisse de côté : à valider depuis leur facture. */
export function brouillonsDeCote(lignes: readonly LigneDuMois[]): LigneBrouillon[] {
	return brouillonsDuMois(lignes).filter((l) => l.peutEtreFacture);
}

export type Etape = 'prepare' | 'validate' | 'pdf';

/** L'étape où l'on est, donc le seul bouton plein (AC-6). Elle ne se lit que dans l'état du mois. */
export function etapeDuMois(lignes: readonly LigneDuMois[]): Etape {
	if (totauxDuMois(lignes).due.nombre > 0) return 'prepare';
	return brouillonsAEnvoyer(lignes).length > 0 ? 'validate' : 'pdf';
}

// ---------------------------------------------------------------------------------------------
// Le PDF, avant le clic
// ---------------------------------------------------------------------------------------------

/** Ce que l'état du mois sait déjà du PDF (AC-13). */
export interface PdfConnu {
	/** Une facture validée peut s'imprimer, pour ce que l'état en sait. */
	possible: boolean;
	/** Absentes connues, facture validée ou brouillon ; un ordre permanent n'a que cette cause-là. */
	absentes: { ligne: LigneDuMois; facture: MonthInvoice; cause: 'standing' | 'address' }[];
	/** Brouillons à valider d'abord ; sans les signalés ni les ordres permanents. */
	brouillons: number;
	/** Brouillons signalés, sans les ordres permanents. */
	deCote: number;
}

export function pdfConnu(lignes: readonly LigneDuMois[]): PdfConnu {
	const connu: PdfConnu = { possible: false, absentes: [], brouillons: 0, deCote: 0 };
	for (const l of lignes) {
		if (l.etat.genre !== 'draft' && l.etat.genre !== 'validated') continue;
		const facture = l.etat.facture;
		if (l.bail.standingOrder) {
			connu.absentes.push({ ligne: l, facture, cause: 'standing' });
			continue;
		}
		if (l.adresseIncomplete) connu.absentes.push({ ligne: l, facture, cause: 'address' });
		if (l.etat.genre === 'draft') {
			if (l.peutEtreFacture) connu.deCote += 1;
			else connu.brouillons += 1;
		} else if (!l.adresseIncomplete) {
			connu.possible = true;
		}
	}
	return connu;
}
