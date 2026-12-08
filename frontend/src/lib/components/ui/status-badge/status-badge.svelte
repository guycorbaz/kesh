<script lang="ts">
	import type { StatusTone } from './tones';
	let { label }: { tone: StatusTone; label: string; [cle: string]: unknown } = $props();
</script>

<span>{label}</span>
