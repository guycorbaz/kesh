<!--
  Story 21-6b (#231) — Dialog « Envoyer un rappel par e-mail » (unitaire).

  Présentationnel (patron SendEmailDialog) : n'appelle jamais l'API, émet
  `onConfirm(levelNumber, subject, body)` et `onLevelChange(level)` (pour que le
  parent re-fetch l'aperçu). Le parent possède le flag `submitting`
  (anti-double-submit).

  - Destinataire READ-ONLY (verrouillé contacts.email) ; `preview.to === null`
    → envoi désactivé (mais on n'ouvre normalement pas cette modale sur un
    contact sans e-mail — le bouton est déjà masqué côté liste).
  - Choix du niveau ≤ prochain (D18 : ré-émettre un e-mail perdu ; jamais de saut
    vers le haut, que le backend refuserait en 409). Changer de niveau re-rend
    l'aperçu serveur.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import Big from 'big.js';
	import { untrack } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { ReminderPreviewResponse } from './reminders.types';
	import { readReminderFee, reminderFeeMessage } from './reminder-fee';

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		/** Aperçu serveur du niveau courant (destinataire + objet/corps rendus). */
		preview: ReminderPreviewResponse | null;
		/** Niveau prochain = borne haute sélectionnable (jamais de saut, D18). */
		maxLevel: number;
		/** Numéro d'échéance/facture pour le titre. */
		invoiceLabel: string;
		/** Aperçu en cours de (re)chargement → champs désactivés. */
		previewLoading?: boolean;
		submitting?: boolean;
		errorMsg?: string;
		onLevelChange: (level: number) => void;
		/**
		 * Story 67-1b (#401, AC 4) — des frais valides, différents de ceux de l'aperçu :
		 * le parent relit l'aperçu à ce `feeAmount` (la plus récente relecture fait foi).
		 */
		onFeeChange?: (level: number, feeAmount: string) => void;
		onConfirm: (
			levelNumber: number,
			subject: string,
			body: string,
			feeAmount: string | undefined,
		) => void;
	};

	let {
		open,
		onOpenChange,
		preview,
		maxLevel,
		invoiceLabel,
		previewLoading = false,
		submitting = false,
		errorMsg = '',
		onLevelChange,
		onFeeChange,
		onConfirm,
	}: Props = $props();

	// IDs DOM stables et HTTP-LAN-safe ($props.id() — pas de crypto.randomUUID).
	const uid = $props.id();

	let subject = $state('');
	let body = $state('');
	/** Story 67-1b (AC 4) — la saisie du champ « Frais de ce rappel ». */
	let fee = $state('');
	/** Le niveau pour lequel `fee` a été prérempli ; `null` = à préremplir. */
	let feeLevel = $state<number | null>(null);

	/** Les textes du dernier aperçu reçu : ce qui n'en diffère pas n'a pas été retouché. */
	let hydratedSubject = '';
	let hydratedBody = '';
	/** Les frais du dernier aperçu reçu : un aperçu à d'autres frais les change. */
	let hydratedFee: string | null = null;
	/**
	 * D36 (#401) — le texte retouché dit-il encore les frais du QR ? `ok` : rien à dire ;
	 * `stale` : les frais ont changé après une retouche, *Envoyer* est retenu ; `confirmed` :
	 * l'utilisateur a corrigé les montants. Un nouveau changement des frais réarme `stale`.
	 */
	let textState = $state<'ok' | 'stale' | 'confirmed'>('ok');

	// Re-hydrate depuis l'aperçu à chaque (ré)ouverture, à chaque changement de niveau, et
	// à chaque relecture pour le texte que l'utilisateur n'a pas retouché. Une relecture
	// des frais (même niveau) ne remplace jamais l'objet ou le corps qu'il a modifiés :
	// seuls les frais et les montants de l'aperçu changent, et la fenêtre le signale (D36).
	// Le champ « frais » revient aux frais du niveau à l'ouverture et au changement de niveau.
	$effect(() => {
		if (!open) {
			feeLevel = null;
			return;
		}
		if (preview) {
			const newLevel = untrack(() => feeLevel) !== preview.level;
			const subjectTouched = untrack(() => subject) !== hydratedSubject;
			const bodyTouched = untrack(() => body) !== hydratedBody;
			if (newLevel) {
				textState = 'ok';
			} else if (
				(subjectTouched || bodyTouched) &&
				(preview.feeAmount ?? null) !== hydratedFee
			) {
				textState = 'stale';
			}
			if (newLevel || !subjectTouched) subject = preview.subject;
			if (newLevel || !bodyTouched) body = preview.body;
			hydratedSubject = preview.subject;
			hydratedBody = preview.body;
			hydratedFee = preview.feeAmount ?? null;
			if (newLevel) {
				fee = preview.levelFee ?? preview.feeAmount ?? '';
				feeLevel = preview.level;
			}
		}
	});

	/** Story 67-1b — le champ n'existe que si le serveur dit les frais du niveau. */
	let levelFee = $derived(preview?.levelFee ?? null);
	let feeReading = $derived(levelFee === null ? null : readReminderFee(fee, levelFee));
	let feeError = $derived(
		levelFee === null || feeReading === null ? '' : reminderFeeMessage(feeReading, levelFee),
	);
	/**
	 * L'aperçu affiché est-il celui du champ ? Tant qu'il ne l'est pas, *Envoyer* est
	 * retenu : les `expected*` envoyés seraient ceux d'un autre `feeAmount` (409).
	 */
	let previewMatchesFee = $derived.by(() => {
		if (feeReading === null) return true;
		if (feeReading.kind !== 'ok') return false;
		try {
			return new Big(preview?.feeAmount ?? 'x').eq(feeReading.value);
		} catch {
			return false;
		}
	});

	/**
	 * Toute saisie valide relit l'aperçu, même égale à celui qu'on affiche : une relecture
	 * précédente peut encore être en vol, et seule une nouvelle requête la rend périmée
	 * (la page ne garde que la plus récente). Une saisie hors bornes n'appelle pas le
	 * serveur. Lue sur la valeur de l'événement (l'ordre entre `bind:value` et `oninput`
	 * n'est pas garanti).
	 */
	function handleFeeInput(e: Event) {
		if (!preview || levelFee === null) return;
		const r = readReminderFee((e.target as HTMLInputElement).value, levelFee);
		if (r.kind !== 'ok') return;
		onFeeChange?.(preview.level, r.payload);
	}

	const levelOptions = $derived(Array.from({ length: Math.max(1, maxLevel) }, (_, i) => i + 1));

	let recipientMissing = $derived(!preview?.to);

	let clientError = $derived.by(() => {
		if (recipientMissing || previewLoading) return '';
		if (!subject.trim() || !body.trim()) {
			return i18nMsg('reminders-send-empty', "L'objet et le corps ne peuvent pas être vides.");
		}
		return '';
	});

	function handleLevelChange(e: Event) {
		const lvl = Number((e.target as HTMLSelectElement).value);
		onLevelChange(lvl);
	}

	/** Story 67-1b — tout ce qui retient *Envoyer* du côté des frais. */
	let feeBlocks = $derived(!!feeError || !previewMatchesFee || textState === 'stale');

	/** D36 — reprend l'objet et le corps de l'aperçu courant ; les retouches sont perdues. */
	function regenerateText() {
		if (!preview) return;
		subject = preview.subject;
		body = preview.body;
		hydratedSubject = preview.subject;
		hydratedBody = preview.body;
		textState = 'ok';
	}

	function handleConfirm() {
		if (submitting || previewLoading || recipientMissing || clientError || feeBlocks) return;
		// Story 67-1b : `feeAmount` toujours explicite quand le champ existe.
		const feeAmount = feeReading?.kind === 'ok' ? feeReading.payload : undefined;
		onConfirm(preview?.level ?? maxLevel, subject.trim(), body.trim(), feeAmount);
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<!-- 118-2 (#2155) : pendant l'opération, ni Échap, ni un clic au dehors, ni la croix ne ferment :
	     un refus certain se lit dans cette fenêtre. `onOpenChange` ne peut pas la retenir. -->
	<!-- Bornée à la hauteur de l'écran : seuls les champs défilent, le titre, les messages et les
	     boutons restent visibles. -->
	<Dialog.Content
		class="flex max-h-[calc(100dvh-2rem)] flex-col"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<!-- `pr-8` : la croix occupe ce coin ; le numéro, lui, ne se coupe pas à son trait d'union. -->
			<Dialog.Title class="pr-8">
				{i18nMsg('reminders-send-title', 'Envoyer un rappel')} — <span class="whitespace-nowrap">{invoiceLabel}</span>
			</Dialog.Title>
		</Dialog.Header>
		<!-- `-mx-1 px-1` : le défilement ne rogne pas l'anneau de focus des champs. -->
		<div class="-mx-1 mt-2 min-h-0 space-y-3 overflow-y-auto px-1 pb-1">
			<div>
				<label class="mb-1 block text-xs text-text-muted" for="{uid}-level">
					{i18nMsg('reminders-send-level-label', 'Niveau de rappel')}
				</label>
				<select
					id="{uid}-level"
					data-testid="reminder-send-level"
					value={preview?.level ?? maxLevel}
					onchange={handleLevelChange}
					disabled={submitting}
					class="h-9 rounded-md border border-border bg-background px-2 text-sm"
				>
					{#each levelOptions as n (n)}
						<option value={n}>{i18nMsg('reminders-level-name', 'Rappel { $level }', { level: n })}</option>
					{/each}
				</select>
			</div>
			{#if levelFee !== null}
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
						oninput={handleFeeInput}
						disabled={submitting}
						aria-invalid={!!feeError}
						data-testid="reminder-send-fee"
					/>
					<p class="mt-1 text-xs text-text-muted" data-testid="reminder-send-fee-help">
						{i18nMsg(
							'reminders-fee-help',
							'De 0 aux frais du niveau ({ $max }). Modifier les frais met à jour la QR-facture et les montants de l’aperçu ; un objet ou un texte que vous avez retouchés sont conservés, et vous devez alors régénérer le texte ou confirmer que ses montants sont corrects avant d’envoyer.',
							{ max: levelFee },
						)}
					</p>
					{#if feeError}
						<p class="mt-1 text-xs text-error" role="alert" data-testid="reminder-send-fee-error">
							{feeError}
						</p>
					{/if}
				</div>
			{/if}
			<div>
				<div class="mb-1 text-xs text-text-muted">
					{i18nMsg('reminders-send-to-label', 'Destinataire')}
				</div>
				{#if preview?.to}
					<div class="text-sm" data-testid="reminder-send-to">{preview.to}</div>
				{:else}
					<div
						class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
						data-testid="reminder-send-to-missing"
					>
						{i18nMsg('reminders-send-no-recipient', "Le contact n'a pas d'adresse e-mail.")}
					</div>
				{/if}
			</div>
			<div>
				<label class="mb-1 block text-xs text-text-muted" for="{uid}-subject">
					{i18nMsg('reminders-send-subject-label', 'Objet')}
				</label>
				<Input
					id="{uid}-subject"
					bind:value={subject}
					disabled={recipientMissing || previewLoading || submitting}
				/>
			</div>
			<div>
				<label class="mb-1 block text-xs text-text-muted" for="{uid}-body">
					{i18nMsg('reminders-send-body-label', 'Message')}
				</label>
				<textarea
					id="{uid}-body"
					rows="10"
					bind:value={body}
					disabled={recipientMissing || previewLoading || submitting}
					class="border-input bg-background w-full rounded-md border px-3 py-2 text-sm disabled:opacity-50"
				></textarea>
			</div>
		</div>
		{#if textState === 'stale'}
			<!-- D36 (#401) : le QR suit les frais, le texte retouché peut ne plus les dire. -->
			<div
				class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
				role="alert"
				data-testid="reminder-send-text-stale"
			>
				<p>
					{i18nMsg(
						'reminders-text-stale',
						'Les montants écrits dans votre texte ne correspondent plus aux frais.',
					)}
				</p>
				<div class="mt-2 flex flex-wrap gap-2">
					<Button
						variant="outline"
						onclick={regenerateText}
						disabled={submitting || previewLoading}
						data-testid="reminder-send-text-regenerate"
					>
						{i18nMsg('reminders-text-regenerate', 'Régénérer le texte')}
					</Button>
					<Button
						variant="outline"
						onclick={() => (textState = 'confirmed')}
						disabled={submitting}
						data-testid="reminder-send-text-confirm"
					>
						{i18nMsg('reminders-text-confirmed', 'J’ai corrigé les montants du texte')}
					</Button>
				</div>
			</div>
		{/if}
		{#if clientError}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
			>
				{clientError}
			</div>
		{:else if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="reminder-send-error"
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
				disabled={submitting || previewLoading || recipientMissing || !!clientError || feeBlocks}
				data-testid="reminder-send-confirm"
			>
				{submitting
					? i18nMsg('reminders-sending', 'Envoi…')
					: i18nMsg('reminders-send-confirm', 'Envoyer le rappel')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
