<!--
  Story 84-3b (D-7) — le compte rendu du téléchargement d'un fichier XML (en-tête
  `Kesh-Vat-Xml-Report`), **extrait** de `VatFormXmlExport.svelte` (83-5b) sans changement de
  comportement : l'écart avec le grand livre en tête, puis les avertissements (messages rendus par
  le serveur), puis **toujours** la remarque du portail sur 500/510. Réemployé par l'écran du dépôt
  (`vat-returns/`, XML de l'instantané d'un décompte).
-->
<script module lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { VatXmlFinding } from './vat-xml.api';

	/** Le message d'une constatation ; à défaut (borne du compte rendu), son code et une phrase générique. */
	export function vatXmlFindingMessage(f: VatXmlFinding): string {
		return f.message && f.message.trim() !== ''
			? f.message
			: `${f.code} — ${i18nMsg('vat-form-xml-warning-generic', 'Point à vérifier (détail non transmis).')}`;
	}
</script>

<script lang="ts">
	import { VAT_XML_PAYABLE_DIFFERS, type VatXmlReport } from './vat-xml.api';

	interface Props {
		report: VatXmlReport;
		/**
		 * Préfixe des `data-testid` (`vat-form-xml` pour le formulaire, défaut inchangé) : le compte
		 * rendu du XML d'un décompte s'affiche sur la même page (revue de code P1 de 84-3b, L5).
		 */
		testIdPrefix?: string;
	}

	let { report, testIdPrefix = 'vat-form-xml' }: Props = $props();

	/** Les avertissements, l'écart avec le grand livre en tête. */
	const warnings = $derived.by<VatXmlFinding[]>(() => {
		const ecart = report.warnings.filter((w) => w.code === VAT_XML_PAYABLE_DIFFERS);
		return [...ecart, ...report.warnings.filter((w) => w.code !== VAT_XML_PAYABLE_DIFFERS)];
	});
</script>

<div class="rounded border p-3" role="status" data-testid="{testIdPrefix}-report">
	<p class="font-medium">{i18nMsg('vat-form-xml-report-title', 'Fichier XML')}</p>
	{#if warnings.length > 0}
		<ul class="list-disc pl-5" data-testid="{testIdPrefix}-warnings">
			{#each warnings as w, i (`${w.code}-${i}`)}
				<li data-code={w.code} data-testid="{testIdPrefix}-warning">{vatXmlFindingMessage(w)}</li>
			{/each}
		</ul>
	{/if}
	{#each report.notices as n, i (`${n.code}-${i}`)}
		<p class="text-muted-foreground" data-code={n.code} data-testid="{testIdPrefix}-notice">{vatXmlFindingMessage(n)}</p>
	{/each}
</div>
