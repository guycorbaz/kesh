<!--
  Story 82-4b (AC-1 à AC-5) — l'onglet « Lignes de TVA à apparier » de l'écran du recodage : la
  période (pièce de la coque, partagée), « Afficher », le total, l'aperçu écriture par écriture
  (paires proposées, lignes à rattacher et leur raison), le filtre local, la sélection par page,
  le compteur et « Apparier la sélection », qui confie l'envoi à la coque (accusé, lots, compte
  rendu, relecture) — comme l'onglet « Lignes sans code » de 82-3c, dont il réemploie les pièces.

  Les cases sont **décochées au départ** (C-82-4b-4) : un lien n'est posé que sur confirmation
  (`CLAUDE.md` § *Un appariement automatique propose, il ne crée jamais*).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { applyVatPairings, listVatPairings } from './vat-pairing.api';
	import { etatEcriture, partenaireDe, type RoleRecodage } from './vat-recoding';
	import {
		adapterReponse,
		avertissementAppariement,
		compteurAppariement,
		corpsAppariement,
		paireJumelle,
		pairesCochees,
	} from './vat-pairing';
	import type { DemandeApplication, LibellesRapport, ProprietesOnglet } from './vat-recoding-ecran';
	import type { InfoEcriture } from './vat-recoding-envoi';
	import type { CorpsAppariement, EcritureAppariement, PageAppariement, PaireProposee } from './vat-pairing.types';
	import VatRecodingPeriodFilter from './VatRecodingPeriodFilter.svelte';
	import VatRecodingPager from './VatRecodingPager.svelte';
	import VatPairingEntry from './VatPairingEntry.svelte';

	let { ctx, remise }: ProprietesOnglet = $props();

	const role: RoleRecodage = authState.currentUser?.role === 'Admin' ? 'Admin' : 'Comptable';

	// ── Page ───────────────────────────────────────────────────────────────────────────
	let page = $state<PageAppariement | null>(null);
	let chargement = $state(false);
	let erreur = $state<string | null>(null);
	let refusBorne = $state<number | null>(null);
	let masquerSansProposition = $state(false);
	/** Pile des curseurs : le dernier est celui de la page affichée (`null` : la première). */
	let pile = $state<(string | null)[]>([]);
	let limit = $state(50);

	/** Le filtre de la page affichée (voir l'onglet de 82-3c) ; non réactif. */
	interface FiltreAffiche {
		from: string;
		to: string;
		limit: number;
	}
	let filtreAffiche: FiltreAffiche | null = null;

	/** Les paires cochées, par `taxLineId` (une ligne n'appartient qu'à une écriture). */
	const coches = new SvelteSet<number>();

	const entries = $derived(page?.entries ?? []);
	const etats = $derived(new Map(entries.map((e) => [e.entryId, etatEcriture(e, role)])));
	const vues = $derived(masquerSansProposition ? entries.filter((e) => e.pairing.pairs.length > 0) : entries);

	/** Les cases cochées d'écritures sélectionnables : seules elles comptent et partent. */
	const cochesEffectives = $derived.by(() => {
		const out = new Set<number>();
		for (const e of entries) {
			if (!etats.get(e.entryId)?.selectionnable) continue;
			for (const p of e.pairing.pairs) if (coches.has(p.taxLineId)) out.add(p.taxLineId);
		}
		return out;
	});
	const compteur = $derived(compteurAppariement(cochesEffectives, entries));

	/** Les chargeurs datés des codes : un par date de la page (`CodesParDate` de la coque). */
	const codesEnEchec = $derived(entries.some((e) => ctx.codes.pour(e.entryDate).etat === 'error'));

	// La coque vide les résultats de l'onglet après une application dans l'autre (la phrase
	// « relancez l'affichage » est rendue par la coque, pour les deux onglets).
	let derniereRemise = untrack(() => remise);
	$effect(() => {
		if (remise !== derniereRemise) {
			derniereRemise = remise;
			page = null;
			pile = [];
			filtreAffiche = null;
			coches.clear();
		}
	});

	function oublierPage(remplacement: PageAppariement | null) {
		page = remplacement;
		pile = [];
		filtreAffiche = null;
		coches.clear();
	}

	async function charger(filtre: FiltreAffiche, curseur: string | null, pileApres: (string | null)[]) {
		if (chargement) return;
		chargement = true;
		erreur = null;
		try {
			const p = await listVatPairings({ from: filtre.from, to: filtre.to, cursor: curseur, limit: filtre.limit });
			// Les codes de chaque date : chargés à la première demande ; un chargeur resté en échec
			// est relancé à chaque affichage (sans quoi `#id` et la phrase resteraient).
			for (const date of new Set(p.entries.map((e) => e.entryDate))) {
				if (ctx.codes.pour(date).etat === 'error') ctx.codes.reessayer(date);
			}
			coches.clear();
			page = p;
			pile = pileApres;
			filtreAffiche = filtre;
			limit = filtre.limit;
			refusBorne = null;
		} catch (err) {
			if (isApiError(err) && err.code === 'VAT_RECODING_BEFORE_FIRST_YEAR') {
				const y = err.details?.firstAssessedYear;
				refusBorne = typeof y === 'number' && Number.isInteger(y) ? y : null;
				oublierPage(
					refusBorne === null
						? { firstAssessedYear: null, totals: { vatLinesToPair: 0 }, entries: [], nextCursor: null }
						: null,
				);
			} else {
				erreur = errorMessageOf(err);
			}
		} finally {
			chargement = false;
		}
	}

	function filtreSaisi(n: number): FiltreAffiche {
		return { from: ctx.periode.from, to: ctx.periode.to, limit: n };
	}

	function afficher() {
		if (ctx.envoiEnCours || !ctx.periode.from || !ctx.periode.to) return;
		void charger(filtreSaisi(limit), null, [null]);
	}

	function suivante() {
		if (!page?.nextCursor || filtreAffiche === null) return;
		void charger(filtreAffiche, page.nextCursor, [...pile, page.nextCursor]);
	}

	function precedente() {
		if (pile.length < 2 || filtreAffiche === null) return;
		const p = pile.slice(0, -1);
		void charger(filtreAffiche, p[p.length - 1], p);
	}

	function changerLimit(n: number) {
		const base = filtreAffiche ?? filtreSaisi(n);
		void charger({ ...base, limit: n }, null, [null]);
	}

	function relire(): Promise<void> {
		if (filtreAffiche === null) return Promise.resolve();
		return charger(filtreAffiche, pile[pile.length - 1] ?? null, pile);
	}

	// ── Sélection ──────────────────────────────────────────────────────────────────────
	/**
	 * Coche ou décoche une paire et, avec elle, sa jumelle de la contre-passation : la paire part
	 * toujours des deux côtés ensemble (C-82-4b-21).
	 */
	function cocher(e: EcritureAppariement, p: PaireProposee, coche: boolean) {
		const jumelle = paireJumelle(e, p, entries, role);
		if (coche) {
			coches.add(p.taxLineId);
			if (jumelle !== null) coches.add(jumelle);
		} else {
			coches.delete(p.taxLineId);
			if (jumelle !== null) coches.delete(jumelle);
		}
	}

	/** Vrai si une paire cochée de `e` n'a pas de jumelle cochable dans la contre-passation. */
	function jumelleManquante(e: EcritureAppariement): boolean {
		if (partenaireDe(e) === null) return false;
		return pairesCochees(e, cochesEffectives).some((p) => paireJumelle(e, p, entries, role) === null);
	}

	function toutSelectionner() {
		for (const e of vues) {
			if (!etats.get(e.entryId)?.selectionnable) continue;
			for (const p of e.pairing.pairs) coches.add(p.taxLineId);
		}
	}

	// ── Envoi ──────────────────────────────────────────────────────────────────────────
	const libelles: LibellesRapport = {
		reussies: (n) => i18nMsg('vat-recoding-pairing-report-paired', 'Écritures appariées : { $n }', { n }),
		refusees: (n) => i18nMsg('vat-recoding-report-refused-count', 'refusées : { $n }', { n }),
		paireUnCote: (numero) =>
			i18nMsg('vat-recoding-pairing-report-pair-one-side', 'La contre-passation n° { $number } n’a pas été appariée.', {
				number: numero,
			}),
		ligne: (numero, motif) =>
			i18nMsg('vat-recoding-report-entry', 'Écriture n° { $number } : { $reason }', { number: numero, reason: motif }),
		rejeu: () => i18nMsg('vat-recoding-report-replay', 'Confirmer et réessayer'),
	};

	function info(entryId: number): InfoEcriture | null {
		const e = entries.find((x) => x.entryId === entryId);
		if (!e) return null;
		const pid = partenaireDe(e);
		return {
			numero: e.entryNumber,
			date: e.entryDate,
			partenaire: pid === null ? null : { id: pid, numero: e.reversedByEntryNumber ?? e.reversesEntryNumber },
		};
	}

	function apparier() {
		if (chargement || ctx.envoiEnCours || cochesEffectives.size === 0) return;
		const apercu = entries;
		const lots = corpsAppariement(new Set(cochesEffectives), apercu);
		const envoyees = new Set(lots.flatMap((l) => l.entries.map((x) => x.entryId)));
		const aConfirmer = apercu.filter((e) => envoyees.has(e.entryId) && etats.get(e.entryId)?.accuse);
		let accuse: DemandeApplication['accuse'] = null;
		if (aConfirmer.length > 0) {
			const dates = aConfirmer.map((e) => e.entryDate).sort();
			const bornes = aConfirmer
				.map((e) => e.vatAttributes.cause?.details?.through)
				.filter((d): d is string => typeof d === 'string')
				.sort();
			accuse = { nombre: aConfirmer.length, borne: bornes[bornes.length - 1] ?? null, du: dates[0], au: dates[dates.length - 1] };
		}
		const demande: DemandeApplication<CorpsAppariement> = {
			lots,
			accuse,
			// Le refus `VAT_PAIRING_NO_LONGER_MATCHES` est adapté au rang de l'aperçu envoyé.
			envoyer: (corps) => applyVatPairings(corps).then((r) => adapterReponse(r, apercu)),
			info,
			libelles,
			avertir: avertissementAppariement,
			relire,
		};
		void ctx.appliquer('appariement', demande);
	}
</script>

<div class="space-y-4">
	<form
		class="space-y-3 rounded-lg border p-4"
		onsubmit={(ev) => {
			ev.preventDefault();
			afficher();
		}}
		data-testid="vat-recoding-pairing-filters"
	>
		<VatRecodingPeriodFilter
			periode={ctx.periode}
			{refusBorne}
			sansAnnee={page !== null && page.firstAssessedYear === null}
			onBorne={() => (refusBorne = null)}
			disabled={chargement}
			prefixe="vat-recoding-pairing"
		/>

		<Button
			type="submit"
			disabled={chargement || ctx.envoiEnCours || !ctx.periode.from || !ctx.periode.to}
			data-testid="vat-recoding-pairing-show"
		>
			{i18nMsg('vat-recoding-show', 'Afficher')}
		</Button>

		{#if erreur !== null}
			<p class="text-sm text-destructive" role="alert" data-testid="vat-recoding-pairing-error">{erreur}</p>
		{/if}
	</form>

	{#if page !== null && page.firstAssessedYear !== null}
		<p class="text-sm" data-testid="vat-recoding-pairing-total">
			{i18nMsg('vat-recoding-pairing-total', 'Lignes de TVA sans code dans cette période : { $n }', {
				n: page.totals.vatLinesToPair,
			})}
		</p>

		{#if codesEnEchec}
			<p class="text-sm" role="status" data-testid="vat-recoding-pairing-codes-unavailable">
				{i18nMsg(
					'vat-recoding-pairing-codes-unavailable',
					'Les libellés des codes n’ont pas pu être lus : les identifiants sont affichés.',
				)}
			</p>
		{/if}

		{#if entries.length === 0}
			<p class="text-sm" data-testid="vat-recoding-pairing-empty">
				{i18nMsg('vat-recoding-pairing-empty', 'Aucune écriture à apparier sur cette page.')}
			</p>
		{:else}
			<div class="flex flex-wrap items-center gap-3">
				<label class="flex items-center gap-2 text-sm">
					<input type="checkbox" bind:checked={masquerSansProposition} data-testid="vat-recoding-pairing-hide-empty" />
					{i18nMsg('vat-recoding-pairing-hide-empty', 'Masquer les écritures sans proposition (page courante)')}
				</label>
				<Button
					variant="outline"
					size="sm"
					onclick={toutSelectionner}
					disabled={ctx.envoiEnCours}
					data-testid="vat-recoding-pairing-select-all"
				>
					{i18nMsg('vat-recoding-select-all', 'Tout sélectionner sur la page')}
				</Button>
				<p class="text-sm" aria-live="polite" data-testid="vat-recoding-pairing-counter">
					{i18nMsg(
						'vat-recoding-pairing-counter',
						'Liens sélectionnés : { $links } · écritures : { $entries } · dont avec avertissement : { $warned }',
						{ links: compteur.liens, entries: compteur.ecritures, warned: compteur.avecAvertissement },
					)}
				</p>
				<Button
					onclick={apparier}
					disabled={chargement || ctx.envoiEnCours || cochesEffectives.size === 0}
					data-testid="vat-recoding-pairing-apply"
				>
					{i18nMsg('vat-recoding-pairing-apply', 'Apparier la sélection')}
				</Button>
			</div>

			<div class="space-y-3">
				{#each vues as e (e.entryId)}
					<VatPairingEntry
						{e}
						etat={etats.get(e.entryId) ?? etatEcriture(e, role)}
						{role}
						coches={cochesEffectives}
						chargeur={ctx.codes.pour(e.entryDate)}
						jumelleManquante={jumelleManquante(e)}
						onCocher={(p, c) => cocher(e, p, c)}
					/>
				{/each}
			</div>
		{/if}

		<VatRecodingPager
			aPrecedente={pile.length > 1}
			aSuivante={page.nextCursor !== null}
			{limit}
			selectionNonVide={cochesEffectives.size > 0}
			disabled={chargement || ctx.envoiEnCours}
			onPrecedente={precedente}
			onSuivante={suivante}
			onLimit={changerLimit}
			prefixe="vat-recoding-pairing"
		/>
	{/if}
</div>
