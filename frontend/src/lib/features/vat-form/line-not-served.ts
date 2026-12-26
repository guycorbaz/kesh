/**
 * Story 86-9 (temps 2, C-9-19, **provisoire**, à confirmer par le décideur TVA) — le message d'une ligne que la
 * méthode de l'année ne compte pas, servi par le serveur (`reason`, `variant`, `origin`, `remedy` de
 * `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` ; `VAT_LINE_NOT_SERVED_BY_METHOD` de la saisie n'en sert que la raison
 * `sale_without_activity` et sa variante). Deux phrases : **ce qu'est la ligne** (raison, origine, variante), puis
 * **le geste**, choisi par le serveur selon ce que Kesh permet sur l'écriture (`remedy`, revue P1 du point
 * bloquant, H1 et M1) :
 *
 * - `edit_entry` — une écriture saisie que l'on peut modifier (bouton « Modifier » de sa fiche) : le geste dépend
 *   de la raison ; le dépôt reste refusé tant que la ligne n'est pas corrigée ;
 * - `unvalidate_invoice`, `unvalidate_supplier_invoice` — l'écriture d'une facture, client ou fournisseur, qui
 *   repasse en brouillon (le serveur ne le sert que si rien ne l'empêche) : la corriger, la revalider ;
 * - `none` — aucun geste possible en l'état (contre-passation, pièce qui ne repasse pas en brouillon, exercice
 *   clos) ni, pour une correction de l'impôt préalable, aucun que Kesh sache juste : faire vérifier, puis confirmer
 *   au dépôt.
 *
 * Revue Pt2p2 (M1, M3) — `obstacles` nomme ce qui empêche ou retient la correction, sans promettre qu'il se lève :
 * le chemin n'est donné que pour une facture réglée dont le règlement est le **seul** empêchement
 * (`invoice_settled`), que `lignes_non_servies_e2e.rs` mène jusqu'au dépôt. `turnoverGap` chiffre ce qu'une vente
 * omise fait au chiffre d'affaires déclaré. Une correction ne reçoit le conseil d'aucun chiffre.
 *
 * « Retirer le code » n'est **jamais** proposé pour une vente, la base d'une acquisition ou une correction ; seules
 * les lignes d'impôt préalable et de TVA se retirent (`edit_input_tax`). Une raison ou un geste absent ou inconnu
 * rend le texte général, qui renvoie au manuel. Seule source de ces textes : le détail du formulaire, la liste du
 * dépôt et l'avertissement de la saisie l'appellent.
 */
import { formatReportAmount } from '$lib/features/reports/reports.api';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/** Les raisons servies (`kesh_core::accounting::vat_form::RaisonLigneNonServie`). */
export const LINE_NOT_SERVED_REASONS = [
	'sale_without_activity',
	'activity_code_not_valid_for_method',
	'activity_code_in_effective',
	'sale_tax_line',
	'input_tax_line',
	'correction_not_counted',
] as const;

/** Les gestes servis (`kesh_core::accounting::vat_form::RemedeLigneNonServie`). */
export const LINE_NOT_SERVED_REMEDIES = ['edit_entry', 'unvalidate_invoice', 'unvalidate_supplier_invoice', 'none'] as const;

/** Ce que le message lit de l'avertissement. */
export interface LineNotServedDetail {
	reason?: string;
	variant?: string;
	origin?: string;
	remedy?: string;
	/** Ce qui empêche ou retient la correction (`EmpechementLigneNonServie`), dans l'ordre du serveur. */
	obstacles?: string[];
	/** Une vente : positif, il manque ce montant au chiffre d'affaires déclaré ; négatif, il n'en est pas réduit. */
	turnoverGap?: string;
	/** La méthode de l'année (code) : en effective, le chiffre d'affaires se déclare hors taxe. */
	expected?: string;
}

/** La phrase « ce qu'est la ligne », ou `null` pour une raison inconnue. */
function quoi(w: LineNotServedDetail, expected: string): string | null {
	const reversal = w.origin === 'reversal';
	switch (w.reason) {
		case 'sale_without_activity':
			if (w.variant === 'option')
				return i18nMsg(
					'vat-form-line-not-served-what-sale-option',
					'Cette vente est imposée par option, ce que la méthode « { $expected } » n’admet pas : elle ne la compte pas.',
					{ expected },
				);
			if (w.variant === 'reduction')
				return i18nMsg(
					'vat-form-line-not-served-what-sale-reduction',
					'Cette diminution de la contre-prestation n’a pas d’activité : la méthode « { $expected } » ne la compte pas.',
					{ expected },
				);
			return i18nMsg(
				'vat-form-line-not-served-what-sale-without-activity',
				'Cette vente n’a pas d’activité : la méthode « { $expected } » ne la compte pas.',
				{ expected },
			);
		case 'activity_code_not_valid_for_method':
			return i18nMsg(
				'vat-form-line-not-served-what-activity-code-not-valid',
				'Le code d’activité de cette vente n’est pas valide en méthode « { $expected } » : elle ne la compte pas.',
				{ expected },
			);
		case 'activity_code_in_effective':
			return i18nMsg(
				'vat-form-line-not-served-what-activity-code-in-effective',
				'Cette vente porte un code d’activité, que la méthode « { $expected } » ne compte pas ; l’année a sans doute changé de méthode après la saisie.',
				{ expected },
			);
		case 'sale_tax_line':
			return reversal
				? i18nMsg(
						'vat-form-line-not-served-what-sale-tax-line-reversal',
						'Cette ligne de TVA vient de la contre-passation d’une vente d’une autre méthode : la méthode « { $expected } » ne la compte pas.',
						{ expected },
					)
				: i18nMsg(
						'vat-form-line-not-served-what-sale-tax-line',
						'Cette ligne de TVA d’une vente ne se compte pas en méthode « { $expected } », où le chiffre d’affaires se déclare TVA comprise.',
						{ expected },
					);
		case 'input_tax_line':
			return reversal
				? i18nMsg(
						'vat-form-line-not-served-what-input-tax-line-reversal',
						'Cette ligne d’impôt préalable vient de la contre-passation d’un achat d’une autre méthode : la méthode « { $expected } » ne la compte pas.',
						{ expected },
					)
				: i18nMsg(
						'vat-form-line-not-served-what-input-tax-line',
						'Cette ligne d’impôt préalable ne se compte pas en méthode « { $expected } », où l’impôt préalable ne se déduit pas.',
						{ expected },
					);
		case 'correction_not_counted':
			return i18nMsg(
				'vat-form-line-not-served-what-correction',
				'Kesh ne compte pas cette correction de l’impôt préalable dans une période en méthode « { $expected } ».',
				{ expected },
			);
		default:
			return null;
	}
}

/** Le geste de modification d'une écriture saisie, selon la raison. */
function modifier(reason: string | undefined): string {
	switch (reason) {
		case 'activity_code_in_effective':
			return i18nMsg(
				'vat-form-line-not-served-gesture-edit-sale-effective',
				'Modifiez l’écriture (« Modifier » sur sa fiche) : la base hors taxe au code de vente de la méthode effective, avec sa ligne de TVA. Ne lui retirez pas son code : elle sortirait du chiffre d’affaires déclaré.',
			);
		case 'input_tax_line':
			return i18nMsg(
				'vat-form-line-not-served-gesture-edit-input-tax',
				'Modifiez l’écriture (« Modifier » sur sa fiche) : sans ligne d’impôt préalable ni de TVA ; la charge d’un achat TVA comprise, au code d’achat sans impôt préalable ou sans code ; la base d’une acquisition garde son code d’acquisition.',
			);
		default:
			return i18nMsg(
				'vat-form-line-not-served-gesture-edit-sale',
				'Modifiez l’écriture (« Modifier » sur sa fiche) : saisissez la vente TVA comprise, au code de son activité, sans ligne de TVA séparée. Ne lui retirez pas son code : elle sortirait du chiffre d’affaires déclaré.',
			);
	}
}

/** Les empêchements servis (`kesh_core::accounting::vat_form::EmpechementLigneNonServie`). */
export const LINE_NOT_SERVED_OBSTACLES = [
	'entry_fixed',
	'fiscal_year_closed',
	'vat_return_filed',
	'invoice_emailed',
	'invoice_credited',
	'invoice_reminded',
	'invoice_settled',
	'invoice_settled_jointly',
	'invoice_paid',
	'supplier_invoice_paid',
	'supplier_invoice_in_batch',
	'supplier_invoice_cancelled',
	'bank_matched',
	'other_document',
	'period_locked',
	'account_frozen',
] as const;

/** La phrase d'un empêchement, ou `null` pour un code inconnu. */
function empechement(code: string): string | null {
	switch (code) {
		case 'entry_fixed':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-entry-fixed',
				'L’écriture est une contre-passation, est contre-passée ou est figée par Kesh.',
			);
		case 'fiscal_year_closed':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-fiscal-year-closed',
				'L’exercice de l’écriture, ou un exercice postérieur, est clos.',
			);
		case 'vat_return_filed':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-vat-return-filed',
				'Un décompte de TVA déposé couvre cette écriture.',
			);
		case 'invoice_emailed':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-invoice-emailed',
				'La facture a été envoyée au client.',
			);
		case 'invoice_credited':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-invoice-credited',
				'La facture a un avoir.',
			);
		case 'invoice_reminded':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-invoice-reminded',
				'La facture a un historique de rappels.',
			);
		case 'invoice_settled':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-invoice-settled',
				'La facture est réglée, en tout ou en partie.',
			);
		case 'invoice_settled_jointly':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-invoice-settled-jointly',
				'La facture est réglée en plusieurs fois, avec d’autres factures, ou par un rapprochement qui porte un écart ou des frais de rappel.',
			);
		case 'invoice_paid':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-invoice-paid',
				'La facture est payée, ou son reste est soldé.',
			);
		case 'supplier_invoice_paid':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-supplier-invoice-paid',
				'La facture fournisseur est payée.',
			);
		case 'supplier_invoice_in_batch':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-supplier-invoice-in-batch',
				'La facture fournisseur est dans un lot de paiement en cours.',
			);
		case 'supplier_invoice_cancelled':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-supplier-invoice-cancelled',
				'La facture fournisseur est annulée : son achat et son annulation, de même date, se compensent.',
			);
		case 'bank_matched':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-bank-matched',
				'L’écriture est rapprochée d’une transaction bancaire.',
			);
		case 'other_document':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-other-document',
				'L’écriture est celle d’une autre pièce (avoir, règlement).',
			);
		case 'period_locked':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-period-locked',
				'La période de l’écriture est verrouillée.',
			);
		case 'account_frozen':
			return i18nMsg(
				'vat-form-line-not-served-obstacle-account-frozen',
				'Un compte de l’écriture est gelé.',
			);
		default:
			return null;
	}
}

function empechements(w: LineNotServedDetail): string[] {
	return (w.obstacles ?? []).map(empechement).filter((t): t is string => t !== null);
}

function verifier(): string {
	return i18nMsg(
		'vat-form-line-not-served-gesture-verify',
		'Faites vérifier son traitement, au besoin par l’AFC, avant de déposer.',
	);
}

function confirmer(): string {
	return i18nMsg(
		'vat-form-line-not-served-gesture-confirm',
		'Le dépôt vous demandera de confirmer que Kesh ne la compte pas.',
	);
}

/**
 * Une ligne sans geste : ce qui l'empêche, puis la vérification ; le chemin d'une facture réglée, seul empêchement
 * prouvé ; la règle d'une correction (art. 79 al. 3 OTVA). Sans la phrase de la confirmation.
 */
function sansGeste(w: LineNotServedDetail): string[] {
	if (w.reason === 'correction_not_counted') {
		return [
			i18nMsg(
				'vat-form-line-not-served-gesture-correction',
				'Si elle vient du passage de la méthode effective à cette méthode, elle se déclare dans la dernière période en méthode effective. Sinon, faites vérifier son traitement, au besoin par l’AFC.',
			),
		];
	}
	const o = w.obstacles ?? [];
	// Revue Pt2p4 — l'achat d'une facture annulée et sa contre-passation, de même date, se compensent : ni
	// correction ni vérification, et aucun montant omis (ce sont des lignes d'impôt préalable).
	if (o.includes('supplier_invoice_cancelled')) {
		return [
			empechement('supplier_invoice_cancelled') ?? '',
			i18nMsg('vat-form-line-not-served-gesture-cancelled', 'Il n’y a rien à corriger.'),
		];
	}
	if (o.length === 1 && o[0] === 'invoice_settled') {
		return [
			...empechements(w),
			i18nMsg(
				'vat-form-line-not-served-gesture-invoice-settled',
				'Pour la corriger, depuis la page de la facture : annulez son règlement (« Annuler le règlement » ou « Annuler le rapprochement »), dévalidez-la (« Dévalider »), donnez à ses lignes les codes de cette méthode, revalidez-la, puis réglez-la de nouveau. Si Kesh refuse l’une de ces étapes, faites vérifier son traitement, au besoin par l’AFC, avant de déposer.',
			),
		];
	}
	return [
		i18nMsg(
			'vat-form-line-not-served-gesture-none',
			'En l’état, Kesh ne permet pas de corriger cette ligne.',
		),
		...empechements(w),
		verifier(),
	];
}

/**
 * Un geste que quelque chose retient aujourd'hui (verrou de période, compte gelé) : le nommer après lui, puis dire
 * que Kesh **peut** refuser (revue Pt2p3, L4 : un compte gelé en montants seuls admet un recodage à montants égaux).
 */
function retenu(gesteOffert: string, w: LineNotServedDetail): string {
	const o = empechements(w);
	if (o.length === 0) return gesteOffert;
	const refus = i18nMsg(
		'vat-form-line-not-served-gesture-blocked-now',
		'Tant que cela dure, Kesh peut refuser cette modification.',
	);
	return [gesteOffert, ...o, refus].join(' ');
}

/** Ce que l'omission d'une vente fait au chiffre d'affaires déclaré ; `null` si la ligne n'est pas une vente. */
export function lineNotServedTurnover(w: LineNotServedDetail): string | null {
	if (w.turnoverGap === undefined) return null;
	const negatif = w.turnoverGap.startsWith('-');
	const amount = formatReportAmount(negatif ? w.turnoverGap.slice(1) : w.turnoverGap);
	if (w.expected === 'effective') {
		return negatif
			? i18nMsg(
					'vat-form-line-not-served-turnover-not-reduced-gross',
					'Sans elle, le chiffre d’affaires déclaré ne sera pas réduit de cette vente de { $amount } CHF, TVA comprise.',
					{ amount },
				)
			: i18nMsg(
					'vat-form-line-not-served-turnover-too-low-gross',
					'Sans elle, il manquera au chiffre d’affaires déclaré cette vente de { $amount } CHF, TVA comprise.',
					{ amount },
				);
	}
	return negatif
		? i18nMsg(
				'vat-form-line-not-served-turnover-not-reduced',
				'Sans elle, le chiffre d’affaires déclaré ne sera pas réduit de { $amount } CHF.',
				{ amount },
			)
		: i18nMsg(
				'vat-form-line-not-served-turnover-too-low',
				'Sans elle, le chiffre d’affaires déclaré sera trop bas de { $amount } CHF.',
				{ amount },
			);
}

/**
 * Le total de l'omission, en deux sommes que le serveur ne compense pas ; une somme nulle ne se dit pas. En méthode
 * effective (`method`), où le chiffre d'affaires se déclare hors taxe, la phrase dit des ventes TVA comprise, comme
 * la phrase par ligne (revue Pt2p3, L2).
 */
export function lineNotServedTotals(
	t: { turnoverTooLow?: string; turnoverNotReduced?: string } | null | undefined,
	method?: string,
): string[] {
	const total: string[] = [];
	const brut = method === 'effective';
	const nul = (v: string | undefined) => v === undefined || /^-?0*(\.0*)?$/.test(v);
	if (!nul(t?.turnoverTooLow)) {
		const amount = formatReportAmount(t?.turnoverTooLow ?? '0');
		total.push(
			brut
				? i18nMsg(
						'vat-form-line-not-served-total-too-low-gross',
						'Sans ces lignes, il manquera au chiffre d’affaires déclaré des ventes de { $amount } CHF au total, TVA comprise.',
						{ amount },
					)
				: i18nMsg(
						'vat-form-line-not-served-total-too-low',
						'Sans ces lignes, le chiffre d’affaires déclaré sera trop bas de { $amount } CHF, TVA comprise.',
						{ amount },
					),
		);
	}
	if (!nul(t?.turnoverNotReduced)) {
		const amount = formatReportAmount(t?.turnoverNotReduced ?? '0');
		total.push(
			brut
				? i18nMsg(
						'vat-form-line-not-served-total-not-reduced-gross',
						'Sans ces lignes, le chiffre d’affaires déclaré ne sera pas réduit de ces ventes, de { $amount } CHF au total, TVA comprise.',
						{ amount },
					)
				: i18nMsg(
						'vat-form-line-not-served-total-not-reduced',
						'Sans ces lignes, le chiffre d’affaires déclaré ne sera pas réduit de { $amount } CHF, TVA comprise.',
						{ amount },
					),
		);
	}
	return total;
}

/** Le geste servi, ou `null` pour un geste absent ou inconnu. */
function geste(w: LineNotServedDetail): string | null {
	switch (w.remedy) {
		case 'edit_entry':
			return retenu(modifier(w.reason), w);
		case 'unvalidate_invoice':
			return retenu(
				i18nMsg(
					'vat-form-line-not-served-gesture-unvalidate-invoice',
					'Elle vient d’une facture : dévalidez la facture (« Dévalider »), donnez à ses lignes les codes de cette méthode, puis revalidez-la ; Kesh récrit son écriture.',
				),
				w,
			);
		case 'unvalidate_supplier_invoice':
			return retenu(
				i18nMsg(
					'vat-form-line-not-served-gesture-unvalidate-supplier-invoice',
					'Elle vient d’une facture fournisseur : repassez-la en brouillon (« Repasser en brouillon »), donnez à ses lignes les codes de cette méthode, puis revalidez-la ; Kesh récrit son écriture.',
				),
				w,
			);
		case 'none':
			return [...sansGeste(w), confirmer()].join(' ');
		default:
			return null;
	}
}

/** Le texte général, qui renvoie au manuel. */
function general(expected: string): string {
	return i18nMsg(
		'vat-form-line-not-served-detail',
		'Cette ligne ne se compte pas en méthode « { $expected } » : le manuel dit, selon sa nature, le geste qui la fait compter.',
		{ expected },
	);
}

/**
 * Le message d'une ligne du formulaire : ce qu'elle est, ce que coûte son omission, puis le geste servi ; `expected` : le libellé de la méthode
 * de l'année. Une raison ou un geste inconnu rend le texte général.
 */
export function lineNotServedText(w: LineNotServedDetail, expected: string): string {
	const q = quoi(w, expected);
	const g = geste(w);
	if (q === null || g === null) return general(expected);
	return [q, lineNotServedTurnover(w), g].filter((t) => t !== null).join(' ');
}

/**
 * Ce qu'est la ligne et ce que coûte son omission (dépôt, fichier XML, version déposée) ; `pourquoi` ajoute ce qui
 * empêche de la corriger, avant la confirmation. Une raison inconnue rend le texte général.
 */
export function lineNotServedWhat(w: LineNotServedDetail, expected: string, pourquoi = false): string {
	const q = quoi(w, expected);
	if (q === null) return general(expected);
	return [q, lineNotServedTurnover(w), ...(pourquoi ? sansGeste(w) : [])].filter((t) => t !== null).join(' ');
}

/**
 * Le message de l'avertissement de la saisie (R-10, raison `sale_without_activity` seule) : ce qu'est la ligne,
 * puis le seul geste juste à la saisie, le code de son activité.
 */
export function lineNotServedAtEntryText(w: LineNotServedDetail, expected: string): string {
	const q = quoi({ ...w, reason: w.reason ?? 'sale_without_activity', origin: 'entry' }, expected);
	const g = i18nMsg(
		'vat-form-line-not-served-gesture-at-entry',
		'Donnez-lui le code de son activité : sans lui, le décompte de la période ne la comptera pas.',
	);
	return q !== null ? `${q} ${g}` : general(expected);
}
