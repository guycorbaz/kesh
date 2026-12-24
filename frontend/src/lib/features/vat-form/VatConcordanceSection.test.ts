// Story 83-3b (AC-2 à AC-6, AC-13) — la section *Concordance* : chargement et rechargement, réponse
// tardive ignorée, erreurs, résumé et différence de la réponse, trois statuts (pluriel), comptes
// lus et leurs liens, liste des écarts (genres, motifs, avertissement, base × taux, code inconnu,
// pied = différence, texte jamais HTML, 1 500 entrées), avis des comptes désignés, phrase des
// documents non codés.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import { concordance, ecart } from './vat-concordance.test-helper';
import { differee } from './vat-form.test-helper';
import type { VatConcordance } from './vat-concordance.types';

const m = vi.hoisted(() => ({ getVatConcordance: vi.fn(), fetchAccounts: vi.fn() }));

vi.mock('./vat-concordance.api', () => ({ getVatConcordance: m.getVatConcordance }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: m.fetchAccounts }));
// Intégration des Epics 82 et 83 (83-3b, L7) : le lien vers le recodage dépend du rôle.
const auth = vi.hoisted(() => ({
	authState: { currentUser: { role: 'Comptable' } as { role: string } | null }
}));
vi.mock('$lib/app/stores/auth.svelte', () => auth);

import VatConcordanceSection from './VatConcordanceSection.svelte';

beforeEach(() => {
	m.getVatConcordance.mockReset();
	m.fetchAccounts.mockReset();
	auth.authState.currentUser = { role: 'Comptable' };
});

async function rendre(data: VatConcordance, year = 2025, period = 2) {
	m.getVatConcordance.mockResolvedValue(data);
	const r = render(VatConcordanceSection, { year, period });
	await screen.findByTestId('vat-concordance-status');
	return r;
}

describe('VatConcordanceSection — chargement', () => {
	it('charge à son montage, état « chargement » pendant la lecture', async () => {
		const d = differee<VatConcordance>();
		m.getVatConcordance.mockReturnValue(d.promise);
		render(VatConcordanceSection, { year: 2025, period: 2 });
		expect(screen.getByTestId('vat-concordance-loading')).toBeTruthy();
		expect(m.getVatConcordance).toHaveBeenCalledWith(2025, 2);
		d.resolve(concordance());
		await screen.findByTestId('vat-concordance-status');
	});

	it('le titre de la section est de niveau 3, comme les sections voisines du formulaire', async () => {
		await rendre(concordance());
		const h = document.getElementById('vat-concordance-heading');
		expect(h?.tagName).toBe('H3');
	});

	it('recharge quand la période change', async () => {
		const r = await rendre(concordance());
		m.getVatConcordance.mockResolvedValue(concordance({ status: 'balanced', discrepancies: [] }));
		await r.rerender({ year: 2025, period: 3 });
		expect(m.getVatConcordance).toHaveBeenLastCalledWith(2025, 3);
		await waitFor(() => expect(screen.getByTestId('vat-concordance-status').dataset.status).toBe('balanced'));
		await r.rerender({ year: 2024, period: 3 });
		expect(m.getVatConcordance).toHaveBeenLastCalledWith(2024, 3);
	});

	it('une réponse tardive d’une période abandonnée est ignorée', async () => {
		const premiere = differee<VatConcordance>();
		const seconde = differee<VatConcordance>();
		m.getVatConcordance.mockReturnValueOnce(premiere.promise).mockReturnValueOnce(seconde.promise);
		const r = render(VatConcordanceSection, { year: 2025, period: 2 });
		await r.rerender({ year: 2025, period: 3 });
		seconde.resolve(concordance({ status: 'balanced', discrepancies: [] }));
		await waitFor(() => expect(screen.getByTestId('vat-concordance-status').dataset.status).toBe('balanced'));
		premiere.resolve(concordance());
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('vat-concordance-status').dataset.status).toBe('balanced');
		expect(screen.queryByTestId('vat-concordance-table')).toBeNull();
	});

	it('erreur (réseau, 500, 409, 404) → message de la section seule, par le message commun', async () => {
		for (const e of [
			new Error('réseau'),
			{ status: 500, code: 'INTERNAL', message: 'Erreur interne' },
			{ status: 409, code: 'VAT_FORM_UNAVAILABLE', message: 'Formulaire non servi' },
			{ status: 404, code: 'VAT_PERIOD_NOT_FOUND', message: 'Période introuvable' },
		]) {
			m.getVatConcordance.mockRejectedValueOnce(e);
			const r = render(VatConcordanceSection, { year: 2025, period: 2 });
			const msg = await screen.findByTestId('vat-concordance-error');
			expect(msg.getAttribute('role')).toBe('alert');
			if ('code' in e) expect(msg.textContent).toContain(e.message);
			r.unmount();
		}
	});
});

describe('VatConcordanceSection — résumé et statut', () => {
	it('la différence est celle de la réponse, négative affichée telle quelle', async () => {
		await rendre(concordance());
		expect(screen.getByTestId('vat-concordance-difference-inputTax').textContent).toContain('-10.00');
		expect(screen.getByTestId('vat-concordance-difference-taxDue').textContent).toContain('81.00');
		expect(screen.getByTestId('vat-concordance-row-taxDue').textContent).toContain('94.00');
		expect(screen.getByTestId('vat-concordance-row-taxDue').textContent).toContain('175.00');
	});

	it('trois statuts ; « N écarts » compte les écarts, singulier à un', async () => {
		const r = await rendre(concordance({ status: 'balanced', discrepancies: [], difference: { taxDue: '0.00', inputTax: '0.00' } }));
		expect(screen.getByTestId('vat-concordance-status').textContent).toContain('concordent avec le formulaire');
		expect(screen.queryByTestId('vat-concordance-table')).toBeNull();
		r.unmount();
		const r2 = await rendre(
			concordance({ status: 'amount_deviations_only', discrepancies: [ecart({ lineId: 5, kind: 'TAX_AMOUNT_DEVIATION', expected: '1.00', found: '1.10' })] }),
		);
		expect(screen.getByTestId('vat-concordance-status').textContent).toContain('s’écartent de base × taux');
		r2.unmount();
		const r3 = await rendre(concordance());
		expect(screen.getByTestId('vat-concordance-status').textContent).toContain('5 écarts à examiner');
		r3.unmount();
		await rendre(concordance({ discrepancies: [ecart({ lineId: 1, credit: '81.00', effectTaxDue: '81.00' })] }));
		expect(screen.getByTestId('vat-concordance-status').textContent).toContain('1 écart à examiner');
	});

	it('les comptes lus, liés au grand livre sur les bornes calendaires', async () => {
		await rendre(concordance());
		const lien = screen.getByTestId('vat-concordance-account-22');
		expect(lien.tagName).toBe('A');
		expect(lien.getAttribute('href')).toContain('2025-04-01');
		expect(lien.getAttribute('href')).toContain('2025-06-30');
		expect(screen.getByTestId('vat-concordance-accounts').textContent).toContain('Impôt préalable');
	});
});

describe('VatConcordanceSection — la liste des écarts', () => {
	it('chaque genre et chaque motif en clair ; form_warning porte le titre de l’avertissement', async () => {
		await rendre(
			concordance({
				discrepancies: [
					ecart({ lineId: 1, kind: 'UNCODED_LINE_ON_VAT_ACCOUNT' }),
					ecart({ lineId: 2, kind: 'CODED_LINE_NOT_COUNTED', reason: 'foreign_code' }),
					ecart({ lineId: 3, kind: 'CODED_LINE_NOT_COUNTED', reason: 'deferred_role' }),
					ecart({ lineId: 4, kind: 'CODED_LINE_NOT_COUNTED', reason: 'base_role' }),
					ecart({ lineId: 5, kind: 'CODED_LINE_NOT_COUNTED', reason: 'form_warning', formWarning: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION' }),
					ecart({ lineId: 6, kind: 'TAX_LINE_OFF_VAT_ACCOUNT' }),
					ecart({ lineId: 7, kind: 'TAX_LINE_ON_OTHER_SIDE' }),
					ecart({ lineId: 8, kind: 'TAX_AMOUNT_DEVIATION', expected: '81.00', found: '80.50' }),
				],
			}),
		);
		const genres = screen.getAllByTestId('vat-concordance-kind').map((e) => e.textContent ?? '');
		expect(genres[0]).toContain('TVA sans code sur un compte de TVA');
		expect(genres[1]).toContain('code d’une autre juridiction');
		expect(genres[2]).toContain('TVA différée');
		expect(genres[3]).toContain('ligne de base sur un compte de TVA');
		expect(genres[4]).toContain('Ligne de TVA d’un jour non inscrit au registre');
		expect(genres[5]).toContain('hors des comptes de TVA');
		expect(genres[6]).toContain('de l’autre côté');
		expect(genres[7]).toContain('base × taux');
		expect(screen.getByTestId('vat-concordance-deviation').textContent).toBe('attendu 81.00, trouvé 80.50');
	});

	it('genre et motif inconnus : code brut, sans planter', async () => {
		await rendre(concordance({ discrepancies: [ecart({ lineId: 1, kind: 'SOMETHING_NEW', reason: 'new_reason' })] }));
		expect(screen.getByTestId('vat-concordance-kind').textContent).toContain('SOMETHING_NEW');
		expect(screen.getByTestId('vat-concordance-kind').textContent).toContain('new_reason');
	});

	it('pied = différence du résumé (somme décimale)', async () => {
		const data = concordance();
		await rendre(data);
		expect(Number(screen.getByTestId('vat-concordance-total-taxDue').dataset.value)).toBe(Number(data.difference.taxDue));
		expect(Number(screen.getByTestId('vat-concordance-total-inputTax').dataset.value)).toBe(Number(data.difference.inputTax));
	});

	it('lien vers l’écriture, ligne surlignée ; libellé et compte rendus en texte', async () => {
		await rendre(concordance({ discrepancies: [ecart({ lineId: 7, description: '<b>x</b>', accountName: '<i>y</i>' })] }));
		expect(screen.getByTestId('vat-concordance-entry-7').getAttribute('href')).toBe('/journal-entries/107?lineId=7');
		const tableau = screen.getByTestId('vat-concordance-table');
		expect(tableau.textContent).toContain('<b>x</b>');
		expect(tableau.textContent).toContain('<i>y</i>');
		expect(tableau.querySelector('b')).toBeNull();
	});

	it('1 500 écarts : tous rendus, pied exact', async () => {
		const discrepancies = Array.from({ length: 1500 }, (_v, i) => ecart({ lineId: i + 1, effectTaxDue: '0.01' }));
		await rendre(concordance({ discrepancies, difference: { taxDue: '15.00', inputTax: '0.00' } }));
		expect(screen.getAllByTestId('vat-concordance-discrepancy')).toHaveLength(1500);
		expect(screen.getByTestId('vat-concordance-total-taxDue').dataset.value).toBe('15.0000');
	});

	it('phrase des documents non codés seulement s’il existe un écart sans code', async () => {
		const r = await rendre(concordance());
		expect(screen.getByTestId('vat-concordance-uncoded-help').textContent).toContain('écriture d’ouverture');
		r.unmount();
		await rendre(concordance({ discrepancies: [ecart({ lineId: 6, kind: 'TAX_LINE_OFF_VAT_ACCOUNT' })] }));
		expect(screen.queryByTestId('vat-concordance-uncoded-help')).toBeNull();
	});

	// Intégration des Epics 82 et 83 (83-3b, L7) — la phrase mène à l'écran du recodage (82-3c),
	// pour les seuls rôles que cet écran admet.
	it.each(['Admin', 'Comptable'])('phrase des documents non codés : lien vers le recodage (%s)', async (role) => {
		auth.authState.currentUser = { role };
		await rendre(concordance());
		const lien = screen.getByTestId('vat-concordance-recoding-link');
		expect(screen.getByTestId('vat-concordance-uncoded-help').contains(lien)).toBe(true);
		expect(lien.getAttribute('href')).toBe('/journal-entries/vat-recoding');
		expect(lien.textContent).toContain('Recoder la TVA des écritures');
	});

	it('phrase des documents non codés : aucun lien pour la Consultation, que le recodage renvoie', async () => {
		auth.authState.currentUser = { role: 'Consultation' };
		await rendre(concordance());
		expect(screen.getByTestId('vat-concordance-uncoded-help')).toBeTruthy();
		expect(screen.queryByTestId('vat-concordance-recoding-link')).toBeNull();
	});
});

describe('VatConcordanceSection — comptes désignés', () => {
	it('aucun avis, aucune lecture des comptes quand la liste est vide', async () => {
		await rendre(concordance());
		expect(screen.queryByTestId('vat-concordance-designated')).toBeNull();
		expect(m.fetchAccounts).not.toHaveBeenCalled();
	});

	it('une entrée de chaque côté, numéros résolus par la liste des comptes (archivés compris)', async () => {
		m.fetchAccounts.mockResolvedValue([
			{ id: 30, number: '2201' },
			{ id: 22, number: '2200' },
			{ id: 31, number: '1171' },
		]);
		await rendre(
			concordance({
				designatedAccountMismatches: [
					{ side: 'taxDue', designatedAccountId: 30, roleAccountId: 22 },
					{ side: 'inputTax', designatedAccountId: 31, roleAccountId: null },
				],
			}),
		);
		expect(m.fetchAccounts).toHaveBeenCalledWith(true);
		await waitFor(() => expect(screen.getByTestId('vat-concordance-designated-taxDue').textContent).toContain('n° 2201'));
		expect(screen.getByTestId('vat-concordance-designated-taxDue').textContent).toContain('(n° 2200)');
		const preal = screen.getByTestId('vat-concordance-designated-inputTax').textContent ?? '';
		expect(preal).toContain('n° 1171');
		expect(preal).toContain('aucun compte ne porte le rôle impôt préalable');
		expect(screen.getByTestId('vat-concordance-designated-link').getAttribute('href')).toBe('/settings/invoicing');
	});

	it('comptes non résolus (lecture en échec) : la phrase sans numéro', async () => {
		m.fetchAccounts.mockRejectedValue(new Error('réseau'));
		await rendre(concordance({ designatedAccountMismatches: [{ side: 'taxDue', designatedAccountId: 30, roleAccountId: null }] }));
		const p = screen.getByTestId('vat-concordance-designated-taxDue');
		await new Promise((res) => setTimeout(res, 0));
		expect(p.textContent).not.toContain('n°');
		expect(p.textContent).toContain('aucun compte ne porte le rôle TVA due');
	});

	it('un identifiant introuvable : la phrase sans numéro', async () => {
		m.fetchAccounts.mockResolvedValue([{ id: 30, number: '2201' }]);
		await rendre(concordance({ designatedAccountMismatches: [{ side: 'inputTax', designatedAccountId: 30, roleAccountId: 99 }] }));
		await new Promise((res) => setTimeout(res, 0));
		const p = screen.getByTestId('vat-concordance-designated-inputTax');
		expect(p.textContent).not.toContain('n°');
		expect(p.textContent).toContain('factures fournisseur');
	});
});

// Story tva4b-6 (AC-13, AC-20) — l'écriture de décompte d'une autre période (écart, avec le lien vers son
// décompte) et les écritures de décompte écartées de la comparaison (bloc sous la liste, hors pied).
describe('VatConcordanceSection — écritures de décompte (Story tva4b-6)', () => {
	const t1 = {
		vatReturnId: 12,
		year: 2025,
		period: 1,
		periodicity: 'quarterly',
		kind: 'initial',
		revision: 1,
		periodStart: '2025-01-01',
		periodEnd: '2025-03-31',
	};
	const horsPeriode = (avecRef: boolean) =>
		ecart({
			lineId: 9,
			kind: 'SETTLEMENT_ENTRY_OF_OTHER_PERIOD',
			debit: '81.00',
			effectTaxDue: '-81.00',
			...(avecRef ? { settledVatReturn: t1 } : {}),
		});

	it('écart avec settledVatReturn : la mention du décompte et son lien ; pied inchangé (effet du serveur)', async () => {
		const base = concordance();
		await rendre({ ...base, discrepancies: [...base.discrepancies, horsPeriode(true)] });
		const lignes = screen.getAllByTestId('vat-concordance-discrepancy');
		const l = lignes.find((x) => x.dataset.kind === 'SETTLEMENT_ENTRY_OF_OTHER_PERIOD')!;
		expect(l.textContent).toContain('Écriture de décompte d’une autre période');
		const a = l.querySelector<HTMLAnchorElement>('[data-testid="vat-concordance-settlement-link"]')!;
		expect(a.getAttribute('href')).toBe('/vat?returnId=12');
		expect(a.textContent).toContain('Trimestre 1 de 2025');
		// Le pied somme les effets du serveur : 81.00 + (−81.00).
		expect(screen.getByTestId('vat-concordance-total-taxDue').dataset.value).toBe('0.0000');
	});

	it('écart sans settledVatReturn : le libellé seul, sans lien', async () => {
		await rendre(concordance({ discrepancies: [horsPeriode(false)] }));
		expect(screen.getByTestId('vat-concordance-kind').textContent).toContain('Écriture de décompte d’une autre période');
		expect(screen.queryByTestId('vat-concordance-settlement-link')).toBeNull();
	});

	it('settlementEntries non vide : le bloc, trois états et une valeur inconnue brute, liens ; ni pied ni « N écarts » touchés', async () => {
		const sortie = (entryId: number, state: string) => ({
			entryId,
			entryNumber: 500 + entryId,
			entryDate: '2025-04-15',
			state,
			settledVatReturn: t1,
			effectTaxDue: '-81.00',
			effectInputTax: '10.00',
		});
		const base = concordance();
		await rendre({
			...base,
			settlementEntries: [sortie(1, 'live'), sortie(2, 'cancelled'), sortie(3, 'reversal'), sortie(4, 'future_state')],
		});
		const bloc = screen.getByTestId('vat-concordance-settlement-entries');
		expect(bloc.textContent).toContain('Écritures de décompte écartées de la comparaison');
		const lignes = screen.getAllByTestId('vat-concordance-settlement-entry');
		expect(lignes.map((l) => l.textContent?.includes('en vigueur'))).toEqual([true, false, false, false]);
		expect(lignes[1].textContent).toContain('annulée');
		expect(lignes[2].textContent).toContain('contre-passation');
		expect(lignes[3].textContent).toContain('future_state');
		expect(lignes[0].querySelector('a[href="/journal-entries/1"]')).toBeTruthy();
		expect(lignes[0].querySelector('a[href="/vat?returnId=12"]')?.textContent).toContain('Trimestre 1 de 2025');
		expect(lignes[0].textContent).toContain('-81.00');
		// Ni le pied ni le statut ne bougent : ce sont ceux de la liste des écarts.
		expect(screen.getByTestId('vat-concordance-total-taxDue').dataset.value).toBe('81.0000');
		expect(screen.getByTestId('vat-concordance-status').textContent).toContain('5 écarts');
	});

	it('settlementEntries vide ou absent : aucun bloc', async () => {
		const r = await rendre(concordance({ settlementEntries: [] }));
		expect(screen.queryByTestId('vat-concordance-settlement-entries')).toBeNull();
		r.unmount();
		await rendre(concordance());
		expect(screen.queryByTestId('vat-concordance-settlement-entries')).toBeNull();
	});
});
