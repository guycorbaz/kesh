<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLElement>, 'class' | 'children'> & {
		title: string;
		description?: string;
		actions?: Snippet;
		[attribut: `data-${string}`]: unknown;
	};

	let { title, description, actions, ...attributs }: Props = $props();
</script>

<div></div>
