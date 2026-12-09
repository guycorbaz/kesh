/**
 * Story 88-2 (AC-7) — ce que la fiche d'une écriture dit de ses **gels** :
 * la cause la plus stricte du geste « montants » (une phrase traduite, compte
 * et date en forme suisse), ce qui reste permis, et les autres gels en une
 * ligne (« Aussi : … »).
 *
 * ⚠️ Le serveur rend des **causes** structurées (`editPermission`), jamais une
 * phrase : la traduction se fait ici. `switch` exhaustif, comme
 * `blocker-messages.ts` : une cause neuve fait rougir le type-check.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/features/reports/reports.api';
import type { EditPermission, FreezeCause, ModificationBlocker } from './journal-entries.types';

/** La phrase d'une cause de gel ; une cause inconnue (bundle périmé) : `''`. */
export function freezeCauseLabel(cause: FreezeCause): string {
	const d = cause.details ?? {};
	const account = d.accountNumber ?? cause.label ?? '';
	const date = formatSwissDate(d.through ?? '');
	const name = d.fiscalYearName ?? cause.label ?? '';
	switch (cause.code) {
		case 'FISCAL_YEAR_CLOSED':
			return i18nMsg('journal-entries-freeze-fiscal-year-closed', 'L’exercice { $name } est clôturé.', {
				name
			});
		case 'LATER_FISCAL_YEAR_CLOSED':
			return i18nMsg(
				'journal-entries-freeze-later-fiscal-year-closed',
				'L’exercice postérieur { $name } est clôturé, et son bilan reprend cette écriture.',
				{ name }
			);
		case 'VAT_RETURN_FILED':
			return i18nMsg(
				'journal-entries-freeze-vat-return-filed',
				'Un décompte de TVA déposé couvre cette écriture.'
			);
		case 'ACCOUNT_FROZEN_FULL':
			return i18nMsg(
				'journal-entries-freeze-account-full',
				'Le compte { $account } est gelé complètement jusqu’au { $date }.',
				{ account, date }
			);
		case 'PERIOD_LOCKED':
			return i18nMsg(
				'journal-entries-freeze-period-locked',
				'La période est verrouillée jusqu’au { $date }.',
				{ date }
			);
		case 'ACCOUNT_FROZEN_AMOUNTS':
			return i18nMsg(
				'journal-entries-freeze-account-amounts',
				'Les montants du compte { $account } sont gelés jusqu’au { $date }.',
				{ account, date }
			);
		default: {
			const _exhaustif: never = cause.code;
			void _exhaustif;
			return '';
		}
	}
}

/**
 * Ce que la fiche dit des gels, **en plus** du motif de `modificationBlockedBy`
 * — chaque partie `null` quand elle n'a rien à ajouter.
 */
export interface EditPermissionNotice {
	/** La cause la plus stricte du geste « montants ». */
	cause: string | null;
	/** Ce qui reste permis. */
	remaining: string | null;
	/** Les autres gels, en une ligne. */
	others: string | null;
}

/**
 * La phrase des gels de la fiche (Story 88-2, AC-7, amendé à la revue de code
 * P1), ou `null` si elle n'a rien à dire : geste « montants » permis, ou
 * `editPermission` absent d'un serveur plus ancien.
 *
 * ⛔ **Le motif d'écran garde la parole** (`modificationBlockedBy`, avec son
 * remède : contre-passation, réouverture, levée du gel). Quand il dit la même
 * cause que la phrase des gels (exercice clos, exercice postérieur clos, gel
 * complet, verrou de période), la phrase ne la répète pas et n'ajoute que les
 * **autres** gels (« Aussi : »), sans phrase de ce qui reste permis — le motif
 * dit les montants, le bouton *Modifier les attributs* se montre de lui-même.
 * Sinon elle dit la cause du gel le plus strict, puis ce qui reste permis
 * (Story 82-2b, C-82-2-25, C-82-2-31, C-82-2-32), selon `buttonOffered` — le
 * prédicat de *Modifier les attributs* (`lineAttributesOffered`), calculé une
 * fois par la fiche :
 *
 * - (a) cause autre que le gel des montants (le motif étant alors une pièce ou
 *   une autre garde) : bouton offert → « les montants ne se modifient plus ; ce
 *   que l'écriture permet encore de corriger … se corrige par « Modifier les
 *   attributs » » ; non offert → « l'écriture est en lecture seule » ;
 * - (b) **gel des montants**, écriture **modifiable** : « seuls le journal, le
 *   libellé, le code TVA et les comptes analytiques restent modifiables »,
 *   *Modifier* restant offert, quel que soit le prédicat ;
 * - (c) gel des montants, écriture **non modifiable** (pièce, lettrage,
 *   réévaluation, contre-passation) : bouton offert → la phrase de (a) ; non
 *   offert → rien, la phrase n'annonçant rien qui ne soit offert.
 */
export function editPermissionNotice(
	entry: {
		modifiable: boolean;
		modificationBlockedBy: ModificationBlocker | null;
		editPermission?: EditPermission;
	},
	buttonOffered = false
): EditPermissionNotice | null {
	const permission = entry.editPermission;
	const cause = permission?.amounts.cause;
	if (!permission || permission.amounts.verdict === 'allowed' || !cause) return null;
	const autres = permission.freezes
		.filter((g) => !(g.code === cause.code && g.label === cause.label))
		.map(freezeCauseLabel)
		.filter((t) => t !== '');
	const others =
		autres.length === 0
			? null
			: `${i18nMsg('journal-entries-freeze-others', 'Aussi :')} ${autres.join(' ')}`;
	if (entry.modificationBlockedBy === cause.code) {
		return others === null ? null : { cause: null, remaining: null, others };
	}
	const amountsFrozen = cause.code === 'ACCOUNT_FROZEN_AMOUNTS';
	let remaining: string | null;
	if (amountsFrozen && entry.modifiable) {
		remaining = i18nMsg(
			'journal-entries-freeze-remaining-attributes',
			'Seuls le journal, le libellé, le code TVA et les comptes analytiques restent modifiables : on n’y supprime ni ne déplace rien.'
		);
	} else if (buttonOffered) {
		remaining = i18nMsg(
			'journal-entries-line-attributes-remaining',
			'Les montants ne se modifient plus ; ce que l’écriture permet encore de corriger (code TVA, base déclarée, libellé, comptes analytiques) se corrige par « Modifier les attributs ».'
		);
	} else if (amountsFrozen) {
		remaining = null;
	} else {
		remaining = i18nMsg(
			'journal-entries-freeze-remaining-read-only',
			'L’écriture est en lecture seule.'
		);
	}
	return { cause: freezeCauseLabel(cause), remaining, others };
}
