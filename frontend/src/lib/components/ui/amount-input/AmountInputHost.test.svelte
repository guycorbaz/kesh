<script lang="ts">
	import { AmountInput } from './index';

	let { depart = '', ...reste }: Record<string, unknown> & { depart?: string } = $props();
	// svelte-ignore state_referenced_locally
	let value = $state(depart);
</script>

<AmountInput bind:value data-testid="montant" {...reste} />
<output data-testid="valeur">{value}</output>
