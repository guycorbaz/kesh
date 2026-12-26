<!--
  Story 83-2b (AC-6, C-2-21) — le bloc des avertissements du formulaire, en tête : `role="alert"`
  s'il y a au moins un avertissement bloquant, `role="status"` sinon. Une ligne par code présent,
  dans l'ordre de `VAT_FORM_WARNING_LABELS` (celui de `CodeAvertissementFormulaire::ALL`), un code
  inconnu ensuite sous son code brut ; le **nombre d'avertissements** du code ; une entrée par
  avertissement (date, catégorie, lien vers l'écriture de sa ligne, ou « ne vise aucune ligne ») ;
  le lien vers les lignes non comptées pour un code bloquant, ou dont une ligne se confirme au dépôt
  (`confirmationRequired`, Story 86-9).

  Point d'extension de 83-3b : l'entrée d'un avertissement est rendue en un seul endroit (le
  `{#each}` des entrées ci-dessous), où 83-3b ajoute un import et une balise.

  Story 86-5b (AC-9 (a), AC-10, C-5b-6) — les causes bloquantes (`vatFormBlockingCauses`) :
  le bandeau dit « lignes non comptées » si un autre bloquant existe, « taux net manquant » si ce
  bloquant existe, les deux si les deux ; le groupe `VAT_NET_RATE_MISSING` n'offre pas « voir les
  lignes non comptées » (les lignes sont comptées, c'est le taux qui manque) mais, **par entrée**,
  le lien « Saisir le taux net » vers l'écran des activités pour l'Administrateur
  (`vatActivitiesHref`, charte NA4, AC4, CO6) ou une phrase pour les autres rôles (sans chemin du
  menu, charte VO7). Une entrée sans ligne dont l'activité figure à `activities` ne dit plus « ne
  vise aucune ligne du formulaire » : le détail nomme l'activité.
-->
<script lang="ts">
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { vatActivitiesHref } from '$lib/features/vat-activities/vat-activities.href';
	import {
		VAT_FORM_NET_RATE_MISSING_CODE,
		VAT_FORM_WARNING_LABELS,
		vatFormBlockingCauses,
		vatFormWarningTitle,
	} from './vat-form-labels';
	import VatFormWarningDetail from './VatFormWarningDetail.svelte';
	import type { VatFormActivityLine, VatFormLine, VatFormWarning } from './vat-form.types';

	interface Props {
		warnings: VatFormWarning[];
		lines: VatFormLine[];
		onShowUncounted: () => void;
		/** Story 86-5b (AC-9) — les lignes par activité du formulaire (vides en méthode effective). */
		activities?: VatFormActivityLine[];
		/** Story 86-5b (AC-9 (a)) — la méthode de la période. */
		method?: string;
		/** Story 86-5b (AC-10) — l'utilisateur est Administrateur : le lien « Saisir le taux net » lui est rendu. */
		isAdmin?: boolean;
		/** Story 86-5b (AC-10) — l'année de la période (adresse du lien). */
		year?: number;
	}

	let {
		warnings,
		lines,
		onShowUncounted,
		activities = [],
		method = 'effective',
		isAdmin = false,
		year,
	}: Props = $props();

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
	const causes = $derived(vatFormBlockingCauses(warnings));

	const parLigne = $derived(new Map(lines.map((l) => [l.lineId, l])));
	const parActivite = $derived(new Map(activities.map((a) => [a.activityId, a])));
</script>

{#if warnings.length > 0}
	<div
		class="mb-4 rounded border p-4 {bloquant ? 'border-destructive bg-destructive/10' : 'border-warning bg-warning-soft'}"
		role={bloquant ? 'alert' : 'status'}
		data-testid="vat-form-warnings"
	>
		{#if causes.uncounted}
			<p class="mb-2 font-semibold" data-testid="vat-form-warnings-not-fileable">
				{i18nMsg('vat-form-pdf-not-fileable', 'Ce décompte laisse des lignes non comptées : à corriger avant le dépôt.')}
			</p>
		{/if}
		{#if causes.netRateMissing}
			<p class="mb-2 font-semibold" data-testid="vat-form-warnings-net-rate-missing">
				{i18nMsg(
					'vat-form-not-fileable-net-rate-missing',
					'Le taux net d’une activité manque pour l’année : le décompte ne peut être ni calculé ni déposé.',
				)}
			</p>
		{/if}
		<ul class="space-y-2">
			{#each groupes as g (g.code)}
				{@const tauxNetManquant = g.code === VAT_FORM_NET_RATE_MISSING_CODE}
				<li data-testid="vat-form-warning-group-{g.code}">
					<div class="flex flex-wrap items-baseline gap-2">
						<span class="font-medium">{vatFormWarningTitle(g.code)}</span>
						<span data-testid="vat-form-warning-count-{g.code}">({g.liste.length})</span>
						{#if g.liste.some((w) => w.blocking || w.confirmationRequired) && !tauxNetManquant}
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
							{@const activite = w.activityId !== undefined ? parActivite.get(w.activityId) : undefined}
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
								{:else if !activite}
									<span>{avant}{i18nMsg('vat-form-warnings-no-line', 'ne vise aucune ligne du formulaire')}</span>
								{/if}
								<VatFormWarningDetail warning={w} {activities} {method} />
								{#if tauxNetManquant && w.blocking}
									{#if isAdmin}
										<a
											class="{LINK_CLASS} ml-1"
											href={vatActivitiesHref(w.activityId, year)}
											data-testid="vat-form-warnings-set-net-rate"
											>{i18nMsg('vat-form-warnings-set-net-rate', 'Saisir le taux net')}</a
										>
									{:else}
										<span class="block" data-testid="vat-form-warnings-ask-admin-net-rate"
											>{i18nMsg(
												'vat-form-warnings-ask-admin-net-rate',
												'Demandez à l’administrateur de saisir le taux net de cette activité pour l’année.',
											)}</span
										>
									{/if}
								{/if}
							</li>
						{/each}
					</ul>
				</li>
			{/each}
		</ul>
	</div>
{/if}
