<script lang="ts">
	// Story 9-1 — Vue Journaux.
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatRate } from '$lib/features/exchange-rates/exchange-rates-grid';
	import {
		formatCurrencyAmount,
		formatReportAmount,
		formatSwissDate,
		isReportEmpty,
	} from './reports.api';
	import AccountLink from './AccountLink.svelte';
	import AccountInfo from './AccountInfo.svelte';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import EntryDocuments, { entryDocumentsButton } from './EntryDocuments.svelte';
	import { entryDocumentsTitle } from './entry-documents';
	import ReportPeriodHeading from './ReportPeriodHeading.svelte';
	import type { ExerciceBornes } from './reports-url';
	import type { JournalEntryLineRow, JournalReportDto } from './reports.types';

	interface Props {
		dto: JournalReportDto;
		/** Story 55-1a (AC-17) — les exercices de la société, pour l'en-tête de la période. */
		fiscalYears?: readonly ExerciceBornes[];
	}
	let { dto, fiscalYears = [] }: Props = $props();
	let empty = $derived(isReportEmpty('journals', dto));

	/**
	 * Story 81-5b (AC-2) — la cellule du code TVA, posée sur **toutes** les lignes
	 * du rapport dès qu'une ligne en porte un (vide ailleurs) ; sans ligne codée,
	 * le rapport d'avant.
	 */
	let hasVatCode = $derived(
		dto.journals.some((j) => j.entries.some((e) => e.lines.some((l) => l.vatCode))),
	);
	/** Cellules d'une ligne : compte, nom, débit, crédit, et le code s'il est montré. */
	let lineCells = $derived(hasVatCode ? 5 : 4);

	const fmt = formatReportAmount;

	// Story 55-3b (AC-1) — une instance du dialogue des justificatifs pour toute la vue.
	let documents = $state<ReturnType<typeof EntryDocuments>>();

	/**
	 * Story 37-4 (AC-7) — la partie en devise d'une ligne : « USD 31.35 × 0.8808 »,
	 * ou « Réévaluation au cours X », sans montant (comme au grand livre).
	 */
	function fxLine(currency: string, l: JournalEntryLineRow): string {
		const rate = formatRate(l.exchangeRate);
		if (l.rateSource === 'revaluation') {
			return i18nMsg('reports-fx-revaluation', 'Réévaluation au cours { $rate }', { rate });
		}
		return i18nMsg('reports-fx-line', '{ $amount } × { $rate }', {
			amount: formatCurrencyAmount(currency, l.amountCurrency),
			rate,
		});
	}
</script>

<section class="space-y-4">
	<!-- Story 55-1a (AC-17) — la période réelle de la réponse, et l'exercice dont elle est l'entier ou une partie. -->
	<header>
		<ReportPeriodHeading from={dto.period.startDate} to={dto.period.endDate} {fiscalYears} />
	</header>

	{#if empty}
		<p class="rounded bg-blue-50 p-4 text-blue-900" role="status">
			{i18nMsg('reports-error-no-entries-in-period', 'Aucune écriture sur cette période.')}
		</p>
	{:else}
		{#each dto.journals as section (section.journal)}
			<details open={section.entries.length > 0} class="rounded border bg-white">
				<summary class="cursor-pointer border-b bg-gray-50 px-3 py-2 font-semibold">
					{section.journal} ({section.entries.length})
				</summary>
				<div class="p-3">
					{#if section.entries.length === 0}
						<p class="text-sm italic text-gray-500">—</p>
					{:else}
						{#each section.entries as entry (entry.entryId)}
							<div class="mb-3 border-b pb-2 last:border-b-0">
								<div
									class="flex justify-between text-sm"
									data-testid="journal-entry-header-{entry.entryId}"
								>
									<span class="inline-flex items-center gap-1"
										><span class="font-mono" data-testid="journal-entry-number-{entry.entryId}"
											><!-- Story 56-5 (AC-2, BE1) — le numéro ouvre l'écriture, puis vient l'icône des justificatifs. --><EntryLink
												entryId={entry.entryId}
												label="#{entry.entryNumber}"
												testId="journal-entry-link-{entry.entryId}"
											/></span
										>{#if entry.hasDocuments}
											<!-- Story 55-3b (AC-1) — une icône, quel que soit le nombre de justificatifs. -->
											{@render entryDocumentsButton({
												label: entryDocumentsTitle(entry.entryNumber),
												testId: `journal-entry-documents-${entry.entryId}`,
												onOpen: (el) =>
													documents?.openFor(entry.entryId, entryDocumentsTitle(entry.entryNumber), el),
											})}
										{/if}</span
									>
									<span>{formatSwissDate(entry.entryDate)}</span>
								</div>
								<div class="text-sm text-gray-700">{entry.description}</div>
								<table class="mt-1 w-full text-sm">
									<tbody>
										{#each entry.lines as l (l.accountId + '_' + l.lineOrder)}
											<tr>
												<!-- Story 55-2 (AC-3) — le numéro ouvre le grand livre du compte, période du journal. -->
												<td class="font-mono"
													><AccountLink accountId={l.accountId} number={l.accountNumber} from={dto.period.startDate} to={dto.period.endDate} />{' '}<AccountInfo accountId={l.accountId} number={l.accountNumber} name={l.accountName} date={dto.period.endDate} testId="account-info-{l.accountNumber}" /></td
												>
												<td>{l.accountName}</td>
												<td class="text-right font-mono">{fmt(l.debit)}</td>
												<td class="text-right font-mono">{fmt(l.credit)}</td>
												{#if hasVatCode}
													<!-- Story 81-5b (AC-2) — sans en-tête, la cellule se nomme elle-même :
													     `title` et texte pour les lecteurs d'écran, le code visible en `aria-hidden`. -->
													{@const vatName = l.vatCode
														? i18nMsg('reports-journal-vat-code', 'Code TVA { $code }', { code: l.vatCode })
														: undefined}
													<td class="w-16 pl-2 font-mono text-xs" title={vatName} data-testid="journal-line-vat-code"
														>{#if l.vatCode}<span aria-hidden="true">{l.vatCode}</span><span class="sr-only"
																>{vatName}</span
															>{/if}</td
													>
												{/if}
											</tr>
											{#if l.currency}
												<!-- Story 37-4 (AC-7) — la partie en devise, écran seulement (le
												     PDF et le CSV du journal restent inchangés). -->
												<tr class="text-xs text-gray-600" data-testid="journal-fx-line">
													<td></td>
													<td class="font-mono" colspan={lineCells - 1}>{fxLine(l.currency, l)}</td>
												</tr>
											{/if}
										{/each}
									</tbody>
								</table>
							</div>
						{/each}
					{/if}
					<div class="mt-2 flex justify-end gap-4 text-sm font-semibold">
						<span
							>{i18nMsg('reports-total-debit-colon', 'Total débit :')} {fmt(
								section.sectionTotalDebit,
							)}</span
						>
						<span
							>{i18nMsg('reports-total-credit-colon', 'Total crédit :')} {fmt(
								section.sectionTotalCredit,
							)}</span
						>
					</div>
				</div>
			</details>
		{/each}

		<p class="rounded border bg-gray-50 p-3 text-right font-semibold">
			{i18nMsg('reports-grand-total-colon', 'Total général :')}
			{i18nMsg('reports-total-debit', 'Total débit')} = {fmt(dto.grandTotalDebit)} |
			{i18nMsg('reports-total-credit', 'Total crédit')} = {fmt(dto.grandTotalCredit)}
		</p>
	{/if}
	<EntryDocuments bind:this={documents} />
</section>
