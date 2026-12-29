/**
 * Story 120-7b (#2301) : la liste des imports se parcourt en entier, par pages de cinquante. Elle
 * s'arrêtait au vingtième import sans le dire.
 *
 * À part de `bank-import-page.test.ts`, dont le mock d'`i18nMsg` rend la clé : ici le repli français,
 * ses variables remplacées, pour lire « 120 imports » et la plage.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/api-client')>()),
	apiClient: { get: vi.fn(async () => ({ bankAccounts: [] })) },
}));
const listMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/bank-import/bank-import.api', () => ({
	listBankImports: (...a: unknown[]) => listMock(...a),
}));
vi.mock('$lib/features/bank-import/BankImportUpload.svelte', async () => ({
	default: (await import('./BankImportUploadStub.test.svelte')).default,
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'u', userId: '1' } },
}));

import Page from './+page.svelte';

/** Une page du serveur, réduite à son premier import. */
const lot = (premier: number, total = 120) => ({
	items: [
		{
			id: premier,
			bankAccountId: 1,
			filename: `releve-${premier}.xml`,
			fileHash: `h${premier}`,
			sourceFormat: 'camt053',
			statementId: null,
			periodFrom: '2026-01-01',
			periodTo: '2026-01-31',
			openingBalance: null,
			closingBalance: null,
			transactionCount: 1,
			importedAt: '2026-02-01T10:00:00Z',
		},
	],
	total,
	offset: premier - 1,
	limit: 50,
});
const vide = (total: number) => ({ items: [], total, offset: 0, limit: 50 });
const tid = (id: string) => document.querySelector<HTMLButtonElement>(`[data-testid="${id}"]`);
const texte = () => document.body.textContent ?? '';
const lignes = () =>
	[...document.querySelectorAll<HTMLElement>('[data-testid="bank-import-list-row"]')].map((r) => r.dataset.importId);
const importReussi = () => fireEvent.click(tid('bank-import-upload-stub-success')!);

function retenir() {
	let livrer!: (v: unknown) => void;
	let refuser!: (e: unknown) => void;
	listMock.mockReturnValueOnce(new Promise((ok, ko) => ((livrer = ok), (refuser = ko))));
	return { livrer: (v: unknown) => livrer(v), refuser: (e: unknown) => refuser(e) };
}
async function ouvrir(total = 120) {
	listMock.mockResolvedValueOnce(lot(1, total));
	render(Page);
	await waitFor(() => expect(lignes()).toEqual(['1']));
	await waitFor(() => expect(tid('bank-import-upload')).not.toBeNull());
}
async function pageDeux() {
	listMock.mockResolvedValueOnce(lot(51));
	await fireEvent.click(tid('bank-imports-next')!);
	await waitFor(() => expect(lignes()).toEqual(['51']));
}

beforeEach(() => listMock.mockReset());
afterEach(() => cleanup());

describe('imports bancaires — pages de cinquante (120-7b, #2301)', () => {
	// MUTATION : `listBankImports()` sans argument remis ; `offset` oublié ; `total` ignoré.
	it('120 imports : 1–50, Suivant demande la page 2, la dernière page éteint Suivant', async () => {
		await ouvrir();
		expect(listMock).toHaveBeenCalledTimes(1);
		expect(listMock).toHaveBeenLastCalledWith(undefined, 50, 0);
		expect(tid('bank-imports-count')?.textContent).toBe('120 imports');
		expect(texte()).toContain('1–50 sur 120');
		await pageDeux();
		expect(listMock).toHaveBeenLastCalledWith(undefined, 50, 50);
		listMock.mockResolvedValueOnce(lot(101));
		await fireEvent.click(tid('bank-imports-next')!);
		await waitFor(() => expect(lignes()).toEqual(['101']));
		expect(texte()).toContain('101–120 sur 120');
		expect(tid('bank-imports-next')!.disabled).toBe(true);
	});

	it('un seul import : « 1 import », ni plage ni boutons ; aucun : ni compteur', async () => {
		await ouvrir(1);
		expect(tid('bank-imports-count')?.textContent).toBe('1 import');
		expect(tid('bank-imports-next')).toBeNull();
		cleanup();
		listMock.mockResolvedValueOnce(vide(0));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-empty')).not.toBeNull());
		expect(tid('bank-imports-count')).toBeNull();
	});

	// MUTATION : retirer le jeton de séquence (réponse, puis erreur, dépassées).
	it.each(['réponse', 'erreur'])('une %s en retard n’écrase pas la page demandée ensuite', async (sorte) => {
		await ouvrir();
		const lente = retenir();
		await fireEvent.click(tid('bank-imports-next')!);
		listMock.mockResolvedValueOnce(lot(101));
		await fireEvent.click(tid('bank-imports-next')!);
		await waitFor(() => expect(lignes()).toEqual(['101']));
		if (sorte === 'réponse') lente.livrer(lot(51));
		else lente.refuser(new Error('trop tard'));
		await new Promise((ok) => setTimeout(ok, 0));
		expect(lignes()).toEqual(['101']);
		expect(tid('bank-import-list-load-error')).toBeNull();
	});

	// MUTATION : « Chargement… » à la place de la liste dès que `listLoading` est vrai.
	it('pendant la lecture d’une page, la liste et le bouton qui a le focus restent', async () => {
		await ouvrir();
		const lente = retenir();
		const suivant = tid('bank-imports-next')!;
		suivant.focus();
		await fireEvent.click(suivant);
		expect(lignes()).toEqual(['1']);
		expect(tid('bank-import-list-loading')).toBeNull();
		expect(document.activeElement).toBe(suivant);
		lente.livrer(lot(51));
		await waitFor(() => expect(lignes()).toEqual(['51']));
		expect(document.activeElement).toBe(suivant);
	});

	// MUTATION : *Réessayer* relit la première page.
	it('la page 2 en échec : l’avis à la place de la liste et de la pagination ; Réessayer relit la page 2', async () => {
		await ouvrir();
		listMock.mockRejectedValueOnce(new Error('panne'));
		await fireEvent.click(tid('bank-imports-next')!);
		await waitFor(() => expect(tid('bank-import-list-retry')).not.toBeNull());
		expect(tid('bank-import-list')).toBeNull();
		expect(tid('bank-imports-count')).toBeNull();
		listMock.mockResolvedValueOnce(lot(51));
		await fireEvent.click(tid('bank-import-list-retry')!);
		expect(listMock).toHaveBeenLastCalledWith(undefined, 50, 50);
		await waitFor(() => expect(lignes()).toEqual(['51']));
	});

	// MUTATION : les lignes gardées après un échec (la page 1 sous la plage de la page 2, sans « Chargement… »).
	it('Réessayer après la page 2 en échec montre le chargement, pas les lignes de la page 1', async () => {
		await ouvrir();
		listMock.mockRejectedValueOnce(new Error('panne'));
		await fireEvent.click(tid('bank-imports-next')!);
		await waitFor(() => expect(tid('bank-import-list-retry')).not.toBeNull());
		const lente = retenir();
		await fireEvent.click(tid('bank-import-list-retry')!);
		expect(tid('bank-import-list-loading')).not.toBeNull();
		expect(lignes()).toEqual([]);
		lente.livrer(lot(51));
		await waitFor(() => expect(lignes()).toEqual(['51']));
	});

	// MUTATION : l'import réussi relit la page courante.
	it('un import réussi depuis la page 2 ramène à la première page', async () => {
		await ouvrir();
		await pageDeux();
		listMock.mockResolvedValueOnce(lot(1, 121));
		await importReussi();
		expect(listMock).toHaveBeenLastCalledWith(undefined, 50, 0);
		await waitFor(() => expect(lignes()).toEqual(['1']));
		expect(texte()).toContain('1–50 sur 121');
	});

	// MUTATION : la relecture de la dernière page retirée (« Aucun import bancaire. » sous 50 imports).
	it('une page vidée entre-temps relit la dernière page, sans faux vide', async () => {
		await ouvrir();
		listMock.mockResolvedValueOnce(vide(50)).mockResolvedValueOnce(lot(7, 50));
		await fireEvent.click(tid('bank-imports-next')!);
		await waitFor(() => expect(lignes()).toEqual(['7']));
		expect(listMock).toHaveBeenCalledTimes(3);
		expect(listMock).toHaveBeenLastCalledWith(undefined, 50, 0);
		expect(tid('bank-import-list-empty')).toBeNull();
		expect(tid('bank-imports-count')?.textContent).toBe('50 imports');
		expect(tid('bank-imports-next')).toBeNull();
	});

	// MUTATION : la garde `derniere < off` retirée (boucle de lectures).
	it('une première page vide avec un total non nul ne relit pas sans fin', async () => {
		listMock.mockResolvedValue(vide(3));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-empty')).not.toBeNull());
		await new Promise((ok) => setTimeout(ok, 20));
		expect(listMock).toHaveBeenCalledTimes(1);
	});
});
