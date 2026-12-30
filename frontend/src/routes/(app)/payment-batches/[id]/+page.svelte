<script lang="ts">
	/**
	 * Fiche d'un lot de paiement pain.001 — Story 12.3 (#191).
	 *
	 * Story 89-1 (#1873, #1913) — la facture d'un lot téléchargé ne part jamais deux fois :
	 * - l'état du fichier sous le statut (`payment-batch-file-state`, `data-state`) ;
	 * - le téléchargement par un bouton : aucun dialogue au premier, un avertissement ensuite
	 *   (le serveur rend les mêmes octets) ; bouton retiré pour un lot annulé ou dont une
	 *   ligne est libérée, avec la phrase qui dit pourquoi ;
	 * - « Libérer » par ligne, pour l'Administrateur, dialogue à case avec la date
	 *   d'exécution demandée ;
	 * - « Annuler le lot » : dialogue ordinaire pour un lot jamais téléchargé ; sinon, pour
	 *   l'Administrateur, dialogue des deux motifs à case ; pour les autres rôles, renvoi à
	 *   un administrateur ;
	 * - sur un `409` inattendu, la fiche relit le lot.
	 */
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { authState } from '$lib/app/stores/auth.svelte';
	import {
		cancelPaymentBatch,
		cancelPaymentBatchDeclared,
		confirmPaymentBatch,
		downloadPain001,
		getPaymentBatch,
		releasePaymentBatchItem,
	} from '$lib/features/payment-batches/payment-batches.api';
	import {
		canReleaseItem,
		downloadWarningKind,
		formatBatchTotal,
		needsDownloadWarning,
		ordinaryCancelAllowed,
		pain001Blocked,
		paymentBatchStatusLabel,
	} from '$lib/features/payment-batches/payment-batch-helpers';
	import type {
		CancelDeclaration,
		PaymentBatchItemResponse,
		PaymentBatchResponse,
	} from '$lib/features/payment-batches/payment-batches.types';
	import { supplierInvoiceShortLabel } from '$lib/features/supplier-invoices/supplier-invoice-label';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import AttestationDialog from '$lib/shared/components/AttestationDialog.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';

	const id = Number(page.params.id);

	let batch = $state<PaymentBatchResponse | null>(null);
	let loading = $state(true);
	let errorMsg = $state('');

	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
	let paymentDate = $state(todayLocal());
	let acting = $state(false);
	let actionError = $state('');
	/** L'erreur affichée vient du téléchargement : elle se dit sous son bouton (#2297). */
	let downloadFailed = $state(false);

	let isAdmin = $derived(authState.currentUser?.role === 'Admin');

	// Story 89-1 — les trois dialogues.
	let downloadWarningOpen = $state(false);
	let releaseTarget = $state<PaymentBatchItemResponse | null>(null);
	let declaredCancelOpen = $state(false);

	onMount(async () => {
		try {
			batch = await getPaymentBatch(id);
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
	});

	/** Relit le lot (après un téléchargement, ou sur un `409` inattendu). */
	async function reload() {
		try {
			batch = await getPaymentBatch(id);
		} catch {
			// La fiche garde l'état affiché ; l'erreur de l'action est déjà dite.
		}
	}

	/** Montre l'erreur d'une action ; un `409` dit que l'état a changé : la fiche se relit. */
	async function onActionError(err: unknown) {
		if (isApiError(err)) {
			actionError = err.message;
			if (err.status === 409) await reload();
		}
	}

	async function confirmBatch() {
		actionError = '';
		downloadFailed = false;
		acting = true;
		try {
			batch = await confirmPaymentBatch(id, { paymentDate });
		} catch (err) {
			await onActionError(err);
		} finally {
			acting = false;
		}
	}

	async function cancelBatch() {
		const ok = window.confirm(
			i18nMsg(
				'payment-batches-cancel-confirm',
				'Annuler ce lot ? Son fichier n’a jamais été téléchargé : ses factures redeviennent réglables.',
			),
		);
		if (!ok) return;
		actionError = '';
		downloadFailed = false;
		acting = true;
		try {
			batch = await cancelPaymentBatch(id);
		} catch (err) {
			await onActionError(err);
		} finally {
			acting = false;
		}
	}

	function askDownload() {
		if (batch && needsDownloadWarning(batch)) {
			downloadWarningOpen = true;
		} else {
			void download();
		}
	}

	async function download() {
		downloadWarningOpen = false;
		actionError = '';
		downloadFailed = true;
		acting = true;
		try {
			await downloadPain001(id);
			await reload();
		} catch (err) {
			await onActionError(err);
		} finally {
			acting = false;
		}
	}

	async function release() {
		const item = releaseTarget;
		if (!item) return;
		releaseTarget = null;
		actionError = '';
		downloadFailed = false;
		acting = true;
		try {
			batch = await releasePaymentBatchItem(id, item.supplierInvoiceId);
		} catch (err) {
			await onActionError(err);
		} finally {
			acting = false;
		}
	}

	async function cancelDeclared(choice: string | null) {
		if (choice !== 'payments_rejected' && choice !== 'debit_on_statement') return;
		declaredCancelOpen = false;
		actionError = '';
		downloadFailed = false;
		acting = true;
		try {
			batch = await cancelPaymentBatchDeclared(id, choice as CancelDeclaration);
		} catch (err) {
			await onActionError(err);
		} finally {
			acting = false;
		}
	}

	function declarationLabel(d: CancelDeclaration): string {
		return d === 'payments_rejected'
			? i18nMsg(
					'payment-batches-declaration-payments-rejected',
					'J’ai vérifié dans mon e-banking que les paiements de ce lot ont été rejetés ou supprimés.',
				)
			: i18nMsg(
					'payment-batches-declaration-debit-on-statement',
					'Le débit de ce lot figure sur mon relevé : je règle ses factures par la réconciliation.',
				);
	}

	/** Revue de code P3 (LOW-5), étendue en P5 — tout téléchargement d'un lot confirmé : avertissement propre. */
	let downloadWarningConfirmed = $derived(batch !== null && downloadWarningKind(batch) === 'confirmed');

	let downloadWarningTitle = $derived(
		downloadWarningConfirmed
			? i18nMsg(
					'payment-batches-download-warning-confirmed-title',
					'Télécharger le fichier d’un lot confirmé ?',
				)
			: i18nMsg('payment-batches-download-warning-title', 'Télécharger de nouveau le fichier ?'),
	);

	let downloadWarningText = $derived(
		downloadWarningConfirmed
			? i18nMsg(
					'payment-batches-download-warning-confirmed',
					'Ce lot est confirmé : ses paiements sont comptabilisés. Ne déposez pas ce fichier à votre banque. Télécharger quand même ?',
				)
			: batch?.pain001DownloadedAt
			? i18nMsg(
					'payment-batches-download-warning',
					'Ce fichier a déjà été téléchargé le { $date }. C’est le même fichier, avec le même ordre de paiement : s’il a déjà été transmis à votre banque, ne le déposez pas une seconde fois. Télécharger quand même ?',
					{ date: formatSwissDateTime(batch.pain001DownloadedAt) },
				)
			: i18nMsg(
					'payment-batches-download-warning-unknown',
					'Kesh ne sait pas si ce fichier a déjà été téléchargé. S’il a déjà été transmis à votre banque, ne le déposez pas une seconde fois. Télécharger quand même ?',
				),
	);

	/**
	 * Revue de code P2 (MEDIUM-1, variante (b) décidée par Guy le 2026-12-05) — la mise en
	 * garde de la libération selon l'état du fichier. Kesh sait seulement si le fichier a été
	 * téléchargé, jamais s'il a été remis à la banque : un lot téléchargé garde un fichier qui
	 * contient encore la facture ; un lot d'état inconnu a pu en remettre un ; un lot (confirmé)
	 * jamais téléchargé n'a aucun fichier, donc ni date d'exécution ni ordre qui ait pu partir.
	 */
	let releaseWarningText = $derived(
		batch === null
			? ''
			: batch.pain001FileState === 'downloaded'
				? i18nMsg(
						'payment-batches-release-warning',
						'Le fichier de ce lot contient toujours cette facture. S’il a été transmis à votre banque et que son paiement est encore programmé dans votre e-banking, il partira. Date d’exécution demandée : { $date }.',
						{ date: formatSwissDate(batch.requestedExecutionDate) },
					)
				: batch.pain001FileState === 'unknown'
					? i18nMsg(
							'payment-batches-release-warning-unknown',
							'Kesh ne sait pas si un fichier de ce lot a été transmis à votre banque. S’il l’a été et que le paiement de cette facture est encore programmé dans votre e-banking, il partira. Date d’exécution demandée : { $date }.',
							{ date: formatSwissDate(batch.requestedExecutionDate) },
						)
					: i18nMsg(
							'payment-batches-release-warning-not-downloaded',
							'Le fichier de ce lot n’a jamais été téléchargé : aucun ordre de paiement de cette facture n’a pu partir de Kesh. La libérer la retire du lot.',
						),
	);

	/** La case de la libération : vérification dans l'e-banking, sauf pour un lot sans fichier. */
	let releaseAttestationLabel = $derived(
		batch?.pain001FileState === 'not_downloaded'
			? i18nMsg(
					'payment-batches-release-attestation-not-downloaded',
					'Je confirme vouloir libérer cette facture du lot.',
				)
			: i18nMsg(
					'payment-batches-release-attestation',
					'J’ai vérifié dans mon e-banking que le paiement de cette facture a été rejeté ou supprimé.',
				),
	);
</script>

<svelte:head>
	<title>{i18nMsg('payment-batches-detail-title', 'Lot de paiement')} — Kesh</title>
</svelte:head>

<button class="mb-4 text-sm text-primary" onclick={() => goto('/payment-batches')}>
	← {i18nMsg('common-back', 'Retour')}
</button>

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if errorMsg}
	<p class="text-sm text-destructive">{errorMsg}</p>
{:else if batch}
	<div class="mb-2 flex items-center justify-between">
		<h1 class="text-2xl font-semibold">{i18nMsg('payment-batches-lot', 'Lot')} #{batch.id}</h1>
		<!-- ⚠️ `data-status` porte le CODE, jamais le libellé : c'est sur lui que les E2E
		     assertent depuis la story 23-3b. Une assertion sur le texte affiché fige le
		     français — `payment-batches.spec.ts` attendait `/Généré/i` et s'est cassé au
		     premier changement de libellé, alors même que le sélecteur était déjà un
		     `data-testid`. Un identifiant stable ne suffit pas si l'ASSERTION, elle, lit
		     une chaîne traduite. -->
		<span data-testid="payment-batch-status" data-status={batch.status}
			>{paymentBatchStatusLabel(batch.status)}</span
		>
	</div>

	<!-- Story 89-1 (AC 14) — l'état du fichier ; `data-state` porte le code. -->
	<p
		class="mb-6 text-sm text-text-muted"
		data-testid="payment-batch-file-state"
		data-state={batch.pain001FileState}
	>
		{#if batch.pain001FileState === 'downloaded' && batch.pain001DownloadedAt}
			{i18nMsg(
				'payment-batches-file-state-downloaded',
				'Fichier téléchargé le { $date }. Kesh ne sait pas s’il a été transmis à votre banque.',
				{ date: formatSwissDateTime(batch.pain001DownloadedAt) },
			)}
		{:else if batch.pain001FileState === 'unknown'}
			{i18nMsg(
				'payment-batches-file-state-unknown',
				'Kesh ne sait pas si le fichier de ce lot a été téléchargé.',
			)}
		{:else}
			{i18nMsg('payment-batches-file-state-not-downloaded', 'Fichier jamais téléchargé.')}
		{/if}
	</p>

	<dl class="mb-6 grid grid-cols-2 gap-2 text-sm">
		<dt class="text-text-muted">{i18nMsg('payment-batches-detail-date', "Date d'exécution")}</dt>
		<!-- Story v0171 (#871) : dates en forme suisse ; `confirmedAt` est un horodatage
		     naïf (`2026-01-29T10:15:00`), dont seule la date s'affiche. -->
		<dd data-testid="payment-batch-execution-date">
			{formatSwissDate(batch.requestedExecutionDate)}
		</dd>
		<dt class="text-text-muted">{i18nMsg('payment-batches-col-total', 'Total')}</dt>
		<dd>{formatBatchTotal(batch.totalAmount)}</dd>
		<dt class="text-text-muted">{i18nMsg('payment-batches-msg-id', 'Référence message')}</dt>
		<dd class="font-mono">{batch.msgId}</dd>
		{#if batch.confirmedAt}
			<dt class="text-text-muted">{i18nMsg('payment-batches-confirmed-at', 'Confirmé le')}</dt>
			<dd data-testid="payment-batch-confirmed-at">
				{formatSwissDate(batch.confirmedAt)}
			</dd>
		{/if}
		{#if batch.cancelDeclaration}
			<dt class="text-text-muted">
				{i18nMsg('payment-batches-cancel-declaration', 'Motif de l’annulation')}
			</dt>
			<dd data-testid="payment-batch-cancel-declaration" data-declaration={batch.cancelDeclaration}>
				{declarationLabel(batch.cancelDeclaration)}
			</dd>
		{/if}
	</dl>

	{#if pain001Blocked(batch) === 'cancelled'}
		<p class="mb-6 text-sm text-text-muted" data-testid="payment-batch-download-blocked" data-reason="cancelled">
			{i18nMsg('payment-batches-errors-cancelled', 'Ce lot est annulé : son fichier ne se télécharge plus.')}
		</p>
	{:else if pain001Blocked(batch) === 'partly_released'}
		<p
			class="mb-6 text-sm text-destructive"
			data-testid="payment-batch-download-blocked"
			data-reason="partly_released"
		>
			{i18nMsg(
				'payment-batches-errors-file-partly-released',
				'Une ou plusieurs factures de ce lot ont été libérées : le fichier de ce lot ne se télécharge plus. Si vous en gardez une copie, elle contient encore ces factures : ne la déposez pas à votre banque.',
			)}
		</p>
	{:else}
		<button
			class="mb-6 inline-block rounded border px-4 py-2 text-sm text-primary"
			data-testid="payment-batch-download"
			onclick={askDownload}
			disabled={acting}
		>
			{i18nMsg('payment-batches-download', 'Télécharger le fichier pain.001')}
		</button>
	{/if}

	<!-- Un lot devenu bloqué le dit déjà juste au-dessus : pas deux fois. -->
	{#if actionError && (downloadFailed ? !pain001Blocked(batch) : batch.status !== 'generated')}
		<p class="mb-2 text-sm text-destructive" role="alert" data-testid="payment-batch-action-error">{actionError}</p>
	{/if}

	<table class="mb-6 w-full border-collapse text-sm">
		<thead>
			<tr class="border-b text-left text-text-muted">
				<th class="py-2">{i18nMsg('payment-batches-item-invoice', 'Facture')}</th>
				<th class="py-2">EndToEndId</th>
				<th class="py-2 text-right">{i18nMsg('payment-batches-line-amount', 'Montant')}</th>
				<th class="py-2"></th>
			</tr>
		</thead>
		<tbody>
			{#each batch.items as item (item.position)}
				<tr class="border-b" data-testid="payment-batch-item" data-invoice-id={item.supplierInvoiceId}>
					<td class="py-2">
						<a class="text-primary underline" href={`/supplier-invoices/${item.supplierInvoiceId}`}>
							{supplierInvoiceShortLabel({
								id: item.supplierInvoiceId,
								internalNumber: item.internalNumber,
								supplierInvoiceNumber: item.supplierInvoiceNumber,
							})}
						</a>
					</td>
					<td class="py-2 font-mono text-xs">{item.endToEndId}</td>
					<td class="py-2 text-right">{formatBatchTotal(item.amount)}</td>
					<td class="py-2 text-right">
						{#if item.releasedAt}
							<span class="text-xs text-text-muted" data-testid="payment-batch-item-released">
								{i18nMsg('payment-batches-item-released', 'Libérée le { $date }', {
									date: formatSwissDateTime(item.releasedAt),
								})}
							</span>
						{:else if isAdmin && canReleaseItem(item)}
							<button
								class="rounded border px-2 py-1 text-xs text-destructive"
								data-testid="payment-batch-item-release"
								onclick={() => (releaseTarget = item)}
								disabled={acting}
							>
								{i18nMsg('payment-batches-release', 'Libérer')}
							</button>
						{/if}
					</td>
				</tr>
			{/each}
		</tbody>
	</table>

	{#if batch.status === 'generated'}
		<div class="rounded border border-border p-4" data-testid="payment-batch-actions">
			<h2 class="mb-3 font-medium">{i18nMsg('payment-batches-confirm-title', 'Confirmer le règlement')}</h2>
			<p class="mb-3 text-sm text-text-muted">
				{i18nMsg(
					'payment-batches-confirm-hint',
					'Avant de confirmer, importez le relevé et regardez si la banque a débité chaque facture séparément, ou plusieurs en une seule ligne. La marche à suivre est au manuel, « Quel geste pour quel paiement ».',
				)}
			</p>
			<label class="mb-3 block text-sm">
				{i18nMsg('payment-batches-payment-date', 'Date de règlement effective')}
				<input type="date" class="mt-1 w-full rounded border px-2 py-1" bind:value={paymentDate} />
			</label>
			{#if actionError && !downloadFailed}
				<p class="mb-2 text-sm text-destructive" role="alert" data-testid="payment-batch-action-error">{actionError}</p>
			{/if}
			<div class="flex gap-2">
				<button
					class="rounded bg-primary px-4 py-2 text-sm text-primary-foreground"
					data-testid="payment-batch-confirm"
					onclick={confirmBatch}
					disabled={acting}
				>
					{acting ? '…' : i18nMsg('payment-batches-confirm', 'Confirmer le lot')}
				</button>
				{#if ordinaryCancelAllowed(batch)}
					<button
						class="rounded border px-4 py-2 text-sm text-destructive"
						data-testid="payment-batch-cancel"
						onclick={cancelBatch}
						disabled={acting}
					>
						{i18nMsg('payment-batches-cancel', 'Annuler le lot')}
					</button>
				{:else if isAdmin}
					<button
						class="rounded border px-4 py-2 text-sm text-destructive"
						data-testid="payment-batch-cancel-declared"
						onclick={() => (declaredCancelOpen = true)}
						disabled={acting}
					>
						{i18nMsg('payment-batches-cancel', 'Annuler le lot')}
					</button>
				{/if}
			</div>
			{#if !ordinaryCancelAllowed(batch) && !isAdmin}
				<p class="mt-3 text-sm text-text-muted" data-testid="payment-batch-cancel-admin-only">
					{i18nMsg(
						'payment-batches-cancel-admin-only',
						'Le fichier de ce lot a été téléchargé (ou Kesh ne sait pas s’il l’a été) : seul un administrateur peut libérer ses factures ou l’annuler.',
					)}
				</p>
			{/if}
		</div>
	{/if}

	<AttestationDialog
		open={downloadWarningOpen}
		testid="payment-batch-download-warning"
		title={downloadWarningTitle}
		paragraphs={[downloadWarningText]}
		confirmLabel={i18nMsg('payment-batches-download-warning-continue', 'Télécharger quand même')}
		onConfirm={() => void download()}
		onCancel={() => (downloadWarningOpen = false)}
	/>

	<AttestationDialog
		open={releaseTarget !== null}
		testid="payment-batch-release-dialog"
		title={i18nMsg('payment-batches-release-title', 'Libérer cette facture du lot ?')}
		paragraphs={[releaseWarningText]}
		checkboxLabel={releaseAttestationLabel}
		confirmLabel={i18nMsg('payment-batches-release', 'Libérer')}
		busy={acting}
		onConfirm={() => void release()}
		onCancel={() => (releaseTarget = null)}
	/>

	<AttestationDialog
		open={declaredCancelOpen}
		testid="payment-batch-cancel-declared-dialog"
		title={i18nMsg('payment-batches-cancel-declared-title', 'Annuler un lot dont le fichier a été téléchargé')}
		paragraphs={[
			batch.pain001DownloadedAt
				? i18nMsg(
						'payment-batches-cancel-declared-intro',
						'Le fichier de ce lot a été téléchargé le { $date } : il a pu être déposé à votre banque. Choisissez ce que vous avez constaté.',
						{ date: formatSwissDateTime(batch.pain001DownloadedAt) },
					)
				: i18nMsg(
						'payment-batches-cancel-declared-intro-unknown',
						'Kesh ne sait pas si le fichier de ce lot a été téléchargé : il a pu être déposé à votre banque. Choisissez ce que vous avez constaté.',
					),
		]}
		choices={[
			{ value: 'payments_rejected', label: declarationLabel('payments_rejected') },
			{ value: 'debit_on_statement', label: declarationLabel('debit_on_statement') },
		]}
		checkboxLabel={i18nMsg(
			'payment-batches-cancel-declared-attestation',
			'Je confirme cette déclaration ; elle est inscrite au journal d’audit.',
		)}
		confirmLabel={i18nMsg('payment-batches-cancel', 'Annuler le lot')}
		busy={acting}
		onConfirm={(choice) => void cancelDeclared(choice)}
		onCancel={() => (declaredCancelOpen = false)}
	/>
{/if}
