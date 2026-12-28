<!--
  Story 83-2b (AC-7, C-2-15) — le détail d'un chiffre, sous le formulaire : les lignes dont une
  contribution porte ce chiffre (et ce taux, pour une ligne 3xx/38x), dans l'ordre de `lines`, et
  leur contribution — deux colonnes (base, impôt) et deux totaux pour une ligne par taux, une
  colonne et un total pour un autre chiffre. Les totaux sont des sommes de contrôle exactes
  (`sumAmounts`) : ils s'affichent, ne remplacent aucun chiffre. 83-3b y monte, au-dessus des
  lignes, le tableau des corrections du chiffre (`VatFormCorrections`, chiffres reconnus à la
  réponse), sans réécrire ce composant.

  Story 86-5b (AC-8, C-5b-5, C-5b-16) — le détail d'une **activité** d'une méthode simple : la
  ligne par activité désignée par (`box`, `activity`), ses contributions de même chiffre et de
  même activité (jamais par le taux : deux activités au même taux net ne se mêlent pas), un titre
  qui nomme l'activité (sans numéro de chiffre), une phrase de résumé, une colonne (chiffre
  d'affaires TVA comprise). Une acquisition d'une méthode simple se détaille aussi en une colonne
  (aucune contribution d'impôt par ligne en méthode simple).
-->
<script module lang="ts">
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import { VAT_FORM_TOTAL_BOXES } from './vat-form-labels';
	import { rateEquals } from './vat-form-url';
	import type { VatForm, VatFormActivityLine, VatFormContribution, VatFormRateLine } from './vat-form.types';

	/** Ce que désigne un triple (`box`, `rate`, `activity`) : un chiffre, une ligne par taux ou par activité. */
	export type DetailTarget =
		| { kind: 'figure'; box: number; amount: string }
		| { kind: 'supply' | 'acquisition'; box: number; line: VatFormRateLine }
		| { kind: 'activity'; box: number; line: VatFormActivityLine };

	/**
	 * Le chiffre-bouton désigné par (`box`, `rate`, `activity`), ou `null` : un élément de `figures`
	 * hors des totaux (sans `rate` ni `activity`), une ligne de `suppliesPerRate`/`acquisitions`
	 * (taux comparé par valeur), ou une ligne de `suppliesPerActivity` trouvée par `box` **et**
	 * `activityId` (Story 86-5b). Un `box`/`rate`/`activity` d'adresse qui ne désigne rien se retire.
	 */
	export function detailTarget(
		form: VatForm,
		box: number,
		rate: string | null,
		activity: number | null = null,
	): DetailTarget | null {
		if (rate === null && activity !== null) {
			const a = (form.suppliesPerActivity ?? []).find((l) => l.box === box && l.activityId === activity);
			return a ? { kind: 'activity', box, line: a } : null;
		}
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

	/** Les contributions d'une ligne au chiffre désigné (par activité pour une ligne par activité). */
	export function contributionsTo(
		contributions: readonly VatFormContribution[],
		target: DetailTarget,
	): VatFormContribution[] {
		return contributions.filter((c) => {
			if (c.box !== target.box) return false;
			switch (target.kind) {
				case 'figure':
					return true;
				case 'activity':
					return c.activityId === target.line.activityId;
				default:
					return rateEquals(c.rate, target.line.rate);
			}
		});
	}

	/**
	 * Vrai si le détail se rend en une colonne : un chiffre de `figures`, une activité, ou une
	 * acquisition d'une méthode simple (C-5b-16) ; deux colonnes (base, impôt) sinon.
	 */
	export function detailIsSingle(target: DetailTarget, method: string): boolean {
		return (
			target.kind === 'figure' ||
			target.kind === 'activity' ||
			(target.kind === 'acquisition' && isSimpleVatMethod(method))
		);
	}
</script>

<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { MARKER, splitAroundPlaceholder } from '$lib/shared/utils/split-around-placeholder';
	import VatFormLinesTable, { type ContributionCells } from './VatFormLinesTable.svelte';
	import VatFormCorrections from './VatFormCorrections.svelte';
	import { vatFormActivityLineLabel, vatFormBoxLabelFor, vatFormRateLineLabel } from './vat-form-labels';
	import { sumAmounts } from './vat-form-sum';
	import type { VatFormLine } from './vat-form.types';

	interface Props {
		form: VatForm;
		box: number;
		rate: string | null;
		/** Story 86-5b (AC-8) — l'activité du détail, ou `null`. */
		activity?: number | null;
		onClose: () => void;
	}

	let { form, box, rate, activity = null, onClose }: Props = $props();

	const target = $derived(detailTarget(form, box, rate, activity));
	const single = $derived(target !== null && detailIsSingle(target, form.method));

	const libelle = $derived(
		target === null
			? String(box)
			: target.kind === 'figure'
				? vatFormBoxLabelFor(box, form.method)
				: target.kind === 'activity'
					? vatFormActivityLineLabel(target.line)
					: `${vatFormRateLineLabel(target.kind, target.line.category)} ${libelleTaux(target.line.rate, i18nLocale())}`,
	);

	/** Story 86-5b (AC-8) — la phrase de résumé d'une activité, taux déjà composé (C-5b-24). */
	const resume = $derived.by<string | null>(() => {
		if (target?.kind !== 'activity') return null;
		const l = target.line;
		if (l.rate === null) {
			return i18nMsg(
				'vat-form-detail-activity-summary-no-rate',
				'Taux net manquant — chiffre d’affaires TVA comprise { $base } — impôt non calculé',
				{ base: formatReportAmount(l.base) },
			);
		}
		return i18nMsg(
			'vat-form-detail-activity-summary',
			'Taux net { $rate } — chiffre d’affaires TVA comprise { $base } — impôt { $tax }',
			{
				rate: MARKER,
				base: formatReportAmount(l.base),
				tax: l.tax === null ? '—' : formatReportAmount(l.tax),
			},
		);
	});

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
		return single ? { single: somme(l) } : { base: somme(l, 'base'), tax: somme(l, 'tax') };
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
		single ? { single: totalDe() } : { base: totalDe('base'), tax: totalDe('tax') },
	);
</script>

<section class="mt-6 rounded border p-4" data-testid="vat-form-detail" aria-labelledby="vat-form-detail-heading">
	<div class="mb-2 flex items-start justify-between gap-4">
		<h2 id="vat-form-detail-heading" class="text-lg font-semibold">
			{#if target?.kind === 'activity'}
				{i18nMsg('vat-form-detail-activity-title', 'Détail de l’activité { $number } — { $label }', {
					number: target.line.activityNumber,
					label: target.line.label,
				})}
			{:else}
				{i18nMsg('vat-form-detail-title', 'Détail du chiffre { $box } : { $label }', { box, label: libelle })}
			{/if}
		</h2>
		<button
			type="button"
			class="rounded border px-3 py-1 text-sm"
			data-testid="vat-form-detail-close"
			onclick={onClose}>{i18nMsg('vat-form-detail-close', 'Fermer le détail')}</button
		>
	</div>
	{#if resume}
		{@const morceaux = splitAroundPlaceholder(resume, MARKER)}
		<!-- Revue P2 (L1) : le taux d'un bloc dans la phrase (marqueur, espace ordinaire, C-0-27). -->

		<p class="mb-2 text-sm" data-testid="vat-form-detail-activity-summary"
			>{#if morceaux && target?.kind === 'activity' && target.line.rate !== null}{morceaux.before}<span
					class="whitespace-nowrap"
					data-testid="vat-form-detail-activity-rate">{libelleTaux(target.line.rate, i18nLocale())}</span
				>{morceaux.after}{:else}{resume.replaceAll(MARKER, '')}{/if}</p
		>
	{/if}
	<VatFormCorrections corrections={form.corrections} {box} method={form.method} />
	{#if lignes.length === 0}
		<p class="text-sm text-muted-foreground">
			{i18nMsg('vat-form-detail-empty', 'Aucune ligne ne contribue à ce chiffre.')}
		</p>
	{:else}
		<VatFormLinesTable
			lines={lignes}
			mode={single ? 'single' : 'split'}
			contribution={cellules}
			totals={totaux}
			testId="vat-form-detail-table"
		/>
	{/if}
</section>
