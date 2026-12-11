<!--
  Story 84-4b (AC-2, AC-3, AC-11, C-4b-1) — « Rouvrir le décompte… » (Administrateur seul), patron
  `AccountUnfreezeDialog.svelte` : composant à part, le parent appelle l'API et rend le refus du
  serveur (`errorMsg`, `role="alert"`) ou la phrase d'un conflit relu (`infoMsg`).

  Avant le motif : ce que la réouverture fait et ne fait pas (trois phrases ; une quatrième si une
  concordance annuelle est déposée pour l'année — un avertissement, jamais un refus, C-0-12). Le
  motif est contrôlé **en miroir du serveur** (84-4a AC-2) : `trim()` non vide, au plus 500
  scalaires Unicode du motif trimé, messages par les clés globales du serveur. La saisie se remet à
  zéro à chaque **ouverture** ; tant que le dialogue reste ouvert (refus, conflit), le motif est
  gardé. Pendant l'envoi : ni Échap ni clic extérieur, aucun bouton de fermeture.

  Le motif est une donnée de l'utilisateur : jamais rendu par `{@html}`.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	/** La borne du motif, en scalaires Unicode du motif trimé (miroir de 84-4a AC-2). */
	const VAT_RETURN_REOPEN_MOTIF_MAX = 500;

	interface Props {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		/** Le libellé de la période (`vatFormPeriodLabel`). */
		periodLabel: string;
		/** Une concordance annuelle est déposée pour l'année (avertissement). */
		annualFiled: boolean;
		submitting?: boolean;
		/**
		 * Revue de code P1 (M1) — le verrou de la version se lit encore : seul *Rouvrir* attend ;
		 * *Annuler*, Échap et la fermeture restent offerts.
		 */
		loading?: boolean;
		/** Le refus du serveur (message traduit). */
		errorMsg?: string;
		/** La phrase d'un conflit de version (le décompte a été relu). */
		infoMsg?: string;
		/** L'action qui suit un refus, rendue sous le message (bouton du parent). */
		refusalAction?: Snippet;
		/** Émet le motif **trimé**. */
		onConfirm: (motif: string) => void;
	}

	let {
		open,
		onOpenChange,
		periodLabel,
		annualFiled,
		submitting = false,
		loading = false,
		errorMsg = '',
		infoMsg = '',
		refusalAction,
		onConfirm,
	}: Props = $props();

	let motif = $state('');
	let touched = $state(false);
	let etaitOuvert = false;

	// La saisie est remise à zéro à chaque ouverture (passage de fermé à ouvert), jamais pendant
	// que le dialogue reste ouvert : un conflit garde le motif (AC-11).
	$effect(() => {
		if (open && !etaitOuvert) {
			motif = '';
			touched = false;
		}
		etaitOuvert = open;
	});

	const trime = $derived(motif.trim());
	const longueur = $derived([...trime].length);
	const erreurMotif = $derived.by<string | null>(() => {
		if (trime === '') return i18nMsg('error-vat-return-reopen-motif-empty', 'Le motif de la réouverture est obligatoire.');
		if (longueur > VAT_RETURN_REOPEN_MOTIF_MAX)
			return i18nMsg(
				'error-vat-return-reopen-motif-too-long',
				'Le motif de la réouverture est trop long (500 caractères au plus).',
			);
		return null;
	});

	function confirmer(): void {
		if (erreurMotif !== null || submitting || loading) return;
		onConfirm(trime);
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<Dialog.Content
		data-testid="vat-return-reopen-dialog"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('vat-returns-reopen-title', 'Rouvrir le décompte { $period }', { period: periodLabel })}
			</Dialog.Title>
			<Dialog.Description data-testid="vat-return-reopen-description">
				{i18nMsg(
					'vat-returns-reopen-description',
					'Rouvrir ce décompte permet de corriger la période et de déposer un décompte rectificatif.',
				)}
			</Dialog.Description>
		</Dialog.Header>

		<div class="space-y-3 text-sm">
			<ul class="list-disc space-y-1 pl-5" data-testid="vat-return-reopen-effects">
				<li>
					{i18nMsg(
						'vat-returns-reopen-effect-unfreeze',
						'Les écritures que ce décompte compte, et les lignes codées datées de la période, redeviennent modifiables.',
					)}
				</li>
				<li>
					{i18nMsg(
						'vat-returns-reopen-effect-only-period',
						'Les autres périodes déposées restent gelées ; les autres gels (verrou de période, exercice clôturé, gel de compte) s’appliquent toujours.',
					)}
				</li>
				<li>
					{i18nMsg(
						'vat-returns-reopen-effect-refile',
						'La période reste rouverte jusqu’au dépôt d’un décompte rectificatif, ou de la concordance annuelle de l’année ; la version déposée reste lisible dans l’historique. Une réouverture ne s’annule pas sans déposer.',
					)}
				</li>
				{#if annualFiled}
					<li class="font-medium" data-testid="vat-return-reopen-effect-annual">
						{i18nMsg(
							'vat-returns-reopen-effect-annual',
							'Une concordance annuelle est déposée pour cette année : la période se rouvre quand même, mais la concordance a pu déclarer déjà une part de la correction.',
						)}
					</li>
				{/if}
			</ul>

			<div class="space-y-1">
				<label class="font-medium" for="vat-return-reopen-motif">
					{i18nMsg('vat-returns-reopen-motif', 'Motif (obligatoire)')}
				</label>
				<textarea
					id="vat-return-reopen-motif"
					class="w-full rounded border px-2 py-1"
					rows="3"
					bind:value={motif}
					oninput={() => (touched = true)}
					disabled={submitting}
					aria-invalid={touched && erreurMotif !== null}
					aria-describedby={touched && erreurMotif !== null ? 'vat-return-reopen-motif-error' : undefined}
					data-testid="vat-return-reopen-motif"
				></textarea>
				{#if erreurMotif !== null}
					<!-- Revue de code P1 (L6) : la raison du bouton désactivé est dite dès l'ouverture,
					     en texte discret ; en rouge une fois le champ touché. -->
					<p
						id="vat-return-reopen-motif-error"
						class="text-xs {touched ? 'text-destructive' : 'text-muted-foreground'}"
						data-testid={touched ? 'vat-return-reopen-motif-error' : 'vat-return-reopen-motif-hint'}
					>
						{erreurMotif}
					</p>
				{/if}
				<p class="text-xs text-muted-foreground">
					{i18nMsg('vat-returns-reopen-motif-help', 'Le motif est inscrit au journal d’audit.')}
				</p>
			</div>

			{#if infoMsg}
				<p class="rounded border border-warning bg-warning-soft p-2" role="status" data-testid="vat-return-reopen-info">{infoMsg}</p>
			{/if}
			{#if errorMsg}
				<div
					class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-destructive"
					role="alert"
					data-testid="vat-return-reopen-error"
				>
					{errorMsg}
				</div>
				{@render refusalAction?.()}
			{/if}
		</div>

		<Dialog.Footer>
			<Button variant="outline" onclick={() => onOpenChange(false)} disabled={submitting} data-testid="vat-return-reopen-cancel">
				{i18nMsg('vat-returns-cancel', 'Annuler')}
			</Button>
			<Button
				onclick={confirmer}
				disabled={submitting || loading || erreurMotif !== null}
				aria-describedby={erreurMotif !== null ? 'vat-return-reopen-motif-error' : undefined}
				data-testid="vat-return-reopen-confirm"
			>
				{i18nMsg('vat-returns-reopen-confirm', 'Rouvrir')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
