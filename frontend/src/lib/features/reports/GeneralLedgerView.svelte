<script lang="ts">
	// Story 24-1 — Vue Grand livre : l'extrait d'un compte, ligne à ligne.
	//
	// ⚠️ Ce rapport ne prend PAS d'exercice (l'API ; à l'écran, l'exercice n'est qu'un raccourci pour la
	// période, Story 55-2) — il franchit la borne, sans quoi
	// il ne concorderait pas avec le bilan (cumulatif depuis l'origine). Les
	// ruptures d'exercice sont matérialisées dans le tableau, à l'endroit où
	// le solde d'un compte de résultat repart de zéro.
	import { tick, untrack } from 'svelte';
	import { navigating, page } from '$app/state';
	import { goto } from '$app/navigation';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { HIGHLIGHT_CLASSES, afterFirstPaint } from '$lib/shared/navigation/highlight';
	import EntryLink, { entryHref } from '$lib/shared/navigation/EntryLink.svelte';
	import LetteringCodeLink from '$lib/features/open-items/LetteringCodeLink.svelte';
	import { openItemsHref } from '$lib/features/open-items/open-items';
	import Big from 'big.js';
	import { formatRate } from '$lib/features/exchange-rates/exchange-rates-grid';
	import { formatCurrencyAmount, formatReportAmount, formatSwissDate } from './reports.api';
	import type {
		FiscalYearBreak,
		GeneralLedgerDto,
		LedgerLine,
		LedgerSection,
	} from './reports.types';
	import AccountLink from './AccountLink.svelte';
	import AccountInfo from './AccountInfo.svelte';
	import EntryDocuments, { entryDocumentsButton } from './EntryDocuments.svelte';
	import { entryDocumentsTitle } from './entry-documents';
	import ReportPeriodHeading from './ReportPeriodHeading.svelte';
	import { buildReportSearch, parseReportUrl, type ExerciceBornes } from './reports-url';
	import { nextCount, previousCount, showsWindowRange, type LoadDirection } from './ledger-window';

	interface Props {
		dto: GeneralLedgerDto;
		/**
		 * Story 15-1c-ii (AC9, C-15-1c-8) — les comptes lettrables, lus par la
		 * page dans la liste des comptes qu'elle charge déjà (archivés compris).
		 * `kesh-report` ne voit pas la lettrabilité (C-15-1b-8) : sans cette
		 * liste — vide si elle n'a pas pu être chargée —, aucun lien « Postes
		 * ouverts de ce compte », jamais un lien vers un compte non lettrable
		 * (qui rendrait 409).
		 */
		letterableAccountIds?: ReadonlySet<number>;
		/** Story 55-1a (AC-17) — les exercices de la société, pour l'en-tête de la période. */
		fiscalYears?: readonly ExerciceBornes[];
		/**
		 * Story 55-2 (AC-4, D8, C-55-2-3) — numéro → identifiant de compte, construit par la page depuis la
		 * liste des comptes qu'elle charge déjà : les contreparties (numéros seuls dans le DTO) deviennent des
		 * liens. Un numéro absent (liste en échec ou pas encore arrivée) reste du texte.
		 */
		accountIdByNumber?: ReadonlyMap<string, number>;
		/**
		 * Story 56-1 (AC-4) — l'écriture à surligner, que la page ne passe que si le rapport affiché est celui
		 * de l'URL ; `null` : aucun surlignage.
		 */
		highlightEntryId?: number | null;
		/**
		 * Story 56-1 (D11, AC-12) — charge 250 lignes de plus d'une section, avant ou après ; la page fait la
		 * requête et remplace le rapport. Absent : aucun bouton.
		 */
		onLoadMore?: (accountId: number, direction: LoadDirection) => Promise<void>;
	}
	let {
		dto,
		letterableAccountIds = new Set<number>(),
		fiscalYears = [],
		accountIdByNumber = new Map<string, number>(),
		highlightEntryId = null,
		onLoadMore,
	}: Props = $props();

	// ----- Story 56-1 (D4, AC-4 à AC-6) — surlignage, estompage, amenée à l'écran -----------------------

	/** La clé `(accountId, from, to, entryId)` d'un rapport surligné, ou `null`. */
	const highlightKey = $derived(
		highlightEntryId === null
			? null
			: `${dto.sections.map((s) => s.accountId).join(',')}|${dto.period.from}|${dto.period.to}|${highlightEntryId}`,
	);
	/** Vrai si une ligne chargée porte l'écriture surlignée. */
	const highlightShown = $derived(
		highlightEntryId !== null &&
			dto.sections.some((s) => s.lines.some((l) => l.entryId === highlightEntryId)),
	);
	// AC-4 : fond soutenu au premier rendu d'une clé, puis, un cadre peint plus tard, le fond pâle
	// (transition). Revue de code P1 (R1-3) : l'estompage est tenu PAR CLÉ — les lignes d'une clé neuve se
	// rendent d'emblée en fond soutenu, sans passer par le pâle de la clé précédente.
	let fadedKey = $state<string | null>(null);
	const faded = $derived(highlightKey !== null && fadedKey === highlightKey);
	// AC-5 : les clés déjà centrées DANS CETTE INSTANCE (une vue remontée centre de nouveau).
	const centered = new Set<string>();

	$effect(() => {
		const key = highlightKey;
		if (key === null || !highlightShown) return;
		if (untrack(() => fadedKey) === key) return;
		// Deux cadres (R1-3) ; Story 56-5 : la mécanique est partagée avec la vue d'une écriture.
		return afterFirstPaint(() => (fadedKey = key));
	});

	$effect(() => {
		const key = highlightKey;
		// Le centrage attend la fin de toute navigation : le `scrollTo(0, 0)` de fin de navigation de
		// SvelteKit ne le défait ainsi pas. L'effet relit `navigating.type` et repasse quand il devient nul.
		const busy = navigating.type !== null;
		if (key === null || !highlightShown || busy) return;
		untrack(() => {
			if (centered.has(key)) return;
			centered.add(key);
			void tick().then(centerHighlight);
		});
	});

	let root = $state<HTMLElement>();

	/**
	 * Centre la première ligne surlignée (AC-5) ; Story 56-5 (AC-8, D4) : le focus clavier va au lien de sa
	 * pièce (la ligne, faute de lien), sans défilement de plus.
	 */
	function centerHighlight(): void {
		const row = root?.querySelector<HTMLElement>('tr[data-scroll-target]');
		if (!row) return;
		row.scrollIntoView?.({ block: 'center' });
		const piece = row.querySelector<HTMLElement>('a[data-testid^="ledger-piece-link-"]');
		(piece ?? row).focus({ preventScroll: true });
	}

	// ----- Story 56-5 (AC-8, D4 récrite) — ouvrir une pièce, et revenir à sa ligne -----------------------

	/**
	 * Le clic sur la pièce d'une ligne. Sans modificateur ni autre bouton que le principal, la vue navigue
	 * elle-même (`openEntry`) ; sinon, le navigateur fait ce qu'il fait d'un lien, sans remplacement.
	 */
	function onPieceClick(e: MouseEvent, l: LedgerLine): void {
		if (e.defaultPrevented || e.button !== 0 || e.ctrlKey || e.shiftKey || e.metaKey || e.altKey) return;
		e.preventDefault();
		void openEntry(l.entryId, entryHref(l.entryId, l.lineId));
	}

	/**
	 * Remplace d'abord l'adresse courante par la même, `entryId` égal à l'écriture de la pièce (ordre canonique
	 * de `reports-url.ts`) — la page des Rapports la traite comme un changement d'`entryId` seul, sans requête,
	 * l'écriture étant chargée (D2) —, **puis**, ce remplacement fait, navigue vers l'écriture : le premier
	 * *Retour* ramène à cette ligne, surlignée, le focus sur sa pièce. Les deux `goto` se suivent (`await`) : un
	 * second `goto` lancé dans la même tâche pourrait abandonner le premier (55-1a). Sans compte filtré, l'adresse
	 * ne peut pas porter d'écriture (`entryId` n'y vaut rien) : pas de remplacement.
	 */
	async function openEntry(entryId: number, href: string): Promise<void> {
		const current = page.url.search.replace(/^\?/, '');
		const p = parseReportUrl(
			new URLSearchParams(current),
			fiscalYears.map((f) => f.id),
		);
		if (p.tab === 'general-ledger') {
			const search = buildReportSearch({ ...p, tab: 'general-ledger', entryId });
			if (search !== current) {
				try {
					await goto(`${page.url.pathname}?${search}`, { replaceState: true, keepFocus: true, noScroll: true });
				} catch {
					// Un remplacement manqué n'empêche pas d'ouvrir l'écriture.
				}
			}
		}
		// Revue de code P1 de la 56-5 (R1-6) — l'appelant jette la promesse (`void`) : une navigation rejetée est
		// tracée ici, sans rejet non géré (même trace que `errorMessageOf`).
		try {
			await goto(href);
		} catch (err) {
			console.error('[GeneralLedgerView.openEntry]', err);
		}
	}

	/** Les classes d'une ligne surlignée (`<tr>`), ou rien. */
	function rowClass(l: LedgerLine): string {
		if (l.entryId !== highlightEntryId) return '';
		return faded ? HIGHLIGHT_CLASSES.row : HIGHLIGHT_CLASSES.rowInitial;
	}

	// ----- Story 56-1 (D11, AC-12) — charger les lignes précédentes ou suivantes ------------------------

	/** La section dont un chargement est en vol (un à la fois). */
	let loadingAccount = $state<number | null>(null);

	/**
	 * Un clic sur « Charger » : le bouton garde le focus (`aria-disabled`, jamais `disabled`, qui le lui
	 * ferait perdre) ; s'il disparaît, tout étant chargé, le focus va à la première ligne chargée. Un seul
	 * chargement à la fois : pendant qu'il court, TOUS les boutons « Charger » portent `aria-disabled` (R1-5).
	 */
	async function loadMore(s: LedgerSection, direction: LoadDirection): Promise<void> {
		if (!onLoadMore || loadingAccount !== null) return;
		const before = new Set(s.lines.map((l) => l.lineId));
		const accountId = s.accountId;
		loadingAccount = accountId;
		try {
			await onLoadMore(accountId, direction);
		} finally {
			loadingAccount = null;
		}
		await tick();
		const button = root?.querySelector<HTMLElement>(
			`[data-testid="ledger-load-${direction}-${accountId}"]`,
		);
		if (button) {
			button.focus();
			return;
		}
		const section = dto.sections.find((x) => x.accountId === accountId);
		const first = section?.lines.find((l) => !before.has(l.lineId));
		if (first) {
			root
				?.querySelector<HTMLElement>(`tr[data-line-id="${first.lineId}"]`)
				?.focus({ preventScroll: true });
		}
	}

	// Story 55-2 (AC-5, D8) — le titre d'une section n'est un lien que si le rapport en rend plusieurs : un
	// lien vers le compte qu'on lit déjà n'apprend rien.
	const titleLinked = $derived(dto.sections.length > 1);

	/**
	 * Story 15-1c-ii (AC9, C-15-1c-20) — les colonnes, **une seule fois** : les
	 * en-têtes s'en déduisent, et chaque `colspan` aussi. « Lettrage » est la
	 * dernière, si bien que « Débit » et « Crédit » ne bougent pas et que les
	 * totaux du pied restent dessous. Story 55-3b (AC-6) : « Justificatifs »,
	 * après « Libellé », n'est présente que si une ligne du rapport en porte un
	 * (`columns`, liste effective) — les `colspan` se dérivent de cette liste.
	 * Story 81-5b (AC-2) : « Code TVA », après « Justificatifs » et avant
	 * « Contrepartie », suit la même mécanique (présente si une ligne du rapport
	 * rendu porte un code — la page reçue, le grand livre se servant par pages).
	 *
	 * ⚠️ Avant la story 15-1c-ii, les `colspan` étaient écrits en dur (7, 8, 5) : une
	 * colonne de plus les aurait tous laissés faux, sans rien qui rougisse.
	 */
	const ALL_COLUMNS = [
		{ id: 'date', right: false },
		{ id: 'piece', right: false },
		{ id: 'journal', right: false },
		{ id: 'description', right: false },
		{ id: 'documents', right: false },
		{ id: 'vat', right: false },
		{ id: 'counterpart', right: false },
		{ id: 'debit', right: true },
		{ id: 'credit', right: true },
		{ id: 'running', right: true },
		{ id: 'lettering', right: false }
	] as const;
	type ColumnId = (typeof ALL_COLUMNS)[number]['id'];

	// Story 55-3b (AC-6) — condition sur le RAPPORT, non sur la section : toutes les sections ont alors le
	// même nombre d'en-têtes.
	const hasDocuments = $derived(dto.sections.some((s) => s.lines.some((l) => l.hasDocuments)));
	// Story 81-5b (AC-2) — même condition sur le rapport pour le code TVA.
	const hasVatCode = $derived(dto.sections.some((s) => s.lines.some((l) => l.vatCode)));
	const columns = $derived(
		ALL_COLUMNS.filter(
			(c) => (c.id !== 'documents' || hasDocuments) && (c.id !== 'vat' || hasVatCode),
		),
	);

	/** Le nombre de colonnes : la constante d'où se calcule tout `colspan`. */
	const COLUMN_COUNT = $derived(columns.length);
	const indexOf = (id: ColumnId) => columns.findIndex((c) => c.id === id);
	/** Libellé d'une ligne de solde : tout ce qui précède le solde progressif. */
	const BALANCE_LABEL_SPAN = $derived(indexOf('running'));
	/** Cellules vides après le solde progressif (la colonne « Lettrage »). */
	const AFTER_BALANCE = $derived(COLUMN_COUNT - BALANCE_LABEL_SPAN - 1);
	/** Libellé du total des mouvements : tout ce qui précède « Débit ». */
	const MOVEMENTS_LABEL_SPAN = $derived(indexOf('debit'));
	/** Cellules vides après « Crédit » dans le total des mouvements. */
	const AFTER_MOVEMENTS = $derived(COLUMN_COUNT - indexOf('credit') - 1);

	/**
	 * Seconde ligne d'un mouvement en devise (#1306) : une cellule vide jusqu'à « Libellé », puis
	 * le texte jusqu'au bout. La position est contrôlée au rendu par `GeneralLedgerView.test.ts`.
	 */
	const FX_OFFSET_SPAN = $derived(indexOf('description'));
	const FX_TEXT_SPAN = $derived(COLUMN_COUNT - FX_OFFSET_SPAN);

	// Story 55-3b (AC-6) — une instance du dialogue des justificatifs pour toute la vue.
	let documents = $state<ReturnType<typeof EntryDocuments>>();

	/** Libellé d'un en-tête — un appel littéral par clé, que lisent les gardes i18n. */
	function columnLabel(id: ColumnId): string {
		switch (id) {
			case 'date':
				return i18nMsg('reports-column-entry-date', 'Date');
			case 'piece':
				return i18nMsg('reports-ledger-column-piece', 'Pièce');
			case 'journal':
				return i18nMsg('reports-ledger-column-journal', 'Journal');
			case 'description':
				return i18nMsg('reports-column-description', 'Libellé');
			case 'documents':
				return i18nMsg('reports-nav-ledger-column-documents', 'Justificatifs');
			case 'vat':
				return i18nMsg('reports-ledger-column-vat-code', 'Code TVA');
			case 'counterpart':
				return i18nMsg('reports-ledger-column-counterpart', 'Contrepartie');
			case 'debit':
				return i18nMsg('reports-column-debit', 'Débit');
			case 'credit':
				return i18nMsg('reports-column-credit', 'Crédit');
			case 'running':
				return i18nMsg('reports-ledger-column-running', 'Solde progressif');
			case 'lettering':
				return i18nMsg('reports-ledger-column-lettering', 'Lettrage');
		}
	}

	const fmt = formatReportAmount;

	/**
	 * La rupture d'exercice à afficher AVANT la ligne d'indice `idx`, s'il y en
	 * a une — même règle que `LedgerSection::break_before` (kesh-report), qui
	 * sert le PDF et le CSV.
	 *
	 * Une rupture précède la première ligne de son nouvel exercice et en porte la
	 * date. Entre deux lignes, elle se reconnaît au changement d'exercice : c'est
	 * celle qui clôt l'exercice de la ligne précédente — jamais à la date seule.
	 * En tête de section, aucune ligne précédente ne dit quel exercice se clôt :
	 * c'est alors la rupture datée du jour de la ligne, qui clôt un autre
	 * exercice que le sien (#777 — l'ouverture appartient à l'exercice qui
	 * contient le début de la période, et la première ligne peut tomber dans le
	 * suivant).
	 */
	function breakBefore(section: LedgerSection, idx: number) {
		const cur = section.lines[idx];
		if (idx > 0) {
			const prev = section.lines[idx - 1];
			if (prev.fiscalYearId === cur.fiscalYearId) return null;
			return (
				section.fiscalYearBreaks.find((b) => b.closingFiscalYearId === prev.fiscalYearId) ?? null
			);
		}
		return (
			section.fiscalYearBreaks.find(
				(b) => b.date === cur.entryDate && b.closingFiscalYearId !== cur.fiscalYearId,
			) ?? null
		);
	}

	/**
	 * Les ruptures qu'aucune ligne ne suit : une fin d'exercice franchie après la
	 * dernière ligne de la période (#778). Elles s'affichent sous les lignes —
	 * toutes, quand la section n'en a aucune. Ce sont celles que `breakBefore`
	 * ne place devant aucune ligne : chaque rupture s'affiche une fois, aucune ne
	 * se perd (même règle que `LedgerSection::trailing_breaks`).
	 */
	function trailingBreaks(section: LedgerSection) {
		const placees = new Set(
			section.lines.map((_, idx) => breakBefore(section, idx)?.closingFiscalYearId),
		);
		return section.fiscalYearBreaks.filter((b) => !placees.has(b.closingFiscalYearId));
	}

	/** Un montant nul ne s'écrit pas : une colonne débit/crédit reste vide. */
	function amountOrBlank(v: string): string {
		return Number(v) === 0 ? '' : fmt(v);
	}

	/**
	 * Le numéro de pièce, préfixé de son exercice dès que la période en traverse
	 * plusieurs.
	 *
	 * ⚠️ Sans ce préfixe, « pièce n° 12 » ne désigne rien : le numéro repart à 1
	 * à chaque exercice, et un extrait qui en couvre deux en contient alors deux.
	 */
	function piece(s: LedgerSection, l: LedgerLine): string {
		return s.fiscalYearBreaks.length === 0
			? String(l.entryNumber)
			: `${l.fiscalYearName}/${l.entryNumber}`;
	}

	/**
	 * Story 37-4 (AC-2) — la seconde ligne d'un mouvement d'un compte en devise :
	 * « USD 31.35 × 0.8808 · solde USD 1'233.57 », ou, pour une réévaluation,
	 * « Réévaluation au cours X · solde … », sans montant en devise. La devise est
	 * celle du compte (la section), jamais d'une ligne.
	 */
	function fxMovement(currency: string, l: LedgerLine): string {
		const rate = formatRate(l.exchangeRate);
		const balance = formatCurrencyAmount(currency, l.runningBalanceCurrency);
		if (l.rateSource === 'revaluation') {
			return i18nMsg(
				'reports-fx-revaluation-balance',
				'Réévaluation au cours { $rate } · solde { $balance }',
				{ rate, balance },
			);
		}
		const amount = Big(l.debitCurrency ?? '0').plus(l.creditCurrency ?? '0').toString();
		return i18nMsg('reports-fx-movement', '{ $amount } × { $rate } · solde { $balance }', {
			amount: formatCurrencyAmount(currency, amount),
			rate,
			balance,
		});
	}
</script>

{#snippet fxBalance(currency: string | undefined, v: string | undefined, testid: string)}
	<!-- Story 37-4 — le même solde en devise, compte en devise seulement. -->
	{#if currency}
		<span class="ml-2 font-mono text-xs text-gray-600" data-testid={testid}
			>{formatCurrencyAmount(currency, v)}</span
		>
	{/if}
{/snippet}

{#snippet fyBreak(brk: FiscalYearBreak, currency: string | undefined)}
	<tr class="border-y bg-indigo-50 text-xs text-indigo-900" data-testid="ledger-fy-break">
		<td class="px-2 py-1" colspan={BALANCE_LABEL_SPAN}>
			{formatSwissDate(brk.date)} — {i18nMsg(
				'reports-ledger-fy-break',
				"Clôture de l'exercice — le solde repart de zéro",
			)}
			{@render fxBalance(currency, brk.closingBalanceCurrency, 'ledger-fy-break-fx')}
		</td>
		<td class="px-2 py-1 text-right font-mono">{fmt(brk.closingBalance)}</td>
		{#each { length: AFTER_BALANCE }, i (i)}<td class="px-2 py-1"></td>{/each}
	</tr>
{/snippet}

{#snippet loadButton(s: LedgerSection, direction: LoadDirection, count: number)}
	<button
		type="button"
		class="m-2 rounded border border-border px-3 py-1 text-xs aria-disabled:opacity-50"
		aria-disabled={loadingAccount !== null ? 'true' : undefined}
		onclick={() => loadMore(s, direction)}
		data-testid="ledger-load-{direction}-{s.accountId}"
	>
		{#if direction === 'previous'}
			{i18nMsg('reports-ledger-load-previous', `Charger les ${count} précédentes`, { count })}
		{:else}
			{i18nMsg('reports-ledger-load-next', `Charger les ${count} suivantes`, { count })}
		{/if}
	</button>
{/snippet}

<section class="space-y-6" data-testid="general-ledger" bind:this={root}>
	<!-- Story 55-1a (AC-17) — la période réelle de la réponse, et l'exercice dont elle est l'entier ou une partie. -->
	<header>
		<ReportPeriodHeading from={dto.period.from} to={dto.period.to} {fiscalYears} />
	</header>

	{#if dto.sections.length === 0}
		<p class="rounded bg-blue-50 p-4 text-blue-900" role="status">
			{i18nMsg('reports-ledger-empty', 'Aucun compte à afficher sur cette période.')}
		</p>
	{:else if highlightEntryId !== null && !highlightShown}
		<!-- Story 56-1 (AC-6) — l'écriture demandée n'a aucune ligne parmi les lignes chargées : avec la fenêtre
		     autour de l'écriture (D11), elle n'a pas de ligne sur ce compte dans la période. -->
		<p
			class="rounded bg-amber-50 p-3 text-sm text-amber-900"
			role="status"
			data-testid="ledger-entry-not-shown"
		>
			{i18nMsg(
				'reports-ledger-entry-not-shown-absent',
				"L'écriture demandée n'a pas de ligne sur ce compte dans cette période.",
			)}
		</p>
	{/if}

	{#each dto.sections as s (s.accountId)}
		<article class="rounded border" data-testid="ledger-section-{s.accountNumber}">
			<header class="flex flex-wrap items-baseline gap-2 border-b bg-gray-50 px-3 py-2">
				<span class="font-mono font-semibold" data-testid="ledger-title-{s.accountNumber}"
					><AccountLink
						accountId={s.accountId}
						number={s.accountNumber}
						from={dto.period.from}
						to={dto.period.to}
						linked={titleLinked}
					/></span
				>
				<AccountInfo
					accountId={s.accountId}
					number={s.accountNumber}
					name={s.accountName}
					date={dto.period.to}
					testId="account-info-{s.accountNumber}"
				/>
				<span class="font-semibold">{s.accountName}</span>
				{#if s.currency}
					<span
						class="rounded bg-sky-100 px-1 font-mono text-xs text-sky-900"
						data-testid="ledger-currency-{s.accountNumber}">{s.currency}</span
					>
				{/if}
				{#if !s.active}
					<span class="rounded bg-gray-200 px-1 text-xs"
						>{i18nMsg('reports-ledger-archived', 'archivé')}</span
					>
				{/if}
				{#if s.unnaturalBalance}
					<span
						class="rounded bg-amber-100 px-2 text-xs text-amber-900"
						title={i18nMsg(
							'reports-ledger-unnatural-hint',
							'Ce compte présente un solde du côté opposé à sa nature. À vérifier.',
						)}
						data-testid="ledger-unnatural"
					>
						⚠️ {i18nMsg('reports-ledger-unnatural', 'Solde contre nature')}
					</span>
				{/if}
				{#if letterableAccountIds.has(s.accountId)}
					<!-- Story 15-1c-ii (AC9) — les postes ouverts au dernier jour affiché :
					     leur total égale la clôture de la section, au signe près (le Grand
					     livre la montre du côté naturel du compte, l'écran en valeur
					     absolue suivie de « débiteur » ou « créditeur »). -->
					<a
						class="ml-auto text-xs text-primary underline"
						href={openItemsHref(s.accountId, dto.period.to)}
						data-testid="ledger-open-items-{s.accountNumber}"
						>{i18nMsg('reports-ledger-open-items-link', 'Postes ouverts de ce compte')}</a
					>
				{/if}
			</header>

			{#if onLoadMore && previousCount(s) > 0}
				{@render loadButton(s, 'previous', previousCount(s))}
			{/if}
			<table class="w-full border-collapse text-sm">
				<thead>
					<tr class="border-b text-left">
						{#each columns as c (c.id)}
							<th class="px-2 py-1" class:text-right={c.right} data-testid="ledger-column-{c.id}">{columnLabel(c.id)}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					<tr class="border-b bg-gray-50/50 italic">
						<td class="px-2 py-1" colspan={BALANCE_LABEL_SPAN}>
							{i18nMsg('reports-ledger-opening', "Solde d'ouverture")}
							{@render fxBalance(s.currency, s.openingCurrency, 'ledger-opening-fx')}
						</td>
						<td class="px-2 py-1 text-right font-mono" data-testid="ledger-opening">
							{fmt(s.opening)}
						</td>
						{#each { length: AFTER_BALANCE }, i (i)}<td class="px-2 py-1"></td>{/each}
					</tr>

					{#each s.lines as l, idx (l.lineId)}
						{@const brk = breakBefore(s, idx)}
						{@const hl = l.entryId === highlightEntryId}
						{#if brk}
							{@render fyBreak(brk, s.currency)}
						{/if}
						<!-- Story 56-1 (AC-4, AC-5) — une ligne de l'écriture surlignée : fond, bordure gauche, `aria-current`,
						     et `data-scroll-target` (la vue la centre ; le module de Retour n'applique pas sa position). -->
						<tr
							class="border-b last:border-b-0 {rowClass(l)}"
							aria-current={hl ? 'true' : undefined}
							data-testid={hl ? 'ledger-line-highlighted' : undefined}
							data-scroll-target={hl ? '' : undefined}
							data-line-id={l.lineId}
							tabindex="-1"
						>
							<td class="px-2 py-1 whitespace-nowrap {hl ? HIGHLIGHT_CLASSES.firstCell : ''}"
								>{formatSwissDate(l.entryDate)}</td
							>
							<!-- Story 56-5 (AC-2 BE2, AC-8) — la pièce ouvre l'écriture sur cette ligne. -->
							<td class="px-2 py-1 font-mono"
								><EntryLink
									entryId={l.entryId}
									label={piece(s, l)}
									lineId={l.lineId}
									testId="ledger-piece-link-{l.lineId}"
									onclick={(e) => onPieceClick(e, l)}
								/></td
							>
							<td class="px-2 py-1">{l.journal}</td>
							<td class="px-2 py-1">{l.description}</td>
							{#if hasDocuments}
								<!-- Story 55-3b (AC-6) — la même icône que le Journal, le même dialogue. -->
								<td class="px-2 py-1 text-center">
									{#if l.hasDocuments}
										{@render entryDocumentsButton({
											label: entryDocumentsTitle(piece(s, l)),
											testId: `ledger-entry-documents-${l.lineId}`,
											onOpen: (el) => documents?.openFor(l.entryId, entryDocumentsTitle(piece(s, l)), el),
										})}
									{/if}
								</td>
							{/if}
							{#if hasVatCode}
								<!-- Story 81-5b (AC-2) — le code TVA de la ligne (vide sans code). -->
								<td class="px-2 py-1 font-mono text-xs" data-testid="ledger-vat-code-{l.lineId}"
									>{l.vatCode ?? ''}</td
								>
							{/if}
							<!-- Story 55-2 (AC-4, D8) — chaque contrepartie ouvre son grand livre, même période ; « , » entre elles. -->
							<td class="px-2 py-1 font-mono text-xs" data-testid="ledger-counterpart-{l.lineId}"
								>{#each l.counterpart as num, i (i)}{#if i > 0}{', '}{/if}<AccountLink
										accountId={accountIdByNumber.get(num) ?? null}
										number={num}
										from={dto.period.from}
										to={dto.period.to}
									/>{/each}</td
							>
							<td class="px-2 py-1 text-right font-mono">{amountOrBlank(l.debit)}</td>
							<td class="px-2 py-1 text-right font-mono">{amountOrBlank(l.credit)}</td>
							<td class="px-2 py-1 text-right font-mono">{fmt(l.runningBalance)}</td>
							<td class="px-2 py-1" data-testid="ledger-lettering-{l.lineId}">
								{#if l.letteringCode}<LetteringCodeLink code={l.letteringCode} />{/if}
							</td>
						</tr>
						{#if s.currency}
							<!-- Story 37-4 (AC-2) — seconde ligne, en devise du compte. -->
							<tr
								class="border-b text-xs text-gray-600 {rowClass(l)}"
								aria-current={hl ? 'true' : undefined}
								data-testid="ledger-fx-{l.lineId}"
							>
								<td
									class="px-2 pb-1 {hl ? HIGHLIGHT_CLASSES.firstCell : ''}"
									colspan={FX_OFFSET_SPAN}
								></td>
								<td class="px-2 pb-1 font-mono" colspan={FX_TEXT_SPAN}
									>{fxMovement(s.currency, l)}</td
								>
							</tr>
						{/if}
					{:else}
						<!-- #777/#778 — « l'ouverture reste due » est faux quand une rupture
						     finale la clôt dans la période : le message le dit alors. -->
						<tr data-testid="ledger-no-movement">
							<td class="px-2 py-2 text-sm italic text-gray-500" colspan={COLUMN_COUNT}>
								{#if trailingBreaks(s).length > 0}
									{i18nMsg(
										'reports-ledger-no-movement-closed',
										"Aucun mouvement sur la période. L'exercice de l'ouverture se clôt dans la période : le solde repart de zéro.",
									)}
								{:else}
									{i18nMsg(
										'reports-ledger-no-movement',
										"Aucun mouvement sur la période. Le solde d'ouverture reste dû.",
									)}
								{/if}
							</td>
						</tr>
					{/each}
					{#each trailingBreaks(s) as brk (brk.closingFiscalYearId)}
						{@render fyBreak(brk, s.currency)}
					{/each}
				</tbody>
				<tfoot>
					<tr class="border-t border-text-muted">
						<td class="px-2 py-1" colspan={MOVEMENTS_LABEL_SPAN}>
							{i18nMsg('reports-ledger-movements-total', 'Total des mouvements')}
							{#if s.currency}
								<!-- Story 37-4 — les seuls totaux en devise : ceux d'une section. -->
								<span class="ml-2 font-mono text-xs text-gray-600" data-testid="ledger-totals-fx"
									>{i18nMsg('reports-fx-totals', 'débit { $debit } · crédit { $credit }', {
										debit: formatCurrencyAmount(s.currency, s.totalDebitCurrency),
										credit: formatCurrencyAmount(s.currency, s.totalCreditCurrency),
									})}</span
								>
							{/if}
						</td>
						<td class="px-2 py-1 text-right font-mono">{fmt(s.totalDebit)}</td>
						<td class="px-2 py-1 text-right font-mono">{fmt(s.totalCredit)}</td>
						{#each { length: AFTER_MOVEMENTS }, i (i)}<td class="px-2 py-1"></td>{/each}
					</tr>
					<tr class="border-t border-text-muted font-semibold">
						<td class="px-2 py-1" colspan={BALANCE_LABEL_SPAN}>
							{i18nMsg('reports-ledger-closing', 'Solde de clôture')}
							{@render fxBalance(s.currency, s.closingCurrency, 'ledger-closing-fx')}
						</td>
						<td class="px-2 py-1 text-right font-mono" data-testid="ledger-closing">
							{fmt(s.closing)}
						</td>
						{#each { length: AFTER_BALANCE }, i (i)}<td class="px-2 py-1"></td>{/each}
					</tr>
				</tfoot>
			</table>

			<!-- Story 56-1 (D11, AC-12) — la limite des 500 lignes est levée : la fenêtre se dit, et les lignes
			     suivantes se chargent (l'avis de troncature d'avant est retiré). -->
			{#if onLoadMore && nextCount(s) > 0}
				{@render loadButton(s, 'next', nextCount(s))}
			{/if}
			{#if showsWindowRange(s)}
				<p
					class="border-t px-3 py-2 text-xs text-gray-600"
					role="status"
					data-testid="ledger-window-range-{s.accountId}"
				>
					{i18nMsg(
						'reports-ledger-window-range',
						`Lignes ${(s.offset ?? 0) + (s.lines.length > 0 ? 1 : 0)} à ${(s.offset ?? 0) + s.lines.length} sur ${s.lineCount}`,
						{
							first: (s.offset ?? 0) + (s.lines.length > 0 ? 1 : 0),
							last: (s.offset ?? 0) + s.lines.length,
							total: s.lineCount,
						},
					)}
				</p>
			{/if}
		</article>
	{/each}
	<EntryDocuments bind:this={documents} />
</section>
