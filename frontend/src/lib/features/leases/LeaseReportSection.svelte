<!--
  Une rubrique du compte rendu des loyers du mois (Story 80-5c, AC-10) : le nom mène où l'on corrige,
  les autres factures en cause suivent la phrase. Rien ne s'affiche sans contenu.
-->
<script lang="ts">
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import type { LigneDeCompteRendu } from './lease-month-report';

	interface Props {
		title: string;
		lines: readonly LigneDeCompteRendu[];
		/** Seules les factures refusées sont des erreurs. */
		error?: boolean;
		'data-testid'?: string;
	}
	let { title, lines, error = false, 'data-testid': testid }: Props = $props();
</script>

{#if lines.length > 0}
	<div class="mt-3" data-testid={testid}>
		<h3 class={['font-medium', error && 'text-error']}>{title}</h3>
		<ul class="mt-1 list-disc space-y-1 pl-5">
			{#each lines as l, i (i)}
				<li>
					<a href={l.href} class={LINK_CLASS}>{l.nom}</a> — {l.texte}
					{#each l.autres as a, j (a.id)}{j > 0 ? ', ' : ' '}<a href="/invoices/{a.id}" class={LINK_CLASS}
							>{a.label}</a
						>{/each}
				</li>
			{/each}
		</ul>
	</div>
{/if}
