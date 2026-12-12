import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 82-4b (AC-7) — l'onglet « Lignes de TVA à apparier » de bout en bout.
 *
 * Parcours : société de démonstration, jeu suisse (`POST /vat-codes/swiss-set`), compte d'impôt
 * préalable (rôle `VatRecoverable`), défauts de code sur deux comptes de charges — deux codes
 * d'achat distincts au même taux, retrouvés par l'API du catalogue (genre `purchase`, catégorie
 * `normal`, chiffres 400 et 405), **jamais par un nom écrit en dur** ; trois écritures d'achat
 * sans code portant l'impôt préalable (une exacte, une à deux centimes, une à deux charges de
 * codes distincts au même taux) ; inscription et année réglées **après** les écritures, pour
 * qu'elles restent sans code. L'onglet propose la première, laisse les deux autres à rattacher
 * (`NO_MATCH`, `AMBIGUOUS`) ; l'utilisateur coche et applique ; la fiche de l'écriture appariée
 * montre les codes, rôles et groupes, montants inchangés ; la liste relue ne la montre plus.
 * Revue P1 (L7) : s'y ajoutent une paire à base déjà codée et les familles `NO_BASE`,
 * `SEVERAL_CODES` et `DEFERRED_VAT_ACCOUNT` (capture 08) ; celles qui dépendent du réglage de
 * l'année (`NOT_ASSESSED`, `RECEIVED_MODE`, `NET_RATE_VAT_LINE`) ou d'un taux manquant
 * (`RATE_MISSING`) restent couvertes par Vitest.
 *
 * Sélecteurs par `data-testid` seulement. Captures (thème clair) : dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de sortie du test.
 */

type Ctx = APIRequestContext;

interface Compte {
	id: number;
	number: string;
	role: string | null;
	version: number;
}

interface Code {
	id: number;
	code: string;
	kind: string;
	rateCategory: string | null;
	active: boolean;
	jurisdiction?: string;
	formBox: number | null;
	atDate?: { formBox: number | null };
}

interface Ligne {
	id: number;
	accountId: number;
	debit: string;
	credit: string;
	vat?: { codeId: number; role: string; group: number };
}

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `82-4b-${name}.png`) : testInfo.outputPath(`82-4b-${name}.png`);
}

async function capture(page: Page, testInfo: TestInfo, name: string): Promise<void> {
	await page.screenshot({ path: capturePath(testInfo, name), fullPage: true });
}

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Le code actif suisse de ces attributs à la date (chiffre lu dans `atDate`) — jamais par son nom. */
function codePar(codes: Code[], kind: string, rateCategory: string | null, formBox: number | null): Code {
	const c = codes
		.filter(
			(x) =>
				x.active &&
				(x.jurisdiction ?? 'CH') === 'CH' &&
				x.kind === kind &&
				x.rateCategory === rateCategory &&
				(x.atDate?.formBox ?? x.formBox) === formBox,
		)
		.sort((a, b) => a.id - b.id)[0];
	expect(c, `un code ${kind} ${rateCategory} ${formBox}`).toBeTruthy();
	return c!;
}

async function creerCompte(ctx: Ctx, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

async function ecriture(ctx: Ctx, date: string, description: string, lignes: [number, string, string][]): Promise<number> {
	const res = await ctx.post('/api/v1/journal-entries', {
		data: {
			entryDate: date,
			journal: 'Achats',
			description,
			lines: lignes.map(([accountId, debit, credit]) => ({ accountId, debit, credit })),
		},
	});
	expect(res.ok(), `écriture ${description} : ${res.status()} ${await res.text()}`).toBeTruthy();
	const body = (await res.json()) as { id?: number; entry?: { id: number } };
	return (body.id ?? body.entry?.id)!;
}

async function lignesDe(ctx: Ctx, id: number): Promise<Ligne[]> {
	return ((await (await ctx.get(`/api/v1/journal-entries/${id}`)).json()) as { lines: Ligne[] }).lines;
}

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

test.afterAll(async () => {
	await seedTestState('with-company');
});

test('proposer un lien, laisser les autres à rattacher, apparier, relire', async ({ page }, testInfo) => {
	const aujourdhui = todayInZurich();
	const annee = Number(aujourdhui.slice(0, 4));
	const hier = ajouterJoursIso(aujourdhui, -1);
	/** Le 1er janvier de l'année de la veille : l'inscription et la période l'incluent. */
	const debut = `${hier.slice(0, 4)}-01-01`;
	await login(page);
	let ctx = await authedApiContext(page);
	let materiel: Code, investissement: Code;
	let exacte: number, ecart: number, ambigue: number, exacte2: number, gelee: number;
	let sansBase: number, plusieursCodes: number, differee: number, baseCodee: number;
	let impot: Compte, c4000: Compte, c4400: Compte, c4410: Compte, impotDiffere: Compte;
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const codes = (await (await ctx.get(`/api/v1/vat-codes?date=${aujourdhui}`)).json()) as Code[];
		materiel = codePar(codes, 'purchase', 'normal', 400);
		investissement = codePar(codes, 'purchase', 'normal', 405);

		// Le compte d'impôt préalable (rôle de TVA) et une seconde charge.
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		impot =
			plan.find((a) => a.role === 'VatRecoverable') ??
			(await creerCompte(ctx, { number: '1170', name: 'Impôt préalable', accountType: 'Asset', role: 'VatRecoverable' }));
		c4000 = plan.find((a) => a.number === '4000')!;
		c4400 = await creerCompte(ctx, { number: '4490', name: 'Charges diverses E2E', accountType: 'Expense' });
		// Revue P1 (L7) — un compte d'impôt préalable différé (raison `DEFERRED_VAT_ACCOUNT`).
		impotDiffere =
			plan.find((a) => a.role === 'VatRecoverableDeferred') ??
			(await creerCompte(ctx, {
				number: '1171',
				name: 'Impôt préalable différé E2E',
				accountType: 'Asset',
				role: 'VatRecoverableDeferred',
			}));
		// Une charge gelée plus loin (capture d'une écriture refusée), défaut posé à la création.
		c4410 = await creerCompte(ctx, {
			number: '4491',
			name: 'Charges gelées E2E',
			accountType: 'Expense',
			defaultVatCodeId: materiel.id,
		});
		const banque = plan.find((a) => a.number === '1100');
		expect(banque, 'le compte 1100 du préréglage').toBeTruthy();

		// Défauts : matériel sur 4000, investissement sur 4400 (même taux, codes distincts).
		const defauts = await ctx.post('/api/v1/accounts/vat-defaults', {
			data: {
				accounts: [
					{ accountId: c4000.id, version: c4000.version, vatCodeId: materiel.id },
					{ accountId: c4400.id, version: c4400.version, vatCodeId: investissement.id },
				],
			},
		});
		expect(defauts.ok(), `défauts : ${defauts.status()} ${await defauts.text()}`).toBeTruthy();
		expect(((await defauts.json()) as { failed: unknown[] }).failed).toEqual([]);

		// Trois achats sans code, l'impôt préalable sur son compte de TVA.
		exacte = await ecriture(ctx, aujourdhui, 'Achat exact', [
			[c4000.id, '100.00', '0.00'],
			[impot.id, '8.10', '0.00'],
			[banque!.id, '0.00', '108.10'],
		]);
		ecart = await ecriture(ctx, aujourdhui, 'Achat à deux centimes', [
			[c4000.id, '100.00', '0.00'],
			[impot.id, '8.12', '0.00'],
			[banque!.id, '0.00', '108.12'],
		]);
		ambigue = await ecriture(ctx, aujourdhui, 'Achat à deux charges', [
			[c4000.id, '100.00', '0.00'],
			[c4400.id, '100.00', '0.00'],
			[impot.id, '8.10', '0.00'],
			[banque!.id, '0.00', '208.10'],
		]);
		// Deux achats exacts de plus : l'un pour l'accusé et la proposition changée, l'autre gelé.
		// Datés de la veille : un gel et un verrou ne se posent pas au jour même.
		exacte2 = await ecriture(ctx, hier, 'Achat exact, proposition changée', [
			[c4000.id, '200.00', '0.00'],
			[impot.id, '16.20', '0.00'],
			[banque!.id, '0.00', '216.20'],
		]);
		gelee = await ecriture(ctx, hier, 'Achat sur une charge gelée', [
			[c4410.id, '100.00', '0.00'],
			[impot.id, '8.10', '0.00'],
			[banque!.id, '0.00', '108.10'],
		]);
		// Revue P1 (L7) — les autres familles de raisons reproductibles sans changer l'année :
		// aucune base (`NO_BASE`), une ligne de TVA pour deux codes au même taux (`SEVERAL_CODES`),
		// un compte de TVA différée (`DEFERRED_VAT_ACCOUNT`).
		sansBase = await ecriture(ctx, aujourdhui, 'TVA sans base', [
			[impot.id, '8.10', '0.00'],
			[banque!.id, '0.00', '8.10'],
		]);
		plusieursCodes = await ecriture(ctx, aujourdhui, 'Une TVA pour deux codes', [
			[c4000.id, '100.00', '0.00'],
			[c4400.id, '100.00', '0.00'],
			[impot.id, '16.20', '0.00'],
			[banque!.id, '0.00', '216.20'],
		]);
		differee = await ecriture(ctx, aujourdhui, 'TVA différée', [
			[c4000.id, '100.00', '0.00'],
			[impotDiffere.id, '8.10', '0.00'],
			[banque!.id, '0.00', '108.10'],
		]);

		// Assujettie : inscription et année réglées après les écritures.
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: debut, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		for (const an of [...new Set([Number(debut.slice(0, 4)), annee])]) {
			const y = await ctx.put(`/api/v1/vat-settings/years/${an}`, {
				data: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
			});
			expect(y.ok(), `année ${an} : ${y.status()} ${await y.text()}`).toBeTruthy();
		}
		// Revue P1 (L7) — une paire à base déjà codée : la base porte son code, la TVA non.
		const res = await ctx.post('/api/v1/journal-entries', {
			data: {
				entryDate: aujourdhui,
				journal: 'Achats',
				description: 'Achat à base déjà codée',
				lines: [
					{ accountId: c4000.id, debit: '100.00', credit: '0.00', vat: { codeId: materiel.id, role: 'base', group: 1 } },
					{ accountId: impot.id, debit: '8.10', credit: '0.00' },
					{ accountId: banque!.id, debit: '0.00', credit: '108.10' },
				],
			},
		});
		expect(res.ok(), `écriture à base codée : ${res.status()} ${await res.text()}`).toBeTruthy();
		const corps = (await res.json()) as { id?: number; entry?: { id: number } };
		baseCodee = (corps.id ?? corps.entry?.id)!;
	} finally {
		await disposeContextSafe(ctx);
	}

	ctx = await authedApiContext(page);
	let lExacte: Ligne[], lEcart: Ligne[], lAmbigue: Ligne[];
	try {
		lExacte = await lignesDe(ctx, exacte);
		lEcart = await lignesDe(ctx, ecart);
		lAmbigue = await lignesDe(ctx, ambigue);
	} finally {
		await disposeContextSafe(ctx);
	}
	const tva = (ls: Ligne[]) => ls.find((l) => l.accountId === impot.id)!;
	const base = (ls: Ligne[]) => ls.find((l) => l.accountId === c4000.id)!;
	for (const ls of [lExacte, lEcart, lAmbigue]) expect(tva(ls).vat, 'TVA sans code au départ').toBeUndefined();

	// 1. Les deux onglets : la barre, puis l'appariement.
	await page.goto('/journal-entries/vat-recoding');
	await expect(page.getByTestId('vat-recoding-tabs')).toBeVisible();
	await capture(page, testInfo, '01-deux-onglets');
	await page.getByTestId('vat-recoding-tab-appariement').click();
	await expect(page).toHaveURL(/vue=appariement/);
	await expect(page.getByTestId('vat-recoding-pairing-show')).toBeVisible();

	// 2. Afficher : la première proposée, décochée ; les deux autres à rattacher.
	await page.getByTestId('vat-recoding-pairing-from').fill(debut);
	await page.getByTestId('vat-recoding-pairing-to').fill(`${annee}-12-31`);
	await page.getByTestId('vat-recoding-pairing-show').click();
	await expect(page.getByTestId('vat-recoding-pairing-total')).toBeVisible();
	const caseExacte = page.getByTestId(`vat-recoding-pairing-check-${tva(lExacte).id}`);
	await expect(caseExacte).toBeVisible();
	await expect(caseExacte).not.toBeChecked();
	await expect(page.getByTestId(`vat-recoding-pairing-pair-${tva(lExacte).id}`)).toContainText(`(${materiel.code} · 400)`);
	await expect(page.getByTestId(`vat-recoding-pairing-pair-new-base-${tva(lExacte).id}`)).toBeVisible();
	await expect(page.getByTestId(`vat-recoding-pairing-attach-${tva(lEcart).id}`)).toHaveAttribute('data-reason', 'NO_MATCH');
	await expect(page.getByTestId(`vat-recoding-pairing-attach-${tva(lAmbigue).id}`)).toHaveAttribute('data-reason', 'AMBIGUOUS');
	await capture(page, testInfo, '02-apercu-paire-et-raisons');

	// 2 bis (revue P1, L7). Paire à base déjà codée (aucune mention de la base) et les autres
	// familles de raisons reproductibles sans changer le réglage de l'année.
	ctx = await authedApiContext(page);
	let lBaseCodee: Ligne[], lSansBase: Ligne[], lPlusieurs: Ligne[], lDifferee: Ligne[];
	try {
		lBaseCodee = await lignesDe(ctx, baseCodee);
		lSansBase = await lignesDe(ctx, sansBase);
		lPlusieurs = await lignesDe(ctx, plusieursCodes);
		lDifferee = await lignesDe(ctx, differee);
	} finally {
		await disposeContextSafe(ctx);
	}
	const tvaBaseCodee = tva(lBaseCodee).id;
	await expect(page.getByTestId(`vat-recoding-pairing-pair-${tvaBaseCodee}`)).toContainText(`(${materiel.code} · 400)`);
	await expect(page.getByTestId(`vat-recoding-pairing-pair-new-base-${tvaBaseCodee}`)).toHaveCount(0);
	await expect(page.getByTestId(`vat-recoding-pairing-check-${tvaBaseCodee}`)).not.toBeChecked();
	await expect(page.getByTestId(`vat-recoding-pairing-attach-${tva(lSansBase).id}`)).toHaveAttribute('data-reason', 'NO_BASE');
	await expect(page.getByTestId(`vat-recoding-pairing-attach-${tva(lPlusieurs).id}`)).toHaveAttribute(
		'data-reason',
		'SEVERAL_CODES',
	);
	const ligneDifferee = lDifferee.find((l) => l.accountId === impotDiffere.id)!;
	await expect(page.getByTestId(`vat-recoding-pairing-attach-${ligneDifferee.id}`)).toHaveAttribute(
		'data-reason',
		'DEFERRED_VAT_ACCOUNT',
	);
	await capture(page, testInfo, '08-apercu-base-codee-et-familles-de-raisons');

	// 3. Cocher et apparier.
	await caseExacte.check();
	await expect(page.getByTestId('vat-recoding-pairing-counter')).toHaveText(
		/^Liens sélectionnés : 1 · écritures : 1 · dont avec avertissement : \d+$/,
	);
	await page.getByTestId('vat-recoding-pairing-apply').click();
	await expect(page.getByTestId('vat-recoding-report-summary')).toHaveText('Écritures appariées : 1 · refusées : 0');
	await capture(page, testInfo, '03-compte-rendu');

	// 4. La liste relue ne la montre plus ; les deux autres demeurent.
	await expect(page.getByTestId(`vat-recoding-pairing-entry-${exacte}`)).toHaveCount(0);
	await expect(page.getByTestId(`vat-recoding-pairing-entry-${ecart}`)).toBeVisible();

	// 5. La fiche : codes, rôles et groupe posés, montants inchangés.
	ctx = await authedApiContext(page);
	try {
		const apres = await lignesDe(ctx, exacte);
		const t = tva(apres);
		const b = base(apres);
		expect(t.vat).toMatchObject({ codeId: materiel.id, role: 'tax' });
		expect(b.vat).toMatchObject({ codeId: materiel.id, role: 'base', group: t.vat!.group });
		expect(t.debit).toBe(tva(lExacte).debit);
		expect(b.debit).toBe(base(lExacte).debit);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/journal-entries/${exacte}`);
	await expect(page.getByTestId(`entry-line-vat-${tva(lExacte).id}`)).toContainText(materiel.code);
	await expect(page.getByTestId(`entry-line-vat-${base(lExacte).id}`)).toContainText(materiel.code);
	await capture(page, testInfo, '04-fiche-ecriture-appariee');

	// 6. Une charge gelée, une période verrouillée jusqu'à hier : les deux écritures grisées — le
	//    code TVA est figé sous verrou, même pour l'Administrateur (décision du mainteneur,
	//    Epic 84). Verrou levé, le défaut de 4000 change après l'affichage : le serveur, qui
	//    recalcule, refuse le lien (`VAT_PAIRING_NO_LONGER_MATCHES`).
	ctx = await authedApiContext(page);
	let lExacte2: Ligne[];
	try {
		const gel = await ctx.post(`/api/v1/accounts/${c4410.id}/freeze`, { data: { fullThrough: hier } });
		expect(gel.ok(), `gel : ${gel.status()} ${await gel.text()}`).toBeTruthy();
		const lock = await ctx.post('/api/v1/companies/current/books-lock', { data: { through: hier } });
		expect(lock.ok(), `verrou : ${lock.status()} ${await lock.text()}`).toBeTruthy();
		lExacte2 = await lignesDe(ctx, exacte2);
	} finally {
		await disposeContextSafe(ctx);
	}
	try {
		await page.goto('/journal-entries/vat-recoding?vue=appariement');
		await page.getByTestId('vat-recoding-pairing-from').fill(debut);
		await page.getByTestId('vat-recoding-pairing-to').fill(`${annee}-12-31`);
		await page.getByTestId('vat-recoding-pairing-show').click();
		await expect(page.getByTestId(`vat-recoding-pairing-entry-${gelee}`)).toHaveAttribute('data-state', 'refused');
		await expect(page.getByTestId(`vat-recoding-pairing-entry-cause-${gelee}`)).toBeVisible();
		await expect(page.getByTestId(`vat-recoding-pairing-entry-${exacte2}`)).toHaveAttribute('data-state', 'refused');
		await expect(page.getByTestId(`vat-recoding-pairing-entry-cause-${exacte2}`)).toContainText('La période est verrouillée');
		await expect(page.getByTestId(`vat-recoding-pairing-entry-locked-${exacte2}`)).toHaveCount(0);
		await expect(page.getByTestId(`vat-recoding-pairing-check-${tva(lExacte2).id}`)).toBeDisabled();
		await capture(page, testInfo, '05-ecriture-gelee-et-verrou');

		// Le verrou levé, l'écriture redevient appariable.
		ctx = await authedApiContext(page);
		try {
			const leve = await ctx.post('/api/v1/companies/current/books-lock/release', {
				data: { through: null, motif: 'Fin du verrou du test E2E 82-4b' },
			});
			expect(leve.ok(), `verrou levé : ${leve.status()} ${await leve.text()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.getByTestId('vat-recoding-pairing-show').click();
		await expect(page.getByTestId(`vat-recoding-pairing-check-${tva(lExacte2).id}`)).toBeEnabled();

		ctx = await authedApiContext(page);
		try {
			// Le lot des défauts ne remplace pas un défaut posé : le `PUT` du compte le change.
			const relu = ((await (await ctx.get('/api/v1/accounts')).json()) as (Compte & {
				name: string;
				accountType: string;
				postable: boolean;
			})[]).find((a) => a.id === c4000.id)!;
			const change = await ctx.put(`/api/v1/accounts/${relu.id}`, {
				data: {
					name: relu.name,
					accountType: relu.accountType,
					role: relu.role,
					postable: relu.postable,
					defaultVatCodeId: investissement.id,
					version: relu.version,
				},
			});
			expect(change.ok(), `défaut changé : ${change.status()} ${await change.text()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await page.getByTestId(`vat-recoding-pairing-check-${tva(lExacte2).id}`).check();
		await page.getByTestId('vat-recoding-pairing-apply').click();
		await expect(page.getByTestId('vat-recoding-report-summary')).toHaveText('Écritures appariées : 0 · refusées : 1');
		await expect(page.getByTestId(`vat-recoding-report-refused-${exacte2}`)).toContainText(
			'la proposition a changé depuis l’affichage',
		);
		await capture(page, testInfo, '07-compte-rendu-proposition-changee');
	} finally {
		ctx = await authedApiContext(page);
		try {
			await ctx.post(`/api/v1/accounts/${c4410.id}/freeze/release`, { data: { fullThrough: null, motif: 'Fin du test E2E 82-4b' } });
			await ctx.post('/api/v1/companies/current/books-lock/release', { data: { through: null, motif: 'Fin du test E2E 82-4b' } });
		} finally {
			await disposeContextSafe(ctx);
		}
	}
});
