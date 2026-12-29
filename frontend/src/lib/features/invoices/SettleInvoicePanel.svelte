<!--
  Story 24-3 (#372) — « Enregistrer un règlement » ; un **panneau dans la page** depuis la Story 116-4a
  (#2277), sur la fiche d'une facture et à l'échéancier.

  ⛔ REMPLACE `MarkPaidDialog` (Story 5.4), qui ne demandait qu'une date parce
  que le marquage n'écrivait rien. Un règlement PRODUIT son écriture : il lui
  faut donc une contrepartie et un montant.

  ⚠️ Le mode de règlement est indifférent au traitement comptable — espèces,
  poste, compensation, virement : seule change la contrepartie. Le panneau les
  présente donc sur le même plan, sans hiérarchie.

  La page le monte à l'ouverture (`{#if}`) et le démonte à la fermeture : la saisie part de la facture
  affichée à ce moment, et ne survit pas. Elle éteint ses autres gestes tant qu'il est là ; la phrase qui le
  dit (`SETTLE_PANEL_NOTE_ID`) est rendue ici, au-dessus du panneau.

  Émet `onConfirm({ settlementType, bankAccountId, accountId, amount, settledOn })` ;
  le parent gère l'appel API et ses erreurs. Tant que `submitting`, rien ne ferme et rien ne repart.
-->
<script module lang="ts">
	/** La phrase « les autres boutons sont éteints », que ces boutons désignent par `aria-describedby`. */
	export const SETTLE_PANEL_NOTE_ID = 'settle-panel-open-note';
</script>

<script lang="ts">
	import { tick, untrack } from 'svelte';
	import Big from 'big.js';
	import { AmountInput } from '$lib/components/ui/amount-input';
	import { Button } from '$lib/components/ui/button';
	import { FormField } from '$lib/components/ui/form-field';
	import { Input } from '$lib/components/ui/input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { Notice } from '$lib/components/ui/notice';
	import { PagePanel } from '$lib/components/ui/page-panel';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		withoutForeignCurrency,
		type AccountResponse,
	} from '$lib/features/accounts/accounts.types';
	import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
	import { bankAccountOptionLabel } from '$lib/features/bank-accounts/format';
	import { withoutCreditCards } from '$lib/features/bank-accounts/credit-card';
	import { withoutProviders } from '$lib/features/bank-accounts/provider';
	import { dueToCentime, formatExactAmount } from './invoice-helpers';
	import { settlementRefusal, type SettlementField } from './settle-invoice-refusal';
	import { focusLost } from './settle-panel-focus';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import { readJournalAmount } from '$lib/features/journal-entries/balance';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import { formatAmountInput } from '$lib/shared/utils/amount-reading';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { feeAccountLabel } from '$lib/features/dunning/fee-income-account';
	import FeeAccountMissingNotice from '$lib/features/dunning/FeeAccountMissingNotice.svelte';
	import {
		accountIdsWithRole,
		bankAccountsNotLinkedTo,
		withoutAccountIds,
	} from '$lib/features/accounts/account-options';

	export type SettlementPayload = {
		settlementType: 'bank_transfer' | 'internal_account';
		bankAccountId?: number;
		accountId?: number;
		amount: string;
		settledOn: string;
	};

	type Props = {
		/** Ce que le titre ajoute quand la page montre plusieurs factures : le numéro et le client. */
		subject?: string;
		/** *Annuler* ou Échap ; jamais appelé pendant l'envoi. */
		onclose: () => void;
		/** Date facture (YYYY-MM-DD) — borne basse de `settledOn`, sauf `settlementAllowedFrom`. */
		invoiceDate: string;
		/**
		 * Story 116-1 (AC-10) — le premier jour où cette facture admet un règlement avant sa
		 * date (un loyer), tel que le serveur le calcule ; absent ou `null` : aucun.
		 */
		settlementAllowedFrom?: string | null;
		/** Résiduel, qui pré-remplit le montant. `null` = non calculé. */
		amountDue: string | null;
		/**
		 * Story 67-1b (#401, AC 1) — les frais de rappel non encaissés, tels que le
		 * détail de la facture les rend (`unpaidReminderFees`) ; absent ou `null` vaut
		 * `0.00`. Ils élargissent la borne du montant : `reste dû au centime + frais`.
		 */
		unpaidReminderFees?: string | null;
		/**
		 * Story 67-1b (D32) — le compte de produit des frais désigné aux réglages des
		 * rappels : `null` = aucun ; `undefined` = réglages non lus (aucun avis, le
		 * serveur tranche).
		 */
		feeIncomeAccountId?: number | null;
		/** Story 67-1b (D32) — l'avertissement offre le lien des réglages à l'Administrateur. */
		isAdmin?: boolean;
		accounts: AccountResponse[];
		/**
		 * #2203 — la liste où se lit le seul libellé du compte des frais : la liste
		 * COMPLÈTE de la page, archivés compris, pour qu'un compte des frais archivé
		 * s'affiche « numéro nom (archivé) ». Le compte qu'elle ne porte pas (liste absente,
		 * vide avant son chargement ou après un échec) se cherche dans `accounts`. Elle ne
		 * sert à aucun filtre : les comptes proposés se calculent sur `accounts`.
		 */
		labelAccounts?: AccountResponse[];
		bankAccounts: BankAccountSummary[];
		/**
		 * Story 120-3 (#2138) — une des deux listes n'a pas pu être lue : le panneau le dit et
		 * propose de la relire (`onRetryLists`). L'avis ne bloque rien : une contrepartie
		 * manquante l'est déjà par `settlementRefusal`.
		 */
		listsError?: boolean;
		onRetryLists?: () => void;
		submitting?: boolean;
		errorMsg?: string;
		onConfirm: (payload: SettlementPayload) => void;
	};

	let {
		subject = '',
		onclose,
		invoiceDate,
		settlementAllowedFrom = null,
		amountDue,
		unpaidReminderFees = null,
		feeIncomeAccountId = undefined,
		isAdmin = false,
		accounts,
		labelAccounts = undefined,
		bankAccounts,
		listsError = false,
		onRetryLists = undefined,
		submitting = false,
		errorMsg = '',
		onConfirm,
	}: Props = $props();

	/**
	 * Story 67-1b (AC 1) — les frais non encaissés, au centime, lus sur la valeur du
	 * serveur (jamais recalculés) ; absents, `null` ou illisibles : zéro.
	 */
	let unpaidFees = $derived.by(() => {
		if (unpaidReminderFees === null || unpaidReminderFees === undefined) return new Big(0);
		try {
			const f = new Big(unpaidReminderFees);
			return f.gt(0) ? f : new Big(0);
		} catch {
			return new Big(0);
		}
	});

	// Les valeurs proposées, lues au montage et retenues : la saisie se juge contre elles (D6).
	// ⛔ À l'ouverture SEULE (Story 118-7, revue P2, M1) : la fiche relit la facture pendant que le
	// panneau est ouvert ; suivi, `amountDue` remplaçait la saisie, et l'écriture partait fausse. La
	// borne du montant, elle, suit le reste dû relu.
	// Story 25-4-b1 : le reste dû arrive à l'échelle du calcul SQL (« 68.1000 ») ; le champ montre des
	// centimes, sous la forme qu'il prendrait à sa sortie (`AmountInput`).
	const proposedAmount = untrack(() =>
		amountDue !== null ? formatAmountInput(dueToCentime(amountDue).toFixed(2)) : '',
	);
	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
	const proposedDate = todayLocal();

	let settlementType = $state<'bank_transfer' | 'internal_account'>('bank_transfer');
	let bankAccountId = $state<number | null>(null);
	/** Le compte bancaire vient-il de l'utilisateur, et non de la présélection ? */
	let bankChosen = $state(false);
	/** Le dernier compte bancaire présélectionné. */
	let proposedBankId = $state<number | null>(null);
	let accountId = $state<number | null>(null);
	let amount = $state(proposedAmount);
	let settledOn = $state(proposedDate);

	// Story 15-6b (#474, AC8) — le compte débiteurs n'est jamais une contrepartie :
	// `D 1100 / C 1100` s'équilibre, le reste dû baisserait sans que rien ne bouge
	// au grand livre. Les ids se calculent sur la liste REÇUE, avant le filtre
	// `active && postable` (un compte bancaire lié à un 1100 devenu non imputable
	// doit être écarté aussi). La garde serveur reste l'autorité.
	let receivableIds = $derived(accountIdsWithRole(accounts, 'Receivable'));
	// Story 34-11a2 (#972, C-e341-32) — une carte de crédit n'est jamais proposée
	// au règlement d'une facture client (refus serveur
	// `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`). Écartée AVANT le filtre du compte
	// débiteurs : le message ci-dessous, qui accuse ce dernier, ne compte pas les
	// cartes.
	// Story 38-11d (AC-1) — ni un compte de prestataire (PayPal) : une facture client ne
	// se règle pas sur un solde PayPal par cet écran (son encaissement se rattache par la
	// page PayPal).
	let nonCardBankAccounts = $derived(withoutProviders(withoutCreditCards(bankAccounts)));
	let eligibleBankAccounts = $derived(bankAccountsNotLinkedTo(nonCardBankAccounts, receivableIds));
	// Liste vide PARCE QUE le filtre a écarté un compte : le dire. Une société
	// sans aucun compte bancaire n'a rien d'écarté, et le message, qui accuse le
	// compte débiteurs, y serait faux.
	let noEligibleBankAccount = $derived(
		eligibleBankAccounts.length === 0 && nonCardBankAccounts.length > eligibleBankAccounts.length,
	);

	// Présélection du compte bancaire, DANS la liste filtrée : le primaire, sinon
	// le premier. Elle ne remplace la valeur courante que si celle-ci est absente
	// de la liste (`null` compris) — un choix de l'utilisateur survit à l'arrivée
	// tardive de `accounts`, et ni la date, ni le montant, ni le mode ne bougent.
	// Un compte CHOISI qui quitte la liste n'est pas remplacé (Story 118-7, revue P2) :
	// le panneau en redemande un, au lieu d'écrire sur un autre sans le dire.
	$effect(() => {
		const current = bankAccountId;
		if (current !== null && eligibleBankAccounts.some((b) => b.id === current)) return;
		if (bankChosen) {
			bankAccountId = null;
			return;
		}
		const proposed =
			eligibleBankAccounts.find((b) => b.isPrimary)?.id ?? eligibleBankAccounts[0]?.id ?? null;
		bankAccountId = proposed;
		proposedBankId = proposed;
	});

	// ⚠️ Seuls les comptes ACTIFS **et IMPUTABLES** : le backend refuse l'un et
	// l'autre, et proposer ce qu'il refusera est une erreur qu'on fait commettre.
	//
	// ⛔ `postable` ajouté en passe 3 de revue de code de la Story 24-5 (#375),
	// finding P3-1 — CRITICAL. Sans lui, ce menu offrait les comptes de clôture
	// 9000/9100/9200 que la story venait de fermer, ainsi que le 2979 *Résultat
	// de l'exercice* et les comptes de regroupement : « Enregistrer un
	// règlement » → « Compte interne » → 9000 rouvrait, d'un geste ordinaire, le
	// défaut même que la story ferme. Le patron est celui de l'écran de règlement
	// fournisseur (`supplier-invoices/[id]/+page.svelte:66`), qui filtrait déjà
	// les deux.
	//
	// Story 15-6b : ni le compte débiteurs (rôle `Receivable`) — cf. plus haut.
	// Story 37-3b (AC-4) : ni compte en devise, filtré ici, à l'entrée du panneau.
	let selectableAccounts = $derived(
		withoutAccountIds(
			withoutForeignCurrency(accounts).filter((a) => a.active && a.postable),
			receivableIds,
		),
	);

	// Story 116-4a (D5) — un compte choisi qui quitte la liste est remis à vide, comme le compte bancaire.
	$effect(() => {
		if (accountId !== null && !selectableAccounts.some((a) => a.id === accountId)) accountId = null;
	});

	/** Story 116-1 (AC-10) — le premier jour admis pour un règlement. */
	let earliestDay = $derived((settlementAllowedFrom ?? invoiceDate).slice(0, 10));

	/** Story 36-18a (#1174, D8) — la lecture du montant saisi, rogné. */
	let reading = $derived(readJournalAmount(amount.trim()));

	/**
	 * Story 67-1b (AC 1) — la part du montant saisi portée au produit des frais de
	 * rappel : `montant − reste dû au centime`, seulement quand le montant lu dépasse
	 * le reste dû (et reste dans la borne). `null` sinon : rien n'est dit des frais.
	 */
	let feePart = $derived.by(() => {
		if (amountDue === null || reading.kind !== 'clear') return null;
		const due = dueToCentime(amountDue);
		if (!reading.value.gt(due) || reading.value.gt(due.plus(unpaidFees))) return null;
		return reading.value.minus(due);
	});

	/** Story 67-1b (D32) — l'avis du compte non désigné, avant le clic. */
	let showFeeAccountWarning = $derived(feePart !== null && feeIncomeAccountId === null);

	// Story 116-4a (D3) — on juge à l'envoi : le refus se pose au clic, sous son champ, et part dès que la
	// valeur de ce champ change (jamais à sa sortie, qui déplacerait le bouton sous le clic).
	const FIELD_IDS: Record<SettlementField, string> = {
		date: 'settle-date',
		amount: 'settle-amount',
		bank: 'settle-bank',
		account: 'settle-account',
	};
	let refusal = $state<{ field: SettlementField; message: string; value: string } | null>(null);

	/** La valeur que le refus a jugée ; un montant réécrit à la sortie du champ (« 40 » → « 40.00 ») n'a pas changé. */
	function valueOf(field: SettlementField): string {
		if (field === 'date') return settledOn;
		if (field === 'amount') return formatAmountInput(amount);
		return `${settlementType}:${field === 'bank' ? bankAccountId : accountId}`;
	}
	$effect(() => {
		if (refusal !== null && valueOf(refusal.field) !== refusal.value) refusal = null;
	});
	/** La saisie que le serveur a refusée : dès qu'un champ change, son avis part et ne reparaît pas. */
	let refusedInput = $state<string | null>(null);
	const wholeInput = () =>
		[valueOf('date'), valueOf('amount'), valueOf('bank'), valueOf('account')].join('|');
	$effect(() => {
		if (refusedInput !== null && wholeInput() !== refusedInput) refusedInput = null;
	});
	const errorOf = (field: SettlementField) =>
		refusal?.field === field ? refusal.message : undefined;

	async function handleConfirm() {
		// La garde lit l'envoi, non le seul `disabled` du bouton : deux clics avant tout rendu ne partent qu'une fois.
		if (submitting) return;
		const refused = settlementRefusal({
			settledOn,
			earliestDay,
			settlementAllowedFrom,
			reading,
			maxAmount: amountDue !== null ? dueToCentime(amountDue).plus(unpaidFees) : null,
			settlementType,
			bankAccountId,
			accountId,
		});
		if (refused !== null) {
			refusal = { ...refused, value: valueOf(refused.field) };
			await tick();
			document.getElementById(FIELD_IDS[refused.field])?.focus();
			return;
		}
		refusal = null;
		onConfirm({
			settlementType,
			bankAccountId: settlementType === 'bank_transfer' ? (bankAccountId ?? undefined) : undefined,
			accountId: settlementType === 'internal_account' ? (accountId ?? undefined) : undefined,
			// Story 36-18a (D8) : la charge de la lecture (« 1'250 » → `1250`) ; sans refus, la
			// lecture est claire.
			amount: reading.kind === 'clear' ? reading.payload : amount.trim(),
			settledOn,
		});
	}

	/** *Annuler* ou Échap : sans question, et sans effet pendant l'envoi (D6). */
	function close() {
		if (!submitting) onclose();
	}

	// Après un refus du serveur, le curseur revient au bouton que l'envoi avait éteint ; posé ailleurs
	// entre-temps, il y reste.
	let confirmEl = $state<HTMLElement | null>(null);
	let sent = false;
	$effect(() => {
		if (submitting) {
			sent = true;
			return;
		}
		if (!sent) return;
		sent = false;
		// La saisie d'après l'envoi : un champ changé pendant l'attente ne cache pas le refus.
		refusedInput = untrack(wholeInput);
		void tick().then(() => {
			if (focusLost()) confirmEl?.focus();
		});
	});

	// D6 — « changée » se juge contre les valeurs proposées ; pendant l'envoi, un départ se confirme toujours.
	guardUnsavedChanges({
		isDirty: () =>
			submitting ||
			settlementType !== 'bank_transfer' ||
			bankAccountId !== proposedBankId ||
			accountId !== null ||
			formatAmountInput(amount) !== proposedAmount ||
			settledOn !== proposedDate,
	});
</script>

<p id={SETTLE_PANEL_NOTE_ID} class="mb-4 text-sm text-text-muted" data-testid="settle-panel-open-note">
	{i18nMsg(
		'invoice-settle-panel-open-note',
		'Enregistrez le règlement ou annulez pour retrouver les autres boutons de la page.',
	)}
</p>
<PagePanel
	title={i18nMsg('invoice-settle-dialog-title', 'Enregistrer un règlement') +
		(subject ? ` — ${subject}` : '')}
	testid="settle-panel"
	onclose={close}
>
	<div class="space-y-4">
		{#if errorMsg && refusedInput !== null}
			<Notice tone="erreur" data-testid="settle-error">{errorMsg}</Notice>
		{/if}
		{#if listsError}
			<Notice tone="erreur" data-testid="settle-lists-error">
				{i18nMsg(
					'invoice-settle-lists-load-error',
					'Les comptes n’ont pas pu être lus : le choix proposé est incomplet.',
				)}
				{#snippet action()}
					<Button
						type="button"
						variant="outline"
						size="sm"
						onclick={() => onRetryLists?.()}
						data-testid="settle-lists-retry"
					>
						{i18nMsg('invoice-list-retry', 'Réessayer')}
					</Button>
				{/snippet}
			</Notice>
		{/if}
		<p class="text-sm">
			{i18nMsg(
				'invoice-settle-dialog-body',
				'Le règlement produit son écriture comptable, quel que soit le mode.',
			)}
		</p>
		{#if unpaidFees.gt(0)}
			<!-- Story 67-1b (AC 8 b) : les frais non encaissés, à côté du reste dû. -->
			<p class="text-sm" data-testid="settle-unpaid-fees">
				{i18nMsg(
					'invoices-settle-unpaid-fees',
					'Reste dû : { $amountDue } ; frais de rappel non encaissés : { $fees }. Un montant au-delà du reste dû, jusqu’à ces frais, va au produit des frais de rappel.',
					{
						amountDue:
							amountDue !== null ? formatExactAmount(dueToCentime(amountDue).toFixed(2)) : '—',
						fees: formatExactAmount(unpaidFees.toFixed(2)),
					},
				)}
			</p>
		{/if}

		<FormField id="settle-type" label={i18nMsg('invoice-settle-type-label', 'Mode de règlement')}>
			{#snippet children(control)}
				<NativeSelect bind:value={settlementType} data-testid="settle-type" {...control}>
					<option value="bank_transfer">
						{i18nMsg('invoice-settle-type-bank', 'Virement bancaire')}
					</option>
					<option value="internal_account">
						{i18nMsg('invoice-settle-type-internal', 'Espèces ou autre compte')}
					</option>
				</NativeSelect>
			{/snippet}
		</FormField>

		{#if settlementType === 'bank_transfer'}
			<FormField
				id="settle-bank"
				label={i18nMsg('invoice-settle-bank-label', 'Compte bancaire')}
				error={errorOf('bank')}
			>
				{#snippet children(control)}
					<NativeSelect
						bind:value={bankAccountId}
						onchange={() => (bankChosen = true)}
						data-testid="settle-bank"
						{...control}
					>
						{#each eligibleBankAccounts as b (b.id)}
							<option value={b.id}>{bankAccountOptionLabel(b)}</option>
						{/each}
					</NativeSelect>
				{/snippet}
			</FormField>
			{#if noEligibleBankAccount}
				<p class="text-xs text-destructive" data-testid="settle-no-eligible-bank">
					{i18nMsg(
						'invoices-settle-no-eligible-bank-account',
						'Aucun compte bancaire utilisable : le seul compte lié est le compte débiteurs de cette facture. Reliez un compte bancaire à son propre compte de banque, ou réglez par un compte interne.',
					)}
				</p>
			{/if}
		{:else}
			<!-- Sans `loadError` ni `onRetry` (D5) : `listsError` couvre deux listes, et l'avis en tête
			     porte le seul *Réessayer*. -->
			<FormField
				id="settle-account"
				label={i18nMsg('invoice-settle-account-label', 'Compte')}
				error={errorOf('account')}
				data-testid="settle-account"
			>
				{#snippet children(control)}
					<AccountAutocomplete
						id={control.id}
						describedBy={control['aria-describedby']}
						accounts={selectableAccounts}
						value={accountId}
						ariaLabel={i18nMsg('invoice-settle-account-label', 'Compte')}
						placeholder={i18nMsg('invoice-settle-account-placeholder', '— Choisir un compte')}
						onSelect={(chosen) => (accountId = chosen)}
					/>
				{/snippet}
			</FormField>
		{/if}

		<div class="grid gap-4 sm:grid-cols-2">
			<FormField
				id="settle-amount"
				label={i18nMsg('invoice-settle-amount-label', 'Montant')}
				error={errorOf('amount')}
			>
				{#snippet children(control)}
					<AmountInput bind:value={amount} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="settle-date"
				label={i18nMsg('invoice-settle-date-label', 'Date de règlement')}
				help={settlementAllowedFrom
					? i18nMsg(
							'invoice-settle-rent-advance-hint',
							'Un loyer peut être réglé dès le { $date }, un mois avant la date de sa facture.',
							{ date: formatSwissDate(settlementAllowedFrom) },
						)
					: undefined}
				error={errorOf('date')}
				data-testid={settlementAllowedFrom ? 'settle-rent-advance' : undefined}
			>
				{#snippet children(control)}
					<Input type="date" bind:value={settledOn} min={earliestDay} {...control} />
				{/snippet}
			</FormField>
		</div>

		{#if feePart !== null}
			<!-- Story 67-1b (AC 1) : la part portée au produit des frais et le compte qui la reçoit. -->
			<p class="text-sm" data-testid="settle-fee-part">
				{#if typeof feeIncomeAccountId === 'number'}
					{i18nMsg(
						'invoices-settle-fee-part-account',
						'Dont { $fee } de frais de rappel, portés au compte { $account }.',
						{
							fee: formatExactAmount(feePart.toFixed(2)),
							account: feeAccountLabel(
								labelAccounts?.some((a) => a.id === feeIncomeAccountId)
									? labelAccounts
									: accounts,
								feeIncomeAccountId,
							),
						},
					)}
				{:else}
					{i18nMsg('invoices-settle-fee-part', 'Dont { $fee } de frais de rappel.', {
						fee: formatExactAmount(feePart.toFixed(2)),
					})}
				{/if}
			</p>
			{#if showFeeAccountWarning}
				<FeeAccountMissingNotice {isAdmin} testid="settle-fee-account-missing" />
			{/if}
		{/if}

		<!-- Pas de `<form>` : Entrée n'enregistre rien (D3). -->
		<div class="flex flex-wrap justify-end gap-2">
			<Button
				type="button"
				variant="outline"
				onclick={close}
				disabled={submitting}
				data-testid="settle-cancel"
			>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				type="button"
				bind:ref={confirmEl}
				onclick={handleConfirm}
				disabled={submitting}
				data-testid="settle-confirm"
			>
				{submitting
					? i18nMsg('common-saving', 'Enregistrement…')
					: i18nMsg('invoice-settle-confirm', 'Enregistrer le règlement')}
			</Button>
		</div>
	</div>
</PagePanel>
