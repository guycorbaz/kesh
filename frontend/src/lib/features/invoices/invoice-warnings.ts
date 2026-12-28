/**
 * Story 85-4b (AC-8, C-4b-5, C-4b-17) — **la table des avertissements** d'une écriture de
 * document (facture client ; 85-5 l'avoir et le solde, 85-7b la facture fournisseur) : le texte
 * de chaque `{ code, line?, details? }` que rendent les réponses d'écriture (`POST`, `PUT`,
 * `validate` — aucun `GET` ne les porte, 85-4a AC-6). Non bloquants : l'écriture a eu lieu.
 *
 * - **Une table** code → `[suffixe de clé, repli français]` (`INVOICE_WARNING_LABELS`), le cas
 *   d'un code (`details.case`, absence de taux) en entrée `CODE/variante` ; pour
 *   `VAT_DOCUMENT_NOT_CODED`, une table **par raison** (`details.reason`,
 *   `NOT_CODED_REASON_LABELS`) — 86-4b y ajoute `sale_method_differs` et
 *   `expense_nature_account`, 87-1b reformule `received` (TDFN et forfait en reçu), sans mécanisme neuf (C-4b-17). Les
 *   raisons écrites ici sont celles que le serveur pose à la date de la story (85-4a AC-9).
 * - **Rien ne se perd** : un code inconnu s'affiche par son code et son `details` ; une raison
 *   inconnue d'un code connu, par son jeton brut et son `details`.
 * - Les taux s'écrivent par `formatSwissRate` (AC-18), le « % » dans le gabarit de chaque locale.
 * - Story 86-4b (AC-4, règle VO7) — `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` (taux
 *   net de l'activité, relayés de l'écriture par 86-4a) ne sont **pas** dans ces tables : leur seul
 *   site de texte est `vatWarningText` / `vatWarningSegments` (`vat-entry-warnings.ts`, 86-3), où
 *   l'adaptateur les route, `line` recopié **tel quel** (position de document rendue par le
 *   serveur, C-4b-7) et le rôle passé (`peutAllerAuxActivites`).
 *
 * ⚠️ **Forme imposée par les gardes i18n** (patron de `vat-entry-warnings.ts`) : tables
 * littérales, **une entrée par ligne**, chacune résolue par un **seul** site de gabarit
 * (`invoices-warning-…`, `invoices-not-coded-…`), exportées pour la garde de cardinalité
 * de `i18n-keys.test.ts`. Les clés commencent toutes par `invoices-` (`lint-i18n-ownership`).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissRate } from '$lib/shared/utils/amount-format';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { formatInvoiceTotal } from './invoice-helpers';
import { codeLabel } from '$lib/features/vat-codes/vat-codes-labels';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import {
	vatWarningSegments,
	vatWarningText,
	type ResolveurDActiviteDAvertissement,
	type SegmentDAvertissement,
} from '$lib/features/journal-entries/vat-entry-warnings';
import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';

/** Un avertissement d'une réponse d'écriture (`warnings[]`), tel que le serveur le rend. */
export type DocumentWarning = {
	code: string;
	/** Position 1-based de la ligne du document ; absente pour un avertissement de document. */
	line?: number;
	details?: Record<string, unknown> | null;
	/** Champs de la forme de l'écriture (`group`, `expected`, `found`, `category`), selon le code. */
	[champ: string]: unknown;
};

/** Ce que l'écran sait au moment d'écrire un avertissement. */
export type ContexteDAvertissement = {
	locale: string;
	/** Les codes (pour nommer un code proposé) ; sans eux, « #id ». */
	codes?: readonly VatCodeResponse[];
	/** Le pays du client (`supplyCountry`, sinon celui de l'adresse du contact), s'il est connu. */
	country?: string | null;
	/**
	 * Story 85-7b (revue P1 M6) — la pièce dont l'écriture rend l'avertissement : sur la fiche d'une
	 * facture fournisseur, un avertissement **de groupe** de l'écriture (`group`, `line` = rang de la
	 * ligne d'écriture) se dit par son groupe, jamais comme une ligne de la pièce. Absente : le texte
	 * d'avant (facture client, 85-4b).
	 */
	piece?: 'supplier-invoice';
	/**
	 * Story 85-7b (revue P2 L3) — le groupe de TVA de l'écriture nommé par ce que la fiche montre :
	 * numéro de groupe → libellé du code (les groupes numérotent les codes de la pièce dans l'ordre de
	 * leurs identifiants, 85-7a). Sans entrée : « #N ».
	 */
	groupes?: Readonly<Record<number, string>>;
	/**
	 * Story 86-4b (AC-4, règle VO7) — l'utilisateur est Administrateur
	 * (`peutAllerAuxActivites(role)`) : le taux net manquant donne le chemin *Paramètres → TVA →
	 * Activités* ; sinon « demandez à l'administrateur… ». Le bandeau le pose toujours.
	 */
	peutAllerAuxActivites?: boolean;
	/** Story 86-4b (AC-4) — le résolveur des activités (86-3 AC-13) ; absent : « l'activité de ce code ». */
	parId?: ResolveurDActiviteDAvertissement;
};

/**
 * Code (ou `CODE/variante`) → `[suffixe de clé, repli français]`. Les entrées à variante : le
 * cas du pays (`details.case`), la raison du statut TVA (`details.reason`) et la proposition dont le code n'a pas de taux (`codeRate` nul).
 */
export const INVOICE_WARNING_LABELS: Record<string, [string, string]> = {
	VAT_RATE_FROM_CODE: ['rate-from-code', 'Ligne { $line } : le taux { $sent } % a été remplacé par { $applied } %, celui de son code TVA à la date.'],
	'VAT_RATE_FROM_CODE/no_line': ['rate-from-code-no-line', 'Le taux { $sent } % a été remplacé par { $applied } %, celui du code TVA à la date.'],
	VAT_RATE_MISSING_AT_DATE: ['rate-missing-at-date', 'Ligne { $line } : la catégorie de taux { $category } de son code n’a aucun taux à cette date ; le taux saisi est gardé.'],
	'VAT_RATE_MISSING_AT_DATE/no_line': ['rate-missing-at-date-no-line', 'La catégorie de taux { $category } du code n’a aucun taux à cette date ; le taux saisi est gardé.'],
	VAT_AMOUNT_DEVIATION: ['amount-deviation', 'Ligne { $line } : la TVA ({ $found }) s’écarte de la base × le taux ({ $expected }).'],
	VAT_CODE_PROPOSAL_NOT_APPLIED: ['proposal-not-applied', 'Ligne { $line } : le code proposé { $label } ({ $rate } %) n’a pas été posé, le taux de la ligne ({ $sent } %) diffère. La ligne est restée sans code : codez-la avant la validation.'],
	'VAT_CODE_PROPOSAL_NOT_APPLIED/no_rate': ['proposal-not-applied-no-rate', 'Ligne { $line } : le code proposé { $label } n’a pas été posé, le taux de la ligne ({ $sent } %) diffère. La ligne est restée sans code : codez-la avant la validation.'],
	'VAT_CODE_COUNTRY_MISMATCH/domestic_customer': ['country-domestic', 'Ligne { $line } : code d’exportation ou de prestation à l’étranger pour un client en { $country }. Vérifiez le code de la ligne.'],
	'VAT_CODE_COUNTRY_MISMATCH/foreign_customer_with_vat_number': ['country-foreign-vat-number', 'Ligne { $line } : ligne imposable en Suisse pour un client en { $country } qui a un numéro TVA. Vérifiez le code de la ligne.'],
	'VAT_AMOUNT_DEVIATION/group': ['amount-deviation-group', 'Écriture d’achat, code TVA { $group } : la TVA ({ $found }) s’écarte de la base × le taux ({ $expected }).'],
	'VAT_RATE_MISSING_AT_DATE/group': ['rate-missing-at-date-group', 'Écriture d’achat, code TVA { $group } : la catégorie de taux { $category } du code n’a aucun taux à cette date ; le taux saisi est gardé.'],
	VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX: ['foreign-supplier-no-input-tax', 'Ligne { $line } : code sans impôt préalable chez un fournisseur établi hors de Suisse et du Liechtenstein ; l’impôt sur les acquisitions est peut-être dû. Vérifiez le code de la ligne.'],
	'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/country_unknown': ['reverse-charge-country-unknown', 'La case « autoliquidation par le preneur » est cochée, mais le pays du client est inconnu. Vérifiez l’adresse du client, ou décochez la case.'],
	'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/country_not_eu': ['reverse-charge-country-not-eu', 'La case « autoliquidation par le preneur » est cochée pour un client établi hors de l’Union européenne. Vérifiez le client, ou décochez la case.'],
	'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT/no_vat_number': ['reverse-charge-no-vat-number', 'La case « autoliquidation par le preneur » est cochée, mais le client n’a pas de numéro TVA. Vérifiez le client, ou décochez la case.'],
	REVERSE_CHARGE_CODE_UNCHECKED: ['reverse-charge-code-unchecked', 'Le code TVA de certaines lignes (lignes : { $lines }) appelle l’autoliquidation par le preneur, mais la case n’est pas cochée. Vérifiez le client ou le code de ces lignes.'],
	REVERSE_CHARGE_WITH_SWISS_VAT: ['reverse-charge-with-swiss-vat', 'La case « autoliquidation par le preneur » est cochée, mais des lignes portent une TVA suisse (lignes : { $lines }). Vérifiez le code de ces lignes, ou décochez la case.'],
	// Story 87-6a1 (revues P1 M-3 et P2 M-1) : l'annulation d'un règlement, ou la validation d'une pièce
	// d'une année en reçu, qui porte de la TVA au différé après la transition vers le convenu.
	VAT_DEFERRED_RESTORED_AFTER_TRANSITION: ['deferred-restored-after-transition', "Cette opération porte { $tax } de TVA au compte différé après la transition vers les contre-prestations convenues de { $year } : cette TVA sera déclarée à la période de son règlement, et non à la période { $period } de { $year }. N'écrivez aucune correction à la main, le règlement la compterait une seconde fois ; faites vérifier ce point (manuel utilisateur, § « Limites connues des contre-prestations reçues »). Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la première période de { $year } : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon, faites vérifier ce point."],
	// L'annulation d'un règlement que la transition de TVA avait régularisé : sa régularisation part avec lui.
	VAT_TRANSITION_REGULARIZATION_REVERSED: ['transition-regularization-reversed', 'L’écriture n° { $number } de la transition TVA { $year }, qui régularisait l’opération annulée, a été contre-passée avec elle, au { $date }.'],
	// L'annulation d'un règlement que la transition, confirmée après lui, ne corrige pas.
	VAT_TRANSITION_TO_RECONFIRM: ['transition-to-reconfirm', 'La transition TVA { $year } a été confirmée après l’opération annulée : elle ne corrige pas la part que cette annulation rouvre, et vos décomptes de { $year } seraient faux. Contre-passez toutes les écritures de cette transition, puis confirmez-la de nouveau (Paramètres TVA) : elle tiendra compte de l’annulation. Une période déposée se rouvre d’abord.'],
	// Story 87-8 : la facture vient d'être validée sans statut TVA à sa date (`details.reason`). Le
	// texte d'avant la validation est celui du serveur (`409`), dans la fenêtre.
	'VAT_STATUS_TO_CONFIRM/not_registered': ['vat-status-not-registered', "Cette facture a été validée avec { $amount } de TVA, alors que selon les réglages TVA de Kesh, votre société n'est pas inscrite à la TVA à cette date. Si c'est une erreur, repassez la facture en brouillon, corrigez les lignes ou l'inscription, puis validez-la de nouveau. Si la prestation date d'avant la fin de l'assujettissement, la facture peut rester ainsi ; mais Kesh ne reporte cette TVA dans aucun décompte : vérifiez qu'elle figure dans votre décompte final, sinon déclarez-la vous-même."],
	'VAT_STATUS_TO_CONFIRM/year_not_set': ['vat-status-year-not-set', "Cette facture a été validée sans les réglages TVA de { $year } : elle n'entre pas dans les chiffres de votre décompte. Repassez-la en brouillon, complétez l'année { $year } dans Paramètres → TVA, puis validez-la de nouveau. Si un autre avis s'affiche alors, lisez-le : la facture peut encore manquer au décompte."],
	// Story 115-3b (#1609) : une facture émise ailleurs, créée par l'API.
	INVOICE_EXTERNAL_VAT_DIFFERENCE: ['external-vat-difference', 'La TVA de la facture d’origine (CHF { $vat }) diffère de celle que Kesh calcule (CHF { $computed }). L’écriture porte celle de Kesh ; un écart sur le total va au compte d’arrondi.'],
	INVOICE_ORIGINAL_PDF_MISSING: ['original-pdf-missing', 'Cette facture a été émise hors de Kesh et n’a pas encore son PDF d’origine. Joignez-le : Kesh n’en produit pas.'],
	// Story 87-6c (AC-11) : le côté de cet avertissement (`details.side`), nommé devant son texte pour une
	// facture fournisseur seulement (`ctx.piece`) — l'impôt préalable, ou l'impôt sur les acquisitions.
	'VAT_DEFERRED_RESTORED_AFTER_TRANSITION/purchase': ['deferred-restored-side-purchase', 'Impôt préalable — { $texte }'],
	'VAT_DEFERRED_RESTORED_AFTER_TRANSITION/sale': ['deferred-restored-side-sale', 'Impôt sur les acquisitions — { $texte }'],
};

/**
 * Story 85-7b (AC-12) — `VAT_DOCUMENT_NOT_CODED` d'une facture fournisseur, **par forme** d'une
 * ligne de `details.uncountedLines` (85-7a AC-10) → `[suffixe, repli]` : une phrase par ligne, qui
 * nomme sa position et sa forme.
 */
export const UNCOUNTED_LINE_LABELS: Record<string, [string, string]> = {
	acquisition: ['acquisition', 'Ligne { $line } (acquisition) : écrite comme une charge ordinaire, sans impôt sur les acquisitions ni déduction.'],
	vat_only: ['vat-only', 'Ligne { $line } (TVA d’importation) : écrite comme une charge ordinaire, sans impôt sur les acquisitions ni déduction.'],
};

/**
 * `VAT_DOCUMENT_NOT_CODED`, **par raison** (`details.reason`) → `[suffixe, repli]` : l'année
 * n'est pas encore comptée par ce décompte, la pièce s'écrit sans code. Jamais un numéro d'epic.
 */
export const NOT_CODED_REASON_LABELS: Record<string, [string, string]> = {
	received: ['received', 'Cette année est décomptée au taux de la dette fiscale nette ou au taux forfaitaire selon les contre-prestations reçues, que ce décompte ne compte pas encore : la facture s’écrit sans code TVA.'],
	origin_not_coded: ['origin-not-coded', 'La facture d’origine n’est pas codée : la diminution s’écrit sans code TVA et n’entre pas au chiffre 235 du décompte. Recodez la vente et sa diminution ensemble.'],
	'code_unusable/code': ['code-unusable-code', 'Un code TVA de la vente n’est plus utilisable à la date de la diminution (désactivé, ou non valable pour l’assujettissement ou la méthode de cette année) : elle s’écrit sans code TVA. Demandez à un administrateur de vérifier le code, puis recodez l’écriture.'],
	'code_unusable/expense': ['code-unusable-expense', 'Le compte de produit de la vente est devenu un compte de charge : la diminution s’écrit sans code TVA. Demandez à un administrateur de rétablir le type du compte, puis recodez l’écriture.'],
	'code_unusable/account': ['code-unusable-account', 'Un compte de l’écriture ne peut plus porter le code TVA de la vente : la diminution s’écrit sans code TVA. Demandez à un administrateur de vérifier le plan comptable et les comptes désignés pour la facturation, puis recodez l’écriture.'],
	// Story 85-8a1 (AC-1, AC-5, AC-8) — la vente porte un code d'achat ou d'acquisition : l'avoir ou
	// le solde ne le recopie pas.
	purchase_code_on_sale: ['purchase-code-on-sale', 'Une ligne de la vente porte un code d’achat ou d’acquisition : la diminution s’écrit sans code TVA et n’entre pas au chiffre 235 du décompte. Recodez la vente avec un code de vente, puis refaites la diminution.'],
	// Story 86-4b (AC-4 (ii), C-4b-4) — la vente d'origine n'a pas la forme de l'année du document
	// (`details.saleForm` la nomme ; forme inconnue : la phrase sans la nommer), et le compte de
	// nature de charge d'un solde en TDFN.
	sale_method_differs: ['sale-method-differs', 'La vente d’origine n’a pas la forme de l’année de ce document : l’écriture la contre-passe sans code, et cette diminution n’est pas comptée au décompte de sa date.'],
	'sale_method_differs/tdfn': ['sale-method-differs-tdfn', 'La vente d’origine, comptabilisée TVA comprise, n’a pas la forme de l’année de ce document : l’écriture la contre-passe sans code, et cette diminution n’est pas comptée au décompte de sa date.'],
	'sale_method_differs/separate_vat': ['sale-method-differs-separate-vat', 'La vente d’origine, à TVA séparée, n’a pas la forme de l’année de ce document : l’écriture la contre-passe sans code, et cette diminution n’est pas comptée au décompte de sa date.'],
	expense_nature_account: ['expense-nature-account', 'Le compte de nature est un compte de charge : la ligne de nature s’écrit sans code et la diminution n’est pas comptée au décompte.'],
	untaxed_part: ['untaxed-part', 'La part sans TVA de ce solde ({ $codes }) n’est pas reportée au décompte, car le compte de la nature est un compte de charge : le chiffre 200 et le chiffre du code de la vente resteront trop élevés de ce montant. Demandez à un administrateur de désigner un compte de diminution de produit pour cette nature (Administration → Facturation, Solde du reste), puis annulez et refaites le solde ; ou corrigez par une écriture manuelle codée : débit d’un compte de produit, en base avec le code de la vente, et crédit du compte de charge.'],
};

/**
 * Story 85-5 (revue de code P1, M2) — la famille d'un refus `code_unusable` (`details.refusal`),
 * pour une phrase qui dit la cause sans montrer de constante (charte ME6) : le code lui-même
 * (désactivé, non inscrit, non valable pour la méthode), le compte de produit devenu une charge,
 * ou un autre compte de la vente.
 */
function familleDuRefus(refusal: unknown): 'code' | 'expense' | 'account' {
	switch (refusal) {
		case 'VAT_CODE_INACTIVE':
		case 'VAT_CODE_NOT_REGISTERED':
		case 'VAT_CODE_NOT_VALID_FOR_METHOD':
			return 'code';
		case 'VAT_SALE_CODE_ON_EXPENSE_DEBIT':
			return 'expense';
		default:
			return 'account';
	}
}

/** Un taux reçu en nombre ou en chaîne, écrit pour la locale ; illisible ou absent : tel quel. */
function taux(v: unknown, locale: string): string {
	if (v === null || v === undefined) return '';
	try {
		return formatSwissRate(String(v), locale);
	} catch {
		return String(v);
	}
}

function detailsDe(w: DocumentWarning): Record<string, unknown> {
	return w.details && typeof w.details === 'object' ? w.details : {};
}

/**
 * Le nom d'un code de la liste, « #id » s'il en est absent. Le nom seul : le taux proposé
 * s'écrit une fois, par `{ $rate }` (revue P1, L1).
 */
function libelleDuCode(id: unknown, ctx: ContexteDAvertissement): string {
	const code = ctx.codes?.find((c) => c.id === id);
	return code ? codeLabel(code) : `#${String(id)}`;
}

/**
 * L'entrée de la table pour un avertissement (code, ou `CODE/variante`). Un avertissement sans
 * ligne (celui d'un article : le serveur retire `line`) prend la variante `/no_line` si la table
 * en a une, plutôt qu'une « Ligne — » (revue P1, L2).
 */
function entreeDe(w: DocumentWarning, ctx: ContexteDAvertissement): string {
	const d = detailsDe(w);
	let entree = w.code;
	// Story 85-7b (revue P1 M6) : un avertissement de groupe sur la fiche d'une facture fournisseur.
	const deGroupe = `${w.code}/group`;
	if (ctx.piece === 'supplier-invoice' && w.group !== undefined && w.group !== null && deGroupe in INVOICE_WARNING_LABELS) {
		return deGroupe;
	}
	if (w.code === 'VAT_CODE_PROPOSAL_NOT_APPLIED' && (d.codeRate === null || d.codeRate === undefined)) {
		entree = `${w.code}/no_rate`;
	} else if (w.code === 'VAT_CODE_COUNTRY_MISMATCH' || w.code === 'REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT') {
		// Story 85-6b2 (AC-1) : le cas du client de la case d'autoliquidation, comme celui du pays.
		entree = `${w.code}/${String(d.case)}`;
	} else if (w.code === 'VAT_STATUS_TO_CONFIRM') {
		const { reason: cas } = d;
		entree = `${w.code}/${String(cas)}`;
	}
	const sansLigne = `${entree}/no_line`;
	return (w.line === undefined || w.line === null) && sansLigne in INVOICE_WARNING_LABELS ? sansLigne : entree;
}

/**
 * Story 85-7b (AC-12) — les phrases des lignes que l'écriture d'une année non servie ne compte pas
 * (`details.uncountedLines`) : une par ligne, sa position et sa forme ; une forme inconnue, par son
 * jeton brut (rien ne se perd).
 */
function lignesNonComptees(d: Record<string, unknown>): string[] {
	const brut = Array.isArray(d.uncountedLines) ? (d.uncountedLines as Record<string, unknown>[]) : [];
	return brut.map((l) => {
		const entree = typeof l.form === 'string' ? UNCOUNTED_LINE_LABELS[l.form] : undefined;
		if (!entree) return texteBrut('uncountedLines', l);
		return i18nMsg(`invoices-uncounted-${entree[0]}`, entree[1], { line: String(l.position ?? '—') });
	});
}

/** Le texte brut d'un avertissement que la table ne connaît pas : son code et son `details`. */
function texteBrut(code: string, details: unknown): string {
	return i18nMsg('invoices-warning-unknown', '{ $code } { $details }', {
		code,
		details: JSON.stringify(details ?? {}),
	});
}

/** Story 86-4b (AC-4) — les deux avertissements de taux net, rendus par `vat-entry-warnings.ts`. */
const CODES_DE_TAUX_NET: readonly string[] = ['VAT_NET_RATE_MISSING', 'VAT_NET_RATE_METHOD_MISMATCH'];

/**
 * Story 86-4b (AC-4 (i)) — l'adaptateur d'un avertissement de taux net d'un document vers la forme
 * de la saisie (`VatEntryWarning`) : les champs lus à plat (forme de 86-3), sinon dans `details` ;
 * `line` recopié **tel quel** (la position de document que rend le serveur, jamais décalée ni
 * retraduite, mutation M7). Sans `line` (serveur non aligné) : `null`, l'avertissement s'affiche
 * brut — aucun texte « Ligne » vide n'est inventé.
 */
function enAvertissementDeSaisie(w: DocumentWarning): VatEntryWarning | null {
	const d = detailsDe(w);
	const champ = (k: string): unknown => w[k] ?? d[k];
	const line = champ('line');
	if (typeof line !== 'number') return null;
	const activityId = champ('activityId');
	const year = champ('year');
	const rateMethod = champ('rateMethod');
	return {
		code: w.code,
		line,
		group: typeof champ('group') === 'number' ? (champ('group') as number) : 0,
		...(typeof activityId === 'number' ? { activityId } : {}),
		...(typeof year === 'number' ? { year } : {}),
		...(typeof rateMethod === 'string' ? { rateMethod } : {}),
	};
}

/**
 * Story 86-4b (AC-4, règle VO7) — l'avertissement en morceaux pour le bandeau : les deux codes de
 * taux net par `vatWarningSegments` (les noms du chemin liés pour l'Administrateur), tout autre en
 * un seul morceau de texte (`texteDAvertissement`).
 */
export function segmentsDAvertissement(w: DocumentWarning, ctx: ContexteDAvertissement): SegmentDAvertissement[] {
	if (CODES_DE_TAUX_NET.includes(w.code)) {
		const s = enAvertissementDeSaisie(w);
		if (s !== null) return vatWarningSegments(s, [], ctx.parId, ctx.peutAllerAuxActivites ?? false);
	}
	return [{ texte: texteDAvertissement(w, ctx) }];
}

/** Le texte d'un avertissement ; un code inconnu par son code et son `details`, jamais perdu. */
export function texteDAvertissement(w: DocumentWarning, ctx: ContexteDAvertissement): string {
	const d = detailsDe(w);
	if (CODES_DE_TAUX_NET.includes(w.code)) {
		// Story 86-4b (AC-4 (i)) : un seul site de texte, `vatWarningText` (aucun second libellé) ;
		// le chemin en texte pour l'Administrateur (une notification n'a pas de lien).
		const s = enAvertissementDeSaisie(w);
		if (s === null) return texteBrut(w.code, w);
		return vatWarningText(s, [], ctx.parId, ctx.peutAllerAuxActivites ?? false);
	}
	if (w.code === 'VAT_DOCUMENT_NOT_CODED') {
		// Story 85-5 : `code_unusable` se lit par la famille de son refus (aucune constante dans
		// la phrase, charte ME6) ; `untaxed_part` nomme les codes des parts sans TVA. Story 86-4b :
		// `sale_method_differs` par la forme de la vente (`details.saleForm`), si elle est connue.
		const formeConnue = `sale_method_differs/${String(d.saleForm)}`;
		const cle =
			d.reason === 'code_unusable'
				? `code_unusable/${familleDuRefus(d.refusal)}`
				: d.reason === 'sale_method_differs' && formeConnue in NOT_CODED_REASON_LABELS
					? formeConnue
					: d.reason;
		const raison = typeof cle === 'string' ? NOT_CODED_REASON_LABELS[cle] : undefined;
		if (!raison) {
			return i18nMsg('invoices-not-coded-unknown-reason', 'VAT_DOCUMENT_NOT_CODED ({ $reason }) { $details }', {
				reason: String(d.reason ?? ''),
				details: JSON.stringify(d),
			});
		}
		const codes = Array.isArray(d.codeIds) ? d.codeIds.map((c) => libelleDuCode(c, ctx)).join(', ') : '';
		return [i18nMsg(`invoices-not-coded-${raison[0]}`, raison[1], { codes }), ...lignesNonComptees(d)].join(' ');
	}
	const entree = INVOICE_WARNING_LABELS[entreeDe(w, ctx)];
	if (!entree) return texteBrut(w.code, w.details);
	const texte = phrase(entree, {
		line: w.line ?? '—',
		sent: taux(d.sent, ctx.locale),
		applied: taux(d.applied, ctx.locale),
		rate: taux(d.codeRate, ctx.locale),
		label: libelleDuCode(d.proposedVatCodeId, ctx),
		// Le pays posé sur l'avertissement par le geste qui l'a retenu (le formulaire connaît le
		// contact), sinon celui du contexte (`supplyCountry` de la fiche).
		country: typeof w.country === 'string' && w.country !== '' ? w.country : (ctx.country ?? '—'),
		category: String(w.category ?? d.category ?? ''),
		// Story 85-7b : l'écart d'une ligne de facture fournisseur porte ses montants dans `details`.
		found: String(w.found ?? d.found ?? ''),
		expected: String(w.expected ?? d.expected ?? ''),
		// Story 85-7b (revue P2 L3) : le groupe nommé par son code (fiche), sinon « #N ».
		group: typeof w.group === 'number' && ctx.groupes?.[w.group] ? ctx.groupes[w.group] : `#${String(w.group ?? '')}`,
		// Story 85-6b2 (AC-1) : les positions des lignes d'un avertissement de la case
		// d'autoliquidation (`details.lines`), jointes par « , ».
		lines: Array.isArray(d.lines) ? d.lines.map(String).join(', ') : '',
		// Story 87-6a1 (revue P1, M-3) : la TVA remise au différé, l'année et la période de la transition.
		tax: String(d.tax ?? ''),
		year: String(d.year ?? ''),
		period: String(d.period ?? ''),
		// La régularisation contre-passée avec son règlement.
		number: String(d.entryNumber ?? ''),
		date: typeof d.date === 'string' ? formatSwissDate(d.date) : '',
		// Story 87-8 : la TVA de la facture validée.
		amount: `CHF ${formatInvoiceTotal(String(d.vatAmount ?? ''))}`,
		// Story 115-3b : la TVA de l'original et celle de Kesh.
		vat: formatInvoiceTotal(String(d.vatTotal ?? '')),
		computed: formatInvoiceTotal(String(d.computedVat ?? '')),
	});
	const cote = coteNomme(w, ctx);
	return cote ? phrase(cote, { texte }) : texte;
}

/**
 * La phrase d'une entrée de `INVOICE_WARNING_LABELS` — le **seul** site de gabarit
 * `invoices-warning-…` (garde de cardinalité i18n), que le texte d'un avertissement et le nom de
 * son côté (87-6c) empruntent tous deux.
 */
function phrase(entree: [string, string], args: Record<string, string | number>): string {
	return i18nMsg(`invoices-warning-${entree[0]}`, entree[1], args);
}

/**
 * Story 87-6c (AC-11) — l'entrée du côté (`details.side`) de `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`,
 * sur la fiche ou pour une facture fournisseur seulement (`ctx.piece`) ; jamais pour une facture
 * client, ni pour un côté inconnu (le texte seul, rien de perdu).
 */
function coteNomme(w: DocumentWarning, ctx: ContexteDAvertissement): [string, string] | undefined {
	if (w.code !== 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION' || ctx.piece !== 'supplier-invoice') return undefined;
	const side = detailsDe(w).side;
	return side === 'sale' || side === 'purchase' ? INVOICE_WARNING_LABELS[`${w.code}/${side}`] : undefined;
}
