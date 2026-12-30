// Story 81-5a (AC-8) — les refus TVA d'une ligne, et la garde par l'inventaire du
// complément (D4-ter) : le tableau des codes d'erreur de la § 10 de `docs/api-external.md`
// ne porte aucun code `VAT_*` que ni `vat-refusals.ts` ni `AUTRES_CODES_VAT` ne nomme.

import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { isVatRefusalCode, VAT_LINE_REFUSAL_CODES } from './vat-refusals';

/**
 * Les codes `VAT_*` du tableau de la § 10 qui ne sont **pas** des refus de ligne
 * d'écriture : codes, taux, comptes, réglages (liste close, en dur).
 */
const AUTRES_CODES_VAT = [
	'VAT_RATE_NOT_VALID_AT_DATE',
	// Story 87-1a : le compte différé d'une pièce d'une année en contre-prestations reçues.
	'VAT_DEFERRED_ACCOUNT_MISSING',
	'VAT_DEFERRED_ACCOUNT_AMBIGUOUS',
	// Story 87-2a : le différé de TVA d'une facture qui ne se solde pas au règlement.
	'VAT_DEFERRED_BALANCE_INCONSISTENT',
	// Story 87-3a : la transition convenu ↔ reçu (art. 106 OTVA) — refus de la route
	// `/vat-transitions`, des gestes sur une pièce transitionnée et de la garde d'une
	// écriture de transition : ce ne sont pas des refus de ligne d'écriture.
	'VAT_TRANSITION_NOT_APPLICABLE',
	'VAT_TRANSITION_NOT_YET_DUE',
	'VAT_TRANSITION_ALREADY_POSTED',
	'VAT_TRANSITION_PROPOSAL_CHANGED',
	'VAT_TRANSITION_OUT_OF_ORDER',
	'VAT_TRANSITION_POSTED_FOR_PIECE',
	'VAT_TRANSITION_ENTRY',
	// Story 87-7a — la contre-passation d'une écriture de transition, à confirmer.
	'VAT_TRANSITION_ENTRY_SETTLED',
	// Story 87-8 — la validation d'une facture dont le statut TVA est à confirmer.
	'VAT_STATUS_TO_CONFIRM',
	'VAT_CODE_DUPLICATE',
	'VAT_CODE_IN_USE',
	// Story 86-1b — les refus des activités TVA et de leurs taux nets
	// (`/vat-activities`) : ce ne sont pas des refus de ligne d'écriture.
	'VAT_ACTIVITY_INVALID',
	'VAT_ACTIVITY_DUPLICATE',
	'VAT_ACTIVITY_NOT_FOUND',
	'VAT_ACTIVITY_IN_USE',
	'VAT_NET_RATE_INVALID',
	'VAT_NET_RATE_TECHNICAL_MISMATCH',
	'VAT_DEFAULT_ON_VAT_ACCOUNT',
	'VAT_PERIODICITY_INCOMPATIBLE',
	'VAT_FLAT_RATE_NOT_ALLOWED',
	'VAT_SETTINGS_REASON_REQUIRED',
	'VAT_REGISTRATION_OVERLAP',
	'VAT_YEAR_FILED',
	// Story 83-1b : les refus du formulaire de décompte (routes `/vat-periods`).
	'VAT_FORM_UNAVAILABLE',
	'VAT_PERIOD_NOT_FOUND',
	// Story 83-5b : les refus du fichier XML du décompte (`…/xml`).
	'VAT_XML_SUBMISSION_TYPE_NOT_SERVED',
	'VAT_XML_FORM_NOT_FILEABLE',
	'VAT_XML_REJECTED',
	// Story 82-3b — le recodage des lignes sans code TVA : la lecture hors borne et
	// les éléments refusés du lot (`failed[]`), non des refus de ligne du formulaire.
	'VAT_RECODING_BEFORE_FIRST_YEAR',
	'VAT_RECODING_LINE_ALREADY_CODED',
	'VAT_RECODING_RECEIVED_MODE',
	'VAT_RECODING_NET_RATE_VAT_LINE',
	// Story 82-4a — l'appariement des lignes de TVA : un élément refusé du lot.
	'VAT_PAIRING_NO_LONGER_MATCHES',
	// Epic 82, story 82-1a — refus de l'assistant de saisie TVA (`POST /journal-entries/vat-assistant`),
	// avant toute écriture : ce ne sont pas des refus d'une ligne d'écriture.
	'VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE',
	'VAT_ASSISTANT_CODE_REQUIRED',
	'VAT_ASSISTANT_CODE_KIND_MISMATCH',
	'VAT_ASSISTANT_NO_TAX_LINE',
	'VAT_ASSISTANT_RATE_MISSING',
	'VAT_ASSISTANT_VAT_NOT_BELOW_GROSS',
	'VAT_ASSISTANT_TAX_ACCOUNT_MISSING',
	// Les refus propres à un lot (`failed[]`) : codes TVA par défaut des comptes, et
	// rapprochement du montant de TVA à payer.
	'VAT_DEFAULT_ALREADY_SET',
	'VAT_PAYMENT_NOT_CONFIRMED',
	'VAT_RETURN_NOTHING_DUE',
	'VAT_LIABILITY_NO_LONGER_MATCHES',
	// Story 84-2 — les gels d'un décompte de TVA déposé (`409`) : l'écriture comptée,
	// la période déposée, le taux d'une ligne comptée ; ce ne sont pas des refus de
	// ligne du formulaire.
	'VAT_RETURN_FROZEN',
	'VAT_PERIOD_FILED',
	'VAT_RATE_FROZEN',
	// Story 85-4a — les refus d'une facture client codée (validation, ligne de
	// facture, article) : ce ne sont pas des refus de ligne d'écriture.
	'VAT_CODE_REQUIRED',
	'VAT_SALE_CODE_EXPECTED',
	// Hors relevé de la garde (aucune ligne `| \`<statut>\` | \`VAT_…\` |` au § 10), donc hors liste :
	// `VAT_RATE_MISSING_AT_DATE` (avertissement après l'envoi, tableau des avertissements du § 10 ;
	// refus par proposition au § 7) et `VAT_CODE_KIND_NOT_AUTOMATED` (refus par proposition, § 7),
	// tous deux de 82-5a ; `VAT_DEFAULT_ALREADY_SET` de 82-3a (ligne « — (`failed[]`) »). Les
	// nommer ici rougirait la garde (`absentsDuTableau`).
	// Story 84-3a — les refus des décomptes déposés (`/vat-returns`) : ce ne sont pas
	// des refus de ligne d'écriture.
	'VAT_RETURN_NOT_FOUND',
	'VAT_RETURN_ALREADY_FILED',
	'VAT_RETURN_DRAFT_EXISTS',
	'VAT_RETURN_PERIOD_NOT_ENDED',
	'VAT_RETURN_STALE',
	'VAT_RETURN_LINES_NOT_COUNTED',
	'VAT_RETURN_IMMUTABLE',
	'VAT_RETURN_NOT_CORRECTABLE',
	// Story 84-4a — le refus de la réouverture d'un décompte déposé.
	'VAT_RETURN_NOT_REOPENABLE',
	// Story 84-5 — la concordance annuelle : création refusée (période non déposée, brouillon en
	// attente, aucune différence) et dépôt sans l'accusé d'irréversibilité.
	'VAT_ANNUAL_RECONCILIATION_NOT_READY',
	'VAT_ANNUAL_IRREVERSIBLE',
	// Story 84-6a — les refus des pièces d'un décompte déposé (`…/documents`).
	'VAT_RETURN_NOT_FILED',
	'VAT_DOCUMENT_TOO_LARGE',
	'VAT_DOCUMENT_INVALID_TYPE',
	'VAT_RETURN_DOCUMENT_NOT_FOUND',
	'VAT_RETURN_DOCUMENT_GONE',
	// Story tva4b-1 — les refus de la comptabilisation d'un décompte et de son
	// annulation (`…/settlement`).
	'VAT_RETURN_ALREADY_SETTLED',
	'VAT_RETURN_NOT_SETTLED',
	'VAT_SETTLEMENT_PAID',
	'VAT_SETTLEMENT_LATER_VERSION_SETTLED',
	'VAT_SETTLEMENT_METHOD_NOT_SERVED',
	'VAT_SETTLEMENT_ACCOUNT_MISSING',
	'VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID',
	'VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING',
	'VAT_SETTLEMENT_DATE_UNAVAILABLE',
	'VAT_SETTLEMENT_NOTHING_TO_POST',
	'VAT_SETTLEMENT_PROPOSAL_CHANGED',
	// Story tva4b-3 — les refus de la référence RF et du montant à payer
	// (`…/payment`).
	'VAT_RF_REFERENCE_INVALID',
	'VAT_RETURN_PAID',
	'VAT_RETURN_SUPERSEDED_MISSING',
	// Story 87-5a (revue de code P1, L-5) — les refus des acomptes du décompte
	// annuel (`/vat-instalments`, rapprochement d'un acompte).
	'VAT_INSTALMENT_NOT_FOUND',
	'VAT_INSTALMENT_PAID',
	'VAT_INSTALMENT_SEQUENCE_TAKEN',
];

/**
 * Les codes `VAT_*` des tableaux de refus de la § 10 : `| code | statut ou « lot seul » | …`,
 * et ceux de l'assistant de TVA, dont le tableau n'a pas de colonne de statut (tous en 400).
 * Le tableau des avertissements, sans statut lui aussi, n'est pas relevé.
 */
function codesDuTableau(doc: string): string[] {
	const lignes = doc.split('\n');
	const debut = lignes.findIndex((l) => l.startsWith('## 10.'));
	if (debut < 0) throw new Error('§ 10 introuvable');
	const fin = lignes.findIndex((l, i) => i > debut && l.startsWith('## '));
	const section = lignes.slice(debut, fin < 0 ? undefined : fin);
	const codes: string[] = [];
	for (const l of section) {
		const m = /^\| `(VAT_(?:ASSISTANT_[A-Z_]+(?=` \|)|[A-Z0-9_]+(?=` \| (?:`\d{3}`|lot seul))))` \|/.exec(l);
		if (m) codes.push(m[1]);
	}
	return codes;
}

/** L'égalité exacte des deux ensembles, en nommant les écarts. */
function ecarts(tableau: string[], listes: string[]): { absentsDesListes: string[]; absentsDuTableau: string[] } {
	return {
		absentsDesListes: tableau.filter((c) => !listes.includes(c)),
		absentsDuTableau: listes.filter((c) => !tableau.includes(c)),
	};
}

describe('vat-refusals', () => {
	it('treize codes de ligne (86-3b : l’activité d’une exportation)', () => {
		expect(VAT_LINE_REFUSAL_CODES).toHaveLength(13);
		// Story 86-3b : `VAT_ACTIVITY_NOT_FOUND` (code des activités) se place sous la ligne.
		expect(isVatRefusalCode('VAT_ACTIVITY_NOT_FOUND')).toBe(true);
		expect(VAT_LINE_REFUSAL_CODES).not.toContain('VAT_ACTIVITY_NOT_FOUND');
		for (const c of VAT_LINE_REFUSAL_CODES) expect(isVatRefusalCode(c)).toBe(true);
		expect(isVatRefusalCode('VAT_CODE_DUPLICATE')).toBe(false);
		expect(isVatRefusalCode('FX_RATE_NOT_AFC')).toBe(false);
		expect(isVatRefusalCode('')).toBe(false);
	});

	it('le tableau de la § 10 égale exactement codes de ligne + autres codes VAT', () => {
		const doc = readFileSync('../docs/api-external.md', 'utf-8');
		const tableau = codesDuTableau(doc);
		expect(tableau.length).toBeGreaterThan(0);
		expect(ecarts(tableau, [...VAT_LINE_REFUSAL_CODES, ...AUTRES_CODES_VAT])).toEqual({
			absentsDesListes: [],
			absentsDuTableau: [],
		});
	});

	it('sonde : une liste à laquelle on retire un code rougit', () => {
		const doc = readFileSync('../docs/api-external.md', 'utf-8');
		const tableau = codesDuTableau(doc);
		const amputee = [...VAT_LINE_REFUSAL_CODES.slice(1), ...AUTRES_CODES_VAT];
		expect(ecarts(tableau, amputee).absentsDesListes).toEqual([VAT_LINE_REFUSAL_CODES[0]]);
		// Et un code inventé dans une liste, absent du tableau, aussi.
		expect(ecarts(tableau, [...VAT_LINE_REFUSAL_CODES, ...AUTRES_CODES_VAT, 'VAT_INVENTE']).absentsDuTableau).toEqual([
			'VAT_INVENTE',
		]);
	});

	it('sonde : les tableaux hors § 10 et les avertissements ne sont pas relevés', () => {
		const doc = [
			'## 9. Avant',
			'| `VAT_HORS_SECTION` | `400` | x |',
			'## 10. Gestion des erreurs',
			'| `VAT_DEDANS` | `400`, lot | x |',
			'| `VAT_LOT` | lot seul, session | x |',
			'| 1 | `VAT_RANG` | x |',
			'| `VAT_ASSISTANT_REFUS` | x |',
			'| `VAT_AVERTISSEMENT` | x |',
			'## 11. Après',
			'| `VAT_APRES` | `409` | x |',
		].join('\n');
		expect(codesDuTableau(doc)).toEqual(['VAT_DEDANS', 'VAT_LOT', 'VAT_ASSISTANT_REFUS']);
	});
});
