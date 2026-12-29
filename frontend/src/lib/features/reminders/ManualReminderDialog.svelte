<!--
  Story 21-6b (#231) — Dialog « Enregistrer un rappel manuel » (papier/recommandé).

  Présentationnel (patron MarkPaidDialog) : n'appelle jamais l'API, émet
  `onConfirm(levelNumber, sentAt, note)`. Le parent gère l'appel + le flag
  `submitting` (anti-double-submit).

  Le manuel autorise le saut de niveau (D18) : le `<select>` va de 1 à maxLevel.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { untrack } from 'svelte';
	import { reminderSentAtDateTime } from './reminder-sent-at';
	import { readReminderFee, reminderFeeMessage } from './reminder-fee';
	import { todayLocal } from '$lib/shared/utils/local-date';

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		/** Numéro d'échéance/facture pour le titre. */
		invoiceLabel: string;
		/** Niveau maximum sélectionnable (saut autorisé — au moins 1). */
		maxLevel: number;
		/** Niveau proposé par défaut. */
		defaultLevel: number;
		/**
		 * Story 67-1b (#401, AC 4) — les frais de chaque niveau configuré
		 * (`listDunningLevels()`, gardée entière) ; `null` = liste illisible. Un niveau
		 * absent de la liste n'a pas de champ « frais » : `feeAmount` n'est pas envoyé.
		 */
		levelFees?: Record<number, string> | null;
		submitting?: boolean;
		errorMsg?: string;
		onConfirm: (
			levelNumber: number,
			sentAt: string,
			note: string | null,
			feeAmount: string | undefined,
		) => void;
	};

	let {
		open,
		onOpenChange,
		invoiceLabel,
		maxLevel,
		defaultLevel,
		levelFees = null,
		submitting = false,
		errorMsg = '',
		onConfirm,
	}: Props = $props();

	// IDs DOM stables et HTTP-LAN-safe ($props.id() — pas de crypto.randomUUID).
	const uid = $props.id();

	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h) — la
	// date proposée et son maximum ; `reminderSentAtDateTime` compare à la même date.
	const todayIso = (): string => todayLocal();

	let level = $state(defaultLevel);
	let sentAt = $state(todayIso());
	let note = $state('');
	/** Story 67-1b (AC 4) — la saisie du champ « Frais de ce rappel ». */
	let fee = $state('');

	/** Les frais du niveau `n`, lus sans suivre la liste ; `null` = inconnus. */
	function levelFeeOf(n: number): string | null {
		return untrack(() => levelFees?.[n] ?? null);
	}

	// Reset à chaque ouverture — pas de brouillon conservé entre deux rappels.
	// Story 67-1b (AC 4) : les frais aussi, aux frais du niveau proposé — même à la
	// réouverture au même niveau. La liste des niveaux est lue SANS être suivie : une
	// page qui la réassigne dialogue ouvert ne doit pas effacer la saisie (AC 5).
	$effect(() => {
		if (open) {
			level = defaultLevel;
			sentAt = todayIso();
			note = '';
			fee = levelFeeOf(defaultLevel) ?? '';
		}
	});

	// Story 67-1b (L-5) — la liste des niveaux arrive dialogue ouvert (`null`, puis la
	// liste) : le champ, resté vide faute de frais connus, se remplit à ce passage seul.
	// Le suivi porte sur un booléen : une liste réassignée ne relance rien (AC 5).
	let feesKnown = $derived(levelFees != null);
	$effect(() => {
		if (open && feesKnown && untrack(() => fee) === '') fee = untrack(() => levelFeeOf(level) ?? '');
	});

	// Story 67-1b (AC 4) — un changement de niveau remet les frais à ceux du nouveau
	// niveau : une valeur retouchée pour un niveau ne part jamais pour un autre.
	let previousLevel = untrack(() => level);
	$effect(() => {
		const l = level;
		if (l !== previousLevel) {
			previousLevel = l;
			fee = levelFeeOf(l) ?? '';
		}
	});

	/** Les frais du niveau choisi ; `null` (liste illisible, niveau absent) : pas de champ. */
	let currentLevelFee = $derived(levelFees?.[level] ?? null);
	let feeReading = $derived(currentLevelFee === null ? null : readReminderFee(fee, currentLevelFee));
	let feeError = $derived(
		currentLevelFee === null || feeReading === null
			? ''
			: reminderFeeMessage(feeReading, currentLevelFee),
	);

	const levelOptions = $derived(
		Array.from({ length: Math.max(1, maxLevel) }, (_, i) => i + 1),
	);

	// Garde-fou : si `defaultLevel` dépasse `maxLevel` (config raccourcie, ou
	// `maxConfiguredLevel` indisponible), le `<select bind:value>` porterait une
	// valeur sans <option>. On clampe le niveau dans la plage offerte.
	$effect(() => {
		if (level > levelOptions.length) level = levelOptions.length;
		if (level < 1) level = 1;
	});

	let clientError = $derived.by(() => {
		if (!sentAt) return i18nMsg('reminders-manual-date-required', "Date d'envoi obligatoire");
		// Le backend rejette une date d'envoi future (422 REMINDER_DATE_IN_FUTURE).
		if (sentAt > todayIso()) {
			return i18nMsg('reminders-manual-date-future', "La date d'envoi ne peut être dans le futur");
		}
		return '';
	});

	function handleConfirm() {
		if (submitting || clientError || feeError) return;
		// #259/#249 : dérive le NaiveDateTime `sent_at` de la date choisie —
		// instant courant pour aujourd'hui (jamais futur → plus de 422 avant midi
		// UTC), midi pour une date passée (anti-décalage d'affichage).
		// Story 67-1b : `feeAmount` explicite dès que le champ existe, même égal aux
		// frais du niveau ; absent seulement quand ces frais sont inconnus.
		const feeAmount = feeReading?.kind === 'ok' ? feeReading.payload : undefined;
		onConfirm(level, reminderSentAtDateTime(sentAt), note.trim() || null, feeAmount);
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<!-- 118-2 (#2155) : pendant l'opération, ni Échap, ni un clic au dehors, ni la croix ne ferment :
	     un refus certain se lit dans cette fenêtre. `onOpenChange` ne peut pas la retenir. -->
	<!-- 120-6a (#2293) : bornée à la hauteur de l'écran, comme l'envoi d'un rappel ; seuls le texte et
	     les champs défilent, le titre, les messages et les boutons restent visibles. -->
	<Dialog.Content
		class="flex max-h-[calc(100dvh-2rem)] flex-col"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<!-- `pr-8` : la croix occupe ce coin ; le numéro, lui, ne se coupe pas à son trait d'union. -->
			<Dialog.Title class="pr-8">
				{i18nMsg('reminders-manual-title', 'Enregistrer un rappel manuel')} — <span class="whitespace-nowrap">{invoiceLabel}</span>
			</Dialog.Title>
		</Dialog.Header>
		<!-- `-mx-1 px-1` : le défilement ne rogne pas l'anneau de focus des champs. -->
		<div class="-mx-1 mt-2 min-h-0 space-y-3 overflow-y-auto px-1 pb-1">
			<p class="text-sm text-text-muted">
				{i18nMsg(
					'reminders-manual-body',
					'Enregistrez un rappel déjà envoyé hors Kesh (courrier, recommandé). Aucun e-mail ne sera envoyé.',
				)}
			</p>
			<div>
				<label class="mb-1 block text-xs text-text-muted" for="{uid}-level">
					{i18nMsg('reminders-manual-level-label', 'Niveau de rappel')}
				</label>
				<select
					id="{uid}-level"
					data-testid="manual-reminder-level"
					bind:value={level}
					disabled={submitting}
					class="h-9 rounded-md border border-border bg-background px-2 text-sm disabled:opacity-50"
				>
					{#each levelOptions as n (n)}
						<option value={n}>{i18nMsg('reminders-level-name', 'Rappel { $level }', { level: n })}</option>
					{/each}
				</select>
			</div>

			{#if currentLevelFee !== null}
				<!-- Story 67-1b (#401, AC 4) : les frais de ce rappel, de 0 aux frais du niveau. -->
				<div>
					<label class="mb-1 block text-xs text-text-muted" for="{uid}-fee">
						{i18nMsg('reminders-fee-label', 'Frais de ce rappel (CHF)')}
					</label>
					<Input
						id="{uid}-fee"
						type="text"
						inputmode="decimal"
						class={feeError ? 'w-32 border-destructive' : 'w-32'}
						bind:value={fee}
						disabled={submitting}
						aria-invalid={!!feeError}
						data-testid="manual-reminder-fee"
					/>
					<p class="mt-1 text-xs text-text-muted">
						{i18nMsg('reminders-manual-fee-help', 'De 0 aux frais du niveau ({ $max }).', {
							max: currentLevelFee,
						})}
					</p>
					{#if feeError}
						<p class="mt-1 text-xs text-error" role="alert" data-testid="manual-reminder-fee-error">
							{feeError}
						</p>
					{/if}
				</div>
			{/if}

			<div>
				<label class="mb-1 block text-xs text-text-muted" for="{uid}-date">
					{i18nMsg('reminders-manual-date-label', "Date d'envoi")}
				</label>
				<Input
					id="{uid}-date"
					type="date"
					bind:value={sentAt}
					max={todayIso()}
					disabled={submitting}
				/>
			</div>

			<div>
				<label class="mb-1 block text-xs text-text-muted" for="{uid}-note">
					{i18nMsg('reminders-manual-note-label', 'Note (facultatif)')}
				</label>
				<textarea
					id="{uid}-note"
					bind:value={note}
					disabled={submitting}
					rows="2"
					class="w-full rounded-md border border-border bg-background px-2 py-1 text-sm disabled:opacity-50"
				></textarea>
			</div>
		</div>

		{#if clientError}
			<div
				class="mt-2 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
			>
				{clientError}
			</div>
		{:else if errorMsg}
			<div
				class="mt-2 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="manual-reminder-error"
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
				disabled={submitting || !!clientError || !!feeError}
				data-testid="manual-reminder-confirm"
			>
				{submitting
					? i18nMsg('reminders-saving', 'Enregistrement…')
					: i18nMsg('reminders-manual-confirm', 'Enregistrer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
