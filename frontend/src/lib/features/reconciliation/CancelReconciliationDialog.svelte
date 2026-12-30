<!--
  Story 25-3-b (#418) — Dialogue « Annuler le rapprochement ».

  ⛔ UN SEUL composant, pour deux pages : le détail d'un import bancaire et la
  fiche facture client (à côté d'un règlement refusé au motif « rapproché »).
  Trois genres de rapprochement (Story 30-1b) : règlement client, règlement
  fournisseur (`supplier_settlement`), écriture propre ; depuis la Story tva4b-6, le paiement
  d'une dette de TVA (`vat_liability`), sans phrase de TVA (l'écriture de paiement n'en porte pas).
  Premier dialogue partagé entre deux pages : la 25-3-a-1 confirme DANS la page.

  Contrat : `bankTransactionId`, `open`, `onClose()`, `onSuccess(result)`.
  Le composant fait LUI-MÊME la lecture (`GET …/transactions/{id}`) à
  l'ouverture et l'appel d'annulation ; chaque page ne fait que relire dans
  `onSuccess`, et masque le bouton selon le rôle.

  Il montre SOIT le motif qui refuse l'annulation, SOIT la confirmation — qui
  dit ce qui va se passer selon le genre du rapprochement, ou, pour un côté d'un
  virement rattaché des deux côtés (Story 34-11b, `unlinkOnly`), que seul le
  lien est retiré.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { supplierInvoiceShortLabel } from '$lib/features/supplier-invoices/supplier-invoice-label';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { cancelReconciliation, getReconciliationTransaction } from './reconciliation.api';
	import type {
		CancelReconciliationResponse,
		ReconciliationTransactionResponse,
	} from './reconciliation.types';
	import {
		groupedCancelBlockedMessage,
		isReconciliationCancelCode,
		reconciliationCancelErrorMessage,
		reconciliationCancelMessage,
	} from './reconciliation-cancel';
	import type { GroupedPieceRef } from './reconciliation.types';
	import { displayDue, formatUnits, parseUnits } from './group-settlement';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { gapSenseLabel } from './gap-label';
	import { vatLiabilityPhrases } from './vat-liability-label';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { getJournalEntry } from '$lib/features/journal-entries/journal-entries.api';
	import { MARKER, splitAroundPlaceholder } from '$lib/shared/utils/split-around-placeholder';

	/** Story 43-3 — le numéro d'une facture d'un groupe, `#id` à défaut. */
	function pieceLabel(p: GroupedPieceRef): string {
		return p.number !== null && p.number.trim() !== '' ? p.number : `#${p.id}`;
	}

	type Props = {
		bankTransactionId: number;
		open: boolean;
		onClose: () => void;
		onSuccess: (result: CancelReconciliationResponse) => void;
		/** #1624 — la ligne vient d'un paiement par carte Wise, qui peut réunir plusieurs lignes. */
		wiseCard?: boolean;
	};

	let { bankTransactionId, open, onClose, onSuccess, wiseCard = false }: Props = $props();

	let view = $state<ReconciliationTransactionResponse | null>(null);
	let loading = $state(false);
	let submitting = $state(false);
	let errorMsg = $state('');

	// Relecture à chaque ouverture : l'état a pu changer depuis la dernière.
	$effect(() => {
		if (open) {
			void load(bankTransactionId);
		}
	});

	async function load(id: number) {
		view = null;
		errorMsg = '';
		loading = true;
		try {
			view = await getReconciliationTransaction(id);
		} catch (err) {
			errorMsg = errorMessageOf(err);
		} finally {
			loading = false;
		}
	}

	/**
	 * Story 56-3 (AC-1, R7, D3) — l'exercice de l'écriture du règlement, datée de la date de valeur
	 * (`grouped_settlements.rs`). Story 56-6 : la vue porte cette date (`reversalDate`, 53-6a) ; le lien se
	 * résout alors par elle, sans lecture. À défaut (serveur antérieur, retrait seul), l'exercice se lit sur
	 * l'écriture même, seulement s'il y a un écart et son compte ; tant qu'elle n'est pas lue, ou si la
	 * lecture échoue, le compte reste du texte.
	 */
	let gapFiscalYearId = $state<number | null>(null);
	/** La période du lien de l'écart : la date de l'écriture si la vue la porte, sinon l'exercice lu. */
	const gapAt = $derived(
		view?.reversalDate
			? { date: view.reversalDate }
			: gapFiscalYearId !== null
				? { fiscalYearId: gapFiscalYearId }
				: null,
	);
	$effect(() => {
		const v = view;
		gapFiscalYearId = null;
		if (v?.kind !== 'grouped_settlement' || !v.differenceAccount || v.matchedEntryId === null) return;
		if (v.reversalDate) return;
		const g = parseUnits(v.gap ?? null);
		if (g === null || g === 0n) return;
		const entryId = v.matchedEntryId;
		let alive = true;
		getJournalEntry(entryId)
			.then((e) => {
				if (alive && typeof e?.fiscalYearId === 'number') gapFiscalYearId = e.fiscalYearId;
			})
			.catch(() => {
				// Écriture illisible : le compte reste du texte, la phrase est la même.
			});
		return () => {
			alive = false;
		};
	});

	/** Le motif affiché à la place de la confirmation, ou `null`. */
	const motif = $derived.by(() => {
		const code = view?.cancelBlockedBy;
		if (!view || view.cancellable || !code) return null;
		if (!isReconciliationCancelCode(code)) return code;
		// Story 43-3 (#823, AC5) — un refus par facture d'un règlement groupé nomme la facture.
		const blockedInvoice = view.kind === 'grouped_settlement' ? view.cancelBlockedInvoice : null;
		if (blockedInvoice) {
			const grouped = groupedCancelBlockedMessage(code, pieceLabel(blockedInvoice));
			if (grouped !== null) return grouped;
		}
		return reconciliationCancelMessage(code, view.cancelBlockedLabel);
	});

	/** Story 43-3 (#823, AC5) — les factures d'un règlement groupé, que l'annulation rouvrira. */
	const groupedInvoices = $derived(
		view?.kind === 'grouped_settlement' ? (view.groupedInvoices ?? []) : [],
	);

	/** Story 67-1b (#401, AC 7) — la part de frais d'une facture du groupe ; absente : zéro. */
	function feeUnits(raw: string | undefined): bigint {
		return parseUnits(raw ?? null) ?? 0n;
	}

	/** Story 67-1b — le total des frais de rappel encaissés par le groupe. */
	const groupFees = $derived(groupedInvoices.reduce((s, g) => s + feeUnits(g.feeAmount), 0n));

	/**
	 * Story 43-3 — l'écart du groupe et son compte, tels que le serveur les rend (`gap`,
	 * `differenceAccount`, recalculés par la 43-2), l'écart dit avec son **sens**, comme dans la
	 * modale (revue P1, A L-2, E-L11) ; annoncé même si son compte n'a pas pu être relu ; rien si
	 * l'écart est nul ou illisible.
	 */
	const groupGapText = $derived.by(() => {
		if (view?.kind !== 'grouped_settlement') return null;
		const gap = parseUnits(view.gap ?? null);
		if (gap === null || gap === 0n) return null;
		const family = (view.groupedInvoices ?? []).some((g) => g.kind === 'supplier_invoice')
			? 'supplier'
			: 'client';
		const label = gapSenseLabel(family, gap);
		const account = view.differenceAccount ?? null;
		if (account === null) {
			return i18nMsg(
				'reconciliation-cancel-confirm-group-gap-no-account',
				'{ $gap } sera contre-passé avec l’écriture.',
				{ gap: label },
			);
		}
		// Story 56-3 (D7) — le message est rendu avec un marqueur à la place du compte, puis coupé : le
		// compte devient un lien entre les deux morceaux, la phrase restant celle de la locale.
		return i18nMsg(
			'reconciliation-cancel-confirm-group-gap',
			'{ $gap }, passé au compte { $account }, sera contre-passé avec l’écriture.',
			{ gap: label, account: MARKER },
		);
	});

	/** Story 56-3 — le compte de l'écart, tel qu'il s'affiche (« numéro nom »). */
	const gapAccountLabel = $derived(
		view?.differenceAccount ? `${view.differenceAccount.number} ${view.differenceAccount.name}` : '',
	);
	/** Story 56-3 (D7) — les deux morceaux autour du compte ; `null` : texte entier, marqueur remplacé. */
	const gapParts = $derived(groupGapText === null ? null : splitAroundPlaceholder(groupGapText, MARKER));

	const confirmText = $derived.by(() => {
		// Story 34-11b (#972, AC-4b) — un côté d'un virement rattaché des deux côtés : seul le lien
		// de cette transaction est retiré, l'écriture reste celle de l'autre côté. Avant le genre :
		// aucune contre-passation, aucun règlement retiré.
		if (view?.unlinkOnly) {
			return i18nMsg(
				'reconciliation-cancel-confirm-unlink-only',
				'Seul le lien de cette transaction à l’écriture du virement sera retiré : l’écriture reste rapprochée de l’autre côté du virement, sur votre autre compte, et aucune écriture inverse n’est passée. La transaction redeviendra à rapprocher.',
			);
		}
		// Story 53-6a (#1674, D4) — la contre-passation est datée de l'écriture du rapprochement,
		// dans son exercice : la confirmation les nomme, au lieu de « aujourd'hui ».
		// Une vue rendue par un serveur antérieur ne porte ni l'un ni l'autre : un tiret plutôt
		// qu'un blanc, qui laisserait une phrase tronquée (revue P1, L4).
		const date = view?.reversalDate ? formatSwissDate(view.reversalDate) : '—';
		const fiscalYear = view?.reversalFiscalYearName ?? '—';
		if (view?.kind === 'invoice_settlement') {
			return i18nMsg(
				'reconciliation-cancel-confirm-invoice',
				"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le règlement de la facture { $invoice } sera retiré et la facture redeviendra à régler ; la transaction redeviendra à rapprocher.",
				{ date, fiscalYear, invoice: view.invoiceNumber ?? String(view.invoiceId ?? '') },
			);
		}
		// Story 30-1b (#686, AC-b11) — un règlement fournisseur : son paiement est retiré
		// et la facture redevient validée, à payer (Story v017-4b : « validée », décision Q4).
		if (view?.kind === 'supplier_settlement') {
			return i18nMsg(
				'reconciliation-cancel-confirm-supplier-invoice',
				"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le paiement de la facture fournisseur { $invoice } sera retiré et la facture redeviendra validée, à payer ; la transaction redeviendra à rapprocher.",
				{
					date,
					fiscalYear,
					invoice: supplierInvoiceShortLabel({
						id: view.supplierInvoiceId ?? 0,
						internalNumber: view.internalNumber,
						supplierInvoiceNumber: view.supplierInvoiceNumber,
					}),
				},
			);
		}
		// Story 43-3 (#823, AC5) — un règlement groupé : ses N factures redeviennent ouvertes.
		if (view?.kind === 'grouped_settlement') {
			const invoices = (view.groupedInvoices ?? []).map(pieceLabel).join(', ');
			// D6 — un groupe fournisseur : le paiement est retiré, les factures redeviennent validées.
			if ((view.groupedInvoices ?? []).some((g) => g.kind === 'supplier_invoice')) {
				return i18nMsg(
					'reconciliation-cancel-confirm-group-supplier',
					"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le paiement des factures fournisseur { $invoices } sera retiré et elles redeviendront validées, à payer ; la transaction redeviendra à rapprocher.",
					{ date, fiscalYear, invoices },
				);
			}
			return i18nMsg(
				'reconciliation-cancel-confirm-group',
				"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le règlement des factures { $invoices } sera retiré et elles redeviendront à régler ; la transaction redeviendra à rapprocher.",
				{ date, fiscalYear, invoices },
			);
		}
		// Story tva4b-6 (AC-6) — le paiement d'une dette de TVA : la phrase de sa cible et de son sens
		// (`vat-liability-label.ts`) ; une cible inconnue prend la phrase de l'écriture propre.
		if (view?.kind === 'vat_liability' && view.vatLiability) {
			const phrase = vatLiabilityPhrases(view.vatLiability).cancelConfirm(
				view.vatLiability.direction,
				date,
				fiscalYear,
			);
			if (phrase !== null) return phrase;
		}
		return i18nMsg(
			'reconciliation-cancel-confirm-entry',
			"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », et la transaction redeviendra à rapprocher.",
			{ date, fiscalYear },
		);
	});

	/**
	 * Story 53-6a (#1674, D4), corrigée par la 63-1 — la contre-passation d'une **écriture propre**
	 * (`kind === 'entry'` : éclatement, règle, rapprochement manuel, écriture saisie au journal)
	 * ne change la TVA de sa période que si l'écriture porte des lignes codées de TVA : le décompte lit les
	 * lignes codées du grand livre (Epic 83 ; l'ancien calcul par taux, depuis les factures, est retiré
	 * par la Story 83-6) — et, depuis la Story 82-5b, une règle codée écrit une ligne de TVA due ou une
	 * base codée, et plus seulement le compte d'impôt préalable (C-82-5-44). Un règlement
	 * client, un paiement fournisseur ou un règlement groupé ne portent aucune ligne de TVA : leurs
	 * seuls effets sont les soldes de la période (contrepartie, débiteurs ou créanciers) — aucune
	 * phrase de TVA n'est montrée. Jamais pour un retrait seul (aucune écriture inverse).
	 */
	const vatText = $derived(
		view && !view.unlinkOnly && (view.kind === 'entry' || view.kind == null)
			? i18nMsg(
					'reconciliation-cancel-confirm-vat',
					"Si cette écriture porte des lignes codées de TVA, le décompte de sa période change : si cette période a déjà été déclarée, faites d'abord verrouiller la période — l'annulation sera alors refusée, ce qui protège la déclaration.",
				)
			: null,
	);

	async function confirm() {
		if (submitting) return;
		submitting = true;
		errorMsg = '';
		try {
			// Story 34-11b (revue P1 E1-1) : le geste porte la décision que la confirmation montre.
			const result = await cancelReconciliation(bankTransactionId, view?.unlinkOnly ?? false);
			onSuccess(result);
		} catch (err) {
			const message = isApiError(err)
				? reconciliationCancelErrorMessage(err)
				: errorMessageOf(err);
			// La décision a changé entre-temps : la vue est relue, la confirmation juste remontrée,
			// et le refus reste affiché au-dessus — rien n'a été annulé.
			if (isApiError(err) && err.code === 'RECONCILIATION_CANCEL_CHANGED') {
				await load(bankTransactionId);
			}
			errorMsg = message;
		} finally {
			submitting = false;
		}
	}
</script>

<Dialog.Root {open} onOpenChange={(v) => !v && onClose()}>
	<Dialog.Content data-testid="reconciliation-cancel-dialog">
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('reconciliation-cancel-button', 'Annuler le rapprochement')}
			</Dialog.Title>
		</Dialog.Header>

		{#if loading}
			<p class="text-sm text-text-muted">
				{i18nMsg('reconciliation-cancel-loading', 'Lecture du rapprochement…')}
			</p>
		{:else if motif}
			<p class="text-sm" data-testid="reconciliation-cancel-motif">{motif}</p>
		{:else if view}
			<p class="text-sm" data-testid="reconciliation-cancel-confirm-text">{confirmText}</p>
			{#if groupedInvoices.length > 0}
				<!-- Story 43-3 (#823, AC5) — les N factures que l'annulation rouvrira, montant brut. -->
				<ul class="list-disc pl-6 text-sm" data-testid="reconciliation-cancel-group-invoices">
					{#each groupedInvoices as g (`${g.kind}-${g.id}`)}
						{@const fee = feeUnits(g.feeAmount)}
						<li data-testid="reconciliation-cancel-group-invoice" data-invoice-id={g.id}>
							{pieceLabel(g)} — {displayDue(g.amount)}
							{#if fee > 0n}
								<!-- Story 67-1b (#401, AC 7) : la part de frais de rappel encaissée. -->
								<span data-testid="reconciliation-cancel-group-invoice-fee">
									{i18nMsg('reconciliation-cancel-group-invoice-fee', '(dont frais de rappel : { $fee })', {
										fee: formatUnits(fee),
									})}
								</span>
							{/if}
						</li>
					{/each}
				</ul>
				{#if groupFees > 0n}
					<p class="text-sm" data-testid="reconciliation-cancel-group-fees">
						{i18nMsg(
							'reconciliation-cancel-confirm-group-fees',
							'L’encaissement des frais de rappel par ce règlement ({ $fees }) est défait avec l’écriture : ces frais redeviennent non encaissés.',
							{ fees: formatUnits(groupFees) },
						)}
					</p>
				{/if}
			{/if}
			{#if groupGapText}
				<!-- Story 56-3 (AC-1, R7) — le compte de l'écart ouvre le grand livre de l'exercice de
				     l'écriture, l'écriture surlignée ; le clic quitte la page (le dialogue avec elle). -->
				<p class="text-sm" data-testid="reconciliation-cancel-group-gap">{#if gapParts && view?.differenceAccount}{gapParts.before}{#if gapAt !== null}<AccountLink
								accountId={view.differenceAccount.id}
								label={gapAccountLabel}
								entryId={view.matchedEntryId}
								at={gapAt}
								testId="reconciliation-cancel-group-gap-account-link"
							/>{:else}<span data-testid="reconciliation-cancel-group-gap-account-link">{gapAccountLabel}</span>{/if}{gapParts.after}{:else}{groupGapText.replaceAll(MARKER, gapAccountLabel)}{/if}</p>
			{/if}
			{#if wiseCard && view.cancellable && !view.unlinkOnly}
				<!-- #1624 — le serveur libère les lignes du paiement rapprochées de la même écriture ;
				     la vue ne dit pas s'il y en a : la phrase est conditionnelle. -->
				<p class="text-sm" data-testid="reconciliation-cancel-wise-card">
					{i18nMsg(
						'reconciliation-cancel-confirm-wise-card',
						"Si d'autres lignes de ce paiement par carte Wise (autres soldes, frais) sont rapprochées de la même écriture, elles redeviendront elles aussi à rapprocher.",
					)}
				</p>
			{/if}
			{#if vatText}
				<p class="text-sm text-text-muted" data-testid="reconciliation-cancel-vat">{vatText}</p>
			{/if}
		{/if}

		{#if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="reconciliation-cancel-error"
			>
				{errorMsg}
			</div>
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={onClose} disabled={submitting}>
				{i18nMsg('reconciliation-cancel-dismiss', 'Fermer')}
			</Button>
			{#if view?.cancellable}
				<Button
					variant="destructive"
					onclick={confirm}
					disabled={submitting}
					data-testid="reconciliation-cancel-submit"
				>
					{i18nMsg('reconciliation-cancel-confirm-submit', "Confirmer l'annulation")}
				</Button>
			{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
