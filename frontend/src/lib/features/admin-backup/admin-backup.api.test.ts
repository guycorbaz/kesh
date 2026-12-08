// Story 17-3b — Tests Vitest pour `downloadFullExport` (le parseur est testé à `lib/shared/utils/download.test.ts`, #438).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { authState } from '$lib/app/stores/auth.svelte';
import { apiClient, LONG_OPERATION_TIMEOUT_MS } from '$lib/shared/utils/api-client';
import { downloadFullExport } from './admin-backup.api';

describe('admin-backup.api — Story 17-3b', () => {
	describe('downloadFullExport', () => {
		let createObjectURLSpy: ReturnType<typeof vi.fn>;
		let revokeObjectURLSpy: ReturnType<typeof vi.fn>;

		beforeEach(() => {
			authState.clearSession();
			authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 900 });
			createObjectURLSpy = vi.fn().mockReturnValue('blob:http://localhost/keshbackup');
			revokeObjectURLSpy = vi.fn();
			vi.stubGlobal('URL', {
				createObjectURL: createObjectURLSpy,
				revokeObjectURL: revokeObjectURLSpy,
			});
		});

		afterEach(() => {
			vi.useRealTimers();
			vi.unstubAllGlobals();
			authState.clearSession();
		});

		it('appelle GET /api/v1/admin/full-export + déclenche le download via Blob', async () => {
			const zipBytes = new Uint8Array([0x50, 0x4b, 0x03, 0x04]);
			const mockBlob = new Blob([zipBytes], { type: 'application/octet-stream' });
			const mockFetch = vi.fn().mockResolvedValue({
				ok: true,
				status: 200,
				blob: () => Promise.resolve(mockBlob),
				headers: new Headers({
					'content-type': 'application/octet-stream',
					'content-disposition':
						'attachment; filename="kesh-installation-2026-06-09.keshbackup"',
				}),
			} as unknown as Response);
			vi.stubGlobal('fetch', mockFetch);

			vi.useFakeTimers();
			await downloadFullExport();

			expect(mockFetch).toHaveBeenCalledTimes(1);
			expect(mockFetch.mock.calls[0][0] as string).toContain('/api/v1/admin/full-export');
			expect(createObjectURLSpy).toHaveBeenCalledOnce();
			// Libération différée de 5 s (download.ts) : pas avant, puis une fois.
			expect(revokeObjectURLSpy).not.toHaveBeenCalled();
			await vi.advanceTimersByTimeAsync(5000);
			expect(revokeObjectURLSpy).toHaveBeenCalledOnce();
		});

		it('rejette + pas de download si la réponse 200 est vide (0 octet)', async () => {
			const mockFetch = vi.fn().mockResolvedValue({
				ok: true,
				status: 200,
				blob: () => Promise.resolve(new Blob([], { type: 'application/octet-stream' })),
				headers: new Headers({
					'content-type': 'application/octet-stream',
					'content-disposition': 'attachment; filename="kesh-installation.keshbackup"',
				}),
			} as unknown as Response);
			vi.stubGlobal('fetch', mockFetch);

			await expect(downloadFullExport()).rejects.toThrow();
			expect(createObjectURLSpy).not.toHaveBeenCalled();
		});

		it('rejette quand le backend retourne 403 (anti-PAT / non-Admin) — pas de download', async () => {
			const mockFetch = vi.fn().mockResolvedValue({
				ok: false,
				status: 403,
				json: () =>
					Promise.resolve({
						// Story 22-4a (#167) — le backend rend désormais ce code sur les
						// routes d'administration atteintes par une clé API. ⚠️ Cette
						// fixture ne fait qu'illustrer : le test n'asserte que le rejet,
						// donc un code périmé ici ne ferait ROUGIR aucun test. Elle se
						// met à jour à la main, ou elle ment en silence.
						error: { code: 'API_KEY_ADMIN_FORBIDDEN', message: 'Interdit.' },
					}),
				headers: new Headers({ 'content-type': 'application/json' }),
			} as unknown as Response);
			vi.stubGlobal('fetch', mockFetch);

			await expect(downloadFullExport()).rejects.toThrow();
			expect(createObjectURLSpy).not.toHaveBeenCalled();
		});

		// Story 31-1b (AC18) — ce que l'export a omis, lu dans les en-têtes de la 31-1a.
		function reponseAvecEnTetes(entetes: Record<string, string>) {
			return vi.fn().mockResolvedValue({
				ok: true,
				status: 200,
				blob: () => Promise.resolve(new Blob([new Uint8Array([0x50, 0x4b])])),
				headers: new Headers({
					'content-type': 'application/octet-stream',
					'content-disposition': 'attachment; filename="kesh-installation.keshbackup"',
					...entetes,
				}),
			} as unknown as Response);
		}

		it('AC18 : rend le nombre de pièces non incluses et le plafond d’import dépassé', async () => {
			vi.stubGlobal(
				'fetch',
				reponseAvecEnTetes({
					'x-kesh-backup-files': '5',
					'x-kesh-backup-files-not-included': '3',
					'x-kesh-backup-exceeds-import-limit': '2048',
				}),
			);
			await expect(downloadFullExport()).resolves.toEqual({
				filesNotIncluded: 3,
				exceedsImportLimitMib: 2048,
			});
		});

		it('AC18 : en-têtes à zéro / absents (serveur ancien) → rien à signaler', async () => {
			vi.stubGlobal('fetch', reponseAvecEnTetes({ 'x-kesh-backup-files-not-included': '0' }));
			await expect(downloadFullExport()).resolves.toEqual({
				filesNotIncluded: 0,
				exceedsImportLimitMib: null,
			});
			vi.stubGlobal('fetch', reponseAvecEnTetes({}));
			await expect(downloadFullExport()).resolves.toEqual({
				filesNotIncluded: null,
				exceedsImportLimitMib: null,
			});
		});

		it('AC18 : en-tête illisible → ignoré (null), jamais NaN', async () => {
			vi.stubGlobal(
				'fetch',
				reponseAvecEnTetes({
					'x-kesh-backup-files-not-included': 'abc',
					'x-kesh-backup-exceeds-import-limit': '',
				}),
			);
			await expect(downloadFullExport()).resolves.toEqual({
				filesNotIncluded: null,
				exceedsImportLimitMib: null,
			});
		});

		it('AC18b : l’export passe l’option longue, sans rejeu', async () => {
			const espion = vi.spyOn(apiClient, 'getBlob');
			vi.stubGlobal('fetch', reponseAvecEnTetes({}));
			await downloadFullExport();
			expect(espion).toHaveBeenCalledWith('/api/v1/admin/full-export', {
				timeoutMs: LONG_OPERATION_TIMEOUT_MS,
				retry: false,
			});
			espion.mockRestore();
		});
	});
});
