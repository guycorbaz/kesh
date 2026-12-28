import { afterEach, describe, expect, it, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const getMock = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { get: (u: string) => getMock(u) } }));

import { loadI18nMessages } from '$lib/shared/utils/i18n.svelte';
import {
	canDebitPaymentBatch,
	canReleaseItem,
	downloadWarningKind,
	failedItemLabel,
	formatBatchTotal,
	needsDownloadWarning,
	ordinaryCancelAllowed,
	pain001Blocked,
	paymentBatchStatusLabel,
} from './payment-batch-helpers';

// Le dictionnaire est un état de module partagé : le vider après chaque cas, sinon le test
// qui charge de l'allemand fait échouer les assertions de repli des suivants.
afterEach(async () => {
	getMock.mockResolvedValue({ locale: 'fr-CH', messages: {} });
	await loadI18nMessages();
});

describe('formatBatchTotal', () => {
	it('formate suisse', () => {
		expect(formatBatchTotal('300.0000')).toBe('300.00');
	});
	it("vide → ''", () => {
		expect(formatBatchTotal(null)).toBe('');
		expect(formatBatchTotal('x')).toBe('');
	});
});

describe('paymentBatchStatusLabel', () => {
	// ⚠️ Ces assertions portent sur le REPLI, pas sur le français en dur : hors navigateur le
	// dictionnaire est vide et `i18nMsg` rend son 2e argument. Dans leur rédaction précédente
	// elles VERROUILLAIENT le français — un test vert sur un défaut visible à l'écran.
	// ⚠️ « Généré » est devenu « Créé » (arbitrage de Guy, 2026-08-20) : le verbe « créer »
	// est désormais uniforme dans le domaine.
	it('mappe les statuts sur leur repli français', () => {
		expect(paymentBatchStatusLabel('generated')).toBe('Créé');
		expect(paymentBatchStatusLabel('confirmed')).toBe('Confirmé');
		expect(paymentBatchStatusLabel('cancelled')).toBe('Annulé');
	});

	// Borne anti-régression : le défaut d'origine était l'ABSENCE d'appel i18n. Une assertion
	// de valeur ne l'aurait jamais vu — celle-ci le voit, en empruntant le chemin réel.
	it('passe réellement par le dictionnaire i18n', async () => {
		getMock.mockResolvedValue({
			locale: 'de-CH',
			messages: {
				'payment-batches-status-generated': 'Erstellt',
				'payment-batches-status-confirmed': 'Bestätigt',
				'payment-batches-status-cancelled': 'Storniert',
			},
		});
		await loadI18nMessages();
		expect(paymentBatchStatusLabel('generated')).toBe('Erstellt');
		expect(paymentBatchStatusLabel('confirmed')).toBe('Bestätigt');
		expect(paymentBatchStatusLabel('cancelled')).toBe('Storniert');
	});
});

describe('failedItemLabel', () => {
	// ⚠️ L'ancienne rédaction assertait `toContain('coordonnées')` et `toContain('lot')` — plus
	// insidieux qu'un `toBe` : un `toContain` survit à une traduction PARTIELLE, donc il serait
	// resté vert sur un correctif à moitié fait. Les huit codes sont désormais assertés en
	// entier (les deux derniers par la Story 15-6b), et le chemin réel est éprouvé par le cas
	// suivant.
	it('mappe les huit codes sur leur repli français', () => {
		expect(failedItemLabel('SUPPLIER_INVOICE_NOT_FOUND')).toBe('Facture introuvable');
		// Story v017-4b (#849, revue P1, B-1) : le serveur rend ce code pour un brouillon, une
		// facture payée ou annulée — « non validée » était faux pour une facture payée.
		expect(failedItemLabel('SUPPLIER_INVOICE_NOT_OPEN')).toBe(
			'Facture qui n’est pas à payer (brouillon, payée ou annulée)',
		);
		// Le repli égale le catalogue fr-CH, et aucune locale ne garde l'ancien libellé
		// (« non validée » et ses traductions), faux pour une facture payée.
		const valeur = (loc: string) =>
			readFileSync(join('../crates/kesh-i18n/locales', loc, 'messages.ftl'), 'utf-8')
				.split('\n')
				.find((l) => l.startsWith('payment-batches-failed-supplier-invoice-not-open = '))
				?.split(' = ')[1];
		expect(valeur('fr-CH')).toBe('Facture qui n’est pas à payer (brouillon, payée ou annulée)');
		for (const [loc, ancien] of [
			['fr-CH', 'Facture non validée'],
			['de-CH', 'Rechnung nicht validiert'],
			['it-CH', 'Fattura non convalidata'],
			['en-CH', 'Invoice not validated'],
		]) {
			expect(valeur(loc), loc).toBeDefined();
			expect(valeur(loc), loc).not.toBe(ancien);
		}
		expect(failedItemLabel('NO_PAYMENT_COORDINATES')).toBe(
			'Pas de coordonnées de paiement (IBAN/QR-IBAN)'
		);
		expect(failedItemLabel('ALREADY_IN_GENERATED_BATCH')).toBe('Déjà dans un lot créé');
		expect(failedItemLabel('INVALID_IBAN')).toBe('IBAN invalide');
		expect(failedItemLabel('INVALID_QR_IBAN')).toBe('QR-IBAN invalide');
		expect(failedItemLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT')).toBe(
			'Le compte bancaire du lot est lié au compte créanciers de cette facture'
		);
		expect(failedItemLabel('SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED')).toBe(
			"Écriture d'achat sans ligne de crédit : facture à vérifier"
		);
	});

	it('un code inconnu retombe sur sa valeur brute', () => {
		expect(failedItemLabel('UNKNOWN')).toBe('UNKNOWN');
	});

	it('passe réellement par le dictionnaire i18n', async () => {
		getMock.mockResolvedValue({
			locale: 'de-CH',
			messages: {
				'payment-batches-failed-no-payment-coordinates': 'Keine Zahlungsverbindung (IBAN/QR-IBAN)',
				'payment-batches-failed-already-in-generated-batch': 'Bereits in einem erstellten Stapel',
			},
		});
		await loadI18nMessages();
		expect(failedItemLabel('NO_PAYMENT_COORDINATES')).toBe(
			'Keine Zahlungsverbindung (IBAN/QR-IBAN)'
		);
		expect(failedItemLabel('ALREADY_IN_GENERATED_BATCH')).toBe(
			'Bereits in einem erstellten Stapel'
		);
	});
});

// Story 89-1 (#1873, #1913) — les règles d'affichage de la fiche d'un lot.
describe('Story 89-1 — fichier, libération, annulation', () => {
	const ligne = (releasedAt: string | null) => ({ releasedAt });

	it('pain001Blocked : annulé passe avant partiellement libéré (ordre du serveur)', () => {
		expect(pain001Blocked({ status: 'generated', items: [] as never })).toBeNull();
		expect(
			pain001Blocked({ status: 'confirmed', items: [ligne('2026-06-01T00:00:00')] as never }),
		).toBe('partly_released');
		expect(
			pain001Blocked({ status: 'cancelled', items: [ligne('2026-06-01T00:00:00')] as never }),
		).toBe('cancelled');
	});

	it('needsDownloadWarning : dès le second téléchargement, et pour un lot inconnu', () => {
		expect(needsDownloadWarning({ status: 'generated', pain001FileState: 'not_downloaded' })).toBe(
			false,
		);
		expect(needsDownloadWarning({ status: 'generated', pain001FileState: 'downloaded' })).toBe(
			true,
		);
		expect(needsDownloadWarning({ status: 'generated', pain001FileState: 'unknown' })).toBe(true);
	});

	// Revue de code P3, LOW-5 (Guy, 2026-12-05), étendue en P5 — à chaque téléchargement d'un lot
	// confirmé, un avertissement propre : ses paiements sont comptabilisés, le fichier ne se dépose pas.
	it('downloadWarningKind : un lot confirmé → `confirmed`, à chaque téléchargement', () => {
		expect(downloadWarningKind({ status: 'confirmed', pain001FileState: 'not_downloaded' })).toBe(
			'confirmed',
		);
		expect(needsDownloadWarning({ status: 'confirmed', pain001FileState: 'not_downloaded' })).toBe(
			true,
		);
		// Déjà téléchargé ou inconnu : un lot confirmé garde l'avertissement « confirmé », le plus
		// fort (ses paiements sont comptabilisés : le fichier ne se dépose jamais).
		expect(downloadWarningKind({ status: 'confirmed', pain001FileState: 'downloaded' })).toBe(
			'confirmed',
		);
		expect(downloadWarningKind({ status: 'generated', pain001FileState: 'downloaded' })).toBe(
			'downloaded',
		);
		expect(downloadWarningKind({ status: 'confirmed', pain001FileState: 'unknown' })).toBe(
			'confirmed',
		);
		expect(downloadWarningKind({ status: 'generated', pain001FileState: 'unknown' })).toBe(
			'unknown',
		);
		expect(downloadWarningKind({ status: 'generated', pain001FileState: 'not_downloaded' })).toBe(
			null,
		);
	});

	it('le texte du lot confirmé est aux quatre catalogues, et le français dit la règle (LOW-5)', () => {
		const valeur = (loc: string, cle: string) =>
			readFileSync(join('../crates/kesh-i18n/locales', loc, 'messages.ftl'), 'utf-8')
				.split('\n')
				.find((l) => l.startsWith(`${cle} = `))
				?.slice(cle.length + 3);
		expect(valeur('fr-CH', 'payment-batches-download-warning-confirmed')).toBe(
			'Ce lot est confirmé : ses paiements sont comptabilisés. Ne déposez pas ce fichier à votre banque. Télécharger quand même ?',
		);
		for (const loc of ['de-CH', 'it-CH', 'en-CH']) {
			for (const cle of [
				'payment-batches-download-warning-confirmed',
				'payment-batches-download-warning-confirmed-title',
			]) {
				const v = valeur(loc, cle);
				expect(v, `${loc} ${cle}`).toBeDefined();
				expect(v, `${loc} ${cle} traduit`).not.toBe(valeur('fr-CH', cle));
			}
		}
	});

	it('ordinaryCancelAllowed : seulement un lot créé jamais téléchargé', () => {
		expect(ordinaryCancelAllowed({ status: 'generated', pain001FileState: 'not_downloaded' })).toBe(
			true,
		);
		expect(ordinaryCancelAllowed({ status: 'generated', pain001FileState: 'downloaded' })).toBe(
			false,
		);
		expect(ordinaryCancelAllowed({ status: 'generated', pain001FileState: 'unknown' })).toBe(false);
	});

	// Revue de code P1, LOW-1 — le serveur calcule `releasable` par la règle de la
	// libération ; l'écran le suit, sans règle propre (une facture payée d'un lot confirmé
	// n'offre plus « Libérer »).
	it('canReleaseItem : suit `releasable` du serveur', () => {
		expect(canReleaseItem({ releasable: true })).toBe(true);
		expect(canReleaseItem({ releasable: false })).toBe(false);
	});

	// Story 96-1 (#1844) — le libellé nomme le total exact (à quatre décimales) : l'écran
	// des lots montre 100.00 pour 100.0040, c'est ce texte qui dit pourquoi la facture est refusée.
	it('failedItemLabel : le refus d’une facture au total sous le centime', () => {
		expect(
			failedItemLabel('SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME', { totalAmount: '100.0040' }),
		).toBe(
			'Total de 100.0040 : plus de deux décimales (facture saisie avant la version 0.17.0). Repassez-la en brouillon, corrigez-la au centime, puis revalidez-la avant de la mettre dans un lot.',
		);
		// Apostrophe des milliers, comme partout ailleurs.
		expect(
			failedItemLabel('SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME', { totalAmount: '1234.5678' }),
		).toContain('Total de 1’234.5678 :');
		for (const loc of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			const ligne = readFileSync(join('../crates/kesh-i18n/locales', loc, 'messages.ftl'), 'utf-8')
				.split('\n')
				.find((l) => l.startsWith('payment-batches-failed-supplier-invoice-total-not-at-centime = '));
			expect(ligne, loc).toContain('{ $amount }');
		}
	});

	// #2297 — le libellé nomme le fournisseur et compte les caractères.
	it('failedItemLabel : le refus d’un nom de fournisseur trop long', () => {
		expect(
			failedItemLabel('SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG', {
				contactId: 4,
				contactName: 'Fournisseur au nom long',
				length: 83,
				maxLength: 70,
			}),
		).toBe(
			"Le nom du fournisseur « Fournisseur au nom long » est trop long pour la banque (83 caractères, 70 au plus) : raccourcissez-le dans le carnet d'adresses.",
		);
		for (const loc of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			const ligne = readFileSync(join('../crates/kesh-i18n/locales', loc, 'messages.ftl'), 'utf-8')
				.split('\n')
				.find((l) => l.startsWith('payment-batches-failed-creditor-name-too-long = '));
			expect(ligne, loc).toContain('{ $name }');
			expect(ligne, loc).toContain('{ $count }');
		}
	});

	// Revue de code P1, MEDIUM-4 — le libellé nomme le lot et n'affirme rien du fichier ;
	// `releasable: false` dit la retenue définitive.
	it('failedItemLabel : le refus d’une facture retenue', () => {
		expect(
			failedItemLabel('SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH', {
				paymentBatchId: 6,
				releasable: true,
			}),
		).toBe("Retenue par le lot de paiement n° 6 : un administrateur doit d'abord la libérer");
		expect(
			failedItemLabel('SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH', {
				paymentBatchId: 7,
				releasable: false,
			}),
		).toBe(
			'Retenue par le lot de paiement n° 7 définitivement : réglez-la par la réconciliation',
		);
		// Les replis égalent le catalogue fr-CH ; aucune locale ne garde l'ancien libellé,
		// qui affirmait le fichier « remis à la banque », faux pour un lot confirmé jamais
		// téléchargé.
		const valeur = (loc: string, cle: string) =>
			readFileSync(join('../crates/kesh-i18n/locales', loc, 'messages.ftl'), 'utf-8')
				.split('\n')
				.find((l) => l.startsWith(`${cle} = `))
				?.split(' = ')[1];
		expect(valeur('fr-CH', 'payment-batches-failed-held-by-payment-batch')).toBe(
			"Retenue par le lot de paiement n° { $batch } : un administrateur doit d'abord la libérer",
		);
		expect(valeur('fr-CH', 'payment-batches-failed-held-by-payment-batch-final')).toBe(
			'Retenue par le lot de paiement n° { $batch } définitivement : réglez-la par la réconciliation',
		);
		for (const loc of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			for (const cle of [
				'payment-batches-failed-held-by-payment-batch',
				'payment-batches-failed-held-by-payment-batch-final',
			]) {
				expect(valeur(loc, cle), `${loc} ${cle}`).toContain('{ $batch }');
			}
		}
	});
});

// Story 101-1 (#1843) — quels comptes peuvent débiter un lot de paiement.
describe('canDebitPaymentBatch', () => {
	const compte = (iban: string | null, journalAccountId: number | null = 1020) => ({
		iban,
		journalAccountId,
	});
	it('propose un IBAN suisse ou liechtensteinois ordinaire', () => {
		expect(canDebitPaymentBatch(compte('CH9300762011623852957'))).toBe(true);
		expect(canDebitPaymentBatch(compte('CH93 0076 2011 6238 5295 7'))).toBe(true);
		expect(canDebitPaymentBatch(compte('LI21088100002324013AA'))).toBe(true);
	});
	it('ne propose pas un IBAN étranger', () => {
		expect(canDebitPaymentBatch(compte('DE89370400440532013000'))).toBe(false);
	});
	it('ne propose pas un QR-IBAN, bornes comprises', () => {
		expect(canDebitPaymentBatch(compte('CH4431999123000889012'))).toBe(false);
		expect(canDebitPaymentBatch(compte('CH0030000000000000000'))).toBe(false);
		expect(canDebitPaymentBatch(compte('CH0031999000000000000'))).toBe(false);
		expect(canDebitPaymentBatch(compte('CH0029999000000000000'))).toBe(true);
		expect(canDebitPaymentBatch(compte('CH0032000000000000000'))).toBe(true);
	});
	it('ne propose pas un compte sans IBAN ni un compte non lié au grand livre', () => {
		expect(canDebitPaymentBatch(compte(null))).toBe(false);
		expect(canDebitPaymentBatch(compte('CH9300762011623852957', null))).toBe(false);
	});
});
