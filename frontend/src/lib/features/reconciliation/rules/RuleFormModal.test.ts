// Story 19-5 — tests Vitest pour RuleFormModal.svelte, focalisés sur le
// sélecteur « projet par défaut » (AC13). Pattern : mock rules.api + i18n +
// projects.api AVANT l'import du composant (hoisting Vitest), render via
// @testing-library/svelte (Svelte 5).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

vi.mock('./rules.api', () => ({
	createRule: vi.fn(),
	updateRule: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

const listProjectsMock = vi.fn(async () => [] as unknown[]);
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: () => listProjectsMock(),
}));

import RuleFormModal from './RuleFormModal.svelte';
import { createRule, updateRule } from './rules.api';
import type { ReconciliationRule } from './rules.types';

function makeAccounts(): AccountResponse[] {
	return [
		{
			id: 10,
			companyId: 1,
			number: '6510',
			name: 'Télécom',
			accountType: 'Expense',
			active: true,
			role: null,
			postable: true,
		} as AccountResponse,
	];
}

describe('RuleFormModal — sélecteur projet par défaut (Story 19-5)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('affiche le sélecteur projet par défaut quand des projets existent', async () => {
		listProjectsMock.mockResolvedValueOnce([
			{ id: 7, parentId: null, code: 'RENOV', name: 'Rénovation', archived: false },
		]);
		const { findByTestId } = render(RuleFormModal, {
			rule: null,
			accounts: makeAccounts(),
			onSuccess: () => {},
			onCancel: () => {},
		});
		await findByTestId('rule-form-default-project');
	});

	it('masque le sélecteur projet quand aucun projet et aucun tag existant', async () => {
		listProjectsMock.mockResolvedValueOnce([]);
		const { findByTestId, queryByTestId } = render(RuleFormModal, {
			rule: null,
			accounts: makeAccounts(),
			onSuccess: () => {},
			onCancel: () => {},
		});
		await findByTestId('rule-form-modal');
		expect(queryByTestId('rule-form-default-project')).toBeNull();
	});

	it("affiche le sélecteur en édition même sans projets chargés si la règle porte déjà un tag", async () => {
		listProjectsMock.mockResolvedValueOnce([]);
		const rule: ReconciliationRule = {
			id: 1,
			label: 'R1',
			matchType: 'counterparty_contains',
			matchValue: 'X',
			counterpartyAccountId: 10,
			priority: 100,
			active: true,
			defaultProjectId: 42,
			providerType: null,
			counterpartyEmail: null,
			direction: null,
			appliedCount: 0,
			lastAppliedAt: null,
			version: 1,
			createdAt: '2026-07-04T00:00:00',
			updatedAt: '2026-07-04T00:00:00',
		};
		const { findByTestId } = render(RuleFormModal, {
			rule,
			accounts: makeAccounts(),
			onSuccess: () => {},
			onCancel: () => {},
		});
		// Le tag existant force l'affichage (option ad-hoc « Projet archivé »).
		await findByTestId('rule-form-default-project');
	});
});

describe('RuleFormModal — devise du compte (#1485)', () => {
	it('un compte en devise porte sa devise dans la liste ; un compte en CHF, rien', () => {
		const chf = makeAccounts()[0];
		const { getByTestId } = render(RuleFormModal, {
			rule: null,
			accounts: [chf, { ...chf, id: 11, number: '6511', name: 'Télécom', currency: 'USD' }],
			onSuccess: () => {},
			onCancel: () => {},
		});
		const labels = Array.from(getByTestId('rule-form-counterparty').querySelectorAll('option')).map((o) =>
			o.textContent?.trim(),
		);
		expect(labels).toEqual(['—', '6510 — Télécom', '6511 — Télécom (USD)']);
	});
});

describe('RuleFormModal — refus du serveur lisible (Story 15-5b, AC14)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it("affiche le message d'un ApiError rejeté, pas « [object Object] »", async () => {
		listProjectsMock.mockResolvedValueOnce([]);
		// Le client d'API lève un ApiError OBJET SIMPLE, pas une instance d'Error.
		vi.mocked(updateRule).mockRejectedValueOnce({
			code: 'ACCOUNT_NOT_POSTABLE',
			status: 400,
			message: "Le compte 6500 n'est pas imputable.",
		});
		const rule: ReconciliationRule = {
			id: 1,
			label: 'R1',
			matchType: 'counterparty_contains',
			matchValue: 'X',
			counterpartyAccountId: 10,
			priority: 100,
			active: true,
			defaultProjectId: null,
			providerType: null,
			counterpartyEmail: null,
			direction: null,
			appliedCount: 0,
			lastAppliedAt: null,
			version: 1,
			createdAt: '2026-10-08T00:00:00',
			updatedAt: '2026-10-08T00:00:00',
		};
		const { findByTestId } = render(RuleFormModal, {
			rule,
			accounts: makeAccounts(),
			onSuccess: () => {},
			onCancel: () => {},
		});
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		const error = await findByTestId('rule-form-error');
		expect(error.textContent).toBe("Le compte 6500 n'est pas imputable.");
		expect(error.textContent).not.toContain('[object Object]');
	});
});

// Story 15-6d (AC5, test 12, #524) — fige l'exclusion du compte de la banque EN CRÉATION :
// le sélecteur ne propose que charges et produits, si bien qu'un compte d'actif (le compte
// comptable d'un compte bancaire) n'y figure pas. En édition, `withCurrentAccount` (#271)
// réintroduit le compte en place — voulu, la garde serveur refuse l'acceptation.
describe('RuleFormModal — compte de la banque absent en création (Story 15-6d)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it("ne propose pas un compte d'actif en création", async () => {
		const bank = {
			id: 20,
			companyId: 1,
			number: '1020',
			name: 'Banque',
			accountType: 'Asset',
			active: true,
			role: null,
			postable: true,
		} as AccountResponse;
		const { findByTestId } = render(RuleFormModal, {
			rule: null,
			accounts: [...makeAccounts(), bank],
			onSuccess: () => {},
			onCancel: () => {},
		});
		const select = (await findByTestId('rule-form-counterparty')) as HTMLSelectElement;
		const values = Array.from(select.options).map((o) => o.textContent?.trim());
		expect(values).toContain('6510 — Télécom');
		expect(values).not.toContain('1020 — Banque');
	});
});

describe('RuleFormModal — comptes en devise (38-11c2, revue P3, M3)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it("propose les comptes de charges et de produits en devise, comme le permettent l'API et le manuel", async () => {
		listProjectsMock.mockResolvedValueOnce([]);
		const accounts = [
			...makeAccounts(),
			{
				id: 11,
				companyId: 1,
				number: '6520',
				name: 'Charges en USD',
				accountType: 'Expense',
				active: true,
				role: null,
				postable: true,
				currency: 'USD',
			} as AccountResponse,
		];
		const { findByTestId } = render(RuleFormModal, {
			rule: null,
			accounts,
			onSuccess: () => {},
			onCancel: () => {},
		});
		const select = (await findByTestId('rule-form-counterparty')) as HTMLSelectElement;
		const values = Array.from(select.options).map((o) => o.value);
		expect(values).toContain('10');
		expect(values).toContain('11');
	});
});

// Story 71-2b (#1339) — aucun champ du formulaire de règle ne coupe en silence un texte collé ;
// le serveur refuse explicitement (`label`, `matchValue`, filtres trop longs).
describe('RuleFormModal — champs sans maxlength (Story 71-2b, #1339)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it.each([
		'rule-form-label',
		'rule-form-match-value',
		'rule-form-provider-type',
		'rule-form-counterparty-email',
	])('%s : l’attribut maxlength est absent', async (testid) => {
		const { findByTestId } = render(RuleFormModal, {
			rule: null,
			accounts: makeAccounts(),
			onSuccess: () => {},
			onCancel: () => {},
		});
		const champ = await findByTestId(testid);
		expect(champ.tagName).toBe('INPUT');
		expect(champ.hasAttribute('maxlength')).toBe(false);
	});
});

// Story 111-10 (#2198) — priorité vidée : refus à l'écran, avis sous le champ (motif de la 111-6).
// Les tests soumettent par `fireEvent.submit` : ils prouvent le code de Kesh, non la bulle du navigateur.
describe('RuleFormModal — priorité vidée ou non entière (Story 111-10, #2198)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		listProjectsMock.mockResolvedValue([]);
	});

	function existingRule(): ReconciliationRule {
		return {
			id: 1,
			label: 'R1',
			matchType: 'counterparty_contains',
			matchValue: 'X',
			counterpartyAccountId: 10,
			priority: 100,
			active: true,
			defaultProjectId: null,
			providerType: null,
			counterpartyEmail: null,
			direction: null,
			appliedCount: 0,
			lastAppliedAt: null,
			version: 1,
			createdAt: '2026-10-08T00:00:00',
			updatedAt: '2026-10-08T00:00:00',
		};
	}

	async function monterModification(onSuccess = vi.fn()) {
		const r = render(RuleFormModal, {
			rule: existingRule(),
			accounts: makeAccounts(),
			onSuccess,
			onCancel: () => {},
		});
		return { ...r, onSuccess };
	}

	async function monterCreation(onSuccess = vi.fn()) {
		const r = render(RuleFormModal, {
			rule: null,
			accounts: makeAccounts(),
			onSuccess,
			onCancel: () => {},
		});
		await fireEvent.input(await r.findByTestId('rule-form-label'), { target: { value: 'Loyer' } });
		await fireEvent.input(await r.findByTestId('rule-form-match-value'), {
			target: { value: 'REGIE' },
		});
		await fireEvent.change(await r.findByTestId('rule-form-counterparty'), {
			target: { value: '10' },
		});
		return { ...r, onSuccess };
	}

	// M1 (priority brut), M4 (aria-describedby retiré)
	it('(a) modification, priorité vidée : aucun appel, avis et aria-*', async () => {
		const { findByTestId, onSuccess } = await monterModification();
		const champ = await findByTestId('rule-form-priority');
		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect(updateRule).not.toHaveBeenCalled();
		expect(onSuccess).not.toHaveBeenCalled();
		const avis = await findByTestId('rule-form-priority-error');
		expect(avis.id).toBe('rule-form-priority-error');
		expect(avis.textContent).toContain('Priorité');
		expect(avis.closest('label')).toBeNull();
		expect(champ.getAttribute('aria-invalid')).toBe('true');
		expect(champ.getAttribute('aria-describedby')).toBe('rule-form-priority-error');
	});

	// M1
	it('(b) création, priorité vidée : createRule non appelé, même avis', async () => {
		const { findByTestId } = await monterCreation();
		await fireEvent.input(await findByTestId('rule-form-priority'), { target: { value: '' } });
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect(createRule).not.toHaveBeenCalled();
		expect((await findByTestId('rule-form-priority-error')).textContent).toContain('Priorité');
		expect((await findByTestId('rule-form-priority')).getAttribute('aria-invalid')).toBe('true');
	});

	it("(b') témoin : création avec 50 envoie un number", async () => {
		vi.mocked(createRule).mockResolvedValueOnce({} as never);
		const { findByTestId, onSuccess } = await monterCreation();
		await fireEvent.input(await findByTestId('rule-form-priority'), { target: { value: '50' } });
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect(createRule).toHaveBeenCalledTimes(1);
		expect(vi.mocked(createRule).mock.calls[0][0].priority).toBe(50);
		expect(onSuccess).toHaveBeenCalled();
	});

	// M1 (code seul : en navigateur la bulle native précède)
	it('(c) 1.5 refusé en création et en modification', async () => {
		const m = await monterModification();
		await fireEvent.input(await m.findByTestId('rule-form-priority'), { target: { value: '1.5' } });
		await fireEvent.submit(await m.findByTestId('rule-form-modal'));
		expect(updateRule).not.toHaveBeenCalled();
		expect(await m.findByTestId('rule-form-priority-error')).toBeTruthy();
		m.unmount();
		const c = await monterCreation();
		await fireEvent.input(await c.findByTestId('rule-form-priority'), { target: { value: '1.5' } });
		await fireEvent.submit(await c.findByTestId('rule-form-modal'));
		expect(createRule).not.toHaveBeenCalled();
		expect(await c.findByTestId('rule-form-priority-error')).toBeTruthy();
	});

	it('(d) le code ne double pas la borne : 0 part à updateRule', async () => {
		vi.mocked(updateRule).mockResolvedValueOnce({} as never);
		const { findByTestId } = await monterModification();
		await fireEvent.input(await findByTestId('rule-form-priority'), { target: { value: '0' } });
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect(vi.mocked(updateRule).mock.calls[0][1].priority).toBe(0);
	});

	// M2 (oninput retiré), M4b (aria-describedby permanent)
	it("(e) la saisie remet l'avis à zéro, puis l'appel part", async () => {
		vi.mocked(updateRule).mockResolvedValueOnce({} as never);
		const { findByTestId, queryByTestId } = await monterModification();
		const champ = await findByTestId('rule-form-priority');
		expect(champ.hasAttribute('aria-describedby')).toBe(false);
		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect(await findByTestId('rule-form-priority-error')).toBeTruthy();
		await fireEvent.input(champ, { target: { value: '50' } });
		expect(queryByTestId('rule-form-priority-error')).toBeNull();
		expect(champ.hasAttribute('aria-invalid')).toBe(false);
		expect(champ.hasAttribute('aria-describedby')).toBe(false);
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect(vi.mocked(updateRule).mock.calls[0][1].priority).toBe(50);
	});

	// M3 (aria-invalid dérivé de errorMsg), M4b
	it("(e') un autre refus ne pose ni aria-invalid ni avis sur la priorité", async () => {
		const { findByTestId, queryByTestId } = await monterModification();
		await fireEvent.input(await findByTestId('rule-form-label'), { target: { value: '' } });
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		expect((await findByTestId('rule-form-error')).textContent).toContain('Libellé requis');
		const champ = await findByTestId('rule-form-priority');
		expect(champ.hasAttribute('aria-invalid')).toBe(false);
		expect(champ.hasAttribute('aria-describedby')).toBe(false);
		expect(queryByTestId('rule-form-priority-error')).toBeNull();
	});

	// M3 : le refus du serveur ne pose pas aria-invalid sur la priorité
	it('refus du serveur : priorité sans aria-invalid', async () => {
		vi.mocked(updateRule).mockRejectedValueOnce({
			code: 'ACCOUNT_NOT_POSTABLE',
			status: 400,
			message: 'Refus.',
		});
		const { findByTestId, queryByTestId } = await monterModification();
		await fireEvent.submit(await findByTestId('rule-form-modal'));
		await findByTestId('rule-form-error');
		expect((await findByTestId('rule-form-priority')).hasAttribute('aria-invalid')).toBe(false);
		expect(queryByTestId('rule-form-priority-error')).toBeNull();
	});
});
