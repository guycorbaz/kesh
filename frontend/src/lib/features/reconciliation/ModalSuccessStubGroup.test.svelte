<!--
  Story 43-3 (#823) — enveloppe de `ModalSuccessStub` qui la marque `data-modal="group"` :
  `ReconciliationProposals.test.ts` remplace ainsi `GroupSettlementModal`, testée à part
  (`GroupSettlementModal.test.ts`).

  Sous `{#if open}`, deux boutons rejouent l'ordre réel des appels de la modale :
  `stub-group-success-then-close` (`onSuccess(); onOpenChange(false);`, le succès) et
  `stub-group-close-then-stale` (`onOpenChange(false); onStale();`, `closeStale`).
-->
<script lang="ts">
	import ModalSuccessStub from './ModalSuccessStub.test.svelte';

	type Props = {
		open: boolean;
		onSuccess: () => void;
		onOpenChange?: (v: boolean) => void;
		onStale?: () => void;
		bankLedgerAccountId?: number | null;
	};
	let { open, onSuccess, onOpenChange, onStale, bankLedgerAccountId }: Props = $props();
</script>

<ModalSuccessStub {open} {onSuccess} {onOpenChange} {bankLedgerAccountId} modal="group" />
{#if open}
	<button
		type="button"
		data-testid="stub-group-success-then-close"
		onclick={() => {
			onSuccess();
			onOpenChange?.(false);
		}}>succès puis fermer</button
	>
	<button
		type="button"
		data-testid="stub-group-close-then-stale"
		onclick={() => {
			onOpenChange?.(false);
			onStale?.();
		}}>fermer puis périmée</button
	>
{/if}
