<script lang="ts">
	import Big from 'big.js';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Notice } from '$lib/components/ui/notice';
	import { onDestroy, onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		Pencil,
		Trash2,
		Undo2,
		ArrowLeft,
		CheckCircle2,
		BookOpen,
		Printer,
		Mail,
	} from '@lucide/svelte';

	import {
		getInvoice,
		deleteInvoice,
		validateInvoice,
		unvalidateInvoice,
		refreezeInvoicePdf,
		settleInvoice,
		listInvoiceSettlements,
		cancelInvoiceSettlement,
		getInvoiceEmailPreview,
		sendInvoiceEmail,
		getInvoiceSettings,
		writeOffInvoice,
		fetchInvoicePdf,
	} from '$lib/features/invoices/invoices.api';
	import { pdfErrorMessage } from '$lib/shared/utils/pdf-error';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — libellés des lignes ; les comptes du règlement
	// sont filtrés à l'entrée de `SettleInvoicePanel`.
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';
	import { estLigneDeTexte } from '$lib/features/invoices/invoice-line-type';
	import { invoiceRevenueAccountLabel, NO_ACCOUNT_LABEL } from '$lib/features/accounts/account-label';
	// Story 56-2 (F1, AC-2) — le compte de produit ouvre son grand livre, l'écriture surlignée.
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import PaymentStatusBadge from '$lib/features/invoices/PaymentStatusBadge.svelte';
	import SettleInvoicePanel, {
		SETTLE_PANEL_NOTE_ID,
		type SettlementPayload,
	} from '$lib/features/invoices/SettleInvoicePanel.svelte';
	import { settleLeftNotice } from '$lib/features/invoices/settle-left-notice';
	import { restoreSettleFocus } from '$lib/features/invoices/settle-panel-focus';
	import WriteOffDialog, { type WriteOffPayload } from '$lib/features/invoices/WriteOffDialog.svelte';
	import {
		listBankAccounts,
		type BankAccountSummary,
	} from '$lib/features/bank-accounts/bank-accounts.api';
	import OriginalPdfDialog from '$lib/features/invoices/OriginalPdfDialog.svelte';
	import { originalPdfGestureLabel, originalPdfState } from '$lib/features/invoices/original-pdf';
	// Story 115-4 (#1609) — la facture émise ailleurs.
	import ExternalInvoiceFacts from '$lib/features/invoices/ExternalInvoiceFacts.svelte';
	import { externalTitle, mismatchTextAfterEntry, numberFreedText } from '$lib/features/invoices/external-invoice';
	import SendEmailDialog from '$lib/features/invoices/SendEmailDialog.svelte';
	import InvoiceSettlements from '$lib/features/invoices/InvoiceSettlements.svelte';
	import CancelReconciliationDialog from '$lib/features/reconciliation/CancelReconciliationDialog.svelte';
	import ReconciliationCancelPieces from '$lib/features/reconciliation/ReconciliationCancelPieces.svelte';
	import { avertissementsDuDerapprochement } from '$lib/features/reconciliation/reconciliation-cancel-warnings';
	import type {
		CancelReconciliationResponse,
		GroupedPieceRef,
	} from '$lib/features/reconciliation/reconciliation.types';
	import DunningPausedBadge from '$lib/features/invoices/DunningPausedBadge.svelte';
	import ReminderHistory from '$lib/features/reminders/ReminderHistory.svelte';
	import DunningPauseDialog from '$lib/features/reminders/DunningPauseDialog.svelte';
	import {
		cancelReminder,
		listReminderHistory,
		pauseDunning,
		resumeDunning,
	} from '$lib/features/reminders/reminders.api';
	import { getDunningSettings } from '$lib/features/dunning/dunning.api';
	import {
		unpaidReminderFeesView,
		type ReminderFeeLevel,
	} from '$lib/features/invoices/unpaid-reminder-fees';
	import type { ReminderResponse } from '$lib/features/reminders/reminders.types';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { featureFlags } from '$lib/shared/utils/feature-flags.svelte';
	import type {
		EmailPreviewResponse,
		InvoiceResponse,
		InvoiceSettlementResponse,
	} from '$lib/features/invoices/invoices.types';
	import {
		formatExactAmount,
		formatInvoiceTotal,
		paymentStatusOf,
	} from '$lib/features/invoices/invoice-helpers';
	import { isApiError } from '$lib/shared/utils/api-client';
	import type { ApiError } from '$lib/shared/types/api';
	import { triggerDownload } from '$lib/shared/utils/download';
	import {
		cancelRefusalMessage,
		settlementCancelTailMessage,
	} from '$lib/shared/utils/settlement-cancel-blocked';
	import {
		notifyError,
		notifyInfo,
		notifyMissingFiscalYearOrFallback,
		notifySuccess,
		notifyWarning
	} from '$lib/shared/utils/notify';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { createCreditNote } from '$lib/features/credit-notes/credit-notes.api';
	import { listProjects, reassignInvoiceProject } from '$lib/features/projects/projects.api';
	import ProjectReassignDialog, {
		type ReassignChoice,
	} from '$lib/features/projects/ProjectReassignDialog.svelte';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { readableAmount } from '$lib/features/supplier-invoices/supplier-invoice-form';
	// Story 85-4b (AC-6, AC-8 à AC-10) — le pied commun, la colonne *Code*, le pays et le numéro TVA
	// figés, les avertissements retenus, les refus de la validation.
	import { untrack } from 'svelte';
	import DocumentFooter from '$lib/features/invoices/DocumentFooter.svelte';
	import InvoiceWarnings from '$lib/features/invoices/InvoiceWarnings.svelte';
	import LeaseOtherInvoiceNotice from '$lib/components/invoices/LeaseOtherInvoiceNotice.svelte';
	import { RemarqueDeLoyer, estBrouillonDeLoyer } from '$lib/features/leases/lease-other-invoices.svelte';
	import { ligneDeFiche } from '$lib/features/invoices/reverse-charge';
	import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';
	import { refusDeMethodeALaValidation } from '$lib/features/invoices/validate-method-refusal';
	import VatMethodNotice from '$lib/features/vat-settings/VatMethodNotice.svelte';
	import type { SegmentDAvertissement } from '$lib/features/journal-entries/vat-entry-warnings';
	import { clePiece, prendre, retenir } from '$lib/features/invoices/invoice-warnings.svelte';
	import VatCodeLabel from '$lib/features/vat-codes/VatCodeLabel.svelte';
	import { codesDeVente, libelleOption } from '$lib/features/vat-codes/vat-code-select';
	import { showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import { VatEntry } from '$lib/features/journal-entries/vat-entry.svelte';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	// Story 87-1b (AC-5, AC-6, AC-8) — la mention du mode reçu et les liens de remède d'un refus de
	// compte différé.
	import VatReceivedNotice from '$lib/features/vat-settings/VatReceivedNotice.svelte';
	import VatDeferredRefusalLinks from '$lib/features/vat-settings/VatDeferredRefusalLinks.svelte';
	import { statutRetenu } from '$lib/features/vat-settings/vat-received';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { formatVatNumber } from '$lib/features/contacts/contact-helpers';

	let creditNoteOpen = $state(false);
	let creditNoteSubmitting = $state(false);
	let creditNoteError = $state('');
	/** Story 87-1b (AC-8) — le code du refus de la création de l'avoir, effacé avec le message. */
	let creditNoteErrorCode = $state<string | null>(null);

	let canManage = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);
	// ⛔ **L'ASYMÉTRIE DES DEUX SORTIES** (arbitrage du 2026-09-19, Story
	// 25-2-b-2) : **dévalider** est ouvert au Comptable — c'est un geste de
	// facturation, réversible, qui laisse la facture en place —, mais
	// **effacer** reste réservé à l'Administrateur (#219, `admin_routes`).
	// Le Comptable dévalide donc, obtient un brouillon numéroté, et c'est
	// **là** qu'il se heurte au refus.
	let isAdmin = $derived(authState.currentUser?.role === 'Admin');

	// Story 75-3 (#1357) — sans réponse, l'avoir a pu être écrit : l'écran relit la facture
	// (annulée = avoir créé) et dit ce qu'il a vu, sans rien conclure de plus. Même motif que
	// le règlement (`settleOutcome`), en plus court : la facture seule se relit.
	// `verify` : relue, à vérifier ; `blocked` : pas encore relue, le geste reste fermé.
	let creditNoteOutcome = $state<'known' | 'verify' | 'blocked'>('known');
	let creditNoteRereading = $state(false);

	/**
	 * Relit la facture ; seule une relecture réussie rouvre le geste. Tant qu'elle n'a pas
	 * réussi, l'écran reste `blocked` : « Relire » est le seul geste offert.
	 */
	async function rereadAfterCreditNote() {
		creditNoteOutcome = 'blocked';
		creditNoteRereading = true;
		try {
			invoice = await getInvoice(id);
			creditNoteOutcome = 'verify';
		} catch {
			// `creditNoteOutcome` reste `blocked`.
		} finally {
			creditNoteRereading = false;
		}
	}

	async function confirmCreateCreditNote() {
		// Garde synchrone, lue avant tout `await` : `disabled` n'est posé qu'au rendu suivant.
		if (creditNoteSubmitting) return;
		if (!invoice) return;
		creditNoteSubmitting = true;
		creditNoteError = '';
		creditNoteErrorCode = null;
		creditNoteOutcome = 'known';
		try {
			// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
			const cn = await createCreditNote({ invoiceId: invoice.id, date: todayLocal() });
			creditNoteOpen = false;
			notifySuccess(i18nMsg('credit-notes-created', 'Avoir créé'));
			// Story 85-5 (AC-11 c, C-5-14) : les avertissements de l'avoir, retenus sous sa clé
			// AVANT la navigation ; la fiche de l'avoir les prend.
			retenir(clePiece('credit-note', cn.id), cn.warnings);
			await goto(`/credit-notes/${cn.id}`);
		} catch (err) {
			// Issue inconnue, ou refus d'état (facture plus validée, avoir déjà présent) : la
			// facture a changé ou a pu changer. Le dialogue se ferme, la page relit. Le refus se
			// reconnaît à son `code`, non à son `status` : `CREDIT_NOTE_INVOICE_SETTLED` (409)
			// reste l'erreur ordinaire du dialogue.
			if (
				isSettlementOutcomeUnknown(err) ||
				(isApiError(err) && err.code === 'ILLEGAL_STATE_TRANSITION')
			) {
				creditNoteOpen = false;
				void rereadAfterCreditNote();
			} else if (isApiError(err)) {
				creditNoteError = err.message;
				creditNoteErrorCode = err.code;
			} else creditNoteError = i18nMsg('credit-notes-create-error', "Échec de la création de l'avoir");
		} finally {
			creditNoteSubmitting = false;
		}
	}

	let invoice = $state<InvoiceResponse | null>(null);

	// Story 80-5c (AC-15) — un brouillon de loyer dit s'il est peut-être déjà facturé : lu une fois par
	// facture (et de nouveau si elle redevient un brouillon), puis à l'ouverture de la validation.
	const remarqueDeLoyer = new RemarqueDeLoyer();
	const brouillonDeLoyer = $derived(estBrouillonDeLoyer(invoice) ? invoice.id : null);
	$effect(() => {
		void brouillonDeLoyer;
		untrack(() => void remarqueDeLoyer.lire(invoice));
	});

	// =========================================================================
	// Story 85-4b (AC-3, AC-10) — la colonne *Code* de la fiche : statut TVA et codes **à la date de
	// la facture**, tenus par `VatEntry` (C-4b-16 : `vat.status` passable en prop), lus une fois.
	// =========================================================================
	const vat = new VatEntry(() => {});
	/**
	 * Story 87-1b (AC-5, site 1) — le statut du `VatEntry`, retenu seulement s'il est celui de la
	 * date de la facture (passe ciblée de l'étape 0, L-1) : la mention et le dialogue de l'avoir le
	 * lisent sans seconde requête.
	 */
	const statutDeLaFacture = $derived(statutRetenu(vat.statusState, vat.status, invoice?.date));
	const ligneCodee = $derived(
		!!invoice && invoice.lines.some((l) => !estLigneDeTexte(l.lineType) && (l.vatCodeId ?? null) !== null),
	);
	$effect(() => {
		const d = invoice?.date;
		untrack(() => {
			if (estDateStockable(d)) vat.loadStatus(d as string);
		});
	});
	$effect(() => {
		const d = invoice?.date;
		const besoin = vat.registration === 'registered' || vat.registration === 'unknown' || ligneCodee;
		untrack(() => {
			if (besoin && estDateStockable(d)) vat.loadCodes(d as string);
		});
	});
	const codesDeLaFacture = $derived(vat.codes.etat === 'loaded' ? codesDeVente(vat.codes.liste) : []);
	/**
	 * Story 86-4b (AC-1, C-4b-2, C-4b-3) — le statut TVA **à la date de l'avoir** (`todayLocal()`, celle
	 * qu'envoie le dialogue), par une seconde instance de `VatEntry` (pas de helper neuf ; une réponse
	 * périmée est ignorée), lu à l'ouverture du dialogue, gardé sur sa date. L'avis de méthode ne
	 * s'affiche que pour une vente en TDFN (`saleForm`, 86-4a AC-22) : aux cas (b) et (c), l'écriture
	 * n'est pas celle que dirait l'avis, et l'avertissement `sale_method_differs` suit la création.
	 */
	const vatAvoir = new VatEntry(() => {});
	let dateDeLAvoir = $state(todayLocal());
	$effect(() => {
		if (!creditNoteOpen) return;
		untrack(() => {
			dateDeLAvoir = todayLocal();
			vatAvoir.loadStatus(dateDeLAvoir);
		});
	});
	const statutDeLAvoir = $derived(
		invoice?.saleForm === 'tdfn' && vatAvoir.statusState === 'ok' && vatAvoir.status?.date === dateDeLAvoir
			? vatAvoir.status
			: null,
	);
	/** Story 85-6b2 (AC-2) — la ligne « Autoliquidation par le preneur » de la fiche, ou aucune. */
	const ligneAutoliquidation = $derived(invoice ? ligneDeFiche(invoice) : null);
	/** La colonne *Code* (AC-3, AC-10) : jamais pour une facture non assujettie sans code porté. */
	const showVatColumn = $derived(
		ligneCodee ||
			(vat.codes.etat === 'loaded' &&
				showVatCodeField({
					carriesCode: false,
					hasActiveCode: vat.codes.liste.some((c) => c.active),
					registration: vat.registration,
				})),
	);
	/**
	 * Colonnes du tableau des lignes : six `<th>`, plus *Code* quand elle est rendue (85-4b, AC-10) ;
	 * un commentaire les couvre toutes, et les lignes de pied (`- 1`) leur libellé.
	 */
	const COLONNES_LIGNES = $derived(6 + (showVatColumn ? 1 : 0));

	/** Les avertissements d'une écriture (enregistrement, validation), retenus par le geste (AC-8). */
	let warnings = $state<DocumentWarning[]>([]);
	/** `VAT_CODE_REQUIRED` à la validation : les lignes à coder (AC-9). */
	let validateMissingCodes = $state<{ position: number; description: string; proposed: string | null }[]>([]);
	/** Un refus de validation qui nomme une ligne (`details.line`), son numéro (AC-9). */
	let validateRefusedLine = $state<{ line: number; description: string } | null>(null);
	/**
	 * Story 86-4b (AC-8) — le refus `activity_missing` de l'Administrateur, en morceaux (les noms
	 * *Paramètres* et *Codes TVA* liés), rendu à la place du paragraphe `validateError` ; `null`
	 * sinon. `validateError` garde la phrase en texte seul (notification, repli) : jamais de balise.
	 */
	let validateRefusalSegments = $state<SegmentDAvertissement[] | null>(null);
	const REFUS_DE_LIGNE_A_LA_VALIDATION = [
		'VAT_CODE_INACTIVE',
		'VAT_CODE_NOT_REGISTERED',
		'VAT_CODE_NOT_VALID_FOR_METHOD',
		'VAT_BASE_LINE_ON_VAT_ACCOUNT',
		'VAT_SALE_CODE_EXPECTED',
		'VAT_CODE_NOT_FOUND',
	];

	/** La description de la ligne de position `position` (1-based), « — » inconnue. */
	function descriptionDeLaLigne(position: number): string {
		return invoice?.lines[position - 1]?.description ?? '—';
	}

	/** Le libellé d'un code proposé, « #id » s'il n'est pas dans la liste ; `null` sans code. */
	function libelleDuCodePropose(id: unknown): string | null {
		if (typeof id !== 'number') return null;
		const c = codesDeLaFacture.find((x) => x.id === id);
		return c ? libelleOption(c, i18nLocale()) : `#${id}`;
	}

	/** Vide les refus du dialogue de validation (ouverture, fermeture). */
	function viderRefusDeValidation() {
		validateError = '';
		validateErrorCode = null;
		validateMissingCodes = [];
		validateRefusedLine = null;
		validateRefusalSegments = null;
		vatStatusNotice = null;
	}
	let loading = $state(true);
	let errorMsg = $state('');
	let deleteOpen = $state(false);
	let deleteSubmitting = $state(false);
	let deleteError = $state('');
	// ⛔ Story 25-2-b-2 (#440) — la branche validée a désormais **sa propre**
	// modale. Une seule les servait toutes deux, titre et pied en dur : y
	// renommer le bouton aurait donné un « Dévalider » qui ouvre « Supprimer la
	// facture » et **appelle la suppression**.
	let unvalidateOpen = $state(false);
	let unvalidateSubmitting = $state(false);
	let unvalidateError = $state('');
	let validateOpen = $state(false);
	let validateSubmitting = $state(false);
	let validateError = $state('');
	/** Story 87-1b (AC-8) — le code du refus de validation, effacé avec le message. */
	let validateErrorCode = $state<string | null>(null);
	/**
	 * Story 87-8 — l'avis « statut TVA à confirmer » (`409 VAT_STATUS_TO_CONFIRM`), texte du
	 * serveur. Tant qu'il est affiché, *Valider quand même* donne l'accord ; fermer l'oublie.
	 */
	let vatStatusNotice = $state<string | null>(null);
	let vatStatusNoticeEl = $state<HTMLElement | null>(null);
	/**
	 * Le bouton qui a demandé devient celui qui accorde : l'avis prend le focus, pour qu'une touche
	 * maintenue ou répétée ne confirme pas ce que personne n'a lu.
	 */
	$effect(() => {
		vatStatusNoticeEl?.focus();
	});

	let id = $derived(parseInt(page.params.id ?? '', 10));

	// Story 21-6c — historique des rappels + suspension.
	let reminders = $state<ReminderResponse[]>([]);
	let pauseOpen = $state(false);
	let pauseSubmitting = $state(false);
	let pauseError = $state('');

	/**
	 * Recharge l'historique des rappels. Échec toléré (historique secondaire) :
	 * pas de toast bloquant, la section reste vide.
	 */
	async function loadReminderHistory() {
		try {
			reminders = await listReminderHistory(id);
			remindersInSync = true;
		} catch {
			// Historique secondaire — dégradation silencieuse.
			remindersInSync = false;
		}
	}

	/**
	 * Story 67-1b (#401, D35) — l'historique est-il à jour **avec la facture
	 * affichée** ? Le détail par niveau des frais de rappel (D31) additionne
	 * l'historique et le compare à `unpaidReminderFees` de la facture : relus à des
	 * moments différents, ils se contrediraient (un « déjà encaissé » faux). Faux, le
	 * détail n'est pas montré — le montant et le total seuls.
	 */
	let remindersInSync = $state(false);

	/**
	 * Story 67-1b (#401, D35) — **la** relecture de la fiche : le détail de la facture
	 * (seul porteur de `unpaidReminderFees`, que les réponses des gestes n'ont pas) et
	 * l'historique des rappels, **ensemble**. Appelée après tout geste réussi sur la
	 * fiche et après toute relecture sur refus ou conflit. Angle mort assumé :
	 * `confirmValidate` relit la facture par `getInvoice` direct (validation d'un
	 * brouillon, ou conflit de validation), sans l'historique ; sans effet, l'historique
	 * d'un brouillon étant vide (somme des frais < X : ni détail ni « déjà encaissé »).
	 *
	 * Échec toléré : la facture affichée (la réponse du geste) reste, l'historique
	 * aussi, et le détail par niveau est retiré tant que les deux ne sont pas relus
	 * ensemble ; aucun échec n'est annoncé. Lève l'erreur de la lecture de la facture,
	 * pour les appelants qui en dépendent (`rereadAfterSettle`).
	 */
	async function rereadInvoiceAndReminders(): Promise<InvoiceResponse> {
		const [relue, historique] = await Promise.allSettled([
			getInvoice(id),
			listReminderHistory(id),
		]);
		if (relue.status === 'fulfilled') invoice = relue.value;
		if (historique.status === 'fulfilled') reminders = historique.value;
		remindersInSync = relue.status === 'fulfilled' && historique.status === 'fulfilled';
		if (relue.status === 'rejected') throw relue.reason;
		return relue.value;
	}

	/** Story 67-1b (D35) — la même relecture, dont l'échec est toléré sans bruit. */
	async function rereadAfterGesture() {
		try {
			await rereadInvoiceAndReminders();
		} catch {
			// La réponse du geste reste affichée ; le geste a réussi, rien à annoncer.
		}
	}

	/**
	 * Story 67-1b (D31, D34) — les frais de rappel non encaissés de la fiche, avec
	 * leur détail par niveau quand l'historique est à jour avec la facture.
	 */
	let reminderFees = $derived(
		invoice ? unpaidReminderFeesView(invoice, remindersInSync ? reminders : null) : null,
	);

	/** Story 67-1b (D31) — le détail par niveau, en texte. */
	function reminderFeeLevelsText(levels: ReminderFeeLevel[]): string {
		return levels
			.map((l) =>
				i18nMsg('invoice-reminder-fee-level', 'niveau { $level } : { $fee } ({ $date })', {
					level: l.levelNumber,
					fee: formatExactAmount(l.feeAmount.toFixed(2)),
					date: formatSwissDate(l.sentAt),
				}),
			)
			.join(', ');
	}

	/**
	 * Story 67-1b (D32) — le compte de produit des frais aux réglages des rappels :
	 * `undefined` tant qu'il n'est pas lu (ou en échec : aucun avis, le serveur tranche).
	 */
	let feeIncomeAccountId = $state<number | null | undefined>(undefined);

	// Story 67-1b (D30) — annuler un rappel (Administrateur).
	let reminderCancelTarget = $state<ReminderResponse | null>(null);
	let reminderCancelSubmitting = $state(false);
	/** Story 120-3 — vrai pendant le seul envoi : il retient la fenêtre, la relecture non. */
	let reminderCancelSending = $state(false);
	let reminderCancelError = $state('');
	/** Code du refus de l'annulation (`null` hors refus de l'API) : le bloc des règlements ne se rattache qu'à `REMINDER_FEE_COLLECTED`. */
	let reminderCancelErrorCode = $state<string | null>(null);

	/**
	 * Annule le rappel confirmé. Le refus du serveur (`REMINDER_FEE_COLLECTED`, 403,
	 * 404) s'affiche DANS la confirmation, ouverte ; un 404 relit l'historique. Le
	 * succès relit la facture et l'historique (D28 : `unpaidReminderFees` et la
	 * version peuvent changer).
	 */
	async function confirmCancelReminder() {
		if (!invoice || !reminderCancelTarget || reminderCancelSubmitting) return;
		reminderCancelSubmitting = true;
		reminderCancelSending = true;
		reminderCancelError = '';
		reminderCancelErrorCode = null;
		try {
			await cancelReminder(invoice.id, reminderCancelTarget.id);
			reminderCancelSending = false;
			reminderCancelTarget = null;
			notifySuccess(i18nMsg('reminders-cancel-done', 'Rappel annulé.'));
			await rereadAfterGesture();
		} catch (err) {
			reminderCancelSending = false;
			reminderCancelErrorCode = isApiError(err) ? err.code : null;
			reminderCancelError = isApiError(err)
				? err.message
				: i18nMsg('common-error', 'Erreur inattendue');
			if (isApiError(err) && err.code === 'NOT_FOUND') await rereadAfterGesture();
		} finally {
			reminderCancelSubmitting = false;
		}
	}

	// Story 25-3-a-1 (#414) — les règlements, et leur annulation.
	let settlements = $state<InvoiceSettlementResponse[]>([]);
	/**
	 * Story 25-4-d2b — la liste est-elle à jour ? Faux au DÉBUT de chaque
	 * relecture et en cas d'échec, vrai seulement en cas de succès : sans liste
	 * fiable, le récapitulatif ne peut pas séparer « Déjà réglé » de « Soldé ».
	 */
	let settlementsLoaded = $state(false);
	/**
	 * Story 111-8 (#1826) — les règlements qui ont encaissé des frais de rappel : ce sont
	 * exactement ceux qui font refuser l'annulation d'un rappel. Comparaison décimale,
	 * jamais de chaînes (l'échelle de la colonne pourrait changer).
	 */
	let settlementsWithFees = $derived(settlements.filter((s) => new Big(s.feeAmount).gt(0)));
	let cancelTarget = $state<InvoiceSettlementResponse | null>(null);
	/**
	 * Story 25-4-d2b — la cible est-elle un solde ? FIGÉ à l'ouverture : quand
	 * `cancelTarget = null` ferme le dialogue, son titre ne doit pas repasser à
	 * « règlement » pendant l'animation.
	 */
	let cancelIsWriteOff = $state(false);
	/**
	 * Story 63-1 (revue P4, M1) — le solde est-il en frais bancaires ou en reste
	 * d'arrondi, qui n'écrivent aucune ligne de TVA (`corrects_vat`, seuls
	 * l'escompte et la perte en écrivent) ? FIGÉ à l'ouverture, comme
	 * `cancelIsWriteOff`. Nature absente : le texte avec TVA, par prudence.
	 */
	let cancelWriteOffWithoutVat = $state(false);
	let cancelSubmitting = $state(false);
	/** Story 120-3 — vrai pendant le seul envoi : il retient la fenêtre, les relectures non. */
	let cancelSending = $state(false);
	let cancelError = $state('');

	/**
	 * Relit les règlements. Échec toléré : sans la liste, la fiche reste
	 * lisible — seul le geste d'annulation manque.
	 */
	/** Story 25-3-b — la transaction dont on annule le rapprochement, ou `null`. */
	let reconciliationTxId = $state<number | null>(null);

	/**
	 * Story 87-6c (AC-4, C-6c-6) — les pièces du groupe défait, listées sous le bandeau tant qu'il
	 * montre les avertissements de ce dé-rapprochement (`pour` : la liste posée dans `warnings`, que
	 * le geste suivant remplace). Non proxifiée : la comparaison se fait par identité.
	 */
	let groupeDuBandeau = $state.raw<{
		pour: DocumentWarning[];
		pieces: GroupedPieceRef[];
		piece: 'supplier-invoice' | undefined;
	} | null>(null);
	/** Le groupe dont le bandeau montre les avertissements, tant qu'il les montre (revue P1, L-4). */
	const groupeMontre = $derived(
		groupeDuBandeau && groupeDuBandeau.pour === warnings && warnings.length > 0 ? groupeDuBandeau : null,
	);

	/** Après l'annulation d'un rapprochement : la facture et ses règlements, relus. */
	async function afterReconciliationCancelled(result?: CancelReconciliationResponse) {
		reconciliationTxId = null;
		notifySuccess(i18nMsg('reconciliation-cancel-done', 'Rapprochement annulé.'));
		// Story 87-6c (AC-4) : une seule règle aux deux écrans — l'unitaire, retenu sous la pièce, se prend
		// comme à l'annulation d'un règlement ; le groupe se pose directement, ses pièces listées dessous.
		const avis = avertissementsDuDerapprochement(result);
		if (result?.kind === 'grouped_settlement') {
			warnings = avis.warnings;
			groupeDuBandeau = { pour: warnings, pieces: avis.pieces, piece: avis.piece };
		} else {
			warnings = prendre(clePiece('invoice', id));
		}
		// Story 120-3 (#1009) : retirer un simple lien ne change pas la facture ; l'avis d'un règlement
		// ne part que si sa version a changé.
		const versionAvant = invoice?.version;
		// Story 67-1b (D35) : la facture et l'historique des rappels, ensemble.
		try {
			const relue = await rereadInvoiceAndReminders();
			if (relue.version !== versionAvant) clearSettleNotice();
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		}
		await loadSettlements();
	}

	async function loadSettlements() {
		settlementsLoaded = false;
		try {
			settlements = await listInvoiceSettlements(id);
			settlementsLoaded = true;
		} catch {
			settlements = [];
		}
	}

	/**
	 * La forme de la vente (`sale*`) ne se calcule qu'à la lecture d'une facture (86-4a) : la réponse
	 * d'un geste ne la porte pas. Un geste ne la change pas : garder celle de la fiche, sans quoi
	 * l'avoir et l'abandon perdraient leur avis de méthode TVA jusqu'à la relecture. De même le
	 * premier jour de règlement d'un loyer (`settlementAllowedFrom`, 116-1), sans quoi un second
	 * règlement d'avance se refuserait.
	 */
	function garderLaVente(rendue: InvoiceResponse): InvoiceResponse {
		if (!invoice || invoice.id !== rendue.id) return rendue;
		const { saleForm, saleHasActivityCode, saleVatIncluded, settlementAllowedFrom } = invoice;
		return { ...rendue, saleForm, saleHasActivityCode, saleVatIncluded, settlementAllowedFrom };
	}

	/**
	 * Annule le règlement confirmé. ⚠️ Le refus s'affiche DANS le dialogue :
	 * son message est celui du serveur, qui nomme le motif (409) ou les comptes
	 * archivés (400) — jamais « transition interdite ».
	 */
	async function confirmCancelSettlement() {
		if (!invoice || !cancelTarget) return;
		cancelSubmitting = true;
		cancelSending = true;
		cancelError = '';
		// Lu AVANT l'`await` : la cible est remise à `null` ensuite.
		const wasWriteOff = cancelTarget.settlementType === 'write_off';
		try {
			const res = await cancelInvoiceSettlement(invoice.id, cancelTarget.id);
			cancelSending = false;
			invoice = garderLaVente(res.invoice);
			clearSettleNotice();
			// Story 87-6a2 (remédiation P1, contrat de 87-6a1 M-3) : les avertissements de l'annulation
			// (`VAT_DEFERRED_RESTORED_AFTER_TRANSITION`), dans le bandeau de la fiche, comme ceux d'un solde.
			retenir(clePiece('invoice', invoice.id), res.warnings ?? []);
			warnings = prendre(clePiece('invoice', invoice.id));
			// Story 67-1b (D35) : la réponse n'a pas `unpaidReminderFees` — relire la
			// facture et l'historique ; en échec, la réponse du geste reste.
			await rereadAfterGesture();
			notifySuccess(
				wasWriteOff
					? i18nMsg(
							'invoices-write-off-cancelled',
							"Solde annulé : l'écriture inverse a été passée.",
						)
					: i18nMsg(
							'invoices-settlement-cancelled',
							"Règlement annulé : l'écriture inverse a été passée.",
						),
			);
			cancelTarget = null;
			await loadSettlements();
		} catch (err) {
			cancelSending = false;
			// Revue P1 de la 63-1 (L4) : un verrou posé entre la lecture et le clic se dit comme la fiche.
			cancelError = isApiError(err)
				? cancelRefusalMessage(err, (through) => settlementCancelTailMessage('PERIOD_LOCKED', through))
				: i18nMsg('common-error', 'Erreur inattendue');
			// L'état a pu changer (autre onglet, rapprochement entre-temps) : relire. La
			// facture aussi (Story 34-5, revue P1, E1-4) : une annulation écrite malgré une
			// réponse perdue a incrémenté la version, et le règlement suivant partirait
			// avec l'ancienne (409). Un échec de cette relecture laisse la fiche telle quelle.
			// Story 67-1b (D35) : la facture et l'historique des rappels, ensemble.
			await rereadAfterGesture();
			await loadSettlements();
		} finally {
			cancelSubmitting = false;
		}
	}

	onMount(async () => {
		if (!Number.isFinite(id) || id <= 0) {
			errorMsg = i18nMsg('invoice-error-invalid-id', 'Identifiant de facture invalide');
			loading = false;
			return;
		}
		// Story 85-4b (AC-8, C-4b-5) : les avertissements que le formulaire a retenus pour cette
		// facture (une fois ; un rechargement de la page les efface).
		warnings = prendre(clePiece('invoice', id));
		try {
			invoice = await getInvoice(id);
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
		// Le formulaire vient d'enregistrer : le bouton qui portait le curseur n'est plus là.
		// Un curseur déjà posé ailleurs entre-temps y reste.
		if (page.state?.focusTitle) {
			await tick();
			if (document.activeElement === document.body) titleEl?.focus();
		}
		// Story 21-6c : historique des rappels (après getInvoice, échec toléré).
		if (invoice) await loadReminderHistory();
		// Story 25-3-a-1 : les règlements (échec toléré).
		if (invoice) await loadSettlements();
		// Story 67-1b (D32) : le compte de produit des frais (échec toléré : aucun avis).
		if (invoice) {
			void getDunningSettings()
				.then((s) => (feeIncomeAccountId = s.feeIncomeAccountId ?? null))
				.catch(() => (feeIncomeAccountId = undefined));
		}
		// Story 19-4 : référentiel projets (archivés inclus — un tag historique
		// doit rester lisible). Échec toléré : libellé fallback `#id`.
		try {
			projects = await listProjects(true);
			projectsLoaded = true;
		} catch {
			// Fallback #id via projectLabel. Story 120-3 (#1219) : le bouton « Changer le
			// compte analytique » reste, et son clic relit la liste (`openReassign`).
		}
		// Story 16-1b (T5-bis/AC6-bis) : référentiel comptes + réglages, pour
		// afficher le compte de produit de chaque ligne.
		//
		// `fetchAccounts(true)` — archivés INCLUS, même motif que D11 côté
		// formulaire : une facture validée peut parfaitement référencer un compte
		// archivé depuis, et son libellé doit rester lisible. Sans le flag, la
		// colonne afficherait `#3900` au lieu du nom du compte.
		//
		// Échecs tolérés (l'écran de détail doit rester consultable) : la colonne
		// retombe alors sur `#id`, ou sur un tiret si le défaut est inconnu.
		try {
			accounts = await fetchAccounts(true);
		} catch {
			// Fallback `#id` via `revenueAccountCell`.
		}
		try {
			invoiceSettings = await getInvoiceSettings();
		} catch {
			// Fallback tiret pour les lignes sans compte.
		}
	});

	let accounts = $state<AccountResponse[]>([]);
	let invoiceSettings = $state<InvoiceSettingsResponse | null>(null);

	/**
	 * Libellé du compte de produit d'une ligne (Story 16-1b, AC6-bis).
	 *
	 * # Pourquoi cette colonne existe
	 *
	 * L'édition n'est offerte qu'aux brouillons. Dès qu'une facture est validée —
	 * c'est-à-dire dès l'instant où la ventilation produit son effet comptable —
	 * l'utilisateur n'avait plus AUCUN moyen de voir sur quels comptes ses lignes
	 * avaient été ventilées, sinon d'ouvrir l'écriture et de la lire à l'envers.
	 * La donnée était write-once, et c'est le geste de contrôle n°1 d'une
	 * fiduciaire qui reprend un dossier.
	 *
	 * Règle déléguée à `account-label` — l'écran d'AVOIR utilise la fonction
	 * jumelle, dont la seule différence est le traitement de `null`. Rend le
	 * libellé et le compte qu'il nomme, vers lequel pointe le lien (56-2).
	 */
	function revenueAccountCell(revenueAccountId: number | null): { id: number | null; label: string } {
		const defaultId = invoiceSettings?.defaultRevenueAccountId ?? null;
		const label = invoiceRevenueAccountLabel(
			accounts,
			revenueAccountId,
			defaultId,
			invoice?.status === 'draft'
		);
		// Story 56-2 (F1, AC-2 ; revue P1, R4) — le compte du lien se déduit du libellé, seule source de la
		// règle : une ligne à `null` nomme le défaut de la société, sauf quand le libellé est « — » (hors
		// brouillon, ou défaut absent), qui reste du texte.
		const id = revenueAccountId ?? (label === NO_ACCOUNT_LABEL ? null : defaultId);
		return { id, label };
	}

	let projects = $state<ProjectResponse[]>([]);

	// Story 36-16a (#1167) — changer le compte analytique d'une facture émise
	// (validée, payée, annulée), par le dialogue partagé. Monté à l'ouverture.
	let reassignOpen = $state(false);
	/** Vrai une fois la liste des comptes analytiques chargée (revue P1, E-2). */
	let projectsLoaded = $state(false);
	/** Story 120-3 (#1219) — la liste, qui manquait, est relue au clic. */
	let reassignLoading = $state(false);

	/**
	 * Ouvre la fenêtre, jamais sans la liste des comptes : elle montrerait « — Aucun » à la place du
	 * compte actuel. Si la lecture d'ouverture a échoué, ou n'est pas finie, la liste se relit ici.
	 */
	async function openReassign() {
		if (reassignLoading) return;
		if (!projectsLoaded) {
			reassignLoading = true;
			try {
				projects = await listProjects(true);
				projectsLoaded = true;
			} catch {
				notifyError(
					i18nMsg(
						'projects-reassign-load-error',
						'Les comptes analytiques n’ont pas pu être lus. Réessayez.',
					),
				);
				return;
			} finally {
				reassignLoading = false;
			}
		}
		reassignOpen = true;
	}

	/**
	 * L'appel du dialogue : la facture REPREND l'objet rendu, version comprise,
	 * comme après un règlement — le geste suivant de la page part donc avec la
	 * version d'après le changement. Rejette avec l'erreur de l'API (le dialogue
	 * l'affiche).
	 */
	async function submitReassign(choices: ReassignChoice[], acknowledge: boolean) {
		if (!invoice) return;
		const res = await reassignInvoiceProject(
			invoice.id,
			choices[0]?.projectId ?? null,
			invoice.version,
			acknowledge,
		);
		invoice = garderLaVente(res.invoice);
		clearSettleNotice();
		notifySuccess(i18nMsg('projects-reassign-done', 'Compte analytique changé.'));
		// Story 67-1b (D35) : la réponse n'a pas `unpaidReminderFees` — relire.
		await rereadAfterGesture();
	}

	const projectLabel = $derived.by(() => {
		const pid = invoice?.projectId;
		if (!pid) return null;
		const p = projects.find((x) => x.id === pid);
		return p ? `${p.code} — ${p.name}` : `#${pid}`;
	});

	async function confirmDelete() {
		if (!invoice) return;
		deleteSubmitting = true;
		deleteError = '';
		try {
			await deleteInvoice(invoice.id);
			notifySuccess(i18nMsg('invoice-deleted-success', 'Facture supprimée'));
			goto('/invoices');
		} catch (err) {
			// Cohérence avec la modale de conflit (InvoiceForm) : erreur visible
			// dans la modale en plus du toast.
			if (isApiError(err)) {
				deleteError = err.message;
				notifyError(err.message);
			} else {
				deleteError = i18nMsg('invoice-list-delete-error', 'Erreur lors de la suppression');
				notifyError(deleteError);
			}
		} finally {
			deleteSubmitting = false;
		}
	}

	/**
	 * #1845 — le texte du refus de dévalidation : sous un exercice clôturé
	 * (`FISCAL_YEAR_CLOSED`) ou suivi d'un exercice clôturé (`LATER_FISCAL_YEAR_CLOSED`),
	 * il propose l'avoir ; tout autre refus garde le message du serveur.
	 */
	function unvalidateRefusal(err: ApiError): string {
		if (err.code === 'FISCAL_YEAR_CLOSED') {
			return i18nMsg(
				'invoice-unvalidate-error-fiscal-year-closed',
				"Cette facture appartient à un exercice clôturé : elle ne peut plus repasser en brouillon. Corrigez-la par un avoir.",
			);
		}
		if (err.code === 'LATER_FISCAL_YEAR_CLOSED') {
			return i18nMsg(
				'invoice-unvalidate-error-later-fiscal-year-closed',
				"« { $name } », postérieur, est clôturé et son bilan reprend cette facture : elle ne peut plus repasser en brouillon. Corrigez-la par un avoir, ou demandez à un administrateur de rouvrir les exercices postérieurs clôturés, en commençant par le plus récent.",
				{ name: String(err.details?.fiscalYearName ?? '') },
			);
		}
		return err.message;
	}

	async function confirmUnvalidate() {
		if (!invoice) return;
		unvalidateSubmitting = true;
		unvalidateError = '';
		try {
			// ⚠️ La réponse porte la facture à jour, lignes comprises : pas de
			// `goto` — la facture RESTE, c'est tout l'objet du geste. Une relecture
			// suit pourtant (Story 85-6b2, ci-dessous), pour la seule proposition
			// de la case d'autoliquidation.
			invoice = await unvalidateInvoice(invoice.id, invoice.version);
			clearSettleNotice();
			unvalidateOpen = false;
			// Story 85-6b2 (AC-2, C-6b2-8) : la réponse de la dévalidation ne calcule pas la
			// proposition de la case d'autoliquidation (`reverseChargeProposed` absent) — relire,
			// au patron de la validation. Échec toléré : la réponse reçue reste affichée.
			try {
				invoice = await getInvoice(invoice.id);
			} catch {
				// La facture dévalidée renvoyée reste affichée.
			}
			notifySuccess(
				i18nMsg('invoice-unvalidated-success', 'Facture repassée en brouillon'),
			);
		} catch (err) {
			// ⛔ Le refus NOMME son motif : les neuf empêchements ont chacun leur
			// code et leur message traduit, affiché tel quel — sauf deux (#1845) :
			// sous un exercice clôturé, le message du serveur parle d'écriture
			// (« contre-passation »), alors que pour une facture le geste est l'avoir.
			if (isApiError(err)) {
				unvalidateError = unvalidateRefusal(err);
				notifyError(unvalidateError);
			} else {
				unvalidateError = i18nMsg(
					'invoice-unvalidate-error',
					'Erreur lors de la dévalidation',
				);
				notifyError(unvalidateError);
			}
		} finally {
			unvalidateSubmitting = false;
		}
	}

	async function confirmValidate() {
		if (!invoice) return;
		validateSubmitting = true;
		// Story 87-8 : l'accord se lit avant de vider l'avis.
		const accord = vatStatusNotice !== null;
		viderRefusDeValidation();
		try {
			const updated = await validateInvoice(invoice.id, accord);
			// Story 85-4b (AC-8, C-4b-5) : les avertissements de la validation sont retenus AVANT la
			// relecture (un `GET` ne les rend pas), puis pris pour le bandeau.
			retenir(clePiece('invoice', updated.id), updated.warnings);
			invoice = updated;
			// Story 25-4-d2b (revue P2) : la réponse de la validation ne calcule pas
			// le reste dû (`amountDue: null`) — relire, sans quoi le bouton « Solder
			// le reste » resterait absent jusqu'au rechargement.
			try {
				invoice = await getInvoice(updated.id);
			} catch {
				// Échec toléré : la facture validée renvoyée reste affichée.
			}
			warnings = prendre(clePiece('invoice', updated.id));
			// Review edge #13 : repli si `invoiceNumber` est nul (ne devrait pas
			// arriver, mais défensif). ⚠️ Les deux branches passent par une clé :
			// `invoice-validate-success` **impose** `{ $invoiceNumber }`, d'où une
			// seconde clé pour le cas sans numéro, plutôt qu'une chaîne en dur qui
			// aurait laissé un germanophone devant du français.
			notifySuccess(
				updated.invoiceNumber
					? i18nMsg('invoice-validate-success', 'Facture validée — { $invoiceNumber }', {
							invoiceNumber: updated.invoiceNumber,
						})
					: i18nMsg('invoice-validate-success-no-number', 'Facture validée'),
			);
			// Story 72-6b (#2083) : lue sur la réponse de la validation (`updated`),
			// jamais sur la facture relue par `getInvoice`, qui n'a pas le champ.
			if (updated.contactMarkedClient === true) {
				notifyInfo(
					i18nMsg(
						'invoice-validate-contact-marked-client',
						"Le contact de cette facture n'était pas client : Kesh a coché sa case « Client ».",
					),
				);
			}
			validateOpen = false;
		} catch (err) {
			if (isApiError(err) && err.code === 'VAT_STATUS_TO_CONFIRM') {
				// Story 87-8 : une question, non une erreur ; la fenêtre reste ouverte.
				vatStatusNotice = err.message;
			} else if (isApiError(err)) {
				// Story 115-4 (AC7) : un écart avec l'original se dit avec ses montants.
				validateError = mismatchTextAfterEntry(err.code, err.details, isAdmin) ?? err.message;
				validateErrorCode = err.code;
				// Story 85-4b (AC-9, C-4b-8) : `VAT_CODE_REQUIRED` liste les lignes à coder (numéro,
				// description, code proposé) ; l'édition les re-propose — aucun « appliquer » ici.
				if (err.code === 'VAT_CODE_REQUIRED') {
					const brut = err.details?.lines;
					const lignes = Array.isArray(brut) ? (brut as Record<string, unknown>[]) : [];
					validateMissingCodes = lignes
						.filter((l) => typeof l.position === 'number')
						.map((l) => ({
							position: l.position as number,
							description: descriptionDeLaLigne(l.position as number),
							proposed: libelleDuCodePropose(l.proposedVatCodeId),
						}));
				} else if (REFUS_DE_LIGNE_A_LA_VALIDATION.includes(err.code)) {
					const ligne = err.details?.line;
					if (typeof ligne === 'number') {
						validateRefusedLine = { line: ligne, description: descriptionDeLaLigne(ligne) };
					}
					// Story 86-4b (AC-8, AC-9) : un refus de méthode (`activity_missing` selon le rôle,
					// `option_not_allowed` pour tous) se dit par une phrase d'écran qui nomme le code ;
					// toute autre raison, ou sans `vatCode`, garde `err.message`.
					const rendu = refusDeMethodeALaValidation(err, isAdmin);
					if (rendu) {
						validateError = rendu.texte;
						validateRefusalSegments = rendu.segments.some((m) => m.href) ? rendu.segments : null;
					}
				}
				// Story 3.7 AC #22 — fallback toast actionnable pour FISCAL_YEAR_INVALID.
				if (notifyMissingFiscalYearOrFallback(err)) {
					validateOpen = false;
					return;
				}
				if (err.code === 'CONFIGURATION_REQUIRED') {
					if (authState.currentUser?.role === 'Admin') {
						validateError = `${err.message} — ${i18nMsg(
							'invoice-error-configuration-required',
							'Configurez les comptes par défaut dans Administration → Facturation avant de valider une facture.',
						)}`;
					} else {
						validateError = i18nMsg(
							'invoice-error-configuration-required-non-admin',
							'Demandez à votre administrateur de configurer les comptes par défaut de facturation.',
						);
					}
				}
				// `VAT_CODE_REQUIRED` se lit dans le dialogue, qui reste ouvert : pas de doublon en
				// notification (revue P1, L6).
				if (err.code !== 'VAT_CODE_REQUIRED') notifyError(validateError);
				// Si conflit d'état (409) : la facture a peut-être changé — reload.
				if (err.code === 'ILLEGAL_STATE_TRANSITION' || err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					try {
						invoice = await getInvoice(invoice.id);
					} catch {
						// laisser l'erreur affichée
					}
					validateOpen = false;
				}
				// Review P13 : fermer le dialog sur erreurs non-retryables
				// (l'utilisateur doit corriger la config ou l'exercice avant de réessayer).
				// Story 15-5d (choix C46) : `ACCOUNT_NOT_POSTABLE` ne peut venir, à la
				// validation, que d'un compte DÉSIGNÉ dans les réglages et devenu non
				// imputable — réessayer rend le même refus. Son message dit déjà où
				// agir et qui le peut : il n'emprunte PAS la branche
				// `CONFIGURATION_REQUIRED` ci-dessus, il est affiché tel quel.
				// Story 15-12b (#543) : `LATER_FISCAL_YEAR_CLOSED` — l'exercice de la facture
				// est suivi d'un exercice clos ; rien dans ce dialogue ne le rend corrigeable
				// (le message du serveur dit la marche à suivre, sur l'écran des exercices).
				// Story 35-3 (#537) : `DESIGNATED_ACCOUNT_WRONG_TYPE` — un compte désigné
				// dans les réglages a été retypé depuis ; comme `ACCOUNT_NOT_POSTABLE`, son
				// message nomme le compte et dit qui agit et où, et il est affiché tel quel.
				// Story 35-1 (#948) : `NUMBER_FORMAT_UNRENDERABLE` — le format de numérotation
				// des réglages ne peut pas produire le numéro (trop long, accolade dans le nom
				// de l'exercice, numéro déjà attribué) ; réessayer rend le même refus, dont le
				// message dit quoi corriger et où.
				// Story tva1-2b (#395, AC-2) : `VAT_RATE_NOT_VALID_AT_DATE` — une ligne du
				// brouillon porte un taux qui n'était pas en vigueur à la date de la facture ;
				// réessayer rend le même refus tant que le brouillon n'est pas corrigé, sur sa
				// page de modification.
				if (
					err.code === 'FISCAL_YEAR_INVALID' ||
					err.code === 'CONFIGURATION_REQUIRED' ||
					err.code === 'ACCOUNT_NOT_POSTABLE' ||
					err.code === 'DESIGNATED_ACCOUNT_WRONG_TYPE' ||
					err.code === 'NUMBER_FORMAT_UNRENDERABLE' ||
					err.code === 'VAT_RATE_NOT_VALID_AT_DATE' ||
					err.code === 'LATER_FISCAL_YEAR_CLOSED'
				) {
					validateOpen = false;
				}
			} else {
				validateError = i18nMsg('invoice-validate-error', 'Erreur lors de la validation');
				notifyError(validateError);
			}
		} finally {
			validateSubmitting = false;
		}
	}

	// Story 5.4 ; Story 116-4a (#2277) — le panneau de règlement. Ouvert, il éteint les autres gestes de la
	// page (D2), qui désignent la phrase du panneau.
	let markOpen = $state(false);
	let markSubmitting = $state(false);
	let markError = $state('');
	const settleNoteId = $derived(markOpen ? SETTLE_PANEL_NOTE_ID : undefined);
	// D7 — une saisie ne vaut que pour sa facture : le panneau se ferme quand l'adresse en désigne une
	// autre, ou quand une relecture en affiche une autre.
	const shownInvoiceId = $derived(invoice?.id);
	$effect(() => {
		void id;
		void shownInvoiceId;
		untrack(closeSettlePanel);
	});
	function closeSettlePanel() {
		markOpen = false;
		markError = '';
	}
	/** *Annuler* ou Échap : le curseur revient au bouton d'ouverture (D8). */
	function cancelSettlePanel() {
		closeSettlePanel();
		void restoreSettleFocus('settle-open', titleEl);
	}
	/** La page est quittée : son panneau ne montre plus rien. */
	let left = false;
	onDestroy(() => (left = true));
	// Revue P1 de la 33-6 (E-4 = A-4) : sans réponse, le règlement a pu être écrit. L'écran
	// relit pour montrer ce qui est écrit, et tient alors la version fraîche : un clic après
	// la relecture est un nouveau règlement, que le serveur accepte. Le serveur ne refuse
	// qu'un envoi sans relecture (Story 34-5, #951 : le POST porte la version).
	// `verify` : relu, à vérifier ; `blocked` : pas encore relu, le geste reste fermé.
	// Story 34-5 — après un 409 de version, rien n'a été écrit : `conflict` (relu) et
	// `conflict-blocked` (pas relu), dont les textes ne disent pas « issue inconnue ».
	type SettleBlocking = 'blocked' | 'conflict-blocked';
	let settleOutcome = $state<'known' | 'verify' | 'conflict' | SettleBlocking>('known');
	let settleRereading = $state(false);
	let settleBlocked = $derived(
		settleOutcome === 'blocked' || settleOutcome === 'conflict-blocked',
	);

	/**
	 * Story 120-3 (#1009) — un geste réussi a changé la version de la facture : l'avis d'un règlement
	 * incertain ou en conflit décrit un état qu'elle n'a plus. Un règlement encore en route porterait
	 * l'ancienne version, et serait refusé. Les états bloquants restent : *Relire* est le seul geste.
	 */
	function clearSettleNotice() {
		if (settleOutcome === 'verify' || settleOutcome === 'conflict') settleOutcome = 'known';
	}

	/**
	 * Relit facture et règlements ; seule une relecture entière rouvre le geste. Tant
	 * qu'elle n'a pas réussi, l'écran reste dans `blocking` ; réussie, il passe à `arrival`.
	 */
	async function rereadAfterSettle(blocking: SettleBlocking, arrival: 'verify' | 'conflict') {
		settleOutcome = blocking;
		settleRereading = true;
		try {
			// Story 67-1b (D35) : la facture avec l'historique des rappels.
			const [, reglements] = await Promise.all([
				rereadInvoiceAndReminders(),
				listInvoiceSettlements(id),
			]);
			settlements = reglements;
			settlementsLoaded = true;
			settleOutcome = arrival;
		} catch {
			// `settleOutcome` reste bloquant : « Relire » est le seul geste offert.
		} finally {
			settleRereading = false;
		}
	}

	/** « Relire » depuis un état bloquant : l'état d'arrivée suit celui d'origine. */
	function rereadFromBlocked() {
		return settleOutcome === 'conflict-blocked'
			? rereadAfterSettle('conflict-blocked', 'conflict')
			: rereadAfterSettle('blocked', 'verify');
	}

	// Story 25-4-d2b (#490) — solder le reste.
	let writeOffOpen = $state(false);
	let writeOffSubmitting = $state(false);
	let writeOffError = $state('');

	/** Le reste dû est-il connu et positif ? (`null` = non calculé par la réponse.) */
	let hasAmountDue = $derived(
		invoice?.amountDue !== null &&
			invoice?.amountDue !== undefined &&
			new Big(invoice.amountDue).gt(0),
	);

	/**
	 * Story 96-11 (#1878) — un avoir n'est pas possible tant que la liste « Règlements »
	 * montre une ligne (règlement ou solde). Même condition que l'affichage de la liste
	 * (`InvoiceSettlements.svelte`) : la page lit ce qu'elle montre, elle ne rejoue pas la
	 * règle. `settlements` reste vide tant que la liste n'est pas chargée et après un
	 * échec : le dialogue est alors ordinaire et le refus du serveur s'affiche.
	 */
	let creditNoteBlockedBySettlement = $derived(settlements.length > 0);

	/** Les soldes de la liste, en big.js. */
	let writtenOff = $derived(
		settlements
			.filter((s) => s.settlementType === 'write_off')
			.reduce((sum, s) => sum.plus(s.amount), new Big(0)),
	);

	/** Relit la facture et la liste des règlements (échecs tolérés). */
	async function reloadInvoiceAndSettlements() {
		try {
			// Story 67-1b (D35) : la facture avec l'historique des rappels.
			await rereadInvoiceAndReminders();
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		}
		await loadSettlements();
	}

	/**
	 * Solde le reste. La `version` est lue dans la facture AFFICHÉE, au moment de
	 * la confirmation. Les refus se distinguent sur `err.code`, jamais sur le
	 * statut HTTP (un 409 peut aussi être `ILLEGAL_STATE_TRANSITION`).
	 */
	async function handleWriteOffConfirm(payload: WriteOffPayload) {
		if (!invoice) return;
		writeOffSubmitting = true;
		writeOffError = '';
		try {
			const res = await writeOffInvoice(invoice.id, {
				nature: payload.nature,
				settledOn: payload.settledOn,
				version: invoice.version,
			});
			invoice = garderLaVente(res.invoice);
			clearSettleNotice();
			// Story 85-5 (AC-11 c, C-5-14) : les avertissements du solde, retenus sous la clé de la
			// facture (l'utilisateur reste sur sa fiche) et montrés dans son bandeau.
			retenir(clePiece('invoice', invoice.id), res.warnings);
			warnings = prendre(clePiece('invoice', invoice.id));
			// Fermer et annoncer avant de relire, comme un règlement : il ne reste rien à solder.
			writeOffOpen = false;
			notifySuccess(i18nMsg('invoices-write-off-success', 'Reste soldé — facture payée'));
			// Story 67-1b (D35, D34) : la réponse n'a pas `unpaidReminderFees` — relire.
			await rereadAfterGesture();
			await loadSettlements();
		} catch (err) {
			if (!isApiError(err)) {
				writeOffError = i18nMsg('common-error', 'Erreur inattendue');
				if (!writeOffOpen) notifyError(writeOffError);
				return;
			}
			if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				writeOffError = i18nMsg(
					'invoices-write-off-stale',
					'La facture a changé entre-temps : vérifiez le reste dû, puis confirmez à nouveau.',
				);
			} else {
				writeOffError = err.message;
			}
			// Toute erreur peut venir d'un état qui a bougé : relire.
			await reloadInvoiceAndSettlements();
			// Facture dévalidée, payée, ou plus rien à solder : le dialogue se ferme.
			const stillOpen =
				invoice !== null &&
				invoice.status === 'validated' &&
				!invoice.paidAt &&
				invoice.amountDue !== null &&
				new Big(invoice.amountDue).gt(0);
			// Le refus est notifié dès que le dialogue n'est plus là pour le montrer.
			if (!stillOpen || !writeOffOpen) {
				if (writeOffError) notifyError(writeOffError);
				writeOffOpen = false;
			}
		} finally {
			writeOffSubmitting = false;
		}
	}

	// Story 25-4-c4-b (#494) — l'arrondi à 5 centimes. Figé sur une facture émise
	// (déjà compris dans `totalTtc`) ; en APERÇU sur un brouillon, d'après le
	// réglage courant — le serveur le calcule, la fiche l'additionne en « estimé ».
	// Décidé AU CENTIME, comme il s'affiche : l'écart peut porter quatre
	// décimales, et 0.0004 afficherait « +0.00 » (revue de code P1, lentille A).
	// Story 85-4b (AC-6) : le pied de la fiche est désormais le composant commun `DocumentFooter`,
	// qui lit `footer` du serveur ; `vatBreakdown`, `totalTtc` et `roundingAmount` ne sont plus lus
	// par l'écran (ils restent au contrat de l'API, 85-3 AC-10).
	// ⛔ Story 24-3 (#372) : plus de « dé-marquer ». Annuler un règlement demande
	// une CONTRE-PASSATION, pas un retrait de drapeau — c'est la liste des
	// règlements et son bouton « Annuler le règlement » (Story 25-3-a-1).
	let settleAccounts = $state<AccountResponse[]>([]);
	let settleBankAccounts = $state<BankAccountSummary[]>([]);
	/** Story 120-3 (#2138) — une des deux listes n'a pas pu être lue : le panneau le dit. */
	let settleListsError = $state(false);

	/** Lit les deux listes ; celle qui se lit se garde, même si l'autre échoue. */
	async function loadSettleLists() {
		settleListsError = false;
		const [comptes, banques] = await Promise.allSettled([
			fetchAccounts(false),
			listBankAccounts(false),
		]);
		if (comptes.status === 'fulfilled') settleAccounts = comptes.value;
		if (banques.status === 'fulfilled') settleBankAccounts = banques.value;
		settleListsError = comptes.status === 'rejected' || banques.status === 'rejected';
	}
	// Rien de réactif n'est LU avant le premier `await` : l'effet ne se relance pas.
	$effect(() => {
		void loadSettleLists();
	});

	// Story 25-4-b1 (#416) — la règle vit dans `paymentStatusOf`, partagée avec
	// l'échéancier : deux écrans, un seul statut.
	function paymentStatus(inv: InvoiceResponse) {
		return paymentStatusOf(inv);
	}

	async function handleSettleConfirm(payload: SettlementPayload) {
		if (!invoice || markSubmitting) return;
		const target = invoice;
		const sentFrom = id;
		// Où rendre le curseur une fois la relecture finie ; `undefined` : le panneau reste ouvert.
		let focusOpener: string | null | undefined;
		markSubmitting = true;
		markError = '';
		try {
			// Story 34-5 (#951) : la version que l'écran tient — celle du dernier geste
			// réussi, que `invoice = res.invoice` reprend à chaque réponse.
			const res = await settleInvoice(target.id, { ...payload, version: target.version });
			// Fermer et annoncer avant de relire (Story 118-7, revue P3) : la saisie, comparée au
			// reste dû que ce règlement vient de réduire, passerait pour un trop-perçu. Le bouton
			// d'ouverture reste éteint jusqu'à la fin de la relecture (`markSubmitting`).
			markOpen = false;
			focusOpener = 'settle-open';
			invoice = garderLaVente(res.invoice);
			settleOutcome = 'known';
			notifySuccess(
				res.fullySettled
					? i18nMsg('invoice-settle-success-full', 'Règlement enregistré — facture soldée')
					: i18nMsg('invoice-settle-success-partial', 'Règlement partiel enregistré'),
			);
			// Story 67-1b (D35, D34) : la réponse n'a pas `unpaidReminderFees` — relire.
			await rereadAfterGesture();
			await loadSettlements();
		} catch (err) {
			const unknown = isSettlementOutcomeUnknown(err);
			const conflict = isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT';
			if ((unknown || conflict) && (left || id !== sentFrom)) {
				// Page quittée, ou passée à une autre facture, pendant l'envoi : l'avis ne s'y lirait
				// pas, ou s'y lirait sur l'autre facture. Il se notifie, et nomme la bonne.
				notifyError(settleLeftNotice(unknown ? 'verify' : 'conflict', target.invoiceNumber));
			} else if (unknown) {
				markOpen = false;
				focusOpener = null;
				await rereadAfterSettle('blocked', 'verify');
			} else if (conflict) {
				// Story 34-5 (C-e343-4) : la facture a changé, rien n'a été écrit. Garder le
				// panneau ouvert renverrait la même version, refusée en boucle : il se
				// ferme, et l'écran relit ce qui a été écrit entre-temps.
				markOpen = false;
				focusOpener = null;
				await rereadAfterSettle('conflict-blocked', 'conflict');
			} else if (isApiError(err)) {
				// D4 — le refus se lit dans le panneau ; il ne se notifie que si le panneau n'est plus là.
				if (markOpen && !left) markError = err.message;
				else notifyError(err.message);
			}
		} finally {
			markSubmitting = false;
			if (focusOpener !== undefined && !left) void restoreSettleFocus(focusOpener, titleEl);
		}
	}

	// Story 21-6c — suspension / reprise des rappels (#231, D-c1).
	//
	// ⚠️ Piège n°1 : pause/resume renvoient un `DunningPauseResponse` (PAS la
	// facture entière) et incrémentent `version`. On ré-applique immédiatement
	// `{ version, dunningPausedAt, dunningPausedNote }` à l'état `invoice` local,
	// sinon la prochaine action (mark-paid, unmark, validate, delete) enverra une
	// version périmée → 409. Fix structurel : la ré-application se fait dans le
	// même handler, juste après le retour de l'API, jamais ailleurs.

	/**
	 * Traite un code d'erreur toggle (toast + refetch/navigation selon le cas).
	 * Retourne `true` si le dialog appelant doit se fermer (état changé ou
	 * navigation), `false` si l'erreur est transitoire — le dialog reste alors
	 * ouvert pour réessayer sans retaper le motif (patron `handleMarkConfirm`).
	 */
	async function handleToggleError(err: unknown): Promise<boolean> {
		if (!invoice) return true;
		if (!isApiError(err)) {
			notifyError(i18nMsg('common-error', 'Erreur inattendue'));
			// Erreur inattendue = transitoire du point de vue de l'état : garder ouvert.
			return false;
		}
		notifyError(
			err.code === 'INVOICE_NOT_PAUSED'
				? i18nMsg('reminders-error-not-paused', "Cette facture n'est plus suspendue.")
				: err.message,
		);
		// Facture supprimée entre-temps (autre onglet/utilisateur) : fiche fantôme,
		// tout re-clic rejouerait le 404 → retour liste (patron `openSendEmail` :396,
		// review P1 ECH1).
		if (err.code === 'NOT_FOUND') {
			await goto('/invoices');
			return true;
		}
		// 409 (verrou optimiste) ou 422 (reprise d'une non-suspendue, race UI) :
		// l'état local est périmé → refetch (filet du piège n°1).
		if (err.code === 'OPTIMISTIC_LOCK_CONFLICT' || err.code === 'INVOICE_NOT_PAUSED') {
			// Story 67-1b (D35) : la facture et l'historique, ensemble (L-P8-1 : un
			// échec de la facture n'avance plus l'historique seul).
			await rereadAfterGesture();
			return true;
		}
		// Erreur métier non-conflictuelle (VALIDATION_ERROR, transitoire réseau) :
		// l'état n'a pas changé → garder le dialog ouvert pour corriger/réessayer.
		return false;
	}

	async function confirmPause(note: string | null) {
		// Anti-double-submit : garde de ré-entrance en plus du bouton `disabled`.
		if (!invoice || pauseSubmitting) return;
		pauseSubmitting = true;
		pauseError = '';
		try {
			const res = await pauseDunning(invoice.id, { version: invoice.version, note });
			// Piège n°1 — ré-appliquer version + état de suspension.
			invoice = {
				...invoice,
				version: res.version,
				dunningPausedAt: res.dunningPausedAt,
				dunningPausedNote: res.dunningPausedNote,
			};
			clearSettleNotice();
			pauseOpen = false;
			notifySuccess(i18nMsg('reminders-pause-success', 'Rappels suspendus'));
			// Story 67-1b (D35, M-P8-1) : la facture gardée par étalement a ses frais
			// d'avant le geste — relire la facture AVEC l'historique.
			await rereadAfterGesture();
		} catch (err) {
			// Review P1 ECH2 : ne fermer QUE si l'état a changé/navigué. Sur une
			// erreur transitoire, garder la modale ouverte (le motif tapé est
			// préservé — le dialog ne le réinitialise qu'à la ré-ouverture) et
			// afficher l'erreur inline (patron `handleMarkConfirm`).
			const shouldClose = await handleToggleError(err);
			if (shouldClose) {
				pauseOpen = false;
			} else {
				pauseError = isApiError(err) ? err.message : i18nMsg('common-error', 'Erreur inattendue');
			}
		} finally {
			pauseSubmitting = false;
		}
	}

	async function confirmResume() {
		// La reprise agit directement (pas de modale, D-c1). Garde de ré-entrance.
		if (!invoice || pauseSubmitting) return;
		pauseSubmitting = true;
		try {
			const res = await resumeDunning(invoice.id, { version: invoice.version });
			// Piège n°1 — la reprise nulle `dunningPausedAt` ET `dunningPausedNote`.
			invoice = {
				...invoice,
				version: res.version,
				dunningPausedAt: res.dunningPausedAt,
				dunningPausedNote: res.dunningPausedNote,
			};
			clearSettleNotice();
			notifySuccess(i18nMsg('reminders-resume-success', 'Rappels repris'));
			// Story 67-1b (D35, M-P8-1) : la facture AVEC l'historique.
			await rereadAfterGesture();
		} catch (err) {
			await handleToggleError(err);
		} finally {
			pauseSubmitting = false;
		}
	}

	// Story 20-3b2 — envoi de la facture par e-mail (#224).
	let sendEmailOpen = $state(false);
	let sendEmailSubmitting = $state(false);
	let sendEmailError = $state('');
	let sendEmailPreview = $state<EmailPreviewResponse | null>(null);
	let previewLoading = $state(false);

	/**
	 * 118-7 (#2271) — un envoi dont la réponse s'est perdue, ou `null` : l'avis en dépend. On garde
	 * l'`emailedAt` d'avant l'envoi, à la microseconde (la fiche n'en montre que le jour) : s'il a
	 * changé à une relecture, un envoi a été enregistré. S'il n'a pas changé, cela ne prouve rien.
	 * L'avis ne vaut que pour sa facture (`invoiceId`) : l'historique du navigateur peut faire passer
	 * la page d'une facture à l'autre sans la remonter.
	 */
	let sendEmailUnknown = $state.raw<{
		invoiceId: number;
		emailedAtBefore: string | null;
	} | null>(null);
	let sendEmailRereading = $state(false);

	/** Les 5xx de l'envoi qui sont des refus certains : leur phrase s'affiche dans la fenêtre. */
	const SEND_EMAIL_REFUSED_5XX = ['SMTP_SEND_FAILED', 'PDF_GENERATION_FAILED'];

	/**
	 * Relit la facture et conclut : `emailedAt` a changé → l'envoi est annoncé, l'avis disparaît.
	 * `announceFailure` : la relecture demandée par *Relire* dit son échec, la première le tait.
	 */
	async function rereadAfterSendEmail(announceFailure: boolean) {
		const pending = sendEmailUnknown;
		if (!pending) return;
		sendEmailRereading = true;
		try {
			const relue = await rereadInvoiceAndReminders();
			// Un autre envoi a pu, pendant la relecture, effacer ou remplacer l'avis : c'est lui qui conclut.
			if (
				sendEmailUnknown === pending &&
				relue.id === pending.invoiceId &&
				relue.emailedAt !== pending.emailedAtBefore
			) {
				sendEmailUnknown = null;
				notifySuccess(i18nMsg('invoice-send-email-success', 'Facture envoyée par e-mail'));
			}
		} catch (err) {
			if (announceFailure) {
				notifyError(isApiError(err) ? err.message : i18nMsg('common-error', 'Erreur inattendue'));
			}
		} finally {
			sendEmailRereading = false;
		}
	}

	/** Clic bouton : fetch la preview PUIS ouvre la modale pré-remplie. */
	async function openSendEmail() {
		if (!invoice || previewLoading) return;
		previewLoading = true;
		try {
			sendEmailPreview = await getInvoiceEmailPreview(invoice.id);
			sendEmailError = '';
			sendEmailOpen = true;
		} catch (err) {
			// CONTACT_ARCHIVED (400) et toute autre erreur : toast, pas de modale.
			if (isApiError(err)) {
				notifyError(err.message);
				// Flag client périmé (review P1 BH) : même resync que le send.
				if (err.code === 'SMTP_NOT_CONFIGURED') featureFlags.setSmtpConfigured(false);
				// Facture supprimée pendant la consultation (review P3 BH) :
				// symétrique du send — fiche fantôme, retour liste.
				if (err.code === 'NOT_FOUND') await goto('/invoices');
			} else {
				notifyError(i18nMsg('common-error', 'Erreur inattendue'));
			}
		} finally {
			previewLoading = false;
		}
	}

	async function handleSendEmailConfirm(subject: string, body: string) {
		// Ré-entrance (review P1 ECH) : le POST déclenche un envoi SMTP réel,
		// non idempotent — ne pas compter que sur le disabled du bouton.
		if (!invoice || sendEmailSubmitting) return;
		sendEmailSubmitting = true;
		sendEmailError = '';
		const { id: invoiceId, emailedAt: emailedAtBefore } = invoice;
		try {
			const sent = await sendInvoiceEmail(invoiceId, { subject, body });
			// 118-7 : un corps coupé rend `undefined` ; le 200 prouve pourtant l'envoi, et la fiche
			// affichée reste, que la relecture met à jour.
			// Cette réponse ne calcule ni le réglé, ni le reste dû, ni les frais de rappel (`null`), ni
			// la forme de la vente (`sale*`, absents), et l'envoi n'y change rien : garder ceux de la
			// fiche, sans quoi une facture réglée en partie passerait pour impayée, un règlement
			// s'ouvrirait sans montant, et l'avoir et l'abandon perdraient leur avis de méthode TVA,
			// jusqu'à la relecture.
			// Ceux d'une autre facture, où l'historique du navigateur a pu mener, ne valent pas.
			if (sent && sent.id !== invoice.id) {
				invoice = sent;
			} else if (sent) {
				const { amountSettled, amountDue, unpaidReminderFees } = invoice;
				invoice = garderLaVente({ ...sent, amountSettled, amountDue, unpaidReminderFees });
			}
			sendEmailUnknown = null;
			// Le 200 suffit : fermer et annoncer d'abord. La fenêtre, retenue pendant l'envoi, ne
			// doit pas l'être aussi pendant la relecture, longue sur un réseau coupé.
			sendEmailOpen = false;
			notifySuccess(i18nMsg('invoice-send-email-success', 'Facture envoyée par e-mail'));
			// Story 25-4-d2b : relire la facture, seule lecture qui calcule le reste dû. Story 67-1b
			// (D35) : avec l'historique des rappels. Échec toléré : la fiche affichée reste.
			void rereadAfterGesture();
		} catch (err) {
			// 118-7 (#2271) : la réponse s'est perdue, l'e-mail est peut-être parti. Laisser la fenêtre
			// ouverte inviterait à renvoyer : on la ferme, l'avis prend le relais. Règle large, car un
			// 500 peut suivre un envoi réussi que Kesh n'a pas pu enregistrer.
			if (
				!isApiError(err) ||
				(isSettlementOutcomeUnknown(err) && !SEND_EMAIL_REFUSED_5XX.includes(err.code))
			) {
				sendEmailOpen = false;
				sendEmailUnknown = { invoiceId, emailedAtBefore };
				void rereadAfterSendEmail(false);
				return;
			}
			switch (err.code) {
				// Contenu vide / échec SMTP (facture NON marquée) : inline, la
				// modale reste ouverte pour corriger ou réessayer.
				case 'INVOICE_EMAIL_EMPTY_CONTENT':
				case 'SMTP_SEND_FAILED':
					sendEmailError = err.message;
					break;
				// L'état du contact a changé sous nos pieds : toast + fermer.
				case 'CONTACT_EMAIL_MISSING':
				case 'CONTACT_ARCHIVED':
					notifyError(err.message);
					sendEmailOpen = false;
					break;
				// Flag client périmé : resynchroniser (le bouton se grise).
				case 'SMTP_NOT_CONFIGURED':
					notifyError(err.message);
					featureFlags.setSmtpConfigured(false);
					sendEmailOpen = false;
					break;
				case 'RATE_LIMITED':
					notifyError(err.message);
					break;
				// L'e-mail est PARTI mais la facture a été supprimée pendant
				// l'envoi (20-3b1 review ECH-1) : message anti-renvoi du
				// backend, la fiche n'existe plus → retour liste.
				case 'EMAIL_SENT_INVOICE_GONE':
					notifyWarning(err.message);
					sendEmailOpen = false;
					await goto('/invoices');
					break;
				// Facture supprimée AVANT l'envoi (entre preview et confirm) :
				// re-cliquer rejouerait le même 404 — fermer + retour liste
				// (review P1 ECH, symétrique du 409 ci-dessus).
				case 'NOT_FOUND':
					notifyError(err.message);
					sendEmailOpen = false;
					await goto('/invoices');
					break;
				// Erreurs PDF héritées (INVOICE_NOT_VALIDATED, etc.) : inline.
				default:
					sendEmailError = err.message;
			}
		} finally {
			sendEmailSubmitting = false;
		}
	}

	let pdfDownloading = $state(false);

	// Le message d'un refus de PDF : `pdfErrorMessage` (partagé avec la fiche
	// avoir — Story 25-6-b, revue P2).

	// Story 25-6-b (#387, arbitrage 7) — le fichier du PDF figé a disparu (410).
	// Un administrateur peut alors REFIGER : un nouveau document, pas l'original.
	let pdfGone = $state(false);
	let refreezeOpen = $state(false);
	let refreezeSubmitting = $state(false);
	let refreezeError = $state('');

	// Story 115-2b (#1609) — le PDF d'origine : ce que la page montre et offre.
	let originalPdf = $derived(invoice ? originalPdfState(invoice, pdfGone) : null);
	let originalPdfDialog = $state<OriginalPdfDialog>();
	let titleEl = $state<HTMLHeadingElement | null>(null);

	/** Le bouton PDF ; `originalPdfState` dit quand. */
	let canDownloadPdf = $derived(originalPdf?.canDownload === true);

	/** La relecture que demande `OriginalPdfDialog` ; dit si la facture a changé de PDF, `null` si elle n'a pas pu être relue. */
	async function rereadAfterOriginalPdf(attached: boolean): Promise<boolean | null> {
		const before = invoice;
		if (attached) pdfGone = false;
		try {
			await rereadInvoiceAndReminders();
		} catch {
			return null;
		}
		const changed =
			invoice?.pdfFrozenAt !== before?.pdfFrozenAt || invoice?.pdfOrigin !== before?.pdfOrigin;
		if (changed) pdfGone = false;
		return changed;
	}

	async function confirmRefreeze() {
		if (!invoice) return;
		refreezeSubmitting = true;
		refreezeError = '';
		try {
			await refreezeInvoicePdf(invoice.id);
			pdfGone = false;
			refreezeOpen = false;
			notifySuccess(i18nMsg('invoice-pdf-refreeze-done', 'Document refigé.'));
			// La réponse du refigeage ne porte pas « Déjà réglé / Reste dû » : la
			// fiche se relit (revue P2, F-L2). ⚠️ Hors du refigeage : un échec de
			// cette relecture ne doit pas faire croire que le refigeage a échoué
			// (revue P3) — la fiche garde alors son état précédent.
			try {
				// Story 67-1b (D35) : la facture avec l'historique des rappels.
				await rereadInvoiceAndReminders();
			} catch {
				notifyError(
					i18nMsg('invoice-pdf-refreeze-reload-failed', 'Document refigé, mais la fiche n’a pas pu être relue : rechargez la page.'),
				);
			}
		} catch (err) {
			refreezeError = isApiError(err)
				? err.message
				: i18nMsg('invoice-pdf-refreeze-error', 'Le document n’a pas pu être refigé.');
		} finally {
			refreezeSubmitting = false;
		}
	}

	async function downloadPdf() {
		if (!invoice) return;
		pdfDownloading = true;
		try {
			const blob = await fetchInvoicePdf(invoice.id);
			// Un téléchargement qui aboutit dit que le fichier est là (restauré
			// depuis la sauvegarde, par exemple) : plus rien à refiger.
			pdfGone = false;
			if (blob.size === 0) {
				notifyError(i18nMsg('invoice-pdf-error-empty', 'Le PDF reçu est vide.'));
				return;
			}
			// D2 (review pass 1 G2 D) : ancre `<a download>` masquée, posée par `triggerDownload`
			// (partagé, #438) : évite le popup-blocker (Firefox strict / Safari mobile).
			triggerDownload(blob, `facture-${invoice.invoiceNumber ?? invoice.id}.pdf`);
			// Story 115-2b : ce téléchargement vient de figer le PDF ; la fiche le montre.
			if (!invoice.pdfFrozenAt) await rereadAfterGesture();
		} catch (err) {
			// Le 410 nomme le fichier à restaurer et ouvre le refigeage.
			if (isApiError(err) && err.code === 'INVOICE_PDF_GONE') pdfGone = true;
			notifyError(pdfErrorMessage(err));
			// Story 115-2b : l'original a été détaché depuis l'affichage ; les gestes suivent l'état relu.
			if (isApiError(err) && err.code === 'INVOICE_ORIGINAL_PDF_MISSING') await rereadAfterGesture();
		} finally {
			pdfDownloading = false;
		}
	}

	// ⚠️ **Le même défaut que la liste, sans le doc-comment qui l'y désignait** : un grep du
	// commentaire copié ne l'aurait pas trouvé — c'est la garde qui le relève. Mêmes clés que
	// la liste : un statut ne doit pas se dire autrement selon l'écran qui l'affiche.
	function statusLabel(s: string): string {
		if (s === 'draft') return i18nMsg('invoice-status-draft', 'Brouillon');
		if (s === 'validated') return i18nMsg('invoice-status-validated', 'Validée');
		// ⚠️ **Le `else` implicite affirmait « Annulée » pour TOUTE valeur inattendue** — un
		// statut ajouté au backend et pas encore connu de ce bundle s'affichait donc comme
		// annulé sur une pièce comptable : une affirmation fausse, et silencieuse. Le repli sur
		// la valeur brute suit le patron des trois fonctions sœurs. (Passe 1 de revue.)
		if (s === 'cancelled') return i18nMsg('invoice-status-cancelled', 'Annulée');
		return s;
	}
</script>

<svelte:head>
	<title>{i18nMsg('invoice-view-title', 'Facture')} — Kesh</title>
</svelte:head>

{#snippet pdfButtons()}
	{#if invoice && canDownloadPdf}
		<Button
			onclick={downloadPdf}
			disabled={pdfDownloading}
			data-testid="invoice-download-pdf"
			aria-label={i18nMsg(
				'invoices-download-pdf-aria-label',
				`Télécharger la facture ${invoice.invoiceNumber ?? ''} au format PDF`,
				{ number: invoice.invoiceNumber ?? '' },
			)}
		>
			<Printer class="h-4 w-4" aria-hidden="true" />
			{i18nMsg('invoices-download-pdf', 'Imprimer / Télécharger PDF')}
		</Button>
		<!-- Une facture ANNULÉE ne se refige pas (le rendu la refuse) : seule la
		     restauration du fichier la répare. Un PDF D'ORIGINE non plus : il se joint
		     de nouveau (Story 115-2b). Le bouton n'y est donc pas. -->
		{#if isAdmin && pdfGone && invoice.status === 'validated' && !originalPdf?.external}
			<Button
				variant="outline"
				data-testid="invoice-pdf-refreeze-button"
				disabled={markOpen}
				aria-describedby={settleNoteId}
				onclick={() => {
					refreezeError = '';
					refreezeOpen = true;
				}}
			>
				{i18nMsg('invoice-pdf-refreeze-button', 'Refiger le document')}
			</Button>
		{/if}
	{/if}
{/snippet}

<!-- Story 115-2b (#1609) — hors de `pdfButtons`, que `canDownloadPdf` ferme. -->
{#snippet originalPdfButtons()}
	{#if canManage}
		{#each originalPdf?.gestures ?? [] as gesture (gesture)}
			<Button
				variant="outline"
				data-testid={`invoice-original-pdf-${gesture}`}
				disabled={markOpen}
				aria-describedby={settleNoteId}
				onclick={(e: MouseEvent) =>
					originalPdfDialog?.openFor(
						{
							gesture,
							gone: pdfGone,
							external: originalPdf?.external === true,
							draft: invoice?.status === 'draft',
						},
						e.currentTarget as HTMLElement,
					)}
			>
				{originalPdfGestureLabel(gesture)}
			</Button>
		{/each}
	{/if}
{/snippet}

<!-- Story 36-16a (#1167) — hors brouillon (le brouillon a son formulaire), pour le
     Comptable et l'Administrateur ; le serveur refuse le reste. -->
{#snippet reassignButton()}
	{#if canManage && invoice && invoice.status !== 'draft'}
		<Button
			variant="outline"
			onclick={openReassign}
			disabled={reassignLoading || markOpen}
			aria-describedby={settleNoteId}
			data-testid="invoice-reassign-project-button"
		>
			{i18nMsg('projects-reassign-open', 'Changer le compte analytique')}
		</Button>
	{/if}
{/snippet}

<div class="mb-6 flex items-start justify-between gap-4">
	<Button variant="ghost" onclick={() => goto('/invoices')}>
		<ArrowLeft class="h-4 w-4" aria-hidden="true" />
		{i18nMsg('common-back', 'Retour')}
	</Button>
	{#if invoice?.status === 'draft'}
		<div class="flex min-w-0 flex-wrap justify-end gap-2">
			<!-- Story 115-2b : l'original gardé par la dévalidation, à tout rôle. -->
			{@render pdfButtons()}
			<!-- Story 115-4 : le brouillon émis ailleurs, sans son original. -->
			{@render originalPdfButtons()}
			<!-- #1986 : Valider et Modifier sont Comptable+ (`comptable_routes`). -->
			{#if canManage}
				<Button
					onclick={() => {
						// Story 85-4b (AC-14) : le dialogue s'ouvre sans les refus d'une tentative précédente.
						viderRefusDeValidation();
						validateOpen = true;
						// Story 80-5c (AC-15) : la fenêtre s'ouvre sans attendre cette relecture.
						if (brouillonDeLoyer !== null) void remarqueDeLoyer.lire(invoice);
					}}
					data-testid="invoice-validate-button"
				>
					<CheckCircle2 class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('invoice-validate-button', 'Valider')}
				</Button>
				<Button
					variant="outline"
					onclick={() => goto(`/invoices/${invoice!.id}/edit`)}
					data-testid="invoice-edit-button"
				>
					<Pencil class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('invoice-edit-button', 'Modifier')}
				</Button>
			{/if}
			<!-- ⛔ La garde va sur CE bouton, et non sur le `{#if}` qui enveloppe
			     aussi Valider et Modifier : l'y mettre retirerait au Comptable la
			     validation et la modification d'un brouillon, soit l'inverse exact
			     de l'élargissement voulu. -->
			{#if isAdmin}
				<Button
					variant="destructive"
					data-testid="invoice-delete-button"
					onclick={() => {
						deleteError = '';
						deleteOpen = true;
					}}
				>
					<Trash2 class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('invoice-delete-button', 'Supprimer')}
				</Button>
			{/if}
		</div>
	{:else if invoice?.status === 'validated'}
		<!-- Story 36-16a (revue P1, A-2) : avec « Changer le compte analytique », la
		     rangée dépasse 1280 px ; elle passe à la ligne au lieu de couper
		     « Dévalider » au bord de la fenêtre. -->
		<div class="flex min-w-0 flex-wrap justify-end gap-2">
			<!-- Le bouton disparaît quand la facture est soldée. Annuler un
			     règlement se fait depuis la liste des règlements (Story 25-3-a-1),
			     par contre-passation — pas par un retrait de drapeau. -->
			{#if !invoice.paidAt}
				<!-- #1986 : Enregistrer un règlement (`POST …/settlements`) est Comptable+, comme Solder le reste. -->
				{#if canManage}
					<Button
						variant="outline"
						onclick={() => (markOpen = true)}
						disabled={settleBlocked || markSubmitting || markOpen}
						aria-describedby={settleNoteId}
						data-testid="settle-open"
					>
						{i18nMsg('invoice-settle-button', 'Enregistrer un règlement')}
					</Button>
				{/if}
				<!-- Story 25-4-d2b (#490) : réservé au Comptable et à l'Administrateur. -->
				{#if canManage && hasAmountDue}
					<Button
						variant="outline"
						onclick={() => {
							writeOffError = '';
							writeOffOpen = true;
						}}
						disabled={markOpen}
						aria-describedby={settleNoteId}
						data-testid="write-off-open"
					>
						{i18nMsg('invoices-write-off-button', 'Solder le reste')}
					</Button>
				{/if}
			{/if}
			{@render pdfButtons()}
			{@render originalPdfButtons()}
			{#if canManage}
				{#if featureFlags.smtpConfigured && !originalPdf?.missing}
					<Button
						variant="outline"
						onclick={openSendEmail}
						disabled={previewLoading || markOpen}
						aria-describedby={settleNoteId}
						data-testid="send-email-button"
					>
						<Mail class="h-4 w-4" aria-hidden="true" />
						{invoice.emailedAt
							? i18nMsg('invoice-resend-email-button', 'Renvoyer par e-mail')
							: i18nMsg('invoice-send-email-button', 'Envoyer par e-mail')}
					</Button>
				{:else}
					<!-- Un <button disabled> ne fire pas le hover : le Trigger délègue
					     à un <span> englobant (snippet child, anti button-in-button).
					     Tooltip.Root embarque déjà son Provider (tooltip.svelte). -->
					<Tooltip.Root>
						<Tooltip.Trigger>
							{#snippet child({ props })}
								<span {...props} data-testid="send-email-disabled-wrapper">
									<Button
										variant="outline"
										disabled
										aria-describedby={originalPdf?.missing ? 'send-email-disabled-reason' : undefined}
										data-testid="send-email-button"
									>
										<Mail class="h-4 w-4" aria-hidden="true" />
										{invoice?.emailedAt
											? i18nMsg('invoice-resend-email-button', 'Renvoyer par e-mail')
											: i18nMsg('invoice-send-email-button', 'Envoyer par e-mail')}
									</Button>
									{#if originalPdf?.missing}
										<span class="sr-only" id="send-email-disabled-reason" data-testid="send-email-disabled-reason">
											{i18nMsg('invoices-original-pdf-attach-first', 'Joignez d’abord le PDF d’origine.')}
										</span>
									{/if}
								</span>
							{/snippet}
						</Tooltip.Trigger>
						<!-- Story 115-2b : l'original manquant se dit d'abord, l'utilisateur peut y remédier. -->
						<Tooltip.Content class="max-w-xs">
							{originalPdf?.missing
								? i18nMsg('invoices-original-pdf-attach-first', 'Joignez d’abord le PDF d’origine.')
								: i18nMsg(
										'invoice-send-email-smtp-tooltip',
										"L'envoi d'e-mails n'est pas configuré (variables KESH_SMTP_*) — voir le manuel administrateur.",
									)}
						</Tooltip.Content>
					</Tooltip.Root>
				{/if}
			{/if}
			{#if invoice.journalEntryId}
				<Button
					variant="outline"
					onclick={() => goto(`/journal-entries/${invoice!.journalEntryId}`)}
				>
					<BookOpen class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('invoice-view-journal-entry-link', "Voir l'écriture comptable")}
				</Button>
			{/if}
			<!-- Story 25-4-a (#456) — même règle que « Dévalider » ci-dessous : la
			     condition `!invoice.paidAt` est RETIRÉE. Elle masquait le bouton sur
			     une facture payée mais pas sur une facture réglée en PARTIE, qui n'a
			     pas de `paidAt` ; le serveur refuse désormais les deux, avec un motif
			     nommé que le dialogue affiche (`creditNoteError`). Story 96-11 (#1878) :
			     le dialogue lit désormais la liste « Règlements » (`creditNoteBlockedBySettlement`)
			     pour dire l'avis avant le geste ; il ne rejoue pas la règle, il lit ce
			     que la page montre déjà, et le serveur reste le filet des autres cas. -->
			{#if canManage}
				<Button
					variant="outline"
					data-testid="invoice-credit-note-button"
					disabled={creditNoteOutcome === 'blocked' || markOpen}
					aria-describedby={settleNoteId}
					onclick={() => {
						// L'avis (« encore validée ») reste affiché à l'ouverture : il ne s'efface
						// qu'à l'envoi effectif (`confirmCreateCreditNote`).
						creditNoteOpen = true;
					}}
				>
					{i18nMsg('credit-notes-create-button', 'Créer un avoir')}
				</Button>
			{/if}
			{@render reassignButton()}
			{#if canManage && !invoice.paidAt}
				<!-- Une facture payée est hors du périmètre dunning (jamais candidate
				     à un rappel) : les boutons Suspendre/Reprendre sont masqués (review
				     P1 BH1). ⚠️ « Créer un avoir » ne l'est plus depuis la Story 25-4-a :
				     il s'affiche ; sur une facture qui porte un règlement, son dialogue
				     dit l'avis (Story 96-11), sinon le serveur refuse avec le motif nommé. -->
				{#if invoice.dunningPausedAt === null}
					<Button
						variant="outline"
						onclick={() => (pauseOpen = true)}
						disabled={markOpen}
						aria-describedby={settleNoteId}
						data-testid="dunning-pause-button"
					>
						{i18nMsg('reminders-pause-button', 'Suspendre les rappels')}
					</Button>
				{:else}
					<Button
						variant="outline"
						onclick={confirmResume}
						disabled={pauseSubmitting || markOpen}
						aria-describedby={settleNoteId}
						data-testid="dunning-resume-button"
					>
						{i18nMsg('reminders-resume-button', 'Reprendre les rappels')}
					</Button>
				{/if}
			{/if}
			<!-- ⛔ `canManage` et non `isAdmin` : dévalider est ouvert au Comptable
			     (arbitrage du 2026-09-19). ⚠️ Et la condition `!invoice.paidAt` est
			     RETIRÉE délibérément : elle sous-couvrait le motif « réglée », une
			     facture PARTIELLEMENT réglée n'ayant pas de `paidAt`. L'écran
			     n'essaie donc pas de rejouer la règle métier — il laisse le serveur
			     refuser, et affiche le motif nommé. Cacher le bouton sur une
			     moitié des cas aurait été pire : l'utilisateur n'aurait rien eu à
			     lire. -->
			{#if canManage}
				<Button
					variant="destructive"
					data-testid="invoice-unvalidate-button"
					disabled={markOpen}
					aria-describedby={settleNoteId}
					onclick={() => {
						unvalidateError = '';
						unvalidateOpen = true;
					}}
				>
					<Undo2 class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('invoice-unvalidate-button', 'Dévalider')}
				</Button>
			{/if}
		</div>
	{:else if invoice?.status === 'cancelled'}
		<div class="flex min-w-0 flex-wrap justify-end gap-2">
			<!-- Story 25-6-b (#387) : une facture annulée par un avoir garde son PDF
			     émis, s'il a été figé ; jamais rendue, elle n'en a pas. -->
			{@render pdfButtons()}
			{@render originalPdfButtons()}
			<Button
				variant="outline"
				onclick={() => goto('/credit-notes')}
				data-testid="invoice-view-credit-notes"
			>
				{i18nMsg('credit-notes-view-list', 'Voir les avoirs')}
			</Button>
			{@render reassignButton()}
		</div>
	{/if}
</div>

{#if creditNoteOutcome === 'verify' || creditNoteOutcome === 'blocked'}
	<!-- Story 75-3 (#1357) : le texte suit le SEUL statut relu. `validated` ne conclut pas à
	     l'absence d'avoir : après un délai dépassé, le serveur peut encore l'écrire. -->
	<div
		class="mb-6 space-y-2 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
		role="alert"
		data-testid="credit-note-unknown-outcome"
	>
		<p>
			{#if creditNoteRereading}
				{i18nMsg('credit-notes-unknown-rereading', 'Relecture en cours…')}
			{:else if creditNoteOutcome === 'blocked'}
				{i18nMsg(
					'credit-notes-unknown-reread-failed',
					'L’issue de la création de l’avoir n’est pas connue, et la facture n’a pas pu être relue. « Créer un avoir » reste indisponible tant qu’elle n’a pas été relue.',
				)}
			{:else if invoice?.status === 'cancelled'}
				{i18nMsg(
					'credit-notes-unknown-outcome-created',
					'La facture est annulée : l’avoir a été créé. Vérifiez-le dans la liste des avoirs.',
				)}
			{:else if invoice?.status === 'validated'}
				{i18nMsg(
					'credit-notes-unknown-outcome-none',
					'La facture est encore validée : aucun avoir n’est enregistré pour l’instant. Après un délai dépassé, Kesh peut encore l’écrire : relisez la facture avant de recommencer.',
				)}
			{:else}
				{i18nMsg(
					'credit-notes-unknown-outcome-not-validated',
					'La facture n’est plus validée : aucun avoir n’a été créé.',
				)}
			{/if}
		</p>
		{#if (creditNoteOutcome === 'blocked' || invoice?.status === 'validated') && !creditNoteRereading}
			<Button variant="outline" onclick={rereadAfterCreditNote} data-testid="credit-note-unknown-reread">
				{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
			</Button>
		{/if}
	</div>
{/if}

{#if settleOutcome === 'verify' || settleOutcome === 'blocked'}
	<div
		class="mb-6 space-y-2 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
		role="alert"
		data-testid="settle-unknown-outcome"
	>
		<p>
			<!-- Story 120-3 (#1835) : pendant la relecture, l'avis ne dit pas qu'elle a échoué. -->
			{settleOutcome === 'verify'
				? i18nMsg(
						'invoice-settle-unknown-outcome',
						'L’issue du règlement n’est pas connue : le serveur ne l’a pas confirmé, et il a pu être enregistré. Vérifiez les montants et la liste des règlements ci-dessous avant de réessayer.',
					)
				: settleRereading
					? i18nMsg(
							'invoice-settle-unknown-rereading',
							'L’issue du règlement n’est pas connue. Relecture en cours…',
						)
					: i18nMsg(
							'invoice-settle-unknown-reread-failed',
							'L’issue du règlement n’est pas connue, et la facture n’a pas pu être relue. Le règlement reste indisponible tant qu’elle n’a pas été relue.',
						)}
		</p>
		{#if settleOutcome === 'blocked' && !settleRereading}
			<Button variant="outline" onclick={rereadFromBlocked} data-testid="settle-unknown-reread">
				{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
			</Button>
		{/if}
	</div>
{:else if settleOutcome === 'conflict' || settleOutcome === 'conflict-blocked'}
	<!-- Story 34-5 (#951, C-e343-4) : un 409 de version, rien n'a été écrit. -->
	<div
		class="mb-6 space-y-2 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
		role="alert"
		data-testid="settle-conflict"
	>
		<p>
			<!-- Revue P2 (B2-1) : pendant la relecture, l'avis ne dit pas qu'elle a échoué. -->
			{settleOutcome === 'conflict'
				? i18nMsg(
						'invoice-settle-conflict',
						'Le règlement n’a pas été enregistré : la facture a été modifiée entre-temps, par exemple par un règlement saisi dans un autre onglet. Elle a été relue : vérifiez la liste des règlements ci-dessous avant de recommencer.',
					)
				: settleRereading
					? i18nMsg(
							'invoice-settle-conflict-rereading',
							'Le règlement n’a pas été enregistré : la facture a changé. Relecture en cours…',
						)
					: i18nMsg(
							'invoice-settle-conflict-reread-failed',
							'Le règlement n’a pas été enregistré : la facture a changé, et elle n’a pas pu être relue. Le règlement reste indisponible tant qu’elle n’a pas été relue.',
						)}
		</p>
		{#if settleOutcome === 'conflict-blocked' && !settleRereading}
			<Button variant="outline" onclick={rereadFromBlocked} data-testid="settle-conflict-reread">
				{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
			</Button>
		{/if}
	</div>
{/if}

{#if sendEmailUnknown && sendEmailUnknown.invoiceId === invoice?.id}
	<!-- 118-7 (#2271) : hors de la chaîne « chargement / erreur / fiche », comme les avis ci-dessus. -->
	<div class="mb-6">
		<Notice tone="erreur" data-testid="send-email-outcome-unknown">
			{i18nMsg(
				'invoice-send-email-outcome-unknown',
				'Kesh n’a pas confirmé l’envoi : la facture a peut-être été envoyée. Attendez deux minutes, puis cliquez sur « Relire ». Si cet avis reste, l’e-mail a pu partir quand même : demandez au destinataire avant de renvoyer.',
			)}
			{#snippet action()}
				<Button
					variant="outline"
					size="sm"
					disabled={sendEmailRereading || sendEmailSubmitting}
					data-testid="send-email-outcome-unknown-reread"
					onclick={() => void rereadAfterSendEmail(true)}
				>
					{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
				</Button>
			{/snippet}
		</Notice>
	</div>
{/if}

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if errorMsg}
	<p class="text-sm text-destructive">{errorMsg}</p>
{:else if invoice}
	<div class="space-y-6" data-testid="invoice-detail">
		<div>
			<!-- `scroll-mt-64` : après une issue inconnue, le curseur va au titre et l'avis, au-dessus, reste visible. -->
			<h1 class="scroll-mt-64 text-2xl font-semibold" tabindex="-1" bind:this={titleEl}>
				{i18nMsg('invoice-view-title', 'Facture')}
			</h1>
			<p class="text-sm text-text-muted">
				{invoice.invoiceNumber ?? i18nMsg('invoice-status-draft', 'Brouillon')} — {statusLabel(invoice.status)}
				{#if invoice.status === 'validated'}
					<span class="ml-2">
						<PaymentStatusBadge status={paymentStatus(invoice)} />
					</span>
					{#if invoice.dunningPausedAt}
						<span class="ml-2">
							<DunningPausedBadge note={invoice.dunningPausedNote} />
						</span>
					{/if}
				{/if}
			</p>
		</div>

		{#if markOpen}
			<SettleInvoicePanel
				onclose={cancelSettlePanel}
				invoiceDate={invoice.date}
				settlementAllowedFrom={invoice.settlementAllowedFrom ?? null}
				amountDue={invoice.amountDue}
				unpaidReminderFees={invoice.unpaidReminderFees ?? null}
				{feeIncomeAccountId}
				{isAdmin}
				accounts={settleAccounts}
				labelAccounts={accounts}
				bankAccounts={settleBankAccounts}
				listsError={settleListsError}
				onRetryLists={loadSettleLists}
				submitting={markSubmitting}
				errorMsg={markError}
				onConfirm={handleSettleConfirm}
			/>
		{/if}

		{#if canManage && invoice.status === 'draft' && originalPdf?.canDownload && !pdfGone}
			<p class="text-sm text-text-muted" data-testid="invoice-original-pdf-draft-note">
				{invoice.external
					? i18nMsg(
							'invoices-external-pdf-draft-note',
							'Le PDF d’origine est gardé. Si vous changez le client, la date ou un montant, Kesh le détache : joignez alors le bon.',
						)
					: i18nMsg(
							'invoices-original-pdf-draft-note',
							'Le PDF d’origine est gardé. Si vous changez le client, la date ou un montant, Kesh le détache : vous joindrez le bon après la validation.',
						)}
			</p>
		{/if}

		{#if invoice.external}
			<section class="space-y-3 rounded-md border border-border p-4" data-testid="invoice-external-summary">
				<h2 class="text-sm font-semibold">{externalTitle()}</h2>
				<ExternalInvoiceFacts {invoice} original={invoice.external} differences />
			</section>
		{/if}

		<div class="grid grid-cols-2 gap-4 text-sm">
			<div>
				<div class="text-text-muted">{i18nMsg('invoice-form-date', 'Date')}</div>
				<!-- Story v0171 (#879) : les dates de la fiche en forme suisse. -->
				<div data-testid="invoice-detail-date">{formatSwissDate(invoice.date)}</div>
			</div>
			<div>
				<div class="text-text-muted">{i18nMsg('invoice-form-due-date', 'Échéance')}</div>
				<div data-testid="invoice-detail-due">
					{invoice.dueDate ? formatSwissDate(invoice.dueDate) : '—'}
				</div>
			</div>
			<div>
				<div class="text-text-muted">{i18nMsg('invoice-form-payment-terms', 'Conditions de paiement')}</div>
				<div>{invoice.paymentTerms ?? '—'}</div>
			</div>
			{#if projectLabel}
				<div>
					<div class="text-text-muted">
						{i18nMsg('invoice-detail-project-label', 'Compte analytique')}
					</div>
					<div data-testid="invoice-project">{projectLabel}</div>
				</div>
			{/if}
			{#if invoice.paidAt}
				<div>
					<div class="text-text-muted">{i18nMsg('invoice-detail-paid-at-label', 'Payée le')}</div>
					<div data-testid="invoice-detail-paid-at">
						{formatSwissDate(invoice.paidAt.slice(0, 10))}
					</div>
				</div>
			{/if}
			{#if originalPdf?.external}
				<div>
					{#if invoice.pdfFrozenAt}
						<div class="text-text-muted">
							{i18nMsg('invoices-original-pdf-joined-at-label', 'PDF d’origine joint le')}
						</div>
						<div data-testid="invoice-original-pdf-joined-at">{formatSwissDate(invoice.pdfFrozenAt)}</div>
					{:else}
						<div class="text-text-muted">{i18nMsg('invoices-original-pdf-label', 'PDF d’origine')}</div>
						<div data-testid="invoice-original-pdf-missing">
							{canManage && invoice.status === 'draft' && !invoice.external
								? i18nMsg(
										'invoices-original-pdf-missing-draft',
										'Original manquant : joignez-le après la validation.',
									)
								: i18nMsg('invoices-original-pdf-missing', 'Original manquant')}
						</div>
					{/if}
				</div>
			{:else if invoice.pdfFrozenAt}
				<div>
					<div class="text-text-muted">
						{i18nMsg('invoice-detail-pdf-frozen-at-label', 'Document figé le')}
					</div>
					<!-- #889 : un instant (NOW, UTC) — sa date suisse, horodatage entier. -->
					<div data-testid="invoice-pdf-frozen-at">{formatSwissDate(invoice.pdfFrozenAt)}</div>
				</div>
			{/if}
			{#if invoice.emailedAt}
				<div>
					<div class="text-text-muted">
						{i18nMsg('invoice-detail-emailed-at-label', 'Envoyée le')}
					</div>
					<div data-testid="invoice-emailed-at">{formatSwissDate(invoice.emailedAt)}</div>
					<div class="text-text-muted" data-testid="invoice-emailed-to">{invoice.emailedTo}</div>
				</div>
			{/if}
			<!-- Story 85-4b (AC-10) — le pays et le numéro TVA du client, FIGÉS à la validation : absents
			     s'ils n'existent pas (jamais « CH » par défaut, un pays inconnu est inconnu). -->
			{#if invoice.status !== 'draft' && invoice.supplyCountry}
				<div>
					<div class="text-text-muted">{i18nMsg('invoice-detail-supply-country', 'Pays du client')}</div>
					<div data-testid="invoice-detail-supply-country">{invoice.supplyCountry}</div>
				</div>
			{/if}
			{#if invoice.status !== 'draft' && invoice.customerVatNumber}
				<div>
					<div class="text-text-muted">
						{i18nMsg('invoice-detail-customer-vat-number', 'Numéro TVA du client')}
					</div>
					<div data-testid="invoice-detail-customer-vat-number">
						{formatVatNumber(invoice.customerVatNumber, i18nLocale())}
					</div>
				</div>
			{/if}
			<!-- Story 85-6b2 (AC-2) — la case « autoliquidation par le preneur » : facture validée,
			     « oui » si figée cochée ; brouillon, « oui », « oui (proposée) », ou « non » quand une
			     proposition a été écartée ; rien sinon (l'écran n'affirme pas ce qu'il n'a pas reçu). -->
			{#if ligneAutoliquidation}
				<div data-testid="invoice-detail-reverse-charge">
					<div class="text-text-muted">
						{i18nMsg('invoice-detail-reverse-charge', 'Autoliquidation par le preneur')}
					</div>
					<div data-testid="invoice-detail-reverse-charge-value">
						{#if ligneAutoliquidation === 'yes'}
							{i18nMsg('invoice-detail-reverse-charge-yes', 'oui')}
						{:else if ligneAutoliquidation === 'yes-proposed'}
							{i18nMsg('invoice-detail-reverse-charge-yes-proposed', 'oui (proposée)')}
						{:else}
							{i18nMsg('invoice-detail-reverse-charge-no', 'non')}
						{/if}
					</div>
				</div>
			{/if}
		</div>

		<!-- Story 85-4b (AC-8) — les avertissements de l'enregistrement ou de la validation (retenus par
		     le geste, perdus au rechargement de la page). -->
		<InvoiceWarnings
			{warnings}
			codes={codesDeLaFacture}
			country={invoice.supplyCountry ?? null}
			piece={groupeMontre?.piece}
		/>
		<!-- Story 87-6c (AC-4) : sous l'avertissement d'un groupe défait, ses pièces. -->
		{#if groupeMontre}
			<ReconciliationCancelPieces pieces={groupeMontre.pieces} />
		{/if}

		<!-- Story 87-1b (AC-6, site 1) : la mention du mode reçu, au statut lu à la date de la
		     facture par le `VatEntry` de la fiche (aucune requête de plus). -->
		<VatReceivedNotice piece="sale" status={statutDeLaFacture} />

		{#if brouillonDeLoyer !== null}
			<LeaseOtherInvoiceNotice remarque={remarqueDeLoyer} testid="invoice-lease" />
		{/if}

		<table class="w-full border-collapse text-sm">
			<thead>
				<tr class="border-b border-border text-left">
					<th class="py-2 pr-2">{i18nMsg('invoice-line-description', 'Description')}</th>
					<th class="py-2 pr-2">{i18nMsg('invoice-line-quantity', 'Quantité')}</th>
					<th class="py-2 pr-2">{i18nMsg('invoice-line-unit-price', 'Prix unitaire')}</th>
					{#if showVatColumn}
						<th class="py-2 pr-2">{i18nMsg('invoice-detail-col-vat-code', 'Code TVA')}</th>
					{/if}
					<th class="py-2 pr-2">{i18nMsg('invoice-line-vat-rate', 'TVA %')}</th>
					<th class="py-2 pr-2">{i18nMsg('invoice-line-col-revenue-account', 'Compte de produit')}</th>
					<th class="py-2 pr-2 text-right">{i18nMsg('invoice-line-total', 'Total')}</th>
				</tr>
			</thead>
			<tbody>
				{#each invoice.lines as l, index (l.id)}
					{#if estLigneDeTexte(l.lineType)}
						<!-- Story 49-1c (D7) — un commentaire (ou un titre, jusqu'à la 49-3) :
						     une cellule sur toutes les colonnes, sauts de ligne gardés, sans
						     montant, taux ni compte (« (défaut société) » serait faux). -->
						<tr class="border-b border-border" data-testid="invoice-line-comment-row">
							<td colspan={COLONNES_LIGNES} class="py-2 pr-2 whitespace-pre-line" data-testid="invoice-line-comment"
								>{l.description}</td
							>
						</tr>
					{:else}
					{@const cell = revenueAccountCell(l.revenueAccountId)}
					<tr class="border-b border-border">
						<td class="py-2 pr-2">{l.description}</td>
						<!-- Story v0171 (#866) : la quantité lisible, `1.0000` → `1`. -->
						<td class="py-2 pr-2" data-testid="invoice-line-quantity">{readableAmount(l.quantity, 0)}</td>
						<td class="py-2 pr-2 font-mono" data-testid="invoice-line-unit-price">{formatExactAmount(l.unitPrice)}</td>
						{#if showVatColumn}
							<!-- Story 85-4b (AC-10) : le code de la ligne, en lecture seule (`VatCodeLabel`). -->
							<td class="py-2 pr-2">
								<VatCodeLabel
									codeId={l.vatCodeId ?? null}
									codes={codesDeLaFacture}
									testid="invoice-line-vat-code-{index}"
								/>
							</td>
						{/if}
						<!-- Story 85-4b (AC-18) : le taux à la forme de la locale. -->
						<td class="py-2 pr-2" data-testid="invoice-line-vat-rate-{index}">{libelleTaux(l.vatRate, i18nLocale())}</td>
						<td class="py-2 pr-2" data-testid="invoice-line-revenue-account">
							<!-- Story 56-2 (F1, AC-2) — hors brouillon, l'écriture de la facture est surlignée ;
							     « — » reste du texte (aucun compte). -->
							<AccountLink
								accountId={cell.id}
								label={cell.label}
								entryId={invoice.status === 'draft' ? null : invoice.journalEntryId}
								at={{ date: invoice.date }}
								testId="invoice-line-revenue-account-link-{index}"
							/>
						</td>
						<td class="py-2 pr-2 text-right font-mono">
							{formatInvoiceTotal(l.lineTotal)}
						</td>
					</tr>
					{/if}
				{/each}
			</tbody>
			<tfoot data-testid="invoice-detail-footer">
				<!-- Story 85-4b (AC-6, C-4b-6, C-4b-14) — le pied commun, lu sur `footer` (le serveur),
				     jamais recalculé : Net, TVA par taux positif, Brut, Arrondi (« estimé » sur un
				     brouillon), Total à payer ; « Total » seul sans taux positif ni arrondi. -->
				{#if invoice.footer}
					<DocumentFooter
						footer={invoice.footer}
						colspanLibelle={COLONNES_LIGNES - 1}
						arrondiEstime={invoice.status === 'draft'}
					/>
				{/if}
				<!--
				  Story 24-2 (#371) — ce qui a été réglé, et ce qui reste dû.

				  ⚠️ Rendu SEULEMENT si un règlement existe : sur une facture
				  intacte, « Réglé 0.00 / Reste dû 100.00 » n'apprend rien et
				  répète le total juste au-dessus. Le bruit n'est pas neutre — il
				  fait passer inaperçu le cas où ces lignes DISENT quelque chose.
				-->
				{#if invoice.amountSettled !== null && Number(invoice.amountSettled) > 0}
					<!--
					  Story 25-4-d2b — `amountSettled` inclut les SOLDES : « Déjà
					  réglé » les retranche, « Soldé » les montre. Sans liste fiable
					  (en chargement ou en échec), la séparation est impossible : seul
					  le « Reste dû », qui vient du serveur, est affiché.
					-->
					{#if settlementsLoaded}
						{@const paid = new Big(invoice.amountSettled).minus(writtenOff)}
						{#if paid.gt(0)}
							<tr class="border-t">
								<td colspan={COLONNES_LIGNES - 1} class="py-1 text-right">
									{i18nMsg('invoice-amount-settled', 'Déjà réglé')}
								</td>
								<td class="py-1 pr-2 text-right font-mono" data-testid="invoice-amount-settled">
									{formatInvoiceTotal(paid.toFixed(4))}
								</td>
							</tr>
						{/if}
						{#if writtenOff.gt(0)}
							<tr class={paid.gt(0) ? '' : 'border-t'}>
								<td colspan={COLONNES_LIGNES - 1} class="py-1 text-right">
									{i18nMsg('invoices-amount-written-off', 'Soldé')}
								</td>
								<td class="py-1 pr-2 text-right font-mono" data-testid="invoice-amount-written-off">
									{formatExactAmount(writtenOff.toFixed(4))}
								</td>
							</tr>
						{/if}
					{/if}
					<tr class={settlementsLoaded ? '' : 'border-t'}>
						<td colspan={COLONNES_LIGNES - 1} class="py-1 text-right font-semibold">
							{i18nMsg('invoice-amount-due', 'Reste dû')}
						</td>
						<td
							class="py-1 pr-2 text-right font-mono font-semibold"
							data-testid="invoice-amount-due"
						>
							{formatExactAmount(invoice.amountDue ?? '0')}
						</td>
					</tr>
				{/if}
				<!--
				  Story 67-1b (#401, D31, D34) — les frais de rappel non encaissés : le montant du
				  serveur, cumulé d'un niveau à l'autre, détaillé par niveau quand l'historique est
				  relu avec la facture ; puis le total réclamé au client (reste dû + frais). Sur
				  une facture qui ne doit plus rien : « réclamés, non payés », sans total.
				-->
				{#if reminderFees}
					<tr class="border-t" data-testid="invoice-reminder-fees-row">
						<td colspan={COLONNES_LIGNES - 1} class="py-1 text-right">
							<span data-testid="invoice-reminder-fees-label">
								{reminderFees.invoiceSettled
									? i18nMsg('invoice-reminder-fees-claimed-unpaid', 'Frais de rappel réclamés, non payés')
									: i18nMsg('invoice-reminder-fees-unpaid', 'Frais de rappel non encaissés')}
							</span>
							{#if reminderFees.levels}
								<span class="block text-xs text-text-muted" data-testid="invoice-reminder-fees-detail">
									{#if reminderFees.collected}
										{i18nMsg(
											'invoice-reminder-fees-detail-collected',
											'réclamés : { $levels } ; déjà encaissé : { $collected }',
											{
												levels: reminderFeeLevelsText(reminderFees.levels),
												collected: formatExactAmount(reminderFees.collected.toFixed(2)),
											},
										)}
									{:else}
										({reminderFeeLevelsText(reminderFees.levels)})
									{/if}
								</span>
							{/if}
						</td>
						<td class="py-1 pr-2 text-right font-mono" data-testid="invoice-reminder-fees">
							{formatExactAmount(reminderFees.amount.toFixed(2))}
						</td>
					</tr>
					{#if reminderFees.totalClaimed}
						<tr>
							<td colspan={COLONNES_LIGNES - 1} class="py-1 text-right font-semibold">
								{i18nMsg('invoice-total-claimed', 'Total réclamé au client')}
							</td>
							<td class="py-1 pr-2 text-right font-mono font-semibold" data-testid="invoice-total-claimed">
								{formatExactAmount(reminderFees.totalClaimed.toFixed(2))}
							</td>
						</tr>
					{/if}
				{/if}
			</tfoot>
		</table>

		<!-- Story 25-3-a-1 (#414) : les règlements — aussi sur une facture
		     créditée, où le motif dit pourquoi ils ne s'annulent pas. -->
		<!-- Story 116-4a (D2) : panneau de règlement ouvert, leurs gestes s'éteignent ; les liens restent. -->
		<fieldset disabled={markOpen} aria-describedby={settleNoteId} class="min-w-0 space-y-6">
			<InvoiceSettlements
				{settlements}
				{canManage}
				codes={codesDeLaFacture}
				onCancel={(s) => {
					cancelError = '';
					cancelIsWriteOff = s.settlementType === 'write_off';
					cancelWriteOffWithoutVat =
						s.writeOffNature === 'bank_fees' || s.writeOffNature === 'rounding';
					cancelTarget = s;
				}}
				onCancelReconciliation={(txId) => (reconciliationTxId = txId)}
			/>

			{#if invoice.status === 'validated'}
				<!-- Story 21-6c : historique des rappels (rappels uniquement sur factures validées). -->
				<ReminderHistory
					{reminders}
					canCancel={isAdmin}
					onCancel={(r) => {
						reminderCancelError = '';
						reminderCancelTarget = r;
					}}
				/>
			{/if}
		</fieldset>
		{#if reconciliationTxId !== null}
			<CancelReconciliationDialog
				bankTransactionId={reconciliationTxId}
				open={reconciliationTxId !== null}
				onClose={() => (reconciliationTxId = null)}
				onSuccess={afterReconciliationCancelled}
			/>
		{/if}
	</div>

	<!-- Story 67-1b (#401, D30) — annuler un rappel (Administrateur) : la confirmation
	     nomme le niveau et la date, dit qu'aucune écriture n'est passée et que le rappel
	     précédent du même niveau refait foi ; un refus du serveur reste affiché ici. -->
	<Dialog.Root
		open={reminderCancelTarget !== null}
		onOpenChange={(o) => {
			if (!o && !reminderCancelSending) {
				reminderCancelTarget = null;
				reminderCancelError = '';
			}
		}}
	>
		<!-- Story 120-3 (#2276) : pendant l'envoi, rien ne ferme : le refus ne se lit qu'ici. -->
		<Dialog.Content
			escapeKeydownBehavior={reminderCancelSending ? 'ignore' : 'close'}
			interactOutsideBehavior={reminderCancelSending ? 'ignore' : 'close'}
			showCloseButton={!reminderCancelSending}
		>
			<Dialog.Header>
				<Dialog.Title>
					{i18nMsg('reminders-cancel-title', 'Annuler ce rappel ?')}
				</Dialog.Title>
			</Dialog.Header>
			{#if reminderCancelTarget}
				<div class="space-y-3 text-sm" data-testid="reminder-cancel-dialog">
					<p data-testid="reminder-cancel-what">
						{i18nMsg(
							'reminders-cancel-body',
							'Annuler le rappel de niveau { $level } du { $date } ?',
							{
								level: reminderCancelTarget.levelNumber,
								date: formatSwissDate(reminderCancelTarget.sentAt),
							},
						)}
					</p>
					<p>
						{i18nMsg(
							'reminders-cancel-effect',
							'Aucune écriture comptable n’est passée ; l’annulation est tracée au journal d’audit. Le rappel précédent du même niveau, s’il en est, fait de nouveau foi, avec ses frais.',
						)}
					</p>
				</div>
			{/if}
			{#if reminderCancelError}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="reminder-cancel-error"
				>
					{reminderCancelError}
				</div>
				{#if reminderCancelErrorCode === 'REMINDER_FEE_COLLECTED' && settlementsLoaded && settlementsWithFees.length > 0}
					<div
						class="rounded-md border px-3 py-2 text-sm"
						data-testid="reminder-cancel-collected-by"
					>
						<p>
							{i18nMsg(
								'reminders-cancel-collected-by',
								'Ces frais ont été encaissés par ces règlements ; annulez-les d’abord :',
							)}
						</p>
						<ul class="list-disc pl-5">
							{#each settlementsWithFees as s (s.id)}
								<li data-testid="reminder-cancel-collected-row">
									{i18nMsg(
										'reminders-cancel-collected-row',
										'Règlement du { $date } : frais encaissés { $fee }',
										{ date: formatSwissDate(s.settledOn), fee: formatExactAmount(s.feeAmount) },
									)}
								</li>
							{/each}
						</ul>
					</div>
				{/if}
			{/if}
			<Dialog.Footer>
				<Button
					variant="outline"
					disabled={reminderCancelSending}
					data-testid="reminder-cancel-back"
					onclick={() => {
						reminderCancelTarget = null;
						reminderCancelError = '';
					}}
				>
					{i18nMsg('reminders-cancel-back', 'Retour')}
				</Button>
				<Button
					variant="destructive"
					onclick={confirmCancelReminder}
					disabled={reminderCancelSubmitting}
					data-testid="reminder-cancel-confirm"
				>
					{i18nMsg('reminders-cancel-button', 'Annuler ce rappel')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	<!-- Story 25-6-b (#387, arbitrage 7) — refiger : la confirmation dit ce que
	     le geste fait (un NOUVEAU document, tracé), et conseille de restaurer
	     d'abord — un volume de documents mal monté produit des 410 en série, et
	     refiger remplacerait des originaux qui existent encore ailleurs. -->
	<Dialog.Root
		open={refreezeOpen}
		onOpenChange={(o) => {
			refreezeOpen = o;
			if (!o) refreezeError = '';
		}}
	>
		<Dialog.Content>
			<Dialog.Header>
				<Dialog.Title>
					{i18nMsg('invoice-pdf-refreeze-title', 'Refiger le document ?')}
				</Dialog.Title>
			</Dialog.Header>
			<div class="space-y-3 text-sm" data-testid="invoice-pdf-refreeze-dialog">
				<p>
					{i18nMsg(
						'invoice-pdf-refreeze-body',
						"Le fichier du PDF émis de cette facture est introuvable. Refiger produit un NOUVEAU document, avec les données et la langue du client d'aujourd'hui : ce n'est pas l'original. Le geste est tracé au journal d'audit, avec l'empreinte de l'ancien document et celle du nouveau.",
					)}
				</p>
				<div class="rounded-md border border-warning bg-warning/10 px-3 py-2">
					{i18nMsg(
						'invoice-pdf-refreeze-restore-first',
						"Restaurez d'abord le fichier depuis la sauvegarde du répertoire des documents, s'il y existe : c'est le seul moyen de retrouver l'original. Si plusieurs factures sont dans ce cas, vérifiez le montage de ce répertoire avant de refiger.",
					)}
				</div>
			</div>
			{#if refreezeError}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="invoice-pdf-refreeze-error"
				>
					{refreezeError}
				</div>
			{/if}
			<Dialog.Footer>
				<Button
					variant="outline"
					data-testid="invoice-pdf-refreeze-cancel"
					onclick={() => (refreezeOpen = false)}
				>
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
				<Button
					onclick={confirmRefreeze}
					disabled={refreezeSubmitting}
					data-testid="invoice-pdf-refreeze-confirm"
				>
					{i18nMsg('invoice-pdf-refreeze-button', 'Refiger le document')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	<Dialog.Root
		open={deleteOpen}
		onOpenChange={(o) => {
			deleteOpen = o;
			if (!o) deleteError = '';
		}}
	>
		<Dialog.Content data-testid="invoice-delete-dialog">
			<Dialog.Header>
				<Dialog.Title>
					{i18nMsg('invoice-delete-confirm-title', 'Supprimer la facture ?')}
				</Dialog.Title>
			</Dialog.Header>
			<!-- ⛔ Story 25-2-b-2 (#440) — cette modale ne sert plus QUE le
			     brouillon : une facture validée se dévalide, elle ne se supprime
			     plus. ⚠️ La condition n'est pas tombée, elle a CHANGÉ — du statut
			     vers la présence d'un NUMÉRO. -->
			{#if invoice?.external}
				<!-- Story 115-4 : son numéro n'est d'aucune suite de Kesh. -->
				<div class="space-y-3 text-sm">
					<p>{i18nMsg('invoice-delete-confirm-body', 'Cette facture brouillon sera supprimée définitivement.')}</p>
					<p data-testid="invoice-external-number-freed">{numberFreedText()}</p>
				</div>
			{:else if invoice?.invoiceNumber}
				<div class="space-y-3 text-sm">
					<p>{i18nMsg('invoice-delete-confirm-body', 'Cette facture brouillon sera supprimée définitivement.')}</p>
					<!-- ⚠️ Un brouillon NUMÉROTÉ a déjà consommé son numéro : le
					     compteur ne redescend pas, et le trou restera. Il se voit et
					     s'explique — c'est la réattribution qui serait grave. -->
					<div class="rounded-md border border-warning bg-warning/10 px-3 py-2">
						{i18nMsg(
							'invoice-delete-numbered-warning',
							'Cette facture porte déjà le numéro { $number } : le supprimer laissera un trou définitif dans la séquence, le compteur ne redescendant pas.',
							{ number: invoice.invoiceNumber },
						)}
					</div>
				</div>
			{:else}
				<p class="text-sm">{i18nMsg('invoice-delete-confirm-body', 'Cette facture brouillon sera supprimée définitivement.')}</p>
			{/if}
			{#if deleteError}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="invoice-delete-error"
				>
					{deleteError}
				</div>
			{/if}
			<Dialog.Footer>
				<Button
					variant="outline"
					data-testid="invoice-delete-cancel"
					onclick={() => (deleteOpen = false)}
				>
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
				<Button
					variant="destructive"
					data-testid="invoice-delete-confirm"
					onclick={confirmDelete}
					disabled={deleteSubmitting}
				>
					{i18nMsg('invoice-delete-button', 'Supprimer')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	<!-- ⛔ **La branche validée a SA PROPRE modale** (Story 25-2-b-2, #440). Une
	     seule servait les deux, titre et pied en dur : renommer le bouton sans
	     toucher à la modale aurait donné un « Dévalider » qui ouvre « Supprimer
	     la facture » et **appelle la suppression** — laquelle échoue désormais
	     en 409. Seule une E2E l'aurait rattrapé. -->
	<Dialog.Root
		open={unvalidateOpen}
		onOpenChange={(o) => {
			unvalidateOpen = o;
			if (!o) unvalidateError = '';
		}}
	>
		<Dialog.Content data-testid="invoice-unvalidate-dialog">
			<Dialog.Header>
				<Dialog.Title>
					{i18nMsg('invoice-unvalidate-confirm-title', 'Dévalider la facture ?')}
				</Dialog.Title>
			</Dialog.Header>
			<div class="space-y-3 text-sm">
				<!-- ⚠️ Dire ce qui va se passer, les trois effets : l'écriture part,
				     la facture redevient un brouillon, et le NUMÉRO est conservé —
				     c'est ce dernier point qui distingue ce geste de la suppression,
				     et qui rend la revalidation sans coût. -->
				<p>
					{i18nMsg(
						'invoice-unvalidate-confirm-body',
						"Son écriture comptable sera supprimée et la facture repassera en brouillon. Son numéro est conservé : en la revalidant, elle reprendra le même.",
					)}
				</p>
				{#if invoice?.invoiceNumber}
					<p class="text-text-muted">
						{i18nMsg('invoice-unvalidate-keeps-number', 'Numéro conservé :')}
						<strong>{invoice.invoiceNumber}</strong>
					</p>
				{/if}
			</div>
			{#if unvalidateError}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="invoice-unvalidate-error"
				>
					{unvalidateError}
				</div>
			{/if}
			<Dialog.Footer>
				<Button
					variant="outline"
					data-testid="invoice-unvalidate-cancel"
					onclick={() => (unvalidateOpen = false)}
				>
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
				<Button
					variant="destructive"
					data-testid="invoice-unvalidate-confirm"
					onclick={confirmUnvalidate}
					disabled={unvalidateSubmitting}
				>
					{i18nMsg('invoice-unvalidate-button', 'Dévalider')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	<Dialog.Root
		open={validateOpen}
		onOpenChange={(o) => {
			validateOpen = o;
			if (!o) viderRefusDeValidation();
		}}
	>
		<Dialog.Content data-testid="invoice-validate-dialog">
			<Dialog.Header>
				<!-- ⚠️ Ce titre était un NŒUD DE TEXTE : ni fonction, ni littéral JS, donc hors de
				     portée de la garde `i18n-libelle-en-dur.test.ts` — corrigé à la main, et le
				     motif est écrit dans son préambule. La clé existait DÉJÀ, traduite dans les
				     quatre catalogues ; c'est le câblage qui manquait.
				     ⚠️ `data-testid` ci-dessus : `fiscal-years.spec.ts` ciblait ce dialogue PAR SON
				     NOM français. Un sélecteur figé sur un libellé traduit se casse à la première
				     locale, et la réparation la moins coûteuse — y réécrire la chaîne traduite —
				     remettrait le verrou en place sous couvert de correctif. -->
				<Dialog.Title>{i18nMsg('invoice-validate-confirm-title', 'Valider la facture')}</Dialog.Title>
			</Dialog.Header>
			<p class="text-sm">
				{i18nMsg(
					'invoice-validate-confirm-body',
					"Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). Elle recevra un numéro définitif et générera une écriture comptable. Continuer ?",
				)}
			</p>
			{#if brouillonDeLoyer !== null}
				<LeaseOtherInvoiceNotice remarque={remarqueDeLoyer} testid="invoice-validate-lease" />
			{/if}
			{#if validateError}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="invoice-validate-error"
				>
					{#if validateRefusalSegments}
						<!-- Story 86-4b (AC-8) : l'Administrateur, les noms du chemin liés. -->
						{#each validateRefusalSegments as m, j (j)}{#if m.href}<a
									href={m.href}
									class="underline font-medium"
									data-testid="invoice-validate-refusal-link">{m.texte}</a
								>{:else}{m.texte}{/if}{/each}
					{:else}
						{validateError}
					{/if}
				</div>
				<!-- Story 87-1b (AC-8, V1) : plan comptable et réglages, pour les seuls refus de
				     compte différé. -->
				<VatDeferredRefusalLinks code={validateErrorCode} />
			{/if}
			{#if vatStatusNotice}
				<!-- Story 87-8 (AC-5) : à confirmer ; le lien, pour l'Administrateur seul, les autres rôles lisent à qui demander. -->
				<div
					class="space-y-2 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm text-warning"
					role="alert"
					tabindex="-1"
					bind:this={vatStatusNoticeEl}
					data-testid="invoice-validate-vat-status"
				>
					<p>{vatStatusNotice}</p>
					{#if isAdmin}
						<a class="underline" href="/settings/vat" data-testid="invoice-validate-vat-settings">
							{i18nMsg('invoice-validate-vat-settings', 'Ouvrir Paramètres → TVA')}
						</a>
					{:else}
						<p data-testid="invoice-validate-vat-ask-admin">
							{i18nMsg(
								'invoices-vat-status-ask-admin',
								"Vous n'avez pas accès à ces réglages : demandez à votre administrateur.",
							)}
						</p>
					{/if}
				</div>
			{/if}
			<!-- Story 85-4b (AC-9, C-4b-8) — `VAT_CODE_REQUIRED` : les lignes sans code, avec le code
			     proposé ; la fiche est en lecture seule, l'édition les re-propose. -->
			{#if validateMissingCodes.length > 0}
				<ul class="list-disc pl-5 text-sm" data-testid="invoice-validate-missing-codes">
					{#each validateMissingCodes as m (m.position)}
						<li data-testid="invoice-validate-missing-code-{m.position}">
							{m.proposed
								? i18nMsg(
										'invoice-validate-missing-code-proposed',
										'Ligne { $line } — { $description } : code proposé { $code }',
										{ line: m.position, description: m.description, code: m.proposed },
									)
								: i18nMsg('invoice-validate-missing-code', 'Ligne { $line } — { $description } : aucun code proposé', {
										line: m.position,
										description: m.description,
									})}
						</li>
					{/each}
				</ul>
			{/if}
			{#if validateRefusedLine}
				<p class="text-sm" data-testid="invoice-validate-refused-line">
					{i18nMsg('invoice-validate-refused-line', 'Ligne { $line } — { $description }', {
						line: validateRefusedLine.line,
						description: validateRefusedLine.description,
					})}
				</p>
			{/if}
			<Dialog.Footer>
				<Button
					variant="outline"
					data-testid="invoice-validate-cancel"
					onclick={() => (validateOpen = false)}
				>
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
				{#if validateMissingCodes.length > 0 || validateRefusedLine}
					<Button
						variant="outline"
						onclick={() => goto(`/invoices/${id}/edit`)}
						data-testid="invoice-validate-edit"
					>
						{i18nMsg('invoice-validate-edit', 'Modifier la facture')}
					</Button>
				{/if}
				<Button
					onclick={confirmValidate}
					disabled={validateSubmitting}
					data-testid="invoice-validate-confirm"
				>
					{vatStatusNotice
						? i18nMsg('invoice-validate-anyway', 'Valider quand même')
						: i18nMsg('invoice-validate-button', 'Valider')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	{#if reassignOpen}
		<ProjectReassignDialog
			rows={[
				{
					id: invoice.id,
					label: i18nMsg('invoice-detail-project-label', 'Compte analytique'),
					currentProjectId: invoice.projectId ?? null,
				},
			]}
			{projects}
			submit={submitReassign}
			onDone={() => (reassignOpen = false)}
		/>
	{/if}

	<!-- Toujours monté (revue P1, lentille A) : conditionné à `amountDue`, qui
	     passait par `null` pendant un envoi d'e-mail (montants gardés depuis la
	     Story 118-7), il se démontait puis se rouvrait tout seul. Un reste inconnu désactive la confirmation. -->
	<WriteOffDialog
		open={writeOffOpen}
		onOpenChange={(o: boolean) => {
			// La fermeture pendant l'envoi est bloquée DANS le dialogue (Échap, clic
			// extérieur, croix — revue P1, B-H1). L'état du parent suit l'état réel,
			// sans garde : si une fermeture passait malgré tout, `writeOffOpen` faux
			// déclenche la notification du refus (revue P2).
			writeOffOpen = o;
			if (!o) writeOffError = '';
		}}
		invoiceDate={invoice.date}
		amountDue={invoice.amountDue}
		settings={invoiceSettings}
		saleForm={invoice.saleForm ?? null}
		saleHasActivityCode={invoice.saleHasActivityCode ?? null}
		saleVatIncluded={invoice.saleVatIncluded ?? null}
		submitting={writeOffSubmitting}
		errorMsg={writeOffError}
		onConfirm={handleWriteOffConfirm}
	/>

	<OriginalPdfDialog
		bind:this={originalPdfDialog}
		invoiceId={invoice.id}
		onReread={rereadAfterOriginalPdf}
		fallbackFocus={() => titleEl}
	/>

	<SendEmailDialog
		open={sendEmailOpen}
		onOpenChange={(o) => {
			// Review 20-3b2 P1 (BH/ECH HIGH) : la modale ne doit PAS se fermer
			// pendant l'envoi en vol, sinon le refus serait perdu. 118-7 : ce sont
			// les propriétés de `Dialog.Content`, posées par la modale selon
			// `submitting`, qui la retiennent. Cette garde n'est qu'une ceinture :
			// la bibliothèque a déjà fermé quand elle l'appelle.
			if (!o && sendEmailSubmitting) return;
			sendEmailOpen = o;
			if (!o) sendEmailError = '';
		}}
		preview={sendEmailPreview}
		submitting={sendEmailSubmitting}
		errorMsg={sendEmailError}
		onConfirm={handleSendEmailConfirm}
	/>

	<DunningPauseDialog
		open={pauseOpen}
		onOpenChange={(o) => {
			// Pendant l'envoi, c'est la modale qui se retient elle-même (120-3, #2276). Cette
			// garde n'est qu'une ceinture : la bibliothèque a déjà fermé quand elle l'appelle.
			if (!o && pauseSubmitting) return;
			pauseOpen = o;
			if (!o) pauseError = '';
		}}
		invoiceLabel={invoice.invoiceNumber ?? String(invoice.id)}
		submitting={pauseSubmitting}
		errorMsg={pauseError}
		onConfirm={confirmPause}
	/>

	<!-- ⛔ Story 24-3 (#372) : le dialogue « Dé-marquer payée » est SUPPRIMÉ —
	     il ne coûtait rien parce que le marquage n'écrivait rien. Revenir en
	     arrière est désormais une CONTRE-PASSATION : une écriture inverse, datée
	     du jour, qui laisse les deux visibles au grand livre (Story 25-3-a-1). -->
	<Dialog.Root
		open={cancelTarget !== null}
		onOpenChange={(o) => {
			if (!o) {
				cancelTarget = null;
				cancelError = '';
			}
		}}
	>
		<!-- Story 120-3 (#2276) : pendant l'envoi, rien ne ferme : le refus ne se lit qu'ici. -->
		<Dialog.Content
			escapeKeydownBehavior={cancelSending ? 'ignore' : 'close'}
			interactOutsideBehavior={cancelSending ? 'ignore' : 'close'}
			showCloseButton={!cancelSending}
		>
			<Dialog.Header>
				<Dialog.Title>
					{cancelIsWriteOff
						? i18nMsg('invoices-write-off-cancel-button', 'Annuler le solde')
						: i18nMsg('invoices-settlement-cancel-button', 'Annuler le règlement')}
				</Dialog.Title>
				<Dialog.Description>
					{cancelIsWriteOff && cancelWriteOffWithoutVat
						? i18nMsg(
								'invoices-write-off-no-vat-cancel-confirm',
								"Annuler ce solde ? Une écriture inverse, datée du solde, sera passée au grand livre dans son exercice, et le montant redeviendra dû. Les soldes de la période du solde changent, la TVA non : des frais bancaires ou un reste d'arrondi n'en corrigent pas. Si cette période est verrouillée, l'annulation sera refusée : un administrateur doit d'abord faire reculer le verrou.",
							)
						: cancelIsWriteOff
						? i18nMsg(
								'invoices-write-off-cancel-confirm',
								"Annuler ce solde ? Une écriture inverse, datée du solde, sera passée au grand livre dans son exercice, TVA comprise, et le montant redeviendra dû. Les totaux de la période du solde changent, TVA comprise : si elle a déjà été déclarée, faites d'abord verrouiller la période — l'annulation sera alors refusée, ce qui protège la déclaration.",
							)
						: i18nMsg(
								'invoices-settlement-cancel-confirm',
								"Annuler ce règlement ? Une écriture inverse, datée du règlement, sera passée au grand livre dans son exercice, et le montant redeviendra dû. Les soldes de la période du règlement changent, la TVA non : un règlement n'en porte pas. Si cette période est verrouillée, l'annulation sera refusée : un administrateur doit d'abord faire reculer le verrou.",
							)}
				</Dialog.Description>
			</Dialog.Header>
			{#if cancelError}
				<p class="text-sm text-destructive" role="alert" data-testid="invoice-settlement-cancel-error">
					{cancelError}
				</p>
			{/if}
			<Dialog.Footer>
				<!-- « Retour » et non « Annuler » : à côté d'« Annuler le règlement »,
				     le mot serait ambigu. -->
				<Button variant="outline" disabled={cancelSending} onclick={() => (cancelTarget = null)}>
					{i18nMsg('common-back', 'Retour')}
				</Button>
				<Button
					onclick={confirmCancelSettlement}
					disabled={cancelSubmitting}
					data-testid="invoice-settlement-cancel-confirm"
				>
					{cancelIsWriteOff
						? i18nMsg('invoices-write-off-cancel-button', 'Annuler le solde')
						: i18nMsg('invoices-settlement-cancel-button', 'Annuler le règlement')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	<Dialog.Root
		open={creditNoteOpen}
		onOpenChange={(o) => {
			creditNoteOpen = o;
			if (!o) creditNoteError = '';
		}}
	>
		<Dialog.Content>
			<Dialog.Header>
				<Dialog.Title>{i18nMsg('credit-notes-create-button', 'Créer un avoir')}</Dialog.Title>
			</Dialog.Header>
			{#if creditNoteBlockedBySettlement}
				<p class="text-sm" data-testid="invoice-credit-note-blocked">
					{i18nMsg(
						'credit-notes-blocked-settled-body',
						'Un avoir n’est pas possible : cette facture porte un règlement ou un solde. Annulez-les d’abord dans la liste « { $list } » de cette page ; si l’un d’eux ne peut pas s’annuler, la liste en donne le motif.',
						{ list: i18nMsg('invoices-settlements-title', 'Règlements') },
					)}
				</p>
			{:else}
				<p class="text-sm">
					{i18nMsg(
						'credit-notes-confirm-body',
						'Un avoir total sera créé et comptabilisé immédiatement : il passe l’écriture inverse de celle de cette facture (le solde du client revient à zéro) et la facture passe au statut « annulée ». Cette action est définitive. Continuer ?',
					)}
				</p>
				<!-- Story 85-5 (AC-11 a, C-5-15) : une phrase vraie dans tous les cas (le dialogue ne
				     connaît ni la forme de la vente ni le repli) ; aucun champ de plus (C-5-11). -->
				<p class="text-xs text-text-muted" data-testid="invoice-credit-note-vat-note">
					{i18nMsg(
						'credit-notes-confirm-vat-note',
						'L’avoir reprend la vente à l’identique, codes et taux compris, quand la facture est codée et que la date le permet ; sinon il s’écrit sans code, et Kesh le signale après l’émission quand c’est à vérifier.',
					)}
				</p>
				<!-- Story 86-4b (AC-1) : sous la phrase de 85-5, qui reste vraie ; vente en TDFN seulement. -->
				<VatMethodNotice status={statutDeLAvoir} kind="credit-note" />
				<!-- Story 87-1b (AC-6, site 4) : l'avoir, daté du jour, lu à sa date ; et sa vente
				     (décision C-0-21 : l'avoir d'une vente écrite en reçu la suit), au statut de la fiche. -->
				{#if creditNoteOpen}
					<!-- Jonction des Epics 86 et 87 : une seule lecture du statut à la date de l'avoir. -->
					<VatReceivedNotice
						piece="credit_note"
						status={statutRetenu(vatAvoir.statusState, vatAvoir.status, dateDeLAvoir)}
						saleStatus={statutDeLaFacture}
					/>
				{/if}
			{/if}
			{#if creditNoteError}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="invoice-credit-note-error"
				>
					{creditNoteError}
				</div>
				<!-- Story 87-1b (AC-8, V2) : un avoir naît validé ; ses refus de compte différé. -->
				<VatDeferredRefusalLinks code={creditNoteErrorCode} />
			{/if}
			<Dialog.Footer>
				<Button
					variant="outline"
					onclick={() => {
						creditNoteOpen = false;
						creditNoteError = '';
					}}
					data-testid="invoice-credit-note-close"
				>
					{creditNoteBlockedBySettlement
						? i18nMsg('common-back', 'Retour')
						: i18nMsg('common-cancel', 'Annuler')}
				</Button>
				{#if !creditNoteBlockedBySettlement}
					<Button
						variant="destructive"
						onclick={confirmCreateCreditNote}
						disabled={creditNoteSubmitting}
						data-testid="invoice-credit-note-confirm"
					>
						{i18nMsg('credit-notes-create-button', 'Créer un avoir')}
					</Button>
				{/if}
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>
{/if}
