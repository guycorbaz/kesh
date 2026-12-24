// Story 99-2 (#1985) — la fiche de contact s'ouvre dans une fenêtre élargie, sur deux colonnes :
// identité et coordonnées à gauche, adresse et paiement à droite, les personnes de contact et
// le pied sous les deux colonnes. Balisage seulement : ce que jsdom peut prouver (classes,
// ordre du DOM, appartenance à une colonne). La largeur mesurée et le passage à une colonne
// se prouvent par l'E2E `contact-form-layout.spec.ts` (jsdom n'a pas de mise en page).
//
// Chaque test nomme la mutation de la fiche qu'il attrape (M1 à M6).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2109) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/contacts') } }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

const listContactsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	getContact: vi.fn(),
	createContact: vi.fn(),
	updateContact: vi.fn(),
	archiveContact: vi.fn(),
}));
vi.mock('$lib/features/contacts/contact-persons.api', () => ({
	listContactPersons: () => Promise.resolve([]),
	createContactPerson: vi.fn(),
	updateContactPerson: vi.fn(),
	deleteContactPerson: vi.fn(),
}));

import Page from './+page.svelte';

function c(partial: Partial<ContactResponse> & { id: number; name: string }): ContactResponse {
	return {
		companyId: 1,
		contactType: 'Entreprise',
		firstName: null,
		lastName: null,
		isClient: true,
		isSupplier: false,
		address: null,
		addressStructured: { street: '', building: '', postalCode: '', city: '', country: 'CH' },
		addressCountryKnown: true,
		email: null,
		phone: null,
		ideNumber: null,
		clientNumber: null,
		defaultPaymentTerms: null,
		defaultPaymentTermsDays: null,
		defaultPaymentTermsLabel: null,
		language: null,
		salutation: 'Neutre',
		active: true,
		version: 3,
		createdAt: '',
		updatedAt: '',
		...partial,
	};
}

const ENTREPRISE = c({ id: 1, name: 'Boulangerie des Tilleuls' });
const PERSONNE = c({
	id: 3,
	name: 'Zoé Blanc',
	contactType: 'Personne',
	firstName: 'Zoé',
	lastName: 'Blanc',
	salutation: 'Madame',
});

// Reprise de `main` dans l'Epic 85 : la fiche n'est plus une fenêtre mais le panneau de la page
// (`PagePanel`, Story 85-4b, AC-19), borné à 48 rem comme la fenêtre élargie de la 99-2
// (`max-w-3xl` = 48 rem) : l'intention de M1 (fiche de 48 rem, plus `max-w-lg`) se vérifie sur le
// panneau, qui ne doit plus être dans une fenêtre.
const LARGE = 'max-w-3xl';
/** La classe de la fenêtre élargie de la 99-2, que plus aucune fenêtre ne doit porter. */
const LARGE_FENETRE = 'sm:max-w-[min(48rem,calc(100%-2rem))]';
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const gauche = () => tid('contact-form-col-identity');
const droite = () => tid('contact-form-col-address');
const form = () => document.querySelector<HTMLFormElement>('form')!;
const fiche = () => form().closest<HTMLElement>('[data-testid="contact-form-panel"]')!;

const mount = () => render(Page);

function liste(...items: ContactResponse[]) {
	listContactsMock.mockImplementation(() => Promise.resolve({ items, total: items.length, limit: 20, offset: 0 }));
}
async function ouvrirEdition() {
	await waitFor(() => expect(document.querySelectorAll('button[aria-label="Modifier"]').length).toBeGreaterThan(0));
	await fireEvent.click(document.querySelectorAll('button[aria-label="Modifier"]')[0]);
	await waitFor(() => expect(document.querySelector('#form-type')).not.toBeNull());
}
async function ouvrirCreation() {
	await waitFor(() => expect(tid('contact-new')).not.toBeNull());
	await fireEvent.click(tid('contact-new')!);
	await waitFor(() => expect(document.querySelector('#form-type')).not.toBeNull());
}

/** Les repères de tabulation (champs `form-*` et les deux cases), dans l'ordre du DOM. */
const REPERES =
	'#form-type, #form-name, #form-firstname, #form-lastname, #form-salutation, [data-testid="contact-form-is-client"], [data-testid="contact-form-is-supplier"], #form-ide, #form-email, #form-phone, #form-language, #form-street, #form-building, #form-npa, #form-city, #form-country, #form-client-number, #form-payment-terms-days, #form-payment-terms';
function ordre(): string[] {
	return [...form().querySelectorAll<HTMLElement>(REPERES)].map(
		(e) => e.id || e.getAttribute('data-testid') || '?',
	);
}
const COL_GAUCHE_ENTREPRISE = ['form-type', 'form-name', 'contact-form-is-client', 'contact-form-is-supplier', 'form-ide', 'form-email', 'form-phone', 'form-language'];
const COL_DROITE = ['form-street', 'form-building', 'form-npa', 'form-city', 'form-country', 'form-client-number', 'form-payment-terms-days', 'form-payment-terms'];

beforeEach(() => {
	vi.clearAllMocks();
	liste(ENTREPRISE);
});

describe('AC1 — la fenêtre est élargie (M1)', () => {
	it('la fiche porte la classe élargie et plus `max-w-lg` (M1)', async () => {
		mount();
		await ouvrirEdition();
		expect(fiche()).not.toBeNull();
		// Le formulaire n'est plus dans une fenêtre (85-4b) : aucune borne de fenêtre ne s'y applique.
		expect(form().closest('[data-slot="dialog-content"]')).toBeNull();
		const classes = (fiche().getAttribute('class') ?? '').split(/\s+/);
		expect(classes).toContain(LARGE);
		expect(classes).not.toContain('max-w-lg');
		// Une seule borne de largeur, celle de 48 rem.
		expect(classes.filter((k) => /^(\w+:)?max-w-/.test(k))).toEqual([LARGE]);
	});
});

describe('AC5 — deux colonnes, ordre du DOM (M2, M3, M4)', () => {
	it('le conteneur est à une colonne PUIS à deux dès `md:` ; colonnes en `min-w-0` (M2)', async () => {
		mount();
		await ouvrirEdition();
		const g = gauche();
		const d = droite();
		expect(g).not.toBeNull();
		expect(d).not.toBeNull();
		expect(g!.parentElement).toBe(d!.parentElement);
		const grille = g!.parentElement!;
		const k = (grille.getAttribute('class') ?? '').split(/\s+/);
		expect(k).toContain('grid-cols-1');
		expect(k).toContain('md:grid-cols-2');
		expect(k).not.toContain('grid-cols-2');
		expect(g!.classList.contains('min-w-0')).toBe(true);
		expect(d!.classList.contains('min-w-0')).toBe(true);
	});

	it('entreprise : chaque champ dans sa colonne, ordre du DOM = ordre de tabulation (M3, M4)', async () => {
		mount();
		await ouvrirEdition();
		expect(ordre()).toEqual([...COL_GAUCHE_ENTREPRISE, ...COL_DROITE]);
		for (const id of COL_GAUCHE_ENTREPRISE) {
			const el = id.startsWith('contact-form') ? tid(id) : document.getElementById(id);
			expect(el!.closest('[data-testid="contact-form-col-identity"]'), id).not.toBeNull();
		}
		for (const id of COL_DROITE) {
			expect(document.getElementById(id)!.closest('[data-testid="contact-form-col-address"]'), id).not.toBeNull();
		}
		expect(gauche()!.compareDocumentPosition(droite()!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('personne : prénom, nom, civilité, puis cases, IDE… (pas de raison sociale) (M3)', async () => {
		liste(PERSONNE);
		mount();
		await ouvrirEdition();
		expect(ordre()).toEqual([
			'form-type', 'form-firstname', 'form-lastname', 'form-salutation',
			'contact-form-is-client', 'contact-form-is-supplier', 'form-ide', 'form-email', 'form-phone', 'form-language',
			...COL_DROITE,
		]);
		expect(document.getElementById('form-firstname')!.closest('[data-testid="contact-form-col-identity"]')).not.toBeNull();
		expect(document.getElementById('form-salutation')!.closest('[data-testid="contact-form-col-identity"]')).not.toBeNull();
		expect(document.getElementById('form-name')).toBeNull();
	});

	it('création : même répartition, deux colonnes', async () => {
		mount();
		await ouvrirCreation();
		expect(ordre()).toEqual([...COL_GAUCHE_ENTREPRISE, ...COL_DROITE]);
	});

	it('aucun `tabindex` positif ni classe `order-*` dans la fiche (M4)', async () => {
		mount();
		await ouvrirEdition();
		for (const el of fiche().querySelectorAll<HTMLElement>('[tabindex]')) {
			expect(Number(el.getAttribute('tabindex'))).toBeLessThanOrEqual(0);
		}
		const avecOrder = [...fiche().querySelectorAll<HTMLElement>('[class]')].filter((el) =>
			/(^|\s)order-/.test(el.getAttribute('class') ?? ''),
		);
		expect(avecOrder).toEqual([]);
	});

	it('sonde positive : la détection d’`order-*` voit `order-first` et ignore `border-input`', () => {
		const re = /(^|\s)order-/;
		expect(re.test('flex order-first')).toBe(true);
		expect(re.test('rounded-md border-input')).toBe(false);
	});
});

describe('AC6 — les personnes de contact sous les colonnes (M5)', () => {
	it('entreprise en modification : le bloc est présent, dans aucune des deux colonnes', async () => {
		mount();
		await ouvrirEdition();
		const bloc = tid('contact-persons-manager');
		expect(bloc).not.toBeNull();
		expect(bloc!.closest('[data-testid="contact-form-col-identity"]')).toBeNull();
		expect(bloc!.closest('[data-testid="contact-form-col-address"]')).toBeNull();
		expect(form().contains(bloc)).toBe(true);
		expect(droite()!.compareDocumentPosition(bloc!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('personne en modification et création : le bloc est absent', async () => {
		liste(PERSONNE);
		const { unmount } = mount();
		await ouvrirEdition();
		expect(tid('contact-persons-manager')).toBeNull();
		unmount();
		liste(ENTREPRISE);
		mount();
		await ouvrirCreation();
		expect(tid('contact-persons-manager')).toBeNull();
	});
});

describe('AC7 — les régions vives restent dans le DOM, dans leur colonne (M6)', () => {
	it('à l’ouverture : nom proche et IDE à gauche, conflit sous les colonnes, tous vides', async () => {
		mount();
		await ouvrirEdition();
		const proche = tid('contact-duplicate-nearby');
		const ide = tid('contact-duplicate-ide');
		const conflit = tid('contact-conflict-region');
		for (const r of [proche, ide, conflit]) {
			expect(r).not.toBeNull();
			expect(r!.textContent?.trim()).toBe('');
		}
		expect(proche!.closest('[data-testid="contact-form-col-identity"]')).not.toBeNull();
		expect(ide!.closest('[data-testid="contact-form-col-identity"]')).not.toBeNull();
		expect(conflit!.closest('[data-testid="contact-form-col-identity"]')).toBeNull();
		expect(conflit!.closest('[data-testid="contact-form-col-address"]')).toBeNull();
		expect(form().contains(conflit)).toBe(true);
	});
});

describe('AC9 — les autres dialogues restent étroits', () => {
	it('l’archivage garde `max-w-sm`, sans la classe élargie ; la fiche (sonde positive) l’a', async () => {
		const { unmount } = mount();
		await ouvrirEdition();
		expect(fiche().getAttribute('class')).toContain(LARGE);
		unmount();
		mount();
		await waitFor(() => expect(document.querySelectorAll('button[aria-label="Archiver"]').length).toBeGreaterThan(0));
		await fireEvent.click(document.querySelectorAll('button[aria-label="Archiver"]')[0]);
		await waitFor(() => expect(document.querySelector('[data-slot="dialog-content"]')).not.toBeNull());
		const archive = document.querySelector<HTMLElement>('[data-slot="dialog-content"]')!;
		const k = (archive.getAttribute('class') ?? '').split(/\s+/);
		expect(k).toContain('max-w-sm');
		expect(k).not.toContain(LARGE);
		expect(k).not.toContain(LARGE_FENETRE);
	});
});
