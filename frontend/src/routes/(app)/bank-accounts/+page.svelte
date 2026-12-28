<!--
  Story 8-5a-zero — Page de configuration des comptes bancaires.
  Story v014-1 — CRUD complet post-onboarding (création, édition complète,
  archivage, toggle archivés, affichage solde).
  Story 26-2a (#622) — description optionnelle : saisie (création, édition),
  nom du compte dans le tableau par `bankAccountName`.
  Story 28-4b (#642) — clore et rouvrir un compte bancaire : bascule des clos
  (masqués par défaut, C-28-4-13), badge « Clos le … », seule action « Rouvrir »
  sur une ligne close, « Clore » désactivé sur le principal, dialogue de clôture
  (date locale préremplie, avertissement d'un solde comptable non nul, C-28-4-6).
  Story 38-11d (AC-1) — case « Compte PayPal » sous le type *Compte bancaire* :
  libellé du compte PayPal, compte de frais, IBAN facultatif, QR-IBAN et
  « principal » masqués, compte du plan obligatoire et admis en devise ; ligne
  « PayPal · <compte> · <devise> » dans la liste ; pas de « Lier » (`PATCH`
  refusé par le serveur sur un compte PayPal).
-->
<script lang="ts">
	import { onMount, tick, untrack } from 'svelte';
	import Big from 'big.js';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	// Story 30-2b (C-30-2-20) : la classification QR-IBAN est partagée avec le
	// formulaire de facture fournisseur — une seule définition côté écran.
	import { qrIbanHasValidQrIid } from '$lib/shared/utils/iban';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import {
		accountCurrency,
		isForeignCurrencyAccount,
		type AccountResponse,
	} from '$lib/features/accounts/accounts.types';
	import { withCurrentAccount } from '$lib/features/accounts/account-options';
	import { getInvoiceSettings } from '$lib/features/invoices/invoices.api';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { toast } from 'svelte-sonner';
	import BankAccountJournalLinkForm from '$lib/features/bank-accounts/BankAccountJournalLinkForm.svelte';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	// Story 73-1a (#984) — la règle du conflit de version de la 34-6, importée telle quelle ;
	// l'avis de bloc s'écrit ici (le composant ne s'emploie qu'en mode `field`).
	import {
		companyEditConflict,
		conflictNotice,
		type CompanyConflictNoticeState,
	} from '$lib/features/settings/company-conflict';
	import CompanyConflictNotice from '$lib/features/settings/CompanyConflictNotice.svelte';
	import {
		BANK_ACCOUNT_CONFLICT_FIELDS,
		BANK_ACCOUNT_CONFLICT_NORMALIZERS,
		bankAccountConflictValues,
		bankAccountEditSourceOf,
		type BankAccountConflictField,
		type BankAccountEditSource,
	} from '$lib/features/bank-accounts/bank-account-conflict';
	import {
		listBankAccounts,
		createBankAccount,
		updateBankAccount,
		archiveBankAccount,
		closeBankAccount,
		reopenBankAccount,
		enterOpeningBalance,
		type BankAccountKind,
		type BankAccountSummary,
		type NewBankAccountPayload,
		type OpeningBalanceSide,
		type OpeningEntrySummary,
		type UpdateBankAccountPayload,
	} from '$lib/features/bank-accounts/bank-accounts.api';
	import { providerMenu } from '$lib/features/bank-accounts/provider-menu.svelte';
	import {
		admitsLedgerType,
		cardLast4Payload,
		isValidCardLast4,
	} from '$lib/features/bank-accounts/credit-card';
	import {
		PROVIDER_ACCOUNT_MAX_CHARS,
		PROVIDER_NAMES,
		feeAccountCandidates,
		isProvider,
		payoutAccountCandidates,
		providerAccountLabels,
		providerPayload,
		providerSummaryLine,
		type ConfigurableProvider,
	} from '$lib/features/bank-accounts/provider';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { todayLocal } from '$lib/features/open-items/open-items';
	import {
		BANK_ACCOUNT_DESCRIPTION_MAX,
		bankAccountFullId,
		bankAccountName,
		defaultOpeningSide,
		formatChfBalance,
		formatChfExact,
		linkableLedgerAccounts,
		openingAmountKind,
		openingAmountPayload,
		openingAmountPreview,
		type OpeningAmountKind,
	} from '$lib/features/bank-accounts/format';

	// #2113 : ces mutations sont Comptable+ ; le masquage ne protège rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	let bankAccounts = $state<BankAccountSummary[]>([]);
	let accounts = $state<AccountResponse[]>([]);
	/**
	 * Comptes du plan, archivés compris : sert aux seuls libellés (jamais au sélecteur de compte).
	 * Un échec de lecture ne la vide jamais : elle garde sa valeur précédente (Story 114-6, #1860).
	 */
	let labelAccounts = $state<AccountResponse[]>([]);
	// Story 15-6c (#474, AC7) : le compte débiteurs et le compte créanciers
	// DÉSIGNÉS dans les réglages — pas les comptes de rôle. Ensemble vide si les
	// réglages n'ont pas pu être lus : pas de filtre, le refus serveur reste le
	// filet.
	let claimAccountIds = $state<Set<number>>(new Set());
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let includeArchived = $state(false);
	// Story 28-4b (#642, C-28-4-13) — les comptes clos sont masqués par défaut.
	let includeClosed = $state(false);
	/**
	 * Revue P3 de 40-7d (P3-1) — tous les comptes bancaires, archivés et clos compris, lus à part
	 * pour le compte de versement d'un compte Stripe : sa destination, archivée ou close depuis,
	 * s'affiche alors même quand la liste de l'écran les masque. `null` si la lecture a échoué :
	 * on retombe sur la liste de l'écran, et une destination absente n'est jamais vidée.
	 */
	let payoutPool = $state<BankAccountSummary[] | null>(null);
	let payoutSource = $derived(payoutPool ?? bankAccounts);

	// UI state — modes d'édition. Un seul mode actif à la fois.
	type Mode =
		| { kind: 'none' }
		| { kind: 'create' }
		| { kind: 'edit-full'; id: number }
		| { kind: 'edit-journal'; id: number }
		| { kind: 'archive-confirm'; id: number }
		| { kind: 'close-confirm'; id: number }
		| { kind: 'reopen-confirm'; id: number }
		| { kind: 'opening-balance'; id: number };
	let mode = $state<Mode>({ kind: 'none' });
	let submitting = $state(false);

	// Form state — partagé create/edit-full.
	let formBankName = $state('');
	let formDescription = $state('');
	let formIban = $state('');
	let formQrIban = $state('');
	let formIsPrimary = $state(false);
	let formJournalAccountId = $state<number | null>(null);
	let formVersion = $state(0);
	let formError = $state<string | null>(null);
	/**
	 * Story 119-2 (#1359) — création d'issue inconnue : le compte a peut-être été créé. Rien
	 * n'empêche deux comptes au même IBAN, et un second envoi sans solde d'ouverture en crée un
	 * second : l'avis demande de vérifier la liste, relue (`reread`), ou de recharger la page.
	 */
	let createUnknown = $state<'reread' | 'not-reread' | null>(null);
	/**
	 * Story 73-1a (#984, D1) — la copie des valeurs enregistrées prise à l'ouverture de la
	 * modification, **renouvelée après chaque relecture réussie** : un second 409 se juge contre
	 * elle (`bankAccountConflictValues`, forme canonique de chaîne).
	 */
	let formBase = $state<Record<BankAccountConflictField, string> | null>(null);
	/**
	 * Story 73-1a (#984, D1) — ce que montre le formulaire de modification après un 409 :
	 * `notice` nomme les champs en conflit ou repris (`null` : le conflit n'en nomme aucun) ;
	 * `reloadFailed` dit que la relecture n'a pas abouti (la version et la copie n'ont pas changé).
	 */
	let editConflict = $state<{ notice: CompanyConflictNoticeState | null; reloadFailed: boolean } | null>(
		null,
	);
	// Story 34-2 (#533) — solde d'ouverture : formulaire de création et dialogue
	// de ligne (« Saisir le solde d'ouverture »). Le sens est présélectionné par
	// le type du compte lié (C-e341-7), l'utilisateur le change librement.
	let formOpeningAmount = $state('');
	let formOpeningSide = $state<OpeningBalanceSide>('debit');
	let openingError = $state<string | null>(null);
	/**
	 * Story 71-4 (#1072) — le message de refus du montant posé à `formError` par la création ;
	 * `formError` ne s'efface à la saisie que s'il lui est égal (un refus de carte, de QR-IBAN
	 * ou du serveur reste).
	 */
	let formAmountRefusal = $state<string | null>(null);
	/** Story 71-4 (#1048) — la saisie du montant se lit « zéro » (0, 0,00, +0, -0…). */
	const openingZero = $derived(/^0+(\.0+)?$/.test(openingAmountPayload(formOpeningAmount) ?? ''));

	/** Story 71-4 (#1072) — corriger le montant ou le sens efface le refus né de sa lecture. */
	function clearOpeningRefusals() {
		openingError = null;
		if (formAmountRefusal !== null && formError === formAmountRefusal) formError = null;
		formAmountRefusal = null;
	}

	// La présélection suit le compte lié choisi — elle ne relit pas `accounts`
	// d'elle-même (un rechargement ne défait pas un choix fait à la main).
	$effect(() => {
		const ledgerId = formJournalAccountId;
		untrack(() => {
			formOpeningSide = defaultOpeningSide(accounts, ledgerId);
		});
	});
	// Story 34-11a2 (#972) — type du compte (choisi à la création, affiché et figé
	// en édition) et quatre derniers chiffres d'une carte.
	let formKind = $state<BankAccountKind>('bank');
	let formCardLast4 = $state('');
	let isCard = $derived(formKind === 'credit_card');
	// Story 38-11d (AC-1) — compte PayPal (sous le type *Compte bancaire*
	// seulement) : libellé du compte PayPal et compte de frais. Story 40-7d
	// (AC-1) — généralisé au compte Stripe (une case par prestataire, l'une
	// exclut l'autre), qui porte en plus son compte bancaire de versement ;
	// Story 39-11d (AC-1) — le compte Wise, de même forme que PayPal.
	let formProvider = $state<ConfigurableProvider | null>(null);
	let formProviderAccount = $state('');
	let formFeeAccountId = $state<number | null>(null);
	let formPayoutBankAccountId = $state<number | null>(null);
	// En édition : le prestataire du compte à l'ouverture (décocher envoie `paypal: null`, `wise: null` ou `stripe: null`).
	let formWasProvider = $state<ConfigurableProvider | null>(null);
	let isProviderForm = $derived(!isCard && formProvider !== null);
	let isStripeForm = $derived(isProviderForm && formProvider === 'stripe');
	// Devise du compte du plan choisi (`null` = CHF ou aucun).
	let formLedgerCurrency = $derived.by(() => {
		const ledger = accounts.find((a) => a.id === formJournalAccountId);
		return ledger ? accountCurrency(ledger) : null;
	});
	let feeCandidates = $derived(feeAccountCandidates(accounts, formLedgerCurrency));
	let providerLabels = $derived(formProvider ? providerAccountLabels(bankAccounts, formProvider) : []);
	// Story 40-7d (AC-1) — comptes de versement d'un compte Stripe : même devise que le compte du
	// plan choisi, sans prestataire ou Wise, jamais le compte édité.
	let payoutCandidates = $derived(
		payoutAccountCandidates(
			payoutSource,
			accounts,
			formLedgerCurrency,
			mode.kind === 'edit-full' ? mode.id : null,
			payoutKeepId(),
		),
	);
	/**
	 * Story 40-9 (revue P4 de la 40-7d, L1) — la destination réglée n'est dans aucun des comptes
	 * lus (`payoutSource`) : le sélecteur la nomme « introuvable » au lieu de rester vide. Une
	 * destination lue mais écartée par le filtre (autre devise, devenue Stripe ou PayPal) n'est
	 * pas « introuvable » : limite tracée à part.
	 */
	let payoutMissing = $derived(
		formPayoutBankAccountId !== null && !payoutSource.some((b) => b.id === formPayoutBankAccountId),
	);
	/**
	 * Revue P2 de 40-7d (P2-1) — la destination choisie reste offerte, archivée ou close, tant que le
	 * compte du plan est celui de l'ouverture : le serveur ne la rejuge pas alors (`payout_is_unchanged`)
	 * et la refuse (`STRIPE_PAYOUT_ACCOUNT_INVALID`) dès que le compte du plan change.
	 */
	function payoutKeepId(): number | null {
		return ledgerUnchanged() ? formPayoutBankAccountId : null;
	}

	/** Revue P3 de 40-7d (P3-1) — en modification, le compte du plan est-il encore celui de l'ouverture ? */
	function ledgerUnchanged(): boolean {
		if (mode.kind !== 'edit-full') return false;
		const id = mode.id;
		const original = bankAccounts.find((b) => b.id === id);
		return original !== undefined && original.journalAccountId === formJournalAccountId;
	}
	// Le compte de frais se vide seulement si sa devise n'est plus admise par celle du compte du
	// plan choisi (revue P1, L7 : le vider à tout changement effaçait en silence un compte choisi
	// avant le compte du plan ; revue P2, L3 : ni un compte archivé ou non imputable, que le
	// serveur juge et refuse sous son code). Il reste affiché tant que les comptes ne sont pas
	// chargés.
	$effect(() => {
		const ledger = formLedgerCurrency;
		untrack(() => {
			if (accounts.length === 0 || formFeeAccountId === null) return;
			const fee = accounts.find((a) => a.id === formFeeAccountId);
			if (!fee) return;
			const c = accountCurrency(fee);
			if (c !== null && c !== ledger) formFeeAccountId = null;
		});
	});
	// Story 40-7d (AC-1) — le compte de versement se vide seulement quand l'utilisateur change le
	// compte du plan, et seulement si la destination, connue, n'est plus admise : autre devise
	// (même devise que le solde), ou destination archivée ou close (le serveur la rejuge alors,
	// revue P2, P2-1). Tant que le compte du plan est celui de l'ouverture, rien ne se vide : la
	// destination archivée ou close reste choisie, marquée (revue P1, M1), et un simple renommage
	// la renvoie telle quelle (revue P3, P3-1). Une destination absente de la liste lue (lecture
	// en échec) n'est jamais vidée : on ne retire pas ce qu'on ne voit pas. Rien ne se vide non
	// plus tant que les comptes du plan ne sont pas chargés.
	$effect(() => {
		const ledger = formLedgerCurrency;
		// Le compte du plan lui-même est suivi : un changement à même devise retire une destination
		// archivée ou close (revue P2, P2-1).
		void formJournalAccountId;
		untrack(() => {
			if (accounts.length === 0 || formPayoutBankAccountId === null || ledgerUnchanged()) return;
			const id = formPayoutBankAccountId;
			if (!payoutSource.some((b) => b.id === id)) return;
			const kept = payoutAccountCandidates(
				payoutSource,
				accounts,
				ledger,
				mode.kind === 'edit-full' ? mode.id : null,
				// Le compte du plan a changé : aucune destination archivée ou close n'est gardée.
				null,
			);
			if (!kept.some((b) => b.id === id)) formPayoutBankAccountId = null;
		});
	});
	// Un compte du plan en devise n'admet pas de solde d'ouverture par cet écran.
	let ledgerIsForeign = $derived(formLedgerCurrency !== null);
	// Passe de textes de la 0.17.6 (#1040) — le solde d'ouverture porte-t-il sur une
	// carte ? Au formulaire de création, le type choisi ; au dialogue de ligne, celui du
	// compte de la ligne. Sert au seul libellé du sens « Dette ».
	let openingForCard = $derived.by(() => {
		const m = mode;
		if (m.kind !== 'opening-balance') return isCard;
		return bankAccounts.find((b) => b.id === m.id)?.accountKind === 'credit_card';
	});

	// Story 28-4b — dialogues de clôture et de réouverture. Le refus du serveur
	// s'affiche DANS le dialogue (là où l'on a agi), par `errorMessageOf`.
	let closeDate = $state('');
	let closeError = $state<string | null>(null);
	let reopenError = $state<string | null>(null);
	// Story 28-4b (passe ciblée P2, M1) — vrai quand `reload()` a refermé un mode dont le
	// compte visé n'est plus dans la liste relue (voir `closeOrphanMode`).
	let staleNotice = $state(false);

	/**
	 * Story 28-4b (passe ciblée P2, M1) — ferme la classe « mode orphelin » là où elle
	 * naît : à la fin de `reload()`, et nulle part ailleurs. Un mode qui vise un compte —
	 * `edit-full`, `edit-journal`, `archive-confirm`, `close-confirm`, `reopen-confirm`, soit
	 * tous ceux qui portent un `id` — et dont le compte n'est plus dans la liste relue (clos
	 * ou archivé ailleurs, ou masqué par une bascule) se referme, avec un message neutre :
	 * sans quoi son dialogue disparaissait avec la ligne et le mode, resté ouvert, masquait
	 * les actions de toutes les lignes. `create` ne vise aucun compte : il reste ouvert.
	 *
	 * Les gestes qui retirent eux-mêmes leur compte de la liste (archivage, clôture,
	 * réouverture) referment leur mode AVANT de recharger : la garde ne parle pas d'un geste
	 * réussi.
	 */
	function closeOrphanMode() {
		const cible = 'id' in mode ? mode.id : null;
		if (cible !== null && !bankAccounts.some((b) => b.id === cible)) {
			closeForm();
			staleNotice = true;
		}
	}

	/**
	 * Story 56-3 (AC-3) — le numéro de la dernière lecture lancée : une réponse d'une lecture plus ancienne
	 * est ignorée. Au *Retour* et au rechargement, le montage lance `reload()`, puis `restore` du `snapshot`
	 * le relance avec les bascules rendues : deux lectures concurrentes, la seconde seule vaut. Il ordonne
	 * aussi deux bascules cliquées de suite ; les lectures d'un envoi (clôture, réouverture, conflit de
	 * version...) ne peuvent plus être concurrencées par une bascule, inactive pendant un envoi (96-4).
	 */
	let reloadSeq = 0;

	/**
	 * Story 73-1a (#984, D1 et D2 ; revues P5-1 et P6-2) — le compte visé est-il, dans la liste
	 * relue, absent, archivé ou clos ? Un seul prédicat pour la modification et l'archivage :
	 * aucun geste d'écriture ne peut alors aboutir, l'action se referme sur l'avis « n'est plus
	 * affiché ».
	 */
	function isGoneOrStale(id: number): boolean {
		const b = bankAccounts.find((x) => x.id === id);
		return b === undefined || b.archived || b.closedOn !== null;
	}

	/**
	 * Relit la liste des comptes et ses lectures voisines. Rend vrai si **la liste des comptes** a
	 * été relue (le booléen ne dépend que d'elle).
	 *
	 * Story 73-1a (#984, F-10) — avec `{ silent: true }`, un échec ne pose pas `loadError` (qui
	 * remplacerait tout l'écran, formulaire et saisie compris) et chaque lecture qui échoue garde
	 * sa valeur précédente : la liste des comptes, les comptes du plan (`accounts`), les
	 * destinations de versement (`payoutPool`) et les comptes de créance désignés
	 * (`claimAccountIds`). Le demandent le jugement d'un conflit de version de la modification et
	 * celui de *Lier* et *Délier* (Story 119-2, #1361), et une création d'issue inconnue (#1359).
	 * La liste des libellés (`labelAccounts`, archivés compris) garde sa valeur précédente sur échec,
	 * que la relecture soit silencieuse ou non (Story 114-6, #1860).
	 */
	async function reload(opts: { silent?: boolean } = {}): Promise<boolean> {
		const silent = opts.silent === true;
		const seq = ++reloadSeq;
		// #1888 — l'utilisateur au départ : s'il a changé à l'arrivée (autre onglet), la liste est
		// celle d'une autre société peut-être, et ne doit pas aller au menu.
		const userAtStart = authState.currentUser?.userId;
		// Revue P3 de 40-7d (P3-1) — les destinations de versement, archivées et closes comprises,
		// lues avant la liste de l'écran ; la même lecture quand l'écran montre déjà tout.
		const pool = includeArchived && includeClosed ? null : listBankAccounts(true, true);
		const shown = listBankAccounts(includeArchived, includeClosed);
		const [baResult, poolResult, accResult, labelAccResult, settingsResult] = await Promise.allSettled([
			shown,
			pool ?? shown,
			fetchAccounts(false),
			fetchAccounts(true),
			getInvoiceSettings(),
		]);
		if (seq !== reloadSeq) return false; // une lecture plus récente est partie : celle-ci est périmée, la liste n'est pas jugée relue
		// L'indicateur de chargement retombe à l'application de la dernière lecture (revue P5, V5-2).
		loading = false;
		if (poolResult.status === 'fulfilled') {
			payoutPool = poolResult.value;
			// #1888 — la lecture complète (archivés et clos compris) tient le menu à jour après tout
			// geste sur un compte, sans appel de plus.
			if (authState.currentUser?.userId === userAtStart) providerMenu.set(poolResult.value);
		} else if (!silent) payoutPool = null;
		let listed = false;
		if (baResult.status === 'fulfilled') {
			bankAccounts = baResult.value;
			loadError = null;
			staleNotice = false;
			closeOrphanMode();
			listed = true;
		} else if (!silent) {
			loadError = errorMessageOf(baResult.reason);
		}
		if (accResult.status === 'fulfilled') {
			accounts = accResult.value;
		} else if (!silent) {
			accounts = [];
		}
		// Story 114-6 (#1860) — un échec ne vide jamais la liste des libellés : un compte archivé lié
		// garde le nom déjà affiché, silencieuse ou non la relecture.
		if (labelAccResult.status === 'fulfilled') {
			labelAccounts = labelAccResult.value;
		}
		// Échec des réglages : aucune erreur affichée pour ce seul appel.
		if (settingsResult.status === 'fulfilled') {
			claimAccountIds = new Set(
				[
					settingsResult.value.defaultReceivableAccountId,
					settingsResult.value.defaultPayableAccountId,
				].filter((id): id is number => id !== null && id !== undefined),
			);
		} else if (!silent) {
			claimAccountIds = new Set();
		}
		return listed;
	}

	onMount(async () => {
		// `reload()` abaisse l'indicateur de chargement à l'application de sa réponse.
		await reload();
	});

	/**
	 * Story 56-3 (AC-3) — *Retour* (et le rechargement) rend les bascules « archivés » et « clos », qui ne
	 * sont pas dans l'adresse : `restore` les remet, puis recharge la liste (la lecture du montage, partie
	 * avec les bascules par défaut, est alors périmée et ignorée, `reloadSeq`) — sauf si elles n'ont pas changé.
	 */
	export const snapshot = {
		capture: (): { includeArchived: boolean; includeClosed: boolean } => ({ includeArchived, includeClosed }),
		restore: (v: { includeArchived?: unknown; includeClosed?: unknown } | null | undefined): void => {
			if (!v) return;
			const archived = v.includeArchived === true;
			const closed = v.includeClosed === true;
			// Revue P1 (R1-4) : bascules inchangées, la lecture du montage est la bonne — pas de seconde lecture.
			if (archived === includeArchived && closed === includeClosed) return;
			includeArchived = archived;
			includeClosed = closed;
			void reload();
		},
	};

	/**
	 * Story 56-3 (AC-9, D12) — un formulaire modifié demande confirmation avant de partir. À l'ouverture
	 * d'un formulaire en ligne (création, modification, solde d'ouverture), la page relève ses valeurs,
	 * après que les présélections (sens du solde) se sont appliquées ; la saisie est « modifiée » quand une
	 * valeur diffère de ce relevé. *Annuler* et l'enregistrement réussi ferment le formulaire : plus rien
	 * n'est gardé. Le formulaire « Lier » garde sa propre saisie (`BankAccountJournalLinkForm`).
	 */
	let formBaseline = $state<string | null>(null);
	function formValues(): string {
		return JSON.stringify([
			formBankName,
			formDescription,
			formIban,
			formQrIban,
			formIsPrimary,
			formJournalAccountId,
			formKind,
			formCardLast4,
			formOpeningAmount,
			formOpeningSide,
			formProvider,
			formProviderAccount,
			formFeeAccountId,
			formPayoutBankAccountId,
		]);
	}
	$effect(() => {
		const m = mode;
		untrack(() => {
			formBaseline = null;
			if (m.kind !== 'create' && m.kind !== 'edit-full' && m.kind !== 'opening-balance') return;
			void tick().then(() => {
				if (mode === m) formBaseline = formValues();
			});
		});
	});
	guardUnsavedChanges({ isDirty: () => formBaseline !== null && formValues() !== formBaseline });

	// Filtrer accounts dropdown : classes 1 (Asset) + 2 (Liability) actifs.
	// Story 15-5b (AC13, #271) : les deux `<select>` passent par
	// `withCurrentAccount`, pour qu'un compte lié devenu non imputable reste
	// affiché ; `BankAccountJournalLinkForm` reçoit la liste COMPLÈTE et filtre
	// lui-même (choix C26) — une liste déjà filtrée l'empêchait de retrouver ce
	// compte, et le champ s'affichait vide.
	//
	// Story 15-6c (#474, AC7) : le compte débiteurs et le compte créanciers
	// désignés sont écartés AVANT `withCurrentAccount` — un lien existant vers
	// l'un d'eux (donnée antérieure) reste affiché, mais n'est plus proposé.
	//
	// Story 34-1 (#966, C-e341-5) : le filtre vit dans `linkableLedgerAccounts`
	// (`format.ts`), source unique partagée avec l'étape bancaire de l'assistant
	// et le formulaire de lien.
	// Story 34-11a2 (#972, C-e341-33) : pour une carte, la liste se réduit aux
	// passifs (`admitsLedgerType`, miroir de la règle serveur).
	// Story 38-11d (AC-1) : les comptes en devise ne sont offerts qu'au compte
	// PayPal (case cochée) — `allowForeignCurrency`.
	let linkableAccounts = $derived(
		linkableLedgerAccounts(accounts, claimAccountIds, {
			liabilityOnly: formKind === 'credit_card',
			allowForeignCurrency: isProviderForm,
		}),
	);

	function accountLabel(journalAccountId: number | null): string {
		if (journalAccountId === null) {
			return i18nMsg('bank-accounts-labels-not-configured', 'Non configuré');
		}
		const acc = labelAccounts.find((a) => a.id === journalAccountId) ?? accounts.find((a) => a.id === journalAccountId);
		if (!acc) return missingAccountLabel();
		if (!acc.active) {
			return i18nMsg('bank-accounts-labels-account-archived', '{ $number } — { $name } (archivé)', {
				number: acc.number,
				name: acc.name,
			});
		}
		return `${acc.number} — ${acc.name}`;
	}

	/** Story 73-1a (#984, L-5) — un compte absent des listes lues se nomme, il ne s'affiche jamais par son identifiant. */
	function missingAccountLabel(): string {
		return i18nMsg('bank-accounts-labels-account-missing', '(compte introuvable)');
	}

	/** Story 38-11d — le compte du plan lié porte-t-il une devise ? (pas de solde d'ouverture par cet écran) */
	function isForeignLedger(journalAccountId: number): boolean {
		const acc = accounts.find((a) => a.id === journalAccountId);
		return acc !== undefined && isForeignCurrencyAccount(acc);
	}

	function formatBalance(balance: string | null): string {
		if (balance === null) {
			return i18nMsg(
				'bank-accounts-labels-balance-unavailable',
				'Solde non disponible (lier au plan comptable)',
			);
		}
		return formatChfBalance(balance);
	}

	function resetForm() {
		formBankName = '';
		formDescription = '';
		formIban = '';
		formQrIban = '';
		formIsPrimary = false;
		formJournalAccountId = null;
		formVersion = 0;
		formError = null;
		createUnknown = null;
		formBase = null;
		editConflict = null;
		formKind = 'bank';
		formCardLast4 = '';
		formOpeningAmount = '';
		formOpeningSide = 'debit';
		openingError = null;
		formAmountRefusal = null;
		formProvider = null;
		formProviderAccount = '';
		formFeeAccountId = null;
		formPayoutBankAccountId = null;
		formWasProvider = null;
	}


	/**
	 * Story 35-6 (#1026, D6) — le refus, à l'écran, d'une saisie qui ne part pas au
	 * serveur ; `null` pour une saisie claire. Ambiguë (« 1.234 », « 1,234 » : mille ou
	 * un franc ?), illisible (« 1. 234 », « 1e3 »), négative ou vide (montant positif
	 * demandé). Clés et replis littéraux, lus par les gardes i18n.
	 */
	function openingAmountRefusal(kind: OpeningAmountKind): string | null {
		switch (kind) {
			case 'ambiguous':
				return i18nMsg(
					'bank-accounts-opening-error-amount-ambiguous',
					"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'234 pour mille deux cent trente-quatre, ou 1.2340 pour un franc vingt-trois et quatre dixièmes de centime.",
				);
			case 'unreadable':
				return i18nMsg(
					'bank-accounts-opening-error-amount-unreadable',
					"Montant illisible : écrivez un nombre positif, par exemple 1'234.50.",
				);
			case 'negative':
			case 'empty':
				return i18nMsg('bank-accounts-opening-error-amount-required', 'Saisissez un montant positif.');
			case 'clear':
				return null;
		}
	}

	/** Story 71-4 (#1048) — le refus d'un solde nul au dialogue de ligne (aperçu et garde de confirmation). */
	function openingZeroRowMessage(): string {
		return i18nMsg(
			'bank-accounts-opening-preview-zero-row',
			"Le montant doit être non nul : un solde d'ouverture nul ne passe aucune écriture.",
		);
	}

	/**
	 * Story 34-2 (#533, AC-7) — ouvre le dialogue « Saisir le solde d'ouverture »
	 * d'un compte ouvert et lié ; le sens est présélectionné par le type du compte lié.
	 */
	function openOpeningBalance(ba: BankAccountSummary) {
		formOpeningAmount = '';
		formOpeningSide = defaultOpeningSide(accounts, ba.journalAccountId);
		openingError = null;
		mode = { kind: 'opening-balance', id: ba.id };
	}

	/**
	 * Story 34-2 (#533, AC-6, AC-7) — passe l'écriture d'ouverture d'un compte
	 * existant. Le refus du serveur (compte mouvementé, aucun exercice ouvert…)
	 * s'affiche dans le dialogue ; il s'efface à la première frappe dans le montant ou au
	 * changement du sens (`clearOpeningRefusals`, D5 de la story 71-4).
	 */
	async function confirmOpeningBalance(id: number) {
		openingError = null;
		// Story 35-6 — la saisie est classée avant tout envoi ; seule une saisie claire part.
		const reading = openingAmountKind(formOpeningAmount);
		if (reading.kind !== 'clear') {
			openingError = openingAmountRefusal(reading.kind);
			return;
		}
		// Story 71-4 (#1048) : la route dédiée refuse un montant nul (`OPENING_COMPLEMENT_INVALID_AMOUNT`) ;
		// garde de défense, le bouton étant déjà désactivé pour une saisie nulle.
		if (openingZero) {
			openingError = openingZeroRowMessage();
			return;
		}
		const amount = reading.payload;
		submitting = true;
		try {
			const entry = await enterOpeningBalance(id, { amount, side: formOpeningSide });
			toast.success(
				i18nMsg(
					'bank-accounts-toast-opening-success',
					'Écriture d\'ouverture n° { $number } du { $date } passée : { $amount }.',
					// Avis qui nomme l'écriture (numéro, date suisse) et le montant écrit
					// (revue P1, B-1) ; clé et arguments littéraux, lus par les gardes i18n.
					{
						number: String(entry.entryNumber),
						date: formatSwissDate(entry.entryDate),
						amount: formatChfExact(amount),
					},
				),
			);
			closeForm();
			await reload();
		} catch (err) {
			// Story 119-2 (#2183) — compte clos ou archivé ailleurs : chaque essai rejouait le
			// même refus. La liste est relue, et le dialogue se ferme sur « n'est plus affiché ».
			openingError = errorMessageOf(err);
			await refreshAfterVersionConflict(err, true);
		} finally {
			submitting = false;
		}
	}

	/**
	 * Story 34-11a2 — changer le type à la création : un compte lié que le
	 * nouveau type n'admet pas (un actif pour une carte) est retiré, et le
	 * « principal » d'une carte décoché.
	 */
	function setFormKind(kind: BankAccountKind) {
		formKind = kind;
		if (kind === 'credit_card') {
			formIsPrimary = false;
			formProvider = null;
		}
		const linked = accounts.find((a) => a.id === formJournalAccountId);
		if (linked && !admitsLedgerType(kind, linked.accountType)) formJournalAccountId = null;
	}

	/**
	 * Story 34-11a2 — contrôles de l'écran propres à une carte : quatre chiffres
	 * ou rien, compte lié obligatoire. Le serveur reste l'autorité.
	 */
	function validateCardFields(): boolean {
		if (!isCard) return true;
		if (!isValidCardLast4(formCardLast4)) {
			formError = i18nMsg(
				'bank-accounts-error-card-last4',
				'Saisissez exactement quatre chiffres, ou laissez le champ vide.',
			);
			return false;
		}
		if (formJournalAccountId === null) {
			formError = i18nMsg(
				'bank-accounts-error-card-ledger-required',
				'Choisissez le compte de passif lié à la carte.',
			);
			return false;
		}
		return true;
	}

	/**
	 * Story 38-11d (AC-1) — cocher ou décocher « Compte PayPal » ; Story 40-7d, de
	 * même « Compte Stripe », et Story 39-11d « Compte Wise » (chacune exclut les autres). Cochée : le QR-IBAN et
	 * « principal » tombent (refusés par le serveur), et le compte de versement,
	 * propre à Stripe, se vide en passant à PayPal. Décochée : un compte du plan en
	 * devise, que seul un compte de prestataire admet, est retiré.
	 */
	function setFormProvider(provider: ConfigurableProvider, checked: boolean) {
		if (checked) {
			formProvider = provider;
			formQrIban = '';
			formIsPrimary = false;
			if (provider !== 'stripe') formPayoutBankAccountId = null;
		} else if (formProvider === provider) {
			formProvider = null;
			formPayoutBankAccountId = null;
			const ledger = accounts.find((a) => a.id === formJournalAccountId);
			if (ledger && isForeignCurrencyAccount(ledger)) formJournalAccountId = null;
		}
	}

	/**
	 * Story 38-11d (AC-1) — contrôles de l'écran d'un compte de prestataire :
	 * libellé de 1 à 120 caractères, compte du plan obligatoire. Le serveur reste
	 * l'autorité (`PROVIDER_LEDGER_REQUIRED`, …). Clés et replis littéraux par
	 * prestataire, lus par les gardes i18n.
	 */
	function validateProviderFields(): boolean {
		if (!isProviderForm) return true;
		const label = formProviderAccount.trim();
		if (label === '' || label.length > PROVIDER_ACCOUNT_MAX_CHARS) {
			formError =
				formProvider === 'stripe'
					? i18nMsg(
							'bank-accounts-error-stripe-account',
							'Saisissez le libellé du compte Stripe (1 à 120 caractères), par exemple « Stripe boutique ».',
						)
					: formProvider === 'wise'
						? i18nMsg(
								'bank-accounts-error-wise-account',
								'Saisissez le libellé du compte Wise (1 à 120 caractères), par exemple « Wise Pro ».',
							)
						: i18nMsg(
							'bank-accounts-error-paypal-account',
							'Saisissez le libellé du compte PayPal (1 à 120 caractères), par exemple « PayPal www ».',
						);
			return false;
		}
		if (formJournalAccountId === null) {
			formError =
				formProvider === 'stripe'
					? i18nMsg(
							'bank-accounts-error-stripe-ledger-required',
							'Choisissez le compte du plan lié : sa devise est celle du solde Stripe.',
						)
					: formProvider === 'wise'
						? i18nMsg(
								'bank-accounts-error-wise-ledger-required',
								'Choisissez le compte du plan lié : sa devise est celle du solde Wise.',
							)
						: i18nMsg(
							'bank-accounts-error-paypal-ledger-required',
							'Choisissez le compte du plan lié : sa devise est celle du solde PayPal.',
						);
			return false;
		}
		return true;
	}

	/** Story 40-7d — la charge du prestataire du formulaire (`{ paypal }`, `{ wise }` ou `{ stripe }`), `null` hors prestataire. */
	function formProviderPayload() {
		return isProviderForm && formProvider !== null
			? providerPayload(formProvider, formProviderAccount, formFeeAccountId, isStripeForm ? formPayoutBankAccountId : null)
			: null;
	}

	/** Story 38-11d — l'IBAN envoyé par un compte de prestataire : `null` si le champ est vide. */
	function providerIban(): string | null {
		return formIban.trim() === '' ? null : formIban;
	}

	function kindLabel(kind: BankAccountKind): string {
		return kind === 'credit_card'
			? i18nMsg('bank-accounts-kind-credit-card', 'Carte de crédit')
			: i18nMsg('bank-accounts-kind-bank', 'Compte bancaire');
	}

	function openCreate() {
		resetForm();
		mode = { kind: 'create' };
	}

	function openEditFull(ba: BankAccountSummary) {
		const src = bankAccountEditSourceOf(ba);
		// Story 34-11a2 (#972, points hérités E5/B7) — une carte s'édite sans
		// IBAN : le payload d'une carte n'en porte pas (`submitUpdateFull`).
		// Story 73-1a (#984, L-6) — les onze champs se posent par `adoptStoredField`, seul site d'affectation.
		for (const field of BANK_ACCOUNT_CONFLICT_FIELDS) adoptStoredField(field, src);
		formVersion = ba.version;
		formError = null;
		formKind = ba.accountKind;
		formWasProvider = formProvider;
		// Story 73-1a (#984, D1) — la copie de départ du jugement d'un conflit de version.
		formBase = bankAccountConflictValues(src);
		editConflict = null;
		mode = { kind: 'edit-full', id: ba.id };
	}

	/** Story 73-1a (#984, D1) — les champs du formulaire de modification, tels que la saisie les porte. */
	function formSource(): BankAccountEditSource {
		return {
			bankName: formBankName,
			description: formDescription,
			iban: formIban,
			qrIban: formQrIban,
			journalAccountId: formJournalAccountId,
			isPrimary: formIsPrimary,
			cardLast4: formCardLast4,
			provider: formProvider,
			providerAccount: formProviderAccount,
			feeAccountId: formFeeAccountId,
			payoutBankAccountId: formPayoutBankAccountId,
		};
	}

	/** Story 73-1a (#984, D1) — reprend dans le formulaire la valeur relue d'un champ non touché. */
	function adoptStoredField(field: BankAccountConflictField, src: BankAccountEditSource) {
		switch (field) {
			case 'bankName':
				formBankName = src.bankName;
				break;
			case 'description':
				formDescription = src.description ?? '';
				break;
			case 'cardLast4':
				formCardLast4 = src.cardLast4 ?? '';
				break;
			case 'provider':
				formProvider = src.provider;
				break;
			case 'providerAccount':
				formProviderAccount = src.providerAccount ?? '';
				break;
			case 'feeAccountId':
				formFeeAccountId = src.feeAccountId;
				break;
			case 'payoutBankAccountId':
				formPayoutBankAccountId = src.payoutBankAccountId;
				break;
			case 'iban':
				formIban = src.iban ?? '';
				break;
			case 'qrIban':
				formQrIban = src.qrIban ?? '';
				break;
			case 'journalAccountId':
				formJournalAccountId = src.journalAccountId;
				break;
			case 'isPrimary':
				formIsPrimary = src.isPrimary;
				break;
			default: {
				// Garde d'exhaustivité : un champ ajouté à `BANK_ACCOUNT_CONFLICT_FIELDS` sans son `case` ne compile plus.
				const unhandled: never = field;
				return unhandled;
			}
		}
	}

	/**
	 * Story 73-1a (#984, F-5) — ce que l'écran montre d'une valeur relue : le libellé du compte
	 * pour un identifiant, « oui »/« non » pour « principal », jamais l'identifiant ni `true`.
	 */
	function conflictDisplayValues(src: BankAccountEditSource): Record<BankAccountConflictField, string> {
		const values = bankAccountConflictValues(src);
		const payout = src.payoutBankAccountId;
		const payoutLabel =
			payout === null
				? accountLabel(null)
				: (() => {
						const b = payoutSource.find((x) => x.id === payout);
						return b ? bankAccountName(b) : missingAccountLabel();
					})();
		return {
			...values,
			provider: src.provider === null ? '' : PROVIDER_NAMES[src.provider],
			feeAccountId: accountLabel(src.feeAccountId),
			payoutBankAccountId: payoutLabel,
			journalAccountId: accountLabel(src.journalAccountId),
			isPrimary: src.isPrimary
				? i18nMsg('bank-accounts-conflict-yes', 'oui')
				: i18nMsg('bank-accounts-conflict-no', 'non'),
		};
	}

	function openEditJournal(id: number) {
		mode = { kind: 'edit-journal', id };
	}

	function openArchiveConfirm(id: number) {
		closeError = null;
		mode = { kind: 'archive-confirm', id };
	}

	/** Story 28-4b — ouvre le dialogue de clôture, date préremplie à la date LOCALE du jour. */
	function openCloseConfirm(id: number) {
		closeDate = todayLocal();
		closeError = null;
		mode = { kind: 'close-confirm', id };
	}

	function openReopenConfirm(id: number) {
		reopenError = null;
		mode = { kind: 'reopen-confirm', id };
	}

	function closeForm() {
		mode = { kind: 'none' };
		closeError = null;
		reopenError = null;
		resetForm();
	}

	/**
	 * Story 28-4b (C-28-4-6) — vrai si le solde comptable du compte lié est connu
	 * et non nul : le dialogue de clôture **avertit**, il ne bloque pas (une
	 * écriture de virement ou de frais peut suivre la clôture).
	 */
	function hasNonZeroBalance(ba: BankAccountSummary): boolean {
		return ba.currentBalance !== null && !new Big(ba.currentBalance).eq(0);
	}

	/**
	 * Story 28-4b (AC11, C-28-4-46) — un compte archivé ou clos s'affiche atténué.
	 * L'atténuation porte sur les cellules de DONNÉES, non sur la ligne : `opacity`
	 * ne se défait pas dans un enfant, et l'action « Rouvrir » d'un compte clos doit
	 * rester pleinement lisible.
	 */
	function dimClass(ba: BankAccountSummary): string {
		return ba.archived || ba.closedOn !== null ? 'opacity-50' : '';
	}

	/** Story 28-4b (AC11) — pourquoi « Clore » est désactivé sur le principal (`title` et aide). */
	function primaryCloseHint(): string {
		return i18nMsg(
			'bank-accounts-close-primary-hint',
			"Le compte principal ne se clôt pas : désignez d'abord un autre compte principal.",
		);
	}

	/**
	 * Story 26-2a — la description envoyée : `null` si le champ est vide ou fait
	 * d'espaces. Toujours présente dans les deux payloads : au `PUT`, l'omettre
	 * l'effacerait (C-26-2-19). La normalisation fait foi côté serveur.
	 */
	function descriptionPayload(): string | null {
		return formDescription.trim() === '' ? null : formDescription;
	}

	/** Retourne false (et positionne `formError`) si le QR-IBAN saisi n'en est pas un. */
	function validateQrIbanField(): boolean {
		const qrIban = formQrIban.trim();
		if (qrIban !== '' && !qrIbanHasValidQrIid(qrIban)) {
			formError = i18nMsg(
				'bank-accounts-error-qr-iban-not-qr',
				"Cet IBAN n'est pas un QR-IBAN. Si votre banque ne vous a pas fourni de QR-IBAN dédié aux QR-factures, laissez ce champ vide : votre IBAN normal suffit."
			);
			return false;
		}
		return true;
	}

	async function submitCreate(e: Event) {
		e.preventDefault();
		formError = null;
		if (!isCard && !validateQrIbanField()) return;
		if (!validateCardFields()) return;
		if (!validateProviderFields()) return;
		// Story 34-2 (revue P1, B-1), Story 35-6 — avec un compte lié, la saisie est
		// classée avant tout envoi : « 1.234 » ou « 1,234 » (mille ou un franc ?), une
		// saisie illisible ou négative ne partent pas ; une saisie vide n'envoie aucun solde.
		const opening =
			formJournalAccountId === null || ledgerIsForeign ? null : openingAmountKind(formOpeningAmount);
		if (opening !== null && opening.kind !== 'empty') {
			const refusal = openingAmountRefusal(opening.kind);
			if (refusal !== null) {
				formError = refusal;
				formAmountRefusal = refusal;
				return;
			}
		}
		// L'avis d'une issue inconnue tombe à l'envoi, non sur une saisie refusée avant de partir.
		createUnknown = null;
		submitting = true;
		try {
			// Story 34-11a2 — une carte n'envoie ni IBAN, ni QR-IBAN, ni
			// « principal » ; un compte bancaire garde le payload de la 0.17.5.
			const provider = formProviderPayload();
			const payload: NewBankAccountPayload = isCard
				? {
						accountKind: 'credit_card',
						bankName: formBankName,
						description: descriptionPayload(),
						cardLast4: cardLast4Payload(formCardLast4),
						journalAccountId: formJournalAccountId,
					}
				: provider !== null
					? {
							// Story 38-11d (AC-1) — compte PayPal (Story 40-7d : ou Stripe) : IBAN
							// facultatif, ni QR-IBAN ni principal.
							bankName: formBankName,
							description: descriptionPayload(),
							iban: providerIban(),
							qrIban: null,
							isPrimary: false,
							journalAccountId: formJournalAccountId,
							...provider,
						}
					: {
						bankName: formBankName,
						description: descriptionPayload(),
							iban: formIban,
							qrIban: formQrIban.trim() === '' ? null : formQrIban,
							isPrimary: formIsPrimary,
							journalAccountId: formJournalAccountId,
						};
			// Story 34-2 (#533, AC-7) — sans compte lié, les champs du solde sont
			// masqués et rien n'est envoyé ; un montant vide n'envoie rien non plus. La
			// charge est celle du classement (Story 35-6), que l'aperçu a montrée.
			if (opening?.kind === 'clear') {
				payload.openingBalance = { amount: opening.payload, side: formOpeningSide };
			}
			const created = await createBankAccount(payload);
			const openingEntry = created?.openingEntry ?? null;
			// Passe de textes de la 0.17.6 (#1040) : une carte a ses propres avis.
			// Clés et arguments littéraux à chaque appel, lus par les gardes i18n.
			toast.success(
				isCard
					? openingEntry
						? i18nMsg(
								'bank-accounts-toast-create-card-success-with-opening',
								'Carte de crédit créée, avec l\'écriture d\'ouverture n° { $number } du { $date } : { $amount }.',
								{
									number: String(openingEntry.entryNumber),
									date: formatSwissDate(openingEntry.entryDate),
									amount: formatChfExact(payload.openingBalance?.amount ?? '0'),
								},
							)
						: i18nMsg('bank-accounts-toast-create-card-success', 'Carte de crédit créée.')
					: openingEntry
						? i18nMsg(
								'bank-accounts-toast-create-success-with-opening',
								'Compte bancaire créé, avec l\'écriture d\'ouverture n° { $number } du { $date } : { $amount }.',
								{
									number: String(openingEntry.entryNumber),
									date: formatSwissDate(openingEntry.entryDate),
									amount: formatChfExact(payload.openingBalance?.amount ?? '0'),
								},
							)
						: i18nMsg('bank-accounts-toast-create-success', 'Compte bancaire créé.'),
			);
			await reload();
			closeForm();
		} catch (err) {
			// Story 119-2 (#1359) — la règle large : une panne pendant le `COMMIT` revient en 5xx,
			// et un second envoi doublerait le compte. Relecture silencieuse : la saisie reste.
			if (isSettlementOutcomeUnknown(err)) {
				createUnknown = (await reload({ silent: true })) ? 'reread' : 'not-reread';
			} else {
				formError = errorMessageOf(err);
			}
		} finally {
			submitting = false;
		}
	}

	async function submitUpdateFull(e: Event, id: number) {
		e.preventDefault();
		formError = null;
		if (!isCard && !validateQrIbanField()) return;
		if (!validateCardFields()) return;
		if (!validateProviderFields()) return;
		// Story 73-1a (D1) — l'avis d'un conflit précédent se vide au départ de l'envoi : un refus
		// d'une autre nature ne garde pas un avis périmé, un second conflit le refait.
		editConflict = null;
		submitting = true;
		try {
			// Story 34-11a2 (points hérités E5/B7) — le `PUT` d'une carte n'envoie
			// ni IBAN ni type ; ses quatre chiffres sont toujours présents (`null`
			// pour les effacer).
			const provider = formProviderPayload();
			const payload: UpdateBankAccountPayload = isCard
				? {
						bankName: formBankName,
						description: descriptionPayload(),
						cardLast4: cardLast4Payload(formCardLast4),
						journalAccountId: formJournalAccountId,
						version: formVersion,
					}
				: provider !== null
					? {
							// Story 38-11d (AC-1) — compte PayPal (Story 40-7d : ou Stripe) :
							// paramètres posés ou remplacés.
							bankName: formBankName,
							description: descriptionPayload(),
							iban: providerIban(),
							qrIban: null,
							isPrimary: false,
							journalAccountId: formJournalAccountId,
							version: formVersion,
							...provider,
						}
					: {
							bankName: formBankName,
							description: descriptionPayload(),
							iban: formIban,
							qrIban: formQrIban.trim() === '' ? null : formQrIban,
							isPrimary: formIsPrimary,
							journalAccountId: formJournalAccountId,
							version: formVersion,
							// Décochée sur un compte qui en portait : retirés ; sinon absents (inchangés).
							...(formWasProvider === 'paypal'
								? { paypal: null }
								: formWasProvider === 'wise'
									? { wise: null }
									: formWasProvider === 'stripe'
										? { stripe: null }
										: {}),
						};
			await updateBankAccount(id, payload);
			toast.success(i18nMsg('bank-accounts-toast-update-success', 'Compte bancaire modifié.'));
			await reload();
			closeForm();
		} catch (err) {
			// Story 73-1a (#984) — le déclencheur est le code, jamais le statut : les autres `409`
			// (`PROVIDER_ACCOUNT_IN_USE`, `PROVIDER_CURRENCY_DUPLICATE`) gardent le message du
			// serveur, sans relecture ; `BANK_ACCOUNT_CLOSED` relit (108-5, #1820).
			if (isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				await resolveEditConflict(id);
			} else {
				formError = errorMessageOf(err);
				await refreshAfterVersionConflict(err, true);
			}
		} finally {
			submitting = false;
		}
	}

	/**
	 * Story 73-1a (#984, D1) — après un `409 OPTIMISTIC_LOCK_CONFLICT` à la modification : relit le
	 * compte (`reload({ silent: true })`, la saisie reste à l'écran même si la relecture échoue),
	 * puis juge champ par champ avec la règle de la 34-6 (`companyEditConflict`) et **ne renvoie
	 * rien** : le clic suivant part avec la version fraîche, une fois les valeurs montrées.
	 */
	async function resolveEditConflict(id: number) {
		const reloaded = await reload({ silent: true });
		// Le compte a disparu de la liste relue : `closeOrphanMode` a refermé le formulaire.
		if (mode.kind !== 'edit-full' || mode.id !== id) return;
		if (!reloaded || formBase === null) {
			editConflict = { notice: null, reloadFailed: true };
			return;
		}
		if (isGoneOrStale(id)) {
			// Présent mais archivé ou clos : l'enregistrement serait refusé à chaque clic.
			closeForm();
			staleNotice = true;
			return;
		}
		const fresh = bankAccounts.find((b) => b.id === id);
		if (!fresh) return;
		const storedSource = bankAccountEditSourceOf(fresh);
		const stored = bankAccountConflictValues(storedSource);
		const conflict = companyEditConflict(
			formBase,
			stored,
			bankAccountConflictValues(formSource()),
			BANK_ACCOUNT_CONFLICT_FIELDS,
			BANK_ACCOUNT_CONFLICT_NORMALIZERS,
		);
		if (conflict.kind === 'already-saved') {
			closeForm();
			toast.success(
				i18nMsg('bank-accounts-conflict-already-saved', 'Ces valeurs étaient déjà enregistrées.'),
			);
			return;
		}
		// La copie et la version prennent les valeurs relues ensemble : un second 409 se juge
		// contre elles, et les champs repris ne passent pas pour « touchés ».
		formBase = stored;
		formVersion = fresh.version;
		formWasProvider = storedSource.provider;
		for (const field of conflict.merged) adoptStoredField(field, storedSource);
		editConflict = {
			notice: conflictNotice(conflict, conflictDisplayValues(storedSource)),
			reloadFailed: false,
		};
	}

	async function confirmArchive(id: number) {
		submitting = true;
		closeError = null;
		try {
			const ba = bankAccounts.find((b) => b.id === id);
			if (!ba) return;
			await archiveBankAccount(id, ba.version);
			toast.success(i18nMsg('bank-accounts-toast-archive-success', 'Compte bancaire archivé.'));
			// Mode refermé AVANT le rechargement : le compte archivé quitte la liste, et
			// `closeOrphanMode` ne doit pas annoncer un geste réussi comme un changement.
			closeForm();
			await reload();
		} catch (err) {
			// Story 73-1a (#984, D2) — le message reste dans le dialogue (`archive-error`), non en
			// toast ; la liste est relue sur un conflit de version, un compte « introuvable » ou clos ailleurs.
			closeError = errorMessageOf(err);
			await refreshAfterVersionConflict(err, true);
		} finally {
			submitting = false;
		}
	}

	/**
	 * Story 28-4b (#642, AC11) — clôt le compte. Les refus du serveur (`412`
	 * principal, transactions non rapprochées, lot généré ; `409` version) restent
	 * affichés dans le dialogue, par leur message traduit.
	 */
	async function confirmClose(id: number) {
		const ba = bankAccounts.find((b) => b.id === id);
		if (!ba) return;
		submitting = true;
		closeError = null;
		try {
			await closeBankAccount(id, ba.version, closeDate);
			toast.success(
				includeClosed
					? i18nMsg('bank-accounts-toast-close-success', 'Compte bancaire clos.')
					: i18nMsg(
							'bank-accounts-toast-close-success-hidden',
							'Compte clos. Affichez les comptes clos pour le retrouver.',
						),
			);
			closeForm(); // avant le rechargement, comme l'archivage (`closeOrphanMode`)
			await reload();
		} catch (err) {
			closeError = errorMessageOf(err);
			await refreshAfterVersionConflict(err);
		} finally {
			submitting = false;
		}
	}

	/** Story 28-4b (#642, AC11) — rouvre un compte clos ; il ne redevient pas principal. */
	async function confirmReopen(id: number) {
		const ba = bankAccounts.find((b) => b.id === id);
		if (!ba) return;
		submitting = true;
		reopenError = null;
		try {
			await reopenBankAccount(id, ba.version);
			toast.success(i18nMsg('bank-accounts-toast-reopen-success', 'Compte bancaire rouvert.'));
			closeForm(); // avant le rechargement, comme l'archivage (`closeOrphanMode`)
			await reload();
		} catch (err) {
			reopenError = errorMessageOf(err);
			await refreshAfterVersionConflict(err);
		} finally {
			submitting = false;
		}
	}

	/**
	 * Story 28-4b (revue P1, B-2) — après un `409 OPTIMISTIC_LOCK_CONFLICT`, la liste est
	 * relue : le dialogue reste ouvert avec son message, et le second essai part avec la
	 * version relue au lieu de rejouer la périmée. Si le compte n'est plus dans la liste
	 * relue (clos ailleurs, clos masqués ici), `closeOrphanMode` referme le dialogue avec
	 * un message (passe ciblée P2, M1). Les autres refus ne rechargent rien.
	 *
	 * Story 73-1a (#984, D2) — **deux codes** déclenchent la relecture, jamais un statut :
	 * `OPTIMISTIC_LOCK_CONFLICT` et `BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` (le `404` d'un compte
	 * déjà archivé : réponse perdue, ou geste d'un autre). Story 108-5 (#1820, D1) — un
	 * troisième, `BANK_ACCOUNT_CLOSED`, **seulement avec `closeIfStale`** : à l'archivage, à la
	 * modification et au solde d'ouverture (Story 119-2, #2183), le serveur le rend avant la comparaison de version, donc un compte clos
	 * ailleurs rejouait le même refus à chaque essai ; à la clôture, ce code ne se produit que
	 * sur une version fraîche, la ligne affichée est déjà exacte, et la réouverture ne le rend
	 * jamais (`NotClosed` donne `BANK_ACCOUNT_NOT_CLOSED`). Avec `closeIfStale` (archivage,
	 * modification, solde d'ouverture), un compte relu présent mais archivé ou clos referme aussi l'action sur
	 * l'avis « n'est plus affiché » (`isGoneOrStale`, prédicat partagé avec D1) ; un compte relu
	 * ouvert laisse le dialogue ou le formulaire ouvert avec le message du serveur. La clôture et
	 * la réouverture ne le demandent pas : le compte qu'elles visent est légitimement clos ou
	 * archivé. Tout autre `409` (`PROVIDER_ACCOUNT_IN_USE`…) ou autre `404` (`ACCOUNT_NOT_FOUND`)
	 * ne relit rien.
	 *
	 * Story 119-2 (#1361) — rend `true` si la liste a été relue. *Lier* et *Délier* le demandent,
	 * avec `silent` : une relecture en échec ne remplace pas l'écran, et le formulaire garde le
	 * message du serveur.
	 */
	async function refreshAfterVersionConflict(
		err: unknown,
		closeIfStale = false,
		opts: { silent?: boolean } = {},
	): Promise<boolean> {
		if (
			!isApiError(err) ||
			(err.code !== 'OPTIMISTIC_LOCK_CONFLICT' &&
				err.code !== 'BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND' &&
				!(closeIfStale && err.code === 'BANK_ACCOUNT_CLOSED'))
		) {
			return false;
		}
		const reread = await reload(opts);
		if (closeIfStale && 'id' in mode && isGoneOrStale(mode.id)) {
			closeForm();
			staleNotice = true;
		}
		return reread;
	}

	/**
	 * Une bascule (archivés, clos) recharge la liste sous un indicateur de chargement.
	 * Story 28-4b : elle ne referme RIEN elle-même (passe ciblée P2, L1) — un mode dont le
	 * compte disparaît de la liste relue est refermé par `closeOrphanMode`, à la fin de
	 * `reload()` ; un formulaire de création, ou un mode dont le compte reste visible, est
	 * conservé avec sa saisie.
	 *
	 * Story 96-4 (#1856) — les deux bascules sont inactives (`disabled={submitting}`) pendant un
	 * envoi (création, solde d'ouverture, modification, archivage, clôture, réouverture) et la
	 * relecture qui le suit : une lecture lancée par une bascule ne peut donc supplanter ni celle
	 * d'un envoi, ni celle d'un conflit de version (`resolveEditConflict`). `reloadSeq` reste la
	 * garde du *Retour* et du rechargement (montage, puis `restore`) et ordonne deux bascules
	 * cliquées de suite (l'indicateur `loading` ne les désactive pas).
	 */
	async function toggleAndReload(flip: () => void) {
		flip();
		loading = true;
		// `reload()` abaisse l'indicateur à l'application de la dernière lecture lancée.
		await reload();
	}

	async function handleToggleClosed() {
		await toggleAndReload(() => (includeClosed = !includeClosed));
	}

	function handleJournalUpdated(updated: BankAccountSummary) {
		bankAccounts = bankAccounts.map((ba) => (ba.id === updated.id ? updated : ba));
		closeForm();
	}

	async function handleToggleArchived() {
		// F18 Pass 1 code review : indicateur de chargement pendant le reload
		// pour feedback UX cohérent avec onMount.
		await toggleAndReload(() => (includeArchived = !includeArchived));
	}
</script>

<svelte:head>
	<title>{i18nMsg('bank-accounts-labels-page-title', 'Comptes bancaires')} - Kesh</title>
</svelte:head>

<!-- Story 34-2 (#533, AC-7) — les champs du solde d'ouverture, communs au formulaire
     de création et au dialogue de ligne : montant, sens, l'aide qui dit la date et la
     contrepartie, et la conséquence sur l'écran Soldes de départ, avant le geste. -->
{#snippet openingFields(prefix: string)}
	<label for="{prefix}-opening-amount" class="block text-sm font-medium text-text mb-1">
		{prefix === 'form'
			? i18nMsg('bank-accounts-opening-label-amount', "Solde d'ouverture (optionnel)")
			: i18nMsg('bank-accounts-opening-label-amount-row', 'Montant du solde')}
	</label>
	<div class="flex items-center gap-2">
		<Input
			id="{prefix}-opening-amount"
			bind:value={formOpeningAmount}
			oninput={clearOpeningRefusals}
			inputmode="decimal"
			placeholder="0.00"
			data-testid="{prefix}-opening-amount"
		/>
		<label for="{prefix}-opening-side" class="sr-only">
			{i18nMsg('bank-accounts-opening-label-side', 'Sens du solde')}
		</label>
		<select
			id="{prefix}-opening-side"
			bind:value={formOpeningSide}
			onchange={clearOpeningRefusals}
			class="rounded border border-border px-3 py-2 text-sm"
			data-testid="{prefix}-opening-side"
		>
			<option value="debit">{i18nMsg('bank-accounts-opening-side-debit', 'Avoir')}</option>
			<option value="credit">
				<!-- Passe de textes de la 0.17.6 (#1040) : « découvert » n'a pas de sens pour une carte. -->
				{openingForCard
					? i18nMsg('bank-accounts-opening-side-credit-card', 'Dette (solde dû)')
					: i18nMsg('bank-accounts-opening-side-credit', 'Dette (découvert)')}
			</option>
		</select>
	</div>
	{#if openingAmountPreview(formOpeningAmount) !== null}
		<!-- Revue P1 (B-1) — le montant tel qu'il sera écrit, avant le geste. Passe de textes
		     de la 0.17.6 (#1027) : un montant nul n'écrit rien, et l'aperçu le dit. -->
		<p class="mt-1 text-sm font-medium text-text" data-testid="{prefix}-opening-preview">
			{#if openingZero && prefix === 'row'}
				<!-- Story 71-4 (#1048) : la route dédiée du dialogue de ligne refuse un solde nul. -->
				{openingZeroRowMessage()}
			{:else if openingZero}
				{i18nMsg(
					'bank-accounts-opening-preview-zero',
					"Montant nul : aucune écriture d'ouverture ne sera passée.",
				)}
			{:else}
				{i18nMsg('bank-accounts-opening-preview', 'Montant qui sera écrit : { $amount }', {
					amount: openingAmountPreview(formOpeningAmount) ?? '',
				})}
			{/if}
		</p>
	{/if}
	<p class="mt-1 text-xs text-text-muted" data-testid="{prefix}-opening-help">
		{i18nMsg(
			'bank-accounts-opening-help',
			"L'écriture est datée du premier jour du premier exercice s'il est ouvert et hors période verrouillée, sinon d'aujourd'hui : saisissez le solde du relevé à cette date. Sa contrepartie va au compte Bénéfice/perte reporté. Elle est refusée si le compte lié a déjà des mouvements.",
		)}
	</p>
	<p class="mt-1 rounded border border-warning bg-warning-soft p-2 text-xs text-text" role="note" data-testid="{prefix}-opening-consequence">
		{i18nMsg(
			'bank-accounts-opening-consequence',
			"Si l'ouverture générale de Soldes de départ est encore proposée, ce solde la retire : les soldes de départ des autres comptes se saisiront un à un, mode Compléter. Pour saisir toute votre ouverture d'un coup, passez d'abord par Soldes de départ.",
		)}
	</p>
{/snippet}

{#snippet conflictLine(field: BankAccountConflictField)}
	<!-- Story 73-1a (#984, D1) — la ligne « Enregistré entre-temps » ou « Repris de l'enregistrement
	     entre-temps » sous un champ du formulaire de modification ; rien hors d'un conflit. -->
	<CompanyConflictNotice notice={editConflict?.notice ?? null} testid="edit-conflict" {field} />
{/snippet}

{#snippet providerCheckbox(prefix: string, provider: ConfigurableProvider, primaryLocked: boolean)}
	<!-- Story 40-7d (AC-1) — la case d'un prestataire (« Compte PayPal », « Compte Wise »,
	     « Compte Stripe ») ; cocher l'une décoche les autres. -->
	<div class="flex items-center gap-2">
		<input
			id="{prefix}-is-{provider}"
			type="checkbox"
			checked={formProvider === provider}
			disabled={primaryLocked}
			onchange={(e) => setFormProvider(provider, (e.currentTarget as HTMLInputElement).checked)}
			data-testid="{prefix}-is-{provider}"
		/>
		<label for="{prefix}-is-{provider}" class="block text-sm font-medium text-text">
			{provider === 'stripe'
				? i18nMsg('bank-accounts-labels-is-stripe', 'Compte Stripe')
				: provider === 'wise'
					? i18nMsg('bank-accounts-labels-is-wise', 'Compte Wise')
					: i18nMsg('bank-accounts-labels-is-paypal', 'Compte PayPal')}
		</label>
	</div>
{/snippet}

{#snippet paypalFields(prefix: string, primaryLocked: boolean)}
	<!-- Story 38-11d (AC-1) — les cases des prestataires et leurs champs, communs aux
	     formulaires de création et de modification ; Story 40-7d (AC-1) — la case
	     « Compte Stripe » et son compte de versement. -->
	<div class="col-span-2">
		<div class="flex flex-wrap items-center gap-6">
			{@render providerCheckbox(prefix, 'paypal', primaryLocked)}
			{@render providerCheckbox(prefix, 'wise', primaryLocked)}
			{@render providerCheckbox(prefix, 'stripe', primaryLocked)}
		</div>
		{@render conflictLine('provider')}
		{#if primaryLocked}
			<p class="mt-1 text-xs text-text-muted" data-testid="{prefix}-is-paypal-locked">
				{i18nMsg(
					'bank-accounts-help-provider-primary',
					"Le compte principal ne peut pas être un compte PayPal, Wise ni Stripe : désignez d'abord un autre compte principal.",
				)}
			</p>
		{:else if formProvider === 'stripe'}
			<p class="mt-1 text-xs text-text-muted" data-testid="{prefix}-is-stripe-help">
				{i18nMsg(
					'bank-accounts-help-stripe',
					'Un compte bancaire par compte Stripe et par devise : son rapport Stripe s’importe et se rapproche par la page Stripe, non par l’import bancaire.',
				)}
			</p>
		{:else if formProvider === 'wise'}
			<p class="mt-1 text-xs text-text-muted" data-testid="{prefix}-is-wise-help">
				{i18nMsg(
					'bank-accounts-help-wise',
					'Un compte bancaire par compte Wise et par devise (un par solde) : ses relevés s’importent par la page Wise, non par l’import bancaire.',
				)}
			</p>
		{:else}
			<p class="mt-1 text-xs text-text-muted" data-testid="{prefix}-is-paypal-help">
				{i18nMsg(
					'bank-accounts-help-paypal',
					'Un compte bancaire par compte PayPal et par devise : son relevé PayPal s’importe et se rapproche par la page PayPal, non par l’import bancaire.',
				)}
			</p>
		{/if}
	</div>
	{#if isProviderForm && formProvider !== null}
		<div>
			<label for="{prefix}-{formProvider}-account" class="block text-sm font-medium text-text mb-1">
				{formProvider === 'stripe'
					? i18nMsg('bank-accounts-labels-stripe-account', 'Compte Stripe')
					: formProvider === 'wise'
						? i18nMsg('bank-accounts-labels-wise-account', 'Compte Wise')
						: i18nMsg('bank-accounts-labels-paypal-account', 'Compte PayPal')}
			</label>
			<!-- Story 119-2 (#1816) — pas de `maxlength` : il coupait en silence un libellé collé trop
			     long ; `validateProviderFields` le refuse avec un message. -->
			<Input
				id="{prefix}-{formProvider}-account"
				bind:value={formProviderAccount}
				list="{prefix}-{formProvider}-labels"
				placeholder={formProvider === 'stripe' ? 'Stripe boutique' : formProvider === 'wise' ? 'Wise Pro' : 'PayPal www'}
				data-testid="{prefix}-{formProvider}-account"
			/>
			{@render conflictLine('providerAccount')}
			<datalist id="{prefix}-{formProvider}-labels" data-testid="{prefix}-{formProvider}-labels">
				{#each providerLabels as label (label)}
					<option value={label}></option>
				{/each}
			</datalist>
			<p class="mt-1 text-xs text-text-muted">
				{formProvider === 'stripe'
					? i18nMsg(
							'bank-accounts-help-stripe-account',
							'Le même libellé pour les comptes de chaque devise d’un même compte Stripe.',
						)
					: formProvider === 'wise'
						? i18nMsg(
								'bank-accounts-help-wise-account',
								'Le même libellé pour les comptes de chaque devise (chaque solde) d’un même compte Wise.',
							)
						: i18nMsg(
							'bank-accounts-help-paypal-account',
							'Le même libellé pour les comptes de chaque devise d’un même compte PayPal.',
						)}
			</p>
		</div>
		<div>
			<label for="{prefix}-fee-account" class="block text-sm font-medium text-text mb-1">
				{i18nMsg('bank-accounts-labels-fee-account', 'Compte de frais')}
			</label>
			<select
				id="{prefix}-fee-account"
				bind:value={formFeeAccountId}
				class="w-full rounded border border-border px-3 py-2 text-sm"
				data-testid="{prefix}-fee-account"
			>
				<option value={null}>{i18nMsg('bank-accounts-labels-not-configured', 'Non configuré')}</option>
				{#each withCurrentAccount(feeCandidates, formFeeAccountId, accounts) as acc (acc.id)}
					<option value={acc.id}>{acc.number} — {acc.name}</option>
				{/each}
			</select>
			{@render conflictLine('feeAccountId')}
			<p class="mt-1 text-xs text-text-muted">
				{i18nMsg(
					'bank-accounts-help-fee-account',
					'Compte de charge, en CHF ou dans la devise du compte du plan. Sans compte de frais, les frais vont « à examiner ».',
				)}
			</p>
		</div>
		{#if isStripeForm}
			<div>
				<label for="{prefix}-payout-account" class="block text-sm font-medium text-text mb-1">
					{i18nMsg('bank-accounts-labels-payout-account', 'Compte bancaire de versement')}
				</label>
				<select
					id="{prefix}-payout-account"
					bind:value={formPayoutBankAccountId}
					class="w-full rounded border border-border px-3 py-2 text-sm"
					data-testid="{prefix}-payout-account"
				>
					<option value={null}>{i18nMsg('bank-accounts-labels-not-configured', 'Non configuré')}</option>
					{#if payoutMissing}
						<!-- Story 40-9 (revue P4 de la 40-7d, L1) — destination réglée absente des comptes
						     lus (par exemple lecture des comptes archivés et clos en échec, ou identifiant d'une autre société) : nommée, gardée telle quelle. -->
						<option value={formPayoutBankAccountId} data-testid="{prefix}-payout-missing"
							>{i18nMsg('bank-accounts-labels-payout-missing', 'Destination actuelle (introuvable)')}</option
						>
					{/if}
					{#each payoutCandidates as b (b.id)}
						<option value={b.id}
							>{bankAccountName(b)}{#if b.archived}
								({i18nMsg('bank-accounts-labels-archived-badge', 'Archivé')}){:else if b.closedOn !== null}
								({i18nMsg('bank-accounts-labels-closed-badge', 'Clos le { $date }', {
									date: formatSwissDate(b.closedOn),
								})}){/if}</option
						>
					{/each}
				</select>
				{@render conflictLine('payoutBankAccountId')}
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'bank-accounts-help-payout-account',
						'Le compte bancaire où Stripe verse, dans la devise du compte du plan (une banque ou Wise, jamais un compte Stripe ni PayPal). Sans compte de versement, les versements vont « à examiner ».',
					)}
				</p>
			</div>
		{/if}
	{/if}
{/snippet}

<div class="flex items-center justify-between">
	<div>
		<h1 class="text-2xl font-semibold text-text" data-testid="bank-accounts-page-title">
			{i18nMsg('bank-accounts-labels-page-title', 'Comptes bancaires')}
		</h1>
		<p class="mt-2 text-sm text-text-muted">
			{i18nMsg(
				'bank-accounts-labels-page-subtitle',
				'Lier chaque compte bancaire à un compte du plan comptable (classe 1 typique : 1010 Poste, 1020 Banque).',
			)}
		</p>
	</div>
	<div class="flex items-center gap-3">
		<Button
			variant="ghost"
			onclick={handleToggleArchived}
			disabled={submitting}
			data-testid="toggle-archived"
		>
			{includeArchived
				? i18nMsg('bank-accounts-actions-hide-archived', 'Masquer les archivés')
				: i18nMsg('bank-accounts-actions-show-archived', 'Afficher les archivés')}
		</Button>
		<Button
			variant="ghost"
			onclick={handleToggleClosed}
			disabled={submitting}
			data-testid="toggle-closed"
		>
			{includeClosed
				? i18nMsg('bank-accounts-actions-hide-closed', 'Masquer les comptes clos')
				: i18nMsg('bank-accounts-actions-show-closed', 'Afficher les comptes clos')}
		</Button>
		{#if canWrite}
			<Button onclick={openCreate} data-testid="create-bank-account-button" disabled={mode.kind === 'create'}>
				{i18nMsg('bank-accounts-actions-create', 'Nouveau compte bancaire')}
			</Button>
		{/if}
	</div>
</div>

<div class="mt-6">
	{#if loading}
		<p class="text-text-muted">
			{i18nMsg('bank-accounts-labels-loading', 'Chargement…')}
		</p>
	{:else if loadError}
		<p class="text-red-600" role="alert" data-testid="load-error">{loadError}</p>
	{:else}
		{#if staleNotice}
			<!-- Story 28-4b (passe ciblée P2, M1) — un mode a été refermé par `closeOrphanMode`. -->
			<p class="mb-4 rounded border border-warning bg-warning-soft p-2 text-sm text-text" role="status" data-testid="bank-accounts-stale-notice">
				{i18nMsg(
					'bank-accounts-notice-stale',
					"Le compte visé n'est plus affiché : il a été modifié entre-temps, ou il est désormais masqué. L'action en cours a été refermée.",
				)}
			</p>
		{/if}
		<!-- Formulaire création inline -->
		{#if mode.kind === 'create'}
			<form
				onsubmit={submitCreate}
				class="mb-6 rounded border border-border bg-surface-alt p-4"
				data-testid="create-bank-account-form"
			>
				<h2 class="mb-3 text-base font-semibold" data-testid="create-bank-account-title">
					<!-- Passe de textes de la 0.17.6 (#1037) : le titre suit le type choisi. -->
					{isCard
						? i18nMsg('bank-accounts-form-title-create-card', 'Nouvelle carte de crédit')
						: i18nMsg('bank-accounts-actions-create', 'Nouveau compte bancaire')}
				</h2>
				<!-- Story 34-11a2 (#972) — le type se choisit à la création, et seulement là. -->
				<fieldset class="mb-3" data-testid="form-kind">
					<legend class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-kind', 'Type de compte')}</legend>
					<div class="flex gap-4 text-sm">
						<label class="flex items-center gap-1">
							<input type="radio" name="form-kind" value="bank" checked={formKind === 'bank'} onchange={() => setFormKind('bank')} data-testid="form-kind-bank" />
							{i18nMsg('bank-accounts-kind-bank', 'Compte bancaire')}
						</label>
						<label class="flex items-center gap-1">
							<input type="radio" name="form-kind" value="credit_card" checked={formKind === 'credit_card'} onchange={() => setFormKind('credit_card')} data-testid="form-kind-credit-card" />
							{i18nMsg('bank-accounts-kind-credit-card', 'Carte de crédit')}
						</label>
					</div>
				</fieldset>
				<div class="grid grid-cols-2 gap-3">
					<div>
						<label for="form-bank-name" class="block text-sm font-medium text-text mb-1">{isCard ? i18nMsg('bank-accounts-labels-card-issuer', 'Émetteur de la carte') : i18nMsg('bank-accounts-labels-bank-name', 'Banque')}</label>
						<Input id="form-bank-name" bind:value={formBankName} required data-testid="form-bank-name" />
					</div>
					<div>
						<label for="form-description" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-description', 'Description (optionnelle)')}</label>
						<Input id="form-description" bind:value={formDescription} maxlength={BANK_ACCOUNT_DESCRIPTION_MAX} data-testid="form-description" />
						<p class="mt-1 text-xs text-text-muted" data-testid="form-description-help">{i18nMsg('bank-accounts-help-description', 'Par exemple « Personnel » ou « Épargne » : pour distinguer deux comptes de la même banque. 60 caractères au plus.')}</p>
					</div>
					{#if isCard}
						<div>
							<label for="form-card-last4" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-card-last4', 'Quatre derniers chiffres (facultatif)')}</label>
							<!-- Revue P1 (E5) : pas de `maxlength` — un numéro complet collé ici serait
							     tronqué à ses quatre PREMIERS chiffres sans refus ; il est refusé à l'envoi. -->
							<Input id="form-card-last4" bind:value={formCardLast4} inputmode="numeric" autocomplete="off" placeholder="1234" data-testid="form-card-last4" />
							<p class="mt-1 text-xs text-text-muted" data-testid="form-card-last4-help">{i18nMsg('bank-accounts-help-card-last4', 'Kesh ne garde jamais le numéro complet de la carte : seulement ses quatre derniers chiffres, pour la reconnaître.')}</p>
						</div>
					{:else}
						{@render paypalFields('form', false)}
						<div>
							<label for="form-iban" class="block text-sm font-medium text-text mb-1">{isProviderForm ? i18nMsg('bank-accounts-labels-iban-optional', 'IBAN (facultatif)') : i18nMsg('bank-accounts-labels-iban', 'IBAN')}</label>
							<Input id="form-iban" bind:value={formIban} required={!isProviderForm} placeholder="CH..." data-testid="form-iban" />
						</div>
						{#if !isProviderForm}
						<div>
							<label for="form-qr-iban" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-qr-iban', 'QR-IBAN (optionnel)')}</label>
							<Input id="form-qr-iban" bind:value={formQrIban} placeholder="CH..." data-testid="form-qr-iban" />
							<p class="mt-1 text-xs text-text-muted" data-testid="form-qr-iban-help">{i18nMsg('bank-accounts-help-qr-iban', 'À remplir uniquement si votre banque vous a fourni un QR-IBAN dédié aux QR-factures (numéro spécial avec un identifiant 30000–31999). Sinon, laissez ce champ vide : votre IBAN normal suffit pour générer des QR-factures.')}</p>
						</div>
						{/if}
					{/if}
					<div>
						<label for="form-journal-account" class="block text-sm font-medium text-text mb-1">{isCard ? i18nMsg('bank-accounts-labels-card-ledger', 'Compte de dette lié') : i18nMsg('bank-accounts-labels-journal-account-id', 'Compte comptable lié')}</label>
						<select
							id="form-journal-account"
							bind:value={formJournalAccountId}
							class="w-full rounded border border-border px-3 py-2 text-sm"
							data-testid="form-journal-account"
						>
							<option value={null}>{i18nMsg('bank-accounts-labels-not-configured', 'Non configuré')}</option>
							{#each withCurrentAccount(linkableAccounts, formJournalAccountId, accounts) as acc}
								<option value={acc.id}>{acc.number} — {acc.name}</option>
							{/each}
						</select>
						<p class="mt-1 text-xs text-text-muted" data-testid="form-journal-account-help">
							{#if isCard}
								{i18nMsg(
									'bank-accounts-help-card-ledger',
									'Obligatoire : un compte de passif, la dette de la carte (par exemple un sous-compte de 2100 Dettes bancaires à court terme).',
								)}
							{:else if isStripeForm}
								{i18nMsg(
									'bank-accounts-help-stripe-ledger',
									'Obligatoire : le compte du plan du solde Stripe, dans sa devise (un compte en devise exige le multi-devises).',
								)}
							{:else if isProviderForm && formProvider === 'wise'}
								{i18nMsg(
									'bank-accounts-help-wise-ledger',
									'Obligatoire : le compte du plan du solde Wise, dans sa devise (un compte en devise exige le multi-devises).',
								)}
							{:else if isProviderForm}
								{i18nMsg(
									'bank-accounts-help-paypal-ledger',
									'Obligatoire : le compte du plan du solde PayPal, dans sa devise (un compte en devise exige le multi-devises).',
								)}
							{:else}
								{i18nMsg(
									'bank-accounts-tooltip-journal-account',
									'Lie ce compte bancaire à un compte du plan comptable (typiquement 1010 Poste, 1020 Banque). Permet à la réconciliation de proposer les écritures vers le bon compte, et l\'affichage du solde sur la page d\'accueil. Note multi-comptes : si plusieurs comptes courants distincts, lier au sous-compte spécifique (1020.001 Compte courant CHF), pas au parent 1020.',
								)}
							{/if}
						</p>
					</div>
					{#if formJournalAccountId !== null && !ledgerIsForeign}
						<!-- Story 34-2 (#533, AC-7) — le solde d'ouverture, actif dès qu'un compte
						     du plan est lié ; masqué (et non envoyé) sans compte lié. -->
						<div data-testid="form-opening-balance">
							{@render openingFields('form')}
						</div>
					{/if}
					{#if !isCard && !isProviderForm}
						<div class="col-span-2 flex items-center gap-2">
							<input
								id="form-is-primary"
								type="checkbox"
								bind:checked={formIsPrimary}
								data-testid="form-is-primary"
							/>
							<label for="form-is-primary" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-is-primary', 'Compte principal')}</label>
						</div>
					{/if}
				</div>
				{#if formError}
					<p class="mt-3 text-sm text-red-600" role="alert" data-testid="form-error">{formError}</p>
				{/if}
				{#if createUnknown}
					<p
						class="mt-3 rounded border border-warning bg-warning-soft p-2 text-sm text-text"
						role="alert"
						data-testid="form-create-unknown"
					>
						{createUnknown === 'reread'
							? i18nMsg(
									'bank-accounts-create-unknown-outcome',
									"La réponse du serveur n'est pas parvenue : le compte a peut-être été créé. Vérifiez la liste ci-dessous avant de recommencer.",
								)
							: i18nMsg(
									'bank-accounts-create-unknown-reread-failed',
									"La réponse du serveur n'est pas parvenue : le compte a peut-être été créé. Rechargez la page pour vérifier avant de recommencer.",
								)}
					</p>
				{/if}
				<div class="mt-4 flex gap-2">
					<Button type="submit" disabled={submitting} data-testid="form-submit">
						{i18nMsg('bank-accounts-actions-submit-create', 'Créer')}
					</Button>
					<Button type="button" variant="ghost" onclick={closeForm} disabled={submitting} data-testid="form-cancel">
						{i18nMsg('bank-accounts-actions-cancel', 'Annuler')}
					</Button>
				</div>
			</form>
		{/if}

		<!-- Liste -->
		{#if bankAccounts.length === 0}
			<!-- Story 28-4b (revue P1, A-L6) — une bascule au moins masque des comptes : le
			     message dit où les trouver (une société dont les seuls comptes restants sont
			     clos voyait « Aucun compte bancaire configuré » sur l'écran de gestion). -->
			<p class="text-text-muted" data-testid="bank-accounts-empty">
				<!-- Passe ciblée P2 (L2) : le message ne nomme que ce qui reste masqué. -->
				{#if includeClosed && includeArchived}
					{i18nMsg('bank-accounts-labels-empty', 'Aucun compte bancaire configuré.')}
				{:else if includeClosed}
					{i18nMsg(
						'bank-accounts-labels-empty-hidden-archived',
						'Aucun compte bancaire à afficher. Les comptes archivés éventuels sont masqués : affichez-les par « Afficher les archivés ».',
					)}
				{:else if includeArchived}
					{i18nMsg(
						'bank-accounts-labels-empty-hidden-closed',
						'Aucun compte bancaire à afficher. Les comptes clos éventuels sont masqués : affichez-les par « Afficher les comptes clos ».',
					)}
				{:else}
					{i18nMsg(
						'bank-accounts-labels-empty-hidden',
						'Aucun compte bancaire ouvert. Les comptes clos ou archivés éventuels sont masqués : affichez-les par les boutons ci-dessus.',
					)}
				{/if}
			</p>
		{:else}
			<table class="w-full text-sm" data-testid="bank-accounts-list">
				<thead>
					<tr class="border-b border-border text-left">
						<th class="py-2 pr-4 font-semibold">{i18nMsg('bank-accounts-labels-bank-name', 'Banque')}</th>
						<th class="py-2 pr-4 font-semibold">{i18nMsg('bank-accounts-labels-iban', 'IBAN')}</th>
						<th class="py-2 pr-4 font-semibold text-right">{i18nMsg('bank-accounts-labels-balance', 'Solde comptable')}</th>
						<th class="py-2 pr-4 font-semibold">{i18nMsg('bank-accounts-labels-journal-account-id', 'Compte comptable lié')}</th>
						{#if canWrite}
							<th class="py-2"></th>
						{/if}
					</tr>
				</thead>
				<tbody>
					{#each bankAccounts as ba (ba.id)}
						<tr class="border-b border-border" data-testid="bank-account-row-{ba.id}">
							<td class="py-2 pr-4 {dimClass(ba)}">
								<span data-testid="bank-account-name-{ba.id}">{bankAccountName(ba)}</span>
								{#if providerSummaryLine(ba, accounts) !== null}
									<!-- Story 38-11d (AC-1) — « PayPal · <compte> · <devise> » ; Story 40-7d, « Stripe · … ». -->
									<span class="block text-xs text-text-muted" data-testid="bank-account-{ba.provider}-{ba.id}">{providerSummaryLine(ba, accounts)}</span>
								{/if}
								{#if ba.isPrimary}
									<span class="ml-2 rounded bg-primary-light/20 px-1.5 py-0.5 text-xs text-primary" data-testid="primary-badge-{ba.id}">
										{i18nMsg('bank-accounts-labels-primary-badge', 'Principal')}
									</span>
								{/if}
								{#if ba.archived}
									<span class="ml-2 rounded bg-gray-200 px-1.5 py-0.5 text-xs text-gray-700" data-testid="archived-badge-{ba.id}">
										{i18nMsg('bank-accounts-labels-archived-badge', 'Archivé')}
									</span>
								{/if}
								{#if ba.closedOn !== null}
									<span class="ml-2 rounded bg-gray-200 px-1.5 py-0.5 text-xs text-gray-700" data-testid="closed-badge-{ba.id}">
										{i18nMsg('bank-accounts-labels-closed-badge', 'Clos le { $date }', {
											date: formatSwissDate(ba.closedOn),
										})}
									</span>
								{/if}
							</td>
							<!-- Story 34-11a1 (#972) — IBAN, « •••• 1234 » d'une carte, ou vide. -->
							<td class="py-2 pr-4 font-mono text-xs {dimClass(ba)}" title={bankAccountFullId(ba) ?? ''} data-testid="iban-cell-{ba.id}">{bankAccountFullId(ba) ?? ''}</td>
							<td class="py-2 pr-4 text-right font-mono {dimClass(ba)}" data-testid="balance-cell-{ba.id}">
								{formatBalance(ba.currentBalance)}
							</td>
							<td class="py-2 pr-4 {dimClass(ba)}" data-testid="journal-account-cell-{ba.id}">
								<!-- Story 56-3 (AC-3, B1) — le compte lié ouvre son grand livre, exercice en cours ;
								     un compte absent de la liste (archivé) aussi (D3), sous le libellé « (compte introuvable) » de la 73-1a ; « Non configuré » reste du texte. La cellule
								     porte l'atténuation : le lien garde sa classe par défaut. -->
								{#if ba.journalAccountId !== null}
									<AccountLink
										accountId={ba.journalAccountId}
										label={accountLabel(ba.journalAccountId)}
										at={{ today: true }}
										testId="journal-account-link-{ba.id}"
									/>
								{:else}
									{accountLabel(ba.journalAccountId)}
								{/if}
							</td>
							{#if canWrite}
							<td class="py-2 whitespace-nowrap">
								{#if !ba.archived && mode.kind === 'none' && ba.closedOn !== null}
									<!-- Story 28-4b — un compte clos n'offre qu'une action : le rouvrir. -->
									<button
										type="button"
										class="rounded border border-border px-2 py-1 text-xs"
										onclick={() => openReopenConfirm(ba.id)}
										data-testid="reopen-{ba.id}"
									>
										{i18nMsg('bank-accounts-actions-reopen', 'Rouvrir')}
									</button>
								{:else if !ba.archived && mode.kind === 'none'}
									{#if !isProvider(ba)}
										<!-- Story 38-11d (AC-1) — pas de « Lier » sur un compte de prestataire (PayPal ;
										     Stripe, 40-7d) : le serveur refuse tout `PATCH` d'un tel compte ; son compte du
										     plan se change par « Modifier ». -->
										<button
											type="button"
											class="mr-1 rounded border border-border px-2 py-1 text-xs"
											onclick={() => openEditJournal(ba.id)}
											data-testid="link-button-{ba.id}"
										>
											{i18nMsg('bank-accounts-actions-link-account', 'Lier')}
										</button>
									{/if}
									<button
										type="button"
										class="rounded border border-border px-2 py-1 text-xs"
										onclick={() => openEditFull(ba)}
										data-testid="edit-button-{ba.id}"
									>
										{i18nMsg('bank-accounts-actions-edit', 'Modifier')}
									</button>
									{#if ba.journalAccountId !== null && ba.lastTransactionDate === null && !isForeignLedger(ba.journalAccountId)}
										<!-- Story 34-2 (#533, AC-7) — compte ouvert, lié, et dont le compte du
										     plan n'a encore aucune ligne (revue P1, E-5 : `lastTransactionDate`
										     est la date de sa dernière ligne). Le serveur reste l'autorité. -->
										<button
											type="button"
											class="ml-1 rounded border border-border px-2 py-1 text-xs"
											onclick={() => openOpeningBalance(ba)}
											data-testid="opening-balance-button-{ba.id}"
										>
											{i18nMsg('bank-accounts-actions-opening-balance', "Saisir le solde d'ouverture")}
										</button>
									{/if}
									<button
										type="button"
										class="ml-1 rounded border border-border px-2 py-1 text-xs text-red-600"
										onclick={() => openArchiveConfirm(ba.id)}
										data-testid="archive-button-{ba.id}"
									>
										{i18nMsg('bank-accounts-actions-archive', 'Archiver')}
									</button>
									<!-- Story 28-4b — « Clore » ouvre un dialogue ; désactivé sur le
									     principal (le serveur le refuse de toute façon, 412). -->
									<button
										type="button"
										class="ml-1 rounded border border-border px-2 py-1 text-xs disabled:cursor-not-allowed disabled:opacity-50"
										onclick={() => openCloseConfirm(ba.id)}
										disabled={ba.isPrimary}
										title={ba.isPrimary ? primaryCloseHint() : undefined}
										data-testid="close-{ba.id}"
									>
										{i18nMsg('bank-accounts-actions-close', 'Clore')}
									</button>
									{#if ba.isPrimary}
										<p class="mt-1 text-xs text-text-muted whitespace-normal" data-testid="close-primary-hint-{ba.id}">
											{primaryCloseHint()}
										</p>
									{/if}
								{/if}
							</td>
							{/if}
						</tr>
						<!-- Form journal_account_id inline (legacy 8-5a-zero) -->
						{#if mode.kind === 'edit-journal' && mode.id === ba.id}
							<tr>
								<td colspan="5" class="py-3">
									<BankAccountJournalLinkForm
										bankAccount={ba}
										accounts={accounts}
										{claimAccountIds}
										onSuccess={handleJournalUpdated}
										onCancel={closeForm}
										onConflict={(err) => refreshAfterVersionConflict(err, true, { silent: true })}
									/>
								</td>
							</tr>
						{/if}
						<!-- Form édition complète inline -->
						{#if mode.kind === 'edit-full' && mode.id === ba.id}
							<tr>
								<td colspan="5" class="py-3">
									<form
										onsubmit={(e) => submitUpdateFull(e, ba.id)}
										class="rounded border border-border bg-surface-alt p-4"
										data-testid="edit-bank-account-form"
									>
										<h2 class="mb-3 text-base font-semibold">
											{i18nMsg('bank-accounts-actions-edit', 'Modifier')}
										</h2>
										<!-- Story 34-11a2 (#972) — le type est affiché, non modifiable. -->
										<p class="mb-3 text-sm" data-testid="edit-kind">
											<span class="font-medium">{i18nMsg('bank-accounts-labels-kind-colon', 'Type de compte :')}</span>
											{kindLabel(formKind)}
											<span class="ml-2 text-xs text-text-muted">{i18nMsg('bank-accounts-help-kind-fixed', "Le type d'un compte ne se change pas après sa création.")}</span>
										</p>
										<div class="grid grid-cols-2 gap-3">
											<div>
												<label for="edit-bank-name" class="block text-sm font-medium text-text mb-1">{isCard ? i18nMsg('bank-accounts-labels-card-issuer', 'Émetteur de la carte') : i18nMsg('bank-accounts-labels-bank-name', 'Banque')}</label>
												<Input id="edit-bank-name" bind:value={formBankName} required data-testid="edit-bank-name" />
												{@render conflictLine('bankName')}
											</div>
											<div>
												<label for="edit-description" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-description', 'Description (optionnelle)')}</label>
												<Input id="edit-description" bind:value={formDescription} maxlength={BANK_ACCOUNT_DESCRIPTION_MAX} data-testid="edit-description" />
												{@render conflictLine('description')}
												<p class="mt-1 text-xs text-text-muted" data-testid="edit-description-help">{i18nMsg('bank-accounts-help-description', 'Par exemple « Personnel » ou « Épargne » : pour distinguer deux comptes de la même banque. 60 caractères au plus.')}</p>
											</div>
											{#if isCard}
												<div>
													<label for="edit-card-last4" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-card-last4', 'Quatre derniers chiffres (facultatif)')}</label>
													<Input id="edit-card-last4" bind:value={formCardLast4} inputmode="numeric" autocomplete="off" data-testid="edit-card-last4" />
													{@render conflictLine('cardLast4')}
													<p class="mt-1 text-xs text-text-muted" data-testid="edit-card-last4-help">{i18nMsg('bank-accounts-help-card-last4', 'Kesh ne garde jamais le numéro complet de la carte : seulement ses quatre derniers chiffres, pour la reconnaître.')}</p>
												</div>
											{:else}
												{@render paypalFields('edit', ba.isPrimary)}
												<div>
													<label for="edit-iban" class="block text-sm font-medium text-text mb-1">{isProviderForm ? i18nMsg('bank-accounts-labels-iban-optional', 'IBAN (facultatif)') : i18nMsg('bank-accounts-labels-iban', 'IBAN')}</label>
													<Input id="edit-iban" bind:value={formIban} required={!isProviderForm} data-testid="edit-iban" />
													{@render conflictLine('iban')}
												</div>
												{#if !isProviderForm}
												<div>
													<label for="edit-qr-iban" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-qr-iban', 'QR-IBAN (optionnel)')}</label>
													<Input id="edit-qr-iban" bind:value={formQrIban} data-testid="edit-qr-iban" />
													{@render conflictLine('qrIban')}
													<p class="mt-1 text-xs text-text-muted" data-testid="edit-qr-iban-help">{i18nMsg('bank-accounts-help-qr-iban', 'À remplir uniquement si votre banque vous a fourni un QR-IBAN dédié aux QR-factures (numéro spécial avec un identifiant 30000–31999). Sinon, laissez ce champ vide : votre IBAN normal suffit pour générer des QR-factures.')}</p>
												</div>
												{/if}
											{/if}
											<div>
												<label for="edit-journal-account" class="block text-sm font-medium text-text mb-1">{isCard ? i18nMsg('bank-accounts-labels-card-ledger', 'Compte de dette lié') : i18nMsg('bank-accounts-labels-journal-account-id', 'Compte comptable lié')}</label>
												<select
													id="edit-journal-account"
													bind:value={formJournalAccountId}
													class="w-full rounded border border-border px-3 py-2 text-sm"
													data-testid="edit-journal-account"
												>
													<option value={null}>{i18nMsg('bank-accounts-labels-not-configured', 'Non configuré')}</option>
													{#each withCurrentAccount(linkableAccounts, formJournalAccountId, accounts) as acc}
														<option value={acc.id}>{acc.number} — {acc.name}</option>
													{/each}
												</select>
												{@render conflictLine('journalAccountId')}
											</div>
											{#if !isCard && !isProviderForm}
												<div class="col-span-2 flex items-center gap-2">
													<input
														id="edit-is-primary"
														type="checkbox"
														bind:checked={formIsPrimary}
														data-testid="edit-is-primary"
													/>
													<label for="edit-is-primary" class="block text-sm font-medium text-text mb-1">{i18nMsg('bank-accounts-labels-is-primary', 'Compte principal')}</label>
													{@render conflictLine('isPrimary')}
												</div>
											{/if}
										</div>
										<!-- Story 73-1a (#984, D1) — l'avis de bloc d'un conflit de version : il parle du
										     compte, jamais de la société (le composant partagé n'est pas employé en mode bloc).
										     La région vive existe dès l'ouverture, vide ; seul son contenu apparaît. -->
										<div role="status" aria-live="polite">
											{#if editConflict && !editConflict.reloadFailed}
												<div class="mt-3 space-y-1 text-xs text-warning" data-testid="edit-conflict-notice">
													{#if editConflict.notice === null}
														<p>{i18nMsg('bank-accounts-conflict-reloaded', 'Conflit de version : le compte a été relu, enregistrez de nouveau.')}</p>
													{:else}
														{#if editConflict.notice.changed.length > 0}
															<p>{i18nMsg('bank-accounts-conflict-will-replace', 'Conflit de version : le compte a été modifié entre-temps. Enregistrer de nouveau remplacera les valeurs enregistrées indiquées sous les champs.')}</p>
														{/if}
														{#if editConflict.notice.merged.length > 0}
															<p>{i18nMsg('bank-accounts-conflict-merged', 'Conflit de version : les champs que vous n’aviez pas modifiés ont repris la valeur enregistrée entre-temps. Vérifiez, puis enregistrez de nouveau.')}</p>
														{/if}
													{/if}
												</div>
											{/if}
										</div>
										{#if editConflict?.reloadFailed}
											<p class="mt-3 text-sm text-red-600" role="alert" data-testid="edit-conflict-reload-failed">
												{i18nMsg('bank-accounts-conflict-reload-failed', 'Conflit de version et relecture impossible — rechargez la page.')}
											</p>
										{/if}
										{#if formError}
											<p class="mt-3 text-sm text-red-600" role="alert" data-testid="edit-form-error">{formError}</p>
										{/if}
										<div class="mt-4 flex gap-2">
											<Button type="submit" disabled={submitting} data-testid="edit-form-submit">
												{i18nMsg('bank-accounts-actions-submit-update', 'Enregistrer')}
											</Button>
											<Button type="button" variant="ghost" onclick={closeForm} data-testid="edit-form-cancel">
												{i18nMsg('bank-accounts-actions-cancel', 'Annuler')}
											</Button>
										</div>
									</form>
								</td>
							</tr>
						{/if}
						<!-- Confirm dialog archive inline -->
						{#if mode.kind === 'archive-confirm' && mode.id === ba.id}
							<tr>
								<td colspan="5" class="py-3">
									<div class="rounded border border-red-200 bg-red-50 p-4" data-testid="archive-confirm">
										<p class="text-sm">
											{i18nMsg(
												'bank-accounts-confirm-archive',
												'Confirmer l\'archivage de ce compte bancaire ? Cette action est irréversible v0.1.',
											)}
										</p>
										{#if closeError}
											<!-- Story 73-1a (#984, D2) — le refus de l'archivage s'affiche là où l'on a agi. -->
											<p class="mt-3 text-sm text-red-600" role="alert" data-testid="archive-error">{closeError}</p>
										{/if}
										<div class="mt-3 flex gap-2">
											<Button
												onclick={() => confirmArchive(ba.id)}
												disabled={submitting}
												data-testid="archive-confirm-button"
												variant="destructive"
											>
												{i18nMsg('bank-accounts-actions-confirm-archive', 'Archiver')}
											</Button>
											<Button type="button" variant="ghost" onclick={closeForm} data-testid="archive-cancel-button">
												{i18nMsg('bank-accounts-actions-cancel', 'Annuler')}
											</Button>
										</div>
									</div>
								</td>
							</tr>
						{/if}
						<!-- Story 28-4b (#642, AC11) — dialogue de clôture inline -->
						{#if mode.kind === 'close-confirm' && mode.id === ba.id}
							<tr>
								<td colspan="5" class="py-3">
									<div class="rounded border border-border bg-surface-alt p-4" data-testid="close-confirm">
										<h2 class="mb-2 text-base font-semibold">
											{i18nMsg('bank-accounts-close-dialog-title', 'Clore ce compte bancaire ?')}
										</h2>
										<p class="text-sm">
											{i18nMsg(
												'bank-accounts-close-dialog-body',
												"Le compte passe en lecture seule : plus aucun relevé, importé ou saisi, ni rapprochement, règlement ou lot de paiement ne s'y enregistre. Son historique reste entier et consultable (relevés, écritures, rapports, export). Vous pourrez le rouvrir.",
											)}
										</p>
										<div class="mt-3 max-w-xs">
											<label for="close-date" class="block text-sm font-medium text-text mb-1">
												{i18nMsg('bank-accounts-close-dialog-date', 'Date de clôture')}
											</label>
											<Input id="close-date" type="date" bind:value={closeDate} data-testid="close-date" />
										</div>
										{#if hasNonZeroBalance(ba) && ba.currentBalance !== null}
											<p class="mt-3 rounded border border-warning bg-warning-soft p-2 text-sm text-text" role="note" data-testid="close-balance-warning">
												{i18nMsg(
													'bank-accounts-close-dialog-balance-warning',
													'Le solde comptable du compte lié est de { $amount } : vérifiez-le avant de clore (écriture de virement ou de frais).',
													{ amount: formatChfBalance(ba.currentBalance) },
												)}
											</p>
										{/if}
										{#if closeError}
											<p class="mt-3 text-sm text-red-600" role="alert" data-testid="close-error">{closeError}</p>
										{/if}
										<div class="mt-4 flex gap-2">
											<Button
												onclick={() => confirmClose(ba.id)}
												disabled={submitting || closeDate === ''}
												data-testid="close-confirm-button"
												variant="destructive"
											>
												{i18nMsg('bank-accounts-close-dialog-confirm', 'Clore le compte')}
											</Button>
											<Button type="button" variant="outline" onclick={closeForm} data-testid="close-cancel-button">
												{i18nMsg('bank-accounts-actions-cancel', 'Annuler')}
											</Button>
										</div>
									</div>
								</td>
							</tr>
						{/if}
						<!-- Story 34-2 (#533, AC-7) — dialogue du solde d'ouverture inline -->
						{#if mode.kind === 'opening-balance' && mode.id === ba.id}
							<tr>
								<td colspan="5" class="py-3">
									<div class="rounded border border-border bg-surface-alt p-4" data-testid="opening-balance-dialog">
										<h2 class="mb-2 text-base font-semibold">
											{i18nMsg('bank-accounts-opening-dialog-title', "Solde d'ouverture — { $account }", {
												account: bankAccountName(ba),
											})}
										</h2>
										<div class="max-w-xl">
											{@render openingFields('row')}
										</div>
										{#if openingError}
											<p class="mt-3 text-sm text-red-600" role="alert" data-testid="opening-error">{openingError}</p>
										{/if}
										<div class="mt-4 flex gap-2">
											<Button
												onclick={() => confirmOpeningBalance(ba.id)}
												disabled={submitting || openingZero}
												data-testid="opening-confirm-button"
											>
												{i18nMsg('bank-accounts-opening-dialog-confirm', "Passer l'écriture")}
											</Button>
											<Button type="button" variant="outline" onclick={closeForm} data-testid="opening-cancel-button">
												{i18nMsg('bank-accounts-actions-cancel', 'Annuler')}
											</Button>
										</div>
									</div>
								</td>
							</tr>
						{/if}
						<!-- Story 28-4b (#642, AC11) — dialogue de réouverture inline -->
						{#if mode.kind === 'reopen-confirm' && mode.id === ba.id}
							<tr>
								<td colspan="5" class="py-3">
									<div class="rounded border border-border bg-surface-alt p-4" data-testid="reopen-confirm">
										<p class="text-sm">
											{i18nMsg(
												'bank-accounts-reopen-dialog-body',
												"Rouvrir ce compte bancaire ? Il redevient utilisable pour les imports, les rapprochements et les règlements ; il ne redevient pas compte principal.",
											)}
										</p>
										{#if reopenError}
											<p class="mt-3 text-sm text-red-600" role="alert" data-testid="reopen-error">{reopenError}</p>
										{/if}
										<div class="mt-3 flex gap-2">
											<Button onclick={() => confirmReopen(ba.id)} disabled={submitting} data-testid="reopen-confirm-button">
												{i18nMsg('bank-accounts-actions-reopen', 'Rouvrir')}
											</Button>
											<Button type="button" variant="outline" onclick={closeForm} data-testid="reopen-cancel-button">
												{i18nMsg('bank-accounts-actions-cancel', 'Annuler')}
											</Button>
										</div>
									</div>
								</td>
							</tr>
						{/if}
					{/each}
				</tbody>
			</table>
		{/if}
	{/if}
</div>
