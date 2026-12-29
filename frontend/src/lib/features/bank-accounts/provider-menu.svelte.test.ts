// Story 120-5a (#1888) — ce que le menu sait des comptes de prestataires.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import type { BankAccountSummary } from './bank-accounts.api';

const listBankAccountsMock = vi.fn<(archived?: boolean, closed?: boolean) => Promise<BankAccountSummary[]>>();
vi.mock('./bank-accounts.api', () => ({
	listBankAccounts: (archived?: boolean, closed?: boolean) => listBankAccountsMock(archived, closed),
}));

import { providerMenu } from './provider-menu.svelte';

function compte(provider: string | null, extra: Partial<BankAccountSummary> = {}): BankAccountSummary {
	return { provider, archived: false, closedOn: null, ...extra } as BankAccountSummary;
}

/** Les prestataires dont l'entrée paraît. */
function visibles(): string[] {
	return (['paypal', 'wise', 'stripe'] as const).filter((p) => providerMenu.shows(p));
}

/** Une lecture que le test termine lui-même. */
function lectureEnVol() {
	let rendre!: (comptes: BankAccountSummary[]) => void;
	listBankAccountsMock.mockReturnValueOnce(new Promise((resolve) => (rendre = resolve)));
	return (comptes: BankAccountSummary[]) => rendre(comptes);
}

beforeEach(() => {
	vi.clearAllMocks();
	providerMenu.clear();
});

describe('providerMenu (#1888)', () => {
	it('lecture en cours : aucune entrée', async () => {
		const rendre = lectureEnVol();
		const fin = providerMenu.load();
		expect(visibles()).toEqual([]);
		rendre([compte('wise')]);
		await fin;
		expect(visibles()).toEqual(['wise']);
	});

	it('lue : les non archivés, clos compris ; la lecture demande les clos, sans les archivés', async () => {
		// Le serveur écarte lui-même les archivés (premier argument) : la simulation n'en rend pas.
		listBankAccountsMock.mockResolvedValue([compte(null), compte('wise', { closedOn: '2020-06-30' })]);
		await providerMenu.load();
		expect(listBankAccountsMock).toHaveBeenCalledWith(false, true);
		expect(visibles()).toEqual(['wise']);
	});

	it('échec : les trois entrées', async () => {
		vi.spyOn(console, 'error').mockImplementation(() => {});
		listBankAccountsMock.mockRejectedValue(new Error('réseau'));
		await providerMenu.load();
		expect(visibles()).toEqual(['paypal', 'wise', 'stripe']);
	});

	it('un load() après une réussite repart de « lecture en cours »', async () => {
		providerMenu.set([compte('paypal')]);
		const rendre = lectureEnVol();
		const fin = providerMenu.load();
		expect(visibles()).toEqual([]);
		rendre([compte('stripe')]);
		await fin;
		expect(visibles()).toEqual(['stripe']);
	});

	it('set() écarte les archivés et l’emporte sur une lecture tardive', async () => {
		const rendre = lectureEnVol();
		const fin = providerMenu.load();
		providerMenu.set([compte('paypal'), compte('stripe', { archived: true })]);
		rendre([compte('wise')]);
		await fin;
		expect(visibles()).toEqual(['paypal']);
	});

	it('clear() l’emporte sur une lecture tardive', async () => {
		const rendre = lectureEnVol();
		const fin = providerMenu.load();
		providerMenu.clear();
		rendre([compte('wise')]);
		await fin;
		expect(visibles()).toEqual([]);
	});
});
