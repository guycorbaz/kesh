<!--
  @component
  Story 116-6 (#223, AC-7) — le panneau de choix d'une facture, sous une ligne de la liste des
  propositions : toutes les factures client de la ligne, un bouton radio chacune. Rien n'est coché
  sans choix antérieur. Cocher ne choisit pas : les flèches parcourent la liste, et le choix ne vaut
  qu'au bouton *Choisir la facture* (`onChoose`), grisé tant que rien n'est coché. *Annuler* ou Échap
  rend la main (`onCancel`) sans rien changer ; l'appelant place le focus à la fermeture.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { Button } from '$lib/components/ui/button';
	import type { ReconciliationProposal } from './reconciliation.types';
	import { clientInvoiceOptions } from './row-review';

	type Props = {
		proposal: ReconciliationProposal;
		/** La facture déjà choisie, ou `null`. */
		initial: number | null;
		onChoose: (invoiceId: number) => void;
		onCancel: () => void;
	};
	let { proposal, initial, onChoose, onCancel }: Props = $props();

	const options = $derived(clientInvoiceOptions(proposal));
	const legendId = $derived(`invoice-choice-legend-${proposal.bankTransactionId}`);
	// svelte-ignore state_referenced_locally
	let checked = $state<number | null>(initial);
	let root = $state<HTMLElement | null>(null);

	onMount(() => {
		const radios = [...(root?.querySelectorAll<HTMLInputElement>('input[type="radio"]') ?? [])];
		(radios.find((r) => r.checked) ?? radios[0])?.focus();
	});

	function onKeydown(e: KeyboardEvent): void {
		if (e.key !== 'Escape') return;
		e.stopPropagation();
		onCancel();
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<fieldset
	bind:this={root}
	class="rounded border border-border bg-surface p-3 text-sm"
	data-testid="invoice-choice-panel"
	onkeydown={onKeydown}
>
	<legend id={legendId} class="float-left mb-2 w-full font-medium">
		{i18nMsg('reconciliation-review-legend', 'Choisissez la facture que ce paiement règle.')}
	</legend>
	<div class="clear-both max-h-72 overflow-y-auto" data-testid="invoice-choice-list">
		{#each options as o (o.invoiceId)}
			<label class="flex items-start gap-2 py-1">
				<input
					type="radio"
					class="mt-0.5"
					name={`invoice-choice-${proposal.bankTransactionId}`}
					value={o.invoiceId}
					bind:group={checked}
				/>
				<span>
					{i18nMsg(
						'reconciliation-review-option',
						'{ $client }, facture { $number } du { $date }, { $due } dû, échéance { $dueDate }',
						{ client: o.client, number: o.number, date: o.date, due: o.due, dueDate: o.dueDate },
					)}
				</span>
			</label>
		{/each}
	</div>
	<div class="mt-3 flex justify-end gap-2">
		<Button variant="outline" size="sm" onclick={onCancel} data-testid="invoice-choice-cancel">
			{i18nMsg('reconciliation-group-cancel', 'Annuler')}
		</Button>
		<Button
			size="sm"
			disabled={checked === null}
			aria-describedby={checked === null ? legendId : undefined}
			onclick={() => checked !== null && onChoose(checked)}
			data-testid="invoice-choice-confirm"
		>
			{i18nMsg('reconciliation-review-choose', 'Choisir la facture')}
		</Button>
	</div>
</fieldset>
