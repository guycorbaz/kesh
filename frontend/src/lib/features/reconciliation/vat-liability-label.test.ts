// Story tva4b-6 (AC-1, AC-2, AC-4, AC-5, AC-6, C-0-16, C-6-14) — la référence et les phrases d'une
// cible de paiement de TVA, choisies par UN `switch` sur `target.kind` : variante « décompte » pour
// `vat_return`, variante neutre pour toute autre valeur (aucune ne contient « décompte »).

import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
}));

import { vatLiabilityGapOf, vatLiabilityPhrases, vatLiabilityTargetLabel } from './vat-liability-label';
import { vatReturnRefLabel } from '$lib/features/vat-returns/vat-returns-labels';

const T2 = { year: 2026, period: 2, periodicity: 'quarterly', kind: 'initial', revision: 1 };
const decompte = { target: { kind: 'vat_return', id: 12 }, vatReturn: T2 };
const inconnu = { target: { kind: 'vat_instalment', id: 7 }, vatReturn: null };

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
		expect(p.proposal('payment', 'X')).toBe('Paiement de TVA proposé (cible « vat_instalment » n° 7)');
		expect(p.accepted('refund')).toBe('Remboursement de TVA rapproché (cible « vat_instalment » n° 7).');
		expect(p.noLongerMatches()).toContain('la dette de TVA');
	});
	it('annulation : aucune phrase propre (le générique s’applique)', () => {
		expect(p.cancelConfirm('payment', 'd', 'f')).toBeNull();
		expect(p.cancelDone('payment')).toBeNull();
	});
});
