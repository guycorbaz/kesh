<!--
  Story 83-5b (AC-13) — le bouton *XML* de l'écran du décompte, la case *Décompte rectificatif* et
  le compte rendu du fichier, à la place réservée par 83-2b (repère `83-5b : bouton XML`).

  Le fichier se télécharge sous le nom du serveur ; son compte rendu (en-tête
  `Kesh-Vat-Xml-Report`) s'affiche sous les boutons : l'écart avec le grand livre en tête, puis les
  avertissements (messages rendus par le serveur), puis **toujours** la remarque du portail sur
  500/510. Refus : formulaire non déposable (`409 VAT_XML_FORM_NOT_FILEABLE`, renvoi aux lignes non
  comptées) ; fichier refusé (`422 VAT_XML_REJECTED`, la liste entière des refus) ; autres erreurs,
  message commun. Le bouton est désactivé pendant le chargement, et quand le formulaire porte un
  avertissement bloquant (raison en infobulle accessible).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { VAT_XML_PAYABLE_DIFFERS, downloadVatXml, type VatXmlFinding, type VatXmlReport } from './vat-xml.api';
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
	let report = $state<VatXmlReport | null>(null);
	let rejected = $state<{
		message: string;
		errors: VatXmlFinding[];
		warnings: VatXmlFinding[];
	} | null>(null);
	let notFileable = $state<string | null>(null);
	let error = $state<string | null>(null);

	const blocking = $derived(form?.warnings.some((w) => w.blocking) ?? false);
	const disabled = $derived(form === null || loading || blocking);
	const blockingReason = $derived(
		blocking ? i18nMsg('vat-form-xml-not-fileable', 'Le formulaire laisse des lignes non comptées : le fichier XML ne peut pas être produit.') : null,
	);

	/** Les avertissements, l'écart avec le grand livre en tête. */
	const warnings = $derived.by<VatXmlFinding[]>(() => {
		if (!report) return [];
		const ecart = report.warnings.filter((w) => w.code === VAT_XML_PAYABLE_DIFFERS);
		return [...ecart, ...report.warnings.filter((w) => w.code !== VAT_XML_PAYABLE_DIFFERS)];
	});

	function messageOf(f: VatXmlFinding): string {
		return f.message && f.message.trim() !== ''
			? f.message
			: `${f.code} — ${i18nMsg('vat-form-xml-warning-generic', 'Point à vérifier (détail non transmis).')}`;
	}

	function errorsOf(details: Record<string, unknown> | undefined): VatXmlFinding[] {
		const errs = details?.errors;
		return Array.isArray(errs) ? (errs as VatXmlFinding[]) : [];
	}

	/** Les avertissements qui accompagnent un refus (`details.warnings`, revue P1 83-5b, L6). */
	function warningsOf(details: Record<string, unknown> | undefined): VatXmlFinding[] {
		const ws = details?.warnings;
		return Array.isArray(ws) ? (ws as VatXmlFinding[]) : [];
	}

	async function exporterXml(): Promise<void> {
		if (disabled) return;
		loading = true;
		report = null;
		rejected = null;
		notFileable = null;
		error = null;
		try {
			report = await downloadVatXml(year, period, corrective);
		} catch (e) {
			if (isApiError(e) && e.status === 409 && e.code === 'VAT_XML_FORM_NOT_FILEABLE') {
				notFileable = errorMessageOf(e);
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
	onclick={exporterXml}>{i18nMsg('vat-form-export-xml', 'XML')}</button
>
{#if blockingReason}
	<span id="vat-form-xml-blocked-reason" class="sr-only" data-testid="vat-form-xml-blocked-reason">{blockingReason}</span>
{/if}

{#if report || rejected || notFileable || error}
	<div class="basis-full space-y-2 text-sm">
		{#if report}
			<div class="rounded border p-3" role="status" data-testid="vat-form-xml-report">
				<p class="font-medium">{i18nMsg('vat-form-xml-report-title', 'Fichier XML')}</p>
				{#if warnings.length > 0}
					<ul class="list-disc pl-5" data-testid="vat-form-xml-warnings">
						{#each warnings as w, i (`${w.code}-${i}`)}
							<li data-code={w.code} data-testid="vat-form-xml-warning">{messageOf(w)}</li>
						{/each}
					</ul>
				{/if}
				{#each report.notices as n, i (`${n.code}-${i}`)}
					<p class="text-muted-foreground" data-code={n.code} data-testid="vat-form-xml-notice">{messageOf(n)}</p>
				{/each}
			</div>
		{/if}
		{#if notFileable}
			<div class="text-destructive" role="alert" data-testid="vat-form-xml-not-fileable">
				<p>{notFileable}</p>
				<button type="button" class="underline" onclick={onShowUncounted}
					>{i18nMsg('vat-form-warnings-show-uncounted', 'voir les lignes non comptées')}</button
				>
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
