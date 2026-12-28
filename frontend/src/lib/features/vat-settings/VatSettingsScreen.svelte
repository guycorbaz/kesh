<!--
  Story tva1-3 (AC-15) — écran *Paramètres → TVA* (Administrateur).

  En tête, le statut du jour ; puis les inscriptions au registre des assujettis
  (datées au jour) et les années civiles réglées. Toute mutation passe d'abord
  par une simulation (`dryRun`) : si elle rend des avertissements, ils
  s'affichent groupés par nature, avec un motif obligatoire quand une exception
  est présente ; puis l'enregistrement réel. Les périodicités viennent de
  `rules` (jamais recopiées), le taux forfaitaire n'est offert qu'à une société
  de type Association (la loi l'ouvre aussi aux collectivités publiques et aux
  fondations, que Kesh ne modélise pas), les champs d'autorisation qu'en mode
  reçu.

  Story 87-1b (AC-3 bis, registre C-0-16) : le formulaire d'année (huit champs) s'ouvre dans un
  **panneau de la page**, en tête de la section des années ; l'inscription (trois champs) et les
  suppressions (confirmations) restent des fenêtres. Mêmes étapes, mêmes requêtes. Sous le tableau
  des années, dès qu'une année en méthode effective est en reçu, les comptes différés (`VatDeferredAccounts`, AC-1) ;
  dans le panneau, sous le mode, leur variante compacte quand l'année saisie est en reçu et en méthode effective (AC-3).
-->
<script lang="ts">
	import { PageHeader } from '$lib/components/ui/page-header';
	import { PagePanel } from '$lib/components/ui/page-panel';
	import VatDeferredAccounts from './VatDeferredAccounts.svelte';
	import VatModeTransitionPanel from '$lib/features/vat-mode-transition/VatModeTransitionPanel.svelte';
	import { onMount, tick } from 'svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { toast } from 'svelte-sonner';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { integerOf, type NumberInputValue } from '$lib/shared/utils/number-input';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { fetchCompanyCurrent } from '$lib/features/settings/settings.api';
	import {
		createRegistration,
		deleteRegistration,
		deleteYear,
		getVatSettings,
		getVatStatus,
		putYear,
		updateRegistration,
	} from './vat-settings.api';
	import {
		considerationLabel,
		coverageLabel,
		natureLabel,
		periodicityLabel,
		refusalText,
		vatNumberDisplay,
		warningText,
	} from './vat-settings-labels';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import VatActivitiesSection from '$lib/features/vat-activities/VatActivitiesSection.svelte';
	import {
		groupWarnings,
		keepPeriodicity,
		needsReason,
		offeredMethods,
		periodicitiesFor,
		showsAuthorization,
		yearPayload,
	} from './vat-settings.validate';
	import type {
		VatConsideration,
		VatMethod,
		VatPeriodicity,
		VatRegistration,
		VatSettingsResponse,
		VatStatusResponse,
		VatWarning,
		VatYear,
	} from './vat-settings.types';

	let data = $state<VatSettingsResponse | null>(null);
	let status = $state<VatStatusResponse | null>(null);
	let loadError = $state<string | null>(null);
	let ideNumber = $state<string | null>(null);

	/** Le dialogue ouvert : inscription, année, ou suppression. */
	type Dialogue =
		| { kind: 'none' }
		| { kind: 'registration'; edit: VatRegistration | null }
		| { kind: 'year'; edit: VatYear | null }
		| { kind: 'delete-registration'; target: VatRegistration }
		| { kind: 'delete-year'; target: VatYear };
	let dialogue = $state<Dialogue>({ kind: 'none' });
	let open = $state(false);
	let submitting = $state(false);
	let formError = $state<string | null>(null);
	/** Les avertissements de la simulation, une fois rendus (étape 2). */
	let warnings = $state<VatWarning[] | null>(null);
	let reason = $state('');

	// Champs du dialogue d'inscription.
	let rFrom = $state('');
	let rTo = $state('');
	let rNumber = $state('');

	// Champs du dialogue d'année.
	/** L'année du jour, tirée de `todayLocal` (AAAA-MM-JJ). */
	function anneeDuJour(): number {
		return Number(todayLocal().slice(0, 4));
	}
	let yYear = $state<NumberInputValue>(anneeDuJour());
	/** Story 111-10 (#2200) : avis propre à l'année, distinct de `formError`. */
	let yearError = $state('');
	let yMethod = $state<VatMethod>('effective');
	let yPeriodicity = $state<VatPeriodicity>('quarterly');
	let yConsideration = $state<VatConsideration>('agreed');
	let yAuthorizedOn = $state('');
	let yReference = $state('');
	let yPricesInclude = $state(false);
	let yRound = $state(false);

	/**
	 * Story 87-3b (AC-5, sites 1 et 2) — l'année dont le panneau de transition est ouvert, sous le
	 * tableau des années, et sa phrase d'en-tête (après l'enregistrement d'un mode changé).
	 */
	let transitionYear = $state<number | null>(null);
	let transitionMessage = $state<string | null>(null);
	/** Revue P1 (M-2) — incrémenté après chaque enregistrement réel : le panneau ouvert se relit. */
	let transitionLecture = $state(0);

	/**
	 * Le mode de l'année diffère de celui de la ligne *N − 1* du tableau : **indication d'affichage
	 * seulement** (le serveur reste juge, il répond `not_applicable`).
	 */
	function modeChange(y: number): boolean {
		const n = data?.years.find((a) => a.year === y);
		const p = data?.years.find((a) => a.year === y - 1);
		return !!n && !!p && n.consideration !== p.consideration;
	}

	/** Ouvre le panneau de transition de `y` dans la page et le fait défiler dans la vue. */
	async function ouvrirTransition(y: number, message: string | null) {
		transitionYear = y;
		transitionMessage = message;
		await tick();
		document.getElementById('vat-mode-transition')?.scrollIntoView?.({ block: 'start' });
	}

	const methods = $derived(
		data
			? offeredMethods(data.rules, dialogue.kind === 'year' ? dialogue.edit?.method : undefined)
			: [],
	);
	const periodicities = $derived(data ? periodicitiesFor(data.rules, yMethod) : []);

	async function load() {
		loadError = null;
		try {
			const [s, st] = await Promise.all([getVatSettings(), getVatStatus()]);
			data = s;
			status = st;
		} catch (e) {
			loadError = errorMessageOf(
				e,
				i18nMsg('vat-settings-load-error', 'Impossible de charger les paramètres TVA.'),
			);
		}
	}

	onMount(async () => {
		await load();
		try {
			ideNumber = (await fetchCompanyCurrent()).company.ideNumber;
		} catch (e) {
			// L'IDE ne sert qu'à pré-remplir le numéro : son absence ne bloque rien.
			console.warn('[vat-settings] IDE', errorMessageOf(e));
		}
	});

	function statusText(st: VatStatusResponse): string {
		if (st.subject && st.setting) {
			return i18nMsg(
				'vat-settings-status-subject',
				'Assujettie — { $method }, { $periodicity }, { $consideration }',
				{
					method: vatMethodLabel(st.setting.method),
					periodicity: periodicityLabel(st.setting.periodicity),
					consideration: considerationLabel(st.setting.consideration),
				},
			);
		}
		return st.reason === 'year_not_set'
			? i18nMsg('vat-settings-status-year-not-set', 'Non assujettie (année non réglée)')
			: i18nMsg('vat-settings-status-not-registered', 'Non assujettie (aucune inscription)');
	}

	/**
	 * Ouvre la saisie : le formulaire d'année dans le panneau de la page (AC-3 bis), tout autre
	 * dans la fenêtre. Un seul ouvert à la fois (le même état `dialogue`).
	 */
	function ouvrir(d: Dialogue) {
		dialogue = d;
		formError = null;
		yearError = '';
		warnings = null;
		reason = '';
		open = d.kind !== 'year';
	}

	/** Le panneau d'année est ouvert. */
	const panneauAnnee = $derived(dialogue.kind === 'year');
	/**
	 * Une année dont Kesh écrit la TVA en attente aux comptes différés : en reçu **et** en méthode
	 * effective. En TDFN et au taux forfaitaire, ses pièces s'écrivent sans TVA : aucun compte n'est lu.
	 */
	const ecritEnDiffere = (method: VatMethod, consideration: VatConsideration) =>
		method === 'effective' && consideration === 'received';
	/** Au moins une telle année : le bloc des comptes différés paraît (AC-1). */
	const uneAnneeEnRecu = $derived(!!data && data.years.some((y) => ecritEnDiffere(y.method, y.consideration)));

	function fermer() {
		open = false;
		dialogue = { kind: 'none' };
	}

	function openRegistration(edit: VatRegistration | null) {
		rFrom = edit?.registeredFrom ?? '';
		rTo = edit?.registeredTo ?? '';
		rNumber = edit ? edit.vatNumberFormatted : (ideNumber ?? '');
		ouvrir({ kind: 'registration', edit });
	}

	function openYear(edit: VatYear | null) {
		const annees = data?.years.map((y) => y.year) ?? [];
		yYear = edit?.year ?? (annees.length ? Math.max(...annees) + 1 : anneeDuJour());
		yMethod = edit?.method ?? 'effective';
		yPeriodicity = edit?.periodicity ?? 'quarterly';
		yConsideration = edit?.consideration ?? 'agreed';
		yAuthorizedOn = edit?.receivedAuthorizedOn ?? '';
		yReference = edit?.afcReference ?? '';
		yPricesInclude = edit?.pricesIncludeVat ?? false;
		yRound = edit?.roundPayableTo5ct ?? false;
		ouvrir({ kind: 'year', edit });
	}

	function changeMethod(m: VatMethod) {
		yMethod = m;
		if (data) yPeriodicity = keepPeriodicity(data.rules, m, yPeriodicity);
	}

	/** L'appel de la mutation ouverte, en simulation ou réel. */
	function appel(dryRun: boolean, motif: string | undefined): Promise<unknown> {
		const d = dialogue;
		switch (d.kind) {
			case 'registration': {
				const body = {
					registeredFrom: rFrom,
					registeredTo: rTo ? rTo : null,
					vatNumber: rNumber,
					reason: motif,
				};
				return d.edit
					? updateRegistration(d.edit.id, { ...body, version: d.edit.version }, dryRun)
					: createRegistration(body, dryRun);
			}
			case 'year': {
				// Garde défensive : `enregistrer()` a déjà refusé une année vidée ou non entière.
				const annee = integerOf(yYear);
				if (annee === null) return Promise.reject(new Error('Année civile invalide'));
				return putYear(
					annee,
					yearPayload({
						method: yMethod,
						periodicity: yPeriodicity,
						consideration: yConsideration,
						receivedAuthorizedOn: yAuthorizedOn || null,
						afcReference: yReference || null,
						pricesIncludeVat: yPricesInclude,
						roundPayableTo5ct: yRound,
						version: d.edit?.version,
						reason: motif,
					}),
					dryRun,
				);
			}
			case 'delete-registration':
				return deleteRegistration(d.target.id, { version: d.target.version, reason: motif }, dryRun);
			case 'delete-year':
				return deleteYear(d.target.year, { version: d.target.version, reason: motif }, dryRun);
			case 'none':
				return Promise.resolve();
		}
	}

	/**
	 * Enregistre : la simulation d'abord ; si elle avertit, l'étape des
	 * avertissements (motif exigé pour une exception), puis l'enregistrement réel.
	 */
	async function enregistrer() {
		formError = null;
		yearError = '';
		// Un champ vidé vaut `null` : sans ce contrôle l'URL serait `…/years/null`.
		if (dialogue.kind === 'year' && warnings === null && integerOf(yYear) === null) {
			yearError = i18nMsg('vat-settings-year-invalid', 'Année civile : saisissez un nombre entier.');
			return;
		}
		const motif = reason.trim();
		if (warnings && needsReason(warnings) && motif === '') {
			formError = i18nMsg('vat-settings-reason-required', 'Saisissez le motif de cet écart.');
			return;
		}
		submitting = true;
		try {
			if (warnings === null) {
				const simulation = (await appel(true, undefined)) as { warnings?: VatWarning[] };
				const rendus = simulation?.warnings ?? [];
				if (rendus.length > 0) {
					warnings = rendus;
					return;
				}
			}
			await appel(false, motif === '' ? undefined : motif);
			toast.success(i18nMsg('vat-settings-saved', 'Paramètres TVA enregistrés.'));
			// Story 87-3b (AC-5, site 2) — l'année enregistrée pour de bon, non simulée.
			const anneeEnregistree = dialogue.kind === 'year' ? integerOf(yYear) : null;
			fermer();
			await load();
			// Revue P1 (M-2) — toute mutation peut changer la transition déjà ouverte (son année, ou
			// l'année précédente) : le panneau se relit ; il se ferme si son année a disparu.
			if (transitionYear !== null && !data?.years.some((a) => a.year === transitionYear)) {
				transitionYear = null;
			}
			transitionMessage = null;
			transitionLecture += 1;
			if (anneeEnregistree !== null && modeChange(anneeEnregistree)) {
				await ouvrirTransition(
					anneeEnregistree,
					i18nMsg('vat-settings-transition-mode-changed', 'Le mode change : vérifiez la transition.'),
				);
			}
		} catch (e) {
			formError = refusalText(e);
			if (isApiError(e) && e.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				await load();
				rafraichirDialogue(formError);
			}
		} finally {
			submitting = false;
		}
	}

	/**
	 * Après un conflit de version (`409 OPTIMISTIC_LOCK_CONFLICT`) et le
	 * rechargement, le dialogue reprend la ligne **à jour** (sa `version`), en
	 * gardant la saisie ; la simulation est à refaire sur l'état neuf. Une ligne
	 * disparue ferme le dialogue, le refus passant en notification (revue de code
	 * P1, L2 : sans cela, chaque nouvel essai rendait le même 409).
	 */
	function rafraichirDialogue(erreur: string) {
		if (!data) return;
		const d = dialogue;
		const inscription = (id: number) => data?.registrations.find((r) => r.id === id) ?? null;
		const annee = (y: number) => data?.years.find((a) => a.year === y) ?? null;
		let suivant: Dialogue | null;
		switch (d.kind) {
			case 'registration': {
				if (!d.edit) {
					suivant = d;
					break;
				}
				const r = inscription(d.edit.id);
				suivant = r ? { kind: 'registration', edit: r } : null;
				break;
			}
			case 'year': {
				// Une année créée entre-temps devient la ligne modifiée.
				const y = d.edit?.year ?? integerOf(yYear);
				const a = y === null ? null : annee(y);
				suivant = d.edit && !a ? null : { kind: 'year', edit: a };
				break;
			}
			case 'delete-registration': {
				const r = inscription(d.target.id);
				suivant = r ? { kind: 'delete-registration', target: r } : null;
				break;
			}
			case 'delete-year': {
				const a = annee(d.target.year);
				suivant = a ? { kind: 'delete-year', target: a } : null;
				break;
			}
			case 'none':
				suivant = d;
				break;
		}
		if (suivant === null) {
			fermer();
			toast.error(erreur);
			return;
		}
		dialogue = suivant;
		warnings = null;
	}

	const groupes = $derived(warnings ? groupWarnings(warnings) : []);
	const motifExige = $derived(warnings ? needsReason(warnings) : false);

	function titreDialogue(d: Dialogue): string {
		switch (d.kind) {
			case 'registration':
				return d.edit
					? i18nMsg('vat-settings-registration-edit', "Modifier l'inscription")
					: i18nMsg('vat-settings-registration-new', 'Nouvelle inscription');
			case 'year':
				return d.edit
					? i18nMsg('vat-settings-year-edit', "Modifier le réglage de l'année { $year }", {
							year: d.edit.year,
						})
					: i18nMsg('vat-settings-year-new', 'Régler une année');
			case 'delete-registration':
				return i18nMsg('vat-settings-registration-delete', "Supprimer l'inscription");
			case 'delete-year':
				return i18nMsg('vat-settings-year-delete', "Supprimer le réglage de l'année { $year }", {
					year: d.target.year,
				});
			case 'none':
				return '';
		}
	}
</script>

<div class="mx-auto max-w-6xl space-y-6 p-4">
	<PageHeader
		title={i18nMsg('vat-settings-title', 'Paramètres TVA')}
		description={i18nMsg(
			'vat-settings-subtitle',
			"L'assujettissement se date au jour ; chaque année civile se règle à part (méthode, périodicité, convenu ou reçu). Une date est assujettie si une inscription la couvre et que son année est réglée.",
		)}
	/>

	{#if loadError}
		<p class="text-destructive" data-testid="vat-settings-load-error">{loadError}</p>
	{:else if !data}
		<p class="text-muted-foreground">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else}
		{#if status}
			<p
				class="rounded-lg border p-3 font-medium"
				data-testid="vat-settings-status"
				data-subject={status.subject ? 'true' : 'false'}
			>
				{i18nMsg('vat-settings-status-today', "Aujourd'hui ({ $date }) :", {
					date: formatSwissDate(status.date),
				})}
				{statusText(status)}
			</p>
		{/if}

		<section class="rounded-lg border p-4">
			<div class="mb-3 flex items-center justify-between">
				<h2 class="text-lg font-semibold">
					{i18nMsg('vat-settings-registrations-title', 'Inscriptions au registre de la TVA')}
				</h2>
				<Button size="sm" onclick={() => openRegistration(null)} data-testid="vat-settings-registration-new">
					{i18nMsg('vat-settings-registration-new', 'Nouvelle inscription')}
				</Button>
			</div>
			{#if data.registrations.length === 0}
				<p class="text-muted-foreground text-sm" data-testid="vat-settings-registrations-empty">
					{i18nMsg(
						'vat-settings-registrations-empty',
						'Aucune inscription : la société est non assujettie.',
					)}
				</p>
			{:else}
				<table class="w-full text-sm">
					<thead>
						<tr class="text-muted-foreground text-left">
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-from', 'Du')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-to', 'Au')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-number', 'Numéro TVA')}</th>
							<th class="py-1 text-right">{i18nMsg('vat-settings-col-actions', 'Actions')}</th>
						</tr>
					</thead>
					<tbody>
						{#each data.registrations as r (r.id)}
							<tr class="border-t" data-testid="vat-settings-registration-row">
								<td class="py-2 pr-3">{formatSwissDate(r.registeredFrom)}</td>
								<td class="py-2 pr-3">
									{r.registeredTo
										? formatSwissDate(r.registeredTo)
										: i18nMsg('vat-settings-ongoing', 'en cours')}
								</td>
								<td class="py-2 pr-3">{vatNumberDisplay(r.vatNumberFormatted)}</td>
								<td class="py-2 text-right">
									<Button variant="outline" size="sm" onclick={() => openRegistration(r)} data-testid="vat-settings-registration-edit">
										{i18nMsg('common-edit', 'Modifier')}
									</Button>
									<Button
										variant="ghost"
										size="sm"
										onclick={() => ouvrir({ kind: 'delete-registration', target: r })}
										data-testid="vat-settings-registration-delete"
									>
										{i18nMsg('vat-settings-delete', 'Supprimer')}
									</Button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/if}
		</section>

		<!-- Story 87-1b (AC-3 bis) : le formulaire d'année, panneau de la page, au-dessus de la
		     section des années, le tableau restant visible dessous (charte TE5). Hors de la section :
		     le titre `<h2>` du panneau est au niveau de celui des sections, non imbriqué. -->
		{#if panneauAnnee}
			<PagePanel title={titreDialogue(dialogue)} testid="vat-settings-year-panel" onclose={fermer}>
				{#if warnings === null}
					{@render champsAnnee()}
				{:else}
					{@render etapeAvertissements()}
				{/if}
				{@render erreurEtPied()}
			</PagePanel>
		{/if}

		<section class="rounded-lg border p-4">
			<div class="mb-3 flex items-center justify-between">
				<h2 class="text-lg font-semibold">{i18nMsg('vat-settings-years-title', 'Années')}</h2>
				<Button size="sm" onclick={() => openYear(null)} data-testid="vat-settings-year-new">
					{i18nMsg('vat-settings-year-new', 'Régler une année')}
				</Button>
			</div>
			{#if data.years.length === 0}
				<p class="text-muted-foreground text-sm" data-testid="vat-settings-years-empty">
					{i18nMsg('vat-settings-years-empty', 'Aucune année réglée.')}
				</p>
			{:else}
				<div class="overflow-x-auto" data-testid="vat-settings-years-table">
				<!-- Colonnes serrées (8 px au lieu de 12) : neuf colonnes et trois gestes tiennent aussi en italien. -->
				<table class="w-full text-sm [&_:is(th,td):not(:last-child)]:pr-2">
					<thead>
						<tr class="text-muted-foreground text-left">
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-year', 'Année')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-method', 'Méthode')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-periodicity', 'Périodicité')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-consideration', 'Mode')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-authorization', 'Autorisation')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-prices', 'Prix TTC')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-rounding', 'Arrondi')}</th>
							<th class="py-1 pr-3">{i18nMsg('vat-settings-col-coverage', 'Couverture')}</th>
							<th class="py-1 text-right">{i18nMsg('vat-settings-col-actions', 'Actions')}</th>
						</tr>
					</thead>
					<tbody>
						{#each data.years as y (y.year)}
							<tr class="border-t" data-testid="vat-settings-year-row" data-year={y.year}>
								<td class="py-2 pr-3 font-medium">{y.year}</td>
								<td class="py-2 pr-3 [&:lang(fr)]:min-w-24" data-testid="vat-settings-year-method">{vatMethodLabel(y.method)}</td>
								<td class="py-2 pr-3">{periodicityLabel(y.periodicity)}</td>
								<!-- Revue P2 (L-5) : assez large pour couper après « Contre-prestations », sans pousser les gestes dehors.
								     En français seulement : ailleurs le libellé se coupe à une espace, et la largeur
								     réservée poussait les gestes hors du cadre (allemand, italien). -->
								<td class="py-2 pr-3 [&:lang(fr)]:min-w-[8.75rem]">{considerationLabel(y.consideration)}</td>
								<td class="py-2 pr-3">
									{y.receivedAuthorizedOn ? formatSwissDate(y.receivedAuthorizedOn) : '—'}
								</td>
								<td class="py-2 pr-3">
									{y.pricesIncludeVat ? i18nMsg('vat-settings-yes', 'Oui') : i18nMsg('vat-settings-no', 'Non')}
								</td>
								<td class="py-2 pr-3">
									{y.roundPayableTo5ct ? i18nMsg('vat-settings-yes', 'Oui') : i18nMsg('vat-settings-no', 'Non')}
								</td>
								<td class="py-2 pr-3">{coverageLabel(y.registration)}</td>
								<!-- Revue P1 (L-7) : les gestes de la ligne sur une seule ligne. -->
								<td class="py-2 text-right whitespace-nowrap">
									<Button variant="outline" size="sm" onclick={() => openYear(y)} data-testid="vat-settings-year-edit">
										{i18nMsg('common-edit', 'Modifier')}
									</Button>
									{#if modeChange(y.year)}
										<!-- Story 87-3b (AC-5, site 1) — le mode diffère de N − 1 : la transition. -->
										<Button
											variant="outline"
											size="sm"
											onclick={() => ouvrirTransition(y.year, null)}
											data-testid="vat-mode-transition-open-{y.year}"
										>
											{i18nMsg('vat-settings-transition-open', 'Transition')}
										</Button>
									{/if}
									<Button
										variant="ghost"
										size="sm"
										onclick={() => ouvrir({ kind: 'delete-year', target: y })}
										data-testid="vat-settings-year-delete"
									>
										{i18nMsg('vat-settings-delete', 'Supprimer')}
									</Button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
				</div>
				<!-- Story 82-3c (AC-1) : le recodage des écritures passées, sous Écritures comptables. -->
				<p class="mt-3 text-sm">
					<a class="text-primary underline" href="/journal-entries/vat-recoding" data-testid="vat-settings-recoding-link">
						{i18nMsg('vat-settings-recoding-link', 'Recoder la TVA des écritures')}
					</a>
				</p>
			{/if}
		</section>

		<!-- Story 87-3b (AC-5, sites 1 et 2) : la transition d'une année, dans la page, sous le tableau. -->
		{#if transitionYear !== null}
			{#key transitionLecture}
				<VatModeTransitionPanel year={transitionYear} context="settings" message={transitionMessage} />
			{/key}
		{/if}

		<!-- Story 87-1b (AC-1) : les comptes différés, dès qu'une année réglée est en reçu. -->
		{#if uneAnneeEnRecu}
			<VatDeferredAccounts deferred={data.deferredAccounts} />
		{/if}

		<!-- Story 86-2 (AC-1, C-2-1) : les activités TDFN et taux forfaitaires, leur composant propre. -->
		<VatActivitiesSection years={data.years} />
	{/if}
</div>

{#snippet champsAnnee()}
	<div class="grid gap-3">
		<label class="grid gap-1">
			<span class="text-sm">{i18nMsg('vat-settings-field-year', 'Année civile')}</span>
			<Input
				type="number"
				min="1000"
				max="9999"
				bind:value={yYear}
				oninput={() => (yearError = '')}
				aria-invalid={yearError ? 'true' : undefined}
				aria-describedby={yearError ? 'vat-settings-year-error' : undefined}
				disabled={dialogue.kind === 'year' && dialogue.edit !== null}
				data-testid="vat-settings-year-year"
			/>
		</label>
		{#if yearError}
			<p
				id="vat-settings-year-error"
				role="alert"
				class="text-destructive text-sm"
				data-testid="vat-settings-year-error"
			>
				{yearError}
			</p>
		{/if}
		<label class="grid gap-1">
			<span class="text-sm">{i18nMsg('vat-settings-field-method', 'Méthode')}</span>
			<select
				class="border-input bg-background h-9 rounded-md border px-3"
				value={yMethod}
				onchange={(e) => changeMethod((e.currentTarget as HTMLSelectElement).value as VatMethod)}
				data-testid="vat-settings-year-method-select"
			>
				{#each methods as m (m)}
					<option value={m}>{vatMethodLabel(m)}</option>
				{/each}
			</select>
		</label>
		{#if data && !methods.includes('flat_rate')}
			<p class="text-muted-foreground text-xs" data-testid="vat-settings-flat-rate-hint">
				{i18nMsg(
					'vat-settings-flat-rate-hint',
					"Le taux forfaitaire n'est pas offert : la loi le réserve aux collectivités publiques, aux associations et aux fondations (art. 37 al. 5 LTVA), et Kesh ne l'offre aujourd'hui qu'aux sociétés de type Association.",
				)}
			</p>
		{/if}
		<label class="grid gap-1">
			<span class="text-sm">{i18nMsg('vat-settings-field-periodicity', 'Périodicité')}</span>
			<select
				class="border-input bg-background h-9 rounded-md border px-3"
				bind:value={yPeriodicity}
				data-testid="vat-settings-year-periodicity-select"
			>
				{#each periodicities as p (p)}
					<option value={p}>{periodicityLabel(p)}</option>
				{/each}
			</select>
		</label>
		<label class="grid gap-1">
			<span class="text-sm">{i18nMsg('vat-settings-field-consideration', 'Mode de décompte')}</span>
			<select
				class="border-input bg-background h-9 rounded-md border px-3"
				bind:value={yConsideration}
				data-testid="vat-settings-year-consideration-select"
			>
				<option value="agreed">{considerationLabel('agreed')}</option>
				<option value="received">{considerationLabel('received')}</option>
			</select>
		</label>
		<!-- Story 87-1b (AC-3) : avant d'enregistrer une année en reçu, l'état des comptes
		     différés, en variante compacte (liens en nouvel onglet : la saisie reste). -->
		{#if ecritEnDiffere(yMethod, yConsideration)}
			<VatDeferredAccounts deferred={data?.deferredAccounts} compact />
		{/if}
		{#if showsAuthorization(yConsideration)}
			<label class="grid gap-1">
				<span class="text-sm">
					{i18nMsg('vat-settings-field-authorized-on', "Date de l'autorisation de l'AFC")}
				</span>
				<Input type="date" bind:value={yAuthorizedOn} data-testid="vat-settings-year-authorized-on" />
			</label>
			<label class="grid gap-1">
				<span class="text-sm">
					{i18nMsg('vat-settings-field-reference', 'Référence de la décision (facultative)')}
				</span>
				<Input bind:value={yReference} maxlength={64} data-testid="vat-settings-year-reference" />
			</label>
		{/if}
		<label class="flex items-center gap-2 text-sm">
			<input type="checkbox" bind:checked={yPricesInclude} data-testid="vat-settings-year-prices" />
			{i18nMsg('vat-settings-field-prices', 'Prix saisis TVA comprise (convention de saisie)')}
		</label>
		<label class="flex items-center gap-2 text-sm">
			<input type="checkbox" bind:checked={yRound} data-testid="vat-settings-year-rounding" />
			{i18nMsg('vat-settings-field-rounding', "Arrondir l'impôt dû aux 5 centimes")}
		</label>
	</div>
{/snippet}

<!-- L'étape des avertissements de la simulation et le motif (fenêtre et panneau). -->
{#snippet etapeAvertissements()}
	<div class="grid gap-3" data-testid="vat-settings-warnings">
		{#each groupes as g (g.nature)}
			<div data-testid="vat-settings-warnings-{g.nature}">
				<h3 class="text-sm font-semibold">{natureLabel(g.nature)}</h3>
				<ul class="list-disc pl-5 text-sm">
					{#each g.warnings as w, i (w.code + ':' + (w.params.year ?? '') + ':' + i)}
						<li data-testid="vat-settings-warning" data-code={w.code}>{warningText(w)}</li>
					{/each}
				</ul>
			</div>
		{/each}
		<label class="grid gap-1">
			<span class="text-sm">
				{motifExige
					? i18nMsg('vat-settings-field-reason-required', 'Motif (obligatoire)')
					: i18nMsg('vat-settings-field-reason', 'Motif (facultatif)')}
			</span>
			<Input bind:value={reason} maxlength={500} data-testid="vat-settings-reason" />
		</label>
	</div>
{/snippet}

<!-- Le refus et le pied (« Annuler » puis l'action, à droite : charte BO1). -->
{#snippet erreurEtPied()}
	{#if formError}
		<p class="text-destructive mt-3 text-sm" data-testid="vat-settings-error">{formError}</p>
	{/if}
	<div class="mt-4 flex justify-end gap-2">
		<Button variant="outline" type="button" onclick={fermer} disabled={submitting} data-testid="vat-settings-cancel">
			{i18nMsg('common-cancel', 'Annuler')}
		</Button>
		<Button
			type="button"
			variant={dialogue.kind === 'delete-registration' || dialogue.kind === 'delete-year'
				? 'destructive'
				: 'default'}
			onclick={enregistrer}
			disabled={submitting}
			data-testid="vat-settings-submit"
		>
			{warnings === null
				? i18nMsg('common-save', 'Enregistrer')
				: i18nMsg('vat-settings-confirm', 'Confirmer et enregistrer')}
		</Button>
	</div>
{/snippet}

<Dialog.Root
	bind:open
	onOpenChange={(o) => {
		if (!o) fermer();
	}}
>
	<Dialog.Content class="max-w-2xl" data-testid="vat-settings-dialog">
		<Dialog.Header>
			<Dialog.Title>{titreDialogue(dialogue)}</Dialog.Title>
		</Dialog.Header>

		{#if warnings === null}
			{#if dialogue.kind === 'registration'}
				<div class="grid gap-3">
					<label class="grid gap-1">
						<span class="text-sm">{i18nMsg('vat-settings-field-from', 'Premier jour assujetti')}</span>
						<Input type="date" bind:value={rFrom} data-testid="vat-settings-registration-from" />
					</label>
					<label class="grid gap-1">
						<span class="text-sm">
							{i18nMsg('vat-settings-field-to', 'Dernier jour assujetti (vide : en cours)')}
						</span>
						<Input type="date" bind:value={rTo} data-testid="vat-settings-registration-to" />
					</label>
					<label class="grid gap-1">
						<span class="text-sm">{i18nMsg('vat-settings-field-number', 'Numéro TVA')}</span>
						<Input bind:value={rNumber} placeholder="CHE-109.322.551" data-testid="vat-settings-registration-number" />
					</label>
				</div>
			{:else if dialogue.kind === 'delete-registration' || dialogue.kind === 'delete-year'}
				<p class="text-sm">
					{i18nMsg(
						'vat-settings-delete-confirm',
						'Supprimer ce réglage ? Les dates qu’il couvrait deviennent non assujetties.',
					)}
				</p>
			{/if}
		{:else}
			{@render etapeAvertissements()}
		{/if}
		{@render erreurEtPied()}
	</Dialog.Content>
</Dialog.Root>
