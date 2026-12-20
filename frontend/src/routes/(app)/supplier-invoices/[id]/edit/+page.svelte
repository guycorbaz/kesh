<!--
  Story v017-4b (#849, AC-23) — modifier un brouillon de facture fournisseur.

  La page charge la facture ; si elle n'est pas un brouillon, elle renvoie à sa fiche avec
  un message (une facture validée ou annulée se repasse d'abord en brouillon). Sinon elle rend
  `SupplierInvoiceForm` **pré-rempli** (`initial`) ; l'enregistrement envoie le `PUT` avec
  la `version` lue, puis va à la fiche.

  Ce que la page passe au formulaire, selon le document de la facture
  (`sourceDocument`, Story v017-4a) :
  - né de la **complétion** d'un document **à QR** (`linkOrigin === 'completion'` et
    `qr !== null`) : `document = qr` — coordonnées du QR en lecture seule, total comparé
    au montant du QR (le serveur applique les mêmes règles au `PUT`) ;
  - tout autre document — sans QR, joint après coup (`'attachment'`), lien antérieur à la
    0.17.0 (`null`) : `document = null`, saisie libre ; passer le QR d'un document joint
    après coup serait le mutant M34 ;
  - `hasDocument` vaut `sourceDocument !== null` : le scan est caché dès que la facture a
    un document (M35).

  Les données du QR viennent de la facture (`sourceDocument.qr`) : aucune lecture de la
  liste des documents. Un refus laisse la saisie intacte et s'affiche à sa place.

  Story 73-1c (#986) — après `OPTIMISTIC_LOCK_CONFLICT` ou `ILLEGAL_STATE_TRANSITION`, la page
  **relit** la facture (`onRefusal`) et juge, dans l'ordre : plus un brouillon (`not-draft`),
  saisie envoyée déjà enregistrée (`already-saved`), sinon modifiée depuis l'ouverture
  (`changed`, qui nomme les champs sans valeur et fait adopter la version fraîche au `PUT`
  suivant). `lastSent` garde la saisie envoyée, `onRefusal` ne recevant que l'erreur. Si la
  relecture échoue, la page rend `null` : la table du formulaire décide (E7, « rechargez la
  page » pour `OPTIMISTIC_LOCK_CONFLICT`, `describeSubmitError`), jamais E6.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { LINK_UNDERLINE_CLASS } from '$lib/shared/navigation/link-class';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess, notifyWarning } from '$lib/shared/utils/notify';
	import { isApiError } from '$lib/shared/utils/api-error';
	import {
		getSupplierInvoice,
		updateSupplierInvoice,
	} from '$lib/features/supplier-invoices/supplier-invoices.api';
	import type {
		CreateSupplierInvoiceRequest,
		SupplierInvoiceResponse,
	} from '$lib/features/supplier-invoices/supplier-invoices.types';
	import SupplierInvoiceForm from '$lib/features/supplier-invoices/SupplierInvoiceForm.svelte';
	import { clePiece, retenir } from '$lib/features/invoices/invoice-warnings.svelte';
	import {
		supplierInvoiceDifferences,
		type RefusalNotice,
	} from '$lib/features/supplier-invoices/supplier-invoice-form';
	import { getContact, listContacts } from '$lib/features/contacts/contacts.api';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — passe les comptes à `SupplierInvoiceForm`, qui
	// filtre à son entrée.
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	// Story tva1-2b (#395, AC-3, C-2-9, C-2-12) : la liste des taux de la date de la facture,
	// par le store (cache vidé après une mutation des taux, relu par le formulaire au montage).
	import { getVatRates } from '$lib/features/vat-rates/vat-rates.store.svelte';
	import type { VatRateResponse } from '$lib/features/vat-rates/vat-rates.types';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';

	const id = Number(page.params.id);

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);

	let loading = $state(true);
	let loadError = $state('');
	let invoice = $state<SupplierInvoiceResponse | null>(null);
	let suppliers = $state<ContactResponse[]>([]);
	let expenseAccounts = $state<AccountResponse[]>([]);
	let vatRates = $state<VatRateResponse[]>([]);
	let projects = $state<ProjectResponse[]>([]);

	/** Le QR que le formulaire verrouille : seulement pour une facture née d'un QR. */
	const qrDocument = $derived.by(() => {
		const doc = invoice?.sourceDocument;
		return doc && doc.linkOrigin === 'completion' && doc.qr !== null ? doc.qr : null;
	});
	const hasDocument = $derived(invoice?.sourceDocument != null);

	/**
	 * La version que porte le `PUT` : celle lue au chargement, puis celle de la relecture
	 * quand la facture a changé (`changed`). Un état propre : `invoice` n'est **jamais**
	 * réassigné (F-13) — `qrDocument` et `hasDocument` en dérivent, et un document joint
	 * ou détaché entre-temps changerait le verrouillage du QR en pleine saisie.
	 */
	let version = $state(0);
	/**
	 * La saisie du dernier envoi, posée **avant** le `PUT` (sans `confirmNotDuplicate`) :
	 * `onRefusal` ne reçoit que l'erreur. Relue à chaque refus, elle n'est jamais périmée.
	 */
	let lastSent: CreateSupplierInvoiceRequest | null = null;

	onMount(async () => {
		if (!canWrite) {
			loading = false;
			return;
		}
		try {
			// tva1-2b (validation P4, L-1 ; P6, L-1) : la date n'est connue qu'avec la facture ;
			// les taux se chargent APRÈS elle, par la même promesse (une seule lecture de la
			// facture), les autres lectures restant parallèles.
			const factureP = getSupplierInvoice(id);
			const [inv, contactsRes, accountsRes, ratesRes, projectsRes] = await Promise.all([
				factureP,
				listContacts({ isSupplier: true, limit: 200 }),
				fetchAccounts(),
				factureP.then((f) => getVatRates(f.invoiceDate)),
				listProjects(true), // archivés compris : le projet d'un brouillon reste lisible
			]);
			if (inv.status !== 'draft') {
				notifyWarning(
					i18nMsg(
						'supplier-invoices-edit-not-draft',
						'Seul un brouillon se modifie : repassez d’abord la facture en brouillon.',
					),
				);
				await goto(`/supplier-invoices/${id}`);
				return;
			}
			let list = contactsRes.items;
			// Le fournisseur du brouillon reste sélectionnable, même hors de la liste.
			if (!list.some((c) => c.id === inv.contactId)) {
				try {
					list = [...list, await getContact(inv.contactId)];
				} catch {
					// introuvable : le formulaire montre « — », l'utilisateur choisit
				}
			}
			suppliers = list;
			// Les comptes de charge postés ; un compte d'une ligne devenu inactif est gardé
			// pour que la ligne se lise, le serveur jugeant à l'enregistrement.
			const lineAccounts = new Set(inv.lines.map((l) => l.expenseAccountId));
			expenseAccounts = accountsRes.filter(
				(a) =>
					a.accountType === 'Expense' && ((a.active && a.postable) || lineAccounts.has(a.id)),
			);
			vatRates = ratesRes;
			// Revue P1 (B-7) : un projet archivé n'est offert que s'il est celui du brouillon
			// (lisible), jamais comme choix neuf — la validation le refuserait.
			projects = projectsRes.filter((p) => !p.archived || p.id === inv.projectId);
			version = inv.version;
			invoice = inv;
		} catch (err) {
			loadError =
				(isApiError(err) && err.message) ||
				i18nMsg('supplier-invoices-new-load-error', 'La page n’a pas pu être chargée.');
		} finally {
			loading = false;
		}
	});

	/** Enregistre ; une erreur remonte au formulaire, qui l'affiche sans perdre la saisie. */
	async function save(req: CreateSupplierInvoiceRequest) {
		if (!invoice) return;
		// Gardée AVANT le `PUT` ; sans le drapeau de confirmation, qui n'est pas de la saisie.
		const sent: CreateSupplierInvoiceRequest = { ...req };
		delete sent.confirmNotDuplicate;
		lastSent = sent;
		const updated = await updateSupplierInvoice(id, { ...req, version });
		// Story 85-7b (AC-12) : les avertissements du `PUT`, retenus AVANT le `goto` vers la fiche.
		retenir(clePiece('supplier-invoice', id), updated?.warnings);
		notifySuccess(i18nMsg('supplier-invoices-updated', 'Brouillon enregistré.'));
		await goto(`/supplier-invoices/${id}`);
	}

	/**
	 * Story 73-1c (#986, D3, F-6, F-7) — après un refus de version, relit la facture et juge ;
	 * rend `null` **sans rien lire** pour tout autre refus (doublon, 422, issue inconnue :
	 * la table du formulaire garde E4, E5, E6, E7). Ordre du jugement : statut, puis
	 * égalité, puis `changed` (l'ordre inverse affirmerait « enregistrée » d'une facture
	 * validée par un autre). Une relecture en échec — réseau, 5xx, facture supprimée — rend
	 * `null` : si elle levait, le formulaire passerait en E6 (« peut-être enregistré »).
	 */
	async function relireApresRefus(err: unknown): Promise<RefusalNotice | null> {
		if (
			!isApiError(err) ||
			(err.code !== 'OPTIMISTIC_LOCK_CONFLICT' && err.code !== 'ILLEGAL_STATE_TRANSITION')
		) {
			return null;
		}
		const sent = lastSent;
		if (sent === null) return null;
		let fresh: SupplierInvoiceResponse;
		try {
			fresh = await getSupplierInvoice(id, { retry: false });
		} catch {
			return null;
		}
		if (fresh.status !== 'draft') return { kind: 'not-draft', invoiceId: id };
		// `qrLocked` au sens du formulaire : le corps n'envoie aucune coordonnée seulement
		// quand le document porte un IBAN (un `qr` sans IBAN envoie celles de la saisie).
		const differing = supplierInvoiceDifferences(fresh, sent, {
			qrLocked: qrDocument !== null && qrDocument.creditorIban !== null,
		});
		if (differing.length === 0) return { kind: 'already-saved', invoiceId: id };
		// Le clic suivant remplace sciemment : il porte la version fraîche.
		version = fresh.version;
		return { kind: 'changed', invoiceId: id, differing };
	}
</script>

<svelte:head>
	<title>{i18nMsg('supplier-invoices-edit-title', 'Modifier le brouillon')} — Kesh</title>
</svelte:head>

<div class="mb-6 flex flex-wrap items-center justify-between gap-3">
	<h1 class="text-2xl font-semibold">
		{i18nMsg('supplier-invoices-edit-title', 'Modifier le brouillon')}
	</h1>
	<a class="text-sm text-primary {LINK_UNDERLINE_CLASS}" href="/supplier-invoices/{id}">
		{i18nMsg('supplier-invoices-back-to-invoice', 'Revenir à la facture')}
	</a>
</div>

{#if !canWrite}
	<p class="text-sm text-text-muted" data-testid="supplier-invoice-edit-forbidden">
		{i18nMsg(
			'supplier-invoices-new-forbidden',
			'Votre rôle ne permet pas de saisir une facture fournisseur.',
		)}
	</p>
{:else if loading}
	<p class="text-sm text-text-muted" data-testid="supplier-invoice-edit-loading">
		{i18nMsg('common-loading', 'Chargement…')}
	</p>
{:else if loadError}
	<p class="text-sm text-destructive" role="alert" data-testid="supplier-invoice-edit-error">
		{loadError}
	</p>
{:else if invoice}
	{#if invoice.sourceDocument}
		<p class="mb-4 text-sm text-text-muted" data-testid="supplier-invoice-edit-document">
			{i18nMsg('supplier-invoices-doc-label', 'Document :')} {invoice.sourceDocument.originalFilename}
		</p>
	{/if}
	<SupplierInvoiceForm
		bind:suppliers
		{expenseAccounts}
		{vatRates}
		{projects}
		document={qrDocument}
		{hasDocument}
		initial={invoice}
		invoiceId={invoice.id}
		proposals={[]}
		onSubmit={save}
		onRefusal={relireApresRefus}
	/>
{/if}
