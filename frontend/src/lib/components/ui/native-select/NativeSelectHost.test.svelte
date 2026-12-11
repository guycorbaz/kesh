<script lang="ts">
	import { NativeSelect } from './index';

	let {
		valeur = $bindable<number | null>(null),
		...reste
	}: Record<string, unknown> & { valeur?: number | null } = $props();
</script>

<NativeSelect bind:value={valeur} data-testid="liste" {...reste}>
	<option value={null}>— Aucun</option>
	<option value={1}>Un</option>
	<option value={2}>Deux</option>
</NativeSelect>
<output data-testid="valeur">{valeur === null ? 'null' : valeur}</output>
