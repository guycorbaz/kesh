<!--
  Story 85-4b (AC-8, C-4b-5) — **le bandeau des avertissements** d'une écriture de document : une
  phrase par avertissement (`texteDAvertissement`, la table de `invoice-warnings.ts`), sous
  l'en-tête de la fiche. Non bloquants : l'écriture a eu lieu. Ils viennent du mécanisme
  `invoice-warnings.svelte.ts` (retenus par le geste, pris par la fiche) et disparaissent quand on
  quitte la page. Rien n'est rendu sans avertissement.

  Story 86-4b (AC-4, règle VO7) — chaque avertissement est rendu **par morceaux**
  (`segmentsDAvertissement`) : le taux net manquant d'une activité donne à l'Administrateur le chemin
  *Paramètres → TVA → Activités*, ses trois noms liés, et « demandez à l'administrateur… » aux autres
  rôles (le rôle est lu ici, `peutAllerAuxActivites`, comme `VatAcceptWarnings.svelte`) ; l'activité
  est nommée par le magasin de 86-2 s'il est chargé, sinon « l'activité de ce code » (aucun
  chargement ici).
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import { peutAllerAuxActivites } from '$lib/features/journal-entries/vat-entry-warnings';
	import { segmentsDAvertissement, type DocumentWarning } from './invoice-warnings';

	interface Props {
		warnings: readonly DocumentWarning[];
		/** Les codes, pour nommer un code proposé. */
		codes?: readonly VatCodeResponse[];
		/** Le pays du client, s'il est connu. */
		country?: string | null;
		/** Story 85-7b (revue P1 M6) : la pièce, pour dire un avertissement de groupe par son groupe. */
		piece?: 'supplier-invoice';
		/** Story 85-7b (revue P2 L3) : numéro de groupe → libellé du code qu'il porte. */
		groupes?: Readonly<Record<number, string>>;
	}

	let { warnings, codes = [], country = null, piece = undefined, groupes = undefined }: Props = $props();

	const versLesActivites = $derived(peutAllerAuxActivites(authState.currentUser?.role));
	const contexte = $derived({
		locale: i18nLocale(),
		codes,
		country,
		piece,
		groupes,
		peutAllerAuxActivites: versLesActivites,
		parId: (id: number) => ActivitesDeLaSociete.parId(id),
	});
</script>

{#if warnings.length > 0}
	<div
		class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm text-warning"
		role="status"
		data-testid="invoice-warnings"
	>
		<p class="font-medium">{i18nMsg('invoices-warnings-title', 'À vérifier')}</p>
		<ul class="mt-1 list-disc pl-5">
			{#each warnings as w, i (i)}
				<li data-testid="invoice-warning-{w.code}">
					{#each segmentsDAvertissement(w, contexte) as segment, j (j)}{#if segment.href}<a
								href={segment.href}
								class="underline"
								data-testid="invoice-warning-path-link">{segment.texte}</a
							>{:else}{segment.texte}{/if}{/each}{#if w.code === 'VAT_STATUS_TO_CONFIRM' && !versLesActivites}<!-- Story 87-8 : la phrase de la
					  fenêtre de validation, pour qui n'a pas accès aux réglages TVA. -->{' '}<span
							data-testid="invoice-warning-vat-ask-admin"
							>{i18nMsg(
								'invoices-vat-status-ask-admin',
								"Vous n'avez pas accès à ces réglages : demandez à votre administrateur.",
							)}</span
						>{/if}
				</li>
			{/each}
		</ul>
	</div>
{/if}
