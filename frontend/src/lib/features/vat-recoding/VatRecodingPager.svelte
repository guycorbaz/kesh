<!--
  Story 82-3c (AC-7, AC-1 bis) — la pagination, pièce détachée réemployée par 82-4b :
  « Page suivante » (par `nextCursor`), « Page précédente » (pile de curseurs tenue par
  l'onglet : le curseur est opaque), écritures par page 50 / 100 / 200. La sélection est par
  page : changer de page la vide, après confirmation si elle n'est pas vide. Seule
  `nextCursor: null` marque la dernière page (une page peut porter moins que `limit`).
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { TAILLES_DE_PAGE } from './vat-recoding.types';

	interface Props {
		aPrecedente: boolean;
		aSuivante: boolean;
		limit: number;
		/** La sélection de la page n'est pas vide : un changement de page se confirme. */
		selectionNonVide: boolean;
		disabled?: boolean;
		onPrecedente: () => void;
		onSuivante: () => void;
		onLimit: (n: number) => void;
		/**
		 * Préfixe des `id` et `data-testid` (Story 82-4b) : les onglets restent tous montés, deux
		 * paginations ne doivent pas porter les mêmes identifiants. Défaut : celui de 82-3c.
		 */
		prefixe?: string;
	}

	let {
		aPrecedente,
		aSuivante,
		limit,
		selectionNonVide,
		disabled = false,
		onPrecedente,
		onSuivante,
		onLimit,
		prefixe = 'vat-recoding',
	}: Props = $props();

	/** Le changement en attente de confirmation, ou `null`. */
	let enAttente = $state<(() => void) | null>(null);

	function demander(action: () => void) {
		if (selectionNonVide) enAttente = action;
		else action();
	}
</script>

<nav class="flex flex-wrap items-center gap-3 text-sm" data-testid="{prefixe}-pager">
	<Button variant="outline" size="sm" disabled={disabled || !aPrecedente} onclick={() => demander(onPrecedente)} data-testid="{prefixe}-prev">
		{i18nMsg('vat-recoding-prev', 'Page précédente')}
	</Button>
	<Button variant="outline" size="sm" disabled={disabled || !aSuivante} onclick={() => demander(onSuivante)} data-testid="{prefixe}-next">
		{i18nMsg('vat-recoding-next', 'Page suivante')}
	</Button>
	<label class="flex items-center gap-2" for="{prefixe}-limit">
		{i18nMsg('vat-recoding-page-size', 'Écritures par page')}
		<select
			id="{prefixe}-limit"
			class="h-8 rounded-md border border-input bg-background px-2"
			value={String(limit)}
			{disabled}
			onchange={(e) => {
				const n = Number((e.currentTarget as HTMLSelectElement).value);
				const avant = limit;
				(e.currentTarget as HTMLSelectElement).value = String(avant);
				demander(() => onLimit(n));
			}}
			data-testid="{prefixe}-limit"
		>
			{#each TAILLES_DE_PAGE as n (n)}
				<option value={String(n)}>{n}</option>
			{/each}
		</select>
	</label>
</nav>

{#if enAttente}
	<div class="mt-2 flex flex-wrap items-center gap-2 rounded-md border border-warning p-2 text-sm" role="alert" data-testid="{prefixe}-page-confirm">
		<span>{i18nMsg('vat-recoding-page-confirm', 'La sélection de cette page sera perdue. Changer de page ?')}</span>
		<Button
			size="sm"
			onclick={() => {
				const a = enAttente;
				enAttente = null;
				a?.();
			}}
			data-testid="{prefixe}-page-confirm-yes"
		>
			{i18nMsg('vat-recoding-page-confirm-yes', 'Changer de page')}
		</Button>
		<Button size="sm" variant="outline" onclick={() => (enAttente = null)} data-testid="{prefixe}-page-confirm-no">
			{i18nMsg('vat-recoding-page-confirm-no', 'Rester')}
		</Button>
	</div>
{/if}
