<!--
  Story 84-4b (AC-8, C-4b-3, C-4b-4, C-4b-12) — l'écart d'un rectificatif avec la version qu'il
  remplace, **tel que le serveur le sert** (`delta` de `GET /vat-returns/{id}`, 84-4a AC-11) : aucune
  soustraction ici. Une ligne par chiffre dans l'ordre servi (écart signé, ligne non nulle mise en
  évidence), puis les lignes par taux qui ont changé, puis les totaux (libellés par les chiffres de
  83-2b). Aucun écart → la phrase « Aucun écart » et le tableau replié. Aucun montant confirmé.

  Story 86-5b (AC-14) — en méthode simple, les lignes **par activité** qui ont changé, après les
  lignes par taux (même filtre, `lignesChangees`), sous leur gabarit propre
  (`vat-returns-delta-activity`, sans chiffre ni catégorie, taux déjà composé, « taux net manquant »
  s'il manque) ; un impôt `null` s'écrit « — », jamais « 0 ». La phrase « Aucun écart » tient compte
  des activités. Le 415 et le 479 suivent la méthode de l'instantané (`vatFormBoxLabelFor`).
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import {
		VAT_FORM_BOX_CREDIT,
		VAT_FORM_BOX_INPUT_TAX,
		VAT_FORM_BOX_PAYABLE,
		VAT_FORM_BOX_TAX_DUE,
		vatFormActivityLineLabel,
		vatFormBoxLabelFor,
		vatFormNetRateText,
		vatFormRateLineLabel,
	} from '$lib/features/vat-form/vat-form-labels';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import { formatSignedAmount, isNonZeroDelta } from './vat-returns-correction';
	import type { VatReturnDelta, VatReturnDeltaTotal } from './vat-returns.types';

	interface Props {
		delta: VatReturnDelta;
		/** Story 86-5b — la méthode de l'instantané (libellés du 415 et du 479). */
		method?: string;
	}

	let { delta, method = 'effective' }: Props = $props();

	/** Story 86-5b (AC-14) — les lignes dont la base ou l'impôt change (un impôt `null` vaut zéro). */
	function lignesChangees<T extends { deltaBase: string; deltaTax: string | null }>(l: readonly T[]): T[] {
		return l.filter((r) => isNonZeroDelta(r.deltaBase) || (r.deltaTax !== null && isNonZeroDelta(r.deltaTax)));
	}
	const supplies = $derived(lignesChangees(delta.suppliesPerRate));
	const activites = $derived(lignesChangees(delta.suppliesPerActivity ?? []));
	const acquisitions = $derived(lignesChangees(delta.acquisitions));

	function vatFormBoxLabel(b: number): string {
		return vatFormBoxLabelFor(b, method);
	}

	/** Un impôt de l'activité, ou « — » s'il manque. */
	function impot(v: string | null, signe = false): string {
		if (v === null) return '—';
		return signe ? formatSignedAmount(v) : formatReportAmount(v);
	}

	/** Le chiffre d'un montant à payer : 510 (avoir) s'il est négatif et non nul, 500 sinon. */
	function chiffreAPayer(montant: string): number {
		const m = montant.trim();
		return m.startsWith('-') && isNonZeroDelta(m) ? VAT_FORM_BOX_CREDIT : VAT_FORM_BOX_PAYABLE;
	}

	/**
	 * Le libellé du montant à payer (revue de code P1, L4) : celui du rectificatif ; si le signe a
	 * changé depuis la version déposée (à payer devenu avoir, ou l'inverse), les deux libellés.
	 */
	function libelleAPayer(t: VatReturnDeltaTotal): string {
		const avant = chiffreAPayer(t.previous);
		const apres = chiffreAPayer(t.current);
		if (avant === apres) return vatFormBoxLabel(apres);
		return i18nMsg('vat-returns-delta-sign-change', '{ $previous } → { $current }', {
			previous: vatFormBoxLabel(avant),
			current: vatFormBoxLabel(apres),
		});
	}

	const totaux = $derived<{ key: string; label: string; total: VatReturnDeltaTotal }[]>([
		{ key: 'taxDue', label: vatFormBoxLabel(VAT_FORM_BOX_TAX_DUE), total: delta.totals.taxDue },
		{ key: 'inputTax', label: vatFormBoxLabel(VAT_FORM_BOX_INPUT_TAX), total: delta.totals.inputTax },
		{ key: 'payable', label: libelleAPayer(delta.totals.payable), total: delta.totals.payable },
		{
			key: 'payableRounded',
			label: i18nMsg('vat-returns-delta-rounded', '{ $label } (arrondi)', { label: libelleAPayer(delta.totals.payableRounded) }),
			total: delta.totals.payableRounded,
		},
	]);

	const aucunEcart = $derived(
		delta.figures.every((f) => !isNonZeroDelta(f.delta)) &&
			supplies.length === 0 &&
			activites.length === 0 &&
			acquisitions.length === 0 &&
			Object.values(delta.totals).every((t) => !isNonZeroDelta(t.delta)),
	);
</script>

<div class="space-y-2" data-testid="vat-return-delta">
	<h4 class="font-medium">{i18nMsg('vat-returns-delta-title', 'Écart avec la version déposée')}</h4>
	{#if aucunEcart}
		<p class="text-sm" data-testid="vat-return-delta-none">
			{i18nMsg('vat-returns-delta-none', 'Aucun écart avec la version déposée : le rectificatif ne change aucun chiffre.')}
		</p>
	{/if}
	<details open={!aucunEcart} class="rounded border p-2" data-testid="vat-return-delta-details">
		<summary class="cursor-pointer text-sm">{i18nMsg('vat-returns-delta-table', 'Écart chiffre par chiffre')}</summary>
		<table class="mt-2 w-full text-sm">
			<thead>
				<tr class="text-left">
					<th scope="col">{i18nMsg('vat-returns-delta-col-box', 'Chiffre')}</th>
					<th scope="col" class="text-right"
						>{i18nMsg('vat-returns-delta-col-previous', 'Déposé (v{ $previous })', { previous: delta.previousRevision })}</th
					>
					<th scope="col" class="text-right"
						>{i18nMsg('vat-returns-delta-col-current', 'Rectificatif (v{ $revision })', { revision: delta.revision })}</th
					>
					<th scope="col" class="text-right">{i18nMsg('vat-returns-delta-col-delta', 'Écart')}</th>
				</tr>
			</thead>
			<tbody>
				{#each delta.figures as f (f.box)}
					{@const nonNul = isNonZeroDelta(f.delta)}
					<tr
						class={nonNul ? 'bg-warning-soft font-medium' : ''}
						data-testid="vat-return-delta-row"
						data-box={f.box}
						data-delta={nonNul ? 'nonzero' : 'zero'}
					>
						<td>{f.box} {vatFormBoxLabel(f.box)}</td>
						<td class="text-right tabular-nums">{formatReportAmount(f.previous)}</td>
						<td class="text-right tabular-nums">{formatReportAmount(f.current)}</td>
						<td class="text-right tabular-nums" data-testid="vat-return-delta-amount">{formatSignedAmount(f.delta)}</td>
					</tr>
				{/each}
				{#each [...supplies.map((r) => ({ r, kind: 'supply' as const })), ...acquisitions.map((r) => ({ r, kind: 'acquisition' as const }))] as { r, kind }, i (`${kind}-${r.box}-${r.category}-${r.rate}-${i}`)}
					<tr class="bg-warning-soft" data-testid="vat-return-delta-rate" data-box={r.box}>
						<td>
							{i18nMsg('vat-returns-delta-rate', '{ $box } { $label } { $rate } % : base { $base }, impôt', {
								box: r.box,
								label: vatFormRateLineLabel(kind, r.category),
								rate: formatSwissRate(r.rate, i18nLocale()),
								base: formatSignedAmount(r.deltaBase),
							})}
						</td>
						<td class="text-right tabular-nums">{formatReportAmount(r.previousTax)}</td>
						<td class="text-right tabular-nums">{formatReportAmount(r.currentTax)}</td>
						<td class="text-right tabular-nums">{formatSignedAmount(r.deltaTax)}</td>
					</tr>
				{/each}
				{#each activites as a, i (`activity-${a.activityId}-${a.rate}-${i}`)}
					<tr class="bg-warning-soft" data-testid="vat-return-delta-activity" data-activity={a.activityId}>
						<td>
							{i18nMsg('vat-returns-delta-activity', '{ $activity } { $rate } : base { $base }, impôt', {
								activity: vatFormActivityLineLabel(a),
								rate: vatFormNetRateText(a.rate),
								base: formatSignedAmount(a.deltaBase),
							})}
						</td>
						<td class="text-right tabular-nums">{impot(a.previousTax)}</td>
						<td class="text-right tabular-nums">{impot(a.currentTax)}</td>
						<td class="text-right tabular-nums">{impot(a.deltaTax, true)}</td>
					</tr>
				{/each}
				{#each totaux as t (t.key)}
					{@const nonNul = isNonZeroDelta(t.total.delta)}
					<tr
						class="border-t {nonNul ? 'bg-warning-soft font-medium' : ''}"
						data-testid="vat-return-delta-total"
						data-total={t.key}
						data-delta={nonNul ? 'nonzero' : 'zero'}
					>
						<td>{t.label}</td>
						<td class="text-right tabular-nums">{formatReportAmount(t.total.previous)}</td>
						<td class="text-right tabular-nums">{formatReportAmount(t.total.current)}</td>
						<td class="text-right tabular-nums">{formatSignedAmount(t.total.delta)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</details>
	<p class="text-sm text-muted-foreground" data-testid="vat-return-delta-not-booked">
		<!-- Story 86-5b (revues P5 et P6, M1) : en méthode simple, Kesh ne comptabilise pas le décompte
		     (`VAT_SETTLEMENT_METHOD_NOT_SERVED`) ; l'écart se passe comme l'écriture du décompte, dont la
		     phrase n'est écrite qu'au panneau de comptabilisation, affiché sur le même écran (revue P7, L1). -->
		{isSimpleVatMethod(method)
			? i18nMsg(
					'vat-returns-delta-not-booked-simple',
					'L’écart n’est pas comptabilisé par Kesh, qui ne comptabilise pas encore un décompte dans cette méthode ; il se passe comme l’écriture du décompte, en sens inverse si l’impôt baisse.',
				)
			: i18nMsg(
					'vat-returns-delta-not-booked',
					'L’écart n’est pas comptabilisé par Kesh : l’écriture de décompte viendra avec la comptabilisation du décompte.',
				)}
	</p>
</div>
