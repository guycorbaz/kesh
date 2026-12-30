// @vitest-environment node
/**
 * fix-2348 (#2348, #2349, #2350) — douze messages de la réconciliation disent un constat, au
 * plus une mise en garde, puis renvoient au manuel. Aucun ne conseille de geste : un message ne
 * sait pas si la banque débite un lot en une ligne, si un paiement a été refusé, ni si le
 * mouvement est déjà aux livres. Le geste est au manuel, joué par
 * `crates/kesh-api/tests/gestes_de_rapprochement_e2e.rs`.
 *
 * Les phrases fixes (renvoi, mises en garde) se comparent mot pour mot ; ce qui reste, le
 * constat, a son nombre de phrases compté et ne contient aucun verbe ni libellé de geste.
 *
 * Angle mort écrit : un conseil tourné sans aucun des mots relevés ici, dans la phrase même du
 * constat, passerait.
 */
import { readFileSync } from 'node:fs';
import { describe, it, expect } from 'vitest';
import {
	catalogueDe,
	releveDesReplis,
	sourcesDesDossiers,
} from '$lib/shared/i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const DOSSIER_ECRAN = 'src/lib/features/reconciliation';
const CHAPITRE = '../docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex';
const LOCALES = ['fr-CH', 'de-CH', 'en-CH', 'it-CH'] as const;
type Locale = (typeof LOCALES)[number];

const TITRE = 'Quel geste pour quel paiement';
/** Le titre entre les guillemets de la langue ; en français, insécables : le guillemet ne reste pas seul en fin de ligne. */
const CITE: Record<string, string> = {
	'fr-CH': `«\u00a0${TITRE}\u00a0»`,
	'de-CH': `«${TITRE}»`,
	'en-CH': `“${TITRE}”`,
	'it-CH': `«${TITRE}»`,
};

const RENVOI: Record<Locale, string> = {
	'fr-CH': `La marche à suivre est au manuel, ${CITE['fr-CH']}.`,
	'de-CH': `Das Vorgehen steht im Handbuch (auf Französisch), ${CITE['de-CH']}.`,
	'en-CH': `The steps are in the manual (in French), ${CITE['en-CH']}.`,
	'it-CH': `Il procedimento è nel manuale (in francese), ${CITE['it-CH']}.`,
};

/** Un lot est en jeu : le débit a peut-être déjà payé une de ses factures. */
const LOT: Record<Locale, string> = {
	'fr-CH':
		"Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois.",
	'de-CH':
		'Solange die Bank diesen Stapel nicht ausgeführt hat, prüfen Sie, ob diese Belastung nicht schon eine seiner Rechnungen bezahlt hat: Sie würde doppelt bezahlt.',
	'en-CH':
		'As long as the bank has not executed this batch, check that this debit has not already paid one of its invoices: it would be paid twice.',
	'it-CH':
		'Finché la banca non ha eseguito questo lotto, verificate che questo addebito non abbia già pagato una delle sue fatture: verrebbe pagata due volte.',
};

/** Rien à rattacher : le mouvement est peut-être aux livres, ou règle une facture ouverte. */
const VERIFIER: Record<Locale, string> = {
	'fr-CH':
		"Avant toute écriture, vérifiez que ce mouvement n'est pas déjà dans vos livres et qu'il ne règle aucune facture encore ouverte.",
	'de-CH':
		'Prüfen Sie vor jeder Buchung, dass diese Bewegung noch nicht in Ihren Büchern steht und keine offene Rechnung begleicht.',
	'en-CH':
		'Before any entry, check that this movement is not already in your books and settles no open invoice.',
	'it-CH':
		'Prima di ogni scrittura, verificate che questo movimento non sia già nei vostri libri e non saldi alcuna fattura aperta.',
};

interface Message {
	cle: string;
	garde?: Record<Locale, string>;
	/** Nombre de phrases du constat (1 par défaut). */
	phrases?: number;
	/** Le constat nomme l'écriture manuelle, pour dire qu'elle ne règle rien. */
	nommeEcritureManuelle?: boolean;
}

const MESSAGES: Message[] = [
	{ cle: 'reconciliation-labels-notice-supplier-invoice-in-batch', garde: LOT },
	{ cle: 'reconciliation-failed-supplier-invoice-in-batch', garde: LOT },
	{ cle: 'reconciliation-failed-supplier-payment-hold', garde: LOT },
	{ cle: 'reconciliation-failed-rule-masked-payment-batch', garde: LOT },
	{ cle: 'reconciliation-failed-rule-masked-overpaid' },
	{ cle: 'reconciliation-group-held-by-batch', garde: LOT },
	{ cle: 'reconciliation-manual-claim-notice-receivable', phrases: 2, nommeEcritureManuelle: true },
	{ cle: 'reconciliation-manual-claim-notice-payable', phrases: 2, nommeEcritureManuelle: true },
	{ cle: 'reconciliation-gap-panel-window' },
	{ cle: 'reconciliation-link-empty', garde: VERIFIER },
	{ cle: 'reconciliation-link-entries-empty-debit', garde: VERIFIER },
	{ cle: 'reconciliation-failed-group-too-few' },
];

/** Les verbes de geste, par langue : rejeter, annuler, confirmer, accepter, rattacher, écrire. */
const VERBES_DE_GESTE: Record<Locale, RegExp> = {
	'fr-CH': /rejet|annul|confirm|accept|rattach|enregistr|saisi|passez|réglez|ajoutez|libér|supprim/i,
	'de-CH':
		/zurückweis|ablehn|storn|bestätig|akzeptier|annehm|zuordn|ordnen Sie|erfass|\bbuchen\b|begleichen Sie|freigeb|freizug|lösch/i,
	'en-CH': /reject|cancel|confirm|accept|\blink\b|\brecord\b|\bpost\b|\benter\b|releas|delet|remov/i,
	'it-CH': /rifiut|respin|annull|conferm|accett|colleg|registrat|registrare|inserite|saldate|liber|elimin/i,
};

/** Les libellés de boutons, lus au catalogue de la langue. */
const BOUTONS = [
	'reconciliation-link-button-label',
	'reconciliation-group-button-label',
	'reconciliation-actions-accept',
	'reconciliation-actions-reject',
	'payment-batches-confirm',
	'payment-batches-cancel',
	'payment-batches-release',
];
const BOUTON_ECRITURE_MANUELLE = 'reconciliation-manual-button-label';

const cas = LOCALES.flatMap((locale) => MESSAGES.map((m) => ({ locale, ...m })));

/** Le texte sans ses phrases fixes : ce qui reste est le constat. */
function constat(valeur: string, locale: Locale, garde?: Record<Locale, string>): string {
	const suite = [garde?.[locale], RENVOI[locale]].filter(Boolean).join(' ');
	return valeur.slice(0, valeur.length - suite.length).trim();
}

/** Le nombre de phrases, sans compter le point des abréviations de « numéro ». */
function nombreDePhrases(texte: string): number {
	const sansAbreviation = texte.replace(/(Nr|no|n)\. (?=\{)/g, '$1 ');
	return sansAbreviation.match(/[.!?](?=\s|$)/g)?.length ?? 0;
}

describe('Conseils de rapprochement — un constat, puis le manuel (fix-2348)', () => {
	const releve = releveDesReplis(sourcesDesDossiers([DOSSIER_ECRAN]));
	const catalogues = Object.fromEntries(
		LOCALES.map((l) => [l, catalogueDe(RACINE_FTL, l)]),
	) as Record<Locale, Map<string, string>>;

	it('le titre cité est celui d’une section du manuel', () => {
		const tex = readFileSync(CHAPITRE, 'utf-8');
		const titres = [...tex.matchAll(/\\(?:sub)+section\{([^}]*)\}/g)].map((m) => m[1]);
		expect(titres.length).toBeGreaterThan(5);
		expect(titres).toContain(TITRE);
	});

	it.each(cas)('$locale $cle : finit par sa mise en garde et le renvoi', ({ locale, cle, garde }) => {
		const valeur = catalogues[locale].get(cle);
		expect(valeur).toBeDefined();
		const suite = [garde?.[locale], RENVOI[locale]].filter(Boolean).join(' ');
		expect(valeur!.endsWith(` ${suite}`), valeur).toBe(true);
	});

	it.each(cas)(
		'$locale $cle : le constat ne conseille aucun geste',
		({ locale, cle, garde, phrases = 1, nommeEcritureManuelle = false }) => {
			const c = catalogues[locale];
			const texte = constat(c.get(cle)!, locale, garde);
			expect(nombreDePhrases(texte), texte).toBe(phrases);
			expect(texte).not.toContain(';');
			expect(texte).not.toMatch(VERBES_DE_GESTE[locale]);
			const interdits = nommeEcritureManuelle ? BOUTONS : [...BOUTONS, BOUTON_ECRITURE_MANUELLE];
			for (const bouton of interdits) {
				const libelle = c.get(bouton);
				expect(libelle, `${locale} ${bouton}`).toBeTruthy();
				expect(texte.toLowerCase(), bouton).not.toContain(libelle!.toLowerCase());
			}
		},
	);

	// L'avis de la fiche d'une facture en lot : confirmer n'est juste que si la banque a débité
	// facture par facture ; lui aussi renvoie donc au manuel.
	it.each(LOCALES)('%s : l’avis de la facture en lot renvoie au manuel, sans dire de confirmer', (locale) => {
		const valeur = catalogues[locale].get('supplier-invoices-pay-in-batch');
		expect(valeur).toContain(CITE[locale]);
		expect(valeur).not.toMatch(/confirm|conferm|bestätig/i);
	});

	// La page du lot disait de confirmer dès l'exécution : faux si la banque débite le lot en une ligne.
	it.each(LOCALES)('%s : la page du lot dit de regarder le relevé avant de confirmer', (locale) => {
		const valeur = catalogues[locale].get('payment-batches-confirm-hint')!;
		expect(valeur.endsWith(` ${RENVOI[locale]}`), valeur).toBe(true);
		expect(valeur).toMatch(/relevé|Kontoauszug|statement|estratto conto/);
	});

	it('page du lot : le repli égale le catalogue fr-CH', () => {
		const page = readFileSync('src/routes/(app)/payment-batches/[id]/+page.svelte', 'utf-8');
		expect(page).toContain(`'${catalogues['fr-CH'].get('payment-batches-confirm-hint')}'`);
	});

	it.each(MESSAGES)('$cle : le repli égale le catalogue fr-CH', ({ cle }) => {
		const replis = releve.get(cle);
		expect(replis, `${cle} n’est demandée par aucun site littéral`).toBeDefined();
		expect([...replis!]).toEqual([catalogues['fr-CH'].get(cle)]);
	});
});
