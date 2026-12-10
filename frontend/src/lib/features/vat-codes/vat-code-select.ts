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

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissAmount } from '$lib/shared/utils/amount-format';
import type { AccountType } from '$lib/features/accounts/accounts.types';
import { codeDescription, codeLabel } from './vat-codes-labels';
import type { VatCodeKind, VatCodeResponse, VatMethod } from './vat-codes.types';

/** La juridiction du décompte suisse, et celle d'un code qui ne la rend pas (fixtures antérieures). */
const SUISSE = 'CH';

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
function juridictionDe(code: VatCodeResponse): string {
	return code.jurisdiction ?? SUISSE;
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
	const juridictionPrincipale = p.jurisdiction ?? SUISSE;
	const genres: readonly VatCodeKind[] | null =
		p.kind !== null ? [p.kind] : p.accountType !== null ? GENRES_PAR_TYPE_DE_COMPTE[p.accountType] : null;

	const offerts = codes.filter(
		(c) =>
			c.active &&
			(p.method === null || c.methods.includes(p.method)) &&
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
 * Un taux court (C-1d-6) : le **nombre** seul, sans zéro final, en forme suisse — point
 * décimal, quelle que soit la langue (« 8.1 », « 2.6 », « 100 ») ; le « % » est dans le
 * gabarit. Il passe par la fonction suisse commune des montants (`formatSwissAmount`,
 * Story 94-10, #1953), avec autant de décimales que la chaîne en porte après les zéros finaux :
 * aucun formateur `Intl` (garde `montants-sans-intl.test.ts`). La chaîne est lue par `Big`,
 * exacte. *(Avant la fusion de la v0.26.0 dans la release des Epics 81 à 83, le séparateur
 * suivait la locale : « 8,1 » en `fr-CH`.)*
 */
export function tauxCourt(rate: string): string {
	const exact = new Big(rate);
	const [, fraction = ''] = exact.toString().split('.');
	return formatSwissAmount(exact, fraction.length);
}

/**
 * Le libellé d'une option (AC-1.3) : « nom clair, taux (CODE · chiffre) », le taux et le
 * chiffre lus dans `code.atDate`. Sans `atDate` (liste lue sans date) : aucun taux, le chiffre
 * posé s'il existe. Un code d'une autre juridiction porte sa juridiction à la place du chiffre
 * (celui-ci étant du décompte suisse, C-1d-2). Une clé littérale par variante. `_locale` est
 * gardé pour les appelants : le taux ne dépend plus de la langue (`tauxCourt`).
 */
export function libelleOption(code: VatCodeResponse, _locale: string): string {
	const name = codeLabel(code);
	const rate = code.atDate?.rate ?? null;
	const taux = rate === null ? null : tauxCourt(rate);
	const juridiction = juridictionDe(code);
	if (juridiction !== SUISSE) {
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
function correspond(code: VatCodeResponse, saisie: string): boolean {
	const textes = [codeLabel(code), codeDescription(code) ?? '', code.code];
	if (textes.some((t) => normaliser(t).includes(saisie))) return true;
	const chiffres = [code.formBox, code.atDate?.formBox ?? null];
	return chiffres.some((b) => b !== null && String(b).startsWith(saisie));
}

/** Les options qui correspondent à la saisie ; une saisie vide (ou d'espaces) ne filtre rien. */
export function filtrer(options: OptionsDuSelecteur, saisie: string): OptionsDuSelecteur {
	const q = normaliser(saisie);
	if (q === '') return options;
	const garder = (groupes: GroupeDOptions[]) =>
		groupes
			.map((g) => ({ kind: g.kind, options: g.options.filter((o) => correspond(o.code, q)) }))
			.filter((g) => g.options.length > 0);
	return { principales: garder(options.principales), autres: garder(options.autres) };
}

/** Le libellé d'un code suivi de ses marques d'état (« (inactif) », « (hors méthode) »). */
export function libelleMarque(option: OptionDeCode, locale: string): string {
	let texte = libelleOption(option.code, locale);
	if (option.inactive) texte += ` ${i18nMsg('vat-codes-inactive-mark', '(inactif)')}`;
	if (option.horsMethode) texte += ` ${i18nMsg('vat-codes-select-off-method-mark', '(hors méthode)')}`;
	return texte;
}

/** D'où vient une valeur proposée (`GET /vat-codes/proposal`), `null` pour une valeur choisie. */
export type ProvenanceDuCode = 'account' | 'equivalence' | null;

/**
 * Le texte du champ fermé (AC-1.5). La valeur liée reste l'identifiant : ce texte n'est que
 * de l'affichage.
 *
 * - sans code : « Aucune » ;
 * - valeur absente de `codes` (liste périmée) : « #<id> », sans marque ni provenance ;
 * - proposée par le compte : « Selon compte : <libellé> » ; par équivalence : « Selon compte,
 *   équivalent pour la méthode : <libellé> » ;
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
}): string {
	if (p.value === null) return i18nMsg('vat-codes-select-none', 'Aucune');
	const code = p.codes.find((c) => c.id === p.value);
	if (!code) return `#${p.value}`;
	const label = libelleMarque({ code, ...etatDuCode(code, p.method) }, p.locale);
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
