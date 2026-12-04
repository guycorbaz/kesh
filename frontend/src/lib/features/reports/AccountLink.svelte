<script lang="ts">
	// Story 55-2 (D6, AC-1, AC-16) — le numéro d'un compte dans un rapport : un lien vers son grand livre sur
	// la période donnée, le même partout (titre, classe, repli en texte). C'est le SEUL site des vues des
	// Rapports qui appelle `ledgerHref` : la garde DRY de l'AC-1 le vérifie
	// (`grep -rn "ledgerHref(" frontend/src/lib/features/reports/*.svelte`).
	//
	// Réutilisable hors des Rapports (C-55-2-4) : il ne lit rien de la page, l'appelant passe la période.
	//
	// Story 56-1 (D1, D3, AC-3, AC-7) — cinq propriétés facultatives, en fin : `entryId` (l'écriture à
	// surligner), `label` ou `children` (le contenu, exclusifs ; `number` par défaut), `linkClass`, et `at`,
	// la période à résoudre quand la page hôte ne la connaît pas (exclusive de `from` et `to`). Tant que la
	// période n'est pas résolue, ou si elle ne l'est pas, le même contenu s'affiche **sans `<a>`**.
	import type { Snippet } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { isPositiveSafeInt } from '$lib/shared/navigation/positive-int';
	import { ledgerHref } from './reports.api';
	import { resolveLinkPeriod, type LinkPeriod, type LinkPeriodAt } from './link-period';

	type Common = {
		/** Le compte ; `null` (numéro qui ne se résout pas en compte) : le contenu en texte. */
		accountId: number | null;
		/** Le numéro affiché, contenu par défaut ; requis sans `label` ni `children`. */
		number?: string;
		/** Story 56-1 — le texte du lien (exclusif de `children`). */
		label?: string;
		/** Story 56-1 — le contenu mis en forme du lien (exclusif de `label`). */
		children?: Snippet;
		/** Story 56-1 — l'écriture à surligner dans le grand livre. */
		entryId?: number | null;
		/** Story 56-1 — la classe du lien ; par défaut celle des liens de compte (`LINK_CLASS`). */
		linkClass?: string;
		/** Faux : le contenu en texte (p. ex. le titre de l'unique section d'un grand livre). */
		linked?: boolean;
		/** `data-testid` du lien ou du texte, choisi par la vue. */
		testId?: string;
		/**
		 * Story 56-5 (D14, AC-9) — vrai : sans lien (période non résolue, en échec, sans compte), **rien** n'est
		 * rendu, au lieu du contenu en texte ; c'est l'icône « Grand livre » d'un champ (`LedgerIconLink`), qui
		 * ne s'affiche pas inerte. Faux par défaut : le repli d'aujourd'hui.
		 */
		hideUnresolved?: boolean;
		/**
		 * Story 74-4a (D9) — vrai : le lien s'ouvre dans un nouvel onglet (`target="_blank"`, `rel="noopener"`),
		 * mention lue par les lecteurs d'écran ; la bulle « i » d'une saisie s'en sert pour ne jamais faire
		 * perdre ce qui est tapé. Faux par défaut : rendu inchangé.
		 */
		newTab?: boolean;
		/** Story 74-4a — appelé au clic (la bulle se ferme) ; le lien reste un vrai lien. */
		onclick?: (event: MouseEvent) => void;
	};
	type Props = Common &
		(
			| { /** Début de la période (`AAAA-MM-JJ`). */ from: string; /** Fin de la période. */ to: string; at?: never }
			| { /** Story 56-1 — la période à résoudre. */ at: LinkPeriodAt; from?: never; to?: never }
		);

	let {
		accountId,
		number,
		label,
		children,
		entryId = null,
		linkClass = LINK_CLASS,
		linked = true,
		testId,
		hideUnresolved = false,
		newTab = false,
		onclick,
		from,
		to,
		at,
	}: Props = $props();

	$effect(() => {
		if (import.meta.env.DEV && number === undefined && label === undefined && children === undefined) {
			console.error('AccountLink : `number`, `label` ou `children` est requis.');
		}
	});

	// La période résolue d'après `at` ; sans `at`, rien n'est lu (le cache des exercices n'est pas touché).
	let resolved = $state<LinkPeriod | null>(null);
	$effect(() => {
		const ref = at;
		resolved = null;
		if (ref === undefined) return;
		let alive = true;
		void resolveLinkPeriod(ref, todayInZurich()).then((p) => {
			if (alive) resolved = p;
		});
		return () => {
			alive = false;
		};
	});

	const period = $derived<LinkPeriod | null>(
		at !== undefined ? resolved : from !== undefined && to !== undefined ? { from, to } : null,
	);
	const text = $derived(label ?? number ?? '');
	// Revue de code P1 (R1-7) — le même critère que `ledgerHref`, qui retire un `entryId` invalide.
	const title = $derived(
		isPositiveSafeInt(entryId)
			? i18nMsg('reports-ledger-entry-open', 'Voir cette écriture dans le grand livre')
			: i18nMsg('reports-ledger-open-from-balance', 'Voir le détail dans le grand livre'),
	);
</script>

{#if linked && accountId !== null && period !== null}
	<a
		class={linkClass}
		href={ledgerHref(accountId, period.from, period.to, entryId)}
		{title}
		data-testid={testId}
		target={newTab ? '_blank' : undefined}
		rel={newTab ? 'noopener' : undefined}
		{onclick}
		>{#if children}{@render children()}{:else}{text}{/if}{#if newTab}<span class="sr-only"
				>{' '}{i18nMsg('common-link-new-tab', "(s'ouvre dans un nouvel onglet)")}</span
			>{/if}</a
	>
{:else if hideUnresolved}
	<!-- Story 56-5 (AC-9) — rien : pas d'icône inerte. -->
{:else if children}
	<span data-testid={testId}>{@render children()}</span>
{:else}
	<span data-testid={testId}>{text}</span>
{/if}
