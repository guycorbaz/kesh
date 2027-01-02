/**
 * Correctif 1828 (D5) — la facture relue contre la saisie envoyée : un test par ligne du tableau de la fiche,
 * dans les deux sens. Le doute se range toujours du côté « différent ».
 */
import { describe, expect, it } from 'vitest';
import { invoiceDifferences } from './invoice-differences';
import type { CreateInvoiceLineRequest, InvoiceLineResponse, InvoiceResponse, UpdateInvoiceRequest } from './invoices.types';

const ligneRelue = (position: number, over: Partial<InvoiceLineResponse> = {}): InvoiceLineResponse => ({
	id: position + 100,
	invoiceId: 7,
	position,
	lineType: 'priced',
	description: 'Conseil',
	quantity: '1.0000',
	unitPrice: '100.0000',
	vatRate: '8.10',
	lineTotal: '100.00',
	revenueAccountId: 3000,
	vatCodeId: 5,
	priceType: 'net',
	createdAt: '',
	...over,
});
const ligneEnvoyee = (over: Partial<CreateInvoiceLineRequest> = {}): CreateInvoiceLineRequest =>
	({
		lineType: 'priced',
		description: 'Conseil',
		quantity: '1',
		unitPrice: '100',
		vatRate: '8.1',
		revenueAccountId: 3000,
		vatCodeId: 5,
		priceType: 'net',
		...over,
	}) as CreateInvoiceLineRequest;

const relue = (over: Partial<InvoiceResponse> = {}) =>
	({
		contactId: 1,
		date: '2026-06-15',
		dueDate: '2026-07-15',
		paymentTerms: '30 jours net',
		projectId: null,
		reverseCharge: null,
		lines: [ligneRelue(0)],
		...over,
	}) as InvoiceResponse;
const envoyee = (over: Partial<UpdateInvoiceRequest> = {}): UpdateInvoiceRequest => ({
	version: 1,
	contactId: 1,
	date: '2026-06-15',
	dueDate: '2026-07-15',
	paymentTerms: '30 jours net',
	projectId: null,
	reverseCharge: null,
	lines: [ligneEnvoyee()],
	...over,
});
const LIGNE_1 = [{ field: 'lines', ranks: [1] }];

it('la même facture : aucun champ différent', () => {
	expect(invoiceDifferences(relue(), envoyee())).toEqual([]);
});

describe('les champs de tête', () => {
	it.each<[string, Partial<InvoiceResponse>, Partial<UpdateInvoiceRequest>]>([
		['compte analytique absent = null', { projectId: undefined }, { projectId: undefined }],
		['échéance vide envoyée = la date de la facture', { dueDate: '2026-06-15' }, { dueDate: null }],
		['conditions entourées d’espaces', {}, { paymentTerms: '  30 jours net ' }],
		['conditions en forme NFD', { paymentTerms: 'échéance' }, { paymentTerms: 'e\u0301che\u0301ance' }],
		['conditions vides = null', { paymentTerms: null }, { paymentTerms: '   ' }],
		['autoliquidation absente relue = null', { reverseCharge: undefined }, { reverseCharge: null }],
		['autoliquidation vraie des deux côtés', { reverseCharge: true }, { reverseCharge: true }],
	])('égal — %s', (_nom, r, e) => {
		expect(invoiceDifferences(relue(r), envoyee(e))).toEqual([]);
	});

	it.each<[string, string, Partial<InvoiceResponse>, Partial<UpdateInvoiceRequest>]>([
		['client', 'contact', { contactId: 2 }, {}],
		['compte analytique posé', 'project', { projectId: 4 }, {}],
		['compte analytique retiré', 'project', {}, { projectId: 4 }],
		['date', 'date', { date: '2026-06-16' }, {}],
		['échéance', 'dueDate', { dueDate: '2026-07-16' }, {}],
		['échéance vide envoyée, autre date rangée', 'dueDate', {}, { dueDate: null }],
		['échéance absente de la facture relue', 'dueDate', { dueDate: null }, { dueDate: null }],
		['conditions de paiement', 'paymentTerms', { paymentTerms: '10 jours' }, {}],
		['conditions de paiement vidées', 'paymentTerms', {}, { paymentTerms: null }],
		['autoliquidation : null envoyée, vraie relue', 'reverseCharge', { reverseCharge: true }, {}],
		['autoliquidation : null envoyée, fausse relue', 'reverseCharge', { reverseCharge: false }, {}],
		['autoliquidation : fausse envoyée, null relue', 'reverseCharge', {}, { reverseCharge: false }],
	])('différent — %s', (_nom, field, r, e) => {
		expect(invoiceDifferences(relue(r), envoyee(e))).toEqual([{ field }]);
	});
});

describe('les lignes', () => {
	const une = (r: Partial<InvoiceLineResponse>, e: Partial<CreateInvoiceLineRequest>) =>
		invoiceDifferences(relue({ lines: [ligneRelue(0, r)] }), envoyee({ lines: [ligneEnvoyee(e)] }));

	it.each<[string, Partial<InvoiceLineResponse>, Partial<CreateInvoiceLineRequest>]>([
		['quantité et prix en valeur', { quantity: '2.5000', unitPrice: '0.0500' }, { quantity: '2.5', unitPrice: '0.05' }],
		['8.1 contre 8.10', { vatRate: '8.10' }, { vatRate: '8.1' }],
		['description entourée d’espaces', {}, { description: ' Conseil  ' }],
		['description en forme NFD', { description: 'Été' }, { description: 'E\u0301te\u0301' }],
		['code absent = null', { vatCodeId: undefined }, { vatCodeId: null }],
		['compte absent = null', { revenueAccountId: null }, { revenueAccountId: undefined }],
		['type de ligne et type de prix absents d’une réponse ancienne', { lineType: undefined, priceType: undefined }, {}],
		['article envoyé, que l’API ne relit pas', {}, { productId: 12 }],
	])('égal — %s', (_nom, r, e) => {
		expect(une(r, e)).toEqual([]);
	});

	it.each<[string, Partial<InvoiceLineResponse>, Partial<CreateInvoiceLineRequest>]>([
		['description', { description: 'Autre' }, {}],
		['quantité', { quantity: '2' }, {}],
		['prix', { unitPrice: '100.0100' }, {}],
		['compte', { revenueAccountId: 3200 }, {}],
		['compte posé par un autre', {}, { revenueAccountId: null }],
		['type de prix', { priceType: 'gross' }, {}],
		['taux changé sous le même code', { vatRate: '7.70' }, {}],
		['taux changé sans code', { vatCodeId: null, vatRate: '2.60' }, { vatCodeId: null }],
		['code retiré au même taux', {}, { vatCodeId: null }],
		['code posé au même taux', { vatCodeId: null }, {}],
		['quantité illisible', { quantity: 'abc' }, { quantity: 'abc' }],
		['prix illisible', { unitPrice: '?' }, { unitPrice: '?' }],
		['taux illisible', { vatRate: 'x' }, { vatRate: 'x' }],
		['valeurs absentes des deux côtés', { quantity: undefined }, { quantity: undefined }],
		['type de ligne', { lineType: 'comment' }, {}],
	])('différent — %s', (_nom, r, e) => {
		expect(une(r, e)).toEqual(LIGNE_1);
	});

	it('ligne de texte : seuls son type et son texte comptent', () => {
		const texte = ligneRelue(0, { lineType: 'comment', description: 'Merci', quantity: '0', unitPrice: '0', vatRate: '0' });
		const commeEnvoyee = { lineType: 'comment', description: ' Merci ' } as CreateInvoiceLineRequest;
		expect(invoiceDifferences(relue({ lines: [texte] }), envoyee({ lines: [commeEnvoyee] }))).toEqual([]);
		const titre = { ...commeEnvoyee, lineType: 'heading' } as CreateInvoiceLineRequest;
		expect(invoiceDifferences(relue({ lines: [texte] }), envoyee({ lines: [titre] }))).toEqual(LIGNE_1);
	});

	it('même nombre : les rangs des lignes différentes, dans l’ordre des positions', () => {
		const lignes = [0, 1, 2, 3, 4].map((p) => ligneRelue(p, { description: `L${p}` }));
		const envoyees = lignes.map((l) => ligneEnvoyee({ description: l.description }));
		envoyees[1] = ligneEnvoyee({ description: 'autre' });
		envoyees[4] = ligneEnvoyee({ description: 'L4', quantity: '3' });
		const melangees = [lignes[3], lignes[0], lignes[4], lignes[2], lignes[1]];
		expect(invoiceDifferences(relue({ lines: melangees }), envoyee({ lines: envoyees }))).toEqual([
			{ field: 'lines', ranks: [2, 5] },
		]);
	});

	it('deux lignes échangées : les deux rangs', () => {
		const a = ligneRelue(0, { description: 'A' });
		const b = ligneRelue(1, { description: 'B' });
		const envoyees = [ligneEnvoyee({ description: 'B' }), ligneEnvoyee({ description: 'A' })];
		expect(invoiceDifferences(relue({ lines: [a, b] }), envoyee({ lines: envoyees }))).toEqual([
			{ field: 'lines', ranks: [1, 2] },
		]);
	});

	it('autre nombre de lignes : aucun rang', () => {
		const deux = [ligneRelue(0), ligneRelue(1)];
		expect(invoiceDifferences(relue({ lines: deux }), envoyee())).toEqual([{ field: 'lines', ranks: null }]);
	});
});

it('plusieurs champs : l’ordre du formulaire', () => {
	const r = relue({ contactId: 2, date: '2026-01-01', dueDate: '2026-01-02', paymentTerms: 'x', projectId: 9, reverseCharge: true, lines: [] });
	expect(invoiceDifferences(r, envoyee()).map((d) => d.field)).toEqual([
		'contact',
		'date',
		'dueDate',
		'paymentTerms',
		'reverseCharge',
		'project',
		'lines',
	]);
});
