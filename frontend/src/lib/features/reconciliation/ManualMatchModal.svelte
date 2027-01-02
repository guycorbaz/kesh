<!--
  Story 8-5a-base FR45 — dialogue « Écriture manuelle » (geste rebaptisé par la 34-3).

  Permet à un Comptable de passer une bank_transaction `pending`
  en comptabilité, sans facture, en sélectionnant un compte de
  contrepartie + description + valueDate optionnel. Le compte ledger
  banque est résolu **serveur-side** via `bank_account.journal_account_id`
  (foundation 8-5a-zero) — donc PAS de field `bankLedgerAccountId`
  dans le body API.

  Story 34-3 (#967, AC-2) : tout compte actif et imputable est proposé, de
  toute classe (intérêts reçus, virement vers un autre compte, apport privé,
  achat de marchandise…), sauf le compte comptable du compte bancaire
  (`bankLedgerAccountId`, résolu par le parent ; Story 15-6d, #524) — règle
  partagée avec *Éclater*, `counterpartyAccounts`. Le serveur refuse de toute
  façon une telle contrepartie. Un compte au rôle débiteurs ou créanciers
  appelle un avis non bloquant (`CounterpartyClaimNotice`, AC-4).

  Gestion erreur 412 BANK_ACCOUNT_NOT_CONFIGURED : affiche un message
  + lien vers `/bank-accounts` pour configurer le journal_account_id
  manquant.

  #2370 : une écriture semblable passée depuis la lecture de la ligne (409
  RECONCILIATION_POSSIBLY_ALREADY_BOOKED) ferme la fenêtre après un toast, et fait relire la liste.
-->
<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	// v0172-correctifs (#880) : date de la transaction en forme suisse.
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { formatAmountString } from '$lib/features/open-items/open-items-labels';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import type { ReconciliationProposal } from './reconciliation.types';
	import { manualMatchTransaction } from './reconciliation.api';
	import { seenEntryIds } from './already-booked';
	import { failedProposalLabel } from './failed-proposal-label';
	import { counterpartyAccounts, keepOfferedCounterparty } from './reconciliation-counterparties';
	import CounterpartyClaimNotice from './CounterpartyClaimNotice.svelte';

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		bankAccountId: number;
		proposal: ReconciliationProposal | null;
		/** Pré-chargé par le parent (pas de fetch dans la modal pour
		 *  éviter une double-requête à chaque ouverture). */
		accounts: AccountResponse[];
		/**
		 * Story 15-6d (AC4, #524) — compte comptable du compte bancaire, écarté des
		 * contreparties proposées (l'écriture `D banque / C banque` serait nulle). `null`
		 * (défaut) : aucun filtrage — la garde serveur refuse en 400 `VALIDATION_ERROR`.
		 */
		bankLedgerAccountId?: number | null;
		onSuccess: () => void;
		/** #2370 (D4) — la fenêtre s'est fermée sur un refus de la transaction : relire la liste. */
		onStale: () => void;
	};

	let {
		open,
		onOpenChange,
		bankAccountId,
		proposal,
		accounts,
		bankLedgerAccountId = null,
		onSuccess,
		onStale,
	}: Props = $props();

	const MAX_DESCRIPTION_LEN = 200;

	let counterpartyId = $state<number | null>(null);
	let description = $state('');
	let valueDate = $state<string>('');
	let projectId = $state<number | null>(null);
	let submitting = $state(false);
	let errorMsg = $state<string>('');
	let bankNotConfigured = $state(false);

	// Story 19-5 — projets analytiques pour le tag document-level.
	let projects = $state<ProjectResponse[]>([]);
	$effect(() => {
		listProjects()
			.then((p) => (projects = p))
			.catch(() => (projects = []));
	});

	// Story 34-3 (AC-2) : tout compte actif et imputable, sauf celui de la banque,
	// écarté par son identifiant (Story 15-6d, AC4). Règle partagée avec *Éclater*.
	const filteredAccounts = $derived(counterpartyAccounts(accounts, bankLedgerAccountId));

	// Story 35-7 (#1000, D1) : un compte que le dialogue ne propose plus — celui de la banque,
	// choisi avant que le parent l'ait identifié — est retiré de la sélection. Sans quoi le champ
	// s'affichait vide pendant que l'identifiant partait au serveur. N'écrit que si la valeur
	// change.
	$effect(() => {
		const kept = keepOfferedCounterparty(counterpartyId, accounts, bankLedgerAccountId);
		if (kept !== counterpartyId) counterpartyId = kept;
	});

	// Reset à l'ouverture + pré-remplissage valueDate depuis tx.
	$effect(() => {
		if (open && proposal) {
			counterpartyId = null;
			description = '';
			projectId = null;
			errorMsg = '';
			bankNotConfigured = false;
			// P-M7 Pass 1 code review : `valueDate` est désormais exposé
			// par GET /proposals (champ optionnel sur TransactionSummary).
			// Si null, fallback bookingDate (cohérent comportement
			// historique pré-Pass-1).
			valueDate = proposal.transaction.valueDate ?? proposal.transaction.bookingDate;
		}
	});

	const clientError = $derived.by(() => {
		if (!proposal) return i18nMsg('reconciliation-manual-error-no-proposal', 'Aucune transaction sélectionnée');
		if (counterpartyId === null) {
			return i18nMsg(
				'reconciliation-manual-error-counterparty-required',
				'Compte de contrepartie obligatoire',
			);
		}
		if (description.length > MAX_DESCRIPTION_LEN) {
			return i18nMsg(
				'reconciliation-manual-error-description-too-long',
				'Description trop longue (max { $max } caractères)',
				{ max: MAX_DESCRIPTION_LEN },
			);
		}
		return '';
	});

	async function handleConfirm() {
		if (clientError || !proposal || counterpartyId === null) return;
		submitting = true;
		errorMsg = '';
		bankNotConfigured = false;
		try {
			await manualMatchTransaction(
				bankAccountId,
				proposal.bankTransactionId,
				counterpartyId,
				description || undefined,
				valueDate || undefined,
				projectId,
				seenEntryIds(proposal),
			);
			onSuccess();
			onOpenChange(false);
		} catch (e) {
			// P-H1 Pass 1 code review : `apiClient` throw des objets `ApiError`
			// plain (interface, pas `class extends Error`), donc la détection
			// par `e instanceof Error` + `String(e).includes(...)` ne marchait
			// jamais (toujours `[object Object]`). On utilise le type guard
			// dédié `isApiError` qui inspecte les champs `code` + `status`.
			// Story 28-2 (#520) : tout le reste passe par `errorMessageOf`
			// (`$lib/shared/utils/error-message`).
			if (isApiError(e) && e.code === 'BANK_ACCOUNT_NOT_CONFIGURED') {
				bankNotConfigured = true;
				errorMsg = e.message;
			} else if (isApiError(e) && e.code === 'RECONCILIATION_POSSIBLY_ALREADY_BOOKED') {
				// #2370 (D4) — la ligne relue porte l'avertissement ; le geste se refait par la confirmation.
				toast.error(failedProposalLabel(e.code, e.details));
				onOpenChange(false);
				onStale();
			} else {
				errorMsg = errorMessageOf(e);
			}
		} finally {
			submitting = false;
		}
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<!-- Pas de fermeture pendant l'envoi (Échap, clic à côté, croix), comme *Annuler* : une autre
	     fenêtre ouverte entre-temps serait fermée par la fin de cet envoi (#1417). -->
	<Dialog.Content
		data-testid="manual-match-modal"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('reconciliation-manual-modal-title', 'Écriture manuelle')}
			</Dialog.Title>
		</Dialog.Header>

		{#if proposal}
			<div class="text-sm text-text-muted">
				<span data-testid="manual-match-tx-summary">
					{formatSwissDate(proposal.transaction.bookingDate)} — {formatAmountString(proposal.transaction.amount)}
					{proposal.transaction.currency}
				</span>
			</div>

			<div class="mt-2">
				<label class="mb-1 block text-xs text-text-muted" for="manual-match-counterparty">
					{i18nMsg('reconciliation-manual-counterparty-label', 'Compte de contrepartie')}
				</label>
				<AccountAutocomplete
					id="manual-match-counterparty"
					ariaLabel={i18nMsg('reconciliation-manual-counterparty-label', 'Compte de contrepartie')}
					accounts={filteredAccounts}
					value={counterpartyId}
					onSelect={(id) => (counterpartyId = id)}
					disabled={submitting}
				/>
				<CounterpartyClaimNotice
					accounts={filteredAccounts}
					accountId={counterpartyId}
					transactionAmount={proposal.transaction.amount}
				/>
			</div>

			<div class="mt-2">
				<label class="mb-1 block text-xs text-text-muted" for="manual-match-description">
					{i18nMsg('reconciliation-manual-description-label', 'Description')}
				</label>
				<Input
					id="manual-match-description"
					data-testid="manual-match-description-input"
					bind:value={description}
					placeholder={i18nMsg(
						'reconciliation-manual-description-placeholder',
						'Frais bancaires mai',
					)}
					disabled={submitting}
				/>
			</div>

			<div class="mt-2">
				<label class="mb-1 block text-xs text-text-muted" for="manual-match-value-date">
					{i18nMsg('reconciliation-manual-value-date-label', 'Date de valeur')}
				</label>
				<Input
					id="manual-match-value-date"
					data-testid="manual-match-value-date-input"
					type="date"
					bind:value={valueDate}
					disabled={submitting}
				/>
			</div>

			{#if projects.length > 0}
				<div class="mt-2">
					<label class="mb-1 block text-xs text-text-muted" for="manual-match-project">
						{i18nMsg('reconciliation-manual-project-label', 'Compte analytique (optionnel)')}
					</label>
					<select
						id="manual-match-project"
						class="w-full rounded border border-border px-2 py-1 text-sm"
						data-testid="manual-match-project"
						bind:value={projectId}
						disabled={submitting}
					>
						<option value={null}>{i18nMsg('reconciliation-manual-project-none', '— Aucun')}</option>
						{#each projects.filter((p) => p.parentId === null) as root (root.id)}
							<option value={root.id}>{root.code} — {root.name}</option>
							{#each projects.filter((c) => c.parentId === root.id) as child (child.id)}
								<option value={child.id}>&nbsp;&nbsp;↳ {child.code} — {child.name}</option>
							{/each}
						{/each}
					</select>
				</div>
			{/if}

			{#if bankNotConfigured}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="manual-match-bank-not-configured"
				>
					{i18nMsg(
						'reconciliation-manual-bank-account-not-configured',
						"Le compte bancaire n'est pas configuré. Configurer le compte comptable lié dans /bank-accounts.",
					)}
					<a class="underline" href="/bank-accounts">/bank-accounts</a>
				</div>
			{:else if clientError}
				<div class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive">
					{clientError}
				</div>
			{:else if errorMsg}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
					data-testid="manual-match-error"
				>
					{errorMsg}
				</div>
			{/if}
		{/if}

		<Dialog.Footer>
			<Button
				variant="outline"
				onclick={() => onOpenChange(false)}
				disabled={submitting}
				data-testid="manual-match-cancel"
			>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				onclick={handleConfirm}
				disabled={submitting || !!clientError}
				data-testid="manual-match-submit"
			>
				{i18nMsg('reconciliation-manual-submit', "Passer l'écriture")}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
