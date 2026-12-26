// Story 86-5b (AC-8, M2, M18) — le détail d'une activité : la ligne trouvée par `box` et
// `activityId`, ses contributions par activité (jamais par le taux : deux activités au même taux),
// le titre de l'activité sans numéro de chiffre, la phrase de résumé et sa variante sans taux, une
// colonne ; une acquisition d'une méthode simple en une colonne, en effective en deux.
import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import VatFormBoxDetail, { contributionsTo, detailIsSingle, detailTarget } from './VatFormBoxDetail.svelte';
import { formulaire, formulaireTdfn, ligne } from './vat-form.test-helper';

describe('detailTarget / contributionsTo — activité (Story 86-5b)', () => {
	it('deux activités au même taux net : le détail de A ne porte que les lignes de A (M2)', () => {
		const f = formulaireTdfn();
		const t = detailTarget(f, 323, null, 7);
		expect(t?.kind).toBe('activity');
		const lignes = f.lines.filter((l) => contributionsTo(l.contributions, t!).length > 0).map((l) => l.lineId);
		expect(lignes).toEqual([21, 23]);
	});

	it('une activité absente, ou un chiffre faux : rien (le détail se retire)', () => {
		const f = formulaireTdfn();
		expect(detailTarget(f, 323, null, 99)).toBeNull();
		expect(detailTarget(f, 324, null, 7)).toBeNull();
		expect(detailTarget(formulaire(), 323, null, 7)).toBeNull();
	});

	it('mode une colonne : activité, et acquisition d’une méthode simple ; deux colonnes en effective (M18)', () => {
		const tdfn = formulaireTdfn();
		expect(detailIsSingle(detailTarget(tdfn, 323, null, 7)!, tdfn.method)).toBe(true);
		expect(detailIsSingle(detailTarget(tdfn, 383, '8.10')!, tdfn.method)).toBe(true);
		const eff = formulaire({
			acquisitions: [{ box: 383, category: 'normal', rate: '8.10', base: '100.00', tax: '8.10' }],
			lines: [ligne({ lineId: 1, entryId: 1, contributions: [{ box: 383, rate: '8.10', part: 'base', amount: '100.00' }] })],
		});
		expect(detailIsSingle(detailTarget(eff, 383, '8.10')!, eff.method)).toBe(false);
	});
});

describe('VatFormBoxDetail — activité (Story 86-5b)', () => {
	it('titre de l’activité (sans numéro de chiffre), résumé, lignes de A seules, total égal à la base', () => {
		render(VatFormBoxDetail, { form: formulaireTdfn(), box: 323, rate: null, activity: 7, onClose: () => {} });
		const titre = screen.getByRole('heading', { level: 2 }).textContent ?? '';
		// Revue P1 (T2-L2) : sans redite « l’activité Activité ».
		expect(titre.trim()).toBe('Détail de l’activité 12345 — Conseil');
		expect(titre).not.toContain('323');
		const resume = screen.getByTestId('vat-form-detail-activity-summary').textContent ?? '';
		expect(resume).toBe('Taux net 6,2 % — chiffre d’affaires TVA comprise 1’200.20 — impôt 74.41');
		// Passe P2 (L1) : le taux d'un bloc dans la phrase, sans espace insécable.
		const taux = screen.getByTestId('vat-form-detail-activity-rate');
		expect(taux.textContent).toBe('6,2 %');
		expect(taux.className).toContain('whitespace-nowrap');
		const table = screen.getByTestId('vat-form-detail-table');
		expect(table.textContent).toContain('1’200.20');
		expect(table.textContent).not.toContain('500.00');
	});

	it('taux net manquant : la variante sans taux', () => {
		render(VatFormBoxDetail, { form: formulaireTdfn(), box: 323, rate: null, activity: 9, onClose: () => {} });
		const resume = screen.getByTestId('vat-form-detail-activity-summary').textContent ?? '';
		expect(resume).toBe('Taux net manquant — chiffre d’affaires TVA comprise 49.80 — impôt non calculé');
		expect(resume).not.toContain('%');
	});

	it('une ligne par taux d’effective : titre au taux de la règle unique (« 8,1 % »)', () => {
		render(VatFormBoxDetail, { form: formulaire(), box: 303, rate: '8.10', onClose: () => {} });
		const titre = screen.getByRole('heading', { level: 2 }).textContent ?? '';
		expect(titre).toContain('8,1 %');
		expect(titre).not.toContain('8.10 %');
	});

	it('passe P3 (M2) — le détail du 415 en TDFN : intitulé du formulaire TDFN de l’AFC, jamais « impôt préalable » ; en effective, inchangé', () => {
		const correction = { box: 415, entryId: 50, entryNumber: 50, entryDate: '2025-03-01', vatCodeId: 8, vatCode: 'COR', reason: 'Reprise', amount: '10.00' };
		const lignes = [ligne({ lineId: 30, entryId: 50, contributions: [{ box: 415, rate: null, part: 'tax', amount: '10.00' }] })];
		const { unmount } = render(VatFormBoxDetail, {
			form: formulaireTdfn({ corrections: [correction], lines: lignes }),
			box: 415,
			rate: null,
			onClose: () => {},
		});
		const intitule = 'Corrections en cas de prise en charge dans le cadre de la procédure de déclaration (art. 38)';
		expect(screen.getByRole('heading', { level: 2 }).textContent).toContain(intitule);
		// Passe P4 (L1) : le tableau a un titre court, l'intitulé n'est écrit qu'une fois.
		expect(screen.getByTestId('vat-form-corrections-title').textContent?.trim()).toBe('Corrections');
		expect(screen.getByTestId('vat-form-detail').textContent?.split(intitule).length).toBe(2);
		expect(screen.getByTestId('vat-form-detail').textContent).not.toContain('préalable');
		unmount();
		render(VatFormBoxDetail, { form: formulaire({ corrections: [correction], lines: lignes }), box: 415, rate: null, onClose: () => {} });
		expect(screen.getByTestId('vat-form-corrections-title').textContent?.trim()).toBe('Corrections de l’impôt préalable');
	});
});
