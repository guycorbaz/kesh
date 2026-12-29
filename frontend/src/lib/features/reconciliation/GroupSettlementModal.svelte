<!--
  Story 43-3 (#823) — « Régler des factures… » : une transaction du relevé règle une ou
  plusieurs factures, par une recherche de factures ouvertes à cocher (C-43-14).

  Story 101-9b (#2050) — une facture SEULE se règle ici quand le relevé en diffère d'un écart
  dans le plafond (`enoughInvoices`). Kesh PROPOSE le traitement de l'écart (`gapTreatment`,
  `prefillAccount`) ; *Enregistrer* vaut acceptation. Une facture client payée en moins au-delà
  du seuil est soldée par une perte sur débiteur : la fenêtre enchaîne, au clic, des gestes
  existants (`settleWithLoss`), sans sélecteur de compte.

  Story 116-2a (#223) — un loyer SEUL payé en moins suit la règle de `gapTreatment` : jusqu'au seuil,
  la fenêtre demande s'il faut garder ou abandonner la différence (`RentRestQuestion`) ; au-delà, elle
  dit ce qui restera dû. Le reste gardé passe par `settleKeepingRest`, sans plafond ni perte.

  En tête, la ligne du relevé ; un champ de recherche (`GET …/group-candidates`, Story 43-2)
  dont chaque résultat s'AJOUTE d'un clic ; la liste des factures IMPUTÉES, chacune retirable,
  avec son reste dû ; en pied, le montant du relevé, le total imputé et l'« Écart », chacun
  avec un texte (jamais la seule couleur). Aucune présélection : la modale s'ouvre avec zéro
  facture imputée, et le nom de la contrepartie préremplit seulement la recherche. Une facture
  imputée est passée à `exclude` : elle ne revient pas dans les résultats.

  Les grandeurs (`group-settlement.ts`) se calculent en entiers de 1/10 000 sur les restes dus
  BRUTS : l'écart `e` (au centime) et l'arrondi `r` (sous le centime, une information). Dès que
  `e ≠ 0`, un sélecteur de compte apparaît sous l'écart, avec le sens en libellé (« Moins-payé »,
  « Trop-perçu » pour les clients ; « Débit supérieur / inférieur aux factures » pour les
  fournisseurs) et un préremplissage par le compte désigné utilisable (C-43-26). Le choix de
  l'utilisateur survit au changement de signe (C-e433-3).

  Les refus (D5) : une facture qui n'est plus réglable est retirée et nommée ; un refus de la
  transaction ferme la modale après un toast ; un refus du compte de l'écart s'affiche sous le
  sélecteur, une phrase par cause ; les autres laissent la sélection intacte.

  Gardes de concurrence (D4, `modal-guards.ts`) : une session neuve à chaque ouverture,
  fermeture, changement de transaction et soumission ; une recherche à la fois (anti-rebond,
  réponse dépassée ignorée).
-->
<script lang="ts">
	import { onDestroy, untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';
	import { missingAccount } from '$lib/features/invoices/write-off';
	import { getDunningSettings } from '$lib/features/dunning/dunning.api';
	import FeeAccountMissingNotice from '$lib/features/dunning/FeeAccountMissingNotice.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { acceptProposals, getGroupCandidates } from './reconciliation.api';
	import type {
		AcceptProposalInput,
		AcceptedProposal,
		FailedProposal,
		GroupCandidate,
		GroupCandidatesResponse,
		ReconciliationProposal,
	} from './reconciliation.types';
	import { counterpartyAccounts } from './reconciliation-counterparties';
	import {
		detailString,
		failedProposalLabel,
		failureReason,
		isDifferenceAccountRefusal,
	} from './failed-proposal-label';
	import {
		MAX_GROUP_INVOICES,
		NO_CHOICE,
		candidateNumber,
		accountLabelOf,
		amountChangedText,
		decompose,
		displayDue,
		displayUnits,
		effectiveDifferenceAccount,
		enoughInvoices as isEnoughInvoices,
		gapTreatment,
		loadDifferenceAccountContext,
		netRefusal,
		settleKeepingRest,
		settleWithLoss,
		type LossOutcome,
		formatSignedUnits,
		formatUnits,
		gapSense,
		parseUnits,
		prefillAccount,
		reasonWithoutFinalPeriod,
		selectAccount,
		submitBlocks,
		type AccountChoice,
		type DesignatedAccounts,
		isRent,
		isUnderpaidRent,
		type GapTreatment,
		type GroupFamily,
		type RestAnswer,
	} from './group-settlement';
	import RentRestQuestion from './RentRestQuestion.svelte';
	import { gapSenseLabel } from './gap-label';
	import { createLatestRequest, createSessionGuard } from './modal-guards';

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		bankAccountId: number;
		proposal: ReconciliationProposal | null;
		accounts: AccountResponse[];
		bankLedgerAccountId: number | null;
		/** Le règlement est enregistré : le parent relit sa liste. */
		onSuccess: () => void;
		/**
		 * La modale s'est fermée sans règlement mené au bout (transaction qui n'est plus réglable ici,
		 * paiement refusé, incomplet ou non confirmé) : le parent relit sa liste, sans annoncer de succès.
		 */
		onStale: () => void;
		/**
		 * Story 48-14 (#1262, D3) — le règlement a abouti alors que la modale avait été fermée
		 * pendant l'envoi : le parent relit sa liste dès que rien ne retient la relecture — aucune
		 * modale ouverte, aucun lot *Accepter* ou *Rejeter* en cours (`reloadMustWait()`). Un lot ne
		 * lance pas de relecture différée à sa fin : sa propre relecture consomme le règlement abouti
		 * avant elle ; sinon, celui-ci attend la relecture suivante (fermeture d'une modale, autre
		 * geste). La modale ne regarde pas elle-même si elle a été rouverte, ni si une autre l'est.
		 *
		 * Revue P1 de la 116-2a (M1) — `settled` faux : le paiement a été refusé, est resté incomplet
		 * ou n'est pas confirmé. La relecture est la même, sans succès annoncé.
		 */
		onSettledInBackground: (settled: boolean) => void;
	};

	let {
		open,
		onOpenChange,
		bankAccountId,
		proposal,
		accounts,
		bankLedgerAccountId,
		onSuccess,
		onStale,
		onSettledInBackground,
	}: Props = $props();

	/** Le délai anti-rebond de la recherche (D4). */
	const SEARCH_DEBOUNCE_MS = 250;
	/** Le plafond du nombre de factures d'un groupe (43-1a, `too_many`). */
	const MAX_INVOICES = MAX_GROUP_INVOICES;

	/**
	 * D5 — la facture n'est plus réglable : retirée des imputées, nommée, la recherche relue (elle
	 * filtre la date comme le `POST` : une facture retirée ne revient pas).
	 */
	const RETIRER_SUR = new Set([
		'RECONCILIATION_INVOICE_NOT_ELIGIBLE',
		'INVOICE_NOT_FOUND',
		'SUPPLIER_INVOICE_NOT_FOUND',
		'RECONCILIATION_SUPPLIER_PAYMENT_HOLD',
	]);

	/** D5 — le refus porte sur la transaction : toast, fermeture, relecture de la liste. */
	const FERMER_SUR = new Set([
		'BANK_TRANSACTION_NOT_FOUND',
		'RECONCILIATION_ALREADY_RECONCILED',
		'RECONCILIATION_ALREADY_REJECTED',
		'RECONCILIATION_TRANSACTION_NOT_CREDIT',
		'RECONCILIATION_TRANSACTION_NOT_DEBIT',
		'RECONCILIATION_CURRENCY_MISMATCH',
	]);

	/** D5 — les erreurs de la recherche qui ferment (transaction supprimée, ou plus en attente). */
	const FERMER_SUR_RECHERCHE: Record<string, string> = {
		NOT_FOUND: 'BANK_TRANSACTION_NOT_FOUND',
		RECONCILIATION_TRANSACTION_NOT_PENDING: 'RECONCILIATION_TRANSACTION_NOT_PENDING',
	};

	const session = createSessionGuard();
	const latest = createLatestRequest<GroupCandidatesResponse>(SEARCH_DEBOUNCE_MS);
	// Revue P1 (B-L11) : un délai anti-rebond en attente ne part pas après le démontage.
	onDestroy(() => latest.cancel());
	/**
	 * Revue P1 (E-L2) : l'ouverture qui a lancé la lecture des réglages. Distincte de `session`,
	 * qu'une soumission renouvelle : une soumission partie avant leur arrivée ne les perd plus.
	 */
	let openToken = 0;

	let query = $state('');
	let results = $state<GroupCandidate[]>([]);
	let hasMore = $state(false);
	let direction = $state<'client' | 'supplier' | null>(null);
	let maxDifference = $state<string | null>(null);
	/** Le lot de paiement qui retient le montant d'un débit (revue P4 de la 43-2, P4-1). */
	let heldByBatch = $state<number | null>(null);
	let searched = $state(false);
	let searching = $state(false);
	let searchError = $state('');
	let imputed = $state<GroupCandidate[]>([]);
	let designated = $state<DesignatedAccounts | null>(null);
	/** Les réglages de facturation lus (comptes désignés, seuil) ; `null` : illisibles. */
	let invoiceSettings = $state<InvoiceSettingsResponse | null>(null);
	/** Le seuil du compte d'arrondi (101-9a) ; `null` : illisible. */
	let threshold = $state<string | null>(null);
	/**
	 * Story 101-9b — l'issue de la perte quand elle ne s'est pas terminée : `locked` (un paiement
	 * est écrit : la fenêtre ne permet plus que de la fermer) ou non (`unconfirmed`).
	 */
	let lossOutcome = $state<Exclude<LossOutcome, { status: 'done' }> | null>(null);
	/** Story 116-2a — l'issue vient d'un paiement dont le reste demeure dû : aucune phrase n'invite à le solder. */
	let restKept = $state(false);
	/**
	 * Revue P2 de la 116-2a (L1) — un envoi n'a pas abouti, ou son issue est inconnue : la fermeture
	 * fait relire la liste, même si le message a été effacé depuis par un changement du groupe.
	 */
	let reloadDue = false;
	/** Story 116-2a — les réglages de facturation sont arrivés (lus, ou illisibles). */
	let settingsRead = $state(false);
	/**
	 * Story 116-2a (AC-8) — la réponse à la question du loyer, pour une facture et une différence
	 * (`restKey`) : elle ne vaut que pour elles, et tombe à tout changement du groupe.
	 */
	let rest = $state<{ answer: RestAnswer; key: string } | null>(null);
	let choice = $state<AccountChoice>(NO_CHOICE);
	let accountError = $state('');
	let refusals = $state<string[]>([]);
	/**
	 * Revue P2 (L-1) : le serveur a demandé un compte de l'écart (`difference_account_required`) ;
	 * le sélecteur s'affiche même si l'écart calculé ici est nul. Tombe quand le groupe change.
	 */
	let serverWantsAccount = $state(false);
	/**
	 * Revue P2 (L-1) : les factures imputées dont la relecture a échoué ; leur phrase reste tant
	 * qu'elles sont imputées sans avoir été relues (elle ne s'efface pas avec les refus).
	 */
	let notReread = $state<number[]>([]);
	let submitting = $state(false);
	let errorMsg = $state('');

	/** La famille, par le sens de la transaction (C-43-15) ; la réponse de la recherche prime. */
	const family = $derived.by((): GroupFamily => {
		if (direction !== null) return direction;
		const u = proposal ? parseUnits(proposal.transaction.amount) : null;
		return u !== null && u < 0n ? 'supplier' : 'client';
	});

	const offered = $derived(counterpartyAccounts(accounts, bankLedgerAccountId));
	// Story 67-1b (#401, AC 7) : les frais de rappel non encaissés des factures client — un
	// groupe fournisseur n'en a jamais.
	const decomposition = $derived(
		proposal
			? decompose(
					proposal.transaction.amount,
					imputed.map((c) => c.amountDueRaw),
					imputed.map((c) => ({
						invoiceId: c.id,
						unpaidReminderFees: c.kind === 'invoice' ? (c.unpaidReminderFees ?? null) : null,
					})),
				)
			: null,
	);
	/**
	 * Story 67-1b (D32) — le compte de produit des frais aux réglages des rappels ; `undefined`
	 * tant qu'il n'est pas lu (ou illisible : aucun avis, le refus du serveur reste le filet).
	 */
	let feeIncomeAccountId = $state<number | null | undefined>(undefined);
	const isAdmin = $derived(authState.currentUser?.role === 'Admin');
	const sense = $derived(decomposition ? gapSense(family, decomposition.gap) : null);
	/** Le genre de bail d'une facture imputée (`rent`, `statement`), ou `null`. */
	const leaseKindOf = (c: GroupCandidate | undefined) => (c?.kind === 'invoice' ? (c.leaseKind ?? null) : null);
	/**
	 * Story 101-9b — un compte, ou la perte d'une facture client payée en moins ; Story 116-2a — pour
	 * un loyer seul payé en moins, la question ou le reste dû, avec le plafond de la recherche.
	 */
	const treatment = $derived<GapTreatment>(
		decomposition
			? gapTreatment(family, decomposition.gap, imputed.length, threshold, {
					leaseKind: leaseKindOf(imputed[0]),
					maxDifference,
				})
			: { kind: 'account' },
	);
	const isLoss = $derived(treatment.kind === 'loss');
	/** Un loyer seul payé en moins, avant que les réglages soient lus : l'écran ne dit rien, et attend. */
	const restPending = $derived(
		!settingsRead &&
			decomposition !== null &&
			isUnderpaidRent(family, decomposition.gap, imputed.length, leaseKindOf(imputed[0])),
	);
	const restAsked = $derived(treatment.kind === 'ask' && !restPending);
	const restKey = $derived(`${imputed[0]?.id}|${decomposition?.difference}`);
	const restAnswer = $derived(restAsked && rest?.key === restKey ? rest.answer : null);
	/** Le reste demeurera dû : d'office, ou sur réponse. */
	const keepsRest = $derived(!restPending && (treatment.kind === 'partial' || restAnswer === 'keep'));
	/**
	 * Le payé, le dû et le reste, au brut s'ils portent une fraction de centime (D3), avec le
	 * séparateur de milliers de la ligne : la même phrase s'y lit (revue P1 de la 116-2a, L4).
	 */
	const restTexts = $derived(
		decomposition
			? {
					paid: displayUnits(decomposition.transaction),
					due: displayUnits(decomposition.total),
					rest: displayUnits(-decomposition.difference),
				}
			: null,
	);
	const prefill = $derived(
		decomposition
			? prefillAccount(
					family,
					decomposition.gap,
					designated,
					threshold,
					accounts,
					bankLedgerAccountId,
					imputed.length > 1 && imputed.some((c) => isRent(leaseKindOf(c))),
				)
			: null,
	);
	/** Ce qui manque pour solder le reste en perte (comptes de pertes ou d'arrondi). */
	const lossMissing = $derived(
		isLoss && imputed[0] ? missingAccount(invoiceSettings, 'bad_debt', imputed[0].amountDueRaw) : null,
	);
	/** Le paiement est écrit et la suite a échoué : plus rien à faire ici que fermer. */
	const locked = $derived(
		lossOutcome !== null &&
			(lossOutcome.status === 'link-failed' ||
				lossOutcome.status === 'link-already-reconciled' ||
				lossOutcome.status === 'write-off-failed' ||
				lossOutcome.status === 'amount-changed'),
	);
	/**
	 * Le compte envoyé. Story 116-2a (AC-8) : abandonner le reste d'un loyer prend le compte de
	 * différences d'arrondi, jamais un compte choisi plus tôt pour une autre composition.
	 */
	const differenceAccountId = $derived(
		treatment.kind === 'ask' ? prefill : effectiveDifferenceAccount(choice, prefill, accounts, bankLedgerAccountId),
	);
	/** Toutes les causes qui retiennent *Enregistrer* (revue P1 : aucune n'en masque une autre). */
	const blocks = $derived(
		submitBlocks({
			count: imputed.length,
			decomposition,
			maxDifference,
			roundingDesignated: designated === null ? null : designated.roundingAccountId !== null,
			differenceAccountId,
			serverWantsAccount,
			treatment: treatment.kind,
			lossMissing,
			restSettingsPending: restPending,
			restAnswer,
		}),
	);
	/**
	 * Assez de factures (`enoughInvoices`, seule définition) : avant, l'écran n'annonce aucun
	 * écart (revue P1, A M-1, E-M1) ; une facture seule n'en a que si son écart est dans le plafond
	 * ou absorbé par ses frais de rappel (Story 101-9b).
	 */
	const enoughInvoices = $derived(
		!restPending && isEnoughInvoices(imputed.length, decomposition, maxDifference, treatment.kind),
	);
	/** Story 67-1b (AC 7) — les frais encaissés par le groupe, s'il y en a. */
	const groupFees = $derived(
		decomposition && enoughInvoices && decomposition.fees > 0n ? decomposition : null,
	);
	const tooLarge = $derived(blocks.includes('gap-too-large'));
	/** Le total imputé, au brut s'il porte une fraction de centime (D3). */
	const totalText = $derived(decomposition ? displayUnits(decomposition.total) : '');

	/** Le libellé de l'écart : son sens et son montant, au centime (D2 bis, C-43-26). */
	const gapText = $derived.by(() => {
		if (!decomposition || !enoughInvoices) return '—';
		if (tooLarge) {
			// Revue P2 (L-5) : le sens, inséré après le deux-points, prend une minuscule.
			return i18nMsg(
				'reconciliation-group-gap-too-large',
				'Écart trop grand : { $gap } (au plus { $max })',
				{ gap: gapSenseLabel(family, decomposition.gap, true), max: maxDifference ?? '' },
			);
		}
		return gapSenseLabel(family, decomposition.gap);
	});

	/**
	 * Le sélecteur n'apparaît que pour un écart non nul — ou un compte que le serveur a demandé
	 * (revue P2, L-1) —, dans le plafond, pour assez de factures (`enoughInvoices`), le plafond lu.
	 */
	const showAccount = $derived(
		decomposition !== null &&
			enoughInvoices &&
			(decomposition.gap !== 0n || serverWantsAccount) &&
			!tooLarge &&
			treatment.kind === 'account' &&
			!blocks.includes('unreadable'),
	);
	/** L'arrondi sous le centime se dit s'il va à un compte : pas pour un loyer dont le reste demeure dû. */
	const showRounding = $derived(
		decomposition !== null &&
			enoughInvoices &&
			decomposition.rounding !== 0n &&
			(restAsked ? restAnswer === 'drop' : treatment.kind !== 'partial'),
	);
	/**
	 * Story 101-9b (AC17) — la phrase sous le champ : un compte est proposé et l'utilisateur n'a
	 * pas choisi, ou aucun n'est proposé pour un écart non nul.
	 */
	const accountHint = $derived.by((): string | null => {
		if (!showAccount || choice.byUser || decomposition === null || decomposition.gap === 0n) return null;
		return prefill !== null
			? i18nMsg(
					'reconciliation-group-account-proposed',
					'Compte proposé par Kesh ; vous pouvez le changer.',
				)
			: i18nMsg(
					'reconciliation-group-account-none-proposed',
					'Kesh ne propose pas de compte pour cet écart : choisissez-en un.',
				);
	});
	/** Story 101-9b — la phrase de la perte (montant et compte de pertes), ou `null`. */
	const lossNotice = $derived.by((): string | null => {
		if (!isLoss || !decomposition || !enoughInvoices || tooLarge) return null;
		// Revue de code P2, M2 — sans compte de pertes désigné, la phrase du compte manquant la remplace.
		if (designated?.badDebtAccountId == null) return null;
		return i18nMsg(
			'reconciliation-group-loss-notice',
			'La facture sera soldée : { $amount } en perte sur débiteur, au compte { $account }.',
			{ amount: formatUnits(-decomposition.gap), account: accountLabel(designated?.badDebtAccountId) },
		);
	});

	/**
	 * Les phrases qui disent pourquoi *Enregistrer* reste inactif — une par cause (revue P1,
	 * B-L4, E-L6). L'arrondi sans compte a son propre avis, plus haut.
	 */
	const blockTexts = $derived(
		blocks.flatMap((b): string[] => {
			switch (b) {
				case 'too-few':
					return [
						i18nMsg(
							'reconciliation-group-min-two',
							'Ajoutez au moins deux factures, ou une seule si le relevé en diffère d’au moins un centime, dans la limite de l’écart admis. Un loyer seul, payé en moins, n’a pas cette limite.',
						),
					];
				case 'loss-missing-bad-debt-account':
					return [
						i18nMsg(
							'reconciliation-group-loss-missing-bad-debt-account',
							'Aucun compte de pertes sur créances n’est désigné : demandez à un administrateur de le choisir dans Administration → Facturation, section Solde du reste.',
						),
					];
				case 'loss-missing-rounding-account':
					return [
						i18nMsg(
							'reconciliation-group-loss-missing-rounding-account',
							'Ce reste porte une fraction de centime, qui va au compte de différences d’arrondi — aucun n’est désigné : demandez à un administrateur de le choisir dans Administration → Facturation.',
						),
					];
				case 'unreadable':
					return [
						i18nMsg(
							'reconciliation-group-block-unreadable',
							'Kesh n’a pas pu lire un montant ou le plafond de l’écart : relancez la recherche.',
						),
					];
				case 'gap-too-large':
					return enoughInvoices
						? [
								i18nMsg(
									'reconciliation-group-block-gap-too-large',
									'L’écart dépasse le plafond admis : ajoutez ou retirez une facture, ou réglez la transaction autrement.',
								),
							]
						: [];
				case 'account-required':
					// Le même texte que le refus du serveur (`difference_account_required`).
					return [
						failedProposalLabel('RECONCILIATION_GROUP_INVALID', {
							reason: 'difference_account_required',
						}),
					];
				default:
					return [];
			}
		}),
	);

	// À chaque ouverture, fermeture ou changement de transaction : session neuve ; à l'ouverture,
	// remise à zéro, lecture des comptes désignés et première recherche (par le nom de la
	// contrepartie, sans rien imputer).
	// ⚠️ Seuls `open` et `proposal` sont suivis : le reste s'exécute hors suivi (`untrack`), sans
	// quoi la recherche, qui lit `query` et `imputed`, ferait de chaque frappe une réouverture.
	$effect(() => {
		const ouverte = open ? proposal : null;
		untrack(() => {
			session.next();
			const myOpen = ++openToken;
			latest.cancel();
			submitting = false;
			searching = false;
			if (!ouverte) return;
			query = ouverte.transaction.counterpartyName ?? '';
			results = [];
			hasMore = false;
			direction = null;
			maxDifference = null;
			heldByBatch = null;
			searched = false;
			searching = false;
			searchError = '';
			imputed = [];
			designated = null;
			invoiceSettings = null;
			threshold = null;
			lossOutcome = null;
			reloadDue = false;
			restKept = false;
			settingsRead = false;
			rest = null;
			choice = NO_CHOICE;
			accountError = '';
			refusals = [];
			serverWantsAccount = false;
			notReread = [];
			errorMsg = '';
			void loadDesignated(myOpen);
			void loadFeeAccount(myOpen);
			search(true);
		});
	});

	/**
	 * Les comptes désignés (préremplissage, compte d'arrondi) ; illisibles : `null` (C-e433-2).
	 * Gardés par l'ouverture, non par la session : une soumission ne les perd pas (E-L2).
	 */
	async function loadDesignated(myOpen: number): Promise<void> {
		// Story 101-9c : la lecture est partagée avec le panneau de la liste. Le seuil est relu à
		// chaque ouverture (101-9a) ; il ne part dans aucun envoi.
		const ctx = await loadDifferenceAccountContext();
		if (myOpen !== openToken) return;
		designated = ctx?.designated ?? null;
		invoiceSettings = ctx?.settings ?? null;
		threshold = ctx?.threshold ?? null;
		settingsRead = true;
	}

	/** Story 67-1b (D32) — le compte de produit des frais ; illisible : `undefined`. */
	async function loadFeeAccount(myOpen: number): Promise<void> {
		try {
			const s = await getDunningSettings();
			if (myOpen !== openToken) return;
			feeIncomeAccountId = s.feeIncomeAccountId ?? null;
		} catch {
			if (myOpen === openToken) feeIncomeAccountId = undefined;
		}
	}

	/** Lance la recherche (anti-rebond, sauf `immediate`), les imputées exclues. */
	function search(immediate = false): void {
		if (!proposal) return;
		const txId = proposal.bankTransactionId;
		const q = query;
		const exclude = imputed.map((c) => c.id);
		const mySession = session.current();
		latest.run(
			() => getGroupCandidates(txId, { q, exclude }),
			{
				onStart: () => {
					if (session.isCurrent(mySession)) searching = true;
				},
				onResult: (r) => {
					if (!session.isCurrent(mySession)) return;
					searching = false;
					searched = true;
					searchError = '';
					results = r.candidates;
					hasMore = r.hasMore;
					direction = r.direction;
					maxDifference = r.maxDifference;
					heldByBatch = r.heldByPaymentBatch?.paymentBatchId ?? null;
				},
				onError: (e) => {
					if (!session.isCurrent(mySession)) return;
					searching = false;
					// Revue P1 (E-L5) : l'invite « d'autres factures » ne survit pas à une erreur.
					hasMore = false;
					const fermer = isApiError(e) ? FERMER_SUR_RECHERCHE[e.code] : undefined;
					if (fermer !== undefined) {
						closeStale(failedProposalLabel(fermer));
						return;
					}
					searchError = errorMessageOf(e);
				},
			},
			immediate,
		);
	}

	/** D5 — dit le refus en toast, ferme la modale, et fait relire la liste du parent. */
	function closeStale(message: string): void {
		toast.error(message);
		session.next();
		latest.cancel();
		searching = false;
		onOpenChange(false);
		onStale();
	}

	function addInvoice(c: GroupCandidate): void {
		if (imputed.length >= MAX_INVOICES || imputed.some((x) => x.id === c.id)) return;
		imputed = [...imputed, c];
		results = results.filter((x) => x.id !== c.id);
		// Ajoutée depuis la recherche, son reste dû est frais (revue P2, L-1).
		notReread = notReread.filter((x) => x !== c.id);
		clearMessages();
		search(true);
	}

	function removeInvoice(id: number): void {
		imputed = imputed.filter((x) => x.id !== id);
		notReread = notReread.filter((x) => x !== id);
		clearMessages();
		search(true);
	}

	/**
	 * Revue P1 (B-L1, E-L4) : un refus ou une erreur ne survit pas à un changement du groupe — le
	 * seul geste qui change l'écart et son signe. La phrase « non relue » reste, elle, tant que
	 * la facture est imputée sans relecture (revue P2, L-1).
	 */
	function clearMessages(): void {
		refusals = [];
		accountError = '';
		errorMsg = '';
		serverWantsAccount = false;
		rest = null;
		if (!locked) lossOutcome = null;
	}

	/** Les phrases des factures imputées dont le reste dû n'a pas pu être relu (revue P2, L-1). */
	const notRereadTexts = $derived(
		imputed
			.filter((c) => notReread.includes(c.id))
			.map((c) =>
				i18nMsg(
					'reconciliation-group-not-reread',
					'Facture { $number } : son reste dû n’a pas pu être relu, l’écart affiché peut être faux. Retirez-la puis ajoutez-la de nouveau pour le relire.',
					{ number: candidateNumber(c) },
				),
			),
	);

	function onAccountSelect(id: number | null): void {
		choice = selectAccount(id);
		accountError = '';
	}

	/** L'identifiant de la facture en cause dans un refus (`invoiceId` ou `supplierInvoiceId`). */
	function refusedInvoiceId(details: unknown): number | null {
		if (typeof details !== 'object' || details === null) return null;
		const d = details as { invoiceId?: unknown; supplierInvoiceId?: unknown };
		const id = family === 'client' ? d.invoiceId : d.supplierInvoiceId;
		return typeof id === 'number' ? id : null;
	}

	/** Le numéro d'une facture en cause dans un refus : `details.invoiceNumber`, sinon la liste imputée. */
	function refusedInvoiceName(details: unknown): string | null {
		const number = detailString(details, 'invoiceNumber');
		if (number !== null) return number;
		const id = refusedInvoiceId(details);
		if (id === null) return null;
		const c = imputed.find((x) => x.id === id);
		return c ? candidateNumber(c) : `#${id}`;
	}

	/** « Facture {numéro} : {libellé} », ou le libellé seul si aucune facture n'est en cause. */
	function refusalText(f: FailedProposal, sentAccountId: number | null): string {
		const label = failedProposalLabel(f.errorCode, f.details, {
			group: true,
			differenceAccountId: sentAccountId,
		});
		const name = refusedInvoiceName(f.details);
		return name === null
			? label
			: i18nMsg('reconciliation-group-refusal-invoice', 'Facture { $number } : { $label }', {
					number: name,
					label,
				});
	}

	/**
	 * Relit les restes dus des factures imputées (C-e433-4, C-e433-12) : chacune cherchée par son
	 * numéro. Une facture que la recherche ne rend pas — numéro absent, recherche trop large,
	 * erreur — n'est **jamais** retirée ni dite « plus réglable » : la recherche textuelle ne le
	 * prouve pas (revue P1, B-M2, E-L1). Elle reste, avec son montant d'avant, et une phrase qui
	 * demeure tant qu'elle n'est pas relue dit que l'écart peut être faux et comment la relire
	 * (revue P2, L-1).
	 *
	 * Seuls deux refus déclenchent la relecture : `RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE` et
	 * `difference_account_required`, les seuls refus du groupe qui portent sur l'écart, donc sur
	 * les montants (registre, C-e433-12).
	 */
	async function rereadImputed(txId: number, mySession: number): Promise<void> {
		const current = imputed;
		const reread = await Promise.all(
			current.map(async (c): Promise<GroupCandidate | null> => {
				const number = candidateNumber(c);
				if (number.startsWith('#')) return null;
				try {
					const r = await getGroupCandidates(txId, { q: number, limit: 100 });
					return r.candidates.find((x) => x.kind === c.kind && x.id === c.id) ?? null;
				} catch {
					return null;
				}
			}),
		);
		if (!session.isCurrent(mySession)) return;
		const failed: number[] = [];
		imputed = current.map((c, i) => {
			const fresh = reread[i];
			if (fresh === null) {
				failed.push(c.id);
				return c;
			}
			return fresh;
		});
		notReread = failed;
		// Revue P3 ciblée (L-A) : relus, les montants de l'écran sont ceux du serveur ; sa demande
		// d'un compte reposait sur les montants remplacés et ne s'impose plus.
		if (failed.length === 0) serverWantsAccount = false;
	}

	/** D5 — un refus de la proposition, selon son genre. */
	async function handleRefusal(
		f: FailedProposal,
		txId: number,
		sentAccountId: number | null,
		mySession: number,
	): Promise<void> {
		if (FERMER_SUR.has(f.errorCode)) {
			closeStale(failedProposalLabel(f.errorCode, f.details));
			return;
		}
		const text = refusalText(f, sentAccountId);
		if (RETIRER_SUR.has(f.errorCode)) {
			const id = refusedInvoiceId(f.details);
			if (id !== null) {
				imputed = imputed.filter((x) => x.id !== id);
				notReread = notReread.filter((x) => x !== id);
			}
			// Revue P3 ciblée (L-A) : les factures ont changé, la demande d'un compte tombe.
			serverWantsAccount = false;
			refusals = [text];
			search(true);
			return;
		}
		const accountRequired =
			f.errorCode === 'RECONCILIATION_GROUP_INVALID' &&
			failureReason(f.details) === 'difference_account_required';
		const stale = f.errorCode === 'RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE' || accountRequired;
		if (f.errorCode === 'RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE') {
			const max = detailString(f.details, 'maxDifference');
			if (max !== null) maxDifference = max;
		}
		if (stale) await rereadImputed(txId, mySession);
		if (!session.isCurrent(mySession)) return;
		if (accountRequired) {
			// Revue P2 (L-1) : le serveur veut un compte ; le sélecteur s'affiche, même si l'écart
			// calculé ici reste nul (relecture impossible). Revue P2 (L-2) : la phrase « Choisissez
			// le compte de l'écart » est déjà dite sous le pied (`account-required`) ; elle ne
			// se répète pas sous le sélecteur. Revue P3 ciblée (L-A) : la demande ne s'impose que
			// si une facture n'a pas pu être relue ; relus, les montants disent eux-mêmes l'écart.
			serverWantsAccount = notReread.length > 0;
			if (showAccount) {
				if (blocks.includes('account-required')) return;
				// Revue P3 ciblée (L-B) : un compte est déjà dans le champ (choisi et gardé, fiche
				// D2 bis, ou prérempli) alors que l'envoi n'en portait pas — l'écart y était nul ;
				// « Choisissez le compte » serait faux, la phrase dit de vérifier ce compte.
				accountError =
					differenceAccountId !== null && differenceAccountId !== sentAccountId
						? i18nMsg(
								'reconciliation-group-account-check-retry',
								'Kesh demande un compte pour l’écart : vérifiez le compte indiqué, puis enregistrez de nouveau.',
							)
						: failedProposalLabel(f.errorCode, f.details, {
								group: true,
								differenceAccountId: sentAccountId,
							});
				return;
			}
			if (notReread.length === 0 && blocks.length === 0) {
				// Revue P3 ciblée (L-A) : relus, les montants ne demandent aucun compte ; l'écran est
				// à jour et *Enregistrer* actif — jamais un refus muet.
				refusals = [
					...refusals,
					i18nMsg(
						'reconciliation-group-reread-retry',
						'Les restes dus ont été relus : vérifiez l’écart, puis enregistrez de nouveau.',
					),
				];
				return;
			}
			// Story 48-14 (#1263, D1) : le sélecteur n'est pas affiché et l'enregistrement reste
			// retenu (arrondi sans compte, écart au-delà du plafond, montant illisible) — choisir un
			// compte ne débloquerait rien, « Choisissez le compte de l'écart » serait faux. La cause
			// est dite par l'avis d'arrondi ou la phrase du pied ; ici, que rien n'a été enregistré.
			refusals = [
				...refusals,
				i18nMsg(
					'reconciliation-group-reread-blocked',
					'Rien n’a été enregistré : voyez ce qui retient encore l’enregistrement.',
				),
			];
			return;
		}
		// Sous le sélecteur seulement s'il est affiché après la relecture ; sinon avec les autres
		// refus : jamais un refus muet (revue P1, B-M3, E-M2).
		if (isDifferenceAccountRefusal(f.errorCode, f.details, sentAccountId) && showAccount) {
			accountError = failedProposalLabel(f.errorCode, f.details, {
				group: true,
				differenceAccountId: sentAccountId,
			});
			return;
		}
		refusals = [...refusals, text];
	}

	/** Le compte nommé « numéro nom » (`accountLabelOf`, une définition avec le panneau de la 9c). */
	function accountLabel(id: number | null | undefined): string {
		return accountLabelOf(accounts, id);
	}

	/**
	 * D3, contrôle de cohérence : `gap` contre `e`, `roundingDifference` contre `r`. S'ils
	 * diffèrent (montants changés entre la recherche et l'envoi), un toast dit ce qui a été
	 * réellement passé, et sur quels comptes.
	 */
	function checkCoherence(a: AcceptedProposal): void {
		if (!decomposition) return;
		const gap = parseUnits(a.gap);
		const rounding = parseUnits(a.roundingDifference);
		if (gap === null || rounding === null) return;
		// Story 67-1b (AC 7) : les frais encaissés aussi (absents d'un serveur antérieur : zéro).
		const fees = parseUnits(a.fees ?? '0') ?? 0n;
		if (gap === decomposition.gap && rounding === decomposition.rounding && fees === decomposition.fees) {
			return;
		}
		toast.warning(
			i18nMsg(
				'reconciliation-group-amounts-changed',
				'Les montants ont changé avant l’enregistrement. Écart réellement passé : { $gap } (compte { $account }) ; arrondi passé au compte d’arrondi : { $rounding }.',
				{
					gap: gapSenseLabel(family, gap),
					account: accountLabel(a.differenceAccountId),
					rounding: formatSignedUnits(rounding),
				},
			) +
				(fees !== decomposition.fees
					? ' ' +
						i18nMsg(
							'reconciliation-group-fees-changed',
							'Frais de rappel réellement encaissés : { $fees }.',
							{ fees: formatUnits(fees) },
						)
					: ''),
		);
	}

	/**
	 * Story 101-9b (Q-f, Q-m) — la perte : au clic, la fenêtre enchaîne des gestes existants
	 * (`settleWithLoss`), sans `POST /reconciliation/accept`. Un paiement écrit puis un refus net
	 * verrouille la fenêtre (seul *Fermer* reste, `onStale` à la fermeture) ; une issue non
	 * confirmée la laisse ouverte, *Enregistrer* actif (le second clic relit la facture).
	 *
	 * Story 116-2a (AC-8) — `keepRest` : le même enchaînement **sans la perte** (`settleKeepingRest`),
	 * pour un loyer dont le reste demeure dû.
	 */
	async function submitPayment(keepRest: boolean): Promise<void> {
		if (!proposal || !imputed[0]) return;
		const invoice = imputed[0];
		const sent = [candidateNumber(invoice)];
		const mySession = session.next();
		latest.cancel();
		searching = false;
		submitting = true;
		errorMsg = '';
		accountError = '';
		refusals = [];
		restKept = keepRest;
		const payment = {
			bankAccountId,
			bankTransactionId: proposal.bankTransactionId,
			transaction: proposal.transaction,
			invoiceId: invoice.id,
			displayedAmountDue: invoice.amountDueRaw,
		};
		try {
			const kept = keepRest ? await settleKeepingRest(payment) : null;
			const out = kept ?? (await settleWithLoss(payment));
			if (out.status === 'done') {
				// Seul `settleKeepingRest` rend un reste : la perte solde la facture.
				const stillDue = kept?.status === 'done' ? kept.remaining : null;
				const successText =
					stillDue !== null
						? i18nMsg(
								'reconciliation-rent-partial-success',
								'Paiement partiel de la facture { $number } enregistré ; il reste { $rest } à payer.',
								{ number: candidateNumber(invoice), rest: displayDue(stillDue) },
							)
						: i18nMsg(
								'reconciliation-group-success',
								'Règlement enregistré ; factures réglées par cette transaction : { $count }.',
								{ count: 1 },
							);
				toast.success(successText);
				if (!session.isCurrent(mySession)) {
					onSettledInBackground(true);
					return;
				}
				onSuccess();
				onOpenChange(false);
				return;
			}
			if (!session.isCurrent(mySession)) {
				endInBackground(
					sent,
					out.status === 'payment-refused' ? nothingSaved(out.reason) : outcomeText(out, keepRest),
				);
				return;
			}
			lossOutcome = out;
			reloadDue = true;
		} finally {
			if (session.isCurrent(mySession)) submitting = false;
		}
	}

	/** La phrase d'une issue de la perte qui ne s'est pas terminée (AC21, AC27). */
	function unconfirmedText(): string {
		return i18nMsg(
			'reconciliation-group-unconfirmed',
			'Kesh ne peut pas confirmer ce qui a été enregistré. Ouvrez la fiche de la facture et vérifiez ses règlements avant toute nouvelle tentative.',
		);
	}
	function outcomeText(o: Exclude<LossOutcome, { status: 'done' }>, restKept: boolean): string {
		switch (o.status) {
			case 'unconfirmed':
				return unconfirmedText();
			case 'payment-refused':
				return o.reason;
			case 'link-already-reconciled':
				return i18nMsg(
					'reconciliation-group-loss-link-already-reconciled',
					'Paiement enregistré sur la facture, mais cette transaction a déjà été rapprochée ailleurs : elle serait comptée deux fois. Ne la rattachez pas ; annulez ce règlement depuis la fiche de la facture (« Annuler le règlement »).',
				);
			case 'link-failed':
				if (restKept) {
					return i18nMsg(
						'reconciliation-rent-partial-link-failed',
						'Paiement enregistré sur la facture, mais la transaction n’a pas été rapprochée : { $reason }. Rattachez-la depuis sa ligne (« Rattacher à une écriture existante »). Le reste de { $rest } demeure dû.',
						{ reason: reasonWithoutFinalPeriod(o.reason), rest: displayDue(o.remaining) },
					);
				}
				return i18nMsg(
					'reconciliation-group-loss-link-failed',
					'Paiement enregistré sur la facture, mais la transaction n’a pas été rapprochée : { $reason }. Rattachez-la depuis sa ligne (« Rattacher à une écriture existante »), puis soldez le reste de { $amount } depuis la fiche de la facture.',
					{ reason: reasonWithoutFinalPeriod(o.reason), amount: displayDue(o.remaining) },
				);
			case 'write-off-failed':
				return i18nMsg(
					'reconciliation-group-loss-failed',
					'Paiement enregistré, mais le solde du reste a échoué : { $reason }. La facture reste ouverte de { $amount } ; soldez-la depuis sa fiche (« Solder le reste »).',
					{ reason: reasonWithoutFinalPeriod(o.reason), amount: displayDue(o.remaining) },
				);
			case 'amount-changed':
				return amountChangedText(o.remaining, o.amountDue);
		}
	}
	const lossOutcomeText = $derived(lossOutcome === null ? null : outcomeText(lossOutcome, restKept));

	/** « Facture F-12 : … », ou « Factures F-12, F-15 : … » (trois numéros au plus). */
	function namedText(numbers: string[], label: string): string {
		if (numbers.length === 1) {
			return i18nMsg('reconciliation-group-refusal-invoice', 'Facture { $number } : { $label }', {
				number: numbers[0],
				label,
			});
		}
		const shown = numbers.slice(0, 3).join(', ') + (numbers.length > 3 ? ', …' : '');
		return i18nMsg('reconciliation-group-refusal-invoices', 'Factures { $numbers } : { $label }', {
			numbers: shown,
			label,
		});
	}

	/** Un refus hors de la fenêtre : rien n'est écrit, et pourquoi. */
	function nothingSaved(reason: string): string {
		return i18nMsg('reconciliation-group-nothing-saved', 'Rien n’a été enregistré. { $reason }', { reason });
	}

	/**
	 * **Règle unique** (revue P2 de la 116-2a, M1 et M2) — la fenêtre a été fermée pendant l'envoi, et
	 * l'issue n'est pas un succès complet : un message d'erreur, qui reste jusqu'à ce qu'on le ferme,
	 * nomme les factures et dit ce qui est enregistré ou non ; le parent relit sa liste, sans succès.
	 */
	function endInBackground(numbers: string[], label: string): void {
		toast.error(namedText(numbers, label));
		onSettledInBackground(false);
	}

	/** Un refus de la proposition groupée, fenêtre fermée : rien n'est écrit. */
	function refusedInBackground(f: FailedProposal, numbers: string[], sentAccountId: number | null): void {
		endInBackground(
			numbers,
			nothingSaved(
				failedProposalLabel(f.errorCode, f.details, { group: true, differenceAccountId: sentAccountId }),
			),
		);
	}

	/**
	 * La fermeture : si l'issue d'un paiement reste affichée, le parent relit sa liste — à la
	 * fermeture et non à l'échec —, **sans compter de succès** (`onStale` ; revue P1 de la 116-2a,
	 * M1). Sauf après un refus, où rien n'est écrit, la phrase survit en toast d'erreur, qui reste
	 * jusqu'à ce qu'on le ferme (charte, ME2) : un paiement est enregistré, ou a pu l'être, et la
	 * liste relue ne le dirait pas.
	 */
	function handleOpenChange(v: boolean): void {
		if (!v && lossOutcome !== null && lossOutcome.status !== 'payment-refused' && lossOutcomeText) {
			toast.error(namedText(imputed.map(candidateNumber), lossOutcomeText));
		}
		const reload = !v && reloadDue;
		onOpenChange(v);
		if (reload) onStale();
	}

	async function submit(): Promise<void> {
		if (!proposal || blocks.length > 0 || submitting || !decomposition || locked) return;
		// Revue P1 de la 116-2a (L2) : l'issue d'un envoi ne reste pas à côté de celle du suivant,
		// qui peut prendre l'autre chemin (garder refusé, puis abandonner).
		lossOutcome = null;
		if (isLoss || keepsRest) {
			await submitPayment(keepsRest);
			return;
		}
		const txId = proposal.bankTransactionId;
		const ids = imputed.map((c) => c.id);
		const sent = imputed.map(candidateNumber);
		// Écart nul : aucun compte n'est envoyé, même pour une facture seule dont les frais de
		// rappel absorbent l'écart (revue de code P2, H1, décision de Guy du 2026-12-13) ; si un
		// écart réapparaît au serveur, il demande un compte (`serverWantsAccount`).
		const sentAccountId = decomposition.gap !== 0n || serverWantsAccount ? differenceAccountId : null;
		const account = sentAccountId === null ? {} : { differenceAccountId: sentAccountId };
		const body: AcceptProposalInput =
			family === 'client'
				? { type: 'invoice_group', bankTransactionId: txId, invoiceIds: ids, ...account }
				: {
						type: 'supplier_invoice_group',
						bankTransactionId: txId,
						supplierInvoiceIds: ids,
						...account,
					};
		// Revue P2 (L-3) : une recherche en cours (relancée par un ajout ou un retrait) est avortée
		// par l'envoi ; si la modale reste ouverte, elle est relancée, sans quoi la liste des
		// résultats resterait périmée (une facture retirée n'y reviendrait pas).
		const searchAborted = latest.busy();
		let settled = false;
		latest.cancel();
		// Revue P1 (B-M1) : la recherche avortée ne rendra rien ; son état « Recherche… » tombe ici.
		searching = false;
		const mySession = session.next();
		submitting = true;
		errorMsg = '';
		accountError = '';
		refusals = [];
		try {
			const r = await acceptProposals(bankAccountId, [body]);
			const accepted = r.accepted.find((a) => a.bankTransactionId === txId);
			if (accepted) {
				settled = true;
				const successText = i18nMsg(
					'reconciliation-group-success',
					'Règlement enregistré ; factures réglées par cette transaction : { $count }.',
					{ count: ids.length },
				);
				if (!session.isCurrent(mySession)) {
					// Fermée pendant l'envoi : le règlement a eu lieu, et le toast le dit (revue P1,
					// E-L7). Story 48-14 (#1262, D3) : le parent relit sa liste dès que rien ne
					// retient la relecture — aucune modale ouverte, aucun lot *Accepter* ou *Rejeter* en
					// cours (`reloadMustWait()`). Un lot ne lance pas de relecture différée à sa fin :
					// sa propre relecture consomme le règlement abouti avant elle ; sinon, celui-ci
					// attend la relecture suivante (fermeture d'une modale, autre geste). Une modale
					// rouverte n'est pas touchée.
					toast.success(successText);
					onSettledInBackground(true);
					return;
				}
				checkCoherence(accepted);
				toast.success(successText);
				onSuccess();
				onOpenChange(false);
				return;
			}
			const f = r.failed.find((x) => x.bankTransactionId === txId) ?? r.failed[0];
			if (!session.isCurrent(mySession)) {
				if (f) refusedInBackground(f, sent, sentAccountId);
				else endInBackground(sent, unconfirmedText());
				return;
			}
			if (f) {
				await handleRefusal(f, txId, sentAccountId, mySession);
				// Fermée pendant la relecture des restes dus, que le refus a déclenchée.
				if (!FERMER_SUR.has(f.errorCode) && !session.isCurrent(mySession)) {
					refusedInBackground(f, sent, sentAccountId);
				}
			}
		} catch (e) {
			const refusal = netRefusal(e);
			if (!session.isCurrent(mySession)) {
				endInBackground(sent, refusal === null ? unconfirmedText() : nothingSaved(refusal.reason));
				return;
			}
			if (refusal === null) reloadDue = true;
			errorMsg = errorMessageOf(e);
		} finally {
			if (session.isCurrent(mySession)) {
				submitting = false;
				if (searchAborted && !settled && open && !latest.busy()) search(true);
			}
		}
	}
</script>

<Dialog.Root {open} onOpenChange={handleOpenChange}>
	<Dialog.Content
		class="max-h-[90vh] overflow-y-auto sm:max-w-4xl"
		data-testid="group-settlement-modal"
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('reconciliation-group-modal-title', 'Régler des factures')}
			</Dialog.Title>
		</Dialog.Header>

		{#if proposal}
			<p class="text-sm text-text-muted" data-testid="group-tx-summary">
				<!-- Revue P1 (A L-1, E-L8) : le montant au centime, comme au pied de la fenêtre. -->
				{formatSwissDate(proposal.transaction.valueDate ?? proposal.transaction.bookingDate)} — {displayDue(
					proposal.transaction.amount,
				)}
				{proposal.transaction.currency}{#if proposal.transaction.counterpartyName}
					{' '}— {proposal.transaction.counterpartyName}{/if}
			</p>

			<div class="mt-3">
				<label class="mb-1 block text-xs text-text-muted" for="group-search-input">
					{i18nMsg('reconciliation-group-search-label', 'Rechercher une facture')}
				</label>
				<Input
					id="group-search-input"
					data-testid="group-search-input"
					type="search"
					autocomplete="off"
					placeholder={i18nMsg(
						'reconciliation-group-search-placeholder',
						'Nom du tiers ou numéro de facture',
					)}
					value={query}
					oninput={(e) => {
						query = e.currentTarget.value;
						search();
					}}
					disabled={submitting || locked}
				/>
			</div>

			<section class="mt-2" data-testid="group-results-section" aria-live="polite">
				{#if searching}
					<p class="text-sm text-text-muted" data-testid="group-loading">
						{i18nMsg('reconciliation-group-loading', 'Recherche…')}
					</p>
				{:else if searchError}
					<div
						class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
						data-testid="group-load-error"
					>
						{searchError}
					</div>
				{:else if searched && direction === null}
					<p class="text-sm text-text-muted" data-testid="group-no-direction">
						{i18nMsg(
							'reconciliation-group-no-direction',
							'Aucune facture à proposer pour cette transaction.',
						)}
					</p>
				{:else if searched && heldByBatch !== null}
					<!-- Revue P4 de la 43-2 (P4-1) : un lot de paiement en cours retient ce montant ; la
					     liste est vide parce que tout règlement y serait refusé, et l'écran dit pourquoi. -->
					<p
						class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
						data-testid="group-held-by-batch"
						data-payment-batch-id={heldByBatch}
					>
						{i18nMsg(
							'reconciliation-group-held-by-batch',
							'Le montant de ce débit est retenu par le lot de paiement n° { $batch }, en cours sur ce compte : ce débit en est peut-être le paiement. Pour régler ses factures ici, annulez d’abord le lot (si son fichier a été téléchargé, un administrateur l’annule en déclarant que son débit figure sur votre relevé).',
							{ batch: heldByBatch },
						)}
					</p>
				{:else if searched && results.length === 0}
					<p class="text-sm text-text-muted" data-testid="group-results-empty">
						{i18nMsg(
							'reconciliation-group-results-empty',
							'Aucune facture ne correspond à cette recherche.',
						)}
					</p>
				{:else if results.length > 0}
					<div class="max-h-56 overflow-x-auto overflow-y-auto">
						<table
							class="w-full table-auto text-sm [&_td]:px-2 [&_td]:py-1 [&_th]:whitespace-nowrap [&_th]:px-2"
							data-testid="group-results-table"
						>
							<thead>
								<tr>
									<th class="text-left">{i18nMsg('reconciliation-group-col-invoice', 'Facture')}</th>
									<th class="text-left">
										{family === 'client'
											? i18nMsg('reconciliation-group-col-client', 'Client')
											: i18nMsg('reconciliation-group-col-supplier', 'Fournisseur')}
									</th>
									<th class="text-left">{i18nMsg('reconciliation-group-col-date', 'Date')}</th>
									<th class="text-right">{i18nMsg('reconciliation-group-col-due', 'Reste dû')}</th>
									<th><span class="sr-only">{i18nMsg('reconciliation-group-add', 'Ajouter')}</span></th>
								</tr>
							</thead>
							<tbody>
								{#each results as c (`${c.kind}-${c.id}`)}
									<tr data-testid="group-result-row" data-invoice-id={c.id}>
										<td class="whitespace-nowrap">{candidateNumber(c)}</td>
										<td>{c.contactName}</td>
										<td class="whitespace-nowrap">{formatSwissDate(c.date)}</td>
										<td class="text-right whitespace-nowrap">{displayDue(c.amountDueRaw)}</td>
										<td class="text-right">
											<Button
												size="sm"
												variant="outline"
												onclick={() => addInvoice(c)}
												disabled={submitting || locked || imputed.length >= MAX_INVOICES}
												aria-label={i18nMsg(
													'reconciliation-group-add-aria',
													'Ajouter la facture { $number }',
													{ number: candidateNumber(c) },
												)}
												data-testid="group-add"
												data-invoice-id={c.id}
											>
												{i18nMsg('reconciliation-group-add', 'Ajouter')}
											</Button>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
				{#if hasMore && !searching && !searchError}
					<p class="mt-1 text-sm text-text-muted" data-testid="group-has-more">
						{i18nMsg(
							'reconciliation-group-has-more',
							'D’autres factures correspondent : précisez la recherche.',
						)}
					</p>
				{/if}
				{#if imputed.length >= MAX_INVOICES}
					<p class="mt-1 text-sm text-text-muted" data-testid="group-max-reached">
						{i18nMsg(
							'reconciliation-group-max-reached',
							'Un règlement compte au plus { $max } factures.',
							{ max: MAX_INVOICES },
						)}
					</p>
				{/if}
			</section>

			<section class="mt-4" data-testid="group-imputed-section">
				<h3 class="text-sm font-semibold">
					{i18nMsg('reconciliation-group-imputed-title', 'Factures imputées')}
				</h3>
				{#if imputed.length === 0}
					<p class="mt-1 text-sm text-text-muted" data-testid="group-imputed-empty">
						{i18nMsg(
							'reconciliation-group-imputed-empty',
							'Aucune facture imputée : ajoutez-en depuis la recherche.',
						)}
					</p>
				{:else}
					<table
						class="mt-1 w-full table-auto text-sm [&_td]:px-2 [&_td]:py-1 [&_th]:px-2"
						data-testid="group-imputed-table"
					>
						<!-- Revue P1 (B-L5) : des colonnes nommées pour un lecteur d'écran. -->
						<thead class="sr-only">
							<tr>
								<th>{i18nMsg('reconciliation-group-col-invoice', 'Facture')}</th>
								<th>
									{family === 'client'
										? i18nMsg('reconciliation-group-col-client', 'Client')
										: i18nMsg('reconciliation-group-col-supplier', 'Fournisseur')}
								</th>
								<th>{i18nMsg('reconciliation-group-col-due', 'Reste dû')}</th>
								<th>{i18nMsg('reconciliation-group-remove', 'Retirer')}</th>
							</tr>
						</thead>
						<tbody>
							{#each imputed as c (`${c.kind}-${c.id}`)}
								<tr data-testid="group-imputed-row" data-invoice-id={c.id}>
									<td class="whitespace-nowrap">{candidateNumber(c)}</td>
									<td>{c.contactName}</td>
									<td class="text-right whitespace-nowrap" data-testid="group-imputed-due">
										{displayDue(c.amountDueRaw)}
									</td>
									<td class="text-right">
										<Button
											size="sm"
											variant="ghost"
											onclick={() => removeInvoice(c.id)}
											disabled={submitting || locked}
											aria-label={i18nMsg(
												'reconciliation-group-remove-aria',
												'Retirer la facture { $number }',
												{ number: candidateNumber(c) },
											)}
											data-testid="group-remove"
											data-invoice-id={c.id}
										>
											{i18nMsg('reconciliation-group-remove', 'Retirer')}
										</Button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</section>

			<section class="mt-4 border-t pt-3 text-sm" data-testid="group-footer">
				<dl class="grid grid-cols-[1fr_auto] gap-x-4 gap-y-1" aria-live="polite">
					<dt>{i18nMsg('reconciliation-group-total-transaction', 'Montant du relevé')}</dt>
					<dd class="text-right" data-testid="group-transaction-amount">
						{decomposition ? displayUnits(decomposition.transaction) : displayDue(proposal.transaction.amount.replace(/^-/, ''))}
					</dd>
					<dt>{i18nMsg('reconciliation-group-total-imputed', 'Total imputé')}</dt>
					<dd class="text-right" data-testid="group-total-imputed">{totalText}</dd>
				</dl>

				{#if groupFees}
					<!-- Story 67-1b (#401, AC 7) : l'excédent va d'abord aux frais de rappel non
					     encaissés, par facture (identifiant croissant) ; seul le reste est l'écart. -->
					<div class="mt-2" data-testid="group-fees">
						<p>
							{#if typeof feeIncomeAccountId === 'number'}
								{i18nMsg(
									'reconciliation-group-fees-account',
									'Frais de rappel encaissés : { $fees }, portés au compte { $account }.',
									{ fees: formatUnits(groupFees.fees), account: accountLabel(feeIncomeAccountId) },
								)}
							{:else}
								{i18nMsg('reconciliation-group-fees', 'Frais de rappel encaissés : { $fees }.', {
									fees: formatUnits(groupFees.fees),
								})}
							{/if}
						</p>
						<ul class="mt-1 list-disc pl-6 text-text-muted">
							{#each imputed.filter((c) => groupFees.feesByInvoice.has(c.id)) as c (c.id)}
								<li data-testid="group-fee-invoice">
									{i18nMsg('reconciliation-group-fee-invoice', '{ $number } : { $fee }', {
										number: candidateNumber(c),
										fee: formatUnits(groupFees.feesByInvoice.get(c.id) ?? 0n),
									})}
								</li>
							{/each}
						</ul>
						{#if feeIncomeAccountId === null}
							<FeeAccountMissingNotice {isAdmin} testid="group-fee-account-missing" />
						{/if}
					</div>
				{/if}

				<!-- L-6 : l'écart vient après les frais, pour que l'addition se lise (relevé − imputé − frais). -->
				<dl class="mt-2 grid grid-cols-[1fr_auto] gap-x-4 gap-y-1" aria-live="polite">
					<dt>{i18nMsg('reconciliation-group-gap-label', 'Écart')}</dt>
					<dd
						class="text-right font-semibold {tooLarge && enoughInvoices ? 'text-destructive' : ''}"
						data-testid="group-gap"
						data-gap-sense={enoughInvoices ? (sense ?? 'none') : 'none'}
					>
						{gapText}
					</dd>
				</dl>

				{#if showRounding && decomposition}
					<!-- D2 bis — l'arrondi est une information, avec ou sans écart. -->
					<p class="mt-2 text-text-muted" data-testid="group-rounding">
						<!-- Story 71-4 (#1419, D2) : sans compte d'arrondi désigné, la phrase ne dit
						     pas « passé au compte d'arrondi » (l'avertissement ci-dessous la contredirait). -->
						{#if blocks.includes('rounding-not-configured')}
							{i18nMsg(
								'reconciliation-group-rounding-pending',
								'Arrondi de { $amount } : il sera passé au compte d’arrondi dès que celui-ci sera désigné.',
								{ amount: formatSignedUnits(decomposition.rounding) },
							)}
						{:else}
							{i18nMsg(
								'reconciliation-group-rounding-info',
								'Arrondi de { $amount } passé au compte d’arrondi',
								{ amount: formatSignedUnits(decomposition.rounding) },
							)}
						{/if}
					</p>
					{#if blocks.includes('rounding-not-configured')}
						<p
							class="mt-1 rounded-md border border-warning bg-warning/10 px-3 py-2"
							role="status"
							data-testid="group-rounding-not-configured"
						>
							{i18nMsg(
								'reconciliation-group-rounding-not-configured',
								'Aucun compte de différences d’arrondi n’est désigné : demandez à l’administrateur de le régler.',
							)}
						</p>
					{/if}
				{/if}

				{#if showAccount}
					<div class="mt-3" data-testid="group-account-section">
						<label class="mb-1 block text-xs text-text-muted" for="group-difference-account">
							{i18nMsg('reconciliation-group-account-label', 'Compte de l’écart')}
						</label>
						<AccountAutocomplete
							id="group-difference-account"
							accounts={offered}
							value={differenceAccountId}
							onSelect={onAccountSelect}
							allowClear={true}
							excludeForeignCurrency={true}
							disabled={submitting || locked}
							describedBy={accountHint ? 'group-account-hint' : undefined}
						/>
						{#if accountHint}
							<p
								class="mt-1 text-sm text-text-muted"
								id="group-account-hint"
								data-testid="group-account-hint"
							>
								{accountHint}
							</p>
						{/if}
						{#if accountError}
							<p
								class="mt-1 text-sm text-destructive"
								role="alert"
								data-testid="group-account-error"
							>
								{accountError}
							</p>
						{/if}
					</div>
				{/if}

				<!-- Revue P2 (L5) : la région existe d'avance, sans quoi un lecteur d'écran ne dirait pas ce qui y paraît. -->
				<div aria-live="polite" data-testid="group-rent-live">
					{#if restAsked && restTexts}
						<!-- Story 116-2a (AC-7, AC-8) : la question remplace le sélecteur de compte. -->
						<div class="mt-3" data-testid="group-rent-question">
							<RentRestQuestion
								id="group-rent-rest"
								{...restTexts}
								value={restAnswer}
								onSelect={(answer) => (rest = { answer, key: restKey })}
								dropAccount={prefill === null ? (accounts.length === 0 ? undefined : null) : accountLabel(prefill)}
								abandonedCount={imputed[0]?.kind === 'invoice' ? imputed[0].leaseAbandonedCount : null}
								disabled={submitting || locked}
							/>
						</div>
					{:else if keepsRest && restTexts}
						<p class="mt-3" data-testid="group-rent-partial">
							{i18nMsg(
								'reconciliation-rent-partial',
								'{ $paid } payé pour { $due } dû ; il restera { $rest } à payer.',
								{ paid: restTexts.paid, due: restTexts.due, rest: restTexts.rest },
							)}
						</p>
					{/if}
				</div>

				{#if lossNotice}
					<!-- Story 101-9b (Q-f) : aucun sélecteur ; la perte se dit, TVA comprise. -->
					<div class="mt-3" data-testid="group-loss-notice">
						<p>{lossNotice}</p>
						<p class="text-text-muted">
							{i18nMsg(
								'reconciliation-group-loss-vat',
								'La TVA due est corrigée au prorata des taux de la facture.',
							)}
						</p>
					</div>
				{/if}
			</section>

			{#if lossOutcomeText}
				<div
					class="mt-2 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					role="alert"
					data-testid="group-loss-outcome"
					data-status={lossOutcome?.status}
				>
					<p>{lossOutcomeText}</p>
					{#if imputed[0]}
						<p class="mt-1">
							<a class="underline" href={`/invoices/${imputed[0].id}`} data-testid="group-loss-invoice-link">
								{i18nMsg('reconciliation-group-loss-open-invoice', 'Ouvrir la fiche de la facture')}
							</a>
						</p>
					{/if}
				</div>
			{/if}

			{#if refusals.length > 0}
				<ul
					class="mt-2 list-disc rounded-md border border-destructive bg-destructive/10 py-2 pr-3 pl-8 text-sm text-destructive"
					role="alert"
					aria-live="assertive"
					data-testid="group-refusals"
				>
					{#each refusals as r, i (i)}
						<li data-testid="group-refusal">{r}</li>
					{/each}
				</ul>
			{/if}

			{#if notRereadTexts.length > 0}
				<!-- Revue P2 (L-1) : reste affiché tant que la facture n'est pas relue. -->
				<ul
					class="mt-2 list-disc rounded-md border border-warning bg-warning/10 py-2 pr-3 pl-8 text-sm"
					role="status"
					data-testid="group-not-reread"
				>
					{#each notRereadTexts as t, i (i)}
						<li data-testid="group-not-reread-item">{t}</li>
					{/each}
				</ul>
			{/if}

			{#if errorMsg}
				<div
					class="mt-2 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					role="alert"
					data-testid="group-error"
				>
					{errorMsg}
				</div>
			{/if}

			{#if blockTexts.length > 0}
				<!-- Une phrase par cause qui retient Enregistrer (revue P1, B-L4, E-L6). -->
				<div class="mt-2 text-sm text-text-muted" id="group-block-hint" data-testid="group-block-hint">
					{#each blockTexts as t, i (i)}
						<p data-testid="group-block-reason">{t}</p>
					{/each}
				</div>
			{/if}
		{/if}

		<Dialog.Footer>
			<Button
				variant="outline"
				onclick={() => handleOpenChange(false)}
				disabled={submitting}
				data-testid="group-cancel"
			>
				{locked
					? i18nMsg('reconciliation-group-close', 'Fermer')
					: i18nMsg('reconciliation-group-cancel', 'Annuler')}
			</Button>
			<Button
				onclick={submit}
				disabled={submitting || locked || blocks.length > 0}
				aria-describedby={blockTexts.length > 0
					? 'group-block-hint'
					: blocks.includes('rest-answer-required')
						? 'group-rent-rest-legend'
						: undefined}
				data-testid="group-submit"
			>
				{i18nMsg('reconciliation-group-submit', 'Enregistrer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
