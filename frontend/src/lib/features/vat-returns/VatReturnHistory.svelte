<!--
  Story 84-4b (AC-12, AC-13) — l'historique d'une période : chaque version, lue par
  `GET /vat-returns?year=&period=` (84-4a AC-16), **dans l'ordre servi** (révision croissante),
  brouillon compris. Nature et statut par les libellés de 84-3b ; « fait foi » sur la version
  déposée ; auteurs par le libellé du serveur (vide s'il est nul, jamais un identifiant, C-4b-10) ;
  « remplacée par la version n » ; lien *Lire* qui ouvre la version. Aucun montant (C-4b-12).
  Lecture pour tous les rôles ; une erreur reste locale (bouton *Relire*). Absente tant que la
  période n'a aucune version déposée.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import { listVatReturnsOfPeriod } from './vat-returns.api';
	import { vatReturnKindLabel, vatReturnStatusLabel } from './vat-returns-labels';
	import type { VatReturnSummary } from './vat-returns.types';

	interface Props {
		year: number;
		period: number;
		/** Change après chaque geste : l'historique se relit. */
		refreshKey: number;
		/** Ouvre une version (vue en lecture seule, AC-13). */
		onOpen: (id: number) => void;
		/**
		 * Revue de code P1 (L3) — les versions déjà montrées par le panneau (courante, brouillon) :
		 * pas de *Lire* pour elles (il ne ferait rien).
		 */
		shownIds?: readonly (number | null)[];
	}

	let { year, period, refreshKey, onOpen, shownIds = [] }: Props = $props();

	let versions = $state<VatReturnSummary[] | null>(null);
	let error = $state<string | null>(null);
	let seq = 0;

	async function charger(y: number, p: number): Promise<void> {
		const s = ++seq;
		error = null;
		try {
			const r = await listVatReturnsOfPeriod(y, p);
			if (s !== seq) return;
			versions = r.returns.filter((v) => v.period === p);
		} catch (e) {
			if (s !== seq) return;
			error = errorMessageOf(e);
		}
	}

	$effect(() => {
		const y = year;
		const p = period;
		void refreshKey;
		untrack(() => void charger(y, p));
	});

	const visible = $derived(versions !== null && versions.some((v) => v.status !== 'draft'));

	/** La révision d'une version de la liste, par identifiant. */
	function revisionDe(id: number | null | undefined): number | null {
		return versions?.find((v) => v.id === id)?.revision ?? null;
	}
</script>

{#if error}
	<div class="space-y-1 rounded border p-3 text-sm" data-testid="vat-return-history-error-block">
		<p class="text-destructive" role="alert" data-testid="vat-return-history-error">{error}</p>
		<button type="button" class="rounded border px-2 py-0.5" data-testid="vat-return-history-reload" onclick={() => void charger(year, period)}
			>{i18nMsg('vat-returns-reload', 'Relire')}</button
		>
	</div>
{:else if visible && versions}
	<section class="space-y-2 rounded border p-4" data-testid="vat-return-history">
		<h3 class="text-lg font-semibold">{i18nMsg('vat-returns-history-title', 'Historique de la période')}</h3>
		<table class="w-full text-sm">
			<thead>
				<tr class="text-left">
					<th scope="col">{i18nMsg('vat-returns-history-col-version', 'Version')}</th>
					<th scope="col">{i18nMsg('vat-returns-history-col-kind', 'Nature')}</th>
					<th scope="col">{i18nMsg('vat-returns-history-col-status', 'Statut')}</th>
					<th scope="col">{i18nMsg('vat-returns-history-col-filed', 'Déposée le')}</th>
					<th scope="col">{i18nMsg('vat-returns-history-col-filed-by', 'par')}</th>
					<th scope="col">{i18nMsg('vat-returns-history-col-reopened', 'Réouverture')}</th>
					<th scope="col"><span class="sr-only">{i18nMsg('vat-returns-history-col-open', 'Lire')}</span></th>
				</tr>
			</thead>
			<tbody>
				{#each versions as v (v.id)}
					{@const remplacante = revisionDe(v.supersededById)}
					<tr class="border-t align-top" data-testid="vat-return-history-row" data-id={v.id} data-status={v.status}>
						<td>{v.revision}</td>
						<td>{vatReturnKindLabel(v.kind)}</td>
						<td>
							{vatReturnStatusLabel(v.status)}
							{#if v.status === 'filed'}
								<span class="ml-1 rounded bg-success/10 px-1 text-xs font-medium" data-testid="vat-return-history-authoritative"
									>{i18nMsg('vat-returns-history-authoritative', 'fait foi')}</span
								>
							{/if}
							{#if remplacante !== null}
								<span class="block text-xs text-muted-foreground" data-testid="vat-return-history-superseded-by">
									{i18nMsg('vat-returns-history-superseded-by', 'remplacée par la version { $n }', { n: remplacante })}
								</span>
							{/if}
						</td>
						<td>{v.filedAt ? formatSwissDateTime(v.filedAt) : ''}</td>
						<td data-testid="vat-return-history-filed-by">{v.filedByLabel ?? ''}</td>
						<td>
							{#if v.reopenedAt}
								<span data-testid="vat-return-history-reopened">
									{#if v.reopenedByLabel}
										{i18nMsg('vat-returns-reopened-on-by', 'Rouverte le { $date } par { $author } : { $reason }', {
											date: formatSwissDateTime(v.reopenedAt),
											author: v.reopenedByLabel,
											reason: v.reopenReason ?? '',
										})}
									{:else}
										{i18nMsg('vat-returns-reopened-on', 'Rouverte le { $date } : { $reason }', {
											date: formatSwissDateTime(v.reopenedAt),
											reason: v.reopenReason ?? '',
										})}
									{/if}
								</span>
							{/if}
						</td>
						<td>
							{#if !shownIds.includes(v.id)}
								<button
									type="button"
									class="text-primary underline"
									data-testid="vat-return-history-open-{v.id}"
									onclick={() => onOpen(v.id)}>{i18nMsg('vat-returns-history-open', 'Lire')}</button
								>
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</section>
{/if}
