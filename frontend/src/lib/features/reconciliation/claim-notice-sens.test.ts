// Story 119-4 § 7 (#999) — l'avis débiteurs / créanciers suit le rôle du compte ET le sens de la
// transaction : un remboursement (sortie sur les débiteurs, entrée sur les créanciers) ne reçoit
// pas le conseil d'un paiement. Comptes et montants inventés.

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse, AccountRole } from '$lib/features/accounts/accounts.types';
import type { ReconciliationProposal } from './reconciliation.types';

vi.mock('./reconciliation.api', () => ({
	manualMatchTransaction: vi.fn(),
	splitTransaction: vi.fn(),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: async () => [] }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import { claimNoticeRole } from './reconciliation-counterparties';
import ManualMatchModal from './ManualMatchModal.svelte';
import TransactionSplitModal from './TransactionSplitModal.svelte';

function compte(id: number, number: string, role: AccountRole | null): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00Z',
		updatedAt: '2026-01-01T00:00:00Z',
	};
}

const COMPTES = [
	compte(1100, '1100', 'Receivable'),
	compte(2000, '2000', 'Payable'),
	compte(6900, '6900', null),
];

function proposition(amount: string): ReconciliationProposal {
	return {
		bankTransactionId: 42,
		transaction: {
			bookingDate: '2026-05-15',
			valueDate: '2026-05-15',
			amount,
			currency: 'CHF',
			counterpartyName: 'Atelier Vermeil',
			details: '',
		},
		candidates: [],
		notice: null,
		alreadyBooked: null,
	};
}

const CAS: Array<[string, string, string, 'Receivable' | 'Payable' | null]> = [
	['débiteurs, entrée (paiement de client)', '1100', '150.00', 'Receivable'],
	['débiteurs, sortie (remboursement au client)', '1100', '-150.00', null],
	['créanciers, sortie (paiement au fournisseur)', '2000', '-150.00', 'Payable'],
	['créanciers, entrée (remboursement du fournisseur)', '2000', '150.00', null],
];

describe('claimNoticeRole', () => {
	it.each(CAS)('%s', (_titre, numero, montant, attendu) => {
		expect(claimNoticeRole(COMPTES, Number(numero), montant)).toBe(attendu);
	});
	it('sans compte, ou sans rôle : aucun avis', () => {
		expect(claimNoticeRole(COMPTES, null, '150.00')).toBeNull();
		expect(claimNoticeRole(COMPTES, 6900, '150.00')).toBeNull();
	});
	it('montant illisible ou nul : le sens n’est pas connu, l’avis reste', () => {
		expect(claimNoticeRole(COMPTES, 1100, '')).toBe('Receivable');
		expect(claimNoticeRole(COMPTES, 2000, 'x')).toBe('Payable');
	});
});

/** Choisit le compte `numero` dans `racine`, avec le vrai champ. */
async function choisir(racine: ParentNode, numero: string) {
	const champ = racine.querySelector('input[aria-autocomplete="list"]') as HTMLInputElement;
	await fireEvent.focus(champ);
	const option = await waitFor(() => {
		const o = Array.from(racine.querySelectorAll<HTMLElement>('[role="option"]')).find((e) =>
			e.textContent?.includes(numero),
		);
		expect(o).toBeTruthy();
		return o as HTMLElement;
	});
	await fireEvent.mouseDown(option);
	await waitFor(() => expect(champ.value).toContain(numero));
}

const props = (amount: string) => ({
	open: true,
	onOpenChange: () => {},
	bankAccountId: 17,
	proposal: proposition(amount),
	accounts: COMPTES,
	onSuccess: () => {},
	onStale: () => {},
});

describe('les deux fenêtres', () => {
	it.each(CAS)('Écriture manuelle — %s', async (_titre, numero, montant, attendu) => {
		const r = render(ManualMatchModal, props(montant));
		await choisir(await r.findByTestId('manual-match-modal'), numero);
		const avis = r.queryByTestId('counterparty-claim-account-notice');
		expect(avis?.getAttribute('data-role') ?? null).toBe(attendu);
	});
	it.each(CAS)('Éclater — %s : ni avis ni rangée vide', async (_titre, numero, montant, attendu) => {
		const r = render(TransactionSplitModal, props(montant));
		await choisir(await r.findByTestId('split-row-0'), numero);
		const avis = r.queryByTestId('counterparty-claim-account-notice');
		expect(avis?.getAttribute('data-role') ?? null).toBe(attendu);
		expect(r.queryByTestId('split-row-notice-0') !== null).toBe(attendu !== null);
	});
});
