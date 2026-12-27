/**
 * Helpers purs pour les lots de paiement — Story 12.3 (#191).
 */

import { formatAmountOr } from '$lib/shared/utils/amount-format';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { normalizeIban, qrIbanHasValidQrIid } from '$lib/shared/utils/iban';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
import type {
	CreatePaymentBatchResponse,
	PaymentBatchItemResponse,
	PaymentBatchResponse,
	PaymentBatchStatus,
} from './payment-batches.types';

/**
 * Story 101-1 (#1843) — vrai si le compte peut être le compte débité d'un lot de paiement :
 * lié au grand livre, avec un IBAN **suisse ou liechtensteinois ordinaire**. Un compte sans
 * IBAN (carte de crédit), à IBAN étranger ou à QR-IBAN n'est pas proposé : le fichier
 * `pain001` désigne la banque du compte débité par l'IID lu dans l'IBAN, et le serveur refuse
 * le lot en 409 (`PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN`, `PAYMENT_BATCH_ACCOUNT_NOT_SWISS`,
 * `PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN`). Le QR-IBAN se juge par `qrIbanHasValidQrIid`, jamais
 * par une plage recopiée. Les comptes de prestataire se filtrent à part (`withoutProviders`).
 */
export function canDebitPaymentBatch(
	b: Pick<BankAccountSummary, 'iban' | 'journalAccountId'>,
): boolean {
	if (b.journalAccountId === null || b.iban === null) return false;
	const iban = normalizeIban(b.iban);
	if (!iban.startsWith('CH') && !iban.startsWith('LI')) return false;
	return !qrIbanHasValidQrIid(iban);
}

/**
 * Story 89-1 (#1873, M-7) — pourquoi le fichier d'un lot ne se télécharge plus, ou `null`
 * s'il se télécharge : lot annulé (`cancelled`), puis lot dont au moins une ligne est libérée
 * (`partly_released`) — le fichier gardé, s'il en existe un (lot téléchargé), porte encore la
 * facture libérée. Même ordre que le serveur (`download_pain001`).
 */
export function pain001Blocked(
	batch: Pick<PaymentBatchResponse, 'status' | 'items'>,
): 'cancelled' | 'partly_released' | null {
	if (batch.status === 'cancelled') return 'cancelled';
	if (batch.items.some((i) => i.releasedAt !== null)) return 'partly_released';
	return null;
}

/**
 * Story 89-1 (M-2) — l'avertissement que demande le téléchargement, ou `null`. Un lot confirmé
 * reçoit toujours `confirmed`, à chaque téléchargement et quel que soit l'état de son fichier
 * (ses paiements sont comptabilisés : le fichier ne se dépose jamais à la banque). Sinon,
 * `downloaded` dès le second téléchargement, `unknown` pour un lot d'état inconnu, et aucun au
 * premier téléchargement d'un lot créé.
 */
export function downloadWarningKind(
	batch: Pick<PaymentBatchResponse, 'status' | 'pain001FileState'>,
): 'downloaded' | 'unknown' | 'confirmed' | null {
	// `confirmed` d'abord : c'est l'avertissement le plus fort, il prime sur la date et l'inconnu.
	if (batch.status === 'confirmed') return 'confirmed';
	if (batch.pain001FileState === 'downloaded') return 'downloaded';
	if (batch.pain001FileState === 'unknown') return 'unknown';
	return null;
}

/**
 * Story 89-1 (M-2 ; revue de code P3, LOW-5) — le téléchargement demande-t-il l'avertissement ?
 * Oui dès que le fichier a déjà été téléchargé, que son état est inconnu, ou que le lot est
 * confirmé ; jamais au premier téléchargement d'un lot créé tracé.
 */
export function needsDownloadWarning(
	batch: Pick<PaymentBatchResponse, 'status' | 'pain001FileState'>,
): boolean {
	return downloadWarningKind(batch) !== null;
}

/**
 * Story 89-1 (M-5) — l'annulation ordinaire est-elle permise ? Seulement pour un lot créé
 * dont le fichier n'a jamais été téléchargé ; sinon, un administrateur l'annule par
 * `cancel-declared`.
 */
export function ordinaryCancelAllowed(
	batch: Pick<PaymentBatchResponse, 'status' | 'pain001FileState'>,
): boolean {
	return batch.status === 'generated' && batch.pain001FileState === 'not_downloaded';
}

/**
 * Story 89-1 (M-4, revue de code P1 LOW-1) — le bouton « Libérer » d'une ligne s'affiche-t-il
 * (pour un administrateur) ? Seulement si le serveur la dit libérable (`releasable`, calculé
 * par la règle même de la libération : ligne non libérée, qui retient sa facture, lot créé
 * téléchargé ou confirmé, sans le motif `debit_on_statement`, facture à payer). Une facture
 * payée par un lot confirmé n'offre donc pas le bouton. Le serveur reste juge
 * (`PAYMENT_BATCH_ITEM_NOT_RELEASABLE`).
 */
export function canReleaseItem(item: Pick<PaymentBatchItemResponse, 'releasable'>): boolean {
	return item.releasable;
}

/** Formate un montant (string décimal) au format suisse. `''` si vide/invalide. */
export function formatBatchTotal(d: string | null | undefined): string {
	return formatAmountOr(d, '');
}

/**
 * Libellé traduit du statut d'un lot de paiement.
 *
 * ⚠️ **Ces trois valeurs étaient en dur, et rien ne pouvait le signaler** — c'est l'angle
 * mort #255 : sans appel à `i18nMsg`, ni le moissonneur, ni l'allowlist, ni les gardes i18n
 * ne les voyaient. Le doc-comment qui les couvrait — *« Libellé FR du statut d'un X (fallback
 * i18n côté composant) »* — était copié à l'identique dans trois domaines, dont celui où le
 * défaut a fini par se voir à l'écran (story 23-3).
 *
 * ⚠️ **Le défaut était LATENT ici, et c'est la traduction qui l'aurait activé** :
 * `payment-batches-col-status` est encore à l'allowlist, donc personne ne lit aujourd'hui
 * « Status » au-dessus de « Généré ». La story 23-4 traduira cet en-tête — d'où la 23-3b
 * AVANT elle, faute de quoi elle figeait le défaut au lieu de le corriger.
 *
 * ⚠️ **« Généré » est devenu « Créé »** (arbitrage de Guy, 2026-08-20). Le verbe *créer*
 * devient uniforme dans le domaine — `Créer une facture`, `Facture créée.`, et maintenant un
 * lot `Créé` —, et les trois cibles suivent le même verbe. La valeur est **relevée** sur
 * `imported-supplier-invoices-completed`, pas inventée.
 */
export function paymentBatchStatusLabel(status: PaymentBatchStatus): string {
	switch (status) {
		case 'generated':
			return i18nMsg('payment-batches-status-generated', 'Créé');
		case 'confirmed':
			return i18nMsg('payment-batches-status-confirmed', 'Confirmé');
		case 'cancelled':
			return i18nMsg('payment-batches-status-cancelled', 'Annulé');
		default:
			return status;
	}
}

/**
 * Libellé traduit d'un code d'échec per-facture (`FailedProposal`).
 *
 * Les codes viennent du backend et restent des **constantes canoniques** — cf. la
 * § *Pattern batch — FailedProposal per-proposal* de `CLAUDE.md`. Seul leur affichage est
 * traduit ; un code inconnu retombe sur sa valeur brute, ce qui vaut mieux qu'une case vide.
 *
 * ⚠️ **Dix codes. Les six premiers libellés sont RELEVÉS, pas inventés** : `SUPPLIER_INVOICE_NOT_FOUND` sur
 * `reminders-error-invoice-not-found`, les deux IBAN sur
 * `imported-supplier-invoices-error-invalid-iban` — **sans** « du créancier », qui ne
 * s'applique pas ici. `SUPPLIER_INVOICE_NOT_OPEN` dit, depuis la Story v017-4b, « Facture qui
 * n'est pas à payer (brouillon, payée ou annulée) » : le serveur le rend pour tout statut autre
 * que `open` (`payment_batches.rs`), et « non validée » — la première rédaction de la 4b, d'après
 * la décision Q4 — était faux pour une facture payée (revue P1, B-1). `NO_PAYMENT_COORDINATES`
 * dit `Keine Zahlungsverbindung` en allemand : c'est le terme bancaire, et non le calque
 * `Zahlungskoordinaten`.
 *
 * ⚠️ **`ALREADY_IN_GENERATED_BATCH` change de français, et c'est une conséquence directe de
 * l'arbitrage sur le statut.** Il disait « Déjà dans un lot **en cours** » — une troisième
 * formulation pour un statut qui s'appelle `generated` dans le code et s'affiche « Créé » à
 * l'écran. L'utilisateur ne pouvait pas faire le lien entre les deux ; le message reprend
 * désormais le mot exact de la colonne Statut. Laisser cette ligne de côté aurait rendu le
 * correctif incohérent avec lui-même.
 *
 * ⚠️ **Deux de ces libellés sont ÉCRITS par la Story 15-6b (#474), non relevés du
 * glossaire** : `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` — le compte bancaire du lot est lié au
 * compte créanciers de la facture, dont le règlement écrirait `D 2000 / C 2000` (la facture n'entre
 * pas dans le lot, aucun fichier pain.001 ne la porte) — et `SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED`
 * — l'écriture d'achat n'a pas de ligne de crédit, la facture est à vérifier. Le libellé ne nomme
 * pas le compte : le `failed[]` du lot n'affiche que `#id — libellé`, et le compte en cause est
 * celui du compte bancaire choisi à l'écran.
 *
 * ⚠️ **Les clés sont écrites en toutes lettres, jamais construites par gabarit.** Une
 * clé statique est vue par `i18n-keys.test.ts` dès qu'elle manque d'un catalogue ; une clé
 * dynamique demande un motif déclaré, et une carte peut grandir sans qu'aucune garde ne
 * rougisse — c'est exactement ce qui a été mesuré en passe 4 de la story 23-3.
 */
export function failedItemLabel(code: string, details?: unknown): string {
	switch (code) {
		case 'SUPPLIER_INVOICE_NOT_FOUND':
			return i18nMsg('payment-batches-failed-supplier-invoice-not-found', 'Facture introuvable');
		case 'SUPPLIER_INVOICE_NOT_OPEN':
			return i18nMsg('payment-batches-failed-supplier-invoice-not-open',
				'Facture qui n’est pas à payer (brouillon, payée ou annulée)',
			);
		case 'NO_PAYMENT_COORDINATES':
			return i18nMsg(
				'payment-batches-failed-no-payment-coordinates',
				'Pas de coordonnées de paiement (IBAN/QR-IBAN)'
			);
		case 'ALREADY_IN_GENERATED_BATCH':
			return i18nMsg('payment-batches-failed-already-in-generated-batch', 'Déjà dans un lot créé');
		case 'INVALID_IBAN':
			return i18nMsg('payment-batches-failed-invalid-iban', 'IBAN invalide');
		case 'INVALID_QR_IBAN':
			return i18nMsg('payment-batches-failed-invalid-qr-iban', 'QR-IBAN invalide');
		case 'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT':
			return i18nMsg(
				'payment-batches-failed-counterparty-is-claim-account',
				'Le compte bancaire du lot est lié au compte créanciers de cette facture'
			);
		case 'SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED':
			return i18nMsg(
				'payment-batches-failed-purchase-entry-malformed',
				"Écriture d'achat sans ligne de crédit : facture à vérifier"
			);
		// Story 89-1 (#1873, #1913, M-3 ; revue de code P1 MEDIUM-4) — la facture est retenue
		// par un lot téléchargé, à l'état inconnu, confirmé (téléchargé ou non) ou annulé
		// alors que son fichier avait été téléchargé. Le libellé nomme le lot
		// (`details.paymentBatchId`) et n'affirme rien du fichier ; `releasable: false`
		// (lot annulé par le motif `debit_on_statement`) dit que la retenue est définitive.
		case 'SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH': {
			const d = (details ?? {}) as { paymentBatchId?: number; releasable?: boolean };
			const lot = d.paymentBatchId ?? '';
			return d.releasable === false
				? i18nMsg(
						'payment-batches-failed-held-by-payment-batch-final',
						'Retenue par le lot de paiement n° { $batch } définitivement : réglez-la par la réconciliation',
						{ batch: lot },
					)
				: i18nMsg(
						'payment-batches-failed-held-by-payment-batch',
						"Retenue par le lot de paiement n° { $batch } : un administrateur doit d'abord la libérer",
						{ batch: lot },
					);
		}
		// Story 96-1 (#1844) — facture d'avant la 0.17.0 au total sous le centime : le libellé
		// montre le total **exact** (`details.totalAmount`, quatre décimales), que l'écran des
		// lots arrondit à 100.00.
		case 'SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME': {
			const d = (details ?? {}) as { totalAmount?: string };
			return i18nMsg(
				'payment-batches-failed-supplier-invoice-total-not-at-centime',
				'Total de { $amount } : plus de deux décimales (facture saisie avant la version 0.17.0). Repassez-la en brouillon, corrigez-la au centime, puis revalidez-la avant de la mettre dans un lot.',
				{ amount: formatAmountOr(d.totalAmount, d.totalAmount ?? '', 4) },
			);
		}
		// #2297 — le nom du fournisseur dépasse ce que la banque admet : aucun lot n'est créé
		// (`blockedByCreditorName`) tant qu'il n'est pas raccourci.
		case CREDITOR_NAME_TOO_LONG: {
			const d = (details ?? {}) as { contactName?: string; length?: number };
			return i18nMsg(
				'payment-batches-failed-creditor-name-too-long',
				"Le nom du fournisseur « { $name } » est trop long pour la banque ({ $count } caractères, 70 au plus) : raccourcissez-le dans le carnet d'adresses.",
				{ name: d.contactName ?? '', count: d.length ?? '' },
			);
		}
		default:
			return code;
	}
}

const CREDITOR_NAME_TOO_LONG = 'SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG';

/**
 * #2297 — vrai si la création n'a produit **aucun** lot à cause du nom trop long d'au moins
 * un fournisseur : les factures valides de la demande ne sont alors ni dans un lot, ni dans
 * `failed[]`. L'écran le dit et garde la sélection.
 */
export function blockedByCreditorName(result: CreatePaymentBatchResponse): boolean {
	return result.batch === null && result.failed.some((f) => f.errorCode === CREDITOR_NAME_TOO_LONG);
}
