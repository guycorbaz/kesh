<script lang="ts">
	/**
	 * Les loyers du mois (Story 80-5c) : l'aperçu d'un mois, puis trois gestes — préparer les
	 * brouillons, les valider ensemble, télécharger leur PDF.
	 *
	 * - **L'aperçu est l'état du mois** : une seule lecture, qui n'écrit rien. Le mois et la page vivent
	 *   dans l'adresse (`?month=AAAA-MM`, `?offset=`) ; l'écran a toutes les lignes et les découpe.
	 * - **Une facture n'appartient qu'au mois où sa période commence** : tout passe par `lignesDuMois`.
	 * - **Rien ne s'écrit avant un clic**. Le sommaire du PDF fige des factures : il ne se lit jamais
	 *   d'office.
	 * - **Aucun rejeu** : après une issue inconnue, l'écran relit l'état et le dit.
	 */
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { tick, type Snippet } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge, type StatusTone } from '$lib/components/ui/status-badge';
	import { STATUS_TONE_CLASSES } from '$lib/components/ui/status-badge/tones';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Table from '$lib/components/ui/table';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS, LINK_UNDERLINE_CLASS } from '$lib/shared/navigation/link-class';
	import MessageLinks from '$lib/shared/navigation/MessageLinks.svelte';
	import { formatAmountOr, formatSwissAmount } from '$lib/shared/utils/amount-format';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { triggerDownload } from '$lib/shared/utils/download';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { linkMarker } from '$lib/shared/utils/message-links';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		getLeaseMonth,
		getLeaseMonthPdf,
		getLeaseMonthPdfContents,
		prepareLeaseInvoices,
		validateLeaseInvoices
	} from '$lib/features/leases/leases.api';
	import type { LeaseMonthResponse, LeasePdfAbsent, LeasePdfContents, MonthLease } from '$lib/features/leases/leases.types';
	import {
		LEASE_PAGE_SIZE,
		lastPageOffset,
		leaseListStateFromUrl,
		vatCodeIssueText
	} from '$lib/features/leases/lease-helpers';
	import {
		adresseDuMois,
		brouillonsAEnvoyer,
		brouillonsDeCote,
		etapeDuMois,
		lignesDuMois,
		moisCourant,
		moisDeLAdresse,
		moisDecale,
		moisEnLettres,
		moisSuivantAdmis,
		pdfConnu,
		totauxDuMois,
		type EtatDeLigne,
		type LigneBrouillon,
		type LigneDuMois
	} from '$lib/features/leases/lease-month';
	import {
		adresseDuContact,
		compteRenduDePreparation,
		compteRenduDeValidation,
		nomDuBail,
		referenceDeFacture,
		type CompteRendu
	} from '$lib/features/leases/lease-month-report';
	import LeaseReportSection from '$lib/features/leases/LeaseReportSection.svelte';

	const role = $derived(authState.currentUser?.role);
	const canWrite = $derived(role === 'Admin' || role === 'Comptable');
	/** Les paramètres TVA ne s'ouvrent qu'à l'Administrateur : pas de lien pour un autre rôle. */
	const isAdmin = $derived(role === 'Admin');

	// -----------------------------------------------------------------------------------------
	// L'état du mois
	// -----------------------------------------------------------------------------------------

	const mois = $derived(moisDeLAdresse(page.url.searchParams));
	const moisLu = $derived(moisEnLettres(mois, i18nLocale()));

	let etat = $state.raw<LeaseMonthResponse | null>(null);
	let loading = $state(true);
	let loadError = $state<unknown>(null);
	let loadSeq = 0;

	/** Lit l'état d'un mois ; `null` en échec, ou si une lecture plus récente l'a remplacée. */
	async function lire(m: string): Promise<LeaseMonthResponse | null> {
		const seq = ++loadSeq;
		loading = true;
		loadError = null;
		try {
			const lu = await getLeaseMonth(m);
			if (seq !== loadSeq) return null;
			etat = lu;
			return lu;
		} catch (err) {
			if (seq === loadSeq) {
				loadError = err;
				etat = null;
			}
			return null;
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	/** Changer de mois retire ce que disait le précédent : compte rendu, avis, sommaire du PDF. */
	$effect(() => {
		const m = mois;
		etat = null;
		confirmation = null;
		oublier();
		void lire(m);
	});

	const lignes = $derived(etat ? lignesDuMois(etat.leases, mois) : []);
	const totaux = $derived(totauxDuMois(lignes));
	const aEnvoyer = $derived(brouillonsAEnvoyer(lignes));
	const deCote = $derived(brouillonsDeCote(lignes));
	const etape = $derived(canWrite ? etapeDuMois(lignes) : 'pdf');
	const connu = $derived(pdfConnu(lignes));

	/** La page vient de l'adresse ; au-delà de la dernière, la dernière. */
	const offset = $derived(
		Math.min(leaseListStateFromUrl(page.url.searchParams).offset, lastPageOffset(lignes.length, LEASE_PAGE_SIZE))
	);
	const lignesDeLaPage = $derived(lignes.slice(offset, offset + LEASE_PAGE_SIZE));

	function aller(m: string, o = 0) {
		void goto(adresseDuMois(m, o), { replaceState: true, keepFocus: true, noScroll: true });
	}

	// -----------------------------------------------------------------------------------------
	// Les trois gestes
	// -----------------------------------------------------------------------------------------

	/** Le geste en cours : il éteint les trois boutons et le choix du mois. */
	let geste = $state<'prepare' | 'validate' | 'pdf' | null>(null);
	const occupe = $derived(geste !== null || loading);

	let compteRendu = $state.raw<CompteRendu | null>(null);
	let issueInconnue = $state(false);
	let erreurDuGeste = $state('');
	/** Ce que *Valider* enverra, figé à l'ouverture de la fenêtre : on envoie ce qui a été confirmé. */
	let confirmation = $state.raw<{ envoyees: LigneBrouillon[]; deCote: LigneBrouillon[] } | null>(null);

	let sommaire = $state.raw<LeasePdfContents | null>(null);
	/** Le fichier est arrivé : l'avis d'incomplet parle d'un fichier que l'on tient. */
	let fichierRecu = $state(false);
	let erreurDuPdf = $state('');
	/** La case « Recto verso » (Story 80-7) : décochée à chaque ouverture, gardée d'un mois à l'autre. */
	let rectoVerso = $state(false);

	function oublierLePdf() {
		sommaire = null;
		fichierRecu = false;
		erreurDuPdf = '';
	}
	function oublier() {
		compteRendu = null;
		issueInconnue = false;
		erreurDuGeste = '';
		oublierLePdf();
	}

	/**
	 * Le bouton pressé s'est éteint, ou a disparu avec sa fenêtre : le focus perdu va au titre du compte
	 * rendu. Posé ailleurs entre-temps, il y reste. La page ne défile que si ce titre n'est pas visible.
	 */
	async function focusAuCompteRendu() {
		await tick();
		const actif = document.activeElement;
		const perdu =
			actif === null || actif === document.body || (actif instanceof HTMLButtonElement && actif.disabled);
		if (perdu) document.getElementById('month-report-title')?.focus();
	}

	/**
	 * Envoie un geste qui écrit, relit l'état du mois, puis dit ce qui s'est passé. Si l'on a quitté le
	 * mois entre-temps, la réponse ne s'affiche pas sous un autre.
	 */
	async function envoyer<T>(
		quoi: 'prepare' | 'validate',
		appel: () => Promise<T>,
		rendu: (res: T, baux: readonly MonthLease[]) => CompteRendu
	) {
		const m = mois;
		const avant = etat?.leases ?? [];
		geste = quoi;
		oublier();
		try {
			let res: T | undefined;
			let echec: unknown = null;
			try {
				res = await appel();
			} catch (err) {
				echec = err;
			}
			if (m !== mois) return;
			const relu = await lire(m);
			if (m !== mois) return;
			if (res !== undefined) {
				compteRendu = rendu(res, relu?.leases ?? avant);
				// Avant de rallumer les boutons : éteint, celui du geste compte encore comme un focus perdu.
				await focusAuCompteRendu();
			} else if (isSettlementOutcomeUnknown(echec)) issueInconnue = true;
			else erreurDuGeste = errorMessageOf(echec);
		} finally {
			geste = null;
		}
	}

	const contexte = (baux: readonly MonthLease[]) => ({ baux, locale: i18nLocale(), peutReglerLaTva: isAdmin });

	function preparer() {
		if (occupe) return;
		const m = mois;
		void envoyer('prepare', () => prepareLeaseInvoices(m), (res, baux) => compteRenduDePreparation(res, contexte(baux)));
	}

	function demanderValidation() {
		if (occupe) return;
		confirmation = { envoyees: aEnvoyer, deCote };
	}

	function valider() {
		if (occupe || !confirmation) return;
		const c = confirmation;
		confirmation = null;
		void envoyer(
			'validate',
			() =>
				validateLeaseInvoices(
					c.envoyees.map((l) => ({ invoiceId: l.etat.facture.id, version: l.etat.facture.version }))
				),
			(res, baux) => compteRenduDeValidation(res, c.envoyees, c.deCote, contexte(baux))
		);
	}

	/** Le sommaire **d'abord** : lui seul nomme les absentes. Puis le fichier, s'il a de quoi se faire. */
	async function telecharger() {
		if (occupe) return;
		const m = mois;
		geste = 'pdf';
		oublierLePdf();
		try {
			const lu = await getLeaseMonthPdfContents(m);
			if (m !== mois) return;
			sommaire = lu;
			if (lu.printable.length === 0) return;
			const { blob, filename } = await getLeaseMonthPdf(m, rectoVerso);
			if (m !== mois) return;
			triggerDownload(blob, filename ?? `loyers-${m}${lu.complete ? '' : '-incomplet'}.pdf`);
			fichierRecu = true;
		} catch (err) {
			if (m === mois) erreurDuPdf = errorMessageOf(err);
		} finally {
			geste = null;
		}
	}

	// -----------------------------------------------------------------------------------------
	// Textes
	// -----------------------------------------------------------------------------------------

	type EtatNomme = 'due' | 'draft' | 'validated' | 'cancelled';
	/** Les états que compte le total du mois, dans l'ordre des gestes. */
	const ETATS_COMPTES = ['due', 'draft', 'validated'] as const;
	const TONS: Record<EtatNomme, StatusTone> = {
		due: 'neutral',
		draft: 'neutral',
		validated: 'info',
		cancelled: 'danger'
	};

	function motDeLEtat(e: EtatNomme): string {
		switch (e) {
			case 'due':
				return i18nMsg('leases-month-state-due', 'À préparer');
			case 'draft':
				return i18nMsg('leases-month-state-draft', 'Brouillon');
			case 'validated':
				return i18nMsg('leases-month-state-validated', 'Validée');
			case 'cancelled':
				return i18nMsg('leases-month-state-cancelled', 'Annulée');
		}
	}

	/** L'état à écrire en pastille ; une facture d'un autre mois porte le sien. */
	function etatNomme(e: EtatDeLigne): EtatNomme | null {
		if (e.genre === 'other-month') return e.facture.status;
		return e.genre === 'missed' || e.genre === 'none' ? null : e.genre;
	}

	const factureDe = (e: EtatDeLigne) => ('facture' in e ? e.facture : null);

	function periode(l: LigneDuMois): string {
		const p = factureDe(l.etat) ?? l.bail;
		return p.periodStart && p.periodEnd ? `${formatSwissDate(p.periodStart)} – ${formatSwissDate(p.periodEnd)}` : '—';
	}

	/** « Loyer peut-être déjà facturé : F-2027-0009, Brouillon », un lien par facture. */
	function remarqueAutre(bail: MonthLease) {
		const links = bail.otherInvoices.map((o, i) => ({
			marker: linkMarker(i),
			href: `/invoices/${o.id}`,
			label: referenceDeFacture(o),
			testid: `lease-month-other-invoice-${bail.leaseId}-${o.id}`
		}));
		return {
			links,
			text: i18nMsg('leases-month-badge-other-invoice', 'Loyer peut-être déjà facturé : { $reference }', {
				reference: links.map((l) => l.marker).join(', ')
			})
		};
	}

	const [MARQUE_LOCATAIRE, MARQUE_FACTURE] = [linkMarker(0), linkMarker(1)];

	interface Absente {
		cle: number;
		text: string;
		links: { marker: string; href: string; label: string; testid?: string }[];
	}

	/** Une absente connue de l'état : le locataire mène au contact à corriger, la facture à sa fiche. */
	function absenteConnue(a: { bail: MonthLease; facture: { id: number; invoiceNumber: string | null } }, cause: 'standing' | 'address'): Absente {
		const unit = a.bail.unitLabel;
		const facture = {
			marker: MARQUE_FACTURE,
			href: `/invoices/${a.facture.id}`,
			label: referenceDeFacture(a.facture),
			testid: `month-pdf-absent-invoice-${a.facture.id}`
		};
		if (cause === 'standing') {
			return {
				cle: a.facture.id,
				text: i18nMsg('leases-month-pdf-absent-standing', '{ $tenant }, { $unit } : paie par ordre permanent.', {
					tenant: a.bail.contact.name,
					unit
				}),
				links: [facture]
			};
		}
		return {
			cle: a.facture.id,
			text: i18nMsg(
				'leases-month-pdf-absent-address',
				'{ $tenant }, { $unit } : adresse incomplète. Complétez le contact.',
				{ tenant: MARQUE_LOCATAIRE, unit }
			),
			links: [lienDuContact(a.bail, a.facture.id), facture]
		};
	}

	const lienDuContact = (bail: MonthLease, invoiceId: number) => ({
		marker: MARQUE_LOCATAIRE,
		href: adresseDuContact(bail.contact.name),
		label: bail.contact.name,
		testid: `month-pdf-absent-contact-${invoiceId}`
	});

	/** Une absente du sommaire, avec sa cause ; le locataire et l'objet se lisent dans l'état du mois. */
	function absenteDuSommaire(a: LeasePdfAbsent): Absente {
		const bail = etat?.leases.find((b) => b.leaseId === a.leaseId);
		const facture = { id: a.invoiceId, invoiceNumber: a.invoiceNumber };
		if (a.reason === 'standingOrder' && bail) return absenteConnue({ bail, facture }, 'standing');
		const versLeContact = bail?.tenantAddressIncomplete === true;
		return {
			cle: a.invoiceId,
			text: i18nMsg('leases-month-pdf-absent-cause', 'Facture { $number }, { $tenant } : { $cause }', {
				number: MARQUE_FACTURE,
				tenant: versLeContact
					? MARQUE_LOCATAIRE
					: bail
						? bail.contact.name
						: i18nMsg('leases-report-lease-number', 'Bail n° { $id }', { id: String(a.leaseId) }),
				cause:
					a.message ??
					(a.reason === 'standingOrder'
						? i18nMsg('leases-standing-badge', 'Ordre permanent')
						: (a.errorCode ?? '—'))
			}),
			links: [
				...(versLeContact && bail ? [lienDuContact(bail, a.invoiceId)] : []),
				{
					marker: MARQUE_FACTURE,
					href: `/invoices/${a.invoiceId}`,
					label: a.invoiceNumber,
					testid: `month-pdf-absent-invoice-${a.invoiceId}`
				}
			]
		};
	}

	/**
	 * Ce que l'état dit encore du PDF une fois le sommaire lu. Celui-ci est plus récent : une facture qu'il
	 * nomme, imprimée ou absente, a pu être validée ailleurs depuis ; elle ne se redit pas.
	 */
	const reste = $derived.by(() => {
		if (sommaire === null) return connu;
		const vues = new Set([...sommaire.printable, ...sommaire.absent].map((f) => f.invoiceId));
		return pdfConnu(lignes.filter((l) => !vues.has(factureDe(l.etat)?.id ?? 0)));
	});
	/** Les absentes du PDF. Le sommaire, une fois lu, remplace ce que l'état disait des **validées**. */
	const absentes = $derived.by<Absente[]>(() => {
		const deLEtat = reste.absentes
			.filter((a) => sommaire === null || a.facture.status === 'draft')
			.map((a) => absenteConnue({ bail: a.ligne.bail, facture: a.facture }, a.cause));
		return [...deLEtat, ...(sommaire?.absent ?? []).map(absenteDuSommaire)];
	});
	const totalDuPdf = $derived(
		sommaire === null
			? 0
			: sommaire.printable.length + sommaire.absent.filter((a) => a.reason === 'notPrintable').length
	);

	const pasCeMois = $derived(isApiError(loadError) && loadError.code === 'LEASE_MONTH_NOT_ALLOWED');

	const countLabel = $derived(
		lignes.length > 1
			? i18nMsg('leases-count-other', '{ $count } baux', { count: lignes.length })
			: i18nMsg('leases-count-one', '{ $count } bail', { count: lignes.length })
	);
	const prepareLabel = $derived(
		totaux.due.nombre > 1
			? i18nMsg('leases-month-prepare-other', 'Préparer { $count } factures', { count: totaux.due.nombre })
			: i18nMsg('leases-month-prepare-one', 'Préparer { $count } facture', { count: totaux.due.nombre })
	);
	/** Le bouton ne compte que ce qui part. */
	const validateLabel = $derived(
		aEnvoyer.length === 0
			? i18nMsg('leases-month-validate-none', 'Aucun brouillon à valider ensemble')
			: aEnvoyer.length > 1
				? i18nMsg('leases-month-validate-other', 'Valider { $count } brouillons', { count: aEnvoyer.length })
				: i18nMsg('leases-month-validate-one', 'Valider { $count } brouillon', { count: aEnvoyer.length })
	);
	/** Pourquoi le PDF est éteint : rien n'est validé, ou tout ce qui l'est manquerait au fichier. */
	const pdfEteint = $derived(
		totaux.validated.nombre > 0
			? i18nMsg(
					'leases-month-pdf-none-printable',
					'Aucune facture validée ne peut s’imprimer : voyez la cause de chacune sous les boutons.'
				)
			: i18nMsg('leases-month-pdf-none', 'Aucune facture validée à imprimer pour ce mois.')
	);
	/** La case se voit avec le bouton allumé, ou pendant l'assemblage. */
	const caseVisible = $derived(connu.possible || geste === 'pdf');
	/** L'aide de l'étape. À celle du PDF, elle ne se voit que bouton éteint : elle dit pourquoi. */
	const aide = $derived(
		etape === 'prepare'
			? i18nMsg(
					'leases-month-prepare-help',
					'Kesh crée des brouillons. Rien n’entre dans les comptes avant la validation.'
				)
			: etape === 'validate'
				? i18nMsg('leases-month-validate-help', 'Contrôlez les brouillons, puis validez-les ensemble.')
				: pdfEteint
	);
	/** La phrase d'impression, reliée à la case : elle dit le fichier que la case prépare. */
	const impression = $derived(
		rectoVerso
			? i18nMsg(
					'leases-month-pdf-help-duplex',
					'Un seul fichier, à imprimer en recto verso : chaque facture commence sur une nouvelle feuille, et le dos de sa section de paiement reste blanc.'
				)
			: i18nMsg(
					'leases-month-pdf-duplex-hint',
					'Un seul fichier, à imprimer en recto. Pour imprimer des deux côtés, cochez « Recto verso ».'
				)
	);
	/** À l'étape du PDF, la case visible, la phrase d'impression tient lieu d'aide de l'étape. */
	const aideDImpression = $derived(etape === 'pdf' && caseVisible);
	const anneeTva = $derived(
		i18nMsg(
			'leases-month-vat-year',
			'L’année TVA de ce mois n’est pas réglée : réglez-la, puis préparez les factures.'
		)
	);
</script>

<svelte:head>
	<title>{i18nMsg('leases-month-title', 'Loyers du mois')} — Kesh</title>
</svelte:head>

<PageHeader
	title={i18nMsg('leases-month-title', 'Loyers du mois')}
	description={i18nMsg('leases-month-description', 'Préparez, validez et imprimez les factures de loyer d’un mois.')}
/>

<!-- Un bouton éteint ne reçoit ni survol ni focus : la bulle s'accroche au <span> qui l'enveloppe, que
     le clavier atteint (patron de `leases/buildings/[id]`). -->
{#snippet eteint(testid: string, label: string, raison: string, plein: boolean)}
	<Tooltip.Root>
		<Tooltip.Trigger>
			{#snippet child({ props })}
				<span {...props} data-testid="{testid}-disabled-wrapper">
					<Button variant={plein ? 'default' : 'outline'} disabled data-testid={testid}>{label}</Button>
				</span>
			{/snippet}
		</Tooltip.Trigger>
		<Tooltip.Content class="max-w-xs" collisionPadding={8}>{raison}</Tooltip.Content>
	</Tooltip.Root>
{/snippet}

{#snippet avis(testid: string, contenu: Snippet, role: 'alert' | undefined = undefined)}
	<div
		class="mb-4 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
		{role}
		data-testid={testid}
	>
		{@render contenu()}
	</div>
{/snippet}

<div class="mb-4 flex flex-wrap items-center gap-3">
	<Button variant="outline" disabled={geste !== null} onclick={() => aller(moisDecale(mois, -1))} data-testid="month-prev">
		{i18nMsg('leases-month-prev', 'Mois précédent')}
	</Button>
	<h2 class="min-w-40 text-center text-lg font-semibold" aria-live="polite" data-testid="month-label">{moisLu}</h2>
	{#if moisSuivantAdmis(mois)}
		<Button variant="outline" disabled={geste !== null} onclick={() => aller(moisDecale(mois, 1))} data-testid="month-next">
			{i18nMsg('leases-month-next', 'Mois suivant')}
		</Button>
	{:else}
		{@render eteint(
			'month-next',
			i18nMsg('leases-month-next', 'Mois suivant'),
			i18nMsg('leases-month-next-blocked', 'Les loyers se préparent un mois à l’avance au plus.'),
			false
		)}
	{/if}
</div>

<!-- Le résultat d'un geste : la zone reste montée, pour qu'un lecteur d'écran l'annonce. -->
<div role="status" data-testid="month-report">
	{#if compteRendu}
		{@const cr = compteRendu}
		<section class="mb-4 rounded-md border border-border px-4 py-3 text-sm" aria-labelledby="month-report-title">
			<h2 id="month-report-title" tabindex="-1" class="rounded text-base font-semibold outline-none focus-visible:ring-2 focus-visible:ring-ring/50">{i18nMsg('leases-report-title', 'Compte rendu')}</h2>
			<p class="mt-1" data-testid="month-report-success">
				{#if cr.genre === 'prepare'}
					{cr.reussites === 0
						? i18nMsg('leases-report-prepared-none', 'Aucun brouillon préparé.')
						: cr.reussites > 1
							? i18nMsg('leases-report-prepared-other', '{ $count } brouillons préparés.', { count: cr.reussites })
							: i18nMsg('leases-report-prepared-one', '{ $count } brouillon préparé.', { count: cr.reussites })}
				{:else}
					{cr.reussites === 0
						? i18nMsg('leases-report-validated-none', 'Aucune facture validée.')
						: cr.reussites > 1
							? i18nMsg('leases-report-validated-other', '{ $count } factures validées.', { count: cr.reussites })
							: i18nMsg('leases-report-validated-one', '{ $count } facture validée.', { count: cr.reussites })}
				{/if}
			</p>
			{#each cr.clientsCoches as tenant, i (i)}
				<p class="mt-1" data-testid="month-report-marked-client">
					{i18nMsg('leases-report-marked-client', '{ $tenant } n’était pas client : Kesh a coché sa case « Client ».', {
						tenant
					})}
				</p>
			{/each}
			<LeaseReportSection
				title={i18nMsg('leases-report-refused', 'Refusées')}
				lines={cr.refusees}
				error
				data-testid="month-report-refused"
			/>
			<LeaseReportSection
				title={i18nMsg('leases-report-aside', 'Laissés de côté')}
				lines={cr.deCote}
				data-testid="month-report-aside"
			/>
			<LeaseReportSection
				title={i18nMsg('leases-report-warnings', 'À contrôler')}
				lines={cr.aControler}
				data-testid="month-report-warnings"
			/>
			<LeaseReportSection
				title={i18nMsg('leases-report-already', 'Déjà facturés')}
				lines={cr.dejaFactures}
				data-testid="month-report-already"
			/>
			<LeaseReportSection
				title={i18nMsg('leases-report-not-due', 'Pas de facture ce mois')}
				lines={cr.pasDeFacture}
				data-testid="month-report-not-due"
			/>
		</section>
	{/if}
</div>

{#if erreurDuGeste}
	<div class="mb-4"><Notice tone="erreur" data-testid="month-action-error">{erreurDuGeste}</Notice></div>
{/if}
{#if issueInconnue}
	{#snippet inconnue()}
		{etat === null
			? i18nMsg(
					'leases-month-unknown-not-reread',
					'L’opération a pu aboutir en partie, et l’état du mois n’a pas pu être relu. Cliquez sur « Réessayer » ; vous pourrez ensuite relancer l’opération, aucune facture ne sera faite deux fois.'
				)
			: i18nMsg(
					'leases-month-unknown',
					'L’opération a pu aboutir en partie. Voici l’état actuel du mois ; vous pouvez la relancer, aucune facture ne sera faite deux fois.'
				)}
	{/snippet}
	{@render avis('month-unknown', inconnue, 'alert')}
{/if}

{#if loadError !== null}
	<Notice tone="erreur" data-testid="month-load-error">
		{pasCeMois
			? errorMessageOf(loadError)
			: i18nMsg('leases-month-load-error', 'Les loyers du mois n’ont pas pu être chargés.')}
		{#snippet action()}
			{#if pasCeMois}
				<a href={adresseDuMois(moisCourant())} class={LINK_CLASS} data-testid="month-current">
					{i18nMsg('leases-month-current', 'Aller au mois courant')}
				</a>
			{:else}
				<Button variant="outline" size="sm" onclick={() => void lire(mois)} data-testid="month-retry">
					{i18nMsg('leases-list-retry', 'Réessayer')}
				</Button>
			{/if}
		{/snippet}
	</Notice>
{:else if etat === null}
	<p class="text-sm text-text-muted" role="status" data-testid="month-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else}
	{#if etat.vatYearNotSet}
		{#snippet tva()}
			{anneeTva}
			{#if isAdmin}
				<a href="/settings/vat" class={LINK_CLASS} data-testid="month-vat-year-link">
					{i18nMsg('leases-month-vat-year-link', 'Ouvrir les paramètres TVA')}
				</a>
			{/if}
		{/snippet}
		{@render avis('month-vat-year', tva)}
	{/if}

	{#if lignes.length === 0}
		<EmptyState data-testid="month-empty">{i18nMsg('leases-month-empty', 'Aucun loyer pour ce mois.')}</EmptyState>
	{:else}
		<!-- Les trois gestes : un seul bouton plein, celui de l'étape (AC-6). -->
		<div class="mb-4 space-y-2" data-testid="month-actions" data-step={etape}>
			<div class="flex flex-wrap items-center gap-3">
				{#if canWrite && totaux.due.nombre > 0}
					{#if etat.vatYearNotSet && geste === null}
						{@render eteint('month-prepare', prepareLabel, anneeTva, etape === 'prepare')}
					{:else}
						<Button
							variant={etape === 'prepare' ? 'default' : 'outline'}
							disabled={occupe || etat.vatYearNotSet}
							onclick={preparer}
							data-testid="month-prepare"
						>
							{geste === 'prepare' ? i18nMsg('leases-month-preparing', 'Préparation…') : prepareLabel}
						</Button>
					{/if}
				{/if}
				{#if canWrite && (aEnvoyer.length > 0 || deCote.length > 0)}
					{#if aEnvoyer.length === 0 && geste === null}
						{@render eteint(
							'month-validate',
							validateLabel,
							i18nMsg(
								'leases-month-validate-only-aside',
								'Les loyers restants sont peut-être déjà facturés : contrôlez-les, puis validez ceux qui sont dus depuis leur facture.'
							),
							false
						)}
					{:else}
						<Button
							variant={etape === 'validate' ? 'default' : 'outline'}
							disabled={occupe || aEnvoyer.length === 0}
							onclick={demanderValidation}
							data-testid="month-validate"
						>
							{geste === 'validate' ? i18nMsg('leases-month-validating', 'Validation…') : validateLabel}
						</Button>
					{/if}
				{/if}
				{#if caseVisible}
					<Button
						variant={etape === 'pdf' ? 'default' : 'outline'}
						disabled={occupe}
						onclick={() => void telecharger()}
						data-testid="month-pdf"
					>
						{geste === 'pdf'
							? i18nMsg('leases-month-pdf-loading', 'Assemblage…')
							: i18nMsg('leases-month-pdf', 'Télécharger le PDF du mois')}
					</Button>
					<div class="flex items-center gap-2">
						<input
							id="month-pdf-duplex"
							type="checkbox"
							bind:checked={rectoVerso}
							disabled={occupe}
							aria-describedby="month-pdf-duplex-hint"
							data-testid="month-pdf-duplex"
						/>
						<label for="month-pdf-duplex" class="text-sm">
							{i18nMsg('leases-month-pdf-duplex', 'Recto verso')}
						</label>
					</div>
				{:else}
					{@render eteint(
						'month-pdf',
						i18nMsg('leases-month-pdf', 'Télécharger le PDF du mois'),
						pdfEteint,
						etape === 'pdf'
					)}
				{/if}
			</div>
			{#if !aideDImpression}
				<p class="text-sm text-text-muted" data-testid="month-step-help">{aide}</p>
			{/if}
			{#if caseVisible}
				<p
					id="month-pdf-duplex-hint"
					class="text-sm text-text-muted"
					data-testid={aideDImpression ? 'month-step-help' : undefined}
				>
					{impression}
				</p>
			{/if}
		</div>

		<!-- Ce que dit le PDF : ce qui manque avant le clic, puis ce que le sommaire en dit. -->
		{#if erreurDuPdf}
			<div class="mb-4"><Notice tone="erreur" data-testid="month-pdf-error">{erreurDuPdf}</Notice></div>
		{:else if sommaire !== null && sommaire.printable.length === 0}
			{#snippet rien()}
				{i18nMsg('leases-month-pdf-nothing', 'Aucun fichier : aucune facture de ce mois ne peut s’imprimer.')}
			{/snippet}
			{@render avis('month-pdf-nothing', rien, 'alert')}
		{:else if sommaire !== null && fichierRecu && !sommaire.complete}
			{#snippet incomplet()}
				{i18nMsg(
					'leases-month-pdf-incomplete',
					'Fichier incomplet. Factures imprimées : { $included } sur { $total }. Corrigez les absentes s’il le faut, puis téléchargez chacune depuis sa fiche.',
					{ included: sommaire?.printable.length ?? 0, total: totalDuPdf }
				)}
			{/snippet}
			{@render avis('month-pdf-incomplete', incomplet, 'alert')}
		{/if}
		{#if absentes.length > 0 || reste.brouillons > 0 || reste.deCote > 0}
			<div class="mb-4 space-y-1 text-sm" data-testid="month-pdf-missing">
				{#if absentes.length > 0}
					<p class="font-medium">{i18nMsg('leases-month-pdf-absent', 'Absentes du PDF :')}</p>
					<ul class="list-disc space-y-1 pl-5" data-testid="month-pdf-absent">
						{#each absentes as a (a.cle)}
							<li data-testid="month-pdf-absent-{a.cle}"><MessageLinks text={a.text} links={a.links} /></li>
						{/each}
					</ul>
				{/if}
				{#if reste.brouillons > 0}
					<p data-testid="month-pdf-drafts">
						{reste.brouillons > 1
							? i18nMsg('leases-month-pdf-drafts-other', '{ $count } brouillons n’y figurent pas : validez-les d’abord.', {
									count: reste.brouillons
								})
							: i18nMsg('leases-month-pdf-drafts-one', '{ $count } brouillon n’y figure pas : validez-le d’abord.', {
									count: reste.brouillons
								})}
					</p>
				{/if}
				{#if reste.deCote > 0}
					<p data-testid="month-pdf-aside">
						{reste.deCote > 1
							? i18nMsg(
									'leases-month-pdf-aside-other',
									'{ $count } brouillons laissés de côté n’y figurent pas : contrôlez d’abord les autres factures.',
									{ count: reste.deCote }
								)
							: i18nMsg(
									'leases-month-pdf-aside-one',
									'{ $count } brouillon laissé de côté n’y figure pas : contrôlez d’abord l’autre facture.',
									{ count: reste.deCote }
								)}
					</p>
				{/if}
			</div>
		{/if}

		<!-- Charte TA6 : pendant une relecture, l'ancien contenu reste, atténué, sous `aria-busy`. -->
		<div
			data-testid="month-results"
			aria-busy={loading ? 'true' : undefined}
			class={loading ? 'opacity-60 transition-opacity' : 'transition-opacity'}
		>
			<Table.Root data-testid="month-table">
				<Table.Header>
					<Table.Row>
						<Table.Head>{i18nMsg('leases-col-tenant', 'Locataire')}</Table.Head>
						<Table.Head>{i18nMsg('leases-col-building', 'Immeuble')}</Table.Head>
						<Table.Head>{i18nMsg('leases-col-object', 'Objet')}</Table.Head>
						<Table.Head>{i18nMsg('leases-month-col-period', 'Période')}</Table.Head>
						<Table.Head class="text-right">{i18nMsg('leases-month-col-net', 'Montant net')}</Table.Head>
						<Table.Head>{i18nMsg('leases-col-state', 'État')}</Table.Head>
						<Table.Head>{i18nMsg('leases-month-col-invoice', 'Facture')}</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each lignesDeLaPage as l (l.bail.leaseId)}
						{@const b = l.bail}
						{@const p = etatNomme(l.etat)}
						{@const facture = factureDe(l.etat)}
						<!-- Une ligne pour information est atténuée : elle ne compte dans rien (D9). -->
						<Table.Row data-testid="month-row-{b.leaseId}" class={l.duMois ? undefined : 'text-text-muted'}>
							<Table.Cell class="min-w-24 whitespace-normal [overflow-wrap:anywhere]">
								<a href="/leases/{b.leaseId}" class={LINK_CLASS} data-testid="month-lease-{b.leaseId}">{b.contact.name}</a>
							</Table.Cell>
							<Table.Cell class="min-w-24 whitespace-normal [overflow-wrap:anywhere]">{b.buildingName}</Table.Cell>
							<Table.Cell class="min-w-24 whitespace-normal [overflow-wrap:anywhere]">{b.unitLabel}</Table.Cell>
							<Table.Cell class="min-w-24 whitespace-normal xl:whitespace-nowrap">{periode(l)}</Table.Cell>
							<Table.Cell class="text-right" data-testid="month-net-{b.leaseId}">
								<Amount value={formatAmountOr(l.montant, l.montant ?? '') || '—'} />
							</Table.Cell>
							<Table.Cell class="whitespace-normal">
								<span class="inline-flex flex-wrap items-center gap-1.5">
									{#if p}
										<StatusBadge
											tone={TONS[p]}
											label={motDeLEtat(p)}
											data-testid="month-state-{b.leaseId}"
											data-state={l.etat.genre}
										/>
									{/if}
									{#if l.etat.genre === 'other-month'}
										<a href={adresseDuMois(l.etat.mois)} class={LINK_CLASS} data-testid="month-other-month-{b.leaseId}">
											{i18nMsg('leases-month-state-other-month', 'Dans les factures de { $month }', {
												month: moisEnLettres(l.etat.mois, i18nLocale())
											})}
										</a>
									{:else if l.etat.genre === 'missed'}
										<a href={adresseDuMois(l.etat.mois)} class={LINK_CLASS} data-testid="month-missed-{b.leaseId}">
											{i18nMsg('leases-month-state-missed', 'Non facturé depuis le { $date }', {
												date: formatSwissDate(l.etat.depuis)
											})}
										</a>
									{/if}
									{#if l.peutEtreFacture}
										<!-- Une pastille à liens : `StatusBadge` ne porte qu'un mot. -->
										<span
											class="rounded-md px-2 py-0.5 text-xs font-medium {STATUS_TONE_CLASSES.warning}"
											data-testid="month-other-invoice-{b.leaseId}"
										>
											<MessageLinks {...remarqueAutre(b)} linkClass="text-badge-warning-text {LINK_UNDERLINE_CLASS}" />
										</span>
									{/if}
									{#if l.adresseIncomplete}
										<StatusBadge
											tone="warning"
											label={i18nMsg('leases-month-badge-address', 'Adresse incomplète')}
											data-testid="month-address-{b.leaseId}"
										/>
									{/if}
									{#if b.vatCodeIssue !== null}
										<Tooltip.Root>
											<Tooltip.Trigger>
												<StatusBadge
													tone="warning"
													label={i18nMsg('leases-vat-issue-badge', 'Code TVA à revoir')}
													data-testid="month-vat-issue-{b.leaseId}"
												/>
											</Tooltip.Trigger>
											<Tooltip.Content class="max-w-xs">{vatCodeIssueText(b.vatCodeIssue)}</Tooltip.Content>
										</Tooltip.Root>
									{/if}
									{#if b.standingOrder}
										<StatusBadge
											tone="neutral"
											label={i18nMsg('leases-standing-badge', 'Ordre permanent')}
											data-testid="month-standing-{b.leaseId}"
										/>
									{/if}
									{#if b.archived}
										<StatusBadge
											tone="neutral"
											label={i18nMsg('leases-month-badge-archived', 'Bail archivé')}
											data-testid="month-archived-{b.leaseId}"
										/>
									{/if}
								</span>
							</Table.Cell>
							<Table.Cell>
								{#if facture}
									<a href="/invoices/{facture.id}" class={LINK_CLASS} data-testid="month-invoice-{b.leaseId}">
										{referenceDeFacture(facture)}
									</a>
								{:else}—{/if}
							</Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
				<Table.Footer data-testid="month-totals">
					{#each ETATS_COMPTES as cle (cle)}
						<Table.Row data-testid="month-total-{cle}">
							<Table.Cell colspan={4} class="font-normal">{motDeLEtat(cle)} ({totaux[cle].nombre})</Table.Cell>
							<Table.Cell class="text-right"><Amount value={formatSwissAmount(totaux[cle].somme)} /></Table.Cell>
							<Table.Cell colspan={2}></Table.Cell>
						</Table.Row>
					{/each}
					<Table.Row data-testid="month-total">
						<Table.Cell colspan={4} class="font-semibold">
							{i18nMsg('leases-month-total', 'Total du mois')} ({totaux.total.nombre})
						</Table.Cell>
						<Table.Cell class="text-right font-semibold"><Amount value={formatSwissAmount(totaux.total.somme)} strong /></Table.Cell>
						<Table.Cell colspan={2}></Table.Cell>
					</Table.Row>
				</Table.Footer>
			</Table.Root>
			<p class="mt-2 max-w-3xl text-sm text-text-muted" data-testid="month-total-note">
				{i18nMsg(
					'leases-month-total-note',
					'Montants hors TVA, sans les factures annulées. « À préparer » compte aussi un loyer que Kesh ne pourra pas préparer, et un loyer déjà facturé à la main tant qu’il n’est pas préparé ; le préparer crée une seconde facture, en brouillon.'
				)}
			</p>
			<Pagination
				total={lignes.length}
				{offset}
				limit={LEASE_PAGE_SIZE}
				count={countLabel}
				onoffset={(o) => aller(mois, o)}
				data-testid="month-pagination"
			/>
		</div>
	{/if}
{/if}

<!-- La confirmation (ME5) : ce qui part, et ce qui reste de côté. -->
<Dialog.Root open={confirmation !== null} onOpenChange={(o) => { if (!o) confirmation = null; }}>
	<Dialog.Content data-testid="month-validate-dialog">
		{#if confirmation}
			{@const n = confirmation.envoyees.length}
			<Dialog.Header>
				<Dialog.Title>
					{n > 1
						? i18nMsg('leases-month-validate-title-other', 'Valider { $count } factures de loyer ?', { count: n })
						: i18nMsg('leases-month-validate-title-one', 'Valider { $count } facture de loyer ?', { count: n })}
				</Dialog.Title>
				<Dialog.Description data-testid="month-validate-body">
					{i18nMsg(
						'leases-month-validate-body',
						'Total net : CHF { $amount }. Chaque facture reçoit un numéro et entre dans les comptes.',
						{ amount: formatSwissAmount(totauxDuMois(confirmation.envoyees).draft.somme) }
					)}
				</Dialog.Description>
			</Dialog.Header>
			{#if confirmation.deCote.length > 0}
				<p class="text-sm" data-testid="month-validate-aside">
					{i18nMsg(
						'leases-month-validate-aside',
						'Laissé de côté, loyer peut-être déjà facturé : { $list }. À valider depuis la facture, si c’est dû.',
						{ list: confirmation.deCote.map((l) => nomDuBail(l.bail)).join(' ; ') }
					)}
				</p>
			{/if}
			<Dialog.Footer>
				<Button variant="outline" onclick={() => (confirmation = null)} data-testid="month-validate-cancel">
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
				<Button onclick={valider} data-testid="month-validate-confirm">
					{i18nMsg('leases-month-validate-submit', 'Valider les factures')}
				</Button>
			</Dialog.Footer>
		{/if}
	</Dialog.Content>
</Dialog.Root>
