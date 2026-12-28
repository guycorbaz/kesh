// Story 84-5 (AC-21, AC-22, AC-23) — la section « Concordance annuelle » : prête (délais en texte,
// notice traduite, tableau, chiffres sans différence repliés, lignes par taux, période rouverte,
// lignes du delta et leur lien), non prête par chaque raison (liens vers la période), sans
// différence, provisoire, brouillon (XML, Supprimer, dialogue à case qui seule active Confirmer et
// envoie `acknowledgeIrreversible`, étape « périmé » avec `basisChanged` et `blocking`), déposée
// (colonne *Déclaré par la concordance*, phrase, période modifiée, bandeau, aucun geste),
// Consultation (aucun geste d'écriture), erreurs (méthode non servie, refus de la création).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	getAnnualReconciliation: vi.fn(),
	createAnnualReconciliation: vi.fn(),
	getVatReturn: vi.fn(),
	fileVatReturn: vi.fn(),
	deleteVatReturn: vi.fn(),
	downloadVatReturnXml: vi.fn(),
	lockBooks: vi.fn(),
	goto: vi.fn(),
	listVatReturnDocuments: vi.fn(),
	getVatSettlement: vi.fn(),
	readVatReturnPayment: vi.fn(),
}));

// Story tva4b-5 (AC-1, AC-8) — les panneaux de comptabilisation et de paiement de la concordance déposée.
vi.mock('./vat-return-settlement.api', () => ({
	getVatSettlement: m.getVatSettlement,
	settleVatReturn: vi.fn(),
	cancelVatSettlement: vi.fn(),
	getVatPaymentProposal: vi.fn(),
	setVatReturnPayment: vi.fn(),
	readVatReturnPayment: m.readVatReturnPayment,
}));

vi.mock('./vat-returns.api', () => ({
	getAnnualReconciliation: m.getAnnualReconciliation,
	createAnnualReconciliation: m.createAnnualReconciliation,
	getVatReturn: m.getVatReturn,
	fileVatReturn: m.fileVatReturn,
	deleteVatReturn: m.deleteVatReturn,
	downloadVatReturnXml: m.downloadVatReturnXml,
}));
// Story 84-6b (AC-1) — le panneau des pièces monté dans la section lit ses propres données.
vi.mock('./vat-return-documents.api', () => ({
	listVatReturnDocuments: m.listVatReturnDocuments,
	addVatReturnDocument: vi.fn(),
	downloadVatReturnDocument: vi.fn(),
}));
vi.mock('$lib/features/settings/settings.api', () => ({ lockBooks: m.lockBooks }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
vi.mock('$app/navigation', () => ({ goto: m.goto }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import { authState } from '$lib/app/stores/auth.svelte';
import VatAnnualReconciliation from './VatAnnualReconciliation.svelte';
import { concordanceAnnuelle, decompte, depose, erreur, vueProposee } from './vat-returns.test-helper';
import type { VatAnnualReconciliation as Concordance } from './vat-returns.types';

function connecter(role: 'Admin' | 'Comptable' | 'Consultation') {
	authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 }, { broadcast: false });
}

const onChanged = vi.fn();

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
	m.listVatReturnDocuments.mockResolvedValue([]);
	m.getVatSettlement.mockResolvedValue(vueProposee({ basis: 'annual' }));
	m.readVatReturnPayment.mockResolvedValue(depose({ id: 31, kind: 'annual', period: 0, paymentStatus: 'open', paymentDueDate: null }));
	onChanged.mockReset();
	connecter('Comptable');
});

async function rendre(c: Concordance | Error | Record<string, unknown> = concordanceAnnuelle()) {
	if (c instanceof Error || ('status' in c && 'code' in c)) m.getAnnualReconciliation.mockRejectedValue(c);
	else m.getAnnualReconciliation.mockResolvedValue(c);
	const r = render(VatAnnualReconciliation, { year: 2025, onChanged });
	await waitFor(() => expect(m.getAnnualReconciliation).toHaveBeenCalledWith(2025));
	return r;
}

const brouillon = () => decompte({ id: 30, kind: 'annual', period: 0, version: 2, periodStart: '2025-01-01', periodEnd: '2025-12-31' });

describe('prête', () => {
	it('délais en texte, notice traduite, tableau par chiffre, sans différence repliés, lignes par taux', async () => {
		await rendre();
		const delai = await screen.findByTestId('vat-returns-annual-deadline');
		expect(delai.textContent).toContain('Exercice 2025');
		expect(delai.textContent).toContain('dans le décompte du 01.04.2026 au 30.06.2026 (dû le 31.08.2026)');
		expect(delai.textContent).toContain('État : ouvert.');
		expect(screen.getByTestId('vat-returns-annual-notice').textContent).toContain('Périodes rouvertes (2)');
		expect(screen.getByTestId('vat-returns-annual-notice').textContent).not.toContain('serveur');
		const table = screen.getByTestId('vat-returns-annual-figures-table');
		expect(within(table).getByText('Déposé')).toBeTruthy();
		expect(within(table).getByText('Grand livre')).toBeTruthy();
		expect(within(table).getByText('Différence')).toBeTruthy();
		const l200 = screen.getAllByTestId('vat-returns-annual-figure-200')[0];
		expect(l200.textContent).toContain('10’000.00');
		expect(l200.textContent).toContain('10’200.00');
		expect(l200.textContent).toContain('200.00');
		expect(within(table).queryByTestId('vat-returns-annual-figure-400')).toBeNull();
		const repli = screen.getByTestId('vat-returns-annual-figures-same');
		expect(repli.tagName).toBe('DETAILS');
		expect(within(repli).getByTestId('vat-returns-annual-figure-400')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-annual-rate-supply-303').textContent).toContain('8,1 %');
		expect(screen.getByTestId('vat-returns-annual-total-payable').textContent).toContain('16.20');
		expect(screen.queryByTestId('vat-returns-annual-col-declared')).toBeNull();
		expect(screen.queryByTestId('vat-returns-annual-provisional')).toBeNull();
		expect(screen.queryByTestId('vat-returns-annual-missing')).toBeNull();
	});

	it('différences par période et lignes du delta repliées ; l’écriture s’ouvre, la ligne surlignée', async () => {
		await rendre();
		const periodes = await screen.findByTestId('vat-returns-annual-periods');
		expect(periodes.tagName).toBe('DETAILS');
		expect(screen.getByTestId('vat-returns-annual-period-2').textContent).toContain('version 1, Rouverte');
		expect(screen.getByTestId('vat-returns-annual-period-2-figure-200').textContent).toContain('déposé 2’000.00, grand livre 2’200.00');
		expect(screen.getByTestId('vat-returns-annual-period-1').textContent).toContain('Aucune différence.');
		expect(screen.getByTestId('vat-returns-annual-lines').tagName).toBe('DETAILS');
		const lien = screen.getByTestId('vat-returns-annual-line-entry-41') as HTMLAnchorElement;
		expect(lien.getAttribute('href')).toBe('/journal-entries/41?lineId=410');
		expect(lien.textContent).toBe('17');
		expect(screen.getByTestId('vat-returns-annual-line').textContent).toContain('12.05.2025');
	});

	it('Préparer la concordance → POST, puis relecture de la section et de la liste', async () => {
		m.createAnnualReconciliation.mockResolvedValue(brouillon());
		await rendre();
		const bouton = (await screen.findByTestId('vat-returns-annual-prepare')) as HTMLButtonElement;
		expect(bouton.disabled).toBe(false);
		expect(bouton.textContent).toContain('Préparer la concordance annuelle');
		await fireEvent.click(bouton);
		expect(m.createAnnualReconciliation).toHaveBeenCalledWith(2025);
		await waitFor(() => expect(m.getAnnualReconciliation).toHaveBeenCalledTimes(2));
		expect(onChanged).toHaveBeenCalledTimes(1);
	});

	it('refus de la création : message du serveur, la section se relit', async () => {
		m.createAnnualReconciliation.mockRejectedValue(
			erreur(409, 'VAT_ANNUAL_RECONCILIATION_NOT_READY', { reason: 'period_not_filed' }, 'La concordance annuelle ne se prépare pas encore.'),
		);
		await rendre();
		await fireEvent.click(await screen.findByTestId('vat-returns-annual-prepare'));
		expect((await screen.findByTestId('vat-returns-annual-prepare-error')).textContent).toContain('ne se prépare pas encore');
		await waitFor(() => expect(m.getAnnualReconciliation).toHaveBeenCalledTimes(2));
	});
});

describe('non prête', () => {
	it.each([
		[{ code: 'period_not_filed', params: { periods: [3] } }, 'Trimestre 3 de 2025 : aucun décompte déposé.', 'Préparer le dépôt', 3],
		[
			{ code: 'period_draft_pending', params: { periods: [{ period: 4, returnId: 9 }] } },
			'Trimestre 4 de 2025 : un brouillon de décompte attend',
			'Ouvrir le brouillon',
			4,
		],
		[{ code: 'year_not_ended', params: { till: '2025-12-31' } }, 'disponible après le 31.12.2025', null, null],
	])('%o : ce qui manque, son lien, Préparer désactivé et sa raison', async (blocage, texte, lien, periode) => {
		await rendre(concordanceAnnuelle({ ready: false, provisional: blocage.code !== 'period_draft_pending', blocking: [blocage] }));
		const item = await screen.findByTestId('vat-returns-annual-blocking');
		expect(item.textContent).toContain(texte);
		if (lien !== null) {
			const a = screen.getByTestId(`vat-returns-annual-blocking-link-${periode}`) as HTMLAnchorElement;
			expect(a.textContent).toBe(lien);
			expect(a.getAttribute('href')).toContain(`period=${periode}`);
			await fireEvent.click(a);
			expect(m.goto).toHaveBeenCalledTimes(1);
		}
		const bouton = screen.getByTestId('vat-returns-annual-prepare') as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);
		expect(bouton.getAttribute('aria-describedby')).toBe('vat-returns-annual-prepare-reason');
		expect(screen.getByTestId('vat-returns-annual-prepare-reason').textContent).toContain('plus rien ne manque');
	});

	it('sans différence : notice, aucun chiffre ne diffère, Préparer désactivé', async () => {
		const zero = concordanceAnnuelle().figures.map((f) => ({ ...f, ledger: f.filed, delta: '0.00' }));
		await rendre(
			concordanceAnnuelle({
				ready: false,
				figures: zero,
				suppliesPerRate: [],
				lines: [],
				notices: [{ code: 'NO_DIFFERENCE', params: {} }],
			}),
		);
		expect((await screen.findByTestId('vat-returns-annual-notice')).textContent).toContain('il n’y a rien à déposer');
		expect(screen.getByTestId('vat-returns-annual-figures-none')).toBeTruthy();
		expect(screen.queryByTestId('vat-returns-annual-rates')).toBeNull();
		expect((screen.getByTestId('vat-returns-annual-prepare') as HTMLButtonElement).disabled).toBe(true);
	});

	it('provisoire : avis « chiffres provisoires »', async () => {
		await rendre(concordanceAnnuelle({ ready: false, provisional: true, blocking: [{ code: 'period_not_filed', params: { periods: [3] } }] }));
		expect((await screen.findByTestId('vat-returns-annual-provisional')).textContent).toContain('Chiffres provisoires');
	});

	it('délai dépassé : l’état en texte', async () => {
		const c = concordanceAnnuelle();
		await rendre({ ...c, deadlines: [{ ...c.deadlines[0], deadlinePassed: true, status: 'deadline_passed' }] });
		expect((await screen.findByTestId('vat-returns-annual-deadline-status')).textContent).toBe('État : délai dépassé.');
		expect(screen.getByTestId('vat-returns-annual-deadline').getAttribute('data-status')).toBe('deadline_passed');
	});
});

describe('brouillon', () => {
	const avecBrouillon = () => concordanceAnnuelle({ ready: false, annual: { draftId: 30, filedId: null, filedAt: null } });

	it('XML, Supprimer, J’ai déposé cette concordance ; pas de Préparer', async () => {
		m.getVatReturn.mockResolvedValue(brouillon());
		await rendre(avecBrouillon());
		await waitFor(() => expect(m.getVatReturn).toHaveBeenCalledWith(30));
		await waitFor(() => expect((screen.getByTestId('vat-returns-annual-file') as HTMLButtonElement).disabled).toBe(false));
		expect(screen.getByTestId('vat-returns-download-xml')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-annual-delete')).toBeTruthy();
		expect(screen.queryByTestId('vat-returns-annual-prepare')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-returns-annual-delete'));
		expect(await screen.findByTestId('vat-returns-delete-dialog')).toBeTruthy();
	});

	it('dialogue : texte d’irréversibilité, case requise, corps avec acknowledgeIrreversible', async () => {
		m.getVatReturn.mockResolvedValue(brouillon());
		m.fileVatReturn.mockResolvedValue({
			vatReturn: depose({ id: 30, kind: 'annual' }),
			staleAcknowledged: false,
			booksLock: { current: null, proposedThrough: null, canAdvance: false },
			notices: [],
		});
		await rendre(avecBrouillon());
		await waitFor(() => expect((screen.getByTestId('vat-returns-annual-file') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(screen.getByTestId('vat-returns-annual-file'));
		const dialogue = await screen.findByTestId('vat-returns-file-dialog');
		expect(dialogue.textContent).toContain('Déposer la concordance annuelle 2025');
		expect(screen.getByTestId('vat-returns-annual-file-irreversible').textContent).toContain(
			'Une concordance annuelle ne se corrige plus, ni à l’AFC ni dans Kesh.',
		);
		expect(screen.getByTestId('vat-returns-annual-file-irreversible').textContent).toContain('le motif « J2025 »');
		expect(screen.getByTestId('vat-returns-annual-file-portal').textContent).toContain('tableau imprimé');
		expect(screen.queryByTestId('vat-returns-file-freezes')).toBeNull();
		const confirmer = screen.getByTestId('vat-returns-file-confirm-button') as HTMLButtonElement;
		expect(confirmer.textContent).toContain('Confirmer');
		expect(confirmer.disabled).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-returns-file-confirm-ack'));
		expect(confirmer.disabled).toBe(false);
		await fireEvent.click(confirmer);
		expect(m.fileVatReturn).toHaveBeenCalledWith(30, 2, false, true);
		await waitFor(() => expect(screen.queryByTestId('vat-returns-file-dialog')).toBeNull());
		await waitFor(() => expect(m.getAnnualReconciliation).toHaveBeenCalledTimes(2));
		expect(onChanged).toHaveBeenCalledTimes(1);
	});

	it('périmé : basisChanged, brouillon de rectificatif, avertissement propre, renvoi avec les deux accusés', async () => {
		m.getVatReturn.mockResolvedValue(brouillon());
		m.fileVatReturn.mockRejectedValueOnce(
			erreur(409, 'VAT_RETURN_STALE', {
				figures: [{ box: 200, snapshot: '200.00', ledger: '300.00' }],
				basisChanged: true,
				blocking: [{ code: 'period_draft_pending', params: { periods: [{ period: 1, returnId: 5 }] } }],
				acknowledgeable: true,
			}),
		);
		await rendre(avecBrouillon());
		await waitFor(() => expect((screen.getByTestId('vat-returns-annual-file') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(screen.getByTestId('vat-returns-annual-file'));
		await fireEvent.click(await screen.findByTestId('vat-returns-file-confirm-ack'));
		await fireEvent.click(screen.getByTestId('vat-returns-file-confirm-button'));
		await screen.findByTestId('vat-returns-stale');
		expect(screen.getByTestId('vat-returns-stale-basis-changed').textContent).toContain('Une période déposée ou rectifiée a changé');
		expect(screen.getByTestId('vat-returns-stale-blocking').textContent).toContain(
			'Un brouillon de rectificatif attend dans la période Trimestre 1 de 2025.',
		);
		expect(screen.getByTestId('vat-returns-stale-rectificatif-probable').textContent).toContain(
			'Une concordance ne se corrige plus : ce qui manque se déclarera par le décompte rectificatif de sa période.',
		);
		const enregistrer = screen.getByTestId('vat-returns-stale-submit') as HTMLButtonElement;
		expect(enregistrer.disabled).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-returns-stale-ack'));
		m.fileVatReturn.mockResolvedValue({
			vatReturn: depose({ id: 30, kind: 'annual' }),
			staleAcknowledged: true,
			booksLock: { current: null, proposedThrough: null, canAdvance: false },
			notices: [],
		});
		await fireEvent.click(enregistrer);
		expect(m.fileVatReturn.mock.calls[1]).toEqual([30, 2, true, true]);
	});
});

describe('déposée', () => {
	function deposee(): Concordance {
		const c = concordanceAnnuelle({ ready: false, annual: { draftId: null, filedId: 31, filedAt: '2026-03-02T10:00:00' } });
		return {
			...c,
			blocking: [{ code: 'annual_filed', params: { returnId: 31 } }],
			figures: c.figures.map((f) => ({ ...f, declared: f.box === 200 ? '200.00' : '0.00' })),
			totals: { ...c.totals, payable: { ...c.totals.payable, declared: '16.20' } },
			periods: c.periods.map((p) =>
				p.period === 2
					? { ...p, declaredDelta: [{ box: 200, amount: '200.00' }], changedSinceAnnual: true }
					: { ...p, declaredDelta: [], changedSinceAnnual: false },
			),
		};
	}

	it('colonne Déclaré par la concordance, phrase, période modifiée, bandeau, XML, aucun geste d’écriture', async () => {
		connecter('Admin');
		await rendre(deposee());
		// La colonne paraît dans le tableau et dans celui des chiffres sans différence (replié).
		const colonnes = await screen.findAllByTestId('vat-returns-annual-col-declared');
		expect(colonnes.length).toBeGreaterThan(0);
		expect(colonnes[0].textContent).toBe('Déclaré par la concordance');
		expect(screen.getAllByTestId('vat-returns-annual-figure-200-declared')[0].textContent).toBe('200.00');
		expect(screen.getByTestId('vat-returns-annual-declared-note').textContent).toContain(
			'La différence se lit contre la dernière version déposée de chaque période',
		);
		expect(screen.getByTestId('vat-returns-annual-period-2-changed').textContent).toContain('modifiée depuis la concordance');
		expect(screen.queryByTestId('vat-returns-annual-period-1-changed')).toBeNull();
		expect(screen.getByTestId('vat-returns-annual-period-2-declared').textContent).toContain('200 200.00');
		expect(screen.getByTestId('vat-returns-annual-filed-banner').textContent).toContain(
			'Concordance annuelle déposée le 02.03.2026 : elle ne se corrige plus ; une période de 2025 peut encore être rouverte, avec un avertissement.',
		);
		expect(screen.getByTestId('vat-returns-download-xml')).toBeTruthy();
		for (const t of ['vat-returns-annual-prepare', 'vat-returns-annual-file', 'vat-returns-annual-delete']) {
			expect(screen.queryByTestId(t)).toBeNull();
		}
		expect(m.getVatReturn).not.toHaveBeenCalled();
	});

	it('Story 84-6b (AC-1) — le panneau des pièces de la concordance déposée, lu sur filedId', async () => {
		await rendre(deposee());
		const panneau = await screen.findByTestId('vat-return-documents');
		expect(within(screen.getByTestId('vat-returns-annual-filed')).getByTestId('vat-return-documents')).toBe(panneau);
		await waitFor(() => expect(m.listVatReturnDocuments).toHaveBeenCalledWith(31));
		expect(await screen.findByTestId('vat-return-documents-form')).toBeTruthy();
	});

	it('Story tva4b-5 (C-5-2 (b)) — les panneaux de comptabilisation et de paiement, lus sur filedId', async () => {
		await rendre(deposee());
		const bloc = screen.getByTestId('vat-returns-annual-filed');
		expect(within(bloc).getByTestId('vat-return-settlement')).toBeTruthy();
		expect(within(bloc).getByTestId('vat-return-payment')).toBeTruthy();
		await waitFor(() => expect(m.getVatSettlement).toHaveBeenCalledWith(31));
		await waitFor(() => expect(m.readVatReturnPayment).toHaveBeenCalledWith(31));
		expect((await screen.findByTestId('vat-return-payment-due')).textContent).toContain(
			'L’AFC fixe l’échéance du solde de la concordance dans sa facture.',
		);
	});
});

describe('Story 84-6b (AC-1) — brouillon de concordance', () => {
	it('la phrase, aucune lecture des pièces', async () => {
		m.getVatReturn.mockResolvedValue(brouillon());
		await rendre(concordanceAnnuelle({ ready: false, annual: { draftId: 30, filedId: null, filedAt: null } }));
		const panneau = await screen.findByTestId('vat-return-documents');
		expect(panneau.textContent).toContain('Les pièces se joignent une fois le décompte déposé.');
		expect(m.listVatReturnDocuments).not.toHaveBeenCalled();
		expect(screen.queryByTestId('vat-return-settlement')).toBeNull();
		expect(screen.queryByTestId('vat-return-payment')).toBeNull();
	});
});

describe('Consultation', () => {
	it('prête : aucun Préparer', async () => {
		connecter('Consultation');
		await rendre();
		await screen.findByTestId('vat-returns-annual-figures');
		expect(screen.queryByTestId('vat-returns-annual-prepare')).toBeNull();
	});

	it('brouillon : le XML, ni dépôt ni suppression', async () => {
		connecter('Consultation');
		m.getVatReturn.mockResolvedValue(brouillon());
		await rendre(concordanceAnnuelle({ ready: false, annual: { draftId: 30, filedId: null, filedAt: null } }));
		expect(await screen.findByTestId('vat-returns-download-xml')).toBeTruthy();
		expect(screen.queryByTestId('vat-returns-annual-file')).toBeNull();
		expect(screen.queryByTestId('vat-returns-annual-delete')).toBeNull();
	});
});

describe('erreurs', () => {
	it('méthode non servie (409 VAT_FORM_UNAVAILABLE) : la phrase du motif, pas d’alerte', async () => {
		await rendre(erreur(409, 'VAT_FORM_UNAVAILABLE', { reason: 'method_not_served' }));
		expect((await screen.findByTestId('vat-returns-annual-unavailable')).textContent).toContain(
			'Méthode de décompte que Kesh ne produit pas encore',
		);
		expect(screen.queryByTestId('vat-returns-annual-error')).toBeNull();
	});

	it('autre erreur : le message, en alerte', async () => {
		await rendre(erreur(500, 'INTERNAL_ERROR', undefined, 'Erreur du serveur.'));
		const e = await screen.findByTestId('vat-returns-annual-error');
		expect(e.getAttribute('role')).toBe('alert');
	});
});

describe('Story 86-5b (AC-15, AC-26) — concordance annuelle par activité', () => {
	it('les lignes par activité non nulles, après les ventes par taux, libellé puis taux ; un taux `null` : « taux net manquant »', async () => {
		await rendre(
			concordanceAnnuelle({
				method: 'net_tax_rate',
				suppliesPerActivity: [
					{ box: 323, activityId: 7, activityNumber: '12345', label: 'Conseil', rate: '6.2', filedBase: '1000.00', ledgerBase: '1100.00', deltaBase: '100.00', filedTax: '62.00', ledgerTax: '68.20', deltaTax: '6.20' },
					{ box: 323, activityId: 3, activityNumber: '20000', label: 'Vente', rate: '6.2', filedBase: '500.00', ledgerBase: '500.00', deltaBase: '0.00', filedTax: '31.00', ledgerTax: '31.00', deltaTax: '0.00' },
					{ box: 323, activityId: 9, activityNumber: '30000', label: 'Atelier', rate: null, filedBase: '0.00', ledgerBase: '50.00', deltaBase: '50.00', filedTax: null, ledgerTax: null, deltaTax: null },
				],
			}),
		);
		const a = await screen.findByTestId('vat-returns-annual-activity-7');
		expect(a.textContent).toContain('Activité 12345 — Conseil 6,2 %');
		expect(screen.queryByTestId('vat-returns-annual-activity-3')).toBeNull();
		const c = screen.getByTestId('vat-returns-annual-activity-9');
		expect(c.textContent).toContain('Activité 30000 — Atelier taux net manquant');
		expect(c.textContent).not.toContain('null');
		const rangs = [...screen.getByTestId('vat-returns-annual-rates').querySelectorAll('tr[data-testid]')].map((r) =>
			r.getAttribute('data-testid'),
		);
		expect(rangs.indexOf('vat-returns-annual-rate-supply-303')).toBeLessThan(rangs.indexOf('vat-returns-annual-activity-7'));
		// Passe P2 (M1, M2) : totaux au texte du 479 de la méthode simple, période de l'année entière.
		expect(screen.getByTestId('vat-returns-annual-total-input-tax').textContent).toContain('Total du crédit d’impôt');
		expect(screen.getByTestId('vat-returns-annual-total-payable').textContent).toContain(
			'Solde (impôt dû moins total du crédit d’impôt)',
		);
		expect(screen.getByTestId('vat-returns-annual-total-input-tax').textContent).not.toContain('préalable');
		expect(screen.getByTestId('vat-returns-annual-span').textContent).toContain('du 01.01.2025 au 31.12.2025');
		// Passe P3 (L3) : la cellule de taux des lignes du delta s'écrit d'un bloc.
		const tauxDelta = screen.getByTestId('vat-returns-annual-delta-line-rate');
		expect(tauxDelta.textContent).toBe('8,1 %');
		expect(tauxDelta.className).toContain('whitespace-nowrap');
		// Revue P1 (T2-L1) : le taux s'écrit d'un bloc, « % » jamais en tête de ligne.
		const taux = within(a).getByTestId('vat-returns-annual-line-rate');
		expect(taux.textContent).toBe('6,2 %');
		expect(taux.className).toContain('whitespace-nowrap');
	});
});
