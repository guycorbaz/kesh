<!--
  Story 82-5b (AC-4, #1605) — les avertissements de TVA des propositions acceptées, dans le compte
  rendu d'une acceptation : un avis par avertissement, au libellé de la table de 81-5a
  (`vatWarningText`, aucun gabarit neuf ; un code inconnu par son code), `line` étant le rang de
  la ligne dans l'écriture écrite, tel quel (déjà 1-based) ; puis le lien vers l'écriture.
  Partagé par la page commune des prestataires et les propositions du rapprochement (DRY).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { vatWarningText } from '$lib/features/journal-entries/vat-entry-warnings';
	import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';

	interface Props {
		warnings: readonly { warning: VatEntryWarning; journalEntryId: number | null }[];
		/** Préfixe des identifiants de test (`<testId>-accept-warnings`, `<testId>-accept-warning`). */
		testId: string;
	}

	let { warnings, testId }: Props = $props();
</script>

{#if warnings.length > 0}
	<ul class="mt-1 list-disc pl-5 text-amber-900" role="status" data-testid="{testId}-accept-warnings">
		{#each warnings as w, i (i)}
			<li data-testid="{testId}-accept-warning">
				<!-- Sans formulaire, aucun rang à traduire : `line` tel quel. -->
				{vatWarningText(w.warning, [])}
				{#if w.journalEntryId !== null}
					<a class="ml-1 text-primary underline" href="/journal-entries/{w.journalEntryId}">
						{i18nMsg('provider-vat-warning-entry-link', 'Voir l’écriture')}
					</a>
				{/if}
			</li>
		{/each}
	</ul>
{/if}
