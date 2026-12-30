<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Input } from '$lib/components/ui/input';
	import * as Select from '$lib/components/ui/select';
	import { toast } from 'svelte-sonner';
	import { X, Plus } from '@lucide/svelte';
	import { i18nMsg } from '$lib/features/onboarding/onboarding.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import SupplierInvoiceNotice from '$lib/features/supplier-invoices/SupplierInvoiceNotice.svelte';
	import { notifyMissingFiscalYearOrFallback } from '$lib/shared/utils/notify';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import { createJournalEntry, updateJournalEntry } from './journal-entries.api';
	import type {
		CreateJournalEntryRequest,
		EditPermission,
		Journal,
		JournalEntryResponse,
		UpdateJournalEntryRequest
	} from './journal-entries.types';
	import {
		computeBalance,
		classifyLine,
		formatSwissAmount,
		journalAmountPayload,
		journalAmountReader,
		lineAmountProblem,
		readJournalAmount
	} from './balance';
	import {
		editRefusalOutcome,
		entryDateBounds,
		fromJournalEntryResponse,
		isDraftLineNonEmpty,
		type LineDraft
	} from './form-helpers';
	import { isAccountUnusable } from '$lib/features/accounts/account-validity';
	import AccountAutocomplete from './AccountAutocomplete.svelte';
	import AccountInfo from '$lib/features/reports/AccountInfo.svelte';
	import VatAssistant from './VatAssistant.svelte';
	import type { VatAssistantResult } from './vat-assistant';
	import AccountingTooltip from '$lib/shared/components/AccountingTooltip.svelte';
	// Story 37-3b (AC-2) — lignes en devise.
	import { onDestroy, untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import Big from 'big.js';
	import { goto } from '$app/navigation';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { canEditRates } from '$lib/features/exchange-rates/exchange-rates-access';
	import { fetchRates, lookupRate } from '$lib/features/exchange-rates/exchange-rates.api';
	import type { CompanyJson } from '$lib/features/settings/settings.types';
	import { readRate } from './fx';
	import {
		accountsForCurrencies,
		adoptCompanyRate,
		allowedCurrencies,
		applyAccountChange,
		applyChfEntry,
		commitChfEntry,
		applyLookup,
		companyRateHint,
		expectedRateOf,
		foreignLineProblem,
		formIndexOfServerLine,
		lineCurrencies,
		lineToPayload,
		monthOf,
		planDifferenceLine,
		rateIndicator,
		syncDerivedChf,
		takeExpectedAfcRate,
		type CompanyRate,
		type LineForeign
	} from './fx-lines';
	import { foreignProblemMessage, fxRefusalMessage, isFxRefusalCode, refusalLine } from './fx-refusals';
	import { createRateLookupCache, type LookupResult, type RateLookupCache } from './rate-lookup';
	import { debounce } from './debounce';
	import {
		canConfirmFrom,
		canSendFrom,
		canWriteEntry,
		entryDuplicateText,
		isEntryFrozen,
		readEntryDuplicateRefusal,
		stateAfterRejection,
		unknownOutcomeHref,
		type EntryDuplicateRefusal,
		type EntrySubmitState
	} from './entry-submit-state';
	// Story 81-5a — la ligne d'écriture codée TVA.
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import type { VatCodeProposal, VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import { VatEntry } from './vat-entry.svelte';
	import ExportActivitySelect from './ExportActivitySelect.svelte';
	import {
		activiteDExportationOfferte,
		applyCode,
		baseGroups,
		isVatAccountRole,
		isVatDeferredRole,
		isVatTaxRole,
		rederiveRole,
		shiftAfterInsertion,
		shiftAfterRemoval,
		taxLineOffer,
		vatDeviations,
		vatToPayload,
		type TaxLineContext,
		type TaxLineOffer,
		type VatProposalProvenance
	} from './vat-lines';
	import { isVatCodeReferenceRefusal, isVatRefusalCode } from './vat-refusals';
	import { peutAllerAuxActivites, vatWarningText } from './vat-entry-warnings';
	import { methodeTdfn } from '$lib/features/vat-settings/tdfn-method';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import { freezeCauseLabel } from './edit-permission-messages';
	import { guardUnsavedChanges, leaveDecision, unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';

	interface Props {
		accounts: AccountResponse[];
		accountsLoadError: boolean;
		/** Story 89-8 (D3-bis) : relance le seul chargement des comptes (« Réessayer »). Obligatoire : un relais oublié ne se compile pas. */
		onRetryAccounts: () => void;
		/** Projets analytiques actifs (Epic 19, Story 19-2). Vide = colonne masquée. */
		projects?: ProjectResponse[];
		/**
		 * Borne du verrou de période (Story 24-4c, #380) — `null` = aucun verrou.
		 * ⚠️ Sert UNIQUEMENT au `min` du champ date : c'est un confort de saisie.
		 * **Le refus qui fait autorité est celui du serveur** (400 `PERIOD_LOCKED`),
		 * et il est testé sans passer par l'écran.
		 */
		booksLockedThrough?: string | null;
		/**
		 * Si fourni → mode **édition** (Story 15-8a, #532), ouvert depuis la fiche
		 * de l'écriture. Sinon mode création. La fiche passe sa lecture détaillée,
		 * qui porte `editPermission` (Story 88-2, AC-8).
		 */
		initialEntry?: (JournalEntryResponse & { editPermission?: EditPermission }) | null;
		/**
		 * Exercice **de l'écriture** en édition — bornes `min`/`max` du champ date
		 * (confort de saisie ; le serveur tranche). `null` en création.
		 */
		entryFiscalYear?: { startDate: string; endDate: string } | null;
		/**
		 * Compte d'impôt préalable désigné (`default_vat_recoverable_account_id`), `null` si non
		 * configuré : lu par la règle du bouton « Ajouter la ligne de TVA » (81-5a, `vat-lines.ts`).
		 * Story 82-1b (AC-6) : l'Assistant TVA ne le reçoit plus, la route choisit le compte de TVA.
		 */
		recoverableAccountId?: number | null;
		onSuccess: () => void;
		onCancel: () => void;
		/**
		 * Édition (Story 15-8a) : appelé, **après** le toast, quand le refus du
		 * serveur dit que l'écriture a changé sous l'utilisateur — exercice clos,
		 * pièce ou contre-passation apparue, version périmée. La fiche se recharge.
		 * ⛔ Remplace la modale de conflit de la 3.3, qui ne revient pas.
		 */
		onStale?: () => void;
		/**
		 * Story 37-3b (AC-2) — société multi-devises : les lignes sur un compte en
		 * devise se saisissent en devise. Faux : formulaire strictement inchangé.
		 */
		multiCurrency?: boolean;
		/**
		 * Story 37-3b (AC-2, R8) — les comptes de différence de change **de la
		 * société** (défaut) ; les comptes propres d'un compte en devise se lisent
		 * sur son `AccountResponse`. `null` : inconnus (le bouton d'écart l'explique).
		 */
		companyFx?: Pick<CompanyJson, 'fxGainAccountId' | 'fxLossAccountId'> | null;
		/** Story 37-3b — cache des cours injectable (tests) ; défaut : appels de l'API. */
		rateLookup?: RateLookupCache;
		/**
		 * Story 81-5a (AC-1) — les codes TVA de la société, inactifs compris, **sans date**
		 * (chargés par la page, lot tolérant ; `[]` sur un échec). Décident de la colonne
		 * « Code TVA » avec le statut de la date ; servent le sélecteur tant que la liste datée
		 * n'est pas reçue. Vide : formulaire strictement inchangé, aucun appel neuf.
		 */
		vatCodes?: VatCodeResponse[];
	}

	let {
		accounts,
		accountsLoadError,
		onRetryAccounts,
		projects = [],
		booksLockedThrough = null,
		initialEntry = null,
		entryFiscalYear = null,
		recoverableAccountId = null,
		onSuccess,
		onCancel,
		onStale,
		multiCurrency = false,
		companyFx = null,
		rateLookup = undefined,
		vatCodes = []
	}: Props = $props();
	// fx-filtre-comptes : exempté — le formulaire d'écriture saisit en devise : son
	// sélecteur offre les comptes en devise si la société est multi-devises
	// (`excludeForeignCurrency={!multiCurrency}`), restreints
	// à une devise par écriture (R7, `allowedCurrencies`).

	const isEdit = $derived(initialEntry !== null);

	/**
	 * Story 88-2 (AC-8) — écriture sous **gel des montants** (ou tout gel qui
	 * refuse les montants sans fermer la modification) : la date, les comptes,
	 * les montants, la partie en devise et l'ajout, le retrait ou l'ordre des
	 * lignes sont figés, avec l'explication ; le journal, le libellé, le code
	 * TVA et les comptes analytiques restent modifiables. Le serveur reste juge (`409
	 * ACCOUNT_FROZEN`).
	 */
	const amountsFrozen = $derived(
		isEdit &&
			initialEntry?.editPermission !== undefined &&
			initialEntry.editPermission.amounts.verdict !== 'allowed'
	);

	/**
	 * Story 84-3b (AC-11) — écriture sous **gel des attributs de TVA** (décompte de TVA
	 * déposé, 84-2 : écriture comptée `VAT_RETURN_FROZEN`, ou datée d'une période
	 * déposée `VAT_PERIOD_FILED`) : le code TVA, la base déclarée et l'ajout d'une ligne
	 * de TVA sont figés, avec la cause. Même forme qu'`amountsFrozen`, à côté : les deux
	 * gels se combinent (une écriture sans code d'une période déposée garde ses montants
	 * modifiables). La forme `!== 'allowed'` fige aussi la TVA sous verrou de période ou
	 * gel complet, que le serveur refuse déjà pour un écrivain. Sous verrou de période, la
	 * table des gels la refuse aussi au geste « attributs de ligne », sans accusé possible
	 * (décision du mainteneur, Epic 84) : l'écran et le serveur disent la même chose. Le
	 * serveur reste juge.
	 */
	const vatFrozen = $derived(
		isEdit &&
			initialEntry?.editPermission !== undefined &&
			initialEntry.editPermission.vatAttributes.verdict !== 'allowed'
	);
	/**
	 * Fusion de la v0.26.0 dans l'Epic 84 — le geste « autres attributs » (journal, libellé,
	 * comptes analytiques) refusé : gel complet d'un compte. La phrase des montants gelés dit
	 * alors l'écriture en lecture seule, sans rien annoncer de modifiable.
	 */
	const otherAttributesRefused = $derived(
		isEdit && initialEntry?.editPermission?.otherAttributes.verdict === 'refused'
	);
	/** La phrase de la cause du gel de TVA (`freezeCauseLabel`), ou `''` sans cause. */
	const vatFrozenCause = $derived(
		vatFrozen && initialEntry?.editPermission?.vatAttributes.cause
			? freezeCauseLabel(initialEntry.editPermission.vatAttributes.cause)
			: ''
	);

	const JOURNALS: Journal[] = ['Achats', 'Ventes', 'Banque', 'Caisse', 'OD'];


	// --- État formulaire ---
	// Pré-remplissage depuis initialEntry si mode édition. Les warnings
	// `state_referenced_locally` sont intentionnellement supprimés : on
	// veut uniquement capturer la valeur initiale au montage du composant.
	// Si initialEntry change au cours de la vie du composant, le parent
	// doit démonter/remonter le formulaire (ce qui est le cas : la fiche
	// remplace sa vue par le formulaire, puis le retire au retour).
	// #889 : le helper commun de la date du jour du poste (copie retirée, C-v0174c-13).
	/* svelte-ignore state_referenced_locally */
	let entryDate = $state(initialEntry?.entryDate ?? todayLocal());
	/* svelte-ignore state_referenced_locally */
	let journal = $state<Journal>(initialEntry?.journal ?? 'Achats');
	/* svelte-ignore state_referenced_locally */
	let description = $state(initialEntry?.description ?? '');
	// Story 81-5a (AC-7, C-5-23) — l'identité des lignes (`uid`), compteur du formulaire :
	// les réponses tardives s'adressent par elle, jamais par le rang.
	let nextUid = 1;
	/** La ligne avec son `uid` (attribué s'il manque). */
	function withUid(l: LineDraft): LineDraft {
		return l.uid === undefined ? { ...l, uid: nextUid++ } : l;
	}
	/* svelte-ignore state_referenced_locally */
	let lines = $state<LineDraft[]>(
		(initialEntry
			? fromJournalEntryResponse(initialEntry)
			: [
					{ accountId: null, debit: '', credit: '', projectId: null },
					{ accountId: null, debit: '', credit: '', projectId: null }
				]
		).map(withUid)
	);
	/* svelte-ignore state_referenced_locally */
	let version = $state(initialEntry?.version ?? 0);
	/** Ce que l'utilisateur a saisi, sans les valeurs que Kesh calcule ou lit de lui-même. */
	function formValues(): string {
		return JSON.stringify([
			entryDate,
			journal,
			description,
			// Une ligne vide n'est pas une saisie.
			lines
				.filter((l) => l.accountId !== null || l.projectId !== null || l.debit !== '' || l.credit !== '')
				.map((l) => [
					l.accountId,
					l.projectId,
					l.foreign
						? [l.foreign.side, l.foreign.amount, l.foreign.rate, l.foreign.chfError && l.foreign.chfEntry]
						: [l.debit, l.credit],
					l.vat?.codeId ?? null,
					l.vat?.baseAmount ?? null,
					l.vat?.activityId ?? null
				])
		]);
	}
	/* svelte-ignore state_referenced_locally */
	const loadedForm = formValues();
	// Story 121-5 (#1317) — quitter la page (lien « Conversion », menu, *Retour*) avec une saisie
	// en cours demande confirmation. Une écriture enregistrée (J3) ne retient plus rien.
	guardUnsavedChanges({
		isDirty: () => phase !== 'J3' && (assistantHasInput || formValues() !== loadedForm),
		unknownOutcome: () => {
			if (isEdit) {
				return requestSent || editOutcomeUnknown
					? i18nMsg(
							'journal-entries-unknown-outcome-update',
							'La modification a peut-être été enregistrée : rechargez l’écriture avant de la modifier encore.'
						)
					: null;
			}
			return requestSent || phase === 'J6'
				? i18nMsg(
						'journal-entries-unknown-outcome',
						'L’enregistrement a peut-être abouti. Vérifiez dans le journal si l’écriture existe avant de la saisir de nouveau.'
					)
				: null;
		}
	});
	/** L'Assistant TVA porte une saisie. */
	let assistantHasInput = $state(false);
	/** Une requête d'enregistrement est partie, sa réponse n'est pas là. */
	let requestSent = $state(false);
	/** Modification : la dernière réponse s'est perdue. */
	let editOutcomeUnknown = $state(false);
	let destroyed = false;
	onDestroy(() => {
		destroyed = true;
	});

	/** Après l'attente d'un cours : vrai si l'utilisateur a quitté le formulaire, rien ne doit plus partir. */
	async function leftWhileWaiting(): Promise<boolean> {
		if (destroyed) return true;
		if (unsavedChanges.pending === null) return false;
		return (await leaveDecision()) || destroyed;
	}

	// Colonne projet affichée si des projets actifs existent — sans projet
	// défini, le formulaire reste identique à avant (zéro friction). En
	// édition, une ligne peut porter un tag historique alors que tous les
	// projets sont archivés (liste active vide) : on affiche quand même la
	// colonne pour que le tag reste visible et détaguable (review Pass 1 BH-L2).
	const showProjectColumn = $derived(
		projects.length > 0 || lines.some((l) => l.projectId !== null)
	);

	// Premier jour SAISISSABLE : le lendemain de la borne. La borne étant
	// INCLUSIVE, `min` doit valoir borne + 1 jour — un `min` posé à la borne
	// elle-même laisserait l'écran proposer une date que le serveur refuse. En
	// édition, l'exercice de l'écriture borne aussi (Story 15-8a).
	const dateBounds = $derived(entryDateBounds(entryFiscalYear, booksLockedThrough));

	/**
	 * Story 15-8a — une ligne pré-remplie sur un compte archivé ou non imputable
	 * n'est pas re-sélectionnable : on l'affiche (le libellé se résout sur la
	 * liste complète que la fiche fournit) avec un avertissement. Le refus qui
	 * fait autorité reste le 400 du serveur.
	 */
	function lineAccountUnusable(accountId: number | null): boolean {
		if (accountId === null) return false;
		// Story 37-3b (AC-4) : un compte en devise n'est pas inutilisable ici.
		return isAccountUnusable(
			accounts.find((a) => a.id === accountId),
			{ excludeForeignCurrency: !multiCurrency }
		);
	}

	// =========================================================================
	// Story 37-3b (AC-2) — lignes en devise
	// =========================================================================

	/** Date relue en édition (provenance relue gardée tant qu'elle ne change pas). */
	/* svelte-ignore state_referenced_locally */
	const initialDate = initialEntry?.entryDate ?? null;
	const dateChanged = $derived(isEdit && entryDate !== initialDate);
	/** Devises de l'écriture relue (R7 : plusieurs = ouverture, complément, état hérité). */
	/* svelte-ignore state_referenced_locally */
	const loadedCurrencies = new Set(
		(initialEntry?.lines ?? []).flatMap((l) => (l.foreign ? [l.foreign.currency] : []))
	);
	/* svelte-ignore state_referenced_locally */
	const cache =
		rateLookup ??
		createRateLookupCache({
			lookup: lookupRate,
			fetch: fetchRates,
			canFetch: () => canEditRates(authState.currentUser?.role),
			today: () => todayLocal()
		});
	/** `lookup` en cours, par `devise|mois` (le ↑ attend la fin de celui du mois). */
	const pendingKeys = new SvelteSet<string>();
	/** `devise|mois` sans cours lisible ni récupérable : saisie manuelle exigée. */
	const manualRequired = new SvelteSet<string>();
	/** Promesses en cours, que l'envoi attend. */
	const inflight = new Set<Promise<void>>();
	/** Story 81-5a (AC-2) — une lecture TVA (statut, liste datée, proposition) rejoint `inflight`. */
	function trackInflight(p: Promise<unknown>) {
		const done: Promise<void> = p.then(
			() => undefined,
			() => undefined
		);
		inflight.add(done);
		void done.finally(() => inflight.delete(done));
	}

	/** Une date complète dans les bornes du champ (aucun `lookup` sinon). */
	function lookupDateValid(d: string): boolean {
		if (!/^\d{4}-\d{2}-\d{2}$/.test(d)) return false;
		if (dateBounds.min && d < dateBounds.min) return false;
		if (dateBounds.max && d > dateBounds.max) return false;
		return true;
	}

	/** Applique le résultat d'un `lookup` aux lignes de la devise, si le mois est toujours celui de la date. */
	function track(p: Promise<LookupResult>, currency: string, month: string) {
		const key = `${currency}|${month}`;
		pendingKeys.add(key);
		const done: Promise<void> = p
			.then((r) => {
				// Story 53-1a (relevé C1, défense en profondeur) : à partir de J2b le
				// corps est formé et gardé, une écriture tardive le ferait diverger.
				if (!canWriteEntry(untrack(() => phase))) return;
				if (monthOf(entryDate) !== month) return;
				lines = lines.map((l) =>
					l.foreign && l.foreign.currency === currency
						? syncDerivedChf({ ...l, foreign: lookupForLine(l.foreign, month, r.outcome) })
						: l
				);
				if (r.note === 'manual-required') manualRequired.add(key);
				else manualRequired.delete(key);
			})
			.finally(() => {
				pendingKeys.delete(key);
				inflight.delete(done);
			});
		inflight.add(done);
	}

	/**
	 * Le `lookup` appliqué à une ligne. En édition, une ligne relue ni retouchée,
	 * à la date inchangée, garde son cours (et donc son CHF) : le `lookup` lancé
	 * pour une autre ligne ne le remplace pas par le cours actuel de la société
	 * (revue de code P1, 37-3b-CR-P1-11) ; il n'en retient que le cours `afc`.
	 */
	function lookupForLine(f: LineForeign, month: string, outcome: LookupResult['outcome']): LineForeign {
		const keep = f.loadedRateSource !== null && !f.touched && !dateChanged;
		if (!keep) return applyLookup(f, month, outcome);
		return { ...applyLookup({ ...f, rateProposed: false }, month, outcome), rateProposed: f.rateProposed };
	}

	/** Lance (mémoïsé) le `lookup` du mois de la date pour les devises des lignes (ou une seule). */
	function refreshRates(only?: string) {
		if (!multiCurrency || !lookupDateValid(entryDate)) return;
		const date = entryDate;
		for (const currency of lineCurrencies(lines)) {
			if (only !== undefined && currency !== only) continue;
			track(cache.get(currency, date), currency, monthOf(date));
		}
	}

	// Changement de date : `lookup` (débounce) pour toutes les lignes en devise ;
	// le cours n'est remplacé que pour les lignes proposées. En édition, aucun
	// `lookup` au montage.
	const refreshOnDate = debounce(() => {
		refreshRates();
		// Story 81-5a (AC-2, AC-3) : statut, liste datée et repropositions de la nouvelle date.
		refreshVatOnDate();
	}, 300);
	/* svelte-ignore state_referenced_locally */
	let lastDate = entryDate;
	$effect(() => {
		const d = entryDate;
		if (d === untrack(() => lastDate)) return;
		// Story 53-1a (relevé C2) : hors des états de saisie, la date ne programme
		// aucune recherche (et n'est pas marquée vue : revue P1, E3).
		if (!canWriteEntry(untrack(() => phase))) return;
		lastDate = d;
		refreshOnDate();
	});
	$effect(() => () => refreshOnDate.cancel());

	/** Le compte d'une ligne change (U2) : la devise suit le compte. */
	function selectAccount(index: number, id: number | null) {
		// Reprendre le même compte ne change rien (revue de code P2, 37-3b-CR-P2-4) :
		// la ligne relue garde son cours, sa provenance et son CHF.
		if (id === lines[index].accountId) return;
		const account = id === null ? undefined : accounts.find((a) => a.id === id);
		if (!multiCurrency) {
			lines[index].accountId = id;
			afterAccountChange(index);
			return;
		}
		const next = applyAccountChange({ ...lines[index] }, account);
		lines[index] = next;
		clearLineRefusal(index);
		// Même devise comprise : la ligne est retouchée, et sa provenance (`afc`
		// ou `manual`) se juge sur le cours `afc` du mois, qu'il faut avoir lu
		// (revue de code P1, 37-3b-CR-P1-10).
		if (next.foreign) refreshRates(next.foreign.currency);
		afterAccountChange(index);
	}

	// =========================================================================
	// Story 81-5a — code TVA des lignes (AC-1 à AC-9). L'orchestration (statut, liste
	// datée, propositions) est dans `VatEntry`, la règle dans `vat-lines.ts`, le choix du
	// code au sélecteur `VatCodeSelect` ; ici, le câblage.
	// =========================================================================

	const vat = new VatEntry(trackInflight);
	const hasActiveCode = $derived(vatCodes.some((c) => c.active));
	const carriesCode = $derived(lines.some((l) => l.vat?.codeId != null));
	/** Le statut se lit dès qu'un code est actif ou qu'une ligne en porte un (AC-2). */
	const needsVatStatus = $derived(hasActiveCode || carriesCode);
	/** Le prédicat partagé avec l'écran des comptes (81-5b, C-5-27). */
	const showVatColumn = $derived(
		showVatCodeField({ carriesCode, hasActiveCode, registration: vat.registration })
	);
	// `tableColCount` se déduit de toutes les colonnes optionnelles (4, 5 ou 6) : chaque
	// `colspan` du tableau le lit (AC-1).
	const tableColCount = $derived(4 + (showProjectColumn ? 1 : 0) + (showVatColumn ? 1 : 0));
	/** Les codes du sélecteur : la liste datée reçue, sinon celle de la page (sans `atDate`). */
	const selectCodes = $derived(vat.codes.etat === 'loaded' ? vat.codes.liste : vatCodes);
	/**
	 * Story 83-4a (AC-15) — par ligne (`uid`), l'acquisition de la famille du code proposé
	 * (`acquisitionCodeId`), que le sélecteur met en tête du groupe des acquisitions.
	 */
	let famillesAcquisition = $state<Record<number, number | null>>({});
	/** Ce que le bouton et l'écart lisent : statut et liste de la date courante (AC-2). */
	const vatCtx = $derived<TaxLineContext>({
		date: entryDate,
		status: vat.status,
		statusState: vat.statusState,
		codes: vat.codes.etat === 'loaded' ? vat.codes.liste : null,
		codesState:
			vat.codes.etat === 'error' || vat.codes.dernierEchec
				? 'error'
				: vat.codes.etat === 'loaded'
					? 'ok'
					: 'pending',
		accounts,
		recoverableAccountId
	});
	/** Le statut de la date courante, s'il est reçu. */
	const statusNow = $derived(
		vat.statusState === 'ok' && vat.status !== null && vat.status.date === entryDate ? vat.status : null
	);
	/** La méthode de l'année à la date (`setting.method` si assujettie), passée au sélecteur. */
	const vatMethod = $derived(statusNow?.subject ? (statusNow.setting?.method ?? null) : null);
	const vatOffers = $derived<TaxLineOffer[]>(
		showVatColumn ? baseGroups(lines).map((g) => taxLineOffer(lines, g, vatCtx)) : []
	);
	const deviations = $derived(
		showVatColumn ? vatDeviations(lines, vatCtx) : { lines: {}, missing: {} }
	);
	/** Les boutons offerts, par rang de la dernière base de leur groupe. */
	const offersAtLine = $derived.by(() => {
		const out: Record<number, Extract<TaxLineOffer, { offered: true }>> = {};
		for (const o of vatOffers) if (o.offered) out[o.at - 1] = o;
		return out;
	});
	/** La TVA attendue d'un groupe sans ligne de TVA, par rang de sa dernière base. */
	const missingAtLine = $derived.by(() => {
		const out: Record<number, string> = {};
		for (const m of Object.values(deviations.missing)) out[m.at] = m.expected;
		return out;
	});
	const vatUnreadable = $derived(
		showVatColumn && (vatCtx.statusState === 'error' || vatCtx.codesState === 'error')
	);
	/** Les avis des motifs d'absence du bouton qui appellent un geste (AC-4), sans doublon. */
	const offerNotices = $derived.by(() => {
		const out: string[] = [];
		for (const o of vatOffers) {
			if (o.offered) continue;
			let text: string | null = null;
			if (o.reason === 'no_rate') {
				text = i18nMsg(
					'common-vat-rates-none-at-date',
					'Aucun taux de TVA en vigueur au { $date }. Pour une date de 2018 à 2023, l’administrateur installe le jeu suisse (Paramètres → Codes TVA) ; sinon il saisit le taux daté (Paramètres → Taux de TVA).',
					{ date: formatSwissDate(entryDate) }
				);
			} else if (o.reason === 'no_account') {
				text =
					o.role === 'VatPayable'
						? i18nMsg(
								'journal-entries-vat-no-payable-account',
								'Aucun compte actif et imputable ne porte le rôle « TVA due » : désignez-le dans le plan comptable pour ajouter la ligne de TVA.'
							)
						: i18nMsg(
								'journal-entries-vat-no-recoverable-account',
								'Aucun compte actif et imputable ne porte le rôle « Impôt préalable » : désignez-le dans le plan comptable pour ajouter la ligne de TVA.'
							);
			} else if (o.reason === 'untagged_line') {
				text = i18nMsg(
					'journal-entries-vat-untagged-line',
					'Une ligne de TVA est déjà saisie sur le compte { $number } : codez-la pour la lier à sa base.',
					{ number: o.accountNumber ?? '' }
				);
			}
			if (text !== null && !out.includes(text)) out.push(text);
		}
		return out;
	});
	/** Le texte de l'avis « non assujettie », selon le motif du statut, jamais recomposé (AC-2). */
	const notSubjectText = $derived.by(() => {
		if (!showVatColumn || statusNow === null || statusNow.subject) return null;
		return statusNow.reason === 'year_not_set'
			? i18nMsg(
					'journal-entries-vat-notice-year-not-set',
					'Année non réglée dans Paramètres → TVA : aucune ligne de TVA n’est offerte, et les codes imposables seront refusés.'
				)
			: i18nMsg(
					'journal-entries-vat-notice-not-registered',
					'Société non assujettie à cette date : aucune ligne de TVA n’est offerte, et les codes imposables seront refusés.'
				);
	});
	/** TDFN ou taux forfaitaire à la date : la base se saisit TVA comprise (§ 1.4). */
	const flatMethod = $derived(
		showVatColumn &&
			statusNow?.subject === true &&
			methodeTdfn(statusNow.setting?.method)
	);

	/** L'`uid` de la ligne `index` (attribué s'il manque). */
	function uidOf(index: number): number {
		if (lines[index].uid === undefined) lines[index] = withUid(lines[index]);
		return lines[index].uid!;
	}

	function accountOf(id: number | null): AccountResponse | undefined {
		return id === null ? undefined : accounts.find((a) => a.id === id);
	}

	/**
	 * Le geste de l'utilisateur dans le sélecteur (`onchoose`) : pose le code (ou « Aucune »),
	 * marque la ligne « choisie » — aucune proposition ne la touche plus (AC-1, AC-3).
	 */
	function chooseCode(uid: number, codeId: number | null) {
		if (!canWriteEntry(phase)) return;
		vat.cancel(uid);
		lines = applyCode(lines, uid, codeId, accounts, { source: 'chosen', provenance: null });
		const i = lines.findIndex((l) => l.uid === uid);
		if (i >= 0) clearLineRefusal(i);
	}

	/**
	 * La réponse d'une proposition : pose le code et sa provenance, ligne non choisie ;
	 * `null` retire le code proposé (AC-3). Même point d'arrivée que `chooseCode`.
	 */
	function proposeCode(uid: number, codeId: number | null, source: VatProposalProvenance) {
		const line = lines.find((l) => l.uid === uid);
		if (!line) return;
		if (codeId === null && (line.vat?.codeId ?? null) === null) return;
		lines = applyCode(lines, uid, codeId, accounts, {
			source: 'proposed',
			provenance: codeId === null ? null : source
		});
	}

	/** Une ligne dont le code est choisi ou relu n'est jamais touchée par une proposition. */
	function isProposable(index: number): boolean {
		const source = lines[index]?.vat?.source;
		return source !== 'chosen' && source !== 'read';
	}

	/**
	 * Demande la proposition du compte de la ligne `index`, ou retire le code proposé quand
	 * la demande ne peut pas partir (compte vidé, compte de TVA, colonne masquée, date
	 * illisible) — aucun rattrapage (AC-3).
	 *
	 * Story 84-3b (revue de code P1, L3) — sous gel des attributs de TVA (`vatFrozen`), aucune
	 * proposition : le sélecteur étant désactivé, un code proposé ne pourrait plus être retiré, et
	 * le serveur refuserait l'écriture (`409 VAT_PERIOD_FILED`).
	 */
	function requestProposal(index: number) {
		if (vatFrozen) return;
		if (!isProposable(index)) return;
		const uid = uidOf(index);
		const line = lines[index];
		const role = accountOf(line.accountId)?.role ?? null;
		if (showVatColumn && lookupDateValid(entryDate) && line.accountId !== null && !isVatAccountRole(role)) {
			const date = entryDate;
			vat.propose(uid, line.accountId, date, (r) => onProposal(uid, date, r));
		} else {
			vat.cancel(uid);
			famillesAcquisition[uid] = null;
			proposeCode(uid, null, null);
		}
	}

	/** Une réponse de proposition n'écrit la saisie qu'aux états de saisie, à la même date. */
	function onProposal(uid: number, date: string, r: VatCodeProposal | null) {
		if (!canWriteEntry(untrack(() => phase))) return;
		if (date !== untrack(() => entryDate)) return;
		const i = lines.findIndex((l) => l.uid === uid);
		if (i < 0 || !isProposable(i)) return;
		famillesAcquisition[uid] = r?.acquisitionCodeId ?? null;
		if (r && r.vatCodeId !== null) proposeCode(uid, r.vatCodeId, r.source);
		else proposeCode(uid, null, null);
	}

	/** Le compte de la ligne a changé : rôle re-dérivé (groupe gardé), puis proposition (AC-3, AC-7). */
	function afterAccountChange(index: number) {
		// La famille d'acquisition est celle du compte précédent : jamais gardée (83-4a, revue P1).
		famillesAcquisition[uidOf(index)] = null;
		if (lines[index]?.vat?.codeId != null) lines = rederiveRole(lines, index, accounts);
		requestProposal(index);
	}

	/** Changement de date (rebond) : statut, liste datée, repropositions (AC-2, AC-3). */
	function refreshVatOnDate() {
		if (!lookupDateValid(entryDate)) return;
		if (needsVatStatus) vat.loadStatus(entryDate);
		if (showVatColumn) vat.loadCodes(entryDate);
		lines.forEach((l, i) => {
			if (l.vat?.source === 'proposed' && l.vat.codeId !== null) requestProposal(i);
		});
	}

	// Statut au montage (et à l'arrivée tardive de la prop) : appel explicite, l'effet de la
	// date ne programmant rien au montage (AC-2).
	$effect(() => {
		if (!needsVatStatus) return;
		untrack(() => {
			if (lookupDateValid(entryDate)) vat.loadStatus(entryDate);
		});
	});
	// La liste datée seulement colonne affichée (AC-2, C-5a-u-7).
	$effect(() => {
		if (!showVatColumn) return;
		untrack(() => {
			if (lookupDateValid(entryDate)) vat.loadCodes(entryDate);
		});
	});

	/** Le clic sur « Ajouter la ligne de TVA » : insère le plan, sans rien recalculer (AC-4). */
	function addTaxLine(offer: Extract<TaxLineOffer, { offered: true }>) {
		if (!canWriteEntry(phase)) return;
		insertLines(offer.at, offer.lines);
	}

	/** La fonction unique d'insertion : les refus par ligne suivent (`shiftAfterInsertion`). */
	function insertLines(at: number, added: LineDraft[]) {
		lines = [...lines.slice(0, at), ...added.map(withUid), ...lines.slice(at)];
		lineRefusals = shiftAfterInsertion(lineRefusals, at, added.length);
		rateNotAfc = shiftAfterInsertion(rateNotAfc, at, added.length);
	}

	/** Une ligne `tax` sans base dans son groupe, ou relue avec une base déclarée (AC-4). */
	function showsDeclaredBase(index: number): boolean {
		const v = lines[index].vat;
		if (!v || v.codeId === null || (v.role !== 'tax' && v.role !== 'tax_deferred')) return false;
		if (v.baseAmount.trim() !== '') return true;
		return !hasBaseInGroup(v.group);
	}

	function hasBaseInGroup(group: number | null): boolean {
		return lines.some(
			(l) =>
				l.vat?.group === group &&
				l.vat.codeId !== null &&
				(l.vat.role === 'base' || l.vat.role === 'base_deferred')
		);
	}

	function setDeclaredBase(index: number, value: string) {
		const v = lines[index].vat;
		if (!v) return;
		lines[index] = { ...lines[index], vat: { ...v, baseAmount: value } };
	}

	/** Story 86-3b (AC-10) — le champ « Activité » de la ligne `index` est-il offert ? */
	function offresActivite(index: number): boolean {
		const v = lines[index].vat;
		if (!v || v.codeId === null) return false;
		return activiteDExportationOfferte(
			v.role,
			selectCodes.find((c) => c.id === v.codeId),
			flatMethod
		);
	}

	/**
	 * Revue de code P1 (M1) — une activité posée reste affichée, et retirable, même quand le champ
	 * n'est plus offert (date passée en méthode effective) : elle est envoyée, le serveur la
	 * refuserait, et l'écran doit permettre de la retirer.
	 */
	function montreActivite(index: number): boolean {
		return offresActivite(index) || (lines[index].vat?.activityId ?? null) !== null;
	}

	/**
	 * Passe ciblée P2 (M1) — l'activité posée n'est **certainement** plus admise : jugé seulement quand
	 * le statut de la date est reçu (`statusNow`) et la liste datée des codes chargée, le code de la
	 * ligne y figurant. En chargement ou après un échec de lecture, aucun signal (jamais un signal faux
	 * qui ferait retirer un rattachement juste) ; le serveur juge à l'enregistrement.
	 */
	function activiteNonAdmise(index: number): boolean {
		const v = lines[index].vat;
		if (!v || v.codeId === null || (v.activityId ?? null) === null) return false;
		// Passe ciblée P3 (L2), P4 (L-1) : la liste des codes **de la date** — après un rechargement
		// échoué, `CodesALaDate` garde `loaded` avec la liste d'une autre date ; `codes.date` ne change
		// qu'à une réception, il suffit (`dernierEchec` masquerait un signal juste au retour à cette date).
		if (statusNow === null || vat.codes.etat !== 'loaded') return false;
		if (vat.codes.date !== entryDate) return false;
		if (!vat.codes.liste.some((c) => c.id === v.codeId)) return false;
		return !offresActivite(index);
	}

	/** Story 86-3b (AC-10) — pose ou retire l'activité de la ligne `index`. */
	function setActivity(index: number, activityId: number | null) {
		if (!canWriteEntry(phase)) return;
		const v = lines[index].vat;
		if (!v) return;
		lines[index] = { ...lines[index], vat: { ...v, activityId } };
		clearLineRefusal(index);
	}

	/** Le montant en devise saisi dans la colonne `side`. */
	function setForeignAmount(index: number, side: 'debit' | 'credit', value: string) {
		const f = lines[index].foreign;
		if (!f) return;
		lines[index] = syncDerivedChf({
			...lines[index],
			foreign: { ...f, side, amount: value, chfEntry: null, chfError: null }
		});
		clearLineRefusal(index);
	}

	/** Le cours retapé : `manual` sauf s'il égale le cours `afc` du mois (lu par `lookup`). */
	function setForeignRate(index: number, value: string) {
		const f = lines[index].foreign;
		if (!f) return;
		lines[index] = syncDerivedChf({
			...lines[index],
			foreign: {
				...f,
				rate: value,
				rateProposed: false,
				touched: true,
				forceManual: false,
				chfEntry: null,
				chfError: null
			}
		});
		clearLineRefusal(index);
		// En édition, `afcRate` est inconnu tant qu'aucun `lookup` n'a eu lieu :
		// l'envoi attend celui-ci avant d'appliquer la règle d'égalité.
		refreshRates(f.currency);
	}

	/** Le CHF saisi à la main : le cours s'en déduit (A32). */
	function setForeignChf(index: number, value: string) {
		const f = lines[index].foreign;
		if (!f) return;
		lines[index] = syncDerivedChf({ ...lines[index], foreign: applyChfEntry(f, value, entryDate) });
		clearLineRefusal(index);
		refreshRates(f.currency);
	}

	/** Le champ CHF quitte le focus : la saisie résolue cède la place au CHF dérivé. */
	function commitForeignChf(index: number) {
		const f = lines[index]?.foreign;
		if (!f) return;
		lines[index] = syncDerivedChf({ ...lines[index], foreign: commitChfEntry(f) });
	}

	/** Le ↑ : la ligne reprend le cours de la société (la table des cours n'est pas touchée). */
	function adoptRate(index: number, company: CompanyRate) {
		const f = lines[index].foreign;
		if (!f) return;
		lines[index] = syncDerivedChf({ ...lines[index], foreign: adoptCompanyRate(f, company) });
		clearLineRefusal(index);
	}

	/** La valeur affichée dans le champ CHF d'une ligne en devise. */
	function chfFieldValue(index: number): string {
		const l = lines[index];
		const f = l.foreign;
		if (!f) return '';
		if (f.chfEntry !== null) return f.chfEntry;
		return f.side === 'debit' ? l.debit : l.credit;
	}

	/** Le libellé de l'indicateur du cours d'une ligne. */
	function indicatorLabel(index: number): string {
		const f = lines[index].foreign;
		if (!f) return '';
		const ind = rateIndicator(f);
		if (ind.kind === 'afc') return i18nMsg('journal-entries-fx-indicator-afc', 'AFC');
		if (ind.kind === 'saisi') {
			return ind.source === null
				? i18nMsg('journal-entries-fx-indicator-saisi', 'cours saisi')
				: i18nMsg('journal-entries-fx-indicator-saisi-source', 'cours saisi ({ $source })', {
						source: ind.source
					});
		}
		return i18nMsg('journal-entries-fx-indicator-manual', 'manuel');
	}

	/** La mention du cours de la société sous le champ, et son ↑ (D9, U1). */
	function hintFor(index: number): { company: CompanyRate; label: string } | null {
		const f = lines[index].foreign;
		if (!f) return null;
		const pending = pendingKeys.has(`${f.currency}|${monthOf(entryDate)}`);
		const company = companyRateHint(f, entryDate, pending);
		if (company === null) return null;
		const rate = new Big(company.rate).toFixed();
		const label =
			company.source === 'afc'
				? i18nMsg('journal-entries-fx-hint-afc', 'AFC : { $rate }', { rate })
				: company.source === 'manual'
					? i18nMsg('journal-entries-fx-hint-saisi', 'Cours saisi : { $rate }', { rate })
					: i18nMsg('journal-entries-fx-hint-saisi-source', 'Cours saisi ({ $source }) : { $rate }', {
							rate,
							source: company.source
						});
		return { company, label };
	}

	/** Une devise par écriture (R7) : les comptes offerts au sélecteur de la ligne. */
	function accountsForLine(index: number) {
		if (!multiCurrency) return accounts;
		return accountsForCurrencies(accounts, allowedCurrencies(lines, index, loadedCurrencies));
	}

	// --- Refus du serveur sur une ligne (FX) ------------------------------------
	/** Message d'un refus du serveur, par indice de ligne du formulaire. */
	let lineRefusals = $state<Record<number, string>>({});
	/** `FX_RATE_NOT_AFC` : le cours attendu par ligne (`null` : la société a son cours). */
	let rateNotAfc = $state<Record<number, string | null>>({});
	/** `RATE_UNAVAILABLE` reçu : la devise et le mois à récupérer. */
	let rateUnavailable = $state<{ currency: string; month: string } | null>(null);
	/** Refus FX sans ligne (exercice mono-devise, deux devises…), affiché au pied. */
	let formRefusal = $state<string | null>(null);
	/**
	 * Story 121-5 (#1314) — l'envoi abandonné parce que la réponse attendue (cours,
	 * code TVA) a rendu l'écriture incomplète ou déséquilibrée. Effacé dès que
	 * l'écriture peut repartir.
	 */
	let changedWhileWaiting = $state<string | null>(null);
	$effect(() => {
		if (canSubmit) changedWhileWaiting = null;
	});

	/** Dit que rien n'est parti, au pied du formulaire et par un toast, #1314. */
	function reportChangedWhileWaiting() {
		formRefusal = null;
		changedWhileWaiting = i18nMsg(
			'journal-entries-changed-while-waiting',
			'Écriture non enregistrée : un cours ou un code TVA lu entre-temps a changé les lignes. Vérifiez-les, puis validez de nouveau.'
		);
		toast.error(changedWhileWaiting);
	}

	function clearLineRefusal(index: number) {
		if (index in lineRefusals) {
			const { [index]: _, ...rest } = lineRefusals;
			void _;
			lineRefusals = rest;
		}
		if (index in rateNotAfc) {
			const { [index]: _, ...rest } = rateNotAfc;
			void _;
			rateNotAfc = rest;
		}
	}

	/** « Reprendre le cours attendu » : la ligne passe au cours AFC (le CHF change). */
	function takeExpectedRate(index: number) {
		const f = lines[index].foreign;
		const expected = rateNotAfc[index];
		if (!f || !expected) return;
		lines[index] = syncDerivedChf({
			...lines[index],
			foreign: takeExpectedAfcRate(f, expected, entryDate)
		});
		clearLineRefusal(index);
	}

	/** « Garder mon cours » : la ligne part `manual` à son cours, CHF inchangé. */
	function keepMyRate(index: number) {
		const f = lines[index].foreign;
		if (!f) return;
		lines[index] = { ...lines[index], foreign: { ...f, forceManual: true } };
		clearLineRefusal(index);
	}

	/** `RATE_UNAVAILABLE` → « Récupérer le mois », puis le renvoi. */
	async function fetchMissingMonth() {
		// Story 53-1a (relevé C3) : rien ne part hors des états de saisie.
		if (!isEdit && !canSendFrom(phase)) return;
		const missing = rateUnavailable;
		if (!missing) return;
		rateUnavailable = null;
		const month = monthOf(missing.month);
		track(cache.refresh(missing.currency, month), missing.currency, month);
		await Promise.all([...inflight]);
		// *Valider* cliqué pendant l'attente : cet envoi-là continue, rien à dire ici.
		if (submitting || (await leftWhileWaiting()) || submitting) return;
		if (!canSubmit) {
			reportChangedWhileWaiting();
			return;
		}
		await handleSubmit();
	}

	/** `RATE_UNAVAILABLE` → les lignes de la devise passent `manual`. */
	function keepManualForCurrency() {
		const missing = rateUnavailable;
		if (!missing) return;
		rateUnavailable = null;
		lines = lines.map((l) =>
			l.foreign && l.foreign.currency === missing.currency
				? { ...l, foreign: { ...l.foreign, forceManual: true } }
				: l
		);
	}

	// --- Ligne d'écart (R8) -------------------------------------------------------
	const hasForeignLine = $derived(multiCurrency && lines.some((l) => l.foreign));
	/** Ajoute **une ligne** à l'écriture en cours (aucune écriture créée, rien d'envoyé). */
	function addDifferenceLine() {
		const plan = differencePlan;
		if (plan.kind !== 'line') return;
		lines = [
			...lines,
			withUid({
				accountId: plan.accountId,
				debit: plan.side === 'debit' ? plan.amount : '',
				credit: plan.side === 'credit' ? plan.amount : '',
				projectId: null
			})
		];
	}
	/** Un cours a changé depuis l'insertion de l'assistant TVA (lignes CHF dérivées gardées). */
	const vatRateChanged = $derived.by(() => {
		const derived = lines.filter((l) => l.chfFromForeign);
		if (derived.length === 0) return false;
		return lines.some((l) => {
			if (!l.foreign) return false;
			const r = readRate(l.foreign.rate);
			return derived.some(
				(d) => r === null || r === 'empty' || !r.eq(new Big(d.chfFromForeign!.rate))
			);
		});
	});

	let submitting = $state(false);

	// Story 53-1a (#1355, table J) — l'état de l'envoi, à la **création** seulement :
	// en modification, le comportement reste celui d'avant (le second envoi rend
	// `OPTIMISTIC_LOCK_CONFLICT`) et `phase` demeure `J1`.
	let phase = $state<EntrySubmitState>('J1');
	/** Le refus de doublon lu en J5 : l'écriture existante citée. */
	let duplicate = $state<EntryDuplicateRefusal | null>(null);
	/**
	 * Le **corps gardé** de l'envoi en vol : c'est lui, et nul autre, que renvoie la
	 * confirmation de J5 (M18 : jamais reformé) ; sa date alimente le lien de J6.
	 */
	let kept = $state.raw<{ payload: CreateJournalEntryRequest; sentIndexes: number[] } | null>(null);
	/** Figé : tous les contrôles qui écrivent la saisie (`<fieldset disabled>`). */
	const frozen = $derived(!isEdit && isEntryFrozen(phase));
	/** « Valider » n'est offert ni en J5 ni en J6. */
	const showSubmit = $derived(isEdit || (phase !== 'J5' && phase !== 'J6'));

	// Assistant TVA (Story 18-1c, 82-1b) : lignes en attente de confirmation
	// de remplacement (si le brouillon n'est pas vierge).
	let pendingAssistant = $state<VatAssistantResult | null>(null);

	/**
	 * Story 82-1b (AC-3, C-82-1b-8) — **la** sortie de la confirmation en attente, pour tous les
	 * chemins (Annuler, Échap ou clic à côté, gel, Remplacer) : vide `pendingAssistant` et dit à
	 * l'assistant si ses lignes sont entrées.
	 */
	function settlePending(applied: boolean) {
		const p = pendingAssistant;
		pendingAssistant = null;
		if (p === null) return;
		if (applied) applyAssistant(p);
		else p.settled?.(false);
	}

	/** Applique les lignes de l'assistant : remplace le brouillon. */
	function applyAssistant(result: VatAssistantResult) {
		// Story 53-1a (D8, revue P1 E1) : la modale de remplacement est hors du
		// `<fieldset>` ; à partir de J2b elle ne doit plus écrire la saisie (le corps
		// gardé divergerait de ce que l'écran montre).
		// Défense en profondeur : inatteignable tant que `canSubmit` refuse l'envoi
		// modale ouverte ET que l'assistant reste dans le `<fieldset>` figé (il est absent
		// en modification, `{#if !isEdit}`) ; si l'assistant en sortait, cette garde
		// redeviendrait atteignable. Non testé, voir 78-3 D7.
		if (!canWriteEntry(phase)) {
			result.settled?.(false);
			return;
		}
		// Story 82-1b (AC-3, C-82-1b-7) : les lignes de l'assistant arrivent codées par la
		// route, leur code « choisi » (aucune proposition ne le touche) ; le formulaire leur
		// attribue leurs `uid` et périme les propositions en vol.
		lines = result.lines.map(withUid);
		vat.reset();
		// Les lignes sont remplacées : les refus par ligne ne visent plus rien.
		lineRefusals = {};
		rateNotAfc = {};
		journal = result.journal;
		if (description.trim() === '') {
			description = result.description;
		}
		result.settled?.(true);
	}

	/** Reçu de l'assistant : confirme si le brouillon n'est pas vierge, sinon applique. */
	function handleAssistantApply(result: VatAssistantResult) {
		const dirty = lines.some(isDraftLineNonEmpty) || description.trim() !== '';
		if (dirty) {
			pendingAssistant = result;
		} else {
			applyAssistant(result);
		}
	}

	// Story 53-1a (E1) : la confirmation de remplacement se ferme dès que la saisie
	// n'est plus modifiable (J2a, J2b, J3, J5, J6 : la saisie est figée).
	// Défense en profondeur : inatteignable tant que `canSubmit` refuse l'envoi modale
	// ouverte ET que l'assistant reste dans le `<fieldset>` figé (absent en modification,
	// `{#if !isEdit}`) ; si l'assistant en sortait, cet effet redeviendrait atteignable.
	// Non testé, voir 78-3 D7.
	$effect(() => {
		if (!canWriteEntry(phase)) untrack(() => settlePending(false));
	});

	function confirmAssistantReplace() {
		settlePending(true);
	}

	// Story 36-3 (#1051, D3) : les montants se lisent par la lecture du journal —
	// apostrophe des milliers admise, « 1.234 » refusé comme ambigu. ⚠️ Pas de
	// `lines.map(classifyLine)` : `map` passerait l'indice pour lecteur.
	const balance = $derived(computeBalance(lines, journalAmountReader));
	/** Story 37-3b (R8) — la ligne d'écart que le bouton ajouterait. */
	const differencePlan = $derived(
		hasForeignLine && !balance.hasInvalidAmount
			? planDifferenceLine(lines, accounts, companyFx, balance.totalDebit, balance.totalCredit)
			: ({ kind: 'none' } as const)
	);
	const lineStatuses = $derived(lines.map((l) => classifyLine(l, journalAmountReader)));
	/** Story 36-3 (D4) : le message de chaque ligne, ambigu prioritaire. */
	const lineProblems = $derived(lines.map((l) => lineAmountProblem(l.debit, l.credit)));
	/** Story 107-2 : intitulés de colonne, réemployés par le nom accessible des champs en devise. */
	const colDebitLabel = $derived(i18nMsg('journal-entry-form-col-debit', 'Débit'));
	const colCreditLabel = $derived(i18nMsg('journal-entry-form-col-credit', 'Crédit'));
	/** Story 121-5 (#1316) : « Cours, ligne 2 (compte) », un nom distinct pour chaque champ d'une ligne. */
	function lineFieldLabel(field: string, i: number): string {
		const a = accounts.find((x) => x.id === lines[i].accountId);
		return i18nMsg('journal-entries-line-field-label', '{ $field }, ligne { $line } ({ $account })', {
			field,
			line: i + 1,
			account: a ? `${a.number} ${a.name}` : ''
		});
	}
	/** Story 107-2 : `id` du message de montant refusé de la ligne `i`, désigné par `aria-describedby`. */
	function amountProblemId(i: number): string {
		return `journal-entry-line-amount-problem-${i}`;
	}
	/** Story 36-3 (D4) : champ ni vide ni clair, annoncé `aria-invalid` (bordure et halo rouges). */
	function amountFlagged(raw: string): boolean {
		const kind = readJournalAmount(raw).kind;
		return kind !== 'empty' && kind !== 'clear';
	}

	const nonEmptyLines = $derived.by(() => {
		return lines.map((l, i) => ({ line: l, status: lineStatuses[i], index: i }))
			.filter((x) => x.status !== 'empty');
	});

	const canSubmit = $derived.by(() => {
		if (submitting) return false;
		// Story 89-8 (D1-bis, décision de Guy du 2026-12-06) : rien ne s'enregistre tant que la
		// liste des comptes n'est pas chargée. `canSubmit` porte le bouton, Ctrl+S,
		// `handleSubmit` et la relance `fetchMissingMonth`.
		if (accountsLoadError) return false;
		// Story 78-3 (#1655, D3) : modale de remplacement ouverte, rien ne part.
		if (pendingAssistant !== null) return false;
		// Story 53-1a : à la création, l'envoi ne part que des états de saisie.
		if (!isEdit && !canWriteEntry(phase)) return false;
		if (description.trim() === '') return false;
		const validLines = nonEmptyLines.filter((x) => x.status === 'valid');
		const partialLines = nonEmptyLines.filter((x) => x.status === 'partial');
		if (partialLines.length > 0) return false;
		if (validLines.length < 2) return false;
		return balance.isBalanced;
	});

	function addLine() {
		lines = [...lines, withUid({ accountId: null, debit: '', credit: '', projectId: null })];
	}

	function removeLine(index: number) {
		if (lines.length <= 2) return;
		lines = lines.filter((_, i) => i !== index);
		lineRefusals = shiftAfterRemoval(lineRefusals, index);
		rateNotAfc = shiftAfterRemoval(rateNotAfc, index);
	}

	// P9 : formatage string-based via formatSwissAmount (zéro perte de précision).
	const formatNumber = formatSwissAmount;

	async function handleSubmit() {
		if (!canSubmit) return;
		// Story 53-1a : à la création, l'envoi ordinaire ne part que de J1 et J7.
		if (!isEdit && !canSendFrom(phase)) return;
		// Story 37-3b (AC-2) : l'envoi attend les `lookup` en cours (provenance) —
		// y compris celui d'un changement de date encore différé (revue de code
		// P1, 37-3b-CR-P1-5 : sans quoi la ligne partirait au cours de l'ancien mois).
		refreshOnDate.flush();
		if (inflight.size > 0) {
			// J2a : le formulaire est figé, le corps n'est pas encore formé ; les
			// recherches en vol peuvent encore écrire la saisie (voulu, `canWriteEntry`).
			if (!isEdit) phase = 'J2a';
			submitting = true;
			await Promise.all([...inflight]);
			const left = await leftWhileWaiting();
			submitting = false;
			if (left) {
				if (!isEdit) phase = 'J1';
				return;
			}
			if (!canSubmit) {
				if (!isEdit) phase = 'J1';
				reportChangedWhileWaiting();
				return;
			}
		}
		lineRefusals = {};
		rateNotAfc = {};
		formRefusal = null;
		// Story 36-3 (D4) : la charge de chaque montant, sans apostrophe ni virgule.
		// `canSubmit` exclut déjà toute ligne ambiguë ou illisible ; un `null` ici
		// n'envoie rien plutôt que de deviner. Story 37-3b : une ligne en devise
		// porte `foreign` (devise du compte toujours envoyée).
		const sentIndexes = nonEmptyLines.map(({ index }) => index);
		const payloadLines = nonEmptyLines.map(({ line }) =>
			multiCurrency || line.foreign
				? lineToPayload(line, entryDate, dateChanged)
				: (() => {
						const debit = journalAmountPayload(line.debit);
						const credit = journalAmountPayload(line.credit);
						// Story 81-5a (AC-7) : le code TVA par la fonction unique `vatToPayload`.
						const lineVat = vatToPayload(line);
						return debit === null || credit === null
							? null
							: {
									accountId: line.accountId!,
									debit,
									credit,
									projectId: line.projectId,
									...(lineVat ? { vat: lineVat } : {})
								};
					})()
		);
		if (payloadLines.some((l) => l === null)) {
			if (!isEdit) phase = 'J1';
			return;
		}
		// J2b : requête en vol, le corps est formé et **gardé**.
		if (!isEdit) {
			phase = 'J2b';
			duplicate = null;
		}
		submitting = true;

		const payload: CreateJournalEntryRequest = {
			entryDate,
			journal,
			description: description.trim(),
			lines: payloadLines.map((l) => l!)
		};
		kept = { payload, sentIndexes };
		await transmit(payload, sentIndexes, false);
	}

	/**
	 * « Ce n'est pas un doublon, enregistrer » (J5 → J2b) : renvoie le **corps gardé**
	 * avec `confirmNotDuplicate: true`, une seule fois — la garde est synchrone.
	 */
	async function confirmDuplicate() {
		if (!canConfirmFrom(phase) || kept === null) return;
		phase = 'J2b';
		submitting = true;
		await transmit(kept.payload, kept.sentIndexes, true);
	}

	/** « Modifier la saisie » (J5 → J1). */
	function modifyEntry() {
		if (phase !== 'J5') return;
		duplicate = null;
		phase = 'J1';
	}

	/** « J'ai vérifié, elle n'existe pas — reprendre la saisie » (J6 → J1) : rien n'est envoyé. */
	function resumeEntry() {
		if (phase !== 'J6') return;
		phase = 'J1';
	}

	/**
	 * « Écriture enregistrée ». Story 41-5 (AC11) — à la création, pour qui peut joindre, la notification
	 * porte dix secondes le lien vers les pièces de l'écriture ; sans identifiant rendu, aucun lien.
	 */
	function notifySaved(createdId: number | undefined) {
		const message = i18nMsg('journal-entry-saved', 'Écriture enregistrée');
		const role = authState.currentUser?.role;
		if (createdId === undefined || (role !== 'Admin' && role !== 'Comptable')) {
			toast.success(message);
			return;
		}
		toast.success(message, {
			duration: 10_000,
			action: {
				label: i18nMsg('journal-entries-pieces-attach-one', 'Joindre une pièce'),
				onClick: () => void goto(`/journal-entries/${createdId}#pieces`)
			}
		});
	}

	/** L'envoi lui-même : succès (J3), refus de doublon (J5), issue inconnue (J6), erreur (J7). */
	async function transmit(
		payload: CreateJournalEntryRequest,
		sentIndexes: number[],
		confirm: boolean
	) {
		requestSent = true;
		editOutcomeUnknown = false;
		try {
			let saved: JournalEntryResponse | undefined;
			if (isEdit && initialEntry) {
				const updatePayload: UpdateJournalEntryRequest = { ...payload, version };
				saved = await updateJournalEntry(initialEntry.id, updatePayload);
			} else {
				saved = await createJournalEntry(confirm ? { ...payload, confirmNotDuplicate: true } : payload);
			}
			if (!isEdit) phase = 'J3';
			notifySaved(isEdit ? undefined : saved?.id);
			// Story 81-5a (AC-6 b) — les avertissements TVA, non bloquants : un toast par ligne.
			// Story 86-3 (AC-13, règle VO7) : une notification sans lien, le chemin en texte pour
			// l'Administrateur, « demandez à l'administrateur… » pour les autres rôles.
			for (const w of saved?.warnings ?? [])
				toast.warning(
					vatWarningText(
						w,
						sentIndexes,
						(id) => ActivitesDeLaSociete.parId(id),
						peutAllerAuxActivites(authState.currentUser?.role)
					)
				);
			onSuccess();
		} catch (err) {
			// Story 53-1a (J6-m) : à la modification, une issue inconnue ne passe plus
			// pour un échec ; le formulaire reste actif (le second envoi rend
			// `OPTIMISTIC_LOCK_CONFLICT`).
			if (isEdit && isSettlementOutcomeUnknown(err)) {
				editOutcomeUnknown = true;
				toast.error(
					i18nMsg(
						'journal-entries-unknown-outcome-update',
						'La modification a peut-être été enregistrée : rechargez l’écriture avant de la modifier encore.'
					)
				);
				return;
			}
			// Table J, sorties de J2b : le refus de doublon (J5), l'issue inconnue (J6).
			if (!isEdit) {
				const next = stateAfterRejection(err, isSettlementOutcomeUnknown);
				if (next === 'J5') {
					duplicate = readEntryDuplicateRefusal(err);
					phase = 'J5';
					return;
				}
				if (next === 'J6') {
					phase = 'J6';
					return;
				}
				phase = 'J7';
			}
			if (isApiError(err)) {
				const code = err.code ?? '';
				// Story 15-8a (D8) — en édition, un refus qui dit que l'écriture a
				// changé sous l'utilisateur : toast, puis la fiche se recharge. ⛔ Pas
				// de modale, et pas `notifyMissingFiscalYearOrFallback` : son conseil
				// (« vérifiez la date saisie ») serait faux, c'est l'exercice DE
				// L'ÉCRITURE qui a été clôturé.
				if (isEdit && editRefusalOutcome(code) === 'stale') {
					let message = err.message;
					if (code === 'FISCAL_YEAR_CLOSED') {
						message = i18nMsg(
							'journal-entries-modify-blocked-fiscal-year-closed',
							'L’exercice de cette écriture est clôturé : ses montants restent figés. Corrigez-les par une contre-passation.'
						);
					} else if (code === 'OPTIMISTIC_LOCK_CONFLICT') {
						message = i18nMsg(
							'journal-entries-edit-conflict',
							'Cette écriture a été modifiée entre-temps : la fiche a été rechargée.'
						);
					}
					toast.error(message);
					onStale?.();
					return;
				}
				// Story 81-5a (AC-8) — refus TVA d'une ligne : le message du serveur (déjà
				// traduit) sous la ligne de `details.line`, sinon au pied ; saisie conservée.
				if (isVatRefusalCode(code) || isVatCodeReferenceRefusal(code, err.message)) {
					const index = formIndexOfServerLine(sentIndexes, refusalLine(err.details));
					if (index !== null) lineRefusals = { ...lineRefusals, [index]: err.message };
					else formRefusal = err.message;
					toast.error(err.message);
					return;
				}
				// Story 37-3b (AC-2) — refus propres aux devises : message traduit sur la
				// ligne fautive (rang du corps envoyé, sans les lignes vides), saisie
				// conservée, formulaire ouvert.
				if (isFxRefusalCode(code)) {
					const message = fxRefusalMessage(code, err.details, err.message);
					const index = formIndexOfServerLine(sentIndexes, refusalLine(err.details));
					if (index !== null) {
						lineRefusals = { ...lineRefusals, [index]: message };
						if (code === 'FX_RATE_NOT_AFC') {
							rateNotAfc = { ...rateNotAfc, [index]: expectedRateOf(err.details) };
						}
					} else {
						formRefusal = message;
					}
					if (code === 'RATE_UNAVAILABLE') {
						const currency = err.details?.currency;
						const month = err.details?.month;
						if (typeof currency === 'string' && typeof month === 'string') {
							rateUnavailable = { currency, month };
						}
					}
					toast.error(message);
					return;
				}
				// Story 3.7 AC #22 — fallback toast actionnable pour NO_FISCAL_YEAR / FISCAL_YEAR_CLOSED.
				if (notifyMissingFiscalYearOrFallback(err)) {
					return;
				}
				switch (code) {
					case 'ENTRY_UNBALANCED':
					case 'DATE_OUTSIDE_FISCAL_YEAR':
					case 'INACTIVE_OR_INVALID_ACCOUNTS':
					// Story 15-5a — le message du serveur nomme le ou les comptes.
					case 'ACCOUNT_NOT_POSTABLE':
					// Story 15-8a — le message nomme la borne et la date refusée.
					case 'PERIOD_LOCKED':
					// Story 88-1b — le message nomme le compte gelé, sa borne et ce
					// que le niveau laisse modifier (dates en forme suisse).
					case 'ACCOUNT_FROZEN':
					// Story 84-2 — le message nomme le décompte de TVA déposé et
					// sa période (dates en forme suisse).
					case 'VAT_RETURN_FROZEN':
					case 'VAT_PERIOD_FILED':
					case 'VALIDATION_ERROR':
						toast.error(err.message);
						break;
					case 'RESOURCE_CONFLICT':
						// Race sur uq_journal_entries_number (création).
						toast.error(
							i18nMsg(
								'error-conflict',
								'Conflit de numérotation — veuillez réessayer'
							)
						);
						break;
					default:
						toast.error(err.message || 'Erreur lors de la sauvegarde');
				}
			} else {
				toast.error('Erreur lors de la sauvegarde');
			}
		} finally {
			submitting = false;
			requestSent = false;
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		// Ctrl+S → submit
		if ((e.ctrlKey || e.metaKey) && e.key === 's') {
			e.preventDefault();
			// Story 53-1a (E1) : modale de remplacement ouverte, le raccourci n'envoie rien.
			// Story 78-3 (#1787, D4) : cette garde précède le `blur()`, qui jetterait le
			// brouillon d'un champ de compte resté actif.
			if (pendingAssistant !== null) return;
			// De même sous le dialogue « modifications non enregistrées ».
			if (unsavedChanges.pending !== null) return;
			// Story 35-7, revue P1 (E1, #1000) : le raccourci soumet sans quitter le
			// champ. Rendre le focus fait passer un brouillon de compte par le `blur`
			// d'`AccountAutocomplete`, qui le jette : le champ montre le compte qui part.
			(document.activeElement as HTMLElement | null)?.blur();
			if (canSubmit) handleSubmit();
		}
	}

	function handleLineCreditKeydown(e: KeyboardEvent, index: number) {
		// Enter dans le dernier crédit → ajouter une ligne.
		if (e.key === 'Enter' && index === lines.length - 1) {
			e.preventDefault();
			addLine();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="space-y-6 p-6 bg-card rounded-lg border border-border">
	<h2 class="text-xl font-semibold">
		{i18nMsg('journal-entry-form-title', 'Saisie d\'écriture')}
	</h2>

	<!-- Story 53-1a (table J) — UN `<fieldset disabled>` enveloppe tous les contrôles qui
	     écrivent la saisie (date, journal, libellé, lignes, assistant TVA, cours) ; figé en
	     J2a, J2b, J3, J5, J6, sans rien vider. Atténué : un champ inactif doit en avoir l'air.
	     Les avis (J5, J6) et les boutons d'action sont hors du fieldset, donc actifs.
	     La confirmation de remplacement de l'assistant (modale en fin de fichier) n'y est
	     pas : c'est un dialogue à part, dont le composant `Dialog` du projet (78-3) rend
	     le reste de l'écran inactif. -->
	<fieldset
		class="m-0 min-w-0 space-y-6 border-0 p-0 disabled:opacity-60"
		disabled={frozen}
		data-testid="journal-entry-fields"
	>
	{#if amountsFrozen}
		<!-- Story 88-2 (AC-8) — sous gel des montants, ce qui est figé et pourquoi. -->
		<!-- Fusion de la v0.26.0 dans l'Epic 84 : la phrase ne dit modifiable que ce que la table
		     des gels permet (`verdict_of`, freezes.rs) — rien sous un gel qui refuse aussi les
		     autres attributs (gel complet d'un compte) ; ni le code TVA sous un gel de TVA. Même
		     choix de phrase que `editPermissionMessages` (edit-permission-messages.ts), qui juge
		     la fiche sur la cause, ce formulaire sur les verdicts. -->
		<p class="text-sm text-text-muted" data-testid="journal-entry-amounts-frozen">
			{#if otherAttributesRefused}
				{i18nMsg('journal-entries-freeze-remaining-read-only', 'L’écriture est en lecture seule.')}
			{:else if vatFrozen}
				{i18nMsg(
					'journal-entries-freeze-remaining-other-attributes',
					'Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes TVA.'
				)}
			{:else}
				{i18nMsg(
					'journal-entries-form-amounts-frozen',
					'Les montants de cette écriture sont gelés : la date, les comptes, les montants et les lignes ne se modifient pas ; le journal, le libellé, le code TVA et les comptes analytiques restent modifiables.'
				)}
			{/if}
		</p>
	{/if}
	{#if vatFrozen}
		<!-- Story 84-3b (AC-11) — sous gel des attributs de TVA, la cause (décompte déposé). -->
		<p class="text-sm text-text-muted" data-testid="journal-entry-vat-frozen">
			{#if vatFrozenCause}
				{i18nMsg('journal-entries-form-vat-frozen', 'Les codes TVA de cette écriture ne se modifient pas : { $cause }', {
					cause: vatFrozenCause
				})}
			{:else}
				{i18nMsg('journal-entries-form-vat-frozen-no-cause', 'Les codes TVA de cette écriture ne se modifient pas.')}
			{/if}
		</p>
	{/if}
	<div class="grid grid-cols-1 md:grid-cols-3 gap-4">
		<div>
			<label for="entry-date" class="block text-sm font-medium mb-1">
				{i18nMsg('journal-entry-form-date', 'Date')}
			</label>
			<Input
				id="entry-date"
				type="date"
				bind:value={entryDate}
				min={dateBounds.min}
				max={dateBounds.max}
				disabled={amountsFrozen}
				required
			/>
		</div>
		<div>
			<label for="entry-journal" class="block text-sm font-medium mb-1">
				<AccountingTooltip term="journal">
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<span tabindex="0" class="cursor-help underline underline-offset-2 decoration-dotted">
						{i18nMsg('journal-entry-form-journal', 'Journal')}
					</span>
				</AccountingTooltip>
			</label>
			<Select.Root type="single" value={journal} onValueChange={(v) => (journal = v as Journal)}>
				<Select.Trigger id="entry-journal">
					{journal}
				</Select.Trigger>
				<Select.Content>
					{#each JOURNALS as j (j)}
						<Select.Item value={j}>{i18nMsg(`journal-${j.toLowerCase()}`, j)}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
		</div>
		<div>
			<label for="entry-description" class="block text-sm font-medium mb-1">
				{i18nMsg('journal-entry-form-description', 'Libellé')}
			</label>
			<Input id="entry-description" type="text" bind:value={description} required />
		</div>
	</div>

	{#if !isEdit}
		<!-- Story 82-1b (AC-1, C-82-1b-3) : codes et statut de la date tenus par le formulaire. -->
		<VatAssistant
			{accounts}
			{accountsLoadError}
			{onRetryAccounts}
			onApply={handleAssistantApply}
			{multiCurrency}
			{entryDate}
			lookupRate={(currency, date) => cache.get(currency, date)}
			vatCodes={selectCodes}
			vatStatus={vat.statusState === 'ok' ? vat.status : null}
			bind:hasInput={assistantHasInput}
		/>
	{/if}

	<table class="w-full border-collapse">
		<thead>
			<tr class="border-b border-border">
				<th scope="col" class="text-left py-2 pr-2 text-sm font-medium">
					{i18nMsg('journal-entry-form-col-account', 'Compte')}
				</th>
				<th scope="col" class="text-right py-2 pr-2 text-sm font-medium w-32">
					<AccountingTooltip term="debit">
						<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
						<span tabindex="0" class="cursor-help underline underline-offset-2 decoration-dotted">
							{colDebitLabel}
						</span>
					</AccountingTooltip>
				</th>
				<th scope="col" class="text-right py-2 pr-2 text-sm font-medium w-32">
					<AccountingTooltip term="credit">
						<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
						<span tabindex="0" class="cursor-help underline underline-offset-2 decoration-dotted">
							{colCreditLabel}
						</span>
					</AccountingTooltip>
				</th>
				{#if showProjectColumn}
					<th scope="col" class="text-left py-2 text-sm font-medium w-44">
						{i18nMsg('journal-entry-form-col-project', 'Compte analytique')}
					</th>
				{/if}
				{#if showVatColumn}
					<!-- Story 81-5a (AC-1) — colonne affichée pour une société inscrite à la TVA à la
					     date de l'écriture, ou dès qu'une ligne porte un code. Colonne de 24rem, ramenée à
				     18rem avec la colonne du compte analytique : elle laisse le compte lisible à
				     1280 px ; le libellé fermé du sélecteur et celui du compte, s'ils sont coupés, se
				     lisent en entier dans leur `title` (revue de code P1, M-2 ; P2, M-2). -->
					<th scope="col" class="text-left py-2 pl-2 text-sm font-medium {showProjectColumn ? 'w-72' : 'w-96'}">
						{i18nMsg('journal-entries-vat-col-code', 'Code TVA')}
					</th>
				{/if}
				<th class="w-10"></th>
			</tr>
		</thead>
		<tbody>
			{#each lines as line, i (i)}
				{@const status = lineStatuses[i]}
				<tr class="border-b border-border/50">
					<td class="py-2 pr-2">
						<!-- Story 74-4b (D2) — la bulle « i » du compte choisi, liens en nouvel onglet : la saisie reste. -->
						<div class="flex items-start gap-1">
							<div class="min-w-0 flex-1">
								<AccountAutocomplete
									accounts={accountsForLine(i)}
									value={line.accountId}
									loadError={accountsLoadError}
									onRetry={onRetryAccounts}
									excludeForeignCurrency={!multiCurrency}
									disabled={amountsFrozen}
									onSelect={(id) => selectAccount(i, id)}
								/>
							</div>
							{#if line.accountId !== null}
								{@const acc = accounts.find((a) => a.id === line.accountId)}
								<span class="pt-1.5">
									<AccountInfo
										accountId={line.accountId}
										number={acc?.number}
										name={acc?.name}
										date={entryDate}
										newTab
										testId="journal-entry-line-account-info-{i}"
									/>
								</span>
							{/if}
						</div>
						{#if lineAccountUnusable(line.accountId)}
							<p class="mt-1 text-xs text-destructive" data-testid="line-account-unusable">
								{i18nMsg(
									'journal-entries-line-account-unusable',
									'Compte archivé ou non imputable — à remplacer'
								)}
							</p>
						{/if}
					</td>
					{#if line.foreign}
						{@const f = line.foreign}
						<!-- Story 37-3b (AC-2) : montant en devise dans la colonne du sens. -->
						{#each ['debit', 'credit'] as const as side (side)}
							<td class="py-2 pr-2">
								<div class="flex items-center gap-1">
									<span class="text-xs text-muted-foreground">{f.currency}</span>
									<Input
										type="text"
										inputmode="decimal"
										data-testid="journal-entry-line-fx-{side}-{i}"
										aria-label={i18nMsg(
											'journal-entries-line-fx-label',
											'{ $side }, ligne { $line } ({ $currency })',
											{
												side: side === 'debit' ? colDebitLabel : colCreditLabel,
												line: i + 1,
												currency: f.currency
											}
										)}
										value={f.side === side ? f.amount : ''}
										disabled={amountsFrozen}
										oninput={(e) =>
											setForeignAmount(i, side, (e.currentTarget as HTMLInputElement).value)}
										onkeydown={side === 'credit' ? (e) => handleLineCreditKeydown(e, i) : undefined}
										class="tabular-nums text-right"
										placeholder="0.00"
									/>
								</div>
							</td>
						{/each}
					{:else}
						<td class="py-2 pr-2">
							<Input
								type="text"
								inputmode="decimal"
								bind:value={lines[i].debit}
								disabled={amountsFrozen}
								data-testid="journal-entry-line-debit-{i}"
								aria-label={i18nMsg('journal-entries-line-debit-label', 'Débit, ligne { $line }', {
									line: i + 1
								})}
								aria-invalid={amountFlagged(line.debit) ? 'true' : undefined}
								aria-describedby={amountFlagged(line.debit) ? amountProblemId(i) : undefined}
								oninput={() => (lines[i].chfFromForeign = null)}
								class="tabular-nums text-right"
								placeholder="0.00"
							/>
						</td>
						<td class="py-2 pr-2">
							<Input
								type="text"
								inputmode="decimal"
								bind:value={lines[i].credit}
								disabled={amountsFrozen}
								data-testid="journal-entry-line-credit-{i}"
								aria-label={i18nMsg('journal-entries-line-credit-label', 'Crédit, ligne { $line }', {
									line: i + 1
								})}
								aria-invalid={amountFlagged(line.credit) ? 'true' : undefined}
								aria-describedby={amountFlagged(line.credit) ? amountProblemId(i) : undefined}
								oninput={() => (lines[i].chfFromForeign = null)}
								onkeydown={(e) => handleLineCreditKeydown(e, i)}
								class="tabular-nums text-right"
								placeholder="0.00"
							/>
						</td>
					{/if}
					{#if showProjectColumn}
						<td class="py-2 pr-2">
							<!-- Sélecteur arbre 2 niveaux (racines + sous-projets indentés),
							     même pattern que la facture fournisseur (Story 19-3). -->
							<select
								bind:value={lines[i].projectId}
								data-testid="journal-entry-line-project-{i}"
								aria-label={i18nMsg('journal-entry-form-col-project', 'Compte analytique')}
								class="w-full h-9 rounded-md border border-input bg-background px-2 text-sm"
							>
								<option value={null}>{i18nMsg('journal-entry-project-none', '— Aucun')}</option>
								{#if line.projectId !== null && !projects.some((p) => p.id === line.projectId)}
									<!-- Tag historique sur un projet archivé (absent de la liste des
									     actifs) : option ad-hoc pour préserver la valeur au round-trip
									     (le backend exempte les tags pré-existants de la validation). -->
									<option value={line.projectId}>
										{i18nMsg('journal-entry-project-archived', 'Compte analytique archivé')}
									</option>
								{/if}
								{#each projects.filter((p) => p.parentId === null) as root (root.id)}
									<option value={root.id}>{root.code} — {root.name}</option>
									{#each projects.filter((c) => c.parentId === root.id) as child (child.id)}
										<option value={child.id}>&nbsp;&nbsp;↳ {child.code} — {child.name}</option>
									{/each}
								{/each}
							</select>
						</td>
					{/if}
					{#if showVatColumn}
						{@const lineAccount = accountOf(line.accountId)}
						{@const accountRole = lineAccount?.role ?? null}
						{@const offer = offersAtLine[i]}
						<td class="py-2 pr-2 align-top">
							<!-- Story 81-5a (AC-1, AC-3, AC-4) — le sélecteur unique de 81-1d : le formulaire
							     n'écrit ni libellé, ni marque, ni texte de provenance. -->
							<VatCodeSelect
								idPrefix="journal-entry-line-{i}"
								value={line.vat?.codeId ?? null}
								codes={selectCodes}
								accountType={isVatTaxRole(accountRole) ? null : (lineAccount?.accountType ?? null)}
								method={vatMethod}
								provenance={line.vat?.source === 'proposed' ? line.vat.provenance : null}
								stored={line.vat?.storedCodeId ?? null}
								accountDefault={lineAccount?.defaultVatCodeId ?? null}
								acquisitionEnTete={line.uid === undefined ? null : (famillesAcquisition[line.uid] ?? null)}
								disabled={vatFrozen || (isVatDeferredRole(accountRole) && (line.vat?.codeId ?? null) === null)}
								hint={isVatDeferredRole(accountRole) && (line.vat?.codeId ?? null) === null
									? i18nMsg(
											'journal-entries-vat-deferred-hint',
											'Compte de TVA différée : pas de code TVA jusqu’à la saisie des contre-prestations reçues'
										)
									: undefined}
								label={i18nMsg('journal-entries-vat-code-label', 'Code TVA, ligne { $n }', { n: i + 1 })}
								onchoose={(codeId) => chooseCode(uidOf(i), codeId)}
							/>
							{#if montreActivite(i)}
								<ExportActivitySelect
									idPrefix="journal-entries-vat-line-{i}"
									value={line.vat?.activityId ?? null}
									nonAdmise={activiteNonAdmise(i)}
									disabled={vatFrozen || !canWriteEntry(phase)}
									onchange={(a) => setActivity(i, a)}
								/>
							{/if}
							{#if showsDeclaredBase(i)}
								<label class="mt-1 flex items-center gap-1 text-xs">
									<span class="text-muted-foreground">
										{i18nMsg('journal-entries-vat-declared-base', 'Base déclarée')}
									</span>
									<Input
										type="text"
										inputmode="decimal"
										class="h-7 w-28 tabular-nums text-right"
										data-testid="journal-entries-vat-declared-base-{i}"
										value={line.vat?.baseAmount ?? ''}
										disabled={vatFrozen}
										oninput={(e) => setDeclaredBase(i, (e.currentTarget as HTMLInputElement).value)}
										placeholder="0.00"
									/>
								</label>
								{#if (line.vat?.baseAmount ?? '').trim() === '' && !hasBaseInGroup(line.vat?.group ?? null)}
									<p class="mt-1 text-xs text-destructive" data-testid="journal-entries-vat-declared-base-missing-{i}">
										{i18nMsg(
											'journal-entries-vat-declared-base-missing',
											'Ligne de TVA sans base : saisissez la base déclarée, sinon elle sera refusée.'
										)}
									</p>
								{/if}
							{/if}
							{#if missingAtLine[i] !== undefined}
								<p class="mt-1 text-xs text-muted-foreground" data-testid="journal-entries-vat-missing-{i}">
									{i18nMsg(
										'journal-entries-vat-missing-tax-line',
										'TVA attendue { $expected }, aucune ligne de TVA',
										{ expected: formatSwissAmount(new Big(missingAtLine[i])) }
									)}
								</p>
							{/if}
							{#if offer && !vatFrozen}
								<Button
									type="button"
									variant="outline"
									size="sm"
									class="mt-1"
									data-testid="journal-entries-vat-add-tax-line-{i}"
									disabled={!canWriteEntry(phase) || amountsFrozen}
									onclick={() => addTaxLine(offer)}
								>
									{i18nMsg('journal-entries-vat-add-tax-line', 'Ajouter la ligne de TVA')}
								</Button>
							{/if}
						</td>
					{/if}
					<td class="py-2">
						{#if lines.length > 2 && !amountsFrozen}
							<button
								type="button"
								onclick={() => removeLine(i)}
								class="text-muted-foreground hover:text-destructive p-1"
								aria-label={i18nMsg('journal-entry-form-remove-line', 'Retirer cette ligne')}
							>
								<X class="w-4 h-4" />
							</button>
						{/if}
					</td>
				</tr>
				{#if line.foreign}
					{@const f = line.foreign}
					{@const hint = hintFor(i)}
					{@const problem = foreignLineProblem(f)}
					<!-- Story 37-3b (AC-2) : cours OU CHF, provenance, cours de la société et ↑. -->
					<tr data-testid="journal-entry-line-fx-{i}">
						<td colspan={tableColCount} class="pb-2">
							<div class="flex flex-wrap items-center gap-2 text-sm">
								<label class="flex items-center gap-1">
									<span class="text-xs text-muted-foreground">
										{i18nMsg('journal-entries-fx-rate', 'Cours')}
									</span>
									<Input
										type="text"
										inputmode="decimal"
										class="w-32 tabular-nums text-right"
										data-testid="journal-entry-line-fx-rate-{i}"
										aria-label={lineFieldLabel(i18nMsg('journal-entries-fx-rate', 'Cours'), i)}
										value={f.rate}
										disabled={amountsFrozen}
										oninput={(e) => setForeignRate(i, (e.currentTarget as HTMLInputElement).value)}
										placeholder="0.0000"
									/>
								</label>
								<span class="text-xs text-muted-foreground" data-testid="journal-entry-line-fx-indicator-{i}">
									{indicatorLabel(i)}
								</span>
								<label class="flex items-center gap-1">
									<span class="text-xs text-muted-foreground">CHF</span>
									<Input
										type="text"
										inputmode="decimal"
										class="w-32 tabular-nums text-right"
										data-testid="journal-entry-line-fx-chf-{i}"
										aria-label={lineFieldLabel(i18nMsg('journal-entries-fx-chf-label', 'Montant CHF'), i)}
										value={chfFieldValue(i)}
										disabled={amountsFrozen}
										oninput={(e) => setForeignChf(i, (e.currentTarget as HTMLInputElement).value)}
										onblur={() => commitForeignChf(i)}
										placeholder="0.00"
									/>
								</label>
								{#if hint && !amountsFrozen}
									<span class="text-xs" data-testid="journal-entry-line-fx-hint-{i}">{hint.label}</span>
									<button
										type="button"
										class="rounded border border-border px-2 text-xs hover:bg-muted"
										data-testid="journal-entry-line-fx-adopt-{i}"
										aria-label={lineFieldLabel(i18nMsg('journal-entries-fx-adopt', 'Reprendre le cours de la société'), i)}
										title={i18nMsg('journal-entries-fx-adopt', 'Reprendre le cours de la société')}
										onclick={() => adoptRate(i, hint.company)}
									>
										↑
									</button>
								{/if}
							</div>
							{#if problem !== null && (f.amount.trim() !== '' || f.chfError !== null)}
								<p class="mt-1 text-xs text-destructive" data-testid="journal-entry-line-fx-problem-{i}">
									{foreignProblemMessage(problem)}
								</p>
							{/if}
							{#if manualRequired.has(`${f.currency}|${monthOf(entryDate)}`) && f.rate.trim() === ''}
								<p class="mt-1 text-xs text-muted-foreground" data-testid="journal-entry-line-fx-manual-{i}">
									{i18nMsg(
										'journal-entries-fx-manual-required',
										'Aucun cours n’est disponible pour ce mois : saisissez le cours ou le montant CHF.'
									)}
								</p>
							{/if}
						</td>
					</tr>
				{:else if status === 'partial' && lineProblems[i] === null}
					<!-- Story 71-4 (#1183) : un montant refusé a son propre message (plus bas) ;
					     « Ligne incomplète » ne s'y ajoute pas. -->
					<tr>
						<td colspan={tableColCount} class="text-xs text-destructive pb-2">
							{i18nMsg('journal-entry-form-incomplete-line', 'Ligne incomplète')}
						</td>
					</tr>
				{/if}
				{#if lineRefusals[i] !== undefined}
					<tr>
						<td colspan={tableColCount} class="pb-2 text-xs text-destructive" data-testid="journal-entry-line-refusal-{i}">
							{lineRefusals[i]}
							{#if i in rateNotAfc}
								<span class="ml-2 inline-flex gap-2">
									{#if rateNotAfc[i] !== null}
										<button
											type="button"
											class="underline"
											data-testid="journal-entry-line-take-expected-{i}"
											onclick={() => takeExpectedRate(i)}
										>
											{i18nMsg('journal-entries-fx-take-expected', 'Reprendre le cours attendu')}
										</button>
									{/if}
									<button
										type="button"
										class="underline"
										data-testid="journal-entry-line-keep-rate-{i}"
										onclick={() => keepMyRate(i)}
									>
										{i18nMsg('journal-entries-fx-keep-rate', 'Garder mon cours')}
									</button>
								</span>
							{/if}
						</td>
					</tr>
				{/if}
				{#if deviations.lines[i] !== undefined}
					{@const d = deviations.lines[i]}
					<!-- Story 81-5a (AC-6 a) — l'écart averti, jamais bloquant. -->
					<tr>
						<td colspan={tableColCount} class="pb-2 text-xs text-warning" data-testid="journal-entries-vat-deviation-{i}">
							{i18nMsg(
								'journal-entries-vat-deviation',
								'TVA attendue { $expected }, saisie { $found } (écart { $diff })',
								{
									expected: formatSwissAmount(new Big(d.expected)),
									found: formatSwissAmount(new Big(d.found)),
									diff: formatSwissAmount(new Big(d.diff))
								}
							)}
						</td>
					</tr>
				{/if}
				{#if lineProblems[i] === 'ambiguous'}
					<tr>
						<td
							colspan={tableColCount}
							id={amountProblemId(i)}
							class="text-xs text-destructive pb-2"
							data-testid="journal-entry-line-amount-ambiguous"
						>
							{i18nMsg(
								'journal-entry-form-amount-ambiguous',
								'Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1\'234 pour mille deux cent trente-quatre, ou 1.2340 pour un franc vingt-trois et quatre dixièmes de centime.'
							)}
						</td>
					</tr>
				{:else if lineProblems[i] === 'unreadable'}
					<tr>
						<td
							colspan={tableColCount}
							id={amountProblemId(i)}
							class="text-xs text-destructive pb-2"
							data-testid="journal-entry-line-amount-unreadable"
						>
							{i18nMsg(
								'journal-entry-form-amount-unreadable',
								'Montant illisible : chiffres sans espace entre eux, apostrophe des milliers (1\'234), point ou virgule décimale, quatre décimales au plus.'
							)}
						</td>
					</tr>
				{/if}
			{/each}
		</tbody>
	</table>

	{#if showVatColumn && (vatUnreadable || notSubjectText !== null || flatMethod || offerNotices.length > 0)}
		<!-- Story 81-5a (AC-2, AC-4) — avis discrets sous le tableau. -->
		<div class="space-y-1 text-xs text-muted-foreground" data-testid="journal-entries-vat-notices">
			{#if vatUnreadable}
				<p data-testid="journal-entries-vat-notice-unreadable">
					{i18nMsg(
						'journal-entries-vat-notice-unreadable',
						'Réglage ou codes TVA illisibles : la ligne de TVA ne peut pas être calculée.'
					)}
				</p>
			{/if}
			{#if notSubjectText !== null}
				<p data-testid="journal-entries-vat-notice-not-subject">{notSubjectText}</p>
			{/if}
			{#if flatMethod}
				<p data-testid="journal-entries-vat-notice-net-tax-rate">
					{i18nMsg(
						'journal-entries-vat-notice-net-tax-rate',
						'Méthode des taux de la dette fiscale nette ou des taux forfaitaires : la base se saisit TVA comprise, sans ligne de TVA.'
					)}
				</p>
			{/if}
			{#each offerNotices as text (text)}
				<p>{text}</p>
			{/each}
		</div>
	{/if}

	<div class="flex flex-wrap items-center gap-2">
		<Button type="button" variant="outline" size="sm" onclick={addLine} disabled={amountsFrozen}>
			<Plus class="w-4 h-4 mr-1" />
			{i18nMsg('journal-entry-form-add-line', '+ Ajouter une ligne')}
		</Button>
		{#if differencePlan.kind === 'line' && !amountsFrozen}
			<Button
				type="button"
				variant="outline"
				size="sm"
				data-testid="journal-entry-add-fx-difference"
				aria-label={i18nMsg('journal-entries-fx-difference-aria', 'Ajouter une ligne de différence de change')}
				title={i18nMsg('journal-entries-fx-difference-aria', 'Ajouter une ligne de différence de change')}
				onclick={addDifferenceLine}
			>
				{i18nMsg('journal-entries-fx-difference', 'Ajouter la différence de change')}
			</Button>
		{/if}
		{#if hasForeignLine}
			<a
				href="/journal-entries/conversion"
				class="text-sm underline text-primary"
				data-testid="journal-entry-conversion-link"
			>
				{i18nMsg('journal-entries-fx-conversion-link', 'Changer de devise : assistant Conversion')}
			</a>
		{/if}
	</div>
	{#if differencePlan.kind === 'line'}
		<p class="text-xs text-muted-foreground" data-testid="journal-entry-fx-difference-note">
			{differencePlan.beyondRounding
				? i18nMsg(
						'journal-entries-fx-difference-not-rounding',
						'Écart de { $amount } CHF : ce n’est pas un arrondi. Vérifiez les montants et les cours avant d’ajouter la ligne.',
						{ amount: differencePlan.amount }
					)
				: i18nMsg(
						'journal-entries-fx-difference-rounding',
						'Écart de { $amount } CHF : un arrondi des conversions en CHF.',
						{ amount: differencePlan.amount }
					)}
			{#if differencePlan.mixedPairs}
				{i18nMsg(
					'journal-entries-fx-difference-mixed',
					'Les comptes en devise de l’écriture n’ont pas les mêmes comptes de différence : la ligne suit ceux du compte { $number }.',
					{ number: differencePlan.holderNumber }
				)}
			{/if}
		</p>
	{:else if differencePlan.kind === 'invalid'}
		<p class="text-xs text-destructive" data-testid="journal-entry-fx-difference-invalid">
			{differencePlan.origin === 'own'
				? i18nMsg(
						'journal-entries-fx-difference-invalid-own',
						'Les comptes de différence de change propres du compte { $number } sont archivés, non imputables ou invalides : corrigez-les dans le plan comptable.',
						{ number: differencePlan.holderNumber }
					)
				: differencePlan.origin === 'company'
					? i18nMsg(
							'journal-entries-fx-difference-invalid-company',
							'Les comptes de différence de change du réglage de la société sont archivés, non imputables ou invalides : corrigez-les dans Paramètres → Comptabilité.'
						)
					: i18nMsg(
							'journal-entries-fx-difference-missing',
							'Aucun compte de différence de change n’est désigné (réglage de la société, ou comptes propres du compte { $number }) : désignez-les avant d’ajouter la différence.',
							{ number: differencePlan.holderNumber }
						)}
		</p>
	{/if}
	{#if vatRateChanged}
		<p class="text-xs text-destructive" data-testid="journal-entry-vat-rate-changed">
			{i18nMsg(
				'journal-entries-fx-vat-rate-changed',
				'Cours changé depuis l’insertion de l’assistant TVA : réinsérez l’assistant.'
			)}
		</p>
	{/if}
	{#if changedWhileWaiting ?? formRefusal}
		<p class="text-sm text-destructive" role="alert" data-testid="journal-entry-form-refusal">
			{changedWhileWaiting ?? formRefusal}
		</p>
	{/if}
	{#if rateUnavailable}
		<div class="flex flex-wrap gap-2 text-sm" data-testid="journal-entry-rate-unavailable">
			<Button type="button" size="sm" variant="outline" onclick={fetchMissingMonth}>
				{i18nMsg('journal-entries-fx-fetch-month', 'Récupérer le mois')}
			</Button>
			<Button type="button" size="sm" variant="outline" onclick={keepManualForCurrency}>
				{i18nMsg('journal-entries-fx-keep-manual', 'Garder les cours comme cours saisis')}
			</Button>
		</div>
	{/if}

	<div
		class="flex items-center justify-between rounded-md border p-4 tabular-nums {balance.isBalanced
			? 'border-green-600 bg-green-50 dark:bg-green-950/30'
			: balance.totalDebit.gt(0) || balance.totalCredit.gt(0)
				? 'border-destructive bg-red-50 dark:bg-red-950/30'
				: 'border-border'}"
	>
		<div class="space-x-4 text-sm">
			<span>
				<strong>{i18nMsg('journal-entry-form-total-debit', 'Total débits :')}</strong>
				{formatNumber(balance.totalDebit)}
			</span>
			<span>
				<strong>{i18nMsg('journal-entry-form-total-credit', 'Total crédits :')}</strong>
				{formatNumber(balance.totalCredit)}
			</span>
			<span>
				<strong>{i18nMsg('journal-entry-form-diff', 'Différence :')}</strong>
				{formatNumber(balance.diff)}
			</span>
		</div>
		<div class="text-sm font-medium">
			{#if balance.isBalanced || balance.totalDebit.gt(0) || balance.totalCredit.gt(0)}
				<AccountingTooltip term="balanced">
					{#if balance.isBalanced}
						<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
						<span tabindex="0" class="text-green-700 dark:text-green-400 cursor-help">
							✓ {i18nMsg('journal-entry-form-balanced', 'Équilibré')}
						</span>
					{:else}
						<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
						<span tabindex="0" class="text-destructive cursor-help">
							✗ {i18nMsg('journal-entry-form-unbalanced', 'Déséquilibré')}
						</span>
					{/if}
				</AccountingTooltip>
			{:else}
				<!-- Formulaire vide (débit=0, crédit=0) : on n'instancie PAS
				     AccountingTooltip pour éviter un bouton bits-ui focusable
				     sans accessible name (WCAG 4.1.2). Placeholder invisible. -->
				<span aria-hidden="true" class="opacity-0">—</span>
			{/if}
		</div>
	</div>

	</fieldset>

	<!-- Story 53-1a — les avis de J5 (doublon probable) et J6 (issue inconnue). -->
	{#if phase === 'J5' && duplicate !== null}
		<SupplierInvoiceNotice
			testid="journal-entry-probable-duplicate"
			text={entryDuplicateText()}
			link={{
				href: `/journal-entries/${duplicate.journalEntryId}`,
				label: i18nMsg(
					'journal-entries-duplicate-existing',
					'Écriture n° { $number } du { $date }',
					{ number: duplicate.entryNumber, date: formatSwissDate(duplicate.entryDate) }
				),
				testid: 'journal-entry-duplicate-link'
			}}
		>
			<button
				type="button"
				class="rounded bg-primary px-3 py-1 text-sm text-primary-foreground"
				data-testid="journal-entry-confirm-not-duplicate"
				onclick={() => confirmDuplicate()}
			>
				{i18nMsg('journal-entries-duplicate-confirm', 'Ce n’est pas un doublon, enregistrer')}
			</button>
			<button
				type="button"
				class="rounded border px-3 py-1 text-sm"
				data-testid="journal-entry-modify-entry"
				onclick={() => modifyEntry()}
			>
				{i18nMsg('journal-entries-duplicate-edit', 'Modifier la saisie')}
			</button>
		</SupplierInvoiceNotice>
	{/if}
	{#if phase === 'J6'}
		<SupplierInvoiceNotice
			testid="journal-entry-unknown-outcome"
			text={i18nMsg(
				'journal-entries-unknown-outcome',
				'L’enregistrement a peut-être abouti. Vérifiez dans le journal si l’écriture existe avant de la saisir de nouveau.'
			)}
			link={{
				href: unknownOutcomeHref(kept?.payload.entryDate ?? entryDate),
				label: i18nMsg('journal-entries-unknown-outcome-link', 'Voir les écritures de cette date'),
				testid: 'journal-entry-unknown-outcome-link'
			}}
		>
			<button
				type="button"
				class="rounded border px-3 py-1 text-sm"
				data-testid="journal-entry-resume-entry"
				onclick={() => resumeEntry()}
			>
				{i18nMsg(
					'journal-entries-unknown-outcome-resume',
					'J’ai vérifié, elle n’existe pas — reprendre la saisie'
				)}
			</button>
		</SupplierInvoiceNotice>
	{/if}

	<div class="flex justify-end gap-2">
		<Button
			type="button"
			variant="outline"
			onclick={onCancel}
			disabled={submitting}
			data-testid="journal-entry-cancel"
		>
			{i18nMsg('journal-entry-form-cancel', 'Annuler')}
		</Button>
		{#if showSubmit}
			<Button type="button" onclick={handleSubmit} disabled={!canSubmit} data-testid="journal-entry-submit">
				<!-- #324 : deux appels à clé littérale (le moissonneur et le lint d'ownership
				     ne résolvent pas une clé calculée). Le repli est le même dans les deux modes. -->
				{#if isEdit}{i18nMsg('journal-entries-form-submit-edit', 'Valider')}{:else}{i18nMsg('journal-entry-form-submit', 'Valider')}{/if}
			</Button>
		{/if}
	</div>
</div>

<!-- Modale de confirmation de remplacement par l'Assistant TVA (Story 18-1c, 82-1b ;
     composant de dialogue du projet depuis la 78-3, #1655) : piège de focus, Échap et clic
     extérieur valent « Annuler ». Focus initial sur « Annuler » (premier tabulable). -->
<Dialog.Root
	open={pendingAssistant !== null}
	onOpenChange={(v) => {
		if (!v) settlePending(false);
	}}
>
	<Dialog.Content showCloseButton={false} class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('vat-purchase-replace-title', 'Remplacer le brouillon ?')}
			</Dialog.Title>
			<Dialog.Description>
				<!-- #1849 : `applyAssistant` remplace les lignes et le journal, et garde un libellé
				     déjà saisi ; la phrase le dit (elle annonçait « écrasera le brouillon »). -->
				{i18nMsg(
					'vat-purchase-replace-message',
					'Des lignes ou un libellé ont déjà été saisis. Continuer remplacera les lignes et le journal ; un libellé déjà saisi est gardé.'
				)}
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button type="button" variant="outline" onclick={() => settlePending(false)}>
				{i18nMsg('journal-entry-form-cancel', 'Annuler')}
			</Button>
			<Button type="button" onclick={confirmAssistantReplace}>
				{i18nMsg('vat-purchase-replace-confirm', 'Remplacer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
