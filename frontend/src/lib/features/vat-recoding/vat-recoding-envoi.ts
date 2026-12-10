/**
 * Story 82-3c (AC-4 à AC-6) — l'envoi des lots, l'un après l'autre, et le compte rendu qu'il
 * produit. Générique sur l'onglet : la coque l'emploie pour les lignes sans code (cette story)
 * et pour l'appariement (82-4b), qui passe ses propres fonctions d'envoi et de numérotation.
 *
 * - **Erreur globale** (`400`, `403`, `500`, `503`…) : les lots restants ne partent pas, et
 *   le compte rendu le dit, avec ce qui a déjà été recodé.
 * - **Réponse perdue** (`NETWORK_ERROR`, `TIMEOUT`) : le lot en vol a pu être appliqué — rien
 *   n'est renvoyé, la page se relit, et la `version` protège un renvoi manuel.
 */

import { isApiError } from '$lib/shared/utils/api-error';
import { errorMessageOf } from '$lib/shared/utils/error-message';
import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
import { avertissementApercu, motifRefus, type Avertissement } from './vat-recoding';
import type { EcritureRecodee, EcritureRefusee } from './vat-recoding.types';

/**
 * Un lot, quel que soit l'onglet (Story 82-4b : élargi par les types seuls, sans changement de
 * comportement) : le corps du recodage (`CorpsApplication`) comme celui de l'appariement
 * (`CorpsAppariement`).
 */
export interface CorpsLot {
	entries: { entryId: number }[];
	acknowledgeClosedPeriods: boolean;
}

/** Ce que le compte rendu lit d'une écriture acceptée, quel que soit l'onglet. */
export interface ElementAccepte {
	entryId: number;
	warnings?: VatEntryWarning[];
}

/** La réponse `200` d'un lot, quel que soit l'onglet. */
export interface ReponseLot {
	accepted: ElementAccepte[];
	failed: EcritureRefusee[];
}

/** Le seul refus d'élément qui se rejoue avec l'accusé (AC-5). */
export const CODE_REJOUABLE = 'LINE_ATTRIBUTES_CLOSED_PERIOD';

/** Les erreurs d'**un** envoi (initial ou rejeu) : au plus l'une des deux, l'envoi s'arrêtant à la première. */
export interface ErreursEnvoi {
	/** Message d'une erreur globale qui a arrêté l'envoi ; `null` sinon. */
	erreurGlobale: string | null;
	/** La réponse d'un lot s'est perdue (réseau, délai). */
	reponsePerdue: boolean;
	/** Des lots n'ont pas été envoyés (erreur globale ou réponse perdue avant eux). */
	lotsNonEnvoyes: boolean;
}

/** Vrai si l'envoi s'est fait sans erreur globale, réponse perdue ni lot laissé de côté. */
export function sansErreur(e: ErreursEnvoi): boolean {
	return e.erreurGlobale === null && !e.reponsePerdue && !e.lotsNonEnvoyes;
}

/** Ce que l'envoi de tous les lots a rendu (élément accepté : celui du recodage par défaut). */
export interface ResultatEnvoi<A extends ElementAccepte = EcritureRecodee> extends ErreursEnvoi {
	accepted: A[];
	failed: EcritureRefusee[];
}

/** Vrai pour une réponse perdue : le serveur a pu appliquer le lot sans que l'écran le sache. */
function estPerdue(err: unknown): boolean {
	return isApiError(err) && (err.code === 'NETWORK_ERROR' || err.code === 'TIMEOUT');
}

/** Envoie les lots l'un après l'autre ; s'arrête à la première erreur globale ou réponse perdue. */
export async function envoyerLots<C extends CorpsLot>(
	lots: readonly C[],
	envoyer: (corps: C) => Promise<ReponseLot>,
): Promise<ResultatEnvoi<ElementAccepte>> {
	const r: ResultatEnvoi<ElementAccepte> = { accepted: [], failed: [], erreurGlobale: null, reponsePerdue: false, lotsNonEnvoyes: false };
	for (let i = 0; i < lots.length; i++) {
		try {
			const rep = await envoyer(lots[i]);
			r.accepted.push(...rep.accepted);
			r.failed.push(...rep.failed);
		} catch (err) {
			if (estPerdue(err)) r.reponsePerdue = true;
			else r.erreurGlobale = errorMessageOf(err);
			r.lotsNonEnvoyes = i < lots.length - 1;
			break;
		}
	}
	return r;
}

/** Ce que l'onglet sait d'une écriture envoyée, pour le compte rendu. */
export interface InfoEcriture {
	numero: number | null;
	date: string | null;
	/** L'autre écriture de la paire contre-passée, ou `null`. */
	partenaire: { id: number; numero: number | null } | null;
}

/** Un refus du compte rendu. */
export interface RefusRapporte {
	entryId: number;
	numero: number | null;
	errorCode: string;
	details: Record<string, unknown> | null;
	motif: string;
	/** Refus d'accusé qui se rejoue (`LINE_ATTRIBUTES_CLOSED_PERIOD`). */
	rejouable: boolean;
}

/**
 * Le compte rendu d'une application. Ses champs d'erreur hérités (`ErreursEnvoi`) sont ceux de
 * l'**envoi initial** ; ceux du dernier rejeu sont dans `erreursRejeu`.
 */
export interface Rapport extends ErreursEnvoi {
	recodees: number;
	/** Les écritures recodées (identifiants), pour cumuler un rejeu à l'envoi qui l'a précédé. */
	idsRecodes: number[];
	refusees: RefusRapporte[];
	avertissements: { entryId: number; numero: number | null; textes: Avertissement[] }[];
	/** Paires contre-passées recodées d'un seul côté : l'autre écriture (identifiant et numéro). */
	pairesUnCote: { entryId: number; numero: number | null; partenaireId: number; partenaireNumero: number | null }[];
	/**
	 * Les erreurs du **dernier** rejeu, `null` s'il n'y en a pas eu (ou pas de rejeu) : chaque
	 * rejeu les remplace, car il reprend les refus que le rejeu précédent n'a pas traités.
	 */
	erreursRejeu: ErreursEnvoi | null;
}

/**
 * Le compte rendu d'un envoi : motifs traduits, avertissements, paires recodées d'un seul côté.
 * `avertir` (Story 82-4b, C-82-4b-10) : la mise en texte d'un avertissement, par défaut celle
 * de cet écran (`avertissementApercu`) ; l'appariement passe la sienne (sa note neutre).
 */
export function construireRapport<A extends ElementAccepte>(
	res: ResultatEnvoi<A>,
	info: (entryId: number) => InfoEcriture | null,
	avertir: (w: VatEntryWarning) => Avertissement = (w) => avertissementApercu(w),
): Rapport {
	const acceptees = new Set(res.accepted.map((a) => a.entryId));
	const pairesUnCote: Rapport['pairesUnCote'] = [];
	for (const a of res.accepted) {
		const p = info(a.entryId)?.partenaire ?? null;
		if (p !== null && !acceptees.has(p.id)) {
			pairesUnCote.push({
				entryId: a.entryId,
				numero: info(a.entryId)?.numero ?? null,
				partenaireId: p.id,
				partenaireNumero: p.numero,
			});
		}
	}
	return {
		recodees: res.accepted.length,
		idsRecodes: res.accepted.map((a) => a.entryId),
		refusees: res.failed.map((f) => ({
			entryId: f.entryId,
			numero: info(f.entryId)?.numero ?? null,
			errorCode: f.errorCode,
			details: f.details,
			motif: motifRefus(f.errorCode, f.details),
			rejouable: f.errorCode === CODE_REJOUABLE,
		})),
		avertissements: res.accepted
			.filter((a) => (a.warnings?.length ?? 0) > 0)
			.map((a) => ({
				entryId: a.entryId,
				numero: info(a.entryId)?.numero ?? null,
				textes: (a.warnings ?? []).map((w) => avertir(w)),
			})),
		pairesUnCote,
		erreurGlobale: res.erreurGlobale,
		reponsePerdue: res.reponsePerdue,
		lotsNonEnvoyes: res.lotsNonEnvoyes,
		erreursRejeu: null,
	};
}

/**
 * Le compte rendu d'un rejeu **cumulé** à celui de l'envoi qu'il complète : les écritures
 * recodées au premier envoi restent comptées, les refus rejoués **que le rejeu a traités**
 * (recodés ou refusés de nouveau) sont remplacés par son résultat, et une paire n'est plus
 * « recodée d'un seul côté » si l'autre côté l'a été à l'un ou l'autre envoi. Une écriture
 * rejouée que le rejeu n'a pas traitée (lot en erreur globale, réponse perdue, lot non envoyé)
 * garde son refus d'origine, et donc « Confirmer et réessayer ».
 *
 * Les erreurs (globale, réponse perdue, lots non envoyés) se tiennent **par envoi** : celles de
 * l'envoi initial restent dites, car le rejeu ne renvoie que les refus rejoués — un lot initial
 * non envoyé ou en erreur l'est toujours (revue de code P3) ; celles d'un rejeu sont
 * **remplacées** par celles du rejeu suivant, qui reprend ce que le précédent n'a pas traité
 * (revue de code P4). `rejeu` est le compte rendu du seul rejeu (`construireRapport`) : ses
 * champs d'erreur hérités sont ceux de ce rejeu.
 */
export function cumulerRapports(precedent: Rapport, rejeu: Rapport, rejouees: ReadonlySet<number>): Rapport {
	const recodes = new Set([...precedent.idsRecodes, ...rejeu.idsRecodes]);
	const traitees = new Set([...rejeu.idsRecodes, ...rejeu.refusees.map((r) => r.entryId)]);
	return {
		recodees: precedent.recodees + rejeu.recodees,
		idsRecodes: [...precedent.idsRecodes, ...rejeu.idsRecodes],
		refusees: [
			...precedent.refusees.filter((r) => !(rejouees.has(r.entryId) && traitees.has(r.entryId))),
			...rejeu.refusees,
		],
		avertissements: [...precedent.avertissements, ...rejeu.avertissements],
		pairesUnCote: [...precedent.pairesUnCote, ...rejeu.pairesUnCote].filter((p) => !recodes.has(p.partenaireId)),
		erreurGlobale: precedent.erreurGlobale,
		reponsePerdue: precedent.reponsePerdue,
		lotsNonEnvoyes: precedent.lotsNonEnvoyes,
		erreursRejeu: sansErreur(rejeu)
			? null
			: { erreurGlobale: rejeu.erreurGlobale, reponsePerdue: rejeu.reponsePerdue, lotsNonEnvoyes: rejeu.lotsNonEnvoyes },
	};
}

/**
 * Ce que dit la confirmation du rejeu : les exercices (sans doublon) et la borne la plus
 * tardive des `details` des refus rejoués.
 */
export function accuseDuRejeu(refus: readonly RefusRapporte[]): { exercices: string[]; borne: string | null } {
	const exercices: string[] = [];
	let borne: string | null = null;
	for (const r of refus) {
		const d = r.details ?? {};
		if (Array.isArray(d.fiscalYears)) {
			for (const fy of d.fiscalYears) if (typeof fy === 'string' && !exercices.includes(fy)) exercices.push(fy);
		}
		const lt = d.lockedThrough;
		if (typeof lt === 'string' && (borne === null || lt > borne)) borne = lt;
	}
	return { exercices, borne };
}
