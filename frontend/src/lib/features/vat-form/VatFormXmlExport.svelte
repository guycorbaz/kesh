<!--
  Story 83-5b (AC-13) — le bouton *XML* de l'écran du décompte, la case *Décompte rectificatif* et
  le compte rendu du fichier, à la place réservée par 83-2b (repère `83-5b : bouton XML`).

  Le fichier se télécharge sous le nom du serveur ; son compte rendu (en-tête
  `Kesh-Vat-Xml-Report`) s'affiche sous les boutons : l'écart avec le grand livre en tête, puis les
  avertissements (messages rendus par le serveur), puis **toujours** la remarque du portail sur
  500/510. Refus : formulaire non déposable (`409 VAT_XML_FORM_NOT_FILEABLE`, renvoi aux lignes non
  comptées) ; fichier refusé (`422 VAT_XML_REJECTED`, la liste entière des refus) ; autres erreurs,
  message commun. Story 86-9 (revue Pt2p2, L1) — des lignes que Kesh ne compte pas (`409
  VAT_RETURN_LINES_NOT_COUNTED`) : elles s'affichent, chiffrées, et le fichier n'est produit qu'une
  fois la case cochée, comme au dépôt. Le bouton est désactivé pendant le chargement, et quand le formulaire porte un
  avertissement bloquant (raison en infobulle accessible).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { downloadVatXml, type VatXmlFinding, type VatXmlReport as VatXmlReportData } from './vat-xml.api';
	import VatXmlReport, { vatXmlFindingMessage } from './VatXmlReport.svelte';
	import { vatFormBlockingCauses } from './vat-form-labels';
	import { lineNotServedTotals } from './line-not-served';
	import VatReturnLinesNotCounted from '$lib/features/vat-returns/VatReturnLinesNotCounted.svelte';
	import type { VatReturnLinesNotCountedDetails } from '$lib/features/vat-returns/vat-returns.types';
	import type { VatForm } from './vat-form.types';

	interface Props {
		year: number;
		period: number;
		/** Le formulaire affiché, `null` tant qu'il n'est pas lu. */
		form: VatForm | null;
		/** Ouvre la section des lignes non comptées de l'écran. */
		onShowUncounted: () => void;
	}

	let { year, period, form, onShowUncounted }: Props = $props();

	let corrective = $state(false);
	let loading = $state(false);
	let report = $state<VatXmlReportData | null>(null);
	let rejected = $state<{
		message: string;
		errors: VatXmlFinding[];
		warnings: VatXmlFinding[];
	} | null>(null);
	let notFileable = $state<string | null>(null);
	let error = $state<string | null>(null);
	let notCounted = $state<VatReturnLinesNotCountedDetails | null>(null);
	let ackLines = $state(false);

	// Une confirmation ne vaut que pour la période et le type affichés.
	$effect(() => {
		void [year, period, corrective];
		notCounted = null;
		ackLines = false;
	});

	const blocking = $derived(form?.warnings.some((w) => w.blocking) ?? false);
	const disabled = $derived(form === null || loading || blocking);
	// Story 86-5b (AC-10) — la raison suit la cause : le taux net manquant seul a sa phrase ; le lien
	// vers les lignes non comptées n'est offert que s'il en reste.
	const causes = $derived(vatFormBlockingCauses(form?.warnings ?? []));
	const blockingReason = $derived(
		!blocking
			? null
			: causes.netRateMissing && !causes.uncounted
				? i18nMsg(
						'vat-form-xml-not-fileable-net-rate-missing',
						'Le taux net d’une activité manque pour l’année : le fichier XML ne peut pas être produit.',
					)
				: i18nMsg('vat-form-xml-not-fileable', 'Le formulaire laisse des lignes non comptées : le fichier XML ne peut pas être produit.'),
	);

	/** Story 84-3b (D-7) — le message d'une constatation, partagé avec le compte rendu extrait. */
	const messageOf = vatXmlFindingMessage;

	function errorsOf(details: Record<string, unknown> | undefined): VatXmlFinding[] {
		const errs = details?.errors;
		return Array.isArray(errs) ? (errs as VatXmlFinding[]) : [];
	}

	/** Les avertissements qui accompagnent un refus (`details.warnings`, revue P1 83-5b, L6). */
	function warningsOf(details: Record<string, unknown> | undefined): VatXmlFinding[] {
		const ws = details?.warnings;
		return Array.isArray(ws) ? (ws as VatXmlFinding[]) : [];
	}

	async function exporterXml(acknowledgeLinesNotCounted = false): Promise<void> {
		if (disabled) return;
		loading = true;
		report = null;
		rejected = null;
		notFileable = null;
		error = null;
		try {
			report = acknowledgeLinesNotCounted
				? await downloadVatXml(year, period, corrective, true)
				: await downloadVatXml(year, period, corrective);
			notCounted = null;
			ackLines = false;
		} catch (e) {
			notCounted = null;
			ackLines = false;
			if (isApiError(e) && e.status === 409 && e.code === 'VAT_XML_FORM_NOT_FILEABLE') {
				notFileable = errorMessageOf(e);
			} else if (isApiError(e) && e.status === 409 && e.code === 'VAT_RETURN_LINES_NOT_COUNTED') {
				notCounted = (e.details ?? {}) as VatReturnLinesNotCountedDetails;
			} else if (isApiError(e) && e.status === 422 && e.code === 'VAT_XML_REJECTED') {
				rejected = {
					message: errorMessageOf(e),
					errors: errorsOf(e.details),
					warnings: warningsOf(e.details),
				};
			} else {
				error = errorMessageOf(e);
			}
		} finally {
			loading = false;
		}
	}
</script>

<label class="flex items-center gap-1 text-sm">
	<input
		type="checkbox"
		data-testid="vat-form-xml-corrective"
		aria-describedby="vat-form-xml-corrective-help"
		bind:checked={corrective}
	/>
	{i18nMsg('vat-form-xml-corrective', 'Décompte rectificatif')}
</label>
<span id="vat-form-xml-corrective-help" class="text-xs text-muted-foreground" data-testid="vat-form-xml-corrective-help">
	{i18nMsg('vat-form-xml-corrective-help', 'Remplace un décompte déjà déposé pour cette période ; le fichier porte la période entière.')}
</span>
<button
	type="button"
	class="rounded border px-3 py-1 text-sm disabled:opacity-50"
	data-testid="vat-form-export-xml"
	{disabled}
	title={blockingReason ?? undefined}
	aria-describedby={blockingReason ? 'vat-form-xml-blocked-reason' : undefined}
	onclick={() => exporterXml()}>{i18nMsg('vat-form-export-xml', 'XML')}</button
>
{#if blockingReason}
	<span id="vat-form-xml-blocked-reason" class="sr-only" data-testid="vat-form-xml-blocked-reason">{blockingReason}</span>
{/if}

{#if report || rejected || notFileable || notCounted || error}
	<div class="basis-full space-y-2 text-sm">
		{#if notCounted}
			<div class="space-y-2 rounded border border-warning bg-warning-soft p-3" role="alert" data-testid="vat-form-xml-lines-not-counted">
				<p class="font-medium">
					{i18nMsg('vat-form-xml-lines-not-counted-title', 'Des lignes ne sont pas comptées dans ce décompte')}
				</p>
				<VatReturnLinesNotCounted lines={notCounted.lines ?? []} method={form?.method ?? 'effective'} totals={notCounted} why />
				<label class="flex items-start gap-2">
					<input type="checkbox" class="mt-1" data-testid="vat-form-xml-lines-not-counted-ack" bind:checked={ackLines} />
					<span
						>{i18nMsg('vat-form-xml-lines-not-counted-ack', 'J’ai fait vérifier le traitement de ces lignes ; je produis ce fichier sans elles.')}
						{lineNotServedTotals(notCounted, form?.method).join(' ')}</span
					>
				</label>
				<button
					type="button"
					class="rounded border px-3 py-1 text-sm disabled:opacity-50"
					data-testid="vat-form-xml-lines-not-counted-submit"
					disabled={!ackLines || disabled}
					onclick={() => exporterXml(true)}
					>{i18nMsg('vat-form-xml-lines-not-counted-submit', 'Produire le fichier sans ces lignes')}</button
				>
			</div>
		{/if}
		{#if report}
			<VatXmlReport {report} />
		{/if}
		{#if notFileable}
			<div class="text-destructive" role="alert" data-testid="vat-form-xml-not-fileable">
				<p>{notFileable}</p>
				{#if causes.uncounted || !causes.netRateMissing}
					<button type="button" class="underline" data-testid="vat-form-xml-show-uncounted" onclick={onShowUncounted}
						>{i18nMsg('vat-form-warnings-show-uncounted', 'voir les lignes non comptées')}</button
					>
				{/if}
			</div>
		{/if}
		{#if rejected}
			<div class="text-destructive" role="alert" data-testid="vat-form-xml-rejected">
				<p>{rejected.message}</p>
				<ul class="list-disc pl-5">
					{#each rejected.errors as r, i (`${r.code}-${i}`)}
						<li data-code={r.code} data-testid="vat-form-xml-rejection">{messageOf(r)}</li>
					{/each}
				</ul>
				{#if rejected.warnings.length > 0}
					<ul class="list-disc pl-5 text-muted-foreground" data-testid="vat-form-xml-rejection-warnings">
						{#each rejected.warnings as w, i (`${w.code}-${i}`)}
							<li data-code={w.code} data-testid="vat-form-xml-rejection-warning">{messageOf(w)}</li>
						{/each}
					</ul>
				{/if}
			</div>
		{/if}
		{#if error}
			<p class="text-destructive" role="alert" data-testid="vat-form-xml-error">{error}</p>
		{/if}
	</div>
{/if}
