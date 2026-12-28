<!--
  Story 81-1d (#394, AC-3, C-1d-3) — le sélecteur de code TVA, **un seul composant** pour tout
  écran qui code une opération, un compte ou une équivalence : un combobox clavier au patron
  d'`AccountAutocomplete` (36-1, 35-7), dont il importe les classes d'option.

  - Options (`optionsDuSelecteur`) : « Aucune », les valeurs gardées, les principales groupées
    par genre, puis « Autres codes… » qui déplie les autres sans rien choisir ; recherche dans
    le champ même (`filtrer`), « Aucun code ne correspond » sans résultat.
  - Libellés lus dans `atDate` de chaque code (liste de `CodesALaDate`) : un changement de
    `codes` (de date) recalcule le texte, jamais la valeur.
  - **Champ strict** : une recherche abandonnée ne change pas `value` ; seul le choix
    d'« Aucune » donne `null`. *Entrée* ne choisit que l'option désignée.
  - *Échap* liste ouverte est consommé (le dialogue qui l'entoure reste ouvert) ; liste
    fermée, il passe. La liste est rendue en place, jamais dans un portail.
  - `label` est le nom accessible du champ : l'appelant garde son texte visible hors d'un
    `<label>` qui envelopperait le combobox (un clic sur une option y serait renvoyé au champ).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Input } from '$lib/components/ui/input';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		CLASSE_DESIGNEE,
		CLASSE_LISTE,
		CLASSE_SURVOL,
	} from '$lib/features/journal-entries/account-autocomplete-classes';
	import type { AccountType } from '$lib/features/accounts/accounts.types';
	import { kindLabel } from './vat-codes-labels';
	import {
		filtrer,
		libelleMarque,
		optionsDuSelecteur,
		porteUneActivite,
		texteDeValeur,
		type OptionDeCode,
		type ProvenanceDuCode,
	} from './vat-code-select';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import type { VatCodeKind, VatCodeResponse, VatMethod } from './vat-codes.types';

	interface Props {
		/** L'identifiant du code choisi, ou `null` : c'est lui qui part à l'enregistrement. */
		value: number | null;
		/** La valeur enregistrée (compte, ligne ou cible relus) ; `null` à la création. */
		stored?: number | null;
		/** Les codes, avec `atDate` (liste de `CodesALaDate`). */
		codes: readonly VatCodeResponse[];
		accountType?: AccountType | null;
		/** Genre préféré (écran des codes). */
		kind?: VatCodeKind | null;
		method?: VatMethod | null;
		jurisdiction?: string | null;
		/** Valeur proposée par le compte (`account`) ou par équivalence ; `null` : choisie. */
		provenance?: ProvenanceDuCode;
		/** Le défaut du compte, pour « (défaut du compte) ». */
		accountDefault?: number | null;
		/** Un code jamais offert (le code édité). */
		exclude?: number | null;
		/** Story 83-4a (AC-15) : l'acquisition de la famille proposée, en tête de son groupe. */
		acquisitionEnTete?: number | null;
		disabled?: boolean;
		/** Phrase sous le champ (désactivé), reliée par `aria-describedby`. */
		hint?: string;
		/** Préfixe des `id` et `data-testid`, unique sur la page. */
		idPrefix: string;
		/** Nom accessible du champ. */
		label: string;
		/** Appelé quand l'utilisateur choisit une option ou « Aucune ». */
		onchoose?: (id: number | null) => void;
	}

	let {
		value = $bindable(null),
		stored = null,
		codes,
		accountType = null,
		kind = null,
		method = null,
		jurisdiction = null,
		provenance = null,
		accountDefault = null,
		exclude = null,
		acquisitionEnTete = null,
		disabled = false,
		hint = undefined,
		idPrefix,
		label,
		onchoose = undefined,
	}: Props = $props();

	const champId = $derived(`${idPrefix}-vat-code`);
	const listeId = $derived(`${champId}-listbox`);
	const hintId = $derived(`${champId}-hint`);
	const noMatchId = $derived(`${champId}-no-match`);

	const locale = $derived(i18nLocale());
	const options = $derived(
		optionsDuSelecteur(codes, {
			accountType,
			kind,
			method,
			jurisdiction,
			stored,
			value,
			exclude,
			acquisitionEnTete,
		}),
	);
	// Story 86-2 (C-2-4, AC-11) — l'activité d'un code d'activité, lue dans le magasin partagé des
	// activités, chargé ici même (le sélecteur est reçu d'écrans qui lisent les codes sans
	// chargeur commun) et seulement si un code de la liste porte une activité. Un échec laisse les
	// codes d'activité sans leur activité, sans erreur ; le libellé se recalcule au chargement.
	const activite = (id: number) => ActivitesDeLaSociete.parId(id);
	$effect(() => {
		if (porteUneActivite(codes)) void ActivitesDeLaSociete.charger().catch(() => {});
	});
	const texte = $derived(texteDeValeur({ value, provenance, accountDefault, codes, method, locale, activite }));

	/** Texte en cours de frappe ; `null` : aucune recherche. */
	let draft = $state<string | null>(null);
	let open = $state(false);
	/** Dépliage choisi par l'utilisateur ; `null` : dépliage d'office. */
	let autresChoix = $state<boolean | null>(null);
	/** Index de l'option désignée dans `items`, `-1` : aucune. */
	let highlight = $state(-1);

	// Une valeur changée (choix, ou par le parent) jette la recherche en cours.
	let derniereValeur: number | null | undefined = undefined;
	$effect(() => {
		if (derniereValeur !== value) {
			derniereValeur = value;
			draft = null;
		}
	});

	const recherche = $derived(draft !== null && draft.trim() !== '');
	const vues = $derived(recherche ? filtrer(options, draft as string, activite) : options);
	const autresDeplies = $derived.by(() => {
		if (autresChoix !== null) return autresChoix;
		const valeurDansAutres = value !== null && vues.autres.some((g) => g.options.some((o) => o.code.id === value));
		return valeurDansAutres || (recherche && vues.principales.length === 0 && vues.autres.length > 0);
	});

	type Item =
		| { type: 'none'; domId: string }
		| { type: 'code'; domId: string; option: OptionDeCode }
		| { type: 'others'; domId: string };
	type Bloc =
		| { type: 'item'; index: number }
		| { type: 'group'; kind: VatCodeKind; indices: number[] };

	/** Les options désignables, à plat (`items`), et leur rendu en blocs (groupes de genre). */
	const vue = $derived.by(() => {
		const items: Item[] = [];
		const blocs: Bloc[] = [];
		const ajouter = (item: Item) => items.push(item) - 1;
		const codesDe = (groupes: typeof vues.principales) => {
			for (const g of groupes) {
				const indices = g.options.map((option) =>
					ajouter({ type: 'code', domId: `${champId}-opt-${option.code.id}`, option }),
				);
				if (g.kind === null) for (const index of indices) blocs.push({ type: 'item', index });
				else blocs.push({ type: 'group', kind: g.kind, indices });
			}
		};
		if (!recherche) blocs.push({ type: 'item', index: ajouter({ type: 'none', domId: `${champId}-opt-none` }) });
		codesDe(vues.principales);
		if (vues.autres.length > 0) {
			blocs.push({ type: 'item', index: ajouter({ type: 'others', domId: `${champId}-opt-others` }) });
			if (autresDeplies) codesDe(vues.autres);
		}
		return { items, blocs };
	});

	const aucunResultat = $derived(recherche && vues.principales.length === 0 && vues.autres.length === 0);
	const listeVisible = $derived(open && !disabled && vue.items.length > 0);
	const designe = $derived(listeVisible ? vue.items[highlight] : undefined);

	// La désignation suit l'entrée désignée, non son rang : si la liste change pendant qu'elle est
	// ouverte (date, rechargement), l'index est recalé sur la même entrée, ou retombe à -1.
	// L'ordre des deux effets compte : le premier mémorise l'entrée désignée avant
	// que le second ne recale l'index sur la liste nouvelle.
	let idDesignee: string | null = null;
	$effect(() => {
		const h = highlight;
		idDesignee = untrack(() => vue.items[h]?.domId ?? null);
	});
	$effect(() => {
		const items = vue.items;
		untrack(() => {
			if (highlight < 0 || idDesignee === null) return;
			const rang = items.findIndex((x) => x.domId === idDesignee);
			if (rang !== highlight) highlight = rang;
		});
	});

	// La liste est en place, dans le corps défilant du dialogue : à l'ouverture, elle se fait
	// voir ; au clavier, l'option désignée aussi (`nearest` : rien ne bouge si elle est visible).
	let listeEl = $state<HTMLElement | null>(null);
	$effect(() => {
		if (!listeEl) return;
		const cible = designe ? document.getElementById(designe.domId) : listeEl;
		cible?.scrollIntoView?.({ block: 'nearest' });
	});

	function fermer() {
		open = false;
		draft = null;
		highlight = -1;
		autresChoix = null;
	}

	function choisir(id: number | null) {
		value = id;
		fermer();
		onchoose?.(id);
	}

	function activer(item: Item) {
		if (item.type === 'none') choisir(null);
		else if (item.type === 'code') choisir(item.option.code.id);
		else {
			const deplier = !autresDeplies;
			autresChoix = deplier;
			const ici = vue.items.findIndex((x) => x.type === 'others');
			// Déplié : le premier code déplié ; replié : « Masquer… » reste désignée.
			highlight = deplier && vue.items[ici + 1] ? ici + 1 : ici;
		}
	}

	function onInput(e: Event) {
		draft = (e.currentTarget as HTMLInputElement).value;
		open = true;
		autresChoix = null;
		// Une recherche désigne, à la vue, son premier code trouvé ; champ vidé : rien.
		highlight = recherche ? vue.items.findIndex((x) => x.type === 'code') : -1;
	}

	function onKeydown(e: KeyboardEvent) {
		if (disabled) return;
		const n = vue.items.length;
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			if (!open) {
				open = true;
				highlight = n > 0 ? 0 : -1;
			} else {
				highlight = n === 0 ? -1 : Math.min(highlight + 1, n - 1);
			}
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			open = true;
			highlight = n === 0 ? -1 : highlight < 0 ? n - 1 : Math.max(highlight - 1, 0);
		} else if (e.key === 'Enter') {
			if (e.isComposing || e.keyCode === 229) return;
			e.preventDefault();
			if (designe) activer(designe);
			else open = true;
		} else if (e.key === 'Escape') {
			if (!open) return;
			// Consommé : le dialogue qui entoure le champ reste ouvert (validation P2, M-2).
			e.preventDefault();
			e.stopPropagation();
			fermer();
		} else if (e.key === 'Tab') {
			fermer();
		}
	}

	// Story 86-2, revue de code P2 (L1) : le signal ne paraît que si un code d'activité de la liste n'a
	// pas son activité, comme dans `VatCodeLabel` — une relecture échouée sur un cache plein ne dit rien.
	const unloadedId = $derived(`${champId}-activity-unloaded`);
	const activitesNonChargees = $derived(
		ActivitesDeLaSociete.enEchec() &&
			codes.some((c) => (c.activityId ?? null) !== null && ActivitesDeLaSociete.parId(c.activityId as number) === undefined),
	);

	const describedBy = $derived(
		[hint ? hintId : undefined, aucunResultat ? noMatchId : undefined, activitesNonChargees ? unloadedId : undefined]
			.filter(Boolean)
			.join(' ') || undefined,
	);
</script>

{#snippet option(index: number)}
	{@const item = vue.items[index]}
	<div
		id={item.domId}
		role="option"
		tabindex="-1"
		aria-selected={index === highlight}
		class={['cursor-pointer px-3 py-2 text-sm', index === highlight ? CLASSE_DESIGNEE : CLASSE_SURVOL]}
		data-testid={item.type === 'code'
			? `${champId}-option-${item.option.code.code}`
			: item.type === 'none'
				? `${champId}-none`
				: `${champId}-others`}
		onmousedown={(e) => {
			e.preventDefault();
			activer(item);
		}}
	>
		{#if item.type === 'code'}
			{libelleMarque(item.option, locale, activite)}
		{:else if item.type === 'none'}
			{i18nMsg('vat-codes-select-none', 'Aucune')}
		{:else if autresDeplies}
			{i18nMsg('vat-codes-select-others-hide', 'Masquer les autres codes')}
		{:else}
			{i18nMsg('vat-codes-select-others', 'Autres codes…')}
		{/if}
	</div>
{/snippet}

<div class="relative">
	<Input
		id={champId}
		type="text"
		role="combobox"
		autocomplete="off"
		value={draft ?? texte}
		title={texte === '' ? undefined : texte}
		oninput={onInput}
		onkeydown={onKeydown}
		onclick={() => {
			if (!disabled) open = true;
		}}
		onfocus={(e: FocusEvent) => (e.currentTarget as HTMLInputElement).select()}
		onblur={fermer}
		{disabled}
		placeholder={i18nMsg('vat-codes-select-placeholder', 'Rechercher par nom, code ou chiffre')}
		aria-label={label}
		aria-autocomplete="list"
		aria-expanded={listeVisible}
		aria-controls={listeId}
		aria-activedescendant={designe?.domId}
		aria-describedby={describedBy}
		data-testid={champId}
	/>

	{#if hint}
		<p id={hintId} class="mt-1 text-xs text-text-muted" data-testid={hintId}>{hint}</p>
	{/if}
	<!-- Story 86-2, revue de code P1 (L6) : activités non chargées — les codes d'activité s'affichent
	     sans leur activité, et le champ le dit. -->
	{#if activitesNonChargees}
		<p id={unloadedId} class="mt-1 text-xs text-text-muted" data-testid={unloadedId}>
			{i18nMsg('vat-codes-select-activity-unloaded', 'Activités non chargées : les codes d’activité s’affichent sans leur activité.')}
		</p>
	{/if}

	<!-- Région toujours présente, seul son contenu change (patron 36-1). -->
	<div id={noMatchId} role="status" class="text-xs text-destructive">
		{#if aucunResultat}
			<p class="mt-1" data-testid={noMatchId}>
				{i18nMsg('vat-codes-select-no-match', 'Aucun code ne correspond')}
			</p>
		{/if}
	</div>

	{#if listeVisible}
		<!-- Un clic ailleurs que sur une option (en-tête de genre, bordure, barre de défilement) ne
		     retire pas le focus au champ : la liste reste ouverte et la recherche n'est pas perdue. -->
		<div
			bind:this={listeEl}
			id={listeId}
			role="listbox"
			aria-label={label}
			class={CLASSE_LISTE}
			onmousedown={(e) => e.preventDefault()}
		>
			{#each vue.blocs as bloc, b (b)}
				{#if bloc.type === 'item'}
					{@render option(bloc.index)}
				{:else}
					<div role="group" aria-label={kindLabel(bloc.kind)}>
						<div aria-hidden="true" class="px-3 pt-2 pb-1 text-xs font-semibold text-text-muted">
							{kindLabel(bloc.kind)}
						</div>
						{#each bloc.indices as index (index)}
							{@render option(index)}
						{/each}
					</div>
				{/if}
			{/each}
		</div>
	{/if}
</div>
