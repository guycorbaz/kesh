<!--
  Story 41-5 (#235, AC9) — rattacher une pièce à une écriture choisie. Kesh cherche, l'utilisateur choisit :
  aucune écriture n'est présélectionnée, même seule trouvée. Les dates partent de celle de l'écriture
  disparue, sa remplaçante ayant souvent la même.

  Au choix d'une écriture, le dialogue lit ses deux verdicts (`editPermission`, que la liste ne porte pas) :
  *Rattacher* attend cette lecture, et dit avant l'envoi, comme *Joindre*, que la pièce ne pourra pas être
  effacée, et pourquoi.

  Rendu une fois dans le bandeau, ouvert par `openFor(pièce, bouton)`.
-->
<script lang="ts">
	import { tick } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { DateInput } from '$lib/components/ui/date-input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { FormField } from '$lib/components/ui/form-field';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import { notifyError, notifyInfo, notifySuccess } from '$lib/shared/utils/notify';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { pieceGoneMessage, pieceOriginLabel, pieceRefusalOf, pieceVerdictPhrases } from './entry-pieces';
	import { attachEntryPiece, type EntryPiece } from './entry-pieces.api';
	import { fetchJournalEntries, getJournalEntry } from './journal-entries.api';
	import type { JournalEntryResponse } from './journal-entries.types';

	interface Props {
		/** Relit le bandeau. */
		onReload: (warning?: string) => void;
		/** Où va le focus quand la pièce, et son bouton avec elle, a quitté le bandeau. */
		fallbackFocus?: () => HTMLElement | null | undefined;
	}
	let { onReload, fallbackFocus }: Props = $props();

	/** Le nombre d'écritures montrées. */
	const LIMIT = 20;

	type Results =
		| { kind: 'loading' }
		| { kind: 'ready'; entries: JournalEntryResponse[]; total: number }
		| { kind: 'error'; message: string };

	const uid = $props.id();
	let open = $state(false);
	let piece = $state<EntryPiece | null>(null);
	let trigger: HTMLElement | null = null;
	/** La pièce a quitté le bandeau : son bouton disparaît, le focus ne peut pas y revenir. */
	let gone = false;

	let dateFrom = $state('');
	let dateTo = $state('');
	let dateFromInvalid = $state(false);
	let dateToInvalid = $state(false);
	/** Une date illisible se dit à la recherche, non à la frappe. */
	let showDateErrors = $state(false);
	let description = $state('');
	let dateFromField = $state<ReturnType<typeof DateInput>>();
	let dateToField = $state<ReturnType<typeof DateInput>>();

	let results = $state<Results>({ kind: 'loading' });
	/** Numéro de recherche : la réponse d'une recherche antérieure est ignorée. */
	let searchSeq = 0;
	let chosenId = $state<number | null>(null);
	/** Numéro du choix : les verdicts d'une écriture qui n'est plus choisie sont ignorés. */
	let choiceSeq = 0;
	/** Les verdicts de l'écriture choisie ne sont pas encore lus. */
	let reading = $state(false);
	/** La pièce rattachée à l'écriture choisie ne pourra pas être effacée, et pourquoi. */
	let deleteRefusal = $state<string | null>(null);
	let sending = $state(false);
	let refusal = $state('');
	/** Les écritures refusées par le serveur pour cette pièce, et pourquoi : elles ne se choisissent plus, jusqu'à ce que l'utilisateur cherche de nouveau. */
	let refused = $state<Record<number, string>>({});
	/** Les critères de la dernière recherche demandée : la recherche refaite ne prend pas une saisie en cours. */
	let criteria: { description?: string; dateFrom?: string; dateTo?: string } = {};

	const dateMessage = $derived(i18nMsg('journal-entries-pieces-link-date-invalid', 'Saisissez une date, par exemple 15.03.2026.'));

	/** Ouvre le dialogue sur `target` et cherche aussitôt à la date de son ancienne écriture. */
	export function openFor(target: EntryPiece, from: HTMLElement): void {
		piece = target;
		trigger = from;
		gone = false;
		dateFrom = dateTo = target.formerEntry?.date ?? '';
		dateFromInvalid = dateToInvalid = showDateErrors = false;
		description = '';
		refusal = '';
		refused = {};
		criteria = readCriteria();
		open = true;
		search();
	}

	const readCriteria = () => ({
		description: description.trim() || undefined,
		dateFrom: dateFrom || undefined,
		dateTo: dateTo || undefined,
	});

	/** Pose ou retire le choix, ses verdicts à lire ; rend le numéro du choix. */
	function choose(id: number | null): number {
		chosenId = id;
		reading = id !== null;
		deleteRefusal = null;
		return ++choiceSeq;
	}

	/** Choisit une écriture et lit ce que ses gels permettent. */
	async function chooseEntry(id: number): Promise<void> {
		const mySeq = choose(id);
		refusal = '';
		try {
			const { editPermission } = await getJournalEntry(id);
			if (mySeq !== choiceSeq) return;
			const phrases = pieceVerdictPhrases(editPermission);
			if (phrases.attach) return await refuseEntry(id, phrases.attach);
			reading = false;
			deleteRefusal = phrases.remove;
		} catch (err) {
			if (mySeq !== choiceSeq) return;
			// Sans ses verdicts, l'écriture ne se propose pas : le choix est à refaire.
			refusal = errorMessageOf(err);
			if (pieceRefusalOf(err) === 'entryGone') search();
			else choose(null);
		}
	}

	/**
	 * Cette écriture ne convient pas : la raison se dit sur sa ligne, le choix est à refaire. Le contrôle qui avait
	 * le focus vient d'être désactivé : la ligne le reprend, *Tab* mène de là au choix suivant.
	 */
	async function refuseEntry(id: number, reason: string): Promise<void> {
		refused = { ...refused, [id]: reason };
		choose(null);
		await tick();
		const row = document.getElementById(`${uid}-refused-${id}`)?.closest('li');
		row?.scrollIntoView?.({ block: 'nearest' });
		const active = document.activeElement;
		if (active === null || active === document.body || active.matches(':disabled')) row?.focus({ preventScroll: true });
	}

	function search(): void {
		const mySeq = ++searchSeq;
		choose(null);
		results = { kind: 'loading' };
		fetchJournalEntries({
			...criteria,
			limit: LIMIT,
			offset: 0,
		}).then(
			(r) => {
				if (mySeq === searchSeq) results = { kind: 'ready', entries: r.items.slice(0, LIMIT), total: r.total };
			},
			(err: unknown) => {
				if (mySeq === searchSeq) results = { kind: 'error', message: errorMessageOf(err) };
			},
		);
	}

	function submitSearch(e: SubmitEvent): void {
		e.preventDefault();
		dateFromField?.commit();
		dateToField?.commit();
		showDateErrors = dateFromInvalid || dateToInvalid;
		if (showDateErrors) return;
		refusal = '';
		refused = {};
		criteria = readCriteria();
		search();
	}

	/** Ferme et relit le bandeau : la pièce l'a quitté, ou l'on ne sait pas. */
	function leave(pieceLeft: boolean, warning?: string): void {
		gone = pieceLeft;
		open = false;
		onReload(warning);
	}

	async function attach(): Promise<void> {
		if (piece === null || chosenId === null || reading || sending) return;
		const target = piece;
		const entryId = chosenId;
		sending = true;
		refusal = '';
		try {
			const r = await attachEntryPiece(target.id, entryId);
			if (r.duplicate) {
				notifyInfo(
					i18nMsg(
						'journal-entries-pieces-linked-duplicate',
						'Cette écriture portait déjà le fichier « { $file } » : elle n’en garde qu’un exemplaire.',
						{ file: isolateName(target.fileName) },
					),
				);
			} else {
				notifySuccess(i18nMsg('journal-entries-pieces-linked', 'Pièce rattachée : { $file }', { file: isolateName(target.fileName) }));
			}
			leave(true);
		} catch (err) {
			switch (pieceRefusalOf(err)) {
				case 'pieceGone':
					notifyInfo(pieceGoneMessage(target.fileName));
					leave(true);
					break;
				case 'alreadyAttached':
					notifyError(errorMessageOf(err));
					leave(true);
					break;
				case 'unknown':
					leave(
						false,
						i18nMsg(
							'journal-entries-pieces-link-unknown',
							'La réponse n’est pas arrivée : la pièce « { $file } » est peut-être rattachée. Vérifiez la liste.',
							{ file: isolateName(target.fileName) },
						),
					);
					break;
				case 'entryGone':
					// Elle n'existe plus : la recherche refaite ne la rend plus.
					refusal = errorMessageOf(err);
					search();
					break;
				case 'frozen':
				case 'limit':
					await refuseEntry(entryId, errorMessageOf(err));
					break;
				default:
					refusal = errorMessageOf(err);
			}
		} finally {
			sending = false;
		}
	}

	function onOpenChange(value: boolean): void {
		if (!value && sending) return;
		// Fermé : la recherche et la lecture en vol deviennent périmées.
		if (!value) {
			searchSeq++;
			choiceSeq++;
		}
		open = value;
	}

	function restoreFocus(e: Event): void {
		e.preventDefault();
		(gone || !trigger?.isConnected ? fallbackFocus?.() : trigger)?.focus();
	}
</script>

<Dialog.Root bind:open={() => open, onOpenChange}>
	<Dialog.Content
		class="max-h-[85vh] grid-cols-[minmax(0,1fr)] overflow-y-auto sm:max-w-2xl"
		showCloseButton={false}
		onCloseAutoFocus={restoreFocus}
		data-testid="attach-piece-dialog"
	>
		<Dialog.Header>
			<Dialog.Title class="wrap-anywhere leading-snug">
				{i18nMsg('journal-entries-pieces-link-title', 'Rattacher « { $file } »', { file: isolateName(piece?.fileName ?? '') })}
			</Dialog.Title>
			{#if piece?.formerEntry}
				<Dialog.Description class="wrap-anywhere">{pieceOriginLabel(piece.formerEntry)}</Dialog.Description>
			{/if}
		</Dialog.Header>

		<form class="grid grid-cols-2 items-start gap-3" onsubmit={submitSearch} data-testid="attach-piece-search">
			<FormField
				label={i18nMsg('journal-entries-pieces-link-date-from', 'Du')}
				error={showDateErrors && dateFromInvalid ? dateMessage : undefined}
			>
				{#snippet children(control)}
					<DateInput bind:this={dateFromField} bind:value={dateFrom} bind:invalide={dateFromInvalid} {...control} data-testid="attach-piece-date-from" />
				{/snippet}
			</FormField>
			<FormField
				label={i18nMsg('journal-entries-pieces-link-date-to', 'Au')}
				error={showDateErrors && dateToInvalid ? dateMessage : undefined}
			>
				{#snippet children(control)}
					<DateInput bind:this={dateToField} bind:value={dateTo} bind:invalide={dateToInvalid} {...control} data-testid="attach-piece-date-to" />
				{/snippet}
			</FormField>
			<div class="col-span-2 flex items-end gap-2">
				<div class="min-w-0 flex-1">
					<FormField label={i18nMsg('journal-entries-pieces-link-description', 'Libellé')}>
						{#snippet children(control)}
							<Input bind:value={description} {...control} data-testid="attach-piece-description" />
						{/snippet}
					</FormField>
				</div>
				<Button type="submit" variant="outline" data-testid="attach-piece-search-submit">
					{i18nMsg('journal-entries-pieces-link-search', 'Rechercher')}
				</Button>
			</div>
		</form>

		{#if results.kind === 'loading'}
			<p class="text-sm text-text-muted" role="status" data-testid="attach-piece-loading">
				{i18nMsg('common-loading', 'Chargement…')}
			</p>
		{:else if results.kind === 'error'}
			<Notice tone="erreur" data-testid="attach-piece-search-error">{results.message}</Notice>
		{:else if results.entries.length === 0}
			<p class="text-sm text-text-muted" role="status" data-testid="attach-piece-none">
				{i18nMsg('journal-entries-pieces-link-none', 'Aucune écriture trouvée : élargissez les dates ou changez le libellé.')}
			</p>
		{:else}
			<fieldset class="min-w-0 space-y-1">
				<legend class="mb-1 text-sm font-medium">
					{i18nMsg('journal-entries-pieces-link-choose', 'Écriture à laquelle rattacher la pièce')}
				</legend>
				<ul class="max-h-60 divide-y divide-border overflow-y-auto rounded-md border border-border" data-testid="attach-piece-results">
					{#each results.entries as e (e.id)}
						<li tabindex="-1" data-testid="attach-piece-row-{e.id}">
							<label class="flex items-start gap-2 px-3 py-2 text-sm">
								<input
									type="radio"
									class="mt-1"
									name="{uid}-entry"
									value={e.id}
									checked={chosenId === e.id}
									disabled={sending || e.id in refused}
									data-testid="attach-piece-entry-{e.id}"
									onchange={() => void chooseEntry(e.id)}
								/>
								<span class="min-w-0 flex-1 wrap-anywhere">
									{i18nMsg('journal-entries-pieces-link-entry', 'N° { $number } du { $date } — { $description }', {
										number: String(e.entryNumber),
										date: formatSwissDate(e.entryDate),
										description: e.description,
									})}
									{#if refused[e.id]}
										<span id="{uid}-refused-{e.id}" class="block text-xs text-error" role="alert" data-testid="attach-piece-refused-{e.id}">{refused[e.id]}</span>
									{/if}
								</span>
							</label>
						</li>
					{/each}
				</ul>
				{#if results.total > results.entries.length}
					<p class="text-xs text-text-muted" data-testid="attach-piece-more">
						{i18nMsg(
							'journal-entries-pieces-link-more',
							'Les { $shown } premières écritures sur { $total } : précisez les dates ou le libellé pour voir les autres.',
							{ shown: results.entries.length, total: results.total },
						)}
					</p>
				{/if}
			</fieldset>
		{/if}

		{#if refusal}
			<Notice tone="erreur" data-testid="attach-piece-refusal">{refusal}</Notice>
		{/if}

		<!-- Toujours présente, pour que son texte soit lu à voix haute quand il arrive. -->
		<p
			id="{uid}-delete-refused"
			class={reading || deleteRefusal ? 'text-sm text-text-muted' : 'sr-only'}
			aria-live="polite"
			data-testid="attach-piece-delete-refused"
		>
			{reading ? i18nMsg('common-loading', 'Chargement…') : (deleteRefusal ?? '')}
		</p>

		<Dialog.Footer>
			<Button variant="outline" disabled={sending} onclick={() => onOpenChange(false)} data-testid="attach-piece-cancel">
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				disabled={chosenId === null || reading || sending}
				aria-describedby={deleteRefusal ? `${uid}-delete-refused` : undefined}
				onclick={attach}
				data-testid="attach-piece-confirm"
			>
				{i18nMsg('journal-entries-pieces-link', 'Rattacher')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
