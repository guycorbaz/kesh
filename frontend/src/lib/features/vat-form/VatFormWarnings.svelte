<!--
  Story 83-2b (AC-6, C-2-21) — le bloc des avertissements du formulaire, en tête : `role="alert"`
  s'il y a au moins un avertissement bloquant, `role="status"` sinon. Une ligne par code présent,
  dans l'ordre de `VAT_FORM_WARNING_LABELS` (celui de `CodeAvertissementFormulaire::ALL`), un code
  inconnu ensuite sous son code brut ; le **nombre d'avertissements** du code ; une entrée par
  avertissement (date, catégorie, lien vers l'écriture de sa ligne, ou « ne vise aucune ligne ») ;
  le lien vers les lignes non comptées pour un code bloquant seulement.

  Point d'extension de 83-3b : l'entrée d'un avertissement est rendue en un seul endroit (le
  `{#each}` des entrées ci-dessous), où 83-3b ajoute un import et une balise.
-->
<script lang="ts">
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { VAT_FORM_WARNING_LABELS, vatFormWarningTitle } from './vat-form-labels';
	import VatFormWarningDetail from './VatFormWarningDetail.svelte';
	import type { VatFormLine, VatFormWarning } from './vat-form.types';

	interface Props {
		warnings: VatFormWarning[];
		lines: VatFormLine[];
		onShowUncounted: () => void;
	}

	let { warnings, lines, onShowUncounted }: Props = $props();

	const ordre = Object.keys(VAT_FORM_WARNING_LABELS);

	/** Les avertissements groupés par code : codes connus dans l'ordre de la table, puis les inconnus. */
	const groupes = $derived.by(() => {
		const parCode = new Map<string, VatFormWarning[]>();
		for (const w of warnings) parCode.set(w.code, [...(parCode.get(w.code) ?? []), w]);
		const rang = (code: string) => {
			const i = ordre.indexOf(code);
			return i === -1 ? ordre.length : i;
		};
		return [...parCode.entries()]
			.map(([code, liste], apparition) => ({ code, liste, apparition }))
			.sort((a, b) => rang(a.code) - rang(b.code) || a.apparition - b.apparition);
	});

	const bloquant = $derived(warnings.some((w) => w.blocking));

	const parLigne = $derived(new Map(lines.map((l) => [l.lineId, l])));
</script>

{#if warnings.length > 0}
	<div
		class="mb-4 rounded border p-4 {bloquant ? 'border-destructive bg-destructive/10' : 'border-warning bg-warning-soft'}"
		role={bloquant ? 'alert' : 'status'}
		data-testid="vat-form-warnings"
	>
		{#if bloquant}
			<p class="mb-2 font-semibold">
				{i18nMsg('vat-form-pdf-not-fileable', 'Ce décompte laisse des lignes non comptées : à corriger avant le dépôt.')}
			</p>
		{/if}
		<ul class="space-y-2">
			{#each groupes as g (g.code)}
				<li data-testid="vat-form-warning-group-{g.code}">
					<div class="flex flex-wrap items-baseline gap-2">
						<span class="font-medium">{vatFormWarningTitle(g.code)}</span>
						<span data-testid="vat-form-warning-count-{g.code}">({g.liste.length})</span>
						{#if g.liste.some((w) => w.blocking)}
							<button
								type="button"
								class="text-sm underline"
								data-testid="vat-form-warning-show-uncounted-{g.code}"
								onclick={onShowUncounted}
								>{i18nMsg('vat-form-warnings-show-uncounted', 'voir les lignes non comptées')}</button
							>
						{/if}
					</div>
					<ul class="ml-4 list-disc text-sm">
						{#each g.liste as w, i (i)}
							{@const ligne = w.lineId !== undefined ? parLigne.get(w.lineId) : undefined}
							{@const avant = w.date || w.category ? ' — ' : ''}
							<li data-testid="vat-form-warning-entry">
								{#if w.date}<span>{formatSwissDate(w.date)}</span>{/if}
								{#if w.category}<span>{w.date ? ' — ' : ''}{vatCategoryLabel(w.category)}</span>{/if}
								{#if ligne}
									<span
										>{avant}<EntryLink
											entryId={ligne.entryId}
											label={String(ligne.entryNumber)}
											lineId={ligne.lineId}
											testId="vat-form-warning-entry-link-{ligne.lineId}"
										/></span
									>
								{:else}
									<span>{avant}{i18nMsg('vat-form-warnings-no-line', 'ne vise aucune ligne du formulaire')}</span>
								{/if}
								<VatFormWarningDetail warning={w} />
							</li>
						{/each}
					</ul>
				</li>
			{/each}
		</ul>
	</div>
{/if}
