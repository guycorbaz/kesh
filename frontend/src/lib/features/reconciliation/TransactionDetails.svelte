<!--
  Story 116-5 (#223, AC-10) — la communication d'un virement, sur la ligne de sa transaction :
  texte brut du relevé, échappé par Svelte, coupé à deux lignes. Rien si elle est vide.

  Un texte qui tient en deux lignes est un simple texte ; seul un texte coupé devient un bouton,
  qui le déplie et le replie (souris, Entrée ou Espace) : pas d'arrêt de tabulation sans effet.
  La coupe est visuelle : le texte entier reste au nom accessible, replié ou non.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	let { text }: { text: string } = $props();

	let clampEl = $state<HTMLElement>();
	let overflows = $state(false);
	let expanded = $state(false);

	const label = $derived(
		i18nMsg('reconciliation-transaction-details', 'Communication : { $text }', { text }),
	);

	$effect(() => {
		// Déplié, le texte n'est plus coupé : la dernière mesure repliée reste la bonne.
		void label;
		const el = clampEl;
		if (!el || expanded) return;
		const measure = () => {
			overflows = el.scrollHeight > el.clientHeight;
		};
		measure();
		if (typeof ResizeObserver === 'undefined') return;
		const observer = new ResizeObserver(measure);
		observer.observe(el);
		return () => observer.disconnect();
	});
</script>

{#snippet body()}
	<span bind:this={clampEl} class="{expanded ? 'block' : 'line-clamp-2'} break-words">{label}</span>
{/snippet}

{#if text.trim() !== ''}
	{#if overflows}
		<button
			type="button"
			class="block w-full cursor-pointer text-left text-xs text-text-muted underline decoration-dotted"
			aria-expanded={expanded}
			onclick={() => (expanded = !expanded)}
			data-testid="transaction-details"
		>
			{@render body()}
		</button>
	{:else}
		<span class="block text-xs text-text-muted" data-testid="transaction-details">
			{@render body()}
		</span>
	{/if}
{/if}
