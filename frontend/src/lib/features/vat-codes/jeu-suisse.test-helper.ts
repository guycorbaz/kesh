/**
 * Story 81-1d — le jeu suisse de trente et un codes (Story 83-4a : deux familles d'acquisitions ;
 * Story 85-7b : l'achat sans impôt préalable, `SANSIP` ; Story 85-6b1 : les services à un
 * assujetti de l'UE, `PSETRUE`),
 * tel que `GET /vat-codes` le rend (genre
 * dans l'ordre de déclaration, puis code), et sa lecture à une date (`atDate`), pour les tests
 * du sélecteur de code TVA.
 *
 * Les taux et chiffres à la date sont ceux du jeu suisse (8,1 % dès 2024, 7,7 % avant) : une
 * **fixture**, non un calcul de l'écran — l'écran les lit du serveur (C-1d-4).
 *
 * ⚠️ Module de test : il n'est importé que par des `*.test.ts`.
 */
import { VAT_CODE_KINDS, type VatCodeKind, type VatCodeResponse, type VatMethod } from './vat-codes.types';

const EFF: VatMethod[] = ['effective'];
const TOUTES: VatMethod[] = ['effective', 'net_tax_rate', 'flat_rate'];

/** `[code, genre, chiffre posé, catégorie, méthodes]`, dans l'ordre de `JEU_SUISSE` (`kesh-core`). */
const JEU: [string, VatCodeKind, number | null, string | null, VatMethod[]][] = [
	['TVA', 'sale', null, 'normal', EFF],
	['TVARED', 'sale', null, 'reduced', EFF],
	['TVAHEB', 'sale', null, 'special', EFF],
	// Story 86-4c (AC-17) : l'option, méthode effective seule (art. 77 al. 3 OTVA pour la TDFN,
	// art. 97 al. 3 OTVA pour le forfait).
	['OPTION', 'sale', 205, 'normal', EFF],
	['DIMCP', 'sale', 235, 'normal', EFF],
	['DIMCPRED', 'sale', 235, 'reduced', EFF],
	['DIMCPHEB', 'sale', 235, 'special', EFF],
	['EXPORT', 'sale', 220, null, TOUTES],
	['EXONERE', 'sale', 220, null, TOUTES],
	['PSETR', 'sale', 221, null, TOUTES],
	['TRANSF', 'sale', 225, null, TOUTES],
	['EXCLU', 'sale', 230, null, TOUTES],
	['DIVERS', 'sale', 280, null, TOUTES],
	['APSETRM', 'acquisition', 400, 'normal', TOUTES],
	['APSETRMRED', 'acquisition', 400, 'reduced', TOUTES],
	['APSETRI', 'acquisition', 405, 'normal', TOUTES],
	['APSETRIRED', 'acquisition', 405, 'reduced', TOUTES],
	['IPM', 'purchase', 400, 'normal', EFF],
	['IPMRED', 'purchase', 400, 'reduced', EFF],
	['IPMHEB', 'purchase', 400, 'special', EFF],
	['IPI', 'purchase', 405, 'normal', EFF],
	['IPIRED', 'purchase', 405, 'reduced', EFF],
	['IPIHEB', 'purchase', 405, 'special', EFF],
	['DEGR', 'correction', 410, null, EFF],
	['COR', 'correction', 415, 'normal', TOUTES],
	['CORRED', 'correction', 415, 'reduced', TOUTES],
	['REDDED', 'correction', 420, null, EFF],
	['SUBV', 'outside', 900, null, TOUTES],
	['DONS', 'outside', 910, null, TOUTES],
	// Story 85-7b (registre C-0-17) — l'achat sans impôt préalable : genre `purchase`, ni chiffre
	// ni catégorie. Placé au jeu suisse après `IPIHEB` ; écrit ici **en dernier** pour que les
	// vingt-neuf codes d'avant gardent leurs identifiants (1 à 29) : il reçoit le 30. La liste
	// rendue est triée comme le serveur (genre puis code), où il prend sa place.
	['SANSIP', 'purchase', null, null, TOUTES],
	// Story 85-6b1 (AC-2) — les services à un assujetti de l'UE (autoliquidation) : vente, 221,
	// sans catégorie. Placé au jeu suisse après `PSETR` ; écrit ici **en dernier** (précédent
	// `SANSIP`) pour que les trente codes d'avant gardent leurs identifiants (1 à 30) : il reçoit
	// le 31. Son attribut d'autoliquidation est posé par `AVEC_AUTOLIQUIDATION` (Story 85-6b2).
	['PSETRUE', 'sale', 221, null, TOUTES],
];

/**
 * Story 85-6b2 (AC-3) — les codes du jeu qui portent l'attribut d'autoliquidation
 * (`reverseCharge`), lus par `jeuSuisse()` : le quintuplet de `JEU` n'a pas de place pour lui.
 */
const AVEC_AUTOLIQUIDATION: ReadonlySet<string> = new Set(['PSETRUE']);

/** Un code de fixture ; `over` remplace des champs. */
export function codeDeFixture(over: Partial<VatCodeResponse> & { id: number; code: string }): VatCodeResponse {
	return {
		label: `vat-code-std-${over.code.toLowerCase()}`,
		kind: 'sale',
		formBox: null,
		rateCategory: null,
		methods: EFF,
		deductiblePct: '100.00',
		active: true,
		version: 1,
		inUse: false,
		equivalences: [],
		jurisdiction: 'CH',
		// Story 85-6b2 (AC-3) : sans attribut d'autoliquidation par défaut.
		reverseCharge: false,
		...over,
	};
}

/**
 * Les trente et un codes, identifiants 1 à 29 dans l'ordre de `JEU_SUISSE`, 30 pour `SANSIP`
 * (Story 85-7b) et 31 pour `PSETRUE` (Story 85-6b1), triés comme le serveur.
 */
export function jeuSuisse(): VatCodeResponse[] {
	const codes = JEU.map(([code, kind, formBox, rateCategory, methods], i) =>
		codeDeFixture({
			id: i + 1,
			code,
			kind,
			formBox,
			rateCategory,
			methods: [...methods],
			reverseCharge: AVEC_AUTOLIQUIDATION.has(code),
		}),
	);
	const rang = (k: VatCodeKind) => VAT_CODE_KINDS.indexOf(k);
	return codes.sort((a, b) => rang(a.kind) - rang(b.kind) || a.code.localeCompare(b.code));
}

const TAUX: Record<string, [string, string]> = {
	normal: ['7.70', '8.10'],
	reduced: ['2.50', '2.60'],
	special: ['3.70', '3.80'],
};
const CHIFFRE_DE_VENTE: Record<string, [number, number]> = {
	normal: [302, 303],
	reduced: [312, 313],
	special: [342, 343],
};

/** Les codes tels que `GET /vat-codes?date=` les rendrait à `date` (fixture du jeu suisse). */
export function aLaDate(codes: VatCodeResponse[], date: string): VatCodeResponse[] {
	const i = date >= '2024-01-01' ? 1 : 0;
	return codes.map((c) => {
		const rate = c.rateCategory ? (TAUX[c.rateCategory]?.[i] ?? null) : null;
		let formBox = c.formBox;
		if (formBox === null && c.kind === 'sale' && c.rateCategory) formBox = CHIFFRE_DE_VENTE[c.rateCategory][i];
		// Story 83-4a : le `formBox` posé d'une acquisition est sa déduction ; à la date, la dette.
		if (c.kind === 'acquisition') formBox = i === 1 ? 383 : 382;
		return { ...c, atDate: { date, rate, formBox } };
	});
}

/** Le code de fixture de ce `code` (lève s'il manque : une fixture fausse ne passe pas en silence). */
export function par(codes: VatCodeResponse[], code: string): VatCodeResponse {
	const c = codes.find((x) => x.code === code);
	if (!c) throw new Error(`fixture : code ${code} absent`);
	return c;
}
