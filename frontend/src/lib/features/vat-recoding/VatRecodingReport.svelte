<!--
  Story 82-3c (AC-6) — le compte rendu d'une application, **générique sur l'élément** : ses
  libellés (« écritures recodées », « refusées », paire recodée d'un seul côté, ligne d'un
  refus ou d'un avertissement, bouton du rejeu) sont des paramètres, pour que l'appariement
  (82-4b) y mette les siens sans seconde copie.

  Il dit : ce qui est passé et refusé (motif traduit, `motifRefus`), les avertissements des
  écritures recodées (note neutre comprise), la paire recodée d'un seul côté, l'erreur globale
  qui a arrêté les lots, la réponse perdue ; et, pour les seuls refus d'accusé, le rejeu.
  La région vivante qui l'annonce est tenue par la coque (toujours montée), non par lui.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { ErreursEnvoi, Rapport } from './vat-recoding-envoi';
	import type { LibellesRapport } from './vat-recoding-ecran';

	interface Props {
		rapport: Rapport;
		libelles: LibellesRapport;
		/** Rejoue les refus d'accusé ; absent : aucun bouton (Comptable, ou onglet sans rejeu). */
		onRejouer?: () => void;
		/** Un envoi est en cours : le rejeu est désactivé. */
		enCours?: boolean;
	}

	let { rapport, libelles, onRejouer, enCours = false }: Props = $props();

	const rejouables = $derived(rapport.refusees.filter((r) => r.rejouable));
	const numero = (n: number | null) => (n === null ? '?' : String(n));
</script>

<section class="rounded-lg border p-4 space-y-2 text-sm" data-testid="vat-recoding-report">
	<h2 class="text-base font-semibold">{i18nMsg('vat-recoding-report-title', 'Compte rendu')}</h2>
	<p data-testid="vat-recoding-report-summary">
		{libelles.reussies(rapport.recodees)} · {libelles.refusees(rapport.refusees.length)}
	</p>

	<!--
	  Les erreurs d'un envoi : au plus une alerte (l'envoi s'arrête à la première erreur), et la
	  phrase des lots non envoyés une seule fois. Celles du dernier rejeu sont annoncées comme
	  telles, pour qu'on sache de quel envoi viennent les lots non envoyés (revue de code P4).
	-->
	{#snippet erreurs(e: ErreursEnvoi, prefixe: string | null, id: string)}
		{#if e.erreurGlobale !== null || e.reponsePerdue}
			<p role="alert" class="text-destructive" data-testid="vat-recoding-report-{id}">
				{#if prefixe !== null}{prefixe}{/if}
				{#if e.erreurGlobale !== null}
					{e.erreurGlobale}
				{/if}
				{#if e.reponsePerdue}
					{i18nMsg(
						'vat-recoding-report-lost',
						'Le résultat de ce lot est inconnu : il a pu être appliqué. Rien n’a été renvoyé ; la liste a été relue.',
					)}
				{/if}
				{#if e.lotsNonEnvoyes}
					{i18nMsg('vat-recoding-report-batches-not-sent', 'Les lots suivants n’ont pas été envoyés.')}
				{/if}
			</p>
		{/if}
	{/snippet}

	{@render erreurs(rapport, null, rapport.erreurGlobale !== null ? 'global-error' : 'lost')}
	{#if rapport.erreursRejeu !== null}
		{@render erreurs(
			rapport.erreursRejeu,
			i18nMsg('vat-recoding-report-replay-errors', 'Au nouvel essai :'),
			rapport.erreursRejeu.erreurGlobale !== null ? 'replay-global-error' : 'replay-lost',
		)}
	{/if}

	{#if rapport.refusees.length > 0}
		<ul class="list-disc pl-5" data-testid="vat-recoding-report-refused">
			{#each rapport.refusees as r (r.entryId)}
				<li data-testid="vat-recoding-report-refused-{r.entryId}">{libelles.ligne(numero(r.numero), r.motif)}</li>
			{/each}
		</ul>
	{/if}

	{#if rejouables.length > 0 && onRejouer}
		<Button size="sm" onclick={onRejouer} disabled={enCours} data-testid="vat-recoding-report-replay">
			{libelles.rejeu()}
		</Button>
	{/if}

	{#if rapport.avertissements.length > 0}
		<ul class="space-y-1" data-testid="vat-recoding-report-warnings">
			{#each rapport.avertissements as a (a.entryId)}
				{#each a.textes as t, i (i)}
					<li
						role={t.note ? 'note' : undefined}
						class={t.note ? 'text-text-muted' : 'text-warning'}
					>
						{libelles.ligne(numero(a.numero), t.texte)}
					</li>
				{/each}
			{/each}
		</ul>
	{/if}

	{#each rapport.pairesUnCote as p (p.entryId)}
		<p data-testid="vat-recoding-report-pair-{p.entryId}">{libelles.paireUnCote(numero(p.partenaireNumero))}</p>
	{/each}
</section>
