/**
 * Story 84-3b (AC-1, AC-3, AC-7, AC-8) — les libellés des décomptes de TVA déposés, traduits par
 * `i18nMsg` (repli français égal à la valeur fr-CH).
 *
 * **`switch` littéraux, sans clé composée** (C-3b-8) : aucun site de gabarit neuf ; une valeur
 * inconnue (bundle périmé) s'affiche brute. Patron de `freezeCauseLabel`.
 *
 * `vatReturnNoticeLabel` (C-3b-13) : 84-4b y a ajouté les cinq codes de 84-4a et leurs liens
 * (`vatReturnNoticeAction`, `vatReturnNoticeDeclaredDelta`) ; 84-5 y ajoute le sien, sans récrire
 * la fonction ni la clé du repli.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatReportAmount } from '$lib/features/reports/reports.api';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { vatFormBoxLabelFor } from '$lib/features/vat-form/vat-form-labels';
import { buildVatFormSearch } from '$lib/features/vat-form/vat-form-url';
import { isNonZeroDelta } from './vat-returns-correction';
// Story tva4b-6 — import circulaire assumé (`vat-annual.ts` lit ce module) : seules des fonctions
// s'y croisent, appelées après le chargement des deux modules.
import { vatAnnualPeriodLabel } from './vat-annual';
import type { VatReturnNotice } from './vat-returns.types';

/**
 * Le libellé d'un statut : celui d'une période (`none`, `draft`, `filed`, `reopened`) ou d'une
 * version (`superseded`, pour l'historique de 84-4b) ; une valeur inconnue, brute.
 */
export function vatReturnStatusLabel(status: string): string {
	switch (status) {
		case 'none':
			return i18nMsg('vat-returns-status-none', 'Non déposée');
		case 'draft':
			return i18nMsg('vat-returns-status-draft', 'Brouillon');
		case 'filed':
			return i18nMsg('vat-returns-status-filed', 'Déposée');
		case 'reopened':
			return i18nMsg('vat-returns-status-reopened', 'Rouverte');
		case 'superseded':
			return i18nMsg('vat-returns-status-superseded', 'Remplacée');
		default:
			return status;
	}
}

/** Le libellé d'un genre de décompte (`initial`, `correction`, `annual`) ; inconnu, brut. */
export function vatReturnKindLabel(kind: string): string {
	switch (kind) {
		case 'initial':
			return i18nMsg('vat-returns-kind-initial', 'Décompte initial');
		case 'correction':
			return i18nMsg('vat-returns-kind-correction', 'Décompte rectificatif');
		case 'annual':
			return i18nMsg('vat-returns-kind-annual', 'Concordance annuelle');
		default:
			return kind;
	}
}

/**
 * Les codes de notice dont `vatReturnNoticeLabel` a un libellé propre : les cinq de 84-4a (AC-6),
 * dans l'ordre où le serveur les rend ; 84-5 y ajoute le sien (arbitrage A7).
 */
export const VAT_RETURN_NOTICE_CODES: readonly string[] = [
	'BOOKS_LOCK_COVERS_PERIOD',
	'FISCAL_YEAR_CLOSED_IN_PERIOD',
	'ANNUAL_RECONCILIATION_FILED',
	'PRESCRIPTION_LIKELY',
	'PRESCRIPTION_ABSOLUTE',
	// Story 84-5 (arbitrage A7) : la notice de la création et du dépôt d'une concordance annuelle.
	'PERIOD_REOPENED',
	// Story 84-7 (AC-12) : au dépôt d'une concordance, les brouillons rectificatifs devenus sans objet.
	'CORRECTION_DRAFT_ORPHANED',
];

/** Une chaîne d'un paramètre de notice, sinon `''` (paramètre absent ou d'un autre type). */
function texte(v: unknown): string {
	return typeof v === 'string' || typeof v === 'number' ? String(v) : '';
}

/** Une date d'un paramètre de notice, en forme suisse. */
function date(v: unknown): string {
	const t = texte(v);
	return t === '' ? '' : formatSwissDate(t);
}

/**
 * Story 84-5 — les numéros de période d'un paramètre `periods` : nombres (`[2, 3]`) ou objets
 * (`[{ period: 2, … }]`) ; toute autre valeur est ignorée.
 */
export function periodNumbersOf(value: unknown): number[] {
	if (!Array.isArray(value)) return [];
	const out: number[] = [];
	for (const v of value) {
		if (typeof v === 'number') out.push(v);
		else if (v && typeof v === 'object' && typeof (v as { period?: unknown }).period === 'number')
			out.push((v as { period: number }).period);
	}
	return out;
}

/**
 * La phrase d'une notice de la réponse d'un geste (`[{ code, params }]` : réouverture, création du
 * rectificatif, dépôt). Story 84-4b (AC-5, C-4b-8) : une phrase par code, qui dit **quoi faire**
 * (les liens viennent de `vatReturnNoticeAction`) ; les paramètres en plus sont ignorés. Story 84-5
 * (arbitrage A7) : `PERIOD_REOPENED`, à la création et au dépôt d'une concordance annuelle. Un code
 * inconnu prend la phrase générique `vat-returns-notice-unknown` et un `console.warn` — jamais le
 * code brut.
 */
export function vatReturnNoticeLabel(notice: VatReturnNotice): string {
	const p = notice.params ?? {};
	switch (notice.code) {
		case 'PERIOD_REOPENED':
			return i18nMsg(
				'vat-returns-notice-period-reopened',
				'Périodes rouvertes ({ $periods }) : elles sont regelées au dépôt de la concordance annuelle ; leurs corrections sont déclarées par elle.',
				{ periods: periodNumbersOf(notice.params?.periods).join(', ') },
			);
		case 'CORRECTION_DRAFT_ORPHANED':
			return i18nMsg(
				'vat-returns-notice-correction-draft-orphaned',
				'Brouillons rectificatifs devenus sans objet (périodes { $periods }) : la concordance a déclaré les corrections de ces périodes et les a regelées ; ces brouillons ne se déposent plus. Supprimez-les ; si une correction reste à faire, rouvrez la période.',
				{ periods: periodNumbersOf(notice.params?.periods).join(', ') },
			);
		case 'BOOKS_LOCK_COVERS_PERIOD':
			return i18nMsg(
				'vat-returns-notice-books-lock-covers-period',
				'Le verrou de période couvre la période jusqu’au { $through } (la période finit le { $periodEnd }) : pour corriger ses écritures, levez d’abord le verrou de période.',
				{ through: date(p.booksLockedThrough), periodEnd: date(p.periodEnd) },
			);
		case 'FISCAL_YEAR_CLOSED_IN_PERIOD':
			return i18nMsg(
				'vat-returns-notice-fiscal-year-closed-in-period',
				'Un exercice qui couvre la période est clôturé ({ $names }) : pour corriger ses écritures, un administrateur doit d’abord rouvrir les exercices clôturés jusqu’à celui-ci, en commençant par le plus récent.',
				{ names: Array.isArray(p.fiscalYearNames) ? p.fiscalYearNames.map(texte).join(', ') : texte(p.fiscalYearNames) },
			);
		case 'ANNUAL_RECONCILIATION_FILED':
			return i18nMsg(
				'vat-returns-notice-annual-reconciliation-filed',
				'Une concordance annuelle est déposée pour { $year } ; elle a pu déclarer déjà une part de cette correction. Le rectificatif déclarera l’écart entier avec la version remplacée : assurez-vous de ne pas déclarer deux fois la même différence.',
				{ year: texte(p.year) },
			);
		case 'PRESCRIPTION_LIKELY':
			return i18nMsg(
				'vat-returns-notice-prescription-likely',
				'La période fiscale { $year } est probablement prescrite depuis le { $date }, sauf interruption : vérifiez avant de déposer un rectificatif.',
				{ year: texte(p.year), date: date(p.prescribedFrom) },
			);
		case 'PRESCRIPTION_ABSOLUTE':
			return i18nMsg(
				'vat-returns-notice-prescription-absolute',
				'La période fiscale { $year } est prescrite depuis le { $date } (prescription absolue) : aucune interruption ne la prolonge.',
				{ year: texte(p.year), date: date(p.absolutelyPrescribedFrom) },
			);
		default:
			console.warn('[vatReturnNoticeLabel] notice sans libellé :', notice.code);
			return i18nMsg(
				'vat-returns-notice-unknown',
				'Kesh signale un point à vérifier sur ce dépôt ; le journal d’audit en garde le détail.',
			);
	}
}

/** Le lien d'action d'une notice (AC-5) : où faire ce que la phrase demande. */
export interface VatReturnNoticeLink {
	href: string;
	label: string;
}

/**
 * Story 84-4b (AC-5) — le lien d'action d'une notice : *Paramètres → Verrou de période*,
 * *Paramètres → Exercices*, la concordance déposée (`/vat?returnId=…`) ; `null` pour la prescription
 * et pour un code inconnu. **Aucun geste n'est fait d'office** : un lien seulement.
 */
export function vatReturnNoticeAction(notice: VatReturnNotice): VatReturnNoticeLink | null {
	switch (notice.code) {
		case 'BOOKS_LOCK_COVERS_PERIOD':
			return { href: '/settings', label: i18nMsg('vat-returns-books-lock-link', 'Paramètres → Verrou de période') };
		case 'FISCAL_YEAR_CLOSED_IN_PERIOD':
			return {
				href: '/settings/fiscal-years',
				label: i18nMsg('vat-returns-notice-fiscal-years-link', 'Paramètres → Exercices comptables'),
			};
		case 'ANNUAL_RECONCILIATION_FILED': {
			const id = notice.params?.annualReturnId;
			if (typeof id !== 'number' || !Number.isSafeInteger(id) || id <= 0) return null;
			return {
				href: `/vat?${buildVatFormSearch({ year: null, period: null, box: null, rate: null, returnId: id })}`,
				label: i18nMsg('vat-returns-notice-annual-link', 'Voir la concordance'),
			};
		}
		case 'CORRECTION_DRAFT_ORPHANED': {
			// Story 84-7 (C-7-5) : un lien vers le brouillon s'il n'y en a qu'un ; la phrase nomme les
			// périodes quand il y en a plusieurs.
			const periodes = notice.params?.periods;
			if (!Array.isArray(periodes) || periodes.length !== 1) return null;
			const id = (periodes[0] as { returnId?: unknown } | null)?.returnId;
			if (typeof id !== 'number' || !Number.isSafeInteger(id) || id <= 0) return null;
			return {
				href: `/vat?${buildVatFormSearch({ year: null, period: null, box: null, rate: null, returnId: id })}`,
				label: i18nMsg('vat-returns-notice-draft-link', 'Voir le brouillon'),
			};
		}
		default:
			return null;
	}
}

/** Une ligne de ce que la concordance a déjà déclaré pour la période. */
export interface VatReturnDeclaredLine {
	box: number;
	label: string;
	amount: string;
}

/**
 * Story 86-5b (passe P6, M1) — **la** phrase de l'écriture manuelle d'un décompte en méthode simple, que Kesh ne
 * comptabilise pas (`VAT_SETTLEMENT_METHOD_NOT_SERVED`) : une seule clé, lue par l'écart d'un rectificatif
 * (`VatReturnDelta`) et par le panneau de comptabilisation (version déposée, rouverte ou remplacée). Les comptes :
 * l'impôt des ventes au débit d'un compte de produits, l'impôt sur les acquisitions au débit de la charge de
 * l'achat, le tout au crédit du compte au rôle « Décompte TVA », que le paiement rapproché débite
 * (`reconciliation_vat.rs`, `usable_settlement_account`) ; jamais le compte au rôle « TVA due », que la concordance
 * d'une méthode simple attend à zéro (choix provisoire C-5b-P5b du registre de l'Epic 86).
 */
export function vatReturnSimpleManualEntry(): string {
	return i18nMsg(
		'vat-returns-simple-manual-entry',
		'Passez l’écriture à la main depuis le journal : l’impôt des ventes au débit d’un compte de produits, l’impôt sur les acquisitions au débit du compte de charge de l’achat, et le tout au crédit du compte au rôle « Décompte TVA », celui que le paiement solde ; jamais au compte au rôle « TVA due », que la concordance de cette méthode attend à zéro.',
	);
}

/**
 * Story 86-5b (revue P7, L1) — à la suite de [`vatReturnSimpleManualEntry`], pour une version qui ne porte que
 * l'écart (rectificatif, concordance annuelle) ou qui peut avoir déjà son écriture (version rouverte ou remplacée).
 */
export function vatReturnSimpleManualEntryDelta(): string {
	return i18nMsg('vat-returns-simple-manual-entry-delta', 'Pour ce décompte, passez seulement l’écart avec ce qui est déjà passé.');
}

/**
 * Story 84-4b (AC-5, arbitrage A2) — ce que la concordance a déjà déclaré pour la période
 * (`declaredDelta` de `ANNUAL_RECONCILIATION_FILED`) : une ligne par élément, dans l'ordre servi,
 * libellé du chiffre par la fonction de 83-2b (`vatFormBoxLabel`) et montant suisse (chaîne servie,
 * aucun calcul) ; rien pour un tableau vide, absent ou une autre notice.
 *
 * Story 86-5b (passe P4, M2) — le libellé suit la méthode du décompte (`vatFormBoxLabelFor`) : en
 * méthode simple, le 415 et le 479 prennent les intitulés du formulaire TDFN.
 */
export function vatReturnNoticeDeclaredDelta(notice: VatReturnNotice, method = 'effective'): VatReturnDeclaredLine[] {
	if (notice.code !== 'ANNUAL_RECONCILIATION_FILED') return [];
	const d = notice.params?.declaredDelta;
	if (!Array.isArray(d)) return [];
	return d.flatMap((x: unknown) => {
		if (typeof x !== 'object' || x === null) return [];
		const { box, amount } = x as { box?: unknown; amount?: unknown };
		if (typeof box !== 'number' || typeof amount !== 'string') return [];
		return [{ box, label: vatFormBoxLabelFor(box, method), amount: formatReportAmount(amount) }];
	});
}

/**
 * Le montant d'un instantané (`totals.payableRounded`, signé), au signe dit en toutes lettres :
 * « … à payer à l'AFC » (positif ou nul), « … à recevoir de l'AFC » (négatif). Aucun calcul :
 * seul le signe de la chaîne est lu.
 */
export function vatReturnPayablePhrase(payableRounded: string): string {
	const brut = payableRounded.trim();
	// Story 84-4b, revue de code P2 (L-7) : « négatif non nul » par la règle commune de l'écart.
	const negatif = brut.startsWith('-') && isNonZeroDelta(brut);
	const amount = formatReportAmount(unsignedAmountString(brut));
	return negatif
		? i18nMsg('vat-returns-amount-receivable', '{ $amount } à recevoir de l’AFC', { amount })
		: i18nMsg('vat-returns-amount-payable', '{ $amount } à payer à l’AFC', { amount });
}

/**
 * Story tva4b-5 (AC-11, C-6-16) — une chaîne décimale signée sans son « - » de tête (rognée) : le
 * montant d'un champ qui ne porte que des montants positifs, le sens étant dit à part. Aucun calcul
 * (jamais `Number`). Réemployée par tva4b-6.
 */
export function unsignedAmountString(value: string): string {
	return value.trim().replace(/^-/, '');
}

/**
 * Revue de code P2 (issue 15) — un montant décimal servi (`338.8500`) montré à deux décimales
 * (`338.85`) dans un champ de saisie : des zéros de queue au-delà du centime sont retirés, un
 * montant entier ou à une décimale est complété. Une décimale significative au-delà du centime
 * n'est jamais coupée (la valeur est rendue telle quelle). Aucun calcul, jamais `Number`.
 */
export function amountTwoDecimals(value: string): string {
	const m = /^(\d+)(?:\.(\d*))?$/.exec(value);
	if (!m) return value;
	const dec = m[2] ?? '';
	if (dec.length > 2 && /[1-9]/.test(dec.slice(2))) return value;
	return `${m[1]}.${dec.slice(0, 2).padEnd(2, '0')}`;
}

/**
 * Story tva4b-5 (AC-10, C-5-11) — le libellé du statut de paiement servi (`paymentStatus`) :
 * `paid` se dit « Reçu » pour un remboursement (`refund`). `switch` littéral, sans clé composée ;
 * une valeur inconnue s'affiche brute, avec un `console.warn`.
 */
export function vatReturnPaymentStatusLabel(status: string, refund: boolean): string {
	switch (status) {
		case 'open':
			return i18nMsg('vat-returns-payment-status-open', 'Ouvert');
		case 'paid':
			return refund
				? i18nMsg('vat-returns-payment-status-received', 'Reçu')
				: i18nMsg('vat-returns-payment-status-paid', 'Payé');
		case 'overdue':
			return i18nMsg('vat-returns-payment-status-overdue', 'En retard');
		case 'nothing_due':
			return i18nMsg('vat-returns-payment-status-nothing-due', 'Rien à payer');
		default:
			console.warn('[vatReturnPaymentStatusLabel] statut inconnu :', status);
			return status;
	}
}

/**
 * Story 87-4 (C-4-24, C-5b-13) — la phrase du retard d'un paiement servi en `overdue`, selon son
 * sens : intérêt moratoire (`payment`, art. 87 LTVA), rémunératoire (`refund`, art. 88 al. 4), ou
 * phrase neutre (sens inconnu). `dueDate` et `interestFrom` sont les dates **servies** (aucun calcul
 * ici). **Seule** écriture de ces phrases : le panneau Paiement du décompte et l'échéancier
 * l'appellent, l'écran des acomptes (87-5b) aussi.
 */
export function vatPaymentOverduePhrase(
	direction: 'payment' | 'refund' | null,
	dueDate: string | null,
	interestFrom: string | null,
): string {
	const date = formatSwissDate(dueDate ?? '');
	const from = formatSwissDate(interestFrom ?? '');
	if (direction === 'payment') {
		return i18nMsg(
			'vat-returns-payment-overdue-payment',
			'L’échéance du { $date } est passée : un intérêt moratoire court depuis le { $from } (art. 87 LTVA) ; Kesh ne le calcule pas, l’AFC le facture.',
			{ date, from },
		);
	}
	if (direction === 'refund') {
		return i18nMsg(
			'vat-returns-payment-overdue-refund',
			'Remboursement attendu depuis le { $date } ; l’AFC doit un intérêt rémunératoire dès le 61e jour (art. 88 al. 4 LTVA) ; Kesh ne le calcule pas.',
			{ date },
		);
	}
	return i18nMsg(
		'vat-returns-payment-overdue-neutral',
		'L’échéance du { $date } est passée : un intérêt court depuis le { $from } (moratoire sur un supplément, art. 87 LTVA ; rémunératoire sur un remboursement, art. 88 al. 4 LTVA) ; Kesh ne le calcule pas.',
		{ date, from },
	);
}

/**
 * Story 87-5b (AC-3, AC-11) — le libellé du lien vers l'écriture de paiement rapprochée, « Voir
 * l'écriture de paiement » : **seule** écriture de la clé et de son repli, lue par le panneau
 * *Paiement* du décompte et par l'écran des acomptes.
 */
export function vatPaymentEntryLinkLabel(): string {
	return i18nMsg('vat-returns-payment-entry-link', 'Voir l’écriture de paiement');
}

/**
 * Story tva4b-5 (AC-8) — une référence RF groupée par quatre caractères, pour l'affichage seul (la
 * valeur entière reste celle du serveur). Fonction pure.
 */
export function formatRfReference(rf: string): string {
	return (rf.match(/.{1,4}/g) ?? []).join(' ');
}

/**
 * Story tva4b-5 (C-5-14) — la phrase d'un avertissement, d'un blocage ou d'une notice servis par
 * tva4b-1 et tva4b-3 : le `message` traduit par le serveur s'il est non vide, sinon la phrase de
 * `vatReturnNoticeLabel` (générique pour un code qu'elle ne connaît pas, avec son `console.warn`).
 */
export function vatReturnServedNoticeLabel(notice: VatReturnNotice): string {
	const m = notice.message?.trim() ?? '';
	return m !== '' ? m : vatReturnNoticeLabel(notice);
}

/**
 * Story tva4b-5 (AC-5) — la raison pour laquelle la comptabilisation ne s'annule pas
 * (`settled.cancelBlockedBy`) ; une valeur inconnue s'affiche brute, avec un `console.warn`.
 */
export function vatSettlementCancelBlockedLabel(code: string): string {
	switch (code) {
		case 'VAT_SETTLEMENT_PAID':
			return i18nMsg(
				'vat-returns-settlement-cancel-blocked-paid',
				'Le paiement est rapproché : annulez d’abord le rapprochement, depuis le détail de l’import bancaire.',
			);
		case 'VAT_SETTLEMENT_LATER_VERSION_SETTLED':
			return i18nMsg(
				'vat-returns-settlement-cancel-blocked-later',
				'Une version plus récente est comptabilisée : annulez d’abord la sienne.',
			);
		default:
			console.warn('[vatSettlementCancelBlockedLabel] raison inconnue :', code);
			return code;
	}
}

/**
 * Story tva4b-6 (AC-14, C-6-2) — **la** référence d'un décompte, telle que le serveur la sert sous
 * trois formes : `settledVatReturn` (concordance, tva4b-2) et `vatSettlement` (détail d'une
 * écriture) complètes ; `vatLiability.vatReturn` (rapprochement, tva4b-4) sans `vatReturnId` ni
 * bornes — l'identifiant y est `target.id`. `revision` est le numéro de version du décompte de la
 * période (jamais la colonne `version` du verrou optimiste).
 */
export interface VatReturnRef {
	year: number;
	period: number;
	/** `monthly` | `quarterly` | `half_yearly` | `yearly` ; une valeur inconnue prend le repli du helper. */
	periodicity: string;
	/** `initial` | `correction` | `annual`. */
	kind: string;
	revision?: number;
	periodStart?: string;
	periodEnd?: string;
	vatReturnId?: number;
}

/**
 * Story tva4b-6 (AC-14) — le libellé d'une référence de décompte : la période
 * (`vatAnnualPeriodLabel`) pour un décompte initial ; suivie du genre et de la version pour un
 * rectificatif (« Trimestre 2 de 2026 — Décompte rectificatif, version 2 ») ; « Concordance annuelle
 * 2026 » pour une concordance. Seul gabarit de période des écrans de tva4b-6.
 */
export function vatReturnRefLabel(ref: VatReturnRef): string {
	if (ref.kind === 'annual') {
		return i18nMsg('vat-returns-annual-title', 'Concordance annuelle { $year }', { year: ref.year });
	}
	const period = vatAnnualPeriodLabel(ref.periodicity, ref.period, ref.year);
	if (ref.kind !== 'correction') return period;
	const kind = vatReturnKindLabel(ref.kind);
	return ref.revision !== undefined
		? i18nMsg('vat-returns-ref-correction', '{ $period } — { $kind }, version { $revision }', {
				period,
				kind,
				revision: ref.revision,
			})
		: i18nMsg('vat-returns-ref-correction-no-revision', '{ $period } — { $kind }', { period, kind });
}

/**
 * Story tva4b-6 (AC-14, C-6-4) — l'adresse d'un décompte à l'écran *Décompte TVA*
 * (`/vat?returnId=…`), écrite par l'écrivain canonique de l'adresse de l'écran.
 */
export function vatReturnHref(id: number): string {
	return `/vat?${buildVatFormSearch({ year: null, period: null, box: null, rate: null, returnId: id })}`;
}

/** Longueur de l'abréviation d'une empreinte. */
const SHORT_HASH_LENGTH = 12;

/**
 * L'abréviation d'une empreinte (C-3b-14) : ses douze premiers caractères suivis de « … » si elle
 * est plus longue, inchangée sinon. L'empreinte entière va en `title` et au lecteur d'écran.
 * Réemployée par 84-6b.
 */
export function shortHash(value: string): string {
	return value.length > SHORT_HASH_LENGTH ? `${value.slice(0, SHORT_HASH_LENGTH)}…` : value;
}
