// @vitest-environment node
/**
 * Story 114-4 (#1776, #2210, #1777, #1531, #1779, #2206) — le formulaire de profil
 * bancaire CSV, la page Utilisateurs et la page Carnet d'adresses ne portent plus de
 * texte français en dur, et les aides du profil CSV ne citent aucune banque.
 *
 * Garde sur la source, LISTE FERMÉE des textes que la fiche relève (patron :
 * `invoices/ecrans-facture-i18n.test.ts`). Le texte cherché est la source après DEUX
 * masquages, faits avec les assistants de `i18n-literal-reader.js` :
 *   1. `masquerCommentaires` (positions gardées) ;
 *   2. pour chaque site d'`i18nMsg` dont le premier argument est lu, la plage de son
 *      SECOND argument (le repli fr-CH), blanchie : sans cela, le repli qui reste dans
 *      le fichier après le correctif tiendrait la garde rouge pour toujours.
 * Les textes de balise sont cherchés comme `>\s*texte\s*<`, le texte échappé avant
 * d'entrer dans la regex ; les attributs et les chaînes de script, tels qu'écrits dans
 * la source (délimiteurs et apostrophes échappées compris). Un `it` par entrée : chacune
 * a été vue rouge avant le correctif, ce qui prouve qu'aucune n'est vide par construction.
 *
 * Angle mort écrit : une chaîne hors de ces listes n'est pas couverte (la garde générale
 * `i18n-libelle-en-dur.test.ts` ne lit pas les nœuds de texte, son en-tête le dit).
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { catalogueDe, releveDesReplis } from '$lib/shared/i18n-repli-catalogue';
import { findCallSites, masquerCommentaires, readFallback } from '$lib/shared/i18n-literal-reader.js';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;

const FORM = 'src/lib/features/bank-import/BankProfileForm.svelte';
const USERS = 'src/routes/(app)/users/+page.svelte';
const CONTACTS = 'src/routes/(app)/contacts/+page.svelte';

/** La source sans commentaires ni second argument des sites d'`i18nMsg`. */
function sourceMasquee(chemin: string): string {
	const src = masquerCommentaires(readFileSync(chemin, 'utf8'));
	const out = src.split('');
	for (const site of findCallSites(src)) {
		if (site.afterFirstArg === null) continue;
		const repli = readFallback(src, site.afterFirstArg);
		if (!repli) continue;
		for (let i = site.afterFirstArg; i < repli.end; i++) if (out[i] !== '\n') out[i] = ' ';
	}
	return out.join('');
}

const echapper = (t: string) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const texteDeBalise = (src: string, t: string) => new RegExp('>\\s*' + echapper(t) + '\\s*<').test(src);

const BALISE: Record<string, string[]> = {
	[FORM]: [
		'; (point-virgule)',
		', (virgule)',
		'\\t (tabulation)',
		'— Auto-détection —',
		'date',
		'débit',
		'crédit',
		'montant',
		'référence',
		'détails'
	],
	[USERS]: [
		'Utilisateurs',
		'Nouvel utilisateur',
		'Chargement…',
		"Nom d'utilisateur",
		'Rôle',
		'Statut',
		'Créé le',
		'Actions',
		'Vous',
		'Actif',
		'Désactivé',
		'Aucun utilisateur trouvé.',
		'Créez un nouveau compte utilisateur.',
		'Mot de passe',
		'Confirmer le mot de passe',
		'Email (optionnel)',
		'Permet la réinitialisation du mot de passe par email.',
		"Permet la réinitialisation du mot de passe par email. Vider le champ supprime l'email.",
		'Annuler',
		'Modifier « {editUser?.username} »',
		'Modifiez le rôle ou le statut de cet utilisateur.',
		'Compte actif',
		'Désactiver « {disableUser?.username} » ?',
		'Cette action désactivera le compte. Ses sessions seront révoquées et il ne pourra plus se connecter.',
		'Réinitialiser le mot de passe de « {resetUser?.username} »',
		'Définissez un nouveau mot de passe pour cet utilisateur.',
		'Nouveau mot de passe',
		'Précédent',
		'Suivant'
	],
	[CONTACTS]: ['Non', 'Réinitialiser', 'Précédent', 'Suivant']
};

const CHAINES: Record<string, string[]> = {
	[FORM]: ["errorMessage = 'Erreur inattendue.'"],
	[USERS]: [
		'<title>Utilisateurs - Kesh</title>',
		'aria-label="Modifier {',
		'aria-label="Réinitialiser le mot de passe de {',
		'aria-label="Désactiver {',
		"'Création…' : 'Créer'",
		"'Enregistrement…' : 'Enregistrer'",
		"'Désactivation…' : 'Désactiver'",
		"'Réinitialisation…' : 'Réinitialiser'",
		'} sur {total}',
		// § 2-bis (D1) : les 12 messages du script, dans la graphie de la source.
		"'Le nom d\\'utilisateur est requis.'",
		"'Les mots de passe ne correspondent pas.'",
		"'Format d\\'email invalide.'",
		'`Utilisateur « ${createUsername.trim()} » créé.`',
		"'Ce nom d\\'utilisateur est déjà pris.'",
		"'Erreur inattendue.'",
		'`Utilisateur « ${editUser.username} » modifié.`',
		"'Les données ont été modifiées. Rechargez la page.'",
		"'Vous ne pouvez pas désactiver votre propre compte.'",
		"'Impossible de désactiver le dernier administrateur.'",
		'`Utilisateur « ${disableUser.username} » désactivé.`',
		'`Mot de passe de « ${resetUser.username} » réinitialisé.`'
	],
	[CONTACTS]: ['<title>Contacts — Kesh</title>', '{pageStart}-{pageEnd} sur {total}']
};

const casBalise = Object.entries(BALISE).flatMap(([f, ts]) => ts.map((t) => [f, t] as const));
const casChaines = Object.entries(CHAINES).flatMap(([f, ts]) => ts.map((t) => [f, t] as const));

describe('libellés en dur de la story 114-4 — texte de balise', () => {
	it.each(casBalise)('%s : pas de >%s< en dur', (f, t) => {
		expect(texteDeBalise(sourceMasquee(f), t)).toBe(false);
	});
});

describe('libellés en dur de la story 114-4 — attributs et chaînes de script', () => {
	it.each(casChaines)('%s : pas de %s en dur', (f, t) => {
		expect(sourceMasquee(f).includes(t)).toBe(false);
	});
});

/** Les 54 clés neuves de la story (liste explicite, non un préfixe). */
const NEUVES = [
	// § 1
	'bank-import-profile-labels-field-separator-semicolon',
	'bank-import-profile-labels-field-separator-comma',
	'bank-import-profile-labels-field-separator-tab',
	'bank-import-profile-labels-encoding-auto',
	'bank-import-profile-labels-col-date',
	'bank-import-profile-labels-col-debit',
	'bank-import-profile-labels-col-credit',
	'bank-import-profile-labels-col-amount',
	'bank-import-profile-labels-col-reference',
	'bank-import-profile-labels-col-details',
	// § 2, page Utilisateurs (31)
	'users-page-title',
	'users-new',
	'users-username',
	'users-role',
	'users-col-status',
	'users-col-created-at',
	'users-current-badge',
	'users-status-active',
	'users-status-disabled',
	'users-action-edit',
	'users-action-reset-password',
	'users-action-disable',
	'users-empty',
	'users-create-description',
	'users-password',
	'users-password-confirm',
	'users-email-optional',
	'users-email-help',
	'users-email-help-edit',
	'users-edit-title',
	'users-edit-description',
	'users-active-account',
	'users-disable-title',
	'users-disable-description',
	'users-disabling',
	'users-disable-submit',
	'users-reset-title',
	'users-reset-description',
	'users-new-password',
	'users-resetting',
	'users-reset-submit',
	// § 2, page Carnet d'adresses (2)
	'contact-filter-no',
	'contact-filter-reset',
	// § 2-bis (11)
	'users-username-required',
	'users-password-mismatch',
	'users-email-invalid',
	'users-toast-created',
	'users-username-taken',
	'users-toast-updated',
	'users-conflict-reload',
	'users-cannot-disable-self',
	'users-cannot-disable-last-admin',
	'users-toast-disabled',
	'users-toast-password-reset'
];

/** Clés existantes que la story réemploie dans les trois fichiers. */
const REEMPLOIS = [
	'error-unexpected',
	'common-loading',
	'common-actions',
	'common-cancel',
	'common-creating',
	'common-create',
	'common-saving',
	'common-save',
	'common-previous',
	'common-next',
	'common-pagination-range',
	'contacts-page-title'
];

describe('clés de la story 114-4 aux catalogues', () => {
	it('54 clés neuves, sans doublon', () => {
		expect(new Set(NEUVES).size).toBe(54);
	});

	it('les clés neuves existent dans les quatre catalogues', () => {
		for (const locale of LOCALES) {
			const valeurs = catalogueDe(RACINE_FTL, locale);
			expect(NEUVES.filter((c) => !valeurs.get(c)), locale).toEqual([]);
		}
	});

	it('le repli de chaque clé, neuve ou réemployée, est la valeur fr-CH', () => {
		const fr = catalogueDe(RACINE_FTL, 'fr-CH');
		const parCle = releveDesReplis(
			[FORM, USERS, CONTACTS].map((chemin) => ({ chemin, texte: readFileSync(chemin, 'utf8') }))
		);
		const ecarts = [...NEUVES, ...REEMPLOIS].filter((c) => {
			const replis = [...(parCle.get(c) ?? [])];
			return replis.length !== 1 || replis[0] !== fr.get(c);
		});
		expect(ecarts).toEqual([]);
	});
});

describe('aides du profil CSV sans nom de banque (#2206)', () => {
	const AIDES = [
		'bank-import-profile-labels-header-row-count-help',
		'bank-import-profile-labels-debit-sign-negative',
		'bank-import-profile-labels-col-currency-help'
	];

	it.each(LOCALES)('%s : aucune des trois aides ne nomme UBS', (locale) => {
		const valeurs = catalogueDe(RACINE_FTL, locale);
		expect(AIDES.filter((c) => !valeurs.get(c) || /\bUBS\b/.test(valeurs.get(c)!))).toEqual([]);
	});

	it('BankProfileForm.svelte ne nomme pas UBS (replis compris)', () => {
		expect(readFileSync(FORM, 'utf8').match(/^.*\bUBS\b.*$/gm) ?? []).toEqual([]);
	});
});
