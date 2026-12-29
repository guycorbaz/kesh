<!--
  Story 30-2b (#685, AC10 à AC12, AC14 à AC16, C-30-2-11) — LE formulaire de facture
  fournisseur.

  Extrait du formulaire en ligne de la liste (12-2, scan 12-4, projet 19-3) et du
  formulaire de complétion en ligne de la page d'import (12-5d), qui disparaissent :
  une définition au lieu de deux. La page `/supplier-invoices/new` l'affiche seul ou à
  côté du document.

  Trois modes, décidés par `document` **et** `hasDocument` (Story v017-4b, AC-23) :
  - **sans document** (`document === null && !hasDocument`) — tout se saisit, le scan
    navigateur 12.4 est proposé ;
  - **document sans QR** — tout se saisit (IBAN, référence, montant attendu compris),
    sans scan : le document est déjà sous les yeux. La page de complétion passe le
    document lui-même ; l'édition d'un brouillon qui a un document passe `document =
    null` et `hasDocument = true` (document sans QR, joint après coup, ou lien antérieur
    à la 0.17.0) ;
  - **document avec QR** — IBAN ou QR-IBAN, référence et montant attendu viennent du
    QR, affichés **en lecture seule** et absents du corps envoyé (le serveur refuse
    `QR_FIELDS_FROM_DOCUMENT`, C-30-2-9) ; le total TTC vivant est comparé au montant
    du QR ; pas de scan. L'édition ne passe le QR (`sourceDocument.qr`) que pour une
    facture **née de la complétion** de son document (`linkOrigin === 'completion'`).

  ⚠️ Le scan s'offre **si et seulement si `document === null && !hasDocument`** — jamais
  `!hasDocument` seul, qui le ferait réapparaître sur la page de complétion d'un document
  sans QR (`hasDocument` y vaut son défaut, `false`).

  Story v017-4b — `initial` (édition d'un brouillon) pré-remplit la saisie ; sa date de
  facture **prime** sur la règle « date vide avec un document » (#853). Le bouton dit
  « Enregistrer le brouillon » à la création, « Enregistrer » à l'édition. Les montants
  partent avec un point décimal (#830), le total vivant s'affiche aux décimales exactes
  (#835), une échéance antérieure à la date est signalée sous son champ et bloque
  l'envoi (#853).

  Fournisseur : les propositions reçues (`proposals`, calculées par la page) s'affichent
  avec leur motif et un bouton « Retenir » ; **aucune n'est présélectionnée** — la liste
  reste vide tant que l'utilisateur n'a ni retenu ni choisi (« un appariement propose,
  il ne crée jamais »). « Nouveau fournisseur » ouvre un panneau qui crée le contact
  sans quitter la saisie, puis le sélectionne.

  Un refus du serveur s'affiche **sans perdre la saisie** : `INVALID_PAYMENT_DETAILS`
  sous le champ nommé par `details.field`, les autres en tête (AC16).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess, notifyError, notifyWarning } from '$lib/shared/utils/notify';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { qrIbanHasValidQrIid } from '$lib/shared/utils/iban';
	import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
	import type { ContactResponse, StructuredAddress } from '$lib/features/contacts/contacts.types';
	// Story 37-3b (AC-4) : ni compte en devise, filtré ici, à l'entrée de la ligne (`SupplierInvoiceLine`).
	import {
		withoutForeignCurrency,
		type AccountResponse,
	} from '$lib/features/accounts/accounts.types';
	import type { VatRateResponse } from '$lib/features/vat-rates/vat-rates.types';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import type { ImportedSupplierInvoice } from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.types';
	import { scanQrSupplierInvoice } from './supplier-invoices.api';
	import { decodeQrFromImageFile, scanToPrefill } from './supplier-invoice-scan';
	import type { CreateSupplierInvoiceRequest } from './supplier-invoices.types';
	import type { SupplierProposal } from './supplier-proposals';
	import {
		amountMismatch,
		describeSubmitError,
		dueBeforeInvoiceDate,
		dueBeforeInvoiceDateMessage,
		emptyLine,
		firstLineNotInCentimes,
		firstLineUnitPriceProblem,
		formatLiveTotal,
		formLineFromResponse,
		alignVatRate,
		readableUnambiguousAmount,
		linesForServer,
		linesInvalid,
		paymentFields,
		codeSansImpotPrealable,
		emptyFormLine,
		formeDeLigne,
		firstVatOnlyWithoutDeclaredBase,
		linesWithRatesNotValidAtDate,
		ligneDuMiroir,
		vatAmountProblem,
		type SupplierFormLine,
		canConfirmFrom,
		canSubmitFrom,
		canWriteEntry,
		citedInvoiceLabel,
		duplicateRefusalText,
		readDuplicateRefusal,
		stateAfterRejection,
		type DuplicateRefusal,
		type RefusalNotice,
		type SupplierFormState,
		type SupplierInvoiceField,
		type SupplierInvoiceFormInitial,
	} from './supplier-invoice-form';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import SupplierInvoiceNotice from './SupplierInvoiceNotice.svelte';
	import { amountEntryPayload, amountEntryProblem } from '$lib/features/journal-entries/balance';
	import Big from 'big.js';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import { addDaysIso, hasSubCentime } from '$lib/features/invoices/invoice-helpers';
	import { todayLocal } from '$lib/features/open-items/open-items';
	import { distinctVatRates } from '$lib/features/vat-rates/vat-rates.distinct';
	// Story tva1-2b (#395, AC-3) : le chargeur daté, par son fichier (les options de taux sont
	// rendues par `SupplierInvoiceLine`, Story 85-7b).
	import { TauxALaDate } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	import SupplierCreatePanel from './SupplierCreatePanel.svelte';
	// Story 85-7b (AC-1 à AC-10, AC-14, AC-15) — la convention, le code des lignes, le miroir.
	import { tick, untrack } from 'svelte';
	import { VatEntry } from '$lib/features/journal-entries/vat-entry.svelte';
	import { showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import { codeOffertALaMethode, codesDAchat } from '$lib/features/vat-codes/vat-code-select';
	import type { VatCodeProposal } from '$lib/features/vat-codes/vat-codes.types';
	import { decisionDeProposition, tauxDuCodeALaDate } from '$lib/features/invoices/invoice-vat-code';
	import SupplierInvoiceLine from './SupplierInvoiceLine.svelte';
	// Story 87-1b (AC-6, site 6) — la mention du mode reçu, au `statusNow` du formulaire.
	import VatReceivedNotice from '$lib/features/vat-settings/VatReceivedNotice.svelte';
	import { afficheMentionRecu } from '$lib/features/vat-settings/vat-received';
	import { totauxAchat } from './purchase-totals';
	import VatMethodNotice from '$lib/features/vat-settings/VatMethodNotice.svelte';
	import { parTdfn } from '$lib/features/vat-settings/tdfn-method';

	/**
	 * Story v017-4b (validation P3, F8 ; P4, F3) — les **douze** champs du document que
	 * le formulaire lit : un `ImportedSupplierInvoice` les contient (complétion), l'objet
	 * `sourceDocument.qr` d'une facture aussi (édition).
	 */
	type FormDocument = Pick<
		ImportedSupplierInvoice,
		| 'creditorIban'
		| 'isQrIban'
		| 'referenceValue'
		| 'amount'
		| 'currency'
		| 'creditorName'
		| 'creditorAddressType'
		| 'creditorLine1'
		| 'creditorLine2'
		| 'creditorPostalCode'
		| 'creditorTown'
		| 'creditorCountry'
	>;

	interface Props {
		/** Fournisseurs de la liste déroulante ; un fournisseur retenu ou créé y est ajouté. */
		suppliers: ContactResponse[];
		expenseAccounts: AccountResponse[];
		/**
		 * Story tva1-2b (#395, AC-3) — la liste des taux de la date initiale du formulaire,
		 * chargée par la page ; le formulaire la recharge ensuite à sa date.
		 */
		vatRates: VatRateResponse[];
		projects: ProjectResponse[];
		/** Le document à côté duquel la facture se crée (ou son QR, à l'édition), ou `null`. */
		document: FormDocument | null;
		/** Fournisseurs proposés (document avec QR seulement), jamais présélectionnés. */
		proposals: SupplierProposal[];
		/** Enregistre ; rejette avec l'erreur de l'API, la saisie restant intacte. */
		onSubmit: (req: CreateSupplierInvoiceRequest) => Promise<void>;
		/**
		 * Story v017-4b (AC-23) — la facture a un document, même si `document` est `null`
		 * (édition d'un brouillon dont le document n'impose rien) : le scan est caché.
		 * Défaut `false` : la page de création et celle de complétion ne la passent pas.
		 */
		hasDocument?: boolean;
		/** Story v017-4b (AC-23) — le brouillon édité, ou `null` à la création. */
		initial?: SupplierInvoiceFormInitial | null;
		/**
		 * Story 48-12b (E6, variante « modification ») — l'identifiant de la facture
		 * éditée : le lien de l'avis d'issue inconnue mène à sa fiche.
		 *
		 * ⛔ **Obligatoire dès que `initial` est donné** (revue P1, B3) : sans lui, l'avis E6
		 * mêlerait le texte et le bouton de la variante « modification » au lien de la
		 * variante « création ». Seule la page d'édition passe `initial`, et elle passe
		 * `invoiceId={invoice.id}`.
		 */
		invoiceId?: number | null;
		/**
		 * Story 48-12b (D2bis) — la page de complétion relit le document après un refus
		 * (`IMPORT_NOT_PENDING_COMPLETION` ou issue inconnue) et rend ce qu'elle a vu ;
		 * Story 73-1c (#986) — la page d'édition relit la facture après un refus de version
		 * (`OPTIMISTIC_LOCK_CONFLICT`, `ILLEGAL_STATE_TRANSITION`). `null` pour tout autre
		 * refus, que le formulaire traite seul. Appelée dans un `try/catch` : si elle lève,
		 * l'issue est inconnue (E6) — la page capture donc l'échec de sa relecture et rend
		 * `null`.
		 */
		onRefusal?: (err: unknown) => Promise<RefusalNotice | null>;
		/** Story 48-12b (D2bis, E9) — la pièce est déjà enregistrée : formulaire figé. */
		locked?: boolean;
	}

	let {
		suppliers = $bindable(),
		expenseAccounts,
		vatRates,
		projects,
		document,
		proposals,
		onSubmit,
		hasDocument = false,
		initial = null,
		invoiceId = null,
		onRefusal,
		locked = false,
	}: Props = $props();

	/**
	 * Story 48-12b (D1, table A) — l'état du formulaire. `locked` (posé par la page de
	 * complétion) fige en E9, en plus de l'état propre au formulaire.
	 */
	let formState = $state<SupplierFormState>('E1');
	const effectiveState = $derived<SupplierFormState>(locked ? 'E9' : formState);
	/** Figé : aucun contrôle qui écrit la saisie n'est actif (`<fieldset disabled>`). */
	const frozen = $derived(!canWriteEntry(effectiveState));
	/** Le refus de doublon affiché (E4, E5), avec la facture citée. */
	let duplicate = $state<DuplicateRefusal | null>(null);
	/**
	 * L'avis qui fige le formulaire (E9) : la pièce déjà enregistrée comme facture
	 * (`completed`, page de complétion), la facture éditée qui porte déjà la saisie
	 * (`already-saved`) ou qui n'est plus un brouillon (`not-draft`) — Story 73-1c (#986).
	 */
	let frozenNotice = $state<{
		kind: 'completed' | 'already-saved' | 'not-draft';
		invoiceId: number;
	} | null>(null);
	/**
	 * Story 73-1c (#986, D3, D8) — les champs qui diffèrent entre la facture relue et la
	 * saisie envoyée (E7, saisie modifiable), **noms seuls**, jamais une valeur ; `null`
	 * hors de cet avis. Effacé à l'envoi suivant.
	 */
	let changedFields = $state<SupplierInvoiceField[] | null>(null);
	/**
	 * L'instantané du corps envoyé, formé AVANT l'`await` : c'est lui, et lui seul, que
	 * renvoie la confirmation (avec `confirmNotDuplicate: true`).
	 */
	let keptReq: CreateSupplierInvoiceRequest | null = null;

	/** Le document porte un QR : coordonnées de paiement verrouillées (AC11). */
	const qrLocked = $derived(document !== null && document.creditorIban !== null);
	/** Montant du QR, cible du total TTC (`null` sans QR ou montant ouvert). */
	const target = $derived(qrLocked ? (document?.amount ?? null) : null);
	/** Story v017-4b (AC-23, M35) : le scan, seulement sans aucun document. */
	const scanOffered = $derived(document === null && !hasDocument);

	/**
	 * La saisie de départ — Story v017-4b. Lue UNE fois, au montage (le formulaire ne se
	 * resynchronise pas : la saisie appartient ensuite à l'utilisateur).
	 * - `initial` (édition) : la facture relue ; sa date prime ;
	 * - sinon, la date du jour, **locale** (`todayLocal`, non la date UTC qui serait la
	 *   veille entre minuit et 1 h ou 2 h en Suisse). v0172-correctifs (#885,
	 *   C-v0172b-15) : avec un document, elle est **proposée et marquée « à vérifier »**
	 *   (`dateToVerify`) — la 0.17.0 (#853) la laissait vide, la date du jour n'étant
	 *   presque jamais celle d'une facture reçue ; l'avis le dit désormais, sans bloquer.
	 *   L'échéance, elle, est calculée par `dueFollows` ci-dessous.
	 */
	function startState() {
		const today = todayLocal();
		const init = initial;
		if (init === null) {
			return {
				contactId: null as number | null,
				number: '',
				invoiceDate: today,
				dueDate: '',
				iban: '',
				reference: '',
				expectedAmount: '',
				projectId: null as number | null,
				lines: [emptyLine()],
				// v0172 (#885) : à la création, la date est « à vérifier » à côté d'un
				// document, et l'échéance suit la date.
				dateToVerify: document !== null || hasDocument,
				dueFollows: true,
			};
		}
		return {
			contactId: init.contactId as number | null,
			number: init.supplierInvoiceNumber ?? '',
			invoiceDate: init.invoiceDate,
			dueDate: init.dueDate ?? '',
			iban: init.creditorQrIban ?? init.creditorIban ?? '',
			reference: init.paymentReference ?? '',
			// Revue P1 (B-8) : lisible comme le prix (`100.0000` → `100.00`). Story 36-18a
			// (D2) : jamais ambigu (`1.2340` gardé, non `1.234`).
			expectedAmount:
				init.expectedPaymentAmount == null
					? ''
					: readableUnambiguousAmount(init.expectedPaymentAmount, 2),
			projectId: init.projectId,
			lines:
				init.lines.length > 0
					? init.lines.map((l) => formLineFromResponse(l, vatRates))
					: [emptyLine()],
			// v0172 (#885) : à l'édition, ni avis ni échéance qui suit.
			dateToVerify: false,
			dueFollows: false,
		};
	}
	const start = startState();
	/**
	 * Story 85-7b (AC-1, C-7b-4) — la convention choisie : `null` à la création et à la complétion
	 * (elle suit l'année de la date tant que l'utilisateur n'a pas touché la bascule) ; à l'édition,
	 * celle du brouillon relu, **jamais** recopiée de l'année.
	 */
	// svelte-ignore state_referenced_locally
	let pricesChoice = $state<boolean | null>(initial !== null ? (initial.pricesIncludeVat ?? false) : null);

	let fContactId = $state<number | null>(start.contactId);
	let fNumber = $state(start.number);
	let fInvoiceDate = $state(start.invoiceDate);
	let fDueDate = $state(start.dueDate);
	let fIban = $state(start.iban);
	let fReference = $state(start.reference);
	let fExpectedAmount = $state(start.expectedAmount);
	let fProjectId = $state<number | null>(start.projectId);
	let fLines = $state<SupplierFormLine[]>(start.lines);

	/**
	 * Story tva1-2b (#395, AC-3, C-2-9) — la liste des taux suit la date de la facture. La
	 * page charge la liste de la date initiale (prop `vatRates`) ; le formulaire la tient
	 * dans le chargeur daté, posée à sa date initiale, et la recharge — par le store — au
	 * montage (servie par le cache) et quand la date change et devient valide (jamais
	 * pendant la frappe ; réponses périmées ignorées ; un rechargement qui échoue garde la
	 * liste). Aucun refus de taux à l'écran : le serveur n'en a pas (tva1-2a, AC-8).
	 */
	// svelte-ignore state_referenced_locally
	const taux = new TauxALaDate({
		liste: vatRates,
		date: estDateStockable(start.invoiceDate) ? start.invoiceDate : null,
	});
	$effect(() => {
		taux.charger(fInvoiceDate);
	});

	/**
	 * Revue P1 (E-7) — les taux des lignes qui ne sont pas dans la liste affichée : proposés
	 * quand même, sans quoi le `<select>` les afficherait vides alors que le total vivant et
	 * l'envoi les emploient. tva1-2b (validation P2, M-2) : **dérivés** des lignes COURANTES
	 * et de la liste COURANTE — après un rechargement à une autre date, une ligne dont le
	 * taux n'est plus dans la liste (8,10 quand la date passe en 2023) reste proposée,
	 * marquée « (non valide au …) ». Le taux `'0'` est porté par l'option fixe `0 %`, jamais
	 * par une option marquée (validation P8, L-3).
	 */
	const extraRates = $derived(
		fLines
			.map((l) => l.vatRate)
			.filter((r, i, all) => r !== '0' && all.indexOf(r) === i)
			.filter((r) => !taux.liste.some((v) => v.rate === r)),
	);
	/**
	 * Après un rechargement, une ligne dont le taux est la MÊME valeur décimale qu'une option
	 * de la nouvelle liste (`7.7000` et `7.70`) prend l'écriture de l'option, comme à
	 * l'ouverture (`formLineFromResponse`) : sans quoi le `<select>` ne la trouverait pas.
	 * Ce n'est jamais un autre taux.
	 */
	$effect(() => {
		const liste = taux.liste;
		for (const l of fLines) {
			const aligne = alignVatRate(l.vatRate, liste);
			if (aligne !== l.vatRate && l.vatRate !== '' && aligne !== '0') l.vatRate = aligne;
		}
	});

	// =========================================================================
	// Story 85-7b (AC-1 à AC-5, C-7b-4, C-7b-6) — la TVA du formulaire : statut et codes à la date
	// de la pièce par **une** instance de `VatEntry` (celle de l'écriture et de la facture client,
	// réemployée), la convention HT / TTC, la colonne *Code*, la proposition par ligne (`_uid`).
	// =========================================================================

	/** Les lectures TVA en vol (statut, codes, propositions) : l'envoi les attend (AC-1, AC-4). */
	const inflight = new Set<Promise<void>>();
	function trackInflight(p: Promise<unknown>) {
		const done = p.then(
			() => undefined,
			() => undefined,
		);
		inflight.add(done);
		void done.finally(() => inflight.delete(done));
	}
	const vat = new VatEntry(trackInflight);
	/** Les codes de la date, liste complète (le genre d'un code fait la forme d'une ligne). */
	const codesDeLaDate = $derived(vat.codes.etat === 'loaded' ? vat.codes.liste : []);
	/** Les codes de la date reçus pour la date du champ. */
	const codesAJour = $derived(vat.codes.etat === 'loaded' && vat.codes.date === fInvoiceDate);
	const carriesCode = $derived(fLines.some((l) => l.vatCodeId !== null));
	/** AC-2 : la colonne *Code*, par le prédicat partagé ; toujours si une ligne porte un code. */
	const showVatColumn = $derived(
		carriesCode ||
			(vat.codes.etat === 'loaded' &&
				showVatCodeField({
					carriesCode,
					hasActiveCode: vat.codes.liste.some((c) => c.active),
					registration: vat.registration,
				})),
	);
	/** Le statut de la date du champ, s'il est reçu (sinon celui d'une date d'avant : ignoré). */
	const statusNow = $derived(
		vat.statusState === 'ok' && vat.status !== null && vat.status.date === fInvoiceDate ? vat.status : null,
	);
	const vatMethod = $derived(statusNow?.subject ? (statusNow.setting?.method ?? null) : null);
	/**
	 * Story 86-4b (AC-1, AC-7) — la date est en TDFN ou au taux forfaitaire convenus : avis de méthode,
	 * et l'inventaire de C-7b-13 (parts déductible et non déductible, impôt sur les acquisitions)
	 * masqué ; aucun calcul neuf, le miroir `purchase-totals.ts` rend les mêmes net, TVA et brut.
	 */
	const enTdfn = $derived(parTdfn(statusNow));
	/** AC-1 : la convention de l'année de la date (`false` sans réglage ou hors assujettissement). */
	const conventionDeLAnnee = $derived(statusNow?.setting?.pricesIncludeVat ?? false);
	/** AC-1, C-7b-4 : ce qui s'affiche est ce qui part. */
	const pricesIncludeVat = $derived(pricesChoice ?? conventionDeLAnnee);
	/** L'état de la convention suivie (création) : lue, en vol, en échec, ou date absente. */
	const conventionState = $derived.by<'chosen' | 'no-date' | 'error' | 'pending' | 'read'>(() => {
		if (pricesChoice !== null) return 'chosen';
		if (!estDateStockable(fInvoiceDate)) return 'no-date';
		if (statusNow !== null) return 'read';
		return vat.statusState === 'error' ? 'error' : 'pending';
	});

	// La garde de date est ici (comme le formulaire de facture) : `estDateStockable` refuse le vide
	// et l'année à moitié tapée.
	$effect(() => {
		const d = fInvoiceDate;
		untrack(() => {
			if (estDateStockable(d)) vat.loadStatus(d);
		});
	});
	$effect(() => {
		const d = fInvoiceDate;
		const besoin = vat.registration === 'registered' || vat.registration === 'unknown' || carriesCode;
		untrack(() => {
			if (besoin && estDateStockable(d)) vat.loadCodes(d);
		});
	});

	/** AC-5 : une ligne ordinaire codée prend le taux de son code à la date (lecture seule). */
	$effect(() => {
		if (!codesAJour) return;
		for (const l of fLines) {
			if (l.vatCodeId === null || formeDeLigne(l, codesDeLaDate) !== 'ordinary') continue;
			const t = tauxDuCodeALaDate(l.vatCodeId, codesDeLaDate);
			if (t.etat !== 'du-code') continue;
			let meme = false;
			try {
				meme = new Big(l.vatRate || '0').eq(new Big(t.taux));
			} catch {
				meme = false;
			}
			if (!meme) l.vatRate = t.taux;
		}
	});

	/** Une ligne au code choisi ou relu, ou de TVA seule, n'est jamais touchée par une proposition. */
	function estProposable(l: SupplierFormLine): boolean {
		return l._kind === 'ordinary' && l._codeSource !== 'chosen' && l._codeSource !== 'read';
	}

	/**
	 * AC-4 — demande la proposition de la ligne `l` : contexte d'achat (la requête de
	 * l'enregistrement), compte de charge requis ; sans compte, sans date ou sans codes reçus pour
	 * la date, rien ; jamais pour une ligne de TVA seule.
	 */
	function requestProposal(l: SupplierFormLine | undefined) {
		if (!l || !estProposable(l)) return;
		const uid = l._uid;
		if (!showVatColumn || !codesAJour || !estDateStockable(fInvoiceDate) || !l.expenseAccountId) {
			vat.cancel(uid);
			return;
		}
		const d = fInvoiceDate;
		vat.propose(uid, l.expenseAccountId, d, (r) => onProposal(uid, d, r), { context: 'purchase_document' });
	}

	/**
	 * Une réponse de proposition (AC-4, C-7a-15) : placée avec sa provenance si son taux égale celui
	 * de la ligne, sinon « non appliquée » ; une ligne supprimée (`_uid` absent) ou une date changée
	 * ignore la réponse ; `acquisitionCodeId` passe au sélecteur, jamais posé ; un code sans impôt
	 * préalable n'est jamais placé sur une ligne qui porte une TVA saisie (85-7a P5).
	 */
	function onProposal(uid: number, d: string, r: VatCodeProposal | null) {
		if (!(canWriteEntry(effectiveState) || attenteDesLectures) || d !== untrack(() => fInvoiceDate)) return;
		const l = fLines.find((x) => x._uid === uid);
		if (!l || !estProposable(l)) return;
		l._acquisitionCodeId = r?.acquisitionCodeId ?? null;
		// Revue P3 MEDIUM-1 : la règle de méthode du sélecteur vaut pour la proposition (un code
		// non offert à la méthode de la date n'est jamais placé).
		const offerts = codesDAchat(codesDeLaDate).filter((c) => codeOffertALaMethode(c, r?.method ?? null));
		let decision = decisionDeProposition(r, offerts, l.vatRate);
		const propose = decision.genre === 'aucune' ? null : decision.vatCodeId;
		if (propose !== null && codeSansImpotPrealable(offerts.find((c) => c.id === propose))) {
			// Une saisie illisible compte comme une TVA portée : le doute ne place rien.
			const tva = l.vatAmountInput.trim();
			const lue = tva === '' ? null : amountEntryPayload(tva);
			const porteUneTva = tva !== '' && (lue === null || new Big(lue).gt(0));
			if (porteUneTva) decision = { genre: 'aucune' };
		}
		// Revue P1 M3 (Q-7b-3) : le taux par défaut d'une ligne neuve (0) n'est pas une décision ; tant
		// que l'utilisateur ne l'a pas touché, la proposition se place et la ligne prend le taux de son
		// code à la date (effet de l'AC-5). Un taux choisi garde la règle de compatibilité (C-7a-15).
		if (decision.genre === 'non-posee' && !l._rateTouched && r?.source) {
			decision = { genre: 'placer', vatCodeId: decision.vatCodeId, provenance: r.source };
		}
		if (decision.genre === 'placer') {
			l.vatCodeId = decision.vatCodeId;
			l._codeSource = 'proposed';
			l._provenance = decision.provenance;
			l._proposalNotApplied = null;
		} else {
			if (l._codeSource === 'proposed') {
				l.vatCodeId = null;
				l._codeSource = undefined;
				l._provenance = null;
			}
			l._proposalNotApplied =
				decision.genre === 'non-posee' ? { vatCodeId: decision.vatCodeId, rate: decision.rate } : null;
		}
	}

	/** Le choix de l'utilisateur (sélecteur, « Appliquer ») : jamais remplacé par une proposition. */
	function chooseCode(l: SupplierFormLine, codeId: number | null) {
		if (!canWriteEntry(effectiveState)) return;
		vat.cancel(l._uid);
		l.vatCodeId = codeId;
		l._codeSource = codeId === null ? undefined : 'chosen';
		l._provenance = null;
		l._proposalNotApplied = null;
		ratesMarked = ratesMarked.filter((u) => u !== l._uid);
	}

	/** Le compte de charge a changé : la proposition se redemande (AC-4). */
	function onAccountChange(l: SupplierFormLine, id: number) {
		l.expenseAccountId = id;
		requestProposal(l);
	}

	// À l'arrivée des codes d'une date (ouverture d'un brouillon, changement de date, colonne qui
	// apparaît) : les lignes ordinaires sans code ou au code proposé sont (re)proposées.
	$effect(() => {
		const pret = showVatColumn && codesAJour;
		void fInvoiceDate;
		untrack(() => {
			if (!pret) return;
			for (const l of fLines) requestProposal(l);
		});
	});

	/** AC-10 : le total vivant, par le miroir (lignes, Σ). */
	const totaux = $derived(
		totauxAchat(
			pricesIncludeVat,
			fLines.map((l) => ligneDuMiroir(l, codesDeLaDate)),
		),
	);
	/** AC-10 : le brut des lignes diffère-t-il du montant du QR ? */
	const ecartAuQr = $derived(amountMismatch(fLines, target, codesDeLaDate, pricesIncludeVat));
	/** Les taux de la liste de la date, valeurs distinctes (options du `<select>`). */
	const tauxDeLaListe = $derived(distinctVatRates(taux.liste).map((r) => r.rate));

	/** AC-1, AC-4 : l'envoi attend les lectures en vol ; une proposition qui arrive alors se place. */
	let attenteDesLectures = false;
	/** AC-14 : les lignes (par `_uid`) marquées par `VAT_RATE_NOT_VALID_AT_DATE`. */
	let ratesMarked = $state<number[]>([]);
	/** AC-9 : le garde de la valeur déclarée a refusé l'envoi (message sous le champ). */
	let declaredBaseRefused = $state(false);
	let formEl = $state<HTMLFormElement | null>(null);

	/** Place le focus sur un champ d'une ligne (AC-9, AC-14), après le rendu. */
	async function focusLineField(index: number, field: 'code' | 'vat' | 'amount' | 'declared' | 'rate') {
		await tick();
		const ligne = formEl?.querySelectorAll<HTMLElement>('[data-testid="supplier-invoice-line"]')[index];
		const selecteur: Record<typeof field, string> = {
			code: 'input[role="combobox"]',
			vat: '[data-testid="supplier-invoice-line-vat-amount"]',
			amount: '[data-testid="supplier-invoice-line-unit-price"]',
			declared: '[data-testid="supplier-invoice-line-declared-base"]',
			rate: '[data-testid="supplier-invoice-line-vat"]',
		};
		ligne?.querySelector<HTMLElement>(selecteur[field])?.focus();
	}

	/**
	 * v0172-correctifs (#885, C-v0172b-15) — à la création à côté d'un document, la date
	 * proposée (le jour même) est « à vérifier » : un avis visible le dit sous le champ
	 * jusqu'à ce que l'utilisateur la modifie ou la confirme. Il ne bloque pas l'envoi.
	 */
	let dateToVerify = $state(start.dateToVerify);
	/**
	 * v0172-correctifs (#885, C-v0172b-16) — à la création, l'échéance **suit** la date :
	 * date + délai de paiement du fournisseur choisi (`defaultPaymentTermsDays`), ou la
	 * date elle-même sans délai ni fournisseur ; vide si la date l'est. Une saisie dans le
	 * champ échéance l'arrête pour de bon. À l'édition, elle ne suit jamais.
	 */
	let dueFollows = $state(start.dueFollows);
	$effect(() => {
		if (!dueFollows) return;
		// Story 48-12b (relevé C, C3) — défense en profondeur : hors d'un état de saisie,
		// l'effet n'écrit pas l'échéance (il peut courir pendant un gel, par C2).
		if (!canWriteEntry(effectiveState)) return;
		if (!fInvoiceDate) {
			fDueDate = '';
			return;
		}
		const days = suppliers.find((s) => s.id === fContactId)?.defaultPaymentTermsDays ?? null;
		fDueDate = days != null ? addDaysIso(fInvoiceDate, days) : fInvoiceDate;
	});

	/**
	 * Story 36-18a (#1172, D7) — le montant attendu saisi à la main (sans QR) : ambigu
	 * (« 1.250 ») ou illisible, signalé sous le champ en direct ; l'envoi s'arrête dessus.
	 */
	const expectedAmountProblem = $derived(qrLocked ? null : amountEntryProblem(fExpectedAmount.trim()));

	/** Story v017-4b (#853) — l'échéance précède la date : signalée en direct. */
	const dueBefore = $derived(dueBeforeInvoiceDate(fInvoiceDate, fDueDate));
	/** Le refus serveur de l'échéance, affiché au même endroit (effacé à la saisie). */
	let dueServerError = $state('');
	let dateError = $state('');

	// Scan navigateur (Story 12.4), proposé seulement sans document.
	let scanning = $state(false);
	let scanFileInput = $state<HTMLInputElement | null>(null);
	/** L'IBAN affiché vient d'un scan de QR-IBAN : sa référence QRR lui est liée. */
	let scannedQrIban = $state(false);
	let scannedCurrency = $state('');
	let scannedCreditorName = $state('');

	let showNewSupplier = $state(false);
	/** Un envoi (E2) ou la relecture du document (E8) est en cours : « Enregistrer » dit « … ». */
	const saving = $derived(effectiveState === 'E2' || effectiveState === 'E8');
	let formError = $state('');
	/**
	 * Story 36-18a (revue P1, A1 ; revue P2, R3 ; revue P3, R1) — le refus d'envoi d'un
	 * **montant** (montant attendu ou prix d'une ligne, ambigu ou illisible ; ligne qui n'est pas
	 * au centime), affiché dans le même bandeau que `formError` mais tenu à part : la saisie du
	 * prix ou du montant attendu n'efface que lui, jamais un refus sans rapport (fournisseur,
	 * lignes incomplètes, serveur).
	 */
	let amountError = $state('');
	/**
	 * #1214 — à qui est le refus de montant : le montant attendu, ou la ligne de ce `_uid`. Seule
	 * la saisie du champ ou de la ligne en cause l'efface.
	 */
	let amountErrorOwner = $state<'expected' | number | null>(null);

	function clearAmountError(owner: 'expected' | number) {
		if (amountErrorOwner === owner) amountError = '';
	}
	let ibanError = $state('');
	let referenceError = $state('');
	/**
	 * Story v017-3b (#687) — un refus serveur qui désigne une ligne. Story 85-7b (AC-14) : rangé par
	 * `_uid` (une ligne supprimée ne décale rien), avec le champ en cause (`field`, où va le focus).
	 */
	let lineServerError = $state<{
		uid: number;
		message: string;
		field: 'code' | 'vat' | 'amount' | 'declared' | null;
	} | null>(null);

	/** Adresse pré-remplie du panneau : QR de type `S` seulement (C-30-2-8). */
	const prefillAddress = $derived<StructuredAddress | null>(
		qrLocked && document?.creditorAddressType === 'S'
			? {
					street: document.creditorLine1 ?? '',
					building: document.creditorLine2 ?? '',
					postalCode: document.creditorPostalCode ?? '',
					city: document.creditorTown ?? '',
					country: document.creditorCountry ?? 'CH',
				}
			: null,
	);

	function addLine() {
		const l = emptyLine();
		fLines = [...fLines, l];
	}

	/**
	 * Story 85-7b (AC-9, C-7b-7) — *Ajouter une ligne de TVA d'importation* : une ligne de TVA seule,
	 * dans la page (aucune fenêtre), valeur déclarée encore vide — le garde la refusera à l'envoi.
	 */
	function addVatOnlyLine() {
		fLines = [...fLines, emptyFormLine('vat_only')];
	}

	/** Story 85-7b (AC-4) : la proposition en vol de la ligne retirée est périmée par son `_uid`. */
	function removeLine(uid: number) {
		vat.cancel(uid);
		fLines = fLines.filter((l) => l._uid !== uid);
		ratesMarked = ratesMarked.filter((u) => u !== uid);
		if (lineServerError?.uid === uid) lineServerError = null;
		// #1214 : les numéros cités par un refus de ligne ne valent plus.
		if (typeof amountErrorOwner === 'number') amountError = '';
	}

	/** Ajoute le contact à la liste s'il n'y est pas, puis le sélectionne. */
	function select(contact: ContactResponse) {
		if (!suppliers.some((s) => s.id === contact.id)) {
			suppliers = [...suppliers, contact].sort((a, b) => a.name.localeCompare(b.name));
		}
		fContactId = contact.id;
	}

	function onSupplierCreated(contact: ContactResponse) {
		// Story 48-12b (relevé C, C2) — hors d'un état de saisie, le contact entre dans la
		// liste (il existe au serveur) mais n'est pas sélectionné. Défense en profondeur
		// depuis la Story 118-3 : *Annuler* est inactif pendant la création, et la facture ne
		// s'enregistre pas tant que le panneau est ouvert.
		if (!canWriteEntry(effectiveState)) {
			if (!suppliers.some((s) => s.id === contact.id)) {
				suppliers = [...suppliers, contact].sort((a, b) => a.name.localeCompare(b.name));
			}
			showNewSupplier = false;
			notifyWarning(
				i18nMsg(
					'supplier-invoices-new-supplier-created-not-selected',
					'Fournisseur créé, non sélectionné.',
				),
			);
			return;
		}
		select(contact);
		showNewSupplier = false;
		notifySuccess(
			i18nMsg('supplier-invoices-new-supplier-created', 'Fournisseur créé et sélectionné.'),
		);
	}

	/**
	 * Story 118-3 (#1358, D5) — *Retenir*, dans l'avis d'une création sans réponse : ce
	 * fournisseur est déjà enregistré, l'utilisateur le désigne. Aucun message : « Fournisseur
	 * créé » serait faux. Hors d'un état de saisie, le panneau se ferme seulement (défensif : il
	 * est alors désactivé avec le reste du formulaire).
	 */
	function onSupplierRetained(contact: ContactResponse) {
		if (canWriteEntry(effectiveState)) select(contact);
		showNewSupplier = false;
	}

	/** Décodage jsQR (navigateur) → parse backend → pré-remplissage (Story 12.4). */
	async function onScanFile(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = ''; // autoriser le re-scan du même fichier
		if (!file) return;
		// Garde-fou taille (LOW-3) : une photo brute peut geler le décodage canvas.
		if (file.size > 15 * 1024 * 1024) {
			notifyError(i18nMsg('supplier-invoices-scan-too-large', 'Image trop volumineuse (max 15 Mo).'));
			return;
		}
		scanning = true;
		formError = '';
		amountError = '';
		try {
			const spc = await decodeQrFromImageFile(file);
			if (!spc) {
				notifyWarning(i18nMsg('supplier-invoices-scan-no-qr', 'Aucun QR-code détecté sur cette image.'));
				return;
			}
			const p = scanToPrefill(await scanQrSupplierInvoice(spc));
			// Story 48-12b (relevé C, C1) — défense en profondeur : « Enregistrer » est
			// inactif pendant un scan, si bien qu'aucun chemin d'interface ne fait résoudre
			// un scan hors d'un état de saisie ; s'il se résolvait là, il n'écrirait rien.
			if (!canWriteEntry(effectiveState)) {
				notifyWarning(
					i18nMsg(
						'supplier-invoices-scan-ignored',
						'Lecture du QR ignorée : le formulaire n’était plus en saisie.',
					),
				);
				return;
			}
			scannedQrIban = p.creditorQrIban !== '';
			fIban = p.creditorQrIban || p.creditorIban;
			fReference = p.paymentReference;
			// Story 36-18a (revue P1, B3 = E2) — le montant lu du QR par le serveur, jamais
			// pré-rempli sous une forme ambiguë : un QR hors norme à trois décimales (« 1.250 »,
			// que le parseur accepte) se montre `1.25`, non refusé comme ambigu.
			fExpectedAmount =
				p.expectedAmount === '' ? '' : readableUnambiguousAmount(p.expectedAmount, 2);
			scannedCurrency = p.currency;
			scannedCreditorName = p.creditorName;
			notifySuccess(i18nMsg('supplier-invoices-scan-ok', 'QR-facture lue — coordonnées pré-remplies.'));
		} catch (err) {
			notifyError(
				(isApiError(err) && err.message) ||
					i18nMsg('supplier-invoices-scan-failed', 'Impossible de lire cette image.'),
			);
		} finally {
			scanning = false;
		}
	}

	/**
	 * Un montant du QR, aux décimales exactes (Story v017-4b, #835 : la même lecture que
	 * le total vivant, `formatExactAmount`).
	 */
	function fmt(amount: string | null): string {
		if (!amount) return '—';
		return formatExactAmount(amount) || amount;
	}

	/**
	 * Story 48-12b (table A) — l'envoi ordinaire, depuis E1, E4, E7 seulement, sans scan
	 * en cours et panneau « nouveau fournisseur » fermé. Garde **synchrone** : deux
	 * événements `submit` émis avant le rendu n'envoient qu'une requête (le second trouve
	 * E2). Gestionnaire du `<form>` : il ne lit jamais de drapeau de son argument.
	 */
	async function submit() {
		if (!canSubmitFrom(effectiveState) || scanning || showNewSupplier) return;
		formError = '';
		amountError = '';
		ibanError = '';
		referenceError = '';
		dateError = '';
		dueServerError = '';
		lineServerError = null;
		ratesMarked = [];
		if (!fContactId) {
			formError = i18nMsg('supplier-invoices-err-supplier', 'Sélectionnez un fournisseur.');
			return;
		}
		// Story v017-4b (#853, AC-24 (b), validation P1, F8) — une date vide a SON message,
		// sous le champ, et non celui des lignes.
		if (!fInvoiceDate.trim()) {
			// Revue P1 (E-6) : sans document, le message ne parle pas d'un document.
			dateError =
				document !== null || hasDocument
					? i18nMsg(
							'supplier-invoices-err-invoice-date',
							'Saisissez la date de la facture, telle qu’imprimée sur le document.',
						)
					: i18nMsg('supplier-invoices-err-invoice-date-plain', 'Saisissez la date de la facture.');
			return;
		}
		// L'échéance antérieure : déjà signalée sous son champ, elle bloque l'envoi.
		if (dueBefore) return;
		// Story 36-18a (#1172, D7) — le montant attendu ambigu ou illisible (sans QR) :
		// signalé sous son champ, il bloque l'envoi, avant les lignes.
		if (expectedAmountProblem !== null) {
			amountError = amountEntryMessage(expectedAmountProblem, 4);
			amountErrorOwner = 'expected';
			return;
		}
		// Story 36-18a (#1159, D6) — la première ligne au prix ambigu ou illisible, nommée,
		// AVANT `linesInvalid` : son message dit comment écrire le prix.
		const priceProblem = firstLineUnitPriceProblem(fLines);
		if (priceProblem !== null) {
			amountErrorOwner = fLines[priceProblem.index]._uid;
			amountError =
				priceProblem.problem === 'ambiguous'
					? i18nMsg(
							'supplier-invoices-err-line-unit-price-ambiguous',
							"Ligne { $line } : prix unitaire ambigu — écrivez 1'250 pour mille deux cent cinquante francs, ou 1.25 pour un franc vingt-cinq.",
							{ line: priceProblem.index + 1 },
						)
					: i18nMsg(
							'supplier-invoices-err-line-unit-price-unreadable',
							"Ligne { $line } : prix unitaire illisible — chiffres, apostrophe des milliers (1'250), point ou virgule décimale, quatre décimales au plus.",
							{ line: priceProblem.index + 1 },
						);
			return;
		}
		if (linesInvalid(fLines)) {
			formError = i18nMsg(
				'supplier-invoices-err-lines',
				'Chaque ligne requiert une description, un montant et un compte de charge.',
			);
			return;
		}
		// Story v017-3b (#687, C-v017-3-19) — APRÈS `linesInvalid` : une ligne à la fois
		// incomplète et sous le centime reçoit le message générique. Le bouton n'est pas
		// désactivé : le refus se dit au clic, avec sa cause.
		const sousLeCentime = firstLineNotInCentimes(fLines);
		if (sousLeCentime !== null) {
			amountErrorOwner = fLines[sousLeCentime.index]._uid;
			// Story 36-18a (revue P3, R1) — un refus de montant : la correction du prix le lève,
			// comme le marqueur vivant de la ligne ; il s'efface donc à la saisie du prix.
			amountError = i18nMsg(
				'supplier-invoices-err-line-not-in-centimes',
				'Une ligne n’est pas au centime : saisissez-la au montant facturé par le fournisseur, au centime.',
			);
			return;
		}
		// Story 85-7b (AC-6) — une TVA facturée illisible, ambiguë ou (en TTC) non inférieure au brut :
		// signalée sous la ligne, elle bloque l'envoi (le serveur la refuserait).
		const tvaFautive = fLines.findIndex((l) => vatAmountProblem(l, codesDeLaDate, pricesIncludeVat) !== null);
		if (tvaFautive !== -1) {
			amountErrorOwner = fLines[tvaFautive]._uid;
			amountError = i18nMsg(
				'supplier-invoices-err-line-vat-amount',
				'Ligne { $line } : corrigez la TVA facturée, ou videz le champ pour retenir la TVA attendue.',
				{ line: tvaFautive + 1 },
			);
			void focusLineField(tvaFautive, 'vat');
			return;
		}
		// Story 85-7b (AC-9) — le garde de l'écran : une ligne de TVA seule sans valeur déclarée lisible
		// et > 0 partirait comme une ligne ordinaire (la TVA passée en charge, rien de déduit).
		const sansBase = firstVatOnlyWithoutDeclaredBase(fLines);
		if (sansBase !== null) {
			declaredBaseRefused = true;
			void focusLineField(sansBase, 'declared');
			return;
		}
		declaredBaseRefused = false;
		// Story 85-7b (AC-1, AC-4) — l'envoi attend le statut de la date (la convention) et les
		// propositions en vol ; le formulaire est figé pendant l'attente (aucun second envoi), les
		// propositions qui arrivent se placent encore (`attenteDesLectures`).
		if (inflight.size > 0) {
			formState = 'E2';
			attenteDesLectures = true;
			try {
				await Promise.all([...inflight]);
			} finally {
				attenteDesLectures = false;
			}
		}
		const base: CreateSupplierInvoiceRequest = {
			contactId: fContactId,
			supplierInvoiceNumber: fNumber.trim() || null,
			invoiceDate: fInvoiceDate,
			dueDate: fDueDate || null,
			projectId: fProjectId,
			// Story 85-7b (AC-1, C-7b-4) : la convention part toujours.
			pricesIncludeVat,
			// Story v017-4b (#830) : montants lus une fois, envoyés avec un point. Story 85-7b (AC-15) :
			// `linesForServer` est le seul pont de la saisie vers la requête.
			lines: linesForServer(fLines, codesDeLaDate),
		};
		// Avec QR, le corps ne porte AUCUNE coordonnée de paiement (AC11).
		const req = qrLocked
			? base
			: {
					...base,
					...paymentFields({ iban: fIban, reference: fReference, expectedAmount: fExpectedAmount }),
				};
		await send(req, false);
	}

	/**
	 * Story 48-12b — envoie `req` (E2) ; avec `confirm === true`, le même corps plus
	 * `confirmNotDuplicate: true`. Le corps est gardé avant l'`await` (instantané). Succès →
	 * E3 : le formulaire reste figé jusqu'à la navigation, jamais réactivé.
	 */
	async function send(req: CreateSupplierInvoiceRequest, confirm: boolean) {
		keptReq = req;
		formState = 'E2';
		duplicate = null;
		frozenNotice = null;
		changedFields = null;
		formError = '';
		amountError = '';
		try {
			await onSubmit(confirm === true ? { ...req, confirmNotDuplicate: true } : req);
			formState = 'E3';
		} catch (err) {
			await afterRejection(err);
		}
	}

	/**
	 * Story 48-12b (table A, sorties de E2 et E8 ; D2bis) — le rejet de l'envoi. La page
	 * de complétion relit d'abord le document, la page d'édition la facture (`onRefusal`,
	 * E8) ; sinon, ou si elle rend `null`, la table décide : E4, E5, E6 ou E7. La saisie
	 * n'est jamais vidée (AC16). ⚠️ Un `onRefusal` qui **lève** fige en E6 (« peut-être
	 * enregistré ») : la page capture l'échec de sa relecture et rend `null` (Story 73-1c,
	 * AC5), pour que la table décide.
	 */
	async function afterRejection(err: unknown) {
		if (onRefusal) {
			formState = 'E8';
			let notice: RefusalNotice | null;
			try {
				notice = await onRefusal(err);
			} catch {
				formState = 'E6';
				return;
			}
			if (notice !== null) {
				applyNotice(notice);
				return;
			}
		}
		const next = stateAfterRejection(err, isSettlementOutcomeUnknown);
		if (next === 'E4' || next === 'E5') {
			duplicate = readDuplicateRefusal(err);
			formState = next;
			return;
		}
		if (next === 'E6') {
			formState = 'E6';
			return;
		}
		const e = describeSubmitError(err);
		if (e.field === 'iban') ibanError = e.message;
		else if (e.field === 'reference') referenceError = e.message;
		else if (e.field === 'due') dueServerError = e.message;
		else if (e.field === 'line' && e.line !== undefined && e.line >= 1 && e.line <= fLines.length) {
			// Story 85-7b (AC-14) : sous la ligne, focus sur le champ en cause.
			lineServerError = { uid: fLines[e.line - 1]._uid, message: e.message, field: e.lineField ?? null };
			void focusLineField(e.line - 1, e.lineField ?? 'amount');
		} else if (e.field === 'rates') {
			// Story 85-7b (AC-14) : `VAT_RATE_NOT_VALID_AT_DATE` n'a pas de numéro de ligne — les
			// lignes sans code dont le taux figure (par valeur décimale) sont marquées, focus sur la
			// première, message du serveur en tête.
			const rangs = linesWithRatesNotValidAtDate(fLines, e.rates ?? [], { codedToo: false });
			ratesMarked = rangs.map((i) => fLines[i]._uid);
			formError = e.message;
			if (rangs.length > 0) void focusLineField(rangs[0], 'rate');
		} else formError = e.message;
		formState = 'E7';
	}

	/**
	 * Story 48-12b (E8 → E9, E7, E6) — ce que la page a relu : la complétion (document déjà
	 * enregistré, encore à traiter, retiré) ou, Story 73-1c (#986), l'édition d'un brouillon
	 * (`already-saved` et `not-draft` figent en E9 ; `changed` laisse la saisie modifiable,
	 * en E7, et nomme les champs qui diffèrent).
	 */
	function applyNotice(notice: RefusalNotice) {
		switch (notice.kind) {
			case 'completed':
				// Revue P1 (E3) : `null` ou absent, la même défense — jamais E9 sans facture.
				if (typeof notice.invoiceId !== 'number') {
					formState = 'E6';
					return;
				}
				frozenNotice = { kind: 'completed', invoiceId: notice.invoiceId };
				formState = 'E9';
				return;
			case 'already-saved':
			case 'not-draft': {
				// Le lien mène à la facture éditée ; jamais E9 sans facture à ouvrir.
				const target = invoiceId ?? notice.invoiceId;
				if (typeof target !== 'number') {
					formState = 'E6';
					return;
				}
				frozenNotice = { kind: notice.kind, invoiceId: target };
				formState = 'E9';
				return;
			}
			case 'changed':
				// Jamais un encart vide, ni sans facture à ouvrir : la même défense.
				if (invoiceId === null || !notice.differing || notice.differing.length === 0) {
					formState = 'E6';
					return;
				}
				changedFields = notice.differing;
				formState = 'E7';
				return;
			case 'pending':
				formError = i18nMsg(
					'supplier-invoices-err-not-yet',
					'Aucune facture n’est enregistrée pour l’instant : vous pouvez réessayer.',
				);
				formState = 'E7';
				return;
			case 'gone':
				formError = i18nMsg(
					'supplier-invoices-err-not-pending',
					'Ce document a déjà été traité ou retiré de la liste.',
				);
				formState = 'E7';
				return;
			case 'unknown':
				formState = 'E6';
				return;
		}
	}

	/**
	 * Story 48-12b (E5) — « Ce n'est pas un doublon, enregistrer » : renvoie **le corps
	 * gardé**, une seule fois, avec le drapeau passé explicitement. Garde synchrone : deux
	 * clics avant le rendu n'envoient qu'une requête (le second trouve E2).
	 */
	function confirmNotDuplicate() {
		if (!canConfirmFrom(effectiveState) || keptReq === null) return;
		void send(keptReq, true);
	}

	/** Story 48-12b (E5 → E1) — « Modifier la saisie » : l'avis s'efface. */
	function modifyEntry() {
		if (effectiveState !== 'E5') return;
		duplicate = null;
		formState = 'E1';
	}

	/** Story 48-12b (E6 → E1) — « J'ai vérifié… — reprendre la saisie » : rien n'est envoyé. */
	function resumeEntry() {
		if (effectiveState !== 'E6') return;
		formState = 'E1';
	}

	/** Le nom du fournisseur choisi (lien de vérification de l'avis E6). */
	const supplierName = $derived(suppliers.find((s) => s.id === fContactId)?.name ?? '');
	/** La variante « modification » de l'avis E6 (V3-4). */
	const editing = $derived(initial !== null);

	/**
	 * Story 73-1c (#986, D8, P5-2) — le libellé d'un champ nommé par l'avis « modifiée
	 * depuis son ouverture » : le nom du champ, **sans** la mention « (optionnel) » que
	 * portent cinq étiquettes du formulaire (clés courtes propres pour ces cinq-là).
	 */
	function changedFieldLabel(field: SupplierInvoiceField): string {
		switch (field) {
			case 'supplier':
				return i18nMsg('supplier-invoices-field-supplier', 'Fournisseur');
			case 'number':
				return i18nMsg('supplier-invoices-edit-changed-field-number', 'N° du fournisseur');
			case 'date':
				return i18nMsg('supplier-invoices-field-date', 'Date de facture');
			case 'due':
				return i18nMsg('supplier-invoices-field-due', 'Échéance');
			case 'project':
				return i18nMsg('supplier-invoices-edit-changed-field-project', 'Compte analytique');
			case 'iban':
				return i18nMsg('supplier-invoices-edit-changed-field-iban', 'IBAN / QR-IBAN');
			case 'reference':
				return i18nMsg('supplier-invoices-edit-changed-field-reference', 'Référence');
			case 'expectedAmount':
				return i18nMsg(
					'supplier-invoices-edit-changed-field-expected-amount',
					'Montant attendu TTC',
				);
			case 'pricesIncludeVat':
				return i18nMsg('supplier-invoices-prices-label', 'Prix de la pièce');
			case 'lines':
				return i18nMsg('supplier-invoices-lines', 'Lignes');
		}
	}

	/**
	 * Story v0174-correctifs-3 (#872, C-v0174c-18) — le libellé d'une option de projet ;
	 * un projet archivé (celui du brouillon, seul offert par la page d'édition) porte la
	 * marque « (archivé) » : la validation le refuse toujours, la marque prévient.
	 */
	function projectOptionLabel(p: ProjectResponse): string {
		const label = `${p.code} — ${p.name}`;
		return p.archived
			? i18nMsg('supplier-invoices-project-archived-option', '{ $label } (archivé)', { label })
			: label;
	}

	/**
	 * Les projets dont le parent n'est pas offert — un sous-projet archivé dont la racine
	 * est archivée, et donc écartée (#872) : rendus à plat après l'arbre, sans quoi le
	 * `<select>` n'aurait aucune option à la valeur du brouillon.
	 */
	const orphanProjects = $derived(
		projects.filter((p) => p.parentId !== null && !projects.some((q) => q.id === p.parentId)),
	);
</script>

<form
	class="space-y-4"
	bind:this={formEl}
	data-testid="supplier-invoice-form"
	onsubmit={(e) => {
		e.preventDefault();
		void submit();
	}}
>
	<!-- Story 86-4b (AC-1) — l'avis de méthode, sur le statut de la date du champ (`statusNow`). -->
	<VatMethodNotice status={statusNow} kind="purchase" />

	<!-- Story 48-12b (table A) — UN `<fieldset disabled>` enveloppe tous les contrôles qui
	     écrivent la saisie ; figé en E2, E3, E5, E6, E8, E9, sans rien vider. Atténué quand il
	     est figé : un champ inactif doit aussi en avoir l'air (recette visuelle). -->
	<fieldset
		class="m-0 min-w-0 space-y-4 border-0 p-0 disabled:opacity-60"
		disabled={frozen}
		data-testid="supplier-invoice-entry"
	>
	<!-- Story 85-7b (AC-1, C-7b-4, Q-7b-1) — la convention de la pièce, en tête : HT ou TTC, ce qui
	     s'affiche est ce qui part. Création et complétion : celle de l'année de la date tant que la
	     bascule n'est pas touchée ; édition : celle du brouillon. Montrée à toute société (la
	     convention sert aux totaux en toute année). -->
	<fieldset class="m-0 border-0 p-0" data-testid="supplier-invoice-prices">
		<legend class="text-sm font-medium">{i18nMsg('supplier-invoices-prices-label', 'Prix de la pièce')}</legend>
		<div class="mt-1 inline-flex overflow-hidden rounded border border-border text-sm" role="radiogroup">
			<label class="flex cursor-pointer items-center gap-1 px-3 py-1" class:bg-muted={!pricesIncludeVat}>
				<input
					type="radio"
					name="supplier-invoice-prices"
					data-testid="supplier-invoice-prices-net"
					checked={!pricesIncludeVat}
					onchange={() => (pricesChoice = false)}
				/>
				{i18nMsg('supplier-invoices-prices-net', 'HT')}
			</label>
			<label class="flex cursor-pointer items-center gap-1 border-l border-border px-3 py-1" class:bg-muted={pricesIncludeVat}>
				<input
					type="radio"
					name="supplier-invoice-prices"
					data-testid="supplier-invoice-prices-gross"
					checked={pricesIncludeVat}
					onchange={() => (pricesChoice = true)}
				/>
				{i18nMsg('supplier-invoices-prices-gross', 'TTC')}
			</label>
		</div>
		<p class="mt-1 text-xs text-text-muted" data-testid="supplier-invoice-prices-help">
			{pricesIncludeVat
				? i18nMsg('supplier-invoices-prices-gross-help', 'Montants TVA comprise : la TVA est extraite.')
				: i18nMsg('supplier-invoices-prices-net-help', 'Montants hors taxe : la TVA s’ajoute.')}
			{#if conventionState === 'no-date'}
				<span data-testid="supplier-invoice-prices-by-date">
					{i18nMsg('supplier-invoices-prices-by-date', 'Selon la date : la convention de l’année se lira dès la date saisie.')}
				</span>
			{:else if conventionState === 'error'}
				<span class="text-warning" data-testid="supplier-invoice-prices-unread">
					{i18nMsg('supplier-invoices-prices-unread', 'Convention de l’année non lue : vérifiez.')}
				</span>
			{/if}
		</p>
	</fieldset>
	{#if scanOffered}
		<!-- Story 12.4 : scan QR-facture → pré-remplissage des coordonnées. Story v017-4b
		     (AC-23) : seulement si `document === null && !hasDocument`. -->
		<div class="flex flex-wrap items-center gap-3 rounded bg-muted/40 p-3">
			<input
				type="file"
				accept="image/*"
				class="hidden"
				bind:this={scanFileInput}
				data-testid="supplier-invoice-scan-file"
				onchange={onScanFile}
			/>
			<button
				type="button"
				class="rounded border px-3 py-1 text-sm disabled:opacity-60"
				data-testid="supplier-invoice-scan-btn"
				disabled={scanning}
				onclick={() => scanFileInput?.click()}
			>
				{scanning
					? i18nMsg('supplier-invoices-scan-running', 'Lecture…')
					: i18nMsg('supplier-invoices-scan', 'Scanner une QR-facture')}
			</button>
			<span class="text-xs text-text-muted">
				{i18nMsg(
					'supplier-invoices-scan-hint',
					'Chargez une image de la QR-facture pour pré-remplir IBAN, référence et montant.',
				)}
			</span>
			{#if scannedCreditorName}
				<span class="text-xs" data-testid="supplier-invoice-scan-creditor">
					{i18nMsg('supplier-invoices-scan-detected', 'Créancier détecté :')}
					<strong>{scannedCreditorName}</strong>
				</span>
			{/if}
		</div>
	{/if}

	{#if qrLocked && document}
		<div class="rounded border border-border bg-muted/30 p-3 text-sm" data-testid="supplier-invoice-qr-locked">
			<p class="mb-2 text-text-muted">
				{i18nMsg(
					'supplier-invoices-qr-locked',
					'Coordonnées lues sur le QR-code du document : elles ne se modifient pas.',
				)}
			</p>
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
				<label class="block">
					{document.isQrIban
						? i18nMsg('supplier-invoices-qr-field-qr-iban', 'QR-IBAN')
						: i18nMsg('supplier-invoices-qr-field-iban', 'IBAN')}
					<input
						class="mt-1 w-full rounded border bg-muted px-2 py-1 font-mono"
						data-testid="supplier-invoice-iban"
						readonly
						value={document.creditorIban ?? ''}
					/>
				</label>
				<label class="block">
					{i18nMsg('supplier-invoices-detail-reference', 'Référence')}
					<input
						class="mt-1 w-full rounded border bg-muted px-2 py-1 font-mono"
						data-testid="supplier-invoice-reference"
						readonly
						value={document.referenceValue ?? ''}
					/>
				</label>
				<label class="block">
					{i18nMsg('supplier-invoices-qr-field-amount', 'Montant du QR')}
					<input
						class="mt-1 w-full rounded border bg-muted px-2 py-1"
						data-testid="supplier-invoice-expected-amount"
						readonly
						value={document.amount ? `${fmt(document.amount)} ${document.currency ?? ''}` : '—'}
					/>
				</label>
			</div>
		</div>
		{#if hasSubCentime(target)}
			<p class="rounded border border-warning bg-warning-soft p-2 text-sm">
				{i18nMsg(
					'supplier-invoices-subcentime',
					'Le montant du QR ({$amount}) contient des sous-centimes — impossible à atteindre par des lignes centime-exactes. Recommandation : retirer ce document de la liste.',
					{ amount: target ?? '' },
				)}
			</p>
		{/if}
	{/if}

	<div class="space-y-2">
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-field-supplier', 'Fournisseur')}
			<select
				class="mt-1 w-full rounded border px-2 py-1"
				data-testid="supplier-invoice-supplier"
				bind:value={fContactId}
			>
				<option value={null}>—</option>
				{#each suppliers as s (s.id)}
					<option value={s.id}>{s.name}</option>
				{/each}
			</select>
		</label>
		{#if proposals.length > 0}
			<ul class="space-y-1 text-sm" data-testid="supplier-proposals">
				{#each proposals as p (p.contact.id)}
					<li class="flex flex-wrap items-center gap-2" data-testid="supplier-proposal">
						<span>
							{i18nMsg('supplier-invoices-proposed', 'Proposé : {$name}', { name: p.contact.name })}
						</span>
						<span class="text-xs text-text-muted">
							({p.reason === 'iban'
								? i18nMsg('supplier-invoices-proposed-iban', 'même IBAN')
								: i18nMsg('supplier-invoices-proposed-name', 'nom proche')})
						</span>
						<button
							type="button"
							class="rounded border px-2 py-0.5 text-xs disabled:opacity-60"
							data-testid="supplier-proposal-retain"
							disabled={fContactId === p.contact.id}
							onclick={() => select(p.contact)}
						>
							{i18nMsg('supplier-invoices-proposed-retain', 'Retenir')}
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		{#if !showNewSupplier}
			<button
				type="button"
				class="text-sm text-primary"
				data-testid="supplier-new-open"
				onclick={() => (showNewSupplier = true)}
			>
				+ {i18nMsg('supplier-invoices-new-supplier', 'Nouveau fournisseur')}
			</button>
		{:else}
			<SupplierCreatePanel
				initialName={qrLocked ? (document?.creditorName ?? '') : ''}
				initialAddress={prefillAddress}
				onCreated={onSupplierCreated}
				onRetained={onSupplierRetained}
				onCancel={() => (showNewSupplier = false)}
			/>
		{/if}
	</div>

	<div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
		<div class="block text-sm" data-testid="supplier-invoice-form-internal-number">
			{i18nMsg('supplier-invoices-col-internal-number', 'N° interne')}
			<p class="mt-1 py-1">
				{#if initial?.internalNumber}
					<span class="font-mono">{initial.internalNumber}</span>
				{:else}
					<span class="text-text-muted">
						{i18nMsg('supplier-invoices-internal-number-pending', 'Attribué à la validation')}
					</span>
				{/if}
			</p>
		</div>
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-field-number', 'N° du fournisseur (facultatif)')}
			<input class="mt-1 w-full rounded border px-2 py-1" data-testid="supplier-invoice-number" bind:value={fNumber} />
		</label>
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-field-date', 'Date de facture')}
			<input
				type="date"
				class="mt-1 w-full rounded border px-2 py-1"
				data-testid="supplier-invoice-date"
				aria-required="true"
				aria-invalid={dateError !== ''}
				aria-describedby={dateToVerify ? 'supplier-invoice-date-to-verify' : undefined}
				bind:value={fInvoiceDate}
				oninput={() => {
					dateError = '';
					// Revue P1 (B-9 = E-5) : le refus serveur de l'échéance portait les dates
					// d'avant ; corriger la date de facture l'efface aussi.
					dueServerError = '';
					// v0172 (#885) : la date est modifiée, elle n'est plus « à vérifier ».
					dateToVerify = false;
				}}
			/>
			<!-- v0172-correctifs (#885) : la date proposée au jour même est signalée,
			     à la place de l'aide, jusqu'à ce qu'elle soit modifiée ou confirmée. -->
			{#if dateToVerify}
				<span
					id="supplier-invoice-date-to-verify"
					class="mt-1 flex flex-wrap items-center gap-2 rounded border border-warning bg-warning/10 px-2 py-1 text-xs"
					data-testid="supplier-invoice-date-to-verify"
					aria-live="polite"
				>
					<span>
						{i18nMsg(
							'supplier-invoices-date-to-verify',
							'Date du jour proposée : vérifiez-la sur le document.',
						)}
					</span>
					<button
						type="button"
						class="rounded border border-border bg-surface px-2 py-0.5"
						data-testid="supplier-invoice-date-confirm"
						onclick={() => (dateToVerify = false)}
					>
						{i18nMsg('supplier-invoices-date-confirm', 'C’est la bonne date')}
					</button>
				</span>
			{:else if document !== null || hasDocument}
				<!-- Story v017-4b (#853, AC-24 (b)) : l'aide dit quelle date saisir. -->
				<span class="mt-1 block text-xs text-text-muted" data-testid="supplier-invoice-date-help">
					{i18nMsg(
						'supplier-invoices-field-date-help',
						'Date de la facture, telle qu’imprimée sur le document',
					)}
				</span>
			{/if}
			{#if dateError}
				<span class="mt-1 block text-xs text-destructive" role="alert" data-testid="supplier-invoice-date-error"
					>{dateError}</span
				>
			{/if}
		</label>
		<!-- Story 87-1b (AC-6, site 6) : création, modification et complétion d'une pièce importée ;
		     le statut de la date du champ seulement (`statusNow`, garde `estDateStockable` de 85-7b),
		     aucune requête de plus. Hors du `<label>` : la mention n'est pas le nom du champ. -->
		{#if afficheMentionRecu(statusNow, 'purchase')}
			<!-- La garde évite une cellule vide dans la grille ; le composant rejuge seul. -->
			<div class="block text-sm">
				<VatReceivedNotice piece="purchase" status={statusNow} />
			</div>
		{/if}
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-field-due', 'Échéance')}
			<input
				type="date"
				class="mt-1 w-full rounded border px-2 py-1"
				data-testid="supplier-invoice-due"
				aria-invalid={dueBefore || dueServerError !== ''}
				bind:value={fDueDate}
				oninput={() => {
					dueServerError = '';
					// v0172 (#885) : saisie à la main, l'échéance ne suit plus la date.
					dueFollows = false;
				}}
			/>
			<!-- Story v017-4b (#853) : l'échéance antérieure, sous le champ — en direct, ou
			     le refus du serveur (`SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE`). -->
			{#if dueBefore || dueServerError}
				<span class="mt-1 block text-xs text-destructive" role="alert" data-testid="supplier-invoice-due-error"
					>{dueBefore ? dueBeforeInvoiceDateMessage(fInvoiceDate, fDueDate) : dueServerError}</span
				>
			{/if}
		</label>
		{#if !qrLocked}
			<label class="block text-sm">
				{qrIbanHasValidQrIid(fIban)
					? i18nMsg('supplier-invoices-field-qr-iban', 'QR-IBAN (optionnel)')
					: i18nMsg('supplier-invoices-field-iban', 'IBAN / QR-IBAN (optionnel)')}
				<input
					class="mt-1 w-full rounded border px-2 py-1 font-mono"
					data-testid="supplier-invoice-iban"
					aria-invalid={ibanError !== ''}
					bind:value={fIban}
					oninput={() => {
						ibanError = '';
						// Édition manuelle de l'IBAN après un scan de QR-IBAN : la référence
						// QRR scannée lui était liée, le créancier aussi — on les retire.
						// Une référence saisie à la main n'est jamais effacée.
						if (scannedQrIban) {
							fReference = '';
							scannedCurrency = '';
							scannedCreditorName = '';
						}
						scannedQrIban = false;
					}}
				/>
				{#if ibanError}
					<span class="mt-1 block text-xs text-destructive" role="alert" data-testid="supplier-invoice-iban-error"
						>{ibanError}</span
					>
				{/if}
			</label>
			<label class="block text-sm">
				{i18nMsg('supplier-invoices-field-reference', 'Référence (optionnel)')}
				<input
					class="mt-1 w-full rounded border px-2 py-1 font-mono"
					data-testid="supplier-invoice-reference"
					aria-invalid={referenceError !== ''}
					bind:value={fReference}
					oninput={() => (referenceError = '')}
				/>
				{#if referenceError}
					<span
						class="mt-1 block text-xs text-destructive"
						role="alert"
						data-testid="supplier-invoice-reference-error">{referenceError}</span
					>
				{/if}
			</label>
			<label class="block text-sm">
				{i18nMsg('supplier-invoices-field-expected-amount', 'Montant attendu TTC (optionnel)')}
				{#if scannedCurrency}
					<span class="text-xs text-text-muted" data-testid="supplier-invoice-scan-currency"
						>({scannedCurrency})</span
					>
				{/if}
				<!-- Story 36-18a (#1172, D3, D7) — un montant ambigu ou illisible : bordure,
				     `aria-invalid`, et le message sous le champ, qu'il nomme. Revue P1 (A1), P2 (R3) :
				     la saisie efface le refus de MONTANT de l'envoi précédent quand il porte sur ce champ
				     (#1214 ; `amountError`, ici et dans les lignes), qui contredirait sinon le message sous le champ — jamais un autre
				     refus. -->
				<input
					class="mt-1 w-full rounded border px-2 py-1"
					class:border-destructive={expectedAmountProblem !== null}
					data-testid="supplier-invoice-expected-amount"
					inputmode="decimal"
					aria-invalid={expectedAmountProblem !== null}
					aria-describedby={expectedAmountProblem !== null
						? `supplier-invoice-expected-amount-${expectedAmountProblem}`
						: undefined}
					bind:value={fExpectedAmount}
					oninput={() => clearAmountError('expected')}
				/>
				{#if expectedAmountProblem !== null}
					<span
						class="mt-1 block text-xs text-destructive"
						id="supplier-invoice-expected-amount-{expectedAmountProblem}"
						data-testid="supplier-invoice-expected-amount-{expectedAmountProblem}"
						>{amountEntryMessage(expectedAmountProblem, 4)}</span
					>
				{/if}
			</label>
		{/if}
		{#if projects.length > 0}
			<label class="block text-sm">
				{i18nMsg('supplier-invoices-field-project', 'Compte analytique (optionnel)')}
				<select
					class="mt-1 w-full rounded border px-2 py-1"
					data-testid="supplier-invoice-project"
					bind:value={fProjectId}
				>
					<option value={null}>{i18nMsg('supplier-invoices-project-none', '— Aucun')}</option>
					{#each projects.filter((p) => p.parentId === null) as root (root.id)}
						<option value={root.id}>{projectOptionLabel(root)}</option>
						{#each projects.filter((c) => c.parentId === root.id) as child (child.id)}
							<option value={child.id}>&nbsp;&nbsp;↳ {projectOptionLabel(child)}</option>
						{/each}
					{/each}
					{#each orphanProjects as orphan (orphan.id)}
						<option value={orphan.id}>{projectOptionLabel(orphan)}</option>
					{/each}
				</select>
			</label>
		{/if}
	</div>

	<div>
		<div class="mb-2 text-sm font-medium">{i18nMsg('supplier-invoices-lines', 'Lignes')}</div>
		<!-- Story 85-7b (AC-15) : la ligne enrichie est un composant (`SupplierInvoiceLine`) ; la liste
		     se clé par `_uid` — une ligne supprimée ne décale pas l'état d'une autre. -->
		{#each fLines as line, idx (line._uid)}
			<SupplierInvoiceLine
				bind:line={fLines[idx]}
				{idx}
				codes={codesDeLaDate}
				showCode={showVatColumn}
				{vatMethod}
				{enTdfn}
				{pricesIncludeVat}
				expenseAccounts={withoutForeignCurrency(expenseAccounts)}
				invoiceDate={fInvoiceDate}
				rates={tauxDeLaListe}
				{extraRates}
				ratesDate={taux.date}
				serverError={lineServerError?.uid === line._uid
					? { message: lineServerError.message, field: lineServerError.field }
					: null}
				rateNotValidMarked={ratesMarked.includes(line._uid)}
				{declaredBaseRefused}
				canRemove={fLines.length > 1}
				onRemove={() => removeLine(line._uid)}
				onAccountChange={(id) => onAccountChange(line, id)}
				onChooseCode={(id) => chooseCode(line, id)}
				onAmountInput={() => clearAmountError(line._uid)}
			/>
		{/each}
		<div class="flex flex-wrap gap-4">
			<button type="button" class="text-sm text-primary" data-testid="supplier-invoice-add-line" onclick={addLine}>
				+ {i18nMsg('supplier-invoices-add-line', 'Ajouter une ligne')}
			</button>
			<!-- Story 85-7b (AC-9, C-7b-7) : la ligne de TVA d'importation s'ajoute dans la page. -->
			<button
				type="button"
				class="text-sm text-primary"
				data-testid="supplier-invoice-add-vat-only-line"
				onclick={addVatOnlyLine}
			>
				+ {i18nMsg('supplier-invoices-add-vat-only-line', 'Ajouter une ligne de TVA d’importation')}
			</button>
		</div>
	</div>

	<!-- Story 85-7b (AC-10, C-7b-13) — le total vivant par le miroir : net, TVA (déductible et non
	     déductible), impôt sur les acquisitions s'il y en a, brut ; le brut se compare au montant du
	     QR. Les trois parts valables en année effective seulement portent leur `data-testid`, que
	     86-4b masque en année au taux net (net, TVA facturée et brut restent). -->
	<div class="space-y-0.5 text-sm" data-testid="supplier-invoice-sum-ttc">
		<p>
			<span data-testid="supplier-total-net">
				{i18nMsg('supplier-invoices-total-net', 'Net : { $amount }', { amount: formatLiveTotal(new Big(totaux.net)) })}
			</span>
			·
			<span data-testid="supplier-total-vat">
				{#if enTdfn}
					<!-- Story 86-4b (AC-7) : la TVA facturée, informative ; aucun impôt préalable. -->
					{i18nMsg('supplier-invoices-total-vat-informative', 'TVA facturée (informative) : { $amount }', {
						amount: formatLiveTotal(new Big(totaux.vat)),
					})}
				{:else}
					{i18nMsg('supplier-invoices-total-vat', 'TVA : { $amount }', { amount: formatLiveTotal(new Big(totaux.vat)) })}
				{/if}
			</span>
			<!-- Revue P1 M5 (AC-2) : les parts déductible et non déductible ne se montrent qu'avec la
			     colonne *Code* — une société non inscrite voit le formulaire d'avant, sans déduction.
			     Story 86-4b (AC-7) : ni en TDFN, où la pièce entière va à la charge. -->
			{#if showVatColumn && !enTdfn}
				<span class="text-xs text-text-muted">
					(<span data-testid="supplier-total-deductible"
						>{i18nMsg('supplier-invoices-total-deductible', 'TVA déductible : { $amount }', {
							amount: formatLiveTotal(new Big(totaux.deductibleVat)),
						})}</span
					>,
					<span data-testid="supplier-total-non-deductible"
						>{i18nMsg('supplier-invoices-total-non-deductible', 'Non déductible : { $amount }', {
							amount: formatLiveTotal(new Big(totaux.nonDeductibleVat)),
						})}</span
					>)
				</span>
			{/if}
			{#if showVatColumn && !enTdfn && new Big(totaux.acquisitionTax).gt(0)}
				·
				<span data-testid="supplier-total-acquisition-tax">
					{i18nMsg('supplier-invoices-total-acquisition-tax', 'Impôt sur les acquisitions : { $amount }', {
						amount: formatLiveTotal(new Big(totaux.acquisitionTax)),
					})}
				</span>
			{/if}
		</p>
		<!-- Story 86-4b (AC-7) : en TDFN, le brut est la charge. -->
		{#if enTdfn}
			{i18nMsg('supplier-invoices-sum-gross-charge', 'Charge (brut) :')}
		{:else}
			{i18nMsg('supplier-invoices-sum-ttc', 'Total TTC des lignes :')}
		{/if}
		<!-- Story v017-4b (#835, AC-24 (d)) : aux décimales exactes. -->
		<span class:text-destructive={ecartAuQr} data-testid="supplier-total-gross">
			{formatLiveTotal(new Big(totaux.gross))}
		</span>
		{#if target}
			/ {i18nMsg('supplier-invoices-target', 'montant du QR :')} {fmt(target)}
			{#if ecartAuQr}
				<span class="text-destructive" data-testid="supplier-invoice-mismatch"
					>— {i18nMsg('supplier-invoices-mismatch', 'écart à corriger')}</span
				>
			{/if}
		{/if}
	</div>

	</fieldset>

	{#if formError || amountError}
		<p class="text-sm text-destructive" role="alert" data-testid="supplier-invoice-form-error">
			{formError || amountError}
		</p>
	{/if}

	<!-- Story 48-12b — les avis, hors du `<fieldset>` : leurs liens et boutons restent
	     actifs quand la saisie est figée. -->
	{#if duplicate !== null && (effectiveState === 'E4' || effectiveState === 'E5')}
		<SupplierInvoiceNotice
			testid={effectiveState === 'E5' ? 'supplier-invoice-probable-duplicate' : 'supplier-invoice-duplicate'}
			text={duplicateRefusalText(duplicate.code, 'entry')}
			link={{
				href: `/supplier-invoices/${duplicate.supplierInvoiceId}`,
				label: citedInvoiceLabel(duplicate.internalNumber, duplicate.supplierInvoiceId),
				prefix: i18nMsg('supplier-invoices-cited-prefix', 'Facture déjà enregistrée :') + ' ',
				testid: 'supplier-invoice-duplicate-link',
			}}
		>
			{#if effectiveState === 'E5' && duplicate.confirmable}
				<button
					type="button"
					class="rounded bg-primary px-3 py-1 text-sm text-primary-foreground"
					data-testid="supplier-invoice-confirm-not-duplicate"
					onclick={() => confirmNotDuplicate()}
				>
					{i18nMsg('supplier-invoices-confirm-not-duplicate', 'Ce n’est pas un doublon, enregistrer')}
				</button>
				<button
					type="button"
					class="rounded border px-3 py-1 text-sm"
					data-testid="supplier-invoice-modify-entry"
					onclick={() => modifyEntry()}
				>
					{i18nMsg('supplier-invoices-modify-entry', 'Modifier la saisie')}
				</button>
			{/if}
		</SupplierInvoiceNotice>
	{/if}
	{#if effectiveState === 'E6'}
		<SupplierInvoiceNotice
			testid="supplier-invoice-unknown-outcome"
			text={editing
				? i18nMsg(
						'supplier-invoices-unknown-outcome-edit',
						'La modification a peut-être été enregistrée. Vérifiez sur la fiche si votre modification a été enregistrée ; si oui, rechargez cette page avant de modifier encore.',
					)
				: i18nMsg(
						'supplier-invoices-unknown-outcome-create',
						'L’enregistrement a peut-être abouti. Vérifiez dans la liste si la facture existe avant de la saisir de nouveau.',
					)}
			link={editing && invoiceId !== null
				? {
						href: `/supplier-invoices/${invoiceId}`,
						label: i18nMsg('supplier-invoices-unknown-outcome-edit-link', 'Ouvrir la fiche de la facture'),
						testid: 'supplier-invoice-unknown-outcome-link',
					}
				: {
						href: `/supplier-invoices?q=${encodeURIComponent(supplierName)}`,
						label: i18nMsg(
							'supplier-invoices-unknown-outcome-create-link',
							'Voir les factures de ce fournisseur',
						),
						testid: 'supplier-invoice-unknown-outcome-link',
					}}
		>
			<button
				type="button"
				class="rounded border px-3 py-1 text-sm"
				data-testid="supplier-invoice-resume-entry"
				onclick={() => resumeEntry()}
			>
				{editing
					? i18nMsg(
							'supplier-invoices-resume-entry-edit',
							'J’ai vérifié, elle n’a pas été enregistrée — reprendre la saisie',
						)
					: i18nMsg(
							'supplier-invoices-resume-entry-create',
							'J’ai vérifié, elle n’existe pas — reprendre la saisie',
						)}
			</button>
		</SupplierInvoiceNotice>
	{/if}
	<!-- E9 : l'avis qui fige le formulaire, son texte et son lien choisis par `kind`
	     (Story 73-1c) ; le texte de la complétion ne s'emploie jamais en édition. -->
	{#if effectiveState === 'E9' && frozenNotice !== null}
		{#if frozenNotice.kind === 'already-saved'}
			<SupplierInvoiceNotice
				testid="supplier-invoice-edit-already-saved"
				text={i18nMsg(
					'supplier-invoices-edit-already-saved',
					'La facture porte déjà ces valeurs : votre modification est enregistrée.',
				)}
				link={{
					href: `/supplier-invoices/${frozenNotice.invoiceId}`,
					label: i18nMsg('supplier-invoices-edit-already-saved-link', 'Ouvrir la facture'),
					testid: 'supplier-invoice-edit-already-saved-link',
				}}
			/>
		{:else if frozenNotice.kind === 'not-draft'}
			<SupplierInvoiceNotice
				testid="supplier-invoice-edit-not-draft"
				text={i18nMsg(
					'supplier-invoices-edit-not-draft-notice',
					'Cette facture n’est plus un brouillon : elle ne se modifie plus ici. Ouvrez-la pour voir son état.',
				)}
				link={{
					href: `/supplier-invoices/${frozenNotice.invoiceId}`,
					label: i18nMsg('supplier-invoices-edit-not-draft-link', 'Ouvrir la facture'),
					testid: 'supplier-invoice-edit-not-draft-link',
				}}
			/>
		{:else}
			<SupplierInvoiceNotice
				testid="supplier-invoice-already-completed"
				text={i18nMsg(
					'supplier-invoices-already-completed',
					'Cette pièce a déjà été enregistrée comme facture. Ouvrez-la pour vérifier qu’elle correspond à votre saisie.',
				)}
				link={{
					href: `/supplier-invoices/${frozenNotice.invoiceId}`,
					label: i18nMsg('supplier-invoices-already-completed-link', 'Ouvrir la facture'),
					testid: 'supplier-invoice-already-completed-link',
				}}
			/>
		{/if}
	{/if}
	<!-- E7 : la facture éditée a changé depuis son ouverture (Story 73-1c, D3, D8). L'avis se
	     lit avant le lien et la liste ; il nomme les champs, jamais leurs valeurs ; le lien
	     ouvre la facture enregistrée dans un nouvel onglet, la saisie reste à l'écran. -->
	{#if effectiveState === 'E7' && changedFields !== null && invoiceId !== null}
		<SupplierInvoiceNotice
			testid="supplier-invoice-edit-changed"
			text={i18nMsg(
				'supplier-invoices-edit-changed',
				'Cette facture a été modifiée depuis son ouverture ; ouvrez la facture enregistrée pour comparer. Enregistrer remplacera ce qui est enregistré par votre saisie.',
			)}
			link={{
				href: `/supplier-invoices/${invoiceId}`,
				label: i18nMsg('supplier-invoices-edit-changed-link', 'Ouvrir la facture enregistrée'),
				testid: 'supplier-invoice-edit-changed-link',
			}}
		>
			<div class="w-full">
				<p>{i18nMsg('supplier-invoices-edit-changed-fields', 'Champs qui diffèrent :')}</p>
				<ul class="list-disc pl-5">
					{#each changedFields as field (field)}
						<li>{changedFieldLabel(field)}</li>
					{/each}
				</ul>
			</div>
		</SupplierInvoiceNotice>
	{/if}

	{#if effectiveState !== 'E5'}
		<button
			type="submit"
			class="rounded bg-primary px-4 py-2 text-sm text-primary-foreground disabled:opacity-60"
			data-testid="supplier-invoice-submit"
			disabled={!canSubmitFrom(effectiveState) || scanning || showNewSupplier}
		>
			<!-- Story v017-4b (AC-24 (a)) : la création enregistre un brouillon. -->
			{saving
				? '…'
				: initial === null
					? i18nMsg('supplier-invoices-save-draft', 'Enregistrer le brouillon')
					: i18nMsg('supplier-invoices-save', 'Enregistrer')}
		</button>
	{/if}
</form>
