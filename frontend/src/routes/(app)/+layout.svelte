<script lang="ts">
	import { Separator } from '$lib/components/ui/separator';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { Button } from '$lib/components/ui/button';
	import { modeState, toggleMode } from '$lib/app/stores/mode.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { onboardingState } from '$lib/features/onboarding/onboarding.svelte';
	import { showIncompleteBanner } from '$lib/features/onboarding/onboarding-screens';
	import AppBrand from '$lib/shared/components/AppBrand.svelte';
	import { companyIdentity } from '$lib/app/stores/company-identity.svelte';
	import { providerMenu } from '$lib/features/bank-accounts/provider-menu.svelte';
	import type { ConfigurableProvider } from '$lib/features/bank-accounts/provider';
	import { watchTabTitle } from '$lib/shared/utils/tab-title';
	import { untrack } from 'svelte';
	import DemoBanner from '$lib/shared/components/DemoBanner.svelte';
	import IncompleteBanner from '$lib/shared/components/IncompleteBanner.svelte';
	// Story 31-1c (#503, AC31) — échec ou retard de la sauvegarde automatique (Admin).
	import BackupScheduleBanner from '$lib/features/admin-backup/BackupScheduleBanner.svelte';
	import ClientNumberIssuesBanner from '$lib/features/contacts/ClientNumberIssuesBanner.svelte';
	import ExchangeRateNoticesBanner from '$lib/features/exchange-rates/ExchangeRateNoticesBanner.svelte';
	import { LogOut, User, Settings, ChevronDown } from '@lucide/svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { userRoleLabel } from '$lib/shared/utils/role-label';
	import { appVersion } from '$lib/shared/utils/app-version.svelte';
	import { page } from '$app/state';
	// Story 56-2 (D5, AC-5) — Retour rend la position de défilement de la page d'origine.
	import { installReturnScroll } from '$lib/shared/navigation/return-scroll.svelte';
	// Story 56-3 (AC-9, D12) — le dialogue des modifications non enregistrées, monté une fois.
	import UnsavedChangesDialog from '$lib/shared/navigation/UnsavedChangesDialog.svelte';
	import { unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import {
		entreeCourante,
		readOpenChoice,
		resolveOpenGroup,
		writeOpenChoice,
		type SidebarTouch,
	} from '$lib/shared/utils/sidebar-accordion';

	type NavItem = (
		| { i18nKey: string; fallback: string; href: string }
		| { label: string; href: string }
	) & {
		/** Entrée du Comptable et de l'Administrateur, gardée à sa place dans `items` (#2176). */
		comptable?: true;
		/** Page d'un prestataire : n'est offerte que si la société a un compte chez lui (#1888). */
		provider?: ConfigurableProvider;
	};

	let { children } = $props();

	installReturnScroll();

	function handleKeydown(e: KeyboardEvent) {
		if ((e.ctrlKey || e.metaKey) && e.key === 's') {
			e.preventDefault();
			// Story 80-3 : la touche maintenue n'enregistre qu'une fois ; le navigateur reste retenu.
			if (!e.repeat) window.dispatchEvent(new CustomEvent('kesh:save'));
		}
		// Ctrl+N : la page des écritures (mode Expert, onboarding complété, rôle qui saisit des écritures).
		// Sur cette page, c'est elle qui ouvre la saisie, dans les deux modes.
		if (page.url.pathname === '/journal-entries') return;
		if ((e.ctrlKey || e.metaKey) && e.key === 'n' && isComptablePlus && modeState.value === 'expert' && onboardingState.loaded && onboardingState.stepCompleted >= 3) {
			e.preventDefault();
			import('$app/navigation').then(({ goto }) => goto('/journal-entries'));
		}
	}

	// #1582 — le nom de la comptabilité ouverte : lu au montage (`+layout.ts` a déjà redirigé
	// tout non-authentifié), vidé au démontage (le module `(app)` est démonté par `/onboarding`).
	// `untrack` : l'effet ne dépend pas de ce que `load()` écrit.
	$effect(() => {
		untrack(() => {
			void companyIdentity.load();
		});
		return () => companyIdentity.clear();
	});
	// Le titre de l'onglet porte le nom tant qu'il est connu (D5, D6).
	$effect(() => {
		const name = companyIdentity.name;
		if (!name) return;
		return watchTabTitle(name);
	});

	let isAdmin = $derived(authState.currentUser?.role === 'Admin');
	// #1888 — les comptes de prestataires, lus pour le Comptable et l'Administrateur. La clé est un
	// texte : `login()` pose un objet `currentUser` neuf à chaque renouvellement de session, et un
	// `$derived` primitif inchangé ne propage pas. Un autre utilisateur (donc peut-être une autre
	// société) la change : le nettoyage vide le magasin avant la relecture.
	const providerMenuKey = $derived.by(() => {
		const user = authState.currentUser;
		return user && (user.role === 'Admin' || user.role === 'Comptable')
			? `${user.userId}:${user.role}`
			: null;
	});
	$effect(() => {
		if (providerMenuKey === null) return;
		untrack(() => {
			void providerMenu.load();
		});
		return () => providerMenu.clear();
	});

	// Story 14-4 — entrées Comptable+ (miroir RBAC local `canModify()` du plan
	// comptable) : Consultation ne voit pas l'entrée (403 backend = filet).
	let isComptablePlus = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	// Story v014-1 : sidebar restructurée en groupes (Quotidien / Mensuel / Administration ;
	// « Loyers et baux » s'y ajoute à la story 80-6).
	// 4 pages orphelines pré-v014-1 ajoutées à Administration (Plan comptable, Exercices,
	// Profils bancaires, Règles d'affectation). Entrée « Payer » supprimée
	// (nom trompeur — c'est la configuration des comptes bancaires) et déplacée en
	// « Comptes bancaires » sous Administration. Items « Export global » et « Paramètres »
	// déplacés de leur ancien groupe sans label vers Administration. Items admin-only
	// (Utilisateurs, Facturation) fusionnés dans Administration via {#if isAdmin}.
	// ⚠️ **Le type de GROUPE ne portait que `label: string`** — c'est lui qui manquait, pas
	// `NavItem` (`:17-19`), déjà doté de la variante `{ i18nKey, fallback, href }` employée par
	// vingt entrées. Les trois clés `nav-quotidien` / `nav-mensuel` / `nav-administration`
	// **existaient déjà, traduites dans les quatre catalogues** : elles étaient écrites et
	// jamais câblées. (Story 23-3b, site 6.)
	type NavGroup = {
		key: string;
		i18nKey: string;
		fallback: string;
		/** Le groupe ne se montre que si la société a ce réglage (story 80-6, AC-15). */
		requires?: 'leases';
		items: NavItem[];
		comptableOnly?: NavItem[];
		adminOnly?: NavItem[];
	};
	const navGroups: NavGroup[] = [
		{
			key: 'quotidien',
			i18nKey: 'nav-quotidien',
			fallback: 'Quotidien',
			items: [
				{ i18nKey: 'nav-home', fallback: 'Accueil', href: '/' },
				{ i18nKey: 'nav-contacts', fallback: "Carnet d'adresses", href: '/contacts' },
				{ i18nKey: 'nav-products', fallback: 'Catalogue', href: '/products' },
				{ i18nKey: 'nav-invoices', fallback: 'Factures', href: '/invoices' },
				{ i18nKey: 'nav-invoicing-due-dates', fallback: 'Échéancier', href: '/invoices/due-dates' },
				{ i18nKey: 'nav-invoicing-reminders', fallback: 'Rappels', href: '/invoices/reminders' },
				{ i18nKey: 'nav-credit-notes', fallback: 'Avoirs', href: '/credit-notes' },
				{
					i18nKey: 'nav-supplier-invoices',
					fallback: 'Factures fournisseurs',
					href: '/supplier-invoices',
				},
				{
					// Story 30-2a (C-30-2-18) : « Documents à traiter », l'URL ne change pas.
					i18nKey: 'nav-supplier-invoices-import',
					fallback: 'Documents à traiter',
					href: '/supplier-invoices/import',
				},
				{
					i18nKey: 'nav-payment-batches',
					fallback: 'Paiements fournisseurs',
					href: '/payment-batches',
				},
				// ⚠️ Le français PRÉCISE, sur arbitrage de Guy : « Importer » seul était ambigu à
				// deux lignes de « Importer des factures » (libellé de la ligne voisine jusqu'à la
				// 0.13.x, devenu « Documents à traiter »). Aucun terme n'était attesté au catalogue.
				{
					i18nKey: 'nav-bank-import',
					fallback: 'Importer des relevés',
					href: '/bank-import',
				},
			],
		},
		{
			key: 'mensuel',
			i18nKey: 'nav-mensuel',
			fallback: 'Mensuel',
			// (Les trois items étaient les derniers en `label:` français en dur du groupe ;
			// traduits par la story 23-3b — la note qui reportait l'i18n « à v0.2 » est levée.)
			items: [
				{ i18nKey: 'nav-journal-entries', fallback: 'Écritures', href: '/journal-entries' },
				{ i18nKey: 'nav-reconciliation', fallback: 'Réconciliation', href: '/reconciliation', comptable: true },
				// Story 15-1c-i (#518) — l'écran des postes ouverts (lettrage).
				{ i18nKey: 'nav-open-items', fallback: 'Postes ouverts', href: '/open-items' },
				{ i18nKey: 'nav-reports', fallback: 'Rapports', href: '/reports' },
				// Story 83-2b (AC-1) — le décompte TVA tiré du grand livre, tous rôles.
				{ i18nKey: 'nav-vat-form', fallback: 'Décompte TVA', href: '/vat' },
				// Story 87-4 (AC-13) — l'échéancier de la TVA, tous rôles.
				{ i18nKey: 'nav-vat-calendar', fallback: 'Échéancier TVA', href: '/vat/calendar' },
			],
			// Story 38-11d (AC-3), 39-11d (AC-2) et 40-7d (AC-2) — les pages de PayPal, Wise et Stripe,
			// Comptable et plus (la revue et l'acceptation le sont, 38-11c2). Story 120-5a (#1888) :
			// chacune seulement si la société a un compte de ce prestataire non archivé, clos compris.
			comptableOnly: [
				{ i18nKey: 'nav-paypal', fallback: 'PayPal', href: '/reconciliation/paypal', provider: 'paypal' },
				{ i18nKey: 'nav-wise', fallback: 'Wise', href: '/reconciliation/wise', provider: 'wise' },
				{ i18nKey: 'nav-stripe', fallback: 'Stripe', href: '/reconciliation/stripe', provider: 'stripe' },
			],
		},
		// Story 80-6, lot A (refs #223) — tout ce qui touche aux loyers et aux baux, pour tout rôle
		// (la Consultation lit les baux). Ordre décidé par le Project Lead le 2026-12-26 (D9) :
		// Baux, Loyers du mois, Immeubles. Chaque entrée arrive avec la story qui livre son écran
		// (D3) : aucune n'est posée d'avance. Le réglage de la société le montre (lot B, AC-15).
		{
			key: 'loyers',
			i18nKey: 'nav-loyers-baux',
			fallback: 'Loyers et baux',
			requires: 'leases',
			items: [
				{ i18nKey: 'nav-leases', fallback: 'Baux', href: '/leases' },
				{ i18nKey: 'nav-leases-month', fallback: 'Loyers du mois', href: '/leases/invoices' },
				{ i18nKey: 'nav-buildings', fallback: 'Immeubles', href: '/leases/buildings' },
			],
		},
		{
			key: 'administration',
			i18nKey: 'nav-administration',
			fallback: 'Administration',
			items: [
				{ i18nKey: 'nav-accounts', fallback: 'Plan comptable', href: '/accounts' },
				{ i18nKey: 'nav-fiscal-years', fallback: 'Exercices comptables', href: '/settings/fiscal-years' },
				{ i18nKey: 'nav-bank-accounts', fallback: 'Comptes bancaires', href: '/bank-accounts' },
				{ i18nKey: 'nav-bank-profiles', fallback: 'Profils bancaires', href: '/bank-import/profiles' },
				{ i18nKey: 'nav-reconciliation-rules', fallback: "Règles d'affectation", href: '/reconciliation/rules' },
				{ i18nKey: 'nav-projects', fallback: 'Comptes analytiques', href: '/settings/projects' },
				{ i18nKey: 'nav-settings', fallback: 'Paramètres', href: '/settings' },
			],
			// Story 14-4 — écran « Soldes de départ » (bilan d'ouverture),
			// réservé Comptable+ (Consultation ne voit pas l'entrée, AC-E).
			comptableOnly: [
				{
					i18nKey: 'nav-opening-balances',
					fallback: 'Soldes de départ',
					href: '/settings/opening-balances',
				},
				// Story 25-1c-b1 (#378) — consulter le journal d'audit : Comptable et
				// Admin (la route refuse Consultation et les clés API).
				{ i18nKey: 'nav-audit-log', fallback: "Journal d'audit", href: '/audit-log' },
				// Story 96-7 (#1982) — l'export de souveraineté contient tout le journal
				// d'audit : Comptable et Admin seulement (la route refuse Consultation et
				// toute clé API ; le 403 fait foi, le menu ne protège rien).
				{ i18nKey: 'nav-export-global', fallback: 'Export global', href: '/export' },
			],
			// (Idem pour les deux items admin-only : traduits par la story 23-3b.)
			adminOnly: [
				{ i18nKey: 'nav-users', fallback: 'Utilisateurs', href: '/users' },
				{ i18nKey: 'nav-invoicing', fallback: 'Facturation', href: '/settings/invoicing' },
				// Story 20-2 (Epic 20) — section Admin « Modèles d'e-mail ».
				{
					i18nKey: 'nav-email-templates',
					fallback: "Modèles d'e-mail",
					href: '/settings/email-templates',
				},
				// Story 17-3b — sauvegarde complète de l'installation (.keshbackup).
				// i18nKey (rendu via getItemLabel, AC10/AC27). Distinct de
				// l'« Export global » per-company (/export, Story 9-2b).
				{
					i18nKey: 'nav-admin-backup',
					fallback: 'Sauvegarde complète',
					href: '/admin/backup',
				},
				// Story 17-3d — import/restauration complète de l'installation.
				{
					i18nKey: 'nav-admin-restore',
					fallback: 'Restaurer / Importer',
					href: '/admin/restore',
				},
				// Story 32-7 (refs #723) — l'écran du serveur MCP : activation, filtre
				// d'adresse et clés ; tenu avec les deux écrans suivants (envois, prompts).
				{
					i18nKey: 'nav-admin-mcp',
					fallback: 'Serveur MCP',
					href: '/admin/mcp',
				},
				// Story 32-8c (refs #723) — les envois du serveur MCP à valider.
				{
					i18nKey: 'nav-admin-mcp-sends',
					fallback: 'Envois du serveur MCP',
					href: '/admin/mcp/sends',
				},
				// Story 32-10b (refs #723) — les prompts du serveur MCP, leur historique
				// et l'approbation des propositions d'un agent.
				{
					i18nKey: 'nav-admin-mcp-prompts',
					fallback: 'Prompts du serveur MCP',
					href: '/admin/mcp/prompts',
				},
			],
		},
	];

	/**
	 * Les groupes montrés. Le filtre ne sert qu'au rendu : la recherche du groupe d'un chemin et le choix
	 * mémorisé gardent les quatre, si bien que sur `/leases`, menu caché, aucun autre groupe ne s'ouvre
	 * (AC-16).
	 */
	const shownGroups = $derived(navGroups.filter((g) => g.requires !== 'leases' || companyIdentity.managesLeases));

	function getItemLabel(item: NavItem): string {
		// #2205 — qui ne peut que lire les relevés ne se voit pas proposer d'en importer.
		if (item.href === '/bank-import' && !isComptablePlus) {
			return i18nMsg('nav-bank-statements', 'Relevés bancaires');
		}
		if ('i18nKey' in item) {
			return i18nMsg(item.i18nKey, item.fallback);
		}
		return item.label;
	}

	/** Symétrique de `getItemLabel` pour le libellé d'un groupe (story 23-3b, site 6). */
	function getGroupLabel(group: { i18nKey: string; fallback: string }): string {
		return i18nMsg(group.i18nKey, group.fallback);
	}

	// Story 66-2 (#852, #959) — menu en accordéon : un seul groupe déplié à la fois. La logique
	// (choix de l'ouvert, stockage, ancien format) est pure et vit dans `sidebar-accordion.ts`.
	/** Les entrées qu'un groupe offre au rôle : le rendu et la page courante lisent la même liste. */
	function entreesVisibles(group: NavGroup): NavItem[] {
		return [
			...group.items.filter((item) => !item.comptable || isComptablePlus),
			...(isComptablePlus
				? (group.comptableOnly ?? []).filter((item) => !item.provider || providerMenu.shows(item.provider))
				: []),
			...(isAdmin ? (group.adminOnly ?? []) : []),
		];
	}

	// `pathname` seul, dérivé : SvelteKit pose un nouvel objet `URL` à chaque navigation, même
	// quand seule la query change ; un `$derived` primitif inchangé ne propage pas, donc un
	// changement de query (`/reports?…`) ne remet pas le geste à zéro.
	const pathname = $derived(page.url.pathname);

	/** L'entrée de la page courante, ou de la page dont elle est la fille (#1881). */
	const courante = $derived(
		entreeCourante(
			navGroups.flatMap((g) => entreesVisibles(g).map((item) => item.href)),
			pathname,
		),
	);
	// Le groupe de cette entrée se déplie d'office, sans être persisté : sinon l'utilisateur ne
	// pourrait plus cacher le groupe de sa page fréquente (#424).
	const landing = $derived(
		navGroups.find((g) => entreesVisibles(g).some((item) => item.href === courante))?.key ?? null,
	);

	/** Miroir du stockage : modifié par un clic seulement (avec l'écriture). */
	let choice = $state<string | null>(readOpenChoice(navGroups.map((g) => g.key)));
	/** Geste fait sur le chemin courant ; oublié à chaque changement de chemin. */
	let touched = $state<SidebarTouch | null>(null);

	$effect(() => {
		void pathname;
		touched = null;
	});

	/** Le groupe ouvert : dérivé, jamais assigné (aria-expanded et hidden en découlent). */
	const openGroup = $derived(
		resolveOpenGroup({
			touched,
			pathname,
			landing,
			choice,
		}),
	);

	/** Clic sur l'en-tête d'un groupe : seul écrivain du stockage. Ouvre ce groupe (et referme l'autre) ou, s'il est ouvert, referme tout. */
	function toggleGroup(key: string): void {
		const next = openGroup === key ? null : key;
		touched = { path: pathname, group: next };
		choice = next;
		writeOpenChoice(next);
	}

	/**
	 * Calcule le slug `data-testid` d'un lien sidebar à partir de son href.
	 *
	 * `/users`              → `nav-link-users`
	 * `/invoices/due-dates` → `nav-link-invoices-due-dates`
	 * `/settings/invoicing` → `nav-link-settings-invoicing`
	 * `/`                   → `nav-link-home`
	 *
	 * Note (Story 7-5 KF-008) : on lowercase explicitement pour éviter qu'un futur
	 * href avec casse mixte (`/Users`) génère un testid distinct du même elt sémantique.
	 * Les hrefs actuels de `navGroups` et `adminNavItems` produisent des slugs
	 * uniques entre eux ; toute future addition doit préserver cette unicité.
	 */
	function navTestid(href: string): string {
		const slug = href.replace(/^\//, '').replace(/\//g, '-').toLowerCase();
		return `nav-link-${slug || 'home'}`;
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="flex min-h-screen min-w-[1280px] flex-col">
	<!-- Header fixe -->
	<header
		class="sticky top-0 z-30 flex h-14 items-center border-b border-border bg-surface px-4"
		style="gap: var(--kesh-gap);"
	>
		<!-- Logo et nom de la comptabilité ouverte (#1582) -->
		<AppBrand name={companyIdentity.name} />

		<div class="ml-auto flex items-center" style="gap: var(--kesh-gap);">
			<!-- Menu profil -->
			<DropdownMenu.Root>
				<DropdownMenu.Trigger>
					{#snippet child({ props })}
						<Button variant="ghost" class="flex items-center gap-2" data-testid="user-menu-trigger" {...props}>
							<User class="h-4 w-4" aria-hidden="true" />
							<span class="text-sm">
								{authState.currentUser ? userRoleLabel(authState.currentUser.role) : i18nMsg('layout-user-fallback', 'Utilisateur')}
							</span>
							<ChevronDown class="h-3 w-3" aria-hidden="true" />
						</Button>
					{/snippet}
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end">
					<!-- Sélecteur de langue (non fonctionnel — Story 2.1) -->
					<DropdownMenu.Label>{i18nMsg('layout-language-label', 'Langue')}</DropdownMenu.Label>
					<DropdownMenu.Item disabled>FR - Fran&ccedil;ais</DropdownMenu.Item>
					<DropdownMenu.Item disabled>DE - Deutsch</DropdownMenu.Item>
					<DropdownMenu.Item disabled>IT - Italiano</DropdownMenu.Item>
					<DropdownMenu.Item disabled>EN - English</DropdownMenu.Item>
					<DropdownMenu.Separator />

					<!-- Bascule mode : réglage de l'installation, réservé à l'Administrateur
					     (PUT /profile/mode en admin_routes) ; les autres rôles suivent le mode du serveur. -->
					{#if isAdmin}
						<DropdownMenu.Item onclick={toggleMode} data-testid="user-menu-mode">
							{i18nMsg('layout-mode-label', 'Mode : { $mode }', {
								mode:
									modeState.value === 'guided'
										? i18nMsg('mode-guided-label', 'Guidé')
										: i18nMsg('mode-expert-label', 'Expert'),
							})}
						</DropdownMenu.Item>
						<DropdownMenu.Separator />
					{/if}

					<!-- Déconnexion -->
					<DropdownMenu.Item
						data-testid="user-menu-logout"
						onclick={() => authState.logoutAndLeave()}
					>
						<LogOut class="mr-2 h-4 w-4" aria-hidden="true" />
						{i18nMsg('layout-logout', 'Se déconnecter')}
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
	</header>

	<!-- Bannières contextuelles (mutuellement exclusives) -->
	{#if onboardingState.isDemo}
		<DemoBanner />
	{:else if showIncompleteBanner(onboardingState)}
		<!-- Story 36-17 (#1187, D5) : étapes 6 ET 7 (finalisation non faite). -->
		<IncompleteBanner canFinish={isAdmin} />
	{/if}
	<!-- Story 31-1c — indépendant des précédentes ; s'affiche seul pour un Admin. -->
	<BackupScheduleBanner />
	<!-- Story 106-1 (#2049) — numéros de client à corriger (Administrateur seulement). -->
	<ClientNumberIssuesBanner />
	<!-- Story 37-2 (AC-6) — corrections de l'AFC à acquitter (Administrateur, Comptable, multi-devises). -->
	<ExchangeRateNoticesBanner />

	<!-- Corps : sidebar + contenu -->
	<div class="flex flex-1">
		<!-- Sidebar fixe gauche.
		     v0172-correctifs (#851, C-v0172b-8) — la barre avait une hauteur fixe sans
		     défilement : avec ses 33 entrées (Administrateur, mode guidé), le bas du
		     menu sortait de la barre et, sur une page courte comme « Serveur MCP »,
		     n'était plus atteignable. Le fond et le filet passent à un conteneur
		     étiré par le flex et minoré à la hauteur d'avant (l'aspect est gardé, le
		     pied de page reste sous le pli) ; la `<nav>`, collée sous l'en-tête, est
		     bornée par une hauteur MAXIMALE et défile (`overflow-y-auto`). -->
		<aside class="w-56 shrink-0 min-h-[calc(100vh-3.5rem)] border-r border-border bg-surface-alt">
		<nav
			aria-label={i18nMsg('layout-nav-label', 'Navigation principale')}
			class="sticky top-14 flex max-h-[calc(100vh-3.5rem)] flex-col overflow-y-auto"
			style="padding: var(--kesh-padding); overscroll-behavior: auto;"
		>
			{#each shownGroups as group, i (group.key)}
				{#if i > 0}
					<Separator class="my-2" />
				{/if}
				<div data-testid={`nav-group-${group.key}`}>
					<button
						type="button"
						data-testid={`nav-group-${group.key}-toggle`}
						aria-expanded={openGroup === group.key}
						aria-controls={`nav-group-${group.key}-list`}
						onclick={() => toggleGroup(group.key)}
						class="kesh-sidebar-group-toggle flex w-full cursor-pointer items-center justify-between rounded-md px-1 py-1 text-left text-xs font-medium uppercase tracking-wider text-text-muted hover:text-text"
					>
						<span>{getGroupLabel(group)}</span>
						<ChevronDown class="kesh-sidebar-chevron h-4 w-4 shrink-0 transition-transform" aria-hidden="true" />
					</button>
					<div id={`nav-group-${group.key}-list`} hidden={openGroup !== group.key}>
					<ul class="flex flex-col mt-1" style="gap: 2px;">
						{#each entreesVisibles(group) as item (item.href)}
							<li>
								<a
									href={item.href}
									data-testid={navTestid(item.href)}
									aria-current={item.href !== courante ? undefined : item.href === pathname ? 'page' : 'true'}
									class="flex items-center rounded-md px-3 text-sm text-text hover:bg-primary-light/10 hover:text-primary transition-colors aria-[current]:bg-primary-light/10 aria-[current]:font-semibold aria-[current]:text-primary"
									style="min-height: var(--kesh-target-min-height);"
								>
									{getItemLabel(item)}
								</a>
							</li>
						{/each}
					</ul>
					</div>
				</div>
			{/each}
		</nav>
		</aside>

		<!-- Zone contenu fluide -->
		<main class="flex-1 overflow-auto" style="padding: var(--kesh-padding);">
			<!-- Clé changée par *Quitter sans enregistrer* vers la même route : la page repart à neuf. -->
			{#key unsavedChanges.remounts}
				{@render children()}
			{/key}
		</main>
		<UnsavedChangesDialog />
	</div>

	<!-- Footer discret -->
	<footer class="border-t border-border px-4 py-2 text-center text-xs text-text-muted">
		{i18nMsg(
			'layout-footer-disclaimer',
			'Kesh v{ $version } — Logiciel libre (EUPL 1.2). Les données ne remplacent pas un fiduciaire.',
			{ version: appVersion.value }
		)}
		{#if modeState.value === 'expert' && isComptablePlus}
			<span class="ml-4">{i18nMsg('shortcut-new-entry', 'Ctrl+N : Nouvelle écriture')}</span>
		{/if}
	</footer>
</div>

<style>
	/* Story 66-2 — chevron du bouton d'en-tête, tourné quand le groupe est ouvert. */
	.kesh-sidebar-group-toggle[aria-expanded='true'] > :global(.kesh-sidebar-chevron) {
		transform: rotate(180deg);
	}
	/* Anneau de focus clavier : la règle globale `:focus-visible` d'`app.css` s'applique. */
</style>
