/**
 * Story 85-4b (AC-8, C-4b-5, C-4b-17) — la table des avertissements d'une écriture de document et
 * le mécanisme qui les retient le temps d'un passage de page.
 *
 * Le double d'`i18nMsg` substitue les arguments dans le repli français : chaque texte est vérifié.
 */
import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		const brut = k === 'vat-code-std-tva' ? 'Ventes au taux normal' : fallback;
		return args ? brut.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : brut;
	},
}));

import {
	INVOICE_WARNING_LABELS,
	NOT_CODED_REASON_LABELS,
	texteDAvertissement,
	type DocumentWarning,
} from './invoice-warnings';
import { formatInvoiceTotal } from './invoice-helpers';
import { clePiece, prendre, retenir } from './invoice-warnings.svelte';
import { aLaDate, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');
const CTX = { locale: 'fr-CH', codes: JEU, country: 'DE' };

// Story 85-6b2 (AC-1, AC-4, C-6b2-4, C-6b2-7) — les trois avertissements de la case d'autoliquidation
// (85-6b1 AC-8) : variante par `details.case`, positions des lignes jointes, aucun pays nommé.
describe('avertissements de l’autoliquidation (AC-4)', () => {
	it('REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT : un texte par cas, sans pays ni code technique', () => {
		const w = (c: string): DocumentWarning => ({ code: 'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT', details: { case: c } });
		const inconnu = texteDAvertissement(w('country_unknown'), CTX);
		const horsUe = texteDAvertissement(w('country_not_eu'), CTX);
		const sansNumero = texteDAvertissement(w('no_vat_number'), CTX);
		expect(inconnu).toContain('pays du client est inconnu');
		expect(horsUe).toContain('hors de l’Union européenne');
		expect(sansNumero).toContain('pas de numéro TVA');
		for (const t of [inconnu, horsUe, sansNumero]) {
			expect(t).toContain('autoliquidation par le preneur');
			expect(t).not.toContain('REVERSE_CHARGE');
			expect(t).not.toContain('DE');
		}
		// Un cas inconnu : le repli brut, rien ne se perd.
		expect(texteDAvertissement(w('autre'), CTX)).toContain('REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT');
		expect(texteDAvertissement(w('autre'), CTX)).toContain('autre');
	});

	it('REVERSE_CHARGE_CODE_UNCHECKED : positions jointes, texte neutre (case non proposée comprise)', () => {
		const t = texteDAvertissement({ code: 'REVERSE_CHARGE_CODE_UNCHECKED', details: { lines: [1, 3] } }, CTX);
		expect(t).toContain('1, 3');
		expect(t).toContain('la case n’est pas cochée');
		expect(t).toContain('Vérifiez le client ou le code');
		expect(t).not.toMatch(/décoché/);
	});

	it('REVERSE_CHARGE_WITH_SWISS_VAT : positions jointes', () => {
		const t = texteDAvertissement({ code: 'REVERSE_CHARGE_WITH_SWISS_VAT', details: { lines: [2] } }, CTX);
		expect(t).toContain('(lignes : 2)');
		expect(t).toContain('TVA suisse');
	});

	it('VAT_DEFERRED_RESTORED_AFTER_TRANSITION : montant, année et période (87-6a1, revue P1, M-3)', () => {
		const t = texteDAvertissement(
			{ code: 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION', details: { tax: '40.50', year: 2028, period: 1 } },
			CTX,
		);
		expect(t).toBe(
			"Cette opération porte 40.50 de TVA au compte différé après la transition vers les contre-prestations convenues de 2028 : cette TVA sera déclarée à la période de son règlement, et non à la période 1 de 2028. N'écrivez aucune correction à la main, le règlement la compterait une seconde fois ; faites vérifier ce point (manuel utilisateur, § « Limites connues des contre-prestations reçues »). Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la première période de 2028 : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon, faites vérifier ce point.",
		);
	});

	it('VAT_TRANSITION_REGULARIZATION_REVERSED : numéro, année et date suisse', () => {
		expect(
			texteDAvertissement(
				{ code: 'VAT_TRANSITION_REGULARIZATION_REVERSED', details: { entryNumber: 42, year: 2027, date: '2027-05-10' } },
				CTX,
			),
		).toBe(
			'L’écriture n° 42 de la transition TVA 2027, qui régularisait l’opération annulée, a été contre-passée avec elle, au 10.05.2027.',
		);
	});

	it('VAT_TRANSITION_TO_RECONFIRM : l’année et le geste', () => {
		const t = texteDAvertissement({ code: 'VAT_TRANSITION_TO_RECONFIRM', details: { year: 2027 } }, CTX);
		expect(t).toContain('La transition TVA 2027 a été confirmée après l’opération annulée');
		expect(t).toContain('Contre-passez toutes les écritures de cette transition, puis confirmez-la de nouveau');
	});

	// Story 87-6c (AC-11) — le côté se nomme pour une facture fournisseur, jamais pour une facture client.
	const remis = (side?: string): DocumentWarning => ({
		code: 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION',
		details: { tax: '81.00', year: 2028, period: 1, ...(side ? { side } : {}) },
	});
	const texteNeutre = texteDAvertissement(remis(), CTX);
	const FOURNISSEUR = { ...CTX, piece: 'supplier-invoice' as const };

	it('facture fournisseur, un côté : « Impôt préalable — » devant le texte (87-6c, AC-11)', () => {
		expect(texteDAvertissement(remis('purchase'), FOURNISSEUR)).toBe(`Impôt préalable — ${texteNeutre}`);
	});

	it('facture fournisseur, deux côtés : chacun son nom, même texte (87-6c, AC-11)', () => {
		expect(texteDAvertissement(remis('sale'), FOURNISSEUR)).toBe(`Impôt sur les acquisitions — ${texteNeutre}`);
		expect(texteDAvertissement(remis('purchase'), FOURNISSEUR)).toBe(`Impôt préalable — ${texteNeutre}`);
	});

	it('facture client : aucun nom de côté, même avec `side` (mutation : nom posé pour une facture client)', () => {
		expect(texteDAvertissement(remis('sale'), CTX)).toBe(texteNeutre);
		expect(texteDAvertissement(remis('purchase'), CTX)).toBe(texteNeutre);
	});

	it('facture fournisseur sans `side` ou d’un côté inconnu : le texte seul, rien de perdu (87-6c, AC-11)', () => {
		expect(texteDAvertissement(remis(), FOURNISSEUR)).toBe(texteNeutre);
		expect(texteDAvertissement(remis('other'), FOURNISSEUR)).toBe(texteNeutre);
	});

	it('les cinq entrées sont à la table', () => {
		for (const k of [
			'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/country_unknown',
			'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/country_not_eu',
			'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/no_vat_number',
			'REVERSE_CHARGE_CODE_UNCHECKED',
			'REVERSE_CHARGE_WITH_SWISS_VAT',
		]) {
			expect(INVOICE_WARNING_LABELS[k], k).toBeDefined();
		}
	});
});

describe('texteDAvertissement (AC-8)', () => {
	it('VAT_RATE_FROM_CODE : la ligne, le taux envoyé et le taux appliqué, écrits par la locale', () => {
		const w: DocumentWarning = { code: 'VAT_RATE_FROM_CODE', line: 2, details: { sent: 7.7, applied: 8.1, vatCodeId: 1 } };
		expect(texteDAvertissement(w, CTX)).toBe(
			'Ligne 2 : le taux 7,7 % a été remplacé par 8,1 %, celui de son code TVA à la date.',
		);
		expect(texteDAvertissement(w, { ...CTX, locale: 'de-CH' })).toContain('7.7 %');
	});

	it('VAT_CODE_PROPOSAL_NOT_APPLIED : le code proposé nommé, les deux taux, la ligne restée sans code', () => {
		const tva = par(JEU, 'TVA');
		const w: DocumentWarning = {
			code: 'VAT_CODE_PROPOSAL_NOT_APPLIED',
			line: 1,
			details: { proposedVatCodeId: tva.id, source: 'account', sent: 2.6, codeRate: 8.1 },
		};
		expect(texteDAvertissement(w, CTX)).toBe(
			// Revue P1, L1 : le nom seul, le taux proposé écrit une fois.
			'Ligne 1 : le code proposé Ventes au taux normal (8,1 %) n’a pas été posé, le taux de la ligne (2,6 %) diffère. La ligne est restée sans code : codez-la avant la validation.',
		);
		const sansTaux = { ...w, details: { ...w.details, codeRate: null } };
		expect(texteDAvertissement(sansTaux, CTX)).toContain('le code proposé Ventes au taux normal');
		expect(texteDAvertissement(sansTaux, CTX)).not.toContain('() ');
	});

	it('VAT_CODE_COUNTRY_MISMATCH : la ligne, le cas et le pays du client', () => {
		const dom = { code: 'VAT_CODE_COUNTRY_MISMATCH', line: 3, details: { case: 'domestic_customer' } };
		expect(texteDAvertissement(dom, { ...CTX, country: 'CH' })).toBe(
			'Ligne 3 : code d’exportation ou de prestation à l’étranger pour un client en CH. Vérifiez le code de la ligne.',
		);
		const etr = { code: 'VAT_CODE_COUNTRY_MISMATCH', line: 1, details: { case: 'foreign_customer_with_vat_number' } };
		expect(texteDAvertissement(etr, CTX)).toContain('pour un client en DE qui a un numéro TVA');
		// Le pays posé par le geste qui a retenu l'avertissement l'emporte sur le contexte.
		expect(texteDAvertissement({ ...etr, country: 'FR' }, CTX)).toContain('pour un client en FR');
	});

	it('VAT_RATE_MISSING_AT_DATE (forme de l’Epic 81) et VAT_AMOUNT_DEVIATION', () => {
		expect(texteDAvertissement({ code: 'VAT_RATE_MISSING_AT_DATE', line: 1, category: 'normal' }, CTX)).toContain(
			'catégorie de taux normal',
		);
		expect(
			texteDAvertissement({ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '8.15' }, CTX),
		).toBe('Ligne 2 : la TVA (8.15) s’écarte de la base × le taux (8.10).');
	});

	it('avertissements d’un article (sans `line`) : la phrase sans « Ligne — » (revue P1, L2)', () => {
		expect(texteDAvertissement({ code: 'VAT_RATE_FROM_CODE', details: { sent: 7.7, applied: 8.1 } }, CTX)).toBe(
			'Le taux 7,7 % a été remplacé par 8,1 %, celui du code TVA à la date.',
		);
		expect(texteDAvertissement({ code: 'VAT_RATE_MISSING_AT_DATE', category: 'normal' }, CTX)).toBe(
			'La catégorie de taux normal du code n’a aucun taux à cette date ; le taux saisi est gardé.',
		);
		// Une ligne connue garde sa phrase « Ligne n ».
		expect(texteDAvertissement({ code: 'VAT_RATE_MISSING_AT_DATE', line: 2, category: 'normal' }, CTX)).toMatch(/^Ligne 2 : /);
	});

	it('VAT_DOCUMENT_NOT_CODED : une phrase par raison, sans numéro d’epic', () => {
		// Story 86-4b (AC-4) : `net_tax_rate` et `flat_rate` retirées (TDFN et forfait convenus sont
		// servis) ; `received` reste.
		for (const reason of ['received']) {
			const t = texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason } }, CTX);
			expect(t).toContain('la facture s’écrit sans code TVA');
		}
		for (const reason of Object.keys(NOT_CODED_REASON_LABELS)) {
			const t = texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason } }, CTX);
			expect(t).not.toMatch(/epic|8[5-7]-/i);
		}
		// Story 85-5 (AC-11 c) : les raisons de l'avoir et du solde.
		expect(Object.keys(NOT_CODED_REASON_LABELS).sort()).toEqual([
			'code_unusable/account',
			'code_unusable/code',
			'code_unusable/expense',
			'expense_nature_account',
			'origin_not_coded',
			'purchase_code_on_sale',
			'received',
			'sale_method_differs',
			'sale_method_differs/separate_vat',
			'sale_method_differs/tdfn',
			'untaxed_part',
		]);
	});

	it('Story 87-1b (AC-7) — `received` gardée, reformulée pour la TDFN et le forfait en reçu (mutation 11)', () => {
		expect(NOT_CODED_REASON_LABELS.received).toBeDefined();
		const t = texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'received' } }, CTX);
		expect(t).toContain('dette fiscale nette');
		expect(t).toContain('taux forfaitaire');
		expect(t).toContain('contre-prestations reçues');
		// La méthode effective en reçu est servie (87-1a) : le texte n'en parle pas.
		expect(t).not.toMatch(/effective/i);
		// Une raison inconnue d'un code connu : son jeton brut, sans planter.
		expect(
			texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'raison_inconnue' } }, CTX),
		).toContain('raison_inconnue');
	});

	it('Story 85-8a1 — la raison du repli d’un code d’achat sur la vente', () => {
		const t = texteDAvertissement(
			{ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'purchase_code_on_sale' } },
			CTX,
		);
		expect(t).toContain('code d’achat ou d’acquisition');
		expect(t).toContain('chiffre 235');
		expect(t).toContain('Recodez la vente avec un code de vente');
	});

	it('Story 85-5 — les raisons d’une diminution : origine, codes des parts sans TVA', () => {
		expect(
			texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'origin_not_coded' } }, CTX),
		).toContain('La facture d’origine n’est pas codée');
		const exportation = par(JEU, 'EXPORT');
		const t = texteDAvertissement(
			{ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'untaxed_part', codeIds: [exportation.id, 99999] } },
			CTX,
		);
		expect(t).toContain('#99999');
		expect(t).not.toContain(`#${exportation.id}`);
		expect(t).toContain('compte de charge');
		// Revue de code P2 (L-1) : le décompte sera faux, et comment le corriger.
		expect(t).toContain('resteront trop élevés de ce montant');
		expect(t).toContain('compte de diminution de produit');
		expect(t).toContain('écriture manuelle codée');
		// Revue de code P3 (L1) : la désignation est un geste d'administrateur.
		expect(t).toContain('Demandez à un administrateur');
		// Le chiffre du code de la vente n'est pas écrit en dur (221, 230… selon le code).
		expect(t).not.toMatch(/\b2[1-3]\d\b/);
	});

	// Revue de code P1 (M2, charte ME6, esprit de #1924) : une phrase par famille de refus, sans
	// constante technique, avec le recours d'un administrateur.
	it('Story 85-5 — `code_unusable` : la cause dite par famille, jamais la constante (mutation : refus affiché)', () => {
		const texte = (refusal: string) =>
			texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'code_unusable', refusal } }, CTX);
		for (const refusal of ['VAT_CODE_INACTIVE', 'VAT_CODE_NOT_REGISTERED', 'VAT_CODE_NOT_VALID_FOR_METHOD']) {
			expect(texte(refusal)).toContain('Un code TVA de la vente n’est plus utilisable');
		}
		expect(texte('VAT_SALE_CODE_ON_EXPENSE_DEBIT')).toContain('devenu un compte de charge');
		// Revue de code P3 (L8) : un compte de l'écriture (pour un solde, celui de la nature).
		expect(texte('VAT_BASE_LINE_ON_VAT_ACCOUNT')).toContain('Un compte de l’écriture ne peut plus porter');
		for (const refusal of [
			'VAT_CODE_INACTIVE',
			'VAT_SALE_CODE_ON_EXPENSE_DEBIT',
			'VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT',
		]) {
			expect(texte(refusal)).not.toMatch(/VAT_[A-Z_]+/);
			expect(texte(refusal)).toContain('administrateur');
		}
	});

	it('une raison inconnue d’un code connu : son jeton brut et son `details`, sans planter (C-4b-17)', () => {
		// Story 86-4b : `sale_method_differs` et `expense_nature_account` sont connues depuis ;
		// une raison encore inconnue (et une raison retirée) garde le repli brut.
		for (const reason of ['raison_future', 'net_tax_rate']) {
			const w = { code: 'VAT_DOCUMENT_NOT_CODED', details: { reason, saleForm: 'x' } };
			const t = texteDAvertissement(w, CTX);
			expect(t).toContain(reason);
			expect(t).toContain('"saleForm":"x"');
		}
		expect(texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED' }, CTX)).toContain('VAT_DOCUMENT_NOT_CODED');
	});

	it('un code inconnu : son code et son `details`, jamais perdu', () => {
		const t = texteDAvertissement({ code: 'VAT_SOMETHING_NEW', line: 4, details: { a: 1 } }, CTX);
		expect(t).toBe('VAT_SOMETHING_NEW {"a":1}');
	});

	it('la table nomme les cinq codes de ligne et ses variantes', () => {
		expect(Object.keys(INVOICE_WARNING_LABELS).sort()).toEqual(
			[
				'VAT_AMOUNT_DEVIATION',
				// Story 85-7b : le fournisseur étranger d'un achat sans impôt préalable.
				'VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX',
				// Story 85-7b (revue P1 M6) : les avertissements de groupe de la fiche fournisseur.
				'VAT_AMOUNT_DEVIATION/group',
				'VAT_RATE_MISSING_AT_DATE/group',
				'VAT_CODE_COUNTRY_MISMATCH/domestic_customer',
				'VAT_CODE_COUNTRY_MISMATCH/foreign_customer_with_vat_number',
				'VAT_CODE_PROPOSAL_NOT_APPLIED',
				'VAT_CODE_PROPOSAL_NOT_APPLIED/no_rate',
				'VAT_RATE_FROM_CODE',
				'VAT_RATE_FROM_CODE/no_line',
				'VAT_RATE_MISSING_AT_DATE',
				'VAT_RATE_MISSING_AT_DATE/no_line',
				// Story 85-6b2 (AC-4) : la case d'autoliquidation, trois cas du client et deux codes.
				'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/country_unknown',
				'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/country_not_eu',
				'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/no_vat_number',
				'REVERSE_CHARGE_CODE_UNCHECKED',
				'REVERSE_CHARGE_WITH_SWISS_VAT',
				// Story 87-6a1 (revue P1, M-3).
				'VAT_DEFERRED_RESTORED_AFTER_TRANSITION',
				'VAT_TRANSITION_REGULARIZATION_REVERSED',
				'VAT_TRANSITION_TO_RECONFIRM',
				// Story 87-6c (AC-11) : le côté, nommé pour une facture fournisseur.
				'VAT_DEFERRED_RESTORED_AFTER_TRANSITION/purchase',
				'VAT_DEFERRED_RESTORED_AFTER_TRANSITION/sale',
				// Story 87-8 : le statut TVA de la facture validée, une raison par entrée.
				'VAT_STATUS_TO_CONFIRM/not_registered',
				'VAT_STATUS_TO_CONFIRM/year_not_set',
				// Story 115-3b (#1609) : la facture émise ailleurs.
				'INVOICE_EXTERNAL_VAT_DIFFERENCE',
				'INVOICE_ORIGINAL_PDF_MISSING',
			].sort(),
		);
	});
});

// Story 115-3b (#1609) — la facture émise ailleurs, créée par l'API.
describe('texteDAvertissement — facture émise ailleurs (115-3b)', () => {
	it('l’écart de TVA donne les deux montants, l’original le premier', () => {
		const w: DocumentWarning = {
			code: 'INVOICE_EXTERNAL_VAT_DIFFERENCE',
			details: { vatTotal: '1002.46', computedVat: '1002.45' },
		};
		const t = texteDAvertissement(w, CTX);
		expect(t).toContain(`origine (CHF ${formatInvoiceTotal('1002.46')})`);
		expect(t).toContain(`calcule (CHF ${formatInvoiceTotal('1002.45')})`);
	});

	it('l’original absent invite à le joindre', () => {
		expect(texteDAvertissement({ code: 'INVOICE_ORIGINAL_PDF_MISSING' }, CTX)).toContain('Joignez-le');
	});
});

// Story 85-7b (AC-12) — les cas de la facture fournisseur, dans la même table.
describe('texteDAvertissement — facture fournisseur (85-7b, AC-12)', () => {
	it('VAT_AMOUNT_DEVIATION de ligne : montants lus dans `details`', () => {
		const w: DocumentWarning = { code: 'VAT_AMOUNT_DEVIATION', line: 2, details: { expected: '8.10', found: '0.00' } };
		expect(texteDAvertissement(w, CTX)).toBe('Ligne 2 : la TVA (0.00) s’écarte de la base × le taux (8.10).');
	});

	it('VAT_AMOUNT_DEVIATION de groupe (validation) : la forme de l’écriture, montants au premier niveau', () => {
		const w: DocumentWarning = { code: 'VAT_AMOUNT_DEVIATION', line: 4, group: 2, expected: '8.10', found: '8.12' };
		const t = texteDAvertissement(w, CTX);
		expect(t).toContain('8.12');
		expect(t).toContain('8.10');
		// Sans pièce nommée (facture client, 85-4b) : le texte d'avant, inchangé.
		expect(t).toBe('Ligne 4 : la TVA (8.12) s’écarte de la base × le taux (8.10).');
	});

	it('revue P1 M6 — sur la fiche fournisseur, un avertissement de groupe se dit par son groupe, jamais comme une ligne de la pièce (mutation)', () => {
		const ecart: DocumentWarning = { code: 'VAT_AMOUNT_DEVIATION', line: 4, group: 2, expected: '2.03', found: '0.00' };
		// Revue P2 L3 : le groupe est nommé par le code qu'il porte (table de la fiche), sinon « #N ».
		const groupes = { 2: 'Achat à moitié déductible, 8,1 % (D50 · 400)' };
		const t = texteDAvertissement(ecart, { ...CTX, piece: 'supplier-invoice', groupes });
		expect(t).toBe(
			'Écriture d’achat, code TVA Achat à moitié déductible, 8,1 % (D50 · 400) : la TVA (0.00) s’écarte de la base × le taux (2.03).',
		);
		expect(t).not.toContain('Ligne');
		expect(texteDAvertissement(ecart, { ...CTX, piece: 'supplier-invoice' })).toContain('code TVA #2');
		const sansTaux: DocumentWarning = { code: 'VAT_RATE_MISSING_AT_DATE', line: 3, group: 1, category: 'normal' };
		expect(texteDAvertissement(sansTaux, { ...CTX, piece: 'supplier-invoice' })).toContain('code TVA #1');
		// L'écart de LIGNE (sans `group`) garde « Ligne N » : sa position est celle de la pièce.
		const deLigne: DocumentWarning = { code: 'VAT_AMOUNT_DEVIATION', line: 2, details: { expected: '8.10', found: '0.00' } };
		expect(texteDAvertissement(deLigne, { ...CTX, piece: 'supplier-invoice' })).toContain('Ligne 2');
	});

	it('VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX : la ligne, l’impôt sur les acquisitions peut-être dû', () => {
		const t = texteDAvertissement({ code: 'VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX', line: 3 }, CTX);
		expect(t).toContain('Ligne 3');
		expect(t).toContain('impôt sur les acquisitions');
	});

	it('VAT_DOCUMENT_NOT_CODED et `uncountedLines` : une phrase par ligne, qui nomme la position et la forme (mutation)', () => {
		const w: DocumentWarning = {
			code: 'VAT_DOCUMENT_NOT_CODED',
			details: {
				reason: 'received',
				uncountedLines: [
					{ position: 2, form: 'acquisition' },
					{ position: 4, form: 'vat_only' },
				],
			},
		};
		const t = texteDAvertissement(w, CTX);
		expect(t).toContain('contre-prestations reçues');
		expect(t).toContain('Ligne 2 (acquisition) : écrite comme une charge ordinaire, sans impôt sur les acquisitions ni déduction.');
		expect(t).toContain('Ligne 4 (TVA d’importation) : écrite comme une charge ordinaire, sans impôt sur les acquisitions ni déduction.');
	});

	it('`uncountedLines` d’une forme inconnue : rien ne se perd (jeton brut)', () => {
		const w: DocumentWarning = {
			code: 'VAT_DOCUMENT_NOT_CODED',
			details: { reason: 'received', uncountedLines: [{ position: 1, form: 'autre' }] },
		};
		expect(texteDAvertissement(w, CTX)).toContain('autre');
	});
});

describe('mécanisme d’avertissements retenus (C-4b-5)', () => {
	it('retenir puis prendre une fois, par clé de pièce ; une autre pièce n’est pas touchée', () => {
		const w = [{ code: 'VAT_RATE_FROM_CODE', line: 1 }];
		retenir(clePiece('invoice', 12), w);
		retenir(clePiece('credit-note', 12), [{ code: 'X' }]);
		expect(clePiece('invoice', 12)).toBe('invoice:12');
		expect(prendre('invoice:12')).toEqual(w);
		expect(prendre('invoice:12')).toEqual([]);
		expect(prendre('credit-note:12')).toEqual([{ code: 'X' }]);
	});

	it('une liste vide ou absente efface ce qui était retenu', () => {
		retenir('invoice:5', [{ code: 'X' }]);
		retenir('invoice:5', []);
		expect(prendre('invoice:5')).toEqual([]);
		retenir('invoice:6', [{ code: 'X' }]);
		retenir('invoice:6', undefined);
		expect(prendre('invoice:6')).toEqual([]);
	});
});
