// Story 86-9 (temps 2, C-9-19, provisoire ; revue P1 du point bloquant, H1, M1, L2, L3) — le message d'une
// ligne non comptée : ce qu'elle est, puis le geste que Kesh permet (`remedy`) ; « retirer le code » jamais
// proposé pour une vente, la base d'une acquisition ou une correction, dans les replis ET les quatre catalogues.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k: string) => String(args?.[k] ?? '')),
}));

import {
	LINE_NOT_SERVED_OBSTACLES,
	LINE_NOT_SERVED_REASONS,
	LINE_NOT_SERVED_REMEDIES,
	lineNotServedAtEntryText,
	lineNotServedText,
	lineNotServedTotals,
	lineNotServedTurnover,
	lineNotServedWhat,
} from './line-not-served';

const TDFN = 'TDFN';

describe('lineNotServedText', () => {
	it('chaque raison, origine et geste rend ses deux phrases ; une raison ou un geste inconnu, le texte général', () => {
		const general = lineNotServedText({}, TDFN);
		expect(general).toContain('le manuel');
		for (const reason of LINE_NOT_SERVED_REASONS) {
			for (const origin of ['entry', 'reversal']) {
				for (const remedy of LINE_NOT_SERVED_REMEDIES) {
					const t = lineNotServedText({ reason, origin, remedy }, TDFN);
					expect(t, `${reason}/${origin}/${remedy}`).not.toBe(general);
					expect(t).toContain(TDFN);
				}
			}
			expect(lineNotServedText({ reason }, TDFN), `${reason} sans geste`).toBe(general);
			expect(lineNotServedText({ reason, remedy: 'inconnu' }, TDFN)).toBe(general);
		}
		expect(lineNotServedText({ reason: 'inconnue', remedy: 'edit_entry' }, TDFN)).toBe(general);
	});

	it('le geste suit ce que Kesh permet : modifier l’écriture, repasser la facture, sinon confirmer au dépôt', () => {
		const vente = { reason: 'sale_without_activity', origin: 'entry' };
		expect(lineNotServedText({ ...vente, remedy: 'edit_entry' }, TDFN)).toContain(
			'Modifiez l’écriture (« Modifier » sur sa fiche) : saisissez la vente TVA comprise, au code de son activité, sans ligne de TVA séparée.',
		);
		expect(lineNotServedText({ ...vente, remedy: 'unvalidate_invoice' }, TDFN)).toContain('dévalidez la facture (« Dévalider »)');
		expect(lineNotServedText({ ...vente, remedy: 'unvalidate_supplier_invoice' }, TDFN)).toContain('facture fournisseur');
		const aucun = lineNotServedText({ reason: 'input_tax_line', origin: 'reversal', remedy: 'none' }, TDFN);
		expect(aucun).toContain('En l’état, Kesh ne permet pas de corriger cette ligne.');
		expect(aucun).toContain('Le dépôt vous demandera de confirmer');
		expect(aucun).not.toMatch(/retirez|Modifiez/);
		expect(lineNotServedText({ reason: 'input_tax_line', remedy: 'edit_entry' }, TDFN)).toContain(
			'la base d’une acquisition garde son code d’acquisition',
		);
		expect(lineNotServedText({ reason: 'activity_code_in_effective', remedy: 'edit_entry' }, 'Méthode effective')).toContain(
			'avec sa ligne de TVA',
		);
	});

	it('M1 — une correction : aucun chiffre conseillé, la dernière période effective, sinon une vérification', () => {
		const t = lineNotServedText({ reason: 'correction_not_counted', remedy: 'none' }, TDFN);
		expect(t).toBe(
			'Kesh ne compte pas cette correction de l’impôt préalable dans une période en méthode « TDFN ». Si elle vient du passage de la méthode effective à cette méthode, elle se déclare dans la dernière période en méthode effective. Sinon, faites vérifier son traitement, au besoin par l’AFC. Le dépôt vous demandera de confirmer que Kesh ne la compte pas.',
		);
	});

	it('M3 — chaque empêchement est nommé ; le chemin n’est donné que pour le seul règlement', () => {
		const vente = { reason: 'sale_without_activity', remedy: 'none' };
		const phrases = LINE_NOT_SERVED_OBSTACLES.map((o) => lineNotServedText({ ...vente, obstacles: [o] }, TDFN));
		expect(new Set(phrases).size).toBe(LINE_NOT_SERVED_OBSTACLES.length);
		for (const [i, o] of LINE_NOT_SERVED_OBSTACLES.entries()) {
			expect(phrases[i].includes('annulez son règlement'), o).toBe(o === 'invoice_settled');
			expect(phrases[i], o).toContain('Le dépôt vous demandera de confirmer');
		}
		const deux = lineNotServedText({ ...vente, obstacles: ['invoice_emailed', 'invoice_settled'] }, TDFN);
		expect(deux).toContain('La facture a été envoyée au client. La facture est réglée, en tout ou en partie.');
		expect(deux).not.toContain('annulez son règlement');
		// Un code inconnu ne casse rien.
		expect(lineNotServedText({ ...vente, obstacles: ['autre'] }, TDFN)).toBe(lineNotServedText(vente, TDFN));
	});

	it('M3 — un verrou est nommé à côté du geste qu’il retient, sans rien promettre', () => {
		const t = lineNotServedText({ reason: 'sale_tax_line', remedy: 'edit_entry', obstacles: ['period_locked'] }, TDFN);
		expect(t).toContain('Modifiez l’écriture');
		expect(t).toMatch(/La période de l’écriture est verrouillée\. Tant que cela dure, Kesh peut refuser cette modification\.$/);
		// Revue Pt2p3 (L4) : un compte gelé en montants seuls admet un recodage ; le texte ne promet pas le refus.
		const gel = lineNotServedText({ reason: 'sale_tax_line', remedy: 'edit_entry', obstacles: ['account_frozen'] }, TDFN);
		expect(gel).toContain('peut refuser');
		expect(gel).not.toContain('refusera');
	});

	it('L3 (Pt2p3) — une facture réglée en plusieurs fois ou avec d’autres : aucun chemin, la vérification', () => {
		const t = lineNotServedText(
			{ reason: 'sale_without_activity', remedy: 'none', obstacles: ['invoice_settled_jointly'] },
			TDFN,
		);
		expect(t).toContain(
			'La facture est réglée en plusieurs fois, avec d’autres factures, ou par un rapprochement qui porte un écart ou des frais de rappel.',
		);
		expect(t).toContain('En l’état, Kesh ne permet pas de corriger cette ligne.');
		expect(t).not.toContain('annulez son règlement');
		expect(t).toContain('Faites vérifier son traitement');
	});

	it('Pt2p4 — une facture fournisseur annulée qui se compense : rien à corriger ni à vérifier, aucun montant omis', () => {
		for (const origin of ['entry', 'reversal']) {
			const l = { reason: 'input_tax_line', origin, remedy: 'none', obstacles: ['entry_fixed', 'supplier_invoice_cancelled'] };
			const t = lineNotServedText(l, TDFN);
			expect(t, origin).toContain('son achat et son annulation, de même date, se compensent. Il n’y a rien à corriger.');
			expect(t, origin).not.toMatch(/vérifier|trop bas|réduit|ne permet pas|figée/);
			expect(t, origin).toContain('Le dépôt vous demandera de confirmer');
			expect(lineNotServedWhat(l, TDFN, true), origin).not.toMatch(/vérifier|CHF/);
		}
	});

	it('M3 — le montant omis : trop bas, non réduit, TVA comprise en effective ; rien hors d’une vente', () => {
		expect(lineNotServedTurnover({ turnoverGap: '81.00' })).toBe('Sans elle, le chiffre d’affaires déclaré sera trop bas de 81.00 CHF.');
		expect(lineNotServedTurnover({ turnoverGap: '-100.00' })).toBe(
			'Sans elle, le chiffre d’affaires déclaré ne sera pas réduit de 100.00 CHF.',
		);
		expect(lineNotServedTurnover({ turnoverGap: '108.10', expected: 'effective' })).toContain('cette vente de 108.10 CHF, TVA comprise');
		expect(lineNotServedTurnover({ turnoverGap: '-108.10', expected: 'effective' })).toContain('ne sera pas réduit de cette vente de 108.10 CHF');
		expect(lineNotServedTurnover({})).toBeNull();
		const l = { reason: 'sale_tax_line', remedy: 'none', turnoverGap: '81.00', obstacles: ['invoice_credited'] };
		expect(lineNotServedText(l, TDFN)).toContain('trop bas de 81.00 CHF. En l’état');
		expect(lineNotServedWhat(l, TDFN)).toMatch(/trop bas de 81\.00 CHF\.$/);
		expect(lineNotServedWhat(l, TDFN, true)).toContain('La facture a un avoir.');
		expect(lineNotServedWhat(l, TDFN, true)).not.toContain('Le dépôt vous demandera');
	});

	it('M3 — les totaux ne se compensent pas, une somme nulle ne se dit pas', () => {
		expect(lineNotServedTotals({ turnoverTooLow: '181.00', turnoverNotReduced: '30.00' })).toEqual([
			'Sans ces lignes, le chiffre d’affaires déclaré sera trop bas de 181.00 CHF, TVA comprise.',
			'Sans ces lignes, le chiffre d’affaires déclaré ne sera pas réduit de 30.00 CHF, TVA comprise.',
		]);
		expect(lineNotServedTotals({ turnoverTooLow: '0', turnoverNotReduced: '0.00' })).toEqual([]);
		expect(lineNotServedTotals(undefined)).toEqual([]);
		// Revue Pt2p3 (L2) : en méthode effective, des ventes TVA comprise, comme la phrase par ligne.
		expect(lineNotServedTotals({ turnoverTooLow: '181.00', turnoverNotReduced: '30.00' }, 'effective')).toEqual([
			'Sans ces lignes, il manquera au chiffre d’affaires déclaré des ventes de 181.00 CHF au total, TVA comprise.',
			'Sans ces lignes, le chiffre d’affaires déclaré ne sera pas réduit de ces ventes, de 30.00 CHF au total, TVA comprise.',
		]);
		expect(lineNotServedTotals({ turnoverTooLow: '181.00' }, 'net_tax_rate')[0]).toContain('sera trop bas de 181.00 CHF');
	});

	it('L3 — la variante se dit : option et diminution', () => {
		const option = lineNotServedText({ reason: 'sale_without_activity', variant: 'option', remedy: 'edit_entry' }, TDFN);
		expect(option).toContain('imposée par option');
		const dim = lineNotServedText({ reason: 'sale_without_activity', variant: 'reduction', remedy: 'edit_entry' }, TDFN);
		expect(dim).toContain('diminution de la contre-prestation');
	});

	it('à la saisie (R-10) : le code de son activité, jamais le retrait', () => {
		const t = lineNotServedAtEntryText({ reason: 'sale_without_activity', variant: 'taxable' }, TDFN);
		expect(t).toBe(
			'Cette vente n’a pas d’activité : la méthode « TDFN » ne la compte pas. Donnez-lui le code de son activité : sans lui, le décompte de la période ne la comptera pas.',
		);
	});
});

// L2 — le contrôle porte sur les quatre catalogues, non sur les seuls replis. Une clé dont dépend un montant
// déclaré (toute phrase « ce qu'est la ligne », tout geste sauf celui de l'impôt préalable) ne propose jamais de
// retirer le code ; la forme niée (« Ne retirez pas », « Do not remove », « Non togliete », « … nicht ») est admise.
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;

/** Les phrases d'une valeur de catalogue qui proposent de retirer un code, forme niée exclue. */
function propositionsDeRetrait(locale: string, valeur: string): string[] {
	const phrases = valeur.split(/(?<=[.;:!?])\s+/);
	return phrases.filter((p) => {
		switch (locale) {
			case 'fr-CH':
				return /retirez/i.test(p) && !/ne (lui )?retirez pas/i.test(p);
			case 'de-CH':
				return /entfernen sie/i.test(p) && !/nicht\b/i.test(p);
			case 'it-CH':
				return /togliete/i.test(p) && !/non (gli |le )?togliete/i.test(p);
			default:
				return /\bremove\b/i.test(p) && !/do not remove/i.test(p);
		}
	});
}

describe('L2 — les quatre catalogues', () => {
	it('aucune vente, base d’acquisition ni correction ne se voit proposer de retirer son code', () => {
		for (const locale of LOCALES) {
			const texte = readFileSync(join('../crates/kesh-i18n/locales', locale, 'messages.ftl'), 'utf-8');
			const cles = [...texte.matchAll(/^(vat-form-line-not-served-[a-z-]+) = (.*)$/gm)];
			// Le texte général, 10 phrases « ce qu'est la ligne », 13 gestes, 16 empêchements, 8 montants.
			expect(cles.length, locale).toBe(48);
			for (const [, cle, valeur] of cles) {
				if (cle === 'vat-form-line-not-served-gesture-edit-input-tax') continue;
				expect(propositionsDeRetrait(locale, valeur), `${locale} ${cle}`).toEqual([]);
			}
		}
	});

	it('M1 — aucune clé ne conseille un chiffre pour une correction', () => {
		for (const locale of LOCALES) {
			const texte = readFileSync(join('../crates/kesh-i18n/locales', locale, 'messages.ftl'), 'utf-8');
			for (const [, cle, valeur] of texte.matchAll(/^(vat-form-line-not-served-[a-z-]+) = (.*)$/gm)) {
				expect(valeur, `${locale} ${cle}`).not.toMatch(/\b4\d\d\b/);
			}
		}
	});

	it('sonde : le détecteur voit l’ancien conseil dans chaque langue', () => {
		expect(propositionsDeRetrait('fr-CH', 'Cette ligne ne se compte pas : retirez son code TVA.')).toHaveLength(1);
		expect(propositionsDeRetrait('de-CH', 'Entfernen Sie ihren MWST-Code.')).toHaveLength(1);
		expect(propositionsDeRetrait('it-CH', 'Togliete il suo codice IVA.')).toHaveLength(1);
		expect(propositionsDeRetrait('en-CH', 'Remove its VAT code.')).toHaveLength(1);
	});
});
