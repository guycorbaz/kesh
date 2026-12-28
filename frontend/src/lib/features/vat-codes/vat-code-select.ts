/**
 * Story 81-1d (#394, AC-1) — les fonctions pures du sélecteur de code TVA (`VatCodeSelect`) :
 * quels codes offrir (filtre par type de compte, par genre, par méthode, par juridiction ;
 * « Autres codes… »), comment les nommer (nom clair, taux et chiffre **à la date**, lus dans
 * `atDate` — jamais calculés ici, C-1d-4), comment les chercher, et le texte du champ fermé.
 *
 * Sans état ni appel : le chargement daté est `CodesALaDate`, le rendu `VatCodeSelect.svelte`.
 *
 * ⚠️ **Les clés de ce module commencent toutes par `vat-codes-`** : `lint-i18n-ownership`
 * n'admet, dans le dossier de feature `vat-codes`, que les clés qui portent son nom.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissRate } from '$lib/shared/utils/amount-format';
import type { AccountType } from '$lib/features/accounts/accounts.types';
import type { VatActivity } from '$lib/features/vat-activities/vat-activities.types';
import { methodeTdfn } from '$lib/features/vat-settings/tdfn-method';
import { codeDescription, codeLabel } from './vat-codes-labels';
import type { VatCodeKind, VatCodeResponse, VatMethod } from './vat-codes.types';

/**
 * Story 86-2 (C-2-4, AC-11) — le **résolveur d'activité** : l'activité d'un identifiant, lue dans le
 * magasin des activités (`ActivitesDeLaSociete.parId`), ou `undefined` (introuvable, magasin pas
 * encore chargé). Un seul paramètre facultatif des fonctions de libellé et de recherche, propagé
 * tel quel ; absent, un code d'activité se nomme sans son activité, sans erreur. Il ne porte aucun
 * taux : le taux affiché reste le taux légal de la catégorie à la date (`atDate.rate`).
 */
export type ResolveurDActivite = (id: number) => VatActivity | undefined;

/**
 * Story 86-2 — l'activité résolue d'un code d'activité, reconnue à `activityId` — **jamais** au nom
 * du code (C-0-9 : Kesh ne lit jamais le nom d'un code).
 */
function activiteDe(code: VatCodeResponse, activite?: ResolveurDActivite): VatActivity | undefined {
	const id = code.activityId ?? null;
	return id === null || !activite ? undefined : activite(id);
}

/** Story 86-2 — vrai si un des codes porte une activité : le magasin des activités n'est lu qu'alors. */
export function porteUneActivite(codes: readonly VatCodeResponse[]): boolean {
	return codes.some((c) => (c.activityId ?? null) !== null);
}

/**
 * La juridiction du décompte suisse, et celle d'un code qui ne la rend pas (fixtures antérieures).
 * **La seule écriture** de cette juridiction à l'écran (Story 85-4b, AC-1) : l'assistant TVA
 * (`ASSISTANT_JURISDICTION`) et les codes offerts à une vente (`codesDeVente`) la réemploient.
 */
export const JURIDICTION_SUISSE = 'CH';

/**
 * Story 85-4b (AC-1) — le chiffre des **diminutions de la contre-prestation** du formulaire
 * suisse. Miroir de `CHIFFRE_DIMINUTIONS` de `kesh-core` (`accounting/vat_form.rs:74`) : un code
 * qui porte ce chiffre ne se met jamais sur un article ni sur une ligne de vente (le serveur le
 * refuse, `VAT_SALE_CODE_EXPECTED`) ; il ne vient que par un avoir (85-5).
 */
export const CHIFFRE_DIMINUTIONS = 235;

/**
 * Story 86-3 (AC-3b, C-3-33) — le chiffre de la **vente à option** du formulaire suisse. Miroir de
 * `CHIFFRE_OPTION` de `kesh-core` (`accounting/vat_form.rs:64`) : en TDFN (art. 77 al. 3 OTVA) et
 * au taux forfaitaire (art. 97 al. 3 OTVA), un code de vente qui porte ce chiffre n'est pas offert
 * (`codeOffertALaMethode`).
 */
export const CHIFFRE_OPTION = 205;

/** Les genres d'un code qu'une vente (article, ligne de facture) peut porter. */
const GENRES_DE_VENTE: readonly VatCodeKind[] = ['sale', 'outside'];

/**
 * Les genres proposés en tête pour un type de compte (C-1d-1) ; les autres codes valides vont
 * sous « Autres codes… ». Sans type, aucun filtre.
 */
export const GENRES_PAR_TYPE_DE_COMPTE: Record<AccountType, readonly VatCodeKind[]> = {
	Revenue: ['sale', 'outside'],
	Expense: ['purchase', 'acquisition', 'correction'],
	Asset: ['purchase', 'acquisition'],
	Liability: ['outside'],
};

/** L'état d'un code pour une méthode : désactivé, ou non valide pour la méthode. */
export type EtatDuCode = { inactive: boolean; horsMethode: boolean };

/** Une option de code : le code et son état (marques « (inactif) », « (hors méthode) »). */
export type OptionDeCode = { code: VatCodeResponse } & EtatDuCode;

/**
 * Un groupe d'options : un genre (en-tête `kindLabel`), ou `null` pour les valeurs gardées
 * (groupe à part, sans en-tête, en tête des principales).
 */
export type GroupeDOptions = { kind: VatCodeKind | null; options: OptionDeCode[] };

/** Les options du sélecteur : en tête, puis sous « Autres codes… ». */
export type OptionsDuSelecteur = { principales: GroupeDOptions[]; autres: GroupeDOptions[] };

/** Ce qui règle les options (voir `optionsDuSelecteur`). */
export type ParametresDuSelecteur = {
	/** Type du compte : filtre les principales par `GENRES_PAR_TYPE_DE_COMPTE`. */
	accountType: AccountType | null;
	/** Genre préféré (écran des codes) : les principales sont de ce seul genre ; l'emporte sur le type. */
	kind: VatCodeKind | null;
	/** Méthode de l'année ; `null` : toutes méthodes. */
	method: VatMethod | null;
	/** Posée : les codes d'une autre juridiction ne sont offerts nulle part. */
	jurisdiction: string | null;
	/** La valeur enregistrée (compte ou ligne ouverts, cible relue) ; `null` à la création. */
	stored: number | null;
	/** La valeur courante. */
	value: number | null;
	/** Un identifiant jamais offert (le code édité). */
	exclude: number | null;
	/**
	 * Story 83-4a (AC-15) — le code d'acquisition de la famille du code proposé
	 * (`acquisitionCodeId` de `GET /vat-codes/proposal`) : mis **en tête du groupe des
	 * acquisitions**, jamais sélectionné d'office. Absent ou `null` : l'ordre reçu.
	 */
	acquisitionEnTete?: number | null;
};

/** Juridiction d'un code ; `CH` s'il ne la porte pas. */
export function juridictionDe(code: VatCodeResponse): string {
	return code.jurisdiction ?? JURIDICTION_SUISSE;
}

/**
 * Story 85-4b (AC-1, C-4b-9) — **les codes qu'une vente peut porter** : la liste que reçoivent le
 * champ *Code TVA* de l'article et la colonne *Code* d'une ligne de facture, et elle seule. Genre
 * `sale` ou `outside`, juridiction suisse (`juridictionDe`), jamais une diminution (chiffre
 * `CHIFFRE_DIMINUTIONS`) — le contrôle que le serveur applique aux deux (85-4a, AC-1).
 *
 * ⚠️ **Ni l'activité ni la méthode ne sont filtrées ici** : le sélecteur le fait déjà (`offerts`
 * d'`optionsDuSelecteur`), et un code **porté** puis désactivé doit rester dans la liste pour
 * s'afficher par son libellé marqué (`stored`), et non « #id ».
 */
export function codesDeVente(codes: readonly VatCodeResponse[]): VatCodeResponse[] {
	return codes.filter(
		(c) =>
			GENRES_DE_VENTE.includes(c.kind) &&
			juridictionDe(c) === JURIDICTION_SUISSE &&
			c.formBox !== CHIFFRE_DIMINUTIONS,
	);
}

/** Story 85-7b (AC-3) — les genres d'un code qu'une ligne de facture fournisseur peut porter. */
const GENRES_D_ACHAT: readonly VatCodeKind[] = ['purchase', 'acquisition'];

/**
 * Story 85-7b (registre C-0-17, revue P1 M1, L2) — un code **sans impôt préalable** : genre
 * `purchase`, ni catégorie de taux ni chiffre du formulaire, suisse — reconnu par ses attributs,
 * jamais par son nom. **Le seul prédicat d'écran**, miroir d'`est_sans_impot_prealable`
 * (`kesh-core`), lu par la facture fournisseur, le sélecteur et l'assistant TVA de l'écriture ; sa
 * parité avec la ligne `purchase / none / none` de `HORS_ASSUJETTISSEMENT` est éprouvée par
 * `vat-code-select.test.ts`. Une telle ligne ne porte jamais de TVA (`SUPPLIER_LINE_VAT_NOT_ALLOWED`).
 */
export function codeSansImpotPrealable(c: VatCodeResponse | undefined): boolean {
	return (
		c !== undefined &&
		c.kind === 'purchase' &&
		c.rateCategory === null &&
		c.formBox === null &&
		juridictionDe(c) === JURIDICTION_SUISSE
	);
}

/**
 * Story 85-7b (revue P1 M1, revue P3 MEDIUM-1 ; C-82-1b-12) — **la** règle de méthode du code
 * « sans impôt préalable » : en méthode connue autre qu'effective (TDFN, forfait), aucun impôt
 * préalable ne se déduit, et ce code, valable en toutes méthodes, n'y distingue rien — ni offert
 * au sélecteur (`optionsDuSelecteur`), ni placé par une proposition (toute proposition à une date
 * assujettie, Story 85-8a2). Miroir
 * de `offert_a_la_methode` (`kesh-core`, `vat_lines_documents.rs`). `method` nul : non assujetti
 * ou inconnu, la règle ne s'applique pas.
 */
export function codeOffertALaMethode(c: VatCodeResponse, method: VatMethod | null): boolean {
	// Story 86-3 (AC-3b) : en TDFN et au taux forfaitaire, ni la vente imposable sans activité ni
	// la vente à option ne sont offertes (miroir de `vente_offerte_a_la_methode`, `kesh-core`).
	return !(
		methodeTdfn(method) &&
		(codeSansImpotPrealable(c) || venteImposableSansActivite(c) || venteAOption(c))
	);
}

/**
 * Story 86-3 (AC-3b, C-3-33 ; décision Q-4c-3) — une **vente imposable sans activité** : genre
 * `sale`, aucun chiffre du formulaire, aucune activité (`activityId`, posé par 86-2). Miroir du
 * prédicat `vente_imposable` de `kesh-core` complété de l'activité : en TDFN et au taux forfaitaire,
 * une telle vente n'est pas offerte (`codeOffertALaMethode`), seul un code d'activité la compte au
 * décompte. Reconnue par ses attributs, jamais par son nom.
 */
export function venteImposableSansActivite(c: VatCodeResponse): boolean {
	return c.kind === 'sale' && (c.formBox ?? null) === null && (c.activityId ?? null) === null;
}

/**
 * Story 86-3 (AC-3b ; art. 77 al. 3 et 97 al. 3 OTVA) — une **vente à option** : genre `sale`, chiffre
 * `CHIFFRE_OPTION`. Non offerte en TDFN ni au taux forfaitaire (`codeOffertALaMethode`).
 */
function venteAOption(c: VatCodeResponse): boolean {
	return c.kind === 'sale' && c.formBox === CHIFFRE_OPTION;
}

/**
 * Story 85-7b (AC-3, C-7b-5) — **les codes qu'une ligne de facture fournisseur peut porter** : la
 * seule liste que reçoit la colonne *Code* de ses lignes. Genre `purchase` ou `acquisition`,
 * juridiction suisse (`juridictionDe`, la même constante que `codesDeVente`) — le contrôle du
 * serveur (`SUPPLIER_LINE_VAT_CODE_KIND`, 85-7a AC-6). Une ligne de **TVA seule** (`tvaSeule`) :
 * le genre `purchase` seul, comme la forme ordinaire du serveur, **sans le code sans impôt
 * préalable**, que le serveur y refuse toujours (`SUPPLIER_LINE_VAT_NOT_ALLOWED`, revue P1 M2).
 *
 * ⚠️ **Ni l'activité ni la méthode ne sont filtrées ici** (comme `codesDeVente`) : le sélecteur le
 * fait, et un code porté puis désactivé doit rester dans la liste pour s'afficher par son libellé.
 */
export function codesDAchat(
	codes: readonly VatCodeResponse[],
	options: { tvaSeule?: boolean } = {},
): VatCodeResponse[] {
	const genres: readonly VatCodeKind[] = options.tvaSeule ? ['purchase'] : GENRES_D_ACHAT;
	return codes.filter(
		(c) =>
			genres.includes(c.kind) &&
			juridictionDe(c) === JURIDICTION_SUISSE &&
			!(options.tvaSeule && codeSansImpotPrealable(c)),
	);
}

/**
 * Le **prédicat d'état** d'un code, seule source des marques (liste ouverte et champ fermé) :
 * inactif, ou non valide pour `method` (`null` : jamais hors méthode).
 */
export function etatDuCode(code: VatCodeResponse, method: VatMethod | null): EtatDuCode {
	return {
		inactive: !code.active,
		horsMethode: method !== null && !code.methods.includes(method),
	};
}

/**
 * Regroupe par genre, **dans l'ordre de la liste reçue** (jamais retriée) ; `enTete` met le
 * groupe de ce genre en premier.
 */
function grouper(codes: VatCodeResponse[], method: VatMethod | null, enTete: VatCodeKind | null): GroupeDOptions[] {
	const groupes = new Map<VatCodeKind, OptionDeCode[]>();
	if (enTete !== null) groupes.set(enTete, []);
	for (const c of codes) {
		const liste = groupes.get(c.kind) ?? [];
		liste.push({ code: c, ...etatDuCode(c, method) });
		groupes.set(c.kind, liste);
	}
	return [...groupes.entries()].filter(([, l]) => l.length > 0).map(([kind, options]) => ({ kind, options }));
}

/** Le groupe des acquisitions, l'option `id` en tête (les autres dans l'ordre reçu). */
function acquisitionEnTete(g: GroupeDOptions, id: number): GroupeDOptions {
	const tete = g.options.filter((o) => o.code.id === id);
	return { kind: g.kind, options: [...tete, ...g.options.filter((o) => o.code.id !== id)] };
}

/**
 * Les options du sélecteur (AC-1.2).
 *
 * - **offerts** : les codes actifs, valides pour `method`, autres qu'`exclude`, et — si
 *   `jurisdiction` est posée — de cette juridiction ;
 * - **principales** : les offerts de la juridiction `jurisdiction ?? 'CH'` dont le genre passe
 *   le filtre (`[kind]`, sinon `GENRES_PAR_TYPE_DE_COMPTE[accountType]`, sinon aucun) ;
 * - **autres** : les offerts hors de ce filtre ou d'une autre juridiction ;
 * - **valeurs gardées** : `stored` puis `value`, chacune si elle n'est pas offerte et figure
 *   dans `codes`, ajoutée en tête des principales (groupe `kind: null`), avec son état.
 *   `stored` vient du compte ou de la ligne ouverts, **non de `value`** : l'option d'un code
 *   inactif ne disparaît pas au premier autre choix (règle de `vatDefaultOptions`, 81-5b).
 */
export function optionsDuSelecteur(codes: readonly VatCodeResponse[], p: ParametresDuSelecteur): OptionsDuSelecteur {
	const juridictionPrincipale = p.jurisdiction ?? JURIDICTION_SUISSE;
	const genres: readonly VatCodeKind[] | null =
		p.kind !== null ? [p.kind] : p.accountType !== null ? GENRES_PAR_TYPE_DE_COMPTE[p.accountType] : null;

	// Story 85-7b (revue P1 M1, C-82-1b-12) : en méthode connue autre qu'effective (TDFN, forfait),
	// pas d'impôt préalable — le code « sans impôt préalable », valable en toutes méthodes, n'y
	// distingue rien : ni offert ni compté (l'assistant de l'écriture reste masqué pour un achat).
	// Une seule règle, `codeOffertALaMethode`, que toute proposition à une date assujettie lit aussi.
	const offerts = codes.filter(
		(c) =>
			c.active &&
			(p.method === null || c.methods.includes(p.method)) &&
			codeOffertALaMethode(c, p.method) &&
			c.id !== p.exclude &&
			(p.jurisdiction === null || juridictionDe(c) === p.jurisdiction),
	);
	const estPrincipal = (c: VatCodeResponse) =>
		juridictionDe(c) === juridictionPrincipale && (genres === null || genres.includes(c.kind));

	const enTete = p.acquisitionEnTete ?? null;
	const famille = (groupes: GroupeDOptions[]) =>
		enTete === null ? groupes : groupes.map((g) => (g.kind === 'acquisition' ? acquisitionEnTete(g, enTete) : g));
	const principales = famille(grouper(offerts.filter(estPrincipal), p.method, null));
	const autres = famille(
		grouper(
			offerts.filter((c) => !estPrincipal(c)),
			p.method,
			p.kind,
		),
	);

	const idsOfferts = new Set(offerts.map((c) => c.id));
	const gardees: OptionDeCode[] = [];
	for (const id of [p.stored, p.value]) {
		if (id === null || idsOfferts.has(id) || gardees.some((g) => g.code.id === id)) continue;
		const c = codes.find((x) => x.id === id);
		if (c) gardees.push({ code: c, ...etatDuCode(c, p.method) });
	}

	return {
		principales: gardees.length > 0 ? [{ kind: null, options: gardees }, ...principales] : principales,
		autres,
	};
}

/**
 * Un taux court (C-1d-6) : le **nombre** seul, sans zéro final, au séparateur décimal de la
 * langue (« 8,1 » en `fr-CH`, « 8.1 » en `de-CH`, `it-CH` et `en-CH`) ; le « % » est dans le
 * gabarit. Il passe par la fonction suisse commune des taux (`formatSwissRate`), sans formateur
 * `Intl` (garde de la Story 94-10, `montants-sans-intl.test.ts`).
 */
export function tauxCourt(rate: string, locale: string): string {
	return formatSwissRate(rate, locale);
}

/**
 * Le libellé d'une option (AC-1.3) : « nom clair, taux (CODE · chiffre) », le taux et le
 * chiffre lus dans `code.atDate`. Sans `atDate` (liste lue sans date) : aucun taux, le chiffre
 * posé s'il existe. Un code d'une autre juridiction porte sa juridiction à la place du chiffre
 * (celui-ci étant du décompte suisse, C-1d-2). Une clé littérale par variante.
 *
 * Story 86-2 (C-2-5) : un code d'activité (`activityId`), dont l'activité est résolue par
 * `activite`, porte « act. <numéro> <libellé> » à la place du chiffre ; le taux reste le taux
 * légal à la date. Activité non résolue : le libellé sans chiffre ni activité.
 */
export function libelleOption(code: VatCodeResponse, locale: string, activite?: ResolveurDActivite): string {
	const name = codeLabel(code);
	const rate = code.atDate?.rate ?? null;
	const taux = rate === null ? null : tauxCourt(rate, locale);
	if ((code.activityId ?? null) !== null) {
		const a = activiteDe(code, activite);
		if (!a) {
			return taux === null
				? i18nMsg('vat-codes-select-option-no-rate-no-box', '{ $name } ({ $code })', { name, code: code.code })
				: i18nMsg('vat-codes-select-option-no-box', '{ $name }, { $rate } % ({ $code })', {
						name,
						rate: taux,
						code: code.code,
					});
		}
		return taux === null
			? i18nMsg('vat-codes-select-option-activity-no-rate', '{ $name } ({ $code } · act. { $number } { $activity })', {
					name,
					code: code.code,
					number: a.activityNumber,
					activity: a.label,
				})
			: i18nMsg('vat-codes-select-option-activity', '{ $name }, { $rate } % ({ $code } · act. { $number } { $activity })', {
					name,
					rate: taux,
					code: code.code,
					number: a.activityNumber,
					activity: a.label,
				});
	}
	const juridiction = juridictionDe(code);
	if (juridiction !== JURIDICTION_SUISSE) {
		if (taux === null) {
			return i18nMsg('vat-codes-select-option-foreign-no-rate', '{ $name } ({ $code } · { $jurisdiction })', {
				name,
				code: code.code,
				jurisdiction: juridiction,
			});
		}
		return i18nMsg('vat-codes-select-option-foreign', '{ $name }, { $rate } % ({ $code } · { $jurisdiction })', {
			name,
			rate: taux,
			code: code.code,
			jurisdiction: juridiction,
		});
	}
	// Story 83-4a (AC-16) : le `formBox` posé d'une acquisition est le chiffre de sa déduction,
	// non celui du code ; sans date, une acquisition n'affiche aucun chiffre.
	const box = code.atDate ? code.atDate.formBox : code.kind === 'acquisition' ? null : code.formBox;
	switch (true) {
		case taux !== null && box !== null:
			return i18nMsg('vat-codes-select-option', '{ $name }, { $rate } % ({ $code } · { $box })', {
				name,
				rate: taux as string,
				code: code.code,
				box: box as number,
			});
		case taux !== null:
			return i18nMsg('vat-codes-select-option-no-box', '{ $name }, { $rate } % ({ $code })', {
				name,
				rate: taux as string,
				code: code.code,
			});
		case box !== null:
			return i18nMsg('vat-codes-select-option-no-rate', '{ $name } ({ $code } · { $box })', {
				name,
				code: code.code,
				box: box as number,
			});
		default:
			return i18nMsg('vat-codes-select-option-no-rate-no-box', '{ $name } ({ $code })', {
				name,
				code: code.code,
			});
	}
}

/** Sans casse ni accents, espaces de tête et de queue ôtés. */
function normaliser(texte: string): string {
	return texte
		.normalize('NFD')
		.replace(/\p{Diacritic}/gu, '')
		.toLowerCase()
		.trim();
}

/**
 * Une option correspond-elle à la saisie (C-1d-14) ? Nom clair, description et code par
 * **sous-chaîne** ; chiffre (posé ou à la date) par **début** du nombre écrit en décimal.
 */
function correspond(code: VatCodeResponse, saisie: string, activite?: ResolveurDActivite): boolean {
	const textes = [codeLabel(code), codeDescription(code) ?? '', code.code];
	if (textes.some((t) => normaliser(t).includes(saisie))) return true;
	// Story 86-2 (AC-11) : le numéro de l'activité par début, son libellé par sous-chaîne.
	const a = activiteDe(code, activite);
	if (a && (normaliser(a.activityNumber).startsWith(saisie) || normaliser(a.label).includes(saisie))) return true;
	const chiffres = [code.formBox, code.atDate?.formBox ?? null];
	return chiffres.some((b) => b !== null && String(b).startsWith(saisie));
}

/** Les options qui correspondent à la saisie ; une saisie vide (ou d'espaces) ne filtre rien. */
export function filtrer(options: OptionsDuSelecteur, saisie: string, activite?: ResolveurDActivite): OptionsDuSelecteur {
	const q = normaliser(saisie);
	if (q === '') return options;
	const garder = (groupes: GroupeDOptions[]) =>
		groupes
			.map((g) => ({ kind: g.kind, options: g.options.filter((o) => correspond(o.code, q, activite)) }))
			.filter((g) => g.options.length > 0);
	return { principales: garder(options.principales), autres: garder(options.autres) };
}

/**
 * Le libellé d'un code suivi de ses marques d'état (« (inactif) », « (hors méthode) » ; Story
 * 86-2 : « (activité inactive) » pour un code dont l'activité résolue est désactivée).
 */
export function libelleMarque(option: OptionDeCode, locale: string, activite?: ResolveurDActivite): string {
	let texte = libelleOption(option.code, locale, activite);
	if (option.inactive) texte += ` ${i18nMsg('vat-codes-inactive-mark', '(inactif)')}`;
	if (option.horsMethode) texte += ` ${i18nMsg('vat-codes-select-off-method-mark', '(hors méthode)')}`;
	if (activiteDe(option.code, activite)?.active === false) {
		texte += ` ${i18nMsg('vat-codes-select-activity-inactive-mark', '(activité inactive)')}`;
	}
	return texte;
}

/**
 * D'où vient une valeur proposée (`GET /vat-codes/proposal`), `null` pour une valeur choisie.
 * Story 85-4b (AC-2 (a)) : `article`, le code de l'article d'une ligne de facture (ou son
 * équivalent pour la méthode de la date, rendu sous la même source, 85-4a C-4a-9).
 */
export type ProvenanceDuCode = 'article' | 'account' | 'equivalence' | null;

/**
 * Le texte du champ fermé (AC-1.5). La valeur liée reste l'identifiant : ce texte n'est que
 * de l'affichage.
 *
 * - sans code : « Aucune » ;
 * - valeur absente de `codes` (liste périmée) : « #<id> », sans marque ni provenance ;
 * - proposée par l'article : « Selon l'article : <libellé> » (Story 85-4b) ; par le compte :
 *   « Selon compte : <libellé> » ; par équivalence : « Selon compte, équivalent pour la
 *   méthode : <libellé> » ;
 * - choisie, égale au défaut du compte : « <libellé> (défaut du compte) » ;
 * - sinon le libellé. Le libellé porte ses marques d'état (`etatDuCode`).
 */
export function texteDeValeur(p: {
	value: number | null;
	provenance: ProvenanceDuCode;
	accountDefault: number | null;
	codes: readonly VatCodeResponse[];
	method: VatMethod | null;
	locale: string;
	/** Story 86-2 — le résolveur d'activité (facultatif). */
	activite?: ResolveurDActivite;
}): string {
	if (p.value === null) return i18nMsg('vat-codes-select-none', 'Aucune');
	const code = p.codes.find((c) => c.id === p.value);
	if (!code) return `#${p.value}`;
	const label = libelleMarque({ code, ...etatDuCode(code, p.method) }, p.locale, p.activite);
	if (p.provenance === 'article') {
		return i18nMsg('vat-codes-select-by-article', 'Selon l’article : { $label }', { label });
	}
	if (p.provenance === 'account') return i18nMsg('vat-codes-select-by-account', 'Selon compte : { $label }', { label });
	if (p.provenance === 'equivalence') {
		return i18nMsg('vat-codes-select-by-equivalence', 'Selon compte, équivalent pour la méthode : { $label }', {
			label,
		});
	}
	if (p.value === p.accountDefault) {
		return i18nMsg('vat-codes-select-account-default', '{ $label } (défaut du compte)', { label });
	}
	return label;
}
