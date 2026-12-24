<!-- Story 53-1a — remplaçant de test de `VatAssistant` (82-1b) : un bouton qui rend un résultat fixe.
     Story 81-5a (revue de code P1, M-1) : un test peut poser d'autres lignes dans
     `globalThis.__vatAssistantStubLines` (l'insertion de l'assistant sur ses propres comptes).
     Story 82-1b (AC-9) : le résultat porte le journal (« Achats » par défaut ; second bouton
     `stub-vat-apply-sale` : « Ventes ») et le rappel `settled`, posé par un test dans
     `globalThis.__vatAssistantStubSettled`. -->
<script lang="ts">
	type Resultat = {
		lines: unknown[];
		description: string;
		journal: 'Achats' | 'Ventes';
		settled?: (applied: boolean) => void;
	};
	let { onApply }: { onApply: (r: Resultat) => void } = $props();

	const PAR_DEFAUT = [
		{ accountId: 1, debit: '50.00', credit: '', projectId: null },
		{ accountId: 2, debit: '', credit: '50.00', projectId: null }
	];

	function appliquer(journal: 'Achats' | 'Ventes') {
		const g = globalThis as {
			__vatAssistantStubLines?: unknown[];
			__vatAssistantStubSettled?: (applied: boolean) => void;
		};
		onApply({
			lines: g.__vatAssistantStubLines ?? PAR_DEFAUT,
			description: 'Assistant',
			journal,
			settled: g.__vatAssistantStubSettled
		});
	}
</script>

<button type="button" data-testid="stub-vat-apply" onclick={() => appliquer('Achats')}>apply</button>
<button type="button" data-testid="stub-vat-apply-sale" onclick={() => appliquer('Ventes')}>apply-sale</button>
