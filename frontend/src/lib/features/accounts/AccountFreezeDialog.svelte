<!--
  Story 88-1a (AC-9) — Dialogue « Geler… » d'un compte du plan comptable.

  Deux champs de date facultatifs, vides à l'ouverture : le gel complet et le gel des
  montants. Chacun porte un `max` à la veille du jour de Zurich et, s'il y a une borne
  courante, un `min` à son lendemain (confort de saisie : le refus qui fait autorité
  reste celui du serveur). Émet `onConfirm(corps)` avec les seuls champs saisis ; le
  parent appelle l'API et rend le refus du serveur par `errorMsg`.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { buildFreezeRequest, dateOutOfRange, freezeFieldBounds } from './freeze';
	import type { AccountResponse, FreezeAccountRequest } from './accounts.types';

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		account: AccountResponse | null;
		/** Le jour de Zurich, `AAAA-MM-JJ`. */
		today: string;
		submitting?: boolean;
		errorMsg?: string;
		onConfirm: (req: FreezeAccountRequest) => void;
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

	let fullThrough = $state('');
	let amountsThrough = $state('');

	// La saisie est réinitialisée à chaque ouverture.
	$effect(() => {
		if (open) {
			fullThrough = '';
			amountsThrough = '';
		}
	});

	let fullBounds = $derived(freezeFieldBounds(account?.frozenFullThrough, today));
	let amountsBounds = $derived(freezeFieldBounds(account?.frozenAmountsThrough, today));
	let request = $derived(buildFreezeRequest({ fullThrough, amountsThrough }));
	let nothing = $derived(Object.keys(request).length === 0);
	let fullOut = $derived(dateOutOfRange(fullThrough, fullBounds.min, fullBounds.max));
	let amountsOut = $derived(dateOutOfRange(amountsThrough, amountsBounds.min, amountsBounds.max));

	function handleConfirm() {
		if (nothing || fullOut || amountsOut || submitting) return;
		onConfirm(request);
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
				{i18nMsg('accounts-freeze-title', 'Geler le compte { $number }', {
					number: account?.number ?? '',
				})}
			</Dialog.Title>
			<Dialog.Description>
				{i18nMsg(
					'accounts-freeze-description',
					"Les lignes de ce compte datées jusqu'à la borne ne pourront plus changer. Laissez vide la borne à ne pas toucher ; une borne déjà posée ne peut qu'avancer.",
				)}
			</Dialog.Description>
		</Dialog.Header>

		<div class="text-sm text-text-muted" data-testid="account-freeze-current">
			{#if account?.frozenFullThrough}
				<p>
					{i18nMsg('accounts-freeze-current-full', "Gel complet actuel : jusqu'au { $date }", {
						date: formatSwissDate(account.frozenFullThrough),
					})}
				</p>
			{/if}
			{#if account?.frozenAmountsThrough}
				<p>
					{i18nMsg(
						'accounts-freeze-current-amounts',
						"Gel des montants actuel : jusqu'au { $date }",
						{ date: formatSwissDate(account.frozenAmountsThrough) },
					)}
				</p>
			{/if}
			{#if !account?.frozenFullThrough && !account?.frozenAmountsThrough}
				<p>{i18nMsg('accounts-freeze-current-none', "Ce compte n'est pas gelé.")}</p>
			{/if}
		</div>

		<div class="mt-2 flex flex-col gap-4">
			<div>
				<label class="text-sm font-medium text-text" for="account-freeze-full">
					{i18nMsg('accounts-freeze-full-label', "Gel complet jusqu'au")}
				</label>
				<Input
					id="account-freeze-full"
					type="date"
					bind:value={fullThrough}
					min={fullBounds.min}
					max={fullBounds.max}
					disabled={fullBounds.disabled || submitting}
					data-testid="account-freeze-full"
				/>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'accounts-freeze-full-help',
						"Aucune ligne de ce compte datée jusqu'à cette date ne se crée, ne se modifie ni ne se supprime.",
					)}
				</p>
				{#if fullOut}
					<p class="mt-1 text-xs text-destructive" data-testid="account-freeze-full-out-of-range">
						{i18nMsg(
							'accounts-freeze-out-of-range',
							"La date doit précéder aujourd'hui et, si le compte est déjà gelé, suivre la borne actuelle.",
						)}
					</p>
				{/if}
				{#if fullBounds.disabled}
					<p class="mt-1 text-xs text-text-muted" data-testid="account-freeze-full-exhausted">
						{i18nMsg(
							'accounts-freeze-exhausted',
							"Cette borne court déjà jusqu'à hier : il n'y a plus rien à avancer.",
						)}
					</p>
				{/if}
			</div>
			<div>
				<label class="text-sm font-medium text-text" for="account-freeze-amounts">
					{i18nMsg('accounts-freeze-amounts-label', "Gel des montants jusqu'au")}
				</label>
				<Input
					id="account-freeze-amounts"
					type="date"
					bind:value={amountsThrough}
					min={amountsBounds.min}
					max={amountsBounds.max}
					disabled={amountsBounds.disabled || submitting}
					data-testid="account-freeze-amounts"
				/>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'accounts-freeze-amounts-help',
						"Jusqu'à cette date, montants, comptes et dates sont figés ; le libellé, le code TVA, le compte analytique, le lettrage et les justificatifs restent modifiables.",
					)}
				</p>
				{#if amountsOut}
					<p class="mt-1 text-xs text-destructive" data-testid="account-freeze-amounts-out-of-range">
						{i18nMsg(
							'accounts-freeze-out-of-range',
							"La date doit précéder aujourd'hui et, si le compte est déjà gelé, suivre la borne actuelle.",
						)}
					</p>
				{/if}
				{#if amountsBounds.disabled}
					<p class="mt-1 text-xs text-text-muted" data-testid="account-freeze-amounts-exhausted">
						{i18nMsg(
							'accounts-freeze-exhausted',
							"Cette borne court déjà jusqu'à hier : il n'y a plus rien à avancer.",
						)}
					</p>
				{/if}
			</div>
		</div>

		{#if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="account-freeze-error"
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
				disabled={submitting || nothing || fullOut || amountsOut}
				data-testid="account-freeze-confirm"
			>
				{i18nMsg('accounts-freeze-confirm', 'Geler')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
