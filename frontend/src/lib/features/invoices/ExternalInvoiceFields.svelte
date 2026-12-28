<!--
  Story 115-4 (#1609) — le bloc « Facture émise ailleurs » du formulaire de facture, à la création : le numéro, les
  montants, l'arrondi de la TVA, la référence et le PDF de l'original. Il ne fait que saisir : les contrôles sont
  dans `external-invoice.ts`, l'envoi dans `InvoiceForm.svelte`.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { FormField } from '$lib/components/ui/form-field';
	import { Input } from '$lib/components/ui/input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import {
		EXTERNAL_FIELD_IDS,
		externalTitle,
		numberLabel,
		originalPdfError,
		proposalFromFileName,
		referenceLabel,
		roundingLabel,
		roundingRuleLabel,
		tooLongText,
		totalLabel,
		vatLabel,
		type ExternalEntry,
		type ExternalField,
		type FileNameProposal,
	} from './external-invoice';

	interface Props {
		entry: ExternalEntry;
		/** Le champ que nomme le bandeau d'erreur du formulaire. */
		invalid: ExternalField | null;
		/** Le refus du serveur qui vise le numéro, tant que ce numéro est à l'écran. */
		numberRefusal?: string;
		/** Reçoit le contrôle du fichier choisi : l'envoi attend sa fin. */
		onChecking: (check: Promise<void>) => void;
	}
	let { entry = $bindable(), invalid, numberRefusal, onChecking }: Props = $props();

	let fileInput = $state<HTMLInputElement | null>(null);
	/** Le dernier fichier choisi : la réponse tardive d'un contrôle précédent est ignorée. */
	let lastChosen: File | null = null;

	/** La phrase sous un champ, tant que sa valeur est celle que le nom du fichier a proposée. */
	const proposedHelp = (field: keyof FileNameProposal) =>
		entry.proposed[field] !== '' && entry[field] === entry.proposed[field]
			? i18nMsg('invoices-external-from-file-name', 'Proposé d’après le nom du fichier : vérifiez.')
			: undefined;

	/** Dit au lecteur d'écran, une fois, ce que le choix du fichier a changé ailleurs que sous le curseur. */
	let announcement = $state('');

	function filledText({ number, totalInclVat }: FileNameProposal): string {
		if (number !== '' && totalInclVat !== '') {
			return i18nMsg('invoices-external-filled-both', 'Numéro et total proposés d’après le nom du fichier : vérifiez-les.');
		}
		if (number !== '') {
			return i18nMsg('invoices-external-filled-number', 'Numéro proposé d’après le nom du fichier : vérifiez-le.');
		}
		return totalInclVat === ''
			? ''
			: i18nMsg('invoices-external-filled-total', 'Total proposé d’après le nom du fichier : vérifiez-le.');
	}

	function chooseLabel(): string {
		return i18nMsg('invoices-external-pdf-choose', 'Choisir un PDF');
	}
	function pdfLabel(): string {
		return i18nMsg('invoices-external-pdf', 'PDF d’origine');
	}
	const PDF_NAME_ID = 'invoice-external-pdf-name';

	/** Remplit les champs vides. Une proposition intacte du fichier précédent compte pour vide. */
	function propose(next: FileNameProposal): void {
		const filled: FileNameProposal = { number: '', totalInclVat: '' };
		for (const field of ['number', 'totalInclVat'] as const) {
			const free = entry[field].trim() === '' || entry[field] === entry.proposed[field];
			if (!free) continue;
			entry[field] = next[field];
			filled[field] = next[field];
		}
		entry.proposed = filled;
		announcement = filledText(filled);
	}

	const ariaInvalid = (field: ExternalField) => (invalid === field ? 'true' : undefined);

	// Dit pendant la saisie : un numéro collé trop long se voit avant l'envoi.
	const numberTooLong = $derived(tooLongText('number', entry.number));
	const referenceTooLong = $derived(tooLongText('reference', entry.paymentReference));

	function onFileChosen(e: Event): void {
		const input = e.currentTarget as HTMLInputElement;
		const chosen = input.files?.[0];
		// Vidé, sans quoi choisir deux fois le même fichier ne dirait rien.
		input.value = '';
		if (chosen) onChecking(checkFile(chosen));
	}

	async function checkFile(file: File): Promise<void> {
		lastChosen = file;
		announcement = '';
		entry.pdf = null;
		entry.pdfError = '';
		const refusal = await originalPdfError(file);
		if (lastChosen !== file) return;
		entry.pdfError = announcement = refusal ?? '';
		entry.pdf = refusal === null ? file : null;
		if (refusal === null) propose(proposalFromFileName(file.name));
	}

	function removeFile(): void {
		entry.pdf = null;
		entry.pdfError = '';
		propose({ number: '', totalInclVat: '' });
		document.getElementById(EXTERNAL_FIELD_IDS.pdf)?.focus();
	}
</script>

<div class="space-y-3 rounded-md border border-border p-4" data-testid="invoice-external-fields" role="group" aria-label={externalTitle()}>
	<p class="sr-only" role="status" data-testid="invoice-external-announcement">{announcement}</p>
	<p class="sr-only" role="status" data-testid="invoice-external-length-announcement">{numberTooLong ?? referenceTooLong ?? ''}</p>
	<div class="grid grid-cols-1 gap-4 md:grid-cols-2">
		<FormField
			id={EXTERNAL_FIELD_IDS.number}
			label={numberLabel()}
			required
			help={proposedHelp('number')}
			error={numberTooLong ?? numberRefusal}
		>
			{#snippet children(control)}
				<Input
					bind:value={entry.number}
					type="text"
					autocomplete="off"
					{...control}
					aria-invalid={ariaInvalid('number') ?? control['aria-invalid']}
				/>
			{/snippet}
		</FormField>
		<FormField
			id={EXTERNAL_FIELD_IDS.reference}
			label={referenceLabel()}
			optional
			error={referenceTooLong ?? undefined}
		>
			{#snippet children(control)}
				<Input bind:value={entry.paymentReference} type="text" autocomplete="off" {...control} />
			{/snippet}
		</FormField>
		<FormField id={EXTERNAL_FIELD_IDS.totalInclVat} label={totalLabel()} required help={proposedHelp('totalInclVat')}>
			{#snippet children(control)}
				<Input
					bind:value={entry.totalInclVat}
					type="text"
					inputmode="decimal"
					autocomplete="off"
					class="text-right"
					{...control}
					aria-invalid={ariaInvalid('totalInclVat')}
				/>
			{/snippet}
		</FormField>
		<FormField
			id={EXTERNAL_FIELD_IDS.vatTotal}
			label={vatLabel()}
			required
			help={i18nMsg('invoices-external-vat-help', '0 si la facture ne porte pas de TVA.')}
		>
			{#snippet children(control)}
				<Input
					bind:value={entry.vatTotal}
					type="text"
					inputmode="decimal"
					autocomplete="off"
					class="text-right"
					{...control}
					aria-invalid={ariaInvalid('vatTotal')}
				/>
			{/snippet}
		</FormField>
		<FormField
			id="invoice-external-rounding"
			label={roundingLabel()}
			help={i18nMsg('invoices-external-rounding-help', 'Comme l’outil qui a émis la facture l’a calculée.')}
		>
			{#snippet children(control)}
				<NativeSelect bind:value={entry.vatRounding} {...control}>
					<option value="per_rate">{roundingRuleLabel('per_rate')}</option>
					<option value="per_line">{roundingRuleLabel('per_line')}</option>
				</NativeSelect>
			{/snippet}
		</FormField>
		<FormField
			id={EXTERNAL_FIELD_IDS.pdf}
			label={pdfLabel()}
			optional
			error={entry.pdfError}
		>
			{#snippet children(control)}
				<div class="flex flex-wrap items-center gap-2">
					<input
						bind:this={fileInput}
						type="file"
						accept="application/pdf"
						class="hidden"
						data-testid="invoice-external-pdf-input"
						onchange={onFileChosen}
					/>
					<!-- Le libellé du champ remplacerait le texte du bouton comme nom accessible. -->
					<Button
						type="button"
						variant="outline"
						onclick={() => fileInput?.click()}
						{...control}
						aria-label="{chooseLabel()} ({pdfLabel()})"
						aria-describedby={[PDF_NAME_ID, control['aria-describedby']].filter(Boolean).join(' ')}
					>
						{chooseLabel()}
					</Button>
					<span id={PDF_NAME_ID} class="min-w-0 wrap-anywhere text-sm" aria-live="polite" data-testid="invoice-external-pdf-name">
						{entry.pdf ? isolateName(entry.pdf.name) : i18nMsg('invoices-external-pdf-none', 'Aucun fichier choisi')}
					</span>
					{#if entry.pdf !== null || entry.pdfError !== ''}
						<Button type="button" variant="ghost" size="sm" onclick={removeFile} data-testid="invoice-external-pdf-remove">
							{i18nMsg('invoices-external-pdf-remove', 'Retirer')}
						</Button>
					{/if}
				</div>
			{/snippet}
		</FormField>
	</div>
	<p class="text-sm text-text-muted">
		{i18nMsg(
			'invoices-external-help',
			'Reprenez les montants imprimés sur la facture. Une ligne hors taxe par code TVA et par compte suffit.',
		)}
	</p>
</div>
