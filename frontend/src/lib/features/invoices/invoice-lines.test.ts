/**
 * Story 49-1c (T7, D5, D6, D7) — le type d'une ligne de facture à l'écran, et les
 * seules conversions entre l'API et l'état du formulaire.
 */
import { describe, expect, it } from 'vitest';
import {
	deplacerLigne,
	estChiffree,
	estEligiblePrixCatalogue,
	estLigneDeTexte,
	ligneAEnvoyer,
	ligneDepuisReponse,
	type LigneFormulaire,
} from './invoice-lines';
import type { InvoiceLineResponse } from './invoices.types';

function reponse(over: Partial<InvoiceLineResponse> = {}): InvoiceLineResponse {
	return {
		id: 1,
		invoiceId: 7,
		position: 0,
		description: 'Loyer',
		quantity: '2.0000',
		unitPrice: '1200.0000',
		vatRate: '8.10',
		lineTotal: '2400.0000',
		revenueAccountId: 42,
		createdAt: '2026-11-19T10:00:00',
		...over,
	};
}

const neutre = {
	quantity: '0.0000',
	unitPrice: '0.0000',
	vatRate: '0.00',
	lineTotal: '0.0000',
	revenueAccountId: null,
};

describe('estChiffree (D6)', () => {
	it('vrai pour un type absent et pour priced, faux pour comment et heading', () => {
		expect(estChiffree({})).toBe(true);
		expect(estChiffree({ lineType: undefined })).toBe(true);
		expect(estChiffree({ lineType: 'priced' })).toBe(true);
		expect(estChiffree({ lineType: 'comment' })).toBe(false);
		expect(estChiffree({ lineType: 'heading' })).toBe(false);
	});
});

describe('estLigneDeTexte (D7)', () => {
	it('comment et heading sont du texte ; priced et un type absent, non', () => {
		expect(estLigneDeTexte('comment')).toBe(true);
		expect(estLigneDeTexte('heading')).toBe(true);
		expect(estLigneDeTexte('priced')).toBe(false);
		expect(estLigneDeTexte(undefined)).toBe(false);
	});

	it('null vaut absent (revue P1, E-2) : ligne chiffrée, non du texte', () => {
		expect(estChiffree({ lineType: null })).toBe(true);
		expect(estLigneDeTexte(null)).toBe(false);
	});

	it('table de littéraux : chaque valeur a son attendu écrit à la main (revue P1 B-2, P2 B-1)', () => {
		// [valeur, estLigneDeTexte attendu, estChiffree attendu]
		const table: [unknown, boolean, boolean][] = [
			['priced', false, true],
			['comment', true, false],
			['heading', true, false],
			[undefined, false, true],
			[null, false, true],
			// Un type qu'un serveur plus récent ajouterait : du texte, jamais une ligne chiffrée.
			['quote', true, false],
		];
		for (const [valeur, texte, chiffree] of table) {
			expect(estLigneDeTexte(valeur as never), `estLigneDeTexte(${String(valeur)})`).toBe(texte);
			expect(estChiffree({ lineType: valeur as never }), `estChiffree(${String(valeur)})`).toBe(chiffree);
		}
	});
});

describe('ligneDepuisReponse (D5)', () => {
	it('une ligne chiffrée garde son type, ses montants lisibles et son compte', () => {
		expect(ligneDepuisReponse(reponse({ lineType: 'priced' }), 'k1')).toEqual({
			lineType: 'priced',
			description: 'Loyer',
			quantity: '2',
			unitPrice: '1200.00',
			vatRate: '8.10',
			revenueAccountId: 42,
			vatCodeId: null,
			priceType: 'net',
			_uiKey: 'k1',
		});
	});

	// Story 85-4b (AC-5) — le code et le type de la réponse sont relus ; un code relu est marqué
	// `read` (aucune proposition ne le touche), sans article (`_productId` absent : limite écrite).
	it('relit `vatCodeId` et `priceType` ; un code relu est « relu », sans article', () => {
		const l = ligneDepuisReponse(reponse({ lineType: 'priced', vatCodeId: 7, priceType: 'net' }), 'k5');
		expect(l.vatCodeId).toBe(7);
		expect(l.priceType).toBe('net');
		expect(l._codeSource).toBe('read');
		expect(l._productId).toBeUndefined();
	});

	it('une ligne sans lineType (données d’avant la 0.20.0) devient priced', () => {
		const l = ligneDepuisReponse(reponse(), 'k2');
		expect(l.lineType).toBe('priced');
		expect(l.quantity).toBe('2');
		expect(l.revenueAccountId).toBe(42);
	});

	it('un commentaire garde son type et son texte, sans montant ni compte', () => {
		expect(
			ligneDepuisReponse(
				reponse({ lineType: 'comment', description: 'Merci\nà bientôt', ...neutre }),
				'k3',
			),
		).toEqual({
			lineType: 'comment',
			description: 'Merci\nà bientôt',
			quantity: '',
			unitPrice: '',
			vatRate: '',
			revenueAccountId: null,
			vatCodeId: null,
			priceType: 'net',
			_uiKey: 'k3',
		});
	});

	it('une ligne heading relue reste heading (jamais convertie)', () => {
		const l = ligneDepuisReponse(reponse({ lineType: 'heading', description: 'Travaux', ...neutre }), 'k4');
		expect(l.lineType).toBe('heading');
		expect(l.description).toBe('Travaux');
	});
});

describe('ligneAEnvoyer (D3, D5)', () => {
	const base: LigneFormulaire = {
		lineType: 'priced',
		description: 'Loyer',
		quantity: '1',
		unitPrice: '1200.00',
		vatRate: '8.10',
		revenueAccountId: null,
		vatCodeId: null,
		priceType: 'net',
		_uiKey: 'k',
		_vatPlaceholder: false,
	};

	it('une ligne chiffrée : les champs d’avant la 0.20.0 plus lineType, code et type, sans clé d’interface', () => {
		expect(ligneAEnvoyer(base)).toEqual({
			lineType: 'priced',
			description: 'Loyer',
			quantity: '1',
			unitPrice: '1200.00',
			vatRate: '8.10',
			revenueAccountId: null,
			vatCodeId: null,
			priceType: 'net',
		});
	});

	// Story 85-4b (AC-4, AC-14, C-4b-10) — ce qui part : `vatCodeId` (le code affiché), `priceType`,
	// `productId` (l'article, transitoire) ; jamais `_productId`, `_pickedPrice`, `_provenance` ni
	// aucune clé d'écran. Le test (m) de la 70-1b-2 (égalité stricte avec une ligne sans ces champs)
	// se lit désormais : égale, au `productId` près.
	it('envoie `vatCodeId`, `priceType`, `productId` ; jamais `_productId`, `_pickedPrice` ni `_provenance`', () => {
		const ecran = {
			...base,
			vatCodeId: 4,
			_productId: 9,
			_pickedPrice: '1200.00',
			_provenance: 'article' as const,
			_codeSource: 'proposed' as const,
			_propositionNonPosee: null,
		};
		const part = ligneAEnvoyer(ecran);
		expect(part).toStrictEqual({
			lineType: 'priced',
			description: 'Loyer',
			quantity: '1',
			unitPrice: '1200.00',
			vatRate: '8.10',
			revenueAccountId: null,
			vatCodeId: 4,
			priceType: 'net',
			productId: 9,
		});
		const sansArticle = ligneAEnvoyer({ ...ecran, _productId: undefined });
		const attendu: Record<string, unknown> = { ...part };
		delete attendu.productId;
		expect(sansArticle).toStrictEqual(attendu);
		expect('productId' in sansArticle).toBe(false);
		for (const cle of Object.keys(part)) expect(cle.startsWith('_')).toBe(false);
	});

	it('une ligne de texte ne porte ni code, ni type, ni article', () => {
		const t = ligneAEnvoyer({ ...base, lineType: 'comment', description: 'Merci', vatCodeId: 4, _productId: 9 });
		expect(t).toStrictEqual({ lineType: 'comment', description: 'Merci' });
	});

	it('un commentaire : { lineType, description } exactement, même avec des champs de montant remplis', () => {
		expect(
			ligneAEnvoyer({
				...base,
				lineType: 'comment',
				description: 'Merci',
				quantity: '3',
				unitPrice: '9.00',
				vatRate: '8.10',
				revenueAccountId: 7,
			}),
		).toEqual({ lineType: 'comment', description: 'Merci' });
	});

	it('une ligne heading part heading', () => {
		expect(ligneAEnvoyer({ ...base, lineType: 'heading', description: 'Travaux' })).toEqual({
			lineType: 'heading',
			description: 'Travaux',
		});
	});
});

describe('deplacerLigne (Story 49-2, D4)', () => {
	const a = { id: 'a' };
	const b = { id: 'b' };
	const c = { id: 'c' };

	it('descend une ligne du milieu', () => {
		const entree = [a, b, c];
		const sortie = deplacerLigne(entree, 1, 1);
		expect(sortie.map((x) => x.id)).toEqual(['a', 'c', 'b']);
	});

	it('monte une ligne du milieu', () => {
		expect(deplacerLigne([a, b, c], 1, -1).map((x) => x.id)).toEqual(['b', 'a', 'c']);
	});

	it('monte la dernière et descend la première', () => {
		expect(deplacerLigne([a, b, c], 2, -1).map((x) => x.id)).toEqual(['a', 'c', 'b']);
		expect(deplacerLigne([a, b, c], 0, 1).map((x) => x.id)).toEqual(['b', 'a', 'c']);
	});

	it('rend une copie inchangée aux deux bornes', () => {
		const entree = [a, b, c];
		for (const [i, sens] of [
			[0, -1],
			[2, 1],
		] as const) {
			const sortie = deplacerLigne(entree, i, sens);
			expect(sortie).not.toBe(entree);
			expect(sortie.map((x) => x.id)).toEqual(['a', 'b', 'c']);
		}
	});

	it('rend une copie inchangée pour un index hors bornes', () => {
		for (const i of [-1, 3, 99, 1.5, Number.NaN]) {
			const sortie = deplacerLigne([a, b, c], i, 1);
			expect(sortie.map((x) => x.id)).toEqual(['a', 'b', 'c']);
			expect(deplacerLigne([a, b, c], i, -1).map((x) => x.id)).toEqual(['a', 'b', 'c']);
		}
	});

	it("traite un tableau d'une ligne et un tableau vide", () => {
		expect(deplacerLigne([a], 0, 1)).toEqual([a]);
		expect(deplacerLigne([a], 0, -1)).toEqual([a]);
		expect(deplacerLigne([], 0, 1)).toEqual([]);
	});

	it('rend un tableau neuf des mêmes objets, sans modifier celui reçu', () => {
		const entree = [a, b, c];
		const sortie = deplacerLigne(entree, 0, 1);
		expect(sortie).not.toBe(entree);
		expect(entree).toEqual([a, b, c]);
		expect(entree[0]).toBe(a);
		expect(entree[1]).toBe(b);
		expect(sortie[0]).toBe(b);
		expect(sortie[1]).toBe(a);
		expect(sortie[2]).toBe(c);
	});
});

// Story 70-1b-3 (#1832, AC-1 (m) et (m')) — le lien ligne -> article, à l'écran seulement, et
// l'éligibilité du bouton « Prix du catalogue à cette date ».
describe('lien ligne → article et éligibilité (70-1b-3)', () => {
	const prise: LigneFormulaire = {
		lineType: 'priced',
		description: 'Loyer, objet A',
		quantity: '1',
		unitPrice: '1000.00',
		vatRate: '8.10',
		revenueAccountId: null,
		vatCodeId: null,
		priceType: 'net',
		_uiKey: 'k',
		_productId: 501,
		_pickedPrice: '1000.00',
	};

	// Reprise de main (v0.29.0) : depuis la 85-4b, l'article part en `productId` (transitoire,
	// pour la proposition du code TVA) ; `_productId` et `_pickedPrice`, eux, ne partent jamais.
	it('(m) _productId et _pickedPrice ne partent jamais au serveur (toStrictEqual, au productId près)', () => {
		const { _productId, _pickedPrice, ...sans } = prise;
		expect(_productId).toBe(501);
		expect(_pickedPrice).toBe('1000.00');
		expect(ligneAEnvoyer(prise)).toStrictEqual({ ...ligneAEnvoyer(sans), productId: 501 });
		expect(Object.keys(ligneAEnvoyer(prise))).not.toContain('_productId');
		expect(Object.keys(ligneAEnvoyer(prise))).not.toContain('_pickedPrice');
	});

	it('(m) une ligne relue du serveur ne pose aucun lien', () => {
		const l = ligneDepuisReponse(reponse(), 'k2');
		expect(l._productId).toBeUndefined();
		expect(l._pickedPrice).toBeUndefined();
		expect(estEligiblePrixCatalogue(l)).toBe(false);
	});

	it('(m\') prise au catalogue, prix intact : éligible', () => {
		expect(estEligiblePrixCatalogue(prise)).toBe(true);
	});

	it('(m\') prix retapé : inéligible ; remis à la valeur d’origine : redevient éligible (c)', () => {
		expect(estEligiblePrixCatalogue({ ...prise, unitPrice: '1050' })).toBe(false);
		expect(estEligiblePrixCatalogue({ ...prise, unitPrice: '1000.00' })).toBe(true);
	});

	it('(m\') le même montant écrit autrement reste éligible (c\')', () => {
		expect(estEligiblePrixCatalogue({ ...prise, unitPrice: "1'000" })).toBe(true);
		expect(estEligiblePrixCatalogue({ ...prise, unitPrice: '1000' })).toBe(true);
	});

	it('(m\') la description ne compte pas (d)', () => {
		expect(estEligiblePrixCatalogue({ ...prise, description: 'Loyer janvier' })).toBe(true);
	});

	it('(m\') ligne libre ou de commentaire : jamais éligible (e)', () => {
		expect(estEligiblePrixCatalogue({ ...prise, lineType: 'comment' })).toBe(false);
		expect(estEligiblePrixCatalogue({ ...prise, lineType: 'heading' })).toBe(false);
	});

	it('(m\') prix vide, ambigu, illisible : inéligible, sans exception', () => {
		for (const unitPrice of ['', '   ', '1.250', 'abc', '1,2,3']) {
			expect(estEligiblePrixCatalogue({ ...prise, unitPrice }), unitPrice).toBe(false);
		}
	});

	it('(m\') lien absent, ou prix pris non posé : inéligible', () => {
		const { _productId, ...sansId } = prise;
		expect(_productId).toBe(501);
		expect(estEligiblePrixCatalogue(sansId)).toBe(false);
		expect(estEligiblePrixCatalogue({ ...prise, _pickedPrice: null })).toBe(false);
		const { _pickedPrice, ...sansPrix } = prise;
		expect(_pickedPrice).toBe('1000.00');
		expect(estEligiblePrixCatalogue(sansPrix)).toBe(false);
	});
});
