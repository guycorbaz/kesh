<!--
  Doublure de test (Story 67-1b, AC 4, AC 5) — hôte de `ManualReminderDialog` qui lui passe ses
  props UNE À UNE, comme la page des rappels, et ne change que `open` (`host-toggle-open`),
  `levelFees` (`host-reassign-fees` : une copie de la MÊME liste, comme un `load()` relu) ou
  `errorMsg` (`host-refuse` : le refus du serveur).

  ⚠️ Pourquoi pas `rerender` : il remplace l'objet de props entier, si bien que chaque prop
  paraît changée et que l'effet de réinitialisation se rejoue (cf. `SettleInvoiceDialogHost`).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import ManualReminderDialog from './ManualReminderDialog.svelte';

	type Props = {
		fees: Record<number, string>;
		refusal: string;
		onConfirm: (
			levelNumber: number,
			sentAt: string,
			note: string | null,
			feeAmount: string | undefined,
		) => void;
	};
	/** `feesLate` : la liste des niveaux n'est pas encore lue à l'ouverture (`null`) ; `host-reassign-fees` la livre. */
	let { fees, refusal, onConfirm, feesLate = false }: Props & { feesLate?: boolean } = $props();
	let open = $state(true);
	let levelFees = $state<Record<number, string> | null>(
		untrack(() => (feesLate ? null : { ...fees })),
	);
	let errorMsg = $state('');
</script>

<button type="button" data-testid="host-toggle-open" onclick={() => (open = !open)}>
	basculer
</button>
<button type="button" data-testid="host-reassign-fees" onclick={() => (levelFees = { ...fees })}>
	relire
</button>
<button type="button" data-testid="host-refuse" onclick={() => (errorMsg = refusal)}>
	refuser
</button>
<ManualReminderDialog
	{open}
	onOpenChange={() => {}}
	invoiceLabel="F-2026-001"
	maxLevel={3}
	defaultLevel={1}
	{levelFees}
	{errorMsg}
	{onConfirm}
/>
