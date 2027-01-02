<!--
  @component
  Story 116-2a (#223, AC-8) — le panneau d'un loyer payé en moins, sous sa ligne de la liste des
  propositions : garder le reste dû ou l'abandonner (`RentRestQuestion`). Le geste est celui du choix
  d'une facture (`InvoiceChoicePanel`) : cocher ne valide pas, *Traiter l'écart* rend la réponse
  (`onConfirm`), rien n'est envoyé ; *Annuler* ou Échap ne change rien, et l'appelant place le focus.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { Button } from '$lib/components/ui/button';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { ReconciliationProposal } from './reconciliation.types';
	import { accountLabelOf, prefillAccount, type RestAnswer } from './group-settlement';
	import {
		proposalFamily,
		proposalGap,
		proposalGapDecomposition,
		restArgs,
		type GapTreatmentChoice,
		type RentSettings,
	} from './proposal-gap';
	import RentRestQuestion from './RentRestQuestion.svelte';

	type Props = {
		proposal: ReconciliationProposal;
		settings: RentSettings;
		// fx-filtre-comptes : exempté — aucun sélecteur de compte : `prefillAccount` filtre la liste
		// (`counterpartyAccounts`, sans les comptes en devise), qui sert ensuite à nommer le compte retenu.
		accounts: AccountResponse[];
		bankLedgerAccountId: number | null;
		/** La réponse déjà donnée (*Modifier*), ou `null`. */
		initial: GapTreatmentChoice | null;
		onConfirm: (choice: GapTreatmentChoice) => void;
		onCancel: () => void;
	};
	let { proposal, settings, accounts, bankLedgerAccountId, initial, onConfirm, onCancel }: Props = $props();

	// svelte-ignore state_referenced_locally
	let answer = $state<RestAnswer | null>(
		initial === null ? null : initial.kind === 'account' ? 'drop' : 'keep',
	);
	let root = $state<HTMLElement | null>(null);

	const id = $derived(`rent-rest-${proposal.bankTransactionId}`);
	const args = $derived(restArgs(proposalGap(proposal)));
	const gap = $derived(proposalGapDecomposition(proposal)?.gap ?? 0n);
	/** Le compte de l'abandon : celui des différences d'arrondi, s'il est utilisable. */
	const accountId = $derived(
		prefillAccount(
			proposalFamily(proposal),
			gap,
			settings?.designated ?? null,
			settings?.threshold,
			accounts,
			bankLedgerAccountId,
		),
	);
	const ready = $derived(answer === 'keep' || (answer === 'drop' && accountId !== null));

	onMount(() => {
		const radios = [...(root?.querySelectorAll<HTMLInputElement>('input[type="radio"]') ?? [])];
		(radios.find((r) => r.checked) ?? radios[0])?.focus();
	});

	function onKeydown(e: KeyboardEvent): void {
		if (e.key !== 'Escape') return;
		e.stopPropagation();
		onCancel();
	}

	function confirm(): void {
		if (answer === 'keep') onConfirm({ kind: 'partial', gap });
		else if (answer === 'drop' && accountId !== null) {
			onConfirm({ kind: 'account', gap, accountId, accountLabel: accountLabelOf(accounts, accountId) });
		}
	}
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	bind:this={root}
	class="rounded border border-border bg-surface p-3"
	data-testid="rent-rest-panel"
	onkeydown={onKeydown}
>
	{#if args}
		<RentRestQuestion
			{id}
			{...args}
			value={answer}
			onSelect={(a) => (answer = a)}
			dropAccount={accountId === null ? (accounts.length === 0 ? undefined : null) : accountLabelOf(accounts, accountId)}
			abandonedCount={proposal.candidates[0]?.leaseAbandonedCount}
		/>
	{/if}
	<div class="mt-3 flex justify-end gap-2">
		<Button variant="outline" size="sm" onclick={onCancel} data-testid="rent-rest-cancel">
			{i18nMsg('reconciliation-group-cancel', 'Annuler')}
		</Button>
		<Button
			size="sm"
			disabled={!ready}
			aria-describedby={ready ? undefined : `${id}-legend`}
			onclick={confirm}
			data-testid="rent-rest-confirm"
		>
			{i18nMsg('reconciliation-gap-treat', 'Traiter l’écart')}
		</Button>
	</div>
</div>
