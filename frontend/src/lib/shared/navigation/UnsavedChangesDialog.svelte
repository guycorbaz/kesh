<!--
  Story 56-3 (AC-9, D12 récrite le 2026-11-28) — « Vous avez des modifications non enregistrées ».

  Monté UNE fois, dans `routes/(app)/+layout.svelte`. Il s'ouvre quand une garde
  (`guardUnsavedChanges`, `unsaved-changes.svelte.ts`) retient une navigation :
  - « Rester sur la page », choix par défaut : focus à l'ouverture ; Échap, le clic hors du dialogue et
    sa fermeture valent ce choix ; le focus revient à l'élément qui l'avait (le lien cliqué) ;
  - « Quitter sans enregistrer » : la navigation retenue est rejouée une fois, sans garde.

  Sur l'`AlertDialog` de bits-ui (`role="alertdialog"`), la bibliothèque `lib/components/ui` n'en ayant
  pas ; la mise en forme reprend celle de son `Dialog`.

  Story 56-4 (revue P1) — `z-[55]`, au-dessus des dialogues (`z-50`) : le portail de bits-ui se place
  dans le `body` au montage de son composant ; une page atteinte par le menu monte ses dialogues APRÈS
  le layout, et, à `z-50` égal, la réévaluation ouverte couvrait la confirmation (*Retour* retenu, mais
  *Rester* inaccessible). Revue P2 (R2-1) : `z-[55]`, SOUS l'avis de fin de session (`SessionIdleWarning`,
  `z-[60]`, hors portail), qui garde sa préséance (C-v0174s-13) : à niveau égal, l'overlay de la confirmation,
  inséré plus loin dans le `body`, le couvrait.
-->
<script lang="ts">
	import { AlertDialog } from 'bits-ui';
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { leaveWithoutSaving, stayOnPage, unsavedChanges } from './unsaved-changes.svelte';

	let stayButton = $state<HTMLButtonElement | null>(null);
	const open = $derived(unsavedChanges.pending !== null);
	/** Requête partie ou réponse perdue : le dialogue ne prétend pas que rien n'est enregistré. */
	const unknownOutcome = $derived(unsavedChanges.unknownOutcome);
</script>

<AlertDialog.Root {open} onOpenChange={(v) => !v && stayOnPage()}>
	<AlertDialog.Portal>
		<AlertDialog.Overlay class="fixed inset-0 isolate z-[55] bg-black/10" data-unsaved-changes-overlay />
		<AlertDialog.Content
			data-testid="unsaved-changes-dialog"
			interactOutsideBehavior="close"
			onOpenAutoFocus={(e) => {
				e.preventDefault();
				stayButton?.focus();
			}}
			class="bg-popover text-popover-foreground ring-foreground/10 fixed top-1/2 left-1/2 z-[55] grid w-full max-w-[calc(100%-2rem)] -translate-x-1/2 -translate-y-1/2 gap-4 rounded-xl p-4 text-sm ring-1 outline-none sm:max-w-sm"
		>
			<AlertDialog.Title class="text-base leading-none font-medium">
				{unknownOutcome ?? i18nMsg('common-unsaved-changes-title', 'Vous avez des modifications non enregistrées')}
			</AlertDialog.Title>
			<div class="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
				<Button variant="outline" onclick={() => void leaveWithoutSaving()} data-testid="unsaved-changes-leave">
					{unknownOutcome === null
						? i18nMsg('common-unsaved-changes-leave', 'Quitter sans enregistrer')
						: i18nMsg('common-unsaved-changes-leave-unknown', 'Quitter la page')}
				</Button>
				<Button bind:ref={stayButton} onclick={stayOnPage} data-testid="unsaved-changes-stay">
					{i18nMsg('common-unsaved-changes-stay', 'Rester sur la page')}
				</Button>
			</div>
		</AlertDialog.Content>
	</AlertDialog.Portal>
</AlertDialog.Root>
