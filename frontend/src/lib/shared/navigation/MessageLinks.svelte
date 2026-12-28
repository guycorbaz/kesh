<!--
  Un message traduit dont certains mots sont des liens (Story 80-5c). `text` porte un marqueur
  (`linkMarker`) à la place de chaque lien ; voir `$lib/shared/utils/message-links`.
-->
<script lang="ts">
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { messageSegments, type MessageLink } from '$lib/shared/utils/message-links';

	interface Props {
		text: string;
		links: readonly MessageLink[];
		/** Classe des liens, quand la couleur des liens ne va pas au fond (une pastille). */
		linkClass?: string;
	}
	let { text, links, linkClass = LINK_CLASS }: Props = $props();
</script>

{#each messageSegments(text, links) as s, i (i)}{#if 'link' in s}<a
			href={s.link.href}
			class={linkClass}
			data-testid={s.link.testid}>{s.link.label}</a
		>{:else}{s.text}{/if}{/each}
