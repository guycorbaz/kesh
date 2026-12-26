<!--
  Story 82-5b (AC-4, #1605) — les avertissements de TVA des propositions acceptées, dans le compte
  rendu d'une acceptation : un avis par avertissement, au libellé de la table de 81-5a
  (`vat-entry-warnings.ts`, aucun gabarit neuf ; un code inconnu par son code), `line` étant le
  rang de la ligne dans l'écriture écrite, tel quel (déjà 1-based) ; puis le lien vers l'écriture.
  Partagé par la page commune des prestataires et les propositions du rapprochement (DRY).

  Story 86-3 (AC-14, règle VO7 ; correctif de la revue d'intégration, MEDIUM-1) — le quatrième
  site d'affichage des avertissements de saisie : le taux net manquant donne à l'Administrateur
  le chemin *Paramètres → TVA → Activités*, ses trois noms liés (`vatWarningSegments`, comme la
  liste de l'assistant), et « demandez à l'administrateur… » aux autres rôles ; l'activité est
  résolue par le magasin de 86-2 s'il est chargé, sinon « l'activité de ce code ».
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import {
		peutAllerAuxActivites,
		vatWarningSegments
	} from '$lib/features/journal-entries/vat-entry-warnings';
	import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';

	interface Props {
		warnings: readonly { warning: VatEntryWarning; journalEntryId: number | null }[];
		/** Préfixe des identifiants de test (`<testId>-accept-warnings`, `<testId>-accept-warning`). */
		testId: string;
	}

	let { warnings, testId }: Props = $props();

	const versLesActivites = $derived(peutAllerAuxActivites(authState.currentUser?.role));
</script>

{#if warnings.length > 0}
	<ul class="mt-1 list-disc pl-5 text-warning" role="status" data-testid="{testId}-accept-warnings">
		{#each warnings as w, i (i)}
			<li data-testid="{testId}-accept-warning">
				<!-- Sans formulaire, aucun rang à traduire : `line` tel quel. -->
				{#each vatWarningSegments(w.warning, [], (id) => ActivitesDeLaSociete.parId(id), versLesActivites) as segment, j (j)}{#if segment.href}<a
							href={segment.href}
							class="underline"
							data-testid="{testId}-accept-warning-path-link">{segment.texte}</a
						>{:else}{segment.texte}{/if}{/each}
				{#if w.journalEntryId !== null}
					<a class="ml-1 text-primary underline" href="/journal-entries/{w.journalEntryId}">
						{i18nMsg('provider-vat-warning-entry-link', 'Voir l’écriture')}
					</a>
				{/if}
			</li>
		{/each}
	</ul>
{/if}
