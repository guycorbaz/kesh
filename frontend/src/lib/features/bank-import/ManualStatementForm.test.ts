// Story v016-2b (#816) — tests Vitest du formulaire de saisie d'un relevé :
// aperçu périmé par une modification (AC-22, M15), cases transmises dans le
// corps (AC-22, M19), réponse tardive ignorée (AC-22, M29), raison « écart »
// après un aperçu réussi (AC-21, M14), ligne désignée après une ligne vide
// (AC-20, M25), refus générique d'un corps rejeté (AC-22).
//
// Patron : `BankImportUpload.test.ts` — mocks AVANT l'import du composant ;
// promesses retenues (`deferred`) pour figer une requête en vol.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('./bank-import.api', () => ({
	previewManualStatement: vi.fn(),
	createManualStatement: vi.fn(),
	listBankImports: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import * as api from './bank-import.api';
import ManualStatementForm from './ManualStatementForm.svelte';
import type { ManualStatementPreviewResponse } from './bank-import.types';

const mockApi = vi.mocked(api);

const ACCOUNTS = [{ id: 3, bankName: 'Banque Exemple', description: null, iban: 'CH9300762011623852957' }];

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

function previewOk(o: Partial<ManualStatementPreviewResponse['warnings']> = {}): ManualStatementPreviewResponse {
	return {
		totalCredits: '50.00',
		totalDebits: '130.00',
		computedClosingBalance: '920.00',
		transactionCount: 2,
		warnings: {
			duplicateFile: null,
			duplicateLines: [],
			openingBalanceGap: null,
			overlappingStatements: [],
			...o,
		},
	};
}

const q = (c: HTMLElement, id: string) => c.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const qa = (c: HTMLElement, id: string) => Array.from(c.querySelectorAll<HTMLElement>(`[data-testid="${id}"]`));

async function type(el: Element | null, value: string): Promise<void> {
	if (!el) throw new Error('champ introuvable');
	await fireEvent.input(el, { target: { value } });
}

/** Remplit l'entête et les lignes (une ligne par tableau [date, libellé, débit, crédit]). */
async function fill(
	c: HTMLElement,
	o: { opening?: string; closing?: string; lines?: [string, string, string, string][] } = {},
): Promise<void> {
	const select = q(c, 'bank-import-manual-account') as HTMLSelectElement;
	select.value = '3';
	await fireEvent.change(select);
	await type(q(c, 'bank-import-manual-period-from'), '2026-09-01');
	await type(q(c, 'bank-import-manual-period-to'), '2026-09-30');
	await type(q(c, 'bank-import-manual-opening-balance'), o.opening ?? '1000');
	await type(q(c, 'bank-import-manual-closing-balance'), o.closing ?? '920');
	const lines = o.lines ?? [
		['2026-09-03', 'Assurance', '130', ''],
		['2026-09-15', 'Virement reçu', '', '50'],
	];
	for (let i = 0; i < lines.length; i++) {
		if (i > 0) await fireEvent.click(q(c, 'bank-import-manual-add-line')!);
		const [date, details, debit, credit] = lines[i];
		await type(qa(c, 'bank-import-manual-line-booking-date')[i], date);
		await type(qa(c, 'bank-import-manual-line-details')[i], details);
		await type(qa(c, 'bank-import-manual-line-debit')[i], debit);
		await type(qa(c, 'bank-import-manual-line-credit')[i], credit);
	}
	await flush();
}

const saveDisabled = (c: HTMLElement) => (q(c, 'bank-import-manual-save') as HTMLButtonElement).disabled;

beforeEach(() => {
	mockApi.previewManualStatement.mockReset();
	mockApi.createManualStatement.mockReset();
	mockApi.listBankImports.mockReset();
});

afterEach(() => cleanup());

describe('ManualStatementForm', () => {
	it('s’ouvre avec une ligne vide ; écart affiché en continu, « Enregistrer » inactif avant l’aperçu', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await flush();
		expect(qa(c, 'bank-import-manual-line')).toHaveLength(1);
		expect(q(c, 'bank-import-manual-gap')).toBeNull();
		await fill(c, { closing: '900' });
		expect(q(c, 'bank-import-manual-gap')?.textContent).toContain('-20.00');
		expect(saveDisabled(c)).toBe(true);
		expect((q(c, 'bank-import-manual-verify') as HTMLButtonElement).disabled).toBe(false);
	});

	// 95-1 (#1875) : soldes facultatifs.
	it('95-1 — sans aucun solde, « Enregistrer » s’active après l’aperçu ; ni solde calculé ni écart', async () => {
		mockApi.previewManualStatement.mockResolvedValue({ ...previewOk(), computedClosingBalance: null });
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { opening: '', closing: '' });
		expect(q(c, 'bank-import-manual-gap')).toBeNull();
		expect(q(c, 'bank-import-manual-computed-closing')).toBeNull();
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(saveDisabled(c)).toBe(false);
		const body = mockApi.previewManualStatement.mock.calls[0][0];
		expect(body.openingBalance).toBe('');
		expect(body.closingBalance).toBe('');
		// Le texte compte : sans soldes, Kesh n'atteste aucun équilibre.
		const ok = q(c, 'bank-import-manual-preview-ok')?.textContent ?? '';
		expect(ok).toContain('sans soldes');
		expect(ok).not.toContain('est équilibré');
	});

	it('95-1 — avec deux soldes, la vérification réussie atteste l’équilibre', async () => {
		mockApi.previewManualStatement.mockResolvedValue(previewOk());
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, {});
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(q(c, 'bank-import-manual-preview-ok')?.textContent).toContain('le relevé est équilibré');
	});

	it('95-1 — un seul solde : raison « balances-incomplete », « Enregistrer » inactif', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { opening: '1000', closing: '' });
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('balances-incomplete');
	});

	it('95-1 — les deux champs de solde portent la mention « facultatif »', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await flush();
		expect(q(c, 'bank-import-manual-opening-optional')).not.toBeNull();
		expect(q(c, 'bank-import-manual-closing-optional')).not.toBeNull();
	});

	it('M14 — un aperçu réussi sur un relevé déséquilibré : « Enregistrer » inactif, raison « écart »', async () => {
		mockApi.previewManualStatement.mockResolvedValue(previewOk());
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { closing: '900' });
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('gap');
	});

	it('M15 — une modification après l’aperçu le périme : cases décochées, « Enregistrer » inactif', async () => {
		mockApi.previewManualStatement.mockResolvedValue(
			previewOk({ duplicateFile: { existingImportId: 1, existingFilename: 'f', existingImportedAt: 'x' } }),
		);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		const box = q(c, 'bank-import-manual-confirm-duplicate-file') as HTMLInputElement;
		await fireEvent.click(box);
		await flush();
		// Cocher une case ne périme pas l'aperçu.
		expect(saveDisabled(c)).toBe(false);
		await type(q(c, 'bank-import-manual-statement-number'), '9/2026');
		await flush();
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('preview');
		expect(q(c, 'bank-import-manual-preview-stale')).not.toBeNull();
		expect(q(c, 'bank-import-manual-confirm-duplicate-file')).toBeNull();
	});

	it('M19 — les cases cochées partent dans le corps de la création', async () => {
		mockApi.previewManualStatement.mockResolvedValue(
			previewOk({
				duplicateFile: { existingImportId: 1, existingFilename: 'f', existingImportedAt: 'x' },
				duplicateLines: [{ line: 1, existingTransactionId: 7, key: 'k' }],
				openingBalanceGap: {
					expected: '990.00',
					entered: '1000.00',
					previousImportId: 4,
					previousPeriodTo: '2026-08-31',
				},
			}),
		);
		mockApi.createManualStatement.mockResolvedValue({ id: 5 } as never);
		const onSaved = vi.fn();
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS, onSaved } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('confirmations');
		await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-file')!);
		await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-lines')!);
		await fireEvent.click(q(c, 'bank-import-manual-confirm-opening-gap')!);
		await flush();
		expect(saveDisabled(c)).toBe(false);
		await fireEvent.click(q(c, 'bank-import-manual-save')!);
		await flush();
		expect(mockApi.createManualStatement).toHaveBeenCalledTimes(1);
		const body = mockApi.createManualStatement.mock.calls[0][0];
		expect(body.confirmDuplicateFile).toBe(true);
		expect(body.confirmDuplicateLines).toBe(true);
		expect(body.confirmOpeningBalanceGap).toBe(true);
		expect(body.openingBalance).toBe('1000.00');
		expect(onSaved).toHaveBeenCalledWith({ id: 5 });
	});

	it('M29 — une réponse d’aperçu arrivée après une modification est ignorée', async () => {
		const d = deferred<ManualStatementPreviewResponse>();
		mockApi.previewManualStatement.mockReturnValue(d.promise);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		// Le formulaire est figé pendant l'envoi ; la garde de l'instantané tient même si
		// une modification passe malgré tout.
		await type(q(c, 'bank-import-manual-statement-number'), '9/2026');
		d.resolve(previewOk());
		await flush();
		expect(q(c, 'bank-import-manual-preview-ok')).toBeNull();
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('preview');
	});

	it('M25 — une faute du serveur sur la ligne qui suit une ligne vide désigne CETTE ligne', async () => {
		mockApi.previewManualStatement.mockRejectedValue({
			status: 400,
			code: 'BANK_STATEMENT_INVALID',
			message: 'Le relevé saisi contient une valeur absente ou invalide.',
			details: { line: 2, field: 'details', reason: 'too_long' },
		});
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, {
			lines: [
				['2026-09-03', 'Assurance', '130', ''],
				['', '', '', ''],
				['2026-09-15', 'Virement reçu', '', '50'],
			],
		});
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		const rows = qa(c, 'bank-import-manual-line');
		expect(rows.map((r) => r.dataset.error)).toEqual(['false', 'false', 'true']);
		expect(q(c, 'bank-import-manual-error')?.textContent).toContain('Ligne 3');
		expect(saveDisabled(c)).toBe(true);
	});

	const AVEC_VIDE: [string, string, string, string][] = [
		['2026-09-03', 'Assurance', '130', ''],
		['', '', '', ''],
		['2026-09-15', 'Virement reçu', '', '50'],
	];

	it('M32 — retirer la ligne vide qui précède la ligne désignée périme le refus affiché (revue P1, B2 = E1)', async () => {
		mockApi.previewManualStatement.mockRejectedValue({
			status: 400,
			code: 'BANK_STATEMENT_INVALID',
			message: 'm',
			details: { line: 2, field: 'details', reason: 'too_long' },
		});
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { lines: AVEC_VIDE });
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(q(c, 'bank-import-manual-error')).not.toBeNull();
		await fireEvent.click(qa(c, 'bank-import-manual-remove-line')[1]);
		await flush();
		// Sans la table des rangs dans la clé, le refus resterait et désignerait la mauvaise ligne.
		expect(q(c, 'bank-import-manual-error')).toBeNull();
		expect(qa(c, 'bank-import-manual-line').map((r) => r.dataset.error)).toEqual(['false', 'false']);
	});

	it('M32 — retirer une ligne vide après un aperçu réussi le périme', async () => {
		mockApi.previewManualStatement.mockResolvedValue(previewOk());
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { lines: AVEC_VIDE });
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(q(c, 'bank-import-manual-preview-ok')).not.toBeNull();
		await fireEvent.click(qa(c, 'bank-import-manual-remove-line')[1]);
		await flush();
		expect(q(c, 'bank-import-manual-preview-ok')).toBeNull();
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('preview');
	});

	it('M31 — un doublon de l’aperçu sur la ligne qui suit une ligne vide est dit sous son rang affiché (revue P1, A1)', async () => {
		mockApi.previewManualStatement.mockResolvedValue(
			previewOk({ duplicateLines: [{ line: 2, existingTransactionId: 7, key: 'k' }] }),
		);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { lines: AVEC_VIDE });
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(q(c, 'bank-import-manual-warning-duplicate-lines')?.textContent).toContain(
			'Ces lignes existent déjà sur ce compte : 3.',
		);
	});

	it('un rang de doublon inconnu de la table : texte générique, aucun rang brut', async () => {
		const err = vi.spyOn(console, 'error').mockImplementation(() => {});
		mockApi.previewManualStatement.mockResolvedValue(
			previewOk({ duplicateLines: [{ line: 9, existingTransactionId: 7, key: 'k' }] }),
		);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		const texte = q(c, 'bank-import-manual-warning-duplicate-lines')?.textContent ?? '';
		expect(texte).toContain('Des lignes de ce relevé existent déjà sur ce compte.');
		expect(texte).not.toContain('9');
		err.mockRestore();
	});

	it('un solde à séparateur de milliers est marqué invalide (revue P1, E2)', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c, { opening: "1'000" });
		expect(q(c, 'bank-import-manual-opening-balance')?.getAttribute('aria-invalid')).toBe('true');
		expect(q(c, 'bank-import-manual-closing-balance')?.getAttribute('aria-invalid')).toBe('false');
		expect(q(c, 'bank-import-manual-block-reason')?.textContent).toContain('sans séparateur de milliers');
	});

	// Revue de code P2, P1 (mutation M33) — un refus de création qui demande une case : le relevé
	// n'a pas changé, c'est la situation du compte côté Kesh ; l'avis le dit, l'aperçu tombe.
	const REFUS_A_CASE: [string, Record<string, unknown>][] = [
		['BANK_IMPORT_DUPLICATE_FILE', { existingImportId: 4, existingFilename: 'f' }],
		['BANK_STATEMENT_DUPLICATE_LINES', { lines: [{ line: 2, existingTransactionId: 9 }] }],
		[
			'BANK_STATEMENT_OPENING_BALANCE_GAP',
			{ expected: '990.00', entered: '1000.00', previousImportId: 4, previousPeriodTo: '2026-08-31' },
		],
	];
	for (const [code, details] of REFUS_A_CASE) {
		it(`M33 — ${code} à l’enregistrement : « la situation du compte a changé », pas « le relevé a changé »`, async () => {
			mockApi.previewManualStatement.mockResolvedValue(previewOk());
			mockApi.createManualStatement.mockRejectedValueOnce({ status: 422, code, message: 'refus traduit', details });
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await fill(c);
			await fireEvent.click(q(c, 'bank-import-manual-verify')!);
			await flush();
			await fireEvent.click(q(c, 'bank-import-manual-save')!);
			await flush();
			expect(q(c, 'bank-import-manual-preview-outdated-server')?.textContent).toContain(
				'La situation du compte a changé dans Kesh depuis la vérification',
			);
			expect(q(c, 'bank-import-manual-preview-stale')).toBeNull();
			expect(q(c, 'bank-import-manual-preview-ok')).toBeNull();
			expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('preview');
			if (code === 'BANK_STATEMENT_DUPLICATE_LINES') {
				expect(qa(c, 'bank-import-manual-line').map((r) => r.dataset.error)).toEqual(['false', 'true']);
			}
		});
	}

	it('un 409 RECONCILIATION_ACCOUNT_LOCKED à l’enregistrement : message générique, l’aperçu reste, on peut réessayer', async () => {
		mockApi.previewManualStatement.mockResolvedValue(previewOk());
		mockApi.createManualStatement.mockRejectedValueOnce({
			status: 409,
			code: 'RECONCILIATION_ACCOUNT_LOCKED',
			message: 'Réessayez dans quelques secondes.',
			details: { bankAccountId: 3, retryAfterSeconds: 5 },
		});
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		await fireEvent.click(q(c, 'bank-import-manual-save')!);
		await flush();
		expect(q(c, 'bank-import-manual-error')?.textContent).toContain('Réessayez dans quelques secondes.');
		expect(qa(c, 'bank-import-manual-line').every((r) => r.dataset.error === 'false')).toBe(true);
		expect(saveDisabled(c)).toBe(false);
	});

	it('un 400 VALIDATION_ERROR sans field : message générique, aucune ligne désignée, aperçu non réussi', async () => {
		mockApi.previewManualStatement.mockRejectedValue({
			status: 400,
			code: 'VALIDATION_ERROR',
			message: 'Corps de requête illisible',
		});
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		const err = q(c, 'bank-import-manual-error')?.textContent ?? '';
		expect(err).toContain('trop volumineux ou illisible');
		expect(err).not.toContain('Corps de requête illisible');
		expect(qa(c, 'bank-import-manual-line').every((r) => r.dataset.error === 'false')).toBe(true);
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('preview');
	});
});

// v0172-correctifs (#880, AC-C2) — les avertissements de la saisie manuelle disent leurs
// dates en forme suisse : la fin du relevé précédent, les périodes chevauchées.
describe('ManualStatementForm — dates des avertissements en forme suisse (v0172, #880)', () => {
	it('« … qui finit le 31.08.2026 », périodes « 01.08.2026 → 31.08.2026 » ; aucune date ISO', async () => {
		mockApi.previewManualStatement.mockResolvedValue(
			previewOk({
				openingBalanceGap: {
					expected: '990.00',
					entered: '1000.00',
					previousImportId: 4,
					previousPeriodTo: '2026-08-31',
				},
				overlappingStatements: [
					{ importId: 4, periodFrom: '2026-08-01', periodTo: '2026-08-31' },
					{ importId: 6, periodFrom: '2026-09-15', periodTo: '2026-10-15' },
				] as never,
			}),
		);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		const gap = q(c, 'bank-import-manual-warning-opening-gap')!.textContent ?? '';
		expect(gap).toContain('qui finit le 31.08.2026');
		const overlap = q(c, 'bank-import-manual-info-overlap')!.textContent ?? '';
		expect(overlap).toContain('01.08.2026 → 31.08.2026, 15.09.2026 → 15.10.2026');
		expect(gap + overlap).not.toMatch(/2026-\d{2}-\d{2}/);
	});
});

// Story 75-4 (#1366) — réponse perdue à l'enregistrement d'un relevé saisi à la main :
// l'écran se fige, relit la liste du compte, propose (jamais ne tranche) et n'autorise
// la reprise qu'après une nouvelle vérification.
describe('ManualStatementForm — réponse perdue à l’enregistrement (75-4, #1366)', () => {
	const LOST = { status: 0, code: 'TIMEOUT', message: 'Délai dépassé' };
	const stmt = (o: Record<string, unknown> = {}) =>
		({
			id: 11,
			bankAccountId: 3,
			filename: 'f',
			fileHash: 'h',
			sourceFormat: 'manual',
			statementId: null,
			periodFrom: '2026-09-01',
			periodTo: '2026-09-30',
			openingBalance: null,
			closingBalance: null,
			transactionCount: 2,
			importedAt: '2026-10-01T10:00:00',
			...o,
		}) as never;
	const list = (items: unknown[]) => ({ items, total: items.length, offset: 0, limit: 20 }) as never;
	const NOTICE = 'bank-import-manual-unknown-outcome';

	/** Remplit, vérifie (aperçu `preview`), puis laisse « Enregistrer » prêt. */
	async function ready(c: HTMLElement, preview = previewOk()): Promise<void> {
		mockApi.previewManualStatement.mockResolvedValue(preview);
		await fill(c);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
	}

	async function clickSave(c: HTMLElement): Promise<void> {
		await fireEvent.click(q(c, 'bank-import-manual-save')!);
		await flush();
	}

	/** Mène à l'avis d'issue inconnue (réponse perdue, relecture sans relevé). */
	async function lose(c: HTMLElement, rereading: unknown = list([])): Promise<void> {
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockResolvedValueOnce(rereading as never);
		await clickSave(c);
	}

	it('T1 — deux clics synchrones sur « Enregistrer » : un seul envoi (la garde fixée)', async () => {
		const d = deferred<never>();
		mockApi.createManualStatement.mockReturnValue(d.promise);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		const button = q(c, 'bank-import-manual-save') as HTMLButtonElement;
		button.click();
		button.click();
		await flush();
		expect(mockApi.createManualStatement).toHaveBeenCalledTimes(1);
	});

	const ISSUES_INCONNUES: [string, unknown][] = [
		['TIMEOUT', { status: 0, code: 'TIMEOUT', message: 'm' }],
		['NETWORK_ERROR', { status: 0, code: 'NETWORK_ERROR', message: 'm' }],
		['502', { status: 502, code: 'BAD_GATEWAY', message: 'm' }],
		['503', { status: 503, code: 'SERVICE_UNAVAILABLE', message: 'm' }],
		['504', { status: 504, code: 'GATEWAY_TIMEOUT', message: 'm' }],
		['500', { status: 500, code: 'INTERNAL_ERROR', message: 'm' }],
		['une erreur qui n’est pas une ApiError', new Error('boum')],
	];
	for (const [nom, err] of ISSUES_INCONNUES) {
		it(`T2 — ${nom} : formulaire figé, avis d’issue inconnue, aucune erreur ordinaire, une relecture`, async () => {
			mockApi.listBankImports.mockResolvedValue(list([]));
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await ready(c);
			mockApi.createManualStatement.mockRejectedValueOnce(err);
			await clickSave(c);
			expect(q(c, NOTICE)?.textContent).toContain('Le relevé a peut-être été enregistré');
			expect(q(c, 'bank-import-manual-error')).toBeNull();
			expect(c.querySelector('fieldset')?.disabled).toBe(true);
			expect(saveDisabled(c)).toBe(true);
			expect((q(c, 'bank-import-manual-verify') as HTMLButtonElement).disabled).toBe(true);
			expect(mockApi.listBankImports).toHaveBeenCalledTimes(1);
			expect(mockApi.listBankImports).toHaveBeenCalledWith(3, 20);
		});
	}

	const REFUS_LISIBLES: [string, unknown][] = [
		[
			'422 BANK_IMPORT_DUPLICATE_FILE',
			{ status: 422, code: 'BANK_IMPORT_DUPLICATE_FILE', message: 'm', details: { existingImportId: 4 } },
		],
		['400 BANK_STATEMENT_INVALID', { status: 400, code: 'BANK_STATEMENT_INVALID', message: 'm', details: { field: 'periodTo', reason: 'x' } }],
		['409 RECONCILIATION_ACCOUNT_LOCKED', { status: 409, code: 'RECONCILIATION_ACCOUNT_LOCKED', message: 'Réessayez.' }],
	];
	for (const [nom, err] of REFUS_LISIBLES) {
		it(`T3 — ${nom} : erreur ordinaire, aucun avis, aucune relecture`, async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await ready(c);
			mockApi.createManualStatement.mockRejectedValueOnce(err);
			await clickSave(c);
			expect(q(c, 'bank-import-manual-error')).not.toBeNull();
			expect(q(c, NOTICE)).toBeNull();
			expect(c.querySelector('fieldset')?.disabled).toBe(false);
			expect(mockApi.listBankImports).not.toHaveBeenCalled();
		});
	}

	it('T4 — la relecture propose les relevés de la période (et du numéro saisi), un lien chacun, sans rien cocher', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		await type(q(c, 'bank-import-manual-statement-number'), 'A/1');
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		await lose(
			c,
			list([
				stmt({ id: 21, statementId: 'A/1' }),
				stmt({ id: 22, statementId: 'A/2' }),
				stmt({ id: 23, statementId: 'A/1', periodTo: '2026-10-31' }),
			]),
		);
		const links = qa(c, 'bank-import-manual-found-link');
		expect(links.map((a) => a.getAttribute('href'))).toEqual(['/bank-import/21']);
		expect(links[0].textContent).toContain('relevé #21');
		expect(q(c, 'bank-import-manual-found')?.textContent).toContain('porte déjà la même période (mêmes dates de début et de fin)');
		expect(q(c, 'bank-import-manual-not-found')).toBeNull();
		expect(q(c, 'bank-import-manual-resume')).not.toBeNull();
		expect(mockApi.createManualStatement).toHaveBeenCalledTimes(1);
	});

	it('T4 — sans numéro saisi, le numéro est ignoré ; deux relevés de la période : deux liens', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		await lose(c, list([stmt({ id: 31, statementId: 'A/1' }), stmt({ id: 32, statementId: null }), stmt({ id: 33, periodFrom: '2026-08-01' })]));
		expect(qa(c, 'bank-import-manual-found-link').map((a) => a.getAttribute('href'))).toEqual([
			'/bank-import/31',
			'/bank-import/32',
		]);
	});

	it('T4 / AC4-bis — liste sans relevé de la période : « n’apparaît encore », jamais « n’existe pas »', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		await lose(c, list([stmt({ id: 41, periodFrom: '2026-08-01' })]));
		const t = q(c, 'bank-import-manual-not-found')?.textContent ?? '';
		expect(t).toContain('n’apparaît encore dans la liste');
		expect(t).toContain('peut être encore en cours');
		expect(t).not.toContain('n’existe pas');
		expect(q(c, 'bank-import-manual-found')).toBeNull();
		expect(q(c, 'bank-import-manual-resume')).not.toBeNull();
	});

	it('T4 — la relecture n’enregistre rien : un seul envoi, aucune case cochée par elle, aucun « déjà enregistré » sans lien (cases rendues, écran figé)', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(
			c,
			previewOk({
				duplicateFile: { existingImportId: 1, existingFilename: 'f', existingImportedAt: 'x' },
			}),
		);
		// « Enregistrer » exige la case : seule celle de l'utilisateur est cochée.
		await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-file')!);
		await flush();
		await lose(c, list([stmt()]));
		expect(mockApi.createManualStatement).toHaveBeenCalledTimes(1);
		const sent = mockApi.createManualStatement.mock.calls[0][0];
		expect([sent.confirmDuplicateFile, sent.confirmDuplicateLines, sent.confirmOpeningBalanceGap]).toEqual([
			true,
			false,
			false,
		]);
		// Les cases sont rendues : le test n'est pas vide ; la relecture n'en a coché aucune de plus.
		const boxes = c.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
		expect(boxes.length).toBeGreaterThan(0);
		const checked = [...c.querySelectorAll<HTMLInputElement>('input[type="checkbox"]:checked')];
		expect(checked.map((b) => b.dataset.testid)).toEqual(['bank-import-manual-confirm-duplicate-file']);
		// L-3 : l'écran figé désactive aussi les cases de confirmation.
		for (const b of boxes) expect(b.disabled).toBe(true);
		// La relecture propose des liens ; elle ne présente rien comme « déjà enregistré ».
		expect(q(c, 'bank-import-manual-found')?.textContent).not.toContain('enregistré');
		expect(q(c, 'bank-import-manual-resumed-duplicate')).toBeNull();
	});

	it('T4 — tant que la relecture n’est pas revenue : texte de base, lien et reprise, aucun résultat', async () => {
		const d = deferred<never>();
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockReturnValueOnce(d.promise);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		await clickSave(c);
		expect(q(c, NOTICE)).not.toBeNull();
		expect(q(c, 'bank-import-manual-unknown-outcome-link')?.getAttribute('href')).toBe('/bank-import');
		expect(q(c, 'bank-import-manual-resume')).not.toBeNull();
		for (const id of ['found', 'not-found', 'reread-failed']) expect(q(c, `bank-import-manual-${id}`)).toBeNull();
	});

	it('T5 — relecture en échec : l’avis le dit, la reprise reste disponible', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockRejectedValueOnce({ status: 500, code: 'INTERNAL_ERROR', message: 'm' });
		await clickSave(c);
		expect(q(c, 'bank-import-manual-reread-failed')?.textContent).toContain('n’a pas pu être relue');
		expect(q(c, 'bank-import-manual-resume')).not.toBeNull();
	});

	it('T6 — la reprise garde les valeurs, retire l’aperçu et ses cases ; « Enregistrer » inactif ; même corps à la vérification', async () => {
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c, previewOk({ duplicateFile: { existingImportId: 1, existingFilename: 'f', existingImportedAt: 'x' } }));
		await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-file')!);
		await flush();
		await lose(c);
		await fireEvent.click(q(c, 'bank-import-manual-resume')!);
		await flush();
		expect(q(c, NOTICE)).toBeNull();
		expect(c.querySelector('fieldset')?.disabled).toBe(false);
		expect((q(c, 'bank-import-manual-period-from') as HTMLInputElement).value).toBe('2026-09-01');
		expect(qa(c, 'bank-import-manual-line')).toHaveLength(2);
		expect(q(c, 'bank-import-manual-preview-ok')).toBeNull();
		expect(q(c, 'bank-import-manual-confirm-duplicate-file')).toBeNull();
		expect(saveDisabled(c)).toBe(true);
		expect(q(c, 'bank-import-manual-block-reason')?.dataset.reason).toBe('preview');
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		expect(mockApi.previewManualStatement).toHaveBeenCalledTimes(2);
		const [first, second] = mockApi.previewManualStatement.mock.calls.map((x) => x[0]);
		expect({ ...second, confirmDuplicateFile: false }).toEqual({ ...first, confirmDuplicateFile: false });
		expect(second.confirmDuplicateFile).toBe(false);
		expect(mockApi.createManualStatement).toHaveBeenCalledTimes(1);
	});

	it('T7 — une relecture lente qui revient après la reprise n’affiche rien, même pendant une seconde issue inconnue dont la relecture est différée', async () => {
		const slow = deferred<never>();
		const second = deferred<never>();
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockReturnValueOnce(slow.promise);
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		await clickSave(c);
		await fireEvent.click(q(c, 'bank-import-manual-resume')!);
		await flush();
		for (const id of ['found', 'not-found', 'reread-failed', 'unknown-outcome']) {
			expect(q(c, `bank-import-manual-${id}`)).toBeNull();
		}
		// Seconde issue inconnue : sa relecture n'est pas revenue.
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockReturnValueOnce(second.promise);
		await clickSave(c);
		expect(q(c, NOTICE)).not.toBeNull();
		// La première relecture revient maintenant : aucun « trouvé » avant le retour de la seconde.
		slow.resolve(list([stmt({ id: 61 })]) as never);
		await flush();
		for (const id of ['found', 'found-link', 'not-found', 'reread-failed']) {
			expect(q(c, `bank-import-manual-${id}`)).toBeNull();
		}
		second.resolve(list([]) as never);
		await flush();
		expect(q(c, 'bank-import-manual-found')).toBeNull();
		expect(q(c, 'bank-import-manual-not-found')).not.toBeNull();
	});

	it('T7 — une première relecture lente, revenue pendant une seconde issue inconnue, n’écrase pas la seconde', async () => {
		const slow = deferred<never>();
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
		await ready(c);
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockReturnValueOnce(slow.promise);
		await clickSave(c);
		await fireEvent.click(q(c, 'bank-import-manual-resume')!);
		await fireEvent.click(q(c, 'bank-import-manual-verify')!);
		await flush();
		mockApi.createManualStatement.mockRejectedValueOnce(LOST);
		mockApi.listBankImports.mockResolvedValueOnce(list([]) as never);
		await clickSave(c);
		expect(q(c, 'bank-import-manual-not-found')).not.toBeNull();
		slow.resolve(list([stmt({ id: 51 })]) as never);
		await flush();
		expect(q(c, 'bank-import-manual-found')).toBeNull();
		expect(q(c, 'bank-import-manual-not-found')).not.toBeNull();
	});

	it('T8 — une exception de `onSaved` n’est pas lue comme une issue inconnue : aucun second envoi', async () => {
		mockApi.createManualStatement.mockResolvedValue({ id: 5 } as never);
		const onSaved = vi.fn(() => {
			throw new Error('navigation refusée');
		});
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS, onSaved } });
		await ready(c);
		// L'exception du rappel, hors du `try`, remonte de `save` : le test l'attend.
		const seen: unknown[] = [];
		const onRejection = (e: PromiseRejectionEvent) => {
			seen.push(e.reason);
			e.preventDefault();
		};
		window.addEventListener('unhandledrejection', onRejection);
		const swallow = (reason: unknown) => seen.push(reason);
		process.on('unhandledRejection', swallow);
		try {
			await clickSave(c);
		} finally {
			window.removeEventListener('unhandledrejection', onRejection);
			process.off('unhandledRejection', swallow);
		}
		expect(onSaved).toHaveBeenCalledTimes(1);
		expect(q(c, NOTICE)).toBeNull();
		expect(mockApi.listBankImports).not.toHaveBeenCalled();
		expect(mockApi.createManualStatement).toHaveBeenCalledTimes(1);
		expect(saveDisabled(c)).toBe(true);
	});

	describe('D7 — le relevé identique après une reprise', () => {
		const DUP = { existingImportId: 7, existingFilename: 'f', existingImportedAt: 'x' };
		const LINE = 'bank-import-manual-resumed-duplicate';
		const DUP_422 = (details?: Record<string, unknown>) => ({
			status: 422,
			code: 'BANK_IMPORT_DUPLICATE_FILE',
			message: 'm',
			details,
		});

		async function lostThenResumed(c: HTMLElement): Promise<void> {
			await ready(c);
			await lose(c);
			await fireEvent.click(q(c, 'bank-import-manual-resume')!);
			await flush();
		}

		it('(a) la vérification qui suit la reprise : ligne et lien vers le relevé existant, case décochée', async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await lostThenResumed(c);
			mockApi.previewManualStatement.mockResolvedValue(previewOk({ duplicateFile: DUP }));
			await fireEvent.click(q(c, 'bank-import-manual-verify')!);
			await flush();
			expect(q(c, LINE)?.textContent).toContain('très probablement celui que vous venez d’enregistrer');
			expect(q(c, 'bank-import-manual-resumed-duplicate-link')?.getAttribute('href')).toBe('/bank-import/7');
			expect((q(c, 'bank-import-manual-confirm-duplicate-file') as HTMLInputElement).checked).toBe(false);
		});

		it('(b) le refus 422 à l’enregistrement qui suit la reprise : même ligne, même lien', async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await lostThenResumed(c);
			await fireEvent.click(q(c, 'bank-import-manual-verify')!);
			await flush();
			mockApi.createManualStatement.mockRejectedValueOnce(DUP_422({ existingImportId: 8 }));
			await clickSave(c);
			expect(q(c, LINE)).not.toBeNull();
			expect(q(c, 'bank-import-manual-resumed-duplicate-link')?.getAttribute('href')).toBe('/bank-import/8');
		});

		it('(c) sans issue inconnue préalable : ni l’avertissement ni le refus ne portent la ligne', async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await ready(c, previewOk({ duplicateFile: DUP }));
			expect(q(c, 'bank-import-manual-warning-duplicate-file')).not.toBeNull();
			expect(q(c, LINE)).toBeNull();
			await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-file')!);
			await flush();
			mockApi.createManualStatement.mockRejectedValueOnce(DUP_422({ existingImportId: 7 }));
			await clickSave(c);
			expect(q(c, 'bank-import-manual-error')).not.toBeNull();
			expect(q(c, LINE)).toBeNull();
		});

		it('(e) un rechargement (démontage puis remontage) ne garde ni l’avis ni la ligne', async () => {
			const first = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await lostThenResumed(first.container);
			first.unmount();
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			expect(q(c, NOTICE)).toBeNull();
			expect(q(c, LINE)).toBeNull();
			await ready(c, previewOk({ duplicateFile: DUP }));
			expect(q(c, 'bank-import-manual-warning-duplicate-file')).not.toBeNull();
			expect(q(c, NOTICE)).toBeNull();
			expect(q(c, LINE)).toBeNull();
		});

		it('(d) le relevé modifié après la reprise n’est plus celui de la réponse perdue : pas de ligne', async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await lostThenResumed(c);
			await type(q(c, 'bank-import-manual-period-to'), '2026-09-29');
			mockApi.previewManualStatement.mockResolvedValue(previewOk({ duplicateFile: DUP }));
			await fireEvent.click(q(c, 'bank-import-manual-verify')!);
			await flush();
			expect(q(c, 'bank-import-manual-warning-duplicate-file')).not.toBeNull();
			expect(q(c, LINE)).toBeNull();
		});

		it('(f) un doublon voulu (case cochée dans le corps perdu) : la ligne ne paraît ni à la vérification ni au refus 422', async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await ready(c, previewOk({ duplicateFile: DUP }));
			await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-file')!);
			await flush();
			await lose(c);
			expect(mockApi.createManualStatement.mock.calls[0][0].confirmDuplicateFile).toBe(true);
			await fireEvent.click(q(c, 'bank-import-manual-resume')!);
			await flush();
			await fireEvent.click(q(c, 'bank-import-manual-verify')!);
			await flush();
			expect(q(c, 'bank-import-manual-warning-duplicate-file')).not.toBeNull();
			expect(q(c, LINE)).toBeNull();
			await fireEvent.click(q(c, 'bank-import-manual-confirm-duplicate-file')!);
			await flush();
			mockApi.createManualStatement.mockRejectedValueOnce(DUP_422({ existingImportId: 7 }));
			await clickSave(c);
			expect(q(c, 'bank-import-manual-error')).not.toBeNull();
			expect(q(c, LINE)).toBeNull();
		});

		it('(e) refus 422 sans identifiant : la ligne, sans lien', async () => {
			const { container: c } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
			await lostThenResumed(c);
			await fireEvent.click(q(c, 'bank-import-manual-verify')!);
			await flush();
			mockApi.createManualStatement.mockRejectedValueOnce(DUP_422());
			await clickSave(c);
			expect(q(c, LINE)).not.toBeNull();
			expect(q(c, 'bank-import-manual-resumed-duplicate-link')).toBeNull();
		});
	});
});

// Story 38-11d (AC-1) — pas de relevé saisi sur un compte de prestataire (PayPal).
describe('ManualStatementForm — compte de prestataire', () => {
	it('un compte PayPal n’est pas proposé', async () => {
		const comptes = [
			...ACCOUNTS,
			{ id: 9, bankName: 'PayPal', description: null, iban: null, provider: 'paypal' },
		];
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: comptes } });
		const values = Array.from(c.querySelectorAll('select option')).map((o) => o.getAttribute('value'));
		expect(values).toContain('3');
		expect(values).not.toContain('9');
	});

	// Story 40-7d (AC-1) — de même un compte Stripe ou Wise.
	it.each(['stripe', 'wise'])('un compte %s n’est pas proposé', async (provider) => {
		const comptes = [...ACCOUNTS, { id: 9, bankName: provider, description: null, iban: null, provider }];
		const { container: c } = render(ManualStatementForm, { props: { bankAccounts: comptes } });
		const values = Array.from(c.querySelectorAll('select option')).map((o) => o.getAttribute('value'));
		expect(values).toContain('3');
		expect(values).not.toContain('9');
	});
});
