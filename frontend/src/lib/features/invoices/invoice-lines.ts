/**
 * Les lignes d'une facture client à l'écran (Story 49-1c, #1242) : le type
 * d'une ligne, et **les seules** conversions entre l'API et l'état du
 * formulaire de facture.
 *
 * Pourquoi un module : avant la 49-1c, deux sites d'`InvoiceForm.svelte`
 * recopiaient les champs d'une ligne relue à la main (ouverture du brouillon,
 * rechargement après un conflit de version). Un champ oublié dans l'un d'eux
 * ne se voyait qu'après un conflit (avertissement de la Story 16-1a) ; un
 * `lineType` oublié ferait redevenir chiffrée une ligne de commentaire, que le
 * serveur refuserait pour sa quantité nulle. Les deux relectures passent donc
 * par `ligneDepuisReponse`, et l'envoi par `ligneAEnvoyer`.
 */

import type {
	CreateInvoiceLineRequest,
	InvoiceLineResponse,
	InvoiceLineType,
} from './invoices.types';
import { readableAmount } from '$lib/features/supplier-invoices/supplier-invoice-form';
import Big from 'big.js';
import type { TypeDePrix } from '$lib/features/products/price-type';
import type { ProvenanceDuCode } from '$lib/features/vat-codes/vat-code-select';
import { unitPriceFieldValue, unitPricePayload } from './unit-price';
import { estChiffree, estLigneDeTexte } from './invoice-line-type';

export { estChiffree, estLigneDeTexte };

/**
 * L'état d'une ligne dans le formulaire de facture (D5). Les champs de montant
 * restent des `string` (ceux des champs de saisie) ; une ligne de texte y porte
 * `''`, jamais envoyé (`ligneAEnvoyer`).
 */
export type LigneFormulaire = {
	lineType: InvoiceLineType;
	description: string;
	quantity: string;
	unitPrice: string;
	vatRate: string;
	/** `null` = suivre le compte de produit par défaut de la société. */
	revenueAccountId: number | null;
	/**
	 * Story 85-4b (AC-4, AC-5) — le code TVA **affiché** dans la colonne (proposé et placé, ou
	 * choisi), `null` pour une colonne vide. C'est lui qui part (C-4b-10).
	 */
	vatCodeId: number | null;
	/** Story 85-4b (AC-5) — le type de prix : celui de l'article, `net` pour une ligne libre. */
	priceType: TypeDePrix;
	/** Identifiant d'interface stable ; jamais envoyé au serveur. */
	_uiKey: string;
	/** Taux provisoire posé avant la résolution des taux actifs (v0172, #882). */
	_vatPlaceholder?: boolean;
	/**
	 * Story 70-1b-3 (#1832) et 85-4b (AC-4) — l'article d'où la ligne a été prise au catalogue
	 * (E2 de 70-1b-2). Il part sous la clé `productId` (85-4b), jamais sous celle-ci. Absent pour
	 * une ligne libre, un commentaire et toute ligne relue du serveur (la ligne enregistrée ne garde
	 * pas son article, DP11 ; limite écrite au manuel).
	 */
	_productId?: number;
	/**
	 * Story 70-1b-3 — la charge du prix tel qu'écrit à la dernière prise au catalogue ou mise à
	 * jour par le bouton (`unitPricePayload` du champ) ; `null` ou absent : « non posé ». Jamais
	 * envoyée.
	 */
	_pickedPrice?: string | null;
	/**
	 * Story 85-4b (AC-4) — d'où vient le code : `proposed` (placé par une proposition, re-proposé
	 * quand le compte, l'article ou la date changent), `chosen` (choisi par l'utilisateur, jamais
	 * remplacé), `read` (relu d'un brouillon, jamais re-proposé). Absent : aucun code venu d'ailleurs.
	 */
	_codeSource?: 'proposed' | 'chosen' | 'read';
	/** Story 85-4b (AC-4) — la provenance d'un code proposé (`article`, `account`, `equivalence`). */
	_provenance?: ProvenanceDuCode;
	/**
	 * Story 85-4b (AC-4, C-4b-11) — une proposition **non posée** : son taux à la date diffère de
	 * celui de la ligne. Montrée sous la ligne avec « Appliquer » ; `null` ou absente sinon.
	 */
	_propositionNonPosee?: { vatCodeId: number; rate: string } | null;
};

/**
 * Story 70-1b-3 (DP17) — la ligne est-elle concernée par le bouton « Prix du catalogue à cette
 * date » ? Une ligne **chiffrée**, prise au catalogue (`_productId` et `_pickedPrice` posés) et
 * dont le prix n'a **pas été retapé** : la charge du prix affiché égale `_pickedPrice`, comparées
 * en `Big` (« 1'000 » sur « 1000.00 » n'est pas retapé ; une ligne retapée puis remise à la
 * valeur d'origine redevient éligible). Une saisie vide, ambiguë ou illisible rend la ligne
 * inéligible. **La description ne compte pas.**
 */
export function estEligiblePrixCatalogue(l: LigneFormulaire): boolean {
	if (!estChiffree(l)) return false;
	if (l._productId === undefined || l._pickedPrice == null) return false;
	const affiche = unitPricePayload(l.unitPrice);
	if (affiche === null) return false;
	try {
		return new Big(affiche).eq(new Big(l._pickedPrice));
	} catch {
		return false;
	}
}

/**
 * Une ligne relue du serveur, dans l'état du formulaire. Le type est **gardé**
 * (une ligne `heading` relue reste `heading`, D5) ; un type absent devient
 * `priced`. Une ligne de texte n'a pas de montant à éditer : ses champs de
 * montant sont vides.
 */
export function ligneDepuisReponse(l: InvoiceLineResponse, uiKey: string): LigneFormulaire {
	const lineType = l.lineType ?? 'priced';
	if (estLigneDeTexte(lineType)) {
		return {
			lineType,
			description: l.description,
			quantity: '',
			unitPrice: '',
			vatRate: '',
			revenueAccountId: null,
			vatCodeId: null,
			priceType: 'net',
			_uiKey: uiKey,
		};
	}
	const vatCodeId = l.vatCodeId ?? null;
	return {
		lineType,
		description: l.description,
		quantity: readableAmount(l.quantity, 0),
		unitPrice: unitPriceFieldValue(l.unitPrice),
		vatRate: l.vatRate,
		// AC9-bis de la Story 16-1a : recopier le compte de la réponse, sinon le
		// réenregistrement effacerait la ventilation de la ligne.
		revenueAccountId: l.revenueAccountId,
		// Story 85-4b (AC-5) : de même pour le code et le type ; un code relu n'est jamais
		// re-proposé (le serveur ne rend pas sa provenance, 85-4a AC-6 : limite écrite).
		vatCodeId,
		priceType: l.priceType ?? 'net',
		...(vatCodeId !== null ? { _codeSource: 'read' as const } : {}),
		_uiKey: uiKey,
	};
}

/**
 * Échange la ligne `index` avec sa voisine (Story 49-2, D4) : `sens = -1` la
 * monte, `1` la descend. Rend un **nouveau** tableau des **mêmes objets**
 * (chaque ligne garde son `_uiKey`, donc son élément du DOM) ; celui reçu n'est
 * pas modifié. Un `index` hors bornes ou un déplacement au-delà d'une extrémité
 * rend une copie inchangée : jamais d'exception, jamais de ligne perdue ni
 * dupliquée.
 */
export function deplacerLigne<T>(lignes: readonly T[], index: number, sens: -1 | 1): T[] {
	const copie = [...lignes];
	const cible = index + sens;
	if (
		!Number.isInteger(index) ||
		index < 0 ||
		index >= copie.length ||
		cible < 0 ||
		cible >= copie.length
	) {
		return copie;
	}
	[copie[index], copie[cible]] = [copie[cible], copie[index]];
	return copie;
}

/**
 * La charge d'une ligne du formulaire (D3, D5). Une ligne chiffrée : ses champs
 * d'avant la 0.20.0 plus `lineType: 'priced'` ; le prix est celui que
 * l'appelant a lu et normalisé. Une ligne de texte : **`{ lineType,
 * description }` seulement** — aucun montant ne part, le serveur refuserait
 * une quantité non nulle.
 */
export function ligneAEnvoyer(l: LigneFormulaire): CreateInvoiceLineRequest {
	if (estLigneDeTexte(l.lineType)) {
		return { lineType: l.lineType, description: l.description };
	}
	return {
		lineType: 'priced',
		description: l.description,
		quantity: l.quantity,
		unitPrice: l.unitPrice,
		vatRate: l.vatRate,
		revenueAccountId: l.revenueAccountId,
		// Story 85-4b (AC-4, AC-14, C-4b-10) : le code affiché, le type, et l'article sous la clé
		// `productId` (transitoire) ; aucune clé d'écran (`_productId`, `_pickedPrice`, `_provenance`).
		vatCodeId: l.vatCodeId,
		priceType: l.priceType,
		...(l._productId !== undefined ? { productId: l._productId } : {}),
	};
}
