<!--
  InvoiceForm (Story 5.1) : formulaire partagé création/édition facture brouillon.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { isApiError } from '$lib/shared/utils/api-client';
	import type { ApiError } from '$lib/shared/types/api';
	import { isSettlementOutcomeUnknown, isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { goto } from '$app/navigation';
	import { onDestroy, tick, untrack } from 'svelte';
	import { Plus, Trash2, Package, MessageSquareText, ArrowUp, ArrowDown } from '@lucide/svelte';
	import Big from 'big.js';

	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import type { ProductResponse } from '$lib/features/products/products.types';
	import { getProduct } from '$lib/features/products/products.api';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import type {
		CreateInvoiceLineRequest,
		CreateInvoiceRequest,
		InvoiceResponse,
		UpdateInvoiceRequest,
	} from '$lib/features/invoices/invoices.types';
	import {
		addDaysIso,
		computeLineTotal,
		formatInvoiceTotal,
	} from '$lib/features/invoices/invoice-helpers';
	// Story 49-1c (D5) — les seules conversions entre une ligne de l'API et l'état du
	// formulaire, et le type de chaque ligne.
	import {
		estChiffree,
		deplacerLigne,
		estLigneDeTexte,
		ligneAEnvoyer,
		ligneDepuisReponse,
		estEligiblePrixCatalogue,
		type LigneFormulaire,
	} from '$lib/features/invoices/invoice-lines';
	import {
		attachOriginalPdf,
		createInvoice,
		getInvoice,
		updateInvoice,
		getInvoiceSettings,
	} from '$lib/features/invoices/invoices.api';
	// Story 115-4 (#1609) — la facture émise ailleurs : son bloc, sa comparaison, ses contrôles et ses phrases.
	import ExternalInvoiceComparison from '$lib/features/invoices/ExternalInvoiceComparison.svelte';
	import ExternalInvoiceDraft from '$lib/features/invoices/ExternalInvoiceDraft.svelte';
	import ExternalInvoiceFields from '$lib/features/invoices/ExternalInvoiceFields.svelte';
	import {
		EXTERNAL_FIELD_IDS,
		checkExternalEntry,
		compareWithOriginal,
		emptyExternalEntry,
		externalRequest,
		externalTitle,
		mismatchTextWhileEntering,
		originalAmount,
		refusedField,
		type ExternalField,
	} from '$lib/features/invoices/external-invoice';
	// Correctif 1828 — la facture relue après un conflit de version, contre la saisie envoyée.
	import { invoiceDifferences, type InvoiceDifference } from '$lib/features/invoices/invoice-differences';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import LeaseLink from '$lib/features/leases/LeaseLink.svelte';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { getContact } from '$lib/features/contacts/contacts.api';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';

	// Story 75-2 (#1354) — l'avis d'issue inconnue : le composant de la facture fournisseur,
	// réemployé tel quel (texte, lien dans un nouvel onglet, boutons passés par l'appelant).
	import SupplierInvoiceNotice from '$lib/features/supplier-invoices/SupplierInvoiceNotice.svelte';
	import ContactPicker from './ContactPicker.svelte';
	import ProductPicker from './ProductPicker.svelte';
	// Story tva1-2b (#395, AC-1) : le chargeur daté et le libellé d'option, par leur fichier
	// (non par l'index, que les tests moquent sans ces exports).
	import { TauxALaDate, libelleTauxHorsDate } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import AccountInfo from '$lib/features/reports/AccountInfo.svelte';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { isAccountUnusable } from '$lib/features/accounts/account-validity';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	// Story v0171 (#878) — une quantité ou un prix lu du serveur s'ouvre lisible dans son
	// champ : la conversion vit depuis la Story 49-1c dans `ligneDepuisReponse`.
	// Story 36-3b (#1171) — le prix unitaire se lit comme le montant d'une écriture :
	// « 1.250 » est refusé comme ambigu, « 1'250 » part `1250` ; un prix rouvert ne
	// prend jamais une forme ambiguë (`1.2340`, non `1.234`).
	import {
		unitPriceFieldValue,
		unitPricePayload,
		unitPriceProblem,
	} from '$lib/features/invoices/unit-price';
	import { readJournalAmount } from '$lib/features/journal-entries/balance';
	// Story 85-4b (AC-3 à AC-8) — la colonne *Code*, la proposition, le pied, les avertissements.
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import { codesDeVente, JURIDICTION_SUISSE } from '$lib/features/vat-codes/vat-code-select';
	import { codeLabel } from '$lib/features/vat-codes/vat-codes-labels';
	import { showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import type { VatCodeProposal } from '$lib/features/vat-codes/vat-codes.types';
	import { VatEntry } from '$lib/features/journal-entries/vat-entry.svelte';
	import VatMethodNotice from '$lib/features/vat-settings/VatMethodNotice.svelte';
	import { decisionDeProposition, tauxDuCodeALaDate } from '$lib/features/invoices/invoice-vat-code';
	import DocumentFooter from '$lib/features/invoices/DocumentFooter.svelte';
	import { piedDesLignes, REGLE_D_ARRONDI_PIECE_NEUVE } from '$lib/features/invoices/document-footer';
	import { clePiece, retenir } from '$lib/features/invoices/invoice-warnings.svelte';
	import {
		codesDesLignes,
		lienRetourVisible,
		noteProposeeVisible,
		proposerAutoliquidation,
	} from '$lib/features/invoices/reverse-charge';
	import { champsVerrouilles } from '$lib/features/invoices/lease-lock';
	import { typeDePrixAEnvoyer } from '$lib/features/products/price-type';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	// Story 87-1b (AC-6, site 2) — la mention du mode reçu, au `statusNow` du formulaire.
	import VatReceivedNotice from '$lib/features/vat-settings/VatReceivedNotice.svelte';

	type Props = { invoice?: InvoiceResponse | null };
	let { invoice = null }: Props = $props();

	/**
	 * Story 80-5c (AC-14) — une facture de loyer : tout vient de la fiche de bail, sauf le texte et le
	 * prix des lignes. Lu sur `invoice`, que le rechargement d'un conflit réaffecte.
	 */
	const deLoyer = $derived(champsVerrouilles(invoice).facture);

	// Story 7.2 (KF-003) : taux TVA chargés dynamiquement depuis le backend.
	// Story tva1-2b (#395, AC-2) : la liste est celle de la DATE de la facture, tenue par le
	// chargeur daté (AC-1, C-2-16) — chargée à la date, rechargée quand la date change et
	// devient valide (jamais pendant la frappe), réponses périmées ignorées, un rechargement
	// qui échoue garde la liste affichée. Trois états : chargement, échec (aucune liste
	// reçue : `<select>` désactivé) et liste reçue, ÉVENTUELLEMENT VIDE (une date sans aucun
	// taux valide). Revue 64-1 (R1-1) : une valeur n'est proposée qu'une fois
	// (`taux.valeurs`, `distinctVatRates`).
	const taux = new TauxALaDate();
	const vatOptions = $derived(taux.valeurs);
	/** Une liste a été reçue (éventuellement vide). */
	const listeChargee = $derived(taux.etat === 'loaded');
	const DEFAULT_VAT = $derived(vatOptions[0] ?? '8.10');

	// Pass 1 remediation #8 : si une ligne NEUVE a été initialisée avec le fallback
	// hardcodé `'8.10'` (avant resolve du store) et que `'8.10'` n'est pas dans
	// la liste de la company courante, repointer la ligne sur le premier
	// vatOption résolu.
	//
	// v0172-correctifs (#882, C-v0172b-27) — le repli ne touche plus que les lignes
	// marquées `_vatPlaceholder` (créées avant la PREMIÈRE liste reçue). Une ligne
	// relue d'un brouillon, d'un rechargement ou d'un article garde son taux : s'il
	// n'est pas dans la liste de la date, le `<select>` le propose « (non valide au …) » et
	// `validateClient` le refuse en le disant. Avant la 0.17.2, un brouillon au taux de
	// 8,1 % désactivé changeait de TVA en silence. tva1-2b : une liste reçue vide ne
	// repointe rien (aucun taux à proposer) ; la marque provisoire tombe, la ligne garde
	// sa valeur, marquée — sans quoi elle serait repointée en silence au changement de date
	// suivant (validation P4, L-3).
	$effect(() => {
		if (!listeChargee) return;
		const fallback =
			vatOptions.length === 0 ? null : vatOptions.includes('8.10') ? '8.10' : vatOptions[0];
		for (const l of lines) {
			// Story 49-1c : jamais de taux sur une ligne de texte (elle n'en envoie aucun).
			if (estChiffree(l) && l._vatPlaceholder) {
				if (fallback !== null) l.vatRate = fallback;
				l._vatPlaceholder = false;
			}
		}
	});

	// État d'une ligne : `LigneFormulaire` (Story 49-1c, D5, `invoice-lines.ts`).
	// `_uiKey` : identifiant UI stable (cross-reorder/remove), jamais envoyé au backend.
	// `_vatPlaceholder` (v0172, #882) : la ligne porte la valeur provisoire du taux,
	// posée avant la résolution des taux actifs ; seul le repli ci-dessus la lit.
	type LineState = LigneFormulaire;

	let uiKeySeq = 0;
	function nextUiKey(): string {
		uiKeySeq += 1;
		return `line-${Date.now()}-${uiKeySeq}`;
	}

	function initLines(): LineState[] {
		if (invoice && invoice.lines.length > 0) {
			// AC9-bis (16-1a) — site 1/5 ; Story 49-1c (D5) : le type et le compte de
			// chaque ligne sont relus par le seul `ligneDepuisReponse`, partagé avec
			// `reloadFromServer`.
			return invoice.lines.map((l) => ligneDepuisReponse(l, nextUiKey()));
		}
		return [
			{
				lineType: 'priced',
				description: '',
				quantity: '1',
				unitPrice: '0.00',
				vatRate: DEFAULT_VAT,
				// v0172 (#882) : valeur provisoire si les taux ne sont pas encore connus.
				_vatPlaceholder: !listeChargee,
				// AC9-bis — site 5/5, celui de la facture NEUVE (aucune ligne
				// serveur). Il manquait au décompte « 4 sites » de la passe
				// d'implémentation : `undefined` se comporte comme `null` partout où
				// le champ est lu, donc l'omission était inoffensive — mais elle
				// reposait sur cette coïncidence plutôt que sur une intention.
				revenueAccountId: null,
				// Story 85-4b (AC-5) : une ligne libre, sans code, hors taxe.
				vatCodeId: null,
				priceType: typeDePrixAEnvoyer(null),
				_uiKey: nextUiKey(),
			},
		];
	}

	// svelte-ignore state_referenced_locally
	const initialInvoice = invoice;
	let selectedContact = $state<ContactResponse | null>(null);
	/**
	 * Story v0190-correction, D4 (C-v0190c-22, décision de Guy du 2026-11-17) :
	 * un texte tapé et non choisi est affiché dans le champ client. Tenu par le
	 * rappel `onDraftChange` de `ContactPicker` ; l'enregistrement est refusé tant
	 * qu'il est vrai (bouton comme *Entrée*), sans jeter le texte.
	 */
	let contactUnresolved = $state(false);

	/** Message du refus D4 — une source pour `validateClient`, le recontrôle d'`onSubmit` et son retrait. */
	function contactUnresolvedMessage(): string {
		return i18nMsg('invoice-contact-unresolved-error', 'Choisissez le client dans la liste');
	}

	/**
	 * Rappel `onDraftChange` du champ client. Quand le texte tapé tombe (choix, champ
	 * vidé puis quitté, client changé), le bandeau du refus D4 se retire — lui seul,
	 * un autre message reste (revue P2, F1).
	 */
	function onContactDraftChange(unresolved: boolean) {
		// Story 48-13 (D10) : un texte tapé est un geste de l'utilisateur. La réponse
		// tardive du chargement initial ne doit pas l'effacer (`ContactPicker` jette son
		// brouillon quand `selected` change) ; le texte reste, et l'envoi est refusé.
		if (unresolved) contactGen++;
		contactUnresolved = unresolved;
		// Story 71-4 (#1191) : le retrait du bandeau du refus D4 n'est plus ici ; l'effet
		// `clientErrorShown` recontrôle le formulaire (une seule source de vérité).
	}
	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
	let date = $state<string>(initialInvoice?.date ?? todayLocal());
	// Story tva1-2b (#395, AC-2) : la liste des taux suit la date de la facture. L'effet ne lit
	// que `date` ; le chargeur ignore une date incomplète (frappe) et lit son état sous
	// `untrack`.
	$effect(() => {
		taux.charger(date);
	});
	/**
	 * La liste affichée est celle de la date du champ : seule condition du refus client d'un
	 * taux (validation P8, L-2). Pendant un rechargement, après un rechargement en échec ou
	 * pour un champ à date non valide, la liste affichée reste marquée à sa propre date mais
	 * ne refuse rien : le serveur tranche (validation P7, L-6).
	 */
	const listeAJour = $derived(listeChargee && taux.date === date);
	let dueDate = $state<string>(initialInvoice?.dueDate ?? '');
	let paymentTerms = $state<string>(initialInvoice?.paymentTerms ?? '');
	/**
	 * Story 85-6b2 (AC-1, C-6b-1) — le choix de la case « autoliquidation par le preneur » :
	 * `null` = suivre la proposition, `true`/`false` = choix de l'utilisateur (ou valeur gardée par
	 * la dévalidation, C-6b-6). Envoyé tel quel ; la case affichée est `choix ?? proposee`.
	 */
	let choixAutoliquidation = $state<boolean | null>(initialInvoice?.reverseCharge ?? null);
	// Projet analytique document-level (Epic 19, Story 19-4).
	let projectId = $state<number | null>(initialInvoice?.projectId ?? null);
	// Projets actifs pour le sélecteur — échec de chargement toléré (sélecteur
	// masqué, création identique à avant). Pattern identique au fetch VAT rates.
	let projects = $state<ProjectResponse[]>([]);
	// Distingue « liste chargée » d'un échec réseau : sans ce flag, un simple
	// échec de fetch ferait étiqueter « Projet archivé » un tag parfaitement
	// actif (review 19-4 ECH-L1).
	let projectsLoaded = $state(false);
	$effect(() => {
		let cancelled = false;
		(async () => {
			try {
				const list = await listProjects();
				if (!cancelled) {
					projects = list;
					projectsLoaded = true;
				}
			} catch {
				// Échec toléré : sélecteur masqué (sauf tag existant, option ad-hoc).
			}
		})();
		return () => {
			cancelled = true;
		};
	});
	// Story 16-1b (T3, AC5 / D11) — liste des comptes pour le sélecteur par ligne.
	//
	// `fetchAccounts(true)` : le flag `includeArchived` est **OBLIGATOIRE**, et
	// c'est le piège n°1 de la story parce qu'il est SILENCIEUX. `fetchAccounts()`
	// compile, s'exécute, et marche parfaitement — jusqu'au jour où un compte est
	// archivé : il n'est alors plus dans le tableau, `AccountAutocomplete` ne
	// résout plus son libellé, et le champ de la ligne concernée s'affiche VIDE.
	// L'utilisateur croit la ligne sans compte alors qu'elle en porte un.
	// Précédent identique déjà résolu dans le dépôt :
	// `routes/(app)/journal-entries/[id]/+page.svelte:33-43`.
	//
	// Le dropdown continue de ne proposer que `active && postable` — charger la
	// liste complète sert uniquement à résoudre un libellé persisté.
	let accounts = $state<AccountResponse[]>([]);
	// Story 89-8 (#1938) : l'échec met le champ en lecture seule (plus aucune saisie ne
	// devient un identifiant de compte) ; il propose « Réessayer ». Il **bloque aussi
	// l'enregistrement** (décision de Guy du 2026-12-06, remplace la règle de la 16-1b,
	// AC7/D10) : `accountsLoaded` est faux pendant l'attente comme après l'échec.
	let accountsLoadError = $state(false);
	let accountsLoaded = $state(false);
	/** La page est quittée : plus de relecture ni de retour forcé, mais le résultat d'un envoi s'annonce encore. */
	let destroyed = false;
	onDestroy(() => {
		destroyed = true;
	});
	async function loadAccounts() {
		try {
			const list = await fetchAccounts(true);
			if (destroyed) return;
			accounts = list;
			accountsLoadError = false;
			accountsLoaded = true;
		} catch {
			// Un échec tardif d'un nouvel essai ne rebloque pas un champ déjà rouvert.
			if (!destroyed && !accountsLoaded) accountsLoadError = true;
		}
	}
	$effect(() => {
		void loadAccounts();
	});

	// Sélecteur affiché si des projets actifs existent OU si un tag historique
	// est présent (projet archivé depuis — leçon 19-2 BH-L2 : visible/détaguable).
	const showProjectField = $derived(projects.length > 0 || projectId !== null);
	let lines = $state<LineState[]>(initLines());

	/**
	 * v0172-correctifs (#882, C-v0172b-9) — les taux portés par les lignes qui ne sont
	 * pas dans la liste affichée : **dérivés des lignes**, pour couvrir le
	 * brouillon, le rechargement après conflit et l'ajout depuis un article. Vide tant
	 * qu'aucune liste n'a été reçue. Story tva1-2b (#395, AC-2, AC-5) : la règle est celle de
	 * la date (un taux désactivé n'est valide à aucune date) ; une liste reçue VIDE marque le
	 * taux de chaque ligne chiffrée.
	 */
	const horsDateRates = $derived(
		new Set(
			!listeChargee
				? []
				: lines
						.filter(estChiffree)
						.map((l) => l.vatRate)
						.filter((r) => r !== '' && !vatOptions.includes(r)),
		),
	);

	let submitting = $state(false);
	/**
	 * Story 75-2 (#1354, D2) — l'issue de la CRÉATION est inconnue : la réponse à `createInvoice`
	 * ne parvient pas (délai, coupure, 5xx, erreur brute), la facture a peut-être été créée. La
	 * saisie est figée sans rien vider, « Créer la facture » est retiré, `onSubmit` rend la main ;
	 * seul « J'ai vérifié, elle n'existe pas — reprendre la saisie » lève le gel (`resumeEntry`).
	 */
	let unknownOutcome = $state(false);
	/** Le client ENVOYÉ avec la création perdue (D4) : `selectedContact` a pu changer pendant le vol. */
	let lostContactId = $state<number | null>(null);
	/**
	 * Story 75-2 (D3) — l'envoi a abouti (création ou modification) : il reste fermé jusqu'au départ
	 * de la page, `goto` n'étant pas attendu ; le `finally` ne remet `submitting` à faux que si faux.
	 */
	let created = $state(false);
	let errorMsg = $state<string>('');
	/** La phrase, suivie du motif du serveur quand il y en a un. */
	const withReason = (text: string, err: unknown) => (isApiError(err) ? `${text} (${err.message})` : text);
	const lineValuesError = (i: number) =>
		i18nMsg('invoice-form-error-line-values', 'Ligne { $line } : valeurs numériques invalides', { line: i + 1 });
	/**
	 * Story 115-4 (#1609) — « Facture émise ailleurs », à la création seulement. La saisie du bloc survit à une case
	 * décochée ; elle ne part que cochée.
	 */
	let externalChecked = $state(false);
	let externalEntry = $state(emptyExternalEntry());
	let retryButton = $state<HTMLElement | null>(null);
	let errorBanner = $state<HTMLElement | null>(null);
	/** La facture affichée est émise ailleurs : saisie avec la case, ou brouillon créé ainsi. */
	const isExternal = $derived(invoice ? !!invoice.external : externalChecked);
	/** La création dont la réponse s'est perdue : *Réessayer* renvoie exactement celle-là. */
	let lostExternal = $state.raw<{ payload: CreateInvoiceRequest; pdf: File | null } | null>(null);
	let externalPhase = $state<'creating' | 'sending-pdf' | null>(null);
	/** Le refus du serveur qui vise le bloc, tant que le bandeau porte son message. */
	let externalRefusal = $state<{ message: string; field: ExternalField; number: string; takenBy: number | null } | null>(null);
	const shownRefusal = $derived(externalRefusal?.message === errorMsg ? externalRefusal : null);
	/** Sous le champ du numéro, tant que le numéro refusé y est. */
	const numberRefusal = $derived(
		shownRefusal?.field === 'number' && shownRefusal.number === externalEntry.number ? shownRefusal.message : undefined,
	);
	/** Un envoi du bloc : le bouton garde alors le curseur, `aria-disabled` au lieu de `disabled`. */
	const sendsExternal = $derived(!invoice && externalChecked);
	let fieldsEl = $state<HTMLElement | null>(null);
	let submitButton = $state<HTMLElement | null>(null);
	let productPickerOpen = $state(false);
	let conflictOpen = $state(false);
	let reloading = $state(false);
	let conflictError = $state<string>('');
	/** Correctif 1828 (D2, D4) — les champs que nomme la fenêtre de conflit ; vide si la relecture a échoué. */
	let conflictDifferences = $state.raw<InvoiceDifference[]>([]);
	/**
	 * Correctif 1828 (D1, D2) — l'avis d'une **modification** : réponse perdue (`lost-reply`, saisie ouverte et
	 * bouton actif : la version protège), facture qui porte déjà la saisie (`already-saved`) ou qui n'est plus un
	 * brouillon (`not-draft`). Ces deux-là figent. Jamais `unknownOutcome`, qui est l'état de la création.
	 */
	let editNotice = $state<'lost-reply' | 'already-saved' | 'not-draft' | null>(null);
	/** Le message que Kesh a joint à une issue inconnue (500, 503) ; rien d'une coupure, d'un délai, d'un 502 ni d'un 504. */
	let lostReplyMessage = $state<string | null>(null);
	let noticeEl = $state<HTMLElement | null>(null);
	/** Plus rien ne s'envoie de ce formulaire : création à vérifier, ou modification close (D7). */
	const closed = $derived(unknownOutcome || editNotice === 'already-saved' || editNotice === 'not-draft');
	/** Aucun geste n'écrit la saisie : formulaire clos, ou modification en cours d'envoi ou de relecture (D8). */
	const frozen = $derived(closed || (!!invoice && submitting));
	/**
	 * Story 70-1b-3 (DP17-bis) — le bouton « Prix du catalogue à cette date » lit les prix : le
	 * formulaire est figé jusqu'à la réponse, réussie ou non.
	 */
	let lectureCatalogue = $state(false);
	/** Le message de la dernière lecture (vide avant tout clic) ; `…Echec` : il s'écrit en rouge. */
	let messageCatalogue = $state('');
	let messageCatalogueEchec = $state(false);
	/** Le bouton « Prix du catalogue à cette date » (`bind:ref`) : le focus y revient après la lecture. */
	let boutonCatalogue = $state<HTMLButtonElement | null>(null);
	/**
	 * Story 75-2 + 1828 + 70-1b-3 — **la** condition de gel de la saisie : `frozen` (formulaire clos, ou
	 * modification en cours d'envoi) ou une lecture des prix du catalogue en cours. Un seul état, pour le `disabled` du `fieldset` et chaque
	 * garde de fonction ; « Annuler » n'y figure pas (une navigation, non une modification).
	 */
	const saisieGelee = $derived(frozen || lectureCatalogue);
	/** Le formulaire est occupé : enregistrement, conflit, rechargement ou saisie gelée. */
	const formulaireOccupe = $derived(submitting || conflictOpen || reloading || saisieGelee);
	/** Au moins une ligne pour laquelle le bouton « Prix du catalogue à cette date » agirait. */
	const uneLigneEligible = $derived(lines.some((l) => estEligiblePrixCatalogue(l)));
	/**
	 * Story 70-1b-3 — les conditions où le bouton est inactif, écrites **une seule fois** : elles
	 * servent au `disabled` du bouton et à la garde de son gestionnaire.
	 */
	const prixCatalogueInactif = $derived(
		formulaireOccupe || !estDateStockable(date) || !uneLigneEligible,
	);
	// Compteur de séquence : garantit qu'un double-click « Recharger » ne laisse
	// qu'une seule réponse écrire dans l'état (la plus récente).
	let reloadSeq = 0;
	// ID de facture pour lequel le chargement initial du contact a été tenté.
	// Scoping sur `invoice.id` (pas un simple boolean) : si une future consommation
	// de ce composant réutilise l'instance avec une autre facture, le flag se
	// réinitialise automatiquement.
	let initialContactInvoiceId = $state<number | null>(null);
	/**
	 * Story 48-13 (#1233, D1) — génération du client affiché. Le chargement initial
	 * du client capture sa valeur ; tout geste qui fixe le client par ailleurs
	 * (choix dans la liste, texte tapé — D10 —, rechargement sur conflit — D2) la
	 * fait avancer, et la réponse tardive du chargement initial, succès ou échec,
	 * est alors jetée sans bruit : elle ne remplace plus le client choisi et ne
	 * réécrit plus le bandeau d'erreur. Non réactif, comme `reloadSeq`.
	 */
	let contactGen = 0;

	// Story 2.6: Invoice settings validation
	let invoiceSettings = $state<InvoiceSettingsResponse | null>(null);

	/**
	 * Story 74-4b (D4) — le compte de produit effectif d'une ligne : le sien, sinon le compte par défaut des
	 * réglages quand ils sont connus ; `null` sinon (la bulle « i » ne paraît pas).
	 */
	function effectiveRevenueAccountId(lineAccountId: number | null | undefined): number | null {
		return lineAccountId ?? invoiceSettings?.defaultRevenueAccountId ?? null;
	}
	let loadingSettings = $state(true);
	let settingsError = $state<string>('');
	let settingsSeq = 0;

	/** Le compte de produit par défaut de la société, résolu pour l'affichage (D9). */
	const defaultRevenueAccount = $derived(
		invoiceSettings?.defaultRevenueAccountId == null
			? undefined
			: accounts.find((a) => a.id === invoiceSettings!.defaultRevenueAccountId)
	);

	/**
	 * Placeholder d'une ligne sans compte (D9/AC6) : nomme le compte cible.
	 *
	 * `null` veut dire « suivre le défaut société », pas « aucun compte ». Un
	 * champ vide laisserait croire à un oubli, et pousserait l'utilisateur à
	 * sélectionner explicitement le défaut « pour être sûr » — cas que 16-1a
	 * D3-bis existe précisément pour absorber. **Affichage seulement : la ligne
	 * reste à `NULL` en base.**
	 */
	const defaultAccountPlaceholder = $derived(
		defaultRevenueAccount
			? i18nMsg('invoice-line-revenue-account-default', '{ $account } (défaut société)', {
					account: `${defaultRevenueAccount.number} — ${defaultRevenueAccount.name}`
				})
			: undefined
	);

	/**
	 * Le compte par défaut de la société est-il lui-même inutilisable ?
	 *
	 * Les lignes à `null` le suivent sans le nommer, donc elles échappent au
	 * contrôle par ligne : le même compte donnait un verdict opposé selon qu'il
	 * était désigné explicitement (marqué) ou implicitement (rien). L'utilisateur
	 * ne découvrait le problème qu'à la **validation**, rejetée par le backend.
	 *
	 * **On signale, on ne bloque pas** (arbitrage Guy, passe 1 de revue) :
	 * enregistrer un brouillon reste permis puisque le backend l'accepte — c'est
	 * la validation qui échouera. Bloquer ici enfermerait l'utilisateur pour un
	 * réglage qui n'est pas forcément de son ressort.
	 */
	const defaultRevenueAccountUnusable = $derived.by(() => {
		if (accountsLoadError || accounts.length === 0 || invoiceSettings === null) return false;
		const id = invoiceSettings.defaultRevenueAccountId;
		if (id == null) return false;
		const acc = accounts.find((a) => a.id === id);
		// **L'exemption `postable` s'applique AUSSI ici.** Le backend accepte un
		// compte par défaut non-postable (16-1a D3-bis / AC8-bis) : l'annoncer
		// « non validable » serait faux. Sans cette exemption, le bandeau
		// contredisait la ligne qui désigne le MÊME compte explicitement, et
		// recréait à l'échelle du formulaire l'incohérence qu'il devait lever.
		// (Passe 2 de revue, Acceptance Auditor.)
		return isAccountUnusable(acc, {
			requiredAccountType: 'Revenue',
			postableExemptAccountId: id
		});
	});

	/**
	 * Numéros (1-based) des lignes dont le compte persisté n'est plus utilisable.
	 *
	 * Règle déléguée à `account-validity`, la MÊME que celle du marqueur affiché
	 * par `AccountAutocomplete` — un blocage sans marqueur, ou l'inverse, serait
	 * pire que rien.
	 */
	const invalidRevenueAccountLines = $derived.by(() => {
		if (accountsLoadError || accounts.length === 0) return [];
		// **NE JAMAIS BLOQUER TANT QUE LES RÉGLAGES SONT INCONNUS.**
		//
		// L'exemption `postable` du compte par défaut (D11) dépend de
		// `invoiceSettings`. Tant qu'il vaut `null` — chargement en cours, ou fetch
		// échoué — l'exemption est absente : une ligne désignant explicitement un
		// défaut société non-postable serait marquée invalide, le bouton
		// désactivé… et `onSubmit`, qui est le seul chemin rafraîchissant les
		// réglages, ne peut plus s'exécuter. L'utilisateur est ENFERMÉ sans
		// message, jusqu'à rechargement de la page.
		//
		// Régression introduite par la passe d'implémentation et attrapée en
		// passe 1 de revue : avant cette story, un échec de réglages ne bloquait
		// rien. Elle violait la règle que ce fichier énonce lui-même — le frontend
		// ne doit jamais bloquer ce que le backend accepte.
		if (invoiceSettings === null) return [];
		const out: number[] = [];
		lines.forEach((l, i) => {
			// Story 49-1c : une ligne de texte n'a aucun compte (contrainte de la 49-1a).
			if (!estChiffree(l) || l.revenueAccountId == null) return;
			const acc = accounts.find((a) => a.id === l.revenueAccountId);
			if (
				isAccountUnusable(acc, {
					requiredAccountType: 'Revenue',
					postableExemptAccountId: invoiceSettings?.defaultRevenueAccountId ?? null
				})
			) {
				out.push(i + 1);
			}
		});
		return out;
	});

	/**
	 * Le message d'AC8, écrit UNE fois.
	 *
	 * Il vivait à trois endroits (validation, bandeau rendu, `title` du bouton) :
	 * un changement de clé ou d'interpolation en désynchronisait deux sur trois.
	 * (DRY relevé en passe 3 de revue — duplication introduite en passe 2 en
	 * ajoutant le bandeau sans factoriser.)
	 */
	const invalidLinesMessage = $derived(
		invalidRevenueAccountLines.length === 0
			? ''
			: i18nMsg(
					'invoice-lines-revenue-account-invalid',
					'Compte de produit invalide sur les lignes suivantes : { $lines }',
					{ lines: invalidRevenueAccountLines.join(', ') }
				)
	);

	// Charge le contact initial en mode édition, une seule fois par facture.
	// `reloadFromServer` prend le relais pour les recharges ultérieures.
	$effect(() => {
		if (!invoice) return;
		if (initialContactInvoiceId === invoice.id) return;
		if (selectedContact && selectedContact.id === invoice.contactId) return;
		initialContactInvoiceId = invoice.id;
		const myGen = ++contactGen;
		getContact(invoice.contactId)
			.then((c) => {
				// Story 48-13 (D1) : l'utilisateur a fixé le client entre-temps.
				if (myGen !== contactGen) return;
				selectedContact = c;
			})
			.catch((err) => {
				if (myGen !== contactGen) return;
				// Rendre l'échec visible : sinon le submit sera bloqué par
				// « Veuillez sélectionner un contact » sans feedback.
				errorMsg = withReason(
					i18nMsg('invoice-form-error-contact-load', 'Impossible de charger le contact — sélectionnez-le manuellement'),
					err,
				);
			});
	});

	// Story 2.6: Load invoice settings on mount to check if accounts are configured
	// F3+F4 MEDIUM FIX: Sequence counter with effect cleanup.
	// F5 HIGH FIX: Revalidate settings before submit to prevent stale data.
	// P10 FIX: Set loadingSettings=true synchronously at effect entry (not inside
	// the async IIFE). The previous code left a microtask window where a stale
	// loadingSettings=false from the prior run could let the user click Submit
	// during the re-fetch.
	$effect(() => {
		const seq = ++settingsSeq;
		loadingSettings = true;

		(async () => {
			try {
				const settings = await getInvoiceSettings();
				if (seq !== settingsSeq) return;
				invoiceSettings = settings;
			} catch (err) {
				// Ignore errors from stale effect runs
				if (seq !== settingsSeq) return;
				settingsError = withReason(
					i18nMsg('invoice-form-error-settings-load', 'Erreur lors du chargement des paramètres de facturation'),
					err,
				);
			} finally {
				// Only the latest effect clears the flag, so a concurrent newer effect
				// keeps loadingSettings=true while it loads. Stale runs leave it alone.
				if (seq === settingsSeq) {
					loadingSettings = false;
				}
			}
		})();
	});

	function onContactSelect(c: ContactResponse) {
		// Story 75-2 (D2) : gelé (issue inconnue ou lecture des prix), aucun geste n'écrit la saisie.
		if (saisieGelee) return;
		// Story 48-13 (D1) : le choix jette la réponse tardive du chargement initial.
		contactGen++;
		selectedContact = c;
		// Efface un éventuel message d'erreur « Impossible de charger le contact
		// initial » dès que l'utilisateur sélectionne manuellement un contact.
		errorMsg = '';
		// #245 : pré-remplissages NON destructifs (garde « seulement si vide »).
		// Le libellé serveur (langue du contact) prime sur le texte libre legacy.
		if (!paymentTerms && (c.defaultPaymentTermsLabel || c.defaultPaymentTerms)) {
			paymentTerms = c.defaultPaymentTermsLabel ?? c.defaultPaymentTerms ?? '';
		}
		if (!dueDate && date && c.defaultPaymentTermsDays != null) {
			dueDate = addDaysIso(date, c.defaultPaymentTermsDays);
		}
	}

	function addFreeLine() {
		if (saisieGelee) return;
		lines.push({
			lineType: 'priced',
			description: '',
			quantity: '1',
			unitPrice: '0.00',
			vatRate: DEFAULT_VAT,
			// v0172 (#882) : valeur provisoire si les taux ne sont pas encore connus.
			_vatPlaceholder: !listeChargee,
			// AC9-bis — site 2/5. `null` = suivre le compte de produit par défaut
			// de la société. Une ligne libre ne vient d'AUCUN article : elle reste
			// à `null` par construction (décision D-B3 de la Story 16-2b).
			revenueAccountId: null,
			// Story 85-4b (AC-4, AC-5) : sans code ; la colonne la propose (compte effectif).
			vatCodeId: null,
			priceType: typeDePrixAEnvoyer(null),
			_uiKey: nextUiKey(),
		});
		requestProposal(lines[lines.length - 1]);
	}

	/**
	 * Story 49-1c (D1, D8) — une ligne de commentaire, en fin de tableau : du texte
	 * seul, sans quantité, prix, taux ni compte (champs vides, jamais envoyés). Son
	 * type ne change plus : on la supprime et on en ajoute une autre.
	 */
	function addCommentLine() {
		if (saisieGelee) return;
		lines.push({
			lineType: 'comment',
			description: '',
			quantity: '',
			unitPrice: '',
			vatRate: '',
			revenueAccountId: null,
			vatCodeId: null,
			priceType: 'net',
			_uiKey: nextUiKey(),
		});
	}

	function onProductSelect(p: ProductResponse) {
		if (saisieGelee) return;
		const prixDuChamp = unitPriceFieldValue(p.unitPrice);
		lines.push({
			lineType: 'priced',
			description: p.name,
			quantity: '1',
			unitPrice: prixDuChamp,
			vatRate: p.vatRate,
			// Story 70-1b-3 (DP17) — le lien ligne → article (`_productId`, posé plus bas avec la
			// 85-4b, qui l'envoie en `productId`) : le bouton « Prix du catalogue à cette date »
			// relit le prix de cet article tant que le prix de la ligne n'a pas été retapé
			// (`_pickedPrice`, la charge du prix tel qu'écrit, jamais envoyée).
			_pickedPrice: unitPricePayload(prixDuChamp),
			// AC9-bis — site 3/5. Le compte de l'article est recopié tel quel
			// (Story 16-2b, #144) ; `null` s'il n'en impose aucun, la ligne suit
			// alors le défaut société.
			//
			// ⚠️ Recopié MÊME s'il est devenu inutilisable (archivé, retypé,
			// non imputable) — décision D-B1. Le sélecteur de ligne l'affiche
			// alors, le marque invalide et bloque l'enregistrement en nommant la
			// ligne. Retomber en silence sur le défaut société CACHERAIT que la
			// fiche produit est à corriger.
			revenueAccountId: p.defaultRevenueAccountId ?? null,
			// Story 85-4b (AC-4, C-4b-4) — ⚠️ le code de l'article n'est JAMAIS recopié sur la ligne :
			// la ligne garde l'article (`_productId`, parti en `productId`) et la colonne demande la
			// proposition au serveur (rang « article », filtré, ou son équivalent pour la méthode).
			vatCodeId: null,
			priceType: typeDePrixAEnvoyer(p.priceType),
			_productId: p.id,
			_uiKey: nextUiKey(),
		});
		requestProposal(lines[lines.length - 1]);
	}

	/**
	 * Story 70-1b-3 (DP17, DP17-bis) — « Prix du catalogue à cette date » : relit, à la date affichée
	 * **au clic**, le prix de chaque article des lignes éligibles (`estEligiblePrixCatalogue`) ; une
	 * lecture par article distinct, sans relance (`retry: false` : une tentative, puis le message).
	 * **Tout ou rien** : une lecture qui échoue ne change aucune ligne. Seul le prix change (ni
	 * description, ni quantité, ni taux, ni compte). Le formulaire est figé pendant la lecture
	 * (`lectureCatalogue`, donc `saisieGelee`) : rien ne peut changer entre le clic et la réponse,
	 * aucune réponse n'est jamais à écarter. L'échec s'écrit dans la zone `role="status"`, jamais
	 * dans un toast ; « Annuler » reste actif : l'échec peut arriver sur une autre page.
	 */
	async function lirePrixCatalogue() {
		if (prixCatalogueInactif) return;
		messageCatalogue = '';
		messageCatalogueEchec = false;
		const dateDuClic = date;
		lectureCatalogue = true;
		try {
			const eligibles = lines.filter((l) => estEligiblePrixCatalogue(l));
			const ids = [...new Set(eligibles.map((l) => l._productId as number))];
			const lus = await Promise.all(ids.map((id) => getProduct(id, dateDuClic, { retry: false })));
			const prixLus = new Map(ids.map((id, k) => [id, lus[k].unitPrice]));
			// Tout se calcule d'abord : une exception ici ne laisse aucune ligne à moitié changée.
			const changements: { cle: string; champ: string; pris: string | null }[] = [];
			for (const l of eligibles) {
				const rendu = prixLus.get(l._productId as number) as string;
				if (!new Big(rendu).eq(new Big(l._pickedPrice as string))) {
					const champ = unitPriceFieldValue(rendu);
					changements.push({ cle: l._uiKey, champ, pris: unitPricePayload(champ) });
				}
			}
			for (const c of changements) {
				const ligne = lines.find((l) => l._uiKey === c.cle);
				if (ligne) {
					ligne.unitPrice = c.champ;
					ligne._pickedPrice = c.pris;
				}
			}
			const n = changements.length;
			const dateAffichee = formatSwissDate(dateDuClic);
			// Deux clés plates : le dictionnaire du serveur est pré-résolu sans arguments, un sélecteur
			// Fluent y serait figé sur sa branche `other`.
			messageCatalogue =
				n === 0
					? i18nMsg('invoice-catalog-prices-none', 'Aucune ligne à mettre à jour')
					: n === 1
						? i18nMsg('invoice-catalog-prices-updated-one', '1 ligne mise à jour au { $date }', {
								date: dateAffichee,
							})
						: i18nMsg(
								'invoice-catalog-prices-updated-other',
								'{ $count } lignes mises à jour au { $date }',
								{ count: n, date: dateAffichee },
							);
		} catch {
			messageCatalogueEchec = true;
			messageCatalogue = i18nMsg(
				'invoice-catalog-prices-failed',
				"Impossible de lire les prix du catalogue : aucune ligne n’a été modifiée. Cliquez de nouveau pour réessayer.",
			);
		} finally {
			lectureCatalogue = false;
			// Le bouton cliqué était inactif pendant la lecture : sans cela le focus tombe sur `body`.
			// Composant parti pendant la lecture (« Annuler ») : la référence vaut `null`.
			await tick();
			boutonCatalogue?.focus();
		}
	}

	/**
	 * Supprime la ligne `i`. Refusé comme un déplacement pendant un envoi, une modale de conflit
	 * ou un rechargement : la charge envoyée et l'écran ne doivent pas diverger (revue P1 de la 49-2).
	 */
	function removeLine(i: number) {
		if (formulaireOccupe) return;
		lines.splice(i, 1);
	}

	/**
	 * Entrée maintenue sur ↑ ou ↓ répète le clic : la ligne ferait l'aller-retour entre les deux
	 * bornes quand le focus bascule (revue P1 de la 49-2, L8). Une répétition de touche n'active rien.
	 */
	function ignorerRepetition(e: KeyboardEvent) {
		if (e.repeat) e.preventDefault();
	}

	/** Annonce aux lecteurs d'écran du dernier déplacement (zone `aria-live`, Story 49-2, D5). */
	let moveStatus = $state('');

	/**
	 * Story 49-2 (D4, D5, D6, D7) — échange la ligne `i` avec sa voisine (`sens` : -1 la monte,
	 * 1 la descend). L'ordre de `lines` est celui qui part au serveur (position = rang) : le
	 * réordonnancement voyage avec l'enregistrement du brouillon. Le bandeau d'erreur est
	 * effacé (il pouvait nommer une ligne par son ancien rang) ; le focus revient sur le même
	 * bouton de la ligne déplacée, ou sur l'autre si celui-ci est devenu désactivé.
	 */
	async function moveLine(i: number, sens: -1 | 1) {
		if (formulaireOccupe) return;
		const cible = i + sens;
		if (i < 0 || i >= lines.length || cible < 0 || cible >= lines.length) return;
		const key = lines[i]._uiKey;
		lines = deplacerLigne(lines, i, sens);
		errorMsg = '';
		// Vidée puis reposée : un second déplacement vers la même position est ré-annoncé.
		moveStatus = '';
		await tick();
		moveStatus = i18nMsg('invoice-lines-moved-status', 'Ligne déplacée en position { $position } sur { $total }', {
			position: cible + 1,
			total: lines.length,
		});
		const bouton = (move: 'up' | 'down') =>
			document.querySelector<HTMLButtonElement>(`button[data-line-key="${key}"][data-move="${move}"]`);
		const meme = bouton(sens === -1 ? 'up' : 'down');
		const autre = bouton(sens === -1 ? 'down' : 'up');
		(meme && !meme.disabled ? meme : autre)?.focus();
	}

	// Story 36-3b (D4, C-36-3b-5) — les totaux lisent la charge du prix, non la saisie
	// brute : « 1'250 » compte 1250, une ligne au prix ambigu ou illisible compte 0.
	function lineTotal(l: LineState): string {
		return computeLineTotal(l.quantity, unitPricePayload(l.unitPrice) ?? '0');
	}

	// Story 85-4b (AC-6) : le « Total HT » d'une seule ligne de pied est remplacé par le pied
	// commun (`piedDeSaisie`, plus bas), qui somme les mêmes montants de ligne (`lineTotal`).

	// Miroirs backend (`crates/kesh-api/src/routes/limits.rs` et invoices.rs).
	const MAX_LINE_TOTAL = '1000000000000'; // 10¹²
	const MAX_LINES = 200;
	// =========================================================================
	// Story 85-4b (AC-3 à AC-7) — la colonne *Code* des lignes, la proposition, le pied. Le
	// statut TVA et les codes à la date de la facture sont tenus par `VatEntry` (le même que
	// l'écran d'écriture, réemployé : C-4b-16) ; la règle de la proposition est dans
	// `invoice-vat-code.ts`, le pied dans `document-footer.ts`.
	// =========================================================================

	/** Les lectures TVA en vol (statut, codes, propositions) : l'envoi les attend (AC-4). */
	const inflight = new Set<Promise<void>>();
	function trackInflight(p: Promise<unknown>) {
		const done = p.then(
			() => undefined,
			() => undefined,
		);
		inflight.add(done);
		void done.finally(() => inflight.delete(done));
	}
	/** Statut TVA et codes à la date de la facture ; `vat.status` est passable en prop (C-4b-16). */
	const vat = new VatEntry(trackInflight);
	/** Une ligne chiffrée porte déjà un code. */
	const carriesCode = $derived(lines.some((l) => estChiffree(l) && l.vatCodeId !== null));
	/** Les codes à la date, chargés pour la date du champ. */
	const codesAJour = $derived(vat.codes.etat === 'loaded' && vat.codes.date === date);
	/** Les codes qu'une ligne de vente peut porter (AC-1) : la seule liste du sélecteur. */
	const codesDeLaVente = $derived(vat.codes.etat === 'loaded' ? codesDeVente(vat.codes.liste) : []);
	/**
	 * La colonne *Code* (AC-3) : le prédicat partagé `showVatCodeField`, la liste des codes de la
	 * date reçue — en vol ou en échec, aucune colonne et aucun appel (AC-4), sauf une ligne qui
	 * porte déjà un code (on doit le voir).
	 */
	const showVatColumn = $derived(
		carriesCode ||
			(vat.codes.etat === 'loaded' &&
				showVatCodeField({
					carriesCode,
					hasActiveCode: vat.codes.liste.some((c) => c.active),
					registration: vat.registration,
				})),
	);
	/**
	 * Story 85-6b2 (AC-1, C-6b-10) — la proposition de la case d'autoliquidation par le miroir de la
	 * règle du serveur, recalculée à chaque changement de lignes, de code ou de client ; `null` tant
	 * que la liste des codes ou le contact ne sont pas résolus (un code de ligne absent de la liste
	 * compris). L'attribut ne dépend pas de la date : la liste reçue, quelle que soit sa date, suffit.
	 */
	const proposeeParLeMiroir = $derived.by((): boolean | null => {
		if (vat.codes.etat !== 'loaded') return null;
		const identifiants = lines
			.filter((l) => estChiffree(l) && l.vatCodeId !== null)
			.map((l) => l.vatCodeId as number);
		const codes = codesDesLignes(identifiants, vat.codes.liste);
		if (codes === null) return null;
		// À la création, un client non choisi est résolu (pays et numéro inconnus) ; à l'édition,
		// le contact se relit après coup (ou se recharge après un conflit) : non résolu tant qu'il
		// manque.
		if (invoice && !selectedContact) return null;
		return proposerAutoliquidation(
			codes,
			selectedContact?.addressStructured?.country ?? null,
			selectedContact?.vatNumber ?? null,
		);
	});
	/** La proposition affichée : le miroir, sinon celle du serveur (`false` à la création). */
	const autoliquidationProposee = $derived(proposeeParLeMiroir ?? invoice?.reverseChargeProposed ?? false);
	const autoliquidationCochee = $derived(choixAutoliquidation ?? autoliquidationProposee);

	/** Toucher la case pose un choix ; aucun geste pendant le gel de la saisie (75-2). */
	function onReverseChargeChange(e: Event) {
		const champ = e.currentTarget as HTMLInputElement;
		if (saisieGelee) {
			champ.checked = autoliquidationCochee;
			return;
		}
		choixAutoliquidation = champ.checked;
	}

	/** « Revenir à la proposition » : la case suit de nouveau la proposition. */
	function revenirALaProposition() {
		if (saisieGelee) return;
		choixAutoliquidation = null;
	}

	/** Le statut de la date du champ, s'il est reçu (sinon celui d'une date d'avant : ignoré). */
	const statusNow = $derived(
		vat.statusState === 'ok' && vat.status !== null && vat.status.date === date ? vat.status : null,
	);
	/** La méthode de l'année à la date, passée au sélecteur. */
	const vatMethod = $derived(statusNow?.subject ? (statusNow.setting?.method ?? null) : null);

	// La garde de date est ici, non dans `VatEntry` (AC-3) : `estDateStockable` refuse le vide et
	// l'année à moitié tapée (`0002-…`) d'un champ `type=date`. L'effet ne lit que `date`.
	$effect(() => {
		const d = date;
		untrack(() => {
			if (estDateStockable(d)) vat.loadStatus(d);
		});
	});
	// Les codes : dès que la société peut coder à cette date (inscrite, illisible) ou qu'une ligne
	// porte un code ; jamais pour une société non inscrite sans code porté.
	$effect(() => {
		const d = date;
		const besoin = vat.registration === 'registered' || vat.registration === 'unknown' || carriesCode;
		untrack(() => {
			if (besoin && estDateStockable(d)) vat.loadCodes(d);
		});
	});

	/** Le taux d'une ligne codée, à la forme de la locale ; illisible : tel quel (jamais d'exception au rendu). */
	function tauxAffiche(v: string): string {
		try {
			return libelleTaux(v, i18nLocale());
		} catch {
			return v;
		}
	}

	/** Le taux d'un code à la date, pour une ligne (`tauxDuCodeALaDate`) ; `libre` sans code. */
	function tauxDeLigneCodee(l: LineState) {
		return tauxDuCodeALaDate(l.vatCodeId, codesDeLaVente);
	}

	// AC-5 : une ligne codée prend le taux de son code à la date de la facture (le serveur le
	// remplace de même) — sauf une catégorie sans taux à cette date (champ saisissable) ou une
	// liste non chargée (le taux de la ligne reste). Un changement de date change ce taux, et le
	// montant de la ligne : le pied suit, sans message.
	$effect(() => {
		if (!codesAJour) return;
		for (const l of lines) {
			if (!estChiffree(l) || l.vatCodeId === null) continue;
			const t = tauxDeLigneCodee(l);
			if (t.etat === 'du-code' && l.vatRate !== t.taux) l.vatRate = t.taux;
		}
	});

	/** Une ligne dont le code est choisi ou relu n'est jamais touchée par une proposition. */
	function estProposable(l: LineState): boolean {
		return estChiffree(l) && l._codeSource !== 'chosen' && l._codeSource !== 'read';
	}

	/**
	 * Demande la proposition de la ligne `l` (AC-4) : contexte de vente, compte de produit
	 * **effectif** (le sien, sinon celui des réglages ; omis s'il est inconnu, le serveur prend
	 * celui des réglages), article de la ligne. Colonne non rendue, date illisible ou codes de la
	 * date non reçus : aucun appel.
	 */
	function requestProposal(l: LineState | undefined) {
		if (!l || !estProposable(l)) return;
		const key = l._uiKey;
		if (!showVatColumn || !codesAJour || !estDateStockable(date)) {
			vat.cancel(key);
			return;
		}
		const d = date;
		vat.propose(
			key,
			effectiveRevenueAccountId(l.revenueAccountId),
			d,
			(r) => onProposal(key, d, r),
			{ context: 'sale_document', ...(l._productId !== undefined ? { productId: l._productId } : {}) },
		);
	}

	/** Une réponse de proposition : placée, non posée, ou rien (AC-4, C-4b-11). */
	function onProposal(key: string, d: string, r: VatCodeProposal | null) {
		if (closed || d !== untrack(() => date)) return;
		const l = lines.find((x) => x._uiKey === key);
		if (!l || !estProposable(l)) return;
		const decision = decisionDeProposition(r, codesDeLaVente, l.vatRate);
		if (decision.genre === 'placer') {
			l.vatCodeId = decision.vatCodeId;
			l._codeSource = 'proposed';
			l._provenance = decision.provenance;
			l._propositionNonPosee = null;
		} else {
			if (l._codeSource === 'proposed') {
				l.vatCodeId = null;
				l._codeSource = undefined;
				l._provenance = null;
			}
			l._propositionNonPosee =
				decision.genre === 'non-posee' ? { vatCodeId: decision.vatCodeId, rate: decision.rate } : null;
		}
	}

	/** Le choix de l'utilisateur (sélecteur, « Appliquer ») : jamais remplacé par une proposition. */
	function chooseCode(l: LineState, codeId: number | null) {
		if (saisieGelee) return;
		vat.cancel(l._uiKey);
		l.vatCodeId = codeId;
		l._codeSource = 'chosen';
		l._provenance = null;
		l._propositionNonPosee = null;
		// Story 80-5c : le taux d'une ligne de loyer sans code est éteint ; retirer le code qu'on vient de
		// choisir rend donc le taux enregistré, que le serveur exige.
		const enregistree = deLoyer && codeId === null ? invoice?.lines[lines.indexOf(l)] : undefined;
		if (enregistree) l.vatRate = enregistree.vatRate;
	}

	// À l'arrivée des codes d'une date (ouverture, changement de date, colonne qui apparaît) : les
	// lignes sans code ou au code proposé sont (re)proposées ; un code choisi ou relu ne bouge pas.
	$effect(() => {
		const pret = showVatColumn && codesAJour;
		void date;
		untrack(() => {
			if (!pret) return;
			for (const l of lines) requestProposal(l);
		});
	});

	/** Le compte de la ligne a changé : sa proposition se redemande (AC-4). */
	function onRevenueAccountChange(l: LineState, id: number | null) {
		if (saisieGelee) return;
		l.revenueAccountId = id;
		requestProposal(l);
	}

	// Story 36-3b (V1-1) — colonnes du tableau des lignes (description, quantité, prix,
	// TVA, compte, total, action) : la rangée du refus du prix les couvre toutes.
	// Story 85-4b (AC-5) : **dérivé** de la visibilité de la colonne *Code* (7 ou 8), chaque
	// `colspan` du tableau le lit.
	const LINE_TABLE_COLUMNS = $derived(7 + (showVatColumn ? 1 : 0));

	/**
	 * Story 85-4b (AC-6, AC-7) — le pied pendant la saisie, par le miroir frontal : la règle de la
	 * pièce (un brouillon relu garde la sienne, une facture neuve `per_rate`), l'arrondi aux
	 * 5 centimes du réglage. Une ligne au taux illisible (champ vide) compte à 0.
	 */
	const piedDeSaisie = $derived.by(() => {
		const lisible = (v: string) => {
			try {
				new Big(v);
				return true;
			} catch {
				return false;
			}
		};
		const r = piedDesLignes(
			lines.filter(estChiffree).map((l) => ({
				montant: lineTotal(l),
				taux: lisible(l.vatRate) ? l.vatRate : '0',
				typePrix: l.priceType,
			})),
			!invoice && isExternal ? externalEntry.vatRounding : (invoice?.vatRounding ?? REGLE_D_ARRONDI_PIECE_NEUVE),
			// Story 115-4 (AC3) : l'original n'a pas été arrondi par Kesh.
			isExternal ? { fige: '0' } : { calcule: invoiceSettings?.roundTo5Centimes ?? false },
		);
		return r.ok ? r.pied : null;
	});

	/** Story 115-4 (AC3) — l'original face au calcul de Kesh ; `null` pour une facture ordinaire. */
	const externalComparison = $derived.by(() => {
		if (!isExternal) return null;
		const original = invoice?.external ?? {
			totalInclVat: originalAmount(externalEntry.totalInclVat),
			vatTotal: originalAmount(externalEntry.vatTotal),
		};
		// Le pied compte à 0 une ligne qu'il ne sait pas lire : ici, il n'y a alors rien à comparer.
		const readable = (v: string) => {
			try {
				return new Big(v) !== null;
			} catch {
				return false;
			}
		};
		const complete = lines
			.filter(estChiffree)
			.every((l) => unitPricePayload(l.unitPrice) !== null && readable(l.quantity) && readable(l.vatRate));
		return compareWithOriginal(original, complete ? piedDeSaisie : null);
	});

	/**
	 * Story 36-3b (D1, D3) — le prix de la ligne `i` (0-based), lu comme le montant d'une
	 * écriture : la charge d'une saisie claire, ou le refus qui nomme la ligne (ambigu,
	 * illisible ; le vide garde son message d'avant la story). Partagé par
	 * `validateClient` et par la construction de la charge après l'attente des réglages
	 * (D5), qui nomme ainsi la ligne en cause sans repli inatteignable (revue P1, B2).
	 */
	function readLineUnitPrice(
		i: number,
		raw: string,
	): { ok: true; payload: string } | { ok: false; message: string } {
		const lecture = readJournalAmount(raw);
		if (lecture.kind === 'clear') return { ok: true, payload: lecture.payload };
		if (lecture.kind === 'ambiguous') {
			return {
				ok: false,
				message: i18nMsg(
					'invoice-line-unit-price-ambiguous-error',
					"Ligne { $line } : prix unitaire ambigu — écrivez 1'250 pour mille deux cent cinquante francs, ou 1.2500 pour un franc vingt-cinq.",
					{ line: i + 1 },
				),
			};
		}
		if (lecture.kind === 'unreadable') {
			return {
				ok: false,
				message: i18nMsg(
					'invoice-line-unit-price-unreadable-error',
					"Ligne { $line } : prix unitaire illisible — chiffres, apostrophe des milliers (1'250), point ou virgule décimale, quatre décimales au plus.",
					{ line: i + 1 },
				),
			};
		}
		return { ok: false, message: lineValuesError(i) };
	}

	/** Story 115-4 (AC2) — le défaut du bloc « Facture émise ailleurs », s'il part avec la facture. */
	const externalProblem = () => (!invoice && externalChecked ? checkExternalEntry(externalEntry) : null);

	function validateClient(): string | null {
		// Le bloc est en tête du formulaire : ses défauts se disent d'abord.
		const problem = externalProblem();
		if (problem) return problem.message;
		// D4 (v0190-correction) : avant tout, le client montré doit être celui qui part.
		if (contactUnresolved) return contactUnresolvedMessage();
		if (!selectedContact) return i18nMsg('invoice-error-contact-required', 'Veuillez sélectionner un contact');
		if (!date) return i18nMsg('invoice-form-error-date-required', 'La date est obligatoire');
		// #245 : comparaison lexicographique valide sur ISO YYYY-MM-DD.
		if (dueDate && dueDate < date) {
			return i18nMsg('invoice-form-error-due-before-date', "L'échéance ne peut pas être antérieure à la date de la facture");
		}
		if (lines.length === 0) return i18nMsg('invoice-error-no-lines', 'Une facture doit contenir au moins une ligne');
		if (lines.length > MAX_LINES) {
			return i18nMsg('invoice-form-error-too-many-lines', 'Une facture doit contenir au plus { $max } lignes', { max: MAX_LINES });
		}
		// Story 16-1b (T5/AC8) — blocage GLOBAL nommant TOUTES les lignes fautives.
		//
		// Volontairement placé AVANT la boucle par ligne : celle-ci `return` à la
		// première erreur, ce qui obligerait l'utilisateur à corriger ligne par
		// ligne en re-soumettant à chaque fois. La persistance est un
		// `createInvoice`/`updateInvoice` UNIQUE portant toutes les lignes — le
		// grain « enregistrer les lignes saines et pas les autres » n'existe pas,
		// donc le message doit donner l'état complet d'un seul coup (même geste que
		// 16-1a D6).
		if (invalidRevenueAccountLines.length > 0) {
			return invalidLinesMessage;
		}
		for (let i = 0; i < lines.length; i++) {
			const l = lines[i];
			// Story 49-1c (AC3) : une ligne de texte n'exige que son texte — ni quantité,
			// ni prix, ni taux actif.
			if (!estChiffree(l)) {
				if (!l.description.trim()) {
					return i18nMsg(
						'invoice-line-comment-required-error',
						'Ligne { $line } : le texte du commentaire est obligatoire',
						{ line: i + 1 },
					);
				}
				continue;
			}
			if (!l.description.trim()) return i18nMsg('invoice-form-error-line-description', 'Ligne { $line } : description requise', { line: i + 1 });
			// Story 36-3b (D1, D3) — le prix se lit avant la quantité (C-36-3b-9).
			const lecturePrix = readLineUnitPrice(i, l.unitPrice);
			if (!lecturePrix.ok) return lecturePrix.message;
			try {
				const qty = new Big(l.quantity);
				// Défense : la grammaire n'admet aucun signe, `price.lt(0)` est inatteignable.
				const price = new Big(lecturePrix.payload);
				if (qty.lte(0)) return i18nMsg('invoice-form-error-line-quantity', 'Ligne { $line } : quantité > 0', { line: i + 1 });
				if (price.lt(0)) return i18nMsg('invoice-form-error-line-price', 'Ligne { $line } : prix unitaire ≥ 0', { line: i + 1 });
				if (qty.times(price).gt(MAX_LINE_TOTAL)) {
					return i18nMsg('invoice-form-error-line-total', 'Ligne { $line } : total de ligne trop élevé', { line: i + 1 });
				}
			} catch {
				return lineValuesError(i);
			}
			// Story tva1-2b (#395, AC-2) : le taux se juge à la date de la facture, sur la liste
			// de CETTE date seulement (`listeAJour`, validation P8, L-2) — liste éventuellement
			// vide. v0172 (#882) : le refus dit quoi faire ; « invalide » ne reste que pour une
			// valeur vide.
			// Story 85-4b (AC-5) : le taux d'une ligne CODÉE ne se juge plus ici — il vient du code, le
			// serveur le contrôle (85-4a AC-5, AC-7) ; celui d'une ligne sans code, toujours.
			if (l.vatCodeId === null && listeAJour && !vatOptions.includes(l.vatRate)) {
				if (horsDateRates.has(l.vatRate) && taux.date !== null) {
					return i18nMsg(
						'invoice-line-vat-rate-not-valid-at-date-error',
						'Ligne { $line } : le taux de TVA { $rate } % n’est pas en vigueur au { $date }. Choisissez un taux valide à cette date.',
						// Le taux au séparateur de la langue (« 7,7 » en français), décision du mainteneur
						// pour la release des Epics 81 à 83.
						{ line: i + 1, rate: formatSwissRate(l.vatRate, i18nLocale()), date: formatSwissDate(taux.date) },
					);
				}
				return i18nMsg('invoice-form-error-line-vat-rate', 'Ligne { $line } : taux TVA invalide', { line: i + 1 });
			}
		}
		return null;
	}

	/**
	 * Story 71-4 (#1191, D4) — le message du bandeau tel que `validateClient` l'a posé ;
	 * `null` sinon. Tant que le bandeau porte encore ce message, l'effet ci-dessous le
	 * recalcule à chaque correction : `null` le retire, un autre message le remplace. Un
	 * refus du serveur (ou un bandeau effacé, ou un autre message) ne l'égale jamais : il
	 * reste tel quel jusqu'à l'envoi suivant.
	 */
	let clientErrorShown = $state<string | null>(null);
	$effect(() => {
		if (clientErrorShown === null || errorMsg !== clientErrorShown) return;
		const fresh = validateClient();
		if (fresh === clientErrorShown) return;
		errorMsg = fresh ?? '';
		clientErrorShown = fresh;
	});
	/** Pose un bandeau né d'un contrôle du client (recalculé à la correction, D4). */
	function showClientError(message: string) {
		errorMsg = message;
		clientErrorShown = message;
	}
	/** Le champ du bloc que nomme le bandeau : contrôle du client, ou refus du serveur. */
	const invalidExternalField = $derived.by((): ExternalField | null => {
		if (errorMsg === '') return null;
		if (shownRefusal) return shownRefusal.field;
		const problem = externalProblem();
		return problem?.message === errorMsg ? problem.field : null;
	});
	function focusExternalField(field: ExternalField | null) {
		if (field) void tick().then(() => document.getElementById(EXTERNAL_FIELD_IDS[field])?.focus());
	}

	async function onSubmit(e: Event) {
		e.preventDefault();
		// Story 89-8 (D1-bis) : rien ne part tant que les comptes ne sont pas chargés
		// (Entrée comprise). Sans message : le motif est sous le champ.
		if (!accountsLoaded) return;
		// Bloquer toute soumission pendant que la modale de conflit est ouverte :
		// l'utilisateur doit d'abord trancher (recharger ou annuler) avant de
		// re-soumettre, sinon on relancerait avec une version toujours périmée.
		// Notifier visiblement — Enter dans un input du formulaire passe ici.
		// *Recharger* en cours : la version fraîche est peut-être posée avant le client, rien ne part d'un tel mélange.
		if (conflictOpen || reloading) {
			notifyError(i18nMsg('invoice-form-error-conflict-first', "Veuillez d'abord résoudre le conflit de version avant de ré-enregistrer"));
			return;
		}
		// Story 75-2 (D2, D3) : issue inconnue ou envoi abouti — rien ne repart, avant tout `await`. Correctif 1828
		// (D7) : ni une modification déjà enregistrée, ni celle d'une facture qui n'est plus un brouillon. Ni pendant une lecture des prix (70-1b-3).
		if (closed || lectureCatalogue || created) return;
		// Positionner submitting EN PREMIER pour fermer la fenêtre de double-submit
		// (clics rapides avant que la propagation $state n'atteigne le disabled du bouton).
		if (submitting) return;
		submitting = true;
		errorMsg = '';
		const err = validateClient();
		if (err) {
			showClientError(err);
			focusExternalField(invalidExternalField);
			submitting = false;
			return;
		}

		// F5 HIGH FIX: Revalidate settings before submit to catch stale data.
		// If settings were modified since mount, re-fetch to ensure account IDs still exist.
		try {
			const freshSettings = await getInvoiceSettings();
			// Only check account IDs (the two fields that gate invoice creation).
			// String fields (format, journal, template) can be normalized server-side without affecting functionality.
			// Si les réglages n'ont jamais pu être chargés, il n'y a rien à comparer :
			// `invoiceSettings?.X` vaut `undefined`, et `number !== undefined` est
			// TOUJOURS vrai — tout submit retournait donc « Rechargez la page »,
			// quel que soit le contenu réel. L'enfermement que la passe 1 croyait
			// avoir levé survivait ici, simplement plus bruyant.
			// (Passe 2 de revue, Acceptance Auditor.)
			if (invoiceSettings !== null &&
			   (freshSettings.defaultReceivableAccountId !== invoiceSettings.defaultReceivableAccountId ||
			    freshSettings.defaultRevenueAccountId !== invoiceSettings.defaultRevenueAccountId)) {
				errorMsg = i18nMsg('invoice-form-error-settings-changed', 'Les paramètres de facturation ont changé. Rechargez la page et réessayez.');
				reopenAfterRefusal();
				return;
			}
			// Settings validated successfully — update to fresh values for use in invoice creation.
			invoiceSettings = freshSettings;
		} catch (err) {
			errorMsg = withReason(
				i18nMsg('invoice-form-error-settings-check', 'Impossible de valider les paramètres de facturation'),
				err,
			);
			reopenAfterRefusal();
			return;
		}
		// v0190-correction, D4 (revue P2, F2) — le champ client est resté éditable pendant
		// l'attente des réglages : un texte tapé alors arrête l'envoi, comme le prix
		// retapé ci-dessous (36-3b).
		if (contactUnresolved) {
			showClientError(contactUnresolvedMessage());
			reopenAfterRefusal();
			return;
		}
		// Story 36-3b (D5, C-36-3b-7) — la charge porte le prix normalisé (« 1'250 » →
		// `1250`), relu APRÈS l'attente des réglages : un prix retapé pendant cette
		// attente, ambigu, illisible ou vide, arrête l'envoi au lieu de partir brut (ou
		// `null`). Une boucle à sortie anticipée, pour que chaque ligne envoyée porte un
		// `unitPrice: string` (validation P1, V1-6) ; le bandeau nomme la ligne dont le
		// prix est en cause (revue P1, B2). La quantité et la description retapées
		// pendant l'attente ne sont pas revalidées ici (hors périmètre, #1190 ; le
		// serveur les juge).
		// Story 85-4b (AC-4) : l'envoi attend les propositions en vol (patron de l'écran d'écriture) —
		// le code affiché est celui qui part (C-4b-10).
		if (inflight.size > 0) await Promise.all([...inflight]);
		// Story 115-4 (AC2) : un fichier choisi pendant l'attente vient d'être contrôlé, un champ a pu changer.
		const problem = externalProblem();
		if (problem) {
			showClientError(problem.message);
			focusExternalField(problem.field);
			submitting = false;
			return;
		}
		// Story 49-1c (D5) : chaque ligne part par `ligneAEnvoyer` — une ligne de texte
		// sans aucun montant, une ligne chiffrée avec son prix relu ici.
		const payloadLines: CreateInvoiceLineRequest[] = [];
		for (let i = 0; i < lines.length; i++) {
			if (!estChiffree(lines[i])) {
				payloadLines.push(ligneAEnvoyer(lines[i]));
				continue;
			}
			const prix = readLineUnitPrice(i, lines[i].unitPrice);
			if (!prix.ok) {
				showClientError(prix.message);
				reopenAfterRefusal();
				return;
			}
			payloadLines.push(ligneAEnvoyer({ ...lines[i], unitPrice: prix.payload }));
		}
		// Story 75-2 (D3, V2-4) : `payload` se construit avant le `try` — le `catch` de la création
		// en lit `contactId` (le client ENVOYÉ, D4). `selectedContact` est non nul ici (`validateClient`).
		const payload: CreateInvoiceRequest = {
			contactId: selectedContact!.id,
			date,
			dueDate: dueDate || null,
			paymentTerms: paymentTerms.trim() || null,
			projectId,
			lines: payloadLines,
			// Story 85-6b2 (AC-1) : `null` tant que la case n'est pas touchée.
			reverseCharge: choixAutoliquidation,
		};
		if (!invoice && externalChecked) {
			await sendExternal({ payload: { ...payload, external: externalRequest(externalEntry) }, pdf: externalEntry.pdf });
			return;
		}
		// Story 75-2 (D3) : le `try` ne couvre que l'appel d'écriture ; `notifySuccess` et `goto`
		// en sortent, pour qu'une exception levée là ne se lise pas « issue inconnue ».
		let savedId = 0;
		// Correctif 1828 : l'envoi exact d'une modification, que la relecture compare.
		const edited: UpdateInvoiceRequest | null = invoice ? { ...payload, version: invoice.version } : null;
		editNotice = null;
		conflictDifferences = [];
		try {
			let saved: InvoiceResponse;
			if (invoice && edited) {
				saved = await updateInvoice(invoice.id, edited);
			} else {
				saved = await createInvoice(payload);
			}
			savedId = saved.id;
			keepWarnings(saved);
			created = true;
		} catch (err) {
			if (invoice && edited) {
				await refuseEdit(invoice.id, edited, err);
			} else if (!isApiError(err) || isSettlementOutcomeUnknown(err)) {
				// Story 75-2 (D2, D4, D5) : la facture a peut-être été créée. Ni message ni
				// notification (l'avis suffit), aucune relecture automatique : l'utilisateur juge.
				lostContactId = payload.contactId;
				unknownOutcome = true;
			} else {
				showServerRefusal(err);
			}
		} finally {
			// Après un succès l'envoi reste fermé (D3) : `goto` n'est pas attendu.
			if (!created) submitting = false;
		}
		if (created) {
			// Un lancer synchrone ici est consigné, il ne rouvre rien (D3, V2-1).
			try {
				notifySuccess(
					invoice
						? i18nMsg('invoice-updated-success', 'Facture modifiée')
						: i18nMsg('invoice-created-success', 'Facture créée'),
				);
				// Review P5 : rediriger vers la vue détail pour exposer le bouton
				// « Valider » aux comptables/admins (Scope §9 — validation depuis
				// l'écran d'édition après sauvegarde draft).
				// Correctif 1828 (AC 12) : parti pendant l'envoi d'une modification, l'utilisateur n'y est pas ramené.
				if (!(edited && destroyed)) goto(`/invoices/${savedId}`);
			} catch (err) {
				console.error('InvoiceForm : sortie du succès', err);
			}
		}
	}

	/**
	 * Story 85-4b (AC-8, C-4b-5) : les avertissements de la réponse sont retenus pour la fiche (`goto` les
	 * perdrait) ; elle les prend et les affiche. L'avertissement de pays porte le pays de l'adresse du client (le
	 * formulaire le connaît).
	 */
	function keepWarnings(saved: InvoiceResponse) {
		const pays = selectedContact?.addressStructured?.country ?? null;
		retenir(
			clePiece('invoice', saved.id),
			(saved.warnings ?? []).map((w) =>
				w.code === 'VAT_CODE_COUNTRY_MISMATCH' && pays ? { ...w, country: pays } : w,
			),
		);
	}

	/**
	 * Correctif 1828 (D1, D2) — la modification n'a pas abouti. Réponse perdue : l'avis, sans gel ni relecture.
	 * Conflit de version, ou transition refusée : la facture relue dit ce qu'il en est, et rien d'elle n'est
	 * adopté — seul *Recharger* remplace la saisie et sa version. Tout autre refus se montre tel quel.
	 */
	async function refuseEdit(id: number, sent: UpdateInvoiceRequest, err: unknown) {
		const refusal = isApiError(err) && !isSettlementOutcomeUnknown(err) ? err : null;
		const conflict = refusal?.code === 'OPTIMISTIC_LOCK_CONFLICT';
		let stored: InvoiceResponse | null = null;
		let differences: InvoiceDifference[] | null = null;
		// `ILLEGAL_STATE_TRANSITION` dit aussi qu'un compte analytique est archivé : seul le statut relu tranche.
		if (!destroyed && (conflict || refusal?.code === 'ILLEGAL_STATE_TRANSITION')) {
			try {
				stored = await getInvoice(id, { retry: false });
				differences = invoiceDifferences(stored, sent);
			} catch {
				// Relecture en échec : la fenêtre sans noms, ou le refus.
			}
		}
		if (destroyed) {
			// Plus de formulaire où le montrer, mais l'utilisateur doit savoir ce qu'il est advenu de son envoi.
			notifyError(
				refusal
					? refusal.message
					: i18nMsg(
							'invoice-form-edit-lost-reply-left',
							'La réponse de Kesh n’est pas arrivée : la modification de la facture est peut-être enregistrée. Ouvrez la facture pour le vérifier.',
						),
			);
			return;
		}
		// Le formulaire se rouvre avant tout déplacement du curseur : un champ figé ne le recevrait pas.
		submitting = false;
		if (refusal === null) {
			lostReplyMessage = isApiError(err) && !isUnknownOutcome(err) ? err.message : null;
			showEditNotice('lost-reply');
		} else if (stored && stored.status !== 'draft') {
			showEditNotice('not-draft');
		} else if (conflict && differences?.length === 0) {
			showEditNotice('already-saved');
		} else if (conflict) {
			// Sans relecture, la liste reste celle que l'envoi a vidée.
			if (differences) conflictDifferences = differences;
			conflictOpen = true;
		} else {
			showServerRefusal(refusal);
			if (!namesRefusedLine(refusal)) focusBanner();
		}
	}

	/** L'avis d'une modification, en tête du formulaire ; l'envoi a fait perdre le curseur, il y va. */
	function showEditNotice(notice: NonNullable<typeof editNotice>) {
		editNotice = notice;
		void tick().then(() => noticeEl?.focus());
	}

	/** Le curseur au bandeau d'erreur, une fois le formulaire rouvert et rendu. */
	function focusBanner() {
		void tick().then(() => errorBanner?.focus());
	}

	/**
	 * Un refus d'avant l'envoi : le formulaire se rouvre ; à la modification, les champs figés ont perdu le curseur, et
	 * la page quittée ne montre plus le bandeau.
	 */
	function reopenAfterRefusal() {
		submitting = false;
		if (!invoice) return;
		if (destroyed) notifyError(errorMsg);
		else focusBanner();
	}

	/** Correctif 1828 (D4, D5) — les champs que nomme la fenêtre, jamais leurs valeurs. */
	const conflictFields = $derived(conflictDifferences.map(differenceLabel).join(', '));
	function differenceLabel(d: InvoiceDifference): string {
		switch (d.field) {
			case 'contact':
				return i18nMsg('invoice-form-contact', 'Contact');
			case 'date':
				return i18nMsg('invoice-form-date', 'Date');
			case 'dueDate':
				return i18nMsg('invoice-form-due-date', 'Échéance');
			case 'paymentTerms':
				return i18nMsg('invoice-form-payment-terms', 'Conditions de paiement');
			case 'reverseCharge':
				return i18nMsg('invoice-field-reverse-charge', 'Autoliquidation par le preneur');
			case 'project':
				// Le libellé de la fiche : celui du formulaire porte « (optionnel) ».
				return i18nMsg('invoice-detail-project-label', 'Compte analytique');
			case 'lines':
				if (d.ranks === null) return i18nMsg('invoice-form-lines-title', 'Lignes');
				if (d.ranks.length === 1) return i18nMsg('invoice-conflict-line', 'Ligne { $line }', { line: d.ranks[0] });
				return i18nMsg('invoice-conflict-lines', 'Lignes { $lines }', {
					lines: new Intl.ListFormat(i18nLocale(), { type: 'conjunction' }).format(d.ranks.map(String)),
				});
		}
	}

	/** Un refus du serveur, montré tel quel. */
	function showServerRefusal(err: ApiError) {
		errorMsg = err.message;
		notifyError(err.message);
		focusCodeOfRefusedLine(err.code, err.details);
	}

	/**
	 * Story 115-4 (AC4 à AC7) — enregistre une facture émise ailleurs : la création, puis son PDF, puis sa page. La
	 * création se répète sans risque : le serveur reconnaît la même demande et rend la facture d'alors.
	 */
	async function sendExternal(sent: { payload: CreateInvoiceRequest; pdf: File | null }) {
		submitting = true;
		errorMsg = '';
		// La saisie se fige : le curseur qui s'y trouve se perdrait.
		if (fieldsEl?.contains(document.activeElement)) submitButton?.focus();
		externalPhase = 'creating';
		let saved: InvoiceResponse;
		try {
			saved = await createInvoice(sent.payload);
			// Un corps coupé se lit `undefined` : la facture existe peut-être, comme après une réponse perdue.
			if (typeof saved?.id !== 'number') throw new Error('réponse de création illisible');
		} catch (err) {
			externalPhase = null;
			submitting = false;
			if (isSettlementOutcomeUnknown(err) || !isApiError(err)) {
				lostExternal = sent;
				unknownOutcome = true;
				void tick().then(() => retryButton?.focus());
				return;
			}
			lostExternal = null;
			unknownOutcome = false;
			refuseExternal(err);
			return;
		}
		// La facture existe : l'envoi reste fermé jusqu'au départ de la page.
		created = true;
		keepWarnings(saved);
		const hadPdf = !!saved.alreadyRecorded && !!saved.pdfFrozenAt;
		const pdfLost = sent.pdf !== null && !hadPdf && !(await sendOriginalPdf(saved.id, sent.pdf));
		if (saved.alreadyRecorded) {
			notifySuccess(
				i18nMsg('invoices-external-already-recorded', 'Cette facture était déjà enregistrée.'),
				hadPdf && sent.pdf !== null
					? i18nMsg(
							'invoices-external-already-has-pdf',
							'Elle a déjà un PDF ; celui que vous avez choisi n’a pas été envoyé.',
						)
					: undefined,
			);
		} else if (!pdfLost) {
			notifySuccess(i18nMsg('invoices-external-created', 'Facture créée'));
		}
		// Parti pendant l'envoi, l'utilisateur n'est pas ramené ici.
		if (!destroyed) goto(`/invoices/${saved.id}`, { state: { focusTitle: true } });
	}

	/** Joint le PDF d'origine ; `false` s'il n'est pas joint, ce que dit alors une notification. */
	async function sendOriginalPdf(invoiceId: number, pdf: File): Promise<boolean> {
		externalPhase = 'sending-pdf';
		let reason: string | undefined;
		try {
			await attachOriginalPdf(invoiceId, pdf, false);
			return true;
		} catch (err) {
			if (!isSettlementOutcomeUnknown(err)) {
				reason = errorMessageOf(err);
			} else {
				// Le PDF a pu arriver : la facture relue fait foi. Illisible, sa page dira elle-même ce qu'il en est.
				try {
					if ((await getInvoice(invoiceId)).pdfFrozenAt) return true;
				} catch {
					return true;
				}
			}
		}
		notifyError(
			i18nMsg('invoices-external-pdf-not-attached', 'La facture est enregistrée, mais son PDF n’a pas été joint.'),
			reason,
		);
		return false;
	}

	/** Un refus de la création : dans le bandeau, le curseur sur le champ du bloc en cause. */
	function refuseExternal(err: ApiError) {
		const field = refusedField(err.code);
		if (field === null) {
			showServerRefusal(err);
			// La saisie figée pendant l'envoi a perdu le curseur.
			if (!namesRefusedLine(err)) focusBanner();
			return;
		}
		errorMsg = mismatchTextWhileEntering(err.code, err.details) ?? err.message;
		const takenBy = err.details?.invoiceId;
		externalRefusal = {
			message: errorMsg,
			field,
			number: externalEntry.number,
			takenBy: typeof takenBy === 'number' ? takenBy : null,
		};
		focusExternalField(field);
	}

	/** *Réessayer* : la même demande, telle qu'elle est partie. */
	function retryExternal() {
		if (lostExternal && !submitting) void sendExternal(lostExternal);
	}

	const submitLabel = $derived.by(() => {
		if (externalPhase === 'creating' || (invoice && submitting)) return i18nMsg('invoices-external-saving', 'Enregistrement…');
		if (externalPhase === 'sending-pdf') return i18nMsg('invoices-external-sending-pdf', 'Envoi du PDF…');
		return invoice
			? i18nMsg('common-save', 'Enregistrer')
			: i18nMsg('invoice-form-create-button', 'Créer la facture');
	});

	/**
	 * Story 85-4b (AC-9) — un refus d'enregistrement qui nomme une ligne par son code
	 * (`VAT_CODE_NOT_FOUND`, `VAT_SALE_CODE_EXPECTED`, `details.line` 1-based) : le focus va au
	 * code de cette ligne, après le rendu du bandeau.
	 */
	const REFUS_DU_CODE_DE_LIGNE = ['VAT_CODE_NOT_FOUND', 'VAT_SALE_CODE_EXPECTED'];
	const namesRefusedLine = (err: Pick<ApiError, 'code' | 'details'>) =>
		REFUS_DU_CODE_DE_LIGNE.includes(err.code) && typeof err.details?.line === 'number';
	function focusCodeOfRefusedLine(code: string, details: Record<string, unknown> | undefined) {
		const ligne = details?.line;
		if (!namesRefusedLine({ code, details }) || typeof ligne !== 'number') return;
		void tick().then(() => document.getElementById(`invoice-line-${ligne - 1}-vat-code`)?.focus());
	}

	/** Story 75-2 (D2) — « J'ai vérifié, elle n'existe pas » : lève le gel, rien n'est envoyé ni vidé. */
	function resumeEntry() {
		unknownOutcome = false;
		lostContactId = null;
	}

	async function reloadFromServer() {
		if (!invoice) return;
		// Refuser le reload si un submit est en vol : éviter qu'un PUT stale
		// atterrisse APRÈS que `invoice = fresh` ait refresh à v+n.
		if (submitting) {
			conflictError = i18nMsg('invoice-form-error-saving', 'Enregistrement en cours — réessayez dans un instant');
			return;
		}
		const seq = ++reloadSeq;
		// Story 48-13 (D2) : défensif — le client rechargé du serveur prime sur une
		// réponse tardive du chargement initial. Inatteignable par l'interface (un
		// envoi exige un client, donc un choix qui a déjà avancé la génération).
		contactGen++;
		reloading = true;
		conflictError = '';
		try {
			const fresh = await getInvoice(invoice.id);
			if (seq !== reloadSeq) return; // réponse périmée (double-click)
			invoice = fresh;
			date = fresh.date;
			dueDate = fresh.dueDate ?? '';
			paymentTerms = fresh.paymentTerms ?? '';
			projectId = fresh.projectId ?? null;
			// Story 85-6b2 (AC-1, M16) : le choix de la case reprend la valeur du serveur — sans quoi
			// le choix local périmé repartirait au `PUT` suivant, à la version fraîche.
			choixAutoliquidation = fresh.reverseCharge ?? null;
			// AC9-bis (16-1a) — site 4/5, LE PLUS DANGEREUX : il n'est atteint qu'après
			// un conflit de version. Story 49-1c (D5) : la relecture passe par le même
			// `ligneDepuisReponse` que l'ouverture du brouillon — un champ (compte, type)
			// ne peut plus manquer à l'un des deux sites seulement.
			// Story 85-4b (AC-4) : les propositions en vol des anciennes lignes sont périmées.
			vat.reset();
			lines = fresh.lines.map((l) => ligneDepuisReponse(l, nextUiKey()));
			// Story 70-1b-3 : le message du bouton « Prix du catalogue » parlait des anciennes lignes.
			messageCatalogue = '';
			messageCatalogueEchec = false;
			// Await explicite + fallback UI si le contact devient indisponible.
			// FK RESTRICT en DB garantit qu'un contact référencé existe toujours,
			// mais une race théorique (archivage pendant la requête) peut rendre
			// `getContact` échoué — on préfère un état clair à un contact stale.
			if (fresh.contactId && fresh.contactId > 0) {
				try {
					const c = await getContact(fresh.contactId);
					if (seq !== reloadSeq) return;
					selectedContact = c;
				} catch {
					if (seq !== reloadSeq) return;
					selectedContact = null;
				}
			} else {
				selectedContact = null;
			}
			if (seq !== reloadSeq) return;
			errorMsg = '';
			conflictOpen = false;
			notifySuccess(i18nMsg('invoice-form-reloaded', 'Facture rechargée'));
		} catch (err) {
			if (seq !== reloadSeq) return;
			// Modale reste ouverte avec un message d'erreur local (pas de toast silencieux).
			if (isApiError(err)) {
				conflictError = err.message;
				notifyError(err.message);
			} else {
				conflictError = i18nMsg('invoice-form-error-reload', 'Erreur lors du rechargement');
				notifyError(conflictError);
			}
		} finally {
			if (seq === reloadSeq) reloading = false;
		}
	}
</script>

<form onsubmit={onSubmit} class="space-y-6">
	{#if errorMsg}
		<!-- `data-testid` : l'E2E ne vise pas un libellé traduit (garde KF-043). -->
		<div
			class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
			data-testid="invoice-form-error"
			role="alert"
			tabindex="-1"
			bind:this={errorBanner}
		>
			{errorMsg}{#if shownRefusal?.takenBy}
				<!-- Dans une autre fenêtre : la saisie reste ici. -->
				<a
					class="ml-1 font-medium underline"
					href="/invoices/{shownRefusal.takenBy}"
					target="_blank"
					rel="noopener"
					data-testid="invoice-external-taken-link"
				>{i18nMsg('invoices-external-taken-link', 'Ouvrir la facture qui porte ce numéro')}</a>
			{/if}
		</div>
	{/if}

	{#if editNotice !== null}
		<!-- Correctif 1828 — l'avis d'une modification, à la place du bandeau d'erreur ; le lien s'ouvre dans un nouvel
		     onglet, la saisie reste. `role="alert"` est porté par l'avis. -->
		<div tabindex="-1" bind:this={noticeEl} data-testid="invoice-edit-notice">
			{#if editNotice === 'lost-reply'}
				<SupplierInvoiceNotice
					testid="invoice-edit-lost-reply"
					text={i18nMsg(
						'invoice-form-edit-lost-reply',
						'La réponse de Kesh n’est pas arrivée. Votre modification est peut-être enregistrée. Enregistrez de nouveau, avant de changer autre chose : Kesh vous dira si elle l’est.',
					)}
				>
					{#if lostReplyMessage}
						<p data-testid="invoice-edit-lost-reply-server">{lostReplyMessage}</p>
					{/if}
				</SupplierInvoiceNotice>
			{:else}
				<SupplierInvoiceNotice
					testid="invoice-edit-{editNotice}"
					text={editNotice === 'already-saved'
						? i18nMsg(
								'invoice-form-edit-already-saved',
								'La facture porte déjà ces valeurs : votre modification est enregistrée.',
							)
						: i18nMsg(
								'invoice-form-edit-not-draft',
								'Cette facture n’est plus un brouillon : elle ne se modifie plus ici.',
							)}
					link={{
						href: `/invoices/${invoice?.id}`,
						label: i18nMsg('invoice-form-edit-notice-link', 'Ouvrir la facture'),
						testid: `invoice-edit-${editNotice}-link`,
					}}
				/>
			{/if}
		</div>
	{/if}

	{#if invoiceSettings && (!invoiceSettings.defaultReceivableAccountId || !invoiceSettings.defaultRevenueAccountId)}
		<div class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm text-warning" data-testid="invoice-config-warning">
			{i18nMsg('config-incomplete-title', 'Configuration incomplète')} —
			<a href="/settings/invoicing" class="underline font-medium">{i18nMsg('config-incomplete-link', 'Configurez les comptes de facturation')}</a>
		</div>
	{/if}

	<!-- Story 86-4b (AC-1) — l'avis de méthode : sur le statut de la date du champ (`statusNow`), jamais
	     `vat.status` brut, qui garde la date d'avant pendant une lecture (mutation M9). -->
	<VatMethodNotice status={statusNow} kind="sale" />

	{#if deLoyer && invoice?.leaseId}
		<!-- Story 80-5c (AC-15) — pourquoi presque tout est éteint, et comment refaire la facture. Le lien
		     s'ouvre dans un nouvel onglet : le prix en cours de saisie reste. -->
		<div class="rounded-md border border-border bg-muted/50 px-3 py-2 text-sm" data-testid="invoice-lease-note">
			{i18nMsg(
				'invoice-lease-note',
				'Cette facture vient des « Loyers du mois ». Seuls le texte et le prix des lignes se modifient ; le reste vient de la fiche de bail. Elle ne suit pas les changements faits ensuite sur la fiche : pour la refaire, un administrateur la supprime, puis vous préparez de nouveau les loyers du mois.',
			)}
			<LeaseLink
				leaseId={invoice.leaseId}
				label={i18nMsg('invoice-lease-note-link', 'Ouvrir la fiche de bail')}
				data-testid="invoice-lease-note-link"
			/>
		</div>
	{/if}

	<!-- L'étape de l'envoi, dite une fois chacune ; hors du `fieldset`, qui se fige. -->
	<p class="sr-only" role="status" data-testid="invoice-form-sending-status">{externalPhase === null && !(invoice && submitting) ? '' : submitLabel}</p>

	<!-- Story 75-2 (D2) — UN `<fieldset disabled>` enveloppe les champs et les lignes : figé après une
	     issue inconnue, sans rien vider (comme `JournalEntryForm`). L'avis, son bouton de reprise et
	     « Annuler » sont hors du fieldset, donc actifs. Correctif 1828 (D8) : figé aussi pendant l'envoi et la
	     relecture d'une modification — ce qui s'y taperait ne serait pas parti. Atténué : un champ inactif doit en avoir l'air. -->
	<fieldset
		bind:this={fieldsEl}
		class="m-0 min-w-0 space-y-6 border-0 p-0 disabled:opacity-60"
		disabled={saisieGelee || externalPhase !== null}
		data-testid="invoice-fields"
	>
	<!-- Story 115-4 (#1609) — « Facture émise ailleurs » : la case et le bloc à la création, l'original en lecture
	     à la modification. -->
	{#if invoice}
		<ExternalInvoiceDraft {invoice} />
	{:else}
		<div class="space-y-3">
			<label class="flex items-center gap-2 text-sm font-medium" for="invoice-external">
				<input
					id="invoice-external"
					type="checkbox"
					bind:checked={externalChecked}
					data-testid="invoice-external"
				/>
				{externalTitle()}
			</label>
			{#if externalChecked}
				<ExternalInvoiceFields bind:entry={externalEntry} invalid={invalidExternalField} {numberRefusal} onChecking={trackInflight} />
			{/if}
		</div>
	{/if}
	<div class="grid grid-cols-1 gap-4 md:grid-cols-2">
		<div>
			<label class="mb-1 block text-sm font-medium" for="invoice-contact">{i18nMsg('invoice-form-contact', 'Contact')}</label>
			<ContactPicker
				id="invoice-contact"
				disabled={deLoyer}
				selected={selectedContact}
				onSelect={onContactSelect}
				keepDraftOnBlur
				onDraftChange={onContactDraftChange}
			/>
		</div>
		<div>
			<label class="mb-1 block text-sm font-medium" for="invoice-date">{i18nMsg('invoice-form-date', 'Date')}</label>
			<Input id="invoice-date" type="date" bind:value={date} disabled={deLoyer} />
			<!-- Story 87-1b (AC-6, site 2) : le statut de la date du champ seulement (`statusNow`,
			     garde `estDateStockable` de 85-4b) ; aucune requête de plus. -->
			<div class="mt-1">
				<VatReceivedNotice piece="sale" status={statusNow} />
			</div>
		</div>
		<div>
			<label class="mb-1 block text-sm font-medium" for="invoice-due-date">{i18nMsg('invoice-form-due-date', 'Échéance')}</label>
			<Input id="invoice-due-date" type="date" bind:value={dueDate} disabled={deLoyer} />
		</div>
		<div>
			<label class="mb-1 block text-sm font-medium" for="invoice-payment-terms">
				{i18nMsg('invoice-form-payment-terms', 'Conditions de paiement')}
			</label>
			<Input
				id="invoice-payment-terms"
				type="text"
				bind:value={paymentTerms}
				disabled={deLoyer}
				placeholder={i18nMsg('invoice-form-payment-terms-placeholder', 'ex. 30 jours net')}
			/>
		</div>
		<!-- Story 85-6b2 (AC-1, C-6b2-3) — la case « autoliquidation par le preneur », à côté des
		     conditions de paiement : toujours présente (jamais conditionnée à la colonne *Code*), dans
		     le `fieldset` gelé. Proposée par le miroir ; l'utilisateur décide dans les deux sens. -->
		<div class="md:self-end" data-testid="invoice-reverse-charge-block">
			<label class="flex items-center gap-2 text-sm font-medium" for="invoice-reverse-charge">
				<input
					id="invoice-reverse-charge"
					type="checkbox"
					checked={autoliquidationCochee}
					disabled={deLoyer}
					onchange={onReverseChargeChange}
					data-testid="invoice-reverse-charge"
				/>
				{i18nMsg('invoice-field-reverse-charge', 'Autoliquidation par le preneur')}
			</label>
			{#if noteProposeeVisible(choixAutoliquidation, autoliquidationProposee)}
				<p class="mt-1 text-xs text-text-muted" data-testid="invoice-reverse-charge-proposed">
					{i18nMsg('invoice-field-reverse-charge-proposed', 'Proposée d’après le code et le client.')}
				</p>
			{/if}
			{#if !deLoyer && lienRetourVisible(choixAutoliquidation, autoliquidationProposee)}
				<Button
					type="button"
					variant="link"
					size="sm"
					class="h-auto p-0 text-xs"
					onclick={revenirALaProposition}
					data-testid="invoice-reverse-charge-reset"
				>
					{i18nMsg('invoice-field-reverse-charge-reset', 'Revenir à la proposition')}
				</Button>
			{/if}
		</div>
		{#if showProjectField}
			<div>
				<label class="mb-1 block text-sm font-medium" for="invoice-project">
					{i18nMsg('invoice-field-project', 'Compte analytique (optionnel)')}
				</label>
				<!-- Arbre 2 niveaux (racines + sous-projets indentés), pattern 19-3. -->
				<select
					id="invoice-project"
					bind:value={projectId}
					disabled={deLoyer}
					data-testid="invoice-project"
					class="w-full h-9 rounded-md border border-input bg-background px-2 text-sm"
				>
					<option value={null}>{i18nMsg('invoice-project-none', '— Aucun')}</option>
					{#if projectId !== null && !projects.some((p) => p.id === projectId)}
						<!-- Tag hors liste : projet archivé (liste chargée) ou liste
						     indisponible (échec réseau) — libellé neutre dans ce cas.
						     Valeur préservée au round-trip (grandfathering backend). -->
						<option value={projectId}>
							{projectsLoaded
								? i18nMsg('invoice-project-archived', 'Compte analytique archivé')
								: i18nMsg('invoice-project-current', 'Compte analytique actuel')}
						</option>
					{/if}
					{#each projects.filter((p) => p.parentId === null) as root (root.id)}
						<option value={root.id}>{root.code} — {root.name}</option>
						{#each projects.filter((c) => c.parentId === root.id) as child (child.id)}
							<option value={child.id}>&nbsp;&nbsp;↳ {child.code} — {child.name}</option>
						{/each}
					{/each}
				</select>
			</div>
		{/if}
	</div>

	<div>
		<h2 class="mb-2 text-lg font-semibold">{i18nMsg('invoice-form-lines-title', 'Lignes')}</h2>

		{#if settingsError}
			<!--
				`settingsError` était affecté mais rendu NULLE PART : un échec de
				chargement des réglages restait entièrement muet. Inoffensif avant
				cette story ; depuis, il conditionne l'exemption `postable` du compte
				par défaut, donc il doit être visible. (Passe 1 de revue.)
			-->
			<p class="mb-2 text-sm text-destructive" role="alert" data-testid="invoice-settings-error">
				{settingsError}
			</p>
		{/if}

		{#if invalidRevenueAccountLines.length > 0}
			<!--
				AC8 exige que le message NOMME toutes les lignes fautives. Il ne
				vivait que dans le `title` du bouton — or un bouton `disabled` porte
				`pointer-events-none` : le tooltip natif ne s'affiche jamais, et
				l'élément n'est pas focusable. Le seul porteur du message était donc
				inatteignable au clavier comme au lecteur d'écran. (Passe 2 de revue.)
			-->
			<p class="mb-2 text-sm text-destructive" role="alert" data-testid="invoice-lines-invalid-error">
				{invalidLinesMessage}
			</p>
		{/if}

		{#if defaultRevenueAccountUnusable}
			<!--
				Signaler sans bloquer : le brouillon reste enregistrable (le backend
				l'accepte), c'est la VALIDATION qui échouera. Sans cet avertissement,
				les lignes suivant le défaut société n'affichaient rien et l'erreur
				n'apparaissait qu'à la validation.
			-->
			<p class="mb-2 text-sm text-destructive" role="alert" data-testid="invoice-default-account-warning">
				{i18nMsg(
					'invoice-default-revenue-account-unusable',
					"Le compte de produit par défaut de la société n'est plus utilisable (archivé, non imputable ou de type inattendu). Les lignes qui le suivent ne pourront pas être validées — corrigez-le dans Administration → Facturation, ou choisissez un compte sur chaque ligne."
				)}
			</p>
		{/if}

		<!-- Story 49-2 (D2) — la cellule d'actions d'une ligne, écrite une fois : monter, descendre,
		     supprimer. Rendue par la rangée de texte comme par la rangée chiffrée. -->
		{#snippet actionsDeLigne(line: LineState, i: number)}
			{@const verrouille = formulaireOccupe}
			<div class="flex gap-0.5">
				<Button
					type="button"
					variant="ghost"
					size="sm"
					onclick={() => moveLine(i, -1)}
					onkeydown={ignorerRepetition}
					disabled={i === 0 || verrouille}
					aria-label={i18nMsg('invoice-line-move-up', 'Monter la ligne { $n }', { n: i + 1 })}
					title={i18nMsg('invoice-line-move-up', 'Monter la ligne { $n }', { n: i + 1 })}
					data-line-key={line._uiKey}
					data-move="up"
				>
					<ArrowUp class="h-4 w-4" aria-hidden="true" />
				</Button>
				<Button
					type="button"
					variant="ghost"
					size="sm"
					onclick={() => moveLine(i, 1)}
					onkeydown={ignorerRepetition}
					disabled={i === lines.length - 1 || verrouille}
					aria-label={i18nMsg('invoice-line-move-down', 'Descendre la ligne { $n }', { n: i + 1 })}
					title={i18nMsg('invoice-line-move-down', 'Descendre la ligne { $n }', { n: i + 1 })}
					data-line-key={line._uiKey}
					data-move="down"
				>
					<ArrowDown class="h-4 w-4" aria-hidden="true" />
				</Button>
				<Button
					type="button"
					variant="ghost"
					size="sm"
					onclick={() => removeLine(i)}
					disabled={lines.length <= 1 || verrouille}
					aria-label={i18nMsg('invoice-line-remove', 'Supprimer la ligne { $n }', { n: i + 1 })}
					data-testid="invoice-line-remove-{i}"
				>
					<Trash2 class="h-4 w-4" aria-hidden="true" />
				</Button>
			</div>
		{/snippet}

		<!-- Annonce du dernier déplacement (D5) : toujours dans le DOM, hors du tableau. -->
		<div
			class="sr-only"
			aria-live="polite"
			aria-atomic="true"
			data-testid="invoice-lines-move-status"
		>
			{moveStatus}
		</div>

		<table class="w-full border-collapse text-sm" data-testid="invoice-lines-table">
			<thead>
				<tr class="border-b border-border text-left">
					<th class="py-2 pr-2">{i18nMsg('invoice-line-description', 'Description')}</th>
					<th class="py-2 pr-2 w-24">{i18nMsg('invoice-line-quantity', 'Quantité')}</th>
					<th class="py-2 pr-2 w-32">{i18nMsg('invoice-line-unit-price', 'Prix unitaire')}</th>
					{#if showVatColumn}
						<th class="py-2 pr-2 w-64">{i18nMsg('invoice-line-col-vat-code', 'Code TVA')}</th>
					{/if}
					<th class="py-2 pr-2 w-28">{i18nMsg('invoice-line-vat-rate', 'TVA %')}</th>
					<th class="py-2 pr-2 w-56">
						{i18nMsg('invoice-line-col-revenue-account', 'Compte de produit')}
					</th>
					<th class="py-2 pr-2 w-32 text-right">{i18nMsg('invoice-line-total', 'Total')}</th>
					<th class="py-2 w-28"></th>
				</tr>
			</thead>
			<tbody>
				{#each lines as line, i (line._uiKey)}
					{#if estLigneDeTexte(line.lineType)}
						<!-- Story 49-1c (D7) — une ligne de texte : un champ multiligne qui
						     couvre les colonnes de la description au total, sans quantité, prix,
						     taux, compte ni total ; la cellule de suppression reste. -->
						<tr class="border-b border-border align-top" data-testid="invoice-line-comment-row">
							<td class="py-2 pr-2" colspan={LINE_TABLE_COLUMNS - 1}>
								{#if line.lineType === 'heading'}
									<!-- Story 120-3 (#1465) : un titre de section n'est pas un commentaire. Le serveur
									     refuse encore ce type : la ligne se lit, la phrase dit de la supprimer. -->
									<textarea
										rows="2"
										readonly
										value={line.description}
										aria-label={i18nMsg('invoice-line-heading-aria', 'Titre de section — ligne { $n }', {
											n: i + 1,
										})}
										aria-describedby="invoice-line-{i}-heading-hint"
										data-testid="invoice-line-heading"
										class="border-input bg-muted w-full rounded-md border px-3 py-2 text-sm"
									></textarea>
									<p
										id="invoice-line-{i}-heading-hint"
										class="mt-1 text-xs text-destructive"
										data-testid="invoice-line-heading-unsupported"
									>
										{i18nMsg(
											'invoice-line-heading-unsupported',
											'Kesh ne sait pas encore enregistrer un titre de section : supprimez cette ligne.',
										)}
									</p>
								{:else}
									<textarea
										rows="2"
										bind:value={line.description}
										placeholder={i18nMsg(
											'invoice-line-comment-placeholder',
											'Texte imprimé sur toute la largeur de la facture, sans montant',
										)}
										aria-label={i18nMsg('invoice-line-comment-aria', 'Commentaire — ligne { $n }', {
											n: i + 1,
										})}
										data-testid="invoice-line-comment"
										class="border-input bg-background w-full rounded-md border px-3 py-2 text-sm"
									></textarea>
								{/if}
							</td>
							<td class="py-2">{#if !deLoyer}{@render actionsDeLigne(line, i)}{/if}</td>
						</tr>
					{:else}
					<tr class="border-b border-border align-top">
						<td class="py-2 pr-2">
							<!-- Story 120-3 (#2047) : l'en-tête de colonne ne nomme pas un champ. -->
							<Input
								type="text"
								bind:value={line.description}
								aria-label={i18nMsg('invoice-line-description-label', 'Description, ligne { $n }', { n: i + 1 })}
							/>
						</td>
						<td class="py-2 pr-2">
							<Input
								type="text"
								inputmode="decimal"
								bind:value={line.quantity}
								disabled={deLoyer}
								aria-label={i18nMsg('invoice-line-quantity-label', 'Quantité, ligne { $n }', { n: i + 1 })}
							/>
						</td>
						<td class="py-2 pr-2">
							<Input
								type="text"
								inputmode="decimal"
								bind:value={line.unitPrice}
								class={unitPriceProblem(line.unitPrice) ? 'border-destructive' : undefined}
								aria-label={i18nMsg('invoice-line-unit-price-label', 'Prix unitaire, ligne { $n }', { n: i + 1 })}
							/>
						</td>
						{#if showVatColumn}
							<td class="py-2 pr-2 align-top">
								<!-- Story 85-4b (AC-1, AC-4, AC-5) — le sélecteur unique de 81-1d : les codes
								     d'une vente seulement, la provenance d'un code proposé. -->
								<VatCodeSelect
									idPrefix="invoice-line-{i}"
									value={line.vatCodeId}
									stored={line._codeSource === 'read' ? line.vatCodeId : null}
									codes={codesDeLaVente}
									accountType="Revenue"
									method={vatMethod}
									jurisdiction={JURIDICTION_SUISSE}
									provenance={line._codeSource === 'proposed' ? (line._provenance ?? null) : null}
									disabled={saisieGelee || champsVerrouilles(invoice, line).code}
									label={i18nMsg('invoice-line-vat-code-label', 'Code TVA, ligne { $n }', { n: i + 1 })}
									onchoose={(codeId) => chooseCode(line, codeId)}
								/>
							</td>
						{/if}
						<td class="py-2 pr-2">
							{#if line.vatCodeId !== null && tauxDeLigneCodee(line).etat !== 'sans-taux'}
								<!-- Story 85-4b (AC-5, C-4b-2) : le taux d'une ligne codée vient du code, en
								     lecture ; changer de taux, c'est changer de code. -->
								<span
									class="inline-block pt-2 tabular-nums"
									data-testid="invoice-line-vat-rate-from-code"
								>
									{tauxAffiche(line.vatRate)}
								</span>
							{:else}
							<select
								bind:value={line.vatRate}
								disabled={!listeChargee || deLoyer}
								aria-label={i18nMsg('invoice-line-vat-rate-label', 'Taux TVA')}
								aria-describedby={horsDateRates.has(line.vatRate) && taux.date !== null
									? `invoice-line-${i}-vat-hint`
									: undefined}
								data-testid="invoice-line-vat-rate"
								class="h-9 w-full rounded-md border border-border bg-background px-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
							>
								<!-- Story 85-4b (AC-18) : chaque option à la forme de la locale. -->
								{#each vatOptions as v (v)}
									<option value={v}>{libelleTaux(v, i18nLocale())}</option>
								{/each}
								<!-- v0172 (#882), tva1-2b (#395, AC-2) : le taux de la ligne, hors de la
								     liste de la date, reste affiché, marqué à la date de la liste. -->
								{#if horsDateRates.has(line.vatRate)}
									<option value={line.vatRate}>
										{libelleTauxHorsDate(line.vatRate, taux.date, i18nLocale())}
									</option>
								{/if}
							</select>
							<!-- Revue P1 (M-1) : la marque du `<select>` fermé est tronquée par la
							     largeur de la colonne ; la même phrase, lisible en entier, sous le champ. -->
							{#if horsDateRates.has(line.vatRate) && taux.date !== null}
								<p
									id="invoice-line-{i}-vat-hint"
									class="mt-1 text-xs text-destructive"
									data-testid="invoice-line-vat-hint"
								>
									{libelleTauxHorsDate(line.vatRate, taux.date, i18nLocale())}
								</p>
							{/if}
							{/if}
						</td>
						<td class="py-2 pr-2">
							<!--
								`markInvalid` suit la même condition que le blocage : tant que
								les réglages sont inconnus, l'exemption `postable` du défaut
								société l'est aussi, donc ni le marqueur ni le blocage ne
								peuvent se prononcer. La passe 1 n'avait désarmé que le
								blocage — le champ criait « Compte invalide » pendant que le
								bouton restait actif, soit l'incohérence que
								`account-validity.ts` déclare pire que l'absence de
								fonctionnalité. (Passe 2 de revue, convergence 2 lentilles.)
							-->
							<!-- Story 74-4b (D4) — la bulle « i » du compte effectif (choisi, sinon le défaut des
							     réglages), à droite du champ (même enveloppe que le formulaire d'écriture), liens en
							     nouvel onglet : la saisie reste. -->
							<div class="flex items-start gap-1">
								<div class="min-w-0 flex-1">
									<AccountAutocomplete
										{accounts}
										value={line.revenueAccountId ?? null}
										loadError={accountsLoadError}
										onRetry={() => void loadAccounts()}
										allowClear
										disabled={deLoyer}
										markInvalid={invoiceSettings !== null}
										requiredAccountType="Revenue"
										postableExemptAccountId={invoiceSettings?.defaultRevenueAccountId ?? null}
										placeholder={defaultAccountPlaceholder}
										ariaLabel={`${i18nMsg('invoice-line-col-revenue-account', 'Compte de produit')} — ${i18nMsg('invoice-line-aria-line', 'ligne { $n }', { n: i + 1 })}`}
										onSelect={(id) => {
											// Story 75-2 (D2) : gelé (issue inconnue ou lecture des prix), le choix d'un compte n'écrit rien.
											// Story 85-4b (AC-4) : le compte changé redemande la proposition.
											onRevenueAccountChange(line, id);
										}}
									/>
								</div>
								{#if effectiveRevenueAccountId(line.revenueAccountId) !== null}
									{@const effectiveAccountId = effectiveRevenueAccountId(line.revenueAccountId)}
									{@const acc = accounts.find((a) => a.id === effectiveAccountId)}
									<span class="pt-1.5">
										<AccountInfo
											accountId={effectiveAccountId}
											number={acc?.number}
											name={acc?.name}
											{date}
											newTab
											testId="invoice-line-account-info-{i}"
										/>
									</span>
								{/if}
							</div>
						</td>
						<td class="py-2 pr-2 text-right font-mono">
							{formatInvoiceTotal(lineTotal(line))}
						</td>
						<td class="py-2">{#if !deLoyer}{@render actionsDeLigne(line, i)}{/if}</td>
					</tr>
					<!-- Story 85-4b (AC-4, C-4b-11) — une proposition dont le taux diffère de celui de la
					     ligne n'est pas posée : elle se montre ici, « Appliquer » la pose comme choisie. -->
					{#if showVatColumn && line._propositionNonPosee && line.vatCodeId === null}
						{@const prop = line._propositionNonPosee}
						{@const codeProp = codesDeLaVente.find((c) => c.id === prop.vatCodeId)}
						<tr>
							<td
								colspan={LINE_TABLE_COLUMNS}
								class="pb-2 text-xs text-warning"
								data-testid="invoice-line-vat-proposal-not-applied-{i}"
							>
								{i18nMsg(
									'invoice-line-vat-proposal-not-applied',
									'Proposé : { $label } ({ $rate } %) — non appliqué : le taux de la ligne diffère',
									{
										// Le nom seul : le taux est écrit une fois, par `{ $rate }` (revue P1, L1).
										label: codeProp ? codeLabel(codeProp) : `#${prop.vatCodeId}`,
										rate: formatSwissRate(prop.rate, i18nLocale()),
									},
								)}
								<!-- `Button` variante lien (charte BO, revue P1, M3). -->
								<Button
									type="button"
									variant="link"
									size="xs"
									class="ml-2"
									data-testid="invoice-line-vat-proposal-apply-{i}"
									onclick={() => chooseCode(line, prop.vatCodeId)}
								>
									{i18nMsg('invoice-line-vat-proposal-apply', 'Appliquer')}
								</Button>
							</td>
						</tr>
					{/if}
					<!-- Story 36-3b (D3) — le refus du prix, sous la ligne, sur les sept
					     colonnes du tableau (validation P1, V1-1) ; textes de la 36-3. -->
					{#if unitPriceProblem(line.unitPrice) === 'ambiguous'}
						<tr>
							<td
								colspan={LINE_TABLE_COLUMNS}
								class="text-xs text-destructive pb-2"
								data-testid="invoice-line-unit-price-ambiguous"
							>
								{i18nMsg(
									'journal-entry-form-amount-ambiguous',
									'Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1\'234 pour mille deux cent trente-quatre, ou 1.2340 pour un franc vingt-trois et quatre dixièmes de centime.'
								)}
							</td>
						</tr>
					{:else if unitPriceProblem(line.unitPrice) === 'unreadable'}
						<tr>
							<td
								colspan={LINE_TABLE_COLUMNS}
								class="text-xs text-destructive pb-2"
								data-testid="invoice-line-unit-price-unreadable"
							>
								{i18nMsg(
									'journal-entry-form-amount-unreadable',
									'Montant illisible : chiffres sans espace entre eux, apostrophe des milliers (1\'234), point ou virgule décimale, quatre décimales au plus.'
								)}
							</td>
						</tr>
					{/if}
					{/if}
				{/each}
			</tbody>
			<!-- Story 85-4b (AC-6, AC-7) — le pied commun (`DocumentFooter`), par le miroir frontal
			     pendant la saisie : Net, TVA par taux, Brut, Arrondi estimé, Total à payer ; « Total »
			     seul sans taux positif ni arrondi. Le montant tombe sous la colonne *Total* des lignes. -->
			<tfoot data-testid="invoice-form-footer">
				{#if piedDeSaisie}
					<DocumentFooter footer={piedDeSaisie} colspanLibelle={LINE_TABLE_COLUMNS - 2} colonnesApres={1} arrondiEstime />
				{/if}
			</tfoot>
		</table>
		{#if externalComparison}
			<ExternalInvoiceComparison {...externalComparison} />
		{/if}

		<!-- Une facture de loyer garde ses lignes : aucun ajout (Story 80-5c, AC-14). -->
		{#if !deLoyer}
		<div class="mt-3 flex flex-wrap gap-2">
			<Button type="button" variant="outline" onclick={addFreeLine}>
				<Plus class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('invoice-add-free-line', 'Ligne libre')}
			</Button>
			<Button type="button" variant="outline" onclick={() => { if (!saisieGelee) productPickerOpen = true; }}>
				<Package class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('invoice-add-from-catalog', 'Depuis catalogue')}
			</Button>
			<!-- Story 49-1c (D1) : le troisième geste d'ajout. -->
			<Button
				type="button"
				variant="outline"
				onclick={addCommentLine}
				data-testid="invoice-add-comment-line"
			>
				<MessageSquareText class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('invoice-line-add-comment', 'Commentaire')}
			</Button>
			<!-- Story 70-1b-3 (DP17) : relit les prix du catalogue à la date affichée, au clic seulement.
			     Inactif quand rien n'est à lire ou que la facture est occupée (`prixCatalogueInactif`). -->
			<Button
				bind:ref={boutonCatalogue}
				type="button"
				variant="outline"
				disabled={prixCatalogueInactif}
				onclick={lirePrixCatalogue}
				data-testid="invoice-catalog-prices-button"
			>
				{i18nMsg('invoice-catalog-prices-button', 'Prix du catalogue à cette date')}
			</Button>
		</div>
		<!-- La zone d'état, présente avant tout clic (vide) : l'indicateur de lecture, puis le résultat. -->
		<div
			role="status"
			class="mt-2 min-h-5 text-sm {messageCatalogueEchec ? 'text-destructive' : 'text-muted-foreground'}"
			data-testid="invoice-catalog-prices-status"
		>
			{#if lectureCatalogue}
				<span data-testid="invoice-catalog-prices-reading">
					{i18nMsg('invoice-catalog-prices-reading', 'lecture des prix…')}
				</span>
			{:else}
				{messageCatalogue}
			{/if}
		</div>
		{/if}
	</div>
	</fieldset>

	{#if unknownOutcome && lostExternal}
		<SupplierInvoiceNotice
			testid="invoice-external-unknown-outcome"
			text={i18nMsg(
				'invoices-external-unknown-outcome',
				'La réponse n’est pas arrivée : la facture est peut-être enregistrée. Réessayer ne crée jamais la facture deux fois.',
			)}
		>
			<Button
				type="button"
				variant="outline"
				size="sm"
				bind:ref={retryButton}
				aria-disabled={submitting}
				class="aria-disabled:opacity-50"
				onclick={retryExternal}
				data-testid="invoice-external-retry"
			>
				{externalPhase === null ? i18nMsg('invoices-external-retry', 'Réessayer') : submitLabel}
			</Button>
		</SupplierInvoiceNotice>
	{:else if unknownOutcome}
		<SupplierInvoiceNotice
			testid="invoice-unknown-outcome"
			text={i18nMsg(
				'invoice-form-unknown-outcome',
				'La création a peut-être abouti. Vérifiez dans la liste si la facture existe avant de la saisir de nouveau.',
			)}
			link={{
				href: `/invoices?contactId=${lostContactId}&sortBy=CreatedAt&sortDirection=Desc`,
				label: i18nMsg('invoice-form-unknown-outcome-link', 'Voir les factures de ce client'),
				testid: 'invoice-unknown-outcome-link',
			}}
		>
			<button
				type="button"
				class="rounded border px-3 py-1 text-sm"
				data-testid="invoice-resume-entry"
				onclick={() => resumeEntry()}
			>
				{i18nMsg(
					'invoice-form-resume-entry',
					'J’ai vérifié, elle n’existe pas — reprendre la saisie',
				)}
			</button>
		</SupplierInvoiceNotice>
	{/if}

	<div class="flex justify-end gap-2">
		<Button type="button" variant="outline" data-testid="invoice-form-cancel" onclick={() => goto('/invoices')}>{i18nMsg('common-cancel', 'Annuler')}</Button>
		{#if !unknownOutcome}
		<Button data-testid="create-invoice-button"
			type="submit"
			bind:ref={submitButton}
			aria-disabled={sendsExternal && (submitting || created)}
			class="aria-disabled:opacity-50"
			disabled={(!sendsExternal && (submitting || created)) || closed || conflictOpen || lectureCatalogue || loadingSettings || (invoiceSettings && !invoiceSettings.defaultReceivableAccountId) || (invoiceSettings && !invoiceSettings.defaultRevenueAccountId) || invalidRevenueAccountLines.length > 0 || !accountsLoaded}
			title={loadingSettings ? i18nMsg('common-loading', 'Chargement...') : (invoiceSettings && (!invoiceSettings.defaultReceivableAccountId || !invoiceSettings.defaultRevenueAccountId) ? i18nMsg('invoice-settings-required', "Configurez d'abord les comptes de facturation dans Administration → Facturation") : (invalidRevenueAccountLines.length > 0 ? invalidLinesMessage : undefined))}
		>
			{submitLabel}
		</Button>
		{/if}
	</div>
</form>

<ProductPicker
	open={productPickerOpen}
	onOpenChange={(o) => (productPickerOpen = o)}
	onSelect={onProductSelect}
	priceDate={date}
/>

<Dialog.Root
	open={conflictOpen}
	onOpenChange={(open) => {
		conflictOpen = open;
		// Reset le message d'erreur quand la modale se referme (Escape, overlay, Annuler).
		if (!open) conflictError = '';
	}}
>
	<!-- Rechargement en cours : la fenêtre ne se ferme pas, la saisie est en train d'être remplacée. Fermée, elle rend le
	     curseur à « Enregistrer » : les champs étaient figés à son ouverture. -->
	<Dialog.Content
		showCloseButton={!reloading}
		escapeKeydownBehavior={reloading ? 'ignore' : 'close'}
		interactOutsideBehavior={reloading ? 'ignore' : 'close'}
		onCloseAutoFocus={(e) => {
			e.preventDefault();
			void tick().then(() => submitButton?.focus());
		}}
	>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('invoice-conflict-title', 'Conflit de version')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm">
			{i18nMsg(
				'invoice-conflict-form-body',
				'La facture enregistrée a changé depuis que vous l’avez ouverte, par quelqu’un d’autre ou par votre propre enregistrement. « Recharger » remplace votre saisie par la facture enregistrée. « Annuler » garde votre saisie à l’écran, mais Kesh refusera de l’enregistrer tant que vous n’aurez pas rechargé.'
			)}
		</p>
		{#if conflictFields}
			<p class="text-sm" data-testid="invoice-conflict-fields">
				{i18nMsg('invoice-conflict-fields', 'Champs qui diffèrent de votre saisie : { $fields }.', { fields: conflictFields })}
			</p>
		{/if}
		{#if conflictError}
			<div class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive">
				{conflictError}
			</div>
		{/if}
		<Dialog.Footer>
			<Button
				variant="outline"
				disabled={reloading}
				data-testid="invoice-conflict-cancel"
				onclick={() => {
					conflictOpen = false;
					conflictError = '';
				}}
			>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button onclick={reloadFromServer} disabled={reloading} data-testid="invoice-conflict-reload">
				{i18nMsg('invoice-conflict-reload', 'Recharger')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
