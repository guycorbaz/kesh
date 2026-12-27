<!--
  Story 85-4b (AC-10) — **le libellé d'un code TVA, en lecture seule** : celui que montre le
  sélecteur (`libelleOption` : « nom, taux (CODE · chiffre) », taux et chiffre à la date de la
  liste reçue), « — » sans code, « #id » pour un code absent de la liste (liste périmée).
  Employé par la colonne *Code* de la fiche d'une facture et la liste des articles ; 85-5
  l'emploie pour la fiche de l'avoir.
-->
<script lang="ts">
	import { i18nLocale } from '$lib/shared/utils/i18n.svelte';
	import { libelleOption } from './vat-code-select';
	import type { VatCodeResponse } from './vat-codes.types';

	interface Props {
		/** L'identifiant du code, `null` sans code. */
		codeId: number | null;
		/** Les codes de la société (avec `atDate` pour le taux à la date). */
		codes: readonly VatCodeResponse[];
		testid?: string;
	}

	let { codeId, codes, testid = undefined }: Props = $props();

	const texte = $derived.by(() => {
		if (codeId === null) return '—';
		const code = codes.find((c) => c.id === codeId);
		return code ? libelleOption(code, i18nLocale()) : `#${codeId}`;
	});
</script>

<span data-testid={testid} title={texte}>{texte}</span>
