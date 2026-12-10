/**
 * Story 82-4b — fonctions pures de l'onglet « Lignes de TVA à apparier ».
 *
 * L'onglet n'ajoute **aucune règle** : paires, raisons, verdicts et contrôles viennent du
 * serveur (82-4a), qui recalcule tout à l'application. Il ne calcule ici que :
 *
 * - le **corps** envoyé et son découpage en lots (`corpsAppariement`, par `decouperEnLots` de
 *   82-3c, au compte des lignes **citées**) ;
 * - la **paire jumelle** d'une contre-passation (`paireJumelle`), le compteur
 *   (`compteurAppariement`) et la sélection partielle (`selectionPartielle`) ;
 * - les **phrases** des raisons à rattacher (`raisonARattacher`, table close) et de la note
 *   neutre de l'aperçu (`avertissementAppariement`) ;
 * - l'**adaptation** du refus `VAT_PAIRING_NO_LONGER_MATCHES` au rang de ligne de `motifRefus`
 *   (`adapterReponse`).
 *
 * ⚠️ **Forme imposée par les gardes i18n** (patron de `vat-recoding.ts`) : la table est un seul
 * objet littéral, une entrée par ligne, `[suffixe de clé, repli français]`, résolue par **un
 * seul** site de gabarit, et exportée pour la garde de cardinalité de `i18n-keys.test.ts`.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
import {
	avertissementApercu,
	decouperEnLots,
	etatEcriture,
	partenaireDe,
	raisonSansProposition,
	type Avertissement,
	type RoleRecodage,
} from './vat-recoding';
import type {
	CorpsAppariement,
	EcritureAApparier,
	EcritureAppariement,
	PaireProposee,
	ReponseAppariement,
} from './vat-pairing.types';

// ---------------------------------------------------------------------------
// Raisons à rattacher
// ---------------------------------------------------------------------------

/**
 * Raison propre à l'appariement → `[suffixe de clé, repli français]` : le fait et son remède.
 * Les deux raisons partagées avec 82-3b (`RECEIVED_MODE`, `NET_RATE_VAT_LINE`, même fait) sont
 * déléguées à `raisonSansProposition` (C-82-4b-7) ; `NOT_ASSESSED` a sa phrase propre ici
 * (C-82-4b-11) : à 82-3c, elle désigne une ligne de base à coder hors champ.
 */
export const VAT_PAIRING_REASON_LABELS: Record<string, [string, string]> = {
	AMBIGUOUS: ['ambiguous', 'Plusieurs lectures possibles entre cette ligne de TVA et les bases : rattachez-la à la main depuis la fiche de l’écriture (par le formulaire si elle est encore modifiable, sinon par « Modifier les attributs »).'],
	NO_MATCH: ['no-match', 'Aucune base ne correspond à ce montant de TVA (base × taux, à un centime près) : rattachez-la à la main depuis la fiche de l’écriture (par le formulaire si elle est encore modifiable, sinon par « Modifier les attributs »).'],
	NO_BASE: ['no-base', 'Aucune ligne de base ne peut porter cette TVA : rattachez-la à la main depuis la fiche de l’écriture (par le formulaire si elle est encore modifiable, sinon par « Modifier les attributs ») ; la base d’une TVA à l’importation s’y déclare.'],
	SEVERAL_CODES: ['several-codes', 'Une seule ligne de TVA pour plusieurs codes : si l’écriture a été saisie à la main, corrigez-la pour scinder la ligne ; celle d’une pièce (facture, facture fournisseur) ne se corrige pas : rattachez sa TVA à la main à l’une des bases depuis la fiche, l’écart sera signalé.'],
	RATE_MISSING: ['rate-missing', 'Aucun taux de TVA à cette date : complétez les taux.'],
	DEFERRED_VAT_ACCOUNT: ['deferred-vat-account', 'Ligne sur un compte de TVA différée : pas encore pris en charge par Kesh.'],
	NOT_ASSESSED: ['not-assessed', 'Date hors de l’assujettissement, ou année de TVA non réglée : une ligne de TVA n’y a pas sa place — vérifiez la date de l’écriture ou réglez l’année dans les paramètres TVA ; si c’est l’année qui n’était pas réglée, l’écriture redevient appariable une fois l’année réglée.'],
};

/** Les raisons partagées avec 82-3b, dites par la phrase de 82-3c (une seule clé chacune). */
const RAISONS_PARTAGEES: ReadonlySet<string> = new Set(['RECEIVED_MODE', 'NET_RATE_VAT_LINE']);

/** La phrase d'une raison à rattacher ; une raison inconnue s'affiche par son code. */
export function raisonARattacher(reason: string): string {
	if (RAISONS_PARTAGEES.has(reason)) return raisonSansProposition(reason);
	const entry = VAT_PAIRING_REASON_LABELS[reason];
	return entry ? i18nMsg(`vat-recoding-pairing-reason-${entry[0]}`, entry[1]) : reason;
}

// ---------------------------------------------------------------------------
// Paire contre-passée, compteur, sélection partielle
// ---------------------------------------------------------------------------

/** Le rang (`lineOrder`) d'une ligne de l'écriture, `null` si elle n'y est pas. */
export function rangDeLigne(e: EcritureAppariement, lineId: number): number | null {
	return e.lines.find((l) => l.lineId === lineId)?.lineOrder ?? null;
}

/**
 * La paire de la contre-passation de `e` à cocher avec `paire` : celle de **même rang de
 * ligne de TVA** et de **même code**, si la partenaire est sur la page et sélectionnable ;
 * `null` sinon (absente, refusée, aucune paire de ce rang et de ce code). La contre-passation
 * garde l'ordre des lignes (82-4a).
 */
export function paireJumelle(
	e: EcritureAppariement,
	paire: PaireProposee,
	page: readonly EcritureAppariement[],
	role: RoleRecodage,
): number | null {
	const id = partenaireDe(e);
	const autre = id === null ? undefined : page.find((x) => x.entryId === id);
	if (!autre || !etatEcriture(autre, role).selectionnable) return null;
	const rang = rangDeLigne(e, paire.taxLineId);
	if (rang === null) return null;
	const jumelle = autre.pairing.pairs.find(
		(p) => p.vatCodeId === paire.vatCodeId && rangDeLigne(autre, p.taxLineId) === rang,
	);
	return jumelle?.taxLineId ?? null;
}

/** Les paires cochées d'une écriture (par `taxLineId`). */
export function pairesCochees(e: EcritureAppariement, coches: ReadonlySet<number>): PaireProposee[] {
	return e.pairing.pairs.filter((p) => coches.has(p.taxLineId));
}

/**
 * Vrai si une écriture à plusieurs paires n'en a que certaines cochées : les liens non cochés
 * ne seront plus proposés après l'application (82-4a C-82-4a-9 ; C-82-4b-6).
 */
export function selectionPartielle(e: EcritureAppariement, coches: ReadonlySet<number>): boolean {
	const n = pairesCochees(e, coches).length;
	return e.pairing.pairs.length > 1 && n > 0 && n < e.pairing.pairs.length;
}

/** Le compteur : N liens dans M écritures, dont K avec avertissement (C-82-3c-11). */
export function compteurAppariement(
	coches: ReadonlySet<number>,
	entries: readonly EcritureAppariement[],
): { liens: number; ecritures: number; avecAvertissement: number } {
	let liens = 0;
	let ecritures = 0;
	let avecAvertissement = 0;
	for (const e of entries) {
		const n = pairesCochees(e, coches).length;
		if (n === 0) continue;
		liens += n;
		ecritures += 1;
		if ((e.check.warnings?.length ?? 0) > 0) avecAvertissement += 1;
	}
	return { liens, ecritures, avecAvertissement };
}

// ---------------------------------------------------------------------------
// Corps du lot
// ---------------------------------------------------------------------------

/**
 * Le corps de l'appariement, en lots : par écriture, `entryId`, la `version` **de l'aperçu** et
 * ses paires cochées (`taxLineId`, `vatCodeId`, `baseLineIds` tels que lus) ; une écriture sans
 * paire cochée n'est pas envoyée. La borne des lignes compte les lignes **citées** — chaque
 * `taxLineId` et chaque élément de `baseLineIds`, bases déjà codées comprises —, comme le
 * serveur (82-4a C-82-4a-10) ; une écriture et sa contre-passation partent dans le même lot.
 */
export function corpsAppariement(
	selection: ReadonlySet<number>,
	entries: readonly EcritureAppariement[],
	acknowledge = false,
): CorpsAppariement[] {
	const aEnvoyer: (EcritureAApparier & { partenaire: number | null })[] = [];
	for (const e of entries) {
		const pairs = pairesCochees(e, selection).map((p) => ({
			taxLineId: p.taxLineId,
			vatCodeId: p.vatCodeId,
			baseLineIds: [...p.baseLineIds],
		}));
		if (pairs.length > 0) aEnvoyer.push({ entryId: e.entryId, version: e.version, pairs, partenaire: partenaireDe(e) });
	}
	return decouperEnLots(aEnvoyer, {
		cle: (x) => x.entryId,
		nbLignes: (x) => x.pairs.reduce((s, p) => s + 1 + p.baseLineIds.length, 0),
		partenaire: (x) => x.partenaire,
	}).map((lot) => ({
		entries: lot.map(({ entryId, version, pairs }) => ({ entryId, version, pairs })),
		acknowledgeClosedPeriods: acknowledge,
	}));
}

// ---------------------------------------------------------------------------
// Compte rendu : refus et avertissements
// ---------------------------------------------------------------------------

/**
 * La réponse d'un lot, adaptée pour `motifRefus` : `VAT_PAIRING_NO_LONGER_MATCHES` porte
 * `details.taxLineId` ; l'onglet y ajoute `details.line`, le `lineOrder` de cette ligne dans
 * l'aperçu (la forme `{ line }` de `motifRefus`). Une ligne absente de l'aperçu laisse les
 * détails tels quels : la phrase sans rang. Les autres refus passent tels quels.
 */
export function adapterReponse(rep: ReponseAppariement, entries: readonly EcritureAppariement[]): ReponseAppariement {
	return {
		accepted: rep.accepted,
		failed: rep.failed.map((f) => {
			if (f.errorCode !== 'VAT_PAIRING_NO_LONGER_MATCHES') return f;
			const id = f.details?.taxLineId;
			const e = entries.find((x) => x.entryId === f.entryId);
			const rang = typeof id === 'number' && e ? rangDeLigne(e, id) : null;
			return rang === null ? f : { ...f, details: { ...f.details, line: rang } };
		}),
	};
}

/** La note neutre de l'onglet : un groupe existant resté sans ligne de TVA (C-82-4a-13). */
function noteGroupeSansTva(line: number, expected: string): string {
	return i18nMsg(
		'vat-recoding-pairing-note-group-without-tax',
		'Ligne { $line } : aucune ligne de TVA n’est rattachée à ce groupe (attendue : { $expected }). Si l’une des lignes de TVA de l’écriture lui revient, rattachez-la à la main depuis la fiche de l’écriture.',
		{ line, expected },
	);
}

/**
 * Un avertissement de l'aperçu ou du compte rendu de l'onglet : la règle de 82-3c
 * (`avertissementApercu` : note neutre pour un `found` nul, sinon la phrase de 81-5a), avec la
 * phrase de note de l'onglet — celle de 82-3c (« l'écriture ne porte pas de ligne de TVA ») y
 * serait fausse (C-82-4b-10).
 */
export function avertissementAppariement(w: VatEntryWarning): Avertissement {
	return avertissementApercu(w, noteGroupeSansTva);
}
