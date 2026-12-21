// Story 25-6-a (#388, #389) — les trois tuiles de l'accueil, isolément.
// i18nMsg est mocké pour renvoyer le fallback interpolé.
import { describe, it, expect, vi } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args?.[k] ?? '')),
}));

import RecentEntriesCard from './RecentEntriesCard.svelte';
import OpenInvoicesCard from './OpenInvoicesCard.svelte';
import BankAccountsCard from './BankAccountsCard.svelte';
import type { JournalEntryResponse } from '$lib/features/journal-entries/journal-entries.types';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

const entry = {
	id: 7,
	entryNumber: 12,
	entryDate: '2026-03-10',
	description: 'Vente comptoir',
	lines: [
		{ debit: '250.00', credit: '0' },
		{ debit: '0', credit: '250.00' },
	],
} as unknown as JournalEntryResponse;

describe('RecentEntriesCard', () => {
	it('liste les écritures avec un lien vers chacune', () => {
		render(RecentEntriesCard, { state: 'ready', entries: [entry], canManage: true, isGuided: false });
		const row = screen.getByTestId('homepage-entry-row');
		expect(row.textContent).toContain('Vente comptoir');
		expect(row.textContent).toContain('250.00');
		expect(row.querySelector('a')?.getAttribute('href')).toBe('/journal-entries/7');
	});

	it('vide : le texte vide ; vide guidé : la variante guidée', () => {
		const { unmount } = render(RecentEntriesCard, {
			state: 'ready',
			entries: [],
			canManage: true,
			isGuided: false,
		});
		expect(screen.getByText('Aucune écriture.')).toBeTruthy();
		unmount();
		render(RecentEntriesCard, { state: 'ready', entries: [], canManage: true, isGuided: true });
		expect(screen.getByText(/première écriture/)).toBeTruthy();
	});

	it('un échec se dit, et prime sur la variante guidée', () => {
		render(RecentEntriesCard, { state: 'error', entries: [], canManage: true, isGuided: true });
		expect(screen.getByTestId('homepage-entries-unavailable')).toBeTruthy();
		expect(screen.queryByText(/Aucune écriture/)).toBeNull();
	});

	it('Consultation : ni bouton de saisie, ni injonction guidée', () => {
		render(RecentEntriesCard, { state: 'ready', entries: [], canManage: false, isGuided: true });
		expect(screen.queryByText('Saisir une écriture')).toBeNull();
		expect(screen.getByText('Aucune écriture.')).toBeTruthy();
	});
});

const summary = { unpaidCount: 3, unpaidTotal: '1250.5000', overdueCount: 1, overdueTotal: '400.00' };

describe('OpenInvoicesCard', () => {
	it('chiffre les factures ouvertes pour un rôle Consultation, sans bouton', () => {
		render(OpenInvoicesCard, {
			state: 'ready',
			summary,
			canManage: false,
			isGuided: false,
			reminderCount: 0,
		});
		const count = screen.getByTestId('homepage-invoices-open-count');
		expect(count.textContent).toMatch(/3 facture\(s\) ouverte\(s\) — 1.250\.50/);
		expect(count.getAttribute('data-amount')).toBe('1250.5000');
		expect(screen.getByTestId('homepage-invoices-overdue').textContent).toMatch(/dont 1 échue\(s\) — 400\.00/);
		expect(screen.queryByText('Créer une facture')).toBeNull();
	});

	it('« dont M échues » absent à zéro', () => {
		render(OpenInvoicesCard, {
			state: 'ready',
			summary: { ...summary, overdueCount: 0, overdueTotal: '0' },
			canManage: true,
			isGuided: false,
			reminderCount: 0,
		});
		expect(screen.queryByTestId('homepage-invoices-overdue')).toBeNull();
	});

	it('vide guidé : sans « première » ; Consultation : texte non guidé', () => {
		const empty = { unpaidCount: 0, unpaidTotal: '0', overdueCount: 0, overdueTotal: '0' };
		const { unmount } = render(OpenInvoicesCard, {
			state: 'ready',
			summary: empty,
			canManage: true,
			isGuided: true,
			reminderCount: 0,
		});
		expect(screen.getByText(/Créez une facture/).textContent).not.toMatch(/première/);
		unmount();
		render(OpenInvoicesCard, {
			state: 'ready',
			summary: empty,
			canManage: false,
			isGuided: true,
			reminderCount: 0,
		});
		expect(screen.getByText('Aucune facture ouverte.')).toBeTruthy();
	});

	it('un échec se dit', () => {
		render(OpenInvoicesCard, {
			state: 'error',
			summary: null,
			canManage: true,
			isGuided: false,
			reminderCount: 0,
		});
		expect(screen.getByTestId('homepage-invoices-unavailable')).toBeTruthy();
	});
});

function account(over: Partial<BankAccountSummary> = {}): BankAccountSummary {
	return {
		id: 1,
		bankName: 'UBS',
		description: null,
		iban: 'CH4431999123000889012',
		qrIban: null,
		accountKind: 'bank',
		cardLast4: null,
		provider: null,
		paypal: null,
		wise: null,
		stripe: null,
		isPrimary: true,
		journalAccountId: 10,
		version: 1,
		archived: false,
		closedOn: null,
		currentBalance: '800.0000',
		lastTransactionDate: '2026-03-10',
		statementClosingBalance: null,
		statementDate: null,
		ledgerBalanceAtStatement: null,
		statementGap: null,
		...over,
	};
}

describe('BankAccountsCard — nom du compte (Story 26-2b, D8)', () => {
	it('avec description : « UBS — Personnel »', () => {
		render(BankAccountsCard, { canManage: true, accounts: [account({ description: 'Personnel' })] });
		expect(screen.getByTestId('homepage-bank-name-1').textContent).toBe('UBS — Personnel');
	});

	it('sans description : la banque seule', () => {
		render(BankAccountsCard, { canManage: true, accounts: [account()] });
		expect(screen.getByTestId('homepage-bank-name-1').textContent).toBe('UBS');
	});
});

describe('BankAccountsCard', () => {
	it('nomme le solde « solde comptable » et le total « Total (solde comptable) »', () => {
		render(BankAccountsCard, { canManage: true, accounts: [account()] });
		expect(screen.getByText('Solde comptable')).toBeTruthy();
		expect(screen.getByText(/Total \(solde comptable\)/)).toBeTruthy();
		expect(screen.queryByText(/liquidités/)).toBeNull();
	});

	it('affiche le relevé, et l’écart seulement s’il est non nul', () => {
		// Story 29-1a (C-29-1-25) : l'écart est servi par le serveur (`statementGap`),
		// la carte ne le calcule plus — le premier rendu le reçoit.
		const { unmount } = render(BankAccountsCard, {
			canManage: true,
			accounts: [
				account({
					statementClosingBalance: '1000.00',
					statementDate: '2026-03-31',
					ledgerBalanceAtStatement: '800.0000',
					statementGap: '-200.00',
				}),
			],
		});
		expect(screen.getByTestId('homepage-bank-statement-1').textContent).toMatch(/Relevé du 31\.03\.2026/);
		expect(screen.getByTestId('homepage-bank-gap-1').textContent).toMatch(/Écart/);
		unmount();
		render(BankAccountsCard, {
			canManage: true,
			accounts: [
				account({
					statementClosingBalance: '800.00',
					statementDate: '2026-03-31',
					ledgerBalanceAtStatement: '800.0000',
				}),
			],
		});
		expect(screen.queryByTestId('homepage-bank-gap-1')).toBeNull();
	});

	it('compte une fois un compte de grand livre partagé, avec sa note', () => {
		render(BankAccountsCard, {
			canManage: true,
			accounts: [account({ id: 1 }), account({ id: 2, iban: 'CH9300762011623852957' })],
		});
		expect(screen.getByTestId('homepage-bank-total').textContent).toMatch(/800\.00/);
		expect(screen.getByTestId('homepage-bank-total-shared')).toBeTruthy();
	});
});

describe('BankAccountsCard — revue P1', () => {
	it('un échec se dit (la tuile ne disparaît plus en silence)', () => {
		render(BankAccountsCard, { canManage: true, state: 'error', accounts: [] });
		expect(screen.getByTestId('homepage-bank-unavailable')).toBeTruthy();
	});

	it('compte du grand livre partagé : l’écart est dit non calculable, pas absent', () => {
		render(BankAccountsCard, {
			canManage: true,
			accounts: [
				account({
					statementClosingBalance: '900.00',
					statementDate: '2026-03-31',
					ledgerBalanceAtStatement: null,
				}),
			],
		});
		expect(screen.getByTestId('homepage-bank-gap-unavailable-1')).toBeTruthy();
		expect(screen.queryByTestId('homepage-bank-gap-1')).toBeNull();
	});

	it('compte NON lié avec relevé : ni écart ni « non calculable » (ce n’est pas un partage)', () => {
		render(BankAccountsCard, {
			canManage: true,
			accounts: [
				account({
					journalAccountId: null,
					currentBalance: null,
					statementClosingBalance: '900.00',
					statementDate: '2026-03-31',
					ledgerBalanceAtStatement: null,
				}),
			],
		});
		expect(screen.getByTestId('homepage-bank-statement-1')).toBeTruthy();
		expect(screen.queryByTestId('homepage-bank-gap-unavailable-1')).toBeNull();
	});
});

// Story 58-5 (#1008) — « Solde non disponible — lier au plan comptable » ne recouvre plus le nom du
// compte : la colonne de droite est bornée (`max-w-[60%]`, le lien passe à la ligne dans sa
// colonne), un écart `gap-3` la sépare du nom, et le nom se coupe (`break-words`). Garde de
// **classe** : le rendu se juge à la capture. Mutations : `max-w-[60%]` retiré ; `break-words`
// retiré ; `gap-3` retiré de la ligne `flex items-start justify-between`.
describe('BankAccountsCard — compte non lié au nom long (#1008)', () => {
	it('la colonne de droite est bornée, le nom se coupe, un écart les sépare', () => {
		render(BankAccountsCard, {
			canManage: true,
			accounts: [
				account({
					description: 'Compte courant des loyers encaissés pour la régie',
					journalAccountId: null,
					currentBalance: null,
				}),
			],
		});
		const droite = screen.getByTestId('homepage-bank-balance-unavailable-1').parentElement;
		const nom = screen.getByTestId('homepage-bank-name-1');
		const ligne = droite?.parentElement;
		expect(droite?.classList.contains('max-w-[60%]')).toBe(true);
		expect(droite?.classList.contains('min-w-0')).toBe(true);
		expect(nom.classList.contains('break-words')).toBe(true);
		expect(ligne?.classList.contains('flex')).toBe(true);
		expect(ligne?.classList.contains('justify-between')).toBe(true);
		expect(ligne?.classList.contains('gap-3')).toBe(true);
	});
});

// Story 94-10 (#1953, AC-4) — la tuile écrit les soldes avec l'apostrophe des milliers, jamais
// l'espace fine. Un écart de 1250.30 (au-dessus de mille) : un écart plus petit ne prouverait
// rien de `homepage-bank-gap`.
describe('BankAccountsCard — apostrophe des milliers (#1953)', () => {
	it('solde, relevé, écart et total : forme littérale, aucune U+202F', () => {
		render(BankAccountsCard, {
			canManage: true,
			accounts: [
				account({
					currentBalance: '18450.30',
					statementClosingBalance: '17200.00',
					statementDate: '2026-03-31',
					ledgerBalanceAtStatement: '18450.3000',
					statementGap: '1250.30',
				}),
			],
		});
		const lit = (id: string) => screen.getByTestId(id).textContent ?? '';
		expect(lit('homepage-bank-balance-1')).toContain('18\u2019450.30\u00a0CHF');
		expect(lit('homepage-bank-statement-1')).toContain('17\u2019200.00\u00a0CHF');
		expect(lit('homepage-bank-gap-1')).toContain('1\u2019250.30\u00a0CHF');
		expect(lit('homepage-bank-total')).toContain('18\u2019450.30\u00a0CHF');
		for (const id of ['homepage-bank-balance-1', 'homepage-bank-statement-1', 'homepage-bank-gap-1', 'homepage-bank-total']) {
			expect(lit(id), id).not.toContain(String.fromCharCode(0x202f));
		}
	});
});

// Story 111-4 (#2180) — un rôle ne voit pas ce qu'il ne peut pas faire : le lien « lier au plan
// comptable » de la tuile n'est montré qu'à qui peut lier (Admin, Comptable). Mutations : M1 garde
// retirée (cas Consultation rouge) ; M2 condition inversée (cas Comptable rouge) ; M3 garde posée aussi
// autour du bloc `currentBalance !== null` (le cas « Consultation garde son solde » rouge).
describe('BankAccountsCard — solde non disponible selon le rôle (#2180)', () => {
	const nonLie = () => account({ journalAccountId: null, currentBalance: null });

	it('Consultation : texte neutre, aucun lien', () => {
		render(BankAccountsCard, { canManage: false, accounts: [nonLie()] });
		const p = screen.getByTestId('homepage-bank-balance-unavailable-1');
		expect(within(p).queryByRole('link')).toBeNull();
		expect(p.textContent?.trim()).toBe('Solde non disponible');
	});

	it('Comptable : le lien vers /bank-accounts reste', () => {
		render(BankAccountsCard, { canManage: true, accounts: [nonLie()] });
		const p = screen.getByTestId('homepage-bank-balance-unavailable-1');
		const lien = within(p).getByRole('link');
		expect(lien.getAttribute('href')).toBe('/bank-accounts');
		expect(lien.textContent).toContain('lier au plan comptable');
	});

	it('Consultation : garde son solde, sa dernière transaction et son relevé', () => {
		render(BankAccountsCard, {
			canManage: false,
			accounts: [account({ statementClosingBalance: '700.00', statementDate: '2026-03-01' })],
		});
		expect(screen.getByTestId('homepage-bank-balance-1')).toBeTruthy();
		expect(screen.getByTestId('homepage-bank-last-tx-1')).toBeTruthy();
		expect(screen.getByTestId('homepage-bank-statement-1')).toBeTruthy();
		expect(screen.getByTestId('homepage-bank-name-1')).toBeTruthy();
	});

	// M4 : `{#if total.any && canManage}` ou une garde `canManage` sur le bloc de l'écart (cas rouge).
	it('Consultation : garde l\u2019écart du relevé et le total', () => {
		render(BankAccountsCard, {
			canManage: false,
			accounts: [
				account({
					statementClosingBalance: '1000.00',
					statementDate: '2026-03-31',
					ledgerBalanceAtStatement: '800.0000',
					statementGap: '-200.00',
				}),
			],
		});
		expect(screen.getByTestId('homepage-bank-gap-1').textContent).toMatch(/Écart/);
		expect(screen.getByTestId('homepage-bank-total').textContent).toMatch(/800\.00/);
	});
});
