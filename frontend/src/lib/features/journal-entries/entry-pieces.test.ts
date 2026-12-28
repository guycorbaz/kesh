// Story 41-5 (#235) — les règles des pièces d'une écriture : classement des refus, contrôle local d'un
// fichier, origine d'une pièce, et les cinq routes du client telles que la 41-4a les documente.
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, f: string, a?: Record<string, string | number>) =>
		f.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(a?.[k] ?? '')),
}));
const client = vi.hoisted(() => ({ get: vi.fn(), post: vi.fn(), delete: vi.fn(), postFormData: vi.fn(), getBlob: vi.fn() }));
vi.mock('$lib/shared/utils/api-client', async () => ({
	apiClient: client,
	isApiError: (await vi.importActual<typeof import('$lib/shared/utils/api-error')>('$lib/shared/utils/api-error')).isApiError,
}));
const triggerDownload = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/download', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/download')>()),
	triggerDownload,
}));

import { checkPieceFile, pieceOriginLabel, pieceRefusalOf } from './entry-pieces';
import {
	ENTRY_PIECE_MAX_BYTES,
	addEntryPiece,
	attachEntryPiece,
	deleteEntryPiece,
	downloadEntryPiece,
	fetchEntryPiece,
	listUnattachedPieces,
} from './entry-pieces.api';

const err = (code: string, status: number) => ({ code, status, message: 'x' });

describe('pieceRefusalOf', () => {
	for (const [code, status, attendu] of [
		['JOURNAL_ENTRY_DOCUMENT_FROZEN', 409, 'frozen'],
		['JOURNAL_ENTRY_DOCUMENT_LIMIT', 409, 'limit'],
		['NOT_FOUND', 404, 'entryGone'],
		['JOURNAL_ENTRY_DOCUMENT_NOT_FOUND', 404, 'pieceGone'],
		['JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED', 409, 'alreadyAttached'],
		['OPTIMISTIC_LOCK_CONFLICT', 409, 'conflict'],
		['UNAUTHORIZED', 401, 'access'],
		['FORBIDDEN', 403, 'access'],
		['JOURNAL_ENTRY_DOCUMENT_TOO_LARGE', 413, 'other'],
		['JOURNAL_ENTRY_DOCUMENT_INVALID', 400, 'other'],
		['INTERNAL_ERROR', 500, 'unknown'],
		['TIMEOUT', 0, 'unknown'],
		['NETWORK_ERROR', 0, 'unknown'],
	] as const) {
		it(`${status} ${code} → ${attendu}`, () => expect(pieceRefusalOf(err(code, status))).toBe(attendu));
	}
	it('une exception ordinaire → unknown', () => expect(pieceRefusalOf(new Error('x'))).toBe('unknown'));
});

describe('checkPieceFile — 10 Mio admis, un octet de plus refusé (M5)', () => {
	it('bornes', () => {
		expect(ENTRY_PIECE_MAX_BYTES).toBe(10_485_760);
		expect(checkPieceFile({ size: 0 })).toBe('empty');
		expect(checkPieceFile({ size: 1 })).toBe('ok');
		expect(checkPieceFile({ size: ENTRY_PIECE_MAX_BYTES })).toBe('ok');
		expect(checkPieceFile({ size: ENTRY_PIECE_MAX_BYTES + 1 })).toBe('tooLarge');
	});
});

it('pieceOriginLabel : numéro, date suisse, libellé', () => {
	expect(pieceOriginLabel({ number: 142, date: '2026-03-15', description: 'Loyer mars' })).toBe(
		'Écriture n° 142 du 15.03.2026, « Loyer mars »',
	);
});

describe('le client des cinq routes (41-4a)', () => {
	beforeEach(() => vi.clearAllMocks());

	it('joindre : un seul champ `file`, nom gardé, sans rejeu, cinq minutes', async () => {
		client.postFormData.mockResolvedValue({ document: {}, duplicate: false });
		await addEntryPiece(7, new File(['a'], 'reçu.pdf'));
		const [url, form, call] = client.postFormData.mock.calls[0];
		expect(url).toBe('/api/v1/journal-entries/7/documents');
		expect([...(form as FormData).keys()]).toEqual(['file']);
		expect(((form as FormData).get('file') as File).name).toBe('reçu.pdf');
		expect(call).toEqual({ retry: false, timeoutMs: 300_000 });
	});

	it('lister, rattacher, effacer, lire', async () => {
		client.get.mockResolvedValue([]);
		await listUnattachedPieces();
		expect(client.get).toHaveBeenCalledWith('/api/v1/journal-entry-documents');
		await attachEntryPiece(3, 9);
		expect(client.post).toHaveBeenCalledWith('/api/v1/journal-entry-documents/3/attach', { journalEntryId: 9 });
		await deleteEntryPiece(3);
		expect(client.delete).toHaveBeenCalledWith('/api/v1/journal-entry-documents/3');
		client.getBlob.mockResolvedValue(new Response('abc'));
		expect((await fetchEntryPiece(3)).size).toBe(3);
		expect(client.getBlob).toHaveBeenCalledWith('/api/v1/journal-entry-documents/3');
	});

	it('télécharger : le nom de l’en-tête, à défaut le nom d’origine', async () => {
		client.getBlob.mockResolvedValue(new Response('abc'));
		await downloadEntryPiece({ id: 3, fileName: 'ticket.txt' });
		expect(triggerDownload.mock.calls[0][1]).toBe('ticket.txt');
		client.getBlob.mockResolvedValue(
			new Response('abc', { headers: { 'Content-Disposition': 'attachment; filename="serveur.txt"' } }),
		);
		await downloadEntryPiece({ id: 3, fileName: 'ticket.txt' });
		expect(triggerDownload.mock.calls[1][1]).toBe('serveur.txt');
	});
});
