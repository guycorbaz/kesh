<script lang="ts">
	// Story 74-4a (D7 à D10) — la bulle d'information « i » d'un compte : une petite icône à côté du numéro ou du
	// champ du compte ; un clic (ou Entrée, Espace) ouvre, sans quitter la page, une bulle qui montre le nom du
	// compte, son solde d'ouverture de l'exercice, son solde à la date du contexte, ses cinq derniers mouvements
	// (chacun ouvre son écriture) et « Ouvrir le grand livre ».
	//
	// - **Aucune requête avant l'ouverture, une à chaque ouverture** (pas de cache : une saisie qui vient d'être
	//   enregistrée doit paraître). Une réponse arrivée pour une ouverture précédente est ignorée.
	// - Survol : le `title` du bouton est le **nom seul** quand la page le connaît, sinon un libellé générique.
	// - Bulle **non modale** (`trapFocus={false}`, validation P3, M2) : Échap ferme et rend le focus à la « i » ; un
	//   clic à côté ferme sans reprendre le focus (dans une saisie, le champ cliqué le garde). `bits-ui` ne pose ni
	//   rôle ni nom sur le contenu : `role="dialog"` et `aria-labelledby` sont posés ici, et le chargement comme
	//   l'erreur s'annoncent dans une région `role="status"` toujours présente.
	// - `newTab` : les liens de la bulle s'ouvrent dans un nouvel onglet — sur un formulaire de saisie, qui n'a
	//   pas la garde des modifications non enregistrées (D9).
	// - **Montage paresseux** (validation P2, M2) : jusqu'à la première ouverture, la « i » n'est qu'un `<button>`
	//   natif ; le `Popover` de `bits-ui` n'est monté qu'à ce moment-là, ancré sur ce bouton (`customAnchor`). Un
	//   journal de milliers de lignes ne porte donc que des boutons. Le bouton tient lui-même `aria-expanded`,
	//   `aria-haspopup` et le retour du focus.
	import { Popover } from 'bits-ui';
	import { Info } from '@lucide/svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { authState } from '$lib/app/stores/auth.svelte';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import AccountLink from './AccountLink.svelte';
	import { anneesDe, nomParDefaut } from './fiscal-year-menu';
	import { formatCurrencyAmount, formatReportAmount, getAccountSummary } from './reports.api';
	import type { AccountSummaryDto } from './reports.types';
	import { isIsoDate } from '$lib/features/bank-import/manual-statement';

	type Props = {
		/** Le compte ; nul ou absent : rien n'est rendu. */
		accountId: number | null | undefined;
		/** Le numéro, pour le nom accessible du bouton (« Informations sur le compte 1020 »). */
		number?: string;
		/** Le nom du compte, s'il est connu de la page : le survol du bouton. */
		name?: string;
		/** La date du contexte (`AAAA-MM-JJ`) ; absente ou illisible : la date du jour (côté serveur). */
		date?: string | null;
		/** Les liens de la bulle s'ouvrent dans un nouvel onglet (saisies). */
		newTab?: boolean;
		/** `data-testid` du bouton ; celui de la bulle en dérive (`<testId>-content`). */
		testId?: string;
	};

	let { accountId, number, name, date = null, newTab = false, testId = 'account-info' }: Props = $props();

	/**
	 * Une cible d'au moins 24 × 24 px (WCAG 2.5.8), la couleur des liens et un anneau de focus visible — le
	 * motif de `LedgerIconLink`. ⚠️ Chaîne littérale entière : Tailwind ne voit que les classes écrites telles
	 * quelles.
	 */
	const BUTTON_CLASS =
		'inline-flex h-6 w-6 shrink-0 items-center justify-center rounded align-middle text-indigo-700 hover:bg-indigo-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-700';

	/** Une date ISO `AAAA-MM-JJ` valide, sinon rien (le champ d'une saisie peut être vide pendant la frappe). */
	function isoDate(d: string | null | undefined): string | undefined {
		// Années de 1000 à 9999 seulement : le serveur refuse les autres (`borner`), une saisie partielle
		// (« 0002-03-04 ») retombe sur le jour.
		return d && /^[1-9]/.test(d) && isIsoDate(d) ? d : undefined;
	}

	let open = $state(false);
	/** Vrai dès la première ouverture : le `Popover` est alors monté, et le reste. */
	let armed = $state(false);
	let button = $state<HTMLButtonElement | null>(null);
	let summary = $state<AccountSummaryDto | null>(null);
	let failed = $state(false);
	let seq = 0;
	/** Vrai quand la fermeture vient d'un clic à côté : le focus n'est alors pas repris. */
	let closedOutside = false;
	const uid = `account-info-${Math.random().toString(36).slice(2, 10)}`;

	const visible = $derived(accountId != null && authState.currentUser != null);
	const buttonLabel = $derived(
		number
			? i18nMsg('reports-account-info-open', 'Informations sur le compte { $number }', { number })
			: i18nMsg('reports-account-info-open-generic', 'Informations sur le compte'),
	);
	const buttonTitle = $derived(
		name && name.trim() !== '' ? name : i18nMsg('reports-account-info-open-generic', 'Informations sur le compte'),
	);

	/** Une lecture par ouverture ; une réponse venue pour une ouverture précédente est ignorée. */
	async function load(id: number): Promise<void> {
		const mine = ++seq;
		summary = null;
		failed = false;
		try {
			const s = await getAccountSummary(id, isoDate(date));
			if (mine === seq && open) summary = s;
		} catch {
			if (mine === seq && open) failed = true;
		}
	}

	/** Le clic (ou Entrée, Espace) sur la « i » : ouvre, ou ferme si la bulle l'est déjà. */
	function toggle(): void {
		if (open) {
			close();
			return;
		}
		if (accountId == null) return;
		armed = true;
		open = true;
		void load(accountId);
	}

	/** Fermeture venue de la bulle (Échap, clic à côté). */
	function onOpenChange(next: boolean): void {
		if (!next) {
			// Une réponse encore en vol n'écrira plus rien.
			seq++;
		}
	}

	function close(): void {
		open = false;
		seq++;
	}

	/** Ce qui reçoit le focus à une fermeture par *Tab* (le champ qui suit la « i ») ; sinon la « i ». */
	let focusAfterClose: HTMLElement | null = null;

	const TABBABLE =
		'a[href], button:not([disabled]), input:not([disabled]):not([type="hidden"]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

	/**
	 * Les éléments atteignables par *Tab* sous `root`, dans l'ordre du document : ni masqués (`hidden`, `inert`,
	 * `display: none`, `visibility: hidden` — `checkVisibility`, là où le navigateur l'a), ni désactivés (`:disabled`,
	 * qui couvre un champ d'un `fieldset` désactivé sans écarter ses liens).
	 */
	function tabbables(root: ParentNode): HTMLElement[] {
		return [...root.querySelectorAll<HTMLElement>(TABBABLE)].filter(
			(el) =>
				el.tabIndex >= 0 &&
				!el.matches(':disabled') &&
				el.closest('[hidden], [inert]') === null &&
				el.checkVisibility?.({ checkVisibilityCSS: true, visibilityProperty: true }) !== false,
		);
	}

	/**
	 * Revue P1, E1 — la bulle vit en fin de `<body>` (portail) : sans cette reprise, *Tab* après son dernier lien
	 * partirait en fin de document. *Tab* au bout de la bulle la ferme et passe au champ qui suit la « i » ;
	 * *Maj+Tab* à son début la ferme et rend le focus à la « i ». La position clavier de la saisie est gardée.
	 */
	function onContentKeydown(e: KeyboardEvent): void {
		if (e.key !== 'Tab' || button === null) return;
		const content = e.currentTarget as HTMLElement;
		const inside = tabbables(content);
		const active = document.activeElement;
		if (e.shiftKey) {
			if (inside.length > 0 && active !== inside[0] && active !== content) return;
			focusAfterClose = null;
		} else {
			if (inside.length > 0 && active !== inside[inside.length - 1]) return;
			const page = tabbables(document).filter((el) => !content.contains(el));
			const at = page.indexOf(button);
			// La « i » introuvable dans la liste : on ne devine pas, le focus revient à la « i ».
			focusAfterClose = at >= 0 ? (page[at + 1] ?? null) : null;
		}
		e.preventDefault();
		close();
	}
</script>

{#if visible && accountId != null}
	<button
		bind:this={button}
		type="button"
		class={BUTTON_CLASS}
		aria-label={buttonLabel}
		title={buttonTitle}
		aria-haspopup="dialog"
		aria-expanded={open}
		aria-controls={open ? `${uid}-content` : undefined}
		data-testid={testId}
		onclick={toggle}
	>
		<Info class="h-4 w-4" aria-hidden="true" />
	</button>
	{#if armed}
		<Popover.Root bind:open {onOpenChange}>
			<Popover.Portal>
				<Popover.Content
					id="{uid}-content"
					role="dialog"
					aria-labelledby="{uid}-title"
					customAnchor={button}
					side="bottom"
					align="start"
					sideOffset={4}
					collisionPadding={8}
					trapFocus={false}
					onInteractOutside={(e) => {
						// Le clic sur la « i » elle-même est son affaire (`toggle`).
						if (button && e.target instanceof Node && button.contains(e.target)) e.preventDefault();
						// Un clic à côté — dans un autre champ d'une saisie — garde son focus (validation P3, M2).
						else closedOutside = true;
					}}
					onCloseAutoFocus={(e) => {
						e.preventDefault();
						// Échap ou un lien : le focus revient à la « i » ; *Tab* au bout de la bulle : au champ qui la
						// suit ; un clic à côté : il reste où il est allé.
						if (!closedOutside) {
							const cible = focusAfterClose ?? button;
							cible?.focus();
							// Une cible qui refuse le focus ne le laisse pas tomber sur `<body>` : la « i » le reprend.
							if (cible !== button && !cible?.contains(document.activeElement)) button?.focus();
						}
						closedOutside = false;
						focusAfterClose = null;
					}}
					onkeydown={onContentKeydown}
					class="z-50 w-80 max-w-[calc(100vw-16px)] rounded-md border bg-white p-3 text-left font-sans text-sm font-normal shadow-lg"
					data-testid="{testId}-content"
				>
				<h2 id="{uid}-title" class="mb-2 font-semibold" data-testid="{testId}-name">
					{summary?.name ?? name ?? i18nMsg('reports-account-info-open-generic', 'Informations sur le compte')}
				</h2>
				<div role="status" class="text-xs text-muted-foreground" data-testid="{testId}-status">
					{#if failed}
						<p class="text-destructive">
							{i18nMsg('reports-account-info-error', "Les informations du compte n'ont pas pu être lues.")}
						</p>
					{:else if summary === null}
						<p>{i18nMsg('reports-account-info-loading', 'Chargement…')}</p>
					{/if}
				</div>
				{#if summary !== null}
					{@const s = summary}
					<dl class="grid grid-cols-[1fr_auto] gap-x-3 gap-y-1">
						<dt data-testid="{testId}-opening-label">
							<!-- Story 74-6 (D2) : un exercice au nom par défaut se dit par ses années, un nom saisi entre les
								guillemets de la langue, sans « exercice » devant (« l'exercice Exercice 2026 » redoublait). -->
							{#if s.fiscalYear === null}
								{i18nMsg('reports-account-info-opening-at', "Solde d'ouverture au { $date }", {
									date: formatSwissDate(s.from),
								})}
							{:else if s.fiscalYear.name === nomParDefaut(s.fiscalYear.startDate, s.fiscalYear.endDate)}
								{i18nMsg('reports-account-info-opening', "Solde d'ouverture de l'exercice { $years }", {
									years: anneesDe(s.fiscalYear.startDate, s.fiscalYear.endDate),
								})}
							{:else}
								{i18nMsg('reports-account-info-opening-named', "Solde d'ouverture de « { $name } »", {
									name: s.fiscalYear.name,
								})}
							{/if}
						</dt>
						<dd class="text-right font-mono" data-testid="{testId}-opening">{formatReportAmount(s.opening)}</dd>
						<dt data-testid="{testId}-balance-label">
							{i18nMsg('reports-account-info-balance', 'Solde au { $date }', { date: formatSwissDate(s.date) })}
						</dt>
						<dd class="text-right font-mono" data-testid="{testId}-balance">{formatReportAmount(s.balance)}</dd>
						{#if s.currency}
							<dt class="text-muted-foreground">{s.currency}</dt>
							<dd class="text-right font-mono text-muted-foreground" data-testid="{testId}-balance-currency">
								{formatCurrencyAmount(s.currency, s.balanceCurrency)}
							</dd>
						{/if}
					</dl>
					<h3 class="mt-3 mb-1 text-xs font-semibold uppercase text-muted-foreground">
						{i18nMsg('reports-account-info-movements', 'Derniers mouvements')}
					</h3>
					{#if s.lastMovements.length === 0}
						<p class="text-xs text-muted-foreground" data-testid="{testId}-no-movement">
							{s.fiscalYear
								? i18nMsg('reports-account-info-no-movement', "Aucun mouvement sur l'exercice jusqu'au { $date }.", {
										date: formatSwissDate(s.date),
									})
								: i18nMsg('reports-account-info-no-movement-at', "Aucun mouvement jusqu'au { $date }.", {
										date: formatSwissDate(s.date),
									})}
						</p>
					{:else}
						<ul class="space-y-1" data-testid="{testId}-movements">
							{#each s.lastMovements as m (m.lineId)}
								<li class="grid grid-cols-[auto_1fr_auto] items-baseline gap-2 text-xs">
									<span class="font-mono text-muted-foreground">{formatSwissDate(m.entryDate)}</span>
									<span class="truncate"
										><EntryLink
											entryId={m.entryId}
											label={m.description.trim() !== '' ? m.description : `#${m.entryNumber}`}
											{newTab}
											onclick={close}
											testId="{testId}-movement-{m.lineId}"
										/></span
									>
									<span class="text-right font-mono">{formatReportAmount(m.amount)}</span>
								</li>
							{/each}
						</ul>
					{/if}
					<p class="mt-3">
						<AccountLink
							accountId={s.accountId}
							label={i18nMsg('reports-account-info-ledger', 'Ouvrir le grand livre')}
							from={s.from}
							to={s.date}
							{newTab}
							onclick={close}
							testId="{testId}-ledger"
						/>
					</p>
				{/if}
				</Popover.Content>
			</Popover.Portal>
		</Popover.Root>
	{/if}
{/if}
