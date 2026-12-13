<!--
  Story tva4b-5 (AC-8 à AC-14) — le panneau de paiement d'un décompte déposé. Il lit lui-même le
  détail du décompte (C-5-1) et montre le montant calculé par Kesh, la référence RF et le montant
  confirmés, le statut du paiement et l'échéance, **tels que servis** (C-5-4 : aucune échéance,
  aucun statut, aucun écart calculé ici).

  Pour le Comptable et l'Administrateur, hors lecture seule et tant que le décompte n'est pas payé :
  un formulaire **en place** (trois champs : référence, sens, montant — C-5-15), *Proposer depuis le
  PDF du portail* (préremplit, n'enregistre rien : C-5-8) et *Enregistrer* (`PUT …/payment`, montant
  signé par le sens choisi : C-5-6). Les avis du serveur s'affichent par leur message (C-5-14).
-->
<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { amountEntryPayload, amountEntryProblem } from '$lib/features/journal-entries/balance';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import VatReturnNotices from './VatReturnNotices.svelte';
	import { vatPaymentStatusTone } from './vat-return-status-tone';
	import {
		formatRfReference,
		unsignedAmountString,
		amountTwoDecimals,
		vatReturnPayablePhrase,
		vatReturnPaymentStatusLabel,
		vatReturnServedNoticeLabel,
	} from './vat-returns-labels';
	import { isNonZeroDelta } from './vat-returns-correction';
	import { getVatPaymentProposal, readVatReturnPayment, setVatReturnPayment } from './vat-return-settlement.api';
	import { signalVatReturnChanged, vatReturnRefreshTick } from './vat-return-refresh.svelte';
	import type { VatPaymentCandidate, VatReturnDetail, VatReturnNotice } from './vat-returns.types';

	interface Props {
		/** Le décompte affiché (jamais un brouillon). */
		returnId: number;
		/** Le rôle peut écrire (`canWriteVatReturns`). */
		canWrite: boolean;
		/** Lecture seule : aucun bouton (la vue d'une version passée garde le paiement modifiable, C-5-13). */
		readOnly?: boolean;
		/** Relit l'hôte (liste et détail). */
		onStale: () => void;
	}

	let { returnId, canWrite, readOnly = false, onStale }: Props = $props();

	type Direction = 'payment' | 'refund';
	type Phase = { kind: 'loading' } | { kind: 'error'; message: string } | { kind: 'ready'; detail: VatReturnDetail };

	let phase = $state<Phase>({ kind: 'loading' });
	let message = $state<string | null>(null);
	let notices = $state<VatReturnNotice[]>([]);
	let readSeq = 0;
	let formSeq = 0;
	let lastId: number | null = null;

	// --- Formulaire en place ---
	let formOpen = $state(false);
	let rf = $state('');
	let amount = $state('');
	let direction = $state<Direction | null>(null);
	let saving = $state(false);
	let rfError = $state<string | null>(null);
	let amountError = $state<string | null>(null);
	let formError = $state<string | null>(null);
	let proposing = $state(false);
	let proposed = $state(false);
	let proposalNotices = $state<VatReturnNotice[]>([]);
	let ambiguous = $state<string[]>([]);
	let nothingFound = $state(false);
	let rfInput = $state<HTMLInputElement | null>(null);

	const writable = $derived(canWrite && !readOnly);
	const payload = $derived(amountEntryPayload(amount.trim()));
	const problem = $derived(amountEntryProblem(amount.trim()));
	const canSave = $derived(payload !== null && direction !== null && !saving);

	/** Vrai si la chaîne signée est négative et non nulle. */
	function negatif(v: string): boolean {
		return v.trim().startsWith('-') && isNonZeroDelta(v);
	}

	/**
	 * Le sens du décompte (AC-10) : le signe du montant confirmé, sinon du montant calculé pour un
	 * décompte initial ou une concordance ; un rectificatif sans montant confirmé n'en a pas.
	 */
	function sensDu(d: VatReturnDetail): Direction | null {
		if (d.amountDue != null) return negatif(d.amountDue) ? 'refund' : 'payment';
		if (d.kind === 'correction') return null;
		return negatif(d.computedAmountDue) ? 'refund' : 'payment';
	}

	function load(id: number, quiet = false): void {
		const mySeq = ++readSeq;
		if (!quiet || phase.kind !== 'ready') phase = { kind: 'loading' };
		readVatReturnPayment(id).then(
			(detail) => {
				if (mySeq === readSeq) phase = { kind: 'ready', detail };
			},
			(err: unknown) => {
				if (mySeq === readSeq) phase = { kind: 'error', message: errorMessageOf(err) };
			},
		);
	}

	function resetForm(): void {
		formOpen = false;
		saving = false;
		rfError = null;
		amountError = null;
		formError = null;
		proposing = false;
		proposed = false;
		proposalNotices = [];
		ambiguous = [];
		nothingFound = false;
	}

	// Un décompte neuf, ou un geste signalé sur ce décompte (par ce panneau ou par celui de la
	// comptabilisation, C-5-17).
	$effect(() => {
		const id = returnId;
		vatReturnRefreshTick(id);
		untrack(() => {
			const neuf = id !== lastId;
			lastId = id;
			if (neuf) {
				formSeq += 1;
				resetForm();
				message = null;
				notices = [];
			}
			load(id, !neuf);
		});
	});

	function relire(hote: boolean): void {
		signalVatReturnChanged(returnId);
		if (hote) onStale();
	}

	function ouvrirFormulaire(d: VatReturnDetail): void {
		resetForm();
		message = null;
		notices = [];
		rf = d.rfReference ?? '';
		amount = d.amountDue != null ? amountTwoDecimals(unsignedAmountString(d.amountDue)) : '';
		direction = sensDu(d);
		formOpen = true;
	}

	/** *Proposer depuis le PDF du portail* : remplit ce qui est proposé, n'enregistre rien (AC-11). */
	async function proposer(): Promise<void> {
		const id = returnId;
		const mySeq = formSeq;
		proposing = true;
		formError = null;
		proposalNotices = [];
		ambiguous = [];
		nothingFound = false;
		try {
			const p = await getVatPaymentProposal(id);
			if (mySeq !== formSeq) return;
			let trouve = false;
			if (p.rfReference.status === 'proposed' && p.rfReference.value) {
				rf = p.rfReference.value;
				rfError = null;
				trouve = true;
			}
			if (p.amountDue.status === 'proposed' && p.amountDue.value) {
				// Le PDF ne porte pas de signe : le sens vient de `direction`, le champ du montant absolu.
				amount = unsignedAmountString(p.amountDue.value);
				direction = p.amountDue.direction === 'refund' ? 'refund' : 'payment';
				amountError = null;
				trouve = true;
			}
			proposed = trouve;
			const amb: string[] = [];
			const liste = (c: VatPaymentCandidate[], f: (v: string) => string) => c.forEach((x) => amb.push(f(x.value)));
			if (p.rfReference.status === 'ambiguous') liste(p.rfReference.candidates, formatRfReference);
			if (p.amountDue.status === 'ambiguous') liste(p.amountDue.candidates, formatReportAmount);
			ambiguous = amb;
			proposalNotices = p.notices ?? [];
			nothingFound = !trouve && amb.length === 0 && proposalNotices.length === 0;
		} catch (err) {
			if (mySeq !== formSeq) return;
			// Comme pour le `PUT` (AC-12) : un décompte disparu ou qui n'est plus déposé se relit.
			if (isApiError(err) && err.code === 'VAT_RETURN_NOT_FOUND') {
				resetForm();
				onStale();
			} else if (isApiError(err) && err.code === 'VAT_RETURN_NOT_FILED') {
				resetForm();
				message = errorMessageOf(err);
				relire(true);
			} else {
				formError = errorMessageOf(err);
			}
		} finally {
			if (mySeq === formSeq) proposing = false;
		}
	}

	/** *Enregistrer* : `PUT { version, rfReference, amountDue }`, montant signé par le sens (AC-9). */
	async function enregistrer(): Promise<void> {
		if (!canSave || phase.kind !== 'ready' || payload === null || direction === null) return;
		const id = returnId;
		const mySeq = formSeq;
		const trimmed = rf.trim();
		const body = {
			version: phase.detail.version,
			rfReference: trimmed === '' ? null : trimmed,
			amountDue: direction === 'refund' ? `-${payload}` : payload,
		};
		saving = true;
		rfError = null;
		amountError = null;
		formError = null;
		try {
			const r = await setVatReturnPayment(id, body);
			notifySuccess(i18nMsg('vat-returns-payment-saved-toast', 'Référence et montant enregistrés.'));
			if (mySeq !== formSeq) return;
			const { notices: n, ...detail } = r;
			resetForm();
			phase = { kind: 'ready', detail };
			notices = n ?? [];
			relire(true);
		} catch (err) {
			if (mySeq !== formSeq) return;
			saving = false;
			await surRefus(err);
		}
	}

	async function surRefus(err: unknown): Promise<void> {
		const fermer = (texte: string, hote: boolean) => {
			resetForm();
			message = texte;
			relire(hote);
		};
		// Délai, coupure, 5xx ou erreur hors API : l'enregistrement a pu être fait ; relire, jamais rejouer.
		if (isSettlementOutcomeUnknown(err) || !isApiError(err)) {
			fermer(
				i18nMsg('vat-returns-unknown-outcome', 'La réponse n’est pas parvenue ; Kesh relit le décompte pour savoir si le geste a été fait.'),
				true,
			);
			return;
		}
		switch (err.code) {
			case 'VAT_RF_REFERENCE_INVALID':
				rfError = errorMessageOf(err);
				await tick();
				rfInput?.focus();
				return;
			case 'VALIDATION_ERROR':
				amountError = errorMessageOf(err);
				return;
			case 'VAT_RETURN_PAID':
				fermer(errorMessageOf(err), false);
				return;
			case 'VAT_RETURN_NOT_FILED':
				fermer(errorMessageOf(err), true);
				return;
			case 'OPTIMISTIC_LOCK_CONFLICT':
				fermer(
					i18nMsg(
						'vat-returns-conflict-reloaded',
						'Le décompte a changé depuis l’ouverture de cette fenêtre ; il a été relu. Vérifiez son état avant de confirmer.',
					),
					true,
				);
				return;
			case 'VAT_RETURN_NOT_FOUND':
				resetForm();
				onStale();
				return;
			default:
				formError = errorMessageOf(err);
		}
	}
</script>

<section class="space-y-2 rounded border p-3 text-sm" data-testid="vat-return-payment" aria-labelledby="vat-return-payment-title-{returnId}">
	<h3 class="font-medium" id="vat-return-payment-title-{returnId}">{i18nMsg('vat-returns-payment-title', 'Paiement')}</h3>

	{#if message}
		<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-return-payment-message">{message}</p>
	{/if}
	<VatReturnNotices {notices} label={vatReturnServedNoticeLabel} testId="vat-return-payment-notices" itemTestId="vat-return-payment-notice" />

	{#if phase.kind === 'loading'}
		<p role="status" data-testid="vat-return-payment-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if phase.kind === 'error'}
		<p class="text-destructive" role="alert" data-testid="vat-return-payment-error">{phase.message}</p>
		<button type="button" class="rounded border px-3 py-1" data-testid="vat-return-payment-reload" onclick={() => load(returnId)}
			>{i18nMsg('vat-returns-reload', 'Relire')}</button
		>
	{:else}
		{@const d = phase.detail}
		{@const sens = sensDu(d)}
		{@const status = d.paymentStatus ?? ''}
		{@const paid = d.paymentEntryId != null}
		<dl class="grid grid-cols-[max-content_1fr] gap-x-3 gap-y-1">
			<dt class="text-muted-foreground">{i18nMsg('vat-returns-payment-computed', 'Montant calculé par Kesh')}</dt>
			<dd data-testid="vat-return-payment-computed">
				<span class="tabular-nums">{vatReturnPayablePhrase(d.computedAmountDue)}</span>
				{#if d.kind === 'correction'}
					<span class="text-muted-foreground">
						({i18nMsg(
							'vat-returns-payment-computed-correction',
							'total de la période : le montant du rectificatif est l’écart avec la version remplacée',
						)})</span
					>
				{/if}
			</dd>
			<dt class="text-muted-foreground">{i18nMsg('vat-returns-payment-rf', 'Référence RF')}</dt>
			<dd data-testid="vat-return-payment-rf-value" data-value={d.rfReference ?? ''}>
				{#if d.rfReference}
					<span class="font-mono">{formatRfReference(d.rfReference)}</span>
				{:else}
					<span class="text-muted-foreground">{i18nMsg('vat-returns-payment-rf-none', 'non saisie')}</span>
				{/if}
			</dd>
			<dt class="text-muted-foreground">{i18nMsg('vat-returns-payment-amount', 'Montant confirmé')}</dt>
			<dd data-testid="vat-return-payment-amount-value">
				{#if d.amountDue != null}
					<span class="tabular-nums">{vatReturnPayablePhrase(d.amountDue)}</span>
				{:else}
					<span class="text-muted-foreground">{i18nMsg('vat-returns-payment-amount-none', 'non saisi')}</span>
				{/if}
			</dd>
			<dt class="text-muted-foreground">{i18nMsg('vat-returns-payment-status', 'Statut')}</dt>
			<dd>
				<StatusBadge
					tone={vatPaymentStatusTone(status)}
					label={vatReturnPaymentStatusLabel(status, sens === 'refund')}
					data-testid="vat-return-payment-status"
					data-status={status}
				/>
			</dd>
			<dt class="text-muted-foreground">{i18nMsg('vat-returns-payment-due-label', 'Échéance')}</dt>
			<dd data-testid="vat-return-payment-due">
				{#if d.paymentDueDate}
					{formatSwissDate(d.paymentDueDate)}
				{:else if status === 'nothing_due' || d.kind !== 'annual'}
					{i18nMsg('vat-returns-payment-due-none', 'Aucune échéance : le montant à payer ou à recevoir est nul.')}
				{:else}
					{i18nMsg('vat-returns-payment-due-annual', 'L’AFC fixe l’échéance du solde de la concordance dans sa facture.')}
				{/if}
			</dd>
		</dl>

		{#if status === 'overdue'}
			<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-return-payment-interest">
				{#if sens === 'payment'}
					{i18nMsg(
						'vat-returns-payment-overdue-payment',
						'L’échéance du { $date } est passée : un intérêt moratoire court depuis le { $from } (art. 87 LTVA) ; Kesh ne le calcule pas, l’AFC le facture.',
						{ date: formatSwissDate(d.paymentDueDate ?? ''), from: formatSwissDate(d.interestFrom ?? '') },
					)}
				{:else if sens === 'refund'}
					{i18nMsg(
						'vat-returns-payment-overdue-refund',
						'Remboursement attendu depuis le { $date } ; l’AFC doit un intérêt rémunératoire dès le 61e jour (art. 88 al. 4 LTVA) ; Kesh ne le calcule pas.',
						{ date: formatSwissDate(d.paymentDueDate ?? '') },
					)}
				{:else}
					{i18nMsg(
						'vat-returns-payment-overdue-neutral',
						'L’échéance du { $date } est passée : un intérêt court depuis le { $from } (moratoire sur un supplément, art. 87 LTVA ; rémunératoire sur un remboursement, art. 88 al. 4 LTVA) ; Kesh ne le calcule pas.',
						{ date: formatSwissDate(d.paymentDueDate ?? ''), from: formatSwissDate(d.interestFrom ?? '') },
					)}
				{/if}
			</p>
		{/if}

		<!-- Story tva4b-6 (revue de code P1 puis P2, Q-0-5, M1, L1) — un décompte déposé non
		     comptabilisé reste proposé au paiement (aucun refus) : le panneau l'avertit et renvoie à
		     *Comptabiliser* (le panneau de l'écriture de décompte, au-dessus). Seulement si le serveur
		     dit le geste ouvert (`settlementPending` : déposé, méthode servie, sans écriture de
		     décompte) — rien pour une version rouverte, remplacée ou de méthode non servie, ni pour un
		     serveur qui ne sert pas le champ —, et sans montant confirmé non nul rien n'est dit (aucun
		     paiement n'est alors proposé). Le lien n'est montré qu'à un rôle qui peut écrire (NA4). -->
		{#if !paid && d.settlementPending === true && d.amountDue != null && isNonZeroDelta(d.amountDue)}
			<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-return-payment-not-settled">
				{i18nMsg(
					'vat-returns-payment-not-settled',
					'Ce décompte n’est pas encore comptabilisé : son paiement est déjà proposé au rapprochement, mais le compte de décompte ne se soldera qu’après la comptabilisation.',
				)}
				{#if writable}
					<a class="text-primary underline" href="#vat-return-settlement-title-{returnId}" data-testid="vat-return-payment-settle-link"
						>{i18nMsg('vat-returns-payment-settle-link', 'Comptabiliser')}</a
					>
				{/if}
			</p>
		{/if}

		{#if paid}
			<p>
				<a class="text-primary underline" href="/journal-entries/{d.paymentEntryId}" data-testid="vat-return-payment-entry"
					>{i18nMsg('vat-returns-payment-entry-link', 'Voir l’écriture de paiement')}</a
				>
			</p>
			<p class="text-muted-foreground" data-testid="vat-return-payment-paid-note">
				{i18nMsg(
					'vat-returns-payment-paid-note',
					'Pour changer la référence ou le montant, annulez d’abord le rapprochement du paiement.',
				)}
			</p>
		{:else if writable && !formOpen}
			<button type="button" class="rounded border px-3 py-1" data-testid="vat-return-payment-edit" onclick={() => ouvrirFormulaire(d)}>
				{#if d.rfReference || d.amountDue != null}
					{i18nMsg('vat-returns-payment-modify', 'Modifier la référence et le montant')}
				{:else}
					{i18nMsg('vat-returns-payment-enter', 'Saisir la référence et le montant')}
				{/if}
			</button>
		{/if}

		{#if writable && formOpen && !paid}
			<div class="space-y-3 rounded border bg-muted/20 p-3" data-testid="vat-return-payment-form">
				<div class="space-y-1">
					<label class="font-medium" for="vat-return-payment-rf-{returnId}">
						{i18nMsg('vat-returns-payment-rf-label', 'Référence RF (facultative)')}
					</label>
					<input
						id="vat-return-payment-rf-{returnId}"
						class="w-full rounded border px-2 py-1 font-mono"
						bind:this={rfInput}
						bind:value={rf}
						oninput={() => (rfError = null)}
						disabled={saving}
						aria-invalid={rfError !== null}
						aria-describedby={rfError !== null ? `vat-return-payment-rf-error-${returnId}` : undefined}
						data-testid="vat-return-payment-rf"
					/>
					{#if rfError}
						<p id="vat-return-payment-rf-error-{returnId}" class="text-xs text-destructive" data-testid="vat-return-payment-rf-error">{rfError}</p>
					{/if}
				</div>

				<fieldset class="space-y-1" data-testid="vat-return-payment-direction">
					<legend class="font-medium">{i18nMsg('vat-returns-payment-direction', 'Sens')}</legend>
					<label class="mr-4 inline-flex items-center gap-1">
						<input
							type="radio"
							name="vat-return-payment-direction-{returnId}"
							value="payment"
							checked={direction === 'payment'}
							onchange={() => (direction = 'payment')}
							disabled={saving}
							data-testid="vat-return-payment-direction-payment"
						/>
						{i18nMsg('vat-returns-payment-direction-payment', 'À payer à l’AFC')}
					</label>
					<label class="inline-flex items-center gap-1">
						<input
							type="radio"
							name="vat-return-payment-direction-{returnId}"
							value="refund"
							checked={direction === 'refund'}
							onchange={() => (direction = 'refund')}
							disabled={saving}
							data-testid="vat-return-payment-direction-refund"
						/>
						{i18nMsg('vat-returns-payment-direction-refund', 'À recevoir de l’AFC')}
					</label>
				</fieldset>

				<div class="space-y-1">
					<label class="font-medium" for="vat-return-payment-amount-{returnId}">
						{i18nMsg('vat-returns-payment-amount-label', 'Montant (CHF)')}
					</label>
					<input
						id="vat-return-payment-amount-{returnId}"
						class="w-48 rounded border px-2 py-1 text-right tabular-nums"
						inputmode="decimal"
						bind:value={amount}
						oninput={() => (amountError = null)}
						disabled={saving}
						aria-invalid={problem !== null || amountError !== null}
						data-testid="vat-return-payment-amount"
					/>
					{#if problem === 'ambiguous'}
						<p class="text-xs text-destructive" data-testid="vat-return-payment-amount-problem">
							{i18nMsg(
								'vat-returns-payment-amount-ambiguous',
								'Montant ambigu : écrivez les milliers avec une apostrophe (1’234) et les centimes avec un point (1.25).',
							)}
						</p>
					{:else if problem === 'unreadable'}
						<p class="text-xs text-destructive" data-testid="vat-return-payment-amount-problem">
							{i18nMsg('vat-returns-payment-amount-unreadable', 'Montant illisible : écrivez un montant positif, par exemple 1’250.50.')}
						</p>
					{/if}
					{#if amountError}
						<p class="text-xs text-destructive" data-testid="vat-return-payment-amount-error">{amountError}</p>
					{/if}
				</div>

				{#if proposed}
					<p class="text-xs text-muted-foreground" data-testid="vat-return-payment-proposed">
						{i18nMsg('vat-returns-payment-proposed', 'Proposé depuis le PDF du portail : vérifiez avant d’enregistrer.')}
					</p>
				{/if}
				{#if ambiguous.length > 0}
					<div class="text-xs" data-testid="vat-return-payment-ambiguous">
						<p>
							{i18nMsg(
								'vat-returns-payment-ambiguous',
								'Plusieurs valeurs trouvées dans le PDF du portail : choisissez à la main.',
							)}
						</p>
						<ul class="list-disc pl-5">
							{#each ambiguous as a, i (`${a}-${i}`)}
								<li class="font-mono">{a}</li>
							{/each}
						</ul>
					</div>
				{/if}
				{#if nothingFound}
					<p class="text-xs text-muted-foreground" data-testid="vat-return-payment-nothing-found">
						{i18nMsg('vat-returns-payment-nothing-found', 'Aucune valeur trouvée dans le PDF du portail.')}
					</p>
				{/if}
				<VatReturnNotices
					notices={proposalNotices}
					label={vatReturnServedNoticeLabel}
					testId="vat-return-payment-proposal-notices"
					itemTestId="vat-return-payment-proposal-notice"
				/>
				{#if formError}
					<p class="text-destructive" role="alert" data-testid="vat-return-payment-form-error">{formError}</p>
				{/if}

				<div class="flex flex-wrap gap-2">
					<button
						type="button"
						class="rounded border px-3 py-1 disabled:opacity-50"
						data-testid="vat-return-payment-propose"
						disabled={proposing || saving}
						onclick={() => void proposer()}>{i18nMsg('vat-returns-payment-propose', 'Proposer depuis le PDF du portail')}</button
					>
					<button
						type="button"
						class="rounded border bg-primary px-3 py-1 text-primary-foreground disabled:opacity-50"
						data-testid="vat-return-payment-save"
						disabled={!canSave}
						onclick={() => void enregistrer()}>{i18nMsg('vat-returns-payment-save', 'Enregistrer')}</button
					>
					<button type="button" class="rounded border px-3 py-1" data-testid="vat-return-payment-cancel" disabled={saving} onclick={resetForm}
						>{i18nMsg('vat-returns-cancel', 'Annuler')}</button
					>
				</div>
			</div>
		{/if}
	{/if}
</section>
