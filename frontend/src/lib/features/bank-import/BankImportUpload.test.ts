// Story 27-3 (#626) — tests Vitest de l'écran d'import : l'aperçu se recalcule
// au changement de profil, la confirmation part de l'aperçu affiché (instantané
// + empreinte), le refus 409 BANK_IMPORT_PREVIEW_STALE relance l'aperçu, et les
// libellés de l'écran passent par le catalogue (AC17).
//
// Pattern : mocks AVANT l'import du composant (hoisting Vitest), patron
// `BankProfileForm.test.ts`. Les promesses « retenues » (`deferred`) figent une
// requête en vol pour observer l'état de l'écran pendant ce temps.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';
import { tick } from 'svelte';

// Mode du mock i18n : repli (texte fr) par défaut, ou la CLÉ (V13).
const i18nMode = vi.hoisted(() => ({ keys: false }));

vi.mock('./bank-import.api', () => ({
	previewBankImport: vi.fn(),
	createBankImport: vi.fn(),
}));

vi.mock('./bank-profile.api', () => ({
	listBankProfiles: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Interpole comme le vrai `i18nMsg` : la phrase chiffrée du panneau se contrôle
	// (Story 33-2, revue P1, L-A4).
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) =>
		i18nMode.keys
			? key
			: fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k: string) => String(args?.[k] ?? '')),
}));

import * as api from './bank-import.api';
import * as profileApi from './bank-profile.api';
import BankImportUpload from './BankImportUpload.svelte';
import BankImportList from './BankImportList.svelte';
import type {
	BankImportPreviewResponse,
	BankImportResponse,
	PreviewWarnings,
} from './bank-import.types';
import type { BankProfile } from './bank-profile.types';
import type { ApiError } from '$lib/shared/types/api';
import { pinTimeZone } from '$lib/shared/utils/pin-time-zone.test-helper';
import { expectTableauEspace } from '$lib/shared/utils/colonnes-espacees.test-helper';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

const mockApi = vi.mocked(api);
const mockProfileApi = vi.mocked(profileApi);

const A = 11;
const B = 12;
const C = 13;

function profile(id: number, bankName: string): BankProfile {
	return {
		id,
		bankName,
		filenamePattern: null,
		columnMapping: { date: 0, amount: 1 },
		dateFormat: '%Y-%m-%d',
		decimalSeparator: '.',
		fieldSeparator: ';',
		encoding: null,
		headerRowCount: 1,
		debitSign: 'negative',
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	};
}

const ACCOUNTS = [
	{ id: 1, bankName: 'UBS', description: null, iban: 'CH4431999123000889012' },
	{ id: 2, bankName: 'PostFinance', description: null, iban: 'CH9300762011623852957' },
];

const FILE = new File(['date;montant\n2026-01-01;1.00\n'], 'releve.csv', { type: 'text/csv' });

const fp = (c: string) => c.repeat(64);

type PreviewOpts = {
	tag?: string;
	profileId?: number | null;
	autoMatched?: boolean;
	fingerprint?: string;
	warnings?: Partial<PreviewWarnings>;
	ignored?: number;
	sourceFormat?: string;
	/** Un relevé sans aucune transaction. */
	vide?: boolean;
};

/** Réponse d'aperçu synthétique ; `tag` marque la transaction (`tx-<tag>`). */
function previewResp(o: PreviewOpts = {}): BankImportPreviewResponse {
	const profileId = o.profileId === undefined ? A : o.profileId;
	return {
		fileHash: 'h'.repeat(64),
		filename: 'releve.csv',
		sourceFormat: o.sourceFormat ?? (profileId === null ? 'camt.053.001.04' : 'CSV'),
		selectedStatement: {
			statementId: null,
			accountIban: 'CH4431999123000889012',
			currency: 'CHF',
			periodFrom: '2026-01-01',
			periodTo: '2026-01-31',
			openingBalance: '10.00',
			closingBalance: '11.00',
		},
		ignoredStatements: Array.from({ length: o.ignored ?? 0 }, () => ({
			statementId: null,
			accountIban: 'CH0000000000000000000',
		})),
		warnings: { duplicateLines: [], uncertainLegacyLines: [], ...o.warnings },
		transactions: o.vide ? [] : [
			{
				bookingDate: '2026-01-01',
				valueDate: null,
				amount: '1.00',
				currency: 'CHF',
				reference: null,
				details: `tx-${o.tag ?? 'A'}`,
				counterpartyIban: null,
				counterpartyName: null,
			},
		],
		csvProfileMatch:
			profileId === null
				? undefined
				: { profileId, profileName: `P${profileId}`, autoMatched: o.autoMatched ?? false },
		previewFingerprint: o.fingerprint ?? fp('a'),
	};
}

function apiError(code: string, status: number, details?: Record<string, unknown>): ApiError {
	return { code, status, message: `message ${code}`, details };
}

const DUPLICATE_FILE = {
	duplicateFile: {
		existingImportId: 5,
		existingFilename: 'ancien.csv',
		existingImportedAt: '2026-01-02T00:00:00Z',
	},
};

const SIGN_REFUSAL = apiError('BANK_CSV_AMOUNT_SIGN_MISMATCH', 422, {
	lines: [{ line: 3, code: 'AMOUNT_SIGN_MISMATCH', value: '-1.00', messageI18nKey: 'k' }],
	totalErrors: 1,
	truncated: false,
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

async function flush(): Promise<void> {
	for (let i = 0; i < 3; i++) {
		await new Promise((r) => setTimeout(r, 0));
		await tick();
	}
}

function q(c: HTMLElement, testid: string): HTMLElement | null {
	return c.querySelector(`[data-testid="${testid}"]`);
}

function get<T extends HTMLElement = HTMLElement>(c: HTMLElement, testid: string): T {
	const el = q(c, testid);
	expect(el, testid).not.toBeNull();
	return el as T;
}

async function mount(onSuccess = vi.fn()) {
	const r = render(BankImportUpload, { props: { bankAccounts: ACCOUNTS, onSuccess } });
	await flush(); // onMount : liste des profils
	return { c: r.container, onSuccess };
}

async function chooseAccount(c: HTMLElement, id: number): Promise<void> {
	const s = get<HTMLSelectElement>(c, 'bank-account-select');
	s.value = String(id);
	await fireEvent.change(s);
	await flush();
}

async function chooseProfile(c: HTMLElement, id: number | null): Promise<void> {
	const s = get<HTMLSelectElement>(c, 'bank-profile-select');
	s.value = id === null ? '' : String(id);
	await fireEvent.change(s);
	await flush();
}

/** Dépôt par « cliquer pour parcourir » : `files` posé, puis `change`. */
async function chooseFile(c: HTMLElement, file: File = FILE): Promise<void> {
	const input = get<HTMLInputElement>(c, 'bank-import-file-input');
	Object.defineProperty(input, 'files', { value: [file], configurable: true });
	await fireEvent.change(input);
	await flush();
}

async function confirm(c: HTMLElement): Promise<void> {
	await fireEvent.click(get(c, 'bank-import-confirm'));
	await flush();
}

/** Aperçu affiché pour le profil A (choisi avant le dépôt). */
async function previewWithA(c: HTMLElement, o: PreviewOpts = {}): Promise<void> {
	await chooseAccount(c, 1);
	mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A', profileId: A, ...o }));
	const calls = mockApi.previewBankImport.mock.calls.length;
	await chooseProfile(c, A);
	expect(mockApi.previewBankImport.mock.calls.length, 'aucun fichier : pas d’aperçu').toBe(calls);
	await chooseFile(c);
	// Revue P1, E-4 : le profil choisi AVANT le dépôt part avec le premier aperçu.
	expect(profileFlag(calls), 'profil choisi avant le dépôt').toBe(A);
	expect(q(c, 'bank-import-preview'), 'montage : aperçu A affiché').not.toBeNull();
}

function profileFlag(callIndex: number): number | undefined {
	return mockApi.previewBankImport.mock.calls[callIndex][2]?.bankProfileId;
}

beforeEach(() => {
	mockApi.previewBankImport.mockReset();
	mockApi.createBankImport.mockReset();
	mockProfileApi.listBankProfiles.mockReset();
	mockProfileApi.listBankProfiles.mockResolvedValue({
		items: [profile(A, 'Profil A'), profile(B, 'Profil B'), profile(C, 'Profil C')],
		total: 3,
		page: 1,
		perPage: 50,
	} as never);
});

afterEach(() => {
	cleanup();
	i18nMode.keys = false;
});

describe('BankImportUpload — changer de profil recalcule l’aperçu (Story 27-3)', () => {
	it('V1 — A puis B : aperçu de B, confirmation avec B et son empreinte, aucune annotation « auto-détecté »', async () => {
		const { c } = await mount();
		await previewWithA(c, { fingerprint: fp('a') });
		mockApi.previewBankImport.mockResolvedValueOnce(
			previewResp({ tag: 'B', profileId: B, fingerprint: fp('b') }),
		);
		await chooseProfile(c, B);

		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(2);
		expect(mockApi.previewBankImport.mock.calls[1][0]).toBe(FILE);
		expect(profileFlag(1)).toBe(B);
		const shown = get(c, 'bank-import-preview').textContent ?? '';
		expect(shown).toContain('tx-B');
		expect(shown).not.toContain('tx-A');
		const select = get<HTMLSelectElement>(c, 'bank-profile-select');
		expect(select.textContent).not.toContain('auto-détecté');

		mockApi.createBankImport.mockResolvedValueOnce({ id: 1 } as BankImportResponse);
		await confirm(c);
		expect(mockApi.createBankImport).toHaveBeenCalledTimes(1);
		const [file, account, flags] = mockApi.createBankImport.mock.calls[0];
		expect(file).toBe(FILE);
		expect(account).toBe(1);
		expect(flags?.bankProfileId).toBe(B);
		expect(flags?.previewFingerprint).toBe(fp('b'));
		// Revue de code P2, L1 : ni le changement de profil ni le succès ne relisent la liste.
		expect(mockProfileApi.listBankProfiles, 'aucune relecture hors 409').toHaveBeenCalledTimes(1);
	});

	it('V2 — pendant le recalcul : ni aperçu, ni Confirmer, ni zone de dépôt ; indicateur de recalcul ; sélecteurs actifs', async () => {
		const { c } = await mount();
		await previewWithA(c);
		const pending = deferred<BankImportPreviewResponse>();
		mockApi.previewBankImport.mockReturnValueOnce(pending.promise);
		await chooseProfile(c, B);

		expect(q(c, 'bank-import-preview')).toBeNull();
		expect(q(c, 'bank-import-confirm')).toBeNull();
		expect(q(c, 'bank-import-drop-zone')).toBeNull();
		const loading = get(c, 'bank-import-loading');
		expect(loading.getAttribute('role')).toBe('status');
		expect(loading.textContent?.trim()).toBe('Recalcul de la prévisualisation…');
		expect(get<HTMLSelectElement>(c, 'bank-account-select').disabled).toBe(false);
		expect(get<HTMLSelectElement>(c, 'bank-profile-select').disabled).toBe(false);

		pending.resolve(previewResp({ tag: 'B', profileId: B }));
		await flush();
		expect(q(c, 'bank-import-loading')).toBeNull();
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-B');
	});

	it('V3 — A, B, C rapides, réponses A, C, B : seule la dernière demandée s’affiche', async () => {
		const { c } = await mount();
		await previewWithA(c);
		const dA = deferred<BankImportPreviewResponse>();
		const dB = deferred<BankImportPreviewResponse>();
		const dC = deferred<BankImportPreviewResponse>();
		mockApi.previewBankImport
			.mockReturnValueOnce(dA.promise)
			.mockReturnValueOnce(dB.promise)
			.mockReturnValueOnce(dC.promise);
		await chooseProfile(c, null); // « A » de la course : auto-détection
		await chooseProfile(c, B);
		await chooseProfile(c, C);
		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(4);

		dA.resolve(previewResp({ tag: 'A' }));
		await flush();
		expect(q(c, 'bank-import-loading'), 'réponse périmée A : indicateur allumé').not.toBeNull();
		expect(q(c, 'bank-import-preview')).toBeNull();

		dC.resolve(previewResp({ tag: 'C', profileId: C }));
		await flush();
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-C');
		expect(q(c, 'bank-import-loading')).toBeNull();

		dB.resolve(previewResp({ tag: 'B', profileId: B }));
		await flush();
		const shown = get(c, 'bank-import-preview').textContent ?? '';
		expect(shown).toContain('tx-C');
		expect(shown).not.toContain('tx-B');
	});

	it('V4 — Auto-détection + autoMatched : un seul aperçu, profil présélectionné et annoté', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		mockApi.previewBankImport.mockResolvedValueOnce(
			previewResp({ tag: 'A', profileId: B, autoMatched: true }),
		);
		await chooseFile(c);
		await flush();

		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(1);
		expect(profileFlag(0)).toBeUndefined();
		const select = get<HTMLSelectElement>(c, 'bank-profile-select');
		expect(select.value).toBe(String(B));
		const optionB = select.querySelector(`option[value="${B}"]`);
		expect(optionB?.textContent).toContain('(auto-détecté)');
		const optionA = select.querySelector(`option[value="${A}"]`);
		expect(optionA?.textContent).not.toContain('auto-détecté');

		// Revue P1, E-2 (AC5) : la confirmation envoie le profil RÉSOLU par
		// l'aperçu (B), pas le profil demandé (aucun, Auto-détection).
		mockApi.createBankImport.mockResolvedValueOnce({ id: 1 } as BankImportResponse);
		await confirm(c);
		const flags = mockApi.createBankImport.mock.calls[0][2];
		expect(flags?.bankProfileId).toBe(B);
		expect(flags?.previewFingerprint).toBe(fp('a'));
	});

	it('V5 — aperçu en échec, puis autre profil : relancé avec le même fichier, erreur effacée', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		await chooseProfile(c, B);
		mockApi.previewBankImport.mockRejectedValueOnce(SIGN_REFUSAL);
		await chooseFile(c);
		expect(get(c, 'bank-import-error').getAttribute('data-error-code')).toBe(
			'BANK_CSV_AMOUNT_SIGN_MISMATCH',
		);
		expect(q(c, 'bank-import-preview')).toBeNull();

		const pending = deferred<BankImportPreviewResponse>();
		mockApi.previewBankImport.mockReturnValueOnce(pending.promise);
		await chooseProfile(c, A);
		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(2);
		expect(mockApi.previewBankImport.mock.calls[1][0]).toBe(FILE);
		expect(profileFlag(1)).toBe(A);
		expect(q(c, 'bank-import-error'), 'erreur effacée dès le geste').toBeNull();
		pending.resolve(previewResp({ tag: 'A' }));
		await flush();
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-A');
	});

	it('V7 — case cochée, puis autre profil : la case du nouvel aperçu est décochée', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: DUPLICATE_FILE });
		const box = get<HTMLInputElement>(c, 'confirm-duplicate-file');
		await fireEvent.click(box);
		await flush();
		expect(get<HTMLInputElement>(c, 'confirm-duplicate-file').checked).toBe(true);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);

		mockApi.previewBankImport.mockResolvedValueOnce(
			previewResp({ tag: 'B', profileId: B, warnings: DUPLICATE_FILE }),
		);
		await chooseProfile(c, B);
		expect(get<HTMLInputElement>(c, 'confirm-duplicate-file').checked).toBe(false);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(true);
	});
});

describe('BankImportUpload — séquence, compte et confirmation (Story 27-3)', () => {
	it('V8 — changement de compte pendant un aperçu : indicateur éteint, zone de dépôt, réponse tardive ignorée', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		const pending = deferred<BankImportPreviewResponse>();
		mockApi.previewBankImport.mockReturnValueOnce(pending.promise);
		await chooseFile(c);
		expect(q(c, 'bank-import-loading')).not.toBeNull();

		await chooseAccount(c, 2);
		expect(q(c, 'bank-import-loading')).toBeNull();
		expect(q(c, 'bank-import-drop-zone')).not.toBeNull();

		pending.resolve(previewResp({ tag: 'A' }));
		await flush();
		expect(q(c, 'bank-import-preview')).toBeNull();
		expect(q(c, 'bank-import-error')).toBeNull();
		expect(q(c, 'bank-import-drop-zone')).not.toBeNull();
	});

	it('V8 (variante) — la réponse tardive est un rejet : ni erreur, ni indicateur', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		const pending = deferred<BankImportPreviewResponse>();
		mockApi.previewBankImport.mockReturnValueOnce(pending.promise);
		await chooseFile(c);
		await chooseAccount(c, 2);

		pending.reject(apiError('BANK_CSV_NO_PROFILE_MATCH', 404));
		await flush();
		expect(q(c, 'bank-import-error')).toBeNull();
		expect(q(c, 'bank-import-loading')).toBeNull();
		expect(q(c, 'bank-import-drop-zone')).not.toBeNull();
	});

	it('V9 — confirmation en vol après un recalcul : sélecteurs et Annuler désactivés, « Chargement… »', async () => {
		const { c } = await mount();
		await previewWithA(c);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'B', profileId: B }));
		await chooseProfile(c, B); // previewReason = 'profile'
		const pending = deferred<BankImportResponse>();
		mockApi.createBankImport.mockReturnValueOnce(pending.promise);
		await confirm(c);

		expect(get<HTMLSelectElement>(c, 'bank-account-select').disabled).toBe(true);
		expect(get<HTMLSelectElement>(c, 'bank-profile-select').disabled).toBe(true);
		expect(get<HTMLButtonElement>(c, 'bank-import-cancel').disabled).toBe(true);
		// Revue P1, E-3 : garde anti-double-clic.
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(true);
		expect(get(c, 'bank-import-loading').textContent?.trim()).toBe('Chargement…');

		pending.resolve({ id: 1 } as BankImportResponse);
		await flush();
	});

	it('TA8 (#840, AC-A10) — 409 RECONCILIATION_ACCOUNT_LOCKED : le message s’affiche, rien n’est recalculé', async () => {
		// Depuis la 0.17.2, l'import attend le verrou du compte ; au-delà de
		// 5 s, le serveur rend ce 409. Il prend le chemin d'erreur générique
		// (`setError`), non celui de BANK_IMPORT_PREVIEW_STALE.
		const { c, onSuccess } = await mount();
		await previewWithA(c);
		mockApi.createBankImport.mockRejectedValueOnce(
			apiError('RECONCILIATION_ACCOUNT_LOCKED', 409, { bankAccountId: 1, timeoutSecs: 5 }),
		);
		await confirm(c);

		const alert = get(c, 'bank-import-error');
		expect(alert.getAttribute('data-error-code')).toBe('RECONCILIATION_ACCOUNT_LOCKED');
		expect(alert.textContent).toContain('message RECONCILIATION_ACCOUNT_LOCKED');
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-A');
		expect(mockApi.previewBankImport, 'aucun recalcul sur ce 409').toHaveBeenCalledTimes(1);
		expect(onSuccess).not.toHaveBeenCalled();
	});

	it('V14 — confirmation rejetée autrement qu’en 409 : l’écran n’est pas figé', async () => {
		// Revue P1, E-1 : seule la clause `finally` éteint `isConfirming` sur
		// cette voie.
		const { c, onSuccess } = await mount();
		await previewWithA(c);
		mockApi.createBankImport.mockRejectedValueOnce(apiError('BANK_IMPORT_DUPLICATE_FILE', 422));
		await confirm(c);

		expect(get(c, 'bank-import-error').getAttribute('data-error-code')).toBe(
			'BANK_IMPORT_DUPLICATE_FILE',
		);
		expect(q(c, 'bank-import-loading')).toBeNull();
		expect(get<HTMLSelectElement>(c, 'bank-account-select').disabled).toBe(false);
		expect(get<HTMLSelectElement>(c, 'bank-profile-select').disabled).toBe(false);
		expect(get<HTMLButtonElement>(c, 'bank-import-cancel').disabled).toBe(false);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-A');
		expect(mockApi.previewBankImport, 'aucun recalcul hors 409').toHaveBeenCalledTimes(1);
		// Revue de code P2, L1 : la liste des profils n'est relue qu'après un 409.
		expect(mockProfileApi.listBankProfiles, 'aucune relecture hors 409').toHaveBeenCalledTimes(1);
		expect(onSuccess).not.toHaveBeenCalled();
	});

	it('V10 — CAMT : le sélecteur vaut A, la confirmation part sans bankProfileId (instantané)', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		await chooseProfile(c, A);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'X', profileId: null }));
		await chooseFile(c);
		expect(get<HTMLSelectElement>(c, 'bank-profile-select').value).toBe(String(A));
		mockApi.createBankImport.mockResolvedValueOnce({ id: 1 } as BankImportResponse);
		await confirm(c);
		const flags = mockApi.createBankImport.mock.calls[0][2];
		expect(flags?.bankProfileId).toBeUndefined();
		expect(flags?.previewFingerprint).toBe(fp('a'));
	});

	it('V12 — choisir un fichier vide la valeur de l’input et lance l’aperçu', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp());
		const input = get<HTMLInputElement>(c, 'bank-import-file-input');
		const setValue = vi.fn();
		Object.defineProperty(input, 'value', { set: setValue, get: () => '', configurable: true });
		Object.defineProperty(input, 'files', { value: [FILE], configurable: true });
		await fireEvent.change(input);
		await flush();
		expect(setValue).toHaveBeenCalledWith('');
		expect(mockApi.previewBankImport.mock.calls[0][0]).toBe(FILE);
	});
});

describe('BankImportUpload — refus 409 BANK_IMPORT_PREVIEW_STALE (Story 27-3, AC9)', () => {
	const STALE = apiError('BANK_IMPORT_PREVIEW_STALE', 409);

	/** Aperçu A, Confirmer → 409 ; `arrangeRecompute` prépare la réponse du recalcul. */
	async function staleConfirm(
		c: HTMLElement,
		arrangeRecompute: () => void,
		o: PreviewOpts = {},
	): Promise<void> {
		await previewWithA(c, o);
		mockApi.createBankImport.mockRejectedValueOnce(STALE);
		arrangeRecompute();
		await confirm(c);
	}

	it('V6 — recalcul relancé, avis visible, une seule création, sélecteurs actifs pendant le recalcul', async () => {
		const { c, onSuccess } = await mount();
		const pending = deferred<BankImportPreviewResponse>();
		await staleConfirm(c, () => mockApi.previewBankImport.mockReturnValueOnce(pending.promise));

		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(2);
		expect(mockApi.previewBankImport.mock.calls[1][0]).toBe(FILE);
		expect(mockApi.previewBankImport.mock.calls[1][1]).toBe(1);
		expect(profileFlag(1)).toBe(A);
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		expect(get(c, 'bank-import-preview-recomputed').getAttribute('role')).toBe('status');
		expect(get(c, 'bank-import-loading').textContent?.trim()).toBe(
			'Recalcul de la prévisualisation…',
		);
		expect(get<HTMLSelectElement>(c, 'bank-account-select').disabled).toBe(false);
		expect(get<HTMLSelectElement>(c, 'bank-profile-select').disabled).toBe(false);
		expect(mockApi.createBankImport).toHaveBeenCalledTimes(1);
		expect(onSuccess).not.toHaveBeenCalled();
		expect(q(c, 'bank-import-error')).toBeNull();

		pending.resolve(previewResp({ tag: 'A2' }));
		await flush();
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-A2');
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		expect(mockApi.createBankImport).toHaveBeenCalledTimes(1);
	});

	it('V6 (variante) — le recalcul échoue : l’avis ET l’erreur sont visibles', async () => {
		const { c } = await mount();
		await staleConfirm(c, () => mockApi.previewBankImport.mockRejectedValueOnce(SIGN_REFUSAL));
		await flush();
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		expect(get(c, 'bank-import-error').getAttribute('data-error-code')).toBe(
			'BANK_CSV_AMOUNT_SIGN_MISMATCH',
		);
	});

	it('V6 (variante « cases ») — la voie 409 remet les cases à zéro', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: DUPLICATE_FILE });
		await fireEvent.click(get(c, 'confirm-duplicate-file'));
		await flush();
		expect(get<HTMLInputElement>(c, 'confirm-duplicate-file').checked).toBe(true);
		mockApi.createBankImport.mockRejectedValueOnce(STALE);
		mockApi.previewBankImport.mockResolvedValueOnce(
			previewResp({ tag: 'A2', warnings: DUPLICATE_FILE }),
		);
		await confirm(c);
		expect(mockApi.createBankImport.mock.calls[0][2]?.confirmDuplicateFile).toBe(true);
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-A2');
		expect(get<HTMLInputElement>(c, 'confirm-duplicate-file').checked).toBe(false);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(true);
	});

	it('V6-ter — après un 409, le sélecteur relit la liste des profils', async () => {
		// Revue P1, B-1 (C-27-3-51) : un profil renommé ailleurs n'y garde pas
		// son ancien nom.
		const { c } = await mount();
		expect(mockProfileApi.listBankProfiles).toHaveBeenCalledTimes(1);
		mockProfileApi.listBankProfiles.mockResolvedValueOnce({
			items: [profile(A, 'Profil A renommé'), profile(B, 'Profil B')],
			total: 2,
			page: 1,
			perPage: 50,
		} as never);
		await staleConfirm(c, () =>
			mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A2' })),
		);
		expect(mockProfileApi.listBankProfiles).toHaveBeenCalledTimes(2);
		const select = get<HTMLSelectElement>(c, 'bank-profile-select');
		expect(select.querySelector(`option[value="${A}"]`)?.textContent).toContain('Profil A renommé');
		expect(select.querySelector(`option[value="${C}"]`)).toBeNull();
		// Revue de code P3, MEDIUM-2 : A survit à la relecture, le choix reste A.
		expect(select.value, 'A présent dans la liste relue : choix gardé').toBe(String(A));
	});

	it('V6-ter (variante) — la relecture échoue : la liste en place est gardée', async () => {
		const { c } = await mount();
		mockProfileApi.listBankProfiles.mockRejectedValueOnce(apiError('INTERNAL_ERROR', 500));
		await staleConfirm(c, () =>
			mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A2' })),
		);
		expect(mockProfileApi.listBankProfiles).toHaveBeenCalledTimes(2);
		const select = get<HTMLSelectElement>(c, 'bank-profile-select');
		expect(select.querySelector(`option[value="${C}"]`)?.textContent).toContain('Profil C');
		expect(get(c, 'bank-import-preview').textContent).toContain('tx-A2');
	});

	/** Liste relue au 409 ; `items` remplace la liste du montage. */
	function relistWith(items: BankProfile[]): void {
		mockProfileApi.listBankProfiles.mockResolvedValueOnce({
			items,
			total: items.length,
			page: 1,
			perPage: 50,
		} as never);
	}

	const NO_MATCH = apiError('BANK_CSV_NO_PROFILE_MATCH', 404);

	it('V6-quater — le profil choisi a été supprimé : retour à l’auto-détection, erreur affichée, redépôt sans profil', async () => {
		// Revue de code P2, M1 (C-27-3-57).
		const { c } = await mount();
		relistWith([profile(B, 'Profil B')]);
		await staleConfirm(c, () => mockApi.previewBankImport.mockRejectedValueOnce(NO_MATCH));
		expect(profileFlag(1), 'le recalcul en vol garde son profil').toBe(A);
		const select = get<HTMLSelectElement>(c, 'bank-profile-select');
		expect(select.querySelector(`option[value="${A}"]`)).toBeNull();
		expect(select.value).toBe('');
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		expect(get(c, 'bank-import-error').getAttribute('data-error-code')).toBe(
			'BANK_CSV_NO_PROFILE_MATCH',
		);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'X', profileId: B }));
		await chooseFile(c);
		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(3);
		expect(profileFlag(2), 'redépôt : auto-détection').toBeUndefined();
	});

	it('V6-quater (liste vide) — plus aucun profil : sélecteur absent, redépôt sans profil', async () => {
		const { c } = await mount();
		relistWith([]);
		await staleConfirm(c, () => mockApi.previewBankImport.mockRejectedValueOnce(NO_MATCH));
		expect(q(c, 'bank-profile-select')).toBeNull();
		expect(get(c, 'bank-import-error').getAttribute('data-error-code')).toBe(
			'BANK_CSV_NO_PROFILE_MATCH',
		);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'X', profileId: null }));
		await chooseFile(c);
		expect(mockApi.previewBankImport).toHaveBeenCalledTimes(3);
		expect(profileFlag(2), 'redépôt : auto-détection').toBeUndefined();
	});

	it('V6-quater (séquence) — deux relectures croisées : seule la dernière demandée pose la liste', async () => {
		// Revue de code P2, L4. Revue de code P3, MEDIUM-1 : la relecture périmée
		// ne contient pas A, la récente oui — une remise à `null` placée avant la
		// garde de séquence viderait le choix.
		const { c } = await mount();
		const first = deferred<unknown>();
		const second = deferred<unknown>();
		mockProfileApi.listBankProfiles.mockReturnValueOnce(first.promise as never);
		await staleConfirm(c, () =>
			mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A2' })),
		);
		mockProfileApi.listBankProfiles.mockReturnValueOnce(second.promise as never);
		mockApi.createBankImport.mockRejectedValueOnce(STALE);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A3' }));
		await confirm(c);
		expect(mockProfileApi.listBankProfiles).toHaveBeenCalledTimes(3);
		second.resolve({ items: [profile(A, 'Profil A récent')], total: 1, page: 1, perPage: 50 });
		await flush();
		first.resolve({
			items: [profile(C, 'Profil C')],
			total: 1,
			page: 1,
			perPage: 50,
		});
		await flush();
		const select = get<HTMLSelectElement>(c, 'bank-profile-select');
		expect(select.querySelector(`option[value="${A}"]`)?.textContent).toContain('Profil A récent');
		expect(select.querySelector(`option[value="${C}"]`)).toBeNull();
		expect(select.value, 'la relecture périmée ne vide pas le choix').toBe(String(A));
	});

	it('V6-bis (a) — changer de profil efface l’avis dès le geste', async () => {
		const { c } = await mount();
		await staleConfirm(c, () =>
			mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A2' })),
		);
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		mockApi.previewBankImport.mockReturnValueOnce(deferred<BankImportPreviewResponse>().promise);
		await chooseProfile(c, B);
		expect(q(c, 'bank-import-preview-recomputed')).toBeNull();
	});

	it('V6-bis (b) — cliquer Confirmer efface l’avis dès le clic ; l’indicateur dit « Chargement… »', async () => {
		const { c } = await mount();
		await staleConfirm(c, () =>
			mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A2' })),
		);
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		mockApi.createBankImport.mockReturnValueOnce(deferred<BankImportResponse>().promise);
		await confirm(c);
		expect(q(c, 'bank-import-preview-recomputed')).toBeNull();
		expect(get(c, 'bank-import-loading').textContent?.trim()).toBe('Chargement…');
	});

	it('V6-bis (c) — changer de compte efface l’avis', async () => {
		const { c } = await mount();
		await staleConfirm(c, () =>
			mockApi.previewBankImport.mockResolvedValueOnce(previewResp({ tag: 'A2' })),
		);
		expect(q(c, 'bank-import-preview-recomputed')).not.toBeNull();
		await chooseAccount(c, 2);
		expect(q(c, 'bank-import-preview-recomputed')).toBeNull();
	});
});

describe('BankImportUpload — opération importée autrement par une version antérieure', () => {
	const doublon = (o: object) => ({ duplicateLines: [{ newIndex: 0, existingTransactionId: 9, key: 'k', ...o }] });

	it('dit ce que la base en porte, et que « Importer quand même » la doublerait', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: doublon({ previousReading: { lineCount: 3, amount: '-900.00' } }) });
		expect(get(c, 'previous-reading').textContent?.trim()).toBe('Déjà dans Kesh : 3 lignes, -900.00 au total');
		expect(get(c, 'warning-previous-reading').textContent).toContain('les compterait deux fois');
		expect(get<HTMLInputElement>(c, 'confirm-duplicate-lines-skip').checked).toBe(true);
	});

	it("mène à l'import de la ligne déjà enregistrée, une fois chacun", async () => {
		const liens = (c: HTMLElement, panneau: string) =>
			[...get(c, panneau).querySelectorAll('a')].map((a) => [a.textContent!.trim(), a.getAttribute('href')]);
		const lignes = (ids: (number | undefined)[]) =>
			ids.map((existingImportId, i) => ({ newIndex: i, existingTransactionId: 9 + i, key: 'k', existingImportId }));
		const { c } = await mount();
		await previewWithA(c, {
			warnings: { duplicateLines: lignes([12, 12, 14]), uncertainLegacyLines: lignes([12]) },
		});
		expect(liens(c, 'warning-duplicate-lines')).toEqual([
			["Ouvrir l'import n° 12", '/bank-import/12'],
			["Ouvrir l'import n° 14", '/bank-import/14'],
		]);
		expect(liens(c, 'warning-uncertain-legacy-lines')).toEqual([["Ouvrir l'import n° 12", '/bank-import/12']]);
	});

	it("s'ouvre dans un nouvel onglet : l'aperçu reste (fichier, doublon, ligne ressemblante, écartée)", async () => {
		const ligne = { newIndex: 0, existingTransactionId: 9, key: 'k', existingImportId: 12 };
		const ecartee = { line: 1, state: 'PDNG', date: null, bookingDate: null, amount: null, details: 'x', existingImportId: 12 };
		const { c } = await mount();
		await previewWithA(c, {
			warnings: {
				...DUPLICATE_FILE,
				duplicateLines: [ligne],
				uncertainLegacyLines: [ligne],
				setAsideRows: { rows: [ecartee], total: 1, truncated: false },
			},
		});
		const liens = [...c.querySelectorAll('a[href^="/bank-import/"]')].filter((a) => /\/\d+$/.test(a.getAttribute('href')!));
		expect(liens).toHaveLength(4);
		for (const a of liens) {
			expect([a.getAttribute('target'), a.getAttribute('rel')]).toEqual(['_blank', 'noopener']);
		}
	});

	it('une ligne : le singulier ; un doublon ordinaire : rien', async () => {
		const un = await mount();
		await previewWithA(un.c, { warnings: doublon({ previousReading: { lineCount: 1, amount: '-56.00' } }) });
		expect(get(un.c, 'previous-reading').textContent?.trim()).toBe('Déjà dans Kesh : 1 ligne, -56.00');
		cleanup();
		const { c } = await mount();
		await previewWithA(c, { warnings: doublon({}) });
		expect(q(c, 'previous-reading')).toBeNull();
		expect(q(c, 'warning-previous-reading')).toBeNull();
	});
});

describe('Écran d’import — libellés traduits (Story 27-3, AC17)', () => {
	const KEYS = [
		'bank-import-labels-bank-account-placeholder',
		'bank-import-errors-bank-account-required',
		'bank-import-labels-col-line',
		'bank-import-labels-col-code',
		'bank-import-labels-col-value',
		'bank-import-labels-iban',
		'bank-import-labels-period',
		'bank-import-labels-currency',
		'bank-import-labels-opening-balance',
		'bank-import-labels-closing-balance',
		'bank-import-labels-transaction-count',
		'bank-import-labels-duplicate-col-index',
		'bank-import-labels-duplicate-col-existing-id',
		'bank-import-labels-duplicate-col-key',
		'bank-import-labels-ignored-statements-summary',
		'bank-import-labels-tx-col-date',
		'bank-import-labels-tx-col-amount',
		'bank-import-labels-tx-col-details',
		'bank-import-labels-list-col-imported-at',
		'bank-import-labels-list-col-filename',
		'bank-import-labels-list-col-transactions',
		'common-loading',
		'error-unexpected',
	];
	const FR_TEXTS = [
		'Sélectionner un compte',
		"Sélectionnez d'abord",
		'Ligne',
		'Valeur',
		'Période',
		'Devise',
		'Solde ouverture',
		'Solde clôture',
		'Nombre de transactions',
		'ID existant',
		'Clé',
		'statement(s)',
		'Montant',
		'Détails',
		// Story v016-2b (#816, validation P8, P2) : les en-têtes de la liste valent pour
		// les deux origines — « Date import » → « Enregistré le », « Fichier » → « Relevé ».
		'Enregistré le',
		'Relevé',
		'Erreur inattendue',
		'Chargement',
	];
	// Mots ambigus (un IBAN, une date peuvent les contenir) : cherchés en nœud
	// de texte entier.
	const FR_WHOLE = /> *(Code|IBAN|Ligne|Date|Transactions) *</;

	it('V13 — chaque clé de l’AC17 apparaît, aucun texte fr en dur ne subsiste', async () => {
		i18nMode.keys = true;
		const pages: string[] = [];
		const snap = (c: HTMLElement) => pages.push(c.innerHTML);

		// (a) dépôt sans compte (par glisser-déposer : l'input est désactivé).
		let { c } = await mount();
		await fireEvent.drop(get(c, 'bank-import-drop-zone'), { dataTransfer: { files: [FILE] } });
		await flush();
		expect(get(c, 'bank-import-error').textContent).toContain(
			'bank-import-errors-bank-account-required',
		);
		snap(c);

		// (b) aperçu en vol → common-loading.
		await chooseAccount(c, 1);
		const pending = deferred<BankImportPreviewResponse>();
		mockApi.previewBankImport.mockReturnValueOnce(pending.promise);
		await chooseFile(c);
		expect(get(c, 'bank-import-loading').textContent?.trim()).toBe('common-loading');
		snap(c);
		// (c) aperçu rejeté par une erreur qui n'est pas une ApiError.
		pending.reject(new Error('panne'));
		await flush();
		expect(get(c, 'bank-import-error').textContent).toContain('error-unexpected');
		snap(c);
		cleanup();

		// (c bis) confirmation rejetée de même.
		({ c } = await mount());
		await previewWithA(c);
		mockApi.createBankImport.mockRejectedValueOnce(new Error('panne'));
		await confirm(c);
		expect(get(c, 'bank-import-error').textContent).toContain('error-unexpected');
		cleanup();

		// (d) aperçu avec doublons de lignes, lignes invalides, relevés ignorés.
		({ c } = await mount());
		await previewWithA(c, {
			ignored: 2,
			warnings: {
				duplicateLines: [{ newIndex: 0, existingTransactionId: 9, key: 'k' }],
				invalidLines: {
					lines: [{ line: 4, code: 'INVALID_DATE', value: 'x', messageI18nKey: 'k' }],
					totalErrors: 1,
					truncated: false,
				},
			},
		});
		snap(c);
		cleanup();

		// (e) refus de signe avec lignes.
		({ c } = await mount());
		await chooseAccount(c, 1);
		mockApi.previewBankImport.mockRejectedValueOnce(SIGN_REFUSAL);
		await chooseFile(c);
		expect(q(c, 'bank-import-error-line')).not.toBeNull();
		snap(c);
		cleanup();

		// (f) la liste des imports.
		const list = render(BankImportList, {
			props: {
				imports: [
					{
						id: 1,
						bankAccountId: 1,
						filename: 'a.csv',
						fileHash: 'h',
						sourceFormat: 'CSV',
						statementId: null,
						periodFrom: '2026-01-01',
						periodTo: '2026-01-31',
						openingBalance: null,
						closingBalance: null,
						transactionCount: 3,
						importedAt: '2026-02-01T00:00:00Z',
					},
				],
			},
		});
		snap(list.container);

		const all = pages.join('\n');
		for (const key of KEYS) expect(all, key).toContain(key);
		for (const text of FR_TEXTS) expect(all, text).not.toContain(text);
		expect(all).not.toMatch(FR_WHOLE);
	});
});

// v0172-correctifs (#880, AC-C2) — l'aperçu : période et dates des transactions en forme
// suisse ; l'horodatage du relevé déjà importé (UTC, avec `Z`) à l'heure de Zurich.
describe('BankImportUpload — dates de l’aperçu en forme suisse (v0172, #880)', () => {
	pinTimeZone('UTC');

	it('période 01.01.2026 → 31.01.2026, transaction 01.01.2026, déjà importé le 02.01.2026 01:00 ; aucune date ISO', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: DUPLICATE_FILE });
		const text = get(c, 'bank-import-preview').textContent ?? '';
		expect(text).toContain('01.01.2026 → 31.01.2026');
		expect(get(c, 'preview-tx-row').textContent).toContain('01.01.2026');
		expect(c.textContent).toContain('02.01.2026 01:00');
		expect(c.textContent).not.toMatch(/2026-0\d-\d{2}/);
	});
});

// #2372 — opérations annulées, refusées ou en attente.
describe('BankImportUpload — opérations écartées', () => {
	const aside = (n: number, truncated = false) => ({
		setAsideRows: {
			rows: Array.from({ length: n }, (_, i) => ({
				line: i + 3,
				state: 'PENDING',
				date: null,
				bookingDate: null,
				amount: '-80.00',
				details: 'Hôtel',
			})),
			total: truncated ? n + 5 : n,
			truncated,
		},
	});

	it('une opération : ligne, état, montant ; Confirmer reste actif', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: aside(1) });
		expect(get(c, 'warning-set-aside-rows').textContent).toContain('1 opération annulée');
		const cells = [...get(c, 'warning-set-aside-row').querySelectorAll('td')].map((td) => td.textContent!.trim());
		expect(cells).toEqual(['3', 'PENDING', '—', '-80.00', 'Hôtel']);
		expect(get(c, 'warning-set-aside-rows').querySelector('th')!.textContent!.trim()).toBe('Ligne');
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('la date en forme suisse ; illisible, telle quelle', async () => {
		const { c } = await mount();
		const warnings = aside(2);
		Object.assign(warnings.setAsideRows.rows[0], { date: '2026-08-04', bookingDate: '2026-08-04' });
		Object.assign(warnings.setAsideRows.rows[1], { date: 'bientôt' });
		await previewWithA(c, { warnings });
		const rows = [...c.querySelectorAll('[data-testid="warning-set-aside-row"]')];
		expect(rows.map((r) => r.querySelectorAll('td')[2].textContent)).toEqual(['04.08.2026', 'bientôt']);
		expect(q(c, 'warning-set-aside-existing')).toBeNull();
	});

	it('deux opérations au même numéro de ligne (fins de ligne CR seules) : les deux paraissent', async () => {
		const { c } = await mount();
		const warnings = aside(2);
		for (const row of warnings.setAsideRows.rows) row.line = 1;
		await previewWithA(c, { warnings });
		expect(c.querySelectorAll('[data-testid="warning-set-aside-row"]')).toHaveLength(2);
	});

	it('déjà importées : le dit, mène à chaque import une fois, ne bloque pas', async () => {
		const { c } = await mount();
		const warnings = aside(3);
		for (const [i, existingImportId] of [7, 7].entries())
			Object.assign(warnings.setAsideRows.rows[i], { existingImportId });
		await previewWithA(c, { warnings });
		const panel = get(c, 'warning-set-aside-existing');
		expect(panel.textContent).toContain('2 de ces opérations semblent déjà dans Kesh');
		expect([...panel.querySelectorAll('a')].map((a) => a.getAttribute('href'))).toEqual(['/bank-import/7']);
		const marks = [...c.querySelectorAll('[data-testid="warning-set-aside-row"]')].map((r) =>
			r.textContent!.includes('semble déjà importée'),
		);
		expect(marks).toEqual([true, true, false]);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('déjà importées, CAMT.053 : un groupe de deux lignes compte pour une écriture', async () => {
		const { c } = await mount();
		const warnings = aside(2);
		for (const row of warnings.setAsideRows.rows) Object.assign(row, { line: 1, existingImportId: 7 });
		await previewWithA(c, { sourceFormat: 'CAMT053_V04', warnings });
		expect(get(c, 'warning-set-aside-existing').textContent).toContain('1 de ces opérations semble');
	});

	it('une colonne d’état non lue : le panneau la nomme et ne bloque pas', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: { unreadStateColumns: [{ index: 3, title: 'State' }] } });
		const panel = get(c, 'warning-unread-state-columns');
		expect(panel.textContent).toContain('Kesh ne les écartera pas');
		expect(panel.querySelector('li')!.textContent).toContain('(colonne 3)');
		expect(get(c, 'warning-unread-state-columns-profile').getAttribute('href')).toBe(
			`/bank-import/profiles/${A}`,
		);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('liste tronquée : le total compte tout', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: aside(2, true) });
		const texte = get(c, 'warning-set-aside-rows').textContent;
		expect(texte).toContain('7 opérations annulées');
		expect(texte).toContain('Les 2 premières');
	});

	it('CAMT.053, liste tronquée : des écritures, non leurs lignes', async () => {
		const { c } = await mount();
		const warnings = aside(4, true);
		for (const [i, line] of [1, 2, 2, 2].entries()) warnings.setAsideRows.rows[i].line = line;
		await previewWithA(c, { sourceFormat: 'CAMT053_V08', warnings });
		expect(get(c, 'warning-set-aside-rows').textContent).toContain('Les 2 premières');
	});

	it('CAMT.053 : l’état en clair, et un relevé sans écriture comptabilisée s’importe', async () => {
		const { c } = await mount();
		const warnings = aside(4);
		for (const [i, state] of ['PDNG', 'INFO', 'FUTR', 'Propre'].entries()) warnings.setAsideRows.rows[i].state = state;
		await previewWithA(c, { sourceFormat: 'CAMT053_V08', vide: true, warnings });
		expect(get(c, 'warning-set-aside-rows').textContent).toContain("4 écritures que la banque n'a pas comptabilisées");
		const periode = [...get(c, 'bank-import-preview').querySelectorAll('dt')].find((t) => t.textContent === 'Période');
		expect(periode!.nextElementSibling!.textContent!.trim()).toMatch(/^\d\d\.\d\d\.\d{4} → \d\d\.\d\d\.\d{4}$/);
		expect(get(c, 'warning-set-aside-rows').querySelector('th')!.textContent!.trim()).toBe('Écriture n°');
		const etats = [...c.querySelectorAll('[data-testid="warning-set-aside-row"]')].map((l) =>
			l.querySelectorAll('td')[1].textContent!.trim(),
		);
		expect(etats).toEqual(['En attente', 'Pour information', 'À venir', 'Propre']);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
		mockApi.createBankImport.mockResolvedValueOnce({
			id: 9,
			setAsideCount: 1,
			sourceFormat: 'CAMT053_V08',
		} as BankImportResponse);
		await fireEvent.click(get(c, 'bank-import-confirm'));
		await vi.waitFor(() =>
			expect(get(c, 'bank-import-set-aside-done').textContent).toContain('1 écriture non comptabilisée'),
		);
	});

	it('après l’import, le compte rendu dit combien ; un nouveau fichier l’efface', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: aside(2) });
		mockApi.createBankImport.mockResolvedValueOnce({ id: 9, setAsideCount: 2 } as BankImportResponse);
		await fireEvent.click(get(c, 'bank-import-confirm'));
		await vi.waitFor(() =>
			expect(get(c, 'bank-import-set-aside-done').textContent).toContain('2 opérations annulées'),
		);
		mockApi.previewBankImport.mockResolvedValueOnce(previewResp());
		await chooseFile(c);
		expect(q(c, 'bank-import-set-aside-done')).toBeNull();
	});

	it('tout est écarté : Confirmer inactif, pas de période', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		const vide = previewResp({ warnings: aside(1) });
		vide.transactions = [];
		vide.selectedStatement.periodFrom = '-262143-01-01';
		mockApi.previewBankImport.mockResolvedValueOnce(vide);
		await chooseFile(c);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(true);
		expect(get(c, 'bank-import-preview').textContent).not.toContain('262143');
	});
});

// Story 33-2 (#915, AC-F3) — le panneau des lignes incertaines : phrase au singulier
// ou au pluriel, tableau, et aucun obstacle à la confirmation.
describe('BankImportUpload — lignes incertaines (Story 33-2)', () => {
	const uncertain = (n: number) => ({
		uncertainLegacyLines: Array.from({ length: n }, (_, i) => ({
			newIndex: i,
			existingTransactionId: 40 + i,
		})),
	});

	it('une ligne : le singulier, une rangée, Confirmer reste actif', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: uncertain(1) });
		const panel = get(c, 'warning-uncertain-legacy-lines');
		expect(panel.textContent).toContain('1 ligne ressemble');
		expect(panel.textContent).toContain('Kesh l\'importe');
		const rows = panel.querySelectorAll('[data-testid="warning-uncertain-legacy-lines-row"]');
		expect(rows.length).toBe(1);
		// Revue P1 (B7, E-10) — le rang part de 1, et la ligne se dit : date, montant, détails.
		const cells = [...rows[0].querySelectorAll('td')].map((td) => td.textContent);
		expect(cells).toEqual(['1', '01.01.2026', '1.00 CHF', 'tx-A', '40']);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('deux lignes : le pluriel, deux rangées, Confirmer reste actif', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: uncertain(2) });
		const panel = get(c, 'warning-uncertain-legacy-lines');
		expect(panel.textContent).toContain('2 lignes ressemblent');
		expect(panel.querySelectorAll('[data-testid="warning-uncertain-legacy-lines-row"]').length).toBe(2);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('liste vide : aucun panneau', async () => {
		const { c } = await mount();
		await previewWithA(c);
		expect(q(c, 'warning-uncertain-legacy-lines')).toBeNull();
	});

	// Revue P2 (L3) — les deux panneaux voisins numérotent de la même façon.
	it('le panneau des doublons numérote lui aussi à partir de 1', async () => {
		const { c } = await mount();
		await previewWithA(c, {
			warnings: { duplicateLines: [{ newIndex: 0, existingTransactionId: 9, key: 'k' }] },
		});
		const row = get(c, 'warning-duplicate-lines-row');
		expect(row.querySelector('td')?.textContent).toBe('1');
	});
});

// Story 34-11a1 (#972, AC-6) — l'écran n'offre pas le CAMT pour un compte sans IBAN :
// le champ fichier n'accepte que le CSV, et la zone de dépôt le dit.
describe('BankImportUpload — compte sans IBAN', () => {
	it('un compte sans IBAN n’accepte que le CSV ; un compte avec IBAN garde le XML', async () => {
		const comptes = [
			...ACCOUNTS,
			{ id: 3, bankName: 'Visa', description: null, iban: null, cardLast4: '1234' },
		];
		const r = render(BankImportUpload, { props: { bankAccounts: comptes, onSuccess: vi.fn() } });
		await flush();
		const c = r.container;
		const option = Array.from(c.querySelectorAll('#bank-account-select option')).find(
			(o) => o.getAttribute('value') === '3',
		);
		// Revue P2 (B3) : l'espace insécable par son code, jamais en littéral invisible.
		expect(option?.textContent?.trim()).toBe(`Visa (••••${String.fromCharCode(0xa0)}1234)`);

		// Revue P1 (B3) — avant tout choix, le texte et le filtre génériques.
		expect(get(c, 'bank-import-drop-zone-text').textContent).toContain('CAMT.053 ou CSV');
		expect(get<HTMLInputElement>(c, 'bank-import-file-input').accept).toContain('.xml');

		await chooseAccount(c, 1);
		expect(get<HTMLInputElement>(c, 'bank-import-file-input').accept).toContain('.xml');

		await chooseAccount(c, 3);
		const accept = get<HTMLInputElement>(c, 'bank-import-file-input').accept;
		expect(accept).not.toContain('.xml');
		expect(accept).toContain('.csv');
		expect(get(c, 'bank-import-drop-zone-text').textContent).toContain("n'a pas d'IBAN");
	});

	// Story 34-11a2 (point hérité E6 de la revue P1 de la 34-11a1) — `accept` ne filtre
	// pas un glisser-déposer : un `.xml` déposé sur un compte sans IBAN part au serveur,
	// dont le refus `422 BANK_IMPORT_CAMT_NEEDS_IBAN` s'affiche.
	it('un .xml déposé sur un compte sans IBAN affiche le refus du serveur', async () => {
		const comptes = [
			...ACCOUNTS,
			{ id: 3, bankName: 'Visa', description: null, iban: null, cardLast4: '1234' },
		];
		const r = render(BankImportUpload, { props: { bankAccounts: comptes, onSuccess: vi.fn() } });
		await flush();
		const c = r.container;
		await chooseAccount(c, 3);
		mockApi.previewBankImport.mockRejectedValueOnce(
			apiError('BANK_IMPORT_CAMT_NEEDS_IBAN', 422, { bankAccountId: 3 }),
		);
		const xml = new File(['<Document/>'], 'releve.xml', { type: 'application/xml' });
		await fireEvent.drop(get(c, 'bank-import-drop-zone'), { dataTransfer: { files: [xml] } });
		await flush();
		expect(mockApi.previewBankImport).toHaveBeenCalled();
		expect(get(c, 'bank-import-error').textContent).toContain(
			'message BANK_IMPORT_CAMT_NEEDS_IBAN',
		);
	});

	// Revue P1 (B4) — l'aperçu CSV d'un compte sans IBAN : `accountIban: null` s'affiche
	// en tiret, jamais en case vide ni en « null ».
	it('l’aperçu d’un compte sans IBAN affiche un tiret à la place de l’IBAN', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		const reponse = previewResp({ tag: 'A', profileId: A });
		reponse.selectedStatement.accountIban = null;
		mockApi.previewBankImport.mockResolvedValueOnce(reponse);
		await chooseProfile(c, A);
		await chooseFile(c);
		expect(get(c, 'preview-iban').textContent?.trim()).toBe('—');
	});
});

// Story 38-11d (AC-1) — un compte de prestataire (PayPal) n'importe pas de relevé
// bancaire : il n'est pas offert au sélecteur.
describe('BankImportUpload — compte de prestataire', () => {
	it('un compte PayPal n’est pas proposé ; les autres le restent', async () => {
		const comptes = [
			...ACCOUNTS,
			{ id: 4, bankName: 'PayPal', description: null, iban: null, provider: 'paypal' },
		];
		const r = render(BankImportUpload, { props: { bankAccounts: comptes, onSuccess: vi.fn() } });
		await flush();
		const values = Array.from(r.container.querySelectorAll('#bank-account-select option')).map((o) =>
			o.getAttribute('value'),
		);
		expect(values).not.toContain('4');
		expect(values).toContain('1');
	});

	// Story 40-7d (AC-1) — de même un compte Stripe ou Wise (`withoutProviders`, 38-11d).
	it.each(['stripe', 'wise'])('un compte %s n’est pas proposé ; les autres le restent', async (provider) => {
		const comptes = [...ACCOUNTS, { id: 4, bankName: provider, description: null, iban: null, provider }];
		const r = render(BankImportUpload, { props: { bankAccounts: comptes, onSuccess: vi.fn() } });
		await flush();
		const values = Array.from(r.container.querySelectorAll('#bank-account-select option')).map((o) =>
			o.getAttribute('value'),
		);
		expect(values).not.toContain('4');
		expect(values).toContain('1');
	});
});

// Story 58-5 (#933) — l'espacement des colonnes des cinq tableaux de l'écran : chaque colonne
// sauf la dernière porte `pr-4`, en-tête et cellules (Tailwind remet `padding` à zéro : « 100.00 CHF »
// touchait son libellé). Chaque tableau a sa mutation, jouée seule : `pr-4` retiré du `td` de la
// deuxième colonne (`:503`, `:604`, `:680`, `:730`, `:868`), du `th` de la deuxième colonne (les
// quatre premiers), du `th` Montant (`:872`) et du `td` Montant (`:880`) de l'aperçu.
// `expectTableauEspace` exige d'abord une rangée rendue (une assertion vraie à vide ne prouve rien).
describe('BankImportUpload — espacement des colonnes (Story 58-5, #933)', () => {
	it('aperçu principal : Date, Montant portent pr-4', async () => {
		const { c } = await mount();
		await previewWithA(c);
		expectTableauEspace(get(c, 'preview-tx-table'), 'aperçu principal');
	});

	it('refus de signe (BANK_CSV_AMOUNT_SIGN_MISMATCH) : Ligne, Code portent pr-4', async () => {
		const { c } = await mount();
		await chooseAccount(c, 1);
		await chooseProfile(c, B);
		mockApi.previewBankImport.mockRejectedValueOnce(SIGN_REFUSAL);
		await chooseFile(c);
		const table = get(c, 'bank-import-error').querySelector('table');
		expect(table, 'la table du refus de signe').not.toBeNull();
		expectTableauEspace(table as HTMLElement, 'refus de signe');
	});

	it('doublons : Ligne, ID existant portent pr-4', async () => {
		const { c } = await mount();
		await previewWithA(c, {
			warnings: { duplicateLines: [{ newIndex: 0, existingTransactionId: 9, key: 'k' }] },
		});
		const table = get(c, 'warning-duplicate-lines').querySelector('table');
		expect(table, 'la table des doublons').not.toBeNull();
		expectTableauEspace(table as HTMLElement, 'doublons');
	});

	it('lignes signalées « ressemblent à… » : Ligne, Date, Montant, Détails portent pr-4', async () => {
		const { c } = await mount();
		await previewWithA(c, {
			warnings: { uncertainLegacyLines: [{ newIndex: 0, existingTransactionId: 40 }] },
		});
		const table = get(c, 'warning-uncertain-legacy-lines').querySelector('table');
		expect(table, 'la table des lignes signalées').not.toBeNull();
		expectTableauEspace(table as HTMLElement, 'lignes signalées');
	});

	// Le littéral `invalidLines` est celui du cas (d) de V13 : aucun test existant n'interrogeait
	// la rangée `warning-invalid-lines-row`.
	it('lignes refusées : Ligne, Code portent pr-4', async () => {
		const { c } = await mount();
		await previewWithA(c, {
			warnings: {
				invalidLines: {
					lines: [{ line: 4, code: 'INVALID_DATE', value: 'x', messageI18nKey: 'k' }],
					totalErrors: 1,
					truncated: false,
				},
			},
		});
		const panneau = get(c, 'warning-invalid-lines');
		expect(panneau.querySelectorAll('[data-testid="warning-invalid-lines-row"]').length).toBeGreaterThan(0);
		const table = panneau.querySelector('table');
		expect(table, 'la table des lignes refusées').not.toBeNull();
		expectTableauEspace(table as HTMLElement, 'lignes refusées');
	});
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('BankImportUpload — nom trompeur (Story 120-7a, #2284)', () => {
	it('le relevé déjà importé (mutation : `isolateName` retiré)', async () => {
		const { c } = await mount();
		await previewWithA(c, {
			warnings: { duplicateFile: { ...DUPLICATE_FILE.duplicateFile, existingFilename: NOM_TROMPEUR } },
		});
		expectNomLisible(get(c, 'warning-duplicate-file-existing-link').textContent);
	});
});

// #2371 — une colonne qui ressemble à des frais et que le profil ne lit pas.
describe('BankImportUpload — frais non lus', () => {
	it('le panneau nomme la colonne, mène au profil et ne bloque pas', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: { unreadFeeColumns: [{ index: 6, title: NOM_TROMPEUR }] } });
		const panel = get(c, 'warning-unread-fee-columns');
		expect(panel.textContent).toContain('ils ne seront pas importés');
		expect(panel.querySelector('li')!.textContent).toContain('(colonne 6)');
		expectNomLisible(panel.querySelector('li')!.textContent!);
		expect(get(c, 'warning-unread-fee-columns-profile').getAttribute('href')).toBe(
			`/bank-import/profiles/${A}`,
		);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('champ omis par le serveur : aucun panneau', async () => {
		const { c } = await mount();
		await previewWithA(c);
		expect(q(c, 'warning-unread-fee-columns')).toBeNull();
	});
});

// #2371 — tous les frais du fichier sont négatifs : la banque écrit peut-être ainsi des frais payés.
describe('BankImportUpload — frais tous négatifs', () => {
	it('le panneau dit ce que Kesh en fait, mène au profil et ne bloque pas', async () => {
		const { c } = await mount();
		await previewWithA(c, { warnings: { allFeesNegative: true } });
		const panel = get(c, 'warning-all-fees-negative');
		expect(panel.textContent).toContain('Tous les frais du fichier sont négatifs');
		expect(get(c, 'warning-all-fees-negative-profile').getAttribute('href')).toBe(
			`/bank-import/profiles/${A}`,
		);
		expect(get<HTMLButtonElement>(c, 'bank-import-confirm').disabled).toBe(false);
	});

	it('champ omis par le serveur : aucun panneau', async () => {
		const { c } = await mount();
		await previewWithA(c);
		expect(q(c, 'warning-all-fees-negative')).toBeNull();
	});
});
