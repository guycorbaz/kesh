<script lang="ts">
	let { href, label, children, ...reste } = $props();
</script>

<span {...reste}>{@render children?.()}</span>
