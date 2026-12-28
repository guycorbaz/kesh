<script lang="ts">
	/**
	 * La fiche d'une facture fournisseur.
	 *
	 * Story v017-4b (#849, AC-22) — les actions suivent le cycle brouillon → validée →
	 * payée :
	 * - **brouillon** : *Modifier* (page d'édition), *Valider* (l'écriture d'achat est
	 *   passée), *Supprimer le brouillon* (Administrateur seul) ; ni *Payer* ni *Annuler
	 *   la facture* — rien n'est au journal ;
	 * - **validée** (`open`) : *Repasser en brouillon* (l'écriture d'achat est supprimée, la
	 *   facture redevient modifiable), plus *Payer* et *Annuler* comme avant ;
	 * - **payée**, **annulée** : Story v0172-annulees (#868, AC-12) — *Repasser en brouillon*
	 *   s'y affiche aussi. Annulée : une confirmation propre (achat et contre-passation
	 *   supprimés, deux trous, totaux de deux périodes). Payée : appel direct, sans boîte —
	 *   le serveur refuse au rang 1, avant toute écriture, et le refus dit quoi faire d'abord
	 *   (annuler le règlement, ou le rapprochement).
	 * Un lien « Voir l'écriture d'achat » s'affiche dès qu'il y en a une. Les refus de la
	 * validation et de la suppression s'affichent sous leur bouton par le message du
	 * serveur ; ceux du repassage en brouillon par `supplierInvoiceUnvalidateMessage`
	 * (AC-25 ; v0172-annulees, AC-8).
	 */
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import {
		cancelSupplierInvoice,
		cancelSupplierInvoiceSettlement,
		deleteSupplierInvoice,
		getSupplierInvoice,
		paySupplierInvoice,
		unvalidateSupplierInvoice,
		validateSupplierInvoice,
	} from '$lib/features/supplier-invoices/supplier-invoices.api';
	import { supplierSettlementCancelMessage } from '$lib/features/supplier-invoices/settlement-cancel';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { cancelRefusalMessage } from '$lib/shared/utils/settlement-cancel-blocked';
	import { supplierInvoiceCancelMessage } from '$lib/features/supplier-invoices/invoice-cancel';
	import {
		supplierInvoiceUnvalidateMessage,
		type SupplierInvoiceUnvalidateDetails,
	} from '$lib/features/supplier-invoices/supplier-invoice-unvalidate';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { supplierInvoiceStatusLabel } from '$lib/features/supplier-invoices/supplier-invoice-helpers';
	// Story v017-3b (#687, C-v017-3-27) — la fiche est la seule page aux décimales
	// exactes : TTC, prix unitaire et total de ligne, total du sélecteur de document.
	import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
	import SupplierInvoiceTotal from '$lib/features/supplier-invoices/SupplierInvoiceTotal.svelte';
	import type { SupplierInvoiceResponse } from '$lib/features/supplier-invoices/supplier-invoices.types';
	import { listBankAccounts } from '$lib/features/bank-accounts/bank-accounts.api';
	import { withoutProviders } from '$lib/features/bank-accounts/provider';
	import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
	import { bankAccountOptionLabel } from '$lib/features/bank-accounts/format';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import {
		withoutForeignCurrency,
		type AccountResponse,
	} from '$lib/features/accounts/accounts.types';
	import {
		accountIdsWithRole,
		bankAccountsNotLinkedTo,
		withoutAccountIds,
	} from '$lib/features/accounts/account-options';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import type { ApiError } from '$lib/shared/types/api';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifyInfo, notifyWarning, notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import {
		attachSourceDocument,
		detachSourceDocument,
		downloadSupplierInvoiceSourceDocument,
		fetchSupplierInvoiceSourceDocument,
	} from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.api';
	import DocumentPreview from '$lib/features/imported-supplier-invoices/DocumentPreview.svelte';
	import AttachDocumentPicker from '$lib/features/imported-supplier-invoices/AttachDocumentPicker.svelte';
	import { isStaleDocumentRefusal } from '$lib/features/imported-supplier-invoices/stale-refusal';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import {
		citedInvoiceLabel,
		duplicateRefusalText,
		readableAmount,
		readDuplicateRefusal,
		SUPPLIER_DUPLICATE_CODES,
		type DuplicateRefusal,
	} from '$lib/features/supplier-invoices/supplier-invoice-form';
	import SupplierInvoiceNotice from '$lib/features/supplier-invoices/SupplierInvoiceNotice.svelte';
	import AttestationDialog from '$lib/shared/components/AttestationDialog.svelte';
	import { supplierInvoiceShortLabel } from '$lib/features/supplier-invoices/supplier-invoice-label';
	// Story 85-7b (AC-11, AC-12, AC-14) — colonnes codées, avertissements retenus, refus de validation.
	import { untrack } from 'svelte';
	import { Amount } from '$lib/components/ui/amount';
	import { i18nLocale } from '$lib/shared/utils/i18n.svelte';
	import { VatEntry } from '$lib/features/journal-entries/vat-entry.svelte';
	import { parTdfn } from '$lib/features/vat-settings/tdfn-method';
	import { showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import { codesDAchat, libelleOption } from '$lib/features/vat-codes/vat-code-select';
	import VatCodeLabel from '$lib/features/vat-codes/VatCodeLabel.svelte';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import InvoiceWarnings from '$lib/features/invoices/InvoiceWarnings.svelte';
	import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';
	import { clePiece, prendre, retenir } from '$lib/features/invoices/invoice-warnings.svelte';
	import { formatVatNumber } from '$lib/features/contacts/contact-helpers';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	// Story 87-1b (AC-5, AC-6, AC-8) — la mention du mode reçu (site 5) et les liens de remède d'un
	// refus de compte différé (V3).
	import VatReceivedNotice from '$lib/features/vat-settings/VatReceivedNotice.svelte';
	import VatDeferredRefusalLinks from '$lib/features/vat-settings/VatDeferredRefusalLinks.svelte';
	import { statutRetenu } from '$lib/features/vat-settings/vat-received';
	import {
		estNonNul,
		groupesDesCodes,
		lireRefusDeValidation,
		totauxDeLaFiche,
		type RefusDeValidation,
	} from '$lib/features/supplier-invoices/supplier-invoice-detail-vat';

	const id = Number(page.params.id);

	let invoice = $state<SupplierInvoiceResponse | null>(null);

	// =========================================================================
	// Story 85-7b (AC-11) — la fiche codée : code de chaque ligne (`VatCodeLabel`), net, TVA, brut lus
	// au serveur ; colonne *Code* si une ligne porte un code ou par `showVatCodeField` ; codes et
	// statut lus à la date de la pièce par `VatEntry` (le même que les formulaires, réemployé).
	// =========================================================================
	const vat = new VatEntry(() => {});
	/** Story 87-1b (site 5) — le statut du `VatEntry`, seulement s'il est celui de la date de la pièce. */
	const statutDeLaPiece = $derived(statutRetenu(vat.statusState, vat.status, invoice?.invoiceDate));
	$effect(() => {
		const d = invoice?.invoiceDate ?? '';
		untrack(() => {
			if (estDateStockable(d)) {
				vat.loadStatus(d);
				vat.loadCodes(d);
			}
		});
	});
	/** Les codes qu'une facture fournisseur porte, à la date de la pièce. */
	const codesDeLaPiece = $derived(vat.codes.etat === 'loaded' ? codesDAchat(vat.codes.liste) : []);
	const carriesCode = $derived((invoice?.lines ?? []).some((l) => (l.vatCodeId ?? null) !== null));
	const showVatColumn = $derived(
		carriesCode ||
			(vat.codes.etat === 'loaded' &&
				showVatCodeField({
					carriesCode,
					hasActiveCode: vat.codes.liste.some((c) => c.active),
					registration: vat.registration,
				})),
	);
	const totauxFiche = $derived(totauxDeLaFiche(invoice?.lines ?? []));
	/**
	 * Story 86-4b (AC-7) — la date de la pièce est en TDFN ou au taux forfaitaire convenus : les
	 * parts déductible et non déductible et l'impôt sur les acquisitions (C-7b-13) sont masqués ; le
	 * brut se lit « Charge (brut) ». Statut gardé sur la date de la pièce (comme le `statusNow` du
	 * formulaire) : pendant une relecture, le statut d'une autre date ne compte pas.
	 */
	const enTdfn = $derived(
		parTdfn(vat.statusState === 'ok' && vat.status?.date === invoice?.invoiceDate ? vat.status : null),
	);
	/**
	 * Revue P2 L3 — le groupe de TVA d'un avertissement de l'écriture, nommé par ce que la fiche
	 * montre : les groupes numérotent les codes de la pièce dans l'ordre de leurs identifiants
	 * (85-7a, `docs/api-external.md`) → libellé du code (taux et chiffre à la date).
	 */
	const groupesDeLaPiece = $derived(groupesDesCodes(invoice?.lines ?? [], codesDeLaPiece, i18nLocale()));
	/** Les avertissements d'une écriture (enregistrement, validation), retenus par le geste (AC-12). */
	let warnings = $state<DocumentWarning[]>([]);
	/** Le refus de validation lu, que le dialogue montre (AC-14). */
	let validateRefusal = $state<RefusDeValidation | null>(null);

	/** La description de la ligne de position `position` (1-based), « — » inconnue. */
	function descriptionDeLaLigne(position: number): string {
		const l = invoice?.lines.find((x) => x.position === position - 1) ?? invoice?.lines[position - 1];
		return l?.description ?? '—';
	}

	/** Le libellé du code proposé, `null` sans code ; « #id » hors de la liste. */
	function libelleDuCodePropose(codeId: number | null): string | null {
		if (codeId === null) return null;
		const c = codesDeLaPiece.find((x) => x.id === codeId);
		return c ? libelleOption(c, i18nLocale()) : `#${codeId}`;
	}

	/** Un taux lu du serveur, à la forme de la locale ; illisible : tel quel. */
	function tauxAffiche(v: string): string {
		try {
			return libelleTaux(v, i18nLocale());
		} catch {
			return v;
		}
	}
	let loading = $state(true);
	let errorMsg = $state('');

	let bankAccounts = $state<BankAccountSummary[]>([]);
	let accounts = $state<AccountResponse[]>([]);
	/** #1649 — tous les comptes, archivés compris : les libellés des comptes de charge des lignes. */
	let tousLesComptes = $state<AccountResponse[]>([]);

	/** « numéro — nom » du compte d'une ligne ; `#id` s'il n'est pas trouvé. */
	function libelleDuCompte(accountId: number): string {
		const a = tousLesComptes.find((x) => x.id === accountId);
		return a ? `${a.number} — ${a.name}` : `#${accountId}`;
	}
	/** Story 15-6b : tous les comptes bancaires liés ont été écartés (liés au compte créanciers). */
	let noEligibleBankAccount = $state(false);
	let projects = $state<ProjectResponse[]>([]);

	/** Libellé du projet analytique affecté (Story 19-3), ou `null`. */
	const projectLabel = $derived.by(() => {
		const pid = invoice?.projectId;
		if (pid == null) return null;
		const p = projects.find((x) => x.id === pid);
		return p ? `${p.code} — ${p.name}` : `#${pid}`;
	});

	// Formulaire de règlement binaire.
	let settlementType = $state<'bank_transfer' | 'internal_account'>('bank_transfer');
	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
	let paymentDate = $state(todayLocal());
	let payBankAccountId = $state<number | null>(null);
	let payAccountId = $state<number | null>(null);
	let paying = $state(false);
	let payError = $state('');

	// Story 25-3-a-2 (#414) — annuler le règlement.
	let canManage = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);
	let cancellingSettlement = $state(false);
	// ⛔ Le refus s'affiche ICI, jamais dans `errorMsg` : celui-ci remplace toute
	// la fiche.
	let settlementCancelError = $state('');

	// Story 25-3-c (#454) — annuler la facture, même payée. ⛔ Même règle : le
	// refus s'affiche localement, jamais dans `errorMsg`.
	let cancelling = $state(false);
	let cancelError = $state('');

	// Story v017-4b (#849, AC-22) — valider, repasser en brouillon, supprimer le brouillon.
	// Chaque geste a sa confirmation (dialogue ; sauf repasser une payée en brouillon,
	// v0172-annulees) et son refus, affiché sous son bouton, jamais
	// dans `errorMsg`.
	const isAdmin = $derived(authState.currentUser?.role === 'Admin');
	let validateOpen = $state(false);
	let validating = $state(false);
	let validateError = $state('');
	/** Story 87-1b (AC-8, V3) — le code du refus rendu sous le bouton, effacé avec le message. */
	let validateErrorCode = $state<string | null>(null);
	let unvalidateOpen = $state(false);
	let unvalidating = $state(false);
	let unvalidateError = $state('');
	/**
	 * Story 48-12b (table B, F4) — le refus de doublon du repassage en brouillon d'une
	 * annulée, avec la version refusée. Effacé par UNE fonction (`clearDuplicateRefusal`),
	 * appelée par `clearRefusals` et aux sites du relevé D (joindre, détacher, relire) ;
	 * n'est affiché que sur la facture annulée, à la version du refus (filet dérivé).
	 */
	let duplicateRefusal = $state<{ refusal: DuplicateRefusal; version: number } | null>(null);
	let deleteOpen = $state(false);
	let deleting = $state(false);
	let deleteError = $state('');

	// Story 30-2c (AC18, AC20, AC24) — le document de la facture : aperçu, sélecteur
	// pour en joindre un, détachement. ⛔ Le refus du détachement s'affiche ici,
	// jamais dans `errorMsg`.
	let showPreview = $state(false);
	let showPicker = $state(false);
	let detaching = $state(false);
	let detachError = $state('');
	/** Lecture STABLE du document pour l'aperçu (une closure par rendu relirait). */
	const loadSourceDocument = () => fetchSupplierInvoiceSourceDocument(id);

	/**
	 * Story 34-8 (#938, AC-8, C-e343-12) — l'issue du dernier geste de la fiche :
	 * - `known` : connue (succès, ou refus affiché sous son bouton) ;
	 * - `verify` : la réponse s'est perdue (`isSettlementOutcomeUnknown`), la facture a
	 *   été relue ; l'encadré dit de la vérifier avant de réessayer ;
	 * - `reread-failed` : la réponse s'est perdue et la relecture a échoué ; l'encadré
	 *   dit de recharger la page. L'écran n'affirme jamais une relecture qui n'a pas eu
	 *   lieu (le défaut que la revue P1 de la 33-6 a corrigé côté client) ;
	 * - `refused-reread-failed` (revue P3, B-3 = E-2) : le serveur a **refusé** le geste —
	 *   l'issue est connue —, mais la relecture qui suivait ce refus d'écran périmé a échoué ;
	 *   l'encadré dit seulement que la facture n'a pas pu être relue, et de recharger ;
	 * - `changed` (#1019) : un refus de *Payer*, d'*Annuler le règlement* ou d'*Annuler* a
	 *   été effacé parce que la facture relue a changé de statut ; l'encadré le dit.
	 *
	 * Pas d'état bloquant (contrairement au règlement client) : chacun des sept gestes
	 * est gardé par le statut, la version ou l'état du document (joindre, détacher), si
	 * bien qu'un second envoi est refusé sans rien écrire deux fois — et ce refus relit la
	 * facture (`reloadAfterStaleRefusal`, `isStaleDocumentRefusal`). L'encadré disparaît
	 * au geste suivant (`clearCycleErrors`) ou à une relecture réussie lancée par la page.
	 */
	type Issue = 'verify' | 'reread-failed' | 'refused-reread-failed' | 'changed';
	let cycleOutcome = $state<'known' | Issue>('known');

	/** Le texte de l'encadré (AC-8, deux avis selon la relecture ; revue P3, un troisième). */
	function unknownOutcomeText(kind: Issue): string {
		if (kind === 'changed') {
			return i18nMsg(
				'supplier-invoices-changed-meanwhile',
				'La facture a été modifiée entre-temps : voici son état actuel.',
			);
		}
		if (kind === 'verify') {
			return i18nMsg(
				'supplier-invoices-unknown-outcome',
				'L’issue n’est pas connue : la facture a été relue, vérifiez-la avant de réessayer.',
			);
		}
		if (kind === 'reread-failed') {
			return i18nMsg(
				'supplier-invoices-unknown-outcome-reread-failed',
				'L’issue n’est pas connue, et la facture n’a pas pu être relue : rechargez la page avant de réessayer.',
			);
		}
		return i18nMsg(
			'supplier-invoices-reread-failed',
			'La facture n’a pas pu être relue : rechargez la page avant de réessayer.',
		);
	}

	/**
	 * Story 34-8 (AC-8) — après un échec dont l'issue n'est pas connue (réponse perdue,
	 * 5xx, erreur hors `ApiError` : le serveur a pu écrire), relit la facture et pose
	 * l'avis. Rend `true` si c'était le cas : l'appelant n'affiche alors pas son propre
	 * message, qui dirait un échec. Un 4xx, refus certain, rend `false`.
	 */
	async function rereadAfterUnknownOutcome(err: unknown): Promise<boolean> {
		if (!isSettlementOutcomeUnknown(err)) return false;
		const relecture = await reloadAfterRefusal();
		if (relecture === 'echec') cycleOutcome = 'reread-failed';
		else annoncerRelue(relecture);
		return true;
	}

	/**
	 * #1018 — pose « la facture a été relue ». Une relecture dépassée n'a rien écrit : l'écran
	 * montre une réponse plus récente, et l'issue inconnue ne passe pas sans un mot — mais un
	 * encadré « rechargez » déjà posé reste.
	 */
	function annoncerRelue(relecture: 'lue' | 'depassee') {
		const rechargez =
			cycleOutcome === 'reread-failed' || cycleOutcome === 'refused-reread-failed';
		if (relecture === 'lue' || !rechargez) cycleOutcome = 'verify';
	}

	/**
	 * Story 30-2c (AC25) — `paidAt` est un horodatage naïf (« 2026-06-20T00:00:00 ») :
	 * la fiche n'en montre que la date, au format suisse. Sans date, la phrase sans date
	 * (deux clés : une seule à variable rendrait « Facture réglée le . »).
	 */
	function paidInfo(paidAt: string | null): string {
		if (!paidAt) return i18nMsg('supplier-invoices-paid-info', 'Facture réglée.');
		return i18nMsg('supplier-invoices-paid-info-on', 'Facture réglée le { $date }.', {
			date: formatSwissDate(paidAt.slice(0, 10)),
		});
	}

	async function load() {
		invoice = await getSupplierInvoice(id);
	}

	/**
	 * #1018 — chaque geste et chaque relecture prennent un rang à leur DÉPART. Une réponse n'est
	 * jetée que si une réponse de rang supérieur a déjà été APPLIQUÉE ; un échec n'applique rien et
	 * ne périme donc rien. Non réactifs : ils ne servent qu'à trier les réponses.
	 */
	let dernierParti = 0;
	let dernierApplique = 0;

	function partir(): number {
		return ++dernierParti;
	}

	/** La facture telle qu'un geste vient de l'écrire, au rang pris à son départ. */
	function poserFacture(rang: number, f: SupplierInvoiceResponse) {
		if (rang < dernierApplique) return;
		dernierApplique = rang;
		invoice = f;
	}

	onMount(async () => {
		// Story 85-7b (AC-12) : les avertissements que le formulaire a retenus pour cette facture (une
		// fois ; un rechargement de la page les efface, limite de 85-4b).
		warnings = prendre(clePiece('supplier-invoice', id));
		try {
			const [, banks, accts, projs] = await Promise.all([
				load(),
				listBankAccounts(),
				fetchAccounts(true), // #1649 : archivés compris, pour les libellés des lignes
				listProjects(true), // inclut les archivés pour résoudre le nom d'un projet tagué puis archivé
			]);
			// Story 15-6b (#474, AC8) — le compte créanciers n'est jamais une
			// contrepartie : `D 2000 / C 2000` s'équilibre et la facture passerait
			// « payée » sans paiement. Les ids se calculent sur la liste REÇUE,
			// avant le filtre `active && postable` ; la garde serveur reste
			// l'autorité.
			// #1649 : le menu du règlement écarte d'abord les archivés — la liste d'avant.
			tousLesComptes = accts;
			const actifs = accts.filter((a) => a.active);
			const payableIds = accountIdsWithRole(actifs, 'Payable');
			// Story 38-11d (AC-1) — ni un compte de prestataire (PayPal) : le serveur refuse ce
			// paiement (409 BANK_ACCOUNT_IS_PROVIDER, 38-11b AC-3 a).
			const linked = withoutProviders(banks).filter((b) => b.journalAccountId !== null);
			bankAccounts = bankAccountsNotLinkedTo(linked, payableIds);
			// Le message ne vaut que si le filtre a ÉCARTÉ un compte : une société
			// sans compte bancaire lié garde son comportement.
			noEligibleBankAccount = bankAccounts.length === 0 && linked.length > bankAccounts.length;
			// Story 37-3b (AC-4) : ni compte en devise (le règlement passe en CHF).
			accounts = withoutAccountIds(
				withoutForeignCurrency(actifs).filter((a) => a.postable), // 14-3b : compte posté
				payableIds,
			);
			projects = projs;
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
	});

	async function pay() {
		// Revue P2 (B2-2 = A2-2 = E2-1) : un geste qui change le statut périme les refus du
		// cycle, rendus hors des blocs de statut — dès le clic, contrôle des champs compris.
		clearRefusals();
		if (settlementType === 'bank_transfer' && !payBankAccountId) {
			payError = i18nMsg('supplier-invoices-pay-err-bank', 'Sélectionnez un compte bancaire.');
			return;
		}
		if (settlementType === 'internal_account' && !payAccountId) {
			payError = i18nMsg('supplier-invoices-pay-err-account', 'Sélectionnez un compte.');
			return;
		}
		// Revue P3 de la 34-8 (B-2) : l'encadré d'issue, lui, après les contrôles des champs —
		// un champ manquant ne l'efface pas sans qu'aucun envoi ait eu lieu.
		cycleOutcome = 'known';
		paying = true;
		try {
			const rang = partir();
			poserFacture(
				rang,
				await paySupplierInvoice(id, {
					settlementType,
					bankAccountId:
						settlementType === 'bank_transfer' ? (payBankAccountId ?? undefined) : undefined,
					accountId:
						settlementType === 'internal_account' ? (payAccountId ?? undefined) : undefined,
					paymentDate,
				}),
			);
		} catch (err) {
			// Story 34-8 (AC-8) : une réponse perdue n'est plus muette — relecture et avis.
			// Ce qui reste est une `ApiError` : `isSettlementOutcomeUnknown` rend vrai pour
			// toute autre erreur (revue P1 de la 34-8, B-2 : le repli était inatteignable).
			if (await rereadAfterUnknownOutcome(err)) return;
			if (isApiError(err)) payError = err.message;
			// Revue P2 de la 34-8 (E-1) : un refus qui dit l'écran périmé — la facture payée
			// par un envoi précédent dont la réponse s'était perdue — relit la facture.
			await reloadAfterStaleRefusal(err);
		} finally {
			paying = false;
		}
	}

	/** Le texte de base de la confirmation de l'annulation du règlement (Story 25-3-a-2). */
	function settlementCancelBaseText(): string {
		return i18nMsg(
			'supplier-invoices-settlement-cancel-confirm',
			"Annuler ce règlement ? Une écriture inverse, datée du paiement, sera passée au grand livre dans son exercice, et la facture redeviendra validée, à payer. Les soldes de la période du paiement changent, la TVA non : un paiement n'en porte pas. Si cette période est verrouillée, l'annulation sera refusée : un administrateur doit d'abord faire reculer le verrou.",
		);
	}

	/**
	 * Story 89-1 (#1913, M-10) — la consigne de lot : la facture reste retenue par le lot
	 * confirmé jusqu'à sa libération par un administrateur.
	 */
	function settlementCancelBatchWarning(batchId: number): string {
		return i18nMsg(
			'supplier-invoices-settlement-cancel-batch-warning',
			'Cette facture est retenue par le lot de paiement n° { $batch } ; elle ne pourra entrer dans un nouveau lot qu’après sa libération par un administrateur. Si la banque a exécuté le paiement de cette facture, elle a déjà été payée : n’annulez pas son règlement.',
			{ batch: batchId },
		);
	}

	/** Story 89-1 (M-10) — le dialogue à case de l'annulation du règlement d'une facture retenue. */
	let heldSettlementCancelOpen = $state(false);

	/**
	 * Annule le règlement (Story 25-3-a-2). La confirmation dit ce qui va s'écrire.
	 *
	 * Story 89-1 (#1913, M-10) — **dans le champ** (facture `paid` **et**
	 * `heldByConfirmedBatchId` non nul : une ligne non libérée d'un lot confirmé la retient),
	 * le `confirm(message)` cède la place au dialogue à case : le texte de base, la consigne de
	 * lot, puis la case obligatoire « J'ai vérifié dans mon e-banking… », pour tout rôle qui voit
	 * le bouton. Hors du champ, le geste d'aujourd'hui, sans consigne de lot.
	 */
	async function cancelSettlement() {
		if (!invoice) return;
		settlementCancelError = '';
		if (invoice.status === 'paid' && invoice.heldByConfirmedBatchId !== null) {
			heldSettlementCancelOpen = true;
			return;
		}
		if (!confirm(settlementCancelBaseText())) return;
		await doCancelSettlement();
	}

	/** Le geste lui-même, une fois confirmé (par `confirm` ou par le dialogue à case). */
	async function doCancelSettlement() {
		heldSettlementCancelOpen = false;
		clearCycleErrors(); // revue P2 (B2-2 = A2-2 = E2-1)
		cancellingSettlement = true;
		try {
			const rang = partir();
			const res = await cancelSupplierInvoiceSettlement(id);
			poserFacture(rang, res.invoice);
			// Story 87-6c (AC-5) : les avertissements de l'annulation (le différé remis après la transition,
			// un par côté), au bandeau de la fiche jusqu'au geste suivant — patron de la fiche client.
			retenir(clePiece('supplier-invoice', id), res.warnings ?? []);
			warnings = prendre(clePiece('supplier-invoice', id));
			notifySuccess(
				i18nMsg(
					'supplier-invoices-settlement-cancelled',
					"Règlement annulé : l'écriture inverse a été passée et la facture est de nouveau validée, à payer.",
				),
			);
		} catch (err) {
			// Story 34-8 (AC-8) ; ce qui reste est une `ApiError` (revue P2, B-2 = A-2).
			if (await rereadAfterUnknownOutcome(err)) return;
			// Revue P1 de la 63-1 (L4) : un verrou posé entre la lecture et le clic se dit comme la fiche.
			if (isApiError(err))
				settlementCancelError = cancelRefusalMessage(err, (through) =>
					supplierSettlementCancelMessage('PERIOD_LOCKED', through),
				);
			await reloadAfterStaleRefusal(err); // revue P2 (E-1)
		} finally {
			cancellingSettlement = false;
		}
	}

	/**
	 * Annule la facture (Story 25-3-c), validée ou payée. La confirmation dit
	 * ce qui va s'écrire ; payée, elle dit que le règlement reste au grand
	 * livre, détaché — un paiement sans facture.
	 */
	async function cancel() {
		if (!invoice) return;
		cancelError = '';
		let message = i18nMsg(
			'supplier-invoices-cancel-confirm',
			"Annuler cette facture ? Une écriture inverse de l'achat, datée comme lui, sera passée au grand livre dans son exercice. Les totaux de la période de l'achat changent, TVA comprise : si elle a déjà été déclarée, faites d'abord verrouiller la période — l'annulation sera alors refusée, ce qui protège la déclaration.",
		);
		if (invoice.status === 'paid') {
			message +=
				'\n\n' +
				i18nMsg(
					'supplier-invoices-cancel-confirm-paid',
					"Elle est payée : son règlement reste au grand livre, détaché de la facture — un paiement sans facture, à rattacher. Si c'est le paiement lui-même qui est erroné, annulez plutôt le règlement d'abord.",
				);
		}
		if (!confirm(message)) return;
		clearCycleErrors(); // revue P2 (B2-2 = A2-2 = E2-1)
		cancelling = true;
		try {
			const rang = partir();
			poserFacture(rang, await cancelSupplierInvoice(id));
			notifySuccess(
				i18nMsg(
					'supplier-invoices-cancelled',
					"Facture annulée : l'écriture inverse de l'achat a été passée au grand livre.",
				),
			);
		} catch (err) {
			// Story 34-8 (AC-8) ; ce qui reste est une `ApiError` (revue P2, B-2 = A-2).
			if (await rereadAfterUnknownOutcome(err)) return;
			if (isApiError(err))
				cancelError = cancelRefusalMessage(err, (through) =>
					supplierInvoiceCancelMessage('PERIOD_LOCKED', through),
				);
			await reloadAfterStaleRefusal(err); // revue P2 (E-1)
		} finally {
			cancelling = false;
		}
	}

	/** Un refus qui dit l'écran périmé : la facture a changé depuis sa lecture. */
	function isStaleState(err: unknown): boolean {
		// Revue P1 (B-3, E-3) : `SUPPLIER_INVOICE_PAID` (dévalider une facture payée
		// entre-temps) et `SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST` (supprimer un
		// « brouillon » validé entre-temps) disent eux aussi l'écran périmé. Story
		// v0172-annulees (AC-12) : les deux refus neufs relisent la facture comme
		// `SUPPLIER_INVOICE_PAID`. Revue P2 de la 34-8 (E-1) : les refus de statut des deux
		// annulations — règlement d'une facture qui n'est plus payée, facture déjà annulée ou
		// repassée en brouillon — disent eux aussi l'écran périmé.
		return (
			isApiError(err) &&
			(err.code === 'ILLEGAL_STATE_TRANSITION' ||
				err.code === 'OPTIMISTIC_LOCK_CONFLICT' ||
				err.code === 'SUPPLIER_INVOICE_PAID' ||
				err.code === 'SUPPLIER_INVOICE_PAID_RECONCILED' ||
				err.code === 'SUPPLIER_INVOICE_DETACHED_PAYMENT' ||
				err.code === 'SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST' ||
				err.code === 'SUPPLIER_INVOICE_NOT_PAID' ||
				err.code === 'SUPPLIER_INVOICE_CANCELLED' ||
				err.code === 'SUPPLIER_INVOICE_DRAFT' ||
				// Revue P1 de la 63-1 (L3) : le verrou posé entre la lecture et le clic — la relecture
				// remplace le bouton par le motif de la fiche.
				err.code === 'PERIOD_LOCKED')
		);
	}

	/**
	 * Revue P2 de la 34-8 (E-1, C-e348-7) — relit la facture après un refus qui dit l'écran
	 * périmé. C'est le second clic après une réponse perdue puis une relecture en échec : le
	 * geste est écrit, le serveur refuse le second envoi, et l'écran montrait encore l'état
	 * d'avant. Si cette relecture échoue aussi, l'encadré le dit : l'écran n'affiche pas un
	 * refus sur une facture qu'il n'a pas pu relire sans le dire. Revue P3 (B-3 = E-2) : avec
	 * son propre texte (`refused-reread-failed`), le refus étant, lui, connu.
	 */
	async function reloadAfterStaleRefusal(err: unknown) {
		if (!isStaleState(err)) return;
		if ((await reloadAfterRefusal()) === 'echec') cycleOutcome = 'refused-reread-failed';
	}

	/**
	 * Revue P3 de la 34-8 (A-1 = B-1 = E-1) — vide les refus de paiement et d'annulation, rendus
	 * **dans** les blocs de statut. Une relecture peut changer le statut sans geste de
	 * l'utilisateur : un refus resté en mémoire sous un bloc masqué reparaîtrait, faux, quand
	 * un geste suivant rouvre ce bloc. Appelée par `clearCycleErrors` et par toute relecture
	 * réussie (`reloadAfterRefusal`).
	 */
	function clearBlockErrors() {
		payError = '';
		settlementCancelError = '';
		cancelError = '';
	}

	/**
	 * Efface les refus des gestes du cycle (revue P1, B-2) : au début de **tout geste qui
	 * change le statut** — valider, repasser en brouillon, supprimer, et (revue P2, B2-2 = A2-2 = E2-1)
	 * annuler le règlement, annuler la facture —, après sa confirmation (revue P3 de la 34-8,
	 * B-2). *Payer* n'y passe pas : il vide les refus dès le clic (`clearRefusals`) et
	 * l'encadré après le contrôle de ses champs (revue P4 ciblée, C-3). Les refus du cycle
	 * sont rendus hors des blocs de statut ; ceux du paiement et des annulations, dedans, sont
	 * vidés aussi (`clearBlockErrors`, revue P3 de la 34-8). Story 34-8 (AC-8) : l'encadré
	 * d'issue inconnue part avec eux.
	 */
	function clearCycleErrors() {
		clearRefusals();
		cycleOutcome = 'known';
	}

	/** Les refus seuls, sans l'encadré d'issue (revue P3 de la 34-8, B-2 : `pay()`). */
	function clearRefusals() {
		validateError = '';
		validateErrorCode = null;
		unvalidateError = '';
		clearDuplicateRefusal();
		deleteError = '';
		clearBlockErrors();
	}

	/**
	 * Revue P1 (E-2 = A-1, limite L4), reprise en revue P2 (B2-1 = A2-1) — le lot confirmé le
	 * plus récent qui contient la facture : un fait HISTORIQUE, jamais « payée par ce lot »
	 * (`payment_batches::last_confirmed_batch_for_invoice`). Le fait se dit à tous les rôles ;
	 * sans date de confirmation, la phrase sans date (B2-3).
	 */
	function confirmedBatchFact(batch: { id: number; confirmedAt: string | null }): string {
		if (!batch.confirmedAt) {
			return i18nMsg(
				'supplier-invoices-unvalidate-batch-warning-undated',
				'Cette facture figure dans le lot de paiement confirmé n° { $batch }.',
				{ batch: batch.id },
			);
		}
		return i18nMsg(
			'supplier-invoices-unvalidate-batch-warning',
			'Cette facture figure dans le lot de paiement n° { $batch }, confirmé le { $date }.',
			{ batch: batch.id, date: formatSwissDate(batch.confirmedAt) },
		);
	}

	/** La consigne, pour les seuls rôles qui peuvent repasser en brouillon (revue P2, B2-5). */
	function confirmedBatchAction(): string {
		return i18nMsg(
			'supplier-invoices-unvalidate-batch-warning-action',
			'Si la banque a exécuté le paiement de cette facture, elle a déjà été payée : vérifiez le relevé avant de changer son montant.',
		);
	}

	/**
	 * Valide le brouillon (Story v017-4b, AC-22) : l'écriture d'achat est passée. La
	 * réponse est la facture telle que la validation l'a écrite ; un refus s'affiche sous le
	 * bouton, par le message du
	 * serveur (patron de la fiche client) ; un refus d'écran périmé relit la facture.
	 */
	async function confirmValidate() {
		if (!invoice || validating) return;
		validating = true;
		clearCycleErrors();
		validateRefusal = null;
		const rang = partir();
		try {
			const validee = await validateSupplierInvoice(invoice.id, invoice.version);
			// Story 85-7b (AC-12) : les avertissements de la validation, retenus puis pris pour le
			// bandeau (un `GET` ne les rend pas).
			retenir(clePiece('supplier-invoice', validee.id), validee.warnings as DocumentWarning[] | undefined);
			poserFacture(rang, validee);
			warnings = prendre(clePiece('supplier-invoice', validee.id));
			validateOpen = false;
			notifySuccess(
				i18nMsg(
					'supplier-invoices-validated',
					"Facture validée : l'écriture d'achat a été passée au journal.",
				),
			);
		} catch (err) {
			// Story 85-7b (AC-14) : un refus dont l'écran lit les détails (`VAT_CODE_REQUIRED`, taux à
			// la date, ligne nommée) laisse le dialogue ouvert et s'y montre ; tout autre refus le
			// ferme, message au bandeau ; issue inconnue et version périmée : traitement d'avant.
			const refus = lireRefusDeValidation(err, invoice.lines);
			if (refus?.keepOpen && !isSettlementOutcomeUnknown(err)) {
				validateRefusal = refus;
				return;
			}
			validateOpen = false;
			// Story 34-8 (AC-8) ; ce qui reste est une `ApiError` (revue P2, B-2 = A-2).
			if (await rereadAfterUnknownOutcome(err)) return;
			if (isApiError(err)) {
				validateError = err.message;
				validateErrorCode = err.code;
			}
			await reloadAfterStaleRefusal(err); // revue P2 (E-1)
		} finally {
			validating = false;
		}
	}

	/**
	 * Le clic sur *Repasser en brouillon* (Story v0172-annulees, AC-12, C-v0172a-21) :
	 * validée ou annulée, la confirmation s'ouvre ; **payée**, l'appel part directement,
	 * sans boîte — aucune suppression ne peut suivre (le serveur refuse le statut `paid` au
	 * rang 1 ; une facture redevenue validée ailleurs a changé de version et rend
	 * `OPTIMISTIC_LOCK_CONFLICT`), et le refus dit quoi faire d'abord.
	 */
	function requestUnvalidate() {
		if (invoice?.status === 'paid') {
			void confirmUnvalidate();
		} else {
			unvalidateOpen = true;
		}
	}

	/**
	 * Story 48-12b (table B, relevé D) — **la seule** fonction qui efface l'avis F4 :
	 * appelée par `clearRefusals` (D1, D2, D11), au début de `attach` (D4), après la
	 * confirmation de `detach` (D5) et à toute réaffectation de `invoice` par
	 * `reloadAfterRefusal` (D6).
	 */
	function clearDuplicateRefusal() {
		duplicateRefusal = null;
	}

	/** L'avis F4 ne s'affiche que sur la facture annulée, à la version refusée (filet). */
	const shownDuplicateRefusal = $derived(
		duplicateRefusal !== null &&
			invoice?.status === 'cancelled' &&
			invoice.version === duplicateRefusal.version
			? duplicateRefusal.refusal
			: null,
	);

	/**
	 * Repasse la facture en brouillon (Story v017-4b, AC-22 ; v0172-annulees, AC-12) : son
	 * écriture d'achat — et, annulée, sa contre-passation — est supprimée, elle redevient un
	 * brouillon modifiable. Un refus dit son motif et nomme l'objet à défaire
	 * (`supplierInvoiceUnvalidateMessage`, AC-25, AC-8), à partir de `details`.
	 */
	async function confirmUnvalidate(confirmNotDuplicate?: boolean) {
		if (!invoice || unvalidating) return;
		unvalidating = true;
		clearCycleErrors();
		const wasCancelled = invoice.status === 'cancelled';
		const version = invoice.version;
		try {
			// Story 48-12b (règle du drapeau, V4-1, V5-1) — testé par `=== true`, jamais par
			// sa vérité ; sans drapeau, l'appel ne porte PAS de troisième argument.
			const rang = partir();
			poserFacture(
				rang,
				confirmNotDuplicate === true
					? await unvalidateSupplierInvoice(invoice.id, version, true)
					: await unvalidateSupplierInvoice(invoice.id, version),
			);
			unvalidateOpen = false;
			notifySuccess(
				wasCancelled
					? i18nMsg(
							'supplier-invoices-unvalidated-cancelled',
							"Facture repassée en brouillon : son écriture d'achat et sa contre-passation ont été supprimées.",
						)
					: i18nMsg(
							'supplier-invoices-unvalidated',
							"Facture repassée en brouillon : son écriture d'achat a été supprimée.",
						),
			);
		} catch (err) {
			unvalidateOpen = false;
			// Story 34-8 (AC-8) ; ce qui reste est une `ApiError` (revue P2, B-2 = A-2).
			if (await rereadAfterUnknownOutcome(err)) return;
			// Story 48-12b (table B, F4, F6) — les deux codes de doublon sont interceptés
			// AVANT `supplierInvoiceUnvalidateMessage` (sa liste compte treize codes depuis la Story 88-1b) : lisibles,
			// l'avis F4 ; sans `details` lisibles, le message du serveur (F6).
			const dup = readDuplicateRefusal(err);
			if (dup !== null) {
				duplicateRefusal = { refusal: dup, version };
			} else if (
				isApiError(err) &&
				((SUPPLIER_DUPLICATE_CODES as readonly string[]).includes(err.code) ||
					// Story 84-2 (AC-10) — un décompte de TVA déposé : le message du
					// serveur nomme le décompte et sa période.
					err.code === 'VAT_RETURN_FROZEN' ||
					err.code === 'VAT_PERIOD_FILED')
			) {
				unvalidateError = err.message;
			} else if (isApiError(err)) {
				// `details` : le lot, la transaction, l'écriture de paiement (AC-8) ; ou,
				// revue P1 (E-4), le nom de l'exercice postérieur clos.
				unvalidateError = supplierInvoiceUnvalidateMessage(
					err.code,
					(err.details as SupplierInvoiceUnvalidateDetails | undefined) ?? null,
				);
			}
			await reloadAfterStaleRefusal(err); // revue P2 (E-1)
		} finally {
			unvalidating = false;
		}
	}

	/**
	 * Supprime le brouillon (Administrateur ; Story v017-4b, AC-22), puis revient à la
	 * liste. Son document éventuel redevient « à traiter » (serveur).
	 */
	async function confirmDelete() {
		if (!invoice || deleting) return;
		deleting = true;
		clearCycleErrors();
		try {
			await deleteSupplierInvoice(invoice.id);
			deleteOpen = false;
			notifySuccess(i18nMsg('supplier-invoices-deleted', 'Brouillon supprimé.'));
			await goto('/supplier-invoices');
		} catch (err) {
			deleteOpen = false;
			deleteError = isApiError(err) ? err.message : i18nMsg('common-error', 'Erreur inattendue');
			if (isStaleState(err)) await reloadAfterRefusal();
		} finally {
			deleting = false;
		}
	}

	/** Le résultat d'une relecture (#1018). */
	type Relecture = 'lue' | 'depassee' | 'echec';

	/**
	 * Relit la facture après un refus qui dit l'écran périmé (revue P1, B2 = E5) ;
	 * un échec de cette relecture laisse l'écran tel quel — le refus, lui, est
	 * affiché.
	 *
	 * Story 34-8 (AC-8, validation P1, 34-8-F2) : rend `'lue'` si la relecture a
	 * réussi, `'echec'` sinon — l'avis d'issue inconnue en dépend. Une relecture
	 * réussie retire l'encadré d'une issue inconnue précédente : la fiche montre
	 * désormais l'état écrit.
	 *
	 * #1018 : `'depassee'` si une réponse partie après elle a déjà été appliquée — que la
	 * sienne arrive ou échoue, elle n'écrit alors rien.
	 */
	async function reloadAfterRefusal(): Promise<Relecture> {
		const rang = partir();
		try {
			// Revue P2 de la 34-8 (E-2, C-e348-8) : sans rejeu. Un `GET` coupé se rejouait
			// ~14 s, pendant lesquels les autres gestes restaient offerts sur l'écran d'avant ;
			// un échec est ici déjà traité (`reread-failed`).
			const relue = await getSupplierInvoice(id, { retry: false });
			if (rang < dernierApplique) return 'depassee';
			// Lu à l'application : un geste parti avant a pu écrire pendant la relecture.
			const statusBefore = invoice?.status;
			dernierApplique = rang;
			invoice = relue;
			// Story 48-12b (relevé D, D6) — l'avis F4 ne survit à aucune relecture.
			clearDuplicateRefusal();
			// #1019 : un refus affiché que le changement de statut va effacer ne disparaît pas
			// sans un mot. Les trois refus se lisent AVANT `clearBlockErrors`.
			const refusAffiche =
				payError !== '' || settlementCancelError !== '' || cancelError !== '';
			cycleOutcome = invoice.status !== statusBefore && refusAffiche ? 'changed' : 'known';
			// Revue P3 de la 34-8 (A-1 = B-1 = E-1) : quand le statut a changé, les blocs de
			// statut ont changé avec lui, et les refus rendus dedans n'ont plus d'objet — gardés,
			// ils reparaîtraient, faux, au bloc rouvert. Revue P4 ciblée (C-1) : **seulement**
			// alors ; un refus dont la relecture rend le même statut reste sous son bouton.
			if (invoice.status !== statusBefore) clearBlockErrors();
			// Story 96-10 (#1880, L4) : une facture relue qui porte le lot « Créé » a perdu son
			// formulaire ; le refus du paiement qui l'a fait relire ne reparaît pas si le lot
			// disparaît (relecture suivante) alors que le statut reste `open`.
			if (invoice.openPaymentBatch) payError = '';
			return 'lue';
		} catch {
			// L'écran reste celui d'avant ; le message du refus suffit.
			return rang < dernierApplique ? 'depassee' : 'echec';
		}
	}

	/**
	 * Joint un document à traiter (Story 30-2c, AC19-AC20) ; la réponse est la
	 * facture telle que le geste l'a écrite, `sourceDocument` calculé. Une erreur remonte
	 * au sélecteur, qui
	 * l'affiche sans se fermer. Sur un refus `404`/`409`, la facture est relue
	 * d'abord : si elle a désormais un document (joint ailleurs), le sélecteur se
	 * ferme sur elle et le refus se dit par une notification.
	 *
	 * Story 34-8 (AC-8, C-e348-2) — une issue inconnue relit la facture :
	 * - elle montre un document : le sélecteur se ferme, l'encadré `verify` s'affiche ;
	 * - elle n'en montre pas : l'erreur remonte au sélecteur avec le texte de l'issue
	 *   inconnue, le document reste sélectionnable, et l'encadré ne s'affiche pas ;
	 * - la relecture échoue : le sélecteur se ferme (sa liste n'est plus sûre) et
	 *   l'encadré `reread-failed` dit de recharger la page.
	 */
	async function attach(importedSupplierInvoiceId: number) {
		// Story 48-12b (relevé D, D4) — joindre efface l'avis F4, dès le début.
		clearDuplicateRefusal();
		cycleOutcome = 'known';
		try {
			const rang = partir();
			poserFacture(rang, await attachSourceDocument(id, importedSupplierInvoiceId));
		} catch (err) {
			if (isSettlementOutcomeUnknown(err)) {
				const relecture = await reloadAfterRefusal();
				if (relecture === 'echec') {
					showPicker = false;
					cycleOutcome = 'reread-failed';
					return;
				}
				if (invoice?.sourceDocument) {
					showPicker = false;
					showPreview = false;
					detachError = '';
					annoncerRelue(relecture);
					return;
				}
				const unknown: ApiError = {
					code: isApiError(err) ? err.code : 'UNKNOWN_OUTCOME',
					status: isApiError(err) ? err.status : 0,
					message: unknownOutcomeText('verify'),
				};
				throw unknown;
			}
			if (isStaleDocumentRefusal(err)) {
				await reloadAfterRefusal();
				if (invoice?.sourceDocument) {
					showPicker = false;
					// La facture relue montre un document : un message de
					// détachement antérieur serait faux sous lui (revue P2, T1).
					detachError = '';
					// Revue P2 de la 34-8 (B-4) : si c'est CE document, le refus vient d'un
					// envoi précédent dont la réponse s'était perdue — le rattachement est
					// fait, et le dire « déjà traité » annoncerait un échec.
					if (invoice.sourceDocument.importedSupplierInvoiceId === importedSupplierInvoiceId) {
						notifySuccess(
							i18nMsg('supplier-invoices-doc-attached', 'Document joint à la facture.'),
						);
					} else {
						notifyWarning(err.message);
					}
					return;
				}
			}
			throw err;
		}
		showPicker = false;
		showPreview = false;
		detachError = '';
		notifySuccess(i18nMsg('supplier-invoices-doc-attached', 'Document joint à la facture.'));
	}

	/**
	 * Détache le document (Story 30-2c, AC24) : il revient dans « Documents à
	 * traiter » ; la facture et ses écritures ne changent pas. Un refus s'affiche
	 * sous la fiche (`detachError`), jamais dans `errorMsg` ; un refus `404`/`409`
	 * (document déjà détaché ailleurs) fait relire la facture, qui propose alors
	 * « Joindre un document » (revue P1, B2 = E5).
	 */
	async function detach() {
		// Garde du double clic : sous jsdom, un second clic est parti malgré
		// `disabled={detaching}` (revue P1) ; la garde ne dépend pas du rendu.
		if (detaching) return;
		if (
			!confirm(
				i18nMsg(
					'supplier-invoices-doc-detach-confirm',
					'Détacher ce document ? Il reviendra dans les documents à traiter ; la facture et son écriture ne changent pas.',
				),
			)
		)
			return;
		// Revue P3 de la 34-8 (B-2) et P4 ciblée (C-2) : après la confirmation — une boîte
		// annulée n'efface ni l'encadré d'une issue inconnue, ni le refus d'avant.
		detachError = '';
		// Story 48-12b (relevé D, D5) — après la confirmation, jamais par une boîte annulée.
		clearDuplicateRefusal();
		cycleOutcome = 'known';
		detaching = true;
		try {
			const rang = partir();
			poserFacture(rang, await detachSourceDocument(id));
			showPreview = false;
			notifySuccess(
				i18nMsg(
					'supplier-invoices-doc-detached',
					'Document détaché : il est de nouveau dans les documents à traiter.',
				),
			);
		} catch (err) {
			// Story 34-8 (AC-8) : une réponse perdue relit la facture, sans « Erreur
			// inattendue » ; l'aperçu se ferme, la facture relue dit si le document est parti.
			if (isSettlementOutcomeUnknown(err)) {
				showPreview = false;
				await rereadAfterUnknownOutcome(err);
				return;
			}
			// Ce qui reste est une `ApiError` (revue P2 de la 34-8, B-2 = A-2).
			if (isApiError(err)) detachError = err.message;
			if (isStaleDocumentRefusal(err)) {
				showPreview = false;
				await reloadAfterRefusal();
			}
		} finally {
			detaching = false;
		}
	}

	/**
	 * Télécharge le document de la facture (Story 12.5d, DC-d1). Depuis la Story
	 * 30-2c, le bouton n'est rendu que si la facture a un document ; un 404 reste
	 * possible (document détaché entre-temps, ailleurs) et se dit sans bloquer.
	 */
	async function viewSourceDocument() {
		try {
			await downloadSupplierInvoiceSourceDocument(id);
		} catch (err) {
			if (isApiError(err) && err.code === 'SOURCE_DOCUMENT_NOT_FOUND') {
				notifyInfo(
					i18nMsg('imported-supplier-invoices-no-source-doc', 'Cette facture n’a pas de document.'),
				);
			} else if (isApiError(err) && err.code === 'SOURCE_DOCUMENT_GONE') {
				notifyWarning(i18nMsg('imported-supplier-invoices-source-doc-gone', 'Le document n’a pas été restauré.'));
			} else {
				notifyError(
					(isApiError(err) && err.message) ||
						i18nMsg('imported-supplier-invoices-source-doc-failed', 'Téléchargement impossible.'),
				);
			}
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('supplier-invoices-detail-title', 'Facture fournisseur')} — Kesh</title>
</svelte:head>

<button class="mb-4 text-sm text-primary" onclick={() => goto('/supplier-invoices')}>
	← {i18nMsg('common-back', 'Retour')}
</button>

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if errorMsg}
	<p class="text-sm text-destructive">{errorMsg}</p>
{:else if invoice}
	<div class="mb-6 flex items-center justify-between">
		<h1 class="text-2xl font-semibold">
			{supplierInvoiceShortLabel(invoice)}
		</h1>
		<span data-testid="supplier-invoice-status">{supplierInvoiceStatusLabel(invoice.status)}</span>
	</div>
	<!-- Story 85-7b (AC-12) : les avertissements du dernier geste, sous l'en-tête (charte EP5). -->
	{#if warnings.length > 0}
		<div class="mb-6">
			<InvoiceWarnings {warnings} codes={codesDeLaPiece} piece="supplier-invoice" groupes={groupesDeLaPiece} />
		</div>
	{/if}
	<!-- Story 87-1b (AC-6, site 5) : la mention du mode reçu, au statut lu à la date de la pièce
	     par le `VatEntry` de la fiche (aucune requête de plus). -->
	<VatReceivedNotice piece="purchase" status={statutDeLaPiece} class="mb-6" />

	<dl class="mb-6 grid grid-cols-2 gap-2 text-sm">
		<dt class="text-text-muted">{i18nMsg('supplier-invoices-col-internal-number', 'N° interne')}</dt>
		<dd data-testid="supplier-invoice-detail-internal-number">
			{#if invoice.internalNumber}
				<span class="font-mono">{invoice.internalNumber}</span>
				{#if invoice.status === 'draft'}
					<span class="block text-xs text-text-muted" data-testid="supplier-invoice-detail-number-kept">
						{i18nMsg(
							'supplier-invoices-internal-number-kept',
							'Conservé si la facture est revalidée ; perdu si elle est supprimée.',
						)}
					</span>
				{/if}
			{:else}
				{i18nMsg('supplier-invoices-internal-number-pending', 'Attribué à la validation')}
			{/if}
		</dd>
		<dt class="text-text-muted">{i18nMsg('supplier-invoices-col-number', 'N° fournisseur')}</dt>
		<dd class="font-mono" data-testid="supplier-invoice-detail-supplier-number">
			{invoice.supplierInvoiceNumber ?? '—'}
		</dd>
		<dt class="text-text-muted">{i18nMsg('supplier-invoices-col-date', 'Date')}</dt>
		<!-- Story v0171 (#871) : dates en forme suisse. -->
		<dd data-testid="supplier-invoice-detail-date">{formatSwissDate(invoice.invoiceDate)}</dd>
		<dt class="text-text-muted">{i18nMsg('supplier-invoices-col-due', 'Échéance')}</dt>
		<dd data-testid="supplier-invoice-detail-due">
			{invoice.dueDate ? formatSwissDate(invoice.dueDate) : '—'}
		</dd>
		<dt class="text-text-muted">{i18nMsg('supplier-invoices-col-total', 'TTC')}</dt>
		<dd><SupplierInvoiceTotal totalAmount={invoice.totalAmount} status={invoice.status} /></dd>
		<!-- Story 85-7b (AC-11) : la convention de la pièce et le numéro TVA du fournisseur. -->
		<dt class="text-text-muted">{i18nMsg('supplier-invoices-detail-prices', 'Prix saisis')}</dt>
		<dd data-testid="supplier-invoice-detail-prices">
			{invoice.pricesIncludeVat
				? i18nMsg('supplier-invoices-detail-prices-gross', 'TTC (TVA comprise)')
				: i18nMsg('supplier-invoices-detail-prices-net', 'HT (hors taxe)')}
		</dd>
		{#if invoice.supplierVatNumber}
			<dt class="text-text-muted">{i18nMsg('supplier-invoices-detail-supplier-vat-number', 'Numéro TVA du fournisseur')}</dt>
			<dd class="font-mono" data-testid="supplier-invoice-detail-supplier-vat-number">
				{formatVatNumber(invoice.supplierVatNumber, i18nLocale())}
			</dd>
		{/if}
		{#if projectLabel}
			<dt class="text-text-muted">{i18nMsg('supplier-invoices-detail-project', 'Compte analytique')}</dt>
			<dd data-testid="supplier-invoice-project">{projectLabel}</dd>
		{/if}
		{#if invoice.creditorIban}
			<dt class="text-text-muted">IBAN</dt>
			<dd class="font-mono">{invoice.creditorIban}</dd>
		{/if}
		<!-- Story 30-2c (ajout de l'orchestrateur, C-30-2-47) : le QR-IBAN d'une facture
		     à QR-IBAN s'affiche aussi — la fiche ne montrait que `creditorIban`. -->
		{#if invoice.creditorQrIban}
			<dt class="text-text-muted">QR-IBAN</dt>
			<dd class="font-mono" data-testid="supplier-invoice-qr-iban">{invoice.creditorQrIban}</dd>
		{/if}
		{#if invoice.paymentReference}
			<dt class="text-text-muted">{i18nMsg('supplier-invoices-detail-reference', 'Référence')}</dt>
			<dd class="font-mono">{invoice.paymentReference}</dd>
		{/if}
	</dl>

	<!-- Story v017-4b (#849, AC-22, validation P2, R14) : le lien vers l'écriture d'achat,
	     dès qu'il y en a une — jamais pour un brouillon, qui n'en a pas. -->
	{#if invoice.purchaseJournalEntryId != null}
		<p class="mb-6 text-sm">
			<a
				class="underline"
				href="/journal-entries/{invoice.purchaseJournalEntryId}"
				data-testid="supplier-invoice-purchase-entry"
			>
				{i18nMsg('supplier-invoices-purchase-entry-link', "Voir l'écriture d'achat")}
			</a>
		</p>
	{/if}

	<!-- Story v017-4b (#849, AC-22) : les gestes du brouillon. -->
	{#if invoice.status === 'draft'}
		<div class="mb-6 space-y-2" data-testid="supplier-invoice-draft-actions">
			<p class="text-sm text-text-muted" data-testid="supplier-invoice-draft-info">
				{i18nMsg(
					'supplier-invoices-draft-info',
					'Brouillon : rien n’est encore passé au journal. Corrigez-le si besoin, puis validez-le.',
				)}
			</p>
			{#if canManage}
				<div class="flex flex-wrap gap-2">
					<a
						class="rounded border px-4 py-2 text-sm text-primary"
						href="/supplier-invoices/{invoice.id}/edit"
						data-testid="supplier-invoice-edit"
					>
						{i18nMsg('supplier-invoices-edit', 'Modifier')}
					</a>
					<Button
						data-testid="supplier-invoice-validate"
						disabled={validating}
						onclick={() => {
							validateRefusal = null;
							validateOpen = true;
						}}
					>
						{i18nMsg('supplier-invoices-validate', 'Valider')}
					</Button>
					{#if isAdmin}
						<Button
							variant="destructive"
							data-testid="supplier-invoice-delete"
							disabled={deleting}
							onclick={() => (deleteOpen = true)}
						>
							{i18nMsg('supplier-invoices-delete-draft', 'Supprimer le brouillon')}
						</Button>
					{/if}
				</div>
			{/if}
		</div>
	{:else if (invoice.status === 'open' && (canManage || invoice.lastConfirmedBatch)) || ((invoice.status === 'paid' || invoice.status === 'cancelled') && canManage)}
		<!-- Story v017-4b (#849, AC-22) : repasser en brouillon — Administrateur et
		     Comptable. Story v0172-annulees (#868, AC-12, C-v0172a-8) : aussi sur une payée et
		     une annulée. L'écran ne rejoue pas les empêchements : le serveur refuse, la fiche
		     dit le motif et quoi faire d'abord.
		     Revue P1 (E-2 = A-1, limite L4), reprise en P2 (B2-1, B2-5) : une facture qui
		     figure dans un lot CONFIRMÉ repasse en brouillon ; la fiche nomme ce lot (un fait
		     historique, à tous les rôles) et, aux rôles qui écrivent, dit de vérifier le
		     relevé avant de changer le montant — risque de double paiement. Sans geste ni
		     lot, aucun bloc (P2, A2-4 = E2-3). -->
		<div class="mb-6 space-y-2" data-testid="supplier-invoice-unvalidate-block">
			{#if invoice.status === 'open' && invoice.lastConfirmedBatch}
				<p
					class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
					role="note"
					data-testid="supplier-invoice-confirmed-batch-warning"
				>
					{confirmedBatchFact(invoice.lastConfirmedBatch)}
					{#if canManage}{confirmedBatchAction()}{/if}
				</p>
			{/if}
			{#if canManage}
				<Button
					variant="outline"
					data-testid="supplier-invoice-unvalidate"
					disabled={unvalidating}
					onclick={requestUnvalidate}
				>
					{i18nMsg('supplier-invoices-unvalidate', 'Repasser en brouillon')}
				</Button>
			{/if}
		</div>
	{/if}
	<!-- Revue P1 (E-1 = A-6) : les refus des gestes du cycle se rendent HORS des blocs de
	     statut — un refus d'écran périmé relit la facture, dont le statut a changé, et le
	     motif doit rester lisible quel que soit l'état relu. Chaque geste efface ceux d'avant
	     (B-2). -->
	{#if validateError}
		<p class="mb-6 text-sm text-destructive" role="alert" data-testid="supplier-invoice-validate-error">
			{validateError}
		</p>
		<!-- Story 87-1b (AC-8, V3) : les deux refus de compte différé ne sont pas lus par
		     `lireRefusDeValidation` : ils ferment le dialogue et se rendent ici. -->
		<VatDeferredRefusalLinks code={validateErrorCode} />
	{/if}
	{#if deleteError}
		<p class="mb-6 text-sm text-destructive" role="alert" data-testid="supplier-invoice-delete-error">
			{deleteError}
		</p>
	{/if}
	{#if unvalidateError}
		<p class="mb-6 text-sm text-destructive" role="alert" data-testid="supplier-invoice-unvalidate-error">
			{unvalidateError}
		</p>
	{/if}
	<!-- Story 48-12b (table B, F4) — le repassage d'une annulée refusé comme doublon : le
	     texte du serveur, la facture active citée (nouvel onglet), et, si `confirmable`, le
	     repassage confirmé. -->
	{#if shownDuplicateRefusal !== null}
		<div class="mb-6">
			<SupplierInvoiceNotice
				testid="supplier-invoice-unvalidate-duplicate"
				text={duplicateRefusalText(shownDuplicateRefusal.code, 'unvalidate')}
				link={{
					href: `/supplier-invoices/${shownDuplicateRefusal.supplierInvoiceId}`,
					label: citedInvoiceLabel(
						shownDuplicateRefusal.internalNumber,
						shownDuplicateRefusal.supplierInvoiceId,
					),
					prefix: i18nMsg('supplier-invoices-cited-active-prefix', 'Facture active :') + ' ',
					testid: 'supplier-invoice-unvalidate-duplicate-link',
				}}
			>
				{#if shownDuplicateRefusal.confirmable && canManage}
					<Button
						variant="destructive"
						data-testid="supplier-invoice-unvalidate-anyway"
						disabled={unvalidating}
						onclick={() => confirmUnvalidate(true)}
					>
						{i18nMsg('supplier-invoices-unvalidate-anyway', 'Repasser en brouillon malgré tout')}
					</Button>
				{/if}
			</SupplierInvoiceNotice>
		</div>
	{/if}
	<!-- Story 34-8 (#938, AC-8, C-e348-1) : l'issue inconnue d'un des sept gestes, en
	     encadré persistant — non une notification, qui passerait. Rendu ici, hors des blocs
	     de statut, comme les refus du cycle : la facture relue a souvent changé de statut. -->
	{#if cycleOutcome !== 'known'}
		<p
			class="mb-6 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
			role="status"
			data-testid="supplier-unknown-outcome"
			data-outcome={cycleOutcome}
		>
			{unknownOutcomeText(cycleOutcome)}
		</p>
	{/if}

	<!-- Story 30-2c (AC18) : « Voir le document » SEULEMENT s'il existe (plus de bouton
	     qui rend 404) ; sans document (`null`), « Joindre un document » pour un rôle
	     qui écrit. `undefined` (non calculé) n'affiche rien : ce n'est pas « sans ». -->
	{#if invoice.sourceDocument}
		<div class="mb-6 space-y-2" data-testid="supplier-invoice-document">
			<p class="text-sm">
				<span class="text-text-muted">{i18nMsg('supplier-invoices-doc-label', 'Document :')}</span>
				<span data-testid="supplier-invoice-document-name">{invoice.sourceDocument.originalFilename}</span>
			</p>
			<div class="flex flex-wrap gap-2">
				<button
					class="rounded border px-4 py-2 text-sm text-primary"
					data-testid="supplier-invoice-source-document"
					aria-expanded={showPreview}
					onclick={() => (showPreview = !showPreview)}
				>
					{showPreview
						? i18nMsg('imported-supplier-invoices-preview-close', 'Fermer l’aperçu')
						: i18nMsg('imported-supplier-invoices-view-source', 'Voir le document')}
				</button>
				<button
					class="rounded border px-4 py-2 text-sm text-primary"
					data-testid="supplier-invoice-source-download"
					onclick={viewSourceDocument}
				>
					{i18nMsg('imported-supplier-invoices-view-doc', 'Télécharger')}
				</button>
				{#if canManage}
					<button
						class="rounded border px-4 py-2 text-sm text-destructive disabled:opacity-60"
						data-testid="supplier-invoice-detach"
						disabled={detaching}
						onclick={detach}
					>
						{i18nMsg('supplier-invoices-doc-detach', 'Détacher le document')}
					</button>
				{/if}
			</div>
			{#if showPreview}
				<div data-testid="supplier-invoice-preview-panel">
					<DocumentPreview
						load={loadSourceDocument}
						fileName={invoice.sourceDocument.originalFilename}
					/>
				</div>
			{/if}
		</div>
	{:else if invoice.sourceDocument === null && canManage}
		{#if showPicker}
			<AttachDocumentPicker
				invoiceTotal={invoice.totalAmount}
				onAttach={attach}
				onClose={() => (showPicker = false)}
			/>
		{:else}
			<button
				class="mb-6 inline-block rounded border px-4 py-2 text-sm text-primary"
				data-testid="supplier-invoice-attach"
				onclick={() => (showPicker = true)}
			>
				{i18nMsg('supplier-invoices-doc-attach', 'Joindre un document')}
			</button>
		{/if}
	{/if}
	<!-- Hors du bloc du document : après un refus `404` (document détaché ailleurs), la
	     facture relue n'a plus de document, et le message doit rester lisible. -->
	{#if detachError}
		<p class="mb-6 text-sm text-destructive" role="alert" data-testid="supplier-invoice-detach-error">
			{detachError}
		</p>
	{/if}

	<!-- Story 85-7b (AC-11) — par ligne : code, net, TVA (et sa part non déductible), brut, lus au
	     serveur (`lineNet`, `lineVat`, `lineGross`, `nonDeductibleVat`, `acquisitionTax`), jamais
	     par le miroir du formulaire. Les en-têtes « HT » et « Total HT » d'avant, faux pour une pièce
	     en TTC, sont remplacés : le prix est dit HT ou TTC selon la convention de la pièce. La part
	     non déductible et l'impôt sur les acquisitions portent leur `data-testid` (C-7b-13). -->
	<table class="mb-6 w-full border-collapse text-sm [&_td]:pr-3 [&_th]:pr-3" data-testid="supplier-invoice-detail-lines">
		<thead>
			<tr class="border-b text-left text-text-muted">
				<th scope="col" class="py-2">{i18nMsg('supplier-invoices-line-desc', 'Description')}</th>
				<th scope="col" class="py-2"
					>{i18nMsg('supplier-invoices-line-account-label', 'Compte de charge')}</th
				>
				<th scope="col" class="py-2 text-right">{i18nMsg('supplier-invoices-col-qty', 'Qté')}</th>
				<th scope="col" class="py-2 text-right">
					{invoice.pricesIncludeVat
						? i18nMsg('supplier-invoices-line-price-gross', 'Prix TTC')
						: i18nMsg('supplier-invoices-line-price-net', 'Prix HT')}
				</th>
				{#if showVatColumn}
					<th scope="col" class="py-2">{i18nMsg('supplier-invoices-detail-col-vat-code', 'Code TVA')}</th>
				{/if}
				<th scope="col" class="py-2 text-right">{i18nMsg('supplier-invoices-detail-col-rate', 'Taux')}</th>
				<th scope="col" class="py-2 text-right">{i18nMsg('supplier-invoices-detail-col-net', 'Net')}</th>
				<th scope="col" class="py-2 text-right">{i18nMsg('supplier-invoices-col-vat', 'TVA')}</th>
				<th scope="col" class="py-2 text-right"
					>{enTdfn
						? i18nMsg('supplier-invoices-detail-col-gross-charge', 'Charge (brut)')
						: i18nMsg('supplier-invoices-detail-col-gross', 'Brut')}</th
				>
			</tr>
		</thead>
		<tbody>
			{#each invoice.lines as line (line.position)}
				<tr class="border-b align-top">
					<td class="py-2">
						{line.description}
						{#if line.declaredBaseAmount}
							<!-- Une ligne de TVA seule : sa valeur déclarée (valable en toute méthode). -->
							<span class="block text-xs text-text-muted" data-testid="supplier-invoice-detail-line-declared-base">
								{i18nMsg('supplier-invoices-detail-declared-base', 'TVA d’importation, valeur déclarée : { $amount }', {
									amount: formatExactAmount(line.declaredBaseAmount),
								})}
							</span>
						{/if}
					</td>
					<!-- #1649 — le compte de charge, lien vers son grand livre à la date de la pièce. -->
					<!-- Le nom passe à la ligne : coupé, il ne se lirait pas, le `title` du lien disant autre chose. -->
					<td class="max-w-[16rem] break-words py-2" data-testid="supplier-invoice-detail-line-account">
						<AccountLink
							accountId={line.expenseAccountId}
							label={libelleDuCompte(line.expenseAccountId)}
							entryId={invoice.purchaseJournalEntryId}
							at={{ date: invoice.invoiceDate }}
						/>
					</td>
					<!-- Story v0171 (#866) : la quantité lisible, `1.0000` → `1`. -->
					<td class="py-2 text-right" data-testid="supplier-invoice-detail-line-quantity"
						>{readableAmount(line.quantity, 0)}</td
					>
					<td class="py-2 text-right" data-testid="supplier-invoice-detail-line-unit-price"
						>{formatExactAmount(line.unitPrice)}</td
					>
					{#if showVatColumn}
						<td class="max-w-[16rem] truncate py-2" data-testid="supplier-invoice-detail-line-vat-code">
							<VatCodeLabel codeId={line.vatCodeId ?? null} codes={codesDeLaPiece} />
						</td>
					{/if}
					<td class="py-2 text-right" data-testid="supplier-invoice-detail-line-rate">{tauxAffiche(line.vatRate)}</td>
					<!-- Revue P1 L3 (charte TA2) : les montants neufs par `Amount`. -->
					<td class="py-2 text-right" data-testid="supplier-invoice-detail-line-net"
						><Amount value={line.lineNet != null ? formatExactAmount(line.lineNet) : '—'} /></td
					>
					<td class="py-2 text-right" data-testid="supplier-invoice-detail-line-vat">
						<Amount value={line.lineVat != null ? formatExactAmount(line.lineVat) : '—'} />
						<!-- Revue P1 M5 (AC-2) : parts seulement avec la colonne *Code*. -->
						{#if showVatColumn && !enTdfn && estNonNul(line.nonDeductibleVat)}
							<span class="block text-xs text-text-muted" data-testid="supplier-line-non-deductible">
								{i18nMsg('supplier-invoices-line-non-deductible', 'Portée à la charge : { $amount }', {
									amount: formatExactAmount(line.nonDeductibleVat),
								})}
							</span>
						{/if}
						{#if showVatColumn && !enTdfn && estNonNul(line.acquisitionTax)}
							<span class="block text-xs text-text-muted" data-testid="supplier-line-acquisition-tax">
								{i18nMsg('supplier-invoices-detail-acquisition-tax', 'Impôt sur les acquisitions : { $amount }', {
									amount: formatExactAmount(line.acquisitionTax),
								})}
							</span>
						{/if}
					</td>
					<td class="py-2 text-right" data-testid="supplier-invoice-detail-line-gross"
						><Amount value={line.lineGross != null ? formatExactAmount(line.lineGross) : '—'} /></td
					>
				</tr>
			{/each}
		</tbody>
		<!-- Story 85-7b (AC-11) : Σ des montants lus au serveur ; le brut reste `totalAmount`. Les trois
		     parts valables en année effective seulement portent leur `data-testid` (C-7b-13). -->
		<!-- Revue P1 L3 (charte TA11) : la ligne de total en gras, montants par `Amount strong`. -->
		<tfoot class="text-sm font-semibold">
			<tr>
				<td colspan={showVatColumn ? 6 : 5} class="py-2 text-right">{i18nMsg('supplier-invoices-detail-totals', 'Totaux')}</td>
				<td class="py-2 text-right" data-testid="supplier-total-net"><Amount value={formatExactAmount(totauxFiche.net)} strong /></td>
				<td class="py-2 text-right" data-testid="supplier-total-vat"><Amount value={formatExactAmount(totauxFiche.vat)} strong /></td>
				<td class="py-2 text-right" data-testid="supplier-total-gross"><Amount value={formatExactAmount(invoice.totalAmount)} strong /></td>
			</tr>
			<!-- Revue P1 M5 (AC-2) : les parts seulement avec la colonne *Code* ; Story 86-4b (AC-7) : ni
			     en TDFN, où la pièce entière va à la charge. -->
			{#if showVatColumn && !enTdfn}
				<!-- La colonne *Code* est rendue : neuf colonnes. -->
				<tr class="text-xs font-normal text-text-muted">
					<td colspan={9} class="py-1 text-right">
						<span data-testid="supplier-total-deductible">
							{i18nMsg('supplier-invoices-total-deductible', 'TVA déductible : { $amount }', {
								amount: formatExactAmount(totauxFiche.deductibleVat),
							})}
						</span>
						·
						<span data-testid="supplier-total-non-deductible">
							{i18nMsg('supplier-invoices-total-non-deductible', 'Non déductible : { $amount }', {
								amount: formatExactAmount(totauxFiche.nonDeductibleVat),
							})}
						</span>
						{#if estNonNul(totauxFiche.acquisitionTax)}
							·
							<span data-testid="supplier-total-acquisition-tax">
								{i18nMsg('supplier-invoices-total-acquisition-tax', 'Impôt sur les acquisitions : { $amount }', {
									amount: formatExactAmount(totauxFiche.acquisitionTax),
								})}
							</span>
						{/if}
					</td>
				</tr>
			{/if}
		</tfoot>
	</table>

	{#if invoice.status === 'open' && invoice.openPaymentBatch}
		<!-- Story 96-10 (#1880) : la facture attend dans un lot « Créé » ; le serveur refuserait
		     le paiement (409), l'avis le dit et mène au lot, pour tous les rôles. -->
		<div
			class="mb-6 rounded border border-border p-4 text-sm"
			role="status"
			data-testid="supplier-invoice-pay-in-batch"
		>
			<p class="mb-2">
				{i18nMsg(
					'supplier-invoices-pay-in-batch',
					"En attente de paiement dans le lot n° { $batch } (exécution le { $date }). Pour la payer seule, annulez d'abord ce lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture du lot. Si la banque l'a exécuté, confirmez le lot.",
					{
						batch: invoice.openPaymentBatch.id,
						date: formatSwissDate(invoice.openPaymentBatch.requestedExecutionDate),
					},
				)}
			</p>
			<a class="underline" href="/payment-batches/{invoice.openPaymentBatch.id}">
				{i18nMsg('supplier-invoices-pay-in-batch-link', 'Ouvrir le lot n° { $batch }', {
					batch: invoice.openPaymentBatch.id,
				})}
			</a>
		</div>
	{:else if invoice.status === 'open'}
		<div class="mb-6 rounded border border-border p-4" data-testid="supplier-invoice-pay">
			<h2 class="mb-3 font-medium">{i18nMsg('supplier-invoices-pay-title', 'Payer la facture')}</h2>
			<div class="mb-3 flex gap-4 text-sm">
				<label class="flex items-center gap-1">
					<input type="radio" bind:group={settlementType} value="bank_transfer" />
					{i18nMsg('supplier-invoices-pay-transfer', 'Virement bancaire')}
				</label>
				<label class="flex items-center gap-1">
					<input type="radio" bind:group={settlementType} value="internal_account" />
					{i18nMsg('supplier-invoices-pay-internal', 'Compte interne (caisse, carte…)')}
				</label>
			</div>

			{#if settlementType === 'bank_transfer'}
				<select
					class="mb-3 w-full rounded border px-2 py-1 text-sm"
					data-testid="pay-bank-account"
					bind:value={payBankAccountId}
				>
					<option value={null}>{i18nMsg('supplier-invoices-pay-bank-ph', 'Compte bancaire source')}</option>
					{#each bankAccounts as b (b.id)}
						<option value={b.id}>{bankAccountOptionLabel(b)}</option>
					{/each}
				</select>
				{#if noEligibleBankAccount}
					<p class="-mt-2 mb-3 text-xs text-destructive" data-testid="pay-no-eligible-bank">
						{i18nMsg(
							'supplier-invoices-pay-no-eligible-bank-account',
							'Aucun compte bancaire utilisable : le seul compte lié est le compte créanciers de cette facture. Reliez un compte bancaire à son propre compte de banque, ou réglez par un compte interne.',
						)}
					</p>
				{/if}
			{:else}
				<select
					class="mb-3 w-full rounded border px-2 py-1 text-sm"
					data-testid="pay-internal-account"
					bind:value={payAccountId}
				>
					<option value={null}>{i18nMsg('supplier-invoices-pay-account-ph', 'Compte de contrepartie')}</option>
					{#each accounts as a (a.id)}
						<option value={a.id}>{a.number} {a.name}</option>
					{/each}
				</select>
			{/if}

			<label class="mb-3 block text-sm">
				{i18nMsg('supplier-invoices-pay-date', 'Date de règlement')}
				<input type="date" class="mt-1 w-full rounded border px-2 py-1" bind:value={paymentDate} />
			</label>

			{#if payError}
				<p class="mb-2 text-sm text-destructive" data-testid="supplier-invoice-pay-error">{payError}</p>
			{/if}

			<div class="flex gap-2">
				<button
					class="rounded bg-primary px-4 py-2 text-sm text-primary-foreground"
					data-testid="supplier-invoice-pay-submit"
					onclick={pay}
					disabled={paying}
				>
					{paying ? '…' : i18nMsg('supplier-invoices-pay-submit', 'Payer')}
				</button>
			</div>
		</div>
	{:else if invoice.status === 'paid'}
		<div class="mb-6 space-y-2" data-testid="supplier-invoice-settlement">
			<p class="text-sm text-text-muted" data-testid="supplier-invoice-paid-info">
				{paidInfo(invoice.paidAt)}
			</p>
			{#if invoice.settlementJournalEntryId}
				<a
					class="text-sm underline"
					href="/journal-entries/{invoice.settlementJournalEntryId}"
					data-testid="supplier-invoice-settlement-entry"
				>
					{i18nMsg('supplier-invoices-settlement-entry-link', "Voir l'écriture de règlement")}
				</a>
			{/if}
			<!-- Story 25-3-a-2 (#414) : le bouton seulement si le serveur a dit
			     « annulable » ; sinon le MOTIF, et seulement sur une facture payée
			     (le rang 1 dirait « non payée » à côté du formulaire « Payer »). -->
			{#if invoice.settlementCancellable === true}
				{#if canManage}
					<button
						class="rounded border px-4 py-2 text-sm text-destructive"
						data-testid="supplier-invoice-settlement-cancel"
						onclick={cancelSettlement}
						disabled={cancellingSettlement}
					>
						{i18nMsg('supplier-invoices-settlement-cancel-button', 'Annuler le règlement')}
					</button>
				{/if}
			{:else if invoice.settlementCancelBlockedBy}
				<p class="text-xs text-text-muted" data-testid="supplier-invoice-settlement-cancel-blocked">
					{supplierSettlementCancelMessage(
						invoice.settlementCancelBlockedBy,
						invoice.settlementCancelBlockedLabel,
					)}
				</p>
			{/if}
			{#if settlementCancelError}
				<p
					class="text-sm text-destructive"
					role="alert"
					data-testid="supplier-invoice-settlement-cancel-error"
				>
					{settlementCancelError}
				</p>
			{/if}
		</div>
	{:else if invoice.status === 'cancelled'}
		<!-- Story 25-3-c : « annulée », et rien d'autre — un règlement éventuel a
		     été DÉTACHÉ (colonnes vidées), la fiche ne sait plus qu'elle a été
		     payée. Elle ne le recherche toujours pas dans l'audit pour l'afficher.
		     ⚠️ Révision nommée de l'arbitrage Q1 (Story 15-8a, C-15-8-20/25) : ce
		     paiement n'est plus « libre » — la garde de modification des
		     écritures lit, elle, la trace d'audit pour le geler (il reste
		     contre-passable). Palliatif, retiré avec #541. -->
		<p class="mb-6 text-sm text-text-muted" data-testid="supplier-invoice-cancelled-info">
			{i18nMsg('supplier-invoices-cancelled-info', 'Facture annulée.')}
		</p>
	{/if}

	<!-- Story 25-3-c (#454) : UN seul bloc pour annuler la facture, validée ou
	     payée. Le bouton seulement si le serveur a dit « annulable » et pour un
	     rôle d'écriture ; sinon le MOTIF — jamais « déjà annulée ».
	     Story v017-4b (#849, AC-22, M21-bis) : jamais pour un brouillon — rien n'est
	     au journal ; il se corrige ou se supprime. -->
	{#if invoice.status !== 'cancelled' && invoice.status !== 'draft'}
		<div class="mb-6 space-y-2" data-testid="supplier-invoice-cancel-block">
			{#if invoice.cancellable === true}
				{#if canManage}
					<button
						class="rounded border px-4 py-2 text-sm text-destructive"
						data-testid="supplier-invoice-cancel"
						onclick={cancel}
						disabled={cancelling}
					>
						{i18nMsg('supplier-invoices-cancel', 'Annuler la facture')}
					</button>
				{/if}
			{:else if invoice.cancelBlockedBy && invoice.cancelBlockedBy !== 'SUPPLIER_INVOICE_CANCELLED'}
				<p class="text-xs text-text-muted" data-testid="supplier-invoice-cancel-blocked">
					{supplierInvoiceCancelMessage(invoice.cancelBlockedBy, invoice.cancelBlockedLabel)}
				</p>
			{/if}
			{#if cancelError}
				<p class="text-sm text-destructive" role="alert" data-testid="supplier-invoice-cancel-error">
					{cancelError}
				</p>
			{/if}
		</div>
	{/if}
{/if}

<!-- Story v017-4b (#849, AC-22) — les confirmations du cycle : chacune dit ce qui va
     s'écrire. Patron de la fiche client (`invoices/[id]/+page.svelte`). -->
<Dialog.Root bind:open={validateOpen}>
	<Dialog.Content data-testid="supplier-invoice-validate-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('supplier-invoices-validate-confirm-title', 'Valider la facture ?')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm">
			{i18nMsg(
				'supplier-invoices-validate-confirm-body',
				'L’écriture d’achat sera passée au journal, datée du jour de la facture. Validée, la facture peut être payée ; pour la corriger ensuite, il faudra la repasser en brouillon.',
			)}
		</p>
		<!-- Story 85-7b (AC-14, C-7b-9) — un refus dont l'écran lit les détails reste dans le dialogue :
		     le message du serveur, puis les lignes en cause ; « Modifier la facture » mène à l'édition,
		     qui re-propose les codes (aucune application en un clic : la fiche est en lecture seule).
		     Aucun champ n'est ajouté au dialogue (règle d'interface du 2026-12-10). -->
		{#if validateRefusal}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="supplier-invoice-validate-refusal"
			>
				<p>{validateRefusal.message}</p>
				{#if validateRefusal.missing.length > 0}
					<ul class="mt-1 list-disc pl-5" data-testid="supplier-invoice-validate-missing-codes">
						{#each validateRefusal.missing as m (m.position)}
							{@const propose = libelleDuCodePropose(m.proposedVatCodeId)}
							<li data-testid="supplier-invoice-validate-missing-code-{m.position}">
								{propose
									? i18nMsg('supplier-invoices-validate-missing-code-proposed', 'Ligne { $line } — { $description } : code proposé { $code }', {
											line: m.position,
											description: descriptionDeLaLigne(m.position),
											code: propose,
										})
									: i18nMsg('supplier-invoices-validate-missing-code', 'Ligne { $line } — { $description } : aucun code proposé', {
											line: m.position,
											description: descriptionDeLaLigne(m.position),
										})}
							</li>
						{/each}
					</ul>
				{/if}
				{#if validateRefusal.refusedLine !== null}
					<p class="mt-1" data-testid="supplier-invoice-validate-refused-line">
						{i18nMsg('supplier-invoices-validate-refused-line', 'Ligne { $line } — { $description }', {
							line: validateRefusal.refusedLine,
							description: descriptionDeLaLigne(validateRefusal.refusedLine),
						})}
					</p>
				{/if}
				{#if validateRefusal.rateLines.length > 0}
					<ul class="mt-1 list-disc pl-5" data-testid="supplier-invoice-validate-rate-lines">
						{#each validateRefusal.rateLines as position (position)}
							{@const l = invoice?.lines.find((x) => x.position === position - 1)}
							<li data-testid="supplier-invoice-validate-rate-line-{position}">
								{i18nMsg('supplier-invoices-validate-rate-line', 'Ligne { $line } — { $description } : taux { $rate }', {
									line: position,
									description: descriptionDeLaLigne(position),
									rate: l ? tauxAffiche(l.vatRate) : '—',
								})}
							</li>
						{/each}
					</ul>
				{/if}
			</div>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (validateOpen = false)}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			{#if validateRefusal}
				<Button
					variant="outline"
					data-testid="supplier-invoice-validate-edit"
					onclick={() => goto(`/supplier-invoices/${id}/edit`)}
				>
					{i18nMsg('supplier-invoices-validate-edit', 'Modifier la facture')}
				</Button>
			{/if}
			<Button data-testid="supplier-invoice-validate-confirm" disabled={validating} onclick={confirmValidate}>
				{i18nMsg('supplier-invoices-validate', 'Valider')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={unvalidateOpen}>
	<Dialog.Content data-testid="supplier-invoice-unvalidate-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('supplier-invoices-unvalidate-confirm-title', 'Repasser la facture en brouillon ?')}</Dialog.Title>
		</Dialog.Header>
		<!-- Story v0172-annulees (AC-12) : une annulée a son propre corps — deux écritures,
		     deux trous, les totaux de deux périodes (V2-5). -->
		<p class="text-sm" data-testid="supplier-invoice-unvalidate-dialog-body">
			{#if invoice?.status === 'cancelled'}
				{i18nMsg(
					'supplier-invoices-unvalidate-confirm-body-cancelled',
					'Son écriture d’achat et sa contre-passation seront supprimées du journal, et la numérotation des écritures gardera deux trous ; le journal d’audit garde les deux écritures. Les totaux de la période de l’achat et de celle de l’annulation changeront, TVA comprise : si l’une a déjà été déclarée, faites d’abord verrouiller la période. La facture redeviendra un brouillon modifiable — à valider de nouveau, ou à supprimer.',
				)}
			{:else}
				{i18nMsg(
					'supplier-invoices-unvalidate-confirm-body',
					'Son écriture d’achat sera supprimée du journal, et la numérotation des écritures gardera un trou. La facture redeviendra un brouillon modifiable, à valider de nouveau.',
				)}
			{/if}
		</p>
		<!-- Revue P1 (E-2 = A-1, L4) : la confirmation rappelle le lot confirmé. -->
		{#if invoice?.lastConfirmedBatch}
			<p
				class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
				role="note"
				data-testid="supplier-invoice-unvalidate-dialog-batch-warning"
			>
				{confirmedBatchFact(invoice.lastConfirmedBatch)}
				{confirmedBatchAction()}
			</p>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (unvalidateOpen = false)}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				variant="destructive"
				data-testid="supplier-invoice-unvalidate-confirm"
				disabled={unvalidating}
				onclick={() => confirmUnvalidate(false)}
			>
				{i18nMsg('supplier-invoices-unvalidate', 'Repasser en brouillon')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={deleteOpen}>
	<Dialog.Content data-testid="supplier-invoice-delete-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('supplier-invoices-delete-confirm-title', 'Supprimer le brouillon ?')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm">
			{i18nMsg(
				'supplier-invoices-delete-confirm-body',
				'Ce brouillon sera supprimé définitivement. S’il a un document, celui-ci reviendra dans les documents à traiter.',
			)}
		</p>
		{#if invoice?.internalNumber}
			<p class="text-sm" data-testid="supplier-invoice-delete-number-warning">
				{i18nMsg(
					'supplier-invoices-delete-confirm-number',
					'Le numéro { $number } sera perdu. Kesh ne le reprendra pas, hors les cas dits au manuel (sauvegarde restaurée, réinitialisation).',
					{ number: invoice.internalNumber },
				)}
			</p>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (deleteOpen = false)}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				variant="destructive"
				data-testid="supplier-invoice-delete-confirm"
				disabled={deleting}
				onclick={confirmDelete}
			>
				{i18nMsg('supplier-invoices-delete-draft', 'Supprimer le brouillon')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Story 89-1 (#1913, M-10) — l'annulation du règlement d'une facture retenue par un lot
     confirmé : texte de base, consigne de lot, case obligatoire. -->
{#if invoice && invoice.heldByConfirmedBatchId !== null}
	<AttestationDialog
		open={heldSettlementCancelOpen}
		testid="supplier-invoice-held-settlement-cancel"
		title={i18nMsg('supplier-invoices-settlement-cancel-button', 'Annuler le règlement')}
		paragraphs={[
			settlementCancelBaseText(),
			settlementCancelBatchWarning(invoice.heldByConfirmedBatchId),
		]}
		checkboxLabel={i18nMsg(
			'supplier-invoices-settlement-cancel-batch-attestation',
			'J’ai vérifié dans mon e-banking qu’aucun virement de cette facture n’a été exécuté.',
		)}
		confirmLabel={i18nMsg('supplier-invoices-settlement-cancel-button', 'Annuler le règlement')}
		busy={cancellingSettlement}
		onConfirm={() => void doCancelSettlement()}
		onCancel={() => (heldSettlementCancelOpen = false)}
	/>
{/if}
