/**
 * Story 82-3a (AC-7) — la page « Codes TVA par défaut », en fonctions pures (patron de
 * `group-proposals.ts`) : les choix de l'utilisateur sur les propositions de Kesh, les lignes
 * affichées, et les lots envoyés à `POST /api/v1/accounts/vat-defaults`.
 *
 * **Accepter** = laisser le code proposé ; **corriger** = en choisir un autre ; **laisser vide** =
 * « Aucune » ou décocher. Rien ne part sans le bouton « Appliquer » : Kesh propose, il ne pose
 * jamais un défaut de lui-même (conception § 0, principe 6).
 */

import type {
	ApplyVatDefaultsRequest,
	VatDefaultExcluded,
	VatDefaultProposalAccount,
} from './accounts.types';

/** Borne du lot côté serveur (`MAX_VAT_DEFAULTS_PER_REQUEST`, C-82-3a-8) : la page découpe au-delà. */
export const MAX_VAT_DEFAULTS_PER_REQUEST = 500;

/** Le choix de l'utilisateur pour un compte : le code (ou `null`) et la case « appliquer ». */
export interface ChoixDefaut {
	code: number | null;
	appliquer: boolean;
}

/** Les choix, par identifiant de compte. */
export type ChoixDefauts = Record<number, ChoixDefaut>;

/** Les choix de départ : le code proposé, case cochée quand il y en a un. */
export function choixInitiaux(accounts: readonly VatDefaultProposalAccount[]): ChoixDefauts {
	const choix: ChoixDefauts = {};
	for (const a of accounts) {
		const code = a.proposal.vatCodeId;
		choix[a.accountId] = { code, appliquer: code !== null };
	}
	return choix;
}

/** Choisir un code (ou « Aucune ») : la case suit — cochée avec un code, décochée sans. */
export function choisirCode(choix: ChoixDefauts, accountId: number, code: number | null): ChoixDefauts {
	return { ...choix, [accountId]: { code, appliquer: code !== null } };
}

/** Cocher ou décocher « appliquer » ; une ligne sans code ne se coche pas. */
export function basculerAppliquer(choix: ChoixDefauts, accountId: number, on: boolean): ChoixDefauts {
	const actuel = choix[accountId] ?? { code: null, appliquer: false };
	return { ...choix, [accountId]: { ...actuel, appliquer: on && actuel.code !== null } };
}

/**
 * Les lignes affichées : celles qui ont une proposition de code, et celles où l'utilisateur a
 * choisi un code ; toutes avec le filtre « afficher aussi les comptes sans proposition ».
 *
 * Une ligne sans proposition à laquelle on a choisi un code reste affichée quand on referme le
 * filtre (revue de code P1, L-2) : ce que « Appliquer » enverra est toujours sous les yeux,
 * aucun choix n'est abandonné en silence.
 */
export function lignesVisibles(
	accounts: readonly VatDefaultProposalAccount[],
	afficherSansProposition: boolean,
	choix: ChoixDefauts = {},
): VatDefaultProposalAccount[] {
	return accounts.filter(
		(a) =>
			afficherSansProposition || a.proposal.vatCodeId !== null || (choix[a.accountId]?.code ?? null) !== null,
	);
}

/** Les éléments à envoyer : les lignes données, cochées, avec un code. */
function elements(lignes: readonly VatDefaultProposalAccount[], choix: ChoixDefauts) {
	return lignes.flatMap((a) => {
		const c = choix[a.accountId];
		return c && c.appliquer && c.code !== null
			? [{ accountId: a.accountId, version: a.version, vatCodeId: c.code }]
			: [];
	});
}

/** Le nombre d'éléments que « Appliquer (N) » enverra. */
export function nombreAAppliquer(lignes: readonly VatDefaultProposalAccount[], choix: ChoixDefauts): number {
	return elements(lignes, choix).length;
}

/**
 * Les corps à envoyer, un appel par lot de `MAX_VAT_DEFAULTS_PER_REQUEST` au plus (appels
 * séquentiels) ; aucun lot quand rien n'est coché. Une ligne laissée vide n'y figure pas.
 */
export function lotsAEnvoyer(
	lignes: readonly VatDefaultProposalAccount[],
	choix: ChoixDefauts,
	taille: number = MAX_VAT_DEFAULTS_PER_REQUEST,
): ApplyVatDefaultsRequest[] {
	const tous = elements(lignes, choix);
	const lots: ApplyVatDefaultsRequest[] = [];
	for (let i = 0; i < tous.length; i += taille) lots.push({ accounts: tous.slice(i, i + taille) });
	return lots;
}

/** Le nombre total de comptes non listés. */
export function totalExclus(e: VatDefaultExcluded): number {
	return e.withDefault + e.vatAccounts + e.notPostable + e.archived;
}
