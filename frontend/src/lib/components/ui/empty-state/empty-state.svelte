<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLDivElement>, 'class' | 'children'> & {
		children?: Snippet;
		[attribut: `data-${string}`]: unknown;
	};

	let { children, ...attributs }: Props = $props();
</script>

<div></div>
