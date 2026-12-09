<script lang="ts">
	let { children, direction, onsort, align, ...reste } = $props();
</script>

<th {...reste}>{@render children?.()}</th>
