<!--
  Story 34-4, revue P1 (E1-3) — enveloppe de `ModalSuccessStub` qui la marque `data-modal="manual"` :
  `ReconciliationProposals.test.ts` distingue ainsi les trois modales remplacées.
-->
<script lang="ts">
	import ModalSuccessStub from './ModalSuccessStub.test.svelte';
	import type { ReconciliationProposal } from './reconciliation.types';

	type Props = {
		open: boolean;
		onSuccess: () => void;
		onOpenChange?: (v: boolean) => void;
		onStale?: () => void;
		proposal?: ReconciliationProposal | null;
		bankLedgerAccountId?: number | null;
	};
	let { open, onSuccess, onOpenChange, onStale, proposal, bankLedgerAccountId }: Props = $props();
</script>

<ModalSuccessStub {open} {onSuccess} {onOpenChange} {onStale} {proposal} {bankLedgerAccountId} modal="manual" />
