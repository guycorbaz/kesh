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
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: (q?: unknown) => listProductsMock(q),
	createProduct: (...a: unknown[]) => createProductMock(...a),
	updateProduct: (...a: unknown[]) => updateProductMock(...a),
	archiveProduct: vi.fn(),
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

	async function ouvrirEdition(unitPrice: string): Promise<void> {
		listProductsMock.mockResolvedValue({ items: [article(unitPrice)], total: 1, limit: 20, offset: 0 });
		const { getByLabelText } = render(Page);
		await settle();
		await fireEvent.click(getByLabelText('Modifier'));
		await settle();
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

	it('modification : « 1,250 » → message ambigu, `updateProduct` non appelé', async () => {
		await ouvrirEdition('150.0000');
		await taper('1,250');
		expect(messageSousLeChamp()?.textContent).toContain(AMBIGU);
		await entree();
		expect(updateProductMock).not.toHaveBeenCalled();
		expect(prix().value).toBe('1,250');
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

	// AC1, AC7 — un article rouvert sans toucher au prix : aucun message, la valeur d'origine
	// repart (jamais un montant reformaté qui change de valeur). FILETS (M3 les tue).
	for (const [serveur, champ] of [
		['1.2340', '1.2340'],
		['1.2500', '1.25'],
		['1500.0000', '1500.00'],
		['0.1230', '0.1230'],
	]) {
		it(`rouvert au prix ${serveur} → champ « ${champ} », sans message, enregistrable à la même valeur (M3)`, async () => {
			updateProductMock.mockResolvedValue(article(serveur));
			await ouvrirEdition(serveur);
			expect(prix().value).toBe(champ);
			expect(messageSousLeChamp()).toBeNull();
			expect(soumettre().disabled).toBe(false);
			await entree();
			expect(updateProductMock).toHaveBeenCalledTimes(1);
			const envoye = (updateProductMock.mock.calls[0][1] as { unitPrice: string }).unitPrice;
			expect(new Big(envoye).eq(new Big(serveur))).toBe(true);
		});
	}

	// AC1 — prix effacé : le motif reste visible au pied (M20), bouton désactivé.
	it('prix effacé à l’édition → « Le prix est obligatoire » visible au pied, bouton désactivé (M20)', async () => {
		await ouvrirEdition('150.0000');
		await taper('');
		expect(prix().form!.textContent).toContain('Le prix est obligatoire');
		expect(messageSousLeChamp()).toBeNull();
		expect(soumettre().disabled).toBe(true);
	});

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
			defaultRevenueAccountId: null, vatCodeId, priceType: 'net', active: true, version: 2,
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

// Story fix-2218 (#2218, Q5) — un article neuf d'une société qui n'a aucune inscription à la
// TVA, de quelque période que ce soit, est proposé à 0 % ; sinon 8.10 s'il est dans la liste,
// sinon le premier taux. Prédicat non daté de la page (`registrationOf`), sans attente.
describe('fiche produit — taux par défaut d’un article neuf hors inscription (fix-2218)', () => {
	beforeEach(() => cleanup());

	const AVEC_ZERO = [
		{ rate: '8.10', label: 'product-vat-normal' },
		{ rate: '2.60', label: 'product-vat-reduced' },
		{ rate: '0.00', label: 'product-vat-exempt' },
	];
	const INSCRIPTION_PASSEE = {
		registrations: [{ id: 1, registeredFrom: '2020-01-01', registeredTo: '2022-12-31', vatNumber: null }],
	};
	const select = () => {
		const s = document.querySelector<HTMLSelectElement>('#form-vat-rate');
		if (!s) throw new Error('#form-vat-rate introuvable : dialogue non monté');
		return s;
	};

	async function ouvrirCreation(): Promise<void> {
		render(Page);
		await settle();
		const bouton = [...document.querySelectorAll('button')].find((b) =>
			/Nouveau produit/.test(b.textContent ?? '')
		);
		if (!bouton) throw new Error('bouton « Nouveau produit » introuvable');
		await fireEvent.click(bouton);
		await settle();
	}

	// Rouge sur `main` : la page prenait la première valeur (8.10).
	it('aucune inscription, liste avec 0.00 → le panneau de création propose 0.00', async () => {
		getVatRatesMock.mockResolvedValue(AVEC_ZERO);
		await ouvrirCreation();
		expect(select().value).toBe('0.00');
	});

	it('liste reçue APRÈS l’ouverture (taux provisoire) → 0.00', async () => {
		let resoudre!: (v: unknown) => void;
		getVatRatesMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		await ouvrirCreation();
		resoudre(AVEC_ZERO);
		await settle();
		expect(select().value).toBe('0.00');
	});

	it('aucune inscription, liste sans 0.00 (Q3) → 8.10', async () => {
		getVatRatesMock.mockResolvedValue([
			{ rate: '2.60', label: 'product-vat-reduced' },
			{ rate: '8.10', label: 'product-vat-normal' },
		]);
		await ouvrirCreation();
		expect(select().value).toBe('8.10');
	});

	it('une inscription, même passée → 8.10', async () => {
		getVatSettingsMock.mockResolvedValue(INSCRIPTION_PASSEE);
		getVatRatesMock.mockResolvedValue(AVEC_ZERO);
		await ouvrirCreation();
		expect(select().value).toBe('8.10');
	});

	it('société inscrite, liste 2.60, 8.10, 0.00 → 8.10 (unification)', async () => {
		getVatSettingsMock.mockResolvedValue(INSCRIPTION_PASSEE);
		getVatRatesMock.mockResolvedValue([
			{ rate: '2.60', label: 'product-vat-reduced' },
			{ rate: '8.10', label: 'product-vat-normal' },
			{ rate: '0.00', label: 'product-vat-exempt' },
		]);
		await ouvrirCreation();
		expect(select().value).toBe('8.10');
	});

	it('réglages TVA en échec → défaut d’une société inscrite (8.10)', async () => {
		getVatSettingsMock.mockRejectedValue(new Error('réseau'));
		getVatRatesMock.mockResolvedValue(AVEC_ZERO);
		await ouvrirCreation();
		expect(select().value).toBe('8.10');
	});

	it('un article modifié garde son taux', async () => {
		getVatRatesMock.mockResolvedValue(AVEC_ZERO);
		const article: ProductResponse = {
			id: 5,
			companyId: 1,
			name: 'Article 5',
			description: null,
			unitPrice: '100.0000',
			vatRate: '2.60',
			defaultRevenueAccountId: null,
			vatCodeId: null,
			priceType: 'net',
			active: true,
			version: 1,
			createdAt: '',
			updatedAt: '',
		};
		listProductsMock.mockResolvedValue({ items: [article], total: 1, limit: 20, offset: 0 });
		const { getAllByLabelText } = render(Page);
		await settle();
		await fireEvent.click(getAllByLabelText('Modifier')[0]);
		await settle();
		expect(select().value).toBe('2.60');
	});

	it('défaut 0.00, l’utilisateur choisit 8.10 et enregistre → 8.10 part tel quel', async () => {
		getVatRatesMock.mockResolvedValue(AVEC_ZERO);
		createProductMock.mockResolvedValue({ id: 9 });
		await ouvrirCreation();
		expect(select().value).toBe('0.00');
		await fireEvent.input(document.querySelector<HTMLInputElement>('#form-name')!, {
			target: { value: 'Conseil' },
		});
		await fireEvent.input(document.querySelector<HTMLInputElement>('#form-price')!, {
			target: { value: '100' },
		});
		await fireEvent.change(select(), { target: { value: '8.10' } });
		await settle();
		await fireEvent.submit(select().form!);
		await settle();
		expect(createProductMock).toHaveBeenCalledTimes(1);
		expect(createProductMock.mock.calls[0][0]).toMatchObject({ vatRate: '8.10' });
	});
});
