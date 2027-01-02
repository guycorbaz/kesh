// Story 16-2b (#144) — fiche produit : chargement du plan comptable.
//
// ⚠️ CE FICHIER EXISTE POUR UNE SEULE ASSERTION, ET ELLE EST LA RAISON D'ÊTRE
// D'AC-B2 : `expect(fetchAccountsMock).toHaveBeenCalledWith(true)`.
//
// Pourquoi une assertion dédiée, alors qu'un test fonctionnel « le libellé du
// compte archivé reste affiché » semble couvrir la même chose : 16-1b l'a
// **mesuré**. Le mock de `fetchAccounts` rend la liste complète quel que soit
// son argument, donc un test fonctionnel reste **vert** sous la mutation
// `fetchAccounts(true) → fetchAccounts()`. Seule l'assertion sur l'argument
// l'attrape.
//
// L'assertion homologue d'`InvoiceForm.test.ts` ne couvre PAS ce site : c'est
// un appel **distinct**, dans un autre composant, et la story le dit — « déjà
// en place et non touché par cette story ». La passe 1 de `bmad-code-review` a
// constaté qu'aucun fichier de test n'existait pour cette page, alors que T-B2
// et T-B4 étaient cochées ; c'est ce fichier qui les rend vraies.
//
// Pattern projet : mocks hoistés AVANT l'import du composant, render via
// `@testing-library/svelte` (Svelte 5).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';
import Big from 'big.js';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { ProductResponse } from '$lib/features/products/products.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2110) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/products') } }));

// Story 48-10 (M10) : le mock interpole `{ $max }`, comme celui de
// `journal-entries-list-page.test.ts` — sans quoi un nombre de décimales faux resterait invisible.
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

const notifyErrorMock = vi.fn();
const notifyWarningMock = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...args: unknown[]) => notifyErrorMock(...args),
	notifyWarning: (...args: unknown[]) => notifyWarningMock(...args),
	notifySuccess: vi.fn(),
}));

// Story 85-4b (AC-12) — les codes de la société (chargeur daté, jour de Zurich) et l'inscription.
const listVatCodesMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (date?: string) => listVatCodesMock(date),
}));
const getVatSettingsMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatSettings: () => getVatSettingsMock(),
}));

const listProductsMock = vi.fn();
// Story 36-1 (AC4) : nommés, pour constater qu'aucun envoi ne part.
const createProductMock = vi.fn();
const updateProductMock = vi.fn();
// Story 70-1b-1 : « Modifier » relit l'article (`getProduct`), la fiche lit les types ; le
// dialogue « Prix » lit et écrit l'historique.
const getProductMock = vi.fn();
const listProductTypesMock = vi.fn();
const listProductPricesMock = vi.fn();
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: (q?: unknown) => listProductsMock(q),
	createProduct: (...a: unknown[]) => createProductMock(...a),
	updateProduct: (...a: unknown[]) => updateProductMock(...a),
	archiveProduct: vi.fn(),
	getProduct: (...a: unknown[]) => getProductMock(...a),
	listProductTypes: () => listProductTypesMock(),
	listProductPrices: (...a: unknown[]) => listProductPricesMock(...a),
	addProductPrice: vi.fn(),
	removeProductPrice: vi.fn(),
}));

// Story 85-4b (revue P1, L5) — le type de prix des articles neufs, lu aux réglages, et le type
// passé au choix de ce qui part (l'implémentation réelle, épiée).
const getInvoiceSettingsMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
}));
const typeDePrixSpy = vi.fn();
vi.mock('$lib/features/products/price-type', async (importOriginal) => {
	const reel = await importOriginal<typeof import('$lib/features/products/price-type')>();
	return {
		...reel,
		typeDePrixAEnvoyer: (c: Parameters<typeof reel.typeDePrixAEnvoyer>[0]) => {
			typeDePrixSpy(c);
			return reel.typeDePrixAEnvoyer(c);
		},
	};
});

const fetchAccountsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
}));

const getVatRatesMock = vi.fn();
// Story tva1-2b (#395, AC-4, AC-7) : la page des articles garde la liste PAR DÉFAUT (taux non
// échus), sans date ; l'argument est relayé pour le vérifier.
vi.mock('$lib/features/vat-rates', () => ({
	getVatRates: (date?: string) => getVatRatesMock(date),
}));

import Page from './+page.svelte';

function acc(partial: Partial<AccountResponse> & { id: number; number: string }): AccountResponse {
	return {
		companyId: 1,
		name: 'Ventes',
		accountType: 'Revenue',
		active: true,
		role: null,
		postable: true,
		parentId: null,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...partial,
	} as AccountResponse;
}

const TYPES = [
	{ code: 'goods', proposedVatRate: null },
	{ code: 'service', proposedVatRate: null },
	{ code: 'rent', proposedVatRate: '0' },
	{ code: 'subscription', proposedVatRate: null },
	{ code: 'membership', proposedVatRate: null },
	{ code: 'other', proposedVatRate: null },
];

const SALES = acc({ id: 3000, number: '3000', name: 'Ventes' });
const ARCHIVED = acc({ id: 3900, number: '3900', name: 'Ventes closes', active: false });

/** Laisse passer `onMount` et les `$effect` asynchrones (comptes, TVA, liste). */
async function settle() {
	await new Promise((r) => setTimeout(r, 50));
}

beforeEach(() => {
	vi.clearAllMocks();
	getVatRatesMock.mockResolvedValue([{ rate: '8.10', label: 'product-vat-normal' }]);
	fetchAccountsMock.mockResolvedValue([SALES, ARCHIVED]);
	listProductsMock.mockResolvedValue({ items: [], total: 0, limit: 20, offset: 0 });
	// Par défaut, la relecture rend l'article de la dernière liste (le même prix, la même version).
	getProductMock.mockImplementation(async (id: number) => {
		const derniere = listProductsMock.mock.results.at(-1)?.value;
		const liste = await derniere;
		const trouve = liste?.items?.find((i: ProductResponse) => i.id === id);
		if (!trouve) throw new Error(`getProduct(${id}) : article absent de la liste simulée`);
		return { productType: 'other', priceDate: '2026-12-10', ...trouve };
	});
	listProductTypesMock.mockResolvedValue(TYPES);
	listProductPricesMock.mockResolvedValue([]);
	// Par défaut : société non inscrite, aucun code — l'écran d'avant (AC-3).
	listVatCodesMock.mockResolvedValue([]);
	getVatSettingsMock.mockResolvedValue({ registrations: [] });
});

describe('fiche produit — chargement du plan comptable (Story 16-2b, AC-B2)', () => {
	it('AC-B2 : `fetchAccounts` est appelé AVEC `true` — le tueur de la mutation 2', async () => {
		render(Page);
		await settle();

		// ⚠️ NE PAS remplacer par `toHaveBeenCalled()` : c'est l'ARGUMENT qui est
		// l'objet du test. Sans le flag, un article dont le compte a été archivé
		// depuis verrait son champ paraître VIDE — et D-B2 garantit qu'aucun
		// marqueur ne viendrait le nuancer sur cette fiche.
		expect(fetchAccountsMock).toHaveBeenCalledWith(true);
	});

	it("un échec de chargement du plan comptable est SIGNALÉ, pas avalé", async () => {
		fetchAccountsMock.mockRejectedValue(new Error('réseau'));
		render(Page);
		await settle();

		// Sans cette notification, l'utilisateur trouverait un champ de compte
		// en lecture seule sans explication. (Story 89-8 : il n'est plus invité à
		// saisir un identifiant, l'avis dit que l'enregistrement est suspendu.)
		expect(notifyErrorMock).toHaveBeenCalled();
	});

	it("le chargement nominal ne notifie AUCUNE erreur", async () => {
		render(Page);
		await settle();

		// Contre-épreuve : sans elle, une notification posée inconditionnellement
		// ferait passer le test précédent sans rien mesurer.
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});
});

// Story 36-1 (#1095, AC4) — Entrée dans le compte de produit du dialogue
// d'article. jsdom n'implémente pas la soumission implicite : elle est rejouée
// comme le navigateur (soumission si l'événement n'a pas été empêché).
describe('fiche produit — Entrée dans le compte de produit (Story 36-1)', () => {
	const ARTICLE: ProductResponse = {
		id: 41,
		companyId: 1,
		name: 'Conseil',
		description: null,
		unitPrice: '150.0000',
		vatRate: '8.10',
		defaultRevenueAccountId: SALES.id,
		productType: 'other',
		priceDate: '2026-12-10',
		vatCodeId: null,
		priceType: 'net',
		active: true,
		version: 1,
		createdAt: '',
		updatedAt: '',
	};

	it('texte sans correspondance, Entrée : rien ne part, le dialogue reste ouvert sur la saisie', async () => {
		listProductsMock.mockResolvedValue({ items: [ARTICLE], total: 1, limit: 20, offset: 0 });
		updateProductMock.mockResolvedValue(ARTICLE);
		const { getByLabelText } = render(Page);
		await settle();

		await fireEvent.click(getByLabelText('Modifier'));
		await settle();
		const champ = document.querySelector<HTMLInputElement>('#form-revenue-account');
		if (!champ) throw new Error('champ #form-revenue-account introuvable : dialogue non monté');
		expect(champ.value).toBe('3000 — Ventes');

		await fireEvent.input(champ, { target: { value: 'zzz' } });
		const nonEmpechee = await fireEvent.keyDown(champ, { key: 'Enter' });
		if (nonEmpechee) champ.form!.requestSubmit();
		await settle();

		// L'envoi d'abord : c'est lui, le défaut (#1095) — l'ancien compte partait.
		expect(updateProductMock).not.toHaveBeenCalled();
		expect(createProductMock).not.toHaveBeenCalled();
		expect(nonEmpechee).toBe(false);
		expect(document.querySelector('#form-revenue-account')).not.toBeNull();
		expect(champ.value).toBe('zzz');
	});
});

// Story 48-15 (AC7) — le nom de l'article finit sur le PDF de facture (il devient
// la désignation de la ligne) : un nom collé trop long est refusé en le disant,
// non coupé en silence à 255 par un `maxlength`.
describe('fiche produit — le nom ne coupe pas un texte collé (Story 48-15)', () => {
	async function ouvrirCreation(): Promise<HTMLInputElement> {
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		);
		if (!bouton) throw new Error('bouton « Nouveau produit » introuvable');
		await fireEvent.click(bouton);
		await settle();
		// Sonde positive : le champ est TROUVÉ avant l'assertion d'absence.
		const champ = document.querySelector<HTMLInputElement>('#form-name');
		if (!champ) throw new Error('champ #form-name introuvable : dialogue non monté');
		return champ;
	}

	// Rouge par M12 (`maxlength={255}` remis).
	it('nom de l’article : aucun maxlength', async () => {
		const champ = await ouvrirCreation();
		expect(champ.tagName).toBe('INPUT');
		expect(champ.hasAttribute('maxlength')).toBe(false);
	});

	// L'écran juge lui-même la longueur du nom : le bouton se désactive, et le motif
	// s'affiche au pied du formulaire dès la frappe (`formTouched && formValidation`).
	// FILET (revue P1, A5) : non-régression du motif existant de la page ; il ne rougit sous
	// aucune mutation de la story (M24 est tuée par le test suivant).
	it('un nom de 256 caractères collé est refusé en le disant, la saisie reste, rien ne part', async () => {
		const champ = await ouvrirCreation();
		await fireEvent.input(champ, { target: { value: 'A'.repeat(256) } });
		await settle();
		expect(champ.form!.textContent).toContain('Le nom doit faire au plus 255 caractères');
		const soumettre = [...champ.form!.querySelectorAll('button')].find(
			(b) => b.getAttribute('type') === 'submit'
		);
		expect(soumettre?.disabled).toBe(true);
		expect(createProductMock).not.toHaveBeenCalled();
		expect(champ.value).toBe('A'.repeat(256));
	});

	// Revue P1 (B2, E2) — rouge sans le correctif (mutation M24) : compté en unités UTF-16, un nom
	// de 200 caractères dont 60 hors du plan de base (260 unités) était refusé ; le serveur l'accepte.
	it('le nom se compte en caractères, non en unités UTF-16 (200 caractères dont 60 hors BMP)', async () => {
		const champ = await ouvrirCreation();
		const nom = 'A'.repeat(140) + '𝔸'.repeat(60);
		expect([...nom].length).toBe(200);
		expect(nom.length).toBe(260);
		await fireEvent.input(champ, { target: { value: nom } });
		await settle();
		expect(champ.form!.textContent).not.toContain('Le nom doit faire au plus 255 caractères');
		await fireEvent.input(champ, { target: { value: 'A'.repeat(196) + '𝔸'.repeat(60) } });
		await settle();
		expect(champ.form!.textContent).toContain('Le nom doit faire au plus 255 caractères');
	});
});

// Story 48-10 (#1173 ; AC1, AC5, AC7, AC12) — le prix d'un article se lit comme le montant
// d'une écriture : « 1.250 » refusé comme ambigu, sous le champ, sans envoi ni perte de
// saisie ; « 1'250 » part `1250`. Avant la story, « 1.250 » partait et le serveur le lisait 1,25.
describe('fiche produit — prix ambigu (Story 48-10)', () => {
	const AMBIGU = 'Montant ambigu';
	// Les rendus des blocs précédents ne sont pas démontés (aucun nettoyage automatique sans
	// `globals`) : leurs dialogues ouverts porteraient eux aussi un `#form-price`.
	beforeEach(() => cleanup());

	function article(unitPrice: string): ProductResponse {
		return {
			id: 77,
			companyId: 1,
			name: 'Abonnement',
			description: null,
			unitPrice,
			vatRate: '8.10',
			defaultRevenueAccountId: null,
			productType: 'other',
			priceDate: '2026-12-10',
			vatCodeId: null,
			priceType: 'net',
			active: true,
			version: 4,
			createdAt: '',
			updatedAt: '',
		};
	}

	function prix(): HTMLInputElement {
		const champ = document.querySelector<HTMLInputElement>('#form-price');
		if (!champ) throw new Error('champ #form-price introuvable : dialogue non monté');
		return champ;
	}
	const messageSousLeChamp = () => document.querySelector('[data-testid="product-form-price-error"]');
	const piedRouge = () => document.querySelector('[data-testid="product-form-error"]');
	const soumettre = () =>
		[...prix().form!.querySelectorAll('button')].find((b) => b.getAttribute('type') === 'submit')!;

	async function ouvrirCreation(): Promise<void> {
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		);
		if (!bouton) throw new Error('bouton « Nouveau produit » introuvable');
		await fireEvent.click(bouton);
		await settle();
		const nom = document.querySelector<HTMLInputElement>('#form-name')!;
		await fireEvent.input(nom, { target: { value: 'Conseil' } });
	}

	async function taper(valeur: string): Promise<void> {
		await fireEvent.input(prix(), { target: { value: valeur } });
		await settle();
	}

	/**
	 * Soumission du formulaire, **même bouton désactivé** (`fireEvent.submit`) : scénario défensif
	 * de la fiche (D1). Revue P1 : `requestSubmit()` n'émet rien dans jsdom quand le bouton par
	 * défaut est désactivé — les tests « Entrée » sur une saisie refusée ne soumettaient donc rien.
	 */
	async function entree(): Promise<void> {
		await fireEvent.submit(prix().form!);
		await settle();
	}

	// AC1 — rouge avant le correctif : « 1.250 » partait (`unitPrice: '1.250'`).
	it('création : « 1.250 » → message ambigu sous le champ, rien ne part, saisie conservée (M1)', async () => {
		await ouvrirCreation();
		await taper('1.250');
		expect(messageSousLeChamp()?.textContent).toContain(AMBIGU);
		expect(soumettre().disabled).toBe(true);
		await entree();
		expect(createProductMock).not.toHaveBeenCalled();
		expect(updateProductMock).not.toHaveBeenCalled();
		expect(prix().value).toBe('1.250');
	});

	// AC1 — rouge avant le correctif : « 1'250 » était refusé (« Format de prix invalide »).
	it("création : « 1'250 » part `1250` (M2)", async () => {
		createProductMock.mockResolvedValue(article('1250.0000'));
		await ouvrirCreation();
		await taper("1'250");
		expect(messageSousLeChamp()).toBeNull();
		await entree();
		expect(createProductMock).toHaveBeenCalledTimes(1);
		expect(createProductMock.mock.calls[0][0]).toMatchObject({ unitPrice: '1250' });
	});

	// Story 85-4b (AC-12 ; revue P1, L5) — un article neuf reçoit le type des réglages.
	it('création : le type de prix vient des réglages de facturation (`defaultProductPriceType`)', async () => {
		getInvoiceSettingsMock.mockResolvedValue({ defaultProductPriceType: 'net' });
		createProductMock.mockResolvedValue(article('1250.0000'));
		await ouvrirCreation();
		await taper('1250');
		typeDePrixSpy.mockClear();
		await entree();
		expect(getInvoiceSettingsMock).toHaveBeenCalled();
		expect(typeDePrixSpy).toHaveBeenCalledWith('net');
		expect(createProductMock.mock.calls[0][0]).toMatchObject({ priceType: 'net' });
	});

	// AC5 — rien de juste n'est refusé ; la charge part normalisée (M14 : « 1250 » bordé de blancs).
	for (const [saisie, charge] of [
		['1.25', '1.25'],
		['1250', '1250'],
		["1'250.50", '1250.50'],
		['1’250', '1250'],
		['1,25', '1.25'],
		['0.50', '0.50'],
		[' 1250 ', '1250'],
		['1250.0000', '1250.0000'],
		['12.1250', '12.1250'],
		['0.125', '0.125'],
		['1234.125', '1234.125'],
		["1'234.125", '1234.125'],
	]) {
		it(`création : « ${saisie} » accepté sans message, part « ${charge} »`, async () => {
			createProductMock.mockResolvedValue(article('1.0000'));
			await ouvrirCreation();
			await taper(saisie);
			expect(messageSousLeChamp()).toBeNull();
			expect(prix().getAttribute('aria-invalid')).not.toBe('true');
			await entree();
			expect(createProductMock).toHaveBeenCalledTimes(1);
			expect(createProductMock.mock.calls[0][0]).toMatchObject({ unitPrice: charge });
		});
	}

	it('« abc » et « -1 » : refus sous le champ, avec leurs messages actuels, rien ne part', async () => {
		await ouvrirCreation();
		await taper('abc');
		expect(messageSousLeChamp()?.textContent).toContain('Format de prix invalide');
		await taper('-1');
		expect(messageSousLeChamp()?.textContent).toContain('Le prix doit être positif ou nul');
		await taper('1e3');
		expect(messageSousLeChamp()?.textContent).toContain('Format de prix invalide');
		await entree();
		expect(createProductMock).not.toHaveBeenCalled();
	});

	// Story 70-1b-1 (AC-4) : le prix d'un article existant ne se saisit plus à la modification
	// (le champ n'existe plus) : sa lecture se teste sur la création et sur le dialogue « Prix ».
	// Les cas « rouvert au prix … » (M3) et « prix effacé à l'édition » (M20) sont devenus sans objet.

	// AC12 — accessibilité du refus, et retour à l'état neutre après correction (M16).
	it('« 1.250 » : aria-invalid et aria-describedby nomment le message ; corrigé, ils le quittent', async () => {
		await ouvrirCreation();
		await taper('1.250');
		const msg = messageSousLeChamp()!;
		expect(msg.id).toBe('form-price-error');
		expect(prix().getAttribute('aria-invalid')).toBe('true');
		expect((prix().getAttribute('aria-describedby') ?? '').split(' ')).toContain(msg.id);
		await taper("1'250");
		expect(['false', null]).toContain(prix().getAttribute('aria-invalid'));
		expect((prix().getAttribute('aria-describedby') ?? '').split(' ')).not.toContain('form-price-error');
	});

	// AC12 (V2-3) — Entrée sur « 1.250 », puis correction : aucun message rouge périmé au pied (M19).
	it('Entrée sur « 1.250 », puis correction en « 1’250 » → aucun message rouge au pied', async () => {
		await ouvrirCreation();
		await taper('1.250');
		await entree();
		// Le message du prix n'est pas répété au pied : il est déjà sous le champ.
		expect(piedRouge()).toBeNull();
		expect(createProductMock).not.toHaveBeenCalled();
		await taper("1'250");
		expect(piedRouge()).toBeNull();
		expect(prix().form!.textContent).not.toContain(AMBIGU);
	});

	// Revue P1 (B1) — prix vide + Entrée, puis prix saisi : « Le prix est obligatoire » ne reste pas
	// en rouge au pied sous un prix rempli.
	it('prix vide + Entrée, puis « 12.50 » → plus de message rouge au pied (M24)', async () => {
		await ouvrirCreation();
		await entree();
		expect(piedRouge()?.textContent).toContain('Le prix est obligatoire');
		await taper('12.50');
		expect(piedRouge()).toBeNull();
	});

	// Revue P1 (E1) — un refus du serveur sur le prix ne reste pas au pied après correction.
	it('refus du serveur sur le prix, puis correction du prix → plus de message rouge au pied (M24)', async () => {
		const plafond = 'Le prix unitaire doit être inférieur ou égal à 1 000 000 000';
		createProductMock.mockRejectedValue({ code: 'VALIDATION_ERROR', status: 400, message: plafond });
		await ouvrirCreation();
		await taper('2000000000');
		await entree();
		expect(piedRouge()?.textContent).toContain(plafond);
		await taper('200');
		expect(piedRouge()).toBeNull();
	});

	// Ce qui ne vient pas du prix reste : le doublon de nom refusé par le serveur.
	it('doublon de nom refusé par le serveur : une saisie du prix ne l’efface pas', async () => {
		createProductMock.mockRejectedValue({ code: 'RESOURCE_CONFLICT', status: 409, message: 'conflit' });
		await ouvrirCreation();
		await taper('12.50');
		await entree();
		expect(piedRouge()?.textContent).toContain('Un produit avec ce nom existe déjà');
		await taper('13.50');
		expect(piedRouge()?.textContent).toContain('Un produit avec ce nom existe déjà');
	});

	// Revue P1 (E2) — nom vide ET prix ambigu : le motif du nom reste au pied, le refus du prix sous
	// le champ (mutation du pied `formValidation !== priceMessage` → `!priceMessage`, M25).
	it('nom vide et « 1.250 » : motif du nom au pied, refus du prix sous le champ, bouton désactivé (M25)', async () => {
		await ouvrirCreation();
		await fireEvent.input(document.querySelector<HTMLInputElement>('#form-name')!, {
			target: { value: '' },
		});
		await taper('1.250');
		expect(prix().form!.textContent).toContain('Le nom est obligatoire');
		expect(messageSousLeChamp()?.textContent).toContain(AMBIGU);
		expect(soumettre().disabled).toBe(true);
	});
});

describe('fiche produit — taux de TVA de même valeur (revue 64-1, R1-1)', () => {
	it('deux taux actifs de même valeur : une seule option par valeur, la liste reste montée', async () => {
		getVatRatesMock.mockResolvedValue([
			{ rate: '8.10', label: 'product-vat-normal' },
			{ rate: '8.10', label: 'product-vat-custom' },
			{ rate: '2.60', label: 'product-vat-reduced' },
		]);
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		)!;
		await fireEvent.click(bouton);
		await settle();

		const select = document.querySelector<HTMLSelectElement>('#form-vat-rate')!;
		expect([...select.options].map((o) => o.value)).toEqual(['8.10', '2.60']);
	});
	it('le libellé d’une valeur partagée ne dépend pas de l’ordre : le taux libellé l’emporte (L2-1)', async () => {
		const libelle = { id: 1, category: 'normal', rate: '8.10', label: 'product-vat-normal' };
		const sans = { id: 2, category: 'custom', rate: '8.10', label: '' };
		for (const rates of [
			[sans, libelle],
			[libelle, sans],
		]) {
			getVatRatesMock.mockResolvedValue(rates);
			render(Page);
			await settle();
			const bouton = [...document.querySelectorAll('button')].find((b) =>
				/Nouveau produit/.test(b.textContent ?? '')
			)!;
			await fireEvent.click(bouton);
			await settle();
			const select = document.querySelector<HTMLSelectElement>('#form-vat-rate')!;
			// Story 85-4b (AC-18) : le gabarit `{ $rate } % — <nom>`, le taux par `formatSwissRate`.
			expect([...select.options].map((o) => o.textContent?.trim())).toEqual(['8,1 % — normal']);
			cleanup();
		}
	});
});

// Story 89-7 (#1854, P1) — un taux de TVA désactivé depuis n'est plus remplacé en silence par
// la première option active : la fiche s'ouvre avec le champ VIDE et un avis, et l'enregistrement
// exige un choix parmi les taux actifs ; la liste marque les articles actifs concernés. Avant la
// story, `openEdit` posait `vatOptions[0]` (8.10) et l'enregistrement l'écrivait.
describe('fiche produit — taux de TVA désactivé (Story 89-7, #1854)', () => {
	beforeEach(() => cleanup());

	const ACTIFS = [
		{ rate: '8.10', label: 'product-vat-normal' },
		{ rate: '2.60', label: 'product-vat-reduced' },
		{ rate: '0.00', label: 'product-vat-exempt' },
	];
	const AIDE = 'Taux suisses en vigueur depuis le 01.01.2024';

	function article(id: number, vatRate: string, active = true): ProductResponse {
		return {
			id,
			companyId: 1,
			name: `Article ${id}`,
			description: null,
			unitPrice: '100.0000',
			vatRate,
			defaultRevenueAccountId: null,
			productType: 'other',
			priceDate: '2026-12-10',
			vatCodeId: null,
			priceType: 'net',
			active,
			version: 3,
			createdAt: '',
			updatedAt: '',
		};
	}

	const select = () => {
		const s = document.querySelector<HTMLSelectElement>('#form-vat-rate');
		if (!s) throw new Error('#form-vat-rate introuvable : dialogue non monté');
		return s;
	};
	const avis = () => document.querySelector('[data-testid="product-form-vat-disabled-help"]');
	const soumettre = () =>
		[...select().form!.querySelectorAll('button')].find((b) => b.getAttribute('type') === 'submit')!;
	const annuler = () =>
		[...select().form!.querySelectorAll('button')].find((b) => /Annuler/.test(b.textContent ?? ''))!;
	const piedRouge = () => document.querySelector('[data-testid="product-form-error"]');
	const marques = () => [...document.querySelectorAll('[data-testid="product-list-vat-disabled-badge"]')];

	/** Rend la page avec ces articles, puis ouvre le premier en modification. */
	async function ouvrirEdition(items: ProductResponse[]): Promise<void> {
		listProductsMock.mockResolvedValue({ items, total: items.length, limit: 20, offset: 0 });
		const { getAllByLabelText } = render(Page);
		await settle();
		await fireEvent.click(getAllByLabelText('Modifier')[0]);
		await settle();
	}

	// AC1 — rouge sur `main` : le sélecteur montrait 8.10, sans avis (M1, M7).
	it('AC1 : article à 7.70 désactivé → champ vide, aucune option « (désactivé) », avis nommant 7.70', async () => {
		getVatRatesMock.mockResolvedValue(ACTIFS);
		await ouvrirEdition([article(1, '7.70')]);
		expect(select().value).toBe('');
		const valeurs = [...select().options].map((o) => o.value);
		expect(valeurs).toEqual(['', '8.10', '2.60', '0.00']);
		const invite = select().options[0];
		expect(invite.disabled).toBe(true);
		expect(invite.textContent?.trim()).toBe('Choisir un taux');
		expect(select().textContent).not.toMatch(/désactivé/);
		// Story 85-4b (AC-18) : le taux écrit par `formatSwissRate`, le « % » du gabarit.
		expect(avis()?.textContent).toContain(
			'Le taux de cet article (7,7 %) a été désactivé : choisissez-en un.'
		);
		expect(select().form!.textContent).not.toContain(AIDE);
		expect((select().getAttribute('aria-describedby') ?? '').split(' ')).toContain(avis()!.id);
	});

	// AC4 — rouge sur `main` : `updateProduct` recevait 8.10 (M2).
	it('AC4 : Enregistrer désactivé ; une soumission forcée n’envoie rien, focus au sélecteur, aucun message de plus', async () => {
		getVatRatesMock.mockResolvedValue(ACTIFS);
		await ouvrirEdition([article(1, '7.70')]);
		expect(soumettre().disabled).toBe(true);
		await fireEvent.submit(select().form!);
		await settle();
		expect(updateProductMock).not.toHaveBeenCalled();
		expect(document.activeElement).toBe(select());
		expect(piedRouge()).toBeNull();
		expect(avis()).not.toBeNull();
	});

	// AC2, AC4 — tue M6 (l'avis rendu sur `vatRateDisabled` seul resterait après le choix).
	it('AC2 : choisir 2.60 fait disparaître l’avis, revenir l’aide, et 2.60 part à l’enregistrement', async () => {
		getVatRatesMock.mockResolvedValue(ACTIFS);
		updateProductMock.mockResolvedValue(article(1, '2.60'));
		await ouvrirEdition([article(1, '7.70')]);
		await fireEvent.change(select(), { target: { value: '2.60' } });
		await settle();
		expect(avis()).toBeNull();
		expect(select().form!.textContent).toContain(AIDE);
		expect([...select().options].map((o) => o.value)).toEqual(['8.10', '2.60', '0.00']);
		expect(soumettre().disabled).toBe(false);
		await fireEvent.submit(select().form!);
		await settle();
		expect(updateProductMock).toHaveBeenCalledTimes(1);
		expect(updateProductMock.mock.calls[0][1]).toMatchObject({ vatRate: '2.60' });
	});

	// AC4 — aucune dépendance à un drapeau d'ouverture (M2).
	it('AC4 : rouvrir le même article après Annuler → champ vide, avis, Enregistrer désactivé', async () => {
		getVatRatesMock.mockResolvedValue(ACTIFS);
		await ouvrirEdition([article(1, '7.70')]);
		await fireEvent.click(annuler());
		await settle();
		await fireEvent.click(document.querySelector<HTMLButtonElement>('[aria-label="Modifier"]')!);
		await settle();
		expect(select().value).toBe('');
		expect(avis()).not.toBeNull();
		expect(soumettre().disabled).toBe(true);
	});

	// AC3 — tue M5 (champ vide figé à l'ouverture : les taux arrivés après ne le videraient pas).
	it('AC3 : taux résolus APRÈS l’ouverture → aucun avis avant, champ vide et avis à leur arrivée', async () => {
		let resoudre!: (v: unknown) => void;
		getVatRatesMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		await ouvrirEdition([article(1, '7.70')]);
		expect(avis()).toBeNull();
		// La valeur enregistrée reste dans le champ : pas d'invite (elle n'apparaît que pour `''`).
		expect([...select().options].map((o) => o.value)).toEqual([]);
		resoudre(ACTIFS);
		await settle();
		expect(select().value).toBe('');
		expect(avis()).not.toBeNull();
		expect(soumettre().disabled).toBe(true);
	});

	// AC3 (H1) — tue M4 : pendant le chargement et après un échec, rien n'est dérivé.
	it('AC3 : pendant le chargement puis en échec des taux → aucun avis, valeur enregistrée gardée', async () => {
		let resoudre!: (v: unknown) => void;
		getVatRatesMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		await ouvrirEdition([article(1, '7.70')]);
		expect(avis()).toBeNull();
		expect([...select().options].some((o) => o.value === '')).toBe(false);
		// Valeur enregistrée gardée : si les taux arrivent avec 7.70 actif, c'est 7.70 qui est
		// sélectionné (et non un remplacement posé pendant le chargement, tel '8.10').
		resoudre([...ACTIFS, { rate: '7.70', label: 'product-vat-normal' }]);
		await settle();
		expect(select().value).toBe('7.70');
		expect(avis()).toBeNull();
		cleanup();

		getVatRatesMock.mockRejectedValue(new Error('réseau'));
		await ouvrirEdition([article(1, '7.70')]);
		expect(avis()).toBeNull();
		expect([...select().options].some((o) => o.value === '')).toBe(false);
		// La garde existante refuse l'envoi en le disant (échec du chargement).
		await fireEvent.submit(select().form!);
		await settle();
		expect(updateProductMock).not.toHaveBeenCalled();
		expect(piedRouge()?.textContent).toContain('Impossible de charger les taux TVA');
	});

	it('article à taux actif (8.10), taux chargés → ni avis ni champ vide', async () => {
		getVatRatesMock.mockResolvedValue(ACTIFS);
		await ouvrirEdition([article(1, '8.10')]);
		expect(select().value).toBe('8.10');
		expect(avis()).toBeNull();
		expect(soumettre().disabled).toBe(false);
	});

	// Taux chargés après l'ouverture, valeur active : la valeur enregistrée est retrouvée telle quelle.
	it('article à 2.60 ouvert pendant le chargement → 2.60 sélectionné à l’arrivée des taux', async () => {
		let resoudre!: (v: unknown) => void;
		getVatRatesMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		await ouvrirEdition([article(1, '2.60')]);
		resoudre(ACTIFS);
		await settle();
		expect(select().value).toBe('2.60');
		expect(avis()).toBeNull();
	});

	// AC7 — rouge sur `main` : aucune marque (M3), et tue M4 (marque sans garde de chargement).
	it('AC7 : seule la ligne ACTIVE à 7.70 porte « Taux désactivé » ; l’archivée non', async () => {
		getVatRatesMock.mockResolvedValue(ACTIFS);
		listProductsMock.mockResolvedValue({
			items: [article(1, '8.10'), article(2, '7.70'), article(3, '2.60'), article(4, '7.70', false)],
			total: 4,
			limit: 20,
			offset: 0,
		});
		render(Page);
		await settle();
		const m = marques();
		expect(m).toHaveLength(1);
		expect(m[0].textContent?.trim()).toBe('Taux désactivé');
		expect(m[0].closest('tr')?.textContent).toContain('Article 2');
		expect(m[0].hasAttribute('title')).toBe(false);
	});

	it('AC7 : pendant le chargement et en échec des taux, aucune marque', async () => {
		const items = [article(2, '7.70')];
		listProductsMock.mockResolvedValue({ items, total: 1, limit: 20, offset: 0 });
		getVatRatesMock.mockReturnValue(new Promise(() => {}));
		render(Page);
		await settle();
		expect(document.body.textContent).toContain('Article 2');
		expect(marques()).toHaveLength(0);
		cleanup();

		getVatRatesMock.mockRejectedValue(new Error('réseau'));
		render(Page);
		await settle();
		expect(document.body.textContent).toContain('Article 2');
		expect(marques()).toHaveLength(0);
	});
});

// Story 89-8 (#1938) — le compte de produit en mode dégradé : lecture seule, « Réessayer »,
// et refus d'enregistrer tant que la liste des comptes n'est pas chargée (D1-bis, décision de
// Guy du 2026-12-06).
describe('fiche produit — liste des comptes en échec (Story 89-8, #1938)', () => {
	const champCompte = () => document.querySelector<HTMLInputElement>('#form-revenue-account')!;
	const submitBtn = () => document.querySelector<HTMLButtonElement>('[data-testid="product-form-submit"]')!;

	async function ouvrirCreationRemplie(): Promise<void> {
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		);
		if (!bouton) throw new Error('bouton « Nouveau produit » introuvable');
		await fireEvent.click(bouton);
		await settle();
		await fireEvent.input(document.querySelector<HTMLInputElement>('#form-name')!, { target: { value: 'Conseil' } });
		await fireEvent.input(document.querySelector<HTMLInputElement>('#form-price')!, { target: { value: '100' } });
		await settle();
	}

	it('AC4b/AC5 : lecture seule, avis sans identifiant, envoi refusé ; Réessayer rouvre et débloque', async () => {
		createProductMock.mockResolvedValue({ id: 1 });
		fetchAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		await ouvrirCreationRemplie();

		// L'avis ne parle plus d'identifiant ; le champ est en lecture seule, vide.
		expect(notifyErrorMock).toHaveBeenCalledTimes(1);
		expect(String(notifyErrorMock.mock.calls[0][0])).not.toMatch(/identifiant/i);
		expect(champCompte().readOnly).toBe(true);
		expect(champCompte().value).toBe('');
		expect(document.querySelector('[data-testid="account-load-failed"]')).not.toBeNull();
		// Refus : bouton désactivé, et Entrée (soumission du formulaire) n'envoie rien.
		expect(submitBtn().disabled).toBe(true);
		await fireEvent.submit(champCompte().form!);
		await settle();
		expect(createProductMock).not.toHaveBeenCalled();
		expect(document.querySelector('[data-testid="product-form-error"]')).toBeNull();
		expect(notifyErrorMock).toHaveBeenCalledTimes(1);

		// Un second échec : le champ reste en lecture seule, pas de second avis.
		fetchAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		await fireEvent.click(document.querySelector('[data-testid="account-retry"]')!);
		await settle();
		expect(champCompte().readOnly).toBe(true);
		expect(submitBtn().disabled).toBe(true);
		expect(notifyErrorMock).toHaveBeenCalledTimes(1);

		// Réessayer réussit : champ utilisable, saisie intacte, bouton actif, l'envoi part.
		await fireEvent.click(document.querySelector('[data-testid="account-retry"]')!);
		await settle();
		expect(fetchAccountsMock).toHaveBeenLastCalledWith(true);
		expect(champCompte().readOnly).toBe(false);
		expect(document.querySelector('[data-testid="account-load-failed"]')).toBeNull();
		expect(document.querySelector<HTMLInputElement>('#form-name')!.value).toBe('Conseil');
		expect(document.querySelector<HTMLInputElement>('#form-price')!.value).toBe('100');
		expect(submitBtn().disabled).toBe(false);
		await fireEvent.submit(champCompte().form!);
		await settle();
		expect(createProductMock).toHaveBeenCalledTimes(1);
	});

	it('AC5 : comptes en suspens : bouton désactivé et envoi refusé, sans message ; débloqué à l’arrivée', async () => {
		createProductMock.mockResolvedValue({ id: 1 });
		let resoudre: (v: AccountResponse[]) => void = () => {};
		fetchAccountsMock.mockReturnValueOnce(new Promise<AccountResponse[]>((r) => (resoudre = r)));
		await ouvrirCreationRemplie();
		expect(submitBtn().disabled).toBe(true);
		await fireEvent.submit(champCompte().form!);
		await settle();
		expect(createProductMock).not.toHaveBeenCalled();
		expect(document.querySelector('[data-testid="product-form-error"]')).toBeNull();
		expect(notifyErrorMock).not.toHaveBeenCalled();
		resoudre([SALES, ARCHIVED]);
		await settle();
		expect(submitBtn().disabled).toBe(false);
	});

	it('liste vide mais chargée : aucun blocage', async () => {
		fetchAccountsMock.mockResolvedValueOnce([]);
		await ouvrirCreationRemplie();
		expect(champCompte().readOnly).toBe(false);
		expect(submitBtn().disabled).toBe(false);
	});
});

// =====================================================================================
// Story 70-1b-1 (#1832, #881, #1371) — la fiche d'un article : type, prix en lecture seule,
// relecture, 409 sans fusion, proposition de TVA du loyer. Tests neufs, en fin de fichier.
// =====================================================================================
describe('fiche produit — type, prix datés, relecture (Story 70-1b-1)', () => {
	beforeEach(() => {
		cleanup();
		// Les `…Once` et les résolutions persistantes d'un test ne passent pas au suivant.
		updateProductMock.mockReset();
		createProductMock.mockReset();
	});

	function art(id: number, over: Partial<ProductResponse> = {}): ProductResponse {
		return {
			id,
			companyId: 1,
			name: `Article ${id}`,
			description: null,
			unitPrice: '100.0000',
			vatRate: '8.10',
			defaultRevenueAccountId: null,
			productType: 'other',
			priceDate: '2026-12-10',
			vatCodeId: null,
			priceType: 'net',
			active: true,
			version: 1,
			createdAt: '',
			updatedAt: '',
			...over,
		};
	}
	// Un « thenable » paresseux : une promesse rejetée créée d'avance serait signalée non gérée.
	const refus = (code: string, status = 409, message = `msg ${code}`) =>
		({ then: (_ok: unknown, ko: (e: unknown) => void) => ko({ code, message, status }) }) as unknown as Promise<never>;
	const q = <T extends HTMLElement = HTMLElement>(sel: string) => document.querySelector<T>(sel);
	const tid = (id: string) => q(`[data-testid="${id}"]`);
	const nomChamp = () => q<HTMLInputElement>('#form-name');
	const formulaire = () => nomChamp()!.form!;
	const soumettre = () => q<HTMLButtonElement>('[data-testid="product-form-submit"]')!;
	const annuler = () => q<HTMLButtonElement>('[data-testid="product-form-cancel"]')!;
	const typeSelect = () => q<HTMLSelectElement>('#form-type')!;
	const statut = () => tid('product-form-status')?.textContent ?? '';
	const pied = () => tid('product-form-error')?.textContent ?? '';

	async function chargerListe(items: ProductResponse[]) {
		listProductsMock.mockResolvedValue({ items, total: items.length, limit: 20, offset: 0 });
		render(Page);
		await settle();
	}
	async function cliquerModifier(index = 0) {
		await fireEvent.click(document.querySelectorAll<HTMLElement>('[data-testid="product-list-edit"]')[index]);
		await settle();
	}
	async function ouvrirModifier(items: ProductResponse[]) {
		await chargerListe(items);
		await cliquerModifier();
	}
	async function envoyer() {
		await fireEvent.submit(formulaire());
		await settle();
	}
	async function ouvrirCreation() {
		await fireEvent.click(
			[...document.querySelectorAll('button')].find((b) => /Nouveau produit/.test(b.textContent ?? ''))!
		);
		await settle();
	}

	describe('la liste (AC-3)', () => {
		it('colonne Type : libellé du code ; un code inconnu se lit « Autre (type non reconnu) »', async () => {
			await chargerListe([art(1, { productType: 'rent' }), art(2, { productType: 'zzz' })]);
			const cellules = [...document.querySelectorAll('[data-testid="product-list-type"]')].map(
				(c) => c.textContent?.trim()
			);
			expect(cellules).toEqual(['Loyer', 'Autre (type non reconnu)']);
		});

		it('prix d’aujourd’hui : 0.1250 reste 0.1250, 1500.0000 devient 1’500.00 ; colspan 6', async () => {
			await chargerListe([art(1, { unitPrice: '0.1250' }), art(2, { unitPrice: '1500.0000' })]);
			expect(document.body.textContent).toContain('0.1250');
			expect(document.body.textContent).toContain('1’500.00');
			expect(document.body.textContent).not.toContain('0.13');
			listProductsMock.mockResolvedValue({ items: [], total: 0, limit: 20, offset: 0 });
		});

		it('bouton « Prix » : présent pour un article actif, absent pour un archivé', async () => {
			await chargerListe([art(1), art(2, { active: false })]);
			const lignes = [...document.querySelectorAll('tbody tr')];
			expect(lignes[0].querySelector('[data-testid="product-list-prices"]')).not.toBeNull();
			expect(lignes[1].querySelector('[data-testid="product-list-prices"]')).toBeNull();
		});

		it('un seul <h1> (PageHeader)', async () => {
			await chargerListe([]);
			expect(document.querySelectorAll('h1').length).toBe(1);
		});
	});

	describe('« Modifier » relit l’article, sans champ prix (AC-4)', () => {
		it('article lu la veille : la liste dit A, le serveur dit B ; le prix lu est B et l’envoi porte B et la version relue', async () => {
			const liste = art(1, { unitPrice: '100.0000', version: 1 });
			const relu = art(1, { unitPrice: '120.0000', version: 2 });
			await chargerListe([liste]);
			getProductMock.mockResolvedValue(relu);
			await cliquerModifier();
			expect(getProductMock).toHaveBeenCalledWith(1);
			expect(tid('product-form-price-current')?.textContent).toContain('120.00');
			expect(q('#form-price')).toBeNull();
			updateProductMock.mockResolvedValue(relu);
			await envoyer();
			expect(updateProductMock).toHaveBeenCalledTimes(1);
			expect(updateProductMock.mock.calls[0][1]).toMatchObject({ unitPrice: '120.0000', version: 2 });
			expect(getProductMock).toHaveBeenCalledTimes(2);
		});

		it('création : #form-price existe encore', async () => {
			await chargerListe([]);
			await ouvrirCreation();
			expect(q('#form-price')).not.toBeNull();
		});

		it('#881 : 0.1250 se lit 0.1250, 100.0000 se lit 100.00 (lecture seule)', async () => {
			await ouvrirModifier([art(1, { unitPrice: '0.1250' })]);
			expect(tid('product-form-price-current')?.textContent).toContain('0.1250');
			cleanup();
			await ouvrirModifier([art(1, { unitPrice: '100.0000' })]);
			expect(tid('product-form-price-current')?.textContent).toContain('100.00');
			expect(tid('product-form-price-current')?.textContent).not.toContain('100.0000');
		});

		it('réponses inversées : le dialogue montre l’article 2', async () => {
			await chargerListe([art(1), art(2)]);
			const resolveurs: Record<number, (a: ProductResponse) => void> = {};
			getProductMock.mockImplementation(
				(id: number) => new Promise<ProductResponse>((r) => (resolveurs[id] = r))
			);
			const boutons = document.querySelectorAll<HTMLElement>('[data-testid="product-list-edit"]');
			await fireEvent.click(boutons[0]);
			await fireEvent.click(boutons[1]);
			resolveurs[2](art(2));
			await settle();
			resolveurs[1](art(1));
			await settle();
			expect(nomChamp()!.value).toBe('Article 2');
		});

		it('getProduct en échec : dialogue non ouvert, notifyError appelé, rien rempli depuis la liste', async () => {
			await chargerListe([art(1)]);
			getProductMock.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
			await cliquerModifier();
			expect(nomChamp()).toBeNull();
			expect(notifyErrorMock).toHaveBeenCalled();
		});

		it('article relu archivé : état « archivé », Enregistrer neutralisé', async () => {
			await chargerListe([art(1)]);
			getProductMock.mockResolvedValue(art(1, { active: false }));
			await cliquerModifier();
			expect(statut() + pied()).toContain('archivé');
			expect(soumettre().disabled).toBe(true);
		});

		it('article relu archivé à l’ouverture : la liste est rechargée', async () => {
			await chargerListe([art(1)]);
			getProductMock.mockResolvedValue(art(1, { active: false }));
			listProductsMock.mockClear();
			await cliquerModifier();
			expect(listProductsMock).toHaveBeenCalled();
		});

		it('89-7 sur l’article relu : la liste dit 8.10, le serveur 7.70 → champ vide, avis, Enregistrer inactif', async () => {
			getVatRatesMock.mockResolvedValue([
				{ rate: '8.10', label: 'product-vat-normal' },
				{ rate: '2.60', label: 'product-vat-reduced' },
			]);
			await chargerListe([art(1, { vatRate: '8.10' })]);
			getProductMock.mockResolvedValue(art(1, { vatRate: '7.70' }));
			await cliquerModifier();
			expect(q<HTMLSelectElement>('#form-vat-rate')!.value).toBe('');
			expect(tid('product-form-vat-disabled-help')).not.toBeNull();
			expect(soumettre().disabled).toBe(true);
		});

		it('89-8 sur l’article relu : plan comptable non chargé → envoi refusé', async () => {
			fetchAccountsMock.mockReturnValue(new Promise(() => {}));
			await ouvrirModifier([art(1)]);
			await envoyer();
			expect(updateProductMock).not.toHaveBeenCalled();
		});
	});

	describe('le type (AC-5)', () => {
		it('création : le code du type choisi part dans createProduct', async () => {
			createProductMock.mockResolvedValue(art(5));
			await chargerListe([]);
			await ouvrirCreation();
			await fireEvent.input(nomChamp()!, { target: { value: 'Loyer A' } });
			await fireEvent.input(q('#form-price')!, { target: { value: '1000' } });
			await fireEvent.change(typeSelect(), { target: { value: 'service' } });
			await envoyer();
			expect(createProductMock.mock.calls[0][0]).toMatchObject({ productType: 'service' });
		});

		it('modification : un code inconnu affiché « Autre (type non reconnu) » est omis du PUT tant que le sélecteur n’est pas touché', async () => {
			updateProductMock.mockResolvedValue(art(1));
			await ouvrirModifier([art(1, { productType: 'zzz' })]);
			expect(typeSelect().selectedOptions[0].textContent).toBe('Autre (type non reconnu)');
			await envoyer();
			expect(updateProductMock.mock.calls[0][1]).not.toHaveProperty('productType');
		});

		it('touché : le code choisi part ; touché puis remis sur « type non reconnu » : toujours omis', async () => {
			updateProductMock.mockResolvedValue(art(1));
			await ouvrirModifier([art(1, { productType: 'zzz' })]);
			await fireEvent.change(typeSelect(), { target: { value: 'goods' } });
			await envoyer();
			expect(updateProductMock.mock.calls[0][1]).toMatchObject({ productType: 'goods' });
			cleanup();
			updateProductMock.mockClear();
			await ouvrirModifier([art(1, { productType: 'zzz' })]);
			await fireEvent.change(typeSelect(), { target: { value: 'goods' } });
			await fireEvent.change(typeSelect(), { target: { value: 'zzz' } });
			await envoyer();
			expect(updateProductMock.mock.calls[0][1]).not.toHaveProperty('productType');
		});

		it('listProductTypes rejeté : le sélecteur se réduit au type courant et Enregistrer reste actif', async () => {
			listProductTypesMock.mockRejectedValue(new Error('réseau'));
			await ouvrirModifier([art(1, { productType: 'rent' })]);
			expect([...typeSelect().options].map((o) => o.value)).toEqual(['rent']);
			expect(soumettre().disabled).toBe(false);
		});
	});

	describe('enregistrer, 409 et prix qui change (AC-6)', () => {
		it('409 : dialogue ouvert, tous les champs reprennent la valeur relue, aucun succès, pas de « Conflit de version »', async () => {
			await chargerListe([art(1, { name: 'Ancien', version: 1 })]);
			await cliquerModifier();
			await fireEvent.input(nomChamp()!, { target: { value: 'Ma saisie' } });
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			const releve = art(1, { name: 'Par un autre', version: 3 });
			getProductMock.mockResolvedValue(releve);
			await envoyer();
			expect(nomChamp()!.value).toBe('Par un autre');
			expect(statut()).toContain('modifié entre-temps');
			expect(document.body.textContent).not.toContain('Conflit de version');
			expect(notifyErrorMock).not.toHaveBeenCalled();
			updateProductMock.mockResolvedValue(releve);
			await envoyer();
			expect(updateProductMock).toHaveBeenLastCalledWith(1, expect.objectContaining({ name: 'Par un autre', version: 3 }));
		});

		it('409 (AC-6, trois cas) : champ non touché, taux non touché, saisie retapée — description, taux, type et version relus', async () => {
			getVatRatesMock.mockResolvedValue([
				{ rate: '8.10', label: 'product-vat-normal' },
				{ rate: '2.60', label: 'product-vat-reduced' },
			]);
			await chargerListe([art(1, { name: 'Ancien', description: 'Ancienne', vatRate: '8.10', productType: 'other', version: 1 })]);
			await cliquerModifier();
			// Saisie retapée (nom), champ touché (description, type), taux touché.
			await fireEvent.input(nomChamp()!, { target: { value: 'Ma saisie' } });
			await fireEvent.input(q<HTMLTextAreaElement>('#form-description')!, { target: { value: 'Ma description' } });
			await fireEvent.change(typeSelect(), { target: { value: 'goods' } });
			await fireEvent.change(q<HTMLSelectElement>('#form-vat-rate')!, { target: { value: '2.60' } });
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			const releve = art(1, { name: 'Par un autre', description: 'Relue', vatRate: '8.10', productType: 'service', version: 3 });
			getProductMock.mockResolvedValue(releve);
			await envoyer();
			expect(nomChamp()!.value).toBe('Par un autre');
			expect(q<HTMLTextAreaElement>('#form-description')!.value).toBe('Relue');
			expect(q<HTMLSelectElement>('#form-vat-rate')!.value).toBe('8.10');
			expect(typeSelect().value).toBe('service');
			// Un champ que l'utilisateur n'a pas touché reprend aussi la valeur relue.
			updateProductMock.mockResolvedValue(releve);
			await envoyer();
			expect(updateProductMock).toHaveBeenLastCalledWith(
				1,
				expect.objectContaining({ name: 'Par un autre', description: 'Relue', vatRate: '8.10', version: 3 })
			);
		});

		it('409 : un article dont rien n’a été touché reprend sa valeur relue (champ non touché)', async () => {
			await chargerListe([art(1, { description: 'Avant', version: 1 })]);
			await cliquerModifier();
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			getProductMock.mockResolvedValue(art(1, { description: 'Après', version: 4 }));
			await envoyer();
			expect(q<HTMLTextAreaElement>('#form-description')!.value).toBe('Après');
		});

		it('409, relecture en échec : rien remplacé, message « réessayez », version inchangée', async () => {
			await ouvrirModifier([art(1, { version: 1 })]);
			await fireEvent.input(nomChamp()!, { target: { value: 'Ma saisie' } });
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			getProductMock.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
			await envoyer();
			expect(nomChamp()!.value).toBe('Ma saisie');
			expect(pied() + statut()).toContain('réessayez');
			updateProductMock.mockResolvedValue(art(1));
			getProductMock.mockResolvedValue(art(1, { version: 1 }));
			await envoyer();
			expect(updateProductMock).toHaveBeenLastCalledWith(1, expect.objectContaining({ version: 1 }));
		});

		it('409 sur l’article relu archivé : état « archivé »', async () => {
			await ouvrirModifier([art(1)]);
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			getProductMock.mockResolvedValue(art(1, { active: false }));
			await envoyer();
			expect(statut() + pied()).toContain('archivé');
		});

		it('409 sur l’article relu archivé : la liste est rechargée', async () => {
			await ouvrirModifier([art(1)]);
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			// 1re relecture (avant l'envoi) : article actif ; 2e (après le 409) : archivé.
			getProductMock.mockResolvedValueOnce(art(1)).mockResolvedValue(art(1, { active: false }));
			listProductsMock.mockClear();
			await envoyer();
			expect(updateProductMock).toHaveBeenCalledTimes(1);
			expect(statut() + pied()).toContain('archivé');
			expect(listProductsMock).toHaveBeenCalled();
		});

		it('jeton : 409 sur l’article 1, dialogue fermé puis article 2 ouvert, la relecture arrive après → l’article 2 est gardé', async () => {
			await chargerListe([art(1), art(2)]);
			await cliquerModifier(0);
			updateProductMock.mockReturnValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
			let tardive: (a: ProductResponse) => void = () => {};
			getProductMock.mockImplementationOnce(() => new Promise<ProductResponse>((r) => (tardive = r)));
			await fireEvent.submit(formulaire());
			await settle();
			await fireEvent.click(annuler());
			await settle();
			getProductMock.mockResolvedValue(art(2));
			await cliquerModifier(1);
			expect(nomChamp()!.value).toBe('Article 2');
			tardive(art(1, { name: 'Article 1 relu' }));
			await settle();
			expect(nomChamp()!.value).toBe('Article 2');
		});

		it('prix changé sous la fiche : C ≠ B à la relecture d’Enregistrer → aucun updateProduct, formulaire et version relus, message propre', async () => {
			await chargerListe([art(1, { unitPrice: '100.0000', version: 1 })]);
			await cliquerModifier();
			getProductMock.mockResolvedValue(art(1, { unitPrice: '130.0000', version: 2, name: 'Relu' }));
			await envoyer();
			expect(updateProductMock).not.toHaveBeenCalled();
			expect(tid('product-form-price-current')?.textContent).toContain('130.00');
			expect(nomChamp()!.value).toBe('Relu');
			expect(statut()).toContain('Le prix en vigueur a changé');
			expect(notifyErrorMock).not.toHaveBeenCalled();
		});

		it('relecture d’Enregistrer en échec : aucun updateProduct, « réessayez », saisie inchangée', async () => {
			await ouvrirModifier([art(1)]);
			await fireEvent.input(nomChamp()!, { target: { value: 'Ma saisie' } });
			getProductMock.mockRejectedValue({ code: 'UNKNOWN_ERROR', message: 'x', status: 500 });
			await envoyer();
			expect(updateProductMock).not.toHaveBeenCalled();
			expect(pied() + statut()).toContain('réessayez');
			expect(nomChamp()!.value).toBe('Ma saisie');
		});

		it('prix identique : un seul updateProduct, avec la version tenue', async () => {
			await ouvrirModifier([art(1, { version: 4 })]);
			updateProductMock.mockResolvedValue(art(1, { version: 5 }));
			await envoyer();
			expect(updateProductMock).toHaveBeenCalledTimes(1);
			expect(updateProductMock.mock.calls[0][1]).toMatchObject({ version: 4 });
		});

		it('PRODUCT_PRICE_TODAY_LOCKED (filet) : même traitement que le prix changé', async () => {
			await ouvrirModifier([art(1, { unitPrice: '100.0000' })]);
			updateProductMock.mockReturnValueOnce(refus('PRODUCT_PRICE_TODAY_LOCKED', 403));
			getProductMock.mockResolvedValue(art(1, { unitPrice: '140.0000', version: 2 }));
			await envoyer();
			expect(tid('product-form-price-current')?.textContent).toContain('140.00');
			expect(statut()).toContain('Le prix en vigueur a changé');
			expect(nomChamp()).not.toBeNull();
		});

		it('ILLEGAL_STATE_TRANSITION : état « archivé » et liste rechargée ; RESOURCE_CONFLICT : doublon de nom', async () => {
			await ouvrirModifier([art(1)]);
			const appelsAvant = listProductsMock.mock.calls.length;
			updateProductMock.mockReturnValueOnce(refus('ILLEGAL_STATE_TRANSITION'));
			await envoyer();
			expect(statut() + pied()).toContain('archivé');
			expect(listProductsMock.mock.calls.length).toBeGreaterThan(appelsAvant);
			cleanup();
			await ouvrirModifier([art(1)]);
			updateProductMock.mockReturnValueOnce(refus('RESOURCE_CONFLICT'));
			await envoyer();
			expect(pied()).toContain('existe déjà');
		});

		it('aucun notifyError sur un refus d’enregistrement', async () => {
			await ouvrirModifier([art(1)]);
			updateProductMock.mockReturnValueOnce(refus('VALIDATION_ERROR', 400, 'refusé'));
			await envoyer();
			expect(pied()).toContain('refusé');
			expect(notifyErrorMock).not.toHaveBeenCalled();
		});

		it('verrou de fermeture : pendant la relecture puis le PUT, Annuler inactif, croix absente, Échap sans effet', async () => {
			await ouvrirModifier([art(1)]);
			let relecture: (a: ProductResponse) => void = () => {};
			getProductMock.mockImplementationOnce(() => new Promise<ProductResponse>((r) => (relecture = r)));
			let ecriture: (a: ProductResponse) => void = () => {};
			updateProductMock.mockImplementationOnce(() => new Promise<ProductResponse>((r) => (ecriture = r)));
			await fireEvent.submit(formulaire());
			await settle();
			const verrouille = async () => {
				expect(soumettre().disabled).toBe(true);
				expect(annuler().disabled).toBe(true);
				expect(q('[data-slot="dialog-close"]')).toBeNull();
				await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
				expect(nomChamp()).not.toBeNull();
			};
			await verrouille();
			relecture(art(1));
			await settle();
			expect(updateProductMock).toHaveBeenCalledTimes(1);
			await verrouille();
			ecriture(art(1));
			await settle();
			expect(nomChamp()).toBeNull();
		});

		// Reprise de main (v0.29.0) : le formulaire vit dans le panneau de la page (85-4b, AC-19), qui
		// ne se ferme jamais par un clic extérieur ; l'ancienne sonde positive (« sans envoi il ferme »)
		// ne vaut plus, le clic dehors laisse le panneau ouvert dans les trois temps.
		it('clic extérieur : le panneau reste ouvert, sans envoi comme pendant la relecture et le PUT', async () => {
			const clicDehors = async () => {
				const fond = document.querySelector('[data-slot="dialog-overlay"]') ?? document.body;
				await new Promise((r) => setTimeout(r, 20));
				await fireEvent.pointerDown(fond, { button: 0, pointerType: 'mouse', clientX: 400, clientY: 400 });
				await fireEvent.pointerUp(fond, { button: 0, pointerType: 'mouse', clientX: 400, clientY: 400 });
				await new Promise((r) => setTimeout(r, 30));
			};
			await ouvrirModifier([art(1)]);
			await clicDehors();
			expect(nomChamp()).not.toBeNull();
			cleanup();
			await ouvrirModifier([art(1)]);
			let relecture: (a: ProductResponse) => void = () => {};
			getProductMock.mockImplementationOnce(() => new Promise<ProductResponse>((r) => (relecture = r)));
			let ecriture: (a: ProductResponse) => void = () => {};
			updateProductMock.mockImplementationOnce(() => new Promise<ProductResponse>((r) => (ecriture = r)));
			await fireEvent.submit(formulaire());
			await settle();
			await clicDehors();
			expect(nomChamp()).not.toBeNull();
			relecture(art(1));
			await settle();
			await clicDehors();
			expect(nomChamp()).not.toBeNull();
			ecriture(art(1));
			await settle();
			expect(nomChamp()).toBeNull();
		});

		it('ordre : formulaire invalide (nom vide) → aucune relecture ; relecture archivée ET prix différent → « archivé », aucun envoi', async () => {
			await ouvrirModifier([art(1)]);
			await fireEvent.input(nomChamp()!, { target: { value: '' } });
			getProductMock.mockClear();
			await envoyer();
			expect(getProductMock).not.toHaveBeenCalled();
			await fireEvent.input(nomChamp()!, { target: { value: 'Valide' } });
			getProductMock.mockResolvedValue(art(1, { active: false, unitPrice: '999.0000' }));
			await envoyer();
			expect(updateProductMock).not.toHaveBeenCalled();
			expect(statut() + pied()).toContain('archivé');
		});
	});

	describe('proposition de TVA du loyer (AC-11)', () => {
		const ZERO = [
			{ rate: '8.10', label: 'product-vat-normal' },
			{ rate: '0.00', label: 'product-vat-exempt' },
		];
		const vat = () => q<HTMLSelectElement>('#form-vat-rate')!;

		it('création : « Loyer » sans taux touché → 0 % et avis', async () => {
			getVatRatesMock.mockResolvedValue(ZERO);
			await chargerListe([]);
			await ouvrirCreation();
			await fireEvent.change(typeSelect(), { target: { value: 'rent' } });
			await settle();
			expect(vat().value).toBe('0.00');
			expect(tid('product-form-type-rent-vat')).not.toBeNull();
		});

		it('taux déjà choisi : inchangé', async () => {
			getVatRatesMock.mockResolvedValue(ZERO);
			await chargerListe([]);
			await ouvrirCreation();
			await fireEvent.change(vat(), { target: { value: '8.10' } });
			await fireEvent.change(typeSelect(), { target: { value: 'rent' } });
			await settle();
			expect(vat().value).toBe('8.10');
			expect(tid('product-form-type-rent-vat')).toBeNull();
		});

		it('aucun taux à 0 % actif : rien proposé, pas d’avis', async () => {
			getVatRatesMock.mockResolvedValue([{ rate: '8.10', label: 'product-vat-normal' }]);
			await chargerListe([]);
			await ouvrirCreation();
			await fireEvent.change(typeSelect(), { target: { value: 'rent' } });
			await settle();
			expect(vat().value).toBe('8.10');
			expect(tid('product-form-type-rent-vat')).toBeNull();
		});

		it('deux créations de suite, taux choisi à la première : la seconde propose de nouveau', async () => {
			getVatRatesMock.mockResolvedValue(ZERO);
			await chargerListe([]);
			await ouvrirCreation();
			await fireEvent.change(vat(), { target: { value: '8.10' } });
			await fireEvent.click(annuler());
			await settle();
			await ouvrirCreation();
			await fireEvent.change(typeSelect(), { target: { value: 'rent' } });
			await settle();
			expect(vat().value).toBe('0.00');
		});

		it('repasser à un autre type ne remet pas l’ancien taux', async () => {
			getVatRatesMock.mockResolvedValue(ZERO);
			await chargerListe([]);
			await ouvrirCreation();
			await fireEvent.change(typeSelect(), { target: { value: 'rent' } });
			await fireEvent.change(typeSelect(), { target: { value: 'goods' } });
			await settle();
			expect(vat().value).toBe('0.00');
		});

		it('modification : un article à 8.10 passé à « Loyer » garde 8.10, sans avis, et le PUT envoie 8.10', async () => {
			getVatRatesMock.mockResolvedValue(ZERO);
			updateProductMock.mockResolvedValue(art(1));
			await ouvrirModifier([art(1, { vatRate: '8.10' })]);
			await fireEvent.change(typeSelect(), { target: { value: 'rent' } });
			await settle();
			expect(vat().value).toBe('8.10');
			expect(tid('product-form-type-rent-vat')).toBeNull();
			await envoyer();
			expect(updateProductMock.mock.calls[0][1]).toMatchObject({ vatRate: '8.10', productType: 'rent' });
		});
	});
});

// Story tva1-2b (#395, AC-4) — la liste par défaut (taux actifs non échus), sans date ; la
// création garde le premier taux de la liste ; le refus du serveur s'affiche par son `message`.
// Fusion de la v0.25.0 : un article dont le taux n'est plus dans cette liste (échu ou
// désactivé) suit la présentation de la Story 89-7 (champ vidé, avis, enregistrement refusé,
// bloc précédent), qui remplace l'option « (hors vigueur) » de la tva1-2b.
describe('fiche produit — liste par défaut des taux (tva1-2b, #395)', () => {
	const ARTICLE: ProductResponse = {
		id: 41,
		companyId: 1,
		name: 'Conseil',
		description: null,
		unitPrice: '150.0000',
		vatRate: '8.10',
		defaultRevenueAccountId: null,
		vatCodeId: null,
		priceType: 'net',
		productType: 'other',
		priceDate: '2026-12-10',
		active: true,
		version: 1,
		createdAt: '',
		updatedAt: '',
	};
	const select = () => document.querySelector<HTMLSelectElement>('#form-vat-rate')!;
	const labels = () => [...select().options].map((o) => o.textContent?.trim());

	it('la liste par défaut, sans date', async () => {
		render(Page);
		await settle();
		expect(getVatRatesMock).toHaveBeenCalledWith(undefined);
	});

	it('création ouverte avant la fin du chargement : la liste reçue sans 8.10 donne son premier taux (revue P1, L-1)', async () => {
		let resoudre: (v: unknown) => void = () => {};
		getVatRatesMock.mockImplementation(() => new Promise((r) => (resoudre = r)));
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		)!;
		await fireEvent.click(bouton);
		await settle();
		resoudre([{ rate: '2.60', label: 'product-vat-reduced' }]);
		await settle();
		expect(select().value).toBe('2.60');
		expect(labels()).toHaveLength(1);
		expect(document.querySelector('[data-testid="product-form-error"]')).toBeNull();
	});

	it('création : le premier taux de la liste', async () => {
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		)!;
		await fireEvent.click(bouton);
		await settle();
		expect(select().value).toBe('8.10');
	});

	it('refus du serveur `VAT_RATE_NOT_VALID_AT_DATE` : son message affiché', async () => {
		const msg =
			'Taux de TVA non valable : 8,1 % (échu, désactivé ou inconnu de la société). Un article ne peut porter qu’un taux valide aujourd’hui ou plus tard ; choisissez un taux en vigueur.';
		updateProductMock.mockRejectedValue({ code: 'VAT_RATE_NOT_VALID_AT_DATE', status: 400, message: msg });
		listProductsMock.mockResolvedValue({ items: [ARTICLE], total: 1, limit: 20, offset: 0 });
		const r = render(Page);
		await settle();
		await fireEvent.click(r.getByLabelText('Modifier'));
		await settle();
		await fireEvent.submit(select().form!);
		await settle();
		expect(updateProductMock).toHaveBeenCalledTimes(1);
		expect(document.querySelector('[data-testid="product-form-error"]')?.textContent).toBe(msg);
	});
});

// Story 85-4b (AC-19, C-4b-13) — le formulaire de l'article dans un PANNEAU de la page, non dans
// une fenêtre : aucun `Dialog.Content` monté, la liste reste montée, focus au premier champ,
// *Annuler* et Échap ferment.
describe('fiche produit — panneau de la page (85-4b, AC-19)', () => {
	beforeEach(() => cleanup());

	const nouveau = () =>
		[...document.querySelectorAll('button')].find((b) => /Nouveau produit/.test(b.textContent ?? ''))!;
	const panneau = () => document.querySelector('[data-testid="product-form-panel"]');

	it('Nouveau : le panneau s’ouvre dans la page, sans fenêtre, la liste reste montée, focus au nom', async () => {
		render(Page);
		await settle();
		await fireEvent.click(nouveau());
		await settle();
		expect(panneau()).not.toBeNull();
		expect(document.querySelector('[role="dialog"]')).toBeNull();
		expect(document.querySelector('[data-dialog-content]')).toBeNull();
		expect(document.querySelector('table')).not.toBeNull();
		expect(document.activeElement?.id).toBe('form-name');
		// Le bouton d'envoi du formulaire reste `type="submit"` (gardes d'Entrée inchangées).
		expect(document.querySelector('[data-testid="product-form-submit"]')?.getAttribute('type')).toBe('submit');
	});

	it('Annuler ferme le panneau ; Échap aussi, sans rien envoyer', async () => {
		render(Page);
		await settle();
		await fireEvent.click(nouveau());
		await settle();
		const annuler = [...panneau()!.querySelectorAll('button')].find((b) => /Annuler/.test(b.textContent ?? ''))!;
		await fireEvent.click(annuler);
		await settle();
		expect(panneau()).toBeNull();
		await fireEvent.click(nouveau());
		await settle();
		await fireEvent.keyDown(document.querySelector('#form-name')!, { key: 'Escape' });
		await settle();
		expect(panneau()).toBeNull();
		expect(createProductMock).not.toHaveBeenCalled();
	});

	it('Modifier ouvre le même panneau, au titre de la modification', async () => {
		listProductsMock.mockResolvedValue({
			items: [
				{
					id: 9, companyId: 1, name: 'Conseil', description: null, unitPrice: '10.0000', vatRate: '8.10',
					defaultRevenueAccountId: null, vatCodeId: null, priceType: 'net', active: true, version: 1,
					createdAt: '', updatedAt: '',
				},
			],
			total: 1, limit: 20, offset: 0,
		});
		const r = render(Page);
		await settle();
		await fireEvent.click(r.getByLabelText('Modifier'));
		await settle();
		expect(panneau()?.textContent).toContain('Modifier le produit');
	});
});

// Story 85-4b (AC-12, AC-3, AC-18) — le code TVA de l'article, le taux du code en lecture, le type
// de prix en texte seul, `vatCodeId` toujours envoyé.
describe('fiche produit — code TVA et type de prix (85-4b, AC-12)', () => {
	beforeEach(() => cleanup());

	// Deux codes de vente et un code d'achat, à la date du jour (fixture : le serveur rend `atDate`).
	const AT = { date: '2026-06-15', formBox: 303 };
	const CODES = [
		{ id: 1, code: 'TVA', label: 'Ventes au taux normal', kind: 'sale', formBox: null, rateCategory: 'normal', methods: ['effective'], deductiblePct: '100.00', active: true, version: 1, inUse: false, equivalences: [], jurisdiction: 'CH', atDate: { ...AT, rate: '8.10' } },
		{ id: 2, code: 'EXPORT', label: 'Exportation', kind: 'sale', formBox: 220, rateCategory: null, methods: ['effective'], deductiblePct: '100.00', active: true, version: 1, inUse: false, equivalences: [], jurisdiction: 'CH', atDate: { ...AT, rate: null, formBox: 220 } },
		{ id: 3, code: 'IPM', label: 'Impôt préalable', kind: 'purchase', formBox: 400, rateCategory: 'normal', methods: ['effective'], deductiblePct: '100.00', active: true, version: 1, inUse: false, equivalences: [], jurisdiction: 'CH', atDate: { ...AT, rate: '8.10', formBox: 400 } },
	];
	const INSCRITE = { registrations: [{ registeredFrom: '2020-01-01', registeredTo: null }] };

	function article(vatCodeId: number | null): ProductResponse {
		return {
			id: 5, companyId: 1, name: 'Conseil', description: null, unitPrice: '100.0000', vatRate: '8.10',
			defaultRevenueAccountId: null, vatCodeId, priceType: 'net', productType: 'other', priceDate: '2026-12-10',
			active: true, version: 2,
			createdAt: '', updatedAt: '',
		};
	}

	async function ouvrir(a: ProductResponse) {
		listProductsMock.mockResolvedValue({ items: [a], total: 1, limit: 20, offset: 0 });
		const r = render(Page);
		await settle();
		await fireEvent.click(r.getByLabelText('Modifier'));
		await settle();
		return r;
	}

	it('société non inscrite, article sans code : ni champ ni colonne de code ; `vatCodeId: null` part', async () => {
		listVatCodesMock.mockResolvedValue(CODES);
		updateProductMock.mockResolvedValue(article(null));
		await ouvrir(article(null));
		expect(document.querySelector('[data-testid="product-form-vat-code"]')).toBeNull();
		expect(document.querySelector('[data-testid="product-list-vat-code"]')).toBeNull();
		await fireEvent.submit(document.querySelector<HTMLInputElement>('#form-name')!.form!);
		await settle();
		expect(updateProductMock.mock.calls[0][1]).toMatchObject({ vatCodeId: null, priceType: 'net' });
	});

	it('codes en échec : champ non rendu, `vatCodeId` part à la valeur ENREGISTRÉE, jamais `null`', async () => {
		listVatCodesMock.mockRejectedValue(new Error('réseau'));
		getVatSettingsMock.mockResolvedValue(INSCRITE);
		updateProductMock.mockResolvedValue(article(1));
		await ouvrir(article(1));
		expect(document.querySelector('[data-testid="product-form-vat-code"]')).toBeNull();
		await fireEvent.submit(document.querySelector<HTMLInputElement>('#form-name')!.form!);
		await settle();
		expect(updateProductMock.mock.calls[0][1].vatCodeId).toBe(1);
	});

	it('société inscrite : le champ offre les seuls codes de vente ; un code posé met le taux en lecture', async () => {
		listVatCodesMock.mockResolvedValue(CODES);
		getVatSettingsMock.mockResolvedValue(INSCRITE);
		await ouvrir(article(1));
		expect(document.querySelector('[data-testid="product-form-vat-code"]')).not.toBeNull();
		// Charte FO2 (revue P1, M3) : le libellé dit le champ facultatif.
		expect(document.querySelector('label[for="product-form-vat-code"]')?.textContent).toContain('(facultatif)');
		const lecture = document.querySelector<HTMLInputElement>('[data-testid="product-form-vat-rate-from-code"]');
		expect(lecture?.readOnly).toBe(true);
		expect(lecture?.value).toBe('8,1 %');
		// La liste montre le code de l'article et le taux à la forme de la locale.
		expect(document.querySelector('[data-testid="product-list-vat-code"]')?.textContent).toContain('TVA');
		expect(document.querySelector('[data-testid="product-list-vat-rate"]')?.textContent?.trim()).toBe('8,1 %');
		// Le sélecteur n'offre pas le code d'achat.
		const champ = document.querySelector<HTMLInputElement>('[data-testid="product-form-vat-code"]')!;
		await fireEvent.click(champ);
		await settle();
		expect(document.querySelector('[data-testid="product-form-vat-code-option-IPM"]')).toBeNull();
		expect(document.querySelector('[data-testid="product-form-vat-code-option-EXPORT"]')).not.toBeNull();
	});

	it('le taux du code part ; les avertissements de la réponse sont notifiés par la table', async () => {
		listVatCodesMock.mockResolvedValue(CODES);
		getVatSettingsMock.mockResolvedValue(INSCRITE);
		updateProductMock.mockResolvedValue({
			...article(2),
			warnings: [{ code: 'VAT_RATE_FROM_CODE', details: { sent: 8.1, applied: 0, vatCodeId: 2 } }],
		});
		await ouvrir(article(2));
		await fireEvent.submit(document.querySelector<HTMLInputElement>('#form-name')!.form!);
		await settle();
		expect(updateProductMock.mock.calls[0][1]).toMatchObject({ vatCodeId: 2, vatRate: '0.00', priceType: 'net' });
		expect(notifyWarningMock).toHaveBeenCalledTimes(1);
		expect(String(notifyWarningMock.mock.calls[0][0])).toContain('8,1 %');
	});

	it('type de prix : une ligne de texte, aucun sélecteur (un seul type servi)', async () => {
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) => /Nouveau produit/.test(b.textContent ?? ''))!;
		await fireEvent.click(bouton);
		await settle();
		expect(document.querySelector('[data-testid="product-form-price-type"]')?.textContent?.trim()).toBe(
			'Prix saisis hors taxe (HT)',
		);
		expect(document.querySelector('#form-price-type')).toBeNull();
	});
});

// #1340 — la description collée n'est plus coupée en silence : l'écran la refuse.
describe('fiche produit — la description trop longue (#1340)', () => {
	const TROP_LONGUE = 'La description doit faire au plus 1000 caractères';
	const description = () => document.querySelector<HTMLTextAreaElement>('#form-description')!;
	const bouton = () => document.querySelector<HTMLButtonElement>('[data-testid="product-form-submit"]')!;
	const pied = () => document.querySelector('[data-testid="product-form-error"]');

	async function ouvrirCreation(): Promise<void> {
		render(Page);
		await settle();
		const nouveau = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		);
		if (!nouveau) throw new Error('bouton « Nouveau produit » introuvable');
		await fireEvent.click(nouveau);
		await settle();
		await fireEvent.input(document.querySelector('#form-name')!, { target: { value: 'Conseil' } });
		await fireEvent.input(document.querySelector('#form-price')!, { target: { value: '100' } });
	}

	it('1001 caractères : le motif, le bouton inactif, rien ne part, la saisie reste', async () => {
		await ouvrirCreation();
		expect(description().hasAttribute('maxlength')).toBe(false);
		await fireEvent.input(description(), { target: { value: 'a'.repeat(1001) } });
		await settle();
		expect(description().form!.textContent).toContain(TROP_LONGUE);
		expect(bouton().disabled).toBe(true);
		await fireEvent.submit(description().form!);
		await settle();
		expect(createProductMock).not.toHaveBeenCalled();
		expect(description().value).toHaveLength(1001);
		// La saisie d'un prix n'efface pas ce motif, qui ne vient pas de lui.
		await fireEvent.input(document.querySelector('#form-price')!, { target: { value: '101' } });
		expect(pied()?.textContent?.trim()).toBe(TROP_LONGUE);
	});

	it('témoin : 1000 caractères avec un émoji (1001 unités UTF-16) sont admis', async () => {
		await ouvrirCreation();
		await fireEvent.input(description(), { target: { value: 'a'.repeat(999) + '😀' } });
		await settle();
		expect(description().form!.textContent).not.toContain(TROP_LONGUE);
		expect(bouton().disabled).toBe(false);
	});

	it('à l’édition, la seule saisie de la description montre le motif', async () => {
		listProductsMock.mockResolvedValue({
			items: [
				{
					id: 41,
					companyId: 1,
					name: 'Conseil',
					description: null,
					unitPrice: '150.0000',
					vatRate: '8.10',
					defaultRevenueAccountId: SALES.id,
					vatCodeId: null,
					priceType: 'net',
					active: true,
					version: 1,
					createdAt: '',
					updatedAt: '',
				},
			],
			total: 1,
			limit: 20,
			offset: 0,
		});
		const { getByLabelText } = render(Page);
		await settle();
		await fireEvent.click(getByLabelText('Modifier'));
		await settle();
		await fireEvent.input(description(), { target: { value: 'a'.repeat(1001) } });
		await settle();
		expect(description().form!.textContent).toContain(TROP_LONGUE);
	});
});
