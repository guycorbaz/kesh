<script lang="ts">
	import type { Snippet } from 'svelte';
	let { children }: { children: Snippet<[Record<string, string>]> } = $props();
</script>

{@render children({})}
