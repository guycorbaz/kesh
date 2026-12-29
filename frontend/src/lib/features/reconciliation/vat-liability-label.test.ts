// Story tva4b-6 (AC-1, AC-2, AC-4, AC-5, AC-6, C-0-16, C-6-14) — la référence et les phrases d'une
// cible de paiement de TVA, choisies par UN `switch` sur `target.kind` : variante « décompte » pour
// `vat_return`, variante neutre pour toute autre valeur (aucune ne contient « décompte »).

import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
}));

import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import {
	sameVatLiabilityTarget,
	vatLiabilityGapOf,
	vatLiabilityPhrases,
	vatLiabilityTargetLabel,
} from './vat-liability-label';
import { vatReturnHref, vatReturnRefLabel } from '$lib/features/vat-returns/vat-returns-labels';

const T2 = { year: 2026, period: 2, periodicity: 'quarterly', kind: 'initial', revision: 1 };
const decompte = { target: { kind: 'vat_return', id: 12 }, vatReturn: T2 };
// Story 87-5b (T-8) — `vat_instalment` est désormais un genre connu : le genre inconnu passe à `vat_future`.
const inconnu = { target: { kind: 'vat_future', id: 7 }, vatReturn: null };
const I2 = { year: 2027, sequence: 2, dueDate: '2027-08-30' };
const acompte = { target: { kind: 'vat_instalment', id: 7 }, vatReturn: null, vatInstalment: I2 };
const acompteSansRef = { target: { kind: 'vat_instalment', id: 7 }, vatReturn: null, vatInstalment: null };

describe('vatLiabilityTargetLabel', () => {
	it('décompte : exactement vatReturnRefLabel', () => {
		expect(vatLiabilityTargetLabel(decompte)).toBe(vatReturnRefLabel(T2));
		expect(vatLiabilityTargetLabel(decompte)).toBe('Trimestre 2 de 2026');
	});
	it('décompte sans vatReturn (null ou absent) : « n° id »', () => {
		expect(vatLiabilityTargetLabel({ target: { kind: 'vat_return', id: 12 }, vatReturn: null })).toBe('n° 12');
		expect(vatLiabilityTargetLabel({ target: { kind: 'vat_return', id: 12 } })).toBe('n° 12');
	});
	it('kind inconnu : « la dette de TVA », jamais le kind brut', () => {
		expect(vatLiabilityTargetLabel(inconnu)).toBe('la dette de TVA');
	});
});

describe('vatLiabilityGapOf — test de chaîne, non calcul', () => {
	it('null, vide et zéros : aucun écart', () => {
		expect(vatLiabilityGapOf(null)).toBeNull();
		expect(vatLiabilityGapOf('')).toBeNull();
		expect(vatLiabilityGapOf('0.00')).toBeNull();
		expect(vatLiabilityGapOf('-0')).toBeNull();
	});
	it('positif : la transaction dépasse ; négatif : inférieure ; valeur sans signe', () => {
		expect(vatLiabilityGapOf('5.20')).toEqual({ over: true, gap: '5.20' });
		expect(vatLiabilityGapOf('-5.20')).toEqual({ over: false, gap: '5.20' });
	});
});

describe('vatLiabilityPhrases — variante décompte', () => {
	const p = vatLiabilityPhrases(decompte);
	it('ligne', () => {
		expect(p.proposal('payment', 'X')).toBe('Paiement du décompte TVA X');
		expect(p.proposal('refund', 'X')).toBe('Remboursement du décompte TVA X');
	});
	it('écart dans son sens', () => {
		expect(p.gap({ over: true, gap: '5.00' }, '100.00')).toContain('dépasse de 5.00 le montant confirmé du décompte (100.00)');
		expect(p.gap({ over: false, gap: '5.00' }, '100.00')).toContain('est inférieur de 5.00 au montant confirmé du décompte (100.00)');
	});
	it('bilan', () => {
		expect(p.accepted('payment')).toBe('Décompte TVA Trimestre 2 de 2026 : paiement rapproché.');
		expect(p.accepted('refund')).toBe('Décompte TVA Trimestre 2 de 2026 : remboursement rapproché.');
	});
	it('refus commun', () => {
		expect(p.noLongerMatches()).toContain('du décompte TVA Trimestre 2 de 2026');
	});
	it('confirmation et toast d’annulation selon le sens', () => {
		expect(p.cancelConfirm('payment', '01.07.2026', '2026')).toContain('le paiement du décompte TVA Trimestre 2 de 2026 sera retiré et le décompte redeviendra à payer');
		expect(p.cancelConfirm('refund', '01.07.2026', '2026')).toContain('redeviendra en attente de remboursement');
		expect(p.cancelDone('payment')).toBe('Rapprochement annulé : le décompte TVA Trimestre 2 de 2026 est de nouveau à payer.');
		expect(p.cancelDone('refund')).toBe(
			'Rapprochement annulé : le décompte TVA Trimestre 2 de 2026 est de nouveau en attente de remboursement.',
		);
	});
});

describe('vatLiabilityPhrases — variante neutre (kind inconnu) : jamais « décompte »', () => {
	const p = vatLiabilityPhrases(inconnu);
	it('chaque phrase', () => {
		const phrases = [
			p.proposal('payment', 'X'),
			p.proposal('refund', 'X'),
			p.gap({ over: true, gap: '5.00' }, '100.00'),
			p.gap({ over: false, gap: '5.00' }, '100.00'),
			p.accepted('payment'),
			p.accepted('refund'),
			p.noLongerMatches(),
		];
		for (const s of phrases) expect(s).not.toMatch(/décompte/i);
		expect(p.proposal('payment', 'X')).toBe('Paiement de TVA proposé (cible « vat_future » n° 7)');
		expect(p.accepted('refund')).toBe('Remboursement de TVA rapproché (cible « vat_future » n° 7).');
		expect(p.noLongerMatches()).toContain('la dette de TVA');
	});
	it('annulation : aucune phrase propre (le générique s’applique)', () => {
		expect(p.cancelConfirm('payment', 'd', 'f')).toBeNull();
		expect(p.cancelDone('payment')).toBeNull();
	});
});

// Story 87-5b (AC-6, AC-7, T-8) — le bras `vat_instalment`, le lien généralisé (`href`) et
// l'égalité de deux cibles.
describe('vatLiabilityTargetLabel — acompte', () => {
	it('acompte : « 2027 n° 2 — échéance 30.08.2027 »', () => {
		expect(vatLiabilityTargetLabel(acompte)).toBe('2027 n° 2 — échéance 30.08.2027');
	});
	it('acompte sans vatInstalment (null ou absent) : « n° id »', () => {
		expect(vatLiabilityTargetLabel(acompteSansRef)).toBe('n° 7');
		expect(vatLiabilityTargetLabel({ target: { kind: 'vat_instalment', id: 7 } })).toBe('n° 7');
	});
});

describe('vatLiabilityPhrases — variante acompte', () => {
	const p = vatLiabilityPhrases(acompte);
	it('href : l’écran des acomptes à l’année de l’acompte, la ligne en évidence', () => {
		expect(p.href).toBe('/vat/instalments?year=2027&highlight=7');
		expect(vatLiabilityPhrases(acompteSansRef).href).toBeNull();
	});
	it('les huit sorties, aucune ne nomme un décompte', () => {
		expect(p.proposal('payment', 'X')).toBe('Paiement de l’acompte TVA X');
		expect(p.gap({ over: true, gap: '5.00' }, '100.00')).toBe(
			'Le montant de la transaction dépasse de 5.00 le montant de l’acompte (100.00) : si vous acceptez, l’écart reste au compte de décompte.',
		);
		expect(p.gap({ over: false, gap: '5.00' }, '100.00')).toBe(
			'Le montant de la transaction est inférieur de 5.00 au montant de l’acompte (100.00) : si vous acceptez, l’écart reste au compte de décompte.',
		);
		expect(p.accepted('payment')).toBe('Acompte TVA 2027 n° 2 — échéance 30.08.2027 : paiement rapproché.');
		expect(p.acceptedGap('2.00')).toBe('Écart de 2.00 laissé au compte de décompte.');
		expect(p.noLongerMatches()).toContain('de l’acompte TVA 2027 n° 2 — échéance 30.08.2027 ne correspond plus');
		expect(p.cancelConfirm('payment', '01.07.2027', '2027')).toBe(
			'Une écriture inverse datée du 01.07.2027 (date de l’écriture du rapprochement) sera passée dans « 2027 », le paiement de l’acompte TVA 2027 n° 2 — échéance 30.08.2027 sera retiré et l’acompte redeviendra à payer ; la transaction redeviendra à rapprocher.',
		);
		expect(p.cancelDone('payment')).toBe('Rapprochement annulé : l’acompte TVA 2027 n° 2 — échéance 30.08.2027 est de nouveau à payer.');
		for (const t of [p.proposal('payment', 'X'), p.accepted('payment'), p.noLongerMatches(), p.cancelDone('payment') ?? '']) {
			expect(t).not.toMatch(/décompte TVA/);
		}
	});
	it('sans vatInstalment : « n° id » dans les phrases', () => {
		const q = vatLiabilityPhrases(acompteSansRef);
		expect(q.accepted('payment')).toBe('Acompte TVA n° 7 : paiement rapproché.');
	});
	it('direction = refund (jamais servie pour un acompte) : phrases neutres, aucune annulation propre', () => {
		expect(p.proposal('refund', 'X')).toBe('Remboursement de TVA proposé (cible « vat_instalment » n° 7)');
		expect(p.accepted('refund')).toBe('Remboursement de TVA rapproché (cible « vat_instalment » n° 7).');
		expect(p.cancelConfirm('refund', 'd', 'f')).toBeNull();
		expect(p.cancelDone('refund')).toBeNull();
	});
});

describe('vatLiabilityPhrases — href des autres bras', () => {
	it('décompte : vatReturnHref(id) ; inconnu : null', () => {
		expect(vatLiabilityPhrases(decompte).href).toBe(vatReturnHref(12));
		expect(vatLiabilityPhrases(inconnu).href).toBeNull();
		expect(vatLiabilityPhrases(null).href).toBeNull();
	});
});

describe('sameVatLiabilityTarget', () => {
	it('même genre et même id → vrai ; même id, autre genre → faux ; même genre, autre id → faux', () => {
		expect(sameVatLiabilityTarget({ kind: 'vat_instalment', id: 7 }, { kind: 'vat_instalment', id: 7 })).toBe(true);
		expect(sameVatLiabilityTarget({ kind: 'vat_instalment', id: 7 }, { kind: 'vat_return', id: 7 })).toBe(false);
		expect(sameVatLiabilityTarget({ kind: 'vat_return', id: 7 }, { kind: 'vat_return', id: 8 })).toBe(false);
	});
});

/**
 * Story 87-5b (T-8, M-10) — la garde du `switch` unique : hors de `vat-liability-label.ts` et des
 * tests, aucun fichier de `lib/features/reconciliation/` ne choisit par `target.kind` — ni `switch`
 * sur `target.kind`, ni `case` d'un genre de cible, ni comparaison `===`/`!==` dont un côté est
 * `target.kind`. L'attribut `data-target-kind={….target.kind}` n'est pas une comparaison.
 */
describe('garde : un seul choix par genre de cible, dans ce module', () => {
	const DOSSIER = 'src/lib/features/reconciliation';
	const SWITCH = /switch\s*\([^)]*target\.kind/;
	const CASE = /case\s+['"](vat_return|vat_instalment)['"]/;
	const COMPARAISON = /target\.kind\s*[!=]==|[!=]==\s*[\w.?]*target\.kind/;

	function sources(): string[] {
		return readdirSync(DOSSIER)
			.map((f) => join(DOSSIER, f))
			.filter((f) => statSync(f).isFile())
			.filter((f) => /\.(ts|svelte)$/.test(f) && !f.endsWith('.test.ts') && !f.endsWith('vat-liability-label.ts'));
	}

	function sites(texte: string): string[] {
		return texte.split('\n').filter((l) => SWITCH.test(l) || CASE.test(l) || COMPARAISON.test(l));
	}

	it('cas témoins : un `switch` sur un autre `.kind` et l’attribut ne comptent pas ; les trois formes comptent', () => {
		expect(sites('switch (gesture.kind) {')).toEqual([]);
		expect(sites('data-target-kind={vl.target.kind}')).toEqual([]);
		expect(sites('switch (v.target.kind) {')).toHaveLength(1);
		expect(sites("case 'vat_instalment':")).toHaveLength(1);
		expect(sites('a.target.kind === b.target.kind')).toHaveLength(1);
		expect(sites("'vat_return' !== x.target.kind")).toHaveLength(1);
	});

	it('le dossier en a zéro', () => {
		const fichiers = sources();
		expect(fichiers.length).toBeGreaterThan(5);
		const trouves = fichiers.flatMap((f) => sites(readFileSync(f, 'utf-8')).map((l) => `${f}: ${l.trim()}`));
		expect(trouves).toEqual([]);
	});
});
