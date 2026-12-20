<!--
  Story 30-2b (#685, AC10, AC14, AC16, C-30-2-11) — saisir une facture fournisseur.

  - `/supplier-invoices/new` : le formulaire seul, avec le scan navigateur 12.4 ; le
    bouton « Enregistrer une facture » de la liste y mène ; après enregistrement,
    l'écran va à la fiche du **brouillon** créé (Story v017-4b, #849), qui se valide
    depuis sa fiche.
  - `/supplier-invoices/new?document=<id>` : l'aperçu du document fixe à gauche, le
    formulaire à droite, empilés sous 1024 px ; **le document reste visible pendant
    toute la saisie** (pas de modal). Le document se lit par son identifiant
    (`getImported`, Story 73-1b, #1404) : un document inconnu, d'une autre
    société ou qui n'est plus à traiter donne **le même** message — ne pas distinguer
    « inconnu » d'« autre société » est voulu.

  Fournisseur proposé (document avec QR seulement) : par IBAN, puis par nom
  (`proposeSuppliers`) ; jamais présélectionné, jamais créé d'office.

  La création est Comptable+ : pour un autre rôle, la page ne propose rien.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { LINK_UNDERLINE_CLASS } from '$lib/shared/navigation/link-class';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { createSupplierInvoice } from '$lib/features/supplier-invoices/supplier-invoices.api';
	import type { CreateSupplierInvoiceRequest } from '$lib/features/supplier-invoices/supplier-invoices.types';
	import SupplierInvoiceForm from '$lib/features/supplier-invoices/SupplierInvoiceForm.svelte';
	import { clePiece, retenir } from '$lib/features/invoices/invoice-warnings.svelte';
	import {
		proposeSuppliers,
		searchTermsFor,
		type SupplierProposal,
	} from '$lib/features/supplier-invoices/supplier-proposals';
	import {
		completeImport,
		fetchImportedSourceDocument,
		getImported,
		getSupplierCandidates,
	} from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.api';
	import {
		hasQr,
		type ImportedSupplierInvoice,
	} from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.types';
	import DocumentPreview from '$lib/features/imported-supplier-invoices/DocumentPreview.svelte';
	import { listContacts } from '$lib/features/contacts/contacts.api';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — passe les comptes à `SupplierInvoiceForm`, qui
	// filtre à son entrée.
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	// Story tva1-2b (#395, AC-3, C-2-9, C-2-12) : la liste des taux de la date initiale du
	// formulaire (le jour même, pièce importée comprise : elle ne porte aucune date), par le
	// store — cache vidé après une mutation des taux, et que le formulaire relit au montage.
	import { getVatRates } from '$lib/features/vat-rates/vat-rates.store.svelte';
	import { todayLocal } from '$lib/features/open-items/open-items';
	import type { VatRateResponse } from '$lib/features/vat-rates/vat-rates.types';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import type { RefusalNotice } from '$lib/features/supplier-invoices/supplier-invoice-form';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);

	/**
	 * `?document=<id>` : `null` sans paramètre ; un paramètre illisible vaut « inconnu » (`-1`),
	 * y compris un entier au-delà de `Number.MAX_SAFE_INTEGER` (que `Number()` arrondirait et
	 * que le serveur refuserait en 400, `Path<i64>`) : il rend `documentGone`, non `loadError`.
	 */
	const documentParam = page.url.searchParams.get('document');
	const documentId: number | null =
		documentParam === null
			? null
			: /^\d+$/.test(documentParam) && Number(documentParam) <= Number.MAX_SAFE_INTEGER
				? Number(documentParam)
				: -1;

	let loading = $state(true);
	let loadError = $state('');
	/** Le document n'est plus à traiter (inconnu, autre société, traité ou retiré). */
	let documentGone = $state(false);
	let doc = $state<ImportedSupplierInvoice | null>(null);

	let suppliers = $state<ContactResponse[]>([]);
	let expenseAccounts = $state<AccountResponse[]>([]);
	let vatRates = $state<VatRateResponse[]>([]);
	let projects = $state<ProjectResponse[]>([]);
	let proposals = $state<SupplierProposal[]>([]);

	/** Fonction de lecture STABLE du document (une closure neuve relancerait la lecture). */
	let previewLoad = $state<(() => Promise<Blob>) | null>(null);

	/**
	 * Propositions de fournisseur (AC14) : par IBAN (serveur), puis par nom (recherche
	 * large, filtrée et classée ici). Un échec ne dit rien à l'utilisateur — ce n'est
	 * pas son action — mais se journalise : « aucune proposition » et « la recherche a
	 * échoué » doivent rester distinguables pour qui débogue.
	 */
	async function loadProposals(d: ImportedSupplierInvoice) {
		const terms = searchTermsFor(d.creditorName);
		try {
			const [byIban, byName] = await Promise.all([
				getSupplierCandidates(d.id).then((r) => r.candidates),
				terms
					? listContacts({ search: terms, isSupplier: true, limit: 20 }).then((r) => r.items)
					: Promise.resolve([] as ContactResponse[]),
			]);
			proposals = proposeSuppliers(byIban, byName, d.creditorName);
		} catch (e) {
			console.error('[propositions fournisseur] échec', e);
			proposals = [];
		}
	}

	onMount(async () => {
		if (!canWrite) {
			loading = false;
			return;
		}
		try {
			// Le document se lit par identifiant (#1404). Un 404 s'y enveloppe en « disparu » :
			// laissé rejeter, il emporterait tout le `Promise.all` et donnerait `loadError`.
			// Paramètre illisible (-1) : disparu, sans requête.
			const lectureDocument: Promise<ImportedSupplierInvoice | 'gone' | null> =
				documentId === null
					? Promise.resolve(null)
					: documentId === -1
						? Promise.resolve('gone' as const)
						: getImported(documentId).catch((e: unknown) => {
								if (estIntrouvable(e)) return 'gone' as const;
								throw e;
							});
			const [contactsRes, accountsRes, ratesRes, projectsRes, lu] = await Promise.all([
				listContacts({ isSupplier: true, limit: 200 }),
				fetchAccounts(),
				getVatRates(todayLocal()),
				listProjects(), // actifs uniquement (includeArchived=false)
				lectureDocument,
			]);
			suppliers = contactsRes.items;
			expenseAccounts = accountsRes.filter(
				(a) => a.accountType === 'Expense' && a.active && a.postable,
			); // 14-3b : compte de charge posté à la validation de facture fournisseur
			vatRates = ratesRes;
			projects = projectsRes;
			if (lu !== null) {
				// Le statut se vérifie : la liste `to_complete` le filtrait, la lecture unitaire non.
				const found = lu === 'gone' || lu.status !== 'to_complete' ? null : lu;
				if (found === null) {
					documentGone = true;
				} else {
					doc = found;
					const id = found.id;
					previewLoad = () => fetchImportedSourceDocument(id);
					if (hasQr(found)) void loadProposals(found);
				}
			}
		} catch (err) {
			loadError =
				(isApiError(err) && err.message) ||
				i18nMsg('supplier-invoices-new-load-error', 'La page n’a pas pu être chargée.');
		} finally {
			loading = false;
		}
	});

	/**
	 * Enregistre ; une erreur remonte au formulaire, qui l'affiche sans perdre la saisie.
	 * Story v017-4b (#849, AC-24 (e)) : la création comme la complétion enregistrent un
	 * **brouillon**, sans écriture — la notification le dit.
	 */
	async function save(req: CreateSupplierInvoiceRequest) {
		// Story 85-7b (AC-15) : la complétion reçoit la même requête que la création (codes,
		// convention, TVA facturée, ligne de TVA seule) — aucun formulaire parallèle.
		const created = doc ? await completeImport(doc.id, req) : await createSupplierInvoice(req);
		// Story 85-7b (AC-12) : les avertissements de la réponse, retenus AVANT le `goto` ; la fiche
		// les prend (un `GET` ne les rend pas).
		retenir(clePiece('supplier-invoice', created.id), created.warnings);
		notifySuccess(i18nMsg('imported-supplier-invoices-completed', 'Brouillon enregistré.'));
		await goto(`/supplier-invoices/${created.id}`);
	}

	/** Story 48-12b (D2bis, E9) — la pièce est déjà enregistrée : le formulaire se fige. */
	let locked = $state(false);

	/** Le seul refus que la lecture d'un document traduit en « plus à traiter » (404). */
	function estIntrouvable(err: unknown): boolean {
		return isApiError(err) && err.status === 404 && err.code === 'IMPORTED_INVOICE_NOT_FOUND';
	}

	/**
	 * Story 48-12b (#985, D2, D2bis) — après un refus de la **complétion**, relit le
	 * document, mais **seulement** pour `IMPORT_NOT_PENDING_COMPLETION` et une issue
	 * inconnue ; pour tout autre refus (doublon compris), rend `null` sans rien lire.
	 *
	 * Story 73-1b (#1404) : **une** lecture du seul document (`getImported`, sans rejeu), non
	 * plus les listes `to_complete` puis `completed` (dont le coût croissait avec
	 * l'historique). `to_complete` → `pending` ; `completed` avec facture → `completed` ;
	 * `completed` sans facture → `unknown` ; `discarded` ou 404 → `gone`. Toute autre
	 * lecture en échec lève : le formulaire passe en E6.
	 */
	async function relireApresRefus(err: unknown): Promise<RefusalNotice | null> {
		const current = doc;
		if (current === null) return null;
		const notPending = isApiError(err) && err.code === 'IMPORT_NOT_PENDING_COMPLETION';
		if (!notPending && !isSettlementOutcomeUnknown(err)) return null;
		let found: ImportedSupplierInvoice;
		try {
			found = await getImported(current.id, { retry: false });
		} catch (e) {
			if (estIntrouvable(e)) return { kind: 'gone' };
			throw e;
		}
		if (found.status === 'to_complete') return { kind: 'pending' };
		if (found.status === 'discarded') return { kind: 'gone' };
		// Revue P1 (E3) : tout ce qui n'est pas un nombre (`null`, champ absent) est
		// « complété sans facture » → E6 ; `locked` n'est posé qu'avec une facture citable,
		// sans quoi il figerait la saisie en E9 sans avis ni reprise.
		if (typeof found.supplierInvoiceId !== 'number') return { kind: 'unknown' };
		locked = true;
		return { kind: 'completed', invoiceId: found.supplierInvoiceId };
	}
</script>

<svelte:head>
	<title>{i18nMsg('supplier-invoices-new-title', 'Nouvelle facture fournisseur')} — Kesh</title>
</svelte:head>

<div class="mb-6 flex flex-wrap items-center justify-between gap-3">
	<h1 class="text-2xl font-semibold">
		{i18nMsg('supplier-invoices-new-title', 'Nouvelle facture fournisseur')}
	</h1>
	<a
		class="text-sm text-primary {LINK_UNDERLINE_CLASS}"
		href={documentId === null ? '/supplier-invoices' : '/supplier-invoices/import'}
	>
		{documentId === null
			? i18nMsg('supplier-invoices-back-to-list', 'Revenir aux factures fournisseurs')
			: i18nMsg('supplier-invoices-back-to-documents', 'Revenir aux documents à traiter')}
	</a>
</div>

{#if !canWrite}
	<p class="text-sm text-text-muted" data-testid="supplier-invoice-new-forbidden">
		{i18nMsg(
			'supplier-invoices-new-forbidden',
			'Votre rôle ne permet pas de saisir une facture fournisseur.',
		)}
	</p>
{:else if loading}
	<p class="text-sm text-text-muted" data-testid="supplier-invoice-new-loading">
		{i18nMsg('common-loading', 'Chargement…')}
	</p>
{:else if loadError}
	<p class="text-sm text-destructive" role="alert" data-testid="supplier-invoice-new-error">
		{loadError}
	</p>
{:else if documentGone}
	<div class="space-y-2" data-testid="supplier-invoice-new-doc-gone">
		<p class="text-sm">
			{i18nMsg('supplier-invoices-doc-not-pending', 'Ce document n’est plus à traiter.')}
		</p>
		<a class="text-sm text-primary {LINK_UNDERLINE_CLASS}" href="/supplier-invoices/import">
			{i18nMsg('supplier-invoices-back-to-documents', 'Revenir aux documents à traiter')}
		</a>
	</div>
{:else if doc && previewLoad}
	<div class="grid gap-6 lg:grid-cols-2">
		<div
			class="lg:sticky lg:top-4 lg:max-h-[calc(100vh-2rem)] lg:self-start lg:overflow-auto"
			data-testid="supplier-invoice-new-preview"
		>
			<p class="mb-2 text-sm font-medium" data-testid="supplier-invoice-new-file-name">
				{doc.originalFilename}
			</p>
			<DocumentPreview load={previewLoad} fileName={doc.originalFilename} />
		</div>
		<div>
			<SupplierInvoiceForm
				bind:suppliers
				{expenseAccounts}
				{vatRates}
				{projects}
				document={doc}
				{proposals}
				onSubmit={save}
				onRefusal={relireApresRefus}
				{locked}
			/>
		</div>
	</div>
{:else}
	<SupplierInvoiceForm
		bind:suppliers
		{expenseAccounts}
		{vatRates}
		{projects}
		document={null}
		proposals={[]}
		onSubmit={save}
	/>
{/if}
