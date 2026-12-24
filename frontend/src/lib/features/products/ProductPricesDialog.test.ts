// Story 70-1b-1 (AC-7 à AC-10) — le dialogue « Prix » d'un article.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { ProductPriceEntry, ProductResponse } from './products.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));

const notifyErrorMock = vi.fn();
const notifySuccessMock = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: (...a: unknown[]) => notifySuccessMock(...a)
}));

const getProductMock = vi.fn();
const listPricesMock = vi.fn();
const addPriceMock = vi.fn();
const removePriceMock = vi.fn();
vi.mock('./products.api', () => ({
	getProduct: (...a: unknown[]) => getProductMock(...a),
	listProductPrices: (...a: unknown[]) => listPricesMock(...a),
	addProductPrice: (...a: unknown[]) => addPriceMock(...a),
	removeProductPrice: (...a: unknown[]) => removePriceMock(...a)
}));

import ProductPricesDialog from './ProductPricesDialog.svelte';

const TODAY = '2026-12-10';

function article(partial: Partial<ProductResponse> = {}): ProductResponse {
	return {
		id: 7,
		companyId: 1,
		name: 'Loyer, objet A',
		description: null,
		unitPrice: '1000.0000',
		vatRate: '0.00',
		defaultRevenueAccountId: null,
		productType: 'rent',
		priceDate: TODAY,
		vatCodeId: null,
		priceType: 'net',
		active: true,
		version: 4,
		createdAt: '',
		updatedAt: '',
		...partial
	};
}

const e = (id: number, validFrom: string, unitPrice = '1000.0000'): ProductPriceEntry => ({
	id,
	validFrom,
	unitPrice
});

const HISTORIQUE = [e(1, '2026-01-01', '900.0000'), e(2, '2026-06-01', '1000.0000')];

async function settle() {
	await new Promise((r) => setTimeout(r, 30));
}

function login(role: 'Admin' | 'Comptable' | 'Consultation') {
	authState.clearSession();
	authState.login({ userId: '1', username: 'u', role, expiresIn: 900 });
}

const q = (sel: string) => document.querySelector<HTMLElement>(sel);
const tid = (id: string) => q(`[data-testid="${id}"]`);
const btn = (id: string) => q(`[data-testid="${id}"]`) as HTMLButtonElement | null;
const champDate = () => q('#price-valid-from') as HTMLInputElement;
const champMontant = () => q('#price-amount') as HTMLInputElement;

async function ouvrir(role: 'Admin' | 'Comptable' | 'Consultation' = 'Admin', props = {}) {
	login(role);
	const onChanged = vi.fn();
	const onArchived = vi.fn();
	render(ProductPricesDialog, {
		open: true,
		productId: 7,
		productName: 'Loyer, objet A',
		onChanged,
		onArchived,
		...props
	});
	await settle();
	return { onChanged, onArchived };
}

// `DateInput` (98-6) lit le texte à la sortie du champ : on tape, puis on quitte le champ.
async function taperDate(v: string) {
	await fireEvent.input(champDate(), { target: { value: v } });
	await fireEvent.blur(champDate());
	await settle();
}
async function taperMontant(v: string) {
	await fireEvent.input(champMontant(), { target: { value: v } });
	await settle();
}

beforeEach(() => {
	vi.clearAllMocks();
	getProductMock.mockResolvedValue(article());
	listPricesMock.mockResolvedValue(HISTORIQUE);
});
afterEach(() => {
	cleanup();
	authState.clearSession();
});

describe('dialogue Prix — lecture (AC-7)', () => {
	it("la marque « En vigueur » est sur l'entrée en vigueur à la priceDate du serveur", async () => {
		await ouvrir();
		const marques = document.querySelectorAll('[data-testid="price-in-force"]');
		expect(marques.length).toBe(1);
		expect(marques[0].closest('tr')?.getAttribute('data-price-id')).toBe('2');
	});

	it('toutes les entrées futures : la marque est sur la plus ancienne', async () => {
		listPricesMock.mockResolvedValue([e(3, '2027-06-01'), e(2, '2027-01-01')]);
		await ouvrir();
		const marque = tid('price-in-force');
		expect(marque?.closest('tr')?.getAttribute('data-price-id')).toBe('2');
	});

	it('« Prochain prix annoncé » : le plus proche de deux prix futurs, aucune ligne sans prix futur', async () => {
		listPricesMock.mockResolvedValue([
			e(1, '2026-01-01'),
			e(3, '2028-01-01', '1300.0000'),
			e(2, '2027-01-01', '1100.0000')
		]);
		await ouvrir();
		expect(tid('price-next')?.textContent).toContain('1’100.00');
		expect(tid('price-next')?.textContent).toContain('01.01.2027');
		cleanup();
		listPricesMock.mockResolvedValue(HISTORIQUE);
		await ouvrir();
		expect(tid('price-next')).toBeNull();
	});

	it('Consultation : ni Ajouter ni Retirer, le tableau reste lisible', async () => {
		await ouvrir('Consultation');
		expect(tid('price-row')).not.toBeNull();
		expect(champDate()).toBeNull();
		expect(btn('price-add-submit')).toBeNull();
		expect(btn('price-remove')).toBeNull();
	});

	it('Comptable : Ajouter présent, Retirer absent', async () => {
		await ouvrir('Comptable');
		expect(btn('price-add-submit')).not.toBeNull();
		expect(btn('price-remove')).toBeNull();
	});

	it('Administrateur : Ajouter et Retirer présents', async () => {
		await ouvrir('Admin');
		expect(btn('price-add-submit')).not.toBeNull();
		expect(btn('price-remove')).not.toBeNull();
	});

	it("getProduct ou listProductPrices rejeté : message, ni Ajouter ni Retirer", async () => {
		getProductMock.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
		await ouvrir('Admin');
		expect(tid('price-load-error')).not.toBeNull();
		expect(btn('price-add-submit')).toBeNull();
		expect(btn('price-remove')).toBeNull();
		cleanup();
		getProductMock.mockResolvedValue(article());
		listPricesMock.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
		await ouvrir('Admin');
		expect(tid('price-load-error')).not.toBeNull();
		expect(btn('price-add-submit')).toBeNull();
	});
});

describe('dialogue Prix — ajout (AC-8)', () => {
	it('la date proposée est la priceDate lue (jamais l’horloge)', async () => {
		getProductMock.mockResolvedValue(article({ priceDate: '2031-03-05' }));
		await ouvrir();
		expect(champDate().value).toBe('05.03.2031');
	});

	it('date vide ou incomplète (0202) : Ajouter inactif, motif sous le champ, aucun appel', async () => {
		await ouvrir();
		await taperMontant('1200');
		await taperDate('0202-01-01');
		expect(btn('price-add-submit')!.disabled).toBe(true);
		expect(tid('price-date-error')).not.toBeNull();
		await taperDate('');
		expect(btn('price-add-submit')!.disabled).toBe(true);
		expect(addPriceMock).not.toHaveBeenCalled();
	});

	it('montant ambigu, illisible, à cinq décimales ou négatif : Ajouter inactif avec son message', async () => {
		await ouvrir();
		await taperDate('2027-01-01');
		await taperMontant('1.250');
		expect(btn('price-add-submit')!.disabled).toBe(true);
		expect(tid('price-amount-error')?.textContent).toContain('Montant ambigu');
		for (const v of ['abc', '1.12345', '-5']) {
			await taperMontant(v);
			expect(btn('price-add-submit')!.disabled).toBe(true);
			expect(tid('price-amount-error')).not.toBeNull();
		}
		expect(addPriceMock).not.toHaveBeenCalled();
	});

	it("« 1'250 » et « 1250,50 » partent normalisés", async () => {
		addPriceMock.mockResolvedValue(article({ version: 5 }));
		await ouvrir();
		await taperDate('2027-01-01');
		await taperMontant("1'250");
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenLastCalledWith(7, {
			validFrom: '2027-01-01',
			unitPrice: '1250',
			version: 4
		});
		await taperDate('2027-02-01');
		await taperMontant('1250,50');
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenLastCalledWith(7, {
			validFrom: '2027-02-01',
			unitPrice: '1250.50',
			version: 5
		});
	});

	it('comptable, date antérieure à la priceDate : inactif avec le motif, aucun appel', async () => {
		await ouvrir('Comptable');
		await taperDate('2026-12-09');
		await taperMontant('1200');
		expect(btn('price-add-submit')!.disabled).toBe(true);
		expect(tid('price-date-error')?.textContent).toContain('Seul un administrateur');
		expect(addPriceMock).not.toHaveBeenCalled();
	});

	it('administrateur, date passée : appelé', async () => {
		addPriceMock.mockResolvedValue(article({ version: 5 }));
		await ouvrir('Admin');
		await taperDate('2026-12-09');
		await taperMontant('1200');
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenCalledTimes(1);
	});

	it("double clic : un seul addProductPrice ; après l'ajout, l'article rendu remplace l'article tenu", async () => {
		let resolve: (a: ProductResponse) => void = () => {};
		addPriceMock.mockReturnValue(new Promise<ProductResponse>((r) => (resolve = r)));
		const { onChanged } = await ouvrir('Admin');
		await taperDate('2027-01-01');
		await taperMontant('1200');
		const b = btn('price-add-submit')!;
		await fireEvent.click(b);
		await fireEvent.click(b);
		expect(addPriceMock).toHaveBeenCalledTimes(1);
		const rendu = article({ version: 9, unitPrice: '1000.0000' });
		listPricesMock.mockResolvedValue([...HISTORIQUE, e(5, '2027-01-01', '1200.0000')]);
		resolve(rendu);
		await settle();
		expect(onChanged).toHaveBeenCalledWith(rendu);
		expect(listPricesMock).toHaveBeenCalledTimes(2);
		expect(champMontant().value).toBe('');
		expect(notifySuccessMock).toHaveBeenCalled();
		// la version suivante est celle de l'article rendu
		addPriceMock.mockResolvedValue(article({ version: 10 }));
		await taperDate('2027-03-01');
		await taperMontant('1300');
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenLastCalledWith(7, expect.objectContaining({ version: 9 }));
	});
});

describe('dialogue Prix — retrait (AC-9)', () => {
	it('Retirer est désactivé sur la dernière entrée, son motif relié par aria-describedby', async () => {
		listPricesMock.mockResolvedValue([e(1, '2026-01-01')]);
		await ouvrir('Admin');
		const b = btn('price-remove')!;
		expect(b.disabled).toBe(true);
		const id = b.getAttribute('aria-describedby');
		expect(id).toBeTruthy();
		expect(document.getElementById(id!)?.textContent?.length).toBeGreaterThan(5);
	});

	it('Retirer ouvre le panneau qui nomme l’entrée ; Annuler n’appelle rien ; confirmer appelle une fois', async () => {
		removePriceMock.mockResolvedValue(article({ version: 5, unitPrice: '900.0000' }));
		const { onChanged } = await ouvrir('Admin');
		const retirerEnVigueur = document.querySelector<HTMLButtonElement>(
			'tr[data-price-id="2"] [data-testid="price-remove"]'
		)!;
		await fireEvent.click(retirerEnVigueur);
		const panneau = tid('price-remove-panel')!;
		expect(panneau.textContent).toContain('1’000.00');
		expect(panneau.textContent).toContain('01.06.2026');
		await fireEvent.click(btn('price-remove-cancel')!);
		expect(removePriceMock).not.toHaveBeenCalled();
		expect(tid('price-remove-panel')).toBeNull();
		await fireEvent.click(retirerEnVigueur);
		await fireEvent.click(btn('price-remove-confirm')!);
		await settle();
		expect(removePriceMock).toHaveBeenCalledTimes(1);
		expect(removePriceMock).toHaveBeenCalledWith(7, 2, 4);
		expect(onChanged).toHaveBeenCalled();
		expect(tid('price-remove-panel')).toBeNull();
	});

	it('pendant l’envoi : boutons inactifs, croix absente, Fermer inactif, Échap sans effet', async () => {
		let resolve: (a: ProductResponse) => void = () => {};
		removePriceMock.mockReturnValue(new Promise<ProductResponse>((r) => (resolve = r)));
		await ouvrir('Admin');
		await fireEvent.click(
			document.querySelector<HTMLButtonElement>('tr[data-price-id="2"] [data-testid="price-remove"]')!
		);
		await fireEvent.click(btn('price-remove-confirm')!);
		await settle();
		expect(btn('price-add-submit')!.disabled).toBe(true);
		expect(btn('price-remove-confirm')!.disabled).toBe(true);
		for (const b of document.querySelectorAll<HTMLButtonElement>('[data-testid="price-remove"]'))
			expect(b.disabled).toBe(true);
		expect(btn('price-close')!.disabled).toBe(true);
		expect(q('[data-slot="dialog-close"]')).toBeNull();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		expect(tid('product-prices-dialog')).not.toBeNull();
		resolve(article({ version: 5 }));
		await settle();
		expect(btn('price-close')!.disabled).toBe(false);
		expect(q('[data-slot="dialog-close"]')).not.toBeNull();
	});
});

describe('dialogue Prix — clic extérieur (AC-9)', () => {
	const clicDehors = async () => {
		const fond = document.querySelector('[data-slot="dialog-overlay"]') ?? document.body;
		await new Promise((r) => setTimeout(r, 20));
		await fireEvent.pointerDown(fond, { button: 0, pointerType: 'mouse', clientX: 400, clientY: 400 });
		await fireEvent.pointerUp(fond, { button: 0, pointerType: 'mouse', clientX: 400, clientY: 400 });
		await new Promise((r) => setTimeout(r, 30));
	};

	it('sans envoi, le clic extérieur ferme (sonde positive) ; pendant une écriture, le dialogue reste ouvert', async () => {
		await ouvrir('Admin');
		await clicDehors();
		expect(tid('product-prices-dialog')).toBeNull();
		cleanup();

		let resolve: (a: ProductResponse) => void = () => {};
		removePriceMock.mockReturnValue(new Promise<ProductResponse>((r) => (resolve = r)));
		await ouvrir('Admin');
		await fireEvent.click(
			document.querySelector<HTMLButtonElement>('tr[data-price-id="2"] [data-testid="price-remove"]')!
		);
		await fireEvent.click(btn('price-remove-confirm')!);
		await settle();
		await clicDehors();
		expect(tid('product-prices-dialog')).not.toBeNull();
		resolve(article({ version: 5 }));
		await settle();
	});
});

describe('dialogue Prix — refus et échecs (AC-10)', () => {
	async function ajouterValide(role: 'Admin' | 'Comptable' = 'Admin') {
		const r = await ouvrir(role);
		await taperDate('2027-01-01');
		await taperMontant('1200');
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		return r;
	}
	// Un « thenable » paresseux : une promesse rejetée créée d'avance serait signalée non gérée.
	const refus = (code: string, status: number, message = `msg ${code}`) =>
		({ then: (_ok: unknown, ko: (e: unknown) => void) => ko({ code, message, status }) }) as unknown as Promise<never>;

	it('PRODUCT_PRICE_DATE_TAKEN : message du serveur sous la date, saisie gardée, aucun getProduct de plus', async () => {
		addPriceMock.mockReturnValue(refus('PRODUCT_PRICE_DATE_TAKEN', 409));
		await ajouterValide();
		expect(tid('price-date-error')?.textContent).toContain('msg PRODUCT_PRICE_DATE_TAKEN');
		expect(champDate().value).toBe('01.01.2027');
		expect(champMontant().value).toBe('1200');
		expect(getProductMock).toHaveBeenCalledTimes(1);
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('PRODUCT_PRICE_PAST_FORBIDDEN : message du serveur sous la date, saisie gardée', async () => {
		addPriceMock.mockReturnValue(refus('PRODUCT_PRICE_PAST_FORBIDDEN', 403));
		await ajouterValide();
		expect(tid('price-date-error')?.textContent).toContain('msg PRODUCT_PRICE_PAST_FORBIDDEN');
		expect(champMontant().value).toBe('1200');
	});

	it('refus de date : le message du serveur disparaît dès que la date change (aria-invalid suit)', async () => {
		addPriceMock.mockReturnValue(refus('PRODUCT_PRICE_DATE_TAKEN', 409));
		await ajouterValide();
		expect(tid('price-date-error')?.textContent).toContain('msg PRODUCT_PRICE_DATE_TAKEN');
		expect(champDate().getAttribute('aria-invalid')).toBe('true');
		await taperDate('2027-02-01');
		expect(tid('price-date-error')).toBeNull();
		expect(champDate().getAttribute('aria-invalid')).toBe('false');
	});

	it('refus de montant : le message du serveur cède au refus local du montant retapé (1.250)', async () => {
		addPriceMock.mockReturnValue(refus('VALIDATION_ERROR', 400, 'hors bornes'));
		await ajouterValide();
		expect(tid('price-amount-error')?.textContent).toContain('hors bornes');
		await taperMontant('1.250');
		expect(tid('price-amount-error')?.textContent).not.toContain('hors bornes');
		expect(tid('price-amount-error')?.textContent ?? '').not.toBe('');
		await taperMontant('1200');
		expect(tid('price-amount-error')).toBeNull();
		expect(champMontant().getAttribute('aria-invalid')).toBe('false');
	});

	it('400 VALIDATION_ERROR : sous le montant, focus sur le champ, saisie gardée', async () => {
		addPriceMock.mockReturnValue(refus('VALIDATION_ERROR', 400, 'hors bornes'));
		await ajouterValide();
		expect(tid('price-amount-error')?.textContent).toContain('hors bornes');
		expect(document.activeElement).toBe(champMontant());
	});

	it('PRODUCT_PRICE_LAST_ENTRY (défensif) : message, historique relu', async () => {
		removePriceMock.mockReturnValue(refus('PRODUCT_PRICE_LAST_ENTRY', 409, 'dernière'));
		await ouvrir('Admin');
		await fireEvent.click(
			document.querySelector<HTMLButtonElement>('tr[data-price-id="2"] [data-testid="price-remove"]')!
		);
		await fireEvent.click(btn('price-remove-confirm')!);
		await settle();
		expect(tid('price-error')?.textContent).toContain('dernière');
		expect(listPricesMock).toHaveBeenCalledTimes(2);
	});

	it("409 d'un ajout : dialogue ouvert, aucun succès, date et montant remplacés, historique relu, version relue", async () => {
		addPriceMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT', 409));
		getProductMock.mockResolvedValueOnce(article()).mockResolvedValue(
			article({ version: 8, priceDate: '2026-12-11' })
		);
		await ajouterValide();
		expect(tid('product-prices-dialog')).not.toBeNull();
		expect(notifySuccessMock).not.toHaveBeenCalled();
		expect(champDate().value).toBe('11.12.2026');
		expect(champMontant().value).toBe('');
		expect(listPricesMock).toHaveBeenCalledTimes(2);
		expect(tid('price-status')?.textContent).toContain('modifié entre-temps');
		expect(tid('price-status')?.textContent).toContain('ajout');
		addPriceMock.mockResolvedValue(article({ version: 9 }));
		await taperDate('2027-03-01');
		await taperMontant('1300');
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenLastCalledWith(7, expect.objectContaining({ version: 8 }));
	});

	it("409 d'un retrait : le panneau se ferme, l'entrée n'est pas retirée de la liste sans relecture", async () => {
		removePriceMock.mockReturnValue(refus('OPTIMISTIC_LOCK_CONFLICT', 409));
		await ouvrir('Admin');
		await fireEvent.click(
			document.querySelector<HTMLButtonElement>('tr[data-price-id="2"] [data-testid="price-remove"]')!
		);
		await fireEvent.click(btn('price-remove-confirm')!);
		await settle();
		expect(tid('price-remove-panel')).toBeNull();
		expect(document.querySelectorAll('[data-testid="price-row"]').length).toBe(2);
		expect(tid('price-status')?.textContent).toContain('retrait');
		expect(notifySuccessMock).not.toHaveBeenCalled();
	});

	// Rouge par MU32 : la relecture, quand elle réussit, ferme déjà le panneau ; c'est le cas où elle
	// échoue qui prouve que le 409 le ferme lui-même.
	it("409 d'un retrait, relecture en échec : le panneau de confirmation se ferme quand même", async () => {
		removePriceMock.mockReturnValue(refus('OPTIMISTIC_LOCK_CONFLICT', 409));
		await ouvrir('Admin');
		await fireEvent.click(
			document.querySelector<HTMLButtonElement>('tr[data-price-id="2"] [data-testid="price-remove"]')!
		);
		getProductMock.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
		await fireEvent.click(btn('price-remove-confirm')!);
		await settle();
		expect(tid('price-remove-panel')).toBeNull();
		expect(tid('price-error')?.textContent).toContain('réessayez');
	});

	it('409 puis relecture en échec : rien n’est remplacé, version inchangée', async () => {
		addPriceMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT', 409));
		getProductMock
			.mockResolvedValueOnce(article())
			.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
		await ajouterValide();
		expect(champDate().value).toBe('01.01.2027');
		expect(tid('price-error')?.textContent).toContain('réessayez');
		addPriceMock.mockResolvedValue(article({ version: 9 }));
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenLastCalledWith(7, expect.objectContaining({ version: 4 }));
	});

	it('409 puis relecture qui révèle l’article archivé : message « archivé » (non « modifié »), onArchived appelé', async () => {
		addPriceMock.mockReturnValue(refus('OPTIMISTIC_LOCK_CONFLICT', 409));
		getProductMock.mockResolvedValueOnce(article()).mockResolvedValue(article({ active: false, version: 6 }));
		const { onArchived } = await ajouterValide();
		expect(tid('price-error')?.textContent).toContain('archivé');
		expect(tid('price-status')?.textContent ?? '').not.toContain('modifié');
		expect(btn('price-add-submit')!.disabled).toBe(true);
		expect(onArchived).toHaveBeenCalledTimes(1);
	});

	it('article lu archivé à l’ouverture : onArchived appelé', async () => {
		getProductMock.mockResolvedValue(article({ active: false }));
		const { onArchived } = await ouvrir('Admin');
		expect(tid('price-error')?.textContent).toContain('archivé');
		expect(onArchived).toHaveBeenCalledTimes(1);
	});

	it('ILLEGAL_STATE_TRANSITION : message, boutons neutralisés, onArchived appelé', async () => {
		addPriceMock.mockReturnValue(refus('ILLEGAL_STATE_TRANSITION', 409));
		const { onArchived } = await ajouterValide();
		expect(tid('price-error')?.textContent).toContain('archivé');
		expect(btn('price-add-submit')!.disabled).toBe(true);
		for (const b of document.querySelectorAll<HTMLButtonElement>('[data-testid="price-remove"]'))
			expect(b.disabled).toBe(true);
		expect(onArchived).toHaveBeenCalledTimes(1);
	});

	it('UNKNOWN_ERROR et 404 : message dans la section, saisie gardée, historique relu, ni fermeture ni succès', async () => {
		for (const [code, status] of [
			['UNKNOWN_ERROR', 422],
			['NOT_FOUND', 404]
		] as const) {
			cleanup();
			vi.clearAllMocks();
			getProductMock.mockResolvedValue(article());
			listPricesMock.mockResolvedValue(HISTORIQUE);
			addPriceMock.mockReturnValue(refus(code, status, `boom ${code}`));
			await ajouterValide();
			expect(tid('price-error')?.textContent).toContain(`boom ${code}`);
			expect(champMontant().value).toBe('1200');
			expect(listPricesMock).toHaveBeenCalledTimes(2);
			expect(tid('product-prices-dialog')).not.toBeNull();
			expect(notifySuccessMock).not.toHaveBeenCalled();
			expect(notifyErrorMock).not.toHaveBeenCalled();
		}
	});

	it('jeton : la réponse du premier article, arrivée après la réouverture sur le second, est ignorée', async () => {
		login('Admin');
		let r1: (a: ProductResponse) => void = () => {};
		getProductMock.mockImplementationOnce(() => new Promise<ProductResponse>((r) => (r1 = r)));
		listPricesMock.mockResolvedValueOnce(HISTORIQUE);
		const { rerender } = render(ProductPricesDialog, {
			open: true,
			productId: 1,
			productName: 'A',
			onChanged: vi.fn(),
			onArchived: vi.fn()
		});
		await settle();
		await rerender({ open: false, productId: 1 });
		getProductMock.mockResolvedValue(article({ id: 2, name: 'B', version: 11 }));
		listPricesMock.mockResolvedValue([e(9, '2026-02-01')]);
		await rerender({ open: true, productId: 2, productName: 'B' });
		await settle();
		r1(article({ id: 1, name: 'A', version: 3 }));
		await settle();
		expect(document.querySelectorAll('[data-testid="price-row"]').length).toBe(1);
		addPriceMock.mockResolvedValue(article({ id: 2 }));
		await taperDate('2027-01-01');
		await taperMontant('1200');
		await fireEvent.click(btn('price-add-submit')!);
		await settle();
		expect(addPriceMock).toHaveBeenCalledWith(2, expect.objectContaining({ version: 11 }));
	});
});
