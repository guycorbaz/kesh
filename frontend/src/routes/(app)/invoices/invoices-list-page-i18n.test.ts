// Story 58-4 (#339, AC4) — la liste des factures ne contient plus de français en dur.
//
// `i18nMsg` est simulé par une MARQUE (`⟦clé⟧`, arguments en JSON) : un texte resté littéral
// ne porterait pas la marque. Le test asserte, sur le HTML rendu **attributs compris**
// (`container.innerHTML`), qu'aucune chaîne d'une LISTE FERMÉE (le relevé T0 de la page) n'y
// figure, puis que chaque site demande la clé attendue. `invoices-list-page.test.ts`, lui,
// simule `i18nMsg` par le repli et sélectionne par le texte français : il ne peut pas porter
// cette garde (`vi.mock` vaut pour tout le fichier).
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
//
// Angle mort assumé (inventaire clos de la page, lu au code) : le nom du contact, le numéro de
// facture, le montant et la date d'une ligne sont des valeurs d'API affichées telles quelles ;
// `DunningPausedBadge` et `ContactPicker` sont des composants à part (ce test ne rend pas leur
// intérieur).

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { InvoiceListItemResponse } from '$lib/features/invoices/invoices.types';

const etat = vi.hoisted(() => ({
	url: new URL('http://localhost/invoices'),
	items: [] as unknown[],
	total: 0,
	echec: false,
}));

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: {
		params: {},
		get url() {
			return etat.url;
		},
	},
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, _fallback: string, args?: Record<string, string | number>) =>
		`⟦${key}${args ? ' ' + JSON.stringify(args) : ''}⟧`,
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Admin', username: 'a', userId: '1' } },
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 20 })),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	listInvoices: vi.fn(async () => {
		if (etat.echec) throw new Error('panne');
		return { items: etat.items, total: etat.total, offset: 0, limit: 20 };
	}),
	deleteInvoice: vi.fn(async () => {
		throw new Error('panne');
	}),
}));

import Page from './+page.svelte';

function facture(over: Partial<InvoiceListItemResponse> = {}): InvoiceListItemResponse {
	return {
		id: 5,
		companyId: 1,
		contactId: 1,
		contactName: 'Client Démo SA',
		invoiceNumber: 'F-1',
		status: 'draft',
		date: '2026-03-02',
		dueDate: '2026-04-01',
		paymentTerms: null,
		totalAmount: '100.00',
		totalTtc: '100.00',
		amountSettled: '0.00',
		amountDue: '100.00',
		paidAt: null,
		dunningPausedAt: null,
		dunningPausedNote: null,
		version: 1,
		createdAt: '2026-03-02T09:00:00',
		...over,
	} as InvoiceListItemResponse;
}

/**
 * La liste fermée du relevé T0 : chaque texte français que la page écrivait en dur
 * (balisage, `placeholder`, `aria-label`, `<option>`, messages d'erreur).
 */
const LITTERAUX_FRANCAIS = [
	'Factures',
	'Nouvelle facture',
	'Recherche',
	'Rechercher',
	'Statut',
	'Tous les statuts',
	'Brouillon',
	'Validée',
	'Annulée',
	'Tous les contacts',
	'Depuis',
	'Jusqu',
	'Réinitialiser',
	'Chargement',
	'Aucune facture',
	'N°',
	'Actions',
	'Précédent',
	'Suivant',
	'Voir la facture',
	'Modifier la facture',
	'Supprimer la facture',
	'Erreur lors de la suppression',
	'doit être antérieure',
	' facture',
	// Story 99-4 (#1984) : le contrôle de paiement et ses quatre options.
	'Paiement',
	'Toutes',
	'Impayées',
	'En retard',
	'Payées',
	// Story 101-3 (#1987) : l'avis d'erreur de chargement et son bouton.
	'ont pas pu être chargées',
	'Réessayer',
];

function sansLitteraux(html: string) {
	for (const texte of LITTERAUX_FRANCAIS) {
		expect(html, `« ${texte} » est resté en dur`).not.toContain(texte);
	}
	// « Date », « Contact », « Total » et « Total TTC » (90-1, #1874) : en-têtes de colonne,
	// cherchés comme expressions entières (les clés `invoice-col-date`… sont en minuscules).
	for (const mot of ['Date', 'Contact', 'Total', 'Total TTC']) {
		expect(html, `« ${mot} » est resté en dur`).not.toMatch(new RegExp(`>\\s*${mot}\\s*<`));
	}
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	etat.url = new URL('http://localhost/invoices');
	etat.items = [];
	etat.total = 0;
	etat.echec = false;
	document.title = '';
});

describe('liste des factures — aucun texte français en dur (#339)', () => {
	it('liste remplie, deux pages : balisage, attributs, en-têtes, pagination', async () => {
		etat.items = [facture()];
		// 21 factures pour une page de 20 : les deux boutons et la plage se lisent (98-3).
		etat.total = 21;
		const { container, findByTestId } = render(Page);
		await findByTestId('invoice-row-date');
		const html = container.innerHTML;
		sansLitteraux(html);
		for (const cle of [
			'invoices-page-title',
			'invoice-new-button',
			'invoice-filter-search-label',
			'invoice-filter-search',
			'invoice-filter-status-label',
			'invoice-filter-status-all',
			'invoice-status-draft',
			'invoice-status-validated',
			'invoice-status-cancelled',
			'invoice-payment-filter-label',
			'due-dates-filter-all',
			'due-dates-filter-unpaid',
			'due-dates-filter-overdue',
			'due-dates-filter-paid',
			'invoice-filter-contact-label',
			'invoice-filter-contact-all',
			'invoice-filter-date-from',
			'invoice-filter-date-to',
			'invoice-col-date',
			'invoice-col-contact',
			'invoice-col-number',
			'invoice-col-status',
			'invoice-col-total-ttc',
			'invoice-col-actions',
			'common-previous',
			'common-next',
			'common-pagination',
		]) {
			expect(html, cle).toContain(`⟦${cle}⟧`);
		}
		expect(html).toContain('⟦common-pagination-range {"from":1,"to":20,"total":21}⟧');
		// Les trois `aria-label`, avec la référence de la facture.
		expect(html).toContain('⟦invoice-list-view-aria {&quot;ref&quot;:&quot;F-1&quot;}⟧');
		expect(html).toContain('⟦invoice-list-edit-aria {&quot;ref&quot;:&quot;F-1&quot;}⟧');
		expect(html).toContain('⟦invoice-list-delete-aria {&quot;ref&quot;:&quot;F-1&quot;}⟧');
	});

	it('une seule page : ni plage, ni boutons, ni navigation (AC4)', async () => {
		etat.items = [facture()];
		etat.total = 3;
		const { container, findByTestId } = render(Page);
		await findByTestId('invoice-row-date');
		const html = container.innerHTML;
		expect(html).toContain('⟦invoice-list-count-other {"count":3}⟧');
		for (const cle of ['common-previous', 'common-next', 'common-pagination']) {
			expect(html, cle).not.toContain(cle);
		}
		expect(container.querySelector('nav')).toBeNull();
	});

	it('<title> : la clé du titre, suffixe « — Kesh » gardé', async () => {
		etat.items = [facture()];
		etat.total = 1;
		const { findByTestId } = render(Page);
		await findByTestId('invoice-row-date');
		expect(document.title).toBe('⟦invoices-page-title⟧ — Kesh');
	});

	it('pluriel : total = 1 → clé singulière, total = 2 → clé plurielle', async () => {
		etat.items = [facture()];
		etat.total = 1;
		const un = render(Page);
		await un.findByTestId('invoice-row-date');
		// Nœud texte : les guillemets du JSON ne sont pas échappés (ils le sont en attribut).
		expect(un.container.innerHTML).toContain('⟦invoice-list-count-one {"count":1}⟧');
		expect(un.container.innerHTML).not.toContain('invoice-list-count-other');
		cleanup();

		etat.items = [facture(), facture({ id: 6 })];
		etat.total = 2;
		const deux = render(Page);
		await waitFor(() => expect(deux.container.innerHTML).toContain('invoice-list-count-other'));
		expect(deux.container.innerHTML).toContain('⟦invoice-list-count-other {"count":2}⟧');
		expect(deux.container.innerHTML).not.toContain('invoice-list-count-one');
	});

	it('liste vide : invoice-empty-list', async () => {
		const { container } = render(Page);
		await waitFor(() => expect(container.innerHTML).toContain('⟦invoice-empty-list⟧'));
		sansLitteraux(container.innerHTML);
	});

	it('erreur de chargement : l’avis et le bouton viennent des clés invoice-list-load-error et invoice-list-retry (101-3)', async () => {
		etat.echec = true;
		const { container, findByTestId } = render(Page);
		expect((await findByTestId('invoice-list-load-error')).textContent).toContain('⟦invoice-list-load-error⟧');
		expect((await findByTestId('invoice-list-retry')).textContent).toContain('⟦invoice-list-retry⟧');
		sansLitteraux(container.innerHTML);
	});

	it('dates inversées : message de plage et bouton de réinitialisation traduits', async () => {
		etat.url = new URL('http://localhost/invoices?dateFrom=2026-05-01&dateTo=2026-04-01');
		const { container } = render(Page);
		await waitFor(() =>
			expect(container.innerHTML).toContain('⟦invoice-filter-date-range-error⟧'),
		);
		expect(container.innerHTML).toContain('⟦invoice-filter-reset⟧');
		sansLitteraux(container.innerHTML);
	});

	it('échec de suppression sans message d’API : invoice-list-delete-error', async () => {
		etat.items = [facture()];
		etat.total = 1;
		const { findByTestId, container } = render(Page);
		await findByTestId('invoice-row-date');
		const supprimer = container.querySelector<HTMLElement>(
			'button[aria-label^="⟦invoice-list-delete-aria"]',
		);
		expect(supprimer).not.toBeNull();
		await fireEvent.click(supprimer!);
		const confirmer = await waitFor(() => {
			// Dans le dialogue : chaque ligne porte aussi un bouton « Supprimer » (98-4).
			const b = [...document.body.querySelectorAll('[role="dialog"] button')].find((x) =>
				x.textContent?.includes('⟦invoice-delete-button⟧'),
			);
			expect(b).toBeTruthy();
			return b!;
		});
		await fireEvent.click(confirmer);
		await waitFor(() => expect(document.body.textContent).toContain('⟦invoice-list-delete-error⟧'));
	});
});
