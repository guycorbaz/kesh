<script lang="ts">
	type Props = {
		total: number;
		offset: number;
		limit: number;
		count: string;
		onoffset: (nouvelOffset: number) => void;
		'data-testid'?: string;
	};

	let { total, offset, limit, count, onoffset, ...attributs }: Props = $props();
</script>

<div></div>
