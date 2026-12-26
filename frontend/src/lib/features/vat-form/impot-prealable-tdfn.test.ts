// Story 86-5b (passe ciblée P4, signal de recyclage) — garde sur un **ensemble clos** : toute clé du
// catalogue `fr-CH` dont la valeur dit « impôt préalable » est classée, et une seule fois, sous l'une de
// quatre classes. Le relevé vient du catalogue lu par le test, jamais d'une recherche à la main : une
// clé neuve non classée rougit, une clé classée qui a disparu aussi.
//
//   (a) servie seulement en méthode effective — `site` : un fichier et la condition qui l'écarte des
//       méthodes simples, relue dans ce fichier ;
//   (b) doublée d'une variante de méthode simple — `variante` : sa clé, qui doit exister ;
//   (c) vraie dans les deux méthodes — `raison` ;
//   (d) hors du décompte (saisie, erreurs, réglages, codes) — `raison`.
//
// Revue P5 (L2) — **limite de la classe (a)** : la condition se cherche comme une chaîne, sur une ligne de
// code du fichier cité (une ligne de commentaire `//`, `*`, `/*` ou `<!--` ne compte pas). La garde prouve
// que la condition est écrite au site, non qu'elle s'y applique dans le bon sens : une condition inversée
// reste verte ici. Le comportement est tenu par les tests du site (`VatConcordanceSection.tdfn.test.ts`
// pour les avis, `vat_form.rs` pour la part non déductible).
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/** Chemins relatifs au dossier `frontend/`, où Vitest tourne. */
const CATALOGUE = join('..', 'crates/kesh-i18n/locales/fr-CH/messages.ftl');

type Classe =
	| { classe: 'a'; site: { fichier: string; condition: string } }
	| { classe: 'b'; variante: string }
	| { classe: 'c'; raison: string }
	| { classe: 'd'; raison: string };

const CODE_DU_JEU = { classe: 'd', raison: 'nom ou description d’un code du jeu suisse (écran des codes) ; le décompte n’en affiche que le code court' } as const;
/**
 * Les quatre codes d'acquisition de prestations à l'étranger nomment la déduction de l'impôt préalable de la
 * méthode effective (400, 405). Écran des codes, non lié à une année ; en année TDFN, l'acquisition se déclare au
 * 38x par sa base seule et rien ne se déduit (`kesh-core/src/accounting/vat_form.rs`, bras `Acquisition` ;
 * `purchase.rs`, `FormeEcritureAchat::Tdfn`) : la phrase n'est pas servie au décompte.
 */
const CODE_D_ACQUISITION = {
	classe: 'd',
	raison: 'description d’un code d’acquisition (écran des codes) : la déduction qu’elle nomme est celle de la méthode effective ; en TDFN, base seule au 38x, sans déduction',
} as const;
const SAISIE = { classe: 'd', raison: 'refus ou avertissement de saisie, hors du décompte' } as const;
const RAPPROCHEMENT = { classe: 'd', raison: 'rapprochement bancaire ou encaissement de prestataire, hors du décompte' } as const;
const CHIFFRE_EFFECTIF = {
	classe: 'c',
	raison: 'nom d’un chiffre de la méthode effective, juste partout où il paraît ; absent de la liste des chiffres d’une méthode simple',
} as const;
const AVIS_IMPOT_PREALABLE = {
	classe: 'a',
	site: { fichier: 'src/lib/features/vat-form/VatConcordanceSection.svelte', condition: "m.side !== 'inputTax'" },
} as const;
const PART_NON_DEDUCTIBLE = {
	classe: 'a',
	site: { fichier: '../crates/kesh-core/src/accounting/vat_form.rs', condition: 'let (non_deductible, avertissements) = if simple {' },
} as const;

// Epic 87 (contre-prestations reçues), classé à la jonction : le différé et la transition n'existent qu'en
// méthode effective (`vat_received.rs::est_recu`, `vat_mode_transition.rs`), hors du décompte.
const REGLAGE_DIFFERE = { classe: 'd', raison: 'réglages TVA : comptes différés des contre-prestations reçues' } as const;
const MENTION_DU_RECU = {
	classe: 'd',
	raison: 'mention d’une facture fournisseur en reçu, montrée en méthode effective seulement (`afficheMentionRecu`)',
} as const;
const DIFFERE_FOURNISSEUR = { classe: 'd', raison: 'refus ou avertissement d’une pièce à impôt préalable différé, hors du décompte' } as const;
const TRANSITION_DE_MODE = { classe: 'd', raison: 'transition entre convenu et reçu (art. 106 OTVA), méthode effective seulement' } as const;

/** La table de classement : une entrée par clé du relevé. */
const CLASSEMENT: Record<string, Classe> = {
	'account-role-vat-recoverable': { classe: 'd', raison: 'rôle d’un compte (plan comptable)' },
	'account-role-vat-recoverable-deferred': { classe: 'd', raison: 'rôle d’un compte (plan comptable)' },
	'vat-code-std-apsetrm-description': CODE_D_ACQUISITION,
	'vat-code-std-apsetrmred-description': CODE_D_ACQUISITION,
	'vat-code-std-apsetri-description': CODE_D_ACQUISITION,
	'vat-code-std-apsetrired-description': CODE_D_ACQUISITION,
	'vat-code-std-ipm': CODE_DU_JEU,
	'vat-code-std-ipmred': CODE_DU_JEU,
	'vat-code-std-ipmheb': CODE_DU_JEU,
	'vat-code-std-ipi': CODE_DU_JEU,
	'vat-code-std-ipired': CODE_DU_JEU,
	'vat-code-std-ipiheb': CODE_DU_JEU,
	'vat-code-std-sansip': CODE_DU_JEU,
	'vat-code-std-degr': CODE_DU_JEU,
	'vat-code-std-cor': CODE_DU_JEU,
	'vat-code-std-corred': CODE_DU_JEU,
	'vat-code-std-redded': CODE_DU_JEU,
	'error-vat-line-tax-line-not-on-vat-account': SAISIE,
	'error-vat-assistant-code-kind-mismatch-purchase': SAISIE,
	'error-vat-assistant-tax-account-not-configured-purchase': SAISIE,
	'error-vat-assistant-tax-account-wrong-role-purchase': SAISIE,
	'error-supplier-line-no-input-tax-carries-vat': SAISIE,
	'error-supplier-line-vat-code-kind': SAISIE,
	'error-supplier-vat-account-invalid-recoverable': SAISIE,
	'journal-entries-vat-no-recoverable-account': SAISIE,
	'invoices-warning-foreign-supplier-no-input-tax': SAISIE,
	'vat-codes-settings-card': { classe: 'd', raison: 'carte des réglages des codes TVA' },
	'vat-codes-form-box-none': { classe: 'd', raison: 'formulaire d’un code TVA' },
	'vat-codes-kind-purchase': { classe: 'd', raison: 'genre d’un code TVA' },
	'vat-settings-warning-monthly-conditions': { classe: 'd', raison: 'réglages TVA : condition légale du décompte mensuel' },
	'vat-settings-notice-purchase': { classe: 'd', raison: 'réglages TVA : effet de la méthode sur les achats, juste en méthode simple' },
	'provider-vat-account-missing-recoverable': RAPPROCHEMENT,
	'provider-vat-account-missing-recoverable-unchosen': RAPPROCHEMENT,
	'reconciliation-failed-vat-account-recoverable-not-configured': RAPPROCHEMENT,
	'reconciliation-failed-vat-account-recoverable-wrong-role': RAPPROCHEMENT,
	'reconciliation-failed-vat-account-recoverable-unusable': RAPPROCHEMENT,
	'reconciliation-failed-vat-account-recoverable': RAPPROCHEMENT,
	'vat-codes-box-400': CHIFFRE_EFFECTIF,
	'vat-codes-box-405': CHIFFRE_EFFECTIF,
	'vat-codes-box-410': CHIFFRE_EFFECTIF,
	'vat-codes-box-420': CHIFFRE_EFFECTIF,
	'vat-codes-box-415': { classe: 'b', variante: 'vat-form-box-415-simple' },
	'vat-form-box-479': { classe: 'b', variante: 'vat-form-box-479-simple' },
	'vat-form-warning-non-deductible-not-split': PART_NON_DEDUCTIBLE,
	'vat-form-non-deductible-column-deducted-tax': PART_NON_DEDUCTIBLE,
	'vat-form-non-deductible-not-split-detail': PART_NON_DEDUCTIBLE,
	'vat-form-uncounted-not-declared': { classe: 'b', variante: 'vat-form-uncounted-not-declared-simple' },
	'vat-form-uncounted-not-declared-simple': { classe: 'c', raison: 'variante de méthode simple : dit qu’aucun impôt préalable ne s’y déduit' },
	// Story 86-9 (C-9-19, C-9-20) : trois phrases « ce qu'est la ligne » et un geste le disent.
	'vat-form-line-not-served-what-correction': {
		classe: 'c',
		raison: 'avertissement d’une méthode simple : une correction de l’impôt préalable que la période ne compte pas',
	},
	'vat-form-line-not-served-what-input-tax-line': {
		classe: 'c',
		raison: 'avertissement d’une méthode simple : l’impôt préalable ne s’y déduit pas',
	},
	'vat-form-line-not-served-what-input-tax-line-reversal': {
		classe: 'c',
		raison: 'avertissement d’une méthode simple : la contre-passation d’un achat d’une autre méthode, que celle-ci ne compte pas',
	},
	'vat-form-line-not-served-gesture-edit-input-tax': {
		classe: 'c',
		raison: 'avertissement d’une méthode simple : l’écriture se ressaisit sans ligne d’impôt préalable',
	},
	'vat-form-concordance-row-input-tax': { classe: 'b', variante: 'vat-form-concordance-row-input-tax-simple' },
	'vat-form-concordance-row-input-tax-simple': { classe: 'c', raison: 'nomme les comptes d’impôt préalable, dont le solde n’entre pas au décompte' },
	'vat-form-concordance-column-effect-input-tax': { classe: 'b', variante: 'vat-form-concordance-column-effect-input-tax-simple' },
	'vat-form-concordance-column-effect-input-tax-simple': { classe: 'c', raison: 'nomme les comptes d’impôt préalable' },
	'vat-form-concordance-designated-input-tax': AVIS_IMPOT_PREALABLE,
	'vat-form-concordance-designated-input-tax-unnumbered': AVIS_IMPOT_PREALABLE,
	'vat-form-concordance-designated-input-tax-no-role': AVIS_IMPOT_PREALABLE,
	'vat-form-concordance-designated-input-tax-no-role-unnumbered': AVIS_IMPOT_PREALABLE,
	'vat-form-corrections-title': { classe: 'b', variante: 'vat-form-corrections-title-simple' },
	'vat-returns-annual-total-input-tax': { classe: 'b', variante: 'vat-returns-annual-total-input-tax-simple' },
	'vat-returns-annual-total-payable': { classe: 'b', variante: 'vat-returns-annual-total-payable-simple' },
	// Epic 87
	'vat-settings-deferred-missing': REGLAGE_DIFFERE,
	'vat-settings-deferred-ambiguous': REGLAGE_DIFFERE,
	'vat-settings-received-notice-purchase-title': MENTION_DU_RECU,
	'vat-settings-received-notice-purchase-help': MENTION_DU_RECU,
	'invoices-warning-deferred-restored-side-purchase': DIFFERE_FOURNISSEUR,
	'error-settlement-vat-recoverable-account-is-payable': DIFFERE_FOURNISSEUR,
	'supplier-invoices-cancel-blocked-paid-with-vat-transfer': DIFFERE_FOURNISSEUR,
	'supplier-invoices-pay-vat-deferred-inconsistent': DIFFERE_FOURNISSEUR,
	'supplier-invoices-pay-vat-deferred-inconsistent-negative-remaining': DIFFERE_FOURNISSEUR,
	'supplier-invoices-pay-vat-deferred-inconsistent-tax-without-base': DIFFERE_FOURNISSEUR,
	'supplier-invoices-pay-vat-deferred-inconsistent-base-without-tax': DIFFERE_FOURNISSEUR,
	'supplier-invoices-pay-vat-deferred-inconsistent-several-deferred-accounts': DIFFERE_FOURNISSEUR,
	'reconciliation-failed-vat-transfer-account-recoverable': RAPPROCHEMENT,
	'reconciliation-failed-vat-recoverable-account-is-payable-account': RAPPROCHEMENT,
	'reconciliation-failed-supplier-vat-deferred-inconsistent': RAPPROCHEMENT,
	'reconciliation-failed-supplier-vat-deferred-inconsistent-negative-remaining': RAPPROCHEMENT,
	'reconciliation-failed-supplier-vat-deferred-inconsistent-tax-without-base': RAPPROCHEMENT,
	'reconciliation-failed-supplier-vat-deferred-inconsistent-base-without-tax': RAPPROCHEMENT,
	'reconciliation-failed-supplier-vat-deferred-inconsistent-several-deferred-accounts': RAPPROCHEMENT,
	'supplier-invoices-cancel-blocked-vat-transition-posted-for-piece': TRANSITION_DE_MODE,
	'error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece': TRANSITION_DE_MODE,
	'supplier-invoices-cancel-blocked-vat-transition-reversed': TRANSITION_DE_MODE,
	'error-supplier-invoice-cancel-blocked-vat-transition-reversed': TRANSITION_DE_MODE,
	'error-supplier-invoice-unvalidate-blocked-vat-transition-reversed': TRANSITION_DE_MODE,
	'vat-mode-transition-help-agreed-to-received': TRANSITION_DE_MODE,
	'vat-mode-transition-help-received-to-agreed': TRANSITION_DE_MODE,
	'vat-mode-transition-blocker-vat-recoverable-account-missing': TRANSITION_DE_MODE,
	'vat-mode-transition-total-input-tax': TRANSITION_DE_MODE,
	'vat-mode-transition-dialog-totals': TRANSITION_DE_MODE,
};

/** Les clés du catalogue et leur valeur (une ligne `clé = valeur`). */
function catalogue(): Map<string, string> {
	const m = new Map<string, string>();
	for (const ligne of readFileSync(CATALOGUE, 'utf-8').split('\n')) {
		const r = /^([a-z0-9-]+) = (.*)$/.exec(ligne);
		if (r) m.set(r[1], r[2]);
	}
	return m;
}

/** Le relevé : les clés dont la valeur dit « impôt préalable », quelle que soit la casse. */
function releve(cat: Map<string, string>): string[] {
	return [...cat].filter(([, v]) => /impôt préalable/i.test(v)).map(([k]) => k);
}

/** `true` si `condition` paraît sur une ligne de code de `fichier`, non sur une ligne de commentaire. */
function conditionEnCode(fichier: string, condition: string): boolean {
	return readFileSync(fichier, 'utf-8')
		.split('\n')
		.some((l) => l.includes(condition) && !/^\s*(\/\/|\*|\/\*|<!--)/.test(l));
}

/** Les écarts entre un relevé et une table de classement (fonction pure, pour la sonde). */
function ecarts(trouvees: readonly string[], table: Record<string, Classe>, cat: Map<string, string>): string[] {
	const out: string[] = [];
	for (const k of trouvees) if (!(k in table)) out.push(`clé non classée : ${k}`);
	for (const k of Object.keys(table)) if (!trouvees.includes(k)) out.push(`clé classée absente du relevé : ${k}`);
	for (const [k, c] of Object.entries(table)) {
		if (c.classe === 'b' && !cat.has(c.variante)) out.push(`${k} : variante ${c.variante} absente du catalogue`);
		if (c.classe === 'a' && !conditionEnCode(c.site.fichier, c.site.condition)) {
			out.push(`${k} : condition « ${c.site.condition} » absente de ${c.site.fichier}`);
		}
	}
	return out;
}

describe('« impôt préalable » : ensemble clos des clés du catalogue fr-CH (Story 86-5b, passe P4)', () => {
	const cat = catalogue();
	const trouvees = releve(cat);

	it('chaque clé du relevé est classée, une seule fois, et chaque classement tient', () => {
		expect(trouvees.length).toBeGreaterThan(40);
		expect(ecarts(trouvees, CLASSEMENT, cat)).toEqual([]);
	});

	it('décompte par classe', () => {
		const n = (c: string) => Object.values(CLASSEMENT).filter((x) => x.classe === c).length;
		expect({ a: n('a'), b: n('b'), c: n('c'), d: n('d') }).toEqual({ a: 7, b: 8, c: 11, d: 66 });
	});

	it('sonde : une clé retirée de la table, une clé inventée, une variante inconnue, une condition introuvable', () => {
		const sans = { ...CLASSEMENT };
		delete sans['vat-form-box-479'];
		expect(ecarts(trouvees, sans, cat)).toEqual(['clé non classée : vat-form-box-479']);
		expect(ecarts(trouvees, { ...CLASSEMENT, 'cle-inventee': { classe: 'c', raison: 'x' } }, cat)).toEqual([
			'clé classée absente du relevé : cle-inventee',
		]);
		expect(ecarts(trouvees, { ...CLASSEMENT, 'vat-form-box-479': { classe: 'b', variante: 'vat-form-box-479-inconnue' } }, cat)).toEqual([
			'vat-form-box-479 : variante vat-form-box-479-inconnue absente du catalogue',
		]);
		const condition = { fichier: AVIS_IMPOT_PREALABLE.site.fichier, condition: 'condition introuvable' };
		expect(
			ecarts(trouvees, { ...CLASSEMENT, 'vat-form-concordance-designated-input-tax': { classe: 'a', site: condition } }, cat),
		).toEqual([`vat-form-concordance-designated-input-tax : condition « condition introuvable » absente de ${condition.fichier}`]);
		// Revue P5 (L2) : une condition qui ne paraît qu'en commentaire ne compte pas.
		const enCommentaire = { fichier: AVIS_IMPOT_PREALABLE.site.fichier, condition: 'CancellationDating::OriginDate' };
		expect(readFileSync(enCommentaire.fichier, 'utf-8')).toContain(enCommentaire.condition);
		expect(
			ecarts(trouvees, { ...CLASSEMENT, 'vat-form-concordance-designated-input-tax': { classe: 'a', site: enCommentaire } }, cat),
		).toEqual([
			`vat-form-concordance-designated-input-tax : condition « CancellationDating::OriginDate » absente de ${enCommentaire.fichier}`,
		]);
	});
});
