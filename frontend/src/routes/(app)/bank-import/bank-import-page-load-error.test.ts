/**
 * Story 105-5 (#2128) : la page d'import bancaire a deux lectures indépendantes (variante B, décision de Guy
 * du 2026-12-16) : la société (les comptes du formulaire d'envoi) et la liste des imports précédents. Chacune
 * a son avis local, avec son *Réessayer*, qui ne relit que sa propre lecture ; le lien *Saisir un relevé à la
 * main* reste rendu (rôle Comptable ou Administrateur).
 *
 * Fichier neuf, à part de `bank-import-page.test.ts` : le mock d'`i18nMsg` y rend le **repli français**
 * (l'AC2 ne se vérifie pas autrement), au contraire de l'autre fichier qui rend la clé.
 * `BankImportUpload` est remplacé par un stub (même `data-testid`) dont un bouton appelle `onSuccess`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { BankImportResponse } from '$lib/features/bank-import/bank-import.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: vi.fn(),
}));

const companyGet = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/api-client')>()),
	apiClient: { get: (...a: unknown[]) => companyGet(...a) },
}));

const listMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/bank-import/bank-import.api', () => ({
	listBankImports: (...a: unknown[]) => listMock(...a),
	previewBankImport: vi.fn(),
	createBankImport: vi.fn(),
}));

vi.mock('$lib/features/bank-import/BankImportUpload.svelte', async () => ({
	default: (await import('./BankImportUploadStub.test.svelte')).default,
}));

vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return { role: 'Comptable', username: 'u', userId: '1' };
		},
	},
}));

import Page from './+page.svelte';

const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
const imp = (id: number): BankImportResponse => ({
	id,
	bankAccountId: 1,
	filename: `releve-${id}.xml`,
	fileHash: `h${id}`,
	sourceFormat: 'camt053',
	statementId: null,
	periodFrom: '2026-01-01',
	periodTo: '2026-01-31',
	openingBalance: null,
	closingBalance: null,
	transactionCount: 1,
	importedAt: '2026-02-01T10:00:00Z',
});
const liste = (...items: BankImportResponse[]) => ({ items, total: items.length });
const societe = (n = 1) => ({
	company: {},
	bankAccounts: Array.from({ length: n }, (_, i) => ({ id: i + 1, bankName: 'UBS', description: null })),
});

function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const texte = (t: string) => document.body.textContent?.includes(t) ?? false;
const lignes = () =>
	[...document.querySelectorAll<HTMLElement>('[data-testid="bank-import-list-row"]')].map((r) => r.dataset.importId);
const REPLI_SOCIETE = "Les comptes bancaires n'ont pas pu être chargés.";
const REPLI_LISTE = "Les imports précédents n'ont pas pu être chargés.";
const settle = () => new Promise((r) => setTimeout(r, 30));

beforeEach(() => {
	vi.clearAllMocks();
	companyGet.mockReset();
	listMock.mockReset();
});
afterEach(() => cleanup());

describe('import bancaire — erreur de chargement (105-5, #2128) : AC1', () => {
	it('(a) société rejetée, liste résolue : l’avis à la place du formulaire ; la liste et le lien restent', async () => {
		companyGet.mockRejectedValue(apiError('Service indisponible'));
		listMock.mockResolvedValue(liste(imp(1)));
		render(Page);
		await waitFor(() => expect(tid('bank-import-company-load-error')).not.toBeNull());
		const avis = tid('bank-import-company-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('bank-import-company-retry')).not.toBeNull();
		expect(tid('bank-import-upload')).toBeNull();
		await waitFor(() => expect(tid('bank-import-list')).not.toBeNull());
		expect(lignes()).toEqual(['1']);
		expect(tid('bank-import-manual-link')).not.toBeNull();
		expect(tid('bank-import-list-load-error')).toBeNull();
		expect(tid('bank-import-company-loading')).toBeNull();
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('(b) liste rejetée, société résolue : l’avis à la place de la liste ; formulaire et lien restent ; jamais « Chargement… » sans fin', async () => {
		companyGet.mockResolvedValue(societe(2));
		listMock.mockRejectedValue(apiError('Liste indisponible'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		expect(tid('bank-import-list-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('bank-import-list-load-error')!.textContent).toContain('Liste indisponible');
		expect(tid('bank-import-list-retry')).not.toBeNull();
		expect(tid('bank-import-list')).toBeNull();
		expect(tid('bank-import-list-loading')).toBeNull();
		expect(texte('Chargement…')).toBe(false);
		expect(tid('bank-import-upload-stub-accounts')?.textContent).toBe('2');
		expect(tid('bank-import-manual-link')).not.toBeNull();
		expect(tid('bank-import-company-load-error')).toBeNull();
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('(c) les deux rejetées : les deux avis, chacun avec son message, le lien présent', async () => {
		companyGet.mockRejectedValue(apiError('Comptes KO'));
		listMock.mockRejectedValue(apiError('Liste KO'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-company-load-error')).not.toBeNull());
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		expect(tid('bank-import-company-load-error')!.textContent).toContain('Comptes KO');
		expect(tid('bank-import-company-load-error')!.textContent).not.toContain('Liste KO');
		expect(tid('bank-import-list-load-error')!.textContent).toContain('Liste KO');
		expect(tid('bank-import-list-load-error')!.textContent).not.toContain('Comptes KO');
		expect(tid('bank-import-upload')).toBeNull();
		expect(tid('bank-import-list')).toBeNull();
		expect(tid('bank-import-manual-link')).not.toBeNull();
	});
});

describe('import bancaire — AC2 : texte de repli', () => {
	it('société : une Error, ou un message vide, donne le repli de la société', async () => {
		listMock.mockResolvedValue(liste());
		companyGet.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-company-load-error')).not.toBeNull());
		expect(tid('bank-import-company-load-error')!.textContent).toContain(REPLI_SOCIETE);
		expect(tid('bank-import-company-load-error')!.textContent).not.toContain('boom');
		cleanup();
		companyGet.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('bank-import-company-load-error')).not.toBeNull());
		expect(tid('bank-import-company-load-error')!.textContent).toContain(REPLI_SOCIETE);
	});

	it('liste : une Error, ou un message vide, donne le repli de la liste', async () => {
		companyGet.mockResolvedValue(societe());
		listMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		expect(tid('bank-import-list-load-error')!.textContent).toContain(REPLI_LISTE);
		expect(tid('bank-import-list-load-error')!.textContent).not.toContain('boom');
		cleanup();
		listMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		expect(tid('bank-import-list-load-error')!.textContent).toContain(REPLI_LISTE);
	});
});

describe('import bancaire — AC3 : chaque Réessayer relit sa seule lecture', () => {
	it('société : relit companies/current une fois, pas la liste ; succès : le formulaire ; échec : l’avis revient', async () => {
		companyGet.mockRejectedValueOnce(apiError('Panne 1'));
		listMock.mockResolvedValue(liste(imp(1)));
		render(Page);
		await waitFor(() => expect(tid('bank-import-company-retry')).not.toBeNull());
		await waitFor(() => expect(tid('bank-import-list')).not.toBeNull());
		expect(companyGet).toHaveBeenCalledTimes(1);
		expect(listMock).toHaveBeenCalledTimes(1);
		companyGet.mockRejectedValueOnce(apiError('Panne 2'));
		await fireEvent.click(tid('bank-import-company-retry')!);
		await waitFor(() => expect(tid('bank-import-company-load-error')?.textContent).toContain('Panne 2'));
		expect(companyGet).toHaveBeenCalledTimes(2);
		companyGet.mockResolvedValueOnce(societe(3));
		await fireEvent.click(tid('bank-import-company-retry')!);
		await waitFor(() => expect(tid('bank-import-upload')).not.toBeNull());
		expect(tid('bank-import-upload-stub-accounts')!.textContent).toBe('3');
		expect(tid('bank-import-company-load-error')).toBeNull();
		expect(companyGet).toHaveBeenCalledTimes(3);
		expect(companyGet).toHaveBeenLastCalledWith('/api/v1/companies/current');
		expect(listMock).toHaveBeenCalledTimes(1);
	});

	it('liste : relit listBankImports une fois, pas la société ; succès : la liste, ou le vide réel', async () => {
		companyGet.mockResolvedValue(societe());
		listMock.mockRejectedValueOnce(apiError('Panne 1'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-retry')).not.toBeNull());
		expect(listMock).toHaveBeenCalledTimes(1);
		expect(companyGet).toHaveBeenCalledTimes(1);
		listMock.mockRejectedValueOnce(apiError('Panne 2'));
		await fireEvent.click(tid('bank-import-list-retry')!);
		await waitFor(() => expect(tid('bank-import-list-load-error')?.textContent).toContain('Panne 2'));
		expect(listMock).toHaveBeenCalledTimes(2);
		listMock.mockResolvedValueOnce(liste(imp(5)));
		await fireEvent.click(tid('bank-import-list-retry')!);
		await waitFor(() => expect(tid('bank-import-list')).not.toBeNull());
		expect(lignes()).toEqual(['5']);
		expect(tid('bank-import-list-load-error')).toBeNull();
		expect(listMock).toHaveBeenCalledTimes(3);
		expect(listMock).toHaveBeenLastCalledWith(undefined, 50, 0);
		expect(companyGet).toHaveBeenCalledTimes(1);
	});

	it('liste : un Réessayer réussi sur une liste réellement vide montre « Aucun import bancaire. »', async () => {
		companyGet.mockResolvedValue(societe());
		listMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-retry')).not.toBeNull());
		listMock.mockResolvedValueOnce(liste());
		await fireEvent.click(tid('bank-import-list-retry')!);
		await waitFor(() => expect(tid('bank-import-list-empty')).not.toBeNull());
		expect(tid('bank-import-list-load-error')).toBeNull();
	});
});

describe('import bancaire — AC4 : rendu pendant la relecture', () => {
	it('société : le chargement à la place du formulaire ; la liste et le lien inchangés ; une seule lecture', async () => {
		companyGet.mockRejectedValueOnce(apiError('Panne'));
		listMock.mockResolvedValue(liste(imp(1)));
		render(Page);
		await waitFor(() => expect(tid('bank-import-company-retry')).not.toBeNull());
		await waitFor(() => expect(tid('bank-import-list')).not.toBeNull());
		const d = deferred<unknown>();
		companyGet.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('bank-import-company-retry')!);
		await settle();
		expect(tid('bank-import-company-loading')).not.toBeNull();
		expect(tid('bank-import-company-load-error')).toBeNull();
		expect(tid('bank-import-company-retry')).toBeNull();
		expect(tid('bank-import-upload')).toBeNull();
		expect(lignes()).toEqual(['1']);
		expect(tid('bank-import-manual-link')).not.toBeNull();
		expect(companyGet).toHaveBeenCalledTimes(2);
		expect(listMock).toHaveBeenCalledTimes(1);
		d.resolve(societe());
		await waitFor(() => expect(tid('bank-import-upload')).not.toBeNull());
		expect(tid('bank-import-company-loading')).toBeNull();
		expect(companyGet).toHaveBeenCalledTimes(2);
	});

	it('liste : le chargement à la place de la liste ; ni avis, ni vide ; formulaire et lien inchangés', async () => {
		companyGet.mockResolvedValue(societe());
		listMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-retry')).not.toBeNull());
		const d = deferred<unknown>();
		listMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('bank-import-list-retry')!);
		await settle();
		expect(tid('bank-import-list-loading')).not.toBeNull();
		expect(tid('bank-import-list-load-error')).toBeNull();
		expect(tid('bank-import-list-retry')).toBeNull();
		expect(tid('bank-import-list')).toBeNull();
		expect(tid('bank-import-list-empty')).toBeNull();
		expect(tid('bank-import-upload')).not.toBeNull();
		expect(tid('bank-import-manual-link')).not.toBeNull();
		expect(listMock).toHaveBeenCalledTimes(2);
		expect(companyGet).toHaveBeenCalledTimes(1);
		d.resolve(liste(imp(2)));
		await waitFor(() => expect(lignes()).toEqual(['2']));
		expect(tid('bank-import-list-loading')).toBeNull();
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it('au montage, les deux lectures partent ensemble : société en attente, la liste s’affiche', async () => {
		const d = deferred<unknown>();
		companyGet.mockReturnValueOnce(d.promise);
		listMock.mockResolvedValue(liste(imp(1)));
		render(Page);
		await waitFor(() => expect(lignes()).toEqual(['1']));
		expect(tid('bank-import-company-loading')).not.toBeNull();
		expect(tid('bank-import-manual-link')).not.toBeNull();
		d.resolve(societe());
		await waitFor(() => expect(tid('bank-import-upload')).not.toBeNull());
	});
});

describe('import bancaire — AC5 : relecture d’après un import, et jeton', () => {
	async function monte(): Promise<void> {
		companyGet.mockResolvedValue(societe());
		listMock.mockResolvedValueOnce(liste(imp(1)));
		render(Page);
		await waitFor(() => expect(lignes()).toEqual(['1']));
	}
	const importReussi = () => fireEvent.click(tid('bank-import-upload-stub-success')!);

	it('(a) relecture réussie : silencieuse pendant l’attente (la liste reste), puis la liste à jour', async () => {
		await monte();
		const d = deferred<unknown>();
		listMock.mockReturnValueOnce(d.promise);
		await importReussi();
		await settle();
		expect(listMock).toHaveBeenCalledTimes(2);
		expect(tid('bank-import-list-loading')).toBeNull();
		expect(lignes()).toEqual(['1']);
		expect(tid('bank-import-upload')).not.toBeNull();
		d.resolve(liste(imp(1), imp(2)));
		await waitFor(() => expect(lignes()).toEqual(['1', '2']));
		expect(tid('bank-import-list-load-error')).toBeNull();
	});

	it('(b) relecture en échec : l’avis de la liste ; formulaire et lien restent ; Réessayer relit la seule liste', async () => {
		await monte();
		listMock.mockRejectedValueOnce(apiError('Relecture KO'));
		await importReussi();
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		expect(tid('bank-import-list-load-error')!.textContent).toContain('Relecture KO');
		expect(tid('bank-import-list')).toBeNull();
		expect(tid('bank-import-upload')).not.toBeNull();
		expect(tid('bank-import-manual-link')).not.toBeNull();
		expect(tid('bank-import-company-load-error')).toBeNull();
		listMock.mockResolvedValueOnce(liste(imp(1), imp(2)));
		await fireEvent.click(tid('bank-import-list-retry')!);
		await waitFor(() => expect(lignes()).toEqual(['1', '2']));
		expect(listMock).toHaveBeenCalledTimes(3);
		expect(companyGet).toHaveBeenCalledTimes(1);
	});

	it('(c) jeton : la récente réussit, puis l’ancienne échoue : ni avis, la liste de la récente', async () => {
		await monte();
		const a = deferred<unknown>();
		const b = deferred<unknown>();
		listMock.mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise);
		await importReussi();
		await importReussi();
		b.resolve(liste(imp(1), imp(2)));
		await waitFor(() => expect(lignes()).toEqual(['1', '2']));
		a.reject(apiError('Ancienne KO'));
		await settle();
		expect(tid('bank-import-list-load-error')).toBeNull();
		expect(lignes()).toEqual(['1', '2']);
	});

	it('une lecture ancienne ne remplace pas la liste d’une lecture plus récente (d)', async () => {
		await monte();
		const a = deferred<unknown>();
		const b = deferred<unknown>();
		listMock.mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise);
		await importReussi();
		await importReussi();
		b.resolve(liste(imp(1), imp(2)));
		await waitFor(() => expect(lignes()).toEqual(['1', '2']));
		a.resolve(liste(imp(1)));
		await settle();
		expect(lignes()).toEqual(['1', '2']);
		expect(tid('bank-import-list-load-error')).toBeNull();
	});

	it('(e) non-régression : l’ancienne résolue après la récente en échec laisse l’avis', async () => {
		await monte();
		const a = deferred<unknown>();
		const b = deferred<unknown>();
		listMock.mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise);
		await importReussi();
		await importReussi();
		b.reject(apiError('Récente KO'));
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		a.resolve(liste(imp(1), imp(9)));
		await settle();
		expect(tid('bank-import-list-load-error')).not.toBeNull();
	});

	it('(f) un import réussi pendant la lecture du montage : le chargement tient jusqu’à la récente', async () => {
		companyGet.mockResolvedValue(societe());
		const a = deferred<unknown>();
		const b = deferred<unknown>();
		listMock.mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise);
		render(Page);
		await waitFor(() => expect(tid('bank-import-upload')).not.toBeNull());
		expect(tid('bank-import-list-loading')).not.toBeNull();
		await importReussi();
		expect(listMock).toHaveBeenCalledTimes(2);
		// (f1) l'ancienne (montage) se résout d'abord : le chargement reste, ni vide ni liste de A.
		a.resolve(liste());
		await settle();
		expect(tid('bank-import-list-loading')).not.toBeNull();
		expect(tid('bank-import-list-empty')).toBeNull();
		expect(tid('bank-import-list')).toBeNull();
		// (f2) la récente se résout : le chargement est levé, la liste de B.
		b.resolve(liste(imp(3)));
		await waitFor(() => expect(lignes()).toEqual(['3']));
		expect(tid('bank-import-list-loading')).toBeNull();
	});

	it('(g) un import réussi sous l’avis de la liste relit avec « Chargement… », jamais un faux vide', async () => {
		companyGet.mockResolvedValue(societe());
		listMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-load-error')).not.toBeNull());
		const d = deferred<unknown>();
		listMock.mockReturnValueOnce(d.promise);
		await importReussi();
		await settle();
		expect(tid('bank-import-list-loading')).not.toBeNull();
		expect(tid('bank-import-list-empty')).toBeNull();
		expect(tid('bank-import-list-load-error')).toBeNull();
		d.resolve(liste(imp(4)));
		await waitFor(() => expect(lignes()).toEqual(['4']));
	});
});

describe('import bancaire — AC7 : les vides restent des vides', () => {
	it('aucun compte, aucun import : le formulaire sans compte et « Aucun import bancaire. », aucun avis', async () => {
		companyGet.mockResolvedValue({ company: {}, bankAccounts: [] });
		listMock.mockResolvedValue(liste());
		render(Page);
		await waitFor(() => expect(tid('bank-import-list-empty')).not.toBeNull());
		await waitFor(() => expect(tid('bank-import-upload')).not.toBeNull());
		expect(tid('bank-import-upload-stub-accounts')!.textContent).toBe('0');
		expect(tid('bank-import-company-load-error')).toBeNull();
		expect(tid('bank-import-list-load-error')).toBeNull();
	});
});
