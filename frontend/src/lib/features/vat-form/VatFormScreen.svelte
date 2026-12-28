<!--
  Story 83-2b (AC-2 à AC-11) — l'écran *Mensuel → Décompte TVA* : le choix de l'année et de la
  période, l'en-tête, le formulaire de l'AFC rempli depuis les livres (trois sections, comme au
  PDF), les avertissements, le détail d'un chiffre, les lignes non comptées et les exports.

  **L'état vit dans l'adresse** (`year`, `period`, `box`, `rate`, `vat-form-url.ts`), patron de la
  page des Rapports : l'écran écrit l'adresse à ses gestes et l'applique à chaque changement
  (chargement, Retour, lien). Le formulaire se relit à chaque changement du couple (année,
  période), et seulement alors : chaque lecture de `…/form` écrit une trace `report.generated`
  (C-2-35). Une réponse qui ne correspond plus à l'état courant est ignorée, et tout chemin qui quitte le couple sans le lire
  oublie la dernière lecture demandée (le Retour relit alors la période) ; la recherche de la
  période par défaut (adresse sans `year`) se garde par un jeton que tout choix invalide.

  Aucun calcul hors des sommes de contrôle du détail ; aucun numéro de chiffre écrit ici : les
  lignes viennent de la réponse, les totaux et les bornes des constantes de `vat-form-labels.ts`.
-->
<script lang="ts">
	import { PageHeader } from '$lib/components/ui/page-header';
	import { onMount, tick, untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import { considerationLabel, periodicityLabel } from '$lib/features/vat-settings/vat-settings-labels';
	import VatFormWarnings from './VatFormWarnings.svelte';
	import VatFormBoxDetail, { detailTarget } from './VatFormBoxDetail.svelte';
	import VatFormUncodedDocuments from './VatFormUncodedDocuments.svelte';
	import VatFormUncounted from './VatFormUncounted.svelte';
	import VatFormNonDeductible from './VatFormNonDeductible.svelte';
	import VatConcordanceSection from './VatConcordanceSection.svelte';
	import VatFormXmlExport from './VatFormXmlExport.svelte';
	import VatFormFigures from './VatFormFigures.svelte';
	import VatFilingSection from '$lib/features/vat-returns/VatFilingSection.svelte';
	import VatModeTransitionPanel from '$lib/features/vat-mode-transition/VatModeTransitionPanel.svelte';
	import { getVatReturn } from '$lib/features/vat-returns/vat-returns.api';
	import { downloadVatForm, getVatForm, getVatPeriods } from './vat-form.api';
	import { buildVatFormSearch, parseVatFormUrl, rateEquals, type VatFormUrlState } from './vat-form-url';
	import { vatFormBlockingCauses, vatFormPeriodLabel, vatFormUnavailableLabel } from './vat-form-labels';
	import VatFormActivityShares from './VatFormActivityShares.svelte';
	import type { VatForm, VatFormExportFormat, VatPeriodListItem, VatPeriodsResponse } from './vat-form.types';

	interface Props {
		/** L'utilisateur est Administrateur : le lien vers *Paramètres → TVA* lui est rendu. */
		isAdmin: boolean;
		/** Le jour de Zurich (`AAAA-MM-JJ`) ; donné par les tests. */
		today?: string;
	}

	let { isAdmin, today = todayInZurich() }: Props = $props();

	// ---------------------------------------------------------------- état

	/** Les années réglées, décroissantes ; `null` avant la lecture des réglages. */
	let years = $state<number[] | null>(null);
	let settingsError = $state<string | null>(null);
	/** Les listes de périodes lues, par année (lecture sans trace : gardées). */
	let periodLists = $state<Record<number, VatPeriodsResponse>>({});
	let listErrors = $state<Record<number, string>>({});
	/** L'état appliqué depuis l'adresse. */
	let year = $state<number | null>(null);
	let period = $state<number | null>(null);
	let box = $state<number | null>(null);
	let rate = $state<string | null>(null);
	/** Story 86-5b (AC-7) — l'activité du détail ouvert (ligne par activité), ou `null`. */
	let activity = $state<number | null>(null);
	/** Story 84-4b (AC-14) — la version de décompte lue (`returnId`), ou `null`. */
	let returnId = $state<number | null>(null);
	/** Story 84-4b (AC-14) — `returnId` seul : la version introuvable. */
	let returnIdError = $state<string | null>(null);
	/** Story 87-3b (revue P1, L-2) — relectures croisées du panneau de transition et de la section de dépôt. */
	let transitionLecture = $state(0);
	let depotLecture = $state(0);
	/** Recherche de la période par défaut en cours, et son erreur. */
	let searching = $state(false);
	let searchError = $state<string | null>(null);
	let searchToken: object | null = null;

	type FormState =
		| { key: string; status: 'loading' }
		| { key: string; status: 'ok'; form: VatForm }
		| { key: string; status: 'unavailable'; reason: string; method: string | null }
		| { key: string; status: 'error'; message: string };
	let formState = $state<FormState | null>(null);
	/** Le couple de la dernière lecture demandée de `…/form`. */
	let requestedKey: string | null = null;
	/** Le jeton de la dernière lecture lancée : deux lectures du même couple se distinguent par lui. */
	let readToken: object | null = null;

	let uncountedOpen = $state(false);
	/**
	 * L'export en vol, avec la période (`key`) qu'il exporte. Story 83-6 (solde, 83-2b P3-L2) : il ne grise
	 * que les boutons de SA période — un changement de période les rend aussitôt ; sa fin ne libère que lui
	 * (identité de l'objet), jamais un export lancé depuis sur la nouvelle période.
	 */
	// `$state.raw` : l'objet n'est pas mandaté (proxy), l'identité `exporting === moi` tient.
	let exporting = $state.raw<{ key: string | null } | null>(null);
	let exportError = $state<string | null>(null);

	const listInFlight = new Map<number, Promise<VatPeriodsResponse>>();

	function cle(y: number | null, p: number | null): string | null {
		return y !== null && p !== null ? `${y}/${p}` : null;
	}

	// ---------------------------------------------------------------- dérivés

	const list = $derived(year !== null ? periodLists[year] : undefined);
	const listError = $derived(year !== null ? listErrors[year] : undefined);
	const periodInfo = $derived(list?.periods.find((p) => p.number === period));
	const currentKey = $derived(cle(year, period));
	const shown = $derived(formState !== null && formState.key === currentKey ? formState : null);
	const form = $derived(shown?.status === 'ok' ? shown.form : null);
	const target = $derived(form && box !== null ? detailTarget(form, box, rate, activity) : null);
	const provisional = $derived(form ? form.period.provisional : (periodInfo?.provisional ?? false));
	const exportable = $derived(form !== null && (exporting === null || exporting.key !== currentKey));

	// ---------------------------------------------------------------- lectures

	/** La liste des périodes d'une année, gardée ; une lecture en vol est partagée. */
	function loadList(y: number): Promise<VatPeriodsResponse> {
		const deja = periodLists[y];
		if (deja) return Promise.resolve(deja);
		let p = listInFlight.get(y);
		if (!p) {
			p = getVatPeriods(y).then(
				(r) => {
					listInFlight.delete(y);
					periodLists[y] = r;
					return r;
				},
				(e) => {
					listInFlight.delete(y);
					throw e;
				},
			);
			listInFlight.set(y, p);
		}
		return p;
	}

	function fetchForm(y: number, n: number): void {
		const key = `${y}/${n}`;
		requestedKey = key;
		const token = {};
		readToken = token;
		formState = { key, status: 'loading' };
		uncountedOpen = false;
		exportError = null;
		getVatForm(y, n).then(
			(f) => {
				if (cle(year, period) !== key || requestedKey !== key || readToken !== token) return;
				formState = { key, status: 'ok', form: f };
				retirerUnDetailInvalide();
			},
			(e: unknown) => {
				if (cle(year, period) !== key || requestedKey !== key || readToken !== token) return;
				if (isApiError(e) && e.status === 409 && e.code === 'VAT_FORM_UNAVAILABLE') {
					const d = (e.details ?? {}) as Record<string, unknown>;
					formState = {
						key,
						status: 'unavailable',
						reason: typeof d.reason === 'string' ? d.reason : '',
						method: typeof d.method === 'string' ? d.method : null,
					};
				} else if (isApiError(e) && e.status === 404 && e.code === 'VAT_PERIOD_NOT_FOUND') {
					requestedKey = null;
					const l = periodLists[y];
					const repli = l ? defaultPeriodOfYear(l) : n;
					if (l && repli !== n) {
						formState = null;
						write({ year: y, period: repli, box: null, rate: null }, true);
					} else {
						// La liste et la route se contredisent sur cette période : pas de boucle, une erreur.
						formState = { key, status: 'error', message: errorMessageOf(e) };
					}
				} else {
					formState = { key, status: 'error', message: errorMessageOf(e) };
				}
			},
		);
	}

	// ---------------------------------------------------------------- règles du défaut (AC-3)

	/** La plus récente des périodes (numéro le plus grand), ou `undefined`. */
	function plusRecente(periods: readonly VatPeriodListItem[]): VatPeriodListItem | undefined {
		return periods.reduce<VatPeriodListItem | undefined>((a, p) => (!a || p.number > a.number ? p : a), undefined);
	}

	/** Les périodes commencées au jour de Zurich. */
	function commencees(periods: readonly VatPeriodListItem[]): VatPeriodListItem[] {
		return periods.filter((p) => p.calendarFrom <= today);
	}

	function close(l: VatPeriodsResponse): VatPeriodListItem | undefined {
		return plusRecente(l.periods.filter((p) => p.available && !p.provisional));
	}

	/** La plus récente période provisoire disponible **commencée** (une période future n'est pas choisie). */
	function provisoire(l: VatPeriodsResponse): VatPeriodListItem | undefined {
		return plusRecente(commencees(l.periods).filter((p) => p.available));
	}

	/** La dernière période commencée, sinon la première. */
	function derniereCommencee(l: VatPeriodsResponse): number {
		return plusRecente(commencees(l.periods))?.number ?? l.periods[0]?.number ?? 1;
	}

	/** La période par défaut d'une année (règle de l'AC-3 restreinte à elle). */
	function defaultPeriodOfYear(l: VatPeriodsResponse): number {
		return (close(l) ?? provisoire(l))?.number ?? derniereCommencee(l);
	}

	/** La recherche de la période par défaut, année par année, sans `year` dans l'adresse. */
	async function startDefaultSearch(annees: readonly number[]): Promise<void> {
		const token = {};
		searchToken = token;
		searching = true;
		searchError = null;
		year = null;
		period = null;
		box = null;
		rate = null;
		activity = null;
		let repli: { year: number; period: number } | null = null;
		for (const y of annees) {
			let l: VatPeriodsResponse;
			try {
				l = await loadList(y);
			} catch (e) {
				if (searchToken !== token) return;
				searchToken = null;
				searching = false;
				searchError = errorMessageOf(e);
				return;
			}
			if (searchToken !== token) return;
			const c = close(l);
			if (c) return finirRecherche(token, y, c.number);
			if (!repli) {
				const p = provisoire(l);
				if (p) repli = { year: y, period: p.number };
			}
		}
		if (repli) return finirRecherche(token, repli.year, repli.period);
		const annee = annees.find((y) => y <= Number(today.slice(0, 4))) ?? annees[0];
		const l = periodLists[annee];
		finirRecherche(token, annee, l ? derniereCommencee(l) : 1);
	}

	function finirRecherche(token: object, y: number, n: number): void {
		if (searchToken !== token) return;
		searchToken = null;
		searching = false;
		write({ year: y, period: n, box: null, rate: null }, true);
	}

	// ---------------------------------------------------------------- adresse

	/** Écrit l'adresse d'un geste : `replace` faux empile une entrée d'historique. */
	function write(state: VatFormUrlState, replace: boolean): void {
		const search = buildVatFormSearch(state);
		if (page.url.search.replace(/^\?/, '') === search) return;
		void goto(search ? `?${search}` : page.url.pathname, { replaceState: replace, keepFocus: true, noScroll: true });
	}

	/** Retire de l'adresse un `box`/`rate` qui ne désigne aucun chiffre du formulaire affiché. */
	function retirerUnDetailInvalide(): void {
		if (box === null || !form) return;
		if (!detailTarget(form, box, rate, activity)) write({ year, period, box: null, rate: null }, true);
	}

	/**
	 * Story 84-4b (AC-14) — `/vat?returnId=<id>` seul (lien de la fiche d'écriture) : l'écran lit la
	 * version, en déduit l'année et la période (aucune pour une concordance, période 0) et les écrit
	 * dans l'adresse sans entrée d'historique en plus ; la section décide ensuite de la vue.
	 */
	let resolving: number | null = null;
	function resolveReturnId(id: number): void {
		if (resolving === id) return;
		resolving = id;
		returnIdError = null;
		getVatReturn(id).then(
			(d) => {
				if (resolving !== id) return;
				resolving = null;
				write({ year: d.year, period: d.period > 0 ? d.period : null, box: null, rate: null, returnId: id }, true);
			},
			(e: unknown) => {
				if (resolving !== id) return;
				resolving = null;
				returnIdError = errorMessageOf(e);
				write({ year: null, period: null, box: null, rate: null }, true);
			},
		);
	}

	/** Écrit `returnId` dans l'adresse courante (la section de 84-3b le décide). */
	function writeReturnId(id: number | null, replace: boolean): void {
		write({ year, period, box, rate, activity, returnId: id }, replace);
	}

	/** Applique l'adresse (chargement, Retour, lien, ou geste de l'écran). */
	function applyUrl(sp: URLSearchParams): void {
		const annees = years;
		if (annees === null || annees.length === 0) return;
		const p = parseVatFormUrl(sp);
		returnId = p.returnId ?? null;
		if (p.year === null && returnId !== null) {
			resolveReturnId(returnId);
			return;
		}
		// `returnId` d'une concordance : l'année seule, sans période par défaut.
		if (p.year !== null && p.period === null && returnId !== null && annees.includes(p.year)) {
			searchToken = null;
			searching = false;
			year = p.year;
			period = null;
			box = null;
			rate = null;
			activity = null;
			requestedKey = null;
			if (!periodLists[p.year]) void loadList(p.year).catch((e: unknown) => (listErrors[p.year as number] = errorMessageOf(e)));
			return;
		}
		if (p.year === null || !annees.includes(p.year)) {
			requestedKey = null;
			void startDefaultSearch(annees);
			return;
		}
		// Tout choix posé (par l'utilisateur ou par l'adresse) invalide la recherche du défaut.
		searchToken = null;
		searching = false;
		searchError = null;
		// L'erreur d'un export est celle d'une période : elle ne survit pas au changement du couple.
		if (cle(p.year, p.period) !== cle(year, period)) exportError = null;
		year = p.year;
		period = p.period;
		box = p.box;
		rate = p.rate;
		activity = p.activity ?? null;
		const l = periodLists[p.year];
		if (!l) {
			const y = p.year;
			requestedKey = null;
			delete listErrors[y];
			loadList(y).then(
				() => {
					// Réponse tardive du sélecteur : ignorée si l'année n'est plus celle de l'état.
					if (year === y) applyUrl(new URLSearchParams(page.url.search));
				},
				(e: unknown) => {
					listErrors[y] = errorMessageOf(e);
				},
			);
			return;
		}
		const info = l.periods.find((x) => x.number === p.period);
		if (!info) {
			requestedKey = null;
			write({ year: p.year, period: defaultPeriodOfYear(l), box: null, rate: null }, true);
			return;
		}
		if (!info.available) {
			requestedKey = null;
			if (p.box !== null) write({ year: p.year, period: p.period, box: null, rate: null }, true);
			return;
		}
		const key = `${p.year}/${p.period}`;
		if (requestedKey !== key) fetchForm(p.year, info.number);
		else retirerUnDetailInvalide();
	}

	let lastHandledKey: string | null = null;

	$effect(() => {
		const search = page.url.search.replace(/^\?/, '');
		const prets = years;
		untrack(() => {
			if (prets === null) return;
			if (search === lastHandledKey) return;
			lastHandledKey = search;
			applyUrl(new URLSearchParams(search));
		});
	});

	onMount(() => {
		getVatSettings().then(
			(r) => {
				years = [...new Set(r.years.map((y) => y.year))].sort((a, b) => b - a);
			},
			(e: unknown) => {
				settingsError = errorMessageOf(e);
			},
		);
	});

	// ---------------------------------------------------------------- gestes

	function onYearChange(e: Event): void {
		const y = Number((e.currentTarget as HTMLSelectElement).value);
		searchToken = null;
		write({ year: y, period: null, box: null, rate: null }, false);
	}

	function onPeriodChange(e: Event): void {
		const n = Number((e.currentTarget as HTMLSelectElement).value);
		write({ year, period: n, box: null, rate: null }, false);
	}

	function openDetail(b: number, r: string | null, a: number | null = null): void {
		write({ year, period, box: b, rate: r, activity: a }, false);
	}

	function closeDetail(): void {
		write({ year, period, box: null, rate: null }, false);
	}

	async function exporter(format: VatFormExportFormat): Promise<void> {
		if (year === null || period === null) return;
		const key = cle(year, period);
		const moi = { key };
		exporting = moi;
		exportError = null;
		try {
			await downloadVatForm(year, period, format);
		} catch (e) {
			// Un export dont le couple n'est plus courant n'écrit rien sur la période affichée.
			if (cle(year, period) === key) exportError = errorMessageOf(e);
		} finally {
			if (exporting === moi) exporting = null;
		}
	}

	// ---------------------------------------------------------------- rendu

	/** Ouvre la section des lignes non comptées, la fait défiler dans la vue et lui donne le focus. */
	async function showUncounted(): Promise<void> {
		uncountedOpen = true;
		await tick();
		const resume = document.querySelector<HTMLElement>('[data-testid="vat-form-uncounted"] > summary');
		resume?.scrollIntoView?.({ block: 'start' });
		resume?.focus?.();
	}

	function estOuvert(b: number, r: string | null, a: number | null = null): boolean {
		return box === b && rateEquals(rate, r) && activity === a;
	}

	function bornesInscrites(p: VatPeriodListItem | undefined): string | null {
		if (!p || p.from === null || p.till === null) return null;
		if (p.from === p.calendarFrom && p.till === p.calendarTill) return null;
		return `${formatSwissDate(p.from)} – ${formatSwissDate(p.till)}`;
	}

	function libelleDOption(p: VatPeriodListItem, l: VatPeriodsResponse): string {
		const nom = vatFormPeriodLabel(l.periodicity, p.number, l.year);
		return p.available || !p.unavailableReason ? nom : `${nom} — ${vatFormUnavailableLabel(p.unavailableReason)}`;
	}

	/** Le motif d'indisponibilité affiché : celui du refus, sinon celui de la liste. */
	const unavailable = $derived.by<{ reason: string; method: string | null } | null>(() => {
		if (periodInfo && !periodInfo.available) return { reason: periodInfo.unavailableReason ?? '', method: null };
		if (shown?.status === 'unavailable') return { reason: shown.reason, method: shown.method };
		return null;
	});

	/** Story 84-3b (AC-1, C-3b-9) — l'état du formulaire, lu par le bouton *Préparer le dépôt*. */
	const filingFormState = $derived({
		served: form !== null,
		blocking: form?.warnings.some((w) => w.blocking) ?? false,
		provisional,
		unavailableReason: unavailable?.reason ?? null,
		error: shown?.status === 'error',
		// Story 86-5b (AC-10) : les causes bloquantes, par la seule fonction qui les juge.
		blockingCauses: vatFormBlockingCauses(form?.warnings ?? []),
	});
</script>

<div class="space-y-4">
	<PageHeader title={i18nMsg('vat-form-title', 'Décompte TVA')} />

	{#if settingsError}
		<p class="text-destructive" role="alert" data-testid="vat-form-error">{settingsError}</p>
	{:else if years === null}
		<p data-testid="vat-form-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if years.length === 0}
		<div class="rounded border p-4" data-testid="vat-form-no-year">
			<p>
				{i18nMsg('vat-form-no-year', 'Aucune année n’est réglée dans les paramètres TVA : le décompte ne peut pas être établi.')}
			</p>
			{#if isAdmin}
				<p class="mt-2">
					<a class="text-primary underline" href="/settings/vat"
						>{i18nMsg('vat-form-no-year-link', 'Ouvrir Paramètres → TVA')}</a
					>
				</p>
			{:else}
				<p class="mt-2">
					{i18nMsg('vat-form-no-year-ask-admin', 'Demandez à l’administrateur de régler l’année dans Paramètres → TVA.')}
				</p>
			{/if}
		</div>
	{:else}
		<div class="flex flex-wrap items-end gap-4">
			<div class="flex flex-col gap-1">
				<label for="vat-form-year" class="text-sm font-medium">{i18nMsg('vat-form-year', 'Année')}</label>
				<select
					id="vat-form-year"
					class="rounded border px-2 py-1"
					data-testid="vat-form-year-select"
					value={year === null ? '' : String(year)}
					onchange={onYearChange}
				>
					{#if year === null}<option value="" disabled></option>{/if}
					{#each years as y (y)}
						<option value={String(y)}>{y}</option>
					{/each}
				</select>
			</div>
			<div class="flex flex-col gap-1">
				<label for="vat-form-period" class="text-sm font-medium">{i18nMsg('vat-form-period-label', 'Période')}</label>
				<select
					id="vat-form-period"
					class="rounded border px-2 py-1"
					data-testid="vat-form-period-select"
					value={period === null ? '' : String(period)}
					disabled={!list}
					onchange={onPeriodChange}
				>
					{#if !list || period === null}<option value="" disabled></option>{/if}
					{#if list}
						{#each list.periods as p (p.number)}
							<option value={String(p.number)} disabled={!p.available}>{libelleDOption(p, list)}</option>
						{/each}
					{/if}
				</select>
			</div>
		</div>

		{#if returnIdError}
			<!-- Story 84-4b (AC-14) : la version désignée par l'adresse est introuvable (message du serveur). -->
			<p class="text-destructive" role="alert" data-testid="vat-form-return-id-error">{returnIdError}</p>
		{/if}
		<!-- Story 87-3b (AC-5, sites 3 et 3 bis ; C-3b-2) : la transition du mode de décompte, à la
		     première période de l'année quelle que soit la périodicité, AVANT la section de dépôt et
		     hors du bloc de la période — visible même si la période est refusée ou en erreur. -->
		{#if year !== null && period === 1}
			<!-- Passée ici, la transition change le formulaire et la concordance de la période : relus. -->
			{#key transitionLecture}
				<VatModeTransitionPanel
					{year}
					context="return"
					onPosted={() => {
						// Revue P1 (L-2) : le formulaire, sa concordance et la section de dépôt (concordance
						// annuelle comprise) sont relus.
						if (year !== null) fetchForm(year, 1);
						depotLecture += 1;
					}}
				/>
			{/key}
		{/if}
		<!-- Story 84-3b (C-3b-1, C-3b-3) : le dépôt de l'année et de la période, hors de la branche du formulaire servi. -->
		{#if year !== null}
			{#key depotLecture}
				<VatFilingSection
					{year}
					{period}
					formState={filingFormState}
					onShowUncounted={showUncounted}
					{returnId}
					onReturnIdChange={writeReturnId}
					onChanged={() => (transitionLecture += 1)}
				/>
			{/key}
		{/if}

		{#if searchError}
			<p class="text-destructive" role="alert" data-testid="vat-form-error">{searchError}</p>
		{:else if listError}
			<p class="text-destructive" role="alert" data-testid="vat-form-error">{listError}</p>
		{:else if searching || (year !== null && !list)}
			<p data-testid="vat-form-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
		{:else if list && periodInfo && year !== null && period !== null}
			<h2 class="text-xl font-semibold" data-testid="vat-form-period-title">
				{vatFormPeriodLabel(list.periodicity, period, year)}{#if provisional && (periodInfo.available || form)}{' '}{i18nMsg(
						'vat-form-period-provisional-suffix',
						'(provisoire)',
					)}{/if}
			</h2>
			<!-- Story 86-5b (passe P2, M2) : la période du formulaire, à distinguer de l'année entière de la concordance annuelle. -->
			<p class="text-sm text-muted-foreground" data-testid="vat-form-period-dates">
				{i18nMsg('vat-form-period-dates', 'Période du { $from } au { $till }', {
					from: formatSwissDate(periodInfo.calendarFrom),
					till: formatSwissDate(periodInfo.calendarTill),
				})}
			</p>
			<div class="flex flex-wrap gap-x-6 gap-y-1 text-sm" data-testid="vat-form-header">
				<span
					><span class="text-muted-foreground">{i18nMsg('vat-form-header-method', 'Méthode :')}</span>
					{vatMethodLabel(list.method)}</span
				>
				<span>{periodicityLabel(list.periodicity)}</span>
				<span>{considerationLabel(list.consideration)}</span>
				{#if bornesInscrites(periodInfo)}
					<span
						><span class="text-muted-foreground"
							>{i18nMsg('vat-form-header-registered-days', 'Jours inscrits :')}</span
						>
						{bornesInscrites(periodInfo)}</span
					>
				{/if}
			</div>

			<div class="flex flex-wrap items-center gap-2">
				<button
					type="button"
					class="rounded border px-3 py-1 text-sm disabled:opacity-50"
					data-testid="vat-form-export-pdf"
					disabled={!exportable}
					onclick={() => exporter('pdf')}>{i18nMsg('vat-form-export-pdf', 'PDF')}</button
				>
				<button
					type="button"
					class="rounded border px-3 py-1 text-sm disabled:opacity-50"
					data-testid="vat-form-export-csv"
					disabled={!exportable}
					onclick={() => exporter('csv')}>{i18nMsg('vat-form-export-csv', 'CSV')}</button
				>
				<!-- 83-5b : bouton XML -->
				{#key `${year}/${period}`}
					<VatFormXmlExport {year} {period} {form} onShowUncounted={showUncounted} />
				{/key}
			</div>
			{#if exportError}
				<p class="text-destructive" role="alert" data-testid="vat-form-export-error">{exportError}</p>
			{/if}

			{#if unavailable}
				<div class="rounded border p-4" data-testid="vat-form-unavailable" data-reason={unavailable.reason}>
					<p class="font-medium">{vatFormUnavailableLabel(unavailable.reason)}</p>
					{#if unavailable.reason === 'method_not_served'}
						<p>{vatMethodLabel(unavailable.method ?? list.method)}</p>
						<p>{i18nMsg('vat-form-unavailable-later', 'Ce décompte n’est pas encore produit par Kesh.')}</p>
					{:else if unavailable.reason === 'consideration_not_served'}
						<!-- Seule la TDFN en contre-prestations reçues : le mode seul dirait le reçu indisponible. -->
						<p>{vatMethodLabel(list.method)}</p>
						<p>{considerationLabel(list.consideration)}</p>
						<p>{i18nMsg('vat-form-unavailable-later', 'Ce décompte n’est pas encore produit par Kesh.')}</p>
					{/if}
				</div>
			{:else if shown?.status === 'error'}
				<p class="text-destructive" role="alert" data-testid="vat-form-error">{shown.message}</p>
			{:else if form}
				<div data-testid="vat-form-view">
					{#if form.period.provisional}
						<p class="mb-4 rounded border border-warning bg-warning-soft p-3" role="status" data-testid="vat-form-provisional">
							{i18nMsg('vat-form-provisional', 'Provisoire — la période n’est pas terminée')}
						</p>
					{/if}

					<VatFormWarnings
						warnings={form.warnings}
						lines={form.lines}
						onShowUncounted={showUncounted}
						activities={form.suppliesPerActivity ?? []}
						method={form.method}
						{isAdmin}
						year={form.period.year}
					/>
					<VatFormUncodedDocuments documents={form.uncodedDocuments ?? []} />
					<!-- Story 86-5b (AC-9 (b)) : les parts des activités, hors du formulaire, pour une méthode simple. -->
					<VatFormActivityShares year={form.period.year} method={form.method} />

					{#if form.lines.length === 0}
						<p class="mb-4 text-sm" data-testid="vat-form-no-coded-line">
							{i18nMsg('vat-form-no-coded-line', 'Aucune ligne codée dans la période. Une écriture se compte au décompte dès qu’elle porte un code TVA.')}
						</p>
					{/if}

					<!-- Story 84-3b (C-3b-4) : les trois sections, extraites sans changement de comportement. -->
					<VatFormFigures
						figures={form.figures}
						suppliesPerRate={form.suppliesPerRate}
						suppliesPerActivity={form.suppliesPerActivity ?? []}
						method={form.method}
						acquisitions={form.acquisitions}
						totals={form.totals}
						roundPayableTo5ct={form.roundPayableTo5ct}
						interactive={true}
						isOpen={estOuvert}
						onOpenDetail={openDetail}
					>
						{#snippet afterTax()}
							<VatFormNonDeductible entries={form.nonDeductible} />
						{/snippet}
					</VatFormFigures>

					{#if box !== null && target}
						<VatFormBoxDetail {form} {box} {rate} {activity} onClose={closeDetail} />
					{/if}

					<VatFormUncounted {form} bind:open={uncountedOpen} />

					<VatConcordanceSection year={form.period.year} period={form.period.number} />
				</div>
			{:else}
				<p data-testid="vat-form-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
			{/if}
		{/if}
	{/if}
</div>
