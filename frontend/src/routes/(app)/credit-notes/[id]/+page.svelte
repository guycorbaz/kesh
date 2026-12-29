<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ArrowLeft, BookOpen, Printer, FileText } from '@lucide/svelte';
	import { fetchCreditNotePdf, getCreditNote } from '$lib/features/credit-notes/credit-notes.api';
	import {
		creditNoteStatusLabel,
		formatCreditNoteTotal,
	} from '$lib/features/credit-notes/credit-note-helpers';
	import type { CreditNoteResponse } from '$lib/features/credit-notes/credit-notes.types';
	import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
	import { estLigneDeTexte } from '$lib/features/invoices/invoice-line-type';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { triggerDownload } from '$lib/shared/utils/download';
	import { notifyError } from '$lib/shared/utils/notify';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { pdfErrorMessage } from '$lib/shared/utils/pdf-error';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — les comptes n'y servent qu'aux libellés des lignes.
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { creditNoteRevenueAccountLabel } from '$lib/features/accounts/account-label';
	// Story 56-2 (F2, AC-3) — le compte de produit ouvre son grand livre, l'écriture surlignée.
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { readableAmount } from '$lib/features/supplier-invoices/supplier-invoice-form';
	// Story 85-5 (AC-11 a, c) — le code de chaque ligne (composant de 85-4b), le taux par
	// `formatSwissRate` et le gabarit `common-vat-rate`, le bandeau des avertissements retenus.
	import VatCodeLabel from '$lib/features/vat-codes/VatCodeLabel.svelte';
	import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { getInvoice } from '$lib/features/invoices/invoices.api';
	import InvoiceWarnings from '$lib/features/invoices/InvoiceWarnings.svelte';
	import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';
	import { clePiece, prendre } from '$lib/features/invoices/invoice-warnings.svelte';
	// Story 87-1b (AC-6, site 3) — la mention du mode reçu de l'avoir.
	import VatReceivedNotice from '$lib/features/vat-settings/VatReceivedNotice.svelte';

	/**
	 * Colonnes du tableau des lignes : les `<th>` du `<thead>`, *Code TVA* comprise (85-5). Un
	 * commentaire les couvre toutes, le pied leur libellé (`- 1`, dérivé comme la fiche d'une
	 * facture, C-4b-14).
	 */
	const COLONNES_LIGNES = 7;

	let creditNote = $state<CreditNoteResponse | null>(null);
	let loading = $state(true);
	let errorMsg = $state('');
	let pdfDownloading = $state(false);
	/** Les avertissements retenus par la création de l'avoir (une fois ; un rechargement les efface). */
	let warnings = $state<DocumentWarning[]>([]);
	/** Les codes de la société, à la date de la facture créditée (libellés de la colonne *Code TVA*). */
	let codes = $state<VatCodeResponse[]>([]);
	/** La date de la facture créditée, `null` tant qu'elle n'est pas lue ou si la lecture échoue. */
	let saleDate = $state<string | null>(null);

	let id = $derived(parseInt(page.params.id ?? '', 10));

	onMount(async () => {
		if (!Number.isFinite(id) || id <= 0) {
			errorMsg = 'Identifiant invalide';
			loading = false;
			return;
		}
		warnings = prendre(clePiece('credit-note', id));
		try {
			creditNote = await getCreditNote(id);
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
		// La date de la vente (celle de la facture créditée), lue une fois : libellés des codes et,
		// Story 87-1b (site 3, décision C-0-21), mention du mode reçu de la vente. Échec toléré.
		if (creditNote) {
			try {
				saleDate = (await getInvoice(creditNote.invoiceId)).date;
			} catch {
				// Ni mention par la vente ni date de vente pour les codes.
			}
		}
		// Les libellés des codes, au taux de la date de la vente ; échec toléré : la colonne
		// retombe sur « #id ».
		if (creditNote && creditNote.lines.some((l) => (l.vatCodeId ?? null) !== null)) {
			try {
				// La date de l'avoir à défaut de celle de la vente.
				codes = await listVatCodes(saleDate ?? creditNote.date);
			} catch {
				// Repli « #id ».
			}
		}
		// Story 16-1b (T5-bis/AC6-bis) : référentiel comptes pour nommer le compte
		// extourné par chaque ligne. `fetchAccounts(true)` — archivés INCLUS, un
		// avoir pouvant parfaitement référencer un compte archivé depuis son
		// émission. Échec toléré : la colonne retombe sur `#id`.
		//
		// PAS de `getInvoiceSettings()` ici, contrairement à l'écran facture : il
		// n'y a aucun repli à afficher côté avoir (cf. `revenueAccountCell`).
		try {
			accounts = await fetchAccounts(true);
		} catch {
			// Fallback `#id`.
		}
	});

	let accounts = $state<AccountResponse[]>([]);

	/**
	 * Libellé du compte de produit extourné par une ligne d'avoir (AC6-bis).
	 *
	 * # Aucune mention « (défaut) », jamais — et ce n'est pas un oubli
	 *
	 * Côté facture, `null` se lit au futur : l'écriture n'est pas passée, nommer le
	 * compte cible est juste. Côté avoir, **l'écriture est déjà passée** — afficher
	 * « 3000 (défaut) » affirmerait un repli qui n'aura pas lieu, soit un mensonge
	 * sur une pièce comptable. D'où le tiret, porté par `account-label`.
	 *
	 * # Une facture et son avoir peuvent montrer DEUX comptes différents
	 *
	 * Pour un couple antérieur au déploiement dont le compte par défaut a changé
	 * entre la validation et l'émission, les deux pièces ont réellement mouvementé
	 * des comptes distincts (16-1a-bis D-B7). Le backfill enregistre ce résidu
	 * **fidèlement**, il ne le répare pas. L'UI affiche donc les deux valeurs
	 * telles quelles, **sans** marqueur d'incohérence et **sans** avertissement.
	 */
	function revenueAccountCell(revenueAccountId: number | null): string {
		return creditNoteRevenueAccountLabel(accounts, revenueAccountId);
	}

	// Le message d'un refus de PDF : `pdfErrorMessage`, partagé avec la fiche
	// facture (l'avoir passe par la même fonction de mapping que la facture,
	// `credit_notes.rs:341`).

	async function downloadPdf() {
		if (!creditNote) return;
		pdfDownloading = true;
		try {
			const blob = await fetchCreditNotePdf(creditNote.id);
			if (blob.size === 0) {
				notifyError(i18nMsg('invoice-pdf-error-empty', 'Le PDF reçu est vide.'));
				return;
			}
			triggerDownload(blob, `avoir-${creditNote.creditNoteNumber ?? creditNote.id}.pdf`);
		} catch (err) {
			notifyError(pdfErrorMessage(err));
		} finally {
			pdfDownloading = false;
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('credit-notes-detail-title', 'Avoir')} — Kesh</title>
</svelte:head>

<div class="mb-6 flex items-center justify-between">
	<Button variant="ghost" onclick={() => goto('/credit-notes')}>
		<ArrowLeft class="h-4 w-4" aria-hidden="true" />
		{i18nMsg('common-back', 'Retour')}
	</Button>
	{#if creditNote}
		<div class="flex gap-2">
			<Button onclick={downloadPdf} disabled={pdfDownloading}>
				<Printer class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('credit-notes-download-pdf', 'Imprimer / Télécharger PDF')}
			</Button>
			{#if creditNote.journalEntryId}
				<Button
					variant="outline"
					onclick={() => goto(`/journal-entries/${creditNote!.journalEntryId}`)}
				>
					<BookOpen class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('credit-notes-view-entry', 'Voir l’écriture comptable')}
				</Button>
			{/if}
			<Button variant="outline" onclick={() => goto(`/invoices/${creditNote!.invoiceId}`)}>
				<FileText class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('credit-notes-view-invoice', 'Voir la facture annulée')}
			</Button>
		</div>
	{/if}
</div>

{#if loading}
	<p class="text-sm text-text-muted">Chargement…</p>
{:else if errorMsg}
	<p class="text-sm text-destructive">{errorMsg}</p>
{:else if creditNote}
	<h1 class="mb-1 text-2xl font-semibold" data-testid="credit-note-number">
		{i18nMsg('credit-notes-detail-title', 'Avoir')}
		{creditNote.creditNoteNumber ?? `#${creditNote.id}`}
	</h1>
	<p class="mb-6 text-sm text-text-muted">
		<!-- Story v0171 (#879) : date en forme suisse. -->
		<span data-testid="credit-note-date">{formatSwissDate(creditNote.date)}</span> · {creditNoteStatusLabel(
			creditNote.status,
		)}
	</p>
	{#if warnings.length > 0}
		<div class="mb-4">
			<InvoiceWarnings {warnings} {codes} />
		</div>
	{/if}
	<!-- Story 87-1b (AC-6, site 3) : la mention du mode reçu, lue à la date de l'avoir et à celle
	     de sa vente (décision C-0-21 : l'avoir d'une vente écrite en reçu la suit). -->
	<VatReceivedNotice piece="credit_note" date={creditNote.date} {saleDate} class="mb-4" />

	<table class="w-full border-collapse text-sm">
		<thead>
			<tr class="border-b text-left text-text-muted">
				<th class="py-2 pr-2">{i18nMsg('credit-notes-col-description', 'Description')}</th>
				<th class="py-2 pr-2 text-right">{i18nMsg('credit-notes-col-qty', 'Qté')}</th>
				<th class="py-2 pr-2 text-right">{i18nMsg('credit-notes-col-unit-price', 'Prix unitaire')}</th>
				<th class="py-2 pr-2">{i18nMsg('credit-notes-col-vat-code', 'Code TVA')}</th>
				<th class="py-2 pr-2 text-right">{i18nMsg('credit-notes-col-vat', 'TVA %')}</th>
				<!-- AC6-bis : ce fichier est i18n — la colonne suit sa convention. -->
				<th class="py-2 pr-2">
					{i18nMsg('invoice-line-col-revenue-account', 'Compte de produit')}
				</th>
				<th class="py-2 pr-2 text-right">{i18nMsg('credit-notes-col-line-total', 'Total HT')}</th>
			</tr>
		</thead>
		<tbody>
			{#each creditNote.lines as line, index (line.position)}
				{#if estLigneDeTexte(line.lineType)}
					<!-- Story 49-1c (D7) — un commentaire repris de la facture : une cellule
					     sur toutes les colonnes, sauts de ligne gardés, sans montant ni compte. -->
					<tr class="border-b" data-testid="credit-note-line-comment-row">
						<td colspan={COLONNES_LIGNES} class="py-2 pr-2 whitespace-pre-line" data-testid="credit-note-line-comment"
							>{line.description}</td
						>
					</tr>
				{:else}
				<tr class="border-b">
					<td class="py-2 pr-2">{line.description}</td>
					<!-- Story v0171 (#866) : la quantité lisible, `1.0000` → `1`. -->
					<td class="py-2 pr-2 text-right" data-testid="credit-note-line-quantity">
						{readableAmount(line.quantity, 0)}
					</td>
					<!-- #2227 : quatre décimales si le prix porte une fraction de centime, comme sur une facture. -->
					<td class="py-2 pr-2 text-right" data-testid="credit-note-line-unit-price">
						{formatExactAmount(line.unitPrice)}
					</td>
					<td class="py-2 pr-2">
						<!-- Story 85-5 (AC-11 a) : le code recopié de la ligne de facture, en lecture seule. -->
						<VatCodeLabel
							codeId={line.vatCodeId ?? null}
							{codes}
							testid="credit-note-line-vat-code-{index}"
						/>
					</td>
					<td class="py-2 pr-2 text-right" data-testid="credit-note-line-vat-rate-{index}">
						{libelleTaux(line.vatRate, i18nLocale())}
					</td>
					<td class="py-2 pr-2" data-testid="credit-note-line-revenue-account">
						<!-- Story 56-2 (F2, AC-3) — un avoir émis ou annulé porte son écriture, surlignée ;
						     « — » (ligne à `null`) reste du texte. -->
						<AccountLink
							accountId={line.revenueAccountId}
							label={revenueAccountCell(line.revenueAccountId)}
							entryId={creditNote.status === 'draft' ? null : creditNote.journalEntryId}
							at={{ date: creditNote.date }}
							testId="credit-note-line-revenue-account-link-{index}"
						/>
					</td>
					<td class="py-2 pr-2 text-right">{formatCreditNoteTotal(line.lineTotal)}</td>
				</tr>
				{/if}
			{/each}
		</tbody>
		<tfoot>
			<tr class="font-semibold">
				<td class="py-2 pr-2" colspan={COLONNES_LIGNES - 1}>{i18nMsg('credit-notes-col-total', 'Total HT')}</td>
				<td class="py-2 pr-2 text-right" data-testid="credit-note-total">
					{formatCreditNoteTotal(creditNote.totalAmount)}
				</td>
			</tr>
			<!-- Story 90-1 (#1874) : le total TVA comprise, celui que la liste et le PDF reprennent. -->
			<tr class="font-semibold">
				<td class="py-2 pr-2" colspan={COLONNES_LIGNES - 1}>{i18nMsg('credit-notes-col-total-ttc', 'Total TTC')}</td>
				<td class="py-2 pr-2 text-right" data-testid="credit-note-total-ttc">
					{formatCreditNoteTotal(creditNote.totalTtc)}
				</td>
			</tr>
		</tfoot>
	</table>
{/if}
