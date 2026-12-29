<!--
  Story 84-3b (AC-4 à AC-10) — le panneau du dépôt de la période choisie, générique sur `kind`
  (C-3b-5) :

  - **aucun dépôt** (`none`) : *Préparer le dépôt*, désactivé avec sa raison (C-3b-9) ;
  - **brouillon** (`draft`, ou `reopened` avec `draftId`) : chiffres figés, *Télécharger le XML*,
    *J'ai déposé ce décompte*, *Supprimer le brouillon* (ce dernier décidé sur le statut **du
    décompte lu**, jamais sur celui de la période) ;
  - **déposée** ou **rouverte** : la version courante en lecture seule (`VatReturnFiledView`),
    entourée de ce qui ne vaut que pour elle.

  Le serveur reste juge : tout refus s'affiche par son message traduit. `onUpdated(vatReturn)`
  remplace le décompte affiché, `onStale()` relit la liste puis le décompte ; les deux sont passés
  aux panneaux insérés aux repères (84-4b, 84-6b).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import VatFormFigures from '$lib/features/vat-form/VatFormFigures.svelte';
	import { vatFormUnavailableLabel } from '$lib/features/vat-form/vat-form-labels';
	import VatReturnFiledView from './VatReturnFiledView.svelte';
	import VatReturnXmlButton from './VatReturnXmlButton.svelte';
	import VatReturnFileDialog from './VatReturnFileDialog.svelte';
	import VatReturnDeleteDialog from './VatReturnDeleteDialog.svelte';
	import { toast } from 'svelte-sonner';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { isSettlementOutcomeUnknown, isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import VatReturnReopenDialog from './VatReturnReopenDialog.svelte';
	import VatReturnDelta from './VatReturnDelta.svelte';
	import VatReturnNotices from './VatReturnNotices.svelte';
	import VatReturnDocumentsPanel from './VatReturnDocumentsPanel.svelte';
	import VatReturnSettlementPanel from './VatReturnSettlementPanel.svelte';
	import VatReturnPaymentPanel from './VatReturnPaymentPanel.svelte';
	import VatInstalmentsSummary from '$lib/features/vat-instalments/VatInstalmentsSummary.svelte';
	import { createVatReturn, createVatReturnCorrection, getVatReturn, reopenVatReturn } from './vat-returns.api';
	import { vatReturnPayablePhrase } from './vat-returns-labels';
	import { correctionRefusalAction, periodCorrectionActions, type CorrectionRefusalAction } from './vat-returns-correction';
	import type {
		VatFilingFormState,
		VatFilingPeriod,
		VatReturnDetail,
		VatReturnNotice,
		VatReturnSummary,
	} from './vat-returns.types';

	interface Props {
		year: number;
		/** La période de la liste de l'année, avec son statut de dépôt. */
		filingPeriod: VatFilingPeriod;
		/** Le décompte courant (déposé ou rouvert), lu par `getVatReturn(currentReturnId)`. */
		current: VatReturnDetail | null;
		/** Le brouillon de la période, lu par `getVatReturn(draftId)`. */
		draft: VatReturnDetail | null;
		/** L'état du formulaire de la période (C-3b-3). */
		formState: VatFilingFormState;
		/** Le rôle peut préparer, déposer, supprimer (`canWriteVatReturns`). */
		canWrite: boolean;
		/** Remplace le décompte affiché. */
		onUpdated: (vatReturn: VatReturnDetail) => void;
		/** Relit la liste de l'année, puis le décompte. */
		onStale: () => void;
		/** Ouvre les lignes non comptées du formulaire (83-2b). */
		onShowUncounted?: () => void;
		/** Story 84-4b — le rôle de la session (*Rouvrir* : Administrateur seul). */
		role?: string | null;
		/** Story 84-4b — le libellé de la période (`vatFormPeriodLabel`), titre du dialogue. */
		periodLabel?: string;
		/**
		 * Story 84-4b — `returns[]` de la liste de l'année : la version courante (genre) y est lue par
		 * `currentReturnId`, la concordance déposée et la date de la version remplacée aussi. Absent :
		 * le détail `current` en tient lieu.
		 */
		yearReturns?: readonly VatReturnSummary[];
	}

	let {
		year,
		filingPeriod,
		current,
		draft,
		formState,
		canWrite,
		onUpdated,
		onStale,
		onShowUncounted,
		role = null,
		periodLabel = '',
		yearReturns,
	}: Props = $props();

	let preparing = $state(false);
	let prepareError = $state<string | null>(null);
	/** Message d'un refus qui a fermé un dialogue (la liste est relue). */
	let message = $state<string | null>(null);
	let fileOpen = $state(false);
	let deleteOpen = $state(false);

	const status = $derived(filingPeriod.filing.status);
	const hasDraft = $derived(filingPeriod.filing.draftId !== null);
	const showsFiled = $derived(status === 'filed' || status === 'reopened');

	/** La raison qui désactive *Préparer le dépôt* (C-3b-9), ou `null`. */
	const prepareBlock = $derived.by<{
		kind: 'provisional' | 'unavailable' | 'form-error' | 'blocking' | 'loading';
		text: string;
	} | null>(() => {
		if (formState.provisional)
			return {
				kind: 'provisional',
				text: i18nMsg(
					'vat-returns-prepare-provisional',
					'La période n’est pas terminée : le dépôt se prépare dès le lendemain de son dernier jour.',
				),
			};
		if (!formState.served) {
			if (formState.unavailableReason)
				return { kind: 'unavailable', text: vatFormUnavailableLabel(formState.unavailableReason) };
			// Revue de code P1 (L2) : un formulaire illisible dit sa raison ; seul le chargement en cours n'en a pas.
			if (formState.error)
				return {
					kind: 'form-error',
					text: i18nMsg(
						'vat-returns-prepare-form-error',
						'Le formulaire de la période n’a pas pu être lu : le dépôt se prépare une fois le formulaire affiché.',
					),
				};
			return { kind: 'loading', text: '' };
		}
		if (formState.blocking) {
			// Story 86-5b (AC-10) — le taux net manquant seul a sa raison ; champ absent : comme avant.
			const causes = formState.blockingCauses;
			if (causes?.netRateMissing && !causes.uncounted)
				return {
					kind: 'blocking',
					text: i18nMsg(
						'vat-returns-prepare-blocking-net-rate-missing',
						'Le taux net d’une activité manque pour l’année : le dépôt se prépare une fois le taux saisi.',
					),
				};
			return {
				kind: 'blocking',
				text: i18nMsg('vat-returns-prepare-blocking', 'Le formulaire porte un avertissement à corriger avant le dépôt.'),
			};
		}
		return null;
	});

	/** Story 86-5b (AC-10) — le lien vers les lignes non comptées, seulement s'il en reste. */
	const offreLignesNonComptees = $derived(formState.blockingCauses?.uncounted ?? true);

	const RELIRE_APRES_REFUS = new Set(['VAT_RETURN_DRAFT_EXISTS', 'VAT_RETURN_ALREADY_FILED']);

	async function preparer(): Promise<void> {
		if (preparing || prepareBlock !== null) return;
		preparing = true;
		prepareError = null;
		message = null;
		try {
			await createVatReturn(year, filingPeriod.number);
			onStale();
		} catch (e) {
			prepareError = errorMessageOf(e);
			if (isApiError(e) && RELIRE_APRES_REFUS.has(e.code)) onStale();
		} finally {
			preparing = false;
		}
	}

	function surDepot(): void {
		fileOpen = false;
		// Revue de code P1 (L2) : les avertissements de la réouverture ne valent plus pour la période
		// redéposée (ceux du dépôt sont montrés par le dialogue).
		notices = [];
		onStale();
	}

	function surSuppression(): void {
		deleteOpen = false;
		notices = [];
		onStale();
	}

	function surConflit(m: string): void {
		fileOpen = false;
		deleteOpen = false;
		message = m;
		onStale();
	}

	// ------------------------------------------------------------------ Story 84-4b

	/** La version courante de la liste (`returns[]` par `currentReturnId`), ou le détail à défaut. */
	const currentSummary = $derived.by<Pick<VatReturnSummary, 'id' | 'kind'> | null>(() => {
		const id = filingPeriod.filing.currentReturnId;
		if (id === null) return null;
		if (yearReturns) return yearReturns.find((r) => r.id === id) ?? null;
		return current && current.id === id ? current : null;
	});
	const actions = $derived(periodCorrectionActions(filingPeriod.filing, currentSummary, role));
	/** Une concordance annuelle est déposée pour l'année (signal, jamais refus — C-0-12, C-4b-14). */
	const annualFiled = $derived((yearReturns ?? []).some((r) => r.kind === 'annual' && r.status === 'filed'));
	/** La version que remplace le brouillon rectificatif (pour sa date de dépôt). */
	const remplacee = $derived(
		draft?.supersedesId != null ? ((yearReturns ?? []).find((r) => r.id === draft.supersedesId) ?? null) : null,
	);

	/** Les notices de la réponse du dernier geste ; elles ne se relisent pas (Q-4b-3). */
	let notices = $state<VatReturnNotice[]>([]);
	/** La phrase d'un conflit de version relu (panneau). */
	let conflict = $state<string | null>(null);
	/** La phrase d'une issue inconnue (réponse non parvenue). */
	let unknownOutcome = $state(false);
	/** L'action qui suit le dernier refus (AC-10). */
	let refusal = $state<CorrectionRefusalAction | null>(null);
	let correcting = $state(false);

	let reopenOpen = $state(false);
	let reopenSubmitting = $state(false);
	let reopenError = $state('');
	let reopenInfo = $state('');
	/** Le verrou optimiste de la version, relu à l'ouverture du dialogue (jamais une lecture ancienne). */
	let lockVersion = $state<number | null>(null);
	/** Revue de code P2 (L-2) — la version refusée par un conflit : jamais renvoyée. */
	let versionRefusee = $state<number | null>(null);
	/** Revue de code P2 (L-3) — le jeton de la dernière ouverture du dialogue (réponse tardive ignorée). */
	let reopenSeq = 0;

	const PHRASE_CONFLIT = () =>
		i18nMsg(
			'vat-returns-conflict-reloaded',
			'Le décompte a changé depuis l’ouverture de cette fenêtre ; il a été relu. Vérifiez son état avant de confirmer.',
		);

	function oublier(): void {
		message = null;
		conflict = null;
		unknownOutcome = false;
		refusal = null;
	}

	/**
	 * Le traitement commun d'un échec de geste (réouverture, préparation) : issue inconnue → phrase
	 * et relecture, sans rejeu ; conflit → phrase et relecture ; sinon le message du serveur et
	 * l'action de l'AC-10. Rend `true` si le dialogue de réouverture doit rester ouvert.
	 */
	function surEchec(e: unknown, dansLeDialogue: boolean, lecture = false): boolean {
		// Revue de code P2 (issue 14) : pour un geste qui écrit, délai, coupure ET tout 5xx — une panne au
		// COMMIT a pu écrire ; relire, jamais rejouer. Une simple lecture (`lecture`) n'écrit rien : un 5xx y
		// reste un refus, avec le message du serveur.
		if (lecture ? isUnknownOutcome(e) : isSettlementOutcomeUnknown(e)) {
			unknownOutcome = true;
			onStale();
			return false;
		}
		const action = correctionRefusalAction(e);
		const texte = errorMessageOf(e);
		switch (action?.kind) {
			case 'conflict':
				if (dansLeDialogue) {
					reopenInfo = PHRASE_CONFLIT();
					// Revue de code P2 (L-2) : la version refusée ne repart pas ; *Rouvrir* attend le
					// détail relu d'une autre version.
					versionRefusee = lockVersion;
					lockVersion = null;
				} else conflict = PHRASE_CONFLIT();
				onStale();
				return dansLeDialogue;
			case 'reload-user':
				message = texte;
				// Le rôle a pu être retiré : l'utilisateur courant se relit, puis l'écran.
				void Promise.resolve(authState.hydrate()).finally(onStale);
				return false;
			case 'not-found':
				message = i18nMsg(
					'vat-returns-version-not-found',
					'Ce décompte est introuvable : il a pu être supprimé. La période a été relue.',
				);
				onStale();
				return false;
			case 'reload':
				if (dansLeDialogue && !action.closeDialog) {
					reopenError = texte;
					onStale();
					return true;
				}
				message = texte;
				onStale();
				return false;
			case 'open-current':
			case 'show-draft':
				refusal = action;
				if (dansLeDialogue) {
					reopenError = texte;
					return true;
				}
				message = texte;
				return false;
			default:
				if (dansLeDialogue) {
					reopenError = texte;
					return true;
				}
				message = texte;
				return false;
		}
	}

	/** Ouvre le dialogue de réouverture et relit la version (son verrou optimiste). */
	async function ouvrirReouverture(): Promise<void> {
		if (!current) return;
		oublier();
		reopenError = '';
		reopenInfo = '';
		lockVersion = null;
		versionRefusee = null;
		reopenOpen = true;
		const seq = ++reopenSeq;
		try {
			const v = await getVatReturn(current.id);
			if (seq !== reopenSeq || !reopenOpen) return;
			lockVersion = v.version;
			if (v.status !== 'filed') {
				reopenOpen = false;
				onStale();
			}
		} catch (e) {
			// Revue de code P2 (L-3) : la lecture d'un dialogue annulé ou rouvert depuis ne dit plus rien.
			if (seq !== reopenSeq || !reopenOpen) return;
			// Revue de code P1 (M1) : sans verrou lu, le dialogue n'a rien à confirmer ; il se ferme
			// et le refus s'affiche dans le panneau, *Rouvrir…* restant offert.
			reopenOpen = false;
			surEchec(e, false, true);
		}
	}

	/** Ferme le dialogue de réouverture (Annuler, Échap) : sa lecture en vol est oubliée. */
	function fermerReouverture(): void {
		reopenSeq++;
		reopenOpen = false;
	}

	async function rouvrir(motif: string): Promise<void> {
		if (!current || lockVersion === null || reopenSubmitting) return;
		reopenSubmitting = true;
		reopenError = '';
		reopenInfo = '';
		refusal = null;
		try {
			const r = await reopenVatReturn(current.id, { version: lockVersion, motif });
			reopenOpen = false;
			notices = r.notices ?? [];
			toast.success(i18nMsg('vat-returns-reopened', 'Décompte rouvert.'));
			onStale();
		} catch (e) {
			reopenOpen = surEchec(e, true);
		} finally {
			reopenSubmitting = false;
		}
	}

	// Après un conflit relu (AC-11) : si la version n'est plus déposée, le dialogue se ferme et
	// l'écran montre le nouvel état ; sinon le nouveau verrou est celui de la version relue.
	$effect(() => {
		if (!reopenOpen || reopenSubmitting || !current) return;
		if (current.status !== 'filed') reopenOpen = false;
		else if (reopenInfo !== '' && current.version !== versionRefusee) lockVersion = current.version;
	});

	async function preparerRectificatif(): Promise<void> {
		if (!current || correcting) return;
		correcting = true;
		oublier();
		try {
			const r = await createVatReturnCorrection(current.id, current.version);
			notices = r.notices ?? [];
			onStale();
		} catch (e) {
			surEchec(e, false);
		} finally {
			correcting = false;
		}
	}

	/** L'action qui suit un refus, sous son message (AC-10). */
	function suivreRefus(): void {
		refusal = null;
		reopenOpen = false;
		onStale();
	}
</script>

{#snippet actionDuRefus()}
	{#if refusal?.kind === 'open-current'}
		<button type="button" class="rounded border px-3 py-1 text-sm" data-testid="vat-return-refusal-open-current" onclick={suivreRefus}
			>{i18nMsg('vat-returns-refusal-open-current', 'Ouvrir la version déposée')}</button
		>
	{:else if refusal?.kind === 'show-draft'}
		<button type="button" class="rounded border px-3 py-1 text-sm" data-testid="vat-return-refusal-show-draft" onclick={suivreRefus}
			>{i18nMsg('vat-returns-refusal-show-draft', 'Voir le brouillon')}</button
		>
	{/if}
{/snippet}

{#snippet avertissementDuRectificatif()}
	<p class="rounded border border-warning bg-warning-soft p-3" data-testid="vat-returns-file-correction-warning">
		{i18nMsg(
			'vat-returns-file-correction-warning',
			'La version { $previous } sera remplacée : elle restera lisible dans l’historique, mais ne fera plus foi. Le fichier à envoyer est un décompte rectificatif (type « rectificatif » du portail).',
			{ previous: draft?.delta?.previousRevision ?? remplacee?.revision ?? '' },
		)}
	</p>
{/snippet}

<section class="space-y-4 rounded border p-4" data-testid="vat-returns-panel" data-status={status}>
	{#if message}
		<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-message">{message}</p>
	{/if}
	<!-- Story 84-4b (AC-10, AC-11) : action d'un refus, conflit relu, issue inconnue. -->
	{#if !reopenOpen}{@render actionDuRefus()}{/if}
	{#if conflict}
		<p class="rounded border border-warning bg-warning-soft p-2 text-sm" role="status" data-testid="vat-returns-conflict">{conflict}</p>
	{/if}
	{#if unknownOutcome}
		<p class="rounded border border-warning bg-warning-soft p-2 text-sm" role="status" data-testid="vat-returns-unknown-outcome">
			{i18nMsg(
				'vat-returns-unknown-outcome',
				'La réponse n’est pas parvenue ; Kesh relit le décompte pour savoir si le geste a été fait.',
			)}
		</p>
	{/if}
	{#if unknownOutcome || actions.reload}
		<button type="button" class="rounded border px-3 py-1 text-sm" data-testid="vat-return-reload" onclick={() => onStale()}
			>{i18nMsg('vat-returns-reload', 'Relire')}</button
		>
	{/if}
	<VatReturnNotices {notices} method={(draft ?? current)?.method ?? 'effective'} />

	{#if status === 'none' && !hasDraft}
		{#if canWrite}
			<div class="space-y-2" data-testid="vat-returns-prepare-block">
				<p class="text-sm">
					{i18nMsg(
						'vat-returns-prepare-help',
						'Préparer le dépôt fige les chiffres de la période dans un brouillon, dont vous téléchargerez le fichier XML à déposer sur le portail de l’AFC.',
					)}
				</p>
				<button
					type="button"
					class="rounded border bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-50"
					data-testid="vat-returns-prepare"
					disabled={preparing || prepareBlock !== null}
					aria-describedby={prepareBlock && prepareBlock.text ? 'vat-returns-prepare-reason' : undefined}
					onclick={preparer}>{i18nMsg('vat-returns-prepare', 'Préparer le dépôt')}</button
				>
				{#if prepareBlock && prepareBlock.text}
					<p id="vat-returns-prepare-reason" class="text-sm text-muted-foreground" data-testid="vat-returns-prepare-reason" data-reason={prepareBlock.kind}>
						{prepareBlock.text}
						{#if prepareBlock.kind === 'blocking' && onShowUncounted && offreLignesNonComptees}
							<button type="button" class="underline" data-testid="vat-returns-prepare-show-uncounted" onclick={onShowUncounted}
								>{i18nMsg('vat-returns-prepare-show-uncounted', 'voir les lignes non comptées')}</button
							>
						{/if}
					</p>
				{/if}
				{#if prepareError}
					<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-prepare-error">{prepareError}</p>
				{/if}
			</div>
		{:else}
			<p class="text-sm" data-testid="vat-returns-none-readonly">{i18nMsg('vat-returns-none-readonly', 'Aucun dépôt pour cette période.')}</p>
		{/if}
	{/if}

	{#if hasDraft}
		{#if draft}
			<div class="space-y-3" data-testid="vat-returns-draft">
				<h3 class="text-lg font-semibold" data-testid="vat-returns-draft-title">
					{#if draft.kind === 'correction'}
						{i18nMsg('vat-returns-draft-title-correction', 'Brouillon du rectificatif — version { $revision }', {
							revision: draft.revision,
						})}
					{:else}
						{i18nMsg('vat-returns-draft-title', 'Brouillon de dépôt')}
					{/if}
				</h3>
				{#if draft.kind === 'correction' && draft.delta}
					<!-- Story 84-4b (AC-7) : la version remplacée. -->
					<p class="text-sm" data-testid="vat-returns-correction-replaces">
						{i18nMsg('vat-returns-correction-replaces', 'remplace la version { $previous } déposée le { $date }', {
							previous: draft.delta.previousRevision,
							date: remplacee?.filedAt ? formatSwissDateTime(remplacee.filedAt) : '',
						})}
					</p>
				{/if}
				<p class="text-sm" data-testid="vat-returns-draft-created">
					{i18nMsg('vat-returns-draft-created', 'Créé le { $date }', { date: formatSwissDateTime(draft.createdAt) })}
				</p>
				<p class="text-sm font-medium" data-testid="vat-returns-draft-amount">{vatReturnPayablePhrase(draft.totals.payableRounded)}</p>
				<p class="text-sm text-muted-foreground">
					{i18nMsg(
						'vat-returns-draft-help',
						'Le brouillon fige les chiffres au moment de sa création. Si vous modifiez la période ensuite, Kesh vous le signalera au dépôt.',
					)}
				</p>
				{#if draft.kind === 'correction' && draft.delta}
					<!-- Story 84-4b (AC-8) : l'écart au-dessus des chiffres, tel que servi. -->
					<VatReturnDelta delta={draft.delta} method={draft.method} />
				{/if}
				<details class="rounded border p-3" data-testid="vat-returns-draft-figures-details">
					<summary class="cursor-pointer font-medium">{i18nMsg('vat-returns-draft-figures', 'Chiffres figés dans le brouillon')}</summary>
					<div class="mt-3">
						<VatFormFigures
							figures={draft.figures}
							suppliesPerRate={draft.suppliesPerRate}
							suppliesPerActivity={draft.suppliesPerActivity ?? []}
							method={draft.method}
							acquisitions={draft.acquisitions}
							totals={draft.totals}
							roundPayableTo5ct={draft.roundPayableTo5ct}
							interactive={false}
							testIdPrefix="vat-returns-draft-figures"
						/>
					</div>
				</details>
				<div class="flex flex-wrap items-start gap-2">
					<VatReturnXmlButton vatReturnId={draft.id} onGone={onStale} />
					{#if canWrite && draft.status === 'draft'}
						<button
							type="button"
							class="rounded border bg-primary px-3 py-1 text-sm text-primary-foreground"
							data-testid="vat-returns-file"
							onclick={() => {
								message = null;
								fileOpen = true;
							}}>{i18nMsg('vat-returns-file', 'J’ai déposé ce décompte')}</button
						>
						<button
							type="button"
							class="rounded border px-3 py-1 text-sm"
							data-testid="vat-returns-delete"
							onclick={() => {
								message = null;
								deleteOpen = true;
							}}>{i18nMsg('vat-returns-delete', 'Supprimer le brouillon')}</button
						>
					{/if}
				</div>
				<!-- 84-6b : pièces (brouillon) -->
				<VatReturnDocumentsPanel returnId={draft.id} status={draft.status} {onStale} />
			</div>
			{#if fileOpen}
				<VatReturnFileDialog
					vatReturn={draft}
					notice={draft.kind === 'correction' ? avertissementDuRectificatif : undefined}
					onCancel={() => (fileOpen = false)}
					onFiled={surDepot}
					onConflict={surConflit}
				/>
			{/if}
			{#if deleteOpen}
				<VatReturnDeleteDialog
					vatReturn={draft}
					onCancel={() => (deleteOpen = false)}
					onDeleted={surSuppression}
					onConflict={surConflit}
				/>
			{/if}
		{:else}
			<p class="text-sm" data-testid="vat-returns-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
		{/if}
	{/if}

	{#if showsFiled}
		{#if current}
			{#if status === 'reopened'}
				<div class="space-y-1 rounded border border-warning bg-warning-soft p-3 text-sm" data-testid="vat-returns-reopened">
					<p data-testid="vat-returns-reopened-by">
						{#if current.reopenedByLabel}
							{i18nMsg('vat-returns-reopened-on-by', 'Rouverte le { $date } par { $author } : { $reason }', {
								date: current.reopenedAt ? formatSwissDateTime(current.reopenedAt) : '',
								author: current.reopenedByLabel,
								reason: current.reopenReason ?? '',
							})}
						{:else}
							{i18nMsg('vat-returns-reopened-on', 'Rouverte le { $date } : { $reason }', {
								date: current.reopenedAt ? formatSwissDateTime(current.reopenedAt) : '',
								reason: current.reopenReason ?? '',
							})}
						{/if}
					</p>
					<p>
						{i18nMsg(
							'vat-returns-reopened-help',
							'Les écritures de la période se corrigent ; le dépôt du rectificatif la refigera.',
						)}
					</p>
				</div>
			{/if}
			<VatReturnFiledView vatReturn={current} onGone={onStale} />
			{#if status === 'filed'}
				<p class="text-sm" data-testid="vat-returns-filed-immutable">
					{i18nMsg(
						'vat-returns-filed-immutable',
						'Ce décompte ne se modifie plus et ne se supprime pas. Les écritures qu’il compte sont gelées.',
					)}
				</p>
			{/if}
			<p class="text-sm" data-testid="vat-returns-books-lock-link">
				{i18nMsg('vat-returns-books-lock-link-label', 'Verrou de période :')}
				<a class="text-primary underline" href="/settings"
					>{i18nMsg('vat-returns-books-lock-link', 'Paramètres → Verrou de période')}</a
				>
			</p>
			<!-- 84-4b : rouvrir, historique -->
			<!-- Story 84-4b (AC-1, AC-6) : les gestes de correction, décidés par `periodCorrectionActions`. -->
			{#if actions.reopen}
				<div data-testid="vat-returns-reopen-block">
					<button type="button" class="rounded border px-3 py-1 text-sm" data-testid="vat-return-reopen" onclick={ouvrirReouverture}
						>{i18nMsg('vat-returns-reopen', 'Rouvrir…')}</button
					>
				</div>
			{:else if actions.askAdmin}
				<p class="text-sm" data-testid="vat-returns-reopen-ask-admin">
					{i18nMsg('vat-returns-reopen-ask-admin', 'Pour corriger ce décompte, un administrateur doit le rouvrir.')}
				</p>
			{/if}
			{#if actions.prepareCorrection}
				<div class="space-y-2" data-testid="vat-returns-prepare-correction-block">
					<p class="text-sm" data-testid="vat-returns-prepare-correction-hint">
						{i18nMsg(
							'vat-returns-prepare-correction-hint',
							'Corrigez d’abord les écritures de la période, à leur vraie date ; le rectificatif reprend alors la période entière telle que le grand livre la donne.',
						)}
					</p>
					{#if annualFiled}
						<p class="rounded border border-warning bg-warning-soft p-2 text-sm" data-testid="vat-returns-prepare-correction-annual">
							{i18nMsg(
								'vat-returns-prepare-correction-annual',
								'Une concordance annuelle est déposée pour cette année ; elle a pu déclarer déjà une part de cette correction. Le rectificatif déclarera l’écart entier avec la version remplacée.',
							)}
						</p>
					{/if}
					<button
						type="button"
						class="rounded border bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-50"
						data-testid="vat-return-prepare-correction"
						disabled={correcting}
						onclick={preparerRectificatif}>{i18nMsg('vat-returns-prepare-correction', 'Préparer le rectificatif')}</button
					>
				</div>
			{/if}
			{#if reopenOpen}
				<VatReturnReopenDialog
					open={reopenOpen}
					onOpenChange={(v) => {
						if (!v && !reopenSubmitting) fermerReouverture();
					}}
					{periodLabel}
					{annualFiled}
					submitting={reopenSubmitting}
					loading={lockVersion === null}
					errorMsg={reopenError}
					infoMsg={reopenInfo}
					refusalAction={actionDuRefus}
					onConfirm={rouvrir}
				/>
			{/if}
			<!-- 84-6b : pièces -->
			<VatReturnDocumentsPanel returnId={current.id} status={current.status} {onStale} />
			<!-- tva4b-5 : comptabiliser et payer (C-5-2 (a)) -->
			<VatReturnSettlementPanel returnId={current.id} {canWrite} {onStale} method={current.method} deltaOnly={current.kind !== 'initial'} />
			<VatReturnPaymentPanel returnId={current.id} {canWrite} {onStale} />
			<!-- 87-5b : acomptes -->
			{#if current.instalments}
				<VatInstalmentsSummary year={current.year} instalments={current.instalments} />
			{/if}
			<p class="text-sm text-muted-foreground" data-testid="vat-returns-filed-ledger-note">
				{i18nMsg(
					'vat-returns-filed-ledger-note',
					'Le formulaire ci-dessous est calculé depuis vos livres actuels ; les chiffres déposés sont ceux ci-dessus.',
				)}
			</p>
		{:else}
			<p class="text-sm" data-testid="vat-returns-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
		{/if}
	{/if}
</section>
