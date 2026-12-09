<!--
  Story 89-1 (#1873, #1913) — dialogue de confirmation **à case** : une mise en garde, une
  case d'attestation obligatoire et, au besoin, un choix obligatoire parmi des motifs.

  Employé par la fiche d'un lot de paiement (libération d'une facture, annulation d'un lot
  téléchargé par un administrateur) et par la fiche d'une facture fournisseur (annulation du
  règlement d'une facture retenue par un lot confirmé). Il remplace `confirm(message)` là où
  le geste demande une attestation : le bouton de confirmation reste désactivé tant que la
  case n'est pas cochée (et qu'un motif n'est pas choisi, s'il y en a). « Annuler », Échap,
  clic hors du dialogue ou X ne font rien d'autre que fermer.

  Sans `checkboxLabel`, il n'y a pas de case : c'est l'avertissement du second téléchargement
  du fichier d'un lot (M-2), une mise en garde à confirmer.

  Contrat : `open`, `title`, `paragraphs` (textes affichés dans l'ordre), `checkboxLabel?`,
  `confirmLabel`, `choices?` (motifs, boutons radio), `busy?`, `testid` (préfixe des
  `data-testid` : `<testid>`, `<testid>-paragraph`, `<testid>-choice-<valeur>`,
  `<testid>-checkbox`, `<testid>-confirm`, `<testid>-cancel`), `onConfirm(choice)`,
  `onCancel()`. La case et le motif se remettent à zéro à chaque ouverture.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Choice = { value: string; label: string };
	type Props = {
		open: boolean;
		title: string;
		paragraphs: string[];
		/** Sans libellé, pas de case : le dialogue n'est qu'une mise en garde à confirmer. */
		checkboxLabel?: string;
		confirmLabel: string;
		choices?: Choice[];
		busy?: boolean;
		testid: string;
		onConfirm: (choice: string | null) => void;
		onCancel: () => void;
	};
	let {
		open,
		title,
		paragraphs,
		checkboxLabel,
		confirmLabel,
		choices = [],
		busy = false,
		testid,
		onConfirm,
		onCancel,
	}: Props = $props();

	let checked = $state(false);
	let choice = $state<string | null>(null);

	// Chaque ouverture repart d'une case vide et d'aucun motif.
	$effect(() => {
		if (open) {
			checked = false;
			choice = null;
		}
	});

	let ready = $derived(
		(checkboxLabel === undefined || checked) && (choices.length === 0 || choice !== null) && !busy,
	);
</script>

<Dialog.Root {open} onOpenChange={(v) => !v && onCancel()}>
	<Dialog.Content data-testid={testid}>
		<Dialog.Header>
			<Dialog.Title>{title}</Dialog.Title>
		</Dialog.Header>

		{#each paragraphs as text, i (i)}
			<p class="text-sm" data-testid={`${testid}-paragraph`}>{text}</p>
		{/each}

		{#if choices.length > 0}
			<fieldset class="flex flex-col gap-2 text-sm">
				{#each choices as c (c.value)}
					<label class="flex items-start gap-2">
						<input
							type="radio"
							name={`${testid}-choice`}
							value={c.value}
							bind:group={choice}
							data-testid={`${testid}-choice-${c.value}`}
						/>
						<span>{c.label}</span>
					</label>
				{/each}
			</fieldset>
		{/if}

		{#if checkboxLabel !== undefined}
			<label class="flex items-start gap-2 text-sm">
				<input type="checkbox" bind:checked data-testid={`${testid}-checkbox`} />
				<span>{checkboxLabel}</span>
			</label>
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={onCancel} data-testid={`${testid}-cancel`}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				variant="destructive"
				disabled={!ready}
				onclick={() => onConfirm(choice)}
				data-testid={`${testid}-confirm`}
			>
				{confirmLabel}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
