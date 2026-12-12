<script lang="ts">
	import { DateInput } from './index';

	/**
	 * Hôte de test (Story 98-6) : lie `value` et `invalide`, les montre dans deux `<output>`, rend `commit()`
	 * et une écriture externe de `value`, et enveloppe le champ d'un `<form>` pour l'envoi par Entrée.
	 */
	let {
		value = $bindable(''),
		invalide = $bindable(false),
		onchange,
		onblurLu,
		onsubmitVu,
		...reste
	}: Record<string, unknown> & {
		value?: string;
		invalide?: boolean;
		onchange?: (iso: string) => void;
		/** Appelé à l'`onblur` de la page : reçoit la `value` que l'hôte voit à cet instant. */
		onblurLu?: (valeur: string) => void;
		onsubmitVu?: () => void;
	} = $props();

	let champ: { commit: () => void } | undefined = $state();
	export function commit() {
		champ?.commit();
	}
	export function ecrire(v: string) {
		value = v;
	}
</script>

<form
	onsubmit={(e) => {
		e.preventDefault();
		onsubmitVu?.();
	}}
>
	<DateInput
		bind:this={champ}
		data-testid="champ"
		bind:value
		bind:invalide
		{onchange}
		onblur={() => onblurLu?.(value)}
		{...reste}
	/>
</form>
<output data-testid="valeur">{value}</output>
<output data-testid="invalide">{String(invalide)}</output>
