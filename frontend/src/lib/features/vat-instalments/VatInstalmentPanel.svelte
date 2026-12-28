<!--
  Story 87-5b (AC-5, C-5b-9, C-5b-10, C-5b-11) — saisir ou modifier un acompte, dans un **panneau
  de la page** (`PagePanel`, charte TE5 ; cinq champs : la règle d'interface du 2026-12-10 exclut la
  fenêtre). Échap et *Annuler* ferment sans enregistrer (abandon volontaire, sans confirmation).

  - **Saisie** : séquence (1 à 3, la première libre proposée), échéance (proposée par `expected`,
    vide sinon ; elle suit la séquence tant qu'elle n'a pas été touchée), montant
    (`amountEntryPayload` ; « 1.234 » refusé sous le champ), référence RF et note (rognées, vides →
    `null`). `POST { year, sequence, dueDate, amount, rfReference, note }`, `year` étant l'année de
    l'écran. Aucun contrôle ISO 11649 ici : le serveur juge, son refus s'affiche sous le champ.
  - **Modification** d'un acompte non payé : séquence non modifiable, `PUT { version, dueDate,
    amount, rfReference, note }`. D'un acompte **payé** : la note seule ; `dueDate`, `amount` et
    `rfReference` recopiés **tels que servis** (chaînes inchangées, jamais relues d'un champ), car
    87-5a refuse un corps sans eux et un corps qui les change (C-5b-9, mutation M-2).
  - « Saisie non enregistrée » (`ondirtychange`) : un champ différent de sa valeur initiale ; les
    valeurs proposées ne comptent pas (C-5b-11, M-9).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import { PagePanel } from '$lib/components/ui/page-panel';
	import { Button } from '$lib/components/ui/button';
	import { DateInput } from '$lib/components/ui/date-input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { REPLI_ERR_DATE_FORMAT } from '$lib/shared/utils/swiss-date-parse';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { amountEntryPayload, amountEntryProblem } from '$lib/features/journal-entries/balance';
	import { amountTwoDecimals, formatRfReference } from '$lib/features/vat-returns/vat-returns-labels';
	import { createVatInstalment, updateVatInstalment } from './vat-instalments.api';
	import type { VatInstalment, VatInstalmentExpected } from './vat-instalments.types';

	interface Props {
		/** L'année de l'écran : celle du `POST`, jamais saisie. */
		year: number;
		/** L'acompte à modifier ; absent : une saisie. */
		instalment?: VatInstalment | null;
		/** La séquence proposée d'une saisie. */
		proposedSequence?: number;
		/** Les acomptes légaux attendus (`expected`), pour proposer l'échéance. */
		expected: readonly VatInstalmentExpected[];
		/** Saisie non enregistrée, ou non (C-5b-11). */
		ondirtychange?: (dirty: boolean) => void;
		/** Enregistré : l'acompte rendu par le serveur. */
		onsaved: (instalment: VatInstalment) => void;
		/** Fermer sans enregistrer (Annuler, Échap). */
		oncancel: () => void;
		/** Le panneau se ferme, l'écran relit et affiche ce message (conflit, payé, issue inconnue). */
		onreload: (message: string) => void;
	}

	let { year, instalment = null, proposedSequence = 1, expected, ondirtychange, onsaved, oncancel, onreload }: Props =
		$props();

	// Le panneau est remonté pour chaque acompte (clé de l'écran) : ses valeurs initiales se lisent
	// une fois, à l'ouverture.
	function echeanceProposee(seq: number): string {
		return expected.find((e) => e.sequence === seq)?.dueDate ?? '';
	}

	const { edition, paye, initial } = untrack(() => ({
		edition: instalment !== null,
		paye: instalment?.status === 'paid' || instalment?.paymentEntryId != null,
		// Les valeurs de l'acompte, ou les valeurs proposées d'une saisie.
		initial: {
			sequence: instalment?.sequence ?? proposedSequence,
			dueDate: instalment?.dueDate ?? echeanceProposee(proposedSequence),
			amount: instalment ? amountTwoDecimals(instalment.amount) : '',
			rf: instalment?.rfReference ?? '',
			note: instalment?.note ?? '',
		},
	}));

	let sequence = $state(initial.sequence);
	let dueDate = $state(initial.dueDate);
	let dueDateTouched = $state(false);
	/** `DateInput` : texte illisible (lié), le champ (pour `commit()` à l'envoi), le refus affiché. */
	let dueDateInvalide = $state(false);
	let dueDateRef = $state<{ commit: () => void } | undefined>();
	let dueDateError = $state<string | null>(null);
	let amount = $state(initial.amount);
	let rf = $state(initial.rf);
	let note = $state(initial.note);

	let saving = $state(false);
	let sequenceError = $state<string | null>(null);
	let rfError = $state<string | null>(null);
	let formError = $state<string | null>(null);

	const problem = $derived(amountEntryProblem(amount.trim()));
	const payload = $derived(amountEntryPayload(amount.trim()));
	const dirty = $derived(
		sequence !== initial.sequence ||
			dueDate !== initial.dueDate ||
			dueDateInvalide ||
			amount !== initial.amount ||
			rf !== initial.rf ||
			note !== initial.note,
	);
	// L'échéance n'entre pas dans `canSave` : `DateInput` ne la lit qu'à la sortie du champ, à Entrée ou à
	// l'envoi ; une échéance vide ou illisible est refusée à l'envoi, sous le champ (`refusEcheance`).
	const canSave = $derived(!saving && (paye || payload !== null));

	/** Le refus de l'échéance lue (illisible, ou vide), ou `null`. */
	function refusEcheance(): string | null {
		if (dueDateInvalide) return i18nMsg('common-err-date-format', REPLI_ERR_DATE_FORMAT);
		if (dueDate === '') return i18nMsg('vat-instalments-due-date-required', 'Saisissez l’échéance de l’acompte.');
		return null;
	}

	$effect(() => {
		ondirtychange?.(dirty);
	});

	// Revue de code P1 (M-1, charte FO11) : quitter la page, suivre un lien, *Retour*/*Suivant* ou changer
	// d'année (`goto` de `?year=`) sur une saisie non enregistrée passent par la garde commune
	// (`UnsavedChangesDialog`, monté par la mise en page). Le remplacement du panneau, qui ne navigue pas,
	// garde sa confirmation propre (C-5b-11).
	guardUnsavedChanges({ isDirty: () => dirty });

	function onSequenceChange(): void {
		sequenceError = null;
		if (!dueDateTouched) dueDate = echeanceProposee(sequence);
		// Story 87-6a2 (AC-2 a) — un refus d'échéance déjà affiché se revalide quand l'échéance
		// proposée change : il ne reste pas sous un champ rempli.
		if (dueDateError) dueDateError = refusEcheance();
	}

	/** Une chaîne rognée, `null` si vide. */
	function ouNull(v: string): string | null {
		const t = v.trim();
		return t === '' ? null : t;
	}

	async function enregistrer(e: SubmitEvent): Promise<void> {
		e.preventDefault();
		// `DateInput` lit son texte à l'envoi (Entrée dans un autre champ, ou clic sur *Enregistrer* sans
		// quitter le champ : le bouton ne dépend pas de l'échéance lue, revue P1 de la reprise, M-1).
		if (!paye) {
			dueDateRef?.commit();
			dueDateError = refusEcheance();
			if (dueDateError !== null) return;
		}
		if (!canSave) return;
		saving = true;
		sequenceError = null;
		rfError = null;
		formError = null;
		try {
			let r: VatInstalment;
			if (instalment && paye) {
				// C-5b-9 : la note seule change ; le reste recopié tel que servi.
				r = await updateVatInstalment(instalment.id, {
					version: instalment.version,
					dueDate: instalment.dueDate,
					amount: instalment.amount,
					rfReference: instalment.rfReference,
					note: ouNull(note),
				});
			} else if (instalment) {
				r = await updateVatInstalment(instalment.id, {
					version: instalment.version,
					dueDate,
					amount: payload ?? '',
					rfReference: ouNull(rf),
					note: ouNull(note),
				});
			} else {
				r = await createVatInstalment({
					year,
					sequence,
					dueDate,
					amount: payload ?? '',
					rfReference: ouNull(rf),
					note: ouNull(note),
				});
			}
			onsaved(r);
		} catch (err) {
			saving = false;
			surRefus(err);
		}
	}

	function surRefus(err: unknown): void {
		if (isUnknownOutcome(err) || !isApiError(err)) {
			onreload(
				i18nMsg('vat-instalments-unknown-outcome', 'Vérifiez la liste : l’acompte a peut-être été enregistré.'),
			);
			return;
		}
		switch (err.code) {
			case 'VAT_RF_REFERENCE_INVALID':
				rfError = errorMessageOf(err);
				return;
			case 'VAT_INSTALMENT_SEQUENCE_TAKEN':
				sequenceError = errorMessageOf(err);
				return;
			case 'OPTIMISTIC_LOCK_CONFLICT':
				onreload(
					i18nMsg(
						'vat-instalments-conflict',
						'L’acompte a changé depuis l’ouverture ; la liste a été relue. Vérifiez-le avant de recommencer.',
					),
				);
				return;
			case 'VAT_INSTALMENT_PAID':
			case 'VAT_INSTALMENT_NOT_FOUND':
				onreload(errorMessageOf(err));
				return;
			// Revue de code P1 (L-2) : un `VALIDATION_ERROR` peut viser tout champ, et un acompte payé
			// n'affiche que la note : le message va en tête du formulaire (FO4), visible dans les deux cas.
			default:
				formError = errorMessageOf(err);
		}
	}

	const titre = $derived(
		edition
			? i18nMsg('vat-instalments-panel-edit-title', 'Modifier l’acompte n° { $sequence }', { sequence: initial.sequence })
			: i18nMsg('vat-instalments-panel-create-title', 'Saisir un acompte'),
	);
	const facultatif = $derived(i18nMsg('vat-instalments-optional', '(facultatif)'));
</script>

<PagePanel title={titre} testid="vat-instalment-panel" onclose={oncancel}>
	<form class="space-y-3 text-sm" onsubmit={enregistrer} novalidate data-testid="vat-instalment-form">
		{#if formError}
			<p class="text-destructive" role="alert" data-testid="vat-instalment-form-error">{formError}</p>
		{/if}
		{#if paye}
			<p class="rounded border border-info bg-muted p-2" data-testid="vat-instalment-paid-readonly">
				{i18nMsg(
					'vat-instalments-paid-readonly',
					'Acompte payé : montant, échéance et référence ne se modifient plus.',
				)}
			</p>
		{/if}

		<!-- Revue de code P1 (L-1, FO1) : un `<label>` seulement devant un champ ; une valeur en lecture
		     porte un intitulé simple. Les erreurs sont reliées à leur champ (`aria-describedby`). -->
		<div class="flex flex-col gap-1">
			{#if edition}
				<span class="font-medium">{i18nMsg('vat-instalments-field-sequence', 'N°')}</span>
				<p data-testid="vat-instalment-sequence-readonly">{initial.sequence}</p>
			{:else}
				<label for="vat-instalment-sequence" class="font-medium">{i18nMsg('vat-instalments-field-sequence', 'N°')}</label>
				<NativeSelect
					id="vat-instalment-sequence"
					class="w-24"
					bind:value={sequence}
					onchange={onSequenceChange}
					disabled={saving}
					aria-invalid={sequenceError !== null}
					aria-describedby={sequenceError ? 'vat-instalment-sequence-error' : undefined}
					data-testid="vat-instalment-sequence"
				>
					{#each [1, 2, 3] as s (s)}
						<option value={s}>{s}</option>
					{/each}
				</NativeSelect>
				{#if sequenceError}
					<p id="vat-instalment-sequence-error" class="text-xs text-destructive" role="alert" data-testid="vat-instalment-sequence-error">
						{sequenceError}
					</p>
				{/if}
			{/if}
		</div>

		<div class="flex flex-col gap-1">
			{#if paye}
				<span class="font-medium">{i18nMsg('vat-instalments-field-due-date', 'Échéance')}</span>
				<p data-testid="vat-instalment-due-date-readonly">{formatSwissDate(instalment?.dueDate ?? '')}</p>
			{:else}
				<label for="vat-instalment-due-date" class="font-medium">{i18nMsg('vat-instalments-field-due-date', 'Échéance')}</label>
				<!-- Charte FO6 : `DateInput` (reprise de l'Epic 85, #1897 ; la dérogation du champ natif est levée).
				     La date se lit à la sortie du champ, à Entrée et à l'envoi ; un texte illisible se dit à l'envoi. -->
				<DateInput
					id="vat-instalment-due-date"
					class="w-48"
					bind:this={dueDateRef}
					bind:value={dueDate}
					bind:invalide={dueDateInvalide}
					oninput={() => (dueDateTouched = true)}
					onblur={() => {
						// FO3 : un champ déjà signalé se revalide à sa sortie.
						if (dueDateError) dueDateError = refusEcheance();
					}}
					disabled={saving}
					aria-invalid={dueDateError !== null}
					aria-describedby={dueDateError ? 'vat-instalment-due-date-error' : undefined}
					data-testid="vat-instalment-due-date"
				/>
				<!-- Story 87-6a2 (AC-2 b) — la place du refus est réservée : quand il disparaît à la sortie du champ,
				     le bouton *Enregistrer* ne se déplace pas sous le pointeur. Deux lignes de `text-xs` (revue P1,
				     L-9) : un refus plus long (autre locale, écran étroit) tient encore dans la place. -->
				<div class="min-h-8" data-testid="vat-instalment-due-date-error-slot">
					{#if dueDateError}
						<p id="vat-instalment-due-date-error" class="text-xs text-destructive" role="alert" data-testid="vat-instalment-due-date-error">
							{dueDateError}
						</p>
					{/if}
				</div>
			{/if}
		</div>

		<div class="flex flex-col gap-1">
			{#if paye}
				<span class="font-medium">{i18nMsg('vat-instalments-field-amount', 'Montant facturé (CHF)')}</span>
				<p class="tabular-nums" data-testid="vat-instalment-amount-readonly">{formatReportAmount(instalment?.amount ?? '')}</p>
			{:else}
				<label for="vat-instalment-amount" class="font-medium">{i18nMsg('vat-instalments-field-amount', 'Montant facturé (CHF)')}</label>
				<input
					id="vat-instalment-amount"
					class="w-48 rounded border px-2 py-1 text-right tabular-nums"
					inputmode="decimal"
					bind:value={amount}
					disabled={saving}
					aria-invalid={problem !== null}
					aria-describedby={problem !== null ? 'vat-instalment-amount-problem' : undefined}
					data-testid="vat-instalment-amount"
				/>
				{#if problem === 'ambiguous'}
					<p id="vat-instalment-amount-problem" class="text-xs text-destructive" data-testid="vat-instalment-amount-problem">
						{i18nMsg(
							'vat-instalments-amount-ambiguous',
							'Montant ambigu : écrivez les milliers avec une apostrophe (1’234) et les centimes avec un point (1.25).',
						)}
					</p>
				{:else if problem === 'unreadable'}
					<p id="vat-instalment-amount-problem" class="text-xs text-destructive" data-testid="vat-instalment-amount-problem">
						{i18nMsg('vat-instalments-amount-unreadable', 'Montant illisible : écrivez un montant positif, par exemple 1’250.50.')}
					</p>
				{/if}
			{/if}
		</div>

		<div class="flex flex-col gap-1">
			{#if paye}
				<span class="font-medium">{i18nMsg('vat-instalments-field-rf', 'Référence RF')}</span>
				<p class="font-mono" data-testid="vat-instalment-rf-readonly">
					{instalment?.rfReference ? formatRfReference(instalment.rfReference) : '—'}
				</p>
			{:else}
				<label for="vat-instalment-rf" class="font-medium"
					>{i18nMsg('vat-instalments-field-rf', 'Référence RF')} <span class="font-normal text-text-muted">{facultatif}</span></label
				>
				<input
					id="vat-instalment-rf"
					class="w-72 rounded border px-2 py-1 font-mono"
					bind:value={rf}
					oninput={() => (rfError = null)}
					disabled={saving}
					aria-invalid={rfError !== null}
					aria-describedby={rfError ? 'vat-instalment-rf-error' : undefined}
					data-testid="vat-instalment-rf"
				/>
				{#if rfError}
					<p id="vat-instalment-rf-error" class="text-xs text-destructive" role="alert" data-testid="vat-instalment-rf-error">{rfError}</p>
				{/if}
			{/if}
		</div>

		<div class="flex flex-col gap-1">
			<label for="vat-instalment-note" class="font-medium"
				>{i18nMsg('vat-instalments-field-note', 'Note')} <span class="font-normal text-text-muted">{facultatif}</span></label
			>
			<textarea
				id="vat-instalment-note"
				class="w-full max-w-xl rounded border px-2 py-1"
				rows="2"
				maxlength="500"
				bind:value={note}
				disabled={saving}
				data-testid="vat-instalment-note"
			></textarea>
		</div>

		<div class="flex gap-2">
			<Button type="submit" disabled={!canSave} data-testid="vat-instalment-save">
				{saving ? i18nMsg('vat-instalments-saving', 'Enregistrement…') : i18nMsg('vat-instalments-save', 'Enregistrer')}
			</Button>
			<Button type="button" variant="outline" onclick={oncancel} disabled={saving} data-testid="vat-instalment-cancel">
				{i18nMsg('vat-instalments-cancel', 'Annuler')}
			</Button>
		</div>
	</form>
</PagePanel>
