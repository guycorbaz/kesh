// Story 82-1b (AC-1 à AC-3, AC-5, AC-6, AC-9) — l'Assistant TVA, client de la route et client
// de la proposition simulés. Les codes viennent de la fixture du jeu suisse de 81-1d et se
// retrouvent par genre et catégorie, jamais par un nom de code. Le sélecteur partagé (81-1d)
// se pilote par ses `data-testid` ; son comportement propre n'est pas re-testé ici.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, screen, waitFor, cleanup } from '@testing-library/svelte';

const { postMock, proposeMock } = vi.hoisted(() => ({ postMock: vi.fn(), proposeMock: vi.fn() }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ ?\$(\w+) ?\}/g, (_m: string, k: string) => String(args?.[k] ?? '')),
	i18nLocale: () => 'fr-CH'
}));
vi.mock('./journal-entries.api', () => ({ postVatAssistant: postMock }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ proposeVatCode: proposeMock }));

import VatAssistant from './VatAssistant.svelte';
import { aLaDate, codeDeFixture, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatCodeResponse, VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { VatAssistantResponse } from './journal-entries.types';
import type { LookupResult } from './rate-lookup';
import type { VatAssistantResult } from './vat-assistant';

const DATE = '2026-03-15';
const CODES = aLaDate(jeuSuisse(), DATE);

function codeDe(kind: VatCodeResponse['kind'], category: string | null): VatCodeResponse {
	const c = CODES.find((x) => x.kind === kind && x.rateCategory === category);
	if (!c) throw new Error(`fixture : aucun code ${kind}/${category}`);
	return c;
}
const ACHAT = codeDe('purchase', 'normal');
const ACHAT_RED = CODES.find((c) => c.kind === 'purchase' && c.rateCategory === 'reduced')!;
const VENTE = codeDe('sale', 'normal');
const VENTE_EXONEREE = CODES.find((c) => c.kind === 'sale' && c.rateCategory === null && c.methods.length === 3)!;
const ACQUISITION = codeDe('acquisition', 'normal');

function account(id: number, number: string, extra: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...extra
	};
}
const ACCOUNTS = [
	account(4, '4000', { accountType: 'Expense' }),
	account(5, '4400', { accountType: 'Expense' }),
	account(3, '3000', { accountType: 'Revenue' }),
	account(20, '1020'),
	account(22, '1022', { currency: 'USD' }),
	account(21, '1021', { currency: 'EUR' }),
	account(9, '1170')
];

function status(
	over: Partial<VatStatusResponse> & { method?: VatMethod; pricesIncludeVat?: boolean } = {}
): VatStatusResponse {
	const { method = 'effective', pricesIncludeVat = false, ...rest } = over;
	return {
		date: DATE,
		subject: true,
		reason: null,
		registration: { id: 1, registeredFrom: '2020-01-01', registeredTo: null },
		setting: {
			year: 2026,
			method,
			periodicity: 'quarterly',
			consideration: 'agreed',
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat,
			roundPayableTo5ct: false
		},
		...rest
	};
}
const NON_ASSUJETTIE = status({ subject: false, reason: 'not_registered', setting: null });

function reponse(over: Partial<VatAssistantResponse> = {}): VatAssistantResponse {
	return {
		kind: 'purchase',
		date: DATE,
		subject: true,
		reason: null,
		method: 'effective',
		consideration: 'agreed',
		amountMode: 'net',
		pricesIncludeVat: false,
		vatCodeId: ACHAT.id,
		codeSource: 'entered',
		rate: '8.10',
		vatSource: 'computed',
		lines: [
			{ accountId: 4, debit: '100.00', credit: '0.00', vat: { codeId: ACHAT.id, role: 'base', group: 1 }, part: 'base' },
			{ accountId: 9, debit: '8.10', credit: '0.00', vat: { codeId: ACHAT.id, role: 'tax', group: 1 }, part: 'tax' },
			{ accountId: 20, debit: '0.00', credit: '108.10', part: 'counterparty' }
		],
		...over
	};
}

type Props = Record<string, unknown>;

function mount(p: Props = {}) {
	const onApply = vi.fn((r: VatAssistantResult) => r.settled?.(true));
	const props = {
		accounts: ACCOUNTS,
		accountsLoadError: false,
		onRetryAccounts: () => {},
		onApply,
		entryDate: DATE,
		vatCodes: CODES,
		vatStatus: status(),
		...p
	};
	const r = render(VatAssistant, { props });
	return { onApply, props, ...r };
}

const tick = () => new Promise((r) => setTimeout(r, 0));

async function ouvrir() {
	await fireEvent.click(screen.getByRole('button', { name: /Assistant TVA/ }));
}

async function pick(name: string, number: string) {
	const input = screen.getByRole('textbox', { name });
	await fireEvent.focus(input);
	await fireEvent.input(input, { target: { value: number } });
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

const montant = () => screen.getByTestId('vat-assistant-amount') as HTMLInputElement;
const insert = () => screen.getByTestId('vat-assistant-insert') as HTMLButtonElement;
const champCode = () => screen.queryByTestId('vat-assistant-vat-code') as HTMLInputElement | null;

async function choisirCode(code: string) {
	await fireEvent.click(champCode()!);
	// Un code d'un autre genre est sous « Autres codes… » : le déplier d'abord.
	if (screen.queryByTestId(`vat-assistant-vat-code-option-${code}`) === null) {
		await fireEvent.mouseDown(screen.getByTestId('vat-assistant-vat-code-others'));
	}
	await fireEvent.mouseDown(screen.getByTestId(`vat-assistant-vat-code-option-${code}`));
	await tick();
}

/** Achat complet : 4000, 100, contrepartie 1020. */
async function achat(amount = '100') {
	await ouvrir();
	await pick('Compte de charge', '4000');
	await fireEvent.input(montant(), { target: { value: amount } });
	await pick('Compte de contrepartie', '1020');
	await tick();
}

async function inserer() {
	await fireEvent.click(insert());
	await tick();
	await tick();
}

const corps = (i = 0) => postMock.mock.calls[i][0];

beforeEach(() => {
	postMock.mockReset();
	proposeMock.mockReset();
	proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: null });
	postMock.mockResolvedValue(reponse());
});
afterEach(() => cleanup());

describe('panneau et libellé du montant (AC-1, AC-2)', () => {
	it('panneau repliable « Assistant TVA », Achat par défaut, groupe radio nommé', async () => {
		mount();
		const bouton = screen.getByRole('button', { name: /Assistant TVA/ });
		expect(bouton.getAttribute('aria-expanded')).toBe('false');
		expect(screen.getByTestId('vat-assistant')).toBeTruthy();
		await ouvrir();
		expect(bouton.getAttribute('aria-expanded')).toBe('true');
		expect(bouton.getAttribute('aria-controls')).toBeTruthy();
		const groupe = screen.getByRole('radiogroup', { name: 'Assistant TVA' });
		expect(groupe).toBeTruthy();
		expect((screen.getByRole('radio', { name: 'Achat' }) as HTMLInputElement).checked).toBe(true);
		expect(screen.getByRole('textbox', { name: 'Compte de charge' })).toBeTruthy();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		expect(screen.getByRole('textbox', { name: 'Compte de produit' })).toBeTruthy();
	});

	it.each([
		['effective HT', status(), 'Montant HT'],
		['effective TTC', status({ pricesIncludeVat: true }), 'Montant TTC'],
		['TDFN', status({ method: 'net_tax_rate' }), 'Montant TVA comprise'],
		['forfait', status({ method: 'flat_rate' }), 'Montant TVA comprise'],
		['non assujettie', NON_ASSUJETTIE, 'Montant'],
		['non lu', null, 'Montant'],
		['d’une autre date', { ...status(), date: '2026-03-14' }, 'Montant']
	])('%s → « %s »', async (_n, vatStatus, libelle) => {
		mount({ vatStatus });
		await ouvrir();
		expect(screen.getByLabelText(libelle)).toBe(montant());
	});
});

describe('insertion (AC-3)', () => {
	it('corps envoyé, lignes codées « choisies » sans `uid`, journal Achats, libellé proposé', async () => {
		const { onApply } = mount();
		await achat("1'234.50");
		await inserer();
		expect(corps()).toEqual({ kind: 'purchase', date: DATE, accountId: 4, counterpartyAccountId: 20, amount: '1234.50' });
		const r = onApply.mock.calls[0][0];
		expect(r.journal).toBe('Achats');
		expect(r.description).toBe(`Achat — ${ACHAT.code}`);
		expect(r.lines).toHaveLength(3);
		expect(r.lines[0].vat).toMatchObject({ codeId: ACHAT.id, role: 'base', source: 'chosen' });
		expect(r.lines[2].credit).toBe('108.10');
		expect(r.lines[0].credit).toBe('');
		expect(r.lines.every((l: { uid?: number }) => l.uid === undefined)).toBe(true);
	});

	it('vente : journal Ventes, libellé « Vente — … »', async () => {
		postMock.mockResolvedValue(reponse({ kind: 'sale', vatCodeId: VENTE.id }));
		const { onApply } = mount();
		await ouvrir();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		await pick('Compte de produit', '3000');
		await fireEvent.input(montant(), { target: { value: '100' } });
		await pick('Compte de contrepartie', '1020');
		await inserer();
		expect(corps().kind).toBe('sale');
		expect(onApply.mock.calls[0][0].journal).toBe('Ventes');
		expect(onApply.mock.calls[0][0].description).toBe(`Vente — ${VENTE.code}`);
	});

	it('sans code retenu : libellé « Achat », aucune ligne de code retenu', async () => {
		postMock.mockResolvedValue(reponse({ vatCodeId: null, codeSource: null }));
		const { onApply } = mount();
		await achat();
		await inserer();
		expect(onApply.mock.calls[0][0].description).toBe('Achat');
		expect(screen.queryByTestId('vat-assistant-retained-code')).toBeNull();
	});

	it('code retenu dit par le texte du sélecteur ; `#id` hors liste ; champ resté sur la proposition', async () => {
		postMock.mockResolvedValue(reponse({ codeSource: 'account' }));
		mount();
		await achat();
		await inserer();
		expect(screen.getByTestId('vat-assistant-retained-code').textContent).toContain('Selon compte : ');
		expect(screen.getByTestId('vat-assistant-retained-code').textContent).toContain(ACHAT.code);
		expect(champCode()!.value).toBe('Aucune');
		postMock.mockResolvedValue(reponse({ vatCodeId: 999, codeSource: 'entered' }));
		await fireEvent.input(montant(), { target: { value: '101' } });
		await inserer();
		expect(screen.getByTestId('vat-assistant-retained-code').textContent).toContain('#999');
	});

	it('motifs du bouton : incomplet, date invalide, deux comptes égaux ; texte relié par aria-describedby', async () => {
		const { rerender } = mount();
		await ouvrir();
		expect(insert().disabled).toBe(true);
		expect(screen.getByTestId('vat-assistant-reason').textContent).toMatch(/compte|montant/i);
		expect(insert().getAttribute('aria-describedby')).toContain(screen.getByTestId('vat-assistant-reason').id);
		await pick('Compte de charge', '4000');
		await fireEvent.input(montant(), { target: { value: '100' } });
		await pick('Compte de contrepartie', '4000');
		expect(insert().disabled).toBe(true);
		expect(screen.getByTestId('vat-assistant-reason').textContent).toMatch(/différents/);
		await pick('Compte de contrepartie', '1020');
		expect(insert().disabled).toBe(false);
		await rerender({ entryDate: '2026-02-3' });
		expect(insert().disabled).toBe(true);
		expect(screen.getByTestId('vat-assistant-reason').textContent).toMatch(/date/i);
	});

	it('montant ambigu : refus sous le champ, aria-invalid, aria-describedby, bouton désactivé', async () => {
		mount();
		await achat('1.234');
		const msg = screen.getByTestId('vat-assistant-amount-ambiguous');
		expect(montant().getAttribute('aria-invalid')).toBe('true');
		expect(montant().getAttribute('aria-describedby')).toContain(msg.id);
		expect(insert().disabled).toBe(true);
		// Revue de code P1 (M-1) : le motif du bouton désactivé lui est relié.
		expect(screen.queryByTestId('vat-assistant-reason')).toBeNull();
		expect(insert().getAttribute('aria-describedby')?.split(' ')).toContain(msg.id);
		await fireEvent.input(montant(), { target: { value: '0.004' } });
		const sousCentime = screen.getByTestId('vat-assistant-amount-below-centime');
		expect(insert().getAttribute('aria-describedby')?.split(' ')).toContain(sousCentime.id);
		await fireEvent.input(montant(), { target: { value: '100' } });
		expect(insert().getAttribute('aria-describedby')).toBeNull();
	});

	it('aria-busy pendant l’appel', async () => {
		let resoudre!: (r: VatAssistantResponse) => void;
		postMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		mount();
		await achat();
		await fireEvent.click(insert());
		expect(insert().getAttribute('aria-busy')).toBe('true');
		resoudre(reponse());
		await tick();
		await tick();
		expect(insert().getAttribute('aria-busy')).toBeNull();
	});
});

describe('statut inconnu et convention changée (AC-2)', () => {
	it('statut inconnu : insertion au mode rendu, aucun refus, « Montant lu comme : Montant TTC »', async () => {
		postMock.mockResolvedValue(reponse({ pricesIncludeVat: true, amountMode: 'gross' }));
		const { onApply } = mount({ vatStatus: null });
		await achat();
		await inserer();
		expect(onApply).toHaveBeenCalled();
		const avis = screen.getByTestId('vat-assistant-amount-read');
		expect(avis.textContent).toBe('Montant lu comme : Montant TTC');
		expect(avis.closest('[role="status"]')).not.toBeNull();
		expect(screen.getByLabelText('Montant TTC')).toBe(montant());
	});

	it.each([
		['TTC contre TVA comprise', status({ pricesIncludeVat: true }), reponse({ method: 'net_tax_rate', pricesIncludeVat: true, amountMode: 'gross' }), 'Montant TVA comprise'],
		['HT contre Montant (non assujettie)', status(), reponse({ subject: false, method: null, pricesIncludeVat: null, amountMode: null, reason: 'not_registered' }), 'Montant']
	])('statut connu, genre divergent (%s) : avis, rien d’inséré, libellé tenu, second clic accepté', async (_n, vatStatus, rep, libelle) => {
		postMock.mockResolvedValue(rep);
		const { onApply } = mount({ vatStatus });
		await achat();
		await inserer();
		expect(onApply).not.toHaveBeenCalled();
		const avis = screen.getByTestId('vat-assistant-mode-changed');
		expect(avis.closest('[role="alert"]')).not.toBeNull();
		expect(screen.getByLabelText(libelle)).toBe(montant());
		await inserer();
		expect(onApply).toHaveBeenCalledTimes(1);
	});

	it('convention changée vers la TDFN : sélecteur et TVA facturée suivent la réponse, rien de caché ne part (revue P1, L-4)', async () => {
		postMock.mockResolvedValue(reponse({ method: 'net_tax_rate', pricesIncludeVat: false, amountMode: 'gross' }));
		const { onApply } = mount();
		await achat();
		await choisirCode(ACHAT.code);
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } });
		await inserer();
		expect(onApply).not.toHaveBeenCalled();
		expect(screen.getByTestId('vat-assistant-mode-changed')).toBeTruthy();
		expect(screen.getByLabelText('Montant TVA comprise')).toBe(montant());
		// Achat en TDFN : ni sélecteur ni TVA facturée (AC-1), comme si le statut l'avait dit.
		expect(champCode()).toBeNull();
		expect(screen.queryByTestId('vat-assistant-invoiced-vat')).toBeNull();
		await inserer();
		expect(onApply).toHaveBeenCalledTimes(1);
		expect('vatCodeId' in corps(1)).toBe(false);
		expect('invoicedVat' in corps(1)).toBe(false);
	});
});

describe('refus et erreurs (AC-3, AC-6)', () => {
	it.each([
		['VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE', 'Le compte d’impôt préalable ne peut être ni la charge ni la contrepartie.'],
		['VAT_ASSISTANT_TAX_ACCOUNT_MISSING', 'Désignez le compte de TVA due (Paramètres) pour saisir une vente.'],
		['VAT_CODE_NOT_VALID_FOR_METHOD', 'Le code n’est pas valable pour la méthode de l’année.']
	])('%s : message du serveur mot pour mot, rôle alert, rien d’inséré, focus sur Insérer', async (code, message) => {
		// Revue de code P1 (L-6) : réponse différée, focus déplacé pendant l'appel — c'est le
		// refus qui le ramène sur « Insérer les lignes ».
		let refuser!: (e: unknown) => void;
		postMock.mockReturnValue(new Promise((_r, rej) => (refuser = rej)));
		const { onApply } = mount();
		await achat();
		await fireEvent.click(insert());
		montant().focus();
		expect(document.activeElement).toBe(montant());
		refuser({ code, status: 400, message, details: { line: 2, field: 'accountId' } });
		await tick();
		await tick();
		const alerte = screen.getByRole('alert');
		expect(alerte.textContent?.trim()).toBe(message);
		expect(alerte.textContent).not.toMatch(/Ligne/);
		expect(onApply).not.toHaveBeenCalled();
		expect(document.activeElement).toBe(insert());
	});

	it('404 avec message : affiché ; sans message ou réseau : avis générique', async () => {
		postMock.mockRejectedValue({ code: 'NOT_FOUND', status: 404, message: 'Compte introuvable' });
		mount();
		await achat();
		await inserer();
		expect(screen.getByRole('alert').textContent).toContain('Compte introuvable');
		postMock.mockRejectedValue(new TypeError('fetch failed'));
		await inserer();
		expect(screen.getByRole('alert').textContent).toContain('n’a pas abouti');
	});

	it('`warnings` absent : aucun avertissement', async () => {
		mount();
		await achat();
		await inserer();
		expect(screen.queryAllByTestId('vat-assistant-warning')).toHaveLength(0);
	});

	it('avertissements par la table de 81-5a, région status ; TVA facturée 0.00 : un seul écart', async () => {
		postMock.mockResolvedValue(
			reponse({
				vatSource: 'invoiced',
				lines: [
					{ accountId: 4, debit: '100.00', credit: '0.00', vat: { codeId: ACHAT.id, role: 'base', group: 1 }, part: 'base' },
					{ accountId: 20, debit: '0.00', credit: '100.00', part: 'counterparty' }
				],
				warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 1, expected: '8.10', found: '0.00' }]
			})
		);
		mount();
		await achat();
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '0.00' } });
		await inserer();
		expect(corps().invoicedVat).toBe('0.00');
		const w = screen.getAllByTestId('vat-assistant-warning');
		expect(w).toHaveLength(1);
		expect(w[0].textContent).toBe('Ligne 1 : TVA attendue 8.10, saisie 0.00');
		expect(w[0].closest('[role="status"]')).not.toBeNull();
	});

	it('`VAT_RATE_MISSING_AT_DATE` affiché ; effacé au changement de la saisie', async () => {
		postMock.mockResolvedValue(reponse({ warnings: [{ code: 'VAT_RATE_MISSING_AT_DATE', line: 2, group: 1, category: 'normal' }] }));
		mount();
		await achat();
		await inserer();
		expect(screen.getByTestId('vat-assistant-warning').textContent).toMatch(/^Ligne 2 : aucun taux/);
		await fireEvent.input(montant(), { target: { value: '200' } });
		expect(screen.queryByTestId('vat-assistant-warning')).toBeNull();
	});
});

describe('settled (AC-3, C-82-1b-8)', () => {
	it('false : rien n’est annoncé ; un second appel est ignoré', async () => {
		let settled!: (a: boolean) => void;
		const onApply = vi.fn((r: { settled?: (a: boolean) => void }) => (settled = r.settled!));
		postMock.mockResolvedValue(reponse({ codeSource: 'account', warnings: [{ code: 'VAT_INCONNU', line: 1, group: 1 }] }));
		mount({ onApply, vatStatus: null });
		await achat();
		await inserer();
		expect(screen.queryByTestId('vat-assistant-warning')).toBeNull();
		settled(false);
		await tick();
		settled(true);
		await tick();
		expect(screen.queryByTestId('vat-assistant-warning')).toBeNull();
		expect(screen.queryByTestId('vat-assistant-amount-read')).toBeNull();
		expect(screen.queryByTestId('vat-assistant-retained-code')).toBeNull();
	});

	it('true : annoncé ; un second appel (false) est ignoré', async () => {
		let settled!: (a: boolean) => void;
		const onApply = vi.fn((r: { settled?: (a: boolean) => void }) => (settled = r.settled!));
		postMock.mockResolvedValue(reponse({ warnings: [{ code: 'VAT_INCONNU', line: 1, group: 1 }] }));
		mount({ onApply });
		await achat();
		await inserer();
		settled(true);
		await tick();
		settled(false);
		await tick();
		expect(screen.getByTestId('vat-assistant-warning').textContent).toBe('VAT_INCONNU');
	});
});

describe('réponse périmée (AC-3)', () => {
	const changements: [string, () => Promise<void>][] = [
		['montant', () => fireEvent.input(montant(), { target: { value: '200' } }).then(() => undefined)],
		['TVA facturée', () => fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } }).then(() => undefined)],
		['compte', () => pick('Compte de charge', '4400')],
		['code', () => choisirCode(ACHAT_RED.code)]
	];
	it.each(changements)('changement de %s pendant l’appel : rien n’est inséré', async (_n, changer) => {
		let resoudre!: (r: VatAssistantResponse) => void;
		postMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		const { onApply } = mount();
		await achat();
		await fireEvent.click(insert());
		await changer();
		resoudre(reponse());
		await tick();
		await tick();
		expect(onApply).not.toHaveBeenCalled();
	});

	it('changement de date pendant l’appel : rien n’est inséré', async () => {
		let resoudre!: (r: VatAssistantResponse) => void;
		postMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		const { onApply, rerender } = mount();
		await achat();
		await fireEvent.click(insert());
		await rerender({ entryDate: '2026-03-16' });
		resoudre(reponse());
		await tick();
		await tick();
		expect(onApply).not.toHaveBeenCalled();
	});

	it('changement de cours pendant l’appel (devise) : rien n’est inséré', async () => {
		let resoudre!: (r: VatAssistantResponse) => void;
		const lookupRate = vi.fn(
			async (): Promise<LookupResult> => ({
				outcome: { kind: 'rate', rate: { rate: '0.8846', source: 'afc', month: '2026-03-01' } },
				note: null
			})
		);
		postMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		const { onApply } = mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await pick('Compte de contrepartie', '1022');
		await waitFor(() => expect((screen.getByTestId('vat-assistant-fx-rate') as HTMLInputElement).value).toBe('0.8846'));
		await fireEvent.input(montant(), { target: { value: '100' } });
		await fireEvent.click(insert());
		await fireEvent.input(screen.getByTestId('vat-assistant-fx-rate'), { target: { value: '0.9' } });
		resoudre(reponse());
		await tick();
		await tick();
		expect(onApply).not.toHaveBeenCalled();
	});
});

describe('TVA facturée (AC-1, AC-2)', () => {
	it('masquée hors effective (TDFN, non assujettie) ; jamais envoyée', async () => {
		mount({ vatStatus: status({ method: 'net_tax_rate' }) });
		await achat();
		expect(screen.queryByTestId('vat-assistant-invoiced-vat')).toBeNull();
		await inserer();
		expect('invoicedVat' in corps()).toBe(false);
	});

	it('code choisi sans catégorie : masquée et omise ; code imposable rechoisi : revient et part', async () => {
		postMock.mockResolvedValue(reponse({ kind: 'sale' }));
		mount();
		await ouvrir();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		await pick('Compte de produit', '3000');
		await fireEvent.input(montant(), { target: { value: '100' } });
		await pick('Compte de contrepartie', '1020');
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } });
		await choisirCode(VENTE_EXONEREE.code);
		expect(screen.queryByTestId('vat-assistant-invoiced-vat')).toBeNull();
		// Story 82-6 (AC-3) : la TVA facturée saisie puis masquée est annoncée.
		const avis = screen.getByTestId('vat-assistant-invoiced-vat-dropped');
		expect(avis.closest('[role="status"]')).toBe(screen.getByTestId('vat-assistant-invoiced-vat-status'));
		expect(avis.textContent).toContain('le code affiché n’a pas de taux');
		await inserer();
		expect('invoicedVat' in corps(0)).toBe(false);
		expect(corps(0).vatCodeId).toBe(VENTE_EXONEREE.id);
		await choisirCode(VENTE.code);
		expect(screen.queryByTestId('vat-assistant-invoiced-vat-dropped')).toBeNull();
		expect((screen.getByTestId('vat-assistant-invoiced-vat') as HTMLInputElement).value).toBe('8.15');
		await inserer();
		expect(corps(1).invoicedVat).toBe('8.15');
	});

	it('refus de lecture sous la TVA facturée', async () => {
		mount();
		await achat();
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '1.234' } });
		const msg = screen.getByTestId('vat-assistant-invoiced-vat-ambiguous');
		expect(insert().disabled).toBe(true);
		// Revue de code P1 (M-1) : le motif du bouton désactivé lui est relié.
		expect(insert().getAttribute('aria-describedby')?.split(' ')).toContain(msg.id);
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: 'abc' } });
		const illisible = screen.getByTestId('vat-assistant-invoiced-vat-unreadable');
		expect(insert().getAttribute('aria-describedby')?.split(' ')).toContain(illisible.id);
	});

	it('proposition du compte sans catégorie de taux (vente exonérée) : masquée et omise (revue P1, L-3)', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: VENTE_EXONEREE.id, source: 'account', method: 'effective' });
		postMock.mockResolvedValue(reponse({ kind: 'sale' }));
		mount();
		await ouvrir();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } });
		await pick('Compte de produit', '3000');
		await fireEvent.input(montant(), { target: { value: '100' } });
		await pick('Compte de contrepartie', '1020');
		await tick();
		expect(champCode()!.value).toMatch(/^Selon compte : /);
		expect(screen.queryByTestId('vat-assistant-invoiced-vat')).toBeNull();
		// Story 82-6 (AC-3) : la valeur tapée avant la proposition n'est pas perdue sans un mot.
		const avis = screen.getByTestId('vat-assistant-invoiced-vat-dropped');
		expect(avis.closest('[role="status"]')).toBe(screen.getByTestId('vat-assistant-invoiced-vat-status'));
		expect(avis.textContent).toContain('le code affiché n’a pas de taux');
		await inserer();
		expect('invoicedVat' in corps()).toBe(false);
		expect('vatCodeId' in corps()).toBe(false);
	});

	it('TVA facturée tapée puis changement de genre : ni champ rempli ni avis (82-6, AC-3)', async () => {
		mount();
		await achat();
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } });
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		expect(screen.queryByTestId('vat-assistant-invoiced-vat-dropped')).toBeNull();
		const champ = screen.queryByTestId('vat-assistant-invoiced-vat') as HTMLInputElement | null;
		expect(champ?.value ?? '').toBe('');
	});

	it('statut lu en méthode non effective après saisie : avis de la cause « méthode » (82-6, AC-3)', async () => {
		const { rerender } = mount({ vatStatus: null });
		await achat();
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } });
		expect(screen.queryByTestId('vat-assistant-invoiced-vat-dropped')).toBeNull();
		// Revue de code P1 (L5) : la région d'annonce existe déjà, vide, avant l'avis ; c'est le même
		// nœud qui se remplit ensuite (une région insérée déjà remplie n'est pas toujours annoncée).
		const region = screen.getByTestId('vat-assistant-invoiced-vat-status');
		expect(region.getAttribute('role')).toBe('status');
		expect(region.textContent?.trim()).toBe('');
		await rerender({ vatStatus: status({ method: 'net_tax_rate' }) });
		await tick();
		expect(screen.queryByTestId('vat-assistant-invoiced-vat')).toBeNull();
		const avis = screen.getByTestId('vat-assistant-invoiced-vat-dropped');
		expect(avis.closest('[role="status"]')).toBe(region);
		expect(avis.textContent).toContain('pas réglée en méthode effective');
		await inserer();
		expect('invoicedVat' in corps()).toBe(false);
	});

	it('champ masqué mais vide : aucun avis (82-6, AC-3)', async () => {
		mount({ vatStatus: status({ method: 'net_tax_rate' }) });
		await achat();
		expect(screen.queryByTestId('vat-assistant-invoiced-vat-dropped')).toBeNull();
	});
});

describe('sélecteur de code (AC-1, C-82-1b-11, C-82-1b-12)', () => {
	async function options(): Promise<string[]> {
		await fireEvent.click(champCode()!);
		const autres = screen.queryByTestId('vat-assistant-vat-code-others');
		if (autres) await fireEvent.mouseDown(autres);
		return screen
			.getAllByRole('option')
			.map((o) => o.getAttribute('data-testid') ?? '')
			.filter((t) => t.startsWith('vat-assistant-vat-code-option-'))
			.map((t) => t.replace('vat-assistant-vat-code-option-', ''));
	}
	const genreDe = (code: string) => CODES.find((c) => c.code === code)?.kind;

	it('effective, achat : aucune option hors du genre exact, pas d’« Autres codes… »', async () => {
		mount();
		await ouvrir();
		await fireEvent.click(champCode()!);
		expect(screen.queryByTestId('vat-assistant-vat-code-others')).toBeNull();
		const kinds = new Set((await options()).map(genreDe));
		expect(kinds).toEqual(new Set(['purchase']));
	});

	it('vente en TDFN : codes de vente valables en tête, autres genres sauf `purchase` sous « Autres codes… »', async () => {
		mount({ vatStatus: status({ method: 'net_tax_rate' }) });
		await ouvrir();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		const opts = await options();
		const kinds = new Set(opts.map(genreDe));
		expect(kinds.has('purchase')).toBe(false);
		expect(kinds.has('acquisition')).toBe(true);
		expect(kinds.has('sale')).toBe(true);
		expect(opts.every((c) => CODES.find((x) => x.code === c)!.methods.includes('net_tax_rate'))).toBe(true);
	});

	it('achat en TDFN, au forfait, non assujettie : sélecteur absent', async () => {
		for (const vatStatus of [status({ method: 'net_tax_rate' }), status({ method: 'flat_rate' }), NON_ASSUJETTIE]) {
			mount({ vatStatus });
			await ouvrir();
			expect(champCode()).toBeNull();
			cleanup();
		}
	});

	it('achat à statut inconnu : affiché, acquisitions et corrections offertes, aucun `sale`', async () => {
		mount({ vatStatus: null });
		await ouvrir();
		const kinds = new Set((await options()).map(genreDe));
		expect(kinds.has('sale')).toBe(false);
		expect(kinds.has('acquisition')).toBe(true);
		expect(kinds.has('correction')).toBe(true);
	});

	it('aucun code d’une autre juridiction ; proposition étrangère → « Aucune »', async () => {
		const etranger = codeDeFixture({ id: 99, code: 'ZZ', kind: 'purchase', rateCategory: 'normal', jurisdiction: 'LI' });
		proposeMock.mockResolvedValue({ vatCodeId: 99, source: 'account', method: 'effective' });
		mount({ vatCodes: [...CODES, etranger] });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await tick();
		expect(champCode()!.value).toBe('Aucune');
		expect(await options()).not.toContain('ZZ');
	});

	it('proposition : « Selon compte : … », relue au changement de compte et de date ; `vatCodeId` absent', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: ACHAT.id, source: 'account', method: 'effective' });
		const { rerender } = mount();
		await achat();
		expect(proposeMock).toHaveBeenCalledWith(4, DATE);
		expect(champCode()!.value).toMatch(/^Selon compte : /);
		proposeMock.mockResolvedValue({ vatCodeId: ACHAT_RED.id, source: 'equivalence', method: 'effective' });
		await pick('Compte de charge', '4400');
		await tick();
		expect(proposeMock).toHaveBeenLastCalledWith(5, DATE);
		expect(champCode()!.value).toMatch(/^Selon compte, équivalent pour la méthode : /);
		await rerender({ entryDate: '2026-03-20', vatStatus: { ...status(), date: '2026-03-20' } });
		await tick();
		expect(proposeMock).toHaveBeenLastCalledWith(5, '2026-03-20');
		await inserer();
		expect('vatCodeId' in corps()).toBe(false);
	});

	it('« Aucune » ramène à la proposition ; `vatCodeId` absent', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: ACHAT.id, source: 'account', method: 'effective' });
		mount();
		await achat();
		await choisirCode(ACHAT_RED.code);
		expect(champCode()!.value).not.toMatch(/^Selon compte/);
		await fireEvent.click(champCode()!);
		await fireEvent.mouseDown(screen.getByTestId('vat-assistant-vat-code-none'));
		await tick();
		expect(champCode()!.value).toMatch(/^Selon compte : /);
		await inserer();
		expect('vatCodeId' in corps()).toBe(false);
	});

	it('proposition dépassée ignorée (ancien compte, code choisi entre-temps)', async () => {
		let ancienne!: (r: unknown) => void;
		proposeMock.mockReturnValueOnce(new Promise((r) => (ancienne = r)));
		proposeMock.mockResolvedValue({ vatCodeId: ACHAT_RED.id, source: 'account', method: 'effective' });
		mount();
		await ouvrir();
		await pick('Compte de charge', '4000');
		await pick('Compte de charge', '4400');
		await tick();
		ancienne({ vatCodeId: ACHAT.id, source: 'account', method: 'effective' });
		await tick();
		expect(champCode()!.value).toContain(ACHAT_RED.code);
		// Code choisi pendant une lecture : la réponse n'écrit rien.
		let tardive!: (r: unknown) => void;
		proposeMock.mockReturnValueOnce(new Promise((r) => (tardive = r)));
		await pick('Compte de charge', '4000');
		await choisirCode(ACHAT.code);
		tardive({ vatCodeId: ACHAT_RED.id, source: 'account', method: 'effective' });
		await tick();
		expect(champCode()!.value).not.toMatch(/^Selon compte/);
		expect(champCode()!.value).toContain(ACHAT.code);
	});

	it('changement de genre : retour à la proposition, TVA facturée vidée, comptes et montant gardés', async () => {
		mount();
		await achat();
		await choisirCode(ACHAT.code);
		await fireEvent.input(screen.getByTestId('vat-assistant-invoiced-vat'), { target: { value: '8.15' } });
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		expect(champCode()!.value).toBe('Aucune');
		expect((screen.getByTestId('vat-assistant-invoiced-vat') as HTMLInputElement).value).toBe('');
		expect(montant().value).toBe('100');
	});

	it('sélecteur masqué : `vatCodeId` absent ; le choix revient quand il réapparaît', async () => {
		const { rerender } = mount();
		await achat();
		await choisirCode(ACHAT.code);
		await rerender({ vatStatus: status({ method: 'net_tax_rate' }) });
		expect(champCode()).toBeNull();
		await inserer();
		expect('vatCodeId' in corps(0)).toBe(false);
		await rerender({ vatStatus: status() });
		expect(champCode()!.value).toContain(ACHAT.code);
		await inserer();
		expect(corps(1).vatCodeId).toBe(ACHAT.id);
	});

	it('code choisi devenu hors méthode : gardé et marqué « (hors méthode) »', async () => {
		// En vente TDFN, une acquisition choisie puis devenue hors méthode (liste de la nouvelle
		// date) reste choisie et marquée.
		const devenuHorsMethode = CODES.map((c) => (c.id === ACQUISITION.id ? { ...c, methods: ['flat_rate'] as VatMethod[] } : c));
		const r2 = mount({ vatStatus: status({ method: 'net_tax_rate' }) });
		await ouvrir();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		await choisirCode(ACQUISITION.code);
		await r2.rerender({ vatCodes: devenuHorsMethode });
		expect(champCode()!.value).toContain('(hors méthode)');
	});

	it('code choisi sorti de `codes` par le filtre de genre : retour à la proposition', async () => {
		const { rerender } = mount({ vatStatus: status({ method: 'net_tax_rate' }) });
		await ouvrir();
		await fireEvent.click(screen.getByRole('radio', { name: 'Vente' }));
		await choisirCode(ACQUISITION.code);
		expect(champCode()!.value).toContain(ACQUISITION.code);
		await rerender({ vatStatus: status() });
		await tick();
		expect(champCode()!.value).toBe('Aucune');
	});
});

describe('devise (AC-5)', () => {
	const lookupRate = vi.fn(
		async (): Promise<LookupResult> => ({
			outcome: { kind: 'rate', rate: { rate: '0.8846', source: 'afc', month: '2026-03-01' } },
			note: null
		})
	);

	it('contrepartie USD : cours proposé, code ISO à côté du montant, lignes converties, avertissement suivi de la devise', async () => {
		postMock.mockResolvedValue(
			reponse({
				lines: [
					{ accountId: 4, debit: '100.00', credit: '0.00', vat: { codeId: ACHAT.id, role: 'base', group: 1 }, part: 'base' },
					{ accountId: 9, debit: '8.10', credit: '0.00', vat: { codeId: ACHAT.id, role: 'tax', group: 1 }, part: 'tax' },
					{ accountId: 22, debit: '0.00', credit: '108.10', part: 'counterparty' }
				],
				warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '8.15' }]
			})
		);
		const { onApply } = mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await pick('Compte de contrepartie', '1022');
		await waitFor(() => expect((screen.getByTestId('vat-assistant-fx-rate') as HTMLInputElement).value).toBe('0.8846'));
		expect(screen.getByTestId('vat-assistant-amount-currency').textContent).toBe('USD');
		await fireEvent.input(montant(), { target: { value: '100' } });
		await inserer();
		const lines = onApply.mock.calls[0][0].lines;
		expect(lines.map((l: { debit: string; credit: string }) => l.debit || l.credit)).toEqual(['88.46', '7.17', '95.63']);
		expect(screen.getByTestId('vat-assistant-warning').textContent).toBe('Ligne 2 : TVA attendue 8.10, saisie 8.15 (USD)');
	});

	it('compte de TVA d’une autre devise : refusé à l’insertion', async () => {
		postMock.mockResolvedValue(
			reponse({
				lines: [
					{ accountId: 4, debit: '100.00', credit: '0.00', part: 'base' },
					{ accountId: 21, debit: '8.10', credit: '0.00', part: 'tax' },
					{ accountId: 22, debit: '0.00', credit: '108.10', part: 'counterparty' }
				]
			})
		);
		const { onApply } = mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await pick('Compte de contrepartie', '1022');
		await waitFor(() => expect((screen.getByTestId('vat-assistant-fx-rate') as HTMLInputElement).value).toBe('0.8846'));
		await fireEvent.input(montant(), { target: { value: '100' } });
		await inserer();
		expect(onApply).not.toHaveBeenCalled();
		expect(screen.getByRole('alert').textContent).toMatch(/deux devises/);
	});

	it('ligne CHF à 0.00 : refus FX_LINE_ROUNDS_TO_ZERO à l’insertion', async () => {
		postMock.mockResolvedValue(
			reponse({
				lines: [
					{ accountId: 4, debit: '0.05', credit: '0.00', part: 'base' },
					{ accountId: 22, debit: '0.00', credit: '0.05', part: 'counterparty' }
				]
			})
		);
		const { onApply } = mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await pick('Compte de contrepartie', '1022');
		await waitFor(() => expect((screen.getByTestId('vat-assistant-fx-rate') as HTMLInputElement).value).toBe('0.8846'));
		await fireEvent.input(screen.getByTestId('vat-assistant-fx-rate'), { target: { value: '0.0057' } });
		await fireEvent.input(montant(), { target: { value: '0.05' } });
		await inserer();
		expect(onApply).not.toHaveBeenCalled();
		expect(screen.getByRole('alert').textContent).toMatch(/arrondit à zéro/);
	});

	it('charge USD : le sélecteur de la contrepartie n’offre pas EUR ; cours invalide signalé', async () => {
		mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '1022');
		const input = screen.getByRole('textbox', { name: 'Compte de contrepartie' });
		await fireEvent.focus(input);
		const opts = screen.queryAllByRole('option').map((o) => o.textContent ?? '');
		expect(opts.some((o) => o.includes('1021'))).toBe(false);
		await fireEvent.blur(input);
		await waitFor(() => expect(screen.getByTestId('vat-assistant-fx-rate')).toBeTruthy());
		await fireEvent.input(screen.getByTestId('vat-assistant-fx-rate'), { target: { value: '0' } });
		expect(screen.getByText(/Cours invalide/)).toBeTruthy();
	});

	it('cours invalide : région d’alerte, champ et bouton reliés au message (revue P1, M-1)', async () => {
		mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await pick('Compte de contrepartie', '1022');
		await waitFor(() => expect((screen.getByTestId('vat-assistant-fx-rate') as HTMLInputElement).value).toBe('0.8846'));
		await fireEvent.input(montant(), { target: { value: '100' } });
		expect(insert().disabled).toBe(false);
		await fireEvent.input(screen.getByTestId('vat-assistant-fx-rate'), { target: { value: '0' } });
		const msg = screen.getByTestId('vat-assistant-fx-rate-invalid');
		expect(msg.getAttribute('role')).toBe('alert');
		expect(screen.getByTestId('vat-assistant-fx-rate').getAttribute('aria-invalid')).toBe('true');
		expect(insert().disabled).toBe(true);
		expect(insert().getAttribute('aria-describedby')?.split(' ')).toContain(msg.id);
	});

	it('aucun cours du mois (ou lecture en cours) : pas « invalide », motif « saisissez le cours » relié (revue P1, L-1)', async () => {
		let repondre!: (r: LookupResult) => void;
		const lecture = vi.fn(() => new Promise<LookupResult>((r) => (repondre = r)));
		mount({ multiCurrency: true, lookupRate: lecture });
		await ouvrir();
		await pick('Compte de charge', '4000');
		await fireEvent.input(montant(), { target: { value: '100' } });
		await pick('Compte de contrepartie', '1022');
		await waitFor(() => expect(screen.getByTestId('vat-assistant-fx-rate')).toBeTruthy());
		// Pendant la lecture : champ vide, rien d'« invalide ».
		expect(screen.queryByTestId('vat-assistant-fx-rate-invalid')).toBeNull();
		expect(screen.getByTestId('vat-assistant-fx-rate').getAttribute('aria-invalid')).toBeNull();
		repondre({ outcome: { kind: 'none' }, note: null });
		await tick();
		expect((screen.getByTestId('vat-assistant-fx-rate') as HTMLInputElement).value).toBe('');
		expect(screen.queryByTestId('vat-assistant-fx-rate-invalid')).toBeNull();
		expect(insert().disabled).toBe(true);
		const motif = screen.getByTestId('vat-assistant-reason');
		expect(motif.textContent).toBe('Saisissez le cours de la devise.');
		expect(insert().getAttribute('aria-describedby')?.split(' ')).toContain(motif.id);
		await fireEvent.input(screen.getByTestId('vat-assistant-fx-rate'), { target: { value: '0.9' } });
		expect(insert().disabled).toBe(false);
	});

	it('TVA facturée en devise : code ISO à côté du champ (revue P1, L-2)', async () => {
		mount({ multiCurrency: true, lookupRate });
		await ouvrir();
		await pick('Compte de charge', '4000');
		expect(screen.queryByTestId('vat-assistant-invoiced-vat-currency')).toBeNull();
		await pick('Compte de contrepartie', '1022');
		expect(screen.getByTestId('vat-assistant-invoiced-vat-currency').textContent).toBe('USD');
	});
});

// Story 89-8 (#1938, L-1), reportée de l'ancien assistant d'achat à la fusion de la v0.25.0 :
// la liste des comptes en échec grise « Insérer les lignes », même avec une saisie complète,
// et « Réessayer » relaie au formulaire (`onRetryAccounts`).
describe('liste des comptes en échec (89-8, reportée à la fusion de la v0.25.0)', () => {
	it('insertion refusée tant que la liste manque, même saisie complète', async () => {
		const { onApply, rerender } = mount();
		await achat();
		// Témoin : tout est saisi, la liste est chargée, l'insertion est permise.
		await waitFor(() => expect(insert().disabled).toBe(false));

		// La liste se relit puis échoue : l'insertion est refusée.
		await rerender({ accounts: [], accountsLoadError: true });
		expect(insert().disabled).toBe(true);
		await fireEvent.click(insert());
		await tick();
		expect(postMock).not.toHaveBeenCalled();
		expect(onApply).not.toHaveBeenCalled();
	});

	it('« Réessayer » des deux champs de compte relaie au formulaire', async () => {
		const onRetryAccounts = vi.fn();
		mount({ accounts: [], accountsLoadError: true, onRetryAccounts });
		await ouvrir();
		const boutons = screen.getAllByTestId('account-retry');
		expect(boutons).toHaveLength(2);
		await fireEvent.click(boutons[0]);
		await fireEvent.click(boutons[1]);
		expect(onRetryAccounts).toHaveBeenCalledTimes(2);
	});
});
