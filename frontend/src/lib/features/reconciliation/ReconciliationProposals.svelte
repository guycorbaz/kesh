<!--
  Story 8-4 (FR44) — une candidate par tx, checkbox tx-level. Les autres
  factures client ne paraissent que dans le panneau de choix, quand le nom du
  payeur laisse un doute (Story 116-6), quand un loyer n'est pas la seule facture
  possible, ou à la demande, pour un autre loyer du même client (Story 116-2b) ;
  hors de ces cas, voir KF-026 #76.

  Liste de propositions de réconciliation avec sélection par tx
  (checkbox) + actions batch Accept/Reject. Pour chaque transaction
  pending, on affiche `candidates[0]` — la première dans l'ordre que le
  serveur a fixé (`order_candidates`, `routes/reconciliation.rs`, Story
  29-3 : une facture qui porte un signal d'identité passe devant la règle
  d'affectation ; l'écran ne refait pas cet ordre) — et un
  checkbox au niveau tx. Si la transaction n'a aucune candidate,
  on affiche « Aucune correspondance », avec une checkbox comme les
  autres lignes (Story 29-6, #665, AC10) : elle se coche pour être
  rejetée, ou avant « Écriture manuelle » / « Éclater » ;
  « Accepter » ne la traite pas — il est grisé tant qu'une telle ligne
  est cochée, et la rangée des boutons le dit. Erreurs partielles
  affichées en bas via `failed`.

  Story 29-8 (#670, AC4) — un troisième bouton (`LinkSettlementModal`) : la
  transaction se rattache au règlement déjà saisi depuis la fiche de la
  facture, sans écriture. Story v017-3a (#671, AC-13) — renommé « Rattacher à
  une écriture existante », il est offert sur toute ligne en CHF de montant
  non nul, débit compris : la transaction se rattache aussi à une écriture
  déjà passée sur le compte de la banque (règlement fournisseur payé depuis
  la fiche, écriture saisie au journal…), sans écriture.

  Story 15-5c (AC3, #492, choix C38) — chaque refus de `failed[]` est affiché
  par son LIBELLÉ traduit (`failedProposalLabel`) et désigne la transaction par
  sa date, son montant et sa contrepartie, relevés AVANT le rechargement qui
  suit le lot (la transaction acceptée ou rejetée n'est plus dans la liste
  ensuite). Le compteur et les *Échecs partiels* restent affichés même quand
  le lot a vidé la liste.

  Story 30-1b (#686, AC-b11) — un débit reçoit des factures FOURNISSEUR
  (`candidateType = 'supplier_invoice'`) : badge « Facture fournisseur », nom
  du fournisseur, numéro (à défaut `#id`) et montant ; « Accepter » envoie
  `{ type: 'supplier_invoice', bankTransactionId, supplierInvoiceId }`. Une
  ligne qui porte un `notice` l'affiche À LA PLACE de toute proposition ;
  « Accepter » reste grisé pour elle, comme pour toute ligne sans candidate.
  Le texte de l'avis ne conseille jamais de confirmer le lot (qui compterait la
  dépense deux fois) et ne cite aucun numéro d'issue.

  Story 34-4 (#828, AC-5, AC-6) — une ligne qui semble déjà comptabilisée
  (`alreadyBooked`, `already-booked.ts`) porte un avertissement sous elle ; *Accepter (N)*,
  *Écriture manuelle* et *Éclater* demandent alors confirmation
  (`AlreadyBookedConfirmDialog`) ; *Rattacher à une écriture existante*, non.
  *Continuer quand même* reprend le geste tel quel, que le serveur accepte — sauf dans le cas de
  la Story 74-2 ci-dessous.

  Story 74-2 (#1596, D6) — la réception d'un versement de prestataire déjà comptabilisée
  (`isPostedByProvider`, `providerPostedCount > 0`) : le serveur refuse tout geste qui passerait
  une seconde écriture (`RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`). L'avertissement prend la
  forme « versement » ; *Écriture manuelle*, *Éclater* et *Régler des factures…* sont
  désactivés sur la ligne (`aria-describedby` vers l'avertissement, qui dit pourquoi) ;
  *Accepter* ne demande plus de confirmation pour elle (le serveur la rend dans
  `failed[]`, avec son libellé) ; *Rejeter* garde sa confirmation ; *Rattacher à une écriture
  existante* reste le geste.

  Story 35-4 (#1023, #1024) — *Rejeter* demande aussi confirmation quand la sélection contient
  une ligne signalée : un rejet retire la ligne sans écriture, et un encaissement réel quitterait
  la liste sans être aux livres. Le dialogue le dit (*Rejeter quand même*). Une relecture de la
  liste (`load()`) referme toute confirmation ouverte : elle ne peut jamais être validée sur des
  lignes qui ne sont plus celles de la liste.

  Story 43-3 (#823, D1) — *Régler des factures…* (`GroupSettlementModal`) : une ligne du
  relevé règle plusieurs factures, ajoutées une à une par recherche. Offert à la même condition
  que *Rattacher* (`canLink` : CHF, montant non nul). Il passe une écriture : il entre dans la
  garde « déjà comptabilisée » comme *Écriture manuelle* et *Éclater* (geste `group`).

  Story tva4b-6 (AC-1 à AC-4, AC-7) — le paiement (débit) ou le remboursement (crédit) d'un
  décompte de TVA déposé est proposé (`candidateType = 'vat_liability'`, tva4b-4) : badge « TVA »,
  libellé de la cible avec un lien vers le décompte, montant confirmé sans signe, référence RF,
  l'écart et la proposition au montant seul dits en texte ; « Accepter » envoie
  `{ type: 'vat_liability', bankTransactionId, target }`, la cible recopiée de la candidate ; le bilan
  nomme chaque paiement accepté. La colonne *Proposition* est fermée : un genre inconnu se rend
  neutre (jamais comme une facture) et compte comme une ligne sans proposition (*Accepter* grisé).

  Story 116-6 (#223, AC-5 à AC-8) — la ligne en attente d'un geste (`review` du serveur) : confirmer
  le client d'un nom douteux, ou choisir la facture dans un panneau (`InvoiceChoicePanel`). `proposals`
  porte la facture choisie en tête (`withChoice`) ; ce que la ligne attend, écart compris, vient du
  seul `awaitingGesture`. Une ligne qui attend un choix ne montre ni facture, ni score, ni écart.

  Story 116-2a (#223, AC-6 à AC-10) — un loyer payé en moins : la page lit les réglages de facturation
  avec la liste (`rentSettings`, seulement si une ligne en propose un). Jusqu'au seuil, la ligne garde
  la marque et *Traiter l'écart*, qui ouvre `RentRestPanel` (garder le reste dû, ou l'abandonner) ;
  au-delà, elle dit le reste qui demeurera dû, sans marque, et *Accepter* est actif.

  Story 116-2b (#223, AC-6 à AC-9) — un locataire qui doit plusieurs loyers : la ligne dit celui que le
  paiement règle et ceux qui resteront dus (`rent-remaining.ts`), et offre *Choisir un autre loyer*
  (`choiceScope`). Deux lignes cochées qui paieraient trop le même loyer grisent *Accepter*.

  Story 116-4b (#2278) — le tableau est `ui/table` ; les textes passent à la ligne (tout, sauf date, montant et
  score) ; les couleurs sont celles du thème. Aucune règle n'a changé.
-->
<script lang="ts">
	import { tick } from 'svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		supplierInvoiceLongLabel,
		supplierInvoiceShortLabel,
	} from '$lib/features/supplier-invoices/supplier-invoice-label';
	// v0172-correctifs (#880, C-v0172b-11) : date en forme suisse, cellule et `aria-label`.
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import {
		acceptProposals,
		getProposals,
		PROPOSALS_DEFAULT_LIMIT,
		PROPOSALS_MAX_LIMIT,
		rejectProposals,
	} from './reconciliation.api';
	import type {
		FailedProposal,
		ReconciliationProposal,
	} from './reconciliation.types';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import TransactionDetails from './TransactionDetails.svelte';
	import ScoreBadge from './ScoreBadge.svelte';
	import { failedProposalLabel } from './failed-proposal-label';
	import ManualMatchModal from './ManualMatchModal.svelte';
	import TransactionSplitModal from './TransactionSplitModal.svelte';
	import LinkSettlementModal from './LinkSettlementModal.svelte';
	import GroupSettlementModal from './GroupSettlementModal.svelte';
	import AlreadyBookedConfirmDialog from './AlreadyBookedConfirmDialog.svelte';
	import GapTreatmentPanel from './GapTreatmentPanel.svelte';
	import InvoiceChoicePanel from './InvoiceChoicePanel.svelte';
	import RentRestPanel from './RentRestPanel.svelte';
	import {
		answerFor,
		awaitingGesture,
		carryAnswers,
		choiceScope,
		clientLabel,
		currentAnswer,
		displayedProposals,
		type AwaitedGesture,
		type ReviewAnswer,
	} from './row-review';
	import { overpaidRents, rentSummary, type RemainingRent } from './rent-remaining';
	import { TriangleAlert } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { Notice } from '$lib/components/ui/notice';
	import * as Table from '$lib/components/ui/table';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import {
		amountChangedText,
		displayDue,
		formatUnits,
		isRent,
		loadDifferenceAccountContext,
		reasonWithoutFinalPeriod,
	} from './group-settlement';
	import {
		acceptItemOf,
		carryTreatments,
		gapNoticeText,
		gapToTreat,
		isUnderpaidRentRow,
		proposalGap,
		rentPartialText,
		rentRest,
		settleLossesAfterBatch,
		standingTreatments,
		treatedText,
		treatmentKey,
		treatmentOf,
		type GapTreatmentChoice,
		type LossFailure,
		type LossLine,
		type RentSettings,
	} from './proposal-gap';
	import {
		acknowledgment,
		alreadyBookedWarning,
		describeTransaction,
		isAlreadyBooked,
		isPostedByProvider,
		postedByProviderNotice,
	} from './already-booked';
	import { formatAmountString } from '$lib/features/open-items/open-items-labels';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — passe les comptes aux modales de rapprochement,
	// filtrées par `counterpartyAccounts`.
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { listBankAccounts } from '$lib/features/bank-accounts/bank-accounts.api';
	// Story 82-5b (AC-3, AC-4) — le code TVA d'un candidat de règle : le composant partagé de la
	// feature `provider` (sens d'import `reconciliation` → `provider`), la liste des codes et les
	// inscriptions, lues à chaque chargement des propositions.
	import { SvelteMap } from 'svelte/reactivity';
	import VatProposalLine from '$lib/features/provider/VatProposalLine.svelte';
	import VatAcceptWarnings from '$lib/features/provider/VatAcceptWarnings.svelte';
	import { bodyVatCodeId, choiceOf } from '$lib/features/provider/vat-proposal';
	import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { registrationAt, type VatRegistrationsRead } from '$lib/features/vat-codes/vat-code-visibility';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
	// Story tva4b-6 (AC-1 à AC-4, AC-7) — le paiement d'une dette de TVA proposé : la référence et
	// les phrases de sa cible (un seul `switch`, `vat-liability-label.ts`), le montant sans signe, la
	// référence RF, le lien vers la référence de la cible (`href` : décompte ou acompte, 87-5b), la
	// pastille de ton neutre (charte CO1, C-6-17).
	import type { ReconciliationCandidate, VatLiabilityCandidate } from './reconciliation.types';
	import type { VatReturnNotice } from '$lib/features/vat-returns/vat-returns.types';
	import {
		sameVatLiabilityTarget,
		vatLiabilityGapOf,
		vatLiabilityPhrases,
		vatLiabilityTargetLabel,
	} from './vat-liability-label';
	import {
		formatRfReference,
		unsignedAmountString,
		vatReturnHref,
	} from '$lib/features/vat-returns/vat-returns-labels';
	import { MARKER, splitAroundPlaceholder } from '$lib/shared/utils/split-around-placeholder';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { authState } from '$lib/app/stores/auth.svelte';

	type Props = {
		bankAccountId: number;
	};
	let { bankAccountId }: Props = $props();

	// #2114 : ces gestes sont Comptable+ ; le masquage ne protège rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	// Story 116-6 (AC-8) — la liste telle que le serveur l'a servie, les réponses aux lignes en
	// attente (par transaction), et les lignes dont la réponse est tombée au rechargement. La liste
	// affichée, et envoyée, porte la facture choisie en tête.
	let served = $state<ReconciliationProposal[]>([]);
	let answers = $state<Map<number, ReviewAnswer>>(new Map());
	let lostAnswers = $state<Set<number>>(new Set());
	const proposals = $derived(displayedProposals(served, answers));
	// Story 8-5a-base FR45 — manual match modal state.
	let manualOpen = $state(false);
	let manualProposal = $state<ReconciliationProposal | null>(null);
	// Story 8-5a-bis FR48 — split modal state.
	let splitOpen = $state(false);
	let splitProposal = $state<ReconciliationProposal | null>(null);
	// Story 29-8 (#670) — modale de rattachement ; « Rattacher à une écriture
	// existante » depuis la Story v017-3a (#671).
	let linkOpen = $state(false);
	let linkProposal = $state<ReconciliationProposal | null>(null);
	// Story 43-3 (#823) — modale du règlement groupé.
	let groupOpen = $state(false);
	let groupProposal = $state<ReconciliationProposal | null>(null);
	let accounts = $state<AccountResponse[]>([]);
	// γ refactor BS1 — checkbox tx-level top-1 only : selected = Set<txId>
	// (l'invoiceId top-1 est ré-extrait au moment du submit).
	let selected = $state<Set<number>>(new Set());
	let loading = $state(false);
	let busy = $state(false);
	/** L'erreur de la LECTURE : elle tient la place de la liste, avec *Réessayer*. */
	let errorMsg = $state<string | null>(null);
	/**
	 * Story 120-6a (#2279) — l'erreur d'un GESTE (*Accepter*, *Rejeter*) : elle se lit au-dessus de la
	 * liste, qui reste avec sa sélection et ses traitements d'écart. Effacée au départ d'un geste et de
	 * toute relecture.
	 */
	let gestureError = $state<string | null>(null);
	let failed = $state<FailedProposal[]>([]);
	// Story 15-5c (AC3) — transactions du lot, relevées avant le `load()` qui
	// suit : un refus doit pouvoir nommer une transaction sortie de la liste.
	let failedTx = $state<Map<number, ReconciliationProposal['transaction']>>(new Map());
	let lastSuccessCount = $state(0);
	// Story 82-5b (AC-3) — la liste des codes TVA (sans date) et les inscriptions, lues avec les
	// propositions dans un lot tolérant ; les choix de code par transaction (clé = identifiant de
	// la transaction : absente = aucun choix, `null` = « Aucune »), remis à zéro à chaque
	// rechargement ; (AC-4) les avertissements des règles acceptées du dernier lot.
	let vatCodes = $state<VatCodeResponse[]>([]);
	let vatRegistrations = $state<VatRegistrationsRead>('pending');
	// Codes et inscriptions arrivent ensemble : tant que la première lecture est en vol, la ligne
	// ne dit rien de l'absence du code proposé (revue de code P1, L1).
	const vatCodesPending = $derived(vatRegistrations === 'pending');
	const vatChoices = new SvelteMap<string, number | null>();
	let acceptedWarnings = $state<{ warning: VatEntryWarning; journalEntryId: number | null }[]>([]);
	/**
	 * Story tva4b-6 (AC-4, C-6-10) — le bilan des paiements de TVA acceptés du dernier lot : une
	 * phrase par paiement, et l'écart laissé au compte de décompte. Comme `acceptedWarnings`, il
	 * survit à la relecture qui suit le lot et se remet à zéro avec `clearBatchReport()`.
	 */
	let acceptedVatLiabilities = $state<{ id: number; text: string; gap: string | null; notices: VatReturnNotice[] }[]>([]);

	/** Les genres de candidate que l'écran sait rendre et accepter (AC-7, C-6-15). */
	const KNOWN_CANDIDATE_TYPES: ReadonlySet<string> = new Set(['invoice', 'rule', 'supplier_invoice', 'vat_liability']);

	/**
	 * Story tva4b-6 (AC-7, C-6-15) — la première candidate d'une ligne, si l'écran sait la rendre et
	 * construire son corps ; `null` pour une ligne sans candidate, d'un genre inconnu (serveur plus
	 * récent) ou d'une candidate `vat_liability` sans son objet. Une telle ligne se traite comme une
	 * ligne sans candidate : cochable pour *Rejeter*, mais *Accepter* grisé.
	 */
	function acceptableCandidate(p: ReconciliationProposal): ReconciliationCandidate | null {
		const c = p.candidates[0];
		if (!c || !KNOWN_CANDIDATE_TYPES.has(c.candidateType)) return null;
		if (c.candidateType === 'vat_liability' && !c.vatLiability) return null;
		return c;
	}
	// Story 101-9c (#2050) — les traitements retenus des lignes à écart, par clé de candidate
	// (`treatmentKey`) ; le panneau ouvert, un seul à la fois — sa ligne et son genre : l'écart, ou
	// le choix d'une facture (Story 116-6) ; les soldes de perte qui ont échoué au dernier lot
	// (bilan, effacé par `clearBatchReport`).
	let treatments = $state<Map<string, GapTreatmentChoice>>(new Map());
	let openPanel = $state<{ tx: number; kind: 'gap' | 'choice' } | null>(null);
	let lossFailures = $state<LossFailure[]>([]);
	// Story 116-2a (AC-8) — les réglages de facturation pour un loyer payé en moins : `undefined` tant
	// qu'ils ne sont pas lus (une ligne de loyer attend, *Accepter* aussi), `null` s'ils sont illisibles.
	let rentSettings = $state<RentSettings>(undefined);
	/** Ce que l'écran a retenu, et ce qu'il a lu : l'état que lit `awaitingGesture`. */
	const gestureState = $derived({ answers, treatments, settings: rentSettings });

	/**
	 * Story 116-2a (AC-8) — lit les réglages si une ligne propose un loyer payé en moins, sous toutes ses
	 * factures (un choix peut en mettre une autre en tête). Relus à chaque chargement ; les réponses
	 * qu'un seuil ou un compte changé n'admet plus tombent, et la ligne le dit.
	 */
	async function readRentSettings(rows: ReconciliationProposal[], myGen: number): Promise<void> {
		rentSettings = undefined;
		if (!rows.some((p) => p.candidates.some((c) => isUnderpaidRentRow({ ...p, candidates: [c] })))) return;
		const settings = await loadDifferenceAccountContext();
		if (myGen !== loadGen) return;
		rentSettings = settings;
		const standing = standingTreatments(proposals, treatments, settings);
		treatments = standing.treatments;
		lostAnswers = new Set([...lostAnswers, ...standing.lost]);
	}

	/** Relève, avant l'envoi d'un lot, les transactions qui le composent. */
	function snapshotSelected(): void {
		const next = new Map<number, ReconciliationProposal['transaction']>();
		for (const p of proposals) {
			if (selected.has(p.bankTransactionId)) next.set(p.bankTransactionId, p.transaction);
		}
		failedTx = next;
	}

	/**
	 * Efface le bilan du dernier lot — compteur, *Échecs partiels* et transactions relevées.
	 *
	 * Revue de code P1 de la 15-5c (B1, E3) : le bilan est rendu hors des branches de la liste
	 * (C38) ; sans remise à zéro, celui d'un lot ancien survivait à une écriture manuelle ou
	 * à un éclatement. Appelée à l'ouverture de tout nouveau bilan — lot, écriture manuelle,
	 * éclatement.
	 */
	function clearBatchReport(): void {
		failed = [];
		lastSuccessCount = 0;
		failedTx = new Map();
		acceptedWarnings = [];
		acceptedVatLiabilities = [];
		lossFailures = [];
	}

	/**
	 * « date · montant devise · contrepartie », ou `TX #<id>` si la transaction n'a pas été relevée.
	 * v0172-correctifs (#880, C-v0172b-31) : la date en forme suisse — site hors de
	 * l'inventaire de la fiche (le motif M₁ ne lit que les interpolations du gabarit).
	 */
	function describeTx(id: number): string {
		const t = failedTx.get(id);
		if (!t) return `TX #${id}`;
		// Story 34-4 : la désignation est partagée avec la confirmation (`describeTransaction`).
		return describeTransaction(t);
	}

	// H7 Pass 1 code review — generation tag pour drop les responses
	// `getProposals` stale (race sur fast account switch).
	let loadGen = 0;

	// Story 29-9 (#649, AC2) — combien de transactions la liste demande, et s'il en reste
	// au-delà (`hasMore` du serveur). `limit` part du défaut (100) et ne monte qu'au plafond
	// (500), par le bouton « Afficher aussi les plus anciennes » ; il tient ensuite pour
	// tous les rechargements (lot, affectation, éclatement, rattachement). Le `{#key
	// selectedId}` de `routes/(app)/reconciliation/+page.svelte` remonte ce composant à
	// chaque changement de compte, ce qui remet `limit` à 100 : ⚠️ retirer ce `{#key}`
	// exigerait de remettre `limit` à zéro au changement de compte.
	let limit = $state(PROPOSALS_DEFAULT_LIMIT);
	let hasMore = $state(false);

	async function load() {
		// Story 35-4 (#1024, D3) — une relecture referme la confirmation « déjà comptabilisée » :
		// les lignes qu'elle nomme peuvent ne plus être celles de la liste. Écriture SANS lecture
		// préalable (pas de `if (pendingGesture)`) : l'`$effect` qui appelle `load()` suit ce que
		// la fonction lit avant son premier `await`, et une lecture ferait de chaque demande de
		// confirmation le déclencheur d'une relecture, qui la refermerait aussitôt.
		pendingGesture = null;
		const myGen = ++loadGen;
		loading = true;
		errorMsg = null;
		// Story 120-6a — écriture SANS lecture, comme `pendingGesture` : lue ici, `gestureError`
		// deviendrait une dépendance de l'`$effect`, et chaque échec d'un geste relirait la liste.
		gestureError = null;
		try {
			// `limit` est lu ici, avant le premier `await` : l'`$effect` qui appelle `load()` le
			// suit, si bien que changer `limit` recharge la liste.
			// Story 82-5b (AC-3) — codes TVA et inscriptions, lus en même temps que la liste,
			// tolérants (`[]`, `'unknown'`) : leur échec ne masque pas les propositions, et leur
			// lecture ne retarde ni la liste ni la fin de `load()` (posés à leur arrivée, sous la
			// même garde de génération).
			void Promise.all([
				listVatCodes().catch(() => [] as VatCodeResponse[]),
				getVatSettings().then(
					(s) => s.registrations as VatRegistrationsRead,
					() => 'unknown' as const,
				),
			]).then(([codes, registrations]) => {
				if (myGen !== loadGen) return;
				vatCodes = codes;
				vatRegistrations = registrations;
			});
			const r = await getProposals(bankAccountId, limit);
			if (myGen !== loadGen) return; // stale response, drop
			const before = proposals;
			served = r.proposals;
			// Story 116-6 (AC-8) — les réponses d'abord : les écarts traités se lisent ensuite sur la
			// facture choisie. Lu après le premier `await` : aucune dépendance de l'`$effect`.
			const carried = carryAnswers(r.proposals, answers, lostAnswers);
			answers = carried.answers;
			hasMore = r.hasMore;
			selected = new Set();
			vatChoices.clear();
			// Story 101-9c (AC5) — un traitement ne survit qu'à sa candidate inchangée (clé) ; le
			// panneau se referme. Lu après le premier `await` : aucune dépendance de l'`$effect`.
			// Story 116-2a (AC-8) : la réponse tombée d'un loyer se dit.
			const kept = carryTreatments(before, displayedProposals(r.proposals, carried.answers), treatments);
			treatments = kept.treatments;
			lostAnswers = new Set([...carried.lost, ...kept.lost]);
			openPanel = null;
			void readRentSettings(r.proposals, myGen);
		} catch (e) {
			if (myGen !== loadGen) return;
			errorMsg = errorMessageOf(e);
		} finally {
			if (myGen === loadGen) loading = false;
		}
	}

	$effect(() => {
		void load();
	});

	/**
	 * Story 29-9 (#649, AC2) — porte la liste au plafond. Ne fait QUE poser `limit` : l'`$effect`
	 * ci-dessus, qui suit `limit`, recharge. ⚠️ Appeler `load()` en plus enverrait deux requêtes.
	 * Le rechargement vide la sélection, comme tout rechargement.
	 */
	function showOlder(): void {
		limit = PROPOSALS_MAX_LIMIT;
	}

	// Story 8-5a-base — load accounts une fois (utilisé par le ManualMatchModal,
	// pré-filtré dans la modal).
	$effect(() => {
		void (async () => {
			try {
				accounts = await fetchAccounts();
			} catch {
				// Silencieux : la modal affichera un select vide si erreur,
				// le user ne peut pas réconcilier sans accounts mais le
				// flow accept/reject reste fonctionnel.
				accounts = [];
			}
		})();
	});

	// Story 15-6d (AC4, #524) — compte comptable du compte bancaire monté, que les dialogues
	// *Écriture manuelle* et *Éclater* (Story 34-3, AC-3) écartent des contreparties (une écriture
	// `D banque / C banque` est nulle). Résolu UNE fois, au montage : la page remonte ce composant à chaque changement de
	// compte bancaire (`{#key selectedId}`, `routes/(app)/reconciliation/+page.svelte`), si bien
	// qu'une réponse ne peut pas arriver pour un autre `bankAccountId` que celui du montage —
	// d'où l'absence de garde de génération (choix C-15-6-28). ⚠️ Retirer ce `{#key}` exigerait
	// la garde. Repli `null` — aucun filtrage, la garde serveur de `POST /reconciliation/manual`
	// (ou `/split`) tranche — pendant le chargement, en cas d'échec (ignoré sans message, comme le chargement
	// des comptes ci-dessus), et si le compte bancaire est absent de la liste (archivé, ou
	// clos depuis la Story 28-4b : `listBankAccounts()` n'en rend aucun des deux) ou non lié.
	let bankLedgerAccountId = $state<number | null>(null);
	$effect(() => {
		const mountedBankAccountId = bankAccountId;
		void (async () => {
			try {
				const list = await listBankAccounts();
				bankLedgerAccountId =
					list.find((ba) => ba.id === mountedBankAccountId)?.journalAccountId ?? null;
			} catch {
				bankLedgerAccountId = null;
			}
		})();
	});

	function openManualMatch(p: ReconciliationProposal) {
		manualProposal = p;
		manualOpen = true;
	}

	async function onManualSuccess() {
		clearBatchReport();
		manualOpen = false;
		manualProposal = null;
		await load();
	}

	function openSplit(p: ReconciliationProposal) {
		splitProposal = p;
		splitOpen = true;
	}

	async function onSplitSuccess() {
		clearBatchReport();
		splitOpen = false;
		splitProposal = null;
		await load();
	}

	/**
	 * Story v017-3a (#671, AC-13) — miroir de la condition 1 du serveur
	 * (`transaction_can_be_linked_to_entry`) : toute transaction en CHF de montant non nul,
	 * crédit ou débit, se rattache à une écriture existante. Un crédit offre en plus la
	 * section des règlements de factures clients (Story 29-8, `transaction_can_be_linked`) ;
	 * le dialogue en décide.
	 */
	function canLink(p: ReconciliationProposal): boolean {
		return Number(p.transaction.amount) !== 0 && p.transaction.currency === 'CHF';
	}

	function openLink(p: ReconciliationProposal) {
		linkProposal = p;
		linkOpen = true;
	}

	/**
	 * Un rattachement réussi ouvre un nouveau bilan : celui du lot précédent est effacé, puis
	 * le compteur dit l'opération réussie (choix C-29-8-32), et la liste est relue.
	 */
	async function onLinkSuccess() {
		clearBatchReport();
		lastSuccessCount = 1;
		linkOpen = false;
		linkProposal = null;
		await load();
	}

	/**
	 * Story 43-3 (#823, D1) — *Régler des factures…* : la même condition que le rattachement
	 * (`canLink`, CHF, montant non nul) ; un crédit règle des factures clients, un débit (D6,
	 * commit retirable) des factures fournisseur. ⚠️ Retirer le commit D6 ramène ici la garde du
	 * crédit seul. Quand le multi-devise arrivera, cette condition est le seul point à élargir.
	 */
	function canGroup(p: ReconciliationProposal): boolean {
		return canLink(p);
	}

	function openGroup(p: ReconciliationProposal) {
		groupProposal = p;
		groupOpen = true;
	}

	/** Story 43-3 — un règlement groupé enregistré ouvre un nouveau bilan, comme un rattachement. */
	async function onGroupSuccess() {
		clearBatchReport();
		lastSuccessCount = 1;
		groupOpen = false;
		groupProposal = null;
		await load();
	}

	/**
	 * Story 43-3 (D5), #2370 (D4) — l'une des trois fenêtres d'écriture (*Écriture manuelle*,
	 * *Éclater*, *Régler des factures…*) s'est fermée sur un refus de la transaction : la liste est
	 * relue, et le geste se refait depuis la ligne relue, donc par la confirmation si elle est signalée.
	 */
	async function onGestureStale() {
		manualOpen = splitOpen = groupOpen = false;
		manualProposal = splitProposal = groupProposal = null;
		// Seul tombe le compte des succès d'un geste ancien, qui se lirait comme celui de ce paiement ;
		// les *Échecs partiels* d'un lot restent (revue P2 de la 116-2a).
		lastSuccessCount = 0;
		await load();
	}

	/**
	 * Story 34-4 (#828, AC-6) — le geste qui attend la confirmation d'une ligne signalée « déjà
	 * comptabilisée », et les lignes signalées qu'il concerne (relevées à la demande).
	 * *Accepter*, *Écriture manuelle*, *Éclater* et, depuis la Story 43-3 (#823, D1), *Régler
	 * des factures…* passent par là parce qu'ils passeraient une écriture ; *Rejeter* depuis
	 * la Story 35-4 (#1023), parce qu'il retirerait de la liste, sans écriture, un mouvement
	 * peut-être réel.
	 */
	type GuardedGesture =
		| { kind: 'accept' }
		| { kind: 'reject' }
		| { kind: 'manual'; proposal: ReconciliationProposal }
		| { kind: 'split'; proposal: ReconciliationProposal }
		| { kind: 'group'; proposal: ReconciliationProposal };
	let pendingGesture = $state<GuardedGesture | null>(null);
	let confirmTransactions = $state<ReconciliationProposal[]>([]);
	// Story 35-4 (#1023, D2) — ce que le dialogue dit : le geste (écriture ou rejet) et le nombre
	// de lignes cochées, relevés à la demande comme `confirmTransactions` et, comme elle, gardés
	// pendant la transition de fermeture.
	let confirmKind = $state<'write' | 'reject'>('write');
	let confirmSelectedCount = $state(0);

	/** Demande confirmation si `flagged` n'est pas vide ; sinon, exécute le geste aussitôt. */
	function guard(gesture: GuardedGesture, flagged: ReconciliationProposal[]): void {
		if (flagged.length === 0) {
			runGesture(gesture);
			return;
		}
		confirmTransactions = flagged;
		confirmKind = gesture.kind === 'reject' ? 'reject' : 'write';
		confirmSelectedCount = selected.size;
		pendingGesture = gesture;
	}

	function runGesture(gesture: GuardedGesture): void {
		switch (gesture.kind) {
			case 'accept':
				void onAccept();
				return;
			case 'reject':
				void onReject();
				return;
			case 'manual':
				openManualMatch(gesture.proposal);
				return;
			case 'split':
				openSplit(gesture.proposal);
				return;
			case 'group':
				openGroup(gesture.proposal);
				return;
			default: {
				const inconnu: never = gesture;
				throw new Error(`geste inconnu : ${JSON.stringify(inconnu)}`);
			}
		}
	}

	/**
	 * Les lignes cochées qui sont signalées « déjà comptabilisées ». Story 74-2 (#1596, D6) :
	 * pour *Accepter* (`forAccept`), sans les lignes [`isPostedByProvider`] — le serveur les refuse
	 * et les rend dans `failed[]`, il n'y a rien à confirmer ; pour *Rejeter*, toutes.
	 */
	function selectedFlagged(forAccept: boolean): ReconciliationProposal[] {
		return proposals.filter(
			(p) =>
				selected.has(p.bankTransactionId) &&
				isAlreadyBooked(p) &&
				!(forAccept && isPostedByProvider(p)),
		);
	}

	/**
	 * *Accepter (N)* : confirmation si la sélection contient une ligne signalée (hors réception d'un
	 * versement de prestataire, Story 74-2) ; lot entier.
	 */
	function requestAccept(): void {
		guard({ kind: 'accept' }, selectedFlagged(true));
	}

	/**
	 * Story 35-4 (#1023, D1) — *Rejeter* : confirmation si la sélection contient une ligne
	 * signalée ; sinon le rejet part aussitôt. Confirmé, le lot entier part.
	 */
	function requestReject(): void {
		guard({ kind: 'reject' }, selectedFlagged(false));
	}

	/**
	 * *Écriture manuelle*, *Éclater*, *Régler des factures…* : confirmation sur une ligne
	 * signalée. Story 74-2 (#1596, D6) : sur une ligne [`isPostedByProvider`], le bouton est
	 * désactivé ; la demande ne fait rien non plus (le serveur refuserait le geste) — un événement
	 * délégué peut atteindre le gestionnaire d'un bouton désactivé.
	 */
	function requestManualMatch(p: ReconciliationProposal): void {
		if (isPostedByProvider(p)) return;
		guard({ kind: 'manual', proposal: p }, isAlreadyBooked(p) ? [p] : []);
	}

	function requestSplit(p: ReconciliationProposal): void {
		if (isPostedByProvider(p)) return;
		guard({ kind: 'split', proposal: p }, isAlreadyBooked(p) ? [p] : []);
	}

	/**
	 * Story 74-2 (#1596, D6) — l'identifiant de l'avertissement d'une ligne, que désignent les
	 * boutons désactivés (`aria-describedby`) : un bouton désactivé ne prend pas le focus et
	 * ne reçoit pas la souris ; la phrase reste lisible dans l'avertissement.
	 */
	function warningId(p: ReconciliationProposal): string {
		return `already-booked-warning-${p.bankTransactionId}`;
	}

	/**
	 * Story 101-9b (#2050, AC19) — l'identifiant de la bulle de *Régler des factures…*, que le
	 * bouton nomme en `aria-describedby` tant qu'elle est ouverte. Posé par l'écran : bits-ui
	 * (2.16) rend ici une description vide et ne pose pas d'identifiant sur le contenu affiché
	 * (constaté par la spec Playwright) : l'identifiant va à un `<span>` dans la bulle.
	 */
	function groupHintId(p: ReconciliationProposal): string {
		return `group-settlement-hint-${p.bankTransactionId}`;
	}

	/** Story 43-3 (#823, D1) — *Régler des factures…* : confirmation sur une ligne signalée. */
	function requestGroup(p: ReconciliationProposal): void {
		if (isPostedByProvider(p)) return;
		guard({ kind: 'group', proposal: p }, [p].filter(isAlreadyBooked));
	}

	/**
	 * *Continuer quand même* (ou *Rejeter quand même*) : le geste reprend tel quel. Depuis la
	 * Story 35-4 (#1024, D3), une relecture de la liste referme la confirmation (`load()`) : le
	 * geste confirmé porte donc toujours sur la liste que la confirmation a vue : la ligne que
	 * portent *Écriture manuelle*, *Éclater* et *Régler des factures…* est celle
	 * qu'a relevée la demande (`guard`), sans relecture dans la liste. Cet invariant est tenu par
	 * `ReconciliationProposals.test.ts` (« AC4 … une relecture de la liste referme la confirmation »),
	 * pour les cinq gestes. *Accepter* et *Rejeter* relisent la sélection (`onAccept`, `onReject`,
	 * gardés par `selected.size === 0`). Le `if (!gesture)` reste : un second clic sur *Continuer*
	 * pendant la transition de fermeture trouve le geste déjà consommé.
	 *
	 * `confirmTransactions` n'est pas vidé ici ni à *Annuler* : le dialogue garde sa liste pendant
	 * sa transition de fermeture ; la demande suivante la remplace (`guard`).
	 */
	function confirmGesture(): void {
		const gesture = pendingGesture;
		pendingGesture = null;
		if (!gesture) return;
		runGesture(gesture);
	}

	/** *Annuler* : rien n'est fait. */
	function cancelGesture(): void {
		pendingGesture = null;
	}

	// Story 29-6 (#665, AC10) — une ligne sans proposition se coche (pour
	// « Rejeter ») ; « Accepter » ne la traite pas : grisé, gardé, et dit.
	// Story tva4b-6 (AC-7, C-6-15) — une ligne dont la candidate est d'un genre inconnu compte
	// comme une ligne sans proposition : le `throw` d'`onAccept` ne fait jamais échouer le lot.
	const selectionHasUnmatched = $derived(
		proposals.some((p) => selected.has(p.bankTransactionId) && acceptableCandidate(p) === null),
	);

	/**
	 * Story 116-6 (AC-5) — les lignes cochées en attente d'un geste, et lequel (`awaitingGesture`,
	 * mécanisme unique) : *Accepter* reste grisé tant qu'il y en a une.
	 */
	const selectionAwaiting = $derived(
		proposals.flatMap((p) => {
			const gesture = selected.has(p.bankTransactionId) ? awaitingGesture(p, gestureState) : null;
			return gesture === null ? [] : [{ tx: p.bankTransactionId, gesture, rest: rentRest(p, rentSettings) }];
		}),
	);
	/**
	 * Story 101-9c (#2050, AC4, Q-k) — combien de lignes cochées attendent le traitement d'un écart.
	 * Une ligne qui n'attend que la lecture des réglages (Story 116-2a) n'a encore rien à traiter.
	 */
	const selectionUntreatedGaps = $derived(
		selectionAwaiting.filter((a) => a.gesture === 'gap' && a.rest !== 'pending').length,
	);
	const GAP_BLOCKED_ID = 'reconciliation-gap-accept-blocked';
	/** Les lignes cochées qui attendent un choix ou une confirmation. */
	const selectionReviews = $derived(selectionAwaiting.filter((a) => a.gesture !== 'gap'));
	/**
	 * Story 116-2b (AC-8) — les loyers que plusieurs lignes cochées paieraient trop. Une ligne qui attend un
	 * choix n'a pas encore de loyer.
	 */
	const selectionOverpaidRents = $derived(
		overpaidRents(
			proposals.filter(
				(p) => selected.has(p.bankTransactionId) && awaitingGesture(p, gestureState) !== 'choose',
			),
		),
	);
	const SAME_RENT_ID = 'reconciliation-rent-same-twice';
	const REVIEW_MISSING_ID = 'reconciliation-review-missing';
	/** Ce qui décrit *Accepter* grisé : les réponses qui manquent, puis (Story 116-2a) les loyers à traiter. */
	const acceptDescribedBy = $derived(
		[
			...(selectionReviews.length > 0 ? [REVIEW_MISSING_ID, ...selectionReviews.map((a) => reviewReasonId(a.tx))] : []),
			...(selectionAwaiting.some((a) => a.gesture === 'gap' && a.rest === 'ask') ? [GAP_BLOCKED_ID] : []),
			...(selectionOverpaidRents.length > 0 ? [SAME_RENT_ID] : []),
		].join(' ') || undefined,
	);

	/** La phrase d'une ligne en attente d'un choix ou d'une confirmation, que désignent ses contrôles. */
	function reviewReasonId(tx: number): string {
		return `reconciliation-review-reason-${tx}`;
	}

	/** L'identifiant de la phrase d'une réponse tombée, que désigne la case de sa ligne. */
	function reviewLostId(tx: number): string {
		return `reconciliation-review-lost-${tx}`;
	}

	/** Le texte de cette phrase, selon la raison du serveur. */
	function reviewReasonText(p: ReconciliationProposal, gesture: AwaitedGesture | null): string {
		if (gesture === 'choose' && p.review?.reason === 'rent_uncertain') {
			return i18nMsg(
				'reconciliation-review-rent-uncertain',
				'Plusieurs factures peuvent correspondre à ce paiement. Choisissez la bonne.',
			);
		}
		if (gesture === 'choose') {
			return i18nMsg(
				'reconciliation-review-several-customers',
				'Le nom du payeur correspond à plusieurs clients. Choisissez la bonne facture.',
			);
		}
		const noName = i18nMsg('reconciliation-review-no-name', 'non indiqué');
		const names = {
			bank: p.transaction.counterpartyName?.trim() || noName,
			contact: p.candidates[0]?.contactName?.trim() || noName,
		};
		if (p.review?.reason === 'old_rent_unknown_payer') {
			return i18nMsg(
				'reconciliation-review-old-rent',
				'Ce loyer est échu depuis plus de 30 jours et le payeur n’est pas reconnu. Banque : { $bank }. Client : { $contact }.',
				{ bank: names.bank, contact: names.contact },
			);
		}
		if (p.review?.reason === 'rent_other_customer') {
			return i18nMsg(
				'reconciliation-review-rent-other-customer',
				'Le nom du payeur, « { $bank } », ressemble à celui de votre client { $payer }, qui n’est pas noté dans ce bail. Ce loyer est dû par { $tenant }.',
				{ bank: names.bank, payer: p.payerCustomerName?.trim() || noName, tenant: names.contact },
			);
		}
		return i18nMsg(
			'reconciliation-review-doubtful-name',
			'Le nom du payeur ne correspond pas exactement. Banque : { $bank }. Client : { $contact }.',
			{ bank: names.bank, contact: names.contact },
		);
	}

	/** Retient la réponse d'une ligne (`null` : la retire) ; le dernier geste lève « réponse tombée ». */
	function setAnswer(tx: number, answer: ReviewAnswer | null): void {
		const next = new Map(answers);
		if (answer === null) next.delete(tx);
		else next.set(tx, answer);
		answers = next;
		forgetLost(tx);
	}

	/** La phrase « votre réponse n'est plus valable » d'une ligne a été suivie d'un geste. */
	function forgetLost(tx: number): void {
		const next = new Set(lostAnswers);
		next.delete(tx);
		lostAnswers = next;
	}

	/** La case de confirmation : confirme la première facture, ou retire la confirmation. */
	function toggleConfirmation(p: ReconciliationProposal, confirmed: boolean): void {
		const invoiceId = p.candidates[0]?.invoiceId ?? null;
		setAnswer(
			p.bankTransactionId,
			confirmed && invoiceId !== null ? answerFor(p, invoiceId, 'confirmation') : null,
		);
	}

	const rowId = (tx: number) => `reconciliation-row-${tx}`;
	const choiceButtonId = (tx: number) => `reconciliation-review-open-${tx}`;
	/** *Traiter l'écart* ou *Modifier* d'une ligne : un seul des deux est à l'écran. */
	const gapButtonId = (tx: number) => `reconciliation-gap-open-${tx}`;

	/** Story 116-2a (AC-6) — « Loyer du … au …, locataire » pour un loyer et sa période ; `null` sinon. */
	function rentLabel(p: ReconciliationProposal): string | null {
		const c = p.candidates[0];
		if (!c || !isRent(c.leaseKind) || !c.leasePeriodStart || !c.leasePeriodEnd) return null;
		return i18nMsg('reconciliation-rent-of', 'Loyer du { $start } au { $end }, { $tenant }', {
			start: formatSwissDate(c.leasePeriodStart),
			end: formatSwissDate(c.leasePeriodEnd),
			tenant: clientLabel(p, c),
		});
	}

	/** Ferme le panneau de choix, puis place le focus : le bouton d'ouverture, ou la ligne traitée. */
	async function closeChoice(focusId: string): Promise<void> {
		openPanel = null;
		await tick();
		document.getElementById(focusId)?.focus();
	}

	/** *Choisir la facture* : elle passe en tête de la ligne, et vaut confirmation. */
	function chooseInvoice(p: ReconciliationProposal, invoiceId: number): void {
		setAnswer(p.bankTransactionId, answerFor(p, invoiceId, 'choice'));
		void closeChoice(rowId(p.bankTransactionId));
	}

	/** *Confirmer* du panneau : le traitement retenu pour la candidate courante ; rien n'est envoyé. */
	function confirmTreatment(p: ReconciliationProposal, choice: GapTreatmentChoice): void {
		const key = treatmentKey(p);
		if (key === null) return;
		const next = new Map(treatments);
		next.set(key, choice);
		treatments = next;
		openPanel = null;
		forgetLost(p.bankTransactionId);
	}

	/** Story 116-2a (AC-8) — la réponse d'un loyer : même rangement, et le focus revient à la ligne. */
	function answerRest(p: ReconciliationProposal, choice: GapTreatmentChoice): void {
		confirmTreatment(p, choice);
		void closeChoice(rowId(p.bankTransactionId));
	}

	function toggle(txId: number) {
		const next = new Set(selected);
		if (next.has(txId)) next.delete(txId);
		else next.add(txId);
		selected = next;
		// Story 116-6 (AC-8) — une réponse tombée sur une ligne qui n'en demande plus : cocher la ligne
		// est le geste qui lève la phrase.
		// Story 116-2a : un loyer dont Kesh redemande que faire du reste attend sa réponse, non la case.
		const p = proposals.find((x) => x.bankTransactionId === txId);
		const asked = p !== undefined && rentRest(p, rentSettings) === 'ask' && !treatmentOf(p, treatments, rentSettings);
		if (next.has(txId) && !p?.review && !asked) forgetLost(txId);
	}

	async function onAccept() {
		if (selected.size === 0 || selectionHasUnmatched || selectionAwaiting.length > 0 || selectionOverpaidRents.length > 0)
			return;
		busy = true;
		gestureError = null;
		clearBatchReport();
		snapshotSelected();
		try {
			// γ refactor — pour chaque txId sélectionné, retrouver la
			// candidate top-1 (candidates[0]) dans la proposal courante.
			// Une tx sans candidate peut être sélectionnée (pour « Rejeter »,
			// ou avant « Écriture manuelle » / « Éclater » ; Story 29-6) :
			// « Accepter » est alors grisé et la garde de tête l'arrête ; le
			// `throw` ci-dessous reste le dernier rempart. Story 101-9c : de même
			// pour une ligne en attente d'un geste, écart compris (`awaitingGesture`, Story 116-6).
			const lossLines: LossLine[] = [];
			const items = Array.from(selected).map((txId) => {
				const p = proposals.find((x) => x.bankTransactionId === txId);
				if (!p || p.candidates.length === 0) {
					throw new Error(`No candidate for txId=${txId}`);
				}
				if (awaitingGesture(p, gestureState) !== null) {
					throw new Error(`Awaited gesture for txId=${txId}`);
				}
				const t = treatmentOf(p, treatments, rentSettings);
				// Story 82-5b (AC-3) — pour une règle, ce qui a été montré : le code, ou `null`, passé
				// par `ruleExtras` (fusion de l'Epic 101 dans release/2026-12-18) ; tva4b-6 (AC-3) : le
				// paiement d'une dette de TVA est construit par `acceptItemOf`.
				const item = acceptItemOf(p, t, {
					ruleExtras: { vatCodeId: bodyVatCodeId(p.candidates[0], String(txId), vatChoices) },
				});
				// Story 101-9c — une ligne « perte » est payée dans le lot, puis soldée après lui.
				if (t?.kind === 'loss' && item.type === 'invoice') {
					lossLines.push({
						bankTransactionId: txId,
						invoiceId: item.invoiceId,
						transaction: p.transaction,
						remaining: formatUnits(-t.gap),
					});
				}
				// #2370 (D2) — les écritures semblables que cette ligne a montrées.
				return { ...item, ...acknowledgment(p) };
			});
			// Story tva4b-6 (AC-4, C-6-10) — les candidates `vat_liability` du lot, relevées AVANT la
			// relecture (`accepted[]` ne porte pas la période du décompte).
			const vatCandidates = new Map<number, VatLiabilityCandidate>();
			for (const p of proposals) {
				const c = p.candidates[0];
				if (selected.has(p.bankTransactionId) && c?.candidateType === 'vat_liability' && c.vatLiability) {
					vatCandidates.set(p.bankTransactionId, c.vatLiability);
				}
			}
			const r = await acceptProposals(bankAccountId, items);
			lastSuccessCount = r.accepted.length;
			failed = r.failed;
			acceptedWarnings = r.accepted.flatMap((a) =>
				(a.warnings ?? []).map((warning) => ({ warning, journalEntryId: a.journalEntryId })),
			);
			acceptedVatLiabilities = r.accepted.flatMap((a) => {
				const v = a.vatLiability;
				if (!v) return [];
				const relevee = vatCandidates.get(a.bankTransactionId);
				// Les références de la candidate relevée (décompte ou acompte, 87-5b AC-6), si c'est bien
				// la même cible ; sinon « n° id ».
				const meme = relevee !== undefined && sameVatLiabilityTarget(relevee.target, v.target);
				const gap = vatLiabilityGapOf(v.amountGap);
				const phrases = vatLiabilityPhrases({
					target: v.target,
					vatReturn: meme ? relevee.vatReturn : null,
					vatInstalment: meme ? (relevee.vatInstalment ?? null) : null,
				});
				return [
					{
						id: a.bankTransactionId,
						text: phrases.accepted(v.direction),
						gap: gap === null ? null : phrases.acceptedGap(formatAmountString(gap.gap)),
						notices: v.notices ?? [],
					},
				];
			});
			// Story 101-9c (AC5) — le solde des lignes « perte » acceptées, une après l'autre,
			// avant la relecture ; jamais un second paiement.
			if (lossLines.length > 0) {
				lossFailures = await settleLossesAfterBatch(
					lossLines,
					new Set(r.accepted.map((a) => a.bankTransactionId)),
				);
			}
			await load();
		} catch (e) {
			gestureError = errorMessageOf(e);
		} finally {
			busy = false;
		}
	}

	async function onReject() {
		if (selected.size === 0) return;
		busy = true;
		gestureError = null;
		clearBatchReport();
		snapshotSelected();
		try {
			const ids = Array.from(selected);
			const r = await rejectProposals(bankAccountId, ids);
			lastSuccessCount = r.rejected.length;
			failed = r.failed;
			await load();
		} catch (e) {
			gestureError = errorMessageOf(e);
		} finally {
			busy = false;
		}
	}
</script>

<!-- Story 116-6 (#223) — la phrase d'une ligne en attente d'un choix ou d'une confirmation. -->
{#snippet reviewReason(p: ReconciliationProposal, gesture: AwaitedGesture)}
	<p id={reviewReasonId(p.bankTransactionId)} class="mt-1 text-xs" data-testid="proposal-review-reason">
		<TriangleAlert class="mr-1 inline size-3 text-badge-warning-text" aria-hidden="true" />{reviewReasonText(p, gesture)}
	</p>
{/snippet}

{#snippet openChoiceButton(tx: number, testId: string, expanded: boolean)}
	<button
		type="button"
		id={choiceButtonId(tx)}
		class="mt-1 block text-xs text-primary underline disabled:opacity-50"
		disabled={busy}
		aria-expanded={expanded}
		onclick={() => (openPanel = { tx, kind: 'choice' })}
		data-testid={testId}
	>
		{testId === 'proposal-review-choose'
			? i18nMsg('reconciliation-review-choose', 'Choisir la facture')
			: testId === 'proposal-rent-choose-other'
				? i18nMsg('reconciliation-rent-choose-other', 'Choisir un autre loyer')
				: i18nMsg('reconciliation-review-other', 'Choisir une autre facture')}
	</button>
{/snippet}

{#snippet remainingRents(rents: RemainingRent[], testId: string)}
	<ul class="list-disc pl-5" data-testid={testId}>
		{#each rents as r (r.invoiceId)}
			<li>
				{i18nMsg('reconciliation-rent-remaining-item', '{ $period } : { $due }, échéance { $dueDate }', {
					period: r.period,
					due: r.due,
					dueDate: r.dueDate,
				})}
			</li>
		{/each}
	</ul>
{/snippet}

<!-- Story 116-2b (#223, AC-6) — quel loyer ce paiement règle, et lesquels resteront dus. `choice` : la
     ligne offre un bouton de choix. -->
{#snippet rentAnnouncement(p: ReconciliationProposal, choice: boolean)}
	{@const summary = rentSummary(p, rentSettings, treatmentOf(p, treatments, rentSettings))}
	{#if summary}
		<div class="mt-1 text-xs" data-testid="proposal-rent-summary">
			<p class="font-medium" data-testid="proposal-rent-settles">
				{summary.partly
					? i18nMsg('reconciliation-rent-settles-partly', 'Ce paiement réglera une partie du loyer : { $period }.', {
							period: summary.period,
						})
					: i18nMsg('reconciliation-rent-settles', 'Ce paiement réglera le loyer : { $period }.', {
							period: summary.period,
						})}
			</p>
			<p>
				{i18nMsg(
					'reconciliation-rent-remaining',
					'Resteront dus, sans compter les autres paiements de cette liste :',
				)}
			</p>
			{#if summary.overdue.length > 0}
				{@render remainingRents(summary.overdue, 'proposal-rent-overdue')}
			{/if}
			{#if summary.notYetDue.length > 0}
				<p>{i18nMsg('reconciliation-rent-not-yet-due', 'Pas encore échus :')}</p>
				{@render remainingRents(summary.notYetDue, 'proposal-rent-not-yet-due')}
			{/if}
			{#if summary.more}
				<p data-testid="proposal-rent-more">
					{i18nMsg('reconciliation-rent-remaining-more', 'Autres loyers dus : { $count }, { $total } au total', {
						count: summary.more.count,
						total: summary.more.total,
					})}
				</p>
			{/if}
			<p class="text-text-muted" data-testid="proposal-rent-imputation">
				{i18nMsg(
					'reconciliation-rent-imputation',
					'Kesh propose d’ordinaire le plus ancien loyer échu : vérifiez le mois proposé.',
				)}
				{#if choice}
					{i18nMsg(
						'reconciliation-rent-imputation-choose',
						'Si le locataire a indiqué un autre loyer, choisissez-le.',
					)}
				{/if}
			</p>
		</div>
	{/if}
{/snippet}

<!-- Story 116-2a (#223, AC-3) — tous les loyers ouverts n'ont pas pu être comparés : la ligne le dit. -->
{#snippet rentsTruncated(p: ReconciliationProposal)}
	{#if p.rentsTruncated}
		<p class="mt-1 text-xs text-text-muted" data-testid="proposal-rents-truncated">
			{i18nMsg(
				'reconciliation-rents-truncated',
				'Trop de loyers sont ouverts pour les comparer tous à ce paiement. Cherchez le loyer par « Régler des factures… ».',
			)}
		</p>
	{/if}
{/snippet}

{#snippet lostNotice(tx: number)}
	{#if lostAnswers.has(tx)}
		<p id={reviewLostId(tx)} class="mt-1 rounded border border-warning bg-warning-soft px-2 py-1 text-xs" data-testid="proposal-review-lost">
			{i18nMsg(
				'reconciliation-review-choice-lost',
				'Ce que Kesh propose pour ce paiement a changé : votre réponse n’est plus valable. Vérifiez la ligne.',
			)}
		</p>
	{/if}
{/snippet}

<section data-testid="reconciliation-proposals">
	<!-- Story 15-5c (AC3, C38) — le compteur du dernier lot, hors des branches
	     de la liste : il reste visible quand le lot l'a vidée. -->
	{#if lastSuccessCount > 0}
		<p class="mb-2 text-success" data-testid="reconciliation-success">
			{lastSuccessCount}
			{i18nMsg('reconciliation-labels-success-suffix', 'opération(s) réussie(s).')}
		</p>
	{/if}
	<!-- Story tva4b-6 (AC-4) — une ligne par paiement de TVA accepté, sous le compteur. -->
	{#each acceptedVatLiabilities as v (v.id)}
		<p class="mb-1 text-sm" data-testid="reconciliation-vat-liability-accepted" data-tx-id={v.id}>
			{v.text}{#if v.gap}{' '}{v.gap}{/if}
		</p>
		<!-- Story 87-6a2 (AC-7) — la notice servie d'un acompte payé pour un autre montant, au bilan. -->
		{#each v.notices as n, i (i)}
			<p class="mb-1 text-sm text-text-muted" data-testid="reconciliation-vat-liability-accepted-notice" data-tx-id={v.id} data-code={n.code}>
				{n.message ?? n.code}
			</p>
		{/each}
	{/each}
	<!-- Story 82-5b (AC-4) — les avertissements de TVA des règles acceptées du dernier lot. -->
	<VatAcceptWarnings warnings={acceptedWarnings} testId="reconciliation" />
	{#if gestureError}
		<!-- Story 120-6a (#2279) : hors des branches de la liste, qui reste affichée dessous. -->
		<div class="mb-4">
			<Notice tone="erreur" data-testid="reconciliation-gesture-error">{gestureError}</Notice>
		</div>
	{/if}
	{#if loading}
		<p class="text-text-muted" data-testid="reconciliation-loading">
			{i18nMsg('reconciliation-labels-loading', 'Chargement des propositions…')}
		</p>
	{:else if errorMsg}
		<Notice tone="erreur" data-testid="reconciliation-error">
			{errorMsg}
			{#snippet action()}
				<!-- La lecture est Comptable+ elle aussi : rejouée en Consultation, elle serait refusée. -->
				{#if canWrite}
					<Button
						variant="outline"
						size="sm"
						data-testid="reconciliation-proposals-retry"
						onclick={() => void load()}
					>
						{i18nMsg('reconciliation-retry', 'Réessayer')}
					</Button>
				{/if}
			{/snippet}
		</Notice>
	{:else if proposals.length === 0}
		<EmptyState data-testid="reconciliation-empty">
			{i18nMsg(
				'reconciliation-labels-empty',
				'Aucune transaction en attente de réconciliation.',
			)}
		</EmptyState>
	{:else}
		{#if canWrite}
		<div class="mb-4 flex flex-wrap items-center gap-2">
			<Button
				disabled={busy || selected.size === 0 || selectionHasUnmatched || selectionAwaiting.length > 0 || selectionOverpaidRents.length > 0}
				aria-describedby={acceptDescribedBy}
				onclick={requestAccept}
				data-testid="reconciliation-accept-btn"
			>
				{i18nMsg('reconciliation-actions-accept', 'Accepter')} ({selected.size})
			</Button>
			<Button
				variant="outline"
				disabled={busy || selected.size === 0}
				onclick={requestReject}
				data-testid="reconciliation-reject-btn"
			>
				{i18nMsg('reconciliation-actions-reject', 'Rejeter')}
			</Button>
			<!-- Story 29-6 (#665, AC10, C-29-6-18) — dans la rangée des boutons, et non entre
			     elle et la table : un paragraphe apparu au cochage au-dessus de la table la
			     descendrait sous le pointeur. Ne nomme aucun autre geste (C-29-6-16). -->
			<!-- Story 29-9 (#678, AC11, C-29-9-21) — l'indication vit dans une région d'annonce
			     rendue DÈS le rendu de la liste, vide tant qu'aucune ligne sans proposition n'est
			     cochée : un lecteur d'écran n'annonce que ce qui CHANGE dans une région déjà
			     présente, et une région insérée avec son contenu se tairait. La région englobe le
			     `{#if}`, et non l'inverse ; elle ne doit entrer ni dans un `{#key}` ni dans le
			     `{#if}`, sans quoi son nœud serait recréé au changement. Dernier enfant de la
			     rangée (C-29-6-18 tenu). -->
			<div role="status" aria-live="polite" aria-atomic="true" data-testid="reconciliation-selection-status">
				{#if selectionHasUnmatched}
					<p class="text-sm text-text-muted" data-testid="reconciliation-unmatched-not-acceptable-hint">
						{i18nMsg(
							'reconciliation-labels-unmatched-not-acceptable-hint',
							'Une transaction sans correspondance ne peut pas être acceptée : décochez-la pour accepter les autres.',
						)}
					</p>
				{/if}
				<!-- Story 101-9c (#2050, AC4, Q-k) — une ligne cochée marquée et non traitée retient
				     *Accepter* ; la phrase dit combien. Le bouton la désigne pour un loyer (116-2a). -->
				{#if selectionUntreatedGaps > 0}
					<p id={GAP_BLOCKED_ID} class="text-sm text-text-muted" data-testid="reconciliation-gap-accept-blocked">
						<!-- Deux clés plates : le dictionnaire servi au frontend résout sans
						     arguments, un sélecteur Fluent y tomberait toujours sur `other`. -->
						{selectionUntreatedGaps === 1
							? i18nMsg(
									'reconciliation-gap-accept-blocked-one',
									'1 ligne cochée porte « Écart à traiter » : traitez-la (« Traiter l’écart ») si le panneau le permet, sinon décochez-la, avant d’accepter.',
								)
							: i18nMsg(
									'reconciliation-gap-accept-blocked-other',
									'{ $count } lignes cochées portent « Écart à traiter » : traitez-les (« Traiter l’écart ») si le panneau le permet, sinon décochez-les, avant d’accepter.',
									{ count: selectionUntreatedGaps },
								)}
					</p>
				{/if}
				<!-- Story 116-2b (#223, AC-8) — deux paiements pour un même loyer. -->
				{#if selectionOverpaidRents.length > 0}
					<div id={SAME_RENT_ID} class="text-sm text-text-muted" data-testid="reconciliation-rent-same-twice">
						{#each selectionOverpaidRents as rent (rent.invoiceId)}
							<p>
								{i18nMsg(
									'reconciliation-rent-same-twice',
									'Les paiements sélectionnés pour { $tenant }, loyer { $period }, dépassent ce qui reste dû. Choisissez un autre loyer sur l’une des lignes, ou acceptez-en une d’abord.',
									{ tenant: clientLabel(rent.line, rent.line.candidates[0]), period: rent.period },
								)}
							</p>
						{/each}
					</div>
				{/if}
				<!-- Story 116-6 (#223, AC-5, AC-6) — la raison d'*Accepter* grisé, que le bouton désigne avec
				     la phrase de chaque ligne cochée qui attend. -->
				{#if selectionReviews.length > 0}
					<p id={REVIEW_MISSING_ID} class="text-sm text-text-muted" data-testid="reconciliation-review-missing">
						{i18nMsg(
							'reconciliation-review-missing',
							'Des lignes cochées attendent votre choix ou votre confirmation : répondez, ou décochez-les, avant d’accepter.',
						)}
					</p>
				{/if}
			</div>
		</div>
		{/if}

		<!-- Story 29-3 (#527, AC5, C-29-3-14) — la priorité dite à l'écran, seulement si une
		     ligne au moins a une candidate : sans quoi « une seule proposition est affichée »
		     ne dirait rien de vrai. -->
		{#if proposals.some((p) => p.candidates.length > 0)}
			<p class="mb-2 text-sm text-text-muted" data-testid="reconciliation-priority-hint">
				{i18nMsg(
					'reconciliation-labels-priority-hint',
					'Une seule proposition est affichée par transaction : pour un crédit, la facture client la mieux notée, pour un débit, la facture fournisseur la mieux notée, s’il y en a une, sinon la règle d’affectation qui correspond. Une facture proposée passe toujours devant une règle. Dans le doute, Kesh vous demande de choisir la facture ou de confirmer la proposition.',
				)}
			</p>
		{/if}

		<!-- Story 116-4b (D5) — le conteneur de `ui/table` défile et couperait la liste des comptes du panneau
		     d'écart, ouverte sur la dernière ligne : ici, il laisse déborder, et c'est la page qui défile. -->
		<div class="[&>[data-slot=table-container]]:overflow-visible">
			<Table.Root data-testid="reconciliation-table">
				<Table.Header>
					<Table.Row>
						<Table.Head>
							<span class="sr-only">{i18nMsg('reconciliation-cols-select', 'Sélection')}</span>
						</Table.Head>
						<Table.Head>{i18nMsg('reconciliation-cols-tx-date', 'Date')}</Table.Head>
						<Table.Head class="text-right">{i18nMsg('reconciliation-cols-tx-amount', 'Montant')}</Table.Head>
						<Table.Head>{i18nMsg('reconciliation-cols-tx-counterparty', 'Contrepartie')}</Table.Head>
						<Table.Head>{i18nMsg('reconciliation-cols-candidate', 'Proposition')}</Table.Head>
						<Table.Head>{i18nMsg('reconciliation-cols-score', 'Score')}</Table.Head>
						<Table.Head aria-label={i18nMsg('reconciliation-cols-actions', 'Actions')}>
							<span class="sr-only">{i18nMsg('reconciliation-cols-actions', 'Actions')}</span>
						</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each proposals as p (p.bankTransactionId)}
						{@const warning = alreadyBookedWarning(p)}
						<!-- Story 74-2 (#1596, D6) — la réception d'un versement de prestataire déjà
						     comptabilisée : les gestes d'écriture sont désactivés (le serveur les refuserait). -->
						{@const postedNotice = postedByProviderNotice(p)}
						<!-- Story 101-9c (#2050) — la marque d'une ligne à écart et son traitement retenu. -->
						<!-- Story 116-2a (#223) — le sort du reste d'un loyer payé en moins ; rien avant ses réglages. -->
						{@const rest = rentRest(p, rentSettings)}
						{@const gapMark = rest === 'pending' ? null : gapToTreat(p, rentSettings)}
						{@const gapTreatment = treatmentOf(p, treatments, rentSettings)}
						<!-- Story 116-6 (#223) — ce que la ligne attend, et la réponse qu'elle a déjà. -->
						{@const awaited = awaitingGesture(p, gestureState)}
						{@const answer = currentAnswer(p, answers)}
						<!-- Story 116-2b (AC-7) — le bouton de choix de la ligne, et la liste qu'il ouvre. -->
						{@const scope = canWrite ? choiceScope(p, answers) : null}
						{@const choicePanelOpen = openPanel?.tx === p.bankTransactionId && openPanel.kind === 'choice'}
						<!-- `tabindex="-1"` : après un choix, le focus va à la ligne traitée (AC-7). -->
						<!-- Pas de filet entre la ligne et ce qui la suit (avis, panneau) : ils se lisent ensemble. -->
						<Table.Row
							id={rowId(p.bankTransactionId)}
							class={warning || openPanel?.tx === p.bankTransactionId ? 'border-b-0' : ''}
							tabindex={-1}
							data-testid="reconciliation-row"
							data-tx-id={p.bankTransactionId}
						>
							<Table.Cell>
								<!-- Story 29-6 (#665, AC10) — une case sur toute ligne, avec ou sans proposition. -->
								<!-- Story 29-9 (#678, AC11, C-29-9-20, C-29-9-24) — la case nomme sa transaction
								     par ce que la ligne affiche, tel quel. Deux appels à clé LITTÉRALE : une clé
								     calculée échapperait aux gardes i18n (i18n-entrees-a-variables.test.ts). Une
								     contrepartie vide ou nulle n'est pas nommée (la cellule n'affiche rien). -->
								<input
									type="checkbox"
									checked={selected.has(p.bankTransactionId)}
									onchange={() => toggle(p.bankTransactionId)}
									aria-describedby={lostAnswers.has(p.bankTransactionId) ? reviewLostId(p.bankTransactionId) : undefined}
									aria-label={p.transaction.counterpartyName
										? i18nMsg(
												'reconciliation-labels-select-transaction',
												'Sélectionner la transaction du { $date }, { $amount } { $currency }, { $counterparty }',
												{
													date: formatSwissDate(p.transaction.bookingDate),
													amount: formatAmountString(p.transaction.amount),
													currency: p.transaction.currency,
													counterparty: p.transaction.counterpartyName,
												},
											)
										: i18nMsg(
												'reconciliation-labels-select-transaction-no-counterparty',
												'Sélectionner la transaction du { $date }, { $amount } { $currency }',
												{
													date: formatSwissDate(p.transaction.bookingDate),
													amount: formatAmountString(p.transaction.amount),
													currency: p.transaction.currency,
												},
											)}
									data-testid="tx-checkbox"
									data-tx-id={p.bankTransactionId}
								/>
							</Table.Cell>
							<Table.Cell>{formatSwissDate(p.transaction.bookingDate)}</Table.Cell>
							<Table.Cell class="text-right">{formatAmountString(p.transaction.amount)} {p.transaction.currency}</Table.Cell>
							<Table.Cell class="min-w-32 whitespace-normal [overflow-wrap:anywhere]">
								<span data-testid="transaction-counterparty">{p.transaction.counterpartyName ?? ''}</span>
								<!-- Story 116-5 (#223, AC-10) — la communication du virement, à comparer à la proposition. -->
								<TransactionDetails text={p.transaction.details} />
							</Table.Cell>
							{#if p.notice}
								<!-- Story 30-1b (#686, AC-b5, AC-b11) — la ligne ne propose rien, et dit pourquoi. -->
								<Table.Cell
									colspan={2}
									class="text-text-muted whitespace-normal [overflow-wrap:anywhere]"
									data-testid="proposal-notice"
									data-notice-code={p.notice.code}
								>
									{#if p.notice.code === 'supplier_invoice_in_payment_batch'}
										{i18nMsg(
											'reconciliation-labels-notice-supplier-invoice-in-batch',
											"La facture fournisseur { $invoice } de ce montant figure dans le lot de paiement n° { $batch } en cours sur ce compte. Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois. La marche à suivre est au manuel, « Quel geste pour quel paiement ».",
											{
												invoice: supplierInvoiceShortLabel({
													id: p.notice.supplierInvoiceId,
													internalNumber: p.notice.internalNumber,
													supplierInvoiceNumber: p.notice.supplierInvoiceNumber,
												}),
												batch: p.notice.paymentBatchId,
											},
										)}
									{:else if p.notice.code === 'invoice_designated_by_reference'}
										<!-- Story 120-1 (#2092) — la référence QR désigne une facture : l'avis dit le fait et
										     l'état ; un texte commun aux quatre états dit où regarder, et les gestes sont au manuel.
										     Une clé littérale par état. -->
										{@const invoice = p.notice.invoiceNumber ?? `#${p.notice.invoiceId}`}
										{#if p.notice.invoiceState === 'paid'}
											{i18nMsg(
												'reconciliation-labels-notice-invoice-designated-paid',
												'Ce paiement porte la référence QR de la facture { $invoice }, déjà payée : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond et s’il est déjà au journal.',
												{ invoice },
											)}
										{:else if p.notice.invoiceState === 'cancelled'}
											{i18nMsg(
												'reconciliation-labels-notice-invoice-designated-cancelled',
												'Ce paiement porte la référence QR de la facture { $invoice }, annulée : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond et s’il est déjà au journal.',
												{ invoice },
											)}
										{:else if p.notice.invoiceState === 'draft'}
											{i18nMsg(
												'reconciliation-labels-notice-invoice-designated-draft',
												'Ce paiement porte la référence QR de la facture { $invoice }, qui est un brouillon : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond.',
												{ invoice },
											)}
										{:else}
											{i18nMsg(
												'reconciliation-labels-notice-invoice-designated-open',
												'Ce paiement porte la référence QR de la facture { $invoice }, encore ouverte : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond.',
												{ invoice },
											)}
										{/if}
										<a
											class="ml-1 text-primary underline"
											href={`/invoices/${p.notice.invoiceId}`}
											data-testid="proposal-notice-invoice-link"
										>
											{i18nMsg('reconciliation-labels-notice-invoice-designated-link', 'Ouvrir la facture')}
										</a>
										<p class="mt-1 text-xs" data-testid="proposal-notice-explanation">
											{i18nMsg(
												'reconciliation-labels-notice-invoice-designated-explanation',
												'Ce paiement concerne peut-être cette facture. Une règle d’affectation l’enregistrerait sans tenir compte de la facture. Ouvrez la facture, puis comparez son montant et sa date avec ceux du paiement. La marche à suivre est au manuel, chapitre « Réconciliation bancaire ».',
											)}
										</p>
									{/if}
									<!-- Un crédit porte aussi un avis depuis la Story 120-1 : la réponse tombée (116-6) et
									     les loyers trop nombreux (116-2a) s'y disent comme sur une ligne sans candidate. -->
									{@render lostNotice(p.bankTransactionId)}
									{@render rentsTruncated(p)}
								</Table.Cell>
							{:else if p.candidates.length === 0}
								<Table.Cell colspan={2} class="text-text-muted whitespace-normal [overflow-wrap:anywhere]">
									{i18nMsg('reconciliation-labels-no-candidate', 'Aucune correspondance')}
									{@render lostNotice(p.bankTransactionId)}
									{@render rentsTruncated(p)}
								</Table.Cell>
							{:else if awaited === 'choose'}
								<!-- Story 116-6 (AC-7) — tant que le choix manque : la phrase et le bouton, rien d'autre. -->
								<Table.Cell colspan={2} class="whitespace-normal [overflow-wrap:anywhere]">
									{@render lostNotice(p.bankTransactionId)}
									{@render reviewReason(p, awaited)}
									{#if canWrite}
										{@render openChoiceButton(p.bankTransactionId, 'proposal-review-choose', choicePanelOpen)}
									{/if}
									{@render rentsTruncated(p)}
								</Table.Cell>
							{:else}
								<Table.Cell class="min-w-48 whitespace-normal [overflow-wrap:anywhere]">
									{#if p.candidates[0].candidateType === 'rule'}
										<StatusBadge
											tone="info"
											label={i18nMsg('reconciliation-rules-applied-badge', 'Règle')}
											data-testid="candidate-rule-badge"
											data-rule-id={p.candidates[0].ruleId}
										/>
										<span
											data-testid="candidate-top-1"
											data-candidate-type="rule"
											data-rule-id={p.candidates[0].ruleId}
										>
											{p.candidates[0].ruleLabel ?? `#${p.candidates[0].ruleId}`}
											→ <!-- Story 56-3 (AC-10, R1) — la contrepartie ouvre le grand livre de l'exercice de
											     la transaction, à la date que prendra l'écriture (`accept_one_rule` : date de
											     valeur, sinon de comptabilisation) ; rien n'est surligné. --><AccountLink
												accountId={p.candidates[0].counterpartyAccountId}
												label={p.candidates[0].counterpartyAccountName ??
													`#${p.candidates[0].counterpartyAccountId}`}
												at={{ date: p.transaction.valueDate ?? p.transaction.bookingDate }}
												testId="candidate-rule-counterparty-link-{p.bankTransactionId}"
											/>
										</span>
										<!-- Story 82-5b (AC-3) — le code TVA de la contrepartie, le choix par transaction ; à la
										     date que prendra l'écriture (valeur, sinon comptabilisation). -->
										<VatProposalLine
											kind="rule"
											vat={p.candidates[0].vat}
											codes={vatCodes}
											codesPending={vatCodesPending}
											{accounts}
											counterpartyAccountId={p.candidates[0].counterpartyAccountId}
											registration={registrationAt(vatRegistrations, p.transaction.valueDate ?? p.transaction.bookingDate)}
											transactionCurrency={p.transaction.currency}
											transactionId={p.bankTransactionId}
											choice={choiceOf(vatChoices, String(p.bankTransactionId))}
											onchoose={(id) => vatChoices.set(String(p.bankTransactionId), id)}
											idPrefix="reconciliation-vat-{p.bankTransactionId}"
											disabled={busy}
										/>
									{:else if p.candidates[0].candidateType === 'supplier_invoice'}
										<!-- Story 30-1b (#686, AC-b11) — une facture fournisseur, pour un débit. -->
										<StatusBadge
											tone="warning"
											label={i18nMsg('reconciliation-labels-supplier-invoice-badge', 'Facture fournisseur')}
											data-testid="candidate-supplier-invoice-badge"
										/>
										<span
											data-testid="candidate-top-1"
											data-candidate-type="supplier_invoice"
											data-supplier-invoice-id={p.candidates[0].supplierInvoiceId}
										>
											{#if p.candidates[0].contactName}{`${p.candidates[0].contactName} — `}{/if}{supplierInvoiceLongLabel({
												id: p.candidates[0].supplierInvoiceId ?? 0,
												internalNumber: p.candidates[0].internalNumber,
												supplierInvoiceNumber: p.candidates[0].invoiceNumber,
											})}
											({formatAmountString(p.candidates[0].invoiceAmount ?? '')})
										</span>
									{:else if p.candidates[0].candidateType === 'vat_liability' && p.candidates[0].vatLiability}
										<!-- Story tva4b-6 (AC-1, AC-2) — le paiement ou le remboursement d'une dette de
										     TVA : badge, libellé de la cible (lien vers le décompte), montant confirmé
										     sans signe, référence RF ; l'écart et la proposition au montant seul dits. -->
										{@const vl = p.candidates[0].vatLiability}
										{@const ph = vatLiabilityPhrases(vl)}
										{@const due = formatAmountString(unsignedAmountString(vl.amountDue))}
										{@const ecart = vatLiabilityGapOf(vl.amountGap)}
										{@const parts = ph.href ? splitAroundPlaceholder(ph.proposal(vl.direction, MARKER), MARKER) : null}
										<StatusBadge
											tone="neutral"
											label={i18nMsg('reconciliation-vat-liability-badge', 'TVA')}
											data-testid="candidate-vat-liability-badge"
										/>
										<span
											data-testid="candidate-top-1"
											data-candidate-type="vat_liability"
											data-target-kind={vl.target.kind}
											data-target-id={vl.target.id}
										>
											{#if parts && ph.href}{parts.before}<a
													class={LINK_CLASS}
													href={ph.href}
													data-testid="candidate-vat-liability-link">{vatLiabilityTargetLabel(vl)}</a
												>{parts.after}{:else}{ph.proposal(vl.direction, vatLiabilityTargetLabel(vl))}{/if}
											({due}){#if vl.rfReference},
												<span data-testid="candidate-vat-liability-rf"
													>{i18nMsg('reconciliation-vat-liability-reference', 'référence { $reference }', {
														reference: formatRfReference(vl.rfReference),
													})}</span
												>{/if}
										</span>
										{#if ecart}
											<p class="text-xs text-text-muted" data-testid="candidate-vat-liability-gap">
												{ph.gap({ over: ecart.over, gap: formatAmountString(ecart.gap) }, due)}
											</p>
										{/if}
										<!-- Story 87-6a2 (AC-7) — les notices servies (écart d'un acompte, 87-5a) : la phrase du
										     serveur, en plus de la phrase d'écart ci-dessus. -->
										{#each vl.notices ?? [] as n, i (i)}
											<p class="text-xs text-text-muted" data-testid="candidate-vat-liability-notice" data-code={n.code}>
												{n.message ?? n.code}
											</p>
										{/each}
										{#if !vl.referenceMatched}
											<!-- Revue de code P1 (M3) — sans référence RF confirmée (un remboursement
											     n'en porte pas), la proposition n'a rien cherché : elle le dit. -->
											<p class="text-xs text-text-muted" data-testid="candidate-vat-liability-amount-only">
												{#if vl.rfReference === null}
													{i18nMsg(
														'reconciliation-vat-liability-amount-only-no-reference',
														'Proposé d’après le montant : aucune référence RF n’a été confirmée.',
													)}
												{:else}
													{i18nMsg(
														'reconciliation-vat-liability-amount-only',
														'Proposé d’après le montant seulement : aucune référence RF correspondante n’a été trouvée.',
													)}
												{/if}
											</p>
										{/if}
										{#if vl.vatReturn?.settlementPending === true}
											<!-- Revue de code P1 (Q-0-5) puis P2 (M1, L2) — un décompte payable non
											     comptabilisé reste proposé, sans refus ; la ligne ne l'avertit (ton
											     d'attention, CO2, celui du panneau de paiement) et ne renvoie au décompte
											     que si le serveur dit le geste ouvert (`settlementPending` : déposé, méthode
											     servie, sans écriture de décompte) — jamais pour un décompte rouvert,
											     remplacé ou de méthode non servie, où *Comptabiliser* serait refusé. -->
											<p
												class="rounded border border-warning bg-warning-soft px-2 py-1 text-xs"
												data-testid="candidate-vat-liability-not-settled"
											>
												{i18nMsg(
													'reconciliation-vat-liability-not-settled',
													'Ce décompte n’est pas encore comptabilisé : le compte de décompte ne se soldera qu’après sa comptabilisation.',
												)}
												<a
													class={LINK_CLASS}
													href={vatReturnHref(vl.target.id)}
													data-testid="candidate-vat-liability-settle-link"
													>{i18nMsg('reconciliation-vat-liability-settle-link', 'Comptabiliser le décompte')}</a
												>
											</p>
										{/if}
									{:else if p.candidates[0].candidateType === 'vat_liability'}
										<!-- Revue de code P1 (L3) — une candidate `vat_liability` sans son objet : genre connu,
										     proposition incomplète (non acceptable, AC-7). -->
										<span data-testid="candidate-top-1" data-candidate-type="vat_liability">
											{i18nMsg('reconciliation-labels-incomplete-candidate', 'Proposition incomplète : elle ne peut pas être acceptée.')}
										</span>
									{:else if p.candidates[0].candidateType !== 'invoice'}
										<!-- Story tva4b-6 (AC-7, C-6-15) — un genre que cet écran ne connaît pas (serveur
										     plus récent) : une ligne neutre, le genre brut ; jamais rendue comme une facture. -->
										<span data-testid="candidate-top-1" data-candidate-type={p.candidates[0].candidateType}>
											{i18nMsg('reconciliation-labels-unknown-candidate', 'Proposition d’un genre inconnu ({ $type })', {
												type: p.candidates[0].candidateType,
											})}
										</span>
									{:else}
										<span data-testid="candidate-top-1" data-candidate-type="invoice" data-invoice-id={p.candidates[0].invoiceId}>
											<!-- Story 116-6 — le nom du client, comme pour une facture fournisseur : à
											     vérifier avant d'accepter. Story 116-2a — un loyer dit aussi sa période. -->
											{#if rentLabel(p)}{`${rentLabel(p)} — `}{:else if p.candidates[0].contactName}{`${clientLabel(p, p.candidates[0])} — `}{/if}{p.candidates[0].invoiceNumber ?? `#${p.candidates[0].invoiceId}`}
											({formatAmountString(p.candidates[0].invoiceAmount ?? '')}{#if p.candidates[0].invoiceTotalTtc}
												<span data-testid="candidate-top-1-amount-due-of"
													>, {i18nMsg('reconciliation-labels-amount-due-of', 'reste dû sur { $total }', {
														total: formatAmountString(p.candidates[0].invoiceTotalTtc),
													})}</span
												>{/if})
										</span>
									{/if}
									{@render rentAnnouncement(p, scope !== null)}
									<!-- Story 116-6 (#223, AC-6 à AC-8) — un nom douteux à confirmer, et le choix d'une autre
									     facture ; un choix vaut confirmation et reste modifiable. -->
									{#if p.review?.kind === 'confirm' && answer?.kind !== 'choice'}
										{@render reviewReason(p, 'confirm')}
										{#if canWrite}
											<label class="flex items-center gap-1 text-xs">
												<input
													type="checkbox"
													checked={answer !== null}
													disabled={busy}
													aria-describedby={reviewReasonId(p.bankTransactionId)}
													onchange={(e) => toggleConfirmation(p, e.currentTarget.checked)}
													data-testid="proposal-review-confirm"
												/>
												{p.review.reason === 'rent_other_customer'
													? i18nMsg('reconciliation-review-confirm-rent', 'Ce paiement règle bien ce loyer')
													: i18nMsg('reconciliation-review-confirm', 'C’est bien ce client')}
											</label>
										{/if}
									{/if}
									{#if scope !== null}
										{@render openChoiceButton(
											p.bankTransactionId,
											scope === 'rents' ? 'proposal-rent-choose-other' : 'proposal-review-other',
											choicePanelOpen,
										)}
									{/if}
									{@render lostNotice(p.bankTransactionId)}
									{@render rentsTruncated(p)}
									<!-- Story 116-2a (#223, AC-6) — le reste d'un loyer demeure dû d'office : la ligne le
									     dit, sans marque ni panneau. -->
									{#if rest === 'partial'}
										<p class="mt-1 text-xs" data-testid="proposal-rent-partial">
											{rentPartialText(proposalGap(p))}
										</p>
									{/if}
									<!-- Story 101-9c (#2050, AC3) — icône ET texte, jamais la couleur seule ; la
									     mention sous la candidate ; traitée, la ligne dit son traitement. -->
									{#if gapMark !== null}
										{#if gapTreatment}
											<p class="mt-1 text-xs">
												<span data-testid="proposal-gap-treated">{treatedText(gapTreatment, gapMark)}</span>
												{#if canWrite}
													<button
														type="button"
														id={gapButtonId(p.bankTransactionId)}
														class="ml-1 text-primary underline disabled:opacity-50"
														disabled={busy}
														onclick={() => (openPanel = { tx: p.bankTransactionId, kind: 'gap' })}
														data-testid="proposal-gap-modify"
													>
														{i18nMsg('reconciliation-gap-modify', 'Modifier')}
													</button>
												{/if}
											</p>
										{:else}
											<p class="mt-1 text-xs">
												<span class="inline-flex items-center gap-1">
													<TriangleAlert class="size-3 text-badge-warning-text" aria-hidden="true" />
													<StatusBadge
														tone="warning"
														label={i18nMsg('reconciliation-gap-mark', 'Écart à traiter')}
														data-testid="proposal-gap-mark"
													/>
												</span>
												{#if canWrite}
													<button
														type="button"
														id={gapButtonId(p.bankTransactionId)}
														class="ml-1 text-primary underline disabled:opacity-50"
														disabled={busy}
														onclick={() => (openPanel = { tx: p.bankTransactionId, kind: 'gap' })}
														data-testid="proposal-gap-treat"
													>
														{i18nMsg('reconciliation-gap-treat', 'Traiter l’écart')}
													</button>
												{/if}
											</p>
											{#if gapNoticeText(gapMark)}
												<p class="text-xs text-text-muted" data-testid="proposal-gap-notice">
													{gapNoticeText(gapMark)}
												</p>
											{/if}
										{/if}
									{/if}
								</Table.Cell>
								<Table.Cell>
									<ScoreBadge score={p.candidates[0].score.total} />
								</Table.Cell>
							{/if}
							<Table.Cell class="pr-0 whitespace-normal">
								{#if canWrite}
									<!-- Story 116-4b (D2) — des boutons en toutes lettres (charte BO5), sans cadre (BO2, « discrets ») et hauts
									     de 24 px : la place va au texte à comparer. Ils passent à la ligne ; aucune largeur n’est posée, la table
									     les range, en français, sur deux rangs quand la ligne est courte (`gap-x-2` et `pr-0` : marge de 8 px en
									     mode Guidé à 1280 px).
									     Éteint, un bouton ne reçoit pas la souris : sa raison est l'avis sous la ligne, que
									     `aria-describedby` désigne, et non une bulle. -->
									<div class="flex flex-wrap items-center gap-x-2">
										<!-- Story 8-5a-base FR45 — bouton « Écriture manuelle » (geste
										     rebaptisé par la 34-3) disponible sur toutes les rows pending
										     (avec ou sans candidate auto-matchée). -->
										<Button
											variant="link"
											size="xs"
											class="px-0"
											disabled={busy || postedNotice !== null}
											aria-describedby={postedNotice !== null ? warningId(p) : undefined}
											onclick={() => requestManualMatch(p)}
											data-testid="manual-match-button"
											data-tx-id={p.bankTransactionId}
										>
											{i18nMsg('reconciliation-manual-button-label', 'Écriture manuelle')}
										</Button>
										<!-- Story 8-5a-bis FR48 — bouton « Éclater » disponible sur
										     toutes les rows pending (cf. AC #93). -->
										<Button
											variant="link"
											size="xs"
											class="px-0"
											disabled={busy || postedNotice !== null}
											aria-describedby={postedNotice !== null ? warningId(p) : undefined}
											onclick={() => requestSplit(p)}
											data-testid="split-button"
											data-tx-id={p.bankTransactionId}
										>
											{i18nMsg('reconciliation-split-button-label', 'Éclater')}
										</Button>
										<!-- Story 29-8 (#670, AC4), Story v017-3a (#671, AC-13) — rattacher la
										     transaction à une écriture existante (règlement saisi depuis une fiche,
										     écriture saisie au journal) : toute ligne en CHF de montant non nul. -->
										{#if canLink(p)}
											<Button
												variant="link"
												size="xs"
												class="px-0"
												disabled={busy}
												onclick={() => openLink(p)}
												data-testid="link-settlement-button"
												data-tx-id={p.bankTransactionId}
											>
												{i18nMsg('reconciliation-link-button-label', 'Rattacher à une écriture existante')}
											</Button>
										{/if}
										<!-- Story 43-3 (#823, D1) — régler des factures par cette transaction
										     (`canGroup`) ; geste gardé (« déjà comptabilisée »). Story 101-9b (#2050) :
										     une bulle d'aide (survol et focus clavier), exposée comme description du
										     bouton ; sur une ligne de versement d'un prestataire, le bouton reste
										     désactivé (la bulle ne s'ouvre pas sur un bouton désactivé). -->
										{#if canGroup(p)}
											<Tooltip.Root>
												<Tooltip.Trigger>
													{#snippet child({ props })}
														<Button
															{...props}
															variant="link"
															size="xs"
															class="px-0"
															disabled={busy || postedNotice !== null}
															aria-describedby={postedNotice !== null
																? warningId(p)
																: props['data-state'] !== 'closed'
																	? groupHintId(p)
																	: undefined}
															onclick={(e: MouseEvent) => {
																// Les deux gestionnaires : celui de bits-ui (fermeture de la bulle), puis le nôtre.
																(props as { onclick?: (ev: MouseEvent) => void }).onclick?.(e);
																requestGroup(p);
															}}
															data-testid="group-settlement-button"
															data-tx-id={p.bankTransactionId}
														>
															{i18nMsg('reconciliation-group-button-label', 'Régler des factures…')}
														</Button>
													{/snippet}
												</Tooltip.Trigger>
												<Tooltip.Content class="max-w-xs">
													<span id={groupHintId(p)}>
														{i18nMsg(
															'reconciliation-group-button-hint',
															'Une ou plusieurs factures, même si le relevé en diffère un peu (arrondi, frais, petit écart). Kesh propose le traitement de l’écart ; vous l’acceptez ou le modifiez. Un loyer réglé seul et payé en moins peut rester dû pour la différence.',
														)}
													</span>
												</Tooltip.Content>
											</Tooltip.Root>
										{/if}
									</div>
								{/if}
							</Table.Cell>
						</Table.Row>
						<!-- Story 101-9c (#2050, AC5) — le panneau de traitement de l'écart, sous la ligne,
						     un seul ouvert à la fois. -->
						{#if openPanel?.tx === p.bankTransactionId && openPanel.kind === 'gap'}
							<Table.Row class={warning ? 'border-b-0' : ''} data-testid="gap-panel-row" data-tx-id={p.bankTransactionId}>
								<Table.Cell></Table.Cell>
								<Table.Cell colspan={6} class="pb-2 whitespace-normal [overflow-wrap:anywhere]">
									{#if rest === 'ask'}
										<!-- Story 116-2a (#223, AC-8) — la question d'un loyer payé en moins. -->
										<RentRestPanel
											proposal={p}
											settings={rentSettings}
											{accounts}
											{bankLedgerAccountId}
											initial={gapTreatment ?? null}
											onConfirm={(c) => answerRest(p, c)}
											onCancel={() => void closeChoice(gapButtonId(p.bankTransactionId))}
										/>
									{:else}
										<GapTreatmentPanel
											proposal={p}
											{accounts}
											{bankLedgerAccountId}
											initial={gapTreatment ?? null}
											onConfirm={(c) => confirmTreatment(p, c)}
											onCancel={() => (openPanel = null)}
										/>
									{/if}
								</Table.Cell>
							</Table.Row>
						{/if}
						<!-- Story 116-6 (#223, AC-7) — le panneau de choix, au même endroit. -->
						{#if canWrite && choicePanelOpen}
							<Table.Row class={warning ? 'border-b-0' : ''} data-testid="invoice-choice-row" data-tx-id={p.bankTransactionId}>
								<Table.Cell></Table.Cell>
								<Table.Cell colspan={6} class="pb-2 whitespace-normal [overflow-wrap:anywhere]">
									<InvoiceChoicePanel
										proposal={p}
										scope={scope ?? 'all'}
										initial={scope === 'rents'
											? p.candidates[0].invoiceId
											: answer?.kind === 'choice'
												? answer.invoiceId
												: null}
										onChoose={(id) => chooseInvoice(p, id)}
										onCancel={() => void closeChoice(choiceButtonId(p.bankTransactionId))}
									/>
								</Table.Cell>
							</Table.Row>
						{/if}
						<!-- Story 34-4 (#828, AC-5) — sous la ligne, l'avertissement d'une transaction qui
						     semble déjà comptabilisée ; aucun numéro d'issue, rien pour un compte nul. -->
						{#if warning}
							<Table.Row data-testid="already-booked-row" data-tx-id={p.bankTransactionId}>
								<Table.Cell></Table.Cell>
								<Table.Cell colspan={6} class="pb-2 whitespace-normal [overflow-wrap:anywhere]">
									<Notice
										tone="attention"
										id={warningId(p)}
										data-testid="already-booked-warning"
										data-tx-id={p.bankTransactionId}
									>
										{warning}
									</Notice>
								</Table.Cell>
							</Table.Row>
						{/if}
					{/each}
				</Table.Body>
			</Table.Root>
		</div>

		<!-- Story 29-9 (#649, AC1, AC3) — s'il reste des transactions plus anciennes, l'écran le
		     dit, immédiatement sous la table et avant les modales. Sous le plafond, un bouton
		     porte la liste à 500 (grisé pendant un lot, dont le rechargement final relit la
		     liste) ; au plafond, un avis sans bouton, qui ne conseille pas le rejet (une
		     transaction rejetée reste en attente et empêche la clôture du compte bancaire). -->
		{#if hasMore && limit < PROPOSALS_MAX_LIMIT}
			<div class="mt-3 flex flex-wrap items-center gap-2">
				<p class="text-sm text-text-muted" data-testid="reconciliation-more">
					{i18nMsg(
						'reconciliation-labels-more-hidden',
						'Seules les { $count } transactions en attente les plus récentes sont affichées : il en reste de plus anciennes.',
						{ count: proposals.length },
					)}
				</p>
				<button
					type="button"
					class="rounded border border-text px-4 py-2 disabled:opacity-50"
					disabled={busy}
					onclick={showOlder}
					data-testid="reconciliation-show-older-btn"
				>
					{i18nMsg(
						'reconciliation-actions-show-older',
						"Afficher aussi les plus anciennes (jusqu'à { $max } en tout)",
						{ max: PROPOSALS_MAX_LIMIT },
					)}
				</button>
			</div>
		{:else if hasMore}
			<p class="mt-3 text-sm text-text-muted" data-testid="reconciliation-more-capped">
				{i18nMsg(
					'reconciliation-labels-more-capped',
					'Les { $max } transactions en attente les plus récentes sont affichées, le maximum que cette page montre à la fois. Il en reste de plus anciennes : elles apparaîtront à mesure que celles-ci seront acceptées, passées par une écriture manuelle, éclatées ou rattachées à une écriture existante.',
					{ max: PROPOSALS_MAX_LIMIT },
				)}
			</p>
		{/if}

		<ManualMatchModal
			open={manualOpen}
			onOpenChange={(v) => {
				manualOpen = v;
				if (!v) manualProposal = null;
			}}
			{bankAccountId}
			proposal={manualProposal}
			{accounts}
			{bankLedgerAccountId}
			onSuccess={onManualSuccess}
			onStale={onGestureStale}
		/>

		<TransactionSplitModal
			open={splitOpen}
			onOpenChange={(v) => {
				splitOpen = v;
				if (!v) splitProposal = null;
			}}
			{bankAccountId}
			proposal={splitProposal}
			{accounts}
			{bankLedgerAccountId}
			onSuccess={onSplitSuccess}
			onStale={onGestureStale}
		/>

		<LinkSettlementModal
			open={linkOpen}
			onOpenChange={(v) => {
				linkOpen = v;
				if (!v) linkProposal = null;
			}}
			proposal={linkProposal}
			onSuccess={onLinkSuccess}
		/>

		<GroupSettlementModal
			open={groupOpen}
			onOpenChange={(v) => {
				groupOpen = v;
				if (!v) groupProposal = null;
			}}
			{bankAccountId}
			proposal={groupProposal}
			{accounts}
			{bankLedgerAccountId}
			onSuccess={onGroupSuccess}
			onStale={onGestureStale}
		/>

		<AlreadyBookedConfirmDialog
			open={pendingGesture !== null}
			transactions={confirmTransactions}
			gesture={confirmKind}
			selectedCount={confirmSelectedCount}
			onContinue={confirmGesture}
			onCancel={cancelGesture}
		/>
	{/if}

	<!-- Story 15-5c (AC3, C38) — hors de la branche « liste non vide » : un lot
	     qui vide la liste (tous les refus de « Rejeter » portent sur une
	     transaction sortie de la liste) doit encore montrer son bilan. -->
	{#if failed.length > 0 || lossFailures.length > 0}
		<div class="mt-4" data-testid="reconciliation-failed">
			<h3 class="font-semibold text-error">
				{i18nMsg('reconciliation-labels-failed', 'Échecs partiels')}
			</h3>
			<ul class="list-disc pl-6 text-sm">
				{#each failed as f (f.bankTransactionId)}
					<li
						data-testid="reconciliation-failed-item"
						data-tx-id={f.bankTransactionId}
						data-error-code={f.errorCode}
						title={f.errorCode}
					>
						{describeTx(f.bankTransactionId)} — {failedProposalLabel(f.errorCode, f.details)}
					</li>
				{/each}
				<!-- Story 101-9c (#2050, AC5) — une ligne « perte » payée dans le lot, dont le solde a
				     échoué, n'est pas confirmé ou n'a pas été tenté parce que le reste dû a changé
				     (revue de code P1, H1) : la ligne a quitté la liste, le bilan le dit, avec le lien
				     vers la fiche de la facture. Effacé au seul bilan suivant. -->
				{#each lossFailures as l (l.bankTransactionId)}
					<li
						data-testid="reconciliation-loss-failed-item"
						data-tx-id={l.bankTransactionId}
						data-status={l.status}
					>
						{describeTx(l.bankTransactionId)} —
						{#if l.status === 'amount-changed'}
							{amountChangedText(l.remaining, l.amountDue ?? '')}
						{:else if l.status === 'write-off-failed'}
							{i18nMsg(
								'reconciliation-group-loss-failed',
								'Paiement enregistré, mais le solde du reste a échoué : { $reason }. La facture reste ouverte de { $amount } ; soldez-la depuis sa fiche (« Solder le reste »).',
								{ reason: reasonWithoutFinalPeriod(l.reason), amount: displayDue(l.remaining) },
							)}
						{:else}
							{i18nMsg(
								'reconciliation-group-unconfirmed',
								'Kesh ne peut pas confirmer ce qui a été enregistré. Ouvrez la fiche de la facture et vérifiez ses règlements avant toute nouvelle tentative.',
							)}
						{/if}
						<a
							class="ml-1 text-primary underline"
							href={`/invoices/${l.invoiceId}`}
							data-testid="reconciliation-loss-failed-link"
						>
							{i18nMsg('reconciliation-group-loss-open-invoice', 'Ouvrir la fiche de la facture')}
						</a>
					</li>
				{/each}
			</ul>
		</div>
	{/if}

	<!-- Story 28-5b (#526, AC6, C-28-5-10, C-28-5-22) — où retrouver une transaction rejetée.
	     En fin de section et hors de toute branche : visible liste vide, chargée ou en erreur
	     (un lot qui rejette la dernière ligne vide la liste). Texte vrai pour tout rôle. -->
	<p class="mt-4 text-sm text-text-muted" data-testid="reconciliation-rejected-hint">
		{i18nMsg(
			'reconciliation-labels-rejected-hint',
			'Une transaction rejetée quitte cette liste. Elle reste dans le détail de son import (Importer des relevés), où son rejet peut être annulé si votre rôle le permet.',
		)}
	</p>
</section>
