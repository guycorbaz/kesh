<script lang="ts">
	/**
	 * Story 34-6 (#953) — l'avis d'un conflit de version d'une édition de la société.
	 *
	 * Deux emplois, un seul composant (C-e343-7) :
	 * - **avec `field`** : la ligne posée sous un champ — « Enregistré entre-temps :
	 *   *valeur* » si le champ est en conflit, « Repris de l'enregistrement entre-temps :
	 *   *valeur* » s'il a été fusionné ; rien sinon ;
	 * - **sans `field`** : l'avis du bloc — enregistrer de nouveau remplacera les valeurs
	 *   nommées (s'il y en a en conflit), et les champs non modifiés ont été repris (s'il y en
	 *   a de fusionnés).
	 *
	 * Les `data-testid` se dérivent de `testid` : `<testid>-changed-<champ>`,
	 * `<testid>-merged-<champ>` et `<testid>-notice`, le champ en kebab-case comme les autres
	 * `data-testid` de la page (`postalCode` → `postal-code` ; revue P1, B-3).
	 *
	 * ⚠️ Les variables passent par le troisième argument d'`i18nMsg`, jamais par un
	 * `.replace()` : le backend pré-résout Fluent sans arguments, et sa marque d'isolation
	 * bidi ne se consomme qu'avec le paramètre.
	 *
	 * Story 110-7 : chaque ligne porte un `id` (`conflictLineId`) que le champ désigne par
	 * `aria-describedby` (#997) ; la région vive de l'avis du bloc nomme en plus, dans une liste
	 * `sr-only`, chaque champ avec sa valeur (`labels`, le libellé traduit de chaque champ) (#1011).
	 */
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { conflictLineId, type CompanyConflictNoticeState } from './company-conflict';

	type Props = {
		notice: CompanyConflictNoticeState | null;
		testid: string;
		field?: string;
		/** Le libellé traduit de chaque champ, pour l'annonce de l'avis du bloc. */
		labels?: Record<string, string>;
	};
	let { notice, testid, field, labels = {} }: Props = $props();

	let slug = $derived(field?.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`));

	/**
	 * #1011 (revue P1, L1) : la région vive n'annonce que l'avis tel qu'il était au conflit. L'avis
	 * visible suit la saisie (#991) ; réécrire la région à chaque frappe répéterait l'annonce. La
	 * liste nommée des champs ne change donc que pour un nouveau conflit (nouvelles valeurs
	 * `stored`) ; les deux phrases du bloc, elles, suivent l'avis visible (#991). Angle mort assumé : si la saisie efface toutes les mentions, `annonce` retombe à null et la liste disparaît ; une mention qui revient la reconstruit sur l'état filtré du moment.
	 */
	let figee: { stored: Record<string, string>; etat: CompanyConflictNoticeState } | null = null;
	let annonce = $derived.by(() => {
		if (!notice) {
			figee = null;
			return null;
		}
		if (figee === null || figee.stored !== notice.stored) figee = { stored: notice.stored, etat: notice };
		return figee.etat;
	});

	function shown(value: string): string {
		return value === '' ? i18nMsg('settings-company-conflict-empty', '(vide)') : value;
	}
</script>

{#if field !== undefined}
	{#if notice}
		{#if notice.changed.includes(field)}
			<p class="mt-1 text-xs text-warning wrap-anywhere" id={conflictLineId(testid, field)} data-testid="{testid}-changed-{slug}">
				{i18nMsg('settings-company-conflict-changed', 'Enregistré entre-temps : { $value }', {
					value: shown(notice.stored[field] ?? ''),
				})}
			</p>
		{:else if notice.merged.includes(field)}
			<p class="mt-1 text-xs text-text-muted wrap-anywhere" id={conflictLineId(testid, field)} data-testid="{testid}-merged-{slug}">
				{i18nMsg('settings-company-conflict-merged', 'Repris de l’enregistrement entre-temps : { $value }', {
					value: shown(notice.stored[field] ?? ''),
				})}
			</p>
		{/if}
	{/if}
{:else}
	<!-- Revue P2 (B3, E2-4) : la région vive existe dès que l'édition est ouverte, vide ; seul
	     son contenu apparaît au conflit. Une région créée avec son texte n'est pas annoncée par
	     tous les lecteurs d'écran. -->
	<div role="status" aria-live="polite">
		{#if notice && annonce}
			<div class="space-y-1 text-xs text-warning" data-testid="{testid}-notice">
				{#if notice.changed.length > 0}
					<p>
						{i18nMsg(
							'settings-company-conflict-will-replace',
							'Conflit de version : la société a été modifiée entre-temps. Enregistrer de nouveau remplacera les valeurs enregistrées indiquées sous les champs.',
						)}
					</p>
				{/if}
				{#if notice.merged.length > 0}
					<p>
						{i18nMsg(
							'settings-company-conflict-merged-notice',
							'Conflit de version : les champs que vous n’aviez pas modifiés ont repris la valeur enregistrée entre-temps. Vérifiez, puis enregistrez de nouveau.',
						)}
					</p>
				{/if}
				<!-- #1011 : l'annonce nomme chaque champ avec sa valeur ; la liste ne se voit pas, les
				     lignes sous les champs, elles, ne sont pas vives : rien n'est dit deux fois. -->
				<ul class="sr-only">
					{#each annonce.changed as f (f)}
						<li>
							{i18nMsg('settings-company-conflict-changed-named', '{ $field } — enregistré entre-temps : { $value }', {
								field: labels[f] ?? f,
								value: shown(annonce.stored[f] ?? ''),
							})}
						</li>
					{/each}
					{#each annonce.merged as f (f)}
						<li>
							{i18nMsg(
								'settings-company-conflict-merged-named',
								'{ $field } — repris de l’enregistrement entre-temps : { $value }',
								{ field: labels[f] ?? f, value: shown(annonce.stored[f] ?? '') },
							)}
						</li>
					{/each}
				</ul>
			</div>
		{/if}
	</div>
{/if}
