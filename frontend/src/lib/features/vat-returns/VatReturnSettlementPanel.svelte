<!--
  Story tva4b-5 (AC-1 à AC-7, AC-14) — le panneau de comptabilisation d'un décompte déposé. Il lit
  lui-même `GET …/settlement` (C-5-1) et montre ce que le serveur décide (C-5-3) :

  - `proposed` : « pas encore comptabilisé » et *Comptabiliser…* (Comptable, Administrateur, hors
    lecture seule, sauf `nothingToPost`) ; le dialogue relit la proposition, puis l'aperçu suit
    chaque changement de date ou de compte d'arrondi (C-5-9) ;
  - `settled` : l'écriture et son lien, *Annuler la comptabilisation…* si `cancellable`, sinon sa
    raison ;
  - `409 VAT_RETURN_NOT_FILED` et `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` à la lecture : des avis,
    non des erreurs.

  Le `POST` porte la `version` et le `fingerprint` de la dernière proposition lue et affichée ; une
  issue inconnue (`isSettlementOutcomeUnknown` : délai, coupure, et tout 5xx, une panne au `COMMIT`
  pouvant avoir écrit l'écriture) relit, jamais ne rejoue ; de même pour le `DELETE`. Après un geste réussi : relecture (signal partagé avec le
  panneau de paiement, C-5-17) et `onStale()` pour l'hôte.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import VatReturnNotices from './VatReturnNotices.svelte';
	import VatReturnSettleDialog from './VatReturnSettleDialog.svelte';
	import VatReturnSettlementCancelDialog from './VatReturnSettlementCancelDialog.svelte';
	import { vatReturnServedNoticeLabel, vatReturnSimpleManualEntry, vatReturnSimpleManualEntryDelta, vatSettlementCancelBlockedLabel } from './vat-returns-labels';
	import { cancelVatSettlement, getVatSettlement, settleVatReturn } from './vat-return-settlement.api';
	import { signalVatReturnChanged, vatReturnRefreshTick } from './vat-return-refresh.svelte';
	import type { VatSettlement, VatSettlementNotice, VatSettlementProposal } from './vat-returns.types';

	interface Props {
		/** Le décompte affiché (jamais un brouillon). */
		returnId: number;
		/** Le rôle peut écrire (`canWriteVatReturns`). */
		canWrite: boolean;
		/** Lecture seule (vue d'une version passée, C-5-13) : le lien, aucun bouton. */
		readOnly?: boolean;
		/** Relit l'hôte (liste et détail). */
		onStale: () => void;
		/**
		 * Story 86-5b (revue P5, M1) — la méthode du décompte affiché. En méthode simple, une version
		 * rouverte ou remplacée reçoit `409 VAT_RETURN_NOT_FILED` (ce refus passe avant
		 * `VAT_SETTLEMENT_METHOD_NOT_SERVED`, ordre de l'API), dont la phrase promet la
		 * comptabilisation du rectificatif ; le panneau dit alors qu'aucune version ne se comptabilise.
		 */
		method?: string;
		/**
		 * Story 86-5b (revue P7, L1) — le décompte affiché ne porte que l'écart avec ce qui est déjà passé
		 * (rectificatif, concordance annuelle) : en méthode simple, la phrase de l'écriture le rappelle.
		 */
		deltaOnly?: boolean;
	}

	let { returnId, canWrite, readOnly = false, onStale, method = 'effective', deltaOnly = false }: Props = $props();

	type Phase =
		| { kind: 'loading' }
		| { kind: 'error'; message: string }
		| { kind: 'notFiled'; message: string }
		| { kind: 'notServed'; message: string }
		| { kind: 'ready'; view: VatSettlement };

	/** Refus qui ferment le dialogue et relisent le panneau et l'hôte (AC-7). */
	const RELIRE_ET_HOTE = new Set(['VAT_RETURN_ALREADY_SETTLED', 'VAT_RETURN_NOT_SETTLED', 'VAT_RETURN_NOT_FILED']);
	/** Refus qui ferment le dialogue et relisent le panneau (AC-7). */
	const RELIRE = new Set(['VAT_SETTLEMENT_NOTHING_TO_POST', 'VAT_SETTLEMENT_PAID', 'VAT_SETTLEMENT_LATER_VERSION_SETTLED']);
	/** Le nom du paramètre du compte d'arrondi, tel que le refus de forme de l'aperçu le cite. */
	const PARAM_ARRONDI = 'roundingAccountId';

	const writable = $derived(canWrite && !readOnly);

	let phase = $state<Phase>({ kind: 'loading' });
	/** La phrase d'un geste qui a fermé son dialogue (refus, conflit, issue inconnue). */
	let message = $state<string | null>(null);
	/** Les avertissements de la réponse d'une comptabilisation réussie. */
	let doneWarnings = $state<VatSettlementNotice[]>([]);

	/** Jeton de lecture : seule la dernière réponse est retenue. */
	let readSeq = 0;
	/** Jeton des gestes : un geste parti pour un décompte précédent ne touche plus le panneau. */
	let gestureSeq = 0;

	// --- Dialogue de comptabilisation ---
	let settleOpen = $state(false);
	let opening = $state(false);
	let proposal = $state<VatSettlementProposal | null>(null);
	/** La `version` de la dernière lecture (une proposition `PROPOSAL_CHANGED` n'en porte pas). */
	let proposalVersion = 0;
	let date = $state('');
	let roundingAccountId = $state<number | null>(null);
	let previewing = $state(false);
	let previewSeq = 0;
	let dateError = $state<string | null>(null);
	/** Le refus de forme de l'aperçu qui nomme le compte d'arrondi, sous son champ (AC-7). */
	let roundingError = $state<string | null>(null);
	/** Le dernier aperçu a échoué : l'empreinte affichée n'est plus celle des choix en cours. */
	let previewFailed = $state(false);
	let dialogError = $state<string | null>(null);
	let dialogErrorAccounts = $state(false);
	let dialogInfo = $state<string | null>(null);
	let submitting = $state(false);

	// --- Confirmation d'annulation ---
	let cancelOpen = $state(false);
	let cancelling = $state(false);
	let cancelError = $state<string | null>(null);

	const canConfirm = $derived(
		proposal !== null &&
			date !== '' &&
			dateError === null &&
			roundingError === null &&
			!previewFailed &&
			proposal.blockers.length === 0 &&
			!proposal.nothingToPost,
	);

	/** Lit la vue du décompte `id` ; `quiet` garde l'état affiché pendant la relecture. */
	function load(id: number, quiet = false): void {
		const mySeq = ++readSeq;
		if (!quiet || phase.kind !== 'ready') phase = { kind: 'loading' };
		getVatSettlement(id).then(
			(view) => {
				if (mySeq === readSeq) phase = { kind: 'ready', view };
			},
			(err: unknown) => {
				if (mySeq !== readSeq) return;
				const msg = errorMessageOf(err);
				if (isApiError(err) && err.code === 'VAT_RETURN_NOT_FILED') phase = { kind: 'notFiled', message: msg };
				else if (isApiError(err) && err.code === 'VAT_SETTLEMENT_METHOD_NOT_SERVED') phase = { kind: 'notServed', message: msg };
				else phase = { kind: 'error', message: msg };
			},
		);
	}

	// Un décompte neuf, ou un geste signalé sur ce décompte (par ce panneau ou par celui du paiement).
	let lastId: number | null = null;
	$effect(() => {
		const id = returnId;
		vatReturnRefreshTick(id);
		untrack(() => {
			const neuf = id !== lastId;
			lastId = id;
			if (neuf) {
				gestureSeq += 1;
				settleOpen = false;
				cancelOpen = false;
				submitting = false;
				cancelling = false;
				opening = false;
				message = null;
				doneWarnings = [];
			}
			load(id, !neuf);
		});
	});

	/** Après un geste : le panneau (et celui du paiement) se relisent ; l'hôte aussi si demandé. */
	function relire(hote: boolean): void {
		signalVatReturnChanged(returnId);
		if (hote) onStale();
	}

	function resetDialog(p: VatSettlementProposal, version: number): void {
		proposal = p;
		proposalVersion = version;
		date = p.date ?? '';
		roundingAccountId = p.rounding?.accountId ?? null;
		dateError = null;
		roundingError = null;
		previewFailed = false;
		dialogError = null;
		dialogErrorAccounts = false;
		dialogInfo = null;
	}

	/** *Comptabiliser…* : relit la proposition (jamais une lecture ancienne), puis ouvre le dialogue. */
	async function ouvrir(): Promise<void> {
		const id = returnId;
		const mySeq = gestureSeq;
		opening = true;
		message = null;
		try {
			const view = await getVatSettlement(id);
			if (mySeq !== gestureSeq) return;
			phase = { kind: 'ready', view };
			if (view.state === 'proposed' && view.proposal) {
				resetDialog(view.proposal, view.version);
				settleOpen = true;
			}
		} catch (err) {
			if (mySeq !== gestureSeq) return;
			message = errorMessageOf(err);
			load(id, true);
		} finally {
			if (mySeq === gestureSeq) opening = false;
		}
	}

	/** Relit l'aperçu avec les deux choix en cours (C-5-9) ; seule la dernière réponse compte. */
	function preview(): void {
		if (date === '') return;
		const id = returnId;
		const mySeq = ++previewSeq;
		previewing = true;
		const rounding = proposal?.rounding ? roundingAccountId : null;
		getVatSettlement(id, { date, roundingAccountId: rounding }).then(
			(view) => {
				if (mySeq !== previewSeq) return;
				previewing = false;
				dateError = null;
				roundingError = null;
				previewFailed = false;
				if (view.state === 'proposed' && view.proposal) {
					proposal = view.proposal;
					proposalVersion = view.version;
					if (view.proposal.rounding) roundingAccountId = view.proposal.rounding.accountId ?? roundingAccountId;
				} else {
					// Comptabilisé ailleurs entre-temps : le dialogue n'a plus d'objet.
					settleOpen = false;
					phase = { kind: 'ready', view };
				}
			},
			(err: unknown) => {
				if (mySeq !== previewSeq) return;
				previewing = false;
				if (isApiError(err) && err.code === 'VALIDATION_ERROR') {
					// Le refus nomme le paramètre en cause (`routes::vat::requete`) : sous son champ.
					const msg = errorMessageOf(err);
					if (proposal?.rounding && msg.includes(PARAM_ARRONDI)) roundingError = msg;
					else dateError = msg;
				} else if (isApiError(err) && (err.code === 'VAT_RETURN_NOT_FILED' || err.code === 'VAT_RETURN_NOT_FOUND')) {
					settleOpen = false;
					message = errorMessageOf(err);
					relire(true);
				} else {
					// L'aperçu affiché n'est plus celui des choix en cours : Confirmer reste inactif.
					previewFailed = true;
					dialogError = errorMessageOf(err);
				}
			},
		);
	}

	/** Un choix change : les messages du choix précédent (refus, information) n'ont plus d'objet. */
	function effacerMessages(): void {
		dialogError = null;
		dialogErrorAccounts = false;
		dialogInfo = null;
	}

	function onDateChange(v: string): void {
		date = v;
		dateError = null;
		effacerMessages();
		preview();
	}

	function onRoundingChange(id: number | null): void {
		roundingAccountId = id;
		roundingError = null;
		effacerMessages();
		preview();
	}

	/** *Confirmer* : la `version`, la date, le compte d'arrondi et l'empreinte de la dernière proposition. */
	async function confirmer(): Promise<void> {
		if (!proposal || !canConfirm || previewing || submitting) return;
		const id = returnId;
		const mySeq = gestureSeq;
		const body: { version: number; date: string; roundingAccountId?: number; fingerprint: string } = {
			version: proposalVersion,
			date,
			fingerprint: proposal.fingerprint,
		};
		if (proposal.rounding && roundingAccountId !== null) body.roundingAccountId = roundingAccountId;
		submitting = true;
		dialogError = null;
		dialogErrorAccounts = false;
		dialogInfo = null;
		try {
			const r = await settleVatReturn(id, body);
			notifySuccess(i18nMsg('vat-returns-settlement-done-toast', 'Écriture de décompte passée.'));
			if (mySeq !== gestureSeq) return;
			settleOpen = false;
			doneWarnings = r.warnings ?? [];
			relire(true);
		} catch (err) {
			if (mySeq !== gestureSeq) return;
			surRefus(err);
		} finally {
			if (mySeq === gestureSeq) submitting = false;
		}
	}

	function surRefus(err: unknown): void {
		// Délai, coupure, 5xx ou erreur hors API : l'écriture a pu être passée ; relire, jamais rejouer.
		if (isSettlementOutcomeUnknown(err) || !isApiError(err)) {
			settleOpen = false;
			message = i18nMsg(
				'vat-returns-unknown-outcome',
				'La réponse n’est pas parvenue ; Kesh relit le décompte pour savoir si le geste a été fait.',
			);
			relire(true);
			return;
		}
		if (err.code === 'VAT_RETURN_NOT_FOUND') {
			settleOpen = false;
			onStale();
			return;
		}
		if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
			settleOpen = false;
			message = i18nMsg(
				'vat-returns-conflict-reloaded',
				'Le décompte a changé depuis l’ouverture de cette fenêtre ; il a été relu. Vérifiez son état avant de confirmer.',
			);
			relire(true);
			return;
		}
		if (err.code === 'VAT_SETTLEMENT_PROPOSAL_CHANGED') {
			const p = (err.details as { proposal?: VatSettlementProposal } | undefined)?.proposal;
			if (p) {
				// La version reste celle de la lecture précédente : le refus n'en porte aucune.
				resetDialog(p, proposalVersion);
				dialogInfo = i18nMsg(
					'vat-returns-settlement-proposal-changed',
					'La proposition a changé : vérifiez-la avant de confirmer.',
				);
				return;
			}
		}
		if (RELIRE_ET_HOTE.has(err.code) || RELIRE.has(err.code)) {
			settleOpen = false;
			message = errorMessageOf(err);
			relire(RELIRE_ET_HOTE.has(err.code));
			return;
		}
		dialogError = errorMessageOf(err);
		dialogErrorAccounts = err.code === 'VAT_SETTLEMENT_ACCOUNT_MISSING';
	}

	function ouvrirAnnulation(): void {
		cancelError = null;
		message = null;
		cancelOpen = true;
	}

	/** *Annuler la comptabilisation* : `DELETE { version }` de la lecture du panneau. */
	async function annuler(): Promise<void> {
		if (phase.kind !== 'ready' || cancelling) return;
		const id = returnId;
		const version = phase.view.version;
		const mySeq = gestureSeq;
		cancelling = true;
		cancelError = null;
		try {
			await cancelVatSettlement(id, version);
			notifySuccess(i18nMsg('vat-returns-settlement-cancelled-toast', 'Comptabilisation annulée.'));
			if (mySeq !== gestureSeq) return;
			cancelOpen = false;
			doneWarnings = [];
			relire(true);
		} catch (err) {
			if (mySeq !== gestureSeq) return;
			// Délai, coupure, 5xx : la contre-passation a pu être passée ; relire, jamais rejouer.
			if (isSettlementOutcomeUnknown(err)) {
				cancelOpen = false;
				message = i18nMsg(
					'vat-returns-unknown-outcome',
					'La réponse n’est pas parvenue ; Kesh relit le décompte pour savoir si le geste a été fait.',
				);
				relire(true);
			} else if (isApiError(err) && err.code === 'VAT_RETURN_NOT_FOUND') {
				cancelOpen = false;
				onStale();
			} else if (isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				cancelOpen = false;
				message = i18nMsg(
					'vat-returns-conflict-reloaded',
					'Le décompte a changé depuis l’ouverture de cette fenêtre ; il a été relu. Vérifiez son état avant de confirmer.',
				);
				relire(true);
			} else if (isApiError(err) && (RELIRE_ET_HOTE.has(err.code) || RELIRE.has(err.code))) {
				cancelOpen = false;
				const raison = err.code === 'VAT_SETTLEMENT_PAID' || err.code === 'VAT_SETTLEMENT_LATER_VERSION_SETTLED';
				message = raison ? `${errorMessageOf(err)} ${vatSettlementCancelBlockedLabel(err.code)}` : errorMessageOf(err);
				relire(RELIRE_ET_HOTE.has(err.code));
			} else {
				cancelError = errorMessageOf(err);
			}
		} finally {
			if (mySeq === gestureSeq) cancelling = false;
		}
	}
</script>

<section class="space-y-2 rounded border p-3" data-testid="vat-return-settlement" aria-labelledby="vat-return-settlement-title-{returnId}">
	<h3 class="font-medium" id="vat-return-settlement-title-{returnId}">
		{i18nMsg('vat-returns-settlement-title', 'Écriture de décompte')}
	</h3>

	{#if message}
		<p class="rounded border border-warning bg-warning-soft p-2 text-sm" role="status" data-testid="vat-return-settlement-message">{message}</p>
	{/if}
	<VatReturnNotices
		notices={doneWarnings}
		label={vatReturnServedNoticeLabel}
		testId="vat-return-settlement-warnings"
		itemTestId="vat-return-settlement-warning"
	/>

	{#if phase.kind === 'loading'}
		<p class="text-sm" role="status" data-testid="vat-return-settlement-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if phase.kind === 'error'}
		<div class="space-y-1">
			<p class="text-sm text-destructive" role="alert" data-testid="vat-return-settlement-error">{phase.message}</p>
			<button type="button" class="rounded border px-3 py-1 text-sm" data-testid="vat-return-settlement-reload" onclick={() => load(returnId)}
				>{i18nMsg('vat-returns-reload', 'Relire')}</button
			>
		</div>
	{:else if phase.kind === 'notFiled' && isSimpleVatMethod(method)}
		<div class="rounded border bg-muted/30 p-2 text-sm" role="status" data-testid="vat-return-settlement-not-served">
			<p>
				{i18nMsg(
					'vat-returns-settlement-not-served-simple',
					'Kesh ne comptabilise pas encore un décompte selon la méthode des taux de la dette fiscale nette ou des taux forfaitaires, ni ce décompte ni son rectificatif.',
				)}
			</p>
			<!-- Story 86-5b (passe P6, M1) : la phrase de l'écriture manuelle, la même que l'écart d'un
			     rectificatif (`vatReturnSimpleManualEntry`), puis le paiement. -->
			<p data-testid="vat-return-settlement-manual-entry">{vatReturnSimpleManualEntry()}</p>
			<!-- Revue P7 (L1) : une version rouverte ou remplacée peut avoir déjà son écriture ; reste l'écart.
			     Story 86-9 (renvoi de la P8 de 86-5b, L2) : pas sur une version initiale remplacée, vue en lecture
			     seule (elle ne se comptabilise pas, c'est la version courante qui se passe). -->
			{#if deltaOnly || !readOnly}
				<p data-testid="vat-return-settlement-manual-entry-delta">{vatReturnSimpleManualEntryDelta()}</p>
			{/if}
			<p>{i18nMsg('vat-returns-settlement-not-served-hint', 'Le paiement se suit ci-dessous comme pour tout décompte.')}</p>
		</div>
	{:else if phase.kind === 'notFiled'}
		<p class="rounded border bg-muted/30 p-2 text-sm" role="status" data-testid="vat-return-settlement-not-filed">{phase.message}</p>
	{:else if phase.kind === 'notServed'}
		<div class="rounded border bg-muted/30 p-2 text-sm" role="status" data-testid="vat-return-settlement-not-served">
			<p>{phase.message}</p>
			<!-- Story 86-5b (passe P6, M1) : la phrase de l'écriture manuelle, la même que l'écart d'un
			     rectificatif (`vatReturnSimpleManualEntry`), puis le paiement. -->
			<p data-testid="vat-return-settlement-manual-entry">{vatReturnSimpleManualEntry()}</p>
			{#if deltaOnly}
				<!-- Revue P7 (L1) : un rectificatif ou une concordance annuelle ne porte que l'écart. -->
				<p data-testid="vat-return-settlement-manual-entry-delta">{vatReturnSimpleManualEntryDelta()}</p>
			{/if}
			<p>{i18nMsg('vat-returns-settlement-not-served-hint', 'Le paiement se suit ci-dessous comme pour tout décompte.')}</p>
		</div>
	{:else if phase.view.state === 'settled' && phase.view.settled}
		{@const s = phase.view.settled}
		<div class="space-y-2 text-sm" data-testid="vat-return-settlement-done">
			<p>
				{i18nMsg('vat-returns-settlement-settled', 'Comptabilisé par l’écriture n° { $number } du { $date }', {
					number: s.entry.number,
					date: formatSwissDate(s.entry.date),
				})}
				—
				<a class="text-primary underline" href="/journal-entries/{s.entry.id}" data-testid="vat-return-settlement-entry"
					>{i18nMsg('vat-returns-settlement-entry-link', 'Voir l’écriture de décompte')}</a
				>
			</p>
			{#if writable}
				{#if s.cancellable}
					<button type="button" class="rounded border px-3 py-1" data-testid="vat-return-settlement-cancel" onclick={ouvrirAnnulation}
						>{i18nMsg('vat-returns-settlement-cancel', 'Annuler la comptabilisation…')}</button
					>
				{:else if s.cancelBlockedBy}
					<p class="text-muted-foreground" data-testid="vat-return-settlement-cancel-blocked">
						{vatSettlementCancelBlockedLabel(s.cancelBlockedBy)}
					</p>
				{/if}
			{/if}
		</div>
		<VatReturnSettlementCancelDialog
			open={cancelOpen}
			onOpenChange={(v) => {
				if (!cancelling) cancelOpen = v;
			}}
			entryNumber={s.entry.number}
			submitting={cancelling}
			errorMsg={cancelError}
			onConfirm={annuler}
		/>
	{:else if phase.view.state === 'proposed' && phase.view.proposal}
		<div class="space-y-2 text-sm">
			<p data-testid="vat-return-settlement-pending">
				{i18nMsg('vat-returns-settlement-pending', 'Ce décompte n’est pas encore comptabilisé.')}
			</p>
			{#if phase.view.proposal.nothingToPost}
				<p class="text-muted-foreground" data-testid="vat-return-settlement-nothing">
					{i18nMsg('vat-returns-settlement-nothing', 'L’écart avec les écritures déjà passées est nul : rien à comptabiliser.')}
				</p>
			{:else if writable}
				<button
					type="button"
					class="rounded border bg-primary px-3 py-1 text-primary-foreground disabled:opacity-50"
					data-testid="vat-return-settle"
					disabled={opening}
					onclick={() => void ouvrir()}>{i18nMsg('vat-returns-settlement-settle', 'Comptabiliser…')}</button
				>
			{/if}
		</div>
	{:else}
		<p class="text-sm" data-testid="vat-return-settlement-unknown">{phase.view.state}</p>
	{/if}

	{#if proposal}
		<VatReturnSettleDialog
			open={settleOpen}
			onOpenChange={(v) => {
				if (!submitting) settleOpen = v;
			}}
			{proposal}
			{date}
			{roundingAccountId}
			{onDateChange}
			{onRoundingChange}
			busy={previewing}
			{submitting}
			{canConfirm}
			{dateError}
			{roundingError}
			errorMsg={dialogError}
			errorAccountsLink={dialogErrorAccounts}
			infoMsg={dialogInfo}
			onConfirm={() => void confirmer()}
		/>
	{/if}
</section>
