<!--
  Story 84-3b (AC-7) — « J'ai déposé ce décompte » : un seul dialogue, trois étapes.

  1. **Confirmation** : ce que le dépôt gèle et ce qui reste permis ; l'envoi part **sans accusé**.
  2. **Brouillon périmé** (`409 VAT_RETURN_STALE`, C-3b-6) : les écarts que rend le serveur (aucune
     comparaison recalculée ici). `acknowledgeable` se lit **en premier** (C-0-20) : `false` (réglage
     de l'année changé) → la phrase du serveur (`message` du corps), ni case ni bouton ; sinon une
     case explicite active seule *Enregistrer le dépôt*, qui renvoie avec `acknowledgeStale: true`
     (C-0-15 : le dépôt enregistre un fait).
  3. **Après le dépôt** : l'avertissement « rectificatif probable » si l'accusé a servi, les
     `notices` de la réponse (`vatReturnNoticeLabel`), puis la proposition du verrou de période si
     la réponse la porte (C-3b-7) ; sinon le dialogue se ferme sur le succès.

  `409 OPTIMISTIC_LOCK_CONFLICT`, `409 VAT_RETURN_ALREADY_FILED` et tout `404` ferment le dialogue
  sur le message du serveur (la section relit la liste) ; toute autre erreur reste dans le dialogue,
  la case cochée ne se perd pas. Fermer (Échap, *Annuler*) n'envoie rien. Générique sur `kind` :
  84-4b le réemploie pour un rectificatif (prop `notice`).

  Story 86-9 (revue P1 du point bloquant, 2) — **lignes que Kesh ne compte pas** (`409
  VAT_RETURN_LINES_NOT_COUNTED`, choix provisoire, à confirmer par le décideur TVA) : une étape qui liste
  chaque ligne (écriture, montant, ce qu'elle est, `VatReturnLinesNotCounted`) et une case
  explicite ; *Enregistrer le dépôt sans ces lignes* renvoie avec `acknowledgeLinesNotCounted: true` (et l'accusé du
  brouillon périmé s'il a été donné).

  Story 84-5 (AC-22) — la concordance annuelle le réemploie par des propriétés **facultatives** :
  titre et texte propres de l'étape 1, case d'accusé qui seule active *Confirmer*,
  `acknowledgeIrreversible` dans chaque corps envoyé, avertissement propre, phrases de
  `basisChanged` et du `blocking` à l'étape périmé. Sans elles, le rendu de 84-3b est inchangé.
-->
<script lang="ts">
	import { tick, type Snippet } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import {
		vatFormActivityLineLabel,
		vatFormBoxLabelFor,
		vatFormNetRateText,
		vatFormRateLineLabel,
		vatFormUnavailableLabel,
		VAT_FORM_UNAVAILABLE_LABELS,
	} from '$lib/features/vat-form/vat-form-labels';
	import VatBooksLockProposal from './VatBooksLockProposal.svelte';
	import { fileVatReturn } from './vat-returns.api';
	import { lineNotServedTotals } from '$lib/features/vat-form/line-not-served';
	import VatReturnLinesNotCounted from './VatReturnLinesNotCounted.svelte';
	import { vatReturnNoticeLabel } from './vat-returns-labels';
	import VatReturnNotices from './VatReturnNotices.svelte';
	import type { VatReturnDetail, VatReturnFiled, VatReturnLinesNotCountedDetails, VatReturnNotice, VatReturnStaleDetails } from './vat-returns.types';

	interface Props {
		/** Le brouillon à déposer. */
		vatReturn: VatReturnDetail;
		/** Phrase propre au geste, rendue à l'étape 1 (rectificatif de 84-4b). */
		notice?: Snippet;
		/** Fermeture sans dépôt (Annuler, Échap). */
		onCancel: () => void;
		/** Le dépôt est enregistré (le dialogue se ferme) : la section relit la liste. */
		onFiled: (result: VatReturnFiled) => void;
		/** Refus qui ferme le dialogue (version périmée, déjà déposé, `404`) : message du serveur. */
		onConflict: (message: string) => void;
		// Story 84-5 (AC-22) — propriétés FACULTATIVES de la concordance annuelle ; absentes, le
		// dialogue rend exactement celui de 84-3b.
		/** Titre propre de l'étape 1. */
		confirmTitle?: string;
		/** Texte propre de l'étape 1, qui remplace les gels d'une période (rendu après `notice`). */
		confirmBody?: Snippet;
		/** Libellé d'une case d'accusé qui seule active le bouton de l'étape 1. */
		confirmAckLabel?: string;
		/** Libellé propre du bouton de l'étape 1. */
		confirmButtonLabel?: string;
		/** Vrai : chaque envoi porte `acknowledgeIrreversible: true`. */
		acknowledgeIrreversible?: boolean;
		/** Phrase propre de l'avertissement « rectificatif probable » (étape périmé et après le dépôt). */
		staleWarning?: string;
		/** Phrase de `basisChanged` à l'étape périmé. */
		staleBasisChangedLabel?: string;
		/** Phrases du `blocking` rendu par `VAT_RETURN_STALE`, à l'étape périmé. */
		staleBlockingLabels?: (blocking: NonNullable<VatReturnStaleDetails['blocking']>) => string[];
		/**
		 * Story 84-5 (revue de code P1, M1) : la phrase d'une notice de la réponse du dépôt ; absente,
		 * `vatReturnNoticeLabel`. La concordance annuelle y passe `vatAnnualNoticeLabel` (ses notices
		 * ne sont pas celles d'une période).
		 */
		noticeLabel?: (notice: VatReturnNotice) => string;
	}

	let {
		vatReturn,
		notice,
		onCancel,
		onFiled,
		onConflict,
		confirmTitle,
		confirmBody,
		confirmAckLabel,
		confirmButtonLabel,
		acknowledgeIrreversible = false,
		staleWarning,
		staleBasisChangedLabel,
		staleBlockingLabels,
		noticeLabel = vatReturnNoticeLabel,
	}: Props = $props();

	/** L'accusé de l'étape 1 (seulement si `confirmAckLabel` est posé). */
	let confirmAck = $state(false);

	type Etape = 'confirm' | 'stale' | 'lines' | 'after';
	let etape = $state<Etape>('confirm');
	let busy = $state(false);
	let error = $state<string | null>(null);
	let stale = $state<VatReturnStaleDetails | null>(null);
	/** Le `message` du corps de `VAT_RETURN_STALE` (phrase du réglage changé, C-0-20). */
	let staleMessage = $state('');
	let ack = $state(false);
	let result = $state<VatReturnFiled | null>(null);
	/** Story 86-9 — l'accusé du brouillon périmé déjà donné, renvoyé avec celui des lignes. */
	let staleSent = $state(false);
	/** Story 86-9 — les lignes que Kesh ne compte pas (`details.lines` de `VAT_RETURN_LINES_NOT_COUNTED`). */
	let notCounted = $state<VatReturnLinesNotCountedDetails>({});
	let ackLines = $state(false);

	const acknowledgeable = $derived(stale?.acknowledgeable !== false);
	const motif = $derived.by<string | null>(() => {
		if (!stale) return null;
		if (stale.settingsChanged) return staleMessage;
		if (stale.reason) {
			// Revue de code P1 (L1) : un motif de 83-2b connu prend son libellé ; tout autre refus du
			// recalcul (`VAT_PERIOD_NOT_FOUND`, sans `reason`) une phrase générique, jamais le code brut.
			const r = stale.reason.reason;
			return r && r in VAT_FORM_UNAVAILABLE_LABELS
				? vatFormUnavailableLabel(r)
				: i18nMsg(
						'vat-returns-stale-reason-other',
						'Kesh n’a pas pu recalculer le décompte de la période depuis vos livres : les écarts ne peuvent pas être listés.',
					);
		}
		return null;
	});

	// Revue de code P1 (L4) : à chaque changement d'étape, le focus va au titre de l'étape (le bouton
	// focalisé de l'étape précédente a disparu) ; le lecteur d'écran l'annonce.
	$effect(() => {
		if (etape === 'confirm') return;
		void tick().then(() => {
			document.querySelector<HTMLElement>('[data-testid="vat-returns-file-dialog"] [data-step-title]')?.focus();
		});
	});

	const FERMANTS = new Set(['OPTIMISTIC_LOCK_CONFLICT', 'VAT_RETURN_ALREADY_FILED']);

	async function envoyer(acknowledgeStale: boolean, acknowledgeLinesNotCounted = false): Promise<void> {
		if (busy) return;
		busy = true;
		error = null;
		try {
			const r = acknowledgeLinesNotCounted
				? await fileVatReturn(vatReturn.id, vatReturn.version, acknowledgeStale, acknowledgeIrreversible, true)
				: acknowledgeIrreversible
					? await fileVatReturn(vatReturn.id, vatReturn.version, acknowledgeStale, true)
					: await fileVatReturn(vatReturn.id, vatReturn.version, acknowledgeStale);
			result = r;
			if (!r.booksLock.canAdvance && !r.staleAcknowledged && r.notices.length === 0) {
				onFiled(r);
				return;
			}
			etape = 'after';
		} catch (e) {
			if (isApiError(e) && e.status === 409 && e.code === 'VAT_RETURN_STALE' && !acknowledgeStale) {
				stale = (e.details ?? {}) as VatReturnStaleDetails;
				staleMessage = errorMessageOf(e);
				ack = false;
				etape = 'stale';
			} else if (isApiError(e) && e.status === 409 && e.code === 'VAT_RETURN_LINES_NOT_COUNTED' && !acknowledgeLinesNotCounted) {
				notCounted = (e.details ?? {}) as VatReturnLinesNotCountedDetails;
				staleSent = acknowledgeStale;
				ackLines = false;
				etape = 'lines';
			} else if (isApiError(e) && (e.status === 404 || (e.status === 409 && FERMANTS.has(e.code)))) {
				onConflict(errorMessageOf(e));
			} else {
				error = errorMessageOf(e);
			}
		} finally {
			busy = false;
		}
	}

	function fermerApres(): void {
		if (result) onFiled(result);
	}

	function montant(v: string): string {
		return formatReportAmount(v);
	}

	function libelleDuTaux(list: string, category: string): string {
		return vatFormRateLineLabel(list === 'acquisitions' ? 'acquisition' : 'supply', category);
	}

	/** Story 86-5b (AC-16) — la liste des écarts d'activité (`list` d'un écart d'un brouillon périmé). */
	const LISTE_DES_ACTIVITES = 'suppliesPerActivity';

	/** Un impôt d'écart, ou « — » s'il manque (activité sans taux net). */
	function impot(v: string | null): string {
		return v === null ? '—' : montant(v);
	}

	function surFermeture(open: boolean): void {
		// Revue de code P1 (M1) : Échap ne ferme pas pendant l'envoi — un dépôt enregistré après la
		// fermeture laisserait l'écran sur un brouillon déjà déposé.
		if (open || busy) return;
		if (etape === 'after') fermerApres();
		else onCancel();
	}

	/** *Annuler* : sans effet pendant l'envoi (M1), même si le clic passe le bouton désactivé. */
	function annuler(): void {
		if (!busy) onCancel();
	}
</script>

{#snippet avertissementRectificatif()}
	<p class="rounded border border-warning bg-warning-soft p-3" role="status" data-testid="vat-returns-stale-rectificatif-probable">
		{staleWarning ??
			i18nMsg(
				'vat-returns-stale-rectificatif-probable',
				'Ces chiffres diffèrent de vos livres : un décompte rectificatif sera probablement nécessaire. Gardez une copie du fichier que vous avez envoyé à l’AFC.',
			)}
	</p>
{/snippet}

<Dialog.Root open={true} onOpenChange={surFermeture}>
	<!-- Story 84-7 : le dialogue défile au-delà de 90 % de la hauteur — le dépôt d'une concordance
	     peut rendre assez de notices pour pousser ses boutons hors de l'écran (E2E de la concordance). -->
	<Dialog.Content
		class="max-h-[90vh] overflow-y-auto"
		data-testid="vat-returns-file-dialog"
		data-step={etape}
		showCloseButton={!busy}
		onEscapeKeydown={(e) => {
			if (busy) e.preventDefault();
		}}
		onInteractOutside={(e) => {
			if (busy) e.preventDefault();
		}}
	>
		{#if etape === 'confirm'}
			<Dialog.Header>
				<Dialog.Title>{confirmTitle ?? i18nMsg('vat-returns-file-title', 'J’ai déposé ce décompte')}</Dialog.Title>
			</Dialog.Header>
			<div class="space-y-2 text-sm" data-testid="vat-returns-file-confirm">
				{@render notice?.()}
				{#if confirmBody}
					{@render confirmBody()}
				{:else}
				<p class="font-medium">
					{i18nMsg('vat-returns-file-only-after', 'Confirmez seulement après avoir déposé le fichier XML sur le portail de l’AFC.')}
				</p>
				<p>{i18nMsg('vat-returns-file-freezes', 'Le dépôt gèle :')}</p>
				<ul class="list-disc pl-5" data-testid="vat-returns-file-freezes">
					<li>
						{i18nMsg(
							'vat-returns-file-freeze-entries',
							'les écritures comptées dans ce décompte : ni leurs montants ni leurs codes TVA ne se modifient, et elles ne se suppriment plus, quelle que soit leur date ;',
						)}
					</li>
					<li>
						{i18nMsg(
							'vat-returns-file-freeze-period',
							'la période du { $start } au { $end } : aucune ligne codée n’y entre plus, ne s’y modifie ni ne s’y recode ;',
							{ start: formatSwissDate(vatReturn.periodStart), end: formatSwissDate(vatReturn.periodEnd) },
						)}
					</li>
					<li>{i18nMsg('vat-returns-file-freeze-rates', 'les taux de TVA appliqués à ces écritures.')}</li>
				</ul>
				<p data-testid="vat-returns-file-allowed">
					{i18nMsg(
						'vat-returns-file-allowed',
						'Restent permis : le journal, le libellé, les comptes analytiques et le lettrage ; une écriture correctrice datée d’une période ouverte.',
					)}
				</p>
				<p>
					{i18nMsg(
						'vat-returns-file-how-to-correct',
						'En cas d’erreur, un administrateur peut rouvrir le décompte pour déposer un rectificatif.',
					)}
				</p>
				{/if}
				{#if confirmAckLabel}
					<label class="flex items-start gap-2">
						<input type="checkbox" class="mt-1" data-testid="vat-returns-file-confirm-ack" bind:checked={confirmAck} />
						<span>{confirmAckLabel}</span>
					</label>
				{/if}
				{#if error}
					<p class="text-destructive" role="alert" data-testid="vat-returns-file-error">{error}</p>
				{/if}
			</div>
			<Dialog.Footer>
				<Button variant="outline" onclick={annuler} disabled={busy} data-testid="vat-returns-file-cancel">
					{i18nMsg('vat-returns-cancel', 'Annuler')}
				</Button>
				<Button
					onclick={() => envoyer(false)}
					disabled={busy || (confirmAckLabel !== undefined && !confirmAck)}
					data-testid="vat-returns-file-confirm-button"
				>
					{confirmButtonLabel ?? i18nMsg('vat-returns-file-confirm', 'J’ai déposé ce décompte')}
				</Button>
			</Dialog.Footer>
		{:else if etape === 'stale' && stale}
			<Dialog.Header>
				<Dialog.Title tabindex={-1} data-step-title
					>{i18nMsg('vat-returns-stale-title', 'Vos livres ont changé depuis le brouillon')}</Dialog.Title
				>
			</Dialog.Header>
			<div class="space-y-2 text-sm" data-testid="vat-returns-stale">
				{#if !acknowledgeable}
					<p data-testid="vat-returns-stale-not-acknowledgeable">{staleMessage}</p>
				{:else}
					{#if stale.basisChanged && staleBasisChangedLabel}
						<p data-testid="vat-returns-stale-basis-changed">{staleBasisChangedLabel}</p>
					{/if}
					{#if staleBlockingLabels && (stale.blocking ?? []).length > 0}
						<ul class="list-disc pl-5" data-testid="vat-returns-stale-blocking">
							{#each staleBlockingLabels(stale.blocking ?? []) as phrase, i (i)}
								<li>{phrase}</li>
							{/each}
						</ul>
					{/if}
					{#if motif !== null}
						<p data-testid="vat-returns-stale-reason">{motif}</p>
					{:else}
						{#if (stale.figures ?? []).length > 0}
							<ul class="list-disc pl-5" data-testid="vat-returns-stale-figures">
								{#each stale.figures ?? [] as f (f.box)}
									<li data-box={f.box} data-testid="vat-returns-stale-figure">
										{i18nMsg(
											'vat-returns-stale-figure',
											'{ $box } { $label } : brouillon { $snapshot }, grand livre { $ledger }',
											{ box: f.box, label: vatFormBoxLabelFor(f.box, vatReturn.method), snapshot: montant(f.snapshot), ledger: montant(f.ledger) },
										)}
									</li>
								{/each}
							</ul>
						{/if}
						{#if (stale.rates ?? []).length > 0}
							<ul class="list-disc pl-5" data-testid="vat-returns-stale-rates">
								{#each stale.rates ?? [] as r, i (`${r.list}-${r.box}-${r.list === LISTE_DES_ACTIVITES ? r.activityId : r.category}-${r.rate}-${i}`)}
									{#if r.list === LISTE_DES_ACTIVITES}
										<!-- Story 86-5b (AC-16) : un écart d'activité, taux déjà composé, impôt « — » s'il manque. -->
										<li data-testid="vat-returns-stale-activity">
											{i18nMsg(
												'vat-returns-stale-activity',
												'{ $activity } { $rate } : chiffre d’affaires brouillon { $snapshotBase }, grand livre { $ledgerBase } ; impôt brouillon { $snapshotTax }, grand livre { $ledgerTax }',
												{
													activity: vatFormActivityLineLabel({
														activityNumber: r.activityNumber ?? String(r.activityId ?? ''),
														label: r.label ?? '',
													}),
													rate: vatFormNetRateText(r.rate),
													snapshotBase: montant(r.snapshotBase),
													ledgerBase: montant(r.ledgerBase),
													snapshotTax: impot(r.snapshotTax),
													ledgerTax: impot(r.ledgerTax),
												},
											)}
										</li>
									{:else}
										<li data-testid="vat-returns-stale-rate">
											{i18nMsg(
												'vat-returns-stale-rate',
												'{ $box } { $label } { $rate } % : base brouillon { $snapshotBase }, grand livre { $ledgerBase } ; impôt brouillon { $snapshotTax }, grand livre { $ledgerTax }',
												{
													box: r.box,
													label: libelleDuTaux(r.list, r.category ?? ''),
													rate: r.rate === null ? '—' : formatSwissRate(r.rate, i18nLocale()),
													snapshotBase: montant(r.snapshotBase),
													ledgerBase: montant(r.ledgerBase),
													snapshotTax: impot(r.snapshotTax),
													ledgerTax: impot(r.ledgerTax),
												},
											)}
										</li>
									{/if}
								{/each}
							</ul>
						{/if}
						{#if (stale.linesAdded ?? 0) + (stale.linesRemoved ?? 0) + (stale.linesChanged ?? 0) > 0}
							<p data-testid="vat-returns-stale-lines">
								{i18nMsg(
									'vat-returns-stale-lines',
									'Lignes codées : { $added } ajoutée(s), { $removed } retirée(s), { $changed } modifiée(s).',
									{ added: stale.linesAdded ?? 0, removed: stale.linesRemoved ?? 0, changed: stale.linesChanged ?? 0 },
								)}
							</p>
						{/if}
						{#if stale.header?.uid}
							<p data-testid="vat-returns-stale-header-uid">{i18nMsg('vat-returns-stale-header-uid', 'Le numéro TVA a changé.')}</p>
						{/if}
						{#if stale.header?.organisationName}
							<p data-testid="vat-returns-stale-header-name">
								{i18nMsg('vat-returns-stale-header-name', 'Le nom de la société a changé.')}
							</p>
						{/if}
					{/if}
					<!-- Intégration 84-5 / 84-4b : une concordance annuelle ne se corrige ni par une période
					     suivante ni par un rectificatif ; son propre avertissement (`staleWarning`) le dit. -->
					{#if vatReturn.kind !== 'annual'}
						<p data-testid="vat-returns-stale-later">
							{#if vatReturn.kind === 'correction'}
								<!-- Story 84-4b, revue de code P1 (L5) : un rectificatif se corrige par un autre. -->
								{i18nMsg(
									'vat-returns-stale-later-correction',
									'Les écarts se corrigeront par un nouveau rectificatif de la période, après ce dépôt.',
								)}
							{:else}
								{i18nMsg(
									'vat-returns-stale-later',
									'Les écarts entreront dans le décompte d’une période suivante, ou se corrigeront par un rectificatif.',
								)}
							{/if}
						</p>
					{/if}
					{@render avertissementRectificatif()}
					<label class="flex items-start gap-2">
						<input type="checkbox" class="mt-1" data-testid="vat-returns-stale-ack" bind:checked={ack} />
						<span>{i18nMsg('vat-returns-stale-ack', 'J’ai déposé les chiffres du brouillon ; je les enregistre tels quels.')}</span>
					</label>
				{/if}
				{#if error}
					<p class="text-destructive" role="alert" data-testid="vat-returns-file-error">{error}</p>
				{/if}
			</div>
			<Dialog.Footer>
				<Button variant="outline" onclick={annuler} disabled={busy} data-testid="vat-returns-file-cancel">
					{i18nMsg('vat-returns-cancel', 'Annuler')}
				</Button>
				{#if acknowledgeable}
					<Button onclick={() => envoyer(true)} disabled={!ack || busy} data-testid="vat-returns-stale-submit">
						{i18nMsg('vat-returns-stale-submit', 'Enregistrer le dépôt')}
					</Button>
				{/if}
			</Dialog.Footer>
		{:else if etape === 'lines'}
			<Dialog.Header>
				<Dialog.Title tabindex={-1} data-step-title
					>{i18nMsg('vat-returns-lines-not-counted-title', 'Des lignes ne sont pas comptées dans ce décompte')}</Dialog.Title
				>
			</Dialog.Header>
			<div class="space-y-2 text-sm" data-testid="vat-returns-lines-not-counted">
				<p>
					{i18nMsg(
						'vat-returns-lines-not-counted-intro',
						'Kesh ne compte pas ces lignes. Faites vérifier leur traitement, au besoin par l’AFC, avant de déposer.',
					)}
				</p>
				<VatReturnLinesNotCounted lines={notCounted.lines ?? []} method={vatReturn.method} totals={notCounted} why />
				<label class="flex items-start gap-2">
					<input type="checkbox" class="mt-1" data-testid="vat-returns-lines-not-counted-ack" bind:checked={ackLines} />
					<span
						>{i18nMsg(
							'vat-returns-lines-not-counted-ack',
							'J’ai fait vérifier le traitement de ces lignes ; j’enregistre ce dépôt sans elles.',
						)}
						{lineNotServedTotals(notCounted, vatReturn.method).join(' ')}</span
					>
				</label>
				{#if error}
					<p class="text-destructive" role="alert" data-testid="vat-returns-file-error">{error}</p>
				{/if}
			</div>
			<Dialog.Footer>
				<Button variant="outline" onclick={annuler} disabled={busy} data-testid="vat-returns-file-cancel">
					{i18nMsg('vat-returns-cancel', 'Annuler')}
				</Button>
				<Button onclick={() => envoyer(staleSent, true)} disabled={!ackLines || busy} data-testid="vat-returns-lines-not-counted-submit">
					{i18nMsg('vat-returns-lines-not-counted-submit', 'Enregistrer le dépôt sans ces lignes')}
				</Button>
			</Dialog.Footer>
		{:else if etape === 'after' && result}
			<Dialog.Header>
				<Dialog.Title tabindex={-1} data-step-title>{i18nMsg('vat-returns-file-after-title', 'Dépôt enregistré')}</Dialog.Title>
			</Dialog.Header>
			<div class="space-y-3 text-sm" data-testid="vat-returns-file-after">
				{#if result.staleAcknowledged}
					{@render avertissementRectificatif()}
				{/if}
				<!-- Story 84-4b (AC-5) : phrases, ce que la concordance a déclaré et liens d'action, par le
				     composant commun ; Story 84-5 (revue P1, M1) : la phrase de chaque notice par
				     `noticeLabel` (celle de la concordance annuelle pour son dépôt). -->
				<VatReturnNotices
					notices={result.notices}
					testId="vat-returns-file-notices"
					itemTestId="vat-returns-file-notice"
					statusPerItem
					label={noticeLabel}
					method={vatReturn.method}
				/>
				{#if result.booksLock.canAdvance}
					<VatBooksLockProposal booksLock={result.booksLock} onDone={fermerApres} />
				{/if}
			</div>
			{#if !result.booksLock.canAdvance}
				<Dialog.Footer>
					<Button onclick={fermerApres} data-testid="vat-returns-file-close">{i18nMsg('vat-returns-close', 'Fermer')}</Button>
				</Dialog.Footer>
			{/if}
		{/if}
	</Dialog.Content>
</Dialog.Root>
