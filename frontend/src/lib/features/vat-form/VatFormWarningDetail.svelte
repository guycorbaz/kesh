<!--
  Story 83-3b (AC-9, C-3b-4) — le message détaillé d'un avertissement du formulaire, appelé depuis
  l'entrée de `VatFormWarnings` (83-2b), pour trois codes seulement : les deux de 83-4a
  (`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` : déduit et attendu ; `VAT_FORM_CORRECTION_NEGATIVE` : le
  chiffre et son libellé) et le taux d'une autre période (`VAT_FORM_RATE_OF_OTHER_PERIOD`, décision
  Q-4a-1 : taux attendu à la date et taux trouvé ; la date et la catégorie sont déjà à l'entrée).
  Rien pour un autre code. Les clés sont hors du préfixe `vat-form-warning-`, réservé aux titres
  sans variable (G33 (d)) ; le lien vers l'écriture reste celui de l'entrée.

  Story 86-5b (AC-9 (a)) — trois cas de plus, ceux de la TDFN (`VAT_NET_RATE_MISSING`,
  `VAT_NET_RATE_METHOD_MISMATCH`, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`) ; l'activité se lit **par
  `activityId` dans `activities`** (les lignes par activité du formulaire), jamais sur
  l'avertissement ; un champ absent rend la variante sans lui. Et, en méthode simple, le 415 du
  message de `VAT_FORM_CORRECTION_NEGATIVE` se nomme par `vatFormBoxLabelFor` (libellé de
  l'art. 38, jamais « impôt préalable », C-5a-29) ; en effective, le message est inchangé.
-->
<script lang="ts">
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { formBoxLabel } from '$lib/features/vat-codes/vat-codes-labels';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isSimpleVatMethod, vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { vatFormActivityLineLabel, vatFormBoxLabelFor } from './vat-form-labels';
	import { lineNotServedText } from './line-not-served';
	import type { VatFormActivityLine, VatFormWarning } from './vat-form.types';

	interface Props {
		warning: VatFormWarning;
		/** Story 86-5b — les lignes par activité du formulaire. */
		activities?: VatFormActivityLine[];
		/** Story 86-5b — la méthode de la période. */
		method?: string;
	}

	let { warning, activities = [], method = 'effective' }: Props = $props();

	function montant(v: string | undefined): string {
		return v === undefined ? '—' : formatReportAmount(v);
	}

	/** L'activité de l'avertissement, nommée, ou `null` si elle n'est pas à `activities`. */
	const activite = $derived.by<string | null>(() => {
		if (warning.activityId === undefined) return null;
		const a = activities.find((x) => x.activityId === warning.activityId);
		return a ? vatFormActivityLineLabel(a) : null;
	});

	const message = $derived.by<string | null>(() => {
		switch (warning.code) {
			case 'VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT':
				return i18nMsg(
					'vat-form-non-deductible-not-split-detail',
					'L’impôt préalable déduit ({ $found }) dépasse la part déductible attendue ({ $expected }) : la part non déductible n’a peut-être pas été portée à la charge.',
					{ found: montant(warning.found), expected: montant(warning.expected) },
				);
			case 'VAT_FORM_CORRECTION_NEGATIVE':
				return warning.box === undefined
					? null
					: i18nMsg('vat-form-corrections-negative-detail', 'Le chiffre { $box } ({ $label }) est négatif pour la période.', {
							box: warning.box,
							label: isSimpleVatMethod(method) ? vatFormBoxLabelFor(warning.box, method) : formBoxLabel(warning.box),
						});
			case 'VAT_FORM_RATE_OF_OTHER_PERIOD':
				// Aucun taux attendu à la date (le serveur n'en rend pas) : variante sans taux attendu.
				if (warning.expected === undefined) {
					return i18nMsg(
						'vat-form-rate-of-other-period-detail-no-expected',
						'Taux attendu à la date de l’écriture : aucun ; taux trouvé : { $found } %.',
						{ found: montant(warning.found) },
					);
				}
				return i18nMsg(
					'vat-form-rate-of-other-period-detail',
					'Taux attendu à la date de l’écriture : { $expected } % ; taux trouvé : { $found } %.',
					{ expected: montant(warning.expected), found: montant(warning.found) },
				);
			case 'VAT_NET_RATE_MISSING': {
				const annee = warning.date?.slice(0, 4);
				if (activite === null || annee === undefined) {
					return i18nMsg(
						'vat-form-net-rate-missing-detail-no-activity',
						'Aucun taux net pour une activité de l’année : les lignes de cette activité ne peuvent pas être calculées.',
					);
				}
				return i18nMsg(
					'vat-form-net-rate-missing-detail',
					'Aucun taux net pour { $activity } en { $year } : les lignes de cette activité ne peuvent pas être calculées.',
					{ activity: activite, year: annee },
				);
			}
			case 'VAT_NET_RATE_METHOD_MISMATCH': {
				const found = warning.found === undefined ? '—' : vatMethodLabel(warning.found);
				const expected = warning.expected === undefined ? '—' : vatMethodLabel(warning.expected);
				if (activite === null) {
					return i18nMsg(
						'vat-form-net-rate-method-mismatch-detail-no-activity',
						'Le taux d’une activité est un taux « { $found } », l’année est en « { $expected } ».',
						{ found, expected },
					);
				}
				return i18nMsg(
					'vat-form-net-rate-method-mismatch-detail',
					'Le taux de { $activity } est un taux « { $found } », l’année est en « { $expected } ».',
					{ activity: activite, found, expected },
				);
			}
			case 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD':
				// Story 86-9 (temps 2, C-9-19) : un message par raison servie par le serveur, le seul geste juste
				// (jamais « retirer le code » d'une vente ni d'une correction) ; `lineNotServedText`, seule source.
				return lineNotServedText({ ...warning, expected: warning.expected ?? method }, warning.expected === undefined ? vatMethodLabel(method) : vatMethodLabel(warning.expected));
			default:
				return null;
		}
	});
</script>

{#if message}<span class="block" data-testid="vat-form-warning-detail">{message}</span>{/if}
