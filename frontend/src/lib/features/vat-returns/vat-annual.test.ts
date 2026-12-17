// Story 84-5 (AC-21, AC-23) — fonctions pures de la concordance annuelle : chiffres avec ou sans
// différence (delta, puis montant déclaré), lignes par taux non nulles, statut et phrase des délais,
// blocages (une ligne par période, lien), phrases de l'étape « périmé », notices traduites
// (PERIOD_REOPENED par `vatReturnNoticeLabel`, code inconnu : phrase du serveur, jamais le code).

import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import {
	hasDifference,
	nonZeroRateLines,
	splitByDifference,
	vatAnnualBlockingItems,
	vatAnnualDeadlineFiscalYear,
	vatAnnualDeadlineStatusLabel,
	vatAnnualDeadlineText,
	vatAnnualNoticeLabel,
	vatAnnualPeriodLabel,
	vatAnnualStaleBasisChangedLabel,
	vatAnnualStaleBlockingLabels,
} from './vat-annual';
import { concordanceAnnuelle } from './vat-returns.test-helper';

afterEach(() => vi.restoreAllMocks());

describe('chiffres et lignes non nuls', () => {
	it('hasDifference : le delta, ou le montant déclaré par une concordance déposée', () => {
		expect(hasDifference({ delta: '200.00' })).toBe(true);
		expect(hasDifference({ delta: '-0.00' })).toBe(false);
		expect(hasDifference({ delta: '0.00', declared: null })).toBe(false);
		expect(hasDifference({ delta: '0.00', declared: '15.00' })).toBe(true);
		expect(hasDifference({ delta: '0', declared: '0.0000' })).toBe(false);
	});

	it('splitByDifference : ordre conservé, sans différence à part', () => {
		const { different, same } = splitByDifference(concordanceAnnuelle().figures);
		expect(different.map((f) => f.box)).toEqual([200, 299, 500]);
		expect(same.map((f) => f.box)).toEqual([400]);
	});

	it('nonZeroRateLines : base ou impôt qui diffère', () => {
		const l = concordanceAnnuelle().suppliesPerRate[0];
		expect(nonZeroRateLines([l, { ...l, box: 302, deltaBase: '0.00', deltaTax: '0.00' }, { ...l, box: 312, deltaBase: '0.00' }])).toHaveLength(2);
	});
});

describe('délais', () => {
	it('statut en texte, inconnu brut', () => {
		expect(vatAnnualDeadlineStatusLabel('open')).toBe('ouvert');
		expect(vatAnnualDeadlineStatusLabel('deadline_passed')).toBe('délai dépassé');
		expect(vatAnnualDeadlineStatusLabel('finalized')).toBe('finalisée');
		expect(vatAnnualDeadlineStatusLabel('autre')).toBe('autre');
	});

	it('phrase : période où corriger, échéance, finalisation, dates suisses', () => {
		const d = concordanceAnnuelle().deadlines[0];
		expect(vatAnnualDeadlineText(d)).toBe(
			'Corrections au plus tard dans le décompte du 01.04.2026 au 30.06.2026 (dû le 31.08.2026) ; année finalisée par l’AFC le 28.08.2026',
		);
		expect(vatAnnualDeadlineFiscalYear(d)).toBe('« Exercice 2025 »');
		expect(vatAnnualDeadlineFiscalYear({ ...d, fiscalYearName: null, assumedFiscalYearEnd: true })).toBe(
			'Exercice supposé clos le 31.12.2025',
		);
	});
});

describe('blocages', () => {
	it('une ligne par période, avec la période à ouvrir ; année pas finie ; code inconnu sans le code', () => {
		const items = vatAnnualBlockingItems(
			[
				{ code: 'period_not_filed', params: { periods: [3] } },
				{ code: 'period_draft_pending', params: { periods: [{ period: 4, returnId: 9 }] } },
				{ code: 'annual_draft_exists', params: { returnId: 30 } },
				{ code: 'annual_filed', params: { returnId: 31 } },
				{ code: 'year_not_ended', params: { till: '2025-12-31' } },
				{ code: 'INCONNU', params: {} },
			],
			2025,
			'quarterly',
		);
		expect(items.map((i) => [i.code, i.period])).toEqual([
			['period_not_filed', 3],
			['period_draft_pending', 4],
			['annual_draft_exists', null],
			['annual_filed', null],
			['year_not_ended', null],
			['INCONNU', null],
		]);
		expect(items[0].text).toBe('Trimestre 3 de 2025 : aucun décompte déposé.');
		expect(items[1].text).toContain('Trimestre 4 de 2025 : un brouillon de décompte attend');
		expect(items[3].text).toContain('2025 est déjà déposée');
		expect(items[4].text).toContain('disponible après le 31.12.2025');
		expect(items[5].text).not.toContain('INCONNU');
	});

	it('périodicité inconnue : « année / n »', () => {
		expect(vatAnnualPeriodLabel('x', 2, 2025)).toBe('2025 / 2');
	});

	it('étape périmé : brouillon de rectificatif par période, basisChanged', () => {
		expect(
			vatAnnualStaleBlockingLabels([{ code: 'period_draft_pending', params: { periods: [{ period: 1, returnId: 5 }] } }], 2025, 'quarterly'),
		).toEqual(['Un brouillon de rectificatif attend dans la période Trimestre 1 de 2025.']);
		expect(vatAnnualStaleBlockingLabels([{ code: 'period_not_filed', params: { periods: [2] } }], 2025, 'quarterly')).toEqual([
			'Trimestre 2 de 2025 : aucun décompte déposé.',
		]);
		expect(vatAnnualStaleBasisChangedLabel()).toContain('Une période déposée ou rectifiée a changé');
	});
});

describe('notices', () => {
	it('les neuf codes traduits, jamais le code brut', () => {
		const cas: [string, Record<string, unknown>, string][] = [
			['PERIOD_REOPENED', { periods: [{ period: 2, declaredDelta: [] }] }, 'Périodes rouvertes (2)'],
			// Story 84-7 (AC-12) : la phrase de l'écran, non celle du serveur.
			['CORRECTION_DRAFT_ORPHANED', { periods: [{ period: 2, returnId: 41 }] }, 'devenus sans objet (périodes 2)'],
			['FISCAL_YEAR_OPEN', { fiscalYearName: 'Ex 2025' }, '« Ex 2025 » n’est pas clos'],
			['CORRECTION_DEADLINE_PASSED', { filingDue: '2026-08-31' }, 'dû le 31.08.2026, art. 72 LTVA'],
			['PERIOD_FINALIZED', { finalizedOn: '2026-08-28' }, 'finalisée depuis le 28.08.2026'],
			['PERIOD_SPLIT_MISMATCH', { boxes: [200, 302] }, 'aux chiffres 200, 302'],
			['PERIOD_OUTSIDE_REGISTRATION', { periods: [1] }, 'hors de l’inscription (1)'],
			['PORTAL_IMPORT_UNCONFIRMED', {}, 'saisissez la colonne « Différence » du tableau imprimé'],
			['NO_DIFFERENCE', {}, 'il n’y a rien à déposer'],
		];
		for (const [code, params, attendu] of cas) {
			const t = vatAnnualNoticeLabel({ code, params, message: 'phrase du serveur' });
			expect(t).toContain(attendu);
			expect(t).not.toContain(code);
		}
	});

	it('code inconnu : la phrase du serveur ; sans phrase, la phrase générique', () => {
		expect(vatAnnualNoticeLabel({ code: 'NEUF', params: {}, message: 'Phrase du serveur.' })).toBe('Phrase du serveur.');
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		expect(vatAnnualNoticeLabel({ code: 'NEUF', params: {} })).toContain('point à vérifier');
		expect(warn).toHaveBeenCalledTimes(1);
	});
});
