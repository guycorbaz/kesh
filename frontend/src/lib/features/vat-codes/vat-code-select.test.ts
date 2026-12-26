/**
 * Story 81-1d (#394, AC-1) — les fonctions pures du sélecteur de code TVA : filtre par type
 * de compte et par méthode, « Autres codes… », groupes par genre, valeurs gardées, libellé
 * daté, recherche, texte du champ fermé.
 *
 * Le double d'`i18nMsg` **substitue les arguments** et sert les gabarits français (fallbacks,
 * égaux au catalogue `fr-CH`) : sans quoi aucun libellé à arguments ne serait vérifié
 * (validation P2, L-7).
 */
import { describe, it, expect, vi } from 'vitest';

const NOMS: Record<string, string> = {
	'vat-code-std-tva': 'Ventes au taux normal',
	'vat-code-std-tva-description': 'Livraisons et prestations au taux normal',
	'vat-code-std-export': 'Exportation de biens',
	'vat-code-std-ipm': 'Impôt préalable — matériel et prestations',
	'vat-code-std-ipi': 'Impôt préalable — investissements et charges',
	'vat-code-std-ipi-description': "Investissements et autres charges d'exploitation, taux normal",
	'vat-code-std-ipired': 'Impôt préalable — investissements et charges (taux réduit)',
	'vat-code-std-ipiheb': 'Impôt préalable — investissements et charges (taux spécial)',
	'vat-code-std-subv': 'Subventions et taxes de séjour',
	'vat-code-std-dons': 'Dons, dividendes, dédommagements',
	'vat-code-std-degr': "Dégrèvement ultérieur de l'impôt préalable",
};

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		const brut = NOMS[k] ?? fallback;
		return args ? brut.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : brut;
	},
}));

import {
	CHIFFRE_DIMINUTIONS,
	CHIFFRE_OPTION,
	codeOffertALaMethode,
	venteImposableSansActivite,
	GENRES_PAR_TYPE_DE_COMPTE,
	JURIDICTION_SUISSE,
	codesDAchat,
	codeSansImpotPrealable,
	codesDeVente,
	etatDuCode,
	juridictionDe,
	filtrer,
	libelleMarque,
	libelleOption,
	optionsDuSelecteur,
	tauxCourt,
	texteDeValeur,
	type GroupeDOptions,
	type OptionsDuSelecteur,
} from './vat-code-select';
import { aLaDate, codeDeFixture, jeuSuisse, par } from './jeu-suisse.test-helper';
import { exigeLAssujettissement } from '$lib/features/provider/vat-proposal';
import type { VatMethod } from './vat-codes.types';
import type { AccountType } from '$lib/features/accounts/accounts.types';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');

/** Les codes d'une liste de groupes, à plat. */
const codesDe = (groupes: GroupeDOptions[]) => groupes.flatMap((g) => g.options.map((o) => o.code.code));
/** Les genres des groupes (`null` : valeurs gardées). */
const genresDe = (groupes: GroupeDOptions[]) => groupes.map((g) => g.kind);
const tous = (o: OptionsDuSelecteur) => [...codesDe(o.principales), ...codesDe(o.autres)];

const BASE = {
	accountType: null,
	kind: null,
	method: null,
	jurisdiction: null,
	stored: null,
	value: null,
	exclude: null,
} as const;

describe('GENRES_PAR_TYPE_DE_COMPTE (C-1d-1)', () => {
	it('les quatre types d’AccountType', () => {
		expect(GENRES_PAR_TYPE_DE_COMPTE).toEqual({
			Revenue: ['sale', 'outside'],
			Expense: ['purchase', 'acquisition', 'correction'],
			Asset: ['purchase', 'acquisition'],
			Liability: ['outside'],
		});
	});
});

describe('optionsDuSelecteur — type × méthode', () => {
	const TYPES: AccountType[] = ['Revenue', 'Expense', 'Asset', 'Liability'];
	const METHODES: (VatMethod | null)[] = ['effective', 'net_tax_rate', 'flat_rate', null];
	for (const type of TYPES) {
		for (const method of METHODES) {
			it(`${type} × ${method ?? 'toutes méthodes'} : principales du filtre, autres hors filtre, rien d’invalide`, () => {
				const o = optionsDuSelecteur(JEU, { ...BASE, accountType: type, method });
				const genres = GENRES_PAR_TYPE_DE_COMPTE[type];
				// Story 85-7b (revue P1 M1) : hors méthode effective, le code sans impôt préalable n'est pas
				// valide (pas d'impôt préalable), quoiqu'il porte toutes les méthodes.
				const horsEffective = method !== null && method !== 'effective';
				const valides = JEU.filter(
					(c) => (method === null || c.methods.includes(method)) && !(horsEffective && codeSansImpotPrealable(c)),
				);
				for (const g of o.principales) {
					expect(genres).toContain(g.kind);
					for (const opt of g.options) expect(opt.code.kind).toBe(g.kind);
				}
				for (const g of o.autres) expect(genres).not.toContain(g.kind);
				// Exactement les codes valides pour la méthode, une fois chacun.
				expect(tous(o).sort()).toEqual(valides.map((c) => c.code).sort());
				// Les principales sont exactement ceux du filtre.
				expect(codesDe(o.principales).sort()).toEqual(
					valides.filter((c) => genres.includes(c.kind)).map((c) => c.code).sort(),
				);
			});
		}
	}

	it('sans type ni genre : aucun filtre, tout en principales, groupes par genre dans l’ordre reçu', () => {
		const o = optionsDuSelecteur(JEU, BASE);
		expect(o.autres).toEqual([]);
		expect(genresDe(o.principales)).toEqual(['sale', 'purchase', 'acquisition', 'outside', 'correction']);
		// Ordre de la liste reçue, jamais retrié (mutation : tri par code).
		expect(codesDe(o.principales)).toEqual(JEU.map((c) => c.code));
	});

	it('net_tax_rate : un code de la méthode effective seule n’est jamais offert', () => {
		const o = optionsDuSelecteur(JEU, { ...BASE, accountType: 'Expense', method: 'net_tax_rate' });
		expect(tous(o)).not.toContain('IPI');
		expect(tous(o)).not.toContain('TVA');
		// Story 85-7b (revue P1 M1, C-82-1b-12) : `SANSIP` vaut toutes méthodes, mais hors méthode
		// effective il n'y a pas d'impôt préalable : il n'est ni offert ni compté.
		expect(codesDe(o.principales)).toEqual(['APSETRI', 'APSETRIRED', 'APSETRM', 'APSETRMRED', 'COR', 'CORRED']);
		expect(tous(o)).not.toContain('SANSIP');
	});

	it('Story 85-7b (revue P1 M1) — le code sans impôt préalable seul : offert en méthode effective ou inconnue, jamais au taux net ni au forfait (mutation)', () => {
		const seul = [par(JEU, 'SANSIP')];
		const offre = (method: VatMethod | null) => tous(optionsDuSelecteur(seul, { ...BASE, kind: 'purchase', method }));
		expect(offre('effective')).toEqual(['SANSIP']);
		expect(offre(null)).toEqual(['SANSIP']);
		expect(offre('net_tax_rate')).toEqual([]);
		expect(offre('flat_rate')).toEqual([]);
		// Porté par une ligne relue, il reste lisible (valeur gardée), même au taux net.
		const garde = optionsDuSelecteur(seul, { ...BASE, kind: 'purchase', method: 'net_tax_rate', stored: seul[0].id, value: seul[0].id });
		expect(codesDe(garde.principales.filter((g) => g.kind === null))).toEqual(['SANSIP']);
	});

	it('Story 83-4a (AC-15) : l’acquisition de la famille proposée en tête de son groupe, rien d’autre ne bouge', () => {
		// Retrouvée par critère (genre, chiffre de déduction, catégorie), non par nom.
		const famille = JEU.find((c) => c.kind === 'acquisition' && c.formBox === 400 && c.rateCategory === 'normal')!;
		const sans = optionsDuSelecteur(JEU, { ...BASE, accountType: 'Expense', method: 'effective' });
		const avec = optionsDuSelecteur(JEU, {
			...BASE,
			accountType: 'Expense',
			method: 'effective',
			acquisitionEnTete: famille.id,
		});
		const acquisitions = (o: OptionsDuSelecteur) =>
			o.principales.find((g) => g.kind === 'acquisition')!.options.map((x) => x.code.id);
		expect(acquisitions(avec)[0]).toBe(famille.id);
		expect([...acquisitions(avec)].sort()).toEqual([...acquisitions(sans)].sort());
		expect(acquisitions(sans)[0]).not.toBe(famille.id);
		// Les autres groupes gardent l’ordre reçu ; aucune valeur n’est choisie.
		const autresGroupes = (o: OptionsDuSelecteur) =>
			o.principales.filter((g) => g.kind !== 'acquisition').map((g) => g.options.map((x) => x.code.id));
		expect(autresGroupes(avec)).toEqual(autresGroupes(sans));
		// Un identifiant absent des acquisitions offertes ne change rien.
		expect(optionsDuSelecteur(JEU, { ...BASE, accountType: 'Expense', method: 'effective', acquisitionEnTete: 99999 })).toEqual(sans);
	});
});

describe('optionsDuSelecteur — genre préféré (`kind`, écran des codes)', () => {
	it('son genre seul en principales ; ce groupe en tête des autres s’il y reste des codes', () => {
		const etranger = codeDeFixture({ id: 90, code: 'DE19', kind: 'purchase', jurisdiction: 'DE', rateCategory: 'normal' });
		const liste = [...JEU, etranger];
		const o = optionsDuSelecteur(liste, { ...BASE, kind: 'purchase', method: 'effective' });
		expect(genresDe(o.principales)).toEqual(['purchase']);
		// Story 85-7b : le jeu porte l'achat sans impôt préalable (`SANSIP`).
		expect(codesDe(o.principales)).toEqual(['IPI', 'IPIHEB', 'IPIRED', 'IPM', 'IPMHEB', 'IPMRED', 'SANSIP']);
		// Le code étranger du même genre reste aux autres, son groupe en tête.
		expect(genresDe(o.autres)).toEqual(['purchase', 'sale', 'acquisition', 'outside', 'correction']);
		expect(o.autres[0].options.map((x) => x.code.code)).toEqual(['DE19']);
	});

	it('`kind` l’emporte sur le type de compte', () => {
		const o = optionsDuSelecteur(JEU, { ...BASE, kind: 'outside', accountType: 'Expense' });
		expect(codesDe(o.principales)).toEqual(['DONS', 'SUBV']);
	});
});

describe('optionsDuSelecteur — juridiction (C-1d-2, C-1d-9)', () => {
	const DE19 = codeDeFixture({ id: 90, code: 'DE19', kind: 'sale', jurisdiction: 'DE', rateCategory: 'normal' });
	const liste = [...JEU, DE19];

	it('sans juridiction : le code DE sous « Autres codes… »', () => {
		const o = optionsDuSelecteur(liste, { ...BASE, accountType: 'Revenue' });
		expect(codesDe(o.principales)).not.toContain('DE19');
		expect(codesDe(o.autres)).toContain('DE19');
	});

	it('jurisdiction CH : le code DE n’est offert nulle part', () => {
		const o = optionsDuSelecteur(liste, { ...BASE, kind: 'sale', jurisdiction: 'CH' });
		expect(tous(o)).not.toContain('DE19');
	});

	it('jurisdiction DE : le code DE en principales, aucun code suisse offert', () => {
		const o = optionsDuSelecteur(liste, { ...BASE, kind: 'sale', jurisdiction: 'DE' });
		expect(codesDe(o.principales)).toEqual(['DE19']);
		expect(tous(o)).toEqual(['DE19']);
	});

	it('un code sans juridiction rendue compte pour CH (fixtures antérieures)', () => {
		const sans = { ...par(JEU, 'TVA') };
		delete sans.jurisdiction;
		const o = optionsDuSelecteur([sans], { ...BASE, jurisdiction: 'CH' });
		expect(codesDe(o.principales)).toEqual(['TVA']);
	});
});

describe('optionsDuSelecteur — inactifs, exclusion, valeurs gardées (M-1, M-3)', () => {
	const TVA = par(JEU, 'TVA');
	const SUBV = par(JEU, 'SUBV');
	const inactif = { ...par(JEU, 'EXPORT'), active: false };
	const liste = JEU.map((c) => (c.id === inactif.id ? inactif : c));

	it('un code inactif n’est jamais offert', () => {
		const o = optionsDuSelecteur(liste, BASE);
		expect(tous(o)).not.toContain('EXPORT');
	});

	it('`exclude` est retiré des deux listes', () => {
		const o = optionsDuSelecteur(JEU, { ...BASE, accountType: 'Revenue', exclude: TVA.id });
		expect(tous(o)).not.toContain('TVA');
		const o2 = optionsDuSelecteur(JEU, { ...BASE, accountType: 'Revenue', exclude: par(JEU, 'IPI').id });
		expect(tous(o2)).not.toContain('IPI');
	});

	it('valeur enregistrée inactive : en tête des principales, marquée, gardée après le choix d’un autre code', () => {
		const avant = optionsDuSelecteur(liste, { ...BASE, stored: inactif.id, value: inactif.id });
		expect(avant.principales[0]).toEqual({ kind: null, options: [{ code: inactif, inactive: true, horsMethode: false }] });
		// L'utilisateur choisit un autre code : la valeur enregistrée reste offerte (mutation : tirée de `value`).
		const apres = optionsDuSelecteur(liste, { ...BASE, stored: inactif.id, value: TVA.id });
		expect(apres.principales[0].kind).toBeNull();
		expect(apres.principales[0].options.map((x) => x.code.code)).toEqual(['EXPORT']);
		// TVA, offerte, reste à sa place (une seule fois).
		expect(tous(apres).filter((c) => c === 'TVA')).toHaveLength(1);
	});

	it('valeur enregistrée hors méthode : gardée, marquée « hors méthode »', () => {
		const o = optionsDuSelecteur(JEU, { ...BASE, method: 'flat_rate', stored: TVA.id, value: TVA.id });
		expect(o.principales[0]).toEqual({ kind: null, options: [{ code: TVA, inactive: false, horsMethode: true }] });
	});

	it('`stored` égale à `value` : une seule entrée gardée (L-4)', () => {
		const o = optionsDuSelecteur(liste, { ...BASE, stored: inactif.id, value: inactif.id });
		expect(o.principales[0].options).toHaveLength(1);
	});

	it('`stored` et `value` toutes deux non offertes : deux entrées gardées, `stored` d’abord', () => {
		const o = optionsDuSelecteur(liste, { ...BASE, method: 'flat_rate', stored: inactif.id, value: TVA.id });
		expect(o.principales[0].options.map((x) => x.code.code)).toEqual(['EXPORT', 'TVA']);
	});

	it('valeur courante offerte parmi les autres : elle y reste, rien de gardé', () => {
		const o = optionsDuSelecteur(JEU, { ...BASE, accountType: 'Expense', value: SUBV.id });
		expect(o.principales.every((g) => g.kind !== null)).toBe(true);
		expect(codesDe(o.autres)).toContain('SUBV');
		expect(codesDe(o.principales)).not.toContain('SUBV');
	});

	it('valeur absente de la liste (périmée) : rien n’est ajouté', () => {
		const o = optionsDuSelecteur(JEU, { ...BASE, value: 999, stored: 999 });
		expect(o.principales.every((g) => g.kind !== null)).toBe(true);
	});
});

describe('etatDuCode', () => {
	it('inactif, hors méthode, les deux, aucun ; méthode nulle : jamais hors méthode', () => {
		const ipi = par(JEU, 'IPI');
		expect(etatDuCode(ipi, 'effective')).toEqual({ inactive: false, horsMethode: false });
		expect(etatDuCode(ipi, 'flat_rate')).toEqual({ inactive: false, horsMethode: true });
		expect(etatDuCode({ ...ipi, active: false }, 'flat_rate')).toEqual({ inactive: true, horsMethode: true });
		expect(etatDuCode({ ...ipi, active: false }, null)).toEqual({ inactive: true, horsMethode: false });
	});
});

describe('tauxCourt (C-1d-6, L-6)', () => {
	it('le nombre seul, sans zéro final, séparateur de la locale', () => {
		expect(tauxCourt('8.10', 'fr-CH')).toBe('8,1');
		expect(tauxCourt('8.10', 'de-CH')).toBe('8.1');
		// `it-CH` écrit le point décimal, comme `de-CH` (CLDR).
		expect(tauxCourt('2.60', 'it-CH')).toBe('2.6');
		expect(tauxCourt('8.10', 'en-CH')).toBe('8.1');
		expect(tauxCourt('0.00', 'fr-CH')).toBe('0');
		expect(tauxCourt('100.00', 'fr-CH')).toBe('100');
	});
});

describe('libelleOption (AC-1.3)', () => {
	it('nom, taux à la date (CODE · chiffre)', () => {
		expect(libelleOption(par(JEU, 'IPI'), 'fr-CH')).toBe('Impôt préalable — investissements et charges, 8,1 % (IPI · 405)');
	});

	it('chiffre déduit du taux, lu à la date', () => {
		expect(libelleOption(par(JEU, 'TVA'), 'fr-CH')).toBe('Ventes au taux normal, 8,1 % (TVA · 303)');
		const en2023 = par(aLaDate(jeuSuisse(), '2023-06-01'), 'TVA');
		expect(libelleOption(en2023, 'fr-CH')).toBe('Ventes au taux normal, 7,7 % (TVA · 302)');
	});

	it('sans taux (code sans catégorie) : « nom (CODE · chiffre) »', () => {
		expect(libelleOption(par(JEU, 'EXPORT'), 'fr-CH')).toBe('Exportation de biens (EXPORT · 220)');
	});

	it('sans chiffre à la date : « nom, taux (CODE) »', () => {
		const tva = { ...par(JEU, 'TVA'), atDate: { date: '2026-06-15', rate: '8.10', formBox: null } };
		expect(libelleOption(tva, 'fr-CH')).toBe('Ventes au taux normal, 8,1 % (TVA)');
	});

	it('ni taux ni chiffre : « nom (CODE) »', () => {
		const tva = { ...par(JEU, 'TVA'), atDate: { date: '1990-01-01', rate: null, formBox: null } };
		expect(libelleOption(tva, 'fr-CH')).toBe('Ventes au taux normal (TVA)');
	});

	it('code étranger : la juridiction à la place du chiffre ; sans taux de même (L-5)', () => {
		const de = codeDeFixture({
			id: 90,
			code: 'DE19',
			label: 'TVA allemande 19',
			kind: 'sale',
			jurisdiction: 'DE',
			rateCategory: 'de-normal',
			atDate: { date: '2026-06-15', rate: '19.00', formBox: null },
		});
		expect(libelleOption(de, 'fr-CH')).toBe('TVA allemande 19, 19 % (DE19 · DE)');
		expect(libelleOption({ ...de, atDate: { date: '2026-06-15', rate: null, formBox: null } }, 'fr-CH')).toBe(
			'TVA allemande 19 (DE19 · DE)',
		);
	});

	it('code sans `atDate` (liste lue sans date) : aucun taux, le chiffre posé s’il existe (L-5)', () => {
		const sans = jeuSuisse();
		expect(libelleOption(par(sans, 'EXPORT'), 'fr-CH')).toBe('Exportation de biens (EXPORT · 220)');
		expect(libelleOption(par(sans, 'TVA'), 'fr-CH')).toBe('Ventes au taux normal (TVA)');
		// Story 83-4a (AC-16) : sans date, une acquisition n'affiche pas son chiffre de déduction.
		const acquisition = sans.find((c) => c.kind === 'acquisition' && c.formBox === 405)!;
		expect(libelleOption(acquisition, 'fr-CH')).not.toMatch(/405/);
		// À la date, le chiffre de la dette.
		expect(libelleOption(par(JEU, acquisition.code), 'fr-CH')).toMatch(/· 383\)$/);
	});
});

describe('filtrer (AC-1.4, C-1d-14)', () => {
	const toutes = optionsDuSelecteur(JEU, BASE);

	it('« invest », « ipi » : les trois IPI* ; « 405 » : aussi les APSETRI* (Story 83-4a)', () => {
		for (const saisie of ['invest', 'ipi', 'IPI']) {
			expect(tous(filtrer(toutes, saisie)).sort(), saisie).toEqual(['IPI', 'IPIHEB', 'IPIRED']);
		}
		// Story 83-4a : une acquisition se trouve aussi par son chiffre de déduction (405).
		for (const saisie of ['405', '  405  ']) {
			expect(tous(filtrer(toutes, saisie)).sort(), saisie).toEqual([
				'APSETRI',
				'APSETRIRED',
				'IPI',
				'IPIHEB',
				'IPIRED',
			]);
		}
	});

	it('sans casse ni accents : « prealable » trouve les codes d’impôt préalable nommés', () => {
		const r = tous(filtrer(toutes, 'prealable'));
		expect(r).toEqual(expect.arrayContaining(['IPM', 'IPI', 'IPIRED', 'IPIHEB', 'DEGR']));
	});

	it('description traduite : « exploitation » trouve IPI', () => {
		expect(tous(filtrer(toutes, 'exploitation'))).toContain('IPI');
	});

	it('chiffre par début du nombre : « 40 » trouve 400 et 405, non 410 ; « 05 » ne trouve pas 405', () => {
		const r = tous(filtrer(toutes, '40'));
		expect(r).toEqual(expect.arrayContaining(['IPM', 'IPI']));
		expect(r).not.toContain('DEGR');
		expect(tous(filtrer(toutes, '05'))).not.toContain('IPI');
	});

	it('« 303 » trouve TVA à une date de 2024, non à une date de 2023 (chiffre à la date)', () => {
		const en2024 = optionsDuSelecteur(aLaDate(jeuSuisse(), '2024-03-01'), BASE);
		const en2023 = optionsDuSelecteur(aLaDate(jeuSuisse(), '2023-03-01'), BASE);
		expect(tous(filtrer(en2024, '303'))).toEqual(['TVA']);
		expect(tous(filtrer(en2023, '303'))).toEqual([]);
	});

	it('une saisie d’espaces seuls ne filtre rien', () => {
		expect(filtrer(toutes, '   ')).toEqual(toutes);
		expect(filtrer(toutes, '')).toEqual(toutes);
	});

	it('les groupes vidés disparaissent ; les valeurs gardées se filtrent aussi', () => {
		const inactif = { ...par(JEU, 'EXPORT'), active: false };
		const o = optionsDuSelecteur(
			JEU.map((c) => (c.id === inactif.id ? inactif : c)),
			{ ...BASE, stored: inactif.id },
		);
		expect(filtrer(o, 'export').principales).toEqual([{ kind: null, options: [{ code: inactif, inactive: true, horsMethode: false }] }]);
		expect(filtrer(o, 'ipi').principales.every((g) => g.kind !== null && g.options.length > 0)).toBe(true);
	});
});

describe('texteDeValeur (AC-1.5)', () => {
	const IPI = par(JEU, 'IPI');
	const L_IPI = 'Impôt préalable — investissements et charges, 8,1 % (IPI · 405)';
	const t = (over: Partial<Parameters<typeof texteDeValeur>[0]>) =>
		texteDeValeur({
			value: null,
			provenance: null,
			accountDefault: null,
			codes: JEU,
			method: null,
			locale: 'fr-CH',
			...over,
		});

	it('sans code : « Aucune »', () => {
		expect(t({})).toBe('Aucune');
	});

	it('proposée par le compte : « Selon compte : … »', () => {
		expect(t({ value: IPI.id, provenance: 'account' })).toBe(`Selon compte : ${L_IPI}`);
	});

	it('proposée par équivalence : « Selon compte, équivalent pour la méthode : … »', () => {
		expect(t({ value: IPI.id, provenance: 'equivalence' })).toBe(`Selon compte, équivalent pour la méthode : ${L_IPI}`);
	});

	it('choisie, égale au défaut du compte : « … (défaut du compte) »', () => {
		expect(t({ value: IPI.id, accountDefault: IPI.id })).toBe(`${L_IPI} (défaut du compte)`);
	});

	it('choisie, autre que le défaut : le libellé', () => {
		expect(t({ value: IPI.id, accountDefault: par(JEU, 'IPM').id })).toBe(L_IPI);
	});

	it('marques d’état : « (inactif) », « (hors méthode) », avant « (défaut du compte) » (M-1)', () => {
		const liste = JEU.map((c) => (c.id === IPI.id ? { ...c, active: false } : c));
		expect(t({ value: IPI.id, codes: liste })).toBe(`${L_IPI} (inactif)`);
		expect(t({ value: IPI.id, method: 'flat_rate' })).toBe(`${L_IPI} (hors méthode)`);
		expect(t({ value: IPI.id, codes: liste, accountDefault: IPI.id })).toBe(`${L_IPI} (inactif) (défaut du compte)`);
		expect(t({ value: IPI.id, method: 'effective' })).toBe(L_IPI);
	});

	it('valeur absente de la liste : « #id », sans marque ni provenance (L-8, L-5)', () => {
		expect(t({ value: 999 })).toBe('#999');
		expect(t({ value: 999, provenance: 'account', accountDefault: 999 })).toBe('#999');
	});

	it('le libellé suit la date de la liste (un changement de date ne change que le texte)', () => {
		const en2023 = aLaDate(jeuSuisse(), '2023-06-01');
		const tva = par(JEU, 'TVA').id;
		expect(t({ value: tva })).toBe('Ventes au taux normal, 8,1 % (TVA · 303)');
		expect(t({ value: tva, codes: en2023 })).toBe('Ventes au taux normal, 7,7 % (TVA · 302)');
	});

	it('Story 85-4b (AC-2 (a)) — proposée par l’article : « Selon l’article : … »', () => {
		const tva = par(JEU, 'TVA').id;
		expect(t({ value: tva, provenance: 'article' })).toBe(
			'Selon l’article : Ventes au taux normal, 8,1 % (TVA · 303)',
		);
	});
});

describe('Story 85-4b (AC-1) — codesDeVente', () => {
	const ventes = codesDeVente(JEU).map((c) => c.code);

	it('ni achat, ni acquisition, ni correction ; jamais une diminution (chiffre 235)', () => {
		for (const c of ['IPM', 'IPI', 'APSETRM', 'DEGR', 'COR']) expect(ventes).not.toContain(c);
		// Story 85-7b (revue d'intégration de 85-4b) : l'achat sans impôt préalable, d'achat sans
		// chiffre ni catégorie, n'est jamais un code de vente.
		expect(ventes).not.toContain('SANSIP');
		for (const c of ['DIMCP', 'DIMCPRED', 'DIMCPHEB']) expect(ventes).not.toContain(c);
		expect(CHIFFRE_DIMINUTIONS).toBe(235);
	});

	it('les ventes imposables, exonérées et hors champ y sont', () => {
		for (const c of ['TVA', 'TVARED', 'TVAHEB', 'OPTION', 'EXPORT', 'EXONERE', 'PSETR', 'SUBV', 'DONS']) {
			expect(ventes).toContain(c);
		}
	});

	it('un code d’une autre juridiction n’y figure pas ; un code sans juridiction rendue compte pour la Suisse', () => {
		const de = codeDeFixture({ id: 900, code: 'DEVAT', kind: 'sale', rateCategory: 'normal', jurisdiction: 'DE' });
		const sansJuridiction = { ...codeDeFixture({ id: 901, code: 'LEGACY', kind: 'sale' }), jurisdiction: undefined };
		const liste = codesDeVente([...JEU, de, sansJuridiction]).map((c) => c.code);
		expect(liste).not.toContain('DEVAT');
		expect(liste).toContain('LEGACY');
		expect(juridictionDe(sansJuridiction)).toBe(JURIDICTION_SUISSE);
	});

	it('un code de vente inactif y figure, n’est offert dans aucun groupe, et porté s’affiche par son libellé marqué', () => {
		const tva = par(JEU, 'TVA');
		const liste = JEU.map((c) => (c.id === tva.id ? { ...c, active: false } : c));
		const ventesInactif = codesDeVente(liste);
		expect(ventesInactif.map((c) => c.code)).toContain('TVA');
		const offre = optionsDuSelecteur(ventesInactif, { ...BASE, accountType: 'Revenue', jurisdiction: 'CH' });
		expect(tous(offre)).not.toContain('TVA');
		const porte = optionsDuSelecteur(ventesInactif, {
			...BASE,
			accountType: 'Revenue',
			jurisdiction: 'CH',
			stored: tva.id,
			value: tva.id,
		});
		expect(codesDe(porte.principales.filter((g) => g.kind === null))).toEqual(['TVA']);
		const texte = texteDeValeur({
			value: tva.id,
			provenance: null,
			accountDefault: null,
			codes: ventesInactif,
			method: null,
			locale: 'fr-CH',
		});
		expect(texte).toBe('Ventes au taux normal, 8,1 % (TVA · 303) (inactif)');
		expect(texte).not.toContain('#');
	});

	it('avec `codesDeVente`, « Autres codes… » n’offre plus ni achat, ni diminution, ni code étranger', () => {
		const de = codeDeFixture({ id: 900, code: 'DEVAT', kind: 'sale', rateCategory: 'normal', jurisdiction: 'DE' });
		const offre = optionsDuSelecteur(codesDeVente([...JEU, de]), {
			...BASE,
			accountType: 'Revenue',
			jurisdiction: 'CH',
		});
		expect(codesDe(offre.autres)).toEqual([]);
		expect(tous(offre)).not.toContain('DIMCP');
	});
});

describe('Story 85-7b (AC-3) — codesDAchat', () => {
	const achats = codesDAchat(JEU).map((c) => c.code);

	it('impôt préalable, sans impôt préalable et acquisitions ; ni vente, ni correction, ni hors champ', () => {
		for (const c of ['IPM', 'IPMRED', 'IPI', 'IPIHEB', 'SANSIP', 'APSETRM', 'APSETRIRED']) expect(achats).toContain(c);
		for (const c of ['TVA', 'EXPORT', 'DIMCP', 'DEGR', 'COR', 'REDDED', 'SUBV', 'DONS']) expect(achats).not.toContain(c);
	});

	it('un code d’une autre juridiction est exclu ; un code d’achat inactif est gardé', () => {
		const de = codeDeFixture({ id: 900, code: 'DEVST', kind: 'purchase', rateCategory: 'normal', jurisdiction: 'DE' });
		const ipm = par(JEU, 'IPM');
		const liste = [...JEU.map((c) => (c.id === ipm.id ? { ...c, active: false } : c)), de];
		const codes = codesDAchat(liste).map((c) => c.code);
		expect(codes).not.toContain('DEVST');
		expect(codes).toContain('IPM');
	});

	it('ligne de TVA seule : le genre `purchase` seul, jamais une acquisition', () => {
		const tvaSeule = codesDAchat(JEU, { tvaSeule: true });
		expect(tvaSeule.every((c) => c.kind === 'purchase')).toBe(true);
		expect(tvaSeule.map((c) => c.code)).toContain('IPI');
		expect(tvaSeule.map((c) => c.code)).not.toContain('APSETRM');
		// Revue P1 M2 : jamais le code sans impôt préalable, que le serveur y refuse toujours (mutation).
		expect(tvaSeule.map((c) => c.code)).not.toContain('SANSIP');
		// La ligne ordinaire, elle, l'offre.
		expect(codesDAchat(JEU).map((c) => c.code)).toContain('SANSIP');
	});

	it('revue P1 L2 — un seul prédicat : `codeSansImpotPrealable` égale la ligne `purchase / none / none` de `HORS_ASSUJETTISSEMENT`', () => {
		for (const kind of ['purchase', 'sale', 'acquisition', 'correction', 'outside'] as const) {
			for (const rateCategory of [null, 'normal']) {
				for (const formBox of [null, 400]) {
					for (const jurisdiction of ['CH', 'DE']) {
						const c = codeDeFixture({ id: 1, code: 'X', kind, rateCategory, formBox, jurisdiction });
						const parLaTable = jurisdiction === 'CH' && kind === 'purchase' && !exigeLAssujettissement(c);
						expect(codeSansImpotPrealable(c), `${kind}/${rateCategory}/${formBox}/${jurisdiction}`).toBe(parLaTable);
					}
				}
			}
		}
	});

	it('avec `codesDAchat`, un compte de charge n’offre ni correction ni code de vente, même sous « Autres codes… »', () => {
		const offre = optionsDuSelecteur(codesDAchat(JEU), { ...BASE, accountType: 'Expense', jurisdiction: 'CH' });
		expect(tous(offre)).not.toContain('DEGR');
		expect(tous(offre)).not.toContain('TVA');
		expect(codesDe(offre.autres)).toEqual([]);
	});
});

// Story 86-2 (AC-11, C-2-5, M4) — un code d'activité : l'activité (résolue par le magasin) prend la
// place du chiffre ; il se reconnaît à `activityId`, jamais à son nom ; le taux est le taux légal
// de la catégorie à la date (`atDate.rate`), jamais le taux net.
describe('Story 86-2 — code d’activité', () => {
	const CONSEIL = {
		id: 4,
		activityNumber: '12345',
		label: 'Conseil',
		active: true,
		inUse: true,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	};
	const activite = (id: number) => (id === 4 ? CONSEIL : undefined);
	const ACT = codeDeFixture({
		id: 77,
		code: 'XYZ',
		label: 'Ventes — Conseil',
		kind: 'sale',
		rateCategory: 'normal',
		methods: ['net_tax_rate', 'flat_rate'],
		activityId: 4,
		atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
	});

	it('libellé : l’activité à la place du chiffre, taux légal « 8,1 % » (espace ordinaire)', () => {
		const texte = libelleOption(ACT, 'fr-CH', activite);
		expect(texte).toBe('Ventes — Conseil, 8,1 % (XYZ · act. 12345 Conseil)');
		expect(texte).not.toContain(String.fromCharCode(0xa0));
	});

	it('libellé en it-CH : « 8.1% », collé', () => {
		// Le double d'i18nMsg sert le repli français ; le nombre seul suit la locale.
		expect(libelleOption(ACT, 'it-CH', activite)).toContain('8.1');
	});

	it('sans taux : « nom (CODE · act. numéro libellé) »', () => {
		const sans = { ...ACT, atDate: { date: '2026-06-15', rate: null, formBox: null } };
		expect(libelleOption(sans, 'fr-CH', activite)).toBe('Ventes — Conseil (XYZ · act. 12345 Conseil)');
	});

	it('activité non résolue (magasin pas chargé) : libellé sans activité, sans erreur', () => {
		expect(libelleOption(ACT, 'fr-CH')).toBe('Ventes — Conseil, 8,1 % (XYZ)');
		expect(libelleOption(ACT, 'fr-CH', () => undefined)).toBe('Ventes — Conseil, 8,1 % (XYZ)');
	});

	it('reconnu par activityId, jamais par le nom (M4)', () => {
		const nomme = { ...ACT, code: 'ACT12345' };
		expect(libelleOption(nomme, 'fr-CH', activite)).toContain('act. 12345 Conseil');
		const sansActivite = codeDeFixture({
			id: 78,
			code: 'ACT99999',
			label: 'Ventes — Autre',
			rateCategory: 'normal',
			atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
		});
		expect(libelleOption(sansActivite, 'fr-CH', activite)).toBe('Ventes — Autre, 8,1 % (ACT99999 · 303)');
	});

	it('activité inactive : marque « (activité inactive) »', () => {
		const inactive = (id: number) => (id === 4 ? { ...CONSEIL, active: false } : undefined);
		const texte = libelleMarque({ code: ACT, inactive: false, horsMethode: false }, 'fr-CH', inactive);
		expect(texte).toBe('Ventes — Conseil, 8,1 % (XYZ · act. 12345 Conseil) (activité inactive)');
		expect(libelleMarque({ code: ACT, inactive: false, horsMethode: false }, 'fr-CH', activite)).not.toContain(
			'activité inactive',
		);
	});

	it('recherche par le numéro (début) et le libellé (sous-chaîne) de l’activité', () => {
		const o = optionsDuSelecteur([...JEU, ACT], { ...BASE, method: 'net_tax_rate' });
		expect(tous(filtrer(o, '123', activite))).toContain('XYZ');
		expect(tous(filtrer(o, 'conseil', activite))).toContain('XYZ');
		expect(tous(filtrer(o, '345', activite))).not.toContain('XYZ');
		expect(tous(filtrer(o, '123'))).not.toContain('XYZ');
	});

	it('texte du champ fermé : l’activité nommée', () => {
		const t = texteDeValeur({
			value: 77,
			provenance: null,
			accountDefault: null,
			codes: [ACT],
			method: 'net_tax_rate',
			locale: 'fr-CH',
			activite,
		});
		expect(t).toBe('Ventes — Conseil, 8,1 % (XYZ · act. 12345 Conseil)');
	});
});

// Story 86-3 (AC-3b, C-3-33 ; décision Q-4c-3, art. 77 al. 3 et 97 al. 3 OTVA) — en TDFN et au taux forfaitaire,
// ni une vente imposable sans activité ni une vente à option (chiffre 205) ne sont offertes ; une
// valeur gardée reste affichée.
describe('Story 86-3 — vente imposable sans activité, vente à option', () => {
	const TOUTES: VatMethod[] = ['effective', 'net_tax_rate', 'flat_rate'];
	const SANS = codeDeFixture({ id: 90, code: 'VSA', rateCategory: 'normal', methods: TOUTES });
	const AVEC = codeDeFixture({
		id: 91,
		code: 'VAA',
		rateCategory: 'normal',
		methods: ['net_tax_rate', 'flat_rate'],
		activityId: 4,
	});
	const EXPORT = codeDeFixture({ id: 92, code: 'VEX', formBox: 220, methods: TOUTES });
	const OPTION = codeDeFixture({ id: 93, code: 'VOP', formBox: 205, rateCategory: 'normal', methods: TOUTES });
	const CODES = [SANS, AVEC, EXPORT, OPTION];
	const offerts = (method: VatMethod | null, stored: number | null = null) => {
		const o = optionsDuSelecteur(CODES, {
			accountType: 'Revenue',
			kind: null,
			method,
			exclude: null,
			value: null,
			stored,
			jurisdiction: null,
		});
		return o.principales.flatMap((g) => g.options.map((x) => x.code.code));
	};

	it('CHIFFRE_OPTION égale la constante du serveur', () => {
		expect(CHIFFRE_OPTION).toBe(205);
	});

	it('le prédicat d’écran : genre sale, sans chiffre, sans activité', () => {
		expect(venteImposableSansActivite(SANS)).toBe(true);
		expect(venteImposableSansActivite(AVEC)).toBe(false);
		expect(venteImposableSansActivite(EXPORT)).toBe(false);
		expect(venteImposableSansActivite(OPTION)).toBe(false);
		// Revue P1, L5 : un `formBox` absent vaut « aucun chiffre », comme `activityId` absent.
		const sansChamp = { ...SANS } as Partial<typeof SANS>;
		delete sansChamp.formBox;
		expect(venteImposableSansActivite(sansChamp as typeof SANS)).toBe(true);
	});

	it.each(['net_tax_rate', 'flat_rate'] as VatMethod[])('%s : ni la vente sans activité ni l’option', (m) => {
		expect(codeOffertALaMethode(SANS, m)).toBe(false);
		expect(codeOffertALaMethode(OPTION, m)).toBe(false);
		expect(codeOffertALaMethode(AVEC, m)).toBe(true);
		expect(codeOffertALaMethode(EXPORT, m)).toBe(true);
		const o = offerts(m);
		expect(o).toContain('VAA');
		expect(o).toContain('VEX');
		expect(o).not.toContain('VSA');
		expect(o).not.toContain('VOP');
	});

	it('effective et méthode inconnue : tout est offert', () => {
		for (const m of ['effective', null] as (VatMethod | null)[]) {
			expect(codeOffertALaMethode(SANS, m)).toBe(true);
			expect(codeOffertALaMethode(OPTION, m)).toBe(true);
		}
		expect(offerts('effective')).toEqual(expect.arrayContaining(['VSA', 'VEX', 'VOP']));
	});

	it('une valeur gardée reste affichée, sans marque neuve', () => {
		const o = optionsDuSelecteur(CODES, {
			accountType: 'Revenue',
			kind: null,
			method: 'net_tax_rate',
			exclude: null,
			value: null,
			stored: SANS.id,
			jurisdiction: null,
		});
		const gardees = o.principales.filter((g) => g.kind === null).flatMap((g) => g.options);
		expect(gardees.map((x) => x.code.code)).toEqual(['VSA']);
		expect(gardees[0].horsMethode).toBe(false);
	});
});

// Story 86-3 (AC-2) — la proposition par équivalence d'un code d'activité se lit au champ fermé.
describe('Story 86-3 — proposition par équivalence d’un code d’activité', () => {
	const CONSEIL = {
		id: 4,
		activityNumber: '12345',
		label: 'Conseil',
		active: true,
		inUse: true,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	};
	const ACT = codeDeFixture({
		id: 77,
		code: 'XYZ',
		label: 'Ventes — Conseil',
		kind: 'sale',
		rateCategory: 'normal',
		methods: ['net_tax_rate', 'flat_rate'],
		activityId: 4,
		atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
	});

	it('« Selon compte, équivalent pour la méthode : … », sans « (hors méthode) »', () => {
		const t = texteDeValeur({
			value: 77,
			provenance: 'equivalence',
			accountDefault: null,
			codes: [ACT],
			method: 'net_tax_rate',
			locale: 'fr-CH',
			activite: (id) => (id === 4 ? CONSEIL : undefined),
		});
		expect(t).toBe(
			'Selon compte, équivalent pour la méthode : Ventes — Conseil, 8,1 % (XYZ · act. 12345 Conseil)'
		);
		expect(t).not.toContain('hors méthode');
		expect(etatDuCode(ACT, 'net_tax_rate').horsMethode).toBe(false);
	});
});
