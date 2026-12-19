/**
 * Story 82-4b (AC-3, AC-4, AC-6, AC-7) — les fonctions pures de l'onglet « Lignes de TVA à
 * apparier » : corps du lot et son découpage au compte des lignes **citées**, raisons à
 * rattacher (table close, délégation des deux raisons partagées), paire contre-passée,
 * compteur, sélection partielle, adaptation du refus `VAT_PAIRING_NO_LONGER_MATCHES` et note
 * d'aperçu propre à l'onglet.
 */
import { describe, it, expect } from 'vitest';
import {
	adapterReponse,
	avertissementAppariement,
	compteurAppariement,
	corpsAppariement,
	paireJumelle,
	raisonARattacher,
	selectionPartielle,
	VAT_PAIRING_REASON_LABELS,
} from './vat-pairing';
import { avertissementApercu, motifRefus, raisonSansProposition } from './vat-recoding';
import type { EcritureAppariement, LigneAppariement, PaireProposee } from './vat-pairing.types';
import type { GestureVerdict } from '$lib/features/journal-entries/journal-entries.types';

const PERMIS: GestureVerdict = { verdict: 'allowed', cause: null };
const CLOS: GestureVerdict = {
	verdict: 'refused',
	cause: { code: 'FISCAL_YEAR_CLOSED', label: '2023', details: { fiscalYearName: '2023' } },
};

function ligne(lineId: number, lineOrder: number, over: Partial<LigneAppariement> = {}): LigneAppariement {
	return { lineId, lineOrder, accountId: 10, accountNumber: '4000', debit: '100.00', credit: '0.00', ...over };
}

function paire(taxLineId: number, bases: number[], over: Partial<PaireProposee> = {}): PaireProposee {
	return { taxLineId, vatCodeId: 16, group: 1, baseLineIds: bases, newBaseLineIds: bases, ...over };
}

/** Une écriture : bases aux rangs 1.., TVA ensuite ; `paires` en ids de lignes. */
function ecriture(entryId: number, paires: PaireProposee[], over: Partial<EcritureAppariement> = {}): EcritureAppariement {
	const ids = new Set(paires.flatMap((p) => [p.taxLineId, ...p.baseLineIds]));
	const lignes = [...ids].sort((a, b) => a - b).map((id, i) => ligne(id, i + 1));
	return {
		entryId,
		version: 4,
		vatAttributes: PERMIS,
		fxRevaluation: false,
		check: { warnings: [] },
		reversesEntryId: null,
		reversedByEntryId: null,
		entryNumber: entryId - 100,
		entryDate: '2024-03-04',
		journal: 'Achats',
		description: `Écriture ${entryId}`,
		reversesEntryNumber: null,
		reversedByEntryNumber: null,
		lines: lignes,
		pairing: { reason: null, pairs: paires, toAttach: [] },
		...over,
	};
}

describe('corpsAppariement (AC-4)', () => {
	it('paires cochées seules, version de l’aperçu, baseLineIds tels que lus ; écriture sans paire cochée omise', () => {
		const a = ecriture(201, [paire(13, [11]), paire(14, [12], { vatCodeId: 19, group: 2 })]);
		const b = ecriture(202, [paire(23, [21])]);
		const lots = corpsAppariement(new Set([14]), [a, b]);
		expect(lots).toEqual([
			{
				entries: [{ entryId: 201, version: 4, pairs: [{ taxLineId: 14, vatCodeId: 19, baseLineIds: [12] }] }],
				acknowledgeClosedPeriods: false,
			},
		]);
	});

	it('accusé posé sur chaque lot quand demandé', () => {
		const lots = corpsAppariement(new Set([13]), [ecriture(201, [paire(13, [11])])], true);
		expect(lots[0].acknowledgeClosedPeriods).toBe(true);
	});

	it('lot découpé au compte des lignes CITÉES : un groupe existant à nombreuses bases déjà codées compte toutes ses bases', () => {
		// 600 bases dont une seule à coder : 601 lignes citées, non 2.
		const bases = Array.from({ length: 600 }, (_, i) => 10_000 + i);
		const grosse = ecriture(301, [paire(9_999, bases, { newBaseLineIds: [10_000] })]);
		const autre = ecriture(302, [paire(20_999, Array.from({ length: 500 }, (_, i) => 20_000 + i))]);
		const lots = corpsAppariement(new Set([9_999, 20_999]), [grosse, autre]);
		expect(lots).toHaveLength(2);
		expect(lots.map((l) => l.entries.map((e) => e.entryId))).toEqual([[301], [302]]);
	});

	it('une écriture et sa contre-passation restent dans le même lot', () => {
		const bases = Array.from({ length: 450 }, (_, i) => 30_000 + i);
		const seule = ecriture(400, [paire(29_000, Array.from({ length: 600 }, (_, i) => 31_000 + i))]);
		const a = ecriture(401, [paire(39_998, bases)], { reversedByEntryId: 402, reversedByEntryNumber: 302 });
		const b = ecriture(402, [paire(39_999, bases.map((x) => x + 1_000))], { reversesEntryId: 401, reversesEntryNumber: 301 });
		const lots = corpsAppariement(new Set([29_000, 39_998, 39_999]), [seule, a, b]);
		expect(lots.map((l) => l.entries.map((e) => e.entryId))).toEqual([[400], [401, 402]]);
	});
});

describe('raisonARattacher (AC-3, AC-6)', () => {
	it('table close de sept raisons propres', () => {
		expect(Object.keys(VAT_PAIRING_REASON_LABELS).sort()).toEqual(
			['AMBIGUOUS', 'DEFERRED_VAT_ACCOUNT', 'NOT_ASSESSED', 'NO_BASE', 'NO_MATCH', 'RATE_MISSING', 'SEVERAL_CODES'].sort(),
		);
	});

	it('chaque raison propre a sa phrase, non vide, différente du code', () => {
		for (const r of Object.keys(VAT_PAIRING_REASON_LABELS)) {
			const p = raisonARattacher(r);
			expect(p).not.toBe('');
			expect(p).not.toBe(r);
		}
	});

	it('AMBIGUOUS, NO_MATCH, NO_BASE : le remède par la fiche, formulaire ou « Modifier les attributs »', () => {
		for (const r of ['AMBIGUOUS', 'NO_MATCH', 'NO_BASE']) {
			expect(raisonARattacher(r)).toContain('fiche de l’écriture');
			expect(raisonARattacher(r)).toContain('Modifier les attributs');
		}
		expect(raisonARattacher('NO_BASE')).toContain('importation');
	});

	it('SEVERAL_CODES : deux recours — écriture saisie à la main, écriture d’une pièce', () => {
		const p = raisonARattacher('SEVERAL_CODES');
		expect(p).toContain('saisie à la main');
		expect(p).toContain('pièce');
		expect(p).toContain('écart sera signalé');
	});

	it('RATE_MISSING et DEFERRED_VAT_ACCOUNT', () => {
		expect(raisonARattacher('RATE_MISSING')).toContain('complétez les taux');
		expect(raisonARattacher('DEFERRED_VAT_ACCOUNT')).toContain('pas encore pris en charge');
	});

	it('NOT_ASSESSED : sa phrase propre, non celle de 82-3c (une ligne de base à coder hors champ)', () => {
		expect(raisonARattacher('NOT_ASSESSED')).not.toBe(raisonSansProposition('NOT_ASSESSED'));
		expect(raisonARattacher('NOT_ASSESSED')).toContain('réglez l’année');
	});

	it('RECEIVED_MODE et NET_RATE_VAT_LINE : délégués à raisonSansProposition (une seule clé)', () => {
		for (const r of ['RECEIVED_MODE', 'NET_RATE_VAT_LINE']) {
			expect(raisonARattacher(r)).toBe(raisonSansProposition(r));
		}
		// Aucune promesse de correction (refusée pour l'écriture d'une pièce).
		expect(raisonARattacher('NET_RATE_VAT_LINE')).not.toMatch(/corrigez|modifiez/i);
	});

	it('raison inconnue : affichée par son code, jamais vide', () => {
		expect(raisonARattacher('RAISON_FUTURE')).toBe('RAISON_FUTURE');
	});
});

describe('paireJumelle — paire contre-passée (AC-3)', () => {
	// Rangs : 11 → 1, 12 → 2, 13 → 3 dans les deux écritures.
	const a = ecriture(501, [paire(13, [11, 12])], { reversedByEntryId: 502, reversedByEntryNumber: 402 });
	const b = ecriture(502, [paire(23, [21, 22])], { reversesEntryId: 501, reversesEntryNumber: 401 });

	it('même rang de ligne de TVA et même code : la paire de la contre-passation', () => {
		expect(paireJumelle(a, a.pairing.pairs[0], [a, b], 'Admin')).toBe(23);
		expect(paireJumelle(b, b.pairing.pairs[0], [a, b], 'Admin')).toBe(13);
	});

	it('autre code au même rang : aucune', () => {
		const c = ecriture(502, [paire(23, [21, 22], { vatCodeId: 99 })], { reversesEntryId: 501 });
		expect(paireJumelle(a, a.pairing.pairs[0], [a, c], 'Admin')).toBeNull();
	});

	it('même code à un autre rang : aucune', () => {
		const c = ecriture(502, [paire(21, [22, 23])], { reversesEntryId: 501 });
		expect(paireJumelle(a, a.pairing.pairs[0], [a, c], 'Admin')).toBeNull();
	});

	it('contre-passation absente de la page ou refusée : aucune', () => {
		expect(paireJumelle(a, a.pairing.pairs[0], [a], 'Admin')).toBeNull();
		const refusee = { ...b, vatAttributes: CLOS };
		expect(paireJumelle(a, a.pairing.pairs[0], [a, refusee], 'Admin')).toBeNull();
	});
});

describe('compteurAppariement et sélection partielle (AC-3, AC-4)', () => {
	it('N liens dans M écritures, dont K avec avertissement (notes neutres comprises)', () => {
		const a = ecriture(601, [paire(13, [11]), paire(14, [12])], {
			check: { warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 3, group: 2, expected: '8.10', found: '0.00' }] },
		});
		const b = ecriture(602, [paire(23, [21])]);
		const c = ecriture(603, [paire(33, [31])]);
		expect(compteurAppariement(new Set([13, 14, 23]), [a, b, c])).toEqual({ liens: 3, ecritures: 2, avecAvertissement: 1 });
	});

	it('sélection partielle : une écriture à deux paires dont une cochée', () => {
		const a = ecriture(701, [paire(13, [11]), paire(14, [12])]);
		expect(selectionPartielle(a, new Set([13]))).toBe(true);
		expect(selectionPartielle(a, new Set([13, 14]))).toBe(false);
		expect(selectionPartielle(a, new Set())).toBe(false);
		expect(selectionPartielle(ecriture(702, [paire(23, [21])]), new Set([23]))).toBe(false);
	});
});

describe('adapterReponse — VAT_PAIRING_NO_LONGER_MATCHES (AC-4)', () => {
	const a = ecriture(801, [paire(13, [11, 12])]);

	it('details.taxLineId → details.line = lineOrder de la ligne de l’aperçu ; motif au rang', () => {
		const rep = adapterReponse(
			{ accepted: [], failed: [{ entryId: 801, errorCode: 'VAT_PAIRING_NO_LONGER_MATCHES', details: { taxLineId: 13 } }] },
			[a],
		);
		expect(rep.failed[0].details).toEqual({ taxLineId: 13, line: 3 });
		const motif = motifRefus('VAT_PAIRING_NO_LONGER_MATCHES', rep.failed[0].details);
		expect(motif).toContain('3');
		expect(motif).toContain('rechargez la page');
	});

	it('taxLineId absent de l’aperçu : phrase sans rang, non vide', () => {
		const rep = adapterReponse(
			{ accepted: [], failed: [{ entryId: 801, errorCode: 'VAT_PAIRING_NO_LONGER_MATCHES', details: { taxLineId: 9999 } }] },
			[a],
		);
		expect(rep.failed[0].details).toEqual({ taxLineId: 9999 });
		const motif = motifRefus('VAT_PAIRING_NO_LONGER_MATCHES', rep.failed[0].details);
		expect(motif).toBe('La proposition a changé depuis l’affichage : rechargez la page.');
	});

	it('les autres refus passent tels quels', () => {
		const f = { entryId: 801, errorCode: 'OPTIMISTIC_LOCK_CONFLICT', details: null };
		expect(adapterReponse({ accepted: [], failed: [f] }, [a]).failed).toEqual([f]);
	});
});

describe('avertissementAppariement (AC-3, C-82-4b-10)', () => {
	it('found nul : note neutre par la phrase de l’onglet, non celle de 82-3c', () => {
		const w = { code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '0.00' };
		const a = avertissementAppariement(w);
		expect(a.note).toBe(true);
		expect(a.texte).toBe(
			'Ligne 2 : aucune ligne de TVA n’est rattachée à ce groupe (attendue : 8.10). Si l’une des lignes de TVA de l’écriture lui revient, rattachez-la à la main depuis la fiche de l’écriture.',
		);
		expect(a.texte).not.toBe(avertissementApercu(w).texte);
	});

	it('autre avertissement : la règle de 82-3c (phrase de 81-5a)', () => {
		const w = { code: 'VAT_AMOUNT_DEVIATION', line: 3, group: 1, expected: '8.10', found: '7.00' };
		expect(avertissementAppariement(w)).toEqual(avertissementApercu(w));
	});
});
