<!--
  Story 85-4b (AC-8, C-4b-5) — **le bandeau des avertissements** d'une écriture de document : une
  phrase par avertissement (`texteDAvertissement`, la table de `invoice-warnings.ts`), sous
  l'en-tête de la fiche. Non bloquants : l'écriture a eu lieu. Ils viennent du mécanisme
  `invoice-warnings.svelte.ts` (retenus par le geste, pris par la fiche) et disparaissent quand on
  quitte la page. Rien n'est rendu sans avertissement.
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { texteDAvertissement, type DocumentWarning } from './invoice-warnings';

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
					{texteDAvertissement(w, { locale: i18nLocale(), codes, country, piece, groupes })}
				</li>
			{/each}
		</ul>
	</div>
{/if}
