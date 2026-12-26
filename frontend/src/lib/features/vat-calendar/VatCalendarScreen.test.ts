// Story 87-4 (T-30) — l'écran *Échéancier TVA* : les sept statuts d'échéance, le paiement absent,
// les quatre statuts de paiement (libellés et tons de l'Epic 104), les dates d'intérêt **servies**
// (M-7), les acomptes légaux et saisis, les notices, les liens, l'état sans réglage, et la date du
// jour servie (M-16, moitié « date du jour » ; la moitié « année » : `VatCalendarScreen.tz.test.ts`).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { arriverSur } from '$lib/features/vat-form/vat-form-page.test-helper.svelte';
import { echeancier, periode } from './vat-calendar.test-helper';
import type { VatCalendar } from './vat-calendar.types';

const m = vi.hoisted(() => ({
	fetchVatCalendar: vi.fn(),
	getVatSettings: vi.fn(),
	goto: vi.fn(),
}));

vi.mock('$app/state', async () => {
	const h = await import('$lib/features/vat-form/vat-form-page.test-helper.svelte');
	return { page: h.pageState };
});
vi.mock('$app/navigation', () => ({ goto: m.goto }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: m.getVatSettings }));
vi.mock('./vat-calendar.api', () => ({ fetchVatCalendar: m.fetchVatCalendar }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatCalendarScreen from './VatCalendarScreen.svelte';

function servir(c: VatCalendar): void {
	m.fetchVatCalendar.mockResolvedValue(c);
}

async function monter(c: VatCalendar, isAdmin = false): Promise<void> {
	servir(c);
	render(VatCalendarScreen, { isAdmin });
	await screen.findByTestId('vat-calendar-today');
}

function ligne(n: number): HTMLElement {
	return screen.getAllByTestId('vat-calendar-period').find((e) => e.dataset.period === String(n))!;
}

beforeEach(() => {
	vi.clearAllMocks();
	m.getVatSettings.mockResolvedValue({ registrations: [], years: [] });
	arriverSur('http://localhost/vat/calendar?year=2027');
});

describe('VatCalendarScreen', () => {
	it('rend les sept statuts d’échéance, texte et attribut', async () => {
		const statuts = ['not_registered', 'filed', 'reopened', 'overdue', 'draft', 'to_file', 'upcoming'];
		const textes = ['Non inscrit', 'Déposé', 'Rouvert', 'En retard', 'En brouillon', 'À déposer', 'À venir'];
		await monter(
			echeancier({ periods: statuts.map((s, i) => periode(i + 1, { deadlineStatus: s })) }),
		);
		statuts.forEach((s, i) => {
			const l = ligne(i + 1);
			expect(l.dataset.deadlineStatus).toBe(s);
			expect(within(l).getByTestId('vat-calendar-deadline-status').textContent).toBe(textes[i]);
		});
		// Sans paiement connu : « — ».
		expect(within(ligne(1)).getByTestId('vat-calendar-payment').textContent?.trim()).toBe('—');
	});

	it('la date d’intérêt d’une remise manquée est la date servie (M-7)', async () => {
		await monter(
			echeancier({
				periods: [
					periode(2, {
						deadlineStatus: 'overdue',
						filingDue: '2027-08-29',
						paymentDueDate: '2027-08-29',
						// Volontairement pas le lendemain de l'échéance.
						filingInterestFrom: '2027-09-15',
					}),
				],
			}),
		);
		expect(screen.getByTestId('vat-calendar-filing-interest').textContent).toContain('15.09.2027');
		expect(screen.getByTestId('vat-calendar-filing-interest').textContent).not.toContain('30.08.2027');
	});

	it('les quatre statuts de paiement, l’intérêt servi et le remboursement reçu', async () => {
		const pay = (status: string, direction: 'payment' | 'refund' | null, interestFrom: string | null = null) => ({
			status,
			direction,
			amountDue: '81.00',
			comparison: { basis: 'return', computedAmountDue: '81.00', periodTotal: null },
			interestFrom,
		});
		const filed = { status: 'filed', currentReturnId: 41, revision: 1, filedAt: '2027-05-01T10:00:00', draftId: null };
		await monter(
			echeancier({
				periods: [
					periode(1, { deadlineStatus: 'filed', filing: filed, payment: pay('open', 'payment') }),
					periode(2, { deadlineStatus: 'filed', filing: { ...filed, currentReturnId: 42 }, payment: pay('paid', 'refund') }),
					periode(3, {
						deadlineStatus: 'filed',
						filing: { ...filed, currentReturnId: 43 },
						paymentDueDate: '2027-11-29',
						payment: pay('overdue', 'payment', '2027-12-24'),
					}),
					periode(4, { deadlineStatus: 'filed', filing: { ...filed, currentReturnId: 44 }, payment: pay('nothing_due', null) }),
				],
			}),
		);
		const statut = (n: number) => within(ligne(n)).getByTestId('vat-calendar-payment-status').textContent;
		expect(statut(1)).toBe('Ouvert');
		expect(statut(2)).toBe('Reçu');
		expect(statut(3)).toBe('En retard');
		expect(statut(4)).toBe('Rien à payer');
		expect(ligne(3).dataset.paymentStatus).toBe('overdue');
		const interet = within(ligne(3)).getByTestId('vat-calendar-payment-interest').textContent!;
		expect(interet).toContain('29.11.2027');
		expect(interet).toContain('24.12.2027');
		expect(within(ligne(1)).getByTestId('vat-calendar-payment-amount').textContent).toContain('à payer à l’AFC');
		// Les liens : la période et la version courante.
		expect(within(ligne(1)).getByTestId('vat-calendar-period-link').getAttribute('href')).toBe(
			'/vat?year=2027&period=1',
		);
		expect(within(ligne(1)).getByTestId('vat-calendar-return-link').getAttribute('href')).toBe('/vat?returnId=41');
	});

	it('remboursement confirmé en retard : la phrase de l’intérêt rémunératoire, « à recevoir »', async () => {
		await monter(
			echeancier({
				periods: [
					periode(1, {
						deadlineStatus: 'filed',
						paymentDueDate: '2027-12-14',
						payment: {
							status: 'overdue',
							direction: 'refund',
							amountDue: '-50.00',
							comparison: { basis: 'return', computedAmountDue: '-50.00', periodTotal: null },
							interestFrom: '2027-12-15',
						},
					}),
				],
			}),
		);
		const l = ligne(1);
		expect(within(l).getByTestId('vat-calendar-payment-interest').textContent).toContain('intérêt rémunératoire');
		expect(within(l).getByTestId('vat-calendar-payment-amount').textContent).toContain('à recevoir de l’AFC');
		expect(within(l).getByTestId('vat-calendar-payment-amount').textContent).not.toContain('montant à confirmer');
	});

	it('rectificatif non confirmé (sens servi null) : phrase neutre, delta, montant à confirmer', async () => {
		await monter(
			echeancier({
				periods: [
					periode(1, {
						deadlineStatus: 'reopened',
						paymentDueDate: '2027-05-30',
						payment: {
							status: 'overdue',
							direction: null,
							amountDue: null,
							comparison: { basis: 'delta', computedAmountDue: '8.10', periodTotal: '89.10' },
							interestFrom: '2027-05-31',
						},
					}),
				],
			}),
		);
		const l = ligne(1);
		const interet = within(l).getByTestId('vat-calendar-payment-interest').textContent!;
		expect(interet).toContain('un intérêt court depuis le 31.05.2027');
		expect(interet).not.toContain('rémunératoire dès');
		expect(within(l).getByTestId('vat-calendar-payment-status').textContent).toBe('En retard');
		expect(within(l).getByTestId('vat-calendar-payment-amount').textContent).toContain('montant à confirmer');
		// Revue de code P2 (L-d) : sans sens servi, ni « à payer » ni « à recevoir ».
		const sens = within(l).getByTestId('vat-calendar-payment-direction').textContent!;
		expect(sens).not.toContain('à payer');
		expect(sens).not.toContain('à recevoir');
		expect(within(l).getByTestId('vat-calendar-payment-delta').textContent).toContain('version remplacée');
	});

	it('rien à payer : aucun montant affiché (revue P1, L3)', async () => {
		await monter(
			echeancier({
				periods: [
					periode(1, {
						deadlineStatus: 'filed',
						paymentDueDate: null,
						payment: {
							status: 'nothing_due',
							direction: null,
							amountDue: null,
							comparison: { basis: 'delta', computedAmountDue: '0.00', periodTotal: '81.00' },
							interestFrom: null,
						},
					}),
				],
			}),
		);
		expect(within(ligne(1)).getByTestId('vat-calendar-payment-amount').textContent?.trim()).toBe('—');
	});

	it('société non inscrite : la phrase propre, ni bloc de réglage ni corrections (revue P1, M3)', async () => {
		await monter(echeancier({ setting: null, registered: false, periods: [], correctionDeadlines: [] }), true);
		expect(screen.getByTestId('vat-calendar-not-registered')).toBeTruthy();
		expect(screen.queryByTestId('vat-calendar-no-setting')).toBeNull();
		expect(screen.queryByTestId('vat-calendar-corrections')).toBeNull();
	});

	it('période non inscrite : « — » à la place des échéances (revue P3, LOW-1)', async () => {
		await monter(
			echeancier({
				periods: [periode(1, { deadlineStatus: 'not_registered', from: null, till: null }), periode(2, { deadlineStatus: 'to_file' })],
			}),
		);
		expect(within(ligne(1)).getByTestId('vat-calendar-filing-due').textContent?.trim()).toBe('—');
		expect(within(ligne(1)).getByTestId('vat-calendar-payment-due').textContent?.trim()).toBe('—');
		expect(within(ligne(2)).getByTestId('vat-calendar-filing-due').textContent?.trim()).toBe('30.05.2027');
	});

	it('année réglée mais sans aucun jour inscrit : la phrase propre aussi (revue P2, L-e)', async () => {
		await monter(echeancier({ registered: false, correctionDeadlines: [] }));
		expect(screen.getByTestId('vat-calendar-setting')).toBeTruthy();
		expect(screen.getByTestId('vat-calendar-not-registered')).toBeTruthy();
		expect(screen.queryByTestId('vat-calendar-corrections')).toBeNull();
	});

	it('inscrite sans réglage : la notice YEAR_NOT_SET n’est pas répétée sous le bloc (revue P1, M3)', async () => {
		await monter(
			echeancier({
				setting: null,
				periods: [],
				notices: [
					{ code: 'VAT_CALENDAR_YEAR_NOT_SET', params: {}, message: 'Année non réglée (servi).' },
					{ code: 'VAT_CALENDAR_PERIODICITY_ASSUMED', params: {}, message: 'Supposée (servi).' },
				],
			}),
		);
		expect(screen.getByTestId('vat-calendar-no-setting')).toBeTruthy();
		expect(screen.getAllByTestId('vat-calendar-notice').map((n) => n.dataset.code)).toEqual([
			'VAT_CALENDAR_PERIODICITY_ASSUMED',
		]);
	});

	it('corrections : liste vide dite (revue P1, L5)', async () => {
		await monter(echeancier({ correctionDeadlines: [] }));
		expect(screen.getByTestId('vat-calendar-corrections-empty')).toBeTruthy();
	});

	it('erreur de chargement : « Réessayer » relit l’année (revue P1, L4)', async () => {
		m.fetchVatCalendar.mockRejectedValueOnce(new Error('panne'));
		m.fetchVatCalendar.mockResolvedValueOnce(echeancier());
		render(VatCalendarScreen, { isAdmin: false });
		await fireEvent.click(await screen.findByTestId('vat-calendar-retry'));
		await screen.findByTestId('vat-calendar-today');
		expect(m.fetchVatCalendar).toHaveBeenCalledTimes(2);
	});

	it('les tableaux passent par ui/table, en-têtes scope="col" (revue P1, M8)', async () => {
		await monter(echeancier({ correctionDeadlines: [] }));
		const ths = screen.getByTestId('vat-calendar-periods').querySelectorAll('th');
		expect(ths.length).toBe(6);
		for (const th of ths) expect(th.getAttribute('scope')).toBe('col');
		expect(screen.getByTestId('vat-calendar-periods').getAttribute('data-slot')).toBe('table');
	});

	it('acomptes légaux et leur phrase ; acomptes saisis d’une année trimestrielle', async () => {
		await monter(
			echeancier({
				instalments: {
					source: 'legal',
					items: [1, 2, 3].map((s) => ({
						sequence: s,
						dueDate: `2027-0${s + 4}-30`,
						share: '0.25',
						amount: null,
						instalmentId: null,
						status: 'expected',
						interestFrom: null,
					})),
				},
			}),
		);
		const sec = screen.getByTestId('vat-calendar-instalments');
		expect(within(sec).getAllByTestId('vat-calendar-instalment')).toHaveLength(3);
		expect(within(sec).getByTestId('vat-calendar-instalments-legal')).toBeTruthy();
		expect(sec.textContent).toContain('un quart de l’impôt attendu');
		expect(sec.textContent).toContain('Attendu');
	});

	it('acomptes saisis (source recorded) : montants, aucune phrase légale', async () => {
		await monter(
			echeancier({
				instalments: {
					source: 'recorded',
					items: [
						// Story 87-5a (AC-15) : un acompte saisi n'a pas de part (`share: null`).
						{ sequence: 1, dueDate: '2027-05-30', share: null, amount: '1500.00', instalmentId: 7, status: 'paid', interestFrom: null },
					],
				},
			}),
		);
		const sec = screen.getByTestId('vat-calendar-instalments');
		expect(within(sec).queryByTestId('vat-calendar-instalments-legal')).toBeNull();
		expect(sec.textContent).toContain('1’500.00');
		expect(sec.textContent).toContain('Payé');
	});

	// Story 87-5b (AC-10, T-12) — les liens vers l'écran des acomptes.
	const LEGAL = {
		source: 'legal' as const,
		items: [{ sequence: 1, dueDate: '2027-05-30', share: '0.25', amount: null, instalmentId: null, status: 'expected', interestFrom: null }],
	};
	it('source legal : « Saisir les acomptes » pour un rôle d’écriture, « Voir les acomptes » sinon', async () => {
		servir(echeancier({ instalments: LEGAL }));
		const r = render(VatCalendarScreen, { isAdmin: false, canWriteInstalments: true });
		const lien = await screen.findByTestId('vat-calendar-instalments-link');
		expect(lien.textContent).toBe('Saisir les acomptes');
		expect(lien.getAttribute('href')).toMatch(/^\/vat\/instalments\?year=\d{4}$/);
		r.unmount();
		await monter(echeancier({ instalments: LEGAL }));
		expect(screen.getByTestId('vat-calendar-instalments-link').textContent).toBe('Voir les acomptes');
	});

	it('source recorded : chaque ligne mène à l’acompte mis en évidence', async () => {
		const c = echeancier({
			instalments: {
				source: 'recorded',
				items: [{ sequence: 1, dueDate: '2027-05-30', share: null, amount: '1500.00', instalmentId: 7, status: 'paid', interestFrom: null }],
			},
		});
		await monter(c);
		const lien = screen.getByTestId('vat-calendar-instalment-link');
		expect(lien.getAttribute('href')).toBe(`/vat/instalments?year=${c.year}&highlight=7`);
		expect(screen.queryByTestId('vat-calendar-instalments-link')).toBeNull();
	});

	it('les notices servies et le chiffre d’affaires', async () => {
		await monter(
			echeancier({
				notices: [
					{ code: 'VAT_CALENDAR_THRESHOLD_REACHED', params: {}, message: 'Seuil atteint (servi).' },
					{ code: 'VAT_CALENDAR_DUE_DATE_UNCONFIRMED', params: {}, message: 'Soixante jours (servi).' },
				],
			}),
		);
		const n = screen.getAllByTestId('vat-calendar-notice');
		expect(n.map((x) => x.textContent?.trim())).toEqual(['Seuil atteint (servi).', 'Soixante jours (servi).']);
		expect(n[0].className).toContain('border-warning');
		expect(screen.getByTestId('vat-calendar-turnover').textContent).toContain('d’après les ventes codées');
	});

	it('année sans réglage : l’avis, avec le lien pour l’administrateur seulement', async () => {
		await monter(echeancier({ setting: null, periods: [] }), true);
		expect(screen.getByTestId('vat-calendar-no-setting')).toBeTruthy();
		expect(screen.getByTestId('vat-calendar-settings-link').getAttribute('href')).toBe('/settings/vat');
	});

	it('année sans réglage, non administrateur : pas de lien', async () => {
		await monter(echeancier({ setting: null, periods: [] }), false);
		expect(screen.queryByTestId('vat-calendar-settings-link')).toBeNull();
	});

	it('la date du jour affichée est celle servie (M-16, moitié « date du jour »)', async () => {
		await monter(echeancier({ today: '2028-03-02' }));
		expect(screen.getByTestId('vat-calendar-today').textContent).toContain('02.03.2028');
		expect(m.fetchVatCalendar).toHaveBeenCalledWith(2027);
	});

	it('le choix d’une année écrit l’adresse', async () => {
		m.getVatSettings.mockResolvedValue({ registrations: [], years: [{ year: 2026 }] });
		await monter(echeancier());
		await waitFor(() => expect(screen.getByTestId('vat-calendar-year-select').querySelectorAll('option').length).toBeGreaterThan(1));
		const sel = screen.getByTestId('vat-calendar-year-select') as HTMLSelectElement;
		await fireEvent.change(sel, { target: { value: '2026' } });
		expect(m.goto).toHaveBeenCalledWith('?year=2026', expect.anything());
	});
});
