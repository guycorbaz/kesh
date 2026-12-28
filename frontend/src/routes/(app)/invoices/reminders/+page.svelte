<!--
  Story 21-6b (#231) — Page « Rappels ».
  Liste des factures à rappeler (groupées par débiteur) + envoi e-mail unitaire
  (aperçu éditable, choix de niveau) + envoi lot { accepted, failed } + rappel
  manuel. Anti-double-submit = protection critique (le backend n'en a aucune).

  Story 118-1 (#2270) — quand la réponse d'un envoi se perd, seul ou en lot, la page
  ne dit plus « échec » : la fenêtre se ferme (ou la sélection se vide), un avis nomme
  les factures et la liste se relit. Kesh avertit, il n'empêche pas un second envoi.
  Story 120-6a (#2274) — de même pour un rappel manuel, avec son propre avis.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { Mail, FileText } from '@lucide/svelte';
	import { onMount } from 'svelte';

	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isSettlementOutcomeUnknown, isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { LINK_UNDERLINE_CLASS } from '$lib/shared/navigation/link-class';
	import {
		listReminders,
		getReminderPreview,
		sendReminder,
		sendReminderBatch,
		recordManualReminder,
	} from '$lib/features/reminders/reminders.api';
	import { listDunningLevels } from '$lib/features/dunning/dunning.api';
	import type {
		ContactGroup,
		ReminderCandidate,
		ReminderPreviewResponse,
		SendReminderBatchResponse,
	} from '$lib/features/reminders/reminders.types';
	import ReminderNoEmailBadge from '$lib/features/reminders/ReminderNoEmailBadge.svelte';
	import ReminderTerminalBadge from '$lib/features/reminders/ReminderTerminalBadge.svelte';
	import ReminderSendDialog from '$lib/features/reminders/ReminderSendDialog.svelte';
	import ManualReminderDialog from '$lib/features/reminders/ManualReminderDialog.svelte';
	import ReminderBatchReport from '$lib/features/reminders/ReminderBatchReport.svelte';
	import { formatSwissDate } from '$lib/features/reports/reports.api';

	/** Cap dur backend (BATCH_TOO_LARGE au-delà, après dédup). */
	const BATCH_CAP = 20;

	const canManage = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);

	let groups = $state<ContactGroup[]>([]);
	// 105-4 (#2118) : `loading` vaut vrai dès l'ouverture ; `loadError` : l'avis d'une lecture en échec.
	let loading = $state(true);
	let loadError = $state('');
	let loadSeq = 0;

	// Sélection lot : Set d'invoiceId (réassigné pour la réactivité runes).
	let selected = $state<Set<number>>(new Set());
	// hasEmail par invoiceId, pour interdire la sélection d'un contact sans e-mail.
	let emailByInvoice = $state<Map<number, boolean>>(new Map());
	// Niveau max configuré (dunning_levels). Le rappel MANUEL autorise le saut
	// vers n'importe quel niveau existant (D18) — contrairement à l'unitaire,
	// borné au prochain. Récupéré au chargement (la liste des candidats ne le
	// porte pas). `0` avant chargement → le manuel retombe sur son défaut sûr.
	let maxConfiguredLevel = $state(0);
	/** Story 67-1b (AC 4) — frais de chaque niveau configuré ; `null` = liste illisible. */
	let levelFees = $state<Record<number, string> | null>(null);

	// --- Flags anti-double-submit (couche C : le PARENT possède l'état) ---
	let batchSending = $state(false);
	let sendingUnit = $state(false);
	let savingManual = $state(false);

	let batchReport = $state<SendReminderBatchResponse | null>(null);
	/**
	 * 120-6a (#2292) — identifiant → numéro affiché des factures du lot, pour le compte rendu : relevé
	 * avant la relecture, car une facture peut quitter la liste.
	 */
	let batchLabels = $state.raw<ReadonlyMap<number, string>>(new Map());

	/**
	 * 118-1 (#2270) — les factures dont un envoi n'a pas eu de réponse : identifiant → numéro affiché.
	 * Le numéro est gardé ici, car la facture peut quitter la liste relue. L'avis reste jusqu'à ce qu'on
	 * quitte la page, ou qu'un envoi réussi ou un rappel manuel enregistré en retire les factures.
	 */
	let unknownInvoices = $state<Map<number, string>>(new Map());

	/**
	 * 120-6a (#2274) — les factures dont l'enregistrement d'un rappel MANUEL n'a pas eu de réponse. À part
	 * d'`unknownInvoices` : cet avis-là parle d'un e-mail parti et du destinataire. Une facture en sort
	 * quand un rappel manuel réussit pour elle, et par ce seul geste.
	 */
	let unknownManual = $state<Map<number, string>>(new Map());

	// --- Modale envoi unitaire ---
	let sendOpen = $state(false);
	let sendError = $state('');
	let sendPreview = $state<ReminderPreviewResponse | null>(null);
	let previewLoading = $state(false);
	let sendTarget = $state<ReminderCandidate | null>(null);

	// --- Modale rappel manuel ---
	let manualOpen = $state(false);
	let manualError = $state('');
	let manualTarget = $state<ReminderCandidate | null>(null);

	/**
	 * 105-4 (#2118) : la page est « occupée » tant qu'un envoi (groupé ou unitaire), un rappel manuel,
	 * un aperçu ou une relecture de la liste est en cours ; pendant ce temps rien d'autre ne se lance
	 * (le serveur accepte la ré-émission d'un même niveau : un second e-mail partirait au débiteur).
	 */
	const occupe = $derived(batchSending || sendingUnit || savingManual || previewLoading || loading);

	async function load() {
		if (!canManage) return;
		const seq = ++loadSeq;
		loadError = '';
		loading = true;
		try {
			// La LISTE des candidats est le fetch primaire (fonction cœur de la
			// page). Le nombre de niveaux configurés n'est utile qu'au saut du
			// rappel manuel (feature secondaire) : on le charge séparément, en
			// dégradation gracieuse — un échec de la config ne doit PAS vider la
			// page ni empêcher d'envoyer des rappels (le manuel retombe alors sur
			// le prochain niveau).
			//
			// ⚠️ Anti-race : TOUS les awaits d'abord, puis UN SEUL garde `seq`,
			// puis TOUTES les écritures d'état. Un garde par-await laisserait le
			// chemin `catch` de la config (ou le code partagé) écraser l'état d'un
			// `load()` plus récent avec des données périmées (deux load()
			// concurrents : envoi lot puis rappel manuel).
			const res = await listReminders();
			let maxLevel = 0;
			// Story 67-1b (AC 4) : la liste gardée ENTIÈRE — les frais de chaque niveau
			// bornent le champ « frais » du rappel manuel ; `null` = illisible.
			let fees: Record<number, string> | null = null;
			try {
				const levels = await listDunningLevels();
				maxLevel = levels.reduce((mx, l) => Math.max(mx, l.levelNumber), 0);
				fees = Object.fromEntries(levels.map((l) => [l.levelNumber, l.feeAmount]));
			} catch {
				maxLevel = 0; // le dialog manuel retombe sur nextLevel
			}
			if (seq !== loadSeq) return; // unique garde, après TOUS les awaits
			groups = res.groups;
			maxConfiguredLevel = maxLevel;
			levelFees = fees;
			const m = new Map<number, boolean>();
			for (const g of res.groups) for (const inv of g.invoices) m.set(inv.invoiceId, g.hasEmail);
			emailByInvoice = m;
			// Purge la sélection des factures qui ne sont plus dans la liste OU
			// qui ne sont plus sélectionnables (contact ayant perdu son e-mail,
			// facture devenue terminale) — évite un lot voué à un échec par item.
			selected = new Set(
				[...selected].filter((id) => {
					const inv = res.groups.flatMap((g) => g.invoices).find((i) => i.invoiceId === id);
					return inv !== undefined && (m.get(id) ?? false) && !inv.terminal;
				}),
			);
		} catch (err) {
			if (seq !== loadSeq) return;
			// 105-4 (#2118, charte TA7) : toujours un texte, dans l'avis à la place de la liste ; plus de
			// toast. `selected` n'est pas vidée : elle revient, purgée, avec la liste relue.
			loadError = errorMessageOf(
				err,
				i18nMsg('reminders-load-error', "Les rappels n'ont pas pu être chargés."),
			);
			groups = [];
			emailByInvoice = new Map();
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	onMount(() => {
		load();
	});

	function invoiceLabel(inv: ReminderCandidate): string {
		return inv.invoiceNumber ?? `#${inv.invoiceId}`;
	}

	/** Une facture est cochable si son contact a un e-mail et qu'elle n'est pas terminale. */
	function selectable(inv: ReminderCandidate): boolean {
		return (emailByInvoice.get(inv.invoiceId) ?? false) && !inv.terminal;
	}

	function toggle(id: number) {
		const next = new Set(selected);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		selected = next;
	}

	const overCap = $derived(selected.size > BATCH_CAP);

	// --- Issue inconnue d'un envoi (118-1, #2270) ---

	/**
	 * Vrai si l'échec d'un envoi ne dit pas si l'e-mail est parti : réponse perdue, ou exception qui n'est
	 * pas une `ApiError`. Règle étroite, voir le doc-comment d'`isUnknownOutcome`.
	 */
	function sendOutcomeUnknown(err: unknown): boolean {
		return !isApiError(err) || isUnknownOutcome(err);
	}

	/** Nomme ces factures dans l'avis, PUIS relit la liste : l'avis ne dépend pas de la relecture. */
	async function reportUnknownOutcome(invoices: ReminderCandidate[]) {
		const next = new Map(unknownInvoices);
		for (const inv of invoices) next.set(inv.invoiceId, invoiceLabel(inv));
		unknownInvoices = next;
		await load();
	}

	/**
	 * Tient la place des numéros dans la phrase de l'avis : la page les insère elle-même, chacun
	 * insécable (il porte un trait d'union). Remplacer le trait d'union fausserait la copie du numéro.
	 */
	const INVOICES_SLOT = '\u0000';

	/** Un geste réussi pour ces factures les retire de l'avis ; vidé, il disparaît. */
	function clearUnknownOutcome(invoiceIds: number[]) {
		const next = new Map(unknownInvoices);
		for (const id of invoiceIds) next.delete(id);
		unknownInvoices = next;
	}

	// --- Envoi lot (anti-double-submit couches A/C) ---
	async function submitBatch() {
		if (occupe || selected.size === 0 || overCap) return; // (A) + (C) garde
		batchSending = true; // (C) avant l'appel
		batchReport = null;
		// 118-1 : lues avant l'appel, l'avis les nomme si la réponse se perd.
		const sent = groups.flatMap((g) => g.invoices).filter((inv) => selected.has(inv.invoiceId));
		try {
			const res = await sendReminderBatch([...selected]);
			selected = new Set();
			// 118-1 (D9) : un corps coupé rend `undefined`, sans dire ce qui est parti.
			if (!res) {
				await reportUnknownOutcome(sent);
				return;
			}
			batchLabels = new Map(sent.map((inv) => [inv.invoiceId, invoiceLabel(inv)]));
			batchReport = res;
			clearUnknownOutcome(res.accepted.map((a) => a.invoiceId));
			await load();
		} catch (err) {
			if (sendOutcomeUnknown(err)) {
				// 118-1 (D8) : renvoyer demande de recocher.
				selected = new Set();
				await reportUnknownOutcome(sent);
			} else if (isApiError(err)) {
				notifyError(err.message);
			}
		} finally {
			batchSending = false; // (C) finally
		}
	}

	// --- Envoi unitaire ---
	async function openSend(inv: ReminderCandidate) {
		if (inv.nextLevel === null) return; // terminale : pas d'envoi e-mail
		if (occupe) return;
		sendTarget = inv;
		sendError = '';
		sendPreview = null;
		previewLoading = true;
		// Story 67-1b : toute relecture d'aperçu encore en vol (autre facture) est périmée.
		++previewSeq;
		try {
			sendPreview = await getReminderPreview(inv.invoiceId, inv.nextLevel);
			// Ceinture : rien d'autre n'a pu occuper la page pendant l'aperçu (`previewLoading` est le sien).
			if (batchSending || sendingUnit || savingManual || loading) return;
			sendOpen = true;
		} catch (err) {
			if (isApiError(err)) notifyError(err.message);
		} finally {
			previewLoading = false;
		}
	}

	/**
	 * Relit l'aperçu d'un niveau, aux frais `feeAmount` s'ils sont donnés (Story 67-1b,
	 * AC 4). Une relecture à la fois fait foi : la plus récente (même garde `seq` que
	 * `load()`), sans quoi un aperçu rendu à d'anciens frais pourrait arriver le dernier
	 * et ses `expected*` partir avec d'autres frais (409).
	 */
	let previewSeq = 0;
	async function refetchPreview(level: number, feeAmount?: string) {
		if (!sendTarget) return;
		const seq = ++previewSeq;
		previewLoading = true;
		try {
			const p = await getReminderPreview(sendTarget.invoiceId, level, feeAmount);
			if (seq !== previewSeq) return;
			sendPreview = p;
		} catch (err) {
			if (seq !== previewSeq) return;
			if (isApiError(err)) notifyError(err.message);
		} finally {
			if (seq === previewSeq) previewLoading = false;
		}
	}

	async function confirmSend(
		levelNumber: number,
		subject: string,
		body: string,
		feeAmount: string | undefined,
	) {
		if (!sendTarget || sendingUnit) return; // (C) ré-entrance
		sendingUnit = true; // (C)
		sendError = '';
		const target = sendTarget;
		try {
			// Story 25-4-b2 (#416) : les montants de l'aperçu repartent avec le texte —
			// si un règlement est arrivé entre-temps, le serveur refuse (409
			// REMINDER_AMOUNTS_CHANGED) plutôt que d'envoyer un courrier dont le
			// montant ne serait plus celui de la QR jointe.
			// Story 67-1b (AC 4) : `feeAmount` part avec les montants de l'aperçu rendu à
			// CE `feeAmount` — le dialogue retient l'envoi tant que l'aperçu affiché n'est
			// pas celui du champ.
			await sendReminder(target.invoiceId, {
				levelNumber,
				subject,
				body,
				expectedAmountDue: sendPreview?.amountDue,
				expectedFees: sendPreview?.fees,
				...(feeAmount !== undefined ? { feeAmount } : {}),
			});
			notifySuccess(i18nMsg('reminders-send-success', 'Rappel envoyé'));
			sendOpen = false;
			clearUnknownOutcome([target.invoiceId]);
			await load();
		} catch (err) {
			if (sendOutcomeUnknown(err)) {
				// 118-1 (#2270) : la réponse s'est perdue, l'e-mail est peut-être parti. Laisser la
				// fenêtre ouverte inviterait à renvoyer : on la ferme, l'avis prend le relais.
				sendOpen = false;
				await reportUnknownOutcome([target]);
			} else if (isApiError(err)) {
				// Codes post-SMTP « e-mail parti » (unitaire) : l'e-mail est
				// irréversiblement parti chez le débiteur, mais l'enregistrement a
				// échoué → NE JAMAIS reproposer l'envoi (un ré-essai renverrait un
				// vrai second e-mail — leçon 21-5b). On ferme la modale ET on émet
				// un TOAST : sinon le message inline disparaîtrait avec la modale et
				// l'utilisateur ignorerait qu'un e-mail est parti sans trace.
				if (
					err.code === 'REMINDER_SENT_BUT_INVOICE_GONE' ||
					err.code === 'REMINDER_SENT_BUT_NOT_RECORDED'
				) {
					notifyError(err.message);
					sendOpen = false;
					await load();
				} else {
					// Refus certain de Kesh : rester dans la modale, l'utilisateur peut
					// corriger et réessayer. L'e-mail n'est pas parti, sauf si le serveur
					// d'envoi a tardé (`SMTP_SEND_FAILED`) : le message le dit alors.
					sendError = err.message;
				}
			}
		} finally {
			sendingUnit = false; // (C)
		}
	}

	// --- Rappel manuel ---
	function openManual(inv: ReminderCandidate) {
		if (occupe) return;
		manualTarget = inv;
		manualError = '';
		manualOpen = true;
	}

	async function confirmManual(
		levelNumber: number,
		sentAt: string,
		note: string | null,
		feeAmount: string | undefined,
	) {
		if (!manualTarget || savingManual) return; // (C)
		savingManual = true; // (C)
		manualError = '';
		const target = manualTarget;
		try {
			// Story 67-1b (AC 4, AC 5) : `feeAmount` explicite quand le dialogue connaît
			// les frais du niveau ; un refus (`REMINDER_SENT_BEFORE_LAST`,
			// `REMINDER_FEE_AMOUNT_INVALID`, niveau inexistant) reste dans le dialogue.
			await recordManualReminder(target.invoiceId, {
				levelNumber,
				sentAt,
				note,
				...(feeAmount !== undefined ? { feeAmount } : {}),
			});
			notifySuccess(i18nMsg('reminders-manual-success', 'Rappel manuel enregistré'));
			manualOpen = false;
			// 118-1 (D6) : c'est ce qu'on enregistre quand le destinataire a bien reçu l'e-mail.
			clearUnknownOutcome([target.invoiceId]);
			const restantes = new Map(unknownManual);
			restantes.delete(target.invoiceId);
			unknownManual = restantes;
			await load();
		} catch (err) {
			if (isSettlementOutcomeUnknown(err)) {
				// 120-6a (#2274) : le rappel est peut-être enregistré, et le serveur en accepterait un
				// second. La fenêtre se ferme ; l'avis, posé AVANT la relecture, renvoie à l'historique.
				manualOpen = false;
				unknownManual = new Map(unknownManual).set(target.invoiceId, invoiceLabel(target));
				await load();
			} else if (isApiError(err)) {
				manualError = err.message;
			}
		} finally {
			savingManual = false; // (C)
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('reminders-page-title', 'Rappels')} — Kesh</title>
</svelte:head>

<div class="p-4">
	<div class="mb-4 flex items-center justify-between">
		<h1 class="text-xl font-semibold">{i18nMsg('reminders-page-title', 'Rappels')}</h1>
		<div class="flex gap-2">
			<!-- Story 21-6c (D-c3) : lien croisé retour vers l'échéancier. -->
			<Button variant="outline" href="/invoices/due-dates" data-testid="reminders-link-due-dates">
				{i18nMsg('reminders-link-due-dates', "Voir l'échéancier")}
			</Button>
			<!-- Story 21-7 : lien croisé vers la balance âgée. -->
			<Button variant="outline" href="/reports?tab=aged-receivables" data-testid="reminders-link-aged">
				{i18nMsg('reminders-link-aged', 'Voir la balance âgée')}
			</Button>
		</div>
	</div>

	{#if !canManage}
		<!-- 108-4 : rien à dire — la garde de route renvoie à l'échéancier ; filet d'un rôle changé en session (le 403 règle). -->
	{:else}
		<!-- Barre d'action lot (105-4 : absente pendant le chargement et sous l'avis d'erreur) -->
		{#if !loading && !loadError}
		<div class="mb-4 flex flex-wrap items-center gap-3">
			<span class="text-sm text-text-muted" data-testid="reminder-selected-count">
				{i18nMsg('reminders-selected-count', '{ $n } sélectionnée(s)', { n: selected.size })}
			</span>
			{#if overCap}
				<span class="text-sm text-destructive" data-testid="reminder-cap-warning">
					{i18nMsg('reminders-batch-cap', 'Maximum { $cap } factures par lot.', { cap: BATCH_CAP })}
				</span>
			{/if}
			<Button
				onclick={submitBatch}
				disabled={occupe || selected.size === 0 || overCap}
				data-testid="reminder-batch-send"
			>
				{batchSending
					? i18nMsg('reminders-sending', 'Envoi…')
					: i18nMsg('reminders-batch-send', 'Envoyer les rappels sélectionnés')}
			</Button>
		</div>
		{/if}

		{#if batchReport}
			<ReminderBatchReport report={batchReport} labels={batchLabels} />
		{/if}

		{#if unknownInvoices.size > 0}
			<!-- 118-1 (#2270) : hors de la chaîne « chargement / erreur / liste », pour rester visible
			     pendant la relecture et après son échec. -->
			{@const [before, after = ''] = i18nMsg(
				'reminders-outcome-unknown',
				'Kesh n’a pas répondu : un rappel a peut-être été envoyé pour { $invoices }. Attendez deux minutes, puis cliquez sur « Relire ». Une facture qui a quitté la liste, ou dont le dernier rappel date d’aujourd’hui, a reçu son rappel. Sinon, il a pu partir quand même : demandez au destinataire avant de renvoyer.',
				{ invoices: INVOICES_SLOT },
			).split(INVOICES_SLOT)}
			<div class="mb-4">
				<Notice tone="erreur" data-testid="reminders-outcome-unknown">
					{before}{#each [...unknownInvoices] as [id, number], i (id)}{i > 0 ? ', ' : ''}<span class="whitespace-nowrap">{number}</span>{/each}{after}
					{#snippet action()}
						<Button
							variant="outline"
							size="sm"
							disabled={occupe}
							data-testid="reminders-outcome-unknown-reread"
							onclick={() => void load()}
						>
							{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
						</Button>
					{/snippet}
				</Notice>
			</div>
		{/if}

		{#if unknownManual.size > 0}
			<!-- 120-6a (#2274) : même place ; chaque numéro mène à la fiche, où l'historique tranche. -->
			{@const [before, after = ''] = i18nMsg(
				'reminders-manual-outcome-unknown',
				'Kesh n’a pas répondu : le rappel manuel est peut-être enregistré pour { $invoices }. Ouvrez la fiche et lisez l’historique des rappels avant de recommencer.',
				{ invoices: INVOICES_SLOT },
			).split(INVOICES_SLOT)}
			<div class="mb-4">
				<Notice tone="erreur" data-testid="reminders-manual-outcome-unknown">
					{before}{#each [...unknownManual] as [id, number], i (id)}{i > 0 ? ', ' : ''}<a class="whitespace-nowrap {LINK_UNDERLINE_CLASS}" href={`/invoices/${id}`}>{number}</a>{/each}{after}
					{#snippet action()}
						<Button
							variant="outline"
							size="sm"
							disabled={occupe}
							data-testid="reminders-manual-outcome-unknown-reread"
							onclick={() => void load()}
						>
							{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
						</Button>
					{/snippet}
				</Notice>
			</div>
		{/if}

		{#if loading}
			<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
		{:else if loadError}
			<!-- 105-4 (#2118, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
			<Notice tone="erreur" data-testid="reminders-load-error">
				{loadError}
				{#snippet action()}
					<Button
						variant="outline"
						size="sm"
						data-testid="reminders-retry"
						onclick={() => void load()}
					>
						{i18nMsg('reminders-retry', 'Réessayer')}
					</Button>
				{/snippet}
			</Notice>
		{:else if groups.length === 0}
			<p class="text-sm text-text-muted" data-testid="reminders-empty">
				{i18nMsg('reminders-empty', 'Aucune facture à rappeler.')}
			</p>
		{:else}
			<div class="space-y-4" data-testid="reminders-list">
				{#each groups as g (g.contactId)}
					<div class="rounded border border-border">
						<div class="flex items-center gap-2 border-b border-border bg-surface-alt px-3 py-2">
							<span class="font-medium">{g.contactName}</span>
							{#if !g.hasEmail}
								<ReminderNoEmailBadge />
							{/if}
						</div>
						<table class="w-full text-sm">
							<tbody>
								{#each g.invoices as inv (inv.invoiceId)}
									<tr class="border-b border-border last:border-0" data-testid="reminder-row">
										<td class="py-2 pl-3 pr-2">
											<input
												type="checkbox"
												checked={selected.has(inv.invoiceId)}
												onchange={() => toggle(inv.invoiceId)}
												disabled={!selectable(inv) || batchSending}
												aria-label={i18nMsg('reminders-select-invoice', 'Sélectionner { $inv }', {
													inv: invoiceLabel(inv),
												})}
												data-testid="reminder-batch-checkbox"
											/>
										</td>
										<td class="py-2 pr-2 font-mono">{invoiceLabel(inv)}</td>
										<!-- Story v0171 (#879) : dates en forme suisse. -->
										<td class="py-2 pr-2" data-testid="reminder-due-date">
											{formatSwissDate(inv.dueDate)}
										</td>
										<td class="py-2 pr-2">
											{#if inv.terminal}
												<ReminderTerminalBadge />
											{:else}
												{i18nMsg('reminders-level-next', 'Prochain : rappel { $level }', {
													level: inv.nextLevel ?? 0,
												})}
											{/if}
										</td>
										<td class="py-2 pr-2 text-text-muted" data-testid="reminder-last-sent">
											{#if inv.lastReminderAt}
												{i18nMsg('reminders-last-sent', 'dernier le { $date }', {
													date: formatSwissDate(inv.lastReminderAt),
												})}
											{/if}
										</td>
										<td class="flex justify-end gap-1 py-2 pr-3">
											{#if !inv.terminal && g.hasEmail}
												<Button
													variant="ghost"
													size="sm"
													onclick={() => openSend(inv)}
													disabled={occupe}
													data-testid="reminder-send-open"
												>
													<Mail class="h-4 w-4" aria-hidden="true" />
													<span class="sr-only">{i18nMsg('reminders-send-open', 'Envoyer un rappel')}</span>
												</Button>
											{/if}
											<Button
												variant="ghost"
												size="sm"
												onclick={() => openManual(inv)}
												disabled={occupe}
												data-testid="reminder-manual-open"
											>
												<FileText class="h-4 w-4" aria-hidden="true" />
												<span class="sr-only">{i18nMsg('reminders-manual-open', 'Rappel manuel')}</span>
											</Button>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/each}
			</div>
		{/if}
	{/if}
</div>

<!-- Modale envoi unitaire — anti-double-submit couche D : non fermable en vol. 118-2 (#2155) : ce sont
     les propriétés de `Dialog.Content`, posées par la modale selon `submitting`, qui la retiennent. La
     garde (D) d'`onOpenChange` n'est qu'une ceinture : la bibliothèque a déjà fermé quand elle l'appelle. -->
{#if sendTarget}
	<ReminderSendDialog
		open={sendOpen}
		onOpenChange={(o) => {
			if (!o && sendingUnit) return; // (D) ceinture, ne retient pas la fenêtre
			sendOpen = o;
			if (!o) sendError = '';
		}}
		preview={sendPreview}
		maxLevel={sendTarget.nextLevel ?? 1}
		invoiceLabel={invoiceLabel(sendTarget)}
		{previewLoading}
		submitting={sendingUnit}
		errorMsg={sendError}
		onLevelChange={(level) => refetchPreview(level)}
		onFeeChange={(level, feeAmount) => refetchPreview(level, feeAmount)}
		onConfirm={confirmSend}
	/>
{/if}

<!-- Modale rappel manuel — couche D, retenue de même par la modale (118-2). -->
{#if manualTarget}
	<ManualReminderDialog
		open={manualOpen}
		onOpenChange={(o) => {
			if (!o && savingManual) return; // (D) ceinture, ne retient pas la fenêtre
			manualOpen = o;
			if (!o) manualError = '';
		}}
		invoiceLabel={invoiceLabel(manualTarget)}
		maxLevel={Math.max(1, maxConfiguredLevel, manualTarget.nextLevel ?? 1)}
		defaultLevel={manualTarget.nextLevel ?? Math.max(1, manualTarget.currentLevel)}
		{levelFees}
		submitting={savingManual}
		errorMsg={manualError}
		onConfirm={confirmManual}
	/>
{/if}
