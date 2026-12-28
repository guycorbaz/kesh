// Story 21-6b — tests du mapping errorCode → libellé + classification « e-mail parti ».
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

// i18nMsg rend le fallback (pas de bundle chargé), arguments `{ $nom }` substitués, et
// enregistre chaque appel (clé, fallback, arguments) : la jointure est un gabarit (#1108).
const appels = vi.hoisted(
	() => [] as Array<{ key: string; fallback: string; args?: Record<string, unknown> }>,
);
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, unknown>) => {
		appels.push({ key, fallback, args });
		return args
			? fallback.replace(/\{ \$(\w+) \}/g, (_m, nom: string) => String(args[nom]))
			: fallback;
	},
}));

import { reminderErrorLabel, reminderFailureText } from './reminder-error-label';

describe('reminderErrorLabel', () => {
	it('traduit un code connu', () => {
		expect(reminderErrorLabel('INVOICE_ALREADY_PAID')).toBe('Facture déjà payée');
	});

	it('libelle le refus du reste nul (Story 25-4-b2), pas le fallback brut', () => {
		expect(reminderErrorLabel('REMINDER_NOTHING_DUE')).toBe('Rien à réclamer');
	});

	it('retombe sur le fallback avec le code brut pour un code inconnu', () => {
		expect(reminderErrorLabel('SOMETHING_NEW')).toContain('SOMETHING_NEW');
	});

	it('donne un libellé dédié aux codes « e-mail parti » du lot (pas le fallback)', () => {
		// Ces libellés indiquent explicitement que l'e-mail est parti (jamais
		// « Réessayer ») — c'est le texte, pas un drapeau, qui porte l'info.
		for (const code of ['REMINDER_SENT_BUT_INVOICE_GONE', 'RECORD_FAILED_EMAIL_SENT', 'SMTP_SEND_FAILED']) {
			expect(reminderErrorLabel(code)).not.toContain('Échec (');
		}
	});
});

// Story 35-2b (#955, AC4) — la ligne d'un lot dit pourquoi le PDF est refusé.
describe('reminderFailureText', () => {
	const PDF = 'INVOICE_NOT_PDF_READY';
	const LIBELLE = 'Facture non imprimable en PDF';
	const PHRASE = 'La localité du client contient « – » (U+2013).';
	const CLE = 'reminders-error-pdf-with-message';

	/** La valeur d'une clé sur une seule ligne du catalogue de la locale. */
	function valeur(locale: string, cle: string): string | undefined {
		const texte = readFileSync(
			join('../crates/kesh-i18n/locales', locale, 'messages.ftl'),
			'utf-8',
		);
		const prefixe = `${cle} = `;
		return texte
			.split('\n')
			.find((l) => l.startsWith(prefixe))
			?.slice(prefixe.length);
	}

	it('joint le message du serveur au libellé par le gabarit de la langue de l’interface (#1108)', () => {
		appels.length = 0;
		expect(reminderFailureText({ errorCode: PDF, details: { message: PHRASE } })).toBe(
			`${LIBELLE}\u00a0: ${PHRASE}`,
		);
		const appel = appels.find((a) => a.key === CLE);
		expect(appel?.args).toEqual({ label: LIBELLE, message: PHRASE });
	});

	it('le gabarit des quatre catalogues : U+00A0 avant « : » en fr-CH seulement', () => {
		expect(valeur('fr-CH', CLE)).toBe('{ $label }\u00a0: { $message }');
		for (const locale of ['de-CH', 'it-CH', 'en-CH']) {
			expect(valeur(locale, CLE), locale).toBe('{ $label }: { $message }');
		}
	});

	it('rend le libellé seul quand le message manque, est vide, blanc ou n’est pas une chaîne', () => {
		const sans: Array<Record<string, unknown> | null> = [
			null,
			{},
			{ message: '' },
			{ message: '   ' },
			{ message: 42 },
			{ message: { texte: PHRASE } },
		];
		for (const details of sans) {
			expect(reminderFailureText({ errorCode: PDF, details }), JSON.stringify(details)).toBe(
				LIBELLE,
			);
		}
	});

	it('n’affiche pas le message d’un autre code (mutation M7)', () => {
		expect(
			reminderFailureText({ errorCode: 'DATABASE_ERROR', details: { message: 'pool fermé' } }),
		).toBe('Erreur technique');
	});

	it('garde un message balisé tel quel, en texte', () => {
		expect(reminderFailureText({ errorCode: PDF, details: { message: '<b>gras</b>' } })).toBe(
			`${LIBELLE}\u00a0: <b>gras</b>`,
		);
	});
});

// Story 118-8 (#2272, AC10) — un rappel pas encore dû dit la date à partir de laquelle il le sera.
describe('reminderFailureText — rappel pas encore dû (118-8)', () => {
	const errorCode = 'REMINDER_NOT_DUE_YET';

	it('le libellé porte la date, au format suisse (mutation M12)', () => {
		expect(
			reminderFailureText({ errorCode, details: { nextLevel: 2, dueOn: '2027-01-05' } }),
		).toBe('Trop tôt pour ce rappel : possible dès le 05.01.2027');
	});

	it('sans date, le code brut', () => {
		for (const details of [{ nextLevel: 1, dueOn: null }, {}, null]) {
			expect(reminderFailureText({ errorCode, details }), JSON.stringify(details)).toBe(
				'Échec (REMINDER_NOT_DUE_YET)',
			);
		}
	});

	it('la date d’un autre code n’est pas lue', () => {
		expect(
			reminderFailureText({ errorCode: 'NO_NEXT_LEVEL', details: { dueOn: '2027-01-05' } }),
		).toBe('Dernier niveau atteint');
	});
});
