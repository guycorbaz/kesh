/**
 * Garde « le catalogue ne ment pas en français » — divergences ACTIVES.
 *
 * ⚠️ **Elle ne garde pas la même chose que `i18n-un-repli-par-cle.test.ts`, et la
 * différence est le mot ACTIVE.** Cette dernière interdit qu'une clé porte deux replis
 * divergents, sur les domaines qu'elle énumère — un défaut alors **latent** : tant que la
 * clé manque des catalogues, `i18nMsg` retombe sur le repli du site appelant et chaque
 * écran affiche le bon libellé. C'est la traduction qui l'activerait.
 *
 * Celle-ci croise le relevé avec le catalogue `fr-CH` et ne retient que les clés qui y
 * **figurent déjà**. Pour celles-là, `i18nMsg` fait `_messages[key] || fallback`
 * (`utils/i18n.svelte.ts:15`) : le catalogue gagne, le repli n'est jamais lu, et l'un des
 * deux sites affiche **aujourd'hui, en français, un message qui n'est pas le sien**.
 * Ce n'est pas une dette de traduction — c'est un défaut d'affichage en production.
 *
 * ⚠️ **Sans filtre de préfixe, délibérément.** La garde par domaines n'aurait rien vu des
 * six cas corrigés le 2026-08-22 : ils portaient sur `error-internal`, `error-validation`
 * et `error-unexpected`, des clés **transverses** qu'aucun préfixe de domaine ne couvre.
 * Le plus lourd — dix `catch` de l'onboarding effondrés sur « Erreur interne » — vivait
 * dans le tout premier écran qu'un nouvel utilisateur voit.
 *
 * ⚠️ **La borne anti-test-muet est l'allowlist elle-même, et c'est voulu.** Chaque entrée
 * de `TOLEREES` doit *encore* être divergente : si le lecteur casse, si l'arbre est
 * déplacé, si `findCallSites` cesse de rendre des sites, le relevé se vide — les douze
 * entrées cessent d'être divergentes et le second test rougit. Un compteur exact du
 * relevé aurait le même effet, mais rougirait aussi à chaque clé ajoutée par une story
 * i18n ordinaire : coût récurrent pour un contrôle qu'on obtient ici gratuitement.
 * *(Arbitrage du 2026-08-22 — régime allégé sur l'i18n : on traduit, on ne fignole pas.)*
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { findCallSites, readFallback, masquerCommentaires } from './i18n-literal-reader.js';
import { dansLePerimetreDeFichier } from './i18n-harvest.js';
import { catalogueDe, ecartsAuCatalogue, releveDesReplis, sourcesDesDossiers } from './i18n-repli-catalogue';

const RACINE = 'src';
const RACINE_FTL = '../crates/kesh-i18n/locales';

/**
 * Divergences actives tolérées — relevé du 2026-08-22, douze entrées.
 *
 * ⚠️ **Le critère de tolérance est « imprécision » contre « contresens ».** Une entrée
 * n'est admissible ici que si les deux replis désignent la MÊME chose et que la valeur du
 * catalogue reste vraie sur les deux sites, fût-elle mal calibrée (trop longue pour une
 * colonne, trop courte pour un titre). Dès qu'un site affiche une phrase qui *dit autre
 * chose* — nomme la mauvaise opération, perd le diagnostic, désigne un autre objet —, ce
 * n'est plus une imprécision : la clé doit être scindée, comme l'ont été les six du
 * 2026-08-22.
 */
const TOLEREES: readonly { cle: string; motif: string }[] = [
	{
		cle: 'common-loading',
		motif: "typographie seule — « Chargement... » contre « Chargement… » (U+2026) ; le catalogue porte la forme correcte",
	},
	{
		cle: 'admin-restore-error-invalid',
		motif: "typographie seule — apostrophe droite contre courbe, même phrase, dans le même fichier",
	},
	{
		cle: 'bank-accounts-actions-link-account',
		motif: "« Lier » en colonne d'actions contre « Lier au plan comptable » en titre de formulaire ; le catalogue impose la forme longue dans une colonne étroite — gêne de largeur, pas contresens",
	},
	{
		cle: 'bank-import-profile-labels-bank-name',
		motif: "en-tête de colonne « Banque » contre étiquette de champ « Nom de la banque » — même grandeur, calibrage différent",
	},
	{
		cle: 'bank-import-profile-labels-filename-pattern',
		motif: "même cause que `-bank-name` : en-tête de colonne contre étiquette de champ",
	},
	{
		cle: 'bank-import-profile-labels-encoding',
		motif: "même cause que `-bank-name` : en-tête de colonne contre étiquette de champ",
	},
	{
		cle: 'reports-column-account-number',
		motif: "« N° » dans trois tableaux serrés contre « N° de compte » dans le bilan — même colonne, calibrage différent",
	},
	{
		cle: 'reports-export-csv-button',
		motif: "« Export CSV » contre « Exporter CSV » — synonymes, même action",
	},
	{
		cle: 'contact-filter-search-placeholder',
		motif: "placeholder détaillé du champ principal contre « Rechercher… » d'un second champ du même écran — même fonction",
	},
	{
		cle: 'product-filter-search',
		motif: "même cause que `contact-filter-search-placeholder`",
	},
	{
		cle: 'dunning-edit',
		motif: "« Modifier » en bouton de ligne contre « Modifier le niveau » en titre de formulaire — le catalogue affiche la forme courte, perte de précision sans ambiguïté",
	},
];

// ─────────────────────────────────────────────────────────────────────────────

function clesDuCatalogueFr(): Set<string> {
	const texte = readFileSync(join(RACINE_FTL, 'fr-CH', 'messages.ftl'), 'utf-8');
	const cles = new Set<string>();
	for (const ligne of texte.split('\n')) {
		const m = /^([a-zA-Z][\w-]*)\s*=/.exec(ligne);
		if (m) cles.add(m[1]);
	}
	return cles;
}

/** Relève, pour chaque clé, l'ensemble de ses replis littéraux distincts et leurs sites. */
function replisParCle(): Map<string, Map<string, string[]>> {
	const trouves = new Map<string, Map<string, string[]>>();
	const parcourir = (rep: string) => {
		for (const e of readdirSync(rep, { withFileTypes: true })) {
			const chemin = join(rep, e.name);
			if (e.isDirectory()) {
				parcourir(chemin);
				continue;
			}
			if (!dansLePerimetreDeFichier(e.name)) continue;
			const source = masquerCommentaires(readFileSync(chemin, 'utf-8'));
			for (const site of findCallSites(source)) {
				if (site.arg?.kind !== 'literal') continue;
				const repli = readFallback(source, site.afterFirstArg);
				if (repli === null || repli.kind !== 'literal') continue;
				const cle = site.arg.value;
				if (!trouves.has(cle)) trouves.set(cle, new Map());
				const parTexte = trouves.get(cle)!;
				if (!parTexte.has(repli.value)) parTexte.set(repli.value, []);
				parTexte.get(repli.value)!.push(`${chemin}:${site.line}`);
			}
		}
	};
	parcourir(RACINE);
	return trouves;
}

/** Les clés dont les replis divergent ET qui sont déjà servies par le catalogue fr-CH. */
function divergencesActives(): string[] {
	const auCatalogue = clesDuCatalogueFr();
	return [...replisParCle()]
		.filter(([cle, parTexte]) => parTexte.size > 1 && auCatalogue.has(cle))
		.map(([cle]) => cle);
}

describe('le catalogue fr-CH ne ment sur aucun site', () => {
	it('aucune clé déjà traduite ne porte deux replis divergents, hors tolérées', () => {
		const tolerees = new Set(TOLEREES.map((t) => t.cle));
		const actives = divergencesActives().filter((c) => !tolerees.has(c));
		expect(actives).toEqual([]);
	});

	// ⚠️ Ce test EST la borne anti-test-muet — cf. l'en-tête du fichier. Il rougit dans les
	// deux sens : une entrée dont la divergence a été corrigée doit sortir de la liste
	// (sinon l'allowlist devient un cimetière qui ne garde plus rien), et un relevé qui se
	// viderait pour cause de lecteur cassé les ferait toutes sortir d'un coup.
	it("aucune entrée tolérée n'est périmée — chacune est encore divergente", () => {
		const actives = new Set(divergencesActives());
		const perimees = TOLEREES.map((t) => t.cle).filter((c) => !actives.has(c));
		expect(perimees).toEqual([]);
	});

	// ⚠️ **La garde générique ci-dessus resterait VERTE si l'on refusionnait les deux clés** :
	// une clé unique portant partout le même repli ne diverge pas — elle ment simplement sur
	// la moitié de ses sites. C'est pourquoi une scission se verrouille par ses DEUX sens, et
	// non par la seule existence des clés : un `toBeDefined` passerait alors que `-detail-title`
	// aurait disparu. Même patron que l'assertion des deux totaux de `supplier-invoices`.
	it('les deux titres d’avoir restent DEUX clés — la fusion ne peut pas revenir', () => {
		const releve = replisParCle();
		expect([...(releve.get('credit-notes-title')?.keys() ?? [])]).toEqual(['Avoirs']);
		expect([...(releve.get('credit-notes-detail-title')?.keys() ?? [])]).toEqual(['Avoir']);
	});

	it('chaque tolérance porte un motif écrit', () => {
		expect(TOLEREES.filter((t) => t.motif.trim().length < 20).map((t) => t.cle)).toEqual([]);
	});
});

/**
 * Valeur `fr-CH` d'une clé, **lignes de continuation comprises**. Règle commune aux trois
 * analyseurs de catalogue — celui-ci, `catalogue_fr` (`crates/kesh-api/tests/textes_coherents.rs`)
 * et `valeurs_brutes` (`kesh-i18n`), alignés en revue de code P2 (B2-4, E2-4, A-4) : tête
 * `^([a-zA-Z][\w-]*) = ?(.*)$` ; une ligne qui commence par un blanc prolonge la valeur, jointe
 * par une espace sauf à une valeur encore vide (forme bloc) ; toute autre ligne — tête,
 * commentaire, ligne vide, `}` de sélecteur en colonne 0 — la clôt sans s'y ajouter. Sans elle,
 * une clé passée sur plusieurs lignes serait lue tronquée et G13 rougirait sans régression.
 * `undefined` si la clé n'y figure pas. Anti-test-muet : le premier `it` de G13.
 */
function valeurDuCatalogueFr(cle: string): string | undefined {
	const texte = readFileSync(join(RACINE_FTL, 'fr-CH', 'messages.ftl'), 'utf-8');
	let valeur: string | undefined;
	for (const ligne of texte.split('\n')) {
		const m = /^([a-zA-Z][\w-]*) = ?(.*)$/.exec(ligne);
		if (m) {
			if (valeur !== undefined) return valeur;
			if (m[1] === cle) valeur = m[2];
		} else if (valeur !== undefined) {
			if (/^[ \t]/.test(ligne) && ligne.trim() !== '') {
				valeur += (valeur === '' ? '' : ' ') + ligne.trim();
			} else return valeur;
		}
	}
	return valeur;
}

/**
 * G13 (Story 15-14a, #569 et #547) — les replis frontend **à site unique** suivent le catalogue.
 *
 * ⚠️ La garde ci-dessus ne voit pas ces clés : elle ne retient que celles qui portent **au
 * moins deux** replis distincts (`parTexte.size > 1`). Chacune des cent treize clés
 * ci-dessous n'a qu'un texte de repli (un site d'appel, ou plusieurs qui disent la même
 * chose) ; un repli resté à l'ancien texte n'y rougirait pas, et l'écran l'afficherait dès
 * que le catalogue manque (premier rendu, catalogue non chargé). *(« treize » jusqu'à la
 * Story v016-2b, qui en ajoute soixante-dix-huit : 13 + 78 = 91, recompté sur la liste ; 93 à la
 * remédiation de sa revue P1, avec `bank-import-manual-warning-duplicate-lines-generic` et
 * `bank-import-manual-load-error` ; 94 à celle de sa revue P2, avec
 * `bank-import-manual-preview-outdated-server` ; 96 à la Story v017-5, avec
 * `imported-supplier-invoices-badge-no-qr` et `imported-supplier-invoices-report-no-qr`,
 * recompté sur la liste ; 97 à la Story 95-2, avec `invoice-validate-confirm-body` ; 98 à la Story 95-4, avec `invoice-edit-not-draft-validated` ; 97 à la fusion de la v0.26.0 dans la release des Epics 81 à 83, `vat-purchase-no-rates` retirée avec l'ancien assistant d'achat ; Epic 101, sur sa branche : 109 recompté sur la liste le 2026-12-09 (les entrées intermédiaires n'avaient pas mis le décompte à jour) ; 114 à la Story 99-4, avec les cinq clés du contrôle de paiement ; 113 à la fusion de l'Epic 101 dans la release du 2026-12-18, les deux côtés gardés, recompté sur la liste.)*
 *
 * Le tableau attendu à UN élément est l'anti-test-muet : un relevé vide, une clé disparue du
 * catalogue (`[undefined]`) ou un second repli divergent rougissent tous.
 */
const REPLIS_A_SITE_UNIQUE: readonly string[] = [
	'settlement-cancel-blocked-fiscal-year-closed',
	'reconciliation-cancel-blocked-fiscal-year-closed',
	'supplier-invoices-cancel-blocked-fiscal-year-closed',
	'opening-balances-locked-first-year-closed',
	'invoice-default-revenue-account-unusable',
	// Story 94-8 (#1864) — les messages d'exercice réécrits au nom seul entre guillemets : un seul
	// repli littéral chacun, tenu égal au catalogue (les quatre confirmations de la page des
	// exercices à gabarit JS `${…}` ne sont pas des replis littéraux et n'y entrent pas).
	'journal-entries-reverse-next-year-dialog-body',
	'opening-balances-intro',
	'opening-balances-complete-date-opening',
	'opening-balances-complete-date-today',
	'fiscal-years-checks-k1-attention',
	'reports-nav-heading-several',
	'reconciliation-cancel-confirm-entry',
	'reconciliation-cancel-confirm-invoice',
	'reconciliation-cancel-confirm-supplier-invoice',
	'reconciliation-cancel-confirm-group',
	'reconciliation-cancel-confirm-group-supplier',
	// Revue de code P2, A-1/E2-2 : la réouverture prescrite est bornée aux exercices postérieurs.
	'journal-entries-modify-blocked-later-fiscal-year-closed',
	'fiscal-year-out-of-order-warning',
	// Revue de code P2, E2-1 : les numéros de compte de l'écran Comptes bancaires sont ceux des
	// plans livrés (1010 Poste, 1020 Banque) — G4-bis lit le catalogue, G13 tient le repli égal.
	'bank-accounts-labels-page-subtitle',
	'bank-accounts-tooltip-journal-account',
	// Story 112-1 (#1915) : sous-titre de l'écran Réconciliation, un seul site (+page.svelte).
	'reconciliation-page-subtitle',
	// Story 15-1a2-0 (#518) — le rang 2 bis, un texte par famille d'annulation.
	'settlement-cancel-blocked-lettering-closed',
	'reconciliation-cancel-blocked-lettering-closed',
	'supplier-invoices-cancel-blocked-lettering-closed',
	// Story v016-2b (#816, AC-23, AC-24) — quatre clés existantes au texte récrit pour valoir
	// aussi d'un relevé saisi : les deux en-têtes de la liste, la boîte de clôture d'un compte
	// (qui garde « rouvrir », G8) et l'aide de K2 — repli et catalogue au même commit.
	'bank-import-labels-list-col-imported-at',
	'bank-import-labels-list-col-filename',
	'bank-accounts-close-dialog-body',
	'fiscal-years-checks-k2-help',
	// Story v016-2b — les clés statiques neuves de l'écran de saisie, du détail et de la
	// suppression d'un relevé saisi (60 `bank-import-manual-*` hors la famille dynamique
	// `bank-import-manual-reason-`, gardée par `MOTIFS_DYNAMIQUES` et le test Rust croisé ;
	// 14 `bank-import-detail-*`). Toutes à repli littéral ; aucun préfixe ajouté à
	// `PREFIXES_REPLI_EGAL_AU_CATALOGUE` (les `bank-import-manual-errors-*` de la 2a sont des
	// messages serveur, sans site frontend).
	'bank-import-detail-back',
	'bank-import-detail-col-reference',
	'bank-import-detail-col-status',
	'bank-import-detail-entered-at',
	'bank-import-detail-error-invalid-id',
	'bank-import-detail-error-not-found',
	'bank-import-detail-file',
	'bank-import-detail-heading',
	'bank-import-detail-imported-at',
	'bank-import-detail-manual-name',
	'bank-import-detail-manual-name-numbered',
	'bank-import-detail-source-format',
	'bank-import-detail-statement',
	'bank-import-detail-title',
	'bank-import-manual-add-line',
	'bank-import-manual-back',
	'bank-import-manual-blocked-account',
	'bank-import-manual-blocked-balances',
	'bank-import-manual-blocked-confirmations',
	'bank-import-manual-blocked-gap',
	'bank-import-manual-blocked-line',
	'bank-import-manual-blocked-line-count',
	'bank-import-manual-blocked-period',
	'bank-import-manual-blocked-period-inverted',
	'bank-import-manual-blocked-preview',
	'bank-import-manual-blocked-statement-number',
	'bank-import-manual-closing-balance',
	'bank-import-manual-col-booking-date',
	'bank-import-manual-col-counterparty',
	'bank-import-manual-col-credit',
	'bank-import-manual-col-debit',
	'bank-import-manual-col-details',
	'bank-import-manual-col-reference',
	'bank-import-manual-col-value-date',
	'bank-import-manual-computed-closing',
	'bank-import-manual-confirm-duplicate-file',
	'bank-import-manual-confirm-duplicate-lines',
	'bank-import-manual-confirm-opening-gap',
	'bank-import-manual-delete-blocked',
	'bank-import-manual-delete-button',
	'bank-import-manual-delete-dialog-body',
	'bank-import-manual-delete-dialog-title',
	'bank-import-manual-delete-error-not-found',
	'bank-import-manual-delete-error-reconciled',
	'bank-import-manual-delete-success',
	'bank-import-manual-entered-closing',
	'bank-import-manual-error-cell',
	'bank-import-manual-error-duplicate-file',
	'bank-import-manual-error-field',
	'bank-import-manual-error-rejected',
	'bank-import-manual-error-rows',
	'bank-import-manual-field-amount',
	'bank-import-manual-field-lines',
	'bank-import-manual-gap',
	'bank-import-manual-info-overlap',
	'bank-import-manual-intro',
	'bank-import-manual-link',
	'bank-import-manual-opening-balance',
	'bank-import-manual-optional',
	'bank-import-manual-page-title',
	'bank-import-manual-period-from',
	'bank-import-manual-period-to',
	'bank-import-manual-preview-ok',
	'bank-import-manual-preview-stale',
	'bank-import-manual-remove-line',
	'bank-import-manual-save',
	'bank-import-manual-statement-number',
	'bank-import-manual-success',
	'bank-import-manual-total-credits',
	'bank-import-manual-total-debits',
	'bank-import-manual-verify',
	'bank-import-manual-warning-duplicate-file',
	'bank-import-manual-warning-duplicate-lines',
	'bank-import-manual-warning-duplicate-lines-generic',
	'bank-import-manual-load-error',
	'bank-import-manual-preview-outdated-server',
	'bank-import-manual-warning-opening-gap',
	// Story v017-5 (#854, AC-7) — le badge et la mention du rapport d'un document sans données
	// QR (« Aucune QR-facture exploitable ») : le préfixe `imported-supplier-invoices-` n'est pas
	// à `PREFIXES_REPLI_EGAL_AU_CATALOGUE`, et aucune autre garde ne comparait ces replis.
	'imported-supplier-invoices-badge-no-qr',
	'imported-supplier-invoices-report-no-qr',
	// Story 95-2 (#1877) — le corps du dialogue de validation d'une facture : le repli de
	// `invoices/[id]/+page.svelte` reprend la valeur fr-CH exacte.
	'invoice-validate-confirm-body',
	// Story 95-4 (#1955) — le refus de modification d'une facture validée : le repli de
	// `invoices/[id]/edit/+page.svelte` reprend la valeur fr-CH exacte (un seul site d'appel).
	'invoice-edit-not-draft-validated',
	// Story 99-4 (#1984) — le contrôle « Paiement » de la liste des factures clients : une seule
	// occurrence littérale de chaque clé, au repli égal à la valeur fr-CH (les quatre `due-dates-
	// filter-*` sont reprises de l'échéancier, qui les compose et dont aucun site n'est littéral).
	'invoice-payment-filter-label',
	'due-dates-filter-all',
	'due-dates-filter-unpaid',
	'due-dates-filter-overdue',
	'due-dates-filter-paid',
];

describe('les replis frontend à site unique suivent le catalogue fr-CH (G13)', () => {
	// Anti-test-muet de `valeurDuCatalogueFr` — les trois cas réels de la règle commune aux trois
	// analyseurs (mêmes assertions dans `kesh-api` et `kesh-i18n`).
	it('valeurDuCatalogueFr suit la règle commune des trois analyseurs', () => {
		const corps = valeurDuCatalogueFr('email-password-reset-body') ?? '';
		expect(corps.startsWith('Vous avez demandé'), corps).toBe(true);
		expect(corps.endsWith('ignorez cet email.'), corps).toBe(true);
		expect(valeurDuCatalogueFr('auth-recovery-forgot-title')).toBe('Mot de passe oublié');
		expect(valeurDuCatalogueFr('error-account-not-postable')?.endsWith('choisissez des comptes imputables.')).toBe(true);
	});

	it('les_replis_frontend_a_site_unique_suivent_le_catalogue', () => {
		const releve = replisParCle();
		for (const cle of REPLIS_A_SITE_UNIQUE) {
			expect([...(releve.get(cle)?.keys() ?? [])], cle).toEqual([valeurDuCatalogueFr(cle)]);
		}
	});
});

/**
 * G13 étendue par PRÉFIXE — Story 32-7 (refs #723 ; C-32-7-21, C-32-7-28 ; #758).
 *
 * Pour chaque préfixe d'écran ci-dessous, toutes les clés relevées dans `src/` (sites
 * littéraux, tests exclus) ont pour seul repli leur valeur fr-CH, et l'ensemble des clés
 * relevées est ÉGAL, dans les deux sens, à celui des clés du catalogue fr-CH qui
 * commencent par le préfixe — l'appartenance se juge par `startsWith`, jamais par une
 * sous-chaîne (le catalogue porte `audit-log-entity-mcp-server-settings`). Le relevé et
 * la comparaison sont ceux du module partagé `i18n-repli-catalogue.ts` (32-10b), réemployé
 * plutôt que dupliqué (DRY).
 *
 * `mcp-sends-` (32-8c) et `mcp-prompts-` (32-10b) avaient chacun leur garde, bornée au
 * dossier de leur écran, en attendant cette extension : ils y entrent, et le relevé
 * couvre désormais tout `src/`.
 *
 * Angle mort écrit : `nav-admin-mcp` est une clé de DONNÉE du menu, résolue par un site
 * non littéral que le relevé ne voit pas ; seule `FAMILLES_RESOLUES['nav-']`
 * (`i18n-keys.test.ts`) la tient — sans comparer son repli (#758).
 *
 * Anti-test-muet : le nombre de clés de chaque préfixe est écrit en dur, recompté par
 * `grep -c '^<préfixe>' crates/kesh-i18n/locales/fr-CH/messages.ftl`.
 */
const PREFIXES_REPLI_EGAL_AU_CATALOGUE: Readonly<Record<string, number>> = {
	// 95 → 97 à la remédiation de la revue de code P1 de la 32-7 (`-settings-retry`, `-form-expires-invalid`).
	'mcp-server-': 99,
	'mcp-sends-': 50,
	'mcp-prompts-': 94,
};

describe('G13 par préfixe — les replis suivent le catalogue fr-CH (Story 32-7)', () => {
	it('ecartsAuCatalogue : témoin rouge, témoin vert, startsWith', () => {
		const valeurs = new Map([
			['mcp-server-a', 'A'],
			['audit-log-entity-mcp-server-settings', 'Réglages'],
		]);
		expect(ecartsAuCatalogue(new Map([['mcp-server-a', new Set(['A'])]]), valeurs, 'mcp-server-')).toEqual([]);
		expect(ecartsAuCatalogue(new Map([['mcp-server-a', new Set(['B'])]]), valeurs, 'mcp-server-')).toEqual([
			'mcp-server-a : repli ["B"] ≠ "A"',
		]);
		// une clé au catalogue sans site littéral rougit ; une sous-chaîne n'entre pas
		expect(ecartsAuCatalogue(new Map(), valeurs, 'mcp-server-')).toEqual([
			'mcp-server-a : au catalogue, demandée par aucun site littéral',
		]);
	});

	const releve = releveDesReplis(sourcesDesDossiers([RACINE]));
	const fr = catalogueDe(RACINE_FTL, 'fr-CH');

	for (const [prefixe, nombre] of Object.entries(PREFIXES_REPLI_EGAL_AU_CATALOGUE)) {
		it(`les_replis_${prefixe}suivent_le_catalogue`, () => {
			expect(ecartsAuCatalogue(releve, fr, prefixe)).toEqual([]);
			expect([...releve.keys()].filter((c) => c.startsWith(prefixe))).toHaveLength(nombre);
		});
	}
});
