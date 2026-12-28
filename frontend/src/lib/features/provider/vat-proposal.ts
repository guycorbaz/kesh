/**
 * Story 82-5b (AC-1, AC-2, #1605) — le code TVA d'une proposition `fee`, `rule` ou `card_group`
 * d'un prestataire, et d'un candidat de règle du rapprochement bancaire : fonctions pures du
 * composant partagé `VatProposalLine.svelte`.
 *
 * - **Ce que le corps envoie** (`vatCodeIdToSend`, tableau de l'AC-2) et **ce que la ligne
 *   montre** (`vatLineForm`) : deux fonctions jumelles, testées sur les mêmes cas — l'écran ne
 *   montre jamais une ligne de TVA que le corps n'écrira pas (C-82-5-11, C-82-5-39).
 * - **Les codes du sélecteur** (`selectorCodes`) : la liste lue privée de ce que le serveur
 *   refuserait (autre juridiction, genres `acquisition` et `correction`, et, `vat` sans méthode,
 *   les codes qui exigent l'assujettissement : prédicat `exige_l_assujettissement` du serveur).
 * - **L'offre du choix** (`vatChoiceOffered`) et **les textes** (`vatLineText`).
 *
 * Aucun calcul de TVA ici (C-82-5-17) : les montants viennent de `vat`, rendus à la forme suisse.
 *
 * ⚠️ **Les clés de ce module commencent toutes par `provider-vat-`** : `lint-i18n-ownership`
 * n'admet, dans la feature `provider`, que les clés `provider-*` et les espaces globaux ; le
 * rapprochement importe ce module (sens `reconciliation` → `provider`), une seule famille de clés.
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
import { formatSwissAmount } from '$lib/features/journal-entries/balance';
import { isForeignCurrencyAccount, type AccountResponse } from '$lib/features/accounts/accounts.types';
import { codeLabel } from '$lib/features/vat-codes/vat-codes-labels';
import { libelleOption } from '$lib/features/vat-codes/vat-code-select';
import { showVatCodeField, type VatRegistrationState } from '$lib/features/vat-codes/vat-code-visibility';
import type { VatCodeKind, VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import { accountNumberName } from './provider-labels';
import type { VatProposalView } from './provider-review.types';

/** Les genres de proposition dont la ligne de contrepartie se code (82-5a AC-5). */
export const VAT_CODABLE_KINDS = ['fee', 'rule', 'card_group'] as const;
export type VatCodableKind = (typeof VAT_CODABLE_KINDS)[number];

/** Vrai pour un genre codable (`fee`, `rule`, `card_group`). */
export function isVatCodable(type: string): type is VatCodableKind {
	return (VAT_CODABLE_KINDS as readonly string[]).includes(type);
}

/**
 * Le compte de contrepartie qu'une proposition porte : le compte de frais d'un `fee`, la
 * contrepartie d'une `rule` ou d'un `card_group` ; `null` pour un autre genre.
 */
export function counterpartyAccountOf(p: {
	type: string;
	feeAccountId?: number | null;
	counterpartyAccountId?: number | null;
}): number | null {
	if (p.type === 'fee') return p.feeAccountId ?? null;
	if (p.type === 'rule' || p.type === 'card_group') return p.counterpartyAccountId ?? null;
	return null;
}

/** Le choix fait au sélecteur : un code, `null` (« Aucune »), ou `undefined` (aucun choix). */
export type VatChoice = number | null | undefined;

/** Le choix d'une proposition dans la `Map` des choix : **clé absente = aucun choix**. */
export function choiceOf(choices: ReadonlyMap<string, number | null>, key: string): VatChoice {
	return choices.has(key) ? (choices.get(key) ?? null) : undefined;
}

/** Les statuts où la proposition porte un code que l'acceptation écrirait (choix offert). */
function porteUnCode(vat: VatProposalView | undefined): vat is VatProposalView {
	return vat !== undefined && (vat.status === 'coded' || vat.status === 'rate_missing' || vat.status === 'vat_account_missing');
}

/**
 * **La** fonction d'envoi (tableau de l'AC-2) : `vatCodeId`, toujours présent dans le corps d'un
 * `fee`, d'une `rule`, d'un `card_group` (C-82-5-31). Un choix l'emporte ; sans choix, le code
 * affiché d'un statut codé, sauf l'impôt préalable calculé (`explicitChoiceRequired` : il ne
 * s'écrit que sur un code choisi, C-82-5-36) ; `null` dans tout autre cas — jamais le code d'un
 * genre non automatisé, que le serveur refuserait.
 */
export function vatCodeIdToSend(vat: VatProposalView | undefined, choice: VatChoice): number | null {
	if (choice !== undefined) return choice;
	if (!porteUnCode(vat) || vat.explicitChoiceRequired) return null;
	return vat.vatCodeId;
}

/**
 * Le `vatCodeId` du corps d'une proposition codable de clé `key` : `vatCodeIdToSend` sur son
 * `vat` et son choix (constructeurs de corps PayPal, Stripe, Wise, et règle du rapprochement).
 */
export function bodyVatCodeId(
	p: { vat?: VatProposalView },
	key: string,
	choices: ReadonlyMap<string, number | null>,
): number | null {
	return vatCodeIdToSend(p.vat, choiceOf(choices, key));
}

/**
 * La forme de la ligne selon le choix effectif (C-82-5-39), jumelle de `vatCodeIdToSend` :
 * - `none` : rien (aucun code proposé, aucun code choisi) ;
 * - `not-coded` : contrepartie en devise ou genre non automatisé, « à recoder » ;
 * - `proposed` : le code proposé sera écrit (présentation de l'AC-1) ;
 * - `proposal-unchosen` : impôt préalable calculé proposé, non choisi — montré comme proposition ;
 * - `other-code` : un autre code, « TVA calculée à l'acceptation » ;
 * - `no-code` : « Aucune », sans ligne de TVA.
 */
export type VatLineForm = 'none' | 'not-coded' | 'proposed' | 'proposal-unchosen' | 'other-code' | 'no-code';

/** La forme de la ligne (voir `VatLineForm`). */
export function vatLineForm(vat: VatProposalView | undefined, choice: VatChoice): VatLineForm {
	if (vat !== undefined && !porteUnCode(vat)) return 'not-coded';
	const envoye = vatCodeIdToSend(vat, choice);
	if (vat === undefined) return envoye === null ? 'none' : 'other-code';
	if (envoye === vat.vatCodeId) return 'proposed';
	if (envoye !== null) return 'other-code';
	return vat.explicitChoiceRequired ? 'proposal-unchosen' : 'no-code';
}

/** Les genres que le serveur code automatiquement (C-82-5-8). */
const GENRES_OFFERTS: readonly VatCodeKind[] = ['sale', 'purchase', 'outside'];

/** Une entrée de [`HORS_ASSUJETTISSEMENT`]. */
export type HorsAssujettissement = {
	kind: VatCodeKind;
	category: 'none' | 'any';
	formBox: 'none' | 'any';
};

/**
 * Les codes que le prédicat `exige_l_assujettissement` du serveur (`CodeLu`, `kesh-core`) laisse
 * passer à une date non assujettie : un genre, et s'il faut que sa catégorie (`category`) ou son
 * chiffre (`formBox`) soit absent (`none`) ou quelconque (`any`). Story 85-7a (revue de code P3,
 * MEDIUM-1) : l'achat sans impôt préalable — ni catégorie ni chiffre.
 *
 * ⚠️ **Forme imposée : la garde G31-bis de `crates/kesh-api/tests/textes_coherents.rs` lit ce
 * tableau** et l'égale au prédicat du serveur : la déclaration en début de ligne, une entrée par
 * ligne de la forme `{ kind: '<genre>', category: '<none|any>', formBox: '<none|any>' },`, fermée
 * par `];`, sans commentaire dans le bloc.
 */
export const HORS_ASSUJETTISSEMENT: readonly HorsAssujettissement[] = [
	{ kind: 'sale', category: 'none', formBox: 'any' },
	{ kind: 'purchase', category: 'none', formBox: 'none' },
	{ kind: 'outside', category: 'any', formBox: 'any' },
];

/** Le prédicat `exige_l_assujettissement` du serveur, lu sur [`HORS_ASSUJETTISSEMENT`]. */
export function exigeLAssujettissement(c: VatCodeResponse): boolean {
	return !HORS_ASSUJETTISSEMENT.some(
		(r) =>
			r.kind === c.kind &&
			(r.category === 'any' || c.rateCategory === null) &&
			(r.formBox === 'any' || c.formBox === null),
	);
}

/**
 * Les codes passés au sélecteur (AC-2, *Réglages du sélecteur*, C-82-5-47) : la liste lue
 * privée de ce que le serveur refuserait — les codes d'une autre juridiction (absente vaut
 * `CH`), les genres `acquisition` et `correction`, et, `vat` présent sans méthode (société non
 * assujettie à la date), les codes qui exigent l'assujettissement. Le filtre par méthode reste au
 * sélecteur (`method`). Un code proposé absent de cette liste n'est offert nulle part (« non
 * offert », AC-1).
 */
export function selectorCodes(codes: readonly VatCodeResponse[], vat: VatProposalView | undefined): VatCodeResponse[] {
	const sansMethode = vat !== undefined && vat.method === undefined;
	return codes.filter(
		(c) =>
			(c.jurisdiction ?? 'CH') === 'CH' &&
			GENRES_OFFERTS.includes(c.kind) &&
			!(sansMethode && exigeLAssujettissement(c)),
	);
}

/**
 * Le choix est-il offert (AC-2) ? Statut codé : si la liste des codes a été lue (non vide ; un
 * échec rend `[]`), sans lire l'inscription — la proposition porte déjà un code. Contrepartie en
 * devise ou genre non automatisé : jamais. Sans `vat` : jamais sur une contrepartie en devise
 * (C-82-5-40 ; compte absent de la liste : offert), sinon si la société a un code actif et n'est
 * pas déclarée non inscrite à la date (`showVatCodeField`, C-82-5-18).
 */
export function vatChoiceOffered(p: {
	vat: VatProposalView | undefined;
	codes: readonly VatCodeResponse[];
	registration: VatRegistrationState;
	counterparty: Pick<AccountResponse, 'currency'> | undefined;
}): boolean {
	if (p.vat !== undefined) {
		if (!porteUnCode(p.vat)) return false;
		return p.codes.length > 0 && showVatCodeField({ carriesCode: true, hasActiveCode: true, registration: p.registration });
	}
	if (p.counterparty !== undefined && isForeignCurrencyAccount(p.counterparty)) return false;
	// Jugé sur la liste du sélecteur, non sur la liste lue (revue de code P1, L4) : une liste dont
	// aucun code actif n'est offrable n'ouvre pas un sélecteur réduit à « Aucune ».
	return showVatCodeField({
		carriesCode: false,
		hasActiveCode: selectorCodes(p.codes, undefined).some((c) => c.active),
		registration: p.registration,
	});
}

/** Ce que la ligne écrit et ses avis (`role="status"`). */
export interface VatLineTexts {
	lines: string[];
	notices: string[];
}

/** Ce que lit `vatLineText`. */
export interface VatLineContext {
	kind: VatCodableKind;
	vat: VatProposalView | undefined;
	choice: VatChoice;
	/** La liste lue (genre d'un code, pour « TVA comprise »). */
	codes: readonly VatCodeResponse[];
	/** La liste passée au sélecteur (`selectorCodes`) : un code proposé absent n'est pas offert. */
	selectorCodes: readonly VatCodeResponse[];
	/**
	 * La liste des codes est encore en vol (revue de code P1, L1) : rien n'est dit de l'absence du
	 * code proposé (ni « TVA : nom (CODE) », ni « ce code n'est pas offert ») tant qu'elle n'est
	 * pas lue. Absent : lue (ou lecture en échec, `[]`).
	 */
	codesPending?: boolean;
	accounts: readonly AccountResponse[];
	/** La devise de la transaction : hors CHF, un `fee` ou une `rule` est pris au cours du mois. */
	transactionCurrency: string;
	locale: string;
}

/** Un montant CHF de la vue à la forme suisse ; la chaîne telle quelle si elle n'est pas lisible. */
function chf(v: string): string {
	try {
		return formatSwissAmount(new Big(v));
	} catch {
		return v;
	}
}

/** « nom (CODE) » d'un code proposé absent de la liste du sélecteur (`codeLabel`, jamais brut). */
function nomDuCodeAbsent(vat: VatProposalView): string {
	return i18nMsg('provider-vat-code-name', '{ $name } ({ $code })', { name: codeLabel({ label: vat.label }), code: vat.code });
}

/**
 * L'avis d'un statut `rate_missing` ou `vat_account_missing` ; `null` pour un autre statut.
 *
 * `nonChoisi` : la forme est `proposal-unchosen` (impôt préalable proposé, non choisi). Rien ne
 * part alors avec le code (`vatCodeIdToSend` rend `null`) et le serveur écrit l'achat sans code
 * TVA, sans lire ni le taux ni le compte (`completer_codage`, `contrepartie_tva.rs:357-366`) :
 * l'avis dit donc que l'achat s'écrit sans code, et que le code serait refusé s'il était choisi
 * (story 82-6, AC-1). Hors cette forme, le code part et le refus est réel : avis d'aujourd'hui.
 */
function avisDuStatut(vat: VatProposalView, nonChoisi: boolean): string | null {
	if (nonChoisi) return avisDuStatutNonChoisi(vat);
	if (vat.status === 'rate_missing') {
		if (vat.category === undefined) {
			return i18nMsg(
				'provider-vat-rate-missing-no-category',
				'Aucun taux à cette date pour ce code : l’acceptation sera refusée ; choisissez « Aucune » pour une opération sans TVA, ou réglez le taux.',
			);
		}
		return i18nMsg(
			'provider-vat-rate-missing',
			'Aucun taux à cette date pour la catégorie { $category } : l’acceptation sera refusée ; choisissez « Aucune » pour une opération sans TVA, ou réglez le taux.',
			{ category: vatCategoryLabel(vat.category) },
		);
	}
	if (vat.status !== 'vat_account_missing') return null;
	if (vat.role === 'VatPayable') {
		return i18nMsg(
			'provider-vat-account-missing-payable',
			'Aucun compte de TVA due utilisable n’est désigné : l’acceptation sera refusée ; choisissez « Aucune » pour une opération sans TVA, ou un administrateur désigne le compte dans Administration → Facturation.',
		);
	}
	if (vat.role === 'VatRecoverable') {
		return i18nMsg(
			'provider-vat-account-missing-recoverable',
			'Aucun compte d’impôt préalable utilisable n’est désigné : l’acceptation sera refusée ; choisissez « Aucune » pour un achat dont vous ne déduisez pas l’impôt préalable, ou un administrateur désigne le compte dans Administration → Facturation.',
		);
	}
	return i18nMsg(
		'provider-vat-account-missing',
		'Aucun compte de TVA utilisable n’est désigné : l’acceptation sera refusée ; choisissez « Aucune » pour une opération sans TVA, ou un administrateur désigne le compte dans Administration → Facturation.',
	);
}

/** L'avis du statut en forme `proposal-unchosen` (voir `avisDuStatut`) : l'achat s'écrit sans code. */
function avisDuStatutNonChoisi(vat: VatProposalView): string | null {
	if (vat.status === 'rate_missing') {
		if (vat.category === undefined) {
			return i18nMsg(
				'provider-vat-rate-missing-no-category-unchosen',
				'Aucun taux à cette date pour ce code : sans votre choix, l’achat s’écrit sans code TVA ; ce code serait refusé tant que le taux n’est pas réglé.',
			);
		}
		return i18nMsg(
			'provider-vat-rate-missing-unchosen',
			'Aucun taux à cette date pour la catégorie { $category } : sans votre choix, l’achat s’écrit sans code TVA ; ce code serait refusé tant que le taux n’est pas réglé.',
			{ category: vatCategoryLabel(vat.category) },
		);
	}
	if (vat.status !== 'vat_account_missing') return null;
	// Quel que soit `role` : en forme `proposal-unchosen`, le compte exigé est toujours celui de
	// l'impôt préalable — le serveur ne pose la confirmation que pour
	// `compte_exige == Some(RoleCompteTva::Prealable)` (`contrepartie_tva.rs:359`).
	return i18nMsg(
		'provider-vat-account-missing-recoverable-unchosen',
		'Aucun compte d’impôt préalable utilisable n’est désigné : sans votre choix, l’achat s’écrit sans code TVA ; ce code serait refusé tant qu’un administrateur n’a pas désigné le compte dans Administration → Facturation.',
	);
}

/**
 * Les textes de la ligne (AC-1, AC-2) selon sa forme (`vatLineForm`). Le code et sa provenance
 * ne s'écrivent qu'une fois (C-82-5-48) : offert, c'est le champ du sélecteur qui les dit ; un
 * code absent de la liste du sélecteur est dit « TVA : nom (CODE) ». Montants CHF à la forme
 * suisse ; hors CHF, un `fee` ou une `rule` dit « au cours du mois du paiement », jamais un
 * `card_group` (base : le montant du marchand, C-82-5-42).
 */
export function vatLineText(ctx: VatLineContext): VatLineTexts {
	const { vat } = ctx;
	const forme = vatLineForm(vat, ctx.choice);
	switch (forme) {
		case 'none':
			return { lines: [], notices: [] };
		case 'other-code':
			return { lines: [i18nMsg('provider-vat-other-code', 'TVA calculée à l’acceptation')], notices: [] };
		case 'no-code':
			return { lines: [i18nMsg('provider-vat-no-code', 'Aucun code TVA — écrite sans ligne de TVA')], notices: [] };
		case 'not-coded':
			return {
				lines: [
					vat?.status === 'foreign_counterparty'
						? i18nMsg('provider-vat-foreign-counterparty', 'Sans code TVA (contrepartie tenue en devise) — à recoder')
						: i18nMsg(
								'provider-vat-kind-not-automated',
								'Sans code TVA (acquisition ou correction, non automatisée) — à recoder',
							),
				],
				notices: [],
			};
	}
	// `proposed` ou `proposal-unchosen` : `vat` présent, statut codé.
	const v = vat as VatProposalView;
	const offert = ctx.selectorCodes.find((c) => c.id === v.vatCodeId);
	const auCoursDuMois =
		ctx.kind !== 'card_group' && ctx.transactionCurrency !== 'CHF'
			? [i18nMsg('provider-vat-month-rate', 'au cours du mois du paiement')]
			: [];
	const montant = v.taxLine ? chf(v.taxLine.amount) : '';

	// Liste en vol : le code n'est pas dit absent (L1) ; il le sera, ou sera offert, à son arrivée.
	const nonOffert = !offert && ctx.codesPending !== true;

	if (forme === 'proposal-unchosen') {
		const libelle = offert ? libelleOption(offert, ctx.locale) : nomDuCodeAbsent(v);
		// Taux absent ou compte de TVA non désigné (revue de code P1, M1) : aucun montant n'est
		// calculé, la ligne ne le dit pas, et l'avis du statut précède celui de l'impôt préalable.
		// Revue de code P1 de la 82-6 (L4) : code absent de la liste lue, donc impossible à choisir —
		// l'avis du statut (« ce code serait refusé tant que… ») ne se dit pas ; seul reste l'avis
		// « non offert ; rechargez la revue », le seul geste possible. Liste en vol : il se dit, le
		// code pouvant devenir offert à l'arrivée de la liste.
		const avis = nonOffert ? null : avisDuStatut(v, true);
		// Story 82-6 (AC-2) : une ligne n'invite à choisir le code que s'il est offert — ni absent de
		// la liste lue, ni liste encore en vol (le sélecteur n'est pas là). Les clés `-not-offered`
		// portent un nom plus étroit que leur usage : textes neutres, sans invitation (C-82-6-2).
		const sansInvite = !offert;
		let ligne: string;
		if (v.taxLine) {
			ligne = sansInvite
				? i18nMsg(
						'provider-vat-proposed-input-tax-not-offered',
						'Proposé : { $code }, TVA déductible { $amount } CHF calculée du montant payé — à comparer à la pièce',
						{ code: libelle, amount: montant },
					)
				: i18nMsg(
						'provider-vat-proposed-input-tax',
						'Proposé : { $code }, TVA déductible { $amount } CHF calculée du montant payé — à comparer à la pièce ; choisissez ce code pour l’écrire',
						{ code: libelle, amount: montant },
					);
		} else {
			ligne = sansInvite
				? i18nMsg(
						'provider-vat-proposed-input-tax-no-amount-not-offered',
						'Proposé : { $code }, TVA déductible calculée du montant payé — à comparer à la pièce',
						{ code: libelle },
					)
				: i18nMsg(
						'provider-vat-proposed-input-tax-no-amount',
						'Proposé : { $code }, TVA déductible calculée du montant payé — à comparer à la pièce ; choisissez ce code pour l’écrire',
						{ code: libelle },
					);
		}
		// L'avis de l'impôt préalable a trois états (AC-2.2) : offert ; absent, liste en vol ; absent
		// de la liste lue. `sansInvite` seul ne suffit pas : « se charge » serait faux liste lue.
		let avisImpotPrealable: string;
		if (offert) {
			avisImpotPrealable = i18nMsg(
				'provider-vat-input-tax-notice',
				'TVA déductible calculée du montant payé — à comparer à la pièce : elle n’est écrite que si vous choisissez ce code.',
			);
		} else if (!nonOffert) {
			avisImpotPrealable = i18nMsg(
				'provider-vat-input-tax-notice-pending',
				'TVA déductible calculée du montant payé — à comparer à la pièce : elle n’est écrite que sur un code choisi ; la liste des codes se charge.',
			);
		} else {
			avisImpotPrealable = i18nMsg(
				'provider-vat-input-tax-notice-not-offered',
				'TVA déductible calculée du montant payé — à comparer à la pièce : elle ne sera pas écrite, ce code n’est pas offert ; rechargez la revue.',
			);
		}
		return {
			lines: [ligne, ...(v.taxLine ? auCoursDuMois : [])],
			notices: [...(avis === null ? [] : [avis]), avisImpotPrealable],
		};
	}

	const lines: string[] = [];
	if (nonOffert) lines.push(i18nMsg('provider-vat-code-absent', 'TVA : { $name } ({ $code })', { name: codeLabel({ label: v.label }), code: v.code }));
	const notices: string[] = [];
	const avis = avisDuStatut(v, false);
	if (avis !== null) notices.push(avis);
	if (v.status === 'coded') {
		let montants = false;
		if (v.taxLine) {
			const account = accountNumberName(ctx.accounts, v.taxLine.accountId);
			lines.push(
				v.explicitChoiceRequired
					? i18nMsg(
							'provider-vat-tax-line-input-tax',
							'dont TVA déductible { $amount } CHF (compte { $account }), calculée du montant payé — à comparer à la pièce',
							{ amount: montant, account },
						)
					: i18nMsg('provider-vat-tax-line', 'dont TVA { $amount } CHF (compte { $account }), calculée du montant payé', {
							amount: montant,
							account,
						}),
			);
			montants = true;
		} else {
			const genre = ctx.codes.find((c) => c.id === v.vatCodeId)?.kind;
			const comprise = (v.method === 'net_tax_rate' || v.method === 'flat_rate') && genre !== undefined && genre !== 'outside';
			lines.push(
				comprise
					? i18nMsg('provider-vat-included', 'TVA comprise, sans ligne de TVA ({ $method })', {
							method: vatMethodLabel(v.method as string),
						})
					: i18nMsg('provider-vat-no-tax-line', 'Sans ligne de TVA'),
			);
		}
		if (v.nonDeductibleAmount !== undefined) {
			lines.push(
				i18nMsg('provider-vat-non-deductible', 'dont { $amount } CHF non déductible, porté à la charge', {
					amount: chf(v.nonDeductibleAmount),
				}),
			);
			montants = true;
		}
		if (montants) lines.push(...auCoursDuMois);
	}
	return { lines, notices };
}

/** Le texte sous le choix d'un paiement par carte groupé (82-5a, C-82-5-12 révisé). */
export function cardGroupNoteText(): string {
	return i18nMsg(
		'provider-vat-card-group-note',
		'Les frais et l’écart de change du groupe sont écrits sans code TVA ; recodez-les au besoin.',
	);
}

/** Le nom accessible du sélecteur d'une ligne, distinct par transaction. */
export function vatSelectLabelText(transactionId: number): string {
	return i18nMsg('provider-vat-select-label', 'Code TVA — transaction { $id }', { id: String(transactionId) });
}
