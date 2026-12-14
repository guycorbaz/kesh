<!--
  @component
  Story 101-9c (#2050) — le panneau de traitement d'un écart, sous une ligne de la liste des
  propositions. Il lit les réglages de facturation (`loadDifferenceAccountContext`, relus à
  chaque ouverture), montre la facture, le dû, le payé, l'écart et sa conséquence selon
  `gapPanelCase` :
  - **compte** : le compte proposé (`prefillAccount` de la 101-9b) dans le sélecteur, que
    l'utilisateur accepte ou change ; *Confirmer* actif dès qu'un compte est choisi ;
  - **perte** (client payé moins au-delà du seuil) : pas de sélecteur, la phrase de la perte et
    celle de la TVA ; *Confirmer* grisé si `missingAccount` le refuse ;
  - **trop grand** (au-delà du plafond) et **hors du panneau** (illisible, ou écart nul après les
    frais) : *Confirmer* grisé, la phrase dit pourquoi.

  *Confirmer* rend le traitement au parent (`onConfirm`) : **rien n'est envoyé**. *Annuler* ou
  Échap rend la main (`onCancel`) sans rien retenir ; dans le sélecteur de compte ouvert, Échap
  ne ferme que sa liste.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { missingAccount } from '$lib/features/invoices/write-off';
	import type { ReconciliationProposal } from './reconciliation.types';
	import { counterpartyAccounts } from './reconciliation-counterparties';
	import {
		NO_CHOICE,
		accountLabelOf,
		effectiveDifferenceAccount,
		formatUnits,
		loadDifferenceAccountContext,
		prefillAccount,
		selectAccount,
		type AccountChoice,
		type DifferenceAccountContext,
	} from './group-settlement';
	import {
		gapNoticeText,
		gapPanelCase,
		proposalFamily,
		proposalGap,
		type GapTreatmentChoice,
	} from './proposal-gap';

	type Props = {
		proposal: ReconciliationProposal;
		accounts: AccountResponse[];
		bankLedgerAccountId: number | null;
		/** Le traitement retenu (*Modifier*), ou `null`. */
		initial: GapTreatmentChoice | null;
		onConfirm: (choice: GapTreatmentChoice) => void;
		onCancel: () => void;
	};
	let { proposal, accounts, bankLedgerAccountId, initial, onConfirm, onCancel }: Props = $props();

	/** `undefined` : en lecture ; `null` : réglages illisibles (aucun compte proposé). */
	let ctx = $state<DifferenceAccountContext | null | undefined>(undefined);
	// Modifier : le panneau rouvre sur le compte retenu.
	let choice = $state<AccountChoice>(
		// svelte-ignore state_referenced_locally
		initial?.kind === 'account' ? selectAccount(initial.accountId) : NO_CHOICE,
	);
	let root = $state<HTMLElement | null>(null);

	onMount(() => {
		root?.focus();
		let alive = true;
		void loadDifferenceAccountContext().then((c) => {
			if (alive) ctx = c;
		});
		return () => {
			alive = false;
		};
	});

	const txId = $derived(proposal.bankTransactionId);
	const candidate = $derived(proposal.candidates[0]);
	const notice = $derived(gapNoticeText(proposalGap(proposal)));
	const panelCase = $derived(
		ctx === undefined ? null : gapPanelCase(proposal, ctx?.threshold ?? null, ctx?.maxDifference ?? null),
	);
	const gap = $derived(panelCase !== null && panelCase.kind !== 'window' ? panelCase.gap : 0n);
	const offered = $derived(counterpartyAccounts(accounts, bankLedgerAccountId));
	const prefill = $derived(
		panelCase?.kind === 'account'
			? prefillAccount(
					proposalFamily(proposal),
					gap,
					ctx?.designated ?? null,
					ctx?.threshold ?? null,
					accounts,
					bankLedgerAccountId,
				)
			: null,
	);
	const accountId = $derived(effectiveDifferenceAccount(choice, prefill, accounts, bankLedgerAccountId));
	const hint = $derived.by((): string | null => {
		if (panelCase?.kind !== 'account' || choice.byUser) return null;
		return prefill !== null
			? i18nMsg('reconciliation-group-account-proposed', 'Compte proposé par Kesh ; vous pouvez le changer.')
			: i18nMsg(
					'reconciliation-group-account-none-proposed',
					'Kesh ne propose pas de compte pour cet écart : choisissez-en un.',
				);
	});
	/** Ce qui manque pour solder la perte ; l'écart, au centime, tient lieu de reste (angle mort écrit). */
	const lossMissing = $derived(
		panelCase?.kind === 'loss' ? missingAccount(ctx?.settings ?? null, 'bad_debt', formatUnits(-gap)) : null,
	);
	/** La phrase qui retient *Confirmer*, ou `null`. */
	const blockText = $derived.by((): string | null => {
		if (panelCase?.kind === 'too-large') {
			return i18nMsg(
				'reconciliation-gap-panel-too-large',
				'Écart trop grand : il dépasse l’écart admis de la société.',
			);
		}
		if (lossMissing === 'nature') {
			return i18nMsg(
				'reconciliation-group-loss-missing-bad-debt-account',
				'Aucun compte de pertes sur créances n’est désigné : demandez à un administrateur de le choisir dans Administration → Facturation, section Solde du reste.',
			);
		}
		if (lossMissing === 'rounding') {
			return i18nMsg(
				'reconciliation-group-loss-missing-rounding-account',
				'Ce reste porte une fraction de centime, qui va au compte de différences d’arrondi — aucun n’est désigné : demandez à un administrateur de le choisir dans Administration → Facturation.',
			);
		}
		return null;
	});
	const canConfirm = $derived(
		(panelCase?.kind === 'account' && accountId !== null) ||
			(panelCase?.kind === 'loss' && lossMissing === null),
	);

	function accountLabel(id: number | null | undefined): string {
		return accountLabelOf(accounts, id);
	}

	function confirm(): void {
		if (!canConfirm || panelCase === null) return;
		if (panelCase.kind === 'account' && accountId !== null) {
			onConfirm({ kind: 'account', gap, accountId, accountLabel: accountLabel(accountId) });
		} else if (panelCase.kind === 'loss') {
			onConfirm({ kind: 'loss', gap });
		}
	}

	/**
	 * Revue de code P1, L2 — Échap dans le sélecteur de compte **ouvert** ne ferme que sa liste.
	 * Relevé en capture, avant que le sélecteur ne ferme la liste : à la remontée, son
	 * `aria-expanded` pourrait déjà dire « fermé ».
	 * Hypothèse : le sélecteur ne fait pas `stopPropagation` sur Échap. S'il le faisait, ce drapeau
	 * resterait vrai et avalerait le premier Échap suivant.
	 */
	let escapeClosesList = false;

	function onKeydownCapture(e: KeyboardEvent): void {
		escapeClosesList =
			e.key === 'Escape' &&
			e.target instanceof HTMLElement &&
			e.target.getAttribute('aria-expanded') === 'true';
	}

	function onKeydown(e: KeyboardEvent): void {
		if (e.key !== 'Escape') return;
		e.stopPropagation();
		if (escapeClosesList) {
			escapeClosesList = false;
			return;
		}
		onCancel();
	}
</script>

<div
	bind:this={root}
	role="group"
	tabindex="-1"
	aria-labelledby={`gap-panel-title-${txId}`}
	class="rounded border border-border bg-surface p-3 text-sm"
	data-testid="gap-panel"
	onkeydowncapture={onKeydownCapture}
	onkeydown={onKeydown}
>
	<h3 id={`gap-panel-title-${txId}`} class="mb-1 font-medium">
		{i18nMsg('reconciliation-gap-panel-title', 'Traiter l’écart')}
	</h3>
	{#if candidate}
		<p>
			{candidate.contactName ?? ''}
			{#if candidate.invoiceNumber}· {candidate.invoiceNumber}{/if}
		</p>
	{/if}
	{#if notice}
		<p class="text-text-muted">{notice}</p>
	{/if}

	{#if panelCase?.kind === 'window'}
		<p class="mt-2" data-testid="gap-panel-window" id={`gap-panel-block-${txId}`}>
			{i18nMsg(
				'reconciliation-gap-panel-window',
				'Kesh ne traite pas cet écart ici (montants illisibles, ou frais de rappel payés en partie) : réglez cette facture par « Régler des factures… » ou rejetez la ligne.',
			)}
		</p>
	{:else if panelCase?.kind === 'account'}
		<div class="mt-2">
			<label class="mb-1 block text-xs text-text-muted" for={`gap-panel-account-${txId}`}>
				{i18nMsg('reconciliation-group-account-label', 'Compte de l’écart')}
			</label>
			<AccountAutocomplete
				id={`gap-panel-account-${txId}`}
				accounts={offered}
				value={accountId}
				onSelect={(id) => (choice = selectAccount(id))}
				allowClear={true}
				excludeForeignCurrency={true}
				describedBy={hint ? `gap-panel-hint-${txId}` : undefined}
			/>
			{#if hint}
				<p class="mt-1 text-text-muted" id={`gap-panel-hint-${txId}`} data-testid="gap-panel-hint">{hint}</p>
			{/if}
			<p class="mt-2">
				{i18nMsg('reconciliation-gap-panel-settles', 'La facture sera soldée ; l’écart va au compte choisi.')}
			</p>
		</div>
	{:else if panelCase?.kind === 'loss'}
		<div class="mt-2" data-testid="gap-panel-loss">
			<!-- Revue de code P2, M2 — sans compte de pertes désigné, la phrase du compte manquant la remplace. -->
			{#if ctx?.designated.badDebtAccountId != null}
				<p data-testid="gap-panel-loss-notice">
					{i18nMsg(
						'reconciliation-group-loss-notice',
						'La facture sera soldée : { $amount } en perte sur débiteur, au compte { $account }.',
						{ amount: formatUnits(-gap), account: accountLabel(ctx.designated.badDebtAccountId) },
					)}
				</p>
			{/if}
			<p class="text-text-muted">
				{i18nMsg('reconciliation-group-loss-vat', 'La TVA due est corrigée au prorata des taux de la facture.')}
			</p>
		</div>
	{/if}

	{#if blockText}
		<p class="mt-2 text-text-muted" id={`gap-panel-block-${txId}`} data-testid="gap-panel-block">{blockText}</p>
	{/if}

	<div class="mt-3 flex gap-2">
		<button
			type="button"
			class="rounded bg-primary px-3 py-1 text-white disabled:opacity-50"
			disabled={!canConfirm}
			aria-describedby={blockText || panelCase?.kind === 'window' ? `gap-panel-block-${txId}` : undefined}
			onclick={confirm}
			data-testid="gap-panel-confirm"
		>
			{i18nMsg('reconciliation-gap-panel-confirm', 'Confirmer')}
		</button>
		<button
			type="button"
			class="rounded border border-text px-3 py-1"
			onclick={onCancel}
			data-testid="gap-panel-cancel"
		>
			{i18nMsg('reconciliation-group-cancel', 'Annuler')}
		</button>
	</div>
</div>
