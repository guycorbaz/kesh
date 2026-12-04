// Story 37-4 — tests Vitest pour JournalReportView.svelte (absents jusque-là) :
// sections, lignes, totaux, et la partie en devise d'une ligne (écran seulement,
// AC-7) ; mono-devise, rien de visible ne change (AC-6).

import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));

// Story 74-4a (AC-11) — un utilisateur connecté : la bulle « i » se rend ; sa lecture est simulée.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Consultation' } },
}));
const api = vi.hoisted(() => ({ getAccountSummary: vi.fn() }));
vi.mock('./reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('./reports.api')>();
	return { ...orig, getAccountSummary: api.getAccountSummary };
});

import JournalReportView from './JournalReportView.svelte';
import type { JournalEntryLineRow, JournalReportDto } from './reports.types';

function ligne(over: Partial<JournalEntryLineRow> = {}): JournalEntryLineRow {
	return {
		accountId: 1,
		accountNumber: '1000',
		accountName: 'Caisse',
		debit: '91.00',
		credit: '0.00',
		lineOrder: 0,
		...over,
	};
}

function makeDto(lines: JournalEntryLineRow[]): JournalReportDto {
	return {
		period: { fiscalYearId: 1, startDate: '2026-01-01', endDate: '2026-12-31' },
		journals: [
			{
				journal: 'OD',
				entries: [
					{
						entryId: 1,
						entryNumber: 7,
						entryDate: '2026-02-10',
						description: 'Vente USD',
						lines,
					},
				],
				sectionTotalDebit: '91.00',
				sectionTotalCredit: '91.00',
			},
		],
		grandTotalDebit: '91.00',
		grandTotalCredit: '91.00',
	};
}

const CHF = [
	ligne(),
	ligne({
		accountId: 2,
		accountNumber: '3000',
		accountName: 'Ventes',
		debit: '0.00',
		credit: '91.00',
		lineOrder: 1,
	}),
];

describe('JournalReportView', () => {
	it('affiche l’écriture, ses lignes et les totaux', () => {
		const { container } = render(JournalReportView, { dto: makeDto(CHF) });
		const text = container.textContent ?? '';
		expect(text).toContain('#7');
		expect(text).toContain('Vente USD');
		expect(text).toContain('Ventes');
		expect(text).toContain('91.00');
	});

	it('Story 37-4 — la partie en devise d’une ligne sous la ligne, la réévaluation sans montant', () => {
		const usd = ligne({
			accountId: 3,
			accountNumber: '1020',
			accountName: 'Banque USD',
			currency: 'USD',
			amountCurrency: '100.0000',
			exchangeRate: '0.9100000000',
			rateSource: 'manual',
		});
		const reeval = ligne({
			accountId: 3,
			accountNumber: '1020',
			accountName: 'Banque USD',
			debit: '15.00',
			lineOrder: 2,
			currency: 'USD',
			amountCurrency: '0.0000',
			exchangeRate: '0.9312000000',
			rateSource: 'revaluation',
		});
		const { getAllByTestId } = render(JournalReportView, {
			dto: makeDto([usd, CHF[1], reeval]),
		});
		const fx = getAllByTestId('journal-fx-line').map((r) => r.textContent?.trim());
		expect(fx).toEqual(['USD 100.00 × 0.9100', 'Réévaluation au cours 0.9312']);
	});

	it('mono-devise : rien de visible ne change (aucune ligne en devise)', () => {
		const { container } = render(JournalReportView, { dto: makeDto(CHF) });
		expect(container.innerHTML).not.toContain('journal-fx-line');
		expect(container.querySelectorAll('tbody tr')).toHaveLength(2);
	});
});

// Story 55-2 (AC-3) — chaque ligne d'écriture du journal : le numéro ouvre le grand livre du compte sur la
// période du journal. Rouge sans le correctif (numéro en texte).
describe('JournalReportView — Story 55-2, liens de compte', () => {
	it('le numéro de chaque ligne est un lien vers le grand livre du compte, période du journal', async () => {
		const { LINK_CLASS } = await import('$lib/shared/navigation/link-class');
		const { getByRole } = render(JournalReportView, { dto: makeDto(CHF) });
		const caisse = getByRole('link', { name: '1000' });
		expect(caisse.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=1&from=2026-01-01&to=2026-12-31');
		expect(caisse.getAttribute('class')).toBe(LINK_CLASS);
		expect(caisse.getAttribute('title')).toBe('Voir le détail dans le grand livre');
		expect(getByRole('link', { name: '3000' }).getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=2&from=2026-01-01&to=2026-12-31',
		);
	});
});

// Story 56-5 (AC-2, BE1) — le numéro d'une écriture ouvre l'écriture ; le `<span class="font-mono">` garde sa
// classe et contient le lien ; le lien précède l'icône des justificatifs (55-3b).
describe('JournalReportView — le numéro ouvre l’écriture (56-5, BE1)', () => {
	it('« #7 » est un lien vers `/journal-entries/1`, dans le `<span class="font-mono">`, sans titre', () => {
		const { getByTestId } = render(JournalReportView, { dto: makeDto(CHF) });
		const a = getByTestId('journal-entry-link-1');
		// Mutation : le numéro resté en texte → rouge.
		expect(a.tagName).toBe('A');
		expect(a.getAttribute('href')).toBe('/journal-entries/1');
		expect(a.textContent).toBe('#7');
		expect(a.hasAttribute('title')).toBe(false);
		const span = getByTestId('journal-entry-number-1');
		expect(span.className).toContain('font-mono');
		expect(span.contains(a)).toBe(true);
	});

	it('avec justificatifs : le lien d’abord, puis l’icône, chacun son nom accessible', () => {
		const dto = makeDto(CHF);
		dto.journals[0].entries[0].hasDocuments = true;
		const { getByTestId } = render(JournalReportView, { dto });
		const a = getByTestId('journal-entry-link-1');
		const icone = getByTestId('journal-entry-documents-1');
		expect(a.compareDocumentPosition(icone) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(a.textContent).toBe('#7');
		expect(icone.getAttribute('aria-label') ?? icone.textContent).toBeTruthy();
	});
});

describe('JournalReportView — bulle « i » (74-4a, AC-11)', () => {
	it('le compte porte sa « i » : survol = nom de la ligne, date = fin de la période', async () => {
		api.getAccountSummary.mockReset();
		api.getAccountSummary.mockRejectedValue(new Error('hors sujet'));
		const { getByTestId } = render(JournalReportView, { dto: makeDto(CHF) });
		const btn = getByTestId('account-info-1000');
		expect(btn.getAttribute('title')).toBe('Caisse');
		expect(btn.getAttribute('aria-label')).toBe('Informations sur le compte 1000');
		btn.click();
		await new Promise((r) => setTimeout(r, 0));
		// Mutation : date = début de la période → rouge.
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(1, '2026-12-31');
	});
});
