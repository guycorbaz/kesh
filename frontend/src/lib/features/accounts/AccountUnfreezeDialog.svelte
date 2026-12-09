<!--
  Story 88-1a (AC-9) — Dialogue « Lever le gel… » d'un compte (Administrateur seul).

  Pour chaque borne posée : garder, reculer au… (date au plus tard la veille de la
  borne courante et du jour de Zurich) ou retirer ; un motif obligatoire. Émet
  `onConfirm(corps)` ; le parent appelle l'API et rend le refus du serveur par
  `errorMsg`.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import {
		buildUnfreezeRequest,
		dateOutOfRange,
		moveBackMax,
		unfreezeChoiceReady,
		type UnfreezeChoice,
	} from './freeze';
	import type { AccountResponse, UnfreezeAccountRequest } from './accounts.types';

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		account: AccountResponse | null;
		/** Le jour de Zurich, `AAAA-MM-JJ`. */
		today: string;
		submitting?: boolean;
		errorMsg?: string;
		onConfirm: (req: UnfreezeAccountRequest) => void;
	};

	let {
		open,
		onOpenChange,
		account,
		today,
		submitting = false,
		errorMsg = '',
		onConfirm,
	}: Props = $props();

	let full = $state<UnfreezeChoice>({ mode: 'keep', date: '' });
	let amounts = $state<UnfreezeChoice>({ mode: 'keep', date: '' });
	let motif = $state('');

	// La saisie est réinitialisée à chaque ouverture.
	$effect(() => {
		if (open) {
			full = { mode: 'keep', date: '' };
			amounts = { mode: 'keep', date: '' };
			motif = '';
		}
	});

	/** Les bornes posées, dans l'ordre d'affichage. */
	let rows = $derived(
		[
			{
				key: 'full' as const,
				current: account?.frozenFullThrough,
				label: (date: string) =>
					i18nMsg('accounts-unfreeze-full-label', "Gel complet, jusqu'au { $date }", { date }),
			},
			{
				key: 'amounts' as const,
				current: account?.frozenAmountsThrough,
				label: (date: string) =>
					i18nMsg('accounts-unfreeze-amounts-label', "Gel des montants, jusqu'au { $date }", {
						date,
					}),
			},
		].filter((r): r is typeof r & { current: string } => !!r.current),
	);

	/** Une date de recul saisie hors de sa limite (strictement avant la borne et le jour). */
	function outOfRange(key: 'full' | 'amounts'): boolean {
		const row = rows.find((r) => r.key === key);
		const choice = choiceOf(key);
		if (!row || choice.mode !== 'moveBack') return false;
		return dateOutOfRange(choice.date, undefined, moveBackMax(row.current, today));
	}

	let ready = $derived(
		motif.trim() !== '' &&
			!outOfRange('full') &&
			!outOfRange('amounts') &&
			(full.mode !== 'keep' || amounts.mode !== 'keep') &&
			unfreezeChoiceReady(full) &&
			unfreezeChoiceReady(amounts),
	);

	/** Le choix d'une borne, par sa clé. */
	function choiceOf(key: 'full' | 'amounts'): UnfreezeChoice {
		return key === 'full' ? full : amounts;
	}

	function setChoice(key: 'full' | 'amounts', patch: Partial<UnfreezeChoice>) {
		if (key === 'full') full = { ...full, ...patch };
		else amounts = { ...amounts, ...patch };
	}

	function handleConfirm() {
		if (!ready || submitting) return;
		onConfirm(buildUnfreezeRequest(full, amounts, motif));
	}

	const MODES = ['keep', 'moveBack', 'remove'] as const;
	const MODE_TESTID: Record<(typeof MODES)[number], string> = {
		keep: 'keep',
		moveBack: 'move-back',
		remove: 'remove',
	};

	function modeLabel(mode: (typeof MODES)[number]): string {
		if (mode === 'keep') return i18nMsg('accounts-unfreeze-keep', 'Garder');
		if (mode === 'moveBack') return i18nMsg('accounts-unfreeze-move-back', 'Reculer au…');
		return i18nMsg('accounts-unfreeze-remove', 'Retirer');
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<Dialog.Content
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('accounts-unfreeze-title', 'Lever le gel du compte { $number }', {
					number: account?.number ?? '',
				})}
			</Dialog.Title>
			<Dialog.Description>
				{i18nMsg(
					'accounts-unfreeze-description',
					"Lever un gel rend de nouveau modifiables les lignes du compte. Le motif est inscrit au journal d'audit.",
				)}
			</Dialog.Description>
		</Dialog.Header>

		<div class="flex flex-col gap-4">
			{#each rows as row (row.key)}
				{@const choice = choiceOf(row.key)}
				<fieldset class="space-y-1" data-testid="account-unfreeze-{row.key}">
					<legend class="mb-1 text-sm font-medium text-text">
						{row.label(formatSwissDate(row.current))}
					</legend>
					<div class="flex flex-wrap gap-4">
						{#each MODES as mode (mode)}
							<label class="flex items-center gap-2 text-sm">
								<input
									type="radio"
									name="account-unfreeze-{row.key}"
									value={mode}
									checked={choice.mode === mode}
									disabled={submitting}
									onchange={() => setChoice(row.key, { mode })}
									data-testid="account-unfreeze-{row.key}-{MODE_TESTID[mode]}"
								/>
								{modeLabel(mode)}
							</label>
						{/each}
					</div>
					{#if choice.mode === 'moveBack'}
						<label class="sr-only" for="account-unfreeze-{row.key}-date">
							{i18nMsg('accounts-unfreeze-date-label', 'Nouvelle borne')}
						</label>
						<Input
							id="account-unfreeze-{row.key}-date"
							type="date"
							value={choice.date}
							oninput={(e: Event) =>
								setChoice(row.key, { date: (e.currentTarget as HTMLInputElement).value })}
							max={moveBackMax(row.current, today)}
							disabled={submitting}
							data-testid="account-unfreeze-{row.key}-date"
						/>
						{#if outOfRange(row.key)}
							<p class="text-xs text-destructive" data-testid="account-unfreeze-{row.key}-out-of-range">
								{i18nMsg(
									'accounts-unfreeze-out-of-range',
									"La nouvelle borne doit précéder la borne actuelle et aujourd'hui.",
								)}
							</p>
						{/if}
					{/if}
				</fieldset>
			{/each}

			<div>
				<label class="text-sm font-medium text-text" for="account-unfreeze-motif">
					{i18nMsg('accounts-unfreeze-motif-label', 'Motif (obligatoire)')}
				</label>
				<Input
					id="account-unfreeze-motif"
					bind:value={motif}
					disabled={submitting}
					autocomplete="off"
					data-testid="account-unfreeze-motif"
				/>
			</div>
		</div>

		{#if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="account-unfreeze-error"
			>
				{errorMsg}
			</div>
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={() => onOpenChange(false)} disabled={submitting}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				onclick={handleConfirm}
				disabled={submitting || !ready}
				data-testid="account-unfreeze-confirm"
			>
				{i18nMsg('accounts-unfreeze-confirm', 'Lever le gel')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
