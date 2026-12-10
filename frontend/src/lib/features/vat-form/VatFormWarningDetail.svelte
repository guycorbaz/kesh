<!--
  Story 83-3b (AC-9, C-3b-4) — le message détaillé d'un avertissement du formulaire, appelé depuis
  l'entrée de `VatFormWarnings` (83-2b), pour trois codes seulement : les deux de 83-4a
  (`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` : déduit et attendu ; `VAT_FORM_CORRECTION_NEGATIVE` : le
  chiffre et son libellé) et le taux d'une autre période (`VAT_FORM_RATE_OF_OTHER_PERIOD`, décision
  Q-4a-1 : taux attendu à la date et taux trouvé ; la date et la catégorie sont déjà à l'entrée).
  Rien pour un autre code. Les clés sont hors du préfixe `vat-form-warning-`, réservé aux titres
  sans variable (G33 (d)) ; le lien vers l'écriture reste celui de l'entrée.
-->
<script lang="ts">
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { formBoxLabel } from '$lib/features/vat-codes/vat-codes-labels';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { VatFormWarning } from './vat-form.types';

	interface Props {
		warning: VatFormWarning;
	}

	let { warning }: Props = $props();

	function montant(v: string | undefined): string {
		return v === undefined ? '—' : formatReportAmount(v);
	}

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
							label: formBoxLabel(warning.box),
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
			default:
				return null;
		}
	});
</script>

{#if message}<span class="block" data-testid="vat-form-warning-detail">{message}</span>{/if}
