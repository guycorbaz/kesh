<!--
  Story 83-2b (AC-7, C-2-15) — le détail d'un chiffre, sous le formulaire : les lignes dont une
  contribution porte ce chiffre (et ce taux, pour une ligne 3xx/38x), dans l'ordre de `lines`, et
  leur contribution — deux colonnes (base, impôt) et deux totaux pour une ligne par taux, une
  colonne et un total pour un autre chiffre. Les totaux sont des sommes de contrôle exactes
  (`sumAmounts`) : ils s'affichent, ne remplacent aucun chiffre. 83-3b y monte, au-dessus des
  lignes, le tableau des corrections du chiffre (`VatFormCorrections`, chiffres reconnus à la
  réponse), sans réécrire ce composant.
-->
<script module lang="ts">
	import { VAT_FORM_TOTAL_BOXES } from './vat-form-labels';
	import { rateEquals } from './vat-form-url';
	import type { VatForm, VatFormContribution, VatFormRateLine } from './vat-form.types';

	/** Ce que désigne un couple (`box`, `rate`) : un chiffre de `figures`, ou une ligne par taux. */
	export type DetailTarget =
		| { kind: 'figure'; box: number; amount: string }
		| { kind: 'supply' | 'acquisition'; box: number; line: VatFormRateLine };

	/**
	 * Le chiffre-bouton désigné par (`box`, `rate`), ou `null` : un élément de `figures` hors des
	 * totaux (sans `rate`), ou une ligne de `suppliesPerRate`/`acquisitions` (taux comparé par
	 * valeur). Un `box`/`rate` d'adresse qui ne désigne rien se retire.
	 */
	export function detailTarget(form: VatForm, box: number, rate: string | null): DetailTarget | null {
		if (rate === null) {
			if (VAT_FORM_TOTAL_BOXES.includes(box)) return null;
			const f = form.figures.find((x) => x.box === box);
			return f ? { kind: 'figure', box, amount: f.amount } : null;
		}
		const supply = form.suppliesPerRate.find((l) => l.box === box && rateEquals(l.rate, rate));
		if (supply) return { kind: 'supply', box, line: supply };
		const acq = form.acquisitions.find((l) => l.box === box && rateEquals(l.rate, rate));
		return acq ? { kind: 'acquisition', box, line: acq } : null;
	}

	/** Les contributions d'une ligne au chiffre désigné. */
	export function contributionsTo(
		contributions: readonly VatFormContribution[],
		target: DetailTarget,
	): VatFormContribution[] {
		return contributions.filter((c) =>
			target.kind === 'figure'
				? c.box === target.box
				:c.box === target.box && rateEquals(c.rate, target.line.rate),
		);
	}
</script>

<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import VatFormLinesTable, { type ContributionCells } from './VatFormLinesTable.svelte';
	import VatFormCorrections from './VatFormCorrections.svelte';
	import { vatFormBoxLabel, vatFormRateLineLabel } from './vat-form-labels';
	import { sumAmounts } from './vat-form-sum';
	import type { VatFormLine } from './vat-form.types';

	interface Props {
		form: VatForm;
		box: number;
		rate: string | null;
		onClose: () => void;
	}

	let { form, box, rate, onClose }: Props = $props();

	const target = $derived(detailTarget(form, box, rate));

	const libelle = $derived(
		target === null
			? String(box)
			: target.kind === 'figure'
				? vatFormBoxLabel(box)
				: `${vatFormRateLineLabel(target.kind, target.line.category)} ${formatReportAmount(target.line.rate)} %`,
	);

	const lignes = $derived(
		target === null ? [] : form.lines.filter((l) => contributionsTo(l.contributions, target).length > 0),
	);

	/** La somme d'une partie (ou de toutes) des contributions d'une ligne au chiffre. */
	function somme(l: VatFormLine, part?: 'base' | 'tax'): string | null | undefined {
		if (target === null) return undefined;
		const cs = contributionsTo(l.contributions, target).filter((c) => part === undefined || c.part === part);
		return cs.length === 0 ? undefined : sumAmounts(cs.map((c) => c.amount));
	}

	function cellules(l: VatFormLine): ContributionCells {
		return target?.kind === 'figure' ? { single: somme(l) } : { base: somme(l, 'base'), tax: somme(l, 'tax') };
	}

	/** Le total d'une colonne : somme exacte des contributions affichées. */
	function totalDe(part?: 'base' | 'tax'): string | null {
		const valeurs: string[] = [];
		for (const l of lignes) {
			const v = somme(l, part);
			if (v === null) return null;
			if (v !== undefined) valeurs.push(v);
		}
		return sumAmounts(valeurs);
	}

	const totaux = $derived<ContributionCells>(
		target?.kind === 'figure' ? { single: totalDe() } : { base: totalDe('base'), tax: totalDe('tax') },
	);
</script>

<section class="mt-6 rounded border p-4" data-testid="vat-form-detail" aria-labelledby="vat-form-detail-heading">
	<div class="mb-2 flex items-start justify-between gap-4">
		<h2 id="vat-form-detail-heading" class="text-lg font-semibold">
			{i18nMsg('vat-form-detail-title', 'Détail du chiffre { $box } : { $label }', { box, label: libelle })}
		</h2>
		<button
			type="button"
			class="rounded border px-3 py-1 text-sm"
			data-testid="vat-form-detail-close"
			onclick={onClose}>{i18nMsg('vat-form-detail-close', 'Fermer le détail')}</button
		>
	</div>
	<VatFormCorrections corrections={form.corrections} {box} />
	{#if lignes.length === 0}
		<p class="text-sm text-muted-foreground">
			{i18nMsg('vat-form-detail-empty', 'Aucune ligne ne contribue à ce chiffre.')}
		</p>
	{:else}
		<VatFormLinesTable
			lines={lignes}
			mode={target?.kind === 'figure' ? 'single' : 'split'}
			contribution={cellules}
			totals={totaux}
			testId="vat-form-detail-table"
		/>
	{/if}
</section>
