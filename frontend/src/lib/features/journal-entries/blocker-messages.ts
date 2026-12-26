/**
 * Motifs traduits de la fiche d'une écriture — ce qui empêche de la
 * **contre-passer** (Story 24-4a) et de la **modifier** (Story 15-8a, #532).
 *
 * ⚠️ Le serveur rend un **code**, jamais une phrase : c'est ici que la
 * traduction se fait. Des `switch` exhaustifs plutôt qu'une table indexée, pour
 * qu'un code neuf fasse rougir le type-check au lieu d'afficher du vide.
 *
 * ⛔ **Une seule source pour les codes communs** : les huit motifs (sept jusqu'à la Story
 * tva4b-6, qui ajoute `OWNED_BY_VAT_RETURN`) de pièce ou
 * de contre-passation que la modification partage avec la contre-passation
 * rendent les mêmes messages (mêmes clés), parce que le serveur les refuse sous
 * les mêmes codes — DRY, extrait de la fiche par la Story 15-8a.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/features/reports/reports.api';
import type { ModificationBlocker, ReversalBlocker } from './journal-entries.types';

/** Motif de contre-passation, traduit (Story 24-4a). */
export function reversalBlockerLabel(code: ReversalBlocker): string {
	switch (code) {
		case 'IS_A_REVERSAL':
			return i18nMsg(
				'journal-entries-reverse-blocked-is-a-reversal',
				'Cette écriture est elle-même une contre-passation.'
			);
		case 'ALREADY_REVERSED':
			return i18nMsg(
				'journal-entries-reverse-blocked-already-reversed',
				'Cette écriture a déjà été contre-passée.'
			);
		case 'OWNED_BY_INVOICE':
			return i18nMsg(
				'journal-entries-reverse-blocked-invoice',
				'Cette écriture appartient à une facture client : dévalidez la facture, ou corrigez-la par un avoir.'
			);
		case 'OWNED_BY_CREDIT_NOTE':
			return i18nMsg(
				'journal-entries-reverse-blocked-credit-note',
				"Cette écriture est celle d'un avoir, qui est déjà une contre-passation."
			);
		case 'OWNED_BY_SUPPLIER_INVOICE':
			return i18nMsg(
				'journal-entries-reverse-blocked-supplier-invoice',
				'Cette écriture appartient à une facture fournisseur : elle se corrige depuis la fiche de la facture, qui indique ce qui est possible.'
			);
		case 'OWNED_BY_SETTLEMENT':
			return i18nMsg(
				'journal-entries-reverse-blocked-settlement',
				"Cette écriture est un règlement de facture : annulez le règlement depuis la fiche de la facture, qui indique si c'est possible."
			);
		// Story tva4b-6 (AC-10) — la clé et le texte de tva4b-1 (`errors.rs`), recopiés en repli : cette
		// story n'écrit ni l'une ni l'autre.
		case 'OWNED_BY_VAT_RETURN':
			return i18nMsg(
				'journal-entries-reverse-blocked-vat-return',
				"Cette écriture est l'écriture de décompte d'un décompte de TVA : annulez la comptabilisation depuis le décompte, qui indique si c'est possible."
			);
		case 'MATCHED_BANK_TRANSACTION':
			return i18nMsg(
				'journal-entries-reverse-blocked-bank-match',
				"Cette écriture est rapprochée d'une transaction bancaire : annulez le rapprochement depuis le détail de l'import bancaire."
			);
		case 'ACCOUNT_ARCHIVED':
			return i18nMsg(
				'journal-entries-reverse-blocked-account-archived',
				'Un compte de cette écriture a été archivé : réactivez-le pour pouvoir la contre-passer.'
			);
		default: {
			// ⛔ **C'est l'affectation à `never` qui fait rougir**, pas le
			// `default` : ajouter un code au type sans l'ajouter ici casse le
			// type-check. *(Passe 2 de revue de la 24-4a.)*
			const _exhaustif: never = code;
			void _exhaustif;
			// ⚠️ **Et l'on rend une chaîne vide, PAS `_exhaustif`.** À l'exécution,
			// `never` n'est qu'une fiction de compilation : un navigateur au bundle
			// périmé face à un serveur plus récent afficherait le code en clair.
			// *(Passe 3 de revue de la 24-4a.)*
			return '';
		}
	}
}

/**
 * Motif de modification, traduit (Story 15-8a, D8) — `label` est l'étiquette
 * que le serveur rend avec le motif : le nom de l'exercice postérieur clos, la
 * borne du verrou, le numéro de la pièce ou le code de lettrage (suffixés par
 * la fiche).
 */
export function modificationBlockerLabel(
	code: ModificationBlocker,
	label: string | null
): string {
	switch (code) {
		case 'FISCAL_YEAR_CLOSED':
			return i18nMsg(
				'journal-entries-modify-blocked-fiscal-year-closed',
				'L’exercice de cette écriture est clôturé : ses montants restent figés. Corrigez-les par une contre-passation.'
			);
		case 'LATER_FISCAL_YEAR_CLOSED':
			return i18nMsg(
				'journal-entries-modify-blocked-later-fiscal-year-closed',
				'« { $name } », postérieur, est clôturé (le plus proche), et son bilan reprend cette écriture : ses montants restent figés tant qu’il l’est. Corrigez-les par une contre-passation ; sinon, un administrateur rouvre les exercices postérieurs clôturés, en commençant par le plus récent.',
				{ name: label ?? '' }
			);
		case 'ACCOUNT_FROZEN_FULL':
			// Story 88-2 (AC-6, AC-7) — l'étiquette, le numéro du compte, est dans
			// le message (`MODIFICATION_LABEL_IN_MESSAGE`).
			return i18nMsg(
				'journal-entries-modify-blocked-account-frozen-full',
				'Le compte { $account } de cette écriture est gelé complètement : elle reste figée. Corrigez-la par une contre-passation, ou demandez à un administrateur de lever le gel.',
				{ account: label ?? '' }
			);
		case 'PERIOD_LOCKED':
			return i18nMsg(
				'journal-entries-modify-blocked-period-locked',
				'La période est verrouillée jusqu’au { $date } : les montants et les codes TVA de cette écriture, datée dans la période, restent figés. Corrigez-les par une contre-passation.',
				{ date: formatSwissDate(label ?? '') }
			);
		case 'DETACHED_SUPPLIER_SETTLEMENT':
			return i18nMsg(
				'journal-entries-modify-blocked-detached-settlement',
				'Ce paiement appartient à une facture fournisseur annulée : l’argent est sorti, ses montants restent figés. Corrigez-les par une contre-passation.'
			);
		case 'ENTRY_IS_FX_REVALUATION':
			// Story 37-3b (AC-3) — une écriture de réévaluation (37-5) ne se modifie
			// pas ; « Supprimer » reste offert (la fiche le décide).
			return i18nMsg(
				'journal-entries-modify-blocked-fx-revaluation',
				'Cette écriture est une réévaluation des comptes en devise : elle ne se modifie pas. Supprimez-la, puis réévaluez de nouveau.'
			);
		case 'ENTRY_LETTERED':
			// Story 15-1a-ii (AC8) — le code du groupe est suffixé par la fiche,
			// comme un numéro de pièce.
			return i18nMsg(
				'journal-entries-modify-blocked-lettered',
				'Cette écriture est lettrée : délettrez-la d’abord.'
			);
		case 'VAT_TRANSITION_ENTRY':
			// Story 87-3b (AC-5, site 11) — la clé posée par 87-3a (D-18), sans étiquette.
			return i18nMsg(
				'journal-entries-modify-blocked-vat-transition',
				'Cette écriture appartient à une transition TVA (art. 106 OTVA) : elle ne se modifie ni ne se supprime. Une transition se défait par la contre-passation de ses écritures.'
			);
		case 'IS_A_REVERSAL':
		case 'ALREADY_REVERSED':
		case 'OWNED_BY_INVOICE':
		case 'OWNED_BY_CREDIT_NOTE':
		case 'OWNED_BY_SUPPLIER_INVOICE':
		case 'OWNED_BY_SETTLEMENT':
		case 'OWNED_BY_VAT_RETURN':
		case 'MATCHED_BANK_TRANSACTION':
			return reversalBlockerLabel(code);
		default: {
			const _exhaustif: never = code;
			void _exhaustif;
			return '';
		}
	}
}

/**
 * Codes de modification dont l'étiquette est déjà DANS le message (nom de
 * l'exercice, numéro du compte gelé, borne) — la fiche ne la suffixe pas une
 * seconde fois.
 */
export const MODIFICATION_LABEL_IN_MESSAGE: ReadonlySet<ModificationBlocker> = new Set([
	'ACCOUNT_FROZEN_FULL',
	'LATER_FISCAL_YEAR_CLOSED',
	'PERIOD_LOCKED'
]);
