<!--
  Story 82-3c (AC-2 à AC-4, AC-7) — l'onglet « Lignes sans code » : la période (pièce de la
  coque, partagée), les comptes (propres à l'onglet), « Afficher », le total du filtre, l'aperçu
  écriture par écriture, la sélection par page, le compteur et « Recoder la sélection », qui
  confie l'envoi à la coque (accusé, lots, compte rendu, relecture).

  La sélection est **par page** et **conservée** jusqu'à la fin du compte rendu ; les cases
  sont **décochées au départ** (C-82-3c-7) : un code n'est posé que sur confirmation.
-->
<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { SvelteMap, SvelteSet } from 'svelte/reactivity';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { authState } from '$lib/app/stores/auth.svelte';
	// fx-filtre-comptes : exempté — le recodage porte sur des écritures passées : les lignes d'un
	// compte en devise se recodent comme les autres, et le type d'un compte (sélecteur de code) se
	// lit dans la liste entière.
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { isVatAccountRole } from '$lib/features/journal-entries/vat-lines';
	import { applyRecoding, listRecodingLines } from './vat-recoding.api';
	import {
		caseActivable,
		compteurDeSelection,
		corpsApplication,
		etatEcriture,
		lignesAPropager,
		partenaireDe,
		type RoleRecodage,
	} from './vat-recoding';
	import type { DemandeApplication, LibellesRapport, ProprietesOnglet } from './vat-recoding-ecran';
	import type { InfoEcriture } from './vat-recoding-envoi';
	import { MAX_COMPTES_FILTRE, type EcritureRecodage, type LigneRecodage, type PageRecodage } from './vat-recoding.types';
	import VatRecodingPeriodFilter from './VatRecodingPeriodFilter.svelte';
	import VatRecodingPager from './VatRecodingPager.svelte';
	import VatRecodingEntry from './VatRecodingEntry.svelte';

	let { ctx, remise }: ProprietesOnglet = $props();

	const role: RoleRecodage = authState.currentUser?.role === 'Admin' ? 'Admin' : 'Comptable';

	// ── Comptes ────────────────────────────────────────────────────────────────────────
	let tousLesComptes = $state<AccountResponse[]>([]);
	let comptesEnEchec = $state(false);
	let recherche = $state('');
	const comptesCoches = new SvelteSet<number>();

	onMount(() => {
		fetchAccounts(true)
			.then((a) => (tousLesComptes = a))
			.catch(() => (comptesEnEchec = true));
	});

	/** Tous les comptes par identifiant (type et défaut d'une ligne, liste entière). */
	const comptesParId = $derived(new Map(tousLesComptes.map((a) => [a.id, a])));
	/** Les comptes offerts au filtre : imputables, hors rôle de TVA, archivés compris. */
	const comptesOfferts = $derived(tousLesComptes.filter((a) => a.postable && !isVatAccountRole(a.role)));
	const comptesVus = $derived.by(() => {
		const q = recherche.trim().toLowerCase();
		if (q === '') return comptesOfferts;
		return comptesOfferts.filter((a) => a.number.toLowerCase().includes(q) || a.name.toLowerCase().includes(q));
	});
	const borneComptesAtteinte = $derived(comptesCoches.size >= MAX_COMPTES_FILTRE);

	// ── Page ───────────────────────────────────────────────────────────────────────────
	let page = $state<PageRecodage | null>(null);
	let chargement = $state(false);
	let erreur = $state<string | null>(null);
	let refusBorne = $state<number | null>(null);
	/** Pile des curseurs : le dernier est celui de la page affichée (`null` : la première). */
	let pile = $state<(string | null)[]>([]);
	/** La taille de la page affichée (posée seulement quand son chargement a réussi). */
	let limit = $state(50);

	/**
	 * Le filtre de la page affichée, pris à « Afficher » ou au choix de la taille de page :
	 * page suivante, précédente et relecture le réemploient, pour que le curseur (non lié au
	 * filtre côté serveur) désigne toujours une page de **ce** filtre, même si les dates ou les
	 * comptes ont été changés depuis sans « Afficher ». Non réactif : rien ne s'affiche de lui.
	 */
	interface FiltreAffiche {
		from: string;
		to: string;
		accountIds: number[] | undefined;
		limit: number;
	}
	let filtreAffiche: FiltreAffiche | null = null;

	const choix = new SvelteMap<number, number | null>();
	const coches = new SvelteSet<number>();

	const entries = $derived(page?.entries ?? []);
	const etats = $derived(new Map(entries.map((e) => [e.entryId, etatEcriture(e, role, choix)])));

	function codesPrets(date: string): boolean {
		return ctx.reglagesLus && ctx.codes.pour(date).etat === 'loaded';
	}

	/** Les cases cochées qui sont encore activables : seules elles comptent et partent. */
	const cochesEffectives = $derived.by(() => {
		const out = new Set<number>();
		for (const e of entries) {
			const etat = etats.get(e.entryId);
			if (!etat) continue;
			const prets = codesPrets(e.entryDate);
			for (const l of e.lines) {
				if (coches.has(l.lineId) && caseActivable(e, l, etat, choix, prets)) out.add(l.lineId);
			}
		}
		return out;
	});
	const compteur = $derived(compteurDeSelection({ coches: cochesEffectives, choix }, entries));

	function viderSelection() {
		coches.clear();
		choix.clear();
	}

	// La coque vide les résultats de l'onglet après une application dans un autre.
	let derniereRemise = untrack(() => remise);
	$effect(() => {
		if (remise !== derniereRemise) {
			derniereRemise = remise;
			page = null;
			pile = [];
			filtreAffiche = null;
			viderSelection();
		}
	});

	/** Vide la page affichée et son filtre (refus de borne : l'ancienne page ne vaut plus). */
	function oublierPage(remplacement: PageRecodage | null) {
		page = remplacement;
		pile = [];
		filtreAffiche = null;
		viderSelection();
	}

	/**
	 * Charge la page de `filtre` au `curseur` ; `pileApres` est la pile des curseurs de cette
	 * page. Le filtre, la pile et la taille ne sont posés **qu'après le succès** : un échec
	 * laisse la page affichée, sa pile et son filtre tels quels.
	 */
	async function charger(filtre: FiltreAffiche, curseur: string | null, pileApres: (string | null)[]) {
		if (chargement) return;
		chargement = true;
		erreur = null;
		try {
			const p = await listRecodingLines({
				from: filtre.from,
				to: filtre.to,
				accountIds: filtre.accountIds,
				cursor: curseur,
				limit: filtre.limit,
			});
			// Un chargeur par date distincte de la page, lancé ici (script), non au rendu.
			for (const e of p.entries) ctx.codes.pour(e.entryDate);
			viderSelection();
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
						? { firstAssessedYear: null, totals: { linesWithoutCode: 0 }, entries: [], nextCursor: null }
						: null,
				);
			} else {
				erreur = errorMessageOf(err);
			}
		} finally {
			chargement = false;
		}
	}

	/** Le filtre tel qu'il est saisi, à la taille `n`. */
	function filtreSaisi(n: number): FiltreAffiche {
		return {
			from: ctx.periode.from,
			to: ctx.periode.to,
			accountIds: comptesCoches.size > 0 ? [...comptesCoches] : undefined,
			limit: n,
		};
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

	/** Une autre taille de page : la première page du filtre **affiché**, à cette taille. */
	function changerLimit(n: number) {
		const base = filtreAffiche ?? filtreSaisi(n);
		void charger({ ...base, limit: n }, null, [null]);
	}

	/** Relit la page affichée, avec son filtre et son curseur (après une application). */
	function relire(): Promise<void> {
		if (filtreAffiche === null) return Promise.resolve();
		return charger(filtreAffiche, pile[pile.length - 1] ?? null, pile);
	}

	// ── Sélection ──────────────────────────────────────────────────────────────────────
	function cocher(e: EcritureRecodage, l: LigneRecodage, coche: boolean) {
		if (!coche) {
			coches.delete(l.lineId);
			return;
		}
		coches.add(l.lineId);
		for (const id of lignesAPropager(e, entries, role, choix, codesPrets)) coches.add(id);
	}

	function choisir(e: EcritureRecodage, l: LigneRecodage, id: number | null) {
		choix.set(l.lineId, id);
		if (id === null) {
			coches.delete(l.lineId);
			return;
		}
		const etat = etatEcriture(e, role, choix);
		if (caseActivable(e, l, etat, choix, codesPrets(e.entryDate))) cocher(e, l, true);
	}

	function toutSelectionner() {
		for (const e of entries) {
			const etat = etats.get(e.entryId);
			if (!etat) continue;
			const prets = codesPrets(e.entryDate);
			for (const l of e.lines) if (caseActivable(e, l, etat, choix, prets)) coches.add(l.lineId);
		}
	}

	// ── Envoi ──────────────────────────────────────────────────────────────────────────
	const libelles: LibellesRapport = {
		reussies: (n) => i18nMsg('vat-recoding-report-recoded', 'Écritures recodées : { $n }', { n }),
		refusees: (n) => i18nMsg('vat-recoding-report-refused-count', 'refusées : { $n }', { n }),
		paireUnCote: (numero) =>
			i18nMsg('vat-recoding-report-pair-one-side', 'La contre-passation n° { $number } n’a pas été recodée.', {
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

	function recoder() {
		if (chargement || ctx.envoiEnCours || cochesEffectives.size === 0) return;
		const selection = { coches: new Set(cochesEffectives), choix: new Map(choix) };
		const lots = corpsApplication(selection, entries);
		const envoyees = new Set(lots.flatMap((l) => l.entries.map((x) => x.entryId)));
		const aConfirmer = entries.filter((e) => envoyees.has(e.entryId) && etats.get(e.entryId)?.accuse);
		let accuse: DemandeApplication['accuse'] = null;
		if (aConfirmer.length > 0) {
			const dates = aConfirmer.map((e) => e.entryDate).sort();
			const bornes = aConfirmer
				.map((e) => e.vatAttributes.cause?.details?.through)
				.filter((d): d is string => typeof d === 'string')
				.sort();
			accuse = { nombre: aConfirmer.length, borne: bornes[bornes.length - 1] ?? null, du: dates[0], au: dates[dates.length - 1] };
		}
		void ctx.appliquer('lignes', { lots, accuse, envoyer: applyRecoding, info, libelles, relire });
	}
</script>

<div class="space-y-4">
	<form
		class="space-y-3 rounded-lg border p-4"
		onsubmit={(ev) => {
			ev.preventDefault();
			afficher();
		}}
		data-testid="vat-recoding-filters"
	>
		<VatRecodingPeriodFilter
			periode={ctx.periode}
			{refusBorne}
			sansAnnee={page !== null && page.firstAssessedYear === null}
			onBorne={() => (refusBorne = null)}
			disabled={chargement}
		/>

		<fieldset class="space-y-2">
			<legend class="text-sm font-medium">
				{i18nMsg('vat-recoding-accounts', 'Comptes (aucun coché : les comptes qui portent un code par défaut)')}
			</legend>
			<Input
				type="search"
				bind:value={recherche}
				placeholder={i18nMsg('vat-recoding-accounts-search', 'Rechercher un compte (nom ou numéro)')}
				aria-label={i18nMsg('vat-recoding-accounts-search', 'Rechercher un compte (nom ou numéro)')}
				data-testid="vat-recoding-accounts-search"
			/>
			{#if comptesEnEchec}
				<p class="text-sm text-destructive" role="alert">
					{i18nMsg('vat-recoding-accounts-error', 'Les comptes n’ont pas pu être chargés.')}
				</p>
			{/if}
			{#if borneComptesAtteinte}
				<p class="text-sm" role="status" data-testid="vat-recoding-accounts-max">
					{i18nMsg('vat-recoding-accounts-max', '{ $max } comptes au plus.', { max: MAX_COMPTES_FILTRE })}
				</p>
			{/if}
			<div class="max-h-48 overflow-y-auto rounded border p-2 text-sm" data-testid="vat-recoding-accounts">
				{#each comptesVus as a (a.id)}
					<label class="flex items-center gap-2">
						<input
							type="checkbox"
							checked={comptesCoches.has(a.id)}
							disabled={!comptesCoches.has(a.id) && borneComptesAtteinte}
							onchange={(ev) =>
								(ev.currentTarget as HTMLInputElement).checked ? comptesCoches.add(a.id) : comptesCoches.delete(a.id)}
							data-testid="vat-recoding-account-{a.id}"
						/>
						<span>{a.number} {a.name}</span>
						{#if !a.active}
							<span class="text-xs text-text-muted">{i18nMsg('vat-recoding-account-archived', 'archivé')}</span>
						{/if}
					</label>
				{/each}
			</div>
		</fieldset>

		<!-- Désactivé pendant un envoi : une autre page remplacerait celle dont le compte rendu lit
		     les numéros d'écriture. -->
		<Button
			type="submit"
			disabled={chargement || ctx.envoiEnCours || !ctx.periode.from || !ctx.periode.to}
			data-testid="vat-recoding-show"
		>
			{i18nMsg('vat-recoding-show', 'Afficher')}
		</Button>

		{#if erreur !== null}
			<p class="text-sm text-destructive" role="alert" data-testid="vat-recoding-error">{erreur}</p>
		{/if}
	</form>

	{#if page !== null && page.firstAssessedYear !== null}
		<p class="text-sm" data-testid="vat-recoding-total">
			{i18nMsg('vat-recoding-total', 'Lignes sans code dans cette période : { $n }', { n: page.totals.linesWithoutCode })}
		</p>

		{#if entries.length === 0}
			<p class="text-sm" data-testid="vat-recoding-empty">
				{i18nMsg('vat-recoding-empty', 'Aucune écriture à recoder sur cette page.')}
				<a class="text-primary underline" href="/accounts/vat-defaults" data-testid="vat-recoding-defaults-link">
					{i18nMsg('vat-recoding-defaults-link', 'Proposer les codes par défaut des comptes')}
				</a>
			</p>
		{:else}
			<div class="flex flex-wrap items-center gap-3">
				<Button variant="outline" size="sm" onclick={toutSelectionner} disabled={ctx.envoiEnCours} data-testid="vat-recoding-select-all">
					{i18nMsg('vat-recoding-select-all', 'Tout sélectionner sur la page')}
				</Button>
				<p class="text-sm" aria-live="polite" data-testid="vat-recoding-counter">
					{i18nMsg(
						'vat-recoding-counter',
						'Lignes sélectionnées : { $lines } · écritures : { $entries } · dont avec avertissement : { $warned }',
						{ lines: compteur.lignes, entries: compteur.ecritures, warned: compteur.avecAvertissement },
					)}
				</p>
				<!-- Désactivé pendant un chargement : la relecture qui suit l'application serait
				     ignorée (`charger` ne relit pas pendant un autre chargement). -->
				<Button
					onclick={recoder}
					disabled={chargement || ctx.envoiEnCours || cochesEffectives.size === 0}
					data-testid="vat-recoding-apply"
				>
					{i18nMsg('vat-recoding-apply', 'Recoder la sélection')}
				</Button>
			</div>

			<div class="space-y-3">
				{#each entries as e (e.entryId)}
					{@const etat = etats.get(e.entryId) ?? etatEcriture(e, role, choix)}
					{@const pid = partenaireDe(e)}
					{@const autre = pid === null ? undefined : entries.find((x) => x.entryId === pid)}
					<VatRecodingEntry
						{e}
						{etat}
						{role}
						{choix}
						coches={cochesEffectives}
						chargeur={ctx.codes.pour(e.entryDate)}
						methode={ctx.methodeALaDate(e.entryDate)}
						reglagesLus={ctx.reglagesLus}
						comptes={comptesParId}
						partenaireSelectionnable={autre !== undefined && (etats.get(autre.entryId)?.selectionnable ?? false)}
						onCocher={(l, c) => cocher(e, l, c)}
						onChoisir={(l, id) => choisir(e, l, id)}
						onReessayer={() => ctx.codes.reessayer(e.entryDate)}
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
		/>
	{/if}
</div>
