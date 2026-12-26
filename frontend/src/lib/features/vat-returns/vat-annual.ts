/**
 * Story 84-5 (AC-21, AC-22) — fonctions pures de la section « Concordance annuelle » : chiffres
 * avec ou sans différence, libellés des délais, des blocages et des notices, traduits par
 * `i18nMsg` (repli français égal à la valeur fr-CH).
 *
 * **`switch` littéraux, sans clé composée** (patron de `vat-returns-labels.ts`) : aucun site de
 * gabarit neuf ; un statut inconnu s'affiche brut, un code de blocage ou de notice inconnu prend
 * une phrase générique (jamais le code brut). Aucun calcul de montant : les montants sont des
 * chaînes décimales du serveur, seul leur zéro est lu (`isAmountZero`).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { isAmountZero, vatFormPeriodLabel, VAT_FORM_PERIOD_LABELS } from '$lib/features/vat-form/vat-form-labels';
import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import { periodNumbersOf, vatReturnNoticeLabel } from './vat-returns-labels';
import type {
	VatAnnualBlocking,
	VatAnnualDeadline,
	VatAnnualNotice,
	VatReturnLine,
} from './vat-returns.types';

/** Vrai pour un montant non nul ; une valeur absente compte pour nulle. */
function nonNul(v: string | null | undefined): boolean {
	return v !== null && v !== undefined && !isAmountZero(String(v));
}

/**
 * Vrai si un chiffre comparé porte une différence : son delta, ou, concordance déposée, le
 * montant qu'elle a déclaré.
 */
export function hasDifference(f: { delta: string; declared?: string | null }): boolean {
	return nonNul(f.delta) || nonNul(f.declared);
}

/** Les chiffres répartis : avec différence (affichés), sans (repliés), ordre conservé. */
export function splitByDifference<T extends { delta: string; declared?: string | null }>(
	figures: readonly T[],
): { different: T[]; same: T[] } {
	const different: T[] = [];
	const same: T[] = [];
	for (const f of figures) (hasDifference(f) ? different : same).push(f);
	return { different, same };
}

/**
 * Les lignes par taux dont la base ou l'impôt diffère. Story 86-5b (AC-15) : généralisée à toute
 * ligne qui porte `deltaBase` et `deltaTax` (les lignes par activité, dont l'impôt peut être
 * `null`, compté nul).
 */
export function nonZeroRateLines<T extends { deltaBase: string; deltaTax: string | null }>(lines: readonly T[]): T[] {
	return lines.filter((l) => nonNul(l.deltaBase) || nonNul(l.deltaTax));
}

/** La clé stable d'une ligne du delta (une ligne d'écriture peut porter plusieurs chiffres). */
export function vatAnnualLineKey(l: VatReturnLine, index: number): string {
	return `${l.journalEntryLineId}-${l.formBox ?? 'x'}-${l.rate ?? 'x'}-${l.vatRole}-${index}`;
}

/** Le libellé d'une période ; une périodicité inconnue donne « année / n ». */
export function vatAnnualPeriodLabel(periodicity: string, period: number, year: number): string {
	return periodicity in VAT_FORM_PERIOD_LABELS
		? vatFormPeriodLabel(periodicity as VatPeriodicity, period, year)
		: `${year} / ${period}`;
}

/** Le statut d'un délai de correction, en texte (jamais en couleur seule) ; inconnu, brut. */
export function vatAnnualDeadlineStatusLabel(status: string): string {
	switch (status) {
		case 'open':
			return i18nMsg('vat-returns-annual-deadline-status-open', 'ouvert');
		case 'deadline_passed':
			return i18nMsg('vat-returns-annual-deadline-status-deadline-passed', 'délai dépassé');
		case 'finalized':
			return i18nMsg('vat-returns-annual-deadline-status-finalized', 'finalisée');
		default:
			return status;
	}
}

/** L'exercice d'un délai : son nom, ou sa fin supposée s'il n'existe pas dans Kesh. */
export function vatAnnualDeadlineFiscalYear(d: VatAnnualDeadline): string {
	if (d.fiscalYearName && !d.assumedFiscalYearEnd)
		return i18nMsg('vat-returns-annual-deadline-fiscal-year', '« { $name } »', { name: d.fiscalYearName });
	return i18nMsg('vat-returns-annual-deadline-fiscal-year-assumed', 'Exercice supposé clos le { $end }', {
		end: formatSwissDate(d.fiscalYearEnd),
	});
}

/** La phrase d'un délai (AC-21 (1)) : la période où corriger, l'échéance, la finalisation. */
export function vatAnnualDeadlineText(d: VatAnnualDeadline): string {
	return i18nMsg(
		'vat-returns-annual-deadline',
		'Corrections au plus tard dans le décompte du { $from } au { $till } (dû le { $filingDue }) ; année finalisée par l’AFC le { $finalizedOn }',
		{
			from: formatSwissDate(d.deadlinePeriod.from),
			till: formatSwissDate(d.deadlinePeriod.till),
			filingDue: formatSwissDate(d.filingDue),
			finalizedOn: formatSwissDate(d.finalizedOn),
		},
	);
}

/** Un élément de « ce qui manque » : sa phrase, et la période ou le décompte vers lequel mener. */
export interface VatAnnualBlockingItem {
	key: string;
	code: string;
	text: string;
	/** La période à ouvrir (lien « Préparer le dépôt » ou « Ouvrir le brouillon »), ou `null`. */
	period: number | null;
}

/** Les blocages en éléments, une ligne par période pour `period_not_filed` et `period_draft_pending`. */
export function vatAnnualBlockingItems(
	blocking: readonly VatAnnualBlocking[],
	year: number,
	periodicity: string,
): VatAnnualBlockingItem[] {
	const items: VatAnnualBlockingItem[] = [];
	for (const b of blocking) {
		switch (b.code) {
			case 'period_not_filed':
				for (const n of periodNumbersOf(b.params?.periods))
					items.push({
						key: `${b.code}-${n}`,
						code: b.code,
						period: n,
						text: i18nMsg('vat-returns-annual-blocking-period-not-filed', '{ $period } : aucun décompte déposé.', {
							period: vatAnnualPeriodLabel(periodicity, n, year),
						}),
					});
				break;
			case 'period_draft_pending':
				for (const n of periodNumbersOf(b.params?.periods))
					items.push({
						key: `${b.code}-${n}`,
						code: b.code,
						period: n,
						text: i18nMsg(
							'vat-returns-annual-blocking-period-draft-pending',
							'{ $period } : un brouillon de décompte attend d’être déposé ou supprimé.',
							{ period: vatAnnualPeriodLabel(periodicity, n, year) },
						),
					});
				break;
			case 'annual_draft_exists':
				items.push({
					key: b.code,
					code: b.code,
					period: null,
					text: i18nMsg(
						'vat-returns-annual-blocking-annual-draft-exists',
						'Un brouillon de concordance annuelle existe déjà : déposez-le ou supprimez-le.',
					),
				});
				break;
			case 'annual_filed':
				items.push({
					key: b.code,
					code: b.code,
					period: null,
					text: i18nMsg('vat-returns-annual-blocking-annual-filed', 'La concordance annuelle de { $year } est déjà déposée.', {
						year,
					}),
				});
				break;
			case 'year_not_ended':
				items.push({
					key: b.code,
					code: b.code,
					period: null,
					text: i18nMsg(
						'vat-returns-annual-blocking-year-not-ended',
						'L’année n’est pas finie : la concordance annuelle est disponible après le { $till }.',
						{ till: formatSwissDate(String(b.params?.till ?? '')) },
					),
				});
				break;
			default:
				items.push({
					key: `${b.code}-${items.length}`,
					code: b.code,
					period: null,
					text: i18nMsg(
						'vat-returns-annual-blocking-unknown',
						'Un point empêche de préparer la concordance annuelle ; relisez la liste des dépôts de l’année.',
					),
				});
		}
	}
	return items;
}

/**
 * Les phrases d'un blocage rendu par `409 VAT_RETURN_STALE` d'une concordance (AC-22) : un
 * brouillon de rectificatif qui attend se dit par période ; les autres reprennent les phrases de
 * « ce qui manque ».
 */
export function vatAnnualStaleBlockingLabels(
	blocking: readonly VatAnnualBlocking[],
	year: number,
	periodicity: string,
): string[] {
	const out: string[] = [];
	for (const b of blocking) {
		if (b.code === 'period_draft_pending') {
			for (const n of periodNumbersOf(b.params?.periods))
				out.push(
					i18nMsg('vat-returns-annual-stale-blocking-draft-pending', 'Un brouillon de rectificatif attend dans la période { $period }.', {
						period: vatAnnualPeriodLabel(periodicity, n, year),
					}),
				);
		} else {
			out.push(...vatAnnualBlockingItems([b], year, periodicity).map((i) => i.text));
		}
	}
	return out;
}

/** La phrase de `basisChanged` à l'étape « périmé » (AC-22). */
export function vatAnnualStaleBasisChangedLabel(): string {
	return i18nMsg(
		'vat-returns-annual-stale-basis-changed',
		'Une période déposée ou rectifiée a changé depuis le brouillon de la concordance annuelle.',
	);
}

/** Une liste de numéros (chiffres, périodes) écrite « a, b, c ». */
function liste(value: unknown): string {
	return Array.isArray(value) ? value.map((v) => String(typeof v === 'object' && v ? ((v as { period?: unknown }).period ?? '') : v)).join(', ') : '';
}

/**
 * La phrase d'une notice de la concordance annuelle (AC-8, AC-21 (3)). `PERIOD_REOPENED` (arbitrage A7)
 * et `CORRECTION_DRAFT_ORPHANED` (Story 84-7) passent par `vatReturnNoticeLabel` ; un code inconnu prend la phrase du serveur, sinon la
 * phrase générique — jamais le code brut.
 */
export function vatAnnualNoticeLabel(notice: VatAnnualNotice): string {
	const p = notice.params ?? {};
	switch (notice.code) {
		case 'PERIOD_REOPENED':
		// Story 84-7 (AC-12) : au dépôt de la concordance, la phrase commune des notices de dépôt.
		case 'CORRECTION_DRAFT_ORPHANED':
			return vatReturnNoticeLabel(notice);
		case 'FISCAL_YEAR_OPEN':
			return i18nMsg(
				'vat-returns-annual-notice-fiscal-year-open',
				'« { $name } » n’est pas clos : la concordance annuelle s’établit après la clôture des comptes.',
				{ name: String(p.fiscalYearName ?? '') },
			);
		case 'CORRECTION_DEADLINE_PASSED':
			return i18nMsg(
				'vat-returns-annual-notice-correction-deadline-passed',
				'Le délai de correction de l’exercice est dépassé (décompte dû le { $date }, art. 72 LTVA).',
				{ date: formatSwissDate(String(p.filingDue ?? '')) },
			);
		case 'PERIOD_FINALIZED':
			return i18nMsg('vat-returns-annual-notice-period-finalized', 'L’AFC tient l’année pour finalisée depuis le { $date }.', {
				date: formatSwissDate(String(p.finalizedOn ?? '')),
			});
		case 'PERIOD_SPLIT_MISMATCH':
			return i18nMsg(
				'vat-returns-annual-notice-period-split-mismatch',
				'La somme des différences par période ne donne pas celle de l’année aux chiffres { $boxes } : la différence de l’année fait foi.',
				{ boxes: liste(p.boxes) },
			);
		case 'PERIOD_OUTSIDE_REGISTRATION':
			return i18nMsg(
				'vat-returns-annual-notice-period-outside-registration',
				'Périodes déposées hors de l’inscription ({ $periods }) : la concordance annuelle ne les compte pas.',
				{ periods: liste(p.periods) },
			);
		case 'PORTAL_IMPORT_UNCONFIRMED':
			return i18nMsg(
				'vat-returns-annual-notice-portal-import-unconfirmed',
				'L’import de la concordance annuelle (type 3) au portail de l’AFC n’est confirmé par aucune page de l’AFC : si le portail le refuse, saisissez la colonne « Différence » du tableau imprimé.',
			);
		case 'NO_DIFFERENCE':
			return i18nMsg(
				'vat-returns-annual-notice-no-difference',
				'Aucune différence entre les décomptes déposés et le grand livre de l’année : il n’y a rien à déposer.',
			);
		default:
			return notice.message && notice.message.trim() !== '' ? notice.message : vatReturnNoticeLabel(notice);
	}
}
