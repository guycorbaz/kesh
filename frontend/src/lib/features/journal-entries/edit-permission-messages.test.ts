// Story 88-2 (AC-7, amendé à la revue de code P1) — ce que la fiche dit des gels
// EN PLUS du motif de `modificationBlockedBy` : la cause du gel le plus strict
// quand le motif en dit une autre, ce qui reste permis, et les autres gels en une
// ligne. Le motif garde la parole et son remède. Le mock i18n rend le repli,
// variables remplacées.
//
// Story 82-2b (AC-1, C-82-2-25, C-82-2-31, C-82-2-32) — ce qui reste permis suit la
// table des trois branches : (a) cause autre que le gel des montants → la phrase de
// « Modifier les attributs » si le bouton est offert, sinon « lecture seule » ; (b) gel
// des montants, écriture modifiable → la phrase des gels (code TVA nommé) ; (c) gel des
// montants, écriture non modifiable → la phrase du bouton s'il est offert, sinon rien.

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_: string, k: string) => String(args[k] ?? ''))
			: fallback
}));

import {
	editPermissionNotice,
	freezeCauseLabel,
	vatReturnFreezeOf,
	vatReturnFreezeRemedy
} from './edit-permission-messages';
import type { EditPermission, FreezeCause, ModificationBlocker } from './journal-entries.types';

const PERMIS = { verdict: 'allowed', cause: null } as const;

const COMPLET: FreezeCause = {
	code: 'ACCOUNT_FROZEN_FULL',
	label: '3000',
	details: { accountId: 9, accountNumber: '3000', through: '2026-03-31' }
};
const MONTANTS: FreezeCause = {
	code: 'ACCOUNT_FROZEN_AMOUNTS',
	label: '1000',
	details: { accountId: 8, accountNumber: '1000', through: '2026-06-30' }
};
const VERROU: FreezeCause = {
	code: 'PERIOD_LOCKED',
	label: '2026-03-31',
	details: { through: '2026-03-31' }
};
const CLOS: FreezeCause = {
	code: 'FISCAL_YEAR_CLOSED',
	label: 'Exercice 2025',
	details: { fiscalYearName: 'Exercice 2025' }
};
const POSTERIEUR: FreezeCause = {
	code: 'LATER_FISCAL_YEAR_CLOSED',
	label: 'Exercice 2027',
	details: { fiscalYearName: 'Exercice 2027' }
};

// Story 84-2 (AC-10) — les deux gels d'un décompte de TVA déposé.
const COMPTEE: FreezeCause = {
	code: 'VAT_RETURN_FROZEN',
	label: null,
	details: { vatReturnId: 11, periodStart: '2026-01-01', periodEnd: '2026-03-31' }
};
const PERIODE: FreezeCause = {
	code: 'VAT_PERIOD_FILED',
	label: null,
	details: { vatReturnId: 11, periodStart: '2026-01-01', periodEnd: '2026-03-31' }
};

function permission(amounts: FreezeCause | null, freezes: FreezeCause[]): EditPermission {
	return {
		amounts: amounts ? { verdict: 'refused', cause: amounts } : PERMIS,
		vatAttributes: PERMIS,
		otherAttributes: PERMIS,
		attachDocument: PERMIS,
		deleteDocument: PERMIS,
		freezes
	};
}

function fiche(
	modifiable: boolean,
	modificationBlockedBy: ModificationBlocker | null,
	editPermission: EditPermission | undefined
) {
	return { modifiable, modificationBlockedBy, editPermission };
}

describe('freezeCauseLabel — une phrase par cause', () => {
	it.each([
		[COMPLET, 'Le compte 3000 est gelé complètement jusqu’au 31.03.2026'],
		[MONTANTS, 'Les montants du compte 1000 sont gelés jusqu’au 30.06.2026'],
		[VERROU, 'La période est verrouillée jusqu’au 31.03.2026'],
		[CLOS, '« Exercice 2025 » est clôturé'],
		[POSTERIEUR, '« Exercice 2027 », postérieur, est clôturé'],
		[COMPTEE, 'Le décompte de TVA déposé du 01.01.2026 au 31.03.2026 compte cette écriture'],
		[PERIODE, 'La période de TVA du 01.01.2026 au 31.03.2026 est déposée']
	] as const)('%o', (cause, attendu) => {
		expect(freezeCauseLabel(cause)).toContain(attendu);
	});

	it('une cause inconnue (bundle périmé) rend une chaîne vide', () => {
		expect(
			freezeCauseLabel({ code: 'AUTRE' as FreezeCause['code'], label: null, details: null })
		).toBe('');
	});
});

describe('editPermissionNotice — ce que les gels ajoutent au motif', () => {
	it('aucun gel sur les montants, ou editPermission absent : rien à dire', () => {
		expect(editPermissionNotice(fiche(true, null, permission(null, [])))).toBeNull();
		expect(editPermissionNotice(fiche(true, null, undefined))).toBeNull();
	});

	it('gel des montants, écriture modifiable : la cause et ce qui reste modifiable', () => {
		const n = editPermissionNotice(fiche(true, null, permission(MONTANTS, [MONTANTS])))!;
		expect(n.cause).toContain('Les montants du compte 1000 sont gelés jusqu’au 30.06.2026');
		expect(n.remaining).toContain(
			'le journal, le libellé, le code TVA et les comptes analytiques restent modifiables'
		);
		expect(n.others).toBeNull();
		// Branche (b) : la même phrase, bouton des attributs offert ou non.
		expect(editPermissionNotice(fiche(true, null, permission(MONTANTS, [MONTANTS])), true)!.remaining).toBe(
			n.remaining
		);
	});

	it.each([COMPTEE, PERIODE])(
		'décompte de TVA déposé (%o), écriture modifiable : ni les montants ni les codes TVA (84-2)',
		(cause) => {
			for (const offert of [false, true]) {
				const n = editPermissionNotice(fiche(true, null, permission(cause, [cause])), offert)!;
				expect(n.cause).toContain('01.01.2026 au 31.03.2026');
				expect(n.remaining).toBe(
					'Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes TVA.'
				);
			}
		}
	);

	it('décompte de TVA déposé, écriture non modifiable : jamais le code TVA corrigeable (84-2)', () => {
		const offert = editPermissionNotice(
			fiche(false, 'OWNED_BY_INVOICE', permission(COMPTEE, [COMPTEE])),
			true
		)!;
		expect(offert.remaining).toContain('ni les montants ni les codes TVA');
		const ferme = editPermissionNotice(
			fiche(false, 'OWNED_BY_INVOICE', permission(COMPTEE, [COMPTEE]))
		)!;
		expect(ferme.remaining).toBe('L’écriture est en lecture seule.');
	});

	it.each(['OWNED_BY_INVOICE', 'ENTRY_LETTERED', 'ENTRY_IS_FX_REVALUATION'] as const)(
		'gel des montants et motif %s qui ferme « Modifier », bouton non offert : la cause, sans rien promettre de modifiable',
		(motif) => {
			const n = editPermissionNotice(fiche(false, motif, permission(MONTANTS, [MONTANTS])))!;
			expect(n.cause).toContain('Les montants du compte 1000 sont gelés');
			expect(n.remaining).toBeNull();
		}
	);

	it('écriture sans code d’une période déposée sous gel des montants : jamais le code TVA corrigeable (84-2, revue P1, L1)', () => {
		const p: EditPermission = {
			...permission(MONTANTS, [PERIODE, MONTANTS]),
			vatAttributes: { verdict: 'refused', cause: PERIODE },
		};
		for (const offert of [false, true]) {
			const n = editPermissionNotice(fiche(true, null, p), offert)!;
			expect(n.cause).toContain('Les montants du compte 1000 sont gelés');
			expect(n.remaining).toBe(
				'Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes TVA.'
			);
		}
	});

	it.each(['OWNED_BY_INVOICE', 'ENTRY_LETTERED'] as const)(
		'gel des montants et motif %s, bouton des attributs offert : la phrase du bouton (C-82-2-32)',
		(motif) => {
			const n = editPermissionNotice(fiche(false, motif, permission(MONTANTS, [MONTANTS])), true)!;
			expect(n.cause).toContain('Les montants du compte 1000 sont gelés');
			expect(n.remaining).toContain('Les montants ne se modifient plus');
			expect(n.remaining).toContain('Modifier les attributs');
		}
	);

	it.each([
		['ACCOUNT_FROZEN_FULL', COMPLET],
		['PERIOD_LOCKED', VERROU],
		['FISCAL_YEAR_CLOSED', CLOS],
		['LATER_FISCAL_YEAR_CLOSED', POSTERIEUR]
	] as const)('motif %s égal à la cause : rien à ajouter (le motif porte le remède)', (motif, cause) => {
		expect(editPermissionNotice(fiche(false, motif, permission(cause, [cause])))).toBeNull();
	});

	it('motif égal à la cause, et un autre gel : seul « Aussi : » s’ajoute', () => {
		const n = editPermissionNotice(
			fiche(false, 'ACCOUNT_FROZEN_FULL', permission(COMPLET, [COMPLET, VERROU]))
		)!;
		expect(n.cause).toBeNull();
		expect(n.remaining).toBeNull();
		expect(n.others).toBe('Aussi : La période est verrouillée jusqu’au 31.03.2026.');
	});

	it('une pièce sous verrou de période, bouton des attributs non offert : en lecture seule', () => {
		const n = editPermissionNotice(fiche(false, 'OWNED_BY_INVOICE', permission(VERROU, [VERROU])))!;
		expect(n.cause).toContain('La période est verrouillée');
		expect(n.remaining).toBe('L’écriture est en lecture seule.');
		expect(n.remaining).not.toContain('tout');
	});

	// Garde de forme seulement : sous verrou, une pièce n'offre plus le bouton (code TVA figé,
	// libellé gardé par la pièce — `line-attributes-offer.ts`, et le test de page « pièce sous
	// verrou : absent »). Si un état futur l'offrait, la phrase ne promettrait pas le code TVA.
	it('garde de forme — une pièce sous verrou de période, bouton offert : jamais le code TVA corrigeable (Epic 84)', () => {
		const n = editPermissionNotice(fiche(false, 'OWNED_BY_INVOICE', permission(VERROU, [VERROU])), true)!;
		expect(n.cause).toContain('La période est verrouillée');
		expect(n.remaining).toBe(
			'Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes TVA.'
		);
		expect(n.remaining).not.toContain('code TVA, base déclarée');
	});

	it('verrou de période en « Aussi », TVA refusée par lui sous gel des montants : ni les codes TVA (Epic 84)', () => {
		const p: EditPermission = {
			...permission(MONTANTS, [VERROU, MONTANTS]),
			amounts: { verdict: 'refused', cause: VERROU },
			vatAttributes: { verdict: 'refused', cause: VERROU },
			otherAttributes: { verdict: 'needsAcknowledgement', cause: VERROU }
		};
		for (const offert of [false, true]) {
			const n = editPermissionNotice(fiche(true, null, p), offert)!;
			expect(n.remaining).toBe(
				'Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes TVA.'
			);
		}
	});

	it('motif égal à la cause, bouton offert : rien de plus (sortie anticipée inchangée)', () => {
		expect(editPermissionNotice(fiche(false, 'PERIOD_LOCKED', permission(VERROU, [VERROU])), true)).toBeNull();
	});
});

// Story 84-4b (AC-15) — le remède d'un gel de TVA : la première cause de TVA de la liste du serveur
// (cause principale ou « Aussi »), avec son `vatReturnId`.
describe('vatReturnFreezeOf — AC-15', () => {
	it('rien sans editPermission, sans gel ou sans cause de TVA', () => {
		expect(vatReturnFreezeOf(undefined)).toBeNull();
		expect(vatReturnFreezeOf(permission(null, []))).toBeNull();
		expect(vatReturnFreezeOf(permission(VERROU, [VERROU, CLOS]))).toBeNull();
	});

	it('cause principale de TVA', () => {
		expect(vatReturnFreezeOf(permission(COMPTEE, [COMPTEE]))).toEqual({ vatReturnId: 11 });
		expect(vatReturnFreezeOf(permission(PERIODE, [PERIODE]))).toEqual({ vatReturnId: 11 });
	});

	it('cause de TVA dans la liste « Aussi », derrière un gel plus strict', () => {
		expect(vatReturnFreezeOf(permission(CLOS, [CLOS, { ...COMPTEE, details: { ...COMPTEE.details, vatReturnId: 21 } }]))).toEqual({
			vatReturnId: 21,
		});
	});

	it('la première dans l’ordre du serveur ; une cause sans identifiant est sautée', () => {
		const sans: FreezeCause = { code: 'VAT_RETURN_FROZEN', label: null, details: null };
		const autre: FreezeCause = { ...PERIODE, details: { ...PERIODE.details, vatReturnId: 33 } };
		expect(vatReturnFreezeOf(permission(sans, [sans, autre, COMPTEE]))).toEqual({ vatReturnId: 33 });
	});

	it('la phrase du remède nomme le décompte de la période et les deux voies', () => {
		const t = vatReturnFreezeRemedy();
		expect(t).toContain('rouvre le décompte déposé de cette période');
		expect(t).toContain('écriture correctrice');
	});
});
