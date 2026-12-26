<!--
  Story 83-2b (AC-8, C-2-31) — les lignes codées non comptées : les `lines` sans contribution,
  mêmes colonnes et mêmes liens que le détail (sans contribution), chacune avec le titre du ou des
  avertissements qui la nomment, ou, faute d'avertissement, la mention unique « ne se déclare
  pas » (l'écran ne distingue pas une base d'achat d'une ligne hors des jours inscrits : la
  réponse ne porte pas le genre du code, et l'écran ne recalcule rien). Repliée par défaut ; le
  lien d'un avertissement bloquant l'ouvre (`open`, liable).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import VatFormLinesTable from './VatFormLinesTable.svelte';
	import { vatFormWarningTitle } from './vat-form-labels';
	import type { VatForm, VatFormLine } from './vat-form.types';

	interface Props {
		form: VatForm;
		open?: boolean;
	}

	let { form, open = $bindable(false) }: Props = $props();

	const lignes = $derived(form.lines.filter((l) => l.contributions.length === 0));

	function mention(l: VatFormLine): string {
		const titres = [
			...new Set(form.warnings.filter((w) => w.lineId === l.lineId).map((w) => vatFormWarningTitle(w.code))),
		];
		if (titres.length > 0) return titres.join(' ; ');
		// Story 86-5b (passe P3, L2) : en méthode simple, ni impôt préalable ni ligne de TVA d'achat.
		if (isSimpleVatMethod(form.method)) {
			return i18nMsg(
				'vat-form-uncounted-not-declared-simple',
				'Ne se déclare pas : base d’un achat — aucun impôt préalable ne se déduit dans cette méthode —, ou ligne datée hors des jours d’inscription.',
			);
		}
		return i18nMsg(
			'vat-form-uncounted-not-declared',
			'Ne se déclare pas : base d’un achat ou d’une correction — l’impôt préalable se lit sur sa ligne de TVA —, ou ligne datée hors des jours d’inscription.',
		);
	}
</script>

<details class="mt-6 rounded border p-4" data-testid="vat-form-uncounted" bind:open>
	<summary class="cursor-pointer font-semibold">
		{i18nMsg('vat-form-uncounted-title', 'Lignes codées non comptées')} ({lignes.length})
	</summary>
	<div class="mt-3">
		{#if lignes.length > 0}
			<VatFormLinesTable lines={lignes} mode="none" note={mention} testId="vat-form-uncounted-table" />
		{:else}
			<p class="text-sm text-muted-foreground">{i18nMsg('common-empty', 'Aucun élément trouvé.')}</p>
		{/if}
	</div>
</details>
