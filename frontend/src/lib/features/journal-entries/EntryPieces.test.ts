/**
 * Story 41-5 (#235, AC1 à AC7, AC10, AC16) — le bloc « Pièces justificatives » d'une écriture. Chaque test
 * nomme la mutation de la fiche qu'il attrape (M2 à M8, M14 à M16, M20 à M23).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, f: string, a?: Record<string, string | number>) =>
		f.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(a?.[k] ?? '')),
	i18nLocale: () => 'fr-CH',
}));
const notify = vi.hoisted(() => ({
	notifySuccess: vi.fn(),
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
	notifyError: vi.fn(),
}));
vi.mock('$lib/shared/utils/notify', () => notify);
const listMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/reports/reports.api')>()),
	fetchEntryDocuments: (...a: unknown[]) => listMock(...a),
}));
const api = vi.hoisted(() => ({ addEntryPiece: vi.fn(), deleteEntryPiece: vi.fn(), fetchEntryPiece: vi.fn() }));
vi.mock('./entry-pieces.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('./entry-pieces.api')>()),
	...api,
}));
const fetchInvoicePdf = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/invoices/invoices.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/invoices/invoices.api')>()),
	fetchInvoicePdf,
}));

import EntryPieces from './EntryPieces.svelte';
import { ENTRY_PIECE_MAX_BYTES } from './entry-pieces.api';
import type { EntryDocument } from '$lib/features/reports/reports.types';
import type { EditPermission, FreezeCause, GestureVerdict } from './journal-entries.types';

const OK: GestureVerdict = { verdict: 'allowed', cause: null };
const VERROU: FreezeCause = { code: 'PERIOD_LOCKED', label: null, details: { through: '2026-03-31' } };
const COMPLET: FreezeCause = {
	code: 'ACCOUNT_FROZEN_FULL',
	label: '1000',
	details: { accountNumber: '1000', through: '2026-06-30' },
};
const MONTANTS: FreezeCause = {
	code: 'ACCOUNT_FROZEN_AMOUNTS',
	label: '1000',
	details: { accountNumber: '1000', through: '2026-06-30' },
};
const NON = (cause: FreezeCause): GestureVerdict => ({ verdict: 'refused', cause });
const permission = (attachDocument: GestureVerdict, deleteDocument: GestureVerdict): EditPermission => ({
	amounts: OK,
	vatAttributes: OK,
	otherAttributes: OK,
	attachDocument,
	deleteDocument,
	freezes: [],
});

const piece = (id: number, fileName = 'ticket.pdf'): EntryDocument => ({ kind: 'entryDocument', id, number: null, fileName });
const facture = (pdfStatus = 'frozen'): EntryDocument => ({ kind: 'invoice', id: 4, number: 'F-4', pdfStatus });

const onStale = vi.fn();
const tid = (id: string) => screen.queryByTestId(id) as HTMLElement | null;
const settle = () => new Promise((r) => setTimeout(r, 0));

async function monter(
	documents: EntryDocument[],
	over: { editPermission?: EditPermission | undefined; canWrite?: boolean; entryId?: number } = {},
) {
	listMock.mockResolvedValue(documents);
	const r = render(EntryPieces, {
		props: { entryId: 7, editPermission: permission(OK, OK), canWrite: true, onStale, ...over },
	});
	await waitFor(() => expect(tid('entry-pieces-loading')).toBeNull());
	return r;
}

function fichier(name: string, size = 3): File {
	const f = new File(['abc'], name);
	Object.defineProperty(f, 'size', { value: size });
	return f;
}
async function choisir(...files: File[]) {
	await fireEvent.change(tid('entry-pieces-input')!, { target: { files } });
}
const err = (code: string, status: number, message = `refus ${code}`) => ({ code, status, message });
function differe<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((a, b) => {
		resolve = a;
		reject = b;
	});
	return { promise, resolve, reject };
}
const joint = (duplicate = false) => ({ document: {}, duplicate });

beforeEach(() => {
	api.addEntryPiece.mockResolvedValue(joint());
	api.deleteEntryPiece.mockResolvedValue(undefined);
});
afterEach(() => {
	cleanup();
	vi.resetAllMocks();
});

describe('la liste (AC1, AC2)', () => {
	it('l’ordre du serveur ; une pièce jointe par son nom, jamais son identifiant ; lue pour l’écriture', async () => {
		await monter([facture(), piece(12)]);
		expect(listMock).toHaveBeenCalledWith(7);
		const items = [...tid('entry-pieces-list')!.querySelectorAll('li')].map((li) => li.textContent);
		expect(items[0]).toContain('Facture F-4');
		expect(items[1]).toContain('Pièce jointe — ticket.pdf');
		expect(tid('entry-pieces')!.textContent).not.toContain('#12');
	});

	it('vide : « Aucune pièce justificative. »', async () => {
		await monter([]);
		expect(tid('entry-pieces-none')!.textContent).toContain('Aucune pièce justificative.');
	});

	it('le chargement s’annonce (role="status")', async () => {
		listMock.mockReturnValue(new Promise(() => {}));
		render(EntryPieces, { props: { entryId: 7, editPermission: permission(OK, OK), canWrite: true, onStale } });
		expect(screen.getByRole('status').textContent).toContain('Chargement');
	});

	it('un nom à marque de direction se lit dans l’ordre de ses caractères, sur sa ligne et dans ses boutons (#2284)', async () => {
		await monter([piece(1, 'a\u202Efdp.exe')]);
		expect(tid('entry-pieces-item-entryDocument-1')!.querySelector('span')!.textContent).toBe(
			'Pièce jointe — afdp.exe',
		);
		for (const geste of ['view', 'delete']) {
			const nom = tid(`entry-pieces-${geste}-entryDocument-1`)!.getAttribute('aria-label');
			expect(nom, geste).toContain('afdp.exe');
			expect(nom, geste).not.toContain('\u202E');
		}
	});

	it('échec : le message et « Réessayer », qui relit', async () => {
		listMock.mockRejectedValueOnce(err('X', 500, 'Lecture impossible.'));
		render(EntryPieces, { props: { entryId: 7, editPermission: permission(OK, OK), canWrite: true, onStale } });
		await waitFor(() => expect(tid('entry-pieces-error')?.textContent).toContain('Lecture impossible.'));
		listMock.mockResolvedValue([piece(1)]);
		await fireEvent.click(tid('entry-pieces-retry')!);
		await waitFor(() => expect(tid('entry-pieces-item-entryDocument-1')).toBeTruthy());
	});

	it('Voir : un seul aperçu à la fois ; une facture au PDF non émis n’est pas lue (M20)', async () => {
		api.fetchEntryPiece.mockResolvedValue(new Blob(['x'], { type: 'application/octet-stream' }));
		await monter([facture('notFrozen'), piece(1), piece(2, 'b.txt')]);
		await fireEvent.click(tid('entry-pieces-view-entryDocument-1')!);
		expect(tid('entry-pieces-view-entryDocument-1')!.getAttribute('aria-expanded')).toBe('true');
		await waitFor(() => expect(api.fetchEntryPiece).toHaveBeenCalledWith(1));
		await fireEvent.click(tid('entry-pieces-view-entryDocument-2')!);
		expect(tid('entry-pieces-view-entryDocument-1')!.getAttribute('aria-expanded')).toBe('false');
		expect(screen.getAllByTestId('entry-documents-viewer')).toHaveLength(1);
		await fireEvent.click(tid('entry-pieces-view-invoice-4')!);
		expect(tid('entry-documents-not-issued')).toBeTruthy();
		expect(fetchInvoicePdf).not.toHaveBeenCalled();
		await fireEvent.click(tid('entry-pieces-view-invoice-4')!);
		expect(tid('entry-documents-viewer')).toBeNull();
	});

	it('un fichier altéré : le message du serveur dans l’aperçu', async () => {
		api.fetchEntryPiece.mockRejectedValue(err('JOURNAL_ENTRY_DOCUMENT_GONE', 410, 'Le fichier est absent ou altéré.'));
		await monter([piece(1)]);
		await fireEvent.click(tid('entry-pieces-view-entryDocument-1')!);
		await waitFor(() => expect(tid('entry-documents-viewer')!.textContent).toContain('Le fichier est absent ou altéré.'));
	});
});

describe('boutons et phrases (AC3, AC6, AC7)', () => {
	const joindre = () => tid('entry-pieces-attach') !== null;
	const phrase1 = () => tid('entry-pieces-attach-refused')?.textContent?.trim() ?? null;
	const phrase2 = () => tid('entry-pieces-delete-refused')?.textContent?.trim() ?? null;
	const effacer = () => tid('entry-pieces-delete-entryDocument-1') as HTMLButtonElement | null;
	const P1 = 'On ne peut pas joindre de pièce : Le compte 1000 est gelé complètement jusqu’au 30.06.2026.';
	const P2_VERROU =
		'Une pièce jointe à cette écriture ne peut pas être effacée : La période est verrouillée jusqu’au 31.03.2026.';

	it('tout permis : les deux boutons, aucune phrase', async () => {
		await monter([piece(1)]);
		expect(joindre()).toBe(true);
		expect(effacer()!.disabled).toBe(false);
		expect([phrase1(), phrase2()]).toEqual([null, null]);
	});

	it('joindre permis, effacer refusé : la phrase 2 ; Effacer désactivé et décrit par elle (M2, M21)', async () => {
		await monter([piece(1)], { editPermission: permission(OK, NON(VERROU)) });
		expect(joindre()).toBe(true);
		expect(phrase1()).toBeNull();
		expect(phrase2()).toBe(P2_VERROU);
		expect(effacer()!.disabled).toBe(true);
		expect(effacer()!.getAttribute('aria-describedby')).toBe(tid('entry-pieces-delete-refused')!.id);
	});

	it('joindre permis, effacer refusé, AUCUNE pièce : la phrase 2 est là, avant le premier envoi (M22)', async () => {
		await monter([], { editPermission: permission(OK, NON(VERROU)) });
		expect(joindre()).toBe(true);
		expect(phrase2()).toBe(P2_VERROU);
	});

	it('la phrase 2 suit le verdict, non une liste de gels : cause « gel des montants » (M23)', async () => {
		await monter([piece(1)], { editPermission: permission(OK, NON(MONTANTS)) });
		expect(phrase2()).toContain('Les montants du compte 1000 sont gelés');
		expect(effacer()!.disabled).toBe(true);
	});

	it('les deux refusés : la phrase 1 à la place du bouton ; la phrase 2 seulement avec une pièce jointe', async () => {
		const p = permission(NON(COMPLET), NON(COMPLET));
		await monter([facture()], { editPermission: p });
		expect(joindre()).toBe(false);
		expect(phrase1()).toBe(P1);
		expect(phrase2()).toBeNull();
		cleanup();
		await monter([facture(), piece(1)], { editPermission: p });
		expect(phrase1()).toBe(P1);
		expect(phrase2()).toContain('ne peut pas être effacée : Le compte 1000');
		expect(effacer()!.disabled).toBe(true);
	});

	it('joindre refusé, effacer permis : la phrase 1 seule, Effacer actif', async () => {
		await monter([piece(1)], { editPermission: permission(NON(COMPLET), OK) });
		expect([joindre(), phrase1(), phrase2()]).toEqual([false, P1, null]);
		expect(effacer()!.disabled).toBe(false);
	});

	it('Consultation : la liste et Voir, ni bouton ni phrase', async () => {
		await monter([piece(1)], { canWrite: false, editPermission: permission(NON(COMPLET), NON(COMPLET)) });
		expect(tid('entry-pieces-view-entryDocument-1')).toBeTruthy();
		expect([joindre(), effacer(), phrase1(), phrase2()]).toEqual([false, null, null, null]);
	});

	it('verdicts absents de la réponse (serveur plus ancien) : ni bouton ni phrase', async () => {
		const { attachDocument: _a, deleteDocument: _d, ...ancien } = permission(OK, OK);
		await monter([piece(1)], { editPermission: ancien as EditPermission });
		expect([joindre(), effacer(), phrase1(), phrase2()]).toEqual([false, null, null, null]);
		cleanup();
		await monter([piece(1)], { editPermission: undefined });
		expect([joindre(), effacer()]).toEqual([false, null]);
	});

	it('un justificatif déduit ne s’efface pas (M3)', async () => {
		await monter([facture(), { kind: 'supplierDocument', id: 5, number: null, fileName: 'a.pdf' }]);
		expect(tid('entry-pieces-list')!.textContent).not.toContain('Effacer');
	});

	it('les boutons nomment leur fichier', async () => {
		await monter([piece(1)]);
		expect(tid('entry-pieces-view-entryDocument-1')!.getAttribute('aria-label')).toBe('Voir : Pièce jointe — ticket.pdf');
		expect(effacer()!.getAttribute('aria-label')).toBe('Effacer : ticket.pdf');
	});
});

describe('joindre (AC3, AC4)', () => {
	it('un à un, dans l’ordre, vers l’écriture ; progression ; une seule relecture ; « dont 1 déjà jointe » (M4, M15)', async () => {
		await monter([]);
		const region = tid('entry-pieces-progress')!;
		expect(region.textContent?.trim()).toBe('');
		expect(region.getAttribute('aria-live')).toBe('polite');
		expect(region.hasAttribute('role')).toBe(false);
		const envois = [differe(), differe(), differe()];
		envois.forEach((e) => api.addEntryPiece.mockReturnValueOnce(e.promise));
		await choisir(fichier('a'), fichier('b'), fichier('c'));
		expect(api.addEntryPiece).toHaveBeenCalledTimes(1);
		expect(region.textContent).toContain('Envoi de 1 sur 3');
		expect((tid('entry-pieces-attach') as HTMLButtonElement).disabled).toBe(true);
		envois[0].resolve(joint());
		await waitFor(() => expect(api.addEntryPiece).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(region.textContent).toContain('Envoi de 2 sur 3'));
		envois[1].resolve(joint(true));
		await waitFor(() => expect(api.addEntryPiece).toHaveBeenCalledTimes(3));
		expect(listMock).toHaveBeenCalledTimes(1);
		envois[2].resolve(joint());
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		expect(api.addEntryPiece.mock.calls.map((c) => [c[0], (c[1] as File).name])).toEqual([
			[7, 'a'],
			[7, 'b'],
			[7, 'c'],
		]);
		expect(notify.notifySuccess).toHaveBeenCalledWith('3 pièce(s) jointe(s), dont 1 déjà jointe(s)');
		expect(region.textContent?.trim()).toBe('');
		expect(tid('entry-pieces-progress')).toBe(region);
	});

	it('vide et trop grand refusés sur place, exactement 10 Mio envoyé, les autres partent (M5)', async () => {
		await monter([]);
		await choisir(
			fichier('vide', 0),
			fichier('pile', ENTRY_PIECE_MAX_BYTES),
			fichier('gros', ENTRY_PIECE_MAX_BYTES + 1),
			fichier('petit'),
		);
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('2 pièce(s) jointe(s)'));
		expect(api.addEntryPiece.mock.calls.map((c) => (c[1] as File).name)).toEqual(['pile', 'petit']);
		expect(notify.notifyError.mock.calls.map((c) => c[0])).toEqual([
			'« vide » n’est pas joint : le fichier est vide.',
			'« gros » n’est pas joint : il dépasse la taille maximale de 10 Mio.',
		]);
	});

	it('aucun fichier envoyable : rien ne part, rien ne se relit', async () => {
		await monter([]);
		await choisir(fichier('vide', 0));
		await settle();
		expect(api.addEntryPiece).not.toHaveBeenCalled();
		expect(listMock).toHaveBeenCalledTimes(1);
	});

	// Le tableau des réponses du serveur, colonne « Envoyer » (M6).
	for (const [code, status, stops, relu] of [
		['JOURNAL_ENTRY_DOCUMENT_FROZEN', 409, true, 'page'],
		['NOT_FOUND', 404, true, 'page'],
		['JOURNAL_ENTRY_DOCUMENT_LIMIT', 409, true, 'liste'],
		['FORBIDDEN', 403, true, 'liste'],
		['JOURNAL_ENTRY_DOCUMENT_TOO_LARGE', 413, false, 'liste'],
		['JOURNAL_ENTRY_DOCUMENT_INVALID', 400, false, 'liste'],
	] as const) {
		it(`${code} au deuxième fichier : ${stops ? 'arrêt, le troisième nommé' : 'ce fichier seul est refusé'}, ${relu} relue`, async () => {
			await monter([]);
			api.addEntryPiece.mockResolvedValueOnce(joint()).mockRejectedValueOnce(err(code, status));
			await choisir(fichier('a'), fichier('b'), fichier('c'));
			await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalled());
			expect(api.addEntryPiece).toHaveBeenCalledTimes(stops ? 2 : 3);
			expect(notify.notifySuccess).toHaveBeenCalledWith(stops ? '1 pièce(s) jointe(s)' : '2 pièce(s) jointe(s)');
			expect(notify.notifyError).toHaveBeenCalledWith(
				`« b » n’est pas joint : refus ${code}`,
				stops ? 'Fichiers non envoyés : c' : undefined,
			);
			await settle();
			expect(onStale).toHaveBeenCalledTimes(relu === 'page' ? 1 : 0);
			expect(listMock).toHaveBeenCalledTimes(relu === 'page' ? 1 : 2);
		});
	}

	it('réponse jamais arrivée : les noms à marque de direction se lisent dans l’ordre de leurs caractères (#2284)', async () => {
		await monter([]);
		api.addEntryPiece.mockRejectedValueOnce(err('TIMEOUT', 0));
		await choisir(fichier('a\u202Efdp.exe'), fichier('b\u202Efdp.exe'));
		await waitFor(() => expect(tid('entry-pieces-warning')).toBeTruthy());
		const avis = tid('entry-pieces-warning')!.textContent;
		expect(avis).toContain('« afdp.exe »');
		expect(avis).toContain('Fichiers non envoyés : bfdp.exe');
	});

	for (const e of [err('TIMEOUT', 0), err('INTERNAL_ERROR', 500), new Error('coupure')]) {
		it(`réponse jamais arrivée (${'code' in e ? e.code : e.message}) : arrêt, le dire, liste relue`, async () => {
			await monter([]);
			api.addEntryPiece.mockRejectedValueOnce(e);
			await choisir(fichier('a'), fichier('b'));
			await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
			expect(api.addEntryPiece).toHaveBeenCalledTimes(1);
			await waitFor(() => expect(tid('entry-pieces-warning')).toBeTruthy());
			expect(tid('entry-pieces-warning')!.textContent).toContain('La réponse n’est pas arrivée pour « a »');
			expect(tid('entry-pieces-warning')!.textContent).toContain('Fichiers non envoyés : b');
			expect(notify.notifyWarning).not.toHaveBeenCalled();
			expect(notify.notifyError).not.toHaveBeenCalled();
			expect(notify.notifySuccess).not.toHaveBeenCalled();
		});
	}

	it('l’avis d’une réponse perdue s’efface dès l’envoi suivant, avant sa réponse (41-6, R4)', async () => {
		await monter([]);
		api.addEntryPiece.mockRejectedValueOnce(err('TIMEOUT', 0));
		await choisir(fichier('a'));
		await waitFor(() => expect(tid('entry-pieces-warning')).toBeTruthy());
		await waitFor(() => expect((tid('entry-pieces-attach') as HTMLButtonElement).disabled).toBe(false));
		api.addEntryPiece.mockReturnValueOnce(new Promise(() => {}));
		await choisir(fichier('b'));
		await settle();
		expect(api.addEntryPiece).toHaveBeenCalledTimes(2);
		expect(tid('entry-pieces-warning')).toBeNull();
	});

	it('le focus que le navigateur retire à « Joindre », désactivé, lui revient (41-6, R3)', async () => {
		await monter([]);
		const bouton = tid('entry-pieces-attach')!;
		// jsdom garde le focus d'un bouton désactivé, un navigateur non : le `blur` est rejoué ici.
		api.addEntryPiece.mockImplementationOnce(async () => {
			(document.activeElement as HTMLElement).blur();
			return joint();
		});
		bouton.focus();
		await choisir(fichier('a'));
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalled());
		expect(document.activeElement).toBe(bouton);
	});

	it('401 au premier fichier : message, aucune relecture', async () => {
		await monter([]);
		api.addEntryPiece.mockRejectedValueOnce(err('UNAUTHORIZED', 401));
		await choisir(fichier('a'), fichier('b'));
		await waitFor(() => expect(notify.notifyError).toHaveBeenCalled());
		await settle();
		expect(api.addEntryPiece).toHaveBeenCalledTimes(1);
		expect(listMock).toHaveBeenCalledTimes(1);
	});
});

describe('quitter la page pendant un envoi (AC5)', () => {
	it('démonté : le fichier en cours finit, rien de plus ne part, on le dit, aucune relecture (M7)', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'), fichier('b'), fichier('c'));
		r.unmount();
		premier.resolve(joint());
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('1 pièce(s) jointe(s)'));
		expect(api.addEntryPiece).toHaveBeenCalledTimes(1);
		expect(notify.notifyWarning.mock.calls[0][0]).toContain('L’envoi s’est arrêté');
		expect(notify.notifyWarning.mock.calls[0][1]).toBe('Fichiers non envoyés : b, c');
		expect(listMock).toHaveBeenCalledTimes(1);
		// Revenu à l'écriture : le bloc le dit, une fois.
		const retour = await monter([]);
		expect(tid('entry-pieces-warning')!.textContent).toContain('Fichiers non envoyés : b, c');
		retour.unmount();
		await monter([]);
		expect(tid('entry-pieces-warning')).toBeNull();
	});

	it('remonté avant la fin de l’envoi : le bloc remonté dit les fichiers non partis, sans notification', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'), fichier('b'));
		r.unmount();
		await monter([]);
		premier.resolve(joint());
		await waitFor(() => expect(tid('entry-pieces-warning')?.textContent).toContain('Fichiers non envoyés : b'));
		expect(notify.notifyWarning).not.toHaveBeenCalled();
		// Fermer : l'avis part, le focus va au titre.
		tid('entry-pieces-warning-close')!.focus();
		await fireEvent.click(tid('entry-pieces-warning-close')!);
		expect(tid('entry-pieces-warning')).toBeNull();
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces justificatives' })));
	});

	it('remonté, puis un gel : la page se relit, une fois', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'));
		r.unmount();
		await monter([]);
		premier.reject(err('JOURNAL_ENTRY_DOCUMENT_FROZEN', 409));
		await waitFor(() => expect(onStale).toHaveBeenCalledTimes(1));
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it('démonté puis remonté avant la fin (*Modifier*, *Annuler*) : le bloc remonté relit la liste', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'));
		r.unmount();
		await monter([]);
		expect(listMock).toHaveBeenCalledTimes(2);
		listMock.mockResolvedValue([piece(1)]);
		premier.resolve(joint());
		await waitFor(() => expect(tid('entry-pieces-item-entryDocument-1')).toBeTruthy());
		expect(listMock).toHaveBeenCalledTimes(3);
	});

	it('remonté sur une AUTRE écriture : aucune relecture', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'));
		r.unmount();
		await monter([], { entryId: 8 });
		premier.resolve(joint());
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalled());
		await settle();
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it('démonté, puis un gel : la page n’est pas relue', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'));
		r.unmount();
		premier.reject(err('JOURNAL_ENTRY_DOCUMENT_FROZEN', 409));
		await waitFor(() => expect(notify.notifyError).toHaveBeenCalled());
		expect(onStale).not.toHaveBeenCalled();
	});

	it('l’écriture change sans démontage : les trois fichiers vont à celle du clic (M16)', async () => {
		const r = await monter([]);
		const premier = differe();
		api.addEntryPiece.mockReturnValueOnce(premier.promise);
		await choisir(fichier('a'), fichier('b'), fichier('c'));
		await r.rerender({ entryId: 8 });
		premier.resolve(joint());
		await waitFor(() => expect(api.addEntryPiece).toHaveBeenCalledTimes(3));
		expect(api.addEntryPiece.mock.calls.map((c) => c[0])).toEqual([7, 7, 7]);
	});
});

describe('effacer (AC6, AC10)', () => {
	async function ouvrir() {
		await monter([piece(1)]);
		await fireEvent.click(tid('entry-pieces-delete-entryDocument-1')!);
		await waitFor(() => expect(tid('entry-piece-delete-dialog')).toBeTruthy());
	}

	it('la confirmation nomme le fichier et dit le texte de l’AC6 ; Annuler rend le focus, sans rien effacer', async () => {
		await ouvrir();
		const texte = tid('entry-piece-delete-dialog')!.textContent ?? '';
		expect(texte).toContain('Effacer « ticket.pdf » ?');
		expect(texte).toContain(
			'Kesh ne sait pas distinguer une pièce jointe par erreur d’une vraie pièce : gardez toute pièce qui prouve une écriture. Effacée, elle n’est plus dans Kesh ni dans les prochaines sauvegardes, sauf si le même fichier est joint ailleurs ; le fichier reste sur le disque du serveur et dans les sauvegardes déjà faites.',
		);
		await fireEvent.click(tid('entry-piece-delete-cancel')!);
		await waitFor(() => expect(tid('entry-piece-delete-dialog')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(tid('entry-pieces-delete-entryDocument-1')));
		expect(api.deleteEntryPiece).not.toHaveBeenCalled();
	});

	it('succès : effacée, liste relue, focus sur le titre du bloc', async () => {
		await ouvrir();
		listMock.mockResolvedValue([]);
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(tid('entry-pieces-none')).toBeTruthy());
		expect(api.deleteEntryPiece).toHaveBeenCalledWith(1);
		expect(notify.notifySuccess).toHaveBeenCalledWith('Pièce effacée : ticket.pdf');
		expect(listMock).toHaveBeenCalledTimes(2);
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces justificatives' })));
	});

	it('réponse perdue, puis un effacement réussi : l’avis s’efface (41-6, R4)', async () => {
		await ouvrir();
		api.deleteEntryPiece.mockRejectedValueOnce(err('TIMEOUT', 0));
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(tid('entry-pieces-warning')?.textContent).toContain('est peut-être effacée'));
		await waitFor(() => expect(tid('entry-piece-delete-dialog')).toBeNull());
		await fireEvent.click(tid('entry-pieces-delete-entryDocument-1')!);
		await waitFor(() => expect(tid('entry-piece-delete-confirm')).toBeTruthy());
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('Pièce effacée : ticket.pdf'));
		await waitFor(() => expect(tid('entry-pieces-warning')).toBeNull());
	});

	it('réponse perdue, puis la pièce absente de la liste relue : le focus va au titre du bloc', async () => {
		await ouvrir();
		const relue = differe<unknown>();
		listMock.mockReturnValue(relue.promise);
		api.deleteEntryPiece.mockRejectedValueOnce(err('TIMEOUT', 0));
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(document.activeElement).toBe(tid('entry-pieces-delete-entryDocument-1')));
		relue.resolve([]);
		await waitFor(() => expect(tid('entry-pieces-none')).toBeTruthy());
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces justificatives' })));
	});

	it('réponse perdue, puis relecture en échec : le focus va au titre, et y reste à « Réessayer »', async () => {
		await ouvrir();
		const relue = differe<unknown>();
		listMock.mockReturnValue(relue.promise);
		api.deleteEntryPiece.mockRejectedValueOnce(err('TIMEOUT', 0));
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(document.activeElement).toBe(tid('entry-pieces-delete-entryDocument-1')));
		relue.reject(err('X', 500));
		await waitFor(() => expect(tid('entry-pieces-error')).toBeTruthy());
		const titre = screen.getByRole('heading', { name: 'Pièces justificatives' });
		await waitFor(() => expect(document.activeElement).toBe(titre));
		listMock.mockResolvedValue([]);
		tid('entry-pieces-retry')!.focus();
		await fireEvent.click(tid('entry-pieces-retry')!);
		await waitFor(() => expect(document.activeElement).toBe(titre));
	});

	it('un nom à marque de direction se lit dans l’ordre de ses caractères, au dialogue et dans la notification (#2284)', async () => {
		await monter([piece(1, 'a\u202Efdp.exe')]);
		await fireEvent.click(tid('entry-pieces-delete-entryDocument-1')!);
		await waitFor(() => expect(tid('entry-piece-delete-dialog')!.textContent).toContain('« afdp.exe »'));
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('Pièce effacée : afdp.exe'));
	});

	// Le tableau des réponses du serveur, colonne « Effacer » (M8).
	for (const [code, status, dit, relu] of [
		['JOURNAL_ENTRY_DOCUMENT_FROZEN', 409, 'notifyError', 'page'],
		['JOURNAL_ENTRY_DOCUMENT_NOT_FOUND', 404, 'notifyInfo', 'liste'],
		['OPTIMISTIC_LOCK_CONFLICT', 409, 'notifyError', 'liste'],
		['TIMEOUT', 0, 'avis', 'liste'],
		['INTERNAL_ERROR', 500, 'avis', 'liste'],
		['FORBIDDEN', 403, 'notifyError', 'rien'],
		['VALIDATION_ERROR', 400, 'notifyError', 'rien'],
	] as const) {
		it(`${code} : ${dit}, relu : ${relu}`, async () => {
			await ouvrir();
			api.deleteEntryPiece.mockRejectedValueOnce(err(code, status));
			await fireEvent.click(tid('entry-piece-delete-confirm')!);
			if (dit === 'avis') await waitFor(() => expect(tid('entry-pieces-warning')?.textContent).toContain('« ticket.pdf » est peut-être effacée'));
			else await waitFor(() => expect(notify[dit]).toHaveBeenCalledTimes(1));
			for (const autre of ['notifyError', 'notifyInfo', 'notifyWarning', 'notifySuccess'] as const) {
				if (autre !== dit) expect(notify[autre], autre).not.toHaveBeenCalled();
			}
			await settle();
			expect(onStale).toHaveBeenCalledTimes(relu === 'page' ? 1 : 0);
			expect(listMock).toHaveBeenCalledTimes(relu === 'liste' ? 2 : 1);
			await waitFor(() => expect(tid('entry-piece-delete-dialog')).toBeNull());
		});
	}
});
