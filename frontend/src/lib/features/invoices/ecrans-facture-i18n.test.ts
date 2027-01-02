// @vitest-environment node
/**
 * Story 112-5a (#1775, #2048) — les écrans de facture (formulaire, fiche, modification)
 * ne portent plus de texte français en dur, et le titre « Lignes » est un `h2`.
 *
 * Garde sur la source : le relevé est une LISTE FERMÉE des chaînes que l'issue et la fiche
 * citent (recomptées par `grep -nP '>\s*[A-ZÉÈ][^<>{}]{2,40}\s*<'` sur les trois fichiers), cherchées
 * comme TEXTE DE BALISE (`>texte<`) ; les commentaires sont retirés avant la recherche.
 * Story 120-3 (#2202) : les messages construits en script ont leur propre liste fermée, cherchée
 * dans la source une fois retirés les commentaires et les replis d'`i18nMsg`.
 * Angle mort écrit : une chaîne hors de ces listes n'est pas couverte.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { findCallSites, masquerCommentaires, readFallback } from '$lib/shared/i18n-literal-reader.js';
import { catalogueDe, releveDesReplis, sourcesDesDossiers } from '$lib/shared/i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;
const FICHIERS = [
	'src/lib/components/invoices/InvoiceForm.svelte',
	'src/routes/(app)/invoices/[id]/+page.svelte',
	'src/routes/(app)/invoices/[id]/edit/+page.svelte'
];
const EN_DUR = [
	'Facture — Kesh',
	'Modifier facture — Kesh',
	'Facture',
	'Date',
	'Échéance',
	'Conditions de paiement',
	'Description',
	'Quantité',
	'Prix unitaire',
	'TVA %',
	'Compte de produit',
	'Total',
	'Lignes',
	'Annuler',
	'Conflit de version',
	'Recharger',
	'Chargement…',
	'Modifier la facture',
	'Ligne libre',
	'Depuis catalogue',
	'Retour',
	'Valider',
	'Modifier',
	"Voir l'écriture comptable",
	'Sélectionner un produit',
	'Aucun produit',
	'Aucun contact',
	'Fermer'
];
const EN_DUR_ATTRIBUTS = [
	'placeholder="ex. 30 jours net"',
	'aria-label="Taux TVA"',
	'placeholder="Rechercher un produit…"',
	"'Enregistrer' : 'Créer la facture'"
];
const PICKERS = [
	'src/lib/components/invoices/ContactPicker.svelte',
	'src/lib/components/invoices/ProductPicker.svelte'
];
const NEUVES = [
	'invoice-form-lines-title',
	'invoice-conflict-reload',
	'invoice-conflict-form-body',
	// Correctif 1828 : la réponse perdue à la modification.
	'invoice-conflict-fields',
	'invoice-conflict-line',
	'invoice-conflict-lines',
	'invoice-form-edit-lost-reply',
	'invoice-form-edit-lost-reply-left',
	'invoice-form-edit-already-saved',
	'invoice-form-edit-not-draft',
	'invoice-form-edit-notice-link',
	'invoice-form-create-button',
	'invoice-form-payment-terms-placeholder',
	'invoice-line-vat-rate-label',
	'invoice-vat-short'
];

function sansCommentaires(src: string): string {
	return src.replace(/<!--[\s\S]*?-->/g, '').replace(/\/\*[\s\S]*?\*\//g, '');
}

describe('écrans de facture sans français en dur (#1775)', () => {
	for (const f of [...FICHIERS, ...PICKERS]) {
		it(`${f} : aucun texte de balise en dur`, () => {
			const src = sansCommentaires(readFileSync(f, 'utf8'));
			const trouves = EN_DUR.filter((t) =>
				new RegExp('>\\s*' + t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\s*<').test(src)
			);
			expect(trouves).toEqual([]);
		});
	}

	it('attributs et expressions : aucun libellé en dur (liste fermée de la passe 1)', () => {
		const src = [...FICHIERS, ...PICKERS].map((f) => sansCommentaires(readFileSync(f, 'utf8'))).join('\n');
		expect(EN_DUR_ATTRIBUTS.filter((t) => src.includes(t))).toEqual([]);
		expect(src).not.toContain("?? 'Brouillon'");
		expect(src).not.toMatch(/TVA \{p\.vatRate\}/);
	});

	it('la clé morte invoice-conflict-body a disparu des catalogues', () => {
		for (const locale of LOCALES) {
			expect(catalogueDe(RACINE_FTL, locale).has('invoice-conflict-body'), locale).toBe(false);
		}
	});

	it('le paragraphe du dialogue de conflit passe par une clé', () => {
		const src = sansCommentaires(readFileSync(FICHIERS[0], 'utf8'));
		expect(src).not.toMatch(/<p class="text-sm">\s*Cette facture/);
		expect(src).toContain("'invoice-conflict-form-body'");
	});

	it('les clés neuves existent dans les quatre catalogues, et leur repli est la valeur fr-CH', () => {
		const fr = catalogueDe(RACINE_FTL, 'fr-CH');
		for (const locale of LOCALES) {
			const valeurs = catalogueDe(RACINE_FTL, locale);
			expect(NEUVES.filter((c) => !valeurs.get(c)), locale).toEqual([]);
		}
		const parCle = releveDesReplis(sourcesDesDossiers(['src/lib/components/invoices']));
		for (const c of NEUVES) {
			expect([...(parCle.get(c) ?? [])], c).toEqual([fr.get(c)]);
		}
	});
});

describe('titre « Lignes » du formulaire (#2048)', () => {
	it('est un h2 (la page porte un h1), plus un h3', () => {
		const src = sansCommentaires(readFileSync(FICHIERS[0], 'utf8'));
		expect(src).toMatch(/<h2 class="mb-2 text-lg font-semibold">\s*\{i18nMsg\('invoice-form-lines-title'/);
		expect(src).not.toMatch(/<h3 class="mb-2 text-lg font-semibold">/);
	});
});

// Story 120-3 (#2202) — les messages posés par le script. Le repli d'`i18nMsg` porte souvent le texte
// même qu'on cherche : il se retire d'abord.
const EN_DUR_DANS_LES_SCRIPTS = [
	'Identifiant de facture invalide',
	'Erreur lors de la suppression',
	'Configurez les comptes par défaut',
	'Demandez à votre administrateur de configurer',
	'Erreur lors de la validation',
	'Erreur de chargement des produits',
	'Rechercher un contact…'
];

/** La source sans ses commentaires ni le repli littéral de chaque `i18nMsg`. */
function sansCommentairesNiReplis(texte: string): string {
	// Mêmes longueurs : les positions rendues par le lecteur restent justes.
	const source = masquerCommentaires(texte.replace(/<!--[\s\S]*?-->/g, (c) => ' '.repeat(c.length)));
	const out = source.split('');
	for (const site of findCallSites(source)) {
		const debut = site.afterFirstArg;
		const repli = readFallback(source, debut);
		if (debut === null || repli?.kind !== 'literal') continue;
		for (let i = debut; i < repli.end; i++) out[i] = ' ';
	}
	return out.join('');
}
const enDurDansLeScript = (texte: string) => {
	const src = sansCommentairesNiReplis(texte);
	return EN_DUR_DANS_LES_SCRIPTS.filter((t) => src.includes(t));
};

describe('écrans de facture : aucun message de script en dur (120-3, #2202)', () => {
	it('sonde : un littéral est vu, un repli et un commentaire ne le sont pas', () => {
		const t = 'Erreur lors de la suppression';
		expect(enDurDansLeScript(`<script>x = '${t}';</script>`)).toEqual([t]);
		expect(enDurDansLeScript(`<script>x = i18nMsg('invoices-sonde', '${t}');</script>`)).toEqual([]);
		expect(enDurDansLeScript(`<script>x = i18nMsg('invoices-sonde', '${t}') ?? '${t}';</script>`)).toEqual([t]);
		expect(enDurDansLeScript(`<script>\n// ${t}\n</script><!-- ${t} -->`)).toEqual([]);
	});

	for (const f of [...FICHIERS, ...PICKERS]) {
		it(`${f} : aucun des sept textes hors d'un repli`, () => {
			expect(enDurDansLeScript(readFileSync(f, 'utf8'))).toEqual([]);
		});
	}
});
