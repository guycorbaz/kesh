<!--
  Story tva4b-5 (AC-3, AC-4, AC-7, C-5-15) — le dialogue de comptabilisation : l'aperçu de
  l'écriture de décompte telle que servie (libellé, lignes, totaux, sens, avertissements, blocages,
  delta d'un rectificatif ou d'une concordance), et ses deux champs (date, compte d'arrondi). Aucun
  montant calculé ici, aucune règle de date ni de compte : un changement de champ est rendu au
  panneau, qui relit l'aperçu au serveur (C-5-9). Le panneau décide aussi si *Confirmer* est actif.

  Deux champs : un dialogue (règle d'interface C-0-18, C-5-15). La liste des comptes se lit ici,
  seulement quand la proposition porte un écart d'arrondi.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import VatReturnNotices from './VatReturnNotices.svelte';
	import { vatReturnPayablePhrase, vatReturnServedNoticeLabel } from './vat-returns-labels';
	import { isNonZeroDelta } from './vat-returns-correction';
	import type { VatSettlementProposal } from './vat-returns.types';

	interface Props {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		/** La dernière proposition lue et valide. */
		proposal: VatSettlementProposal;
		/** La date en cours de saisie (`AAAA-MM-JJ`, vide possible). */
		date: string;
		/** Le compte d'arrondi choisi (`null` : aucun). */
		roundingAccountId: number | null;
		onDateChange: (value: string) => void;
		onRoundingChange: (id: number | null) => void;
		/** Un aperçu est en vol, ou l'envoi est en cours. */
		busy: boolean;
		submitting: boolean;
		canConfirm: boolean;
		/** Le refus de forme de l'aperçu, sous la date (AC-7). */
		dateError: string | null;
		/** Le refus de forme de l'aperçu qui nomme le compte d'arrondi, sous ce champ (AC-7). */
		roundingError?: string | null;
		/** Le refus d'un geste, dans le dialogue. */
		errorMsg: string | null;
		/** Le refus porte sur le compte de décompte : lien *Plan comptable*. */
		errorAccountsLink: boolean;
		/** La proposition a changé (`PROPOSAL_CHANGED`). */
		infoMsg: string | null;
		onConfirm: () => void;
	}

	let {
		open,
		onOpenChange,
		proposal,
		date,
		roundingAccountId,
		onDateChange,
		onRoundingChange,
		busy,
		submitting,
		canConfirm,
		dateError,
		roundingError = null,
		errorMsg,
		errorAccountsLink,
		infoMsg,
		onConfirm,
	}: Props = $props();

	const ACCOUNT_MISSING = 'VAT_SETTLEMENT_ACCOUNT_MISSING';

	let accounts = $state<AccountResponse[]>([]);
	let accountsError = $state(false);
	let accountsLoaded = false;

	function loadAccounts(): void {
		accountsError = false;
		fetchAccounts().then(
			(a) => {
				accounts = a;
				accountsLoaded = true;
			},
			() => {
				accountsError = true;
			},
		);
	}

	// La liste des comptes, une fois par ouverture, seulement s'il y a un écart d'arrondi.
	$effect(() => {
		const besoin = open && proposal.rounding !== null;
		untrack(() => {
			if (!open) accountsLoaded = false;
			else if (besoin && !accountsLoaded) loadAccounts();
		});
	});

	const isDelta = $derived(proposal.basis === 'correction' || proposal.basis === 'annual');
	const blockedOnAccount = $derived(proposal.blockers.some((b) => b.code === ACCOUNT_MISSING));

	/** Un montant d'une ligne : vide s'il est nul (une ligne n'a qu'un côté). */
	function cote(v: string): string {
		return isNonZeroDelta(v) ? formatReportAmount(v) : '';
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<Dialog.Content
		class="max-w-3xl"
		data-testid="vat-return-settle-dialog"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-returns-settlement-dialog-title', 'Comptabiliser le décompte')}</Dialog.Title>
			<Dialog.Description>
				{i18nMsg(
					'vat-returns-settlement-dialog-description',
					'Kesh propose l’écriture de décompte ci-dessous ; vérifiez-la, puis confirmez.',
				)}
			</Dialog.Description>
		</Dialog.Header>

		<div class="space-y-3 text-sm">
			<p class="font-medium" data-testid="vat-return-settle-label">{proposal.label}</p>

			<table class="w-full text-sm">
				<thead>
					<tr class="border-b text-left">
						<th class="py-1">{i18nMsg('vat-returns-settlement-col-account', 'Compte')}</th>
						<th class="py-1 text-right">{i18nMsg('vat-returns-settlement-col-debit', 'Débit')}</th>
						<th class="py-1 text-right">{i18nMsg('vat-returns-settlement-col-credit', 'Crédit')}</th>
					</tr>
				</thead>
				<tbody>
					{#each proposal.lines as l, i (`${l.accountId}-${l.kind}-${i}`)}
						<tr class="border-b" data-testid="vat-return-settle-line" data-kind={l.kind}>
							<td class="py-1">
								<span class="font-mono">{l.accountNumber}</span>
								{l.accountName}
								{#if l.kind === 'previous'}
									<span class="text-xs text-muted-foreground">
										({i18nMsg('vat-returns-settlement-line-previous', 'ancien compte : contre-passé')})</span
									>
								{/if}
							</td>
							<td class="py-1 text-right tabular-nums">{cote(l.debit)}</td>
							<td class="py-1 text-right tabular-nums">{cote(l.credit)}</td>
						</tr>
					{/each}
				</tbody>
				<tfoot>
					<tr class="font-medium" data-testid="vat-return-settle-totals">
						<td class="py-1">{i18nMsg('vat-returns-settlement-total', 'Total')}</td>
						<td class="py-1 text-right tabular-nums">{formatReportAmount(proposal.totals.debit)}</td>
						<td class="py-1 text-right tabular-nums">{formatReportAmount(proposal.totals.credit)}</td>
					</tr>
				</tfoot>
			</table>

			<p data-testid="vat-return-settle-amount">
				{i18nMsg('vat-returns-settlement-balance', 'Solde au compte de décompte : { $amount }', {
					amount: vatReturnPayablePhrase(proposal.settlementAmount),
				})}
			</p>

			{#if isDelta}
				<div class="rounded border bg-muted/30 p-2" data-testid="vat-return-settle-delta">
					{#if proposal.previousEntries.length > 0}
						<p>{i18nMsg('vat-returns-settlement-delta-intro', 'Seul l’écart est comptabilisé :')}</p>
						<ul class="list-disc pl-5">
							{#each proposal.previousEntries as e (e.entryId)}
								<li>
									{i18nMsg(
										'vat-returns-settlement-delta-previous',
										'la version { $revision } a déjà été comptabilisée par l’écriture n° { $number } du { $date }.',
										{ revision: e.revision, number: e.entryNumber, date: formatSwissDate(e.entryDate) },
									)}
									<a class="text-primary underline" href="/journal-entries/{e.entryId}" target="_blank" rel="noopener"
										>{i18nMsg('vat-returns-settlement-entry-link', 'Voir l’écriture de décompte')}</a
									>
								</li>
							{/each}
						</ul>
					{:else if proposal.basis === 'annual'}
						<p>
							{i18nMsg(
								'vat-returns-settlement-delta-annual',
								'Seul l’écart est comptabilisé : la concordance ne porte que les différences de l’année avec les décomptes déposés.',
							)}
						</p>
					{:else}
						<p>
							{i18nMsg(
								'vat-returns-settlement-delta-none',
								'Aucune version précédente n’est comptabilisée : cette écriture porte le décompte entier.',
							)}
						</p>
					{/if}
				</div>
			{/if}

			<div class="space-y-1">
				<label class="font-medium" for="vat-return-settle-date">{i18nMsg('vat-returns-settlement-date', 'Date de l’écriture')}</label>
				<input
					id="vat-return-settle-date"
					type="date"
					class="rounded border px-2 py-1"
					value={date}
					disabled={submitting}
					onchange={(e) => onDateChange((e.currentTarget as HTMLInputElement).value)}
					aria-invalid={dateError !== null}
					aria-describedby={dateError !== null ? 'vat-return-settle-date-error' : undefined}
					data-testid="vat-return-settle-date"
				/>
				{#if dateError !== null}
					<p id="vat-return-settle-date-error" class="text-xs text-destructive" data-testid="vat-return-settle-date-error">
						{dateError}
					</p>
				{/if}
			</div>

			{#if proposal.rounding}
				<div class="space-y-1" data-testid="vat-return-settle-rounding">
					<p class="font-medium">
						{i18nMsg('vat-returns-settlement-rounding', 'Écart d’arrondi : { $amount }', {
							amount: formatReportAmount(proposal.rounding.amount),
						})}
					</p>
					<AccountAutocomplete
						{accounts}
						value={roundingAccountId}
						loadError={accountsError}
						onRetry={loadAccounts}
						disabled={submitting}
						ariaLabel={i18nMsg('vat-returns-settlement-rounding-account', 'Compte d’arrondi')}
						placeholder={i18nMsg('vat-returns-settlement-rounding-account', 'Compte d’arrondi')}
						onSelect={(id) => onRoundingChange(id)}
					/>
					{#if roundingError !== null}
						<p class="text-xs text-destructive" role="alert" data-testid="vat-return-settle-rounding-error">{roundingError}</p>
					{/if}
				</div>
			{/if}

			<VatReturnNotices
				notices={proposal.warnings}
				label={vatReturnServedNoticeLabel}
				testId="vat-return-settle-warnings"
				itemTestId="vat-return-settle-warning"
			/>
			<VatReturnNotices
				notices={proposal.blockers}
				label={vatReturnServedNoticeLabel}
				alert
				testId="vat-return-settle-blockers"
				itemTestId="vat-return-settle-blocker"
			/>
			{#if blockedOnAccount}
				<p>
					<a class="text-primary underline" href="/accounts" data-testid="vat-return-settle-accounts-link"
						>{i18nMsg('vat-returns-settlement-accounts-link', 'Plan comptable')}</a
					>
				</p>
			{/if}

			{#if infoMsg}
				<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-return-settle-info">{infoMsg}</p>
			{/if}
			{#if errorMsg}
				<div class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-destructive" role="alert" data-testid="vat-return-settle-error">
					{errorMsg}
					{#if errorAccountsLink}
						<a class="ml-1 text-primary underline" href="/accounts" data-testid="vat-return-settle-error-accounts-link"
							>{i18nMsg('vat-returns-settlement-accounts-link', 'Plan comptable')}</a
						>
					{/if}
				</div>
			{/if}
		</div>

		<Dialog.Footer>
			<Button variant="outline" onclick={() => onOpenChange(false)} disabled={submitting} data-testid="vat-return-settle-close">
				{i18nMsg('vat-returns-cancel', 'Annuler')}
			</Button>
			<Button onclick={onConfirm} disabled={!canConfirm || busy || submitting} data-testid="vat-return-settle-confirm">
				{i18nMsg('vat-returns-settlement-confirm', 'Confirmer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
