<script lang="ts">
	// Story 56-5 (D14, AC-9) — l'icône « Grand livre » à côté d'un champ qui porte un compte (filtre de la liste
	// des écritures, compte des postes ouverts, ligne d'un compte des dépenses par compte analytique ; les
	// réglages à la 56-4) : un `AccountLink` dont le contenu est l'icône `BookOpen` suivie d'un texte `sr-only`
	// (« Voir le détail dans le grand livre », la clé de la 55-2, sans clé neuve), le `title` d'`AccountLink`
	// inchangé. Le même motif partout : l'icône suit le champ, sans changer ni le champ ni son libellé.
	//
	// Rien n'est rendu sans compte (« Tous », champ vide), ni tant que la période n'est pas résolue, ni en échec
	// (`hideUnresolved`) : pas d'icône inerte.
	import { BookOpen } from '@lucide/svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import AccountLink from './AccountLink.svelte';
	import AccountInfo from './AccountInfo.svelte';
	import type { LinkPeriodAt } from './link-period';

	type Props = {
		/** Le compte du champ ; nul ou absent : rien. */
		accountId: number | null | undefined;
		/** `data-testid` du lien. */
		testId?: string;
	} & (
		| { /** Début de la période. */ from: string; /** Fin de la période. */ to: string; at?: never }
		| { /** La période à résoudre (D3). */ at: LinkPeriodAt; from?: never; to?: never }
	);

	let { accountId, testId, from, to, at }: Props = $props();

	// Story 74-4a (D10) — la bulle « i » suit l'icône. Sa date : la fin de la période donnée, la date de `at`, ou
	// le jour (`today`, `fiscalYearId` : la fin de l'exercice n'est pas résolue pour la bulle). Le nom du compte
	// n'est pas connu ici : le survol de la « i » est générique (écart déclaré, C-744-11).
	const infoDate = $derived(
		to !== undefined ? to : at !== undefined && 'date' in at ? at.date : undefined,
	);
	const infoTestId = $derived(testId ? `${testId}-info` : 'ledger-icon-info');

	/**
	 * Une cible d'au moins 24 × 24 px (WCAG 2.5.8), la couleur des liens et un anneau de focus visible.
	 * ⚠️ Chaîne littérale entière : Tailwind ne voit que les classes écrites telles quelles.
	 */
	const ICON_LINK_CLASS =
		'inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-indigo-700 hover:bg-indigo-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-700';
</script>

{#snippet icon()}<BookOpen class="h-4 w-4" aria-hidden="true" /><span class="sr-only"
		>{i18nMsg('reports-ledger-open-from-balance', 'Voir le détail dans le grand livre')}</span
	>{/snippet}

<!-- Sans compte, `AccountLink` n'est pas monté : aucune lecture des exercices pour rien. -->
{#if accountId == null}
	<!-- rien -->
{:else if at !== undefined}
	<AccountLink {accountId} {at} {testId} linkClass={ICON_LINK_CLASS} hideUnresolved children={icon} /><AccountInfo
		{accountId}
		date={infoDate}
		testId={infoTestId}
	/>
{:else if from !== undefined && to !== undefined}
	<AccountLink
		{accountId}
		{from}
		{to}
		{testId}
		linkClass={ICON_LINK_CLASS}
		hideUnresolved
		children={icon}
	/><AccountInfo {accountId} date={infoDate} testId={infoTestId} />
{/if}
