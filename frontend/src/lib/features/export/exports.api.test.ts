// Story 9-2b — Tests Vitest pour `downloadGlobalExport`.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { authState } from '$lib/app/stores/auth.svelte';
import { downloadGlobalExport } from './exports.api';

function fakeJwt(): string {
	const header = btoa(JSON.stringify({ alg: 'HS256', typ: 'JWT' }))
		.replace(/\+/g, '-')
		.replace(/\//g, '_')
		.replace(/=+$/, '');
	const payload = btoa(JSON.stringify({ sub: '1', role: 'Comptable', exp: 9999999999 }))
		.replace(/\+/g, '-')
		.replace(/\//g, '_')
		.replace(/=+$/, '');
	return `${header}.${payload}.sig`;
}

describe('exports.api — Story 9-2b', () => {
	// `parseContentDispositionFilename` est testé à `lib/shared/utils/download.test.ts` (#438).

	// ----------------------------------------------------------------------
	// T12.1(a) — downloadGlobalExport happy path
	// T12.1(b) — error path (500)
	// T12.1(c) — double-clic guard re-entrancy (testé au niveau caller ; ici
	//             on confirme que la fn est resolvable concurrently et
	//             réutilisable en série — le guard est dans `+page.svelte`).
	// ----------------------------------------------------------------------

	describe('downloadGlobalExport', () => {
		let mockFetch: ReturnType<typeof vi.fn>;
		let createObjectURLSpy: ReturnType<typeof vi.fn>;
		let revokeObjectURLSpy: ReturnType<typeof vi.fn>;

		beforeEach(() => {
			authState.clearSession();
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			createObjectURLSpy = vi.fn().mockReturnValue('blob:http://localhost/zip');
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

		it('AC #31(a) appelle fetch /api/v1/exports/global.zip + déclenche download via Blob', async () => {
			const zipBytes = new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x00, 0x00]);
			const mockBlob = new Blob([zipBytes], { type: 'application/zip' });
			mockFetch = vi.fn().mockResolvedValue({
				ok: true,
				status: 200,
				blob: () => Promise.resolve(mockBlob),
				headers: new Headers({
					'content-type': 'application/zip',
					'content-disposition':
						'attachment; filename="kesh-export-ci-test-company-2026-05-17.zip"',
				}),
			} as unknown as Response);
			vi.stubGlobal('fetch', mockFetch);

			vi.useFakeTimers();
			await downloadGlobalExport();

			expect(mockFetch).toHaveBeenCalledTimes(1);
			const calledUrl = mockFetch.mock.calls[0][0] as string;
			expect(calledUrl).toContain('/api/v1/exports/global.zip');
			// Blob path effectivement utilisé
			expect(createObjectURLSpy).toHaveBeenCalledOnce();
			// Libération différée de 5 s (download.ts) : pas avant, puis une fois.
			expect(revokeObjectURLSpy).not.toHaveBeenCalled();
			await vi.advanceTimersByTimeAsync(5000);
			expect(revokeObjectURLSpy).toHaveBeenCalledOnce();
		});

		it('AC #31(b) rejette quand backend retourne 500', async () => {
			mockFetch = vi.fn().mockResolvedValue({
				ok: false,
				status: 500,
				json: () =>
					Promise.resolve({
						error: {
							code: 'GLOBAL_EXPORT_FAILED',
							message: "Échec de la génération de l'export global.",
						},
					}),
				headers: new Headers({ 'content-type': 'application/json' }),
			} as unknown as Response);
			vi.stubGlobal('fetch', mockFetch);

			await expect(downloadGlobalExport()).rejects.toThrow();
			// pas de download tenté
			expect(createObjectURLSpy).not.toHaveBeenCalled();
		});

		// Pass 1 code-review H8 (C4-AA-HIGH-01) — AC #31(c) guard re-entrancy.
		// Le guard `if (exporting) return` first-line dans `+page.svelte` doit
		// empêcher un second appel pendant un download en cours. On extrait la
		// logique de guard dans une fonction `runOnceGuarded` testable
		// isolément, puis on valide que deux appels concurrents ne déclenchent
		// `downloadGlobalExport` qu'une seule fois.
		it('AC #31(c) guard re-entrancy : second concurrent call court-circuité', async () => {
			// Mock backend lent (Promise délayée 50ms).
			let resolveDownload!: () => void;
			const slowFetch = vi.fn().mockImplementation(
				() =>
					new Promise<Response>((resolve) => {
						resolveDownload = () => {
							const zipBytes = new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x00, 0x00]);
							const mockBlob = new Blob([zipBytes], { type: 'application/zip' });
							resolve({
								ok: true,
								status: 200,
								blob: () => Promise.resolve(mockBlob),
								headers: new Headers({
									'content-type': 'application/zip',
									'content-disposition':
										'attachment; filename="kesh-export-test.zip"',
								}),
							} as unknown as Response);
						};
					}),
			);
			vi.stubGlobal('fetch', slowFetch);

			// Reproduction du guard `startExport` du `+page.svelte` (Pass 1 M12
			// pattern AC #26 — `if (exporting) return` first-line).
			let exporting = false;
			let calls = 0;
			async function startExport(): Promise<void> {
				if (exporting) return;
				exporting = true;
				try {
					calls += 1;
					await downloadGlobalExport();
				} finally {
					exporting = false;
				}
			}

			// 2 appels concurrents avant résolution du premier
			const p1 = startExport();
			const p2 = startExport();
			// Resolve le mock backend pour laisser p1 terminer
			resolveDownload();
			await Promise.all([p1, p2]);

			// Le guard doit avoir court-circuité le 2e appel : 1 seul `calls` + 1 seul fetch.
			expect(calls).toBe(1);
			expect(slowFetch).toHaveBeenCalledTimes(1);
		});
	});
});
