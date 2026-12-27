<script lang="ts">
	import { Input } from '$lib/components/ui/input';
	// AC3 (Story 16-1b) : emplacement canonique du runtime i18n. L'import
	// passait par `features/onboarding`, couplage transverse que
	// `shared/utils/i18n.svelte.ts:1-7` proscrit explicitement.
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		isForeignCurrencyAccount,
		type AccountResponse,
		type AccountType
	} from '$lib/features/accounts/accounts.types';
	import { isAccountUnusable } from '$lib/features/accounts/account-validity';
	import { CLASSE_DESIGNEE, CLASSE_LISTE, CLASSE_SURVOL } from './account-autocomplete-classes';

	interface Props {
		accounts: AccountResponse[];
		value: number | null;
		/**
		 * Story 89-8 (#1938) — la liste des comptes n'a pas pu se charger. Le champ
		 * passe en **lecture seule** (plus aucune saisie ne devient un identifiant),
		 * garde la valeur posée, dit pourquoi et, si `onRetry` est fourni, propose
		 * « Réessayer ».
		 */
		loadError?: boolean;
		/**
		 * Story 89-8 — relance le chargement des comptes chez le parent. **Sans elle,
		 * le bouton « Réessayer » n'apparaît pas** (les dialogues de rapprochement ne
		 * passent pas `loadError`).
		 */
		onRetry?: () => void;
		disabled?: boolean;
		onSelect: (id: number | null) => void;
		/**
		 * Story 16-1b (D8/AC1) — affiche un bouton d'effacement et active la
		 * sémantique « champ vidé au clavier = effacement explicite » (AC1-bis).
		 *
		 * **Défaut `false` : le champ est strict** — vidé au clavier puis quitté
		 * (ou validé par *Entrée*, Story 36-1), il réaffiche le compte retenu sans
		 * jamais le nullifier (Story 35-7).
		 * Ne PAS l'activer sur un champ obligatoire — `JournalEntryForm` se
		 * mettrait à nullifier ses lignes au `blur`, soit la dette #271.
		 */
		allowClear?: boolean;
		/**
		 * Story 16-1b (D7/AC2) — marque textuellement une valeur persistée qui
		 * n'est plus sélectionnable (compte archivé, non imputable, ou de type
		 * inattendu), **sans** effacer son libellé.
		 *
		 * **Défaut `false`** : `JournalEntryForm` et les modales de rapprochement
		 * sélectionnent massivement des comptes `Expense` / `Asset` / `Liability` —
		 * un marqueur inconditionnel s'afficherait sur presque toutes leurs lignes.
		 */
		markInvalid?: boolean;
		/** Type de compte attendu ; `undefined` = aucun contrôle de type (AC2). */
		requiredAccountType?: AccountType;
		/**
		 * Compte exempté du seul critère `postable` (miroir de 16-1a D3-bis).
		 *
		 * Le compte de produit **par défaut de la société** peut devenir
		 * non-imputable sans intention. Le backend l'accepte quand même ; si le
		 * frontend le marquait invalide et bloquait l'enregistrement, l'utilisateur
		 * serait enfermé — **le frontend ne doit jamais bloquer ce que 16-1a
		 * accepte**. Les critères `active` et `requiredAccountType` restent, eux,
		 * appliqués à ce compte.
		 */
		postableExemptAccountId?: number | null;
		/**
		 * Remplace le placeholder par défaut (« Compte »). `undefined` = inchangé.
		 * Éclipsé par « Liste des comptes indisponible » (`loadError`) et par
		 * « Chargement… » (`chargement`, #1170), qui passent avant lui.
		 *
		 * Story 16-1b D9 : le formulaire de facture y nomme le **compte par défaut
		 * de la société**, parce que le sens de `null` est « suivre le défaut », pas
		 * « aucun compte ». Un champ vide laisserait croire à un oubli.
		 */
		placeholder?: string;
		/**
		 * Nom accessible du champ. Sans lui, le calcul du nom retombe sur le
		 * `placeholder` — lequel vaut ici « … (défaut société) » sur **toutes** les
		 * lignes : les 200 champs d'une facture s'annonçaient tous du même nom, y
		 * compris ceux portant un compte explicite différent. (Passe 2 de revue.)
		 */
		ariaLabel?: string;
		/**
		 * `id` rendu sur le champ de saisie, pour qu'un `<label for>` extérieur
		 * puisse s'y lier (Story 16-2b, #144).
		 *
		 * **Prop opt-in dont le défaut préserve le comportement** : `undefined`
		 * ⇒ aucun attribut `id`, les cinq écrans consommateurs sont inchangés.
		 *
		 * ⚠️ Sans elle, un `<label for="…">` écrit dans la page ne se lie **à
		 * rien** — et le nom accessible du champ retombe alors sur `ariaLabel`,
		 * voire sur le repli `journal-entry-form-col-account`, ce qui donnerait
		 * un libellé « Compte » venu d'une clé *journal-entry* sur une fiche
		 * produit. Le patron de l'ancien assistant d'achat (Story 18-1c, remplacé par
		 * `VatAssistant.svelte` à la 82-1b, qui passe `id`) portait
		 * exactement ce défaut, et `svelte-check` ne le voit pas : la règle
		 * `a11y_label_has_associated_control` se satisfait de la présence de
		 * l'attribut `for`, elle ne résout pas les `id` à travers un composant.
		 */
		id?: string;
		/**
		 * `id` d'un élément extérieur décrivant le champ, joint au nom accessible
		 * via `aria-describedby` (Story 16-2b, #144, passe 1 de revue).
		 *
		 * **Prop opt-in dont le défaut préserve le comportement** : `undefined`
		 * ⇒ l'attribut ne porte que le message d'invalidité, comme avant.
		 *
		 * ⚠️ Le `<label for>` seul ne suffit pas quand la valeur **vide** a un
		 * sens : sur la fiche produit, c'est la phrase d'aide — et elle seule —
		 * qui dit que laisser le champ vide n'est pas un oubli mais « suivre le
		 * défaut société ». Sans cette prop, ce sens n'existe qu'à la vue.
		 *
		 * Se compose avec le message d'invalidité : les deux `id` sont joints par
		 * une espace quand `markInvalid` est actif, comme la spec ARIA le prévoit.
		 */
		describedBy?: string;
		/**
		 * Story 37-3b (AC-4) — retire les comptes en devise des propositions et
		 * marque une valeur persistée en devise comme inutilisable. **Défaut
		 * `true`** : les pièces, produits et rapprochements ne les acceptent pas.
		 * `false` dans le formulaire d'écriture et l'assistant *Conversion* (saisie
		 * en devise), et dans l'assistant TVA d'une société multi-devises.
		 */
		excludeForeignCurrency?: boolean;
	}

	let {
		id = undefined,
		describedBy = undefined,
		accounts,
		value,
		loadError = false,
		onRetry = undefined,
		disabled = false,
		onSelect,
		allowClear = false,
		markInvalid = false,
		requiredAccountType = undefined,
		postableExemptAccountId = null,
		placeholder = undefined,
		ariaLabel = undefined,
		excludeForeignCurrency = true
	}: Props = $props();

	// Identifiant stable pour lier le message d'invalidité au champ. `$props.id()`
	// et non `crypto.randomUUID()` : ce dernier est `undefined` hors contexte
	// sécurisé, donc sur un déploiement LAN en HTTP (cf. NAS Synology).
	const uid = $props.id();
	const invalidMsgId = `account-invalid-${uid}`;
	/** Région `role="status"` du message « aucun compte ne correspond » (36-1, D2). */
	const noMatchMsgId = `account-no-match-${uid}`;
	/** Région `role="status"` du motif du mode dégradé (89-8). */
	const loadFailedMsgId = `account-load-failed-${uid}`;
	/** Liste des propositions et ses options, désignées par `aria-controls` et `aria-activedescendant` (#1168). */
	const listboxId = `account-listbox-${uid}`;
	const optionId = (accountId: number) => `account-opt-${uid}-${accountId}`;

	// ── LE TEXTE AFFICHÉ EST DÉRIVÉ DE LA VALEUR, PLUS UN ÉTAT MUTABLE ────────
	//
	// Refonte de la passe 2 de revue (arbitrage Guy). La conception antérieure
	// gardait le texte en `$state`, écrit à la fois par un `$effect` (depuis
	// `value`) et par la frappe, puis « réconcilié » au `blur` avec 150 ms de
	// retard. Elle a produit DEUX pertes de données silencieuses que trois tours
	// de patch n'ont pas fermées :
	//
	//   1. vider le champ puis cliquer « Enregistrer » — le formulaire lisait la
	//      ligne AVANT que la réconciliation différée ne s'exécute, et persistait
	//      l'ANCIEN compte pendant que l'écran affichait « suit le défaut
	//      société ». Écriture comptable fausse, avec l'UI qui affirmait
	//      activement le contraire ;
	//   2. un `blur` AVANT l'arrivée de la liste des comptes — le champ était
	//      vide faute d'avoir pu résoudre le libellé, ce que la réconciliation
	//      prenait pour un effacement volontaire : le compte disparaissait sans
	//      aucun geste destructif de l'utilisateur.
	//
	// La conception actuelle SUPPRIME la fenêtre au lieu de la garder :
	//
	//   - `displayLabel` est **dérivé** de `value` : il ne peut pas la contredire ;
	//   - `draft` porte le texte transitoire pendant la frappe, `null` hors
	//     édition ;
	//   - le `blur` est **immédiat** (plus de `setTimeout`) et ne peut agir que si
	//     `draft !== null`, c'est-à-dire si l'utilisateur a réellement tapé. Un
	//     simple passage de focus ne touche plus rien.
	//
	// Ce qui rend le commit immédiat sûr : un clic sur un item du dropdown ne
	// déclenche PAS de `blur`, son `onmousedown` appelant `preventDefault()`.
	// Le délai de 150 ms n'avait d'autre rôle que de contourner cette course —
	// il devient inutile, et avec lui le timer jamais nettoyé.

	/** Le compte désigné par `value`, résolu sur la liste COMPLÈTE (cf. D11). */
	const selected = $derived(value === null ? undefined : accounts.find((a) => a.id === value));

	/** Libellé canonique d'une valeur — source unique de la mise en forme. */
	function labelOf(acc: AccountResponse | undefined): string {
		return acc ? `${acc.number} — ${acc.name}` : '';
	}

	/**
	 * Texte que le champ doit afficher pour la valeur liée.
	 *
	 * En mode dégradé (89-8, #1938), **vide** : l'identifiant interne (`accounts.id`)
	 * n'est pas le numéro du plan, et l'afficher le faisait prendre pour tel. La
	 * valeur posée n'est pas perdue pour autant (rien ne l'efface, le message le
	 * dit) ; le libellé revient avec la liste.
	 */
	const displayLabel = $derived.by(() => {
		if (value === null || loadError) return '';
		return labelOf(selected);
	});

	/** Texte en cours de frappe. `null` = aucune édition en cours. */
	let draft = $state<string | null>(null);
	let open = $state(false);
	/**
	 * Brouillon refusé par *Entrée* faute de compte correspondant (36-1, D2) :
	 * le message « aucun compte ne correspond » se dérive de lui (`showNoMatch`).
	 */
	let noMatchDraft = $state<string | null>(null);

	/** Ce que l'input montre : le brouillon s'il existe, sinon la vérité. */
	const query = $derived(draft ?? displayLabel);

	/**
	 * Le bouton × est affiché (#1184) : `allowClear`, champ actif, et quelque chose à effacer.
	 * Source unique du bouton **et** de la marge droite du champ (`pr-9`) : le texte d'un
	 * libellé long se coupe avant le ×, sans que la largeur change quand il est absent.
	 */
	const showClear = $derived(allowClear && !disabled && !loadError && (value !== null || query !== ''));

	// Une valeur venue de l'extérieur annule le brouillon : le champ ne peut pas
	// continuer d'afficher une saisie qui ne correspond plus à rien. Reproduit le
	// comportement de l'ancien `$effect` pour les consommateurs existants.
	let lastValue = $state<number | null | undefined>(undefined);
	$effect(() => {
		if (lastValue !== value) {
			lastValue = value;
			draft = null;
		}
	});

	// Story 89-8 (D2) : aucun brouillon ne survit à un changement de mode, dans les
	// deux sens — sinon un « zzz » tapé au moment où la liste échoue resterait lisible
	// en lecture seule, ou reparaîtrait au retour de la liste.
	let lastLoadError = $state<boolean | undefined>(undefined);
	$effect(() => {
		if (lastLoadError !== loadError) {
			lastLoadError = loadError;
			draft = null;
			highlightIndex = -1;
			noMatchDraft = null;
		}
	});

	// Story 89-8 : quand « Réessayer » réussit, le bouton disparaît du DOM avant les
	// `$effect` (`document.activeElement` vaut alors `body`). On mémorise donc, dans
	// un `$effect.pre`, que le bouton avait le focus, puis on le rend au champ.
	let inputEl = $state<HTMLInputElement | null>(null);
	let retryButtonEl = $state<HTMLButtonElement | null>(null);
	let restoreFocus = false;
	$effect.pre(() => {
		// Lit `loadError` pour se rejouer à chaque changement ; le DOM est encore
		// celui d'avant la mise à jour (le bouton est là, avec son focus).
		void loadError;
		if (retryButtonEl && document.activeElement === retryButtonEl) {
			restoreFocus = true;
		}
	});
	$effect(() => {
		if (!loadError && restoreFocus) {
			restoreFocus = false;
			inputEl?.focus();
		}
	});

	// Story 14-3b : sélecteur de SAISIE d'écriture → seuls les comptes postables
	// (le backend rejette désormais une ligne manuelle vers un compte non-postable).
	// `requiredAccountType` filtre AUSSI les propositions, pas seulement le
	// marqueur : sans cela, le sélecteur de compte de PRODUIT proposait « 4000 —
	// Achats », et le sélectionner marquait aussitôt la ligne invalide en
	// désactivant l'enregistrement. L'interface conduisait l'utilisateur dans
	// l'état bloquant qu'elle venait de créer. (Passe 2 de revue.)
	// `undefined` par défaut : les consommateurs existants sont inchangés.
	const active = $derived(
		accounts.filter(
			(a) =>
				a.active &&
				a.postable &&
				(requiredAccountType === undefined || a.accountType === requiredAccountType) &&
				!(excludeForeignCurrency && isForeignCurrencyAccount(a))
		)
	);

	/**
	 * Story 16-1b (AC2) — la valeur persistée est-elle hors de ce que le champ
	 * accepterait aujourd'hui ? Vrai seulement si le compte est **résolu** : une
	 * valeur non résoluble n'a rien à qualifier.
	 */
	const isInvalid = $derived.by(() => {
		if (!markInvalid || loadError) return false;
		// Règle déléguée à `account-validity` : `InvoiceForm` applique EXACTEMENT
		// la même pour décider du blocage. Un champ marqué sans blocage, ou
		// l'inverse, serait pire que l'absence de fonctionnalité.
		return isAccountUnusable(selected, {
			requiredAccountType,
			postableExemptAccountId,
			excludeForeignCurrency
		});
	});

	const filtered = $derived.by(() => {
		if (loadError) return [];
		const q = query.trim().toLowerCase();
		if (q === '') return active.slice(0, 20);
		return active
			.filter(
				(a) =>
					a.number.toLowerCase().startsWith(q) ||
					a.name.toLowerCase().includes(q) ||
					// Story 36-1 (revue P1, E1) : un BROUILLON qui reprend le début du
					// libellé affiché (« 3200 — Honoraires » retapé, « 3200 — Hon »)
					// désigne ce compte, au lieu d'un faux « aucun compte ne
					// correspond ». Sans brouillon, `query` est le libellé affiché :
					// le champ non touché garde sa liste vide (C-36-1-10).
					(draft !== null && labelOf(a).toLowerCase().startsWith(q))
			)
			.slice(0, 20);
	});

	// ── LA DÉSIGNATION (Story 36-1, #1165, D1 principe ii) ───────────────────
	//
	// Invariant : `highlightIndex ≥ 0` SI ET SEULEMENT SI un compte a été
	// désigné — par une saisie non blanche (le premier compte correspondant) ou
	// par une flèche. *Entrée* ne choisit que l'option désignée : une
	// surbrillance que personne n'a désignée posait le premier compte de la
	// liste sur une ligne neuve (double *Entrée*, #1165).
	//
	// L'index est un `$derived` RÉASSIGNABLE : recalculé dès que change le texte
	// du brouillon (non son seul caractère blanc : `30`, Échap, `0` doit
	// redésigner), la suite des identifiants de `filtered` (comptes arrivés,
	// liste rétrécie) ou `value` (bouton ×, valeur posée par le parent, même
	// non résoluble) ; réassigné par les flèches, le focus, Échap, le choix et
	// le `blur`. Il lit la CHAÎNE des identifiants, jamais le tableau : un
	// nouveau tableau aux mêmes comptes (rendu du parent) ne doit pas effacer
	// une désignation faite aux flèches. Écartés : remettre l'index à `-1` dans
	// chaque gestionnaire (l'arrivée des comptes n'en a pas) ; un booléen
	// `designated` à côté d'un index (deux états à garder d'accord).

	/** Identifiants de `filtered`, joints : ne change que si la liste change. */
	const filteredIds = $derived(filtered.map((a) => a.id).join(','));

	/**
	 * Index par défaut : `0` si le brouillon est non blanc et que la liste a des
	 * comptes (désignation par la saisie), `-1` sinon. `_valeur` n'entre pas dans
	 * le calcul : le passer suffit à rendre l'index dépendant de `value`.
	 */
	function indexParDefaut(texte: string | null, ids: string, _valeur: number | null): number {
		return texte !== null && texte.trim() !== '' && ids !== '' ? 0 : -1;
	}

	/**
	 * `value` relue en `$derived` primitif : un parent qui ré-évalue ses props
	 * sans changer cette valeur (ex. un nouvel objet de props, ou la liste des
	 * comptes rendue de nouveau) ne doit pas remettre l'index à `-1`. Seul un
	 * changement réel de la valeur se propage.
	 */
	const valeurLue = $derived(value);

	let highlightIndex = $derived(indexParDefaut(draft, filteredIds, valeurLue));

	/**
	 * Message « aucun compte ne correspond » (D2) : visible tant que le champ
	 * montre exactement le brouillon refusé par *Entrée* et que rien ne lui
	 * correspond. Toute frappe, le choix, le bouton × et le `blur` changent
	 * `draft` ; des comptes rechargés qui lui correspondent rendent `filtered`
	 * non vide.
	 */
	const showNoMatch = $derived(
		// `!loadError` (revue P1, B1) : en mode dégradé il n'y a plus de liste où
		// « choisir un compte », et `filtered` y est vide par construction.
		// `active.length > 0` (#1186) : sans aucun compte proposable (liste vidée
		// après le refus), « choisissez un compte dans la liste » deviendrait faux.
		!loadError &&
			active.length > 0 &&
			noMatchDraft !== null &&
			draft === noMatchDraft &&
			filtered.length === 0
	);

	/**
	 * La liste des propositions est rendue (#1168) : source unique de la condition
	 * du `{#if}` de la liste et des gardes d'`aria-controls` et
	 * d'`aria-activedescendant`, pour qu'aucun des deux ne désigne un élément absent.
	 */
	const listeVisible = $derived(open && !loadError && filtered.length > 0);

	/** L'option désignée au clavier, si la liste est rendue. */
	const optionDesignee = $derived(
		listeVisible && highlightIndex >= 0 ? filtered[highlightIndex] : undefined
	);

	// #1238 — l'option désignée reste visible dans la liste bornée (`max-h-60`).
	// Rien quand rien n'est désigné : le rendu d'un champ ne fait défiler aucune
	// page (`journal-entry-page.test.ts` compte les appels). `?.` sur la méthode :
	// jsdom n'a pas `scrollIntoView`.
	$effect(() => {
		if (!optionDesignee) return;
		document.getElementById(optionId(optionDesignee.id))?.scrollIntoView?.({ block: 'nearest' });
	});

	/**
	 * #1170 (décision du 2026-12-24) — la liste des comptes est VIDE alors qu'une
	 * valeur est posée : le champ dit « Chargement… » au lieu de paraître vide.
	 * La condition est « liste vide », non « chargement en cours » : le composant
	 * n'a pas de prop de chargement, et le texte reste après un échec muet ou sur
	 * une liste filtrée vide par le parent (limites connues, écrites au manuel
	 * comme « tant que sa liste de comptes est vide »).
	 */
	const chargement = $derived(value !== null && accounts.length === 0 && !loadError);

	function handleInput(e: Event) {
		// Mode dégradé (89-8, #1938) : le champ est en lecture seule. Aucune saisie ne
		// devient un identifiant, et rien n'est écrit ni appelé (un événement forcé
		// passe outre `readonly`, jamais ce garde).
		if (loadError) return;
		const target = e.target as HTMLInputElement;
		draft = target.value;
		open = true;
		// Retaper le texte refusé ne fait pas reparaître le message sans *Entrée*.
		noMatchDraft = null;
	}

	function handleSelect(acc: AccountResponse) {
		draft = null; // le libellé retombe sur `displayLabel`
		open = false;
		highlightIndex = -1;
		onSelect(acc.id);
	}

	function handleKeydown(e: KeyboardEvent) {
		if (loadError) return;

		if (e.key === 'ArrowDown') {
			e.preventDefault();
			open = true;
			// Depuis « rien de désigné », la première flèche désigne le PREMIER
			// compte (36-1 : l'index partait de 0 et sautait au deuxième).
			highlightIndex =
				filtered.length === 0
					? -1
					: highlightIndex < 0
						? 0
						: Math.min(highlightIndex + 1, filtered.length - 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			// Ouvre la liste ; depuis « rien de désigné », sur le DERNIER compte
			// (patron du combobox ARIA).
			open = true;
			highlightIndex =
				filtered.length === 0
					? -1
					: highlightIndex < 0
						? filtered.length - 1
						: Math.max(highlightIndex - 1, 0);
		} else if (e.key === 'Enter') {
			handleEnter(e);
		} else if (e.key === 'Escape') {
			// Story 85-4b (revue P1, L3 ; revue P2, L-3) : liste AFFICHÉE ou texte en cours de
			// frappe, Échap ferme la liste et s'arrête là — ni le panneau de page (`PagePanel`, qui
			// lit `defaultPrevented`) ni une fenêtre (bits-ui écoute `document` et ne lit pas
			// `defaultPrevented` : d'où `stopPropagation`, comme `VatCodeSelect`) ne se ferment, la
			// saisie n'est pas perdue. `open` seul ne suffit pas (#2230) : un champ intact qui porte
			// un compte est `open` au focus sans rien montrer, et Échap reste alors à qui l'attend
			// (le panneau, une fenêtre).
			if (listeVisible || (open && draft !== null)) {
				e.preventDefault();
				e.stopPropagation();
			}
			open = false;
			highlightIndex = -1;
		}
	}

	/**
	 * *Entrée* — Story 36-1 (#1095, #1165), table d'états E0 à E5 de la fiche.
	 *
	 * Deux principes : (i) tant qu'un brouillon est affiché, *Entrée* ne laisse
	 * JAMAIS partir le formulaire englobant (soumission implicite du `<form>` de
	 * la facture ou de l'article, qui partait sans `blur`, donc avec l'ancien
	 * compte pendant que le champ montrait le texte tapé) — elle résout le
	 * brouillon, et une seconde *Entrée* envoie ; (ii) seule l'option DÉSIGNÉE
	 * se choisit (invariant de `highlightIndex`).
	 *
	 * Close par construction : E0, E0-bis, E1, E2 dans cet ordre ; tout ce qui
	 * reste a un brouillon et est empêché, puis réparti par E3, E4, E4-bis, E5 —
	 * brouillon blanc ou non, `filtered` vide ou non, et, pour une liste vide,
	 * `active` (les comptes proposables) vide ou non.
	 */
	function handleEnter(e: KeyboardEvent) {
		// E0 — composition IME : cette Entrée valide le mot composé, pas le champ.
		// `keyCode === 229` (revue P1, B3/E3) : sous WebKit, l'Entrée qui clôt la
		// composition arrive après `compositionend`, `isComposing` déjà faux.
		// (Le mode dégradé, l'autre cas E0, est écarté par `handleKeydown`.)
		if (e.isComposing || e.keyCode === 229) return;
		// E0-bis — touche maintenue : un seul geste ; les répétitions n'envoient
		// pas un formulaire dont l'utilisateur n'a pas vu l'état.
		if (e.repeat) {
			e.preventDefault();
			return;
		}
		// E1 — un compte désigné, liste ouverte : il est choisi, rien ne part.
		const designe = open ? filtered[highlightIndex] : undefined;
		if (designe) {
			e.preventDefault();
			handleSelect(designe);
			return;
		}
		// E2 — aucun brouillon : le champ montre ce qui partira (le compte, ou
		// vide = défaut société) ; l'événement suit son cours.
		if (draft === null) return;

		// Un brouillon est affiché : jamais d'envoi.
		e.preventDefault();
		if (draft.trim() === '') {
			// E5 — brouillon blanc : la résolution du `blur`.
			commitDraft();
			open = false;
			highlightIndex = -1;
		} else if (filtered.length > 0) {
			// E3 — des comptes correspondent mais la liste était fermée : elle se
			// rouvre, rien n'est choisi (choix montré avant d'être fait, 35-7 D2).
			open = true;
			highlightIndex = 0;
		} else if (active.length > 0) {
			// E4 — des comptes sont proposables, aucun ne correspond : le brouillon
			// reste, le message le dit.
			noMatchDraft = draft;
		} else {
			// E4-bis (revue P1, B2 ; C-36-1-11) — AUCUN compte proposable : liste
			// en cours de chargement, plan comptable vide, ou aucun compte du type
			// attendu. « Choisissez un compte dans la liste » serait faux, et garder
			// le brouillon bloquerait Entrée sans rien dire : le brouillon est
			// résolu comme au `blur`, le champ réaffiche la valeur, et l'Entrée
			// suivante envoie ce qu'il montre — sauf pendant le chargement si une
			// valeur est posée : le champ dit alors « Chargement… » (#1170) et la
			// valeur persistée part (exception préexistante d'E2).
			commitDraft();
			open = false;
			highlightIndex = -1;
		}
	}

	/**
	 * `blur` — **immédiat**, et ne résout que s'il y a eu édition (AC1-bis).
	 *
	 * `draft === null` signifie « l'utilisateur n'a rien tapé » : un simple
	 * passage de focus ne peut donc plus rien effacer. C'est ce qui ferme le
	 * chemin n°2 décrit en tête de fichier.
	 */
	function handleBlur() {
		open = false;
		highlightIndex = -1;
		noMatchDraft = null;

		// Mode dégradé (89-8) : champ en lecture seule, aucun brouillon, la valeur
		// posée reste telle quelle.
		if (loadError) return;
		commitDraft();
	}

	/**
	 * Résolution du brouillon, commune au `blur` et à *Entrée* sur un brouillon
	 * blanc (36-1, E5) — une seule règle, écrite une fois.
	 */
	function commitDraft() {
		if (draft === null) return;

		// Story 35-7 (#1000, D2, C-e350-37) — champ obligatoire : on ne nullifie
		// JAMAIS au blur (dette #271), mais le brouillon est jeté. Le champ
		// réaffiche le compte retenu (ou reste vide si aucun ne l'est) : il ne
		// peut plus montrer un champ vide, ou « zzz », pendant qu'un autre compte
		// part au serveur. L'invariant « le champ ne contredit jamais `value` »
		// vaut désormais pour tous les consommateurs, stricts comme `allowClear`,
		// **une fois le champ quitté** : pendant la frappe, le brouillon s'affiche.
		// Un envoi sans quitter le champ doit donc rendre le focus d'abord — c'est
		// ce que fait le `Ctrl+S` de `JournalEntryForm` (revue P1 de la 35-7, E1) —,
		// ou passer par *Entrée*, qui résout le brouillon sans envoyer (36-1).
		if (!allowClear) {
			draft = null;
			return;
		}

		if (draft.trim() === '') {
			// Effacement explicite — mais SEULEMENT si le champ montrait
			// réellement quelque chose. Un champ vide parce que la liste des
			// comptes n'est pas encore arrivée n'est pas une intention.
			if (value !== null && selected !== undefined) onSelect(null);
			draft = null;
			return;
		}

		// Texte libre jamais validé : on le jette, l'affichage retombe sur la
		// vérité dérivée. Le champ ne peut donc jamais contredire `value`.
		draft = null;
	}
</script>

<div class="relative">
	<!--
		Story 36-1 : le champ et son bouton × ont leur propre conteneur
		`relative`. Le × se centre (`top-1/2`) sur CE conteneur, de la hauteur du
		seul champ ; centré sur la racine, il descendait sur le message affiché
		sous le champ (« aucun compte ne correspond », ou le marqueur
		d'invalidité) — constaté aux captures de la story.
	-->
	<div class="relative">
		<!--
			Story 114-5 (#1168) : le champ reste un `textbox` (aucun `role` posé : les
			tests de la TVA le visent comme tel). `aria-controls` le lie à la liste, qui
			lui est voisine (hors de ce conteneur), et `aria-activedescendant` nomme
			l'option désignée au clavier ; tous deux gardés par `listeVisible`.
		-->
		<Input
			{id}
			bind:ref={inputEl}
			type="text"
			readonly={loadError}
			class={showClear ? 'pr-9' : undefined}
			value={query}
			title={displayLabel === '' ? undefined : displayLabel}
			oninput={handleInput}
			onkeydown={handleKeydown}
			onfocus={() => {
				open = true;
				// Ouvrir n'est pas désigner (#1165).
				highlightIndex = -1;
			}}
			onblur={handleBlur}
			{disabled}
			placeholder={loadError
				? i18nMsg('account-autocomplete-unavailable', 'Liste des comptes indisponible')
				: chargement
					? i18nMsg('common-loading', 'Chargement…')
					: (placeholder ?? i18nMsg('journal-entry-form-col-account', 'Compte'))}
			aria-label={ariaLabel ?? i18nMsg('journal-entry-form-col-account', 'Compte')}
			aria-autocomplete="list"
			aria-expanded={open}
			aria-controls={listeVisible ? listboxId : undefined}
			aria-activedescendant={optionDesignee ? optionId(optionDesignee.id) : undefined}
			aria-invalid={isInvalid ? 'true' : undefined}
			aria-describedby={[
				describedBy,
				isInvalid ? invalidMsgId : undefined,
				showNoMatch ? noMatchMsgId : undefined,
				loadError ? loadFailedMsgId : undefined
			]
				.filter(Boolean)
				.join(' ') || undefined}
		/>

		{#if showClear}
			<!--
				AC1 : le bouton appelle `onSelect(null)` et NE touche PAS `query` —
				c'est le `$effect` (`value === null` → `query = ''`) qui en est la
				source unique. Une double écriture divergerait si le parent refusait
				la mise à jour.

				`onmousedown` + `preventDefault` empêche la perte de focus (même idiome
				que les items du dropdown), ce qui évite la course avec `handleBlur` ;
				`onclick` porte l'action pour que le clavier fonctionne aussi.
			-->
			<button
				type="button"
				class="absolute right-2 top-1/2 -translate-y-1/2 rounded p-0.5 text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring"
				aria-label={i18nMsg('common-account-clear', 'Effacer le compte sélectionné')}
				onmousedown={(e) => e.preventDefault()}
				onclick={() => {
					// Jeter le brouillon suffit : l'affichage retombe sur `displayLabel`,
					// qui vaut `''` quand la valeur est nulle. Le bouton n'écrit donc
					// jamais le texte canonique — il n'y en a plus qu'un, dérivé.
					//
					// ASYMÉTRIE VOULUE avec le `blur` : celui-ci exige en plus que le
					// compte soit RÉSOLUBLE (`selected !== undefined`), le bouton non.
					// Un champ vide au `blur` est ambigu — il peut l'être parce que la
					// liste des comptes n'est pas arrivée. Un clic sur « Effacer » ne
					// l'est pas : c'est un geste explicite, il doit aboutir même sur un
					// compte que l'on ne sait pas nommer.
					// (Asymétrie relevée non documentée en passe 3 de revue.)
					draft = null;
					if (value !== null) onSelect(null);
				}}
			>
				<span aria-hidden="true">×</span>
			</button>
		{/if}
	</div>

	{#if isInvalid}
		<!--
			Marqueur TEXTUEL : le signal ne doit pas reposer sur la seule couleur.
			`id` + `aria-describedby` sur le champ : sans ce lien, un lecteur d'écran
			annonce « champ invalide » sans jamais énoncer POURQUOI (WCAG 3.3.1).
		-->
		<p id={invalidMsgId} class="mt-1 text-xs text-destructive">
			{i18nMsg('common-account-invalid', 'Compte invalide — non imputable, archivé ou de type inattendu')}
		</p>
	{/if}

	<!--
		Story 36-1 (#1095, D2) — région TOUJOURS présente, dont seul le contenu
		change : un conteneur `role="status"` inséré en même temps que son texte
		n'est pas annoncé de façon fiable. Vide, elle ne prend aucune place (ni
		marge ni enfant) : la marge est portée par le seul paragraphe du message.
	-->
	<div id={noMatchMsgId} role="status" class="text-xs text-destructive">
		{#if showNoMatch}
			<!-- `data-testid` : l'E2E ne vise pas un libellé traduit (garde KF-043). -->
			<p class="mt-1" data-testid="account-no-match">
				{i18nMsg(
					'common-account-no-match',
					'Aucun compte ne correspond à cette saisie : choisissez un compte dans la liste.'
				)}
			</p>
		{/if}
	</div>

	<!--
		Story 89-8 (#1938) — motif du mode dégradé, dans sa propre région de statut
		toujours présente (même raison que ci-dessus). Le bouton « Réessayer » est
		HORS de la région (une région vivante ne porte pas de contrôle), juste après.
	-->
	<div id={loadFailedMsgId} role="status" class="text-xs text-destructive">
		{#if loadError}
			<p class="mt-1" data-testid="account-load-failed">
				{i18nMsg(
					'account-autocomplete-load-failed',
					"La liste des comptes n'a pas pu se charger : aucun compte ne peut être choisi et l'enregistrement est suspendu jusqu'à son chargement."
				)}
				{#if value !== null}
					{i18nMsg('account-autocomplete-value-kept', 'Le compte déjà choisi est conservé.')}
				{/if}
			</p>
		{/if}
	</div>
	{#if loadError && onRetry}
		<button
			bind:this={retryButtonEl}
			type="button"
			class="mt-1 rounded border border-input px-2 py-0.5 text-xs hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring"
			data-testid="account-retry"
			onclick={() => onRetry?.()}
		>
			{i18nMsg('account-autocomplete-retry', 'Réessayer')}
		</button>
	{/if}

	{#if listeVisible}
		<ul
			id={listboxId}
			class={CLASSE_LISTE}
			role="listbox"
		>
			{#each filtered as acc, i (acc.id)}
				<!--
					36-1 (#1165) : la désignation se voit (fond `primary` plein), le
					survol est distinct et ne vaut pas choix ; jetons du thème, cf.
					`account-autocomplete-classes.ts`.
				-->
				<li
					class={['cursor-pointer px-3 py-2 text-sm', i === highlightIndex ? CLASSE_DESIGNEE : CLASSE_SURVOL]}
					onmousedown={(e) => {
						e.preventDefault();
						handleSelect(acc);
					}}
					id={optionId(acc.id)}
					role="option"
					aria-selected={i === highlightIndex}
				>
					<span class="font-mono text-xs mr-2">{acc.number}</span>
					<span>{acc.name}</span>
				</li>
			{/each}
		</ul>
	{/if}
</div>
