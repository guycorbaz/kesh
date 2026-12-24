// Story 84-6b (AC-7, AC-8, AC-9, inventaire des sites qui écrivent) — les règles pures des pièces
// d'un dépôt : contrôle du vide et de la borne, genre présélectionné, `accept` suivant le genre,
// libellés des genres et des avertissements, et deux gardes de source : la borne de taille égale à
// celle du serveur (84-6a), et l'ensemble clos des appels qui écrivent.

import { describe, expect, it, vi } from 'vitest';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';

vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec({})(k, f, a),
		i18nLocale: () => 'fr-CH',
	};
});

import {
	VAT_DOCUMENT_MAX_BYTES,
	VAT_DOCUMENT_UPLOAD_TIMEOUT_MS,
	VAT_DOCUMENT_WARNING_LABELS,
	VAT_RETURN_DOCUMENT_KIND_LABELS,
	acceptFor,
	checkDocumentFile,
	defaultKind,
	vatDocumentWarningLabel,
	vatReturnDocumentKindLabel,
} from './vat-return-documents';
import type { VatReturnDocument, VatReturnDocumentKind } from './vat-return-documents.types';

function piece(kind: VatReturnDocumentKind, id = 1): VatReturnDocument {
	return {
		id,
		kind,
		originalFilename: `piece-${id}`,
		mimeType: 'application/pdf',
		sizeBytes: 10,
		sha256: 'a'.repeat(64),
		uploadedAt: '2026-01-20T09:00:00',
		uploadedBy: { id: 1, username: 'admin' },
		xmlMatchesSnapshot: null,
	};
}

describe('AC-8 — checkDocumentFile', () => {
	it('0 octet → empty', () => {
		expect(checkDocumentFile({ size: 0 })).toBe('empty');
	});
	it('exactement la borne → ok', () => {
		expect(checkDocumentFile({ size: VAT_DOCUMENT_MAX_BYTES })).toBe('ok');
	});
	it('la borne + 1 → tooLarge', () => {
		expect(checkDocumentFile({ size: VAT_DOCUMENT_MAX_BYTES + 1 })).toBe('tooLarge');
	});
	it('la borne vaut 10 Mio', () => {
		expect(VAT_DOCUMENT_MAX_BYTES).toBe(10 * 1_048_576);
	});
});

describe('AC-9 — délai de l’envoi', () => {
	it('cinq minutes', () => {
		expect(VAT_DOCUMENT_UPLOAD_TIMEOUT_MS).toBe(5 * 60_000);
	});
});

describe('AC-7 — defaultKind', () => {
	it('aucune pièce → aucun genre présélectionné', () => {
		expect(defaultKind([])).toBeNull();
	});
	it('XML présent → PDF du portail', () => {
		expect(defaultKind([piece('xml_sent')])).toBe('portal_pdf');
	});
	it('PDF seul → XML envoyé (ordre xml, pdf, autre)', () => {
		expect(defaultKind([piece('portal_pdf')])).toBe('xml_sent');
	});
	it('XML et PDF → autre pièce', () => {
		expect(defaultKind([piece('xml_sent', 1), piece('portal_pdf', 2)])).toBe('other');
	});
	it('les trois genres → autre pièce', () => {
		expect(defaultKind([piece('xml_sent', 1), piece('portal_pdf', 2), piece('other', 3)])).toBe('other');
	});
});

describe('AC-7 — acceptFor (une aide, non un contrôle)', () => {
	it('suit le genre', () => {
		expect(acceptFor('xml_sent')).toBe('.xml,application/xml,text/xml');
		expect(acceptFor('portal_pdf')).toBe('.pdf,application/pdf');
		expect(acceptFor('other')).toBe('.pdf,.png,.jpg,.jpeg,.xml');
		expect(acceptFor(null)).toBe('.pdf,.png,.jpg,.jpeg,.xml');
	});
});

describe('AC-3, AC-9 — libellés', () => {
	it('les trois genres', () => {
		expect(Object.keys(VAT_RETURN_DOCUMENT_KIND_LABELS).sort()).toEqual(['other', 'portal_pdf', 'xml_sent']);
		expect(vatReturnDocumentKindLabel('xml_sent')).toBe('XML envoyé');
		expect(vatReturnDocumentKindLabel('portal_pdf')).toBe('PDF du portail');
		expect(vatReturnDocumentKindLabel('other')).toBe('Autre pièce');
		expect(vatReturnDocumentKindLabel('inconnu')).toBe('inconnu');
	});
	it('les deux avertissements connus, et le repli sur le message du serveur', () => {
		expect(Object.keys(VAT_DOCUMENT_WARNING_LABELS).sort()).toEqual(['VAT_DOCUMENT_ALREADY_ATTACHED', 'VAT_XML_SENT_DIFFERS']);
		expect(
			vatDocumentWarningLabel({
				code: 'VAT_DOCUMENT_ALREADY_ATTACHED',
				message: 'serveur',
				details: { existingKind: 'portal_pdf', requestedKind: 'other' },
			}),
		).toBe('Ce fichier était déjà joint comme PDF du portail : il y reste sous ce genre.');
		expect(vatDocumentWarningLabel({ code: 'VAT_XML_SENT_DIFFERS', message: 'serveur' })).toContain(
			'Ce XML n’est pas celui que Kesh a figé au dépôt',
		);
		expect(vatDocumentWarningLabel({ code: 'VAT_AUTRE_CHOSE', message: 'Message du serveur' })).toBe('Message du serveur');
	});
	it('revue P1 (L5) : déjà joint sans genre existant → le message du serveur, jamais une phrase trouée', () => {
		expect(vatDocumentWarningLabel({ code: 'VAT_DOCUMENT_ALREADY_ATTACHED', message: 'Déjà jointe (serveur)' })).toBe(
			'Déjà jointe (serveur)',
		);
		expect(
			vatDocumentWarningLabel({ code: 'VAT_DOCUMENT_ALREADY_ATTACHED', message: 'Déjà jointe (serveur)', details: { existingKind: 3 } }),
		).toBe('Déjà jointe (serveur)');
	});
});

// ─────────────────────────────────────────────────────────────────────────────
// Garde de la borne (AC-8, C-6b-11) : la constante de l'écran égale celle du serveur.

const RACINE = resolve(__dirname, '../../../../..');
const SOURCE_SERVEUR = resolve(RACINE, 'crates/kesh-api/src/routes/vat_return_documents.rs');

/**
 * Lit la borne du serveur dans un source Rust : **exactement une** déclaration
 * `const VAT_DOCUMENT_MAX_BYTES: <entier> = <produit d'entiers littéraux>;` (visibilité libre,
 * séparateurs `_` admis). Lève une erreur — jamais ne saute — sinon.
 */
function borneDuServeur(source: string | null): number {
	if (source === null) throw new Error('source du serveur introuvable');
	const sansCommentaires = source.replace(/\/\/[^\n]*/g, '');
	const re = /(?:pub(?:\([^)]*\))?\s+)?const\s+VAT_DOCUMENT_MAX_BYTES\s*:\s*[iu](?:8|16|32|64|128|size)\s*=\s*([^;]+);/g;
	const trouvees = [...sansCommentaires.matchAll(re)];
	if (trouvees.length !== 1) throw new Error(`${trouvees.length} déclaration(s) de VAT_DOCUMENT_MAX_BYTES (une attendue)`);
	const expr = trouvees[0][1].trim();
	if (!/^\d[\d_]*(\s*\*\s*\d[\d_]*)*$/.test(expr)) throw new Error(`valeur non évaluable : ${expr}`);
	return expr.split('*').reduce((acc, f) => acc * Number(f.trim().replace(/_/g, '')), 1);
}

describe('garde de la borne de taille (AC-8, C-6b-11)', () => {
	it('la borne de l’écran égale celle du serveur (84-6a)', () => {
		const source = existsSync(SOURCE_SERVEUR) ? readFileSync(SOURCE_SERVEUR, 'utf8') : null;
		expect(borneDuServeur(source)).toBe(VAT_DOCUMENT_MAX_BYTES);
	});
	it('échoue sur un fichier absent', () => {
		expect(() => borneDuServeur(null)).toThrow(/introuvable/);
	});
	it('échoue sur une déclaration absente', () => {
		expect(() => borneDuServeur('pub(crate) const AUTRE: usize = 1;\n// const VAT_DOCUMENT_MAX_BYTES: usize = 1;')).toThrow(
			/0 déclaration/,
		);
	});
	it('échoue sur une valeur non évaluable', () => {
		expect(() => borneDuServeur('pub const VAT_DOCUMENT_MAX_BYTES: usize = MIO * 10;')).toThrow(/non évaluable/);
	});
	it('échoue sur deux déclarations', () => {
		expect(() =>
			borneDuServeur('const VAT_DOCUMENT_MAX_BYTES: usize = 1;\npub const VAT_DOCUMENT_MAX_BYTES: u64 = 2;'),
		).toThrow(/2 déclaration/);
	});
	it('évalue les formes admises', () => {
		expect(borneDuServeur('const VAT_DOCUMENT_MAX_BYTES: u64 = 10_485_760;')).toBe(10_485_760);
		expect(borneDuServeur('pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;')).toBe(10_485_760);
	});
});

// ─────────────────────────────────────────────────────────────────────────────
// Inventaire des sites qui écrivent (Dev Notes) : l'écran n'écrit que par le bouton Joindre.

const DOSSIER = resolve(__dirname);
const FICHIERS_DE_LA_STORY = [
	'VatReturnDocumentsPanel.svelte',
	'vat-return-documents.ts',
	'vat-return-documents.api.ts',
	'vat-return-documents.types.ts',
];

describe('inventaire des sites qui écrivent (classe : « l’écran n’écrit que par ses boutons »)', () => {
	const sources = readdirSync(DOSSIER)
		.filter((f) => /\.(ts|svelte)$/.test(f) && !f.endsWith('.test.ts'))
		.map((f) => ({ f, texte: readFileSync(resolve(DOSSIER, f), 'utf8') }));

	it('un seul site d’appel à addVatReturnDocument, dans le panneau', () => {
		const appels = sources.flatMap(({ f, texte }) => [...texte.matchAll(/(?<!function\s+)addVatReturnDocument\s*\(/g)].map(() => f));
		expect(appels).toEqual(['VatReturnDocumentsPanel.svelte']);
	});

	it('aucun appel à …/payment dans les fichiers de la story (C-0-11)', () => {
		for (const f of FICHIERS_DE_LA_STORY) {
			expect(readFileSync(resolve(DOSSIER, f), 'utf8'), f).not.toMatch(/\/payment/);
		}
	});

	it('aucun apiClient.delete, put ni patch vers /documents dans le dossier', () => {
		for (const { f, texte } of sources) {
			expect(texte, f).not.toMatch(/apiClient\.(delete|put|patch)[^\n]*documents/);
		}
	});

	it('aucune directive @html dans le dossier (noms de fichiers rendus en texte ; commentaires exclus)', () => {
		for (const { f, texte } of sources) {
			const sansCommentaires = texte.replace(/<!--[\s\S]*?-->/g, '').replace(/`[^`\n]*`/g, '');
			expect(sansCommentaires, f).not.toMatch(/\{@html/);
		}
	});
});
