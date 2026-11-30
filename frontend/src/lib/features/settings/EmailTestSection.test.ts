// Story 66-1b (#1771, AC15) — la section « E-mail d'essai » de Paramètres :
// préremplissage, langue transmise, bouton grisé, un seul envoi à la fois, succès,
// sept échecs du transport avec leur détail technique, réponse perdue, refus du
// serveur, repli, rendu en texte.

import { readFileSync } from 'node:fs';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';

const sendMock = vi.fn();
vi.mock('./settings.api', () => ({
	sendTestEmail: (...a: unknown[]) => sendMock(...a)
}));

import EmailTestSection from './EmailTestSection.svelte';
import { featureFlags } from '$lib/shared/utils/feature-flags.svelte';

/** Les sept `kind` du contrat de la 66-1a (F11), écrits en dur : source indépendante du composant. */
const SEPT_KINDS = [
	'unreachable',
	'timeout',
	'tls',
	'authRejected',
	'serverRejected',
	'sendRejected',
	'other'
] as const;

/** Les sept titres fr-CH de la 66-1a (F11, titres finaux), en dur. */
const TITRES: Record<(typeof SEPT_KINDS)[number], string> = {
	unreachable: "Le serveur d'envoi est injoignable : vérifiez KESH_SMTP_HOST et KESH_SMTP_PORT.",
	timeout:
		"Le serveur d'envoi n'a pas répondu à temps : vérifiez KESH_SMTP_HOST et KESH_SMTP_PORT (le port 465 n'est pas pris en charge ; utilisez 587).",
	tls: "La connexion sécurisée ou l'authentification avec le serveur d'envoi a échoué : vérifiez KESH_SMTP_TLS, le port, le certificat du serveur et son mode d'authentification.",
	authRejected:
		"Le serveur d'envoi a refusé l'identifiant ou le mot de passe : vérifiez KESH_SMTP_USER et KESH_SMTP_PASSWORD.",
	serverRejected:
		"Le serveur d'envoi a refusé la connexion ou l'ouverture de session : sa réponse, quand elle est affichée ci-dessous, en donne la cause.",
	sendRejected:
		"Le serveur d'envoi a refusé l'expéditeur, le destinataire ou le message : sa réponse, quand elle est affichée ci-dessous, en donne la cause.",
	other:
		"L'envoi a échoué pour une raison inattendue : lisez le détail ci-dessous s'il est affiché, et le journal de Kesh."
};

const REPLI_KIND = "Échec de l'envoi";
const OUTCOME_UNKNOWN =
	"Le résultat de l'essai est inconnu : l'e-mail a peut-être été envoyé ; vérifiez la boîte de réception et le journal d'audit (« Essai d'envoi d'e-mail »).";
const COMPANY_INCOMPLETE =
	"Le spécimen n'a pas pu être construit avec les données de la société : aucun e-mail n'est parti.";
const SMTP_TOOLTIP =
	"L'envoi d'e-mails n'est pas configuré (variables KESH_SMTP_*) — voir le manuel administrateur.";

function apiErr(code: string, status: number, message: string) {
	return { code, status, message };
}

function echec(
	kind: string,
	extra: Partial<{ smtpCode: number | null; temporary: boolean; serverReply: string | null }> = {}
) {
	return {
		status: 'failed',
		to: 'moi@example.ch',
		language: 'FR',
		failure: { kind, smtpCode: null, temporary: false, serverReply: null, ...extra }
	};
}

type Props = { defaultEmail?: string | null; defaultLanguage?: string | null };

function monter(props: Props = { defaultEmail: 'info@pme.ch', defaultLanguage: 'FR' }) {
	return render(EmailTestSection, { props });
}

async function envoyer(r: ReturnType<typeof monter>) {
	await fireEvent.click(r.getByTestId('settings-email-test-send'));
}

describe('EmailTestSection (Story 66-1b, AC15)', () => {
	beforeEach(() => {
		vi.resetAllMocks();
		featureFlags.setSmtpConfigured(true);
	});
	afterEach(() => {
		featureFlags.setSmtpConfigured(false);
	});

	describe('formulaire', () => {
		it("adresse préremplie par l'e-mail de la société", () => {
			const r = monter({ defaultEmail: 'info@pme.ch', defaultLanguage: 'FR' });
			expect((r.getByTestId('settings-email-test-to') as HTMLInputElement).value).toBe(
				'info@pme.ch'
			);
		});

		it('adresse vide sans e-mail de société', () => {
			const r = monter({ defaultEmail: null, defaultLanguage: 'FR' });
			expect((r.getByTestId('settings-email-test-to') as HTMLInputElement).value).toBe('');
		});

		it("langue par défaut = langue de l'instance", () => {
			const r = monter({ defaultEmail: null, defaultLanguage: 'IT' });
			expect((r.getByTestId('settings-email-test-language') as HTMLSelectElement).value).toBe('IT');
		});

		it('la langue choisie part dans la requête', async () => {
			sendMock.mockResolvedValue({
				status: 'delivered',
				to: 'info@pme.ch',
				language: 'DE',
				attachmentFilename: 'kesh-specimen.pdf'
			});
			const r = monter();
			await fireEvent.change(r.getByTestId('settings-email-test-language'), {
				target: { value: 'DE' }
			});
			await envoyer(r);
			await r.findByTestId('settings-email-test-delivered');
			expect(sendMock).toHaveBeenCalledWith({ to: 'info@pme.ch', language: 'DE' });
		});

		it('SMTP non configuré : bouton grisé dans un <span> porteur de l’infobulle', () => {
			featureFlags.setSmtpConfigured(false);
			const r = monter();
			const bouton = r.getByTestId('settings-email-test-send') as HTMLButtonElement;
			expect(bouton.disabled).toBe(true);
			const enveloppe = r.getByTestId('settings-email-test-disabled-wrapper');
			expect(enveloppe.tagName).toBe('SPAN');
			expect(enveloppe.contains(bouton)).toBe(true);
		});

		it('un double clic n’appelle l’API qu’une fois (promesse non résolue)', async () => {
			let resoudre: (v: unknown) => void = () => {};
			sendMock.mockReturnValue(
				new Promise((res) => {
					resoudre = res;
				})
			);
			const r = monter();
			const bouton = r.getByTestId('settings-email-test-send') as HTMLButtonElement;
			await fireEvent.click(bouton);
			expect(bouton.disabled).toBe(true);
			expect(bouton.textContent?.trim()).toBe('Envoi…');
			await fireEvent.click(bouton);
			// Le formulaire lui-même (Entrée dans le champ) ne repart pas non plus.
			await fireEvent.submit(r.getByTestId('settings-email-test-to').closest('form')!);
			expect(sendMock).toHaveBeenCalledTimes(1);
			resoudre({ status: 'delivered', to: 'info@pme.ch', language: 'FR' });
			await r.findByTestId('settings-email-test-delivered');
			expect(bouton.disabled).toBe(false);
		});

		it('l’état « Envoi… » est annoncé par une région vivante polie, vidée ensuite', async () => {
			let resoudre: (v: unknown) => void = () => {};
			sendMock.mockReturnValue(
				new Promise((res) => {
					resoudre = res;
				})
			);
			const r = monter();
			const region = r.getByTestId('settings-email-test-sending-status');
			expect(region.getAttribute('aria-live')).toBe('polite');
			expect(region.textContent?.trim()).toBe('');
			await fireEvent.click(r.getByTestId('settings-email-test-send'));
			expect(region.textContent?.trim()).toBe('Envoi…');
			resoudre({ status: 'delivered', to: 'info@pme.ch', language: 'FR' });
			await r.findByTestId('settings-email-test-delivered');
			expect(region.textContent?.trim()).toBe('');
		});
	});

	describe('succès', () => {
		it('message de remise et rappel « pas un accusé de réception »', async () => {
			sendMock.mockResolvedValue({
				status: 'delivered',
				to: 'moi@example.ch',
				language: 'FR',
				attachmentFilename: 'kesh-specimen.pdf'
			});
			const r = monter();
			await envoyer(r);
			const ok = await r.findByTestId('settings-email-test-delivered');
			expect(ok.textContent).toContain("Remis au serveur d'envoi pour moi@example.ch");
			expect(r.getByTestId('settings-email-test-delivered-note').textContent).toContain(
				"Ce n'est pas un accusé de réception"
			);
			expect(r.queryByTestId('settings-email-test-failed')).toBeNull();
			expect(r.queryByTestId('settings-email-test-error')).toBeNull();
		});
	});

	describe('échecs du transport', () => {
		it('la table des sept kind = les sept valeurs de la 66-1a, dans les deux sens', () => {
			// Sens 1 (écran → contrat) : les `case` du composant sont exactement les sept valeurs.
			const source = readFileSync(
				'src/lib/features/settings/EmailTestSection.svelte',
				'utf-8'
			);
			const corps = source.slice(
				source.indexOf('function smtpFailureLabel'),
				source.indexOf('/** Le détail technique')
			);
			const cases = [...corps.matchAll(/case '([A-Za-z]+)':/g)].map((m) => m[1]).sort();
			expect(cases).toEqual([...SEPT_KINDS].sort());
			// Sens 2 (contrat → écran) : chacun des sept rend son propre titre, l'un après l'autre,
			// jamais le repli (vérifié par les cas ci-dessous).
			expect(new Set(Object.values(TITRES)).size).toBe(7);
			expect(Object.values(TITRES)).not.toContain(REPLI_KIND);
		});

		for (const kind of SEPT_KINDS) {
			it(`kind ${kind} : titre propre, jamais le repli`, async () => {
				sendMock.mockResolvedValue(echec(kind));
				const r = monter();
				await envoyer(r);
				const titre = await r.findByTestId('settings-email-test-failed-title');
				expect(titre.textContent?.trim()).toBe(TITRES[kind]);
				expect(r.queryByTestId('settings-email-test-delivered')).toBeNull();
			});
		}

		it('un kind inconnu reçoit le libellé de repli, suivi de la réponse du serveur', async () => {
			sendMock.mockResolvedValue(echec('huitieme', { serverReply: 'réponse du serveur' }));
			const r = monter();
			await envoyer(r);
			const titre = await r.findByTestId('settings-email-test-failed-title');
			expect(titre.textContent?.trim()).toBe(REPLI_KIND);
			expect(r.getByTestId('settings-email-test-detail').textContent).toBe('réponse du serveur');
		});

		it('détail technique : mention, code SMTP puis réponse en chasse fixe', async () => {
			sendMock.mockResolvedValue(
				echec('authRejected', { smtpCode: 535, serverReply: 'Authentication failed' })
			);
			const r = monter();
			await envoyer(r);
			const detail = await r.findByTestId('settings-email-test-detail');
			expect(detail.tagName).toBe('PRE');
			expect(detail.className).toContain('font-mono');
			expect(detail.textContent).toBe('535 Authentication failed');
			expect(r.getByTestId('settings-email-test-failed').textContent).toContain(
				'Détail technique'
			);
		});

		it('sans smtpCode : le texte seul', async () => {
			sendMock.mockResolvedValue(echec('other', { serverReply: 'boom' }));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-detail')).textContent).toBe('boom');
		});

		it('NOOP refusé : smtpCode nul, texte fixe de Kesh affiché tel quel, en français', async () => {
			const noop = 'le serveur a refusé la commande de test (NOOP) sans réponse détaillée';
			sendMock.mockResolvedValue(echec('serverRejected', { smtpCode: null, serverReply: noop }));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-detail')).textContent).toBe(noop);
		});

		it('timeout : serveurReply nul, aucun bloc de détail', async () => {
			sendMock.mockResolvedValue(echec('timeout'));
			const r = monter();
			await envoyer(r);
			await r.findByTestId('settings-email-test-failed-title');
			expect(r.queryByTestId('settings-email-test-detail')).toBeNull();
			expect(r.getByTestId('settings-email-test-failed').textContent).not.toContain(
				'Détail technique'
			);
		});

		it('mention « temporaire » seulement si temporary', async () => {
			sendMock.mockResolvedValue(echec('sendRejected', { temporary: true, serverReply: 'x' }));
			const r = monter();
			await envoyer(r);
			expect(await r.findByTestId('settings-email-test-temporary')).toBeTruthy();
			r.unmount();
			sendMock.mockResolvedValue(echec('sendRejected', { temporary: false, serverReply: 'x' }));
			const r2 = monter();
			await envoyer(r2);
			await r2.findByTestId('settings-email-test-failed-title');
			expect(r2.queryByTestId('settings-email-test-temporary')).toBeNull();
		});

		it('la réponse du serveur est rendue en texte, jamais en HTML', async () => {
			sendMock.mockResolvedValue(echec('other', { serverReply: '<b>gras</b>' }));
			const r = monter();
			await envoyer(r);
			const detail = await r.findByTestId('settings-email-test-detail');
			expect(detail.textContent).toBe('<b>gras</b>');
			expect(detail.querySelector('b')).toBeNull();
		});
	});

	describe('réponse perdue', () => {
		const cas: [string, unknown][] = [
			['erreur réseau', apiErr('NETWORK_ERROR', 0, 'Erreur réseau')],
			['délai dépassé', apiErr('TIMEOUT', 0, 'Délai dépassé')],
			['502', apiErr('BAD_GATEWAY', 502, 'Bad gateway')],
			['504', apiErr('GATEWAY_TIMEOUT', 504, 'Gateway timeout')]
		];
		for (const [nom, err] of cas) {
			it(`${nom} : « résultat inconnu », ni succès ni échec`, async () => {
				sendMock.mockRejectedValue(err);
				const r = monter();
				await envoyer(r);
				const extra = await r.findByTestId('settings-email-test-error-extra');
				expect(extra.textContent).toBe(OUTCOME_UNKNOWN);
				expect(r.getByTestId('settings-email-test-error-message').textContent).toBe(
					(err as { message: string }).message
				);
				expect(r.queryByTestId('settings-email-test-delivered')).toBeNull();
				expect(r.queryByTestId('settings-email-test-failed')).toBeNull();
			});
		}
	});

	describe('refus du serveur', () => {
		it('RATE_LIMITED : message de cadence', async () => {
			sendMock.mockRejectedValue(apiErr('RATE_LIMITED', 429, 'trop vite'));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-error-message')).textContent).toBe(
				"Un essai vient d'être envoyé ; patientez une trentaine de secondes avant de recommencer."
			);
			expect(r.queryByTestId('settings-email-test-delivered')).toBeNull();
		});

		it('VALIDATION_ERROR : le message du serveur', async () => {
			sendMock.mockRejectedValue(apiErr('VALIDATION_ERROR', 400, 'Adresse invalide : « x »'));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-error-message')).textContent).toBe(
				'Adresse invalide : « x »'
			);
		});

		it('SMTP_NOT_CONFIGURED : le texte de l’infobulle', async () => {
			sendMock.mockRejectedValue(apiErr('SMTP_NOT_CONFIGURED', 412, 'non configuré'));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-error-message')).textContent).toBe(
				SMTP_TOOLTIP
			);
		});

		for (const code of ['INVOICE_NOT_PDF_READY', 'INVOICE_PDF_HEADER_OVERFLOW']) {
			it(`${code} : phrase du spécimen puis message du serveur, aucun avis de succès`, async () => {
				sendMock.mockRejectedValue(
					apiErr(code, 400, 'Code postal vide. Complétez-la dans Paramètres → Organisation.')
				);
				const r = monter();
				await envoyer(r);
				expect((await r.findByTestId('settings-email-test-error-message')).textContent).toBe(
					COMPANY_INCOMPLETE
				);
				expect(r.getByTestId('settings-email-test-error-extra').textContent).toBe(
					'Code postal vide. Complétez-la dans Paramètres → Organisation.'
				);
				expect(r.queryByTestId('settings-email-test-delivered')).toBeNull();
				expect(r.queryByTestId('settings-email-test-failed')).toBeNull();
			});
		}
	});

	describe('repli', () => {
		const cas: [string, unknown][] = [
			['code inconnu', apiErr('CODE_INCONNU', 418, 'je suis une théière')],
			['403', apiErr('FORBIDDEN', 403, 'Rôle retiré')],
			['500', apiErr('INTERNAL_ERROR', 500, 'Erreur interne')]
		];
		for (const [nom, err] of cas) {
			it(`${nom} : message du serveur, ni succès ni échec affirmés`, async () => {
				sendMock.mockRejectedValue(err);
				const r = monter();
				await envoyer(r);
				expect((await r.findByTestId('settings-email-test-error-message')).textContent).toBe(
					(err as { message: string }).message
				);
				expect(r.queryByTestId('settings-email-test-error-extra')).toBeNull();
				expect(r.queryByTestId('settings-email-test-delivered')).toBeNull();
				expect(r.queryByTestId('settings-email-test-failed')).toBeNull();
			});
		}

		it('message vide : le repli générique', async () => {
			sendMock.mockRejectedValue(apiErr('INTERNAL_ERROR', 500, '  '));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-error-message')).textContent).toContain(
				'aucun résultat n\'est affirmé'
			);
		});

		it('erreur qui n’est pas une ApiError : le repli générique', async () => {
			sendMock.mockRejectedValue(new Error('boom'));
			const r = monter();
			await envoyer(r);
			expect((await r.findByTestId('settings-email-test-error-message')).textContent).toContain(
				'aucun résultat n\'est affirmé'
			);
		});

		for (const [nom, reponse] of [
			['status inattendu', { status: 'queued', to: 'a@b.ch', language: 'FR' }],
			['failed sans failure', { status: 'failed', to: 'a@b.ch', language: 'FR' }]
		] as const) {
			it(`200 avec ${nom} : ni succès ni échec affirmés`, async () => {
				sendMock.mockResolvedValue(reponse);
				const r = monter();
				await envoyer(r);
				await waitFor(() => r.getByTestId('settings-email-test-error'));
				expect(r.queryByTestId('settings-email-test-delivered')).toBeNull();
				expect(r.queryByTestId('settings-email-test-failed')).toBeNull();
			});
		}
	});
});
