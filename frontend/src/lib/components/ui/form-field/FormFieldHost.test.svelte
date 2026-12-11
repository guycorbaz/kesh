<script lang="ts">
	import { FormField } from './index';
	import { Input } from '../input';

	let {
		label = 'Code',
		testid = 'champ',
		...reste
	}: Record<string, unknown> & { label?: string; testid?: string } = $props();
</script>

<FormField {label} {...reste}>
	{#snippet children(control)}
		<Input data-testid={testid} {...control} />
	{/snippet}
</FormField>
