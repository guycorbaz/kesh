<script lang="ts">
	import { EmptyState } from './index';

	let { texte, ...reste }: Record<string, unknown> & { texte: string } = $props();
</script>

<EmptyState {...reste}>{texte}</EmptyState>
