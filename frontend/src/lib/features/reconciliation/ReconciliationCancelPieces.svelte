<!--
  Story 87-6c (AC-4, C-6c-6) — les pièces d'un règlement groupé défait, listées **sous**
  l'avertissement du différé remis (`InvoiceWarnings`), au même endroit des deux écrans du
  dé-rapprochement : le total du groupe ne se répartit pas par pièce, la liste dit lesquelles il
  couvre. Chaque pièce, par son numéro (« #id » sans numéro), mène à sa fiche. Rien sans pièce.
-->
<script lang="ts">
	import type { GroupedPieceRef } from './reconciliation.types';

	let { pieces }: { pieces: readonly GroupedPieceRef[] } = $props();

	function lien(p: GroupedPieceRef): string {
		return p.kind === 'supplier_invoice' ? `/supplier-invoices/${p.id}` : `/invoices/${p.id}`;
	}

	function libelle(p: GroupedPieceRef): string {
		return p.number !== null && p.number.trim() !== '' ? p.number : `#${p.id}`;
	}
</script>

{#if pieces.length > 0}
	<ul class="mt-1 list-disc pl-5 text-sm" data-testid="reconciliation-cancel-warning-pieces">
		{#each pieces as p (`${p.kind}-${p.id}`)}
			<li>
				<a href={lien(p)} class="text-primary underline" data-testid="reconciliation-cancel-warning-piece">
					{libelle(p)}
				</a>
			</li>
		{/each}
	</ul>
{/if}
