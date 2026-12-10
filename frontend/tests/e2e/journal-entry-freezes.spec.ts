import path from 'node:path';
import { test, expect, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

/**
 * Tests E2E — la fiche d'une écriture dit pourquoi elle est figée (Story 88-2, AC-7, AC-8).
 *
 * Comptes créés par l'API à numéro unique, une écriture datée avant la borne, les gels posés par
 * l'API :
 *
 * - **gel complet** : le motif `ACCOUNT_FROZEN_FULL` nomme le compte et dit le remède, sans
 *   *Modifier* ni *Supprimer* (revue de code P1, M2) ;
 * - **deux gels** (gel complet d'un compte, gel des montants de l'autre) : la ligne « Aussi : »
 *   nomme le second ;
 * - **gel des montants** : la fiche dit ce qui reste permis, offre *Modifier* sans *Supprimer* ;
 *   au formulaire, la date et les montants sont grisés, et le libellé se modifie (`200`).
 *
 * Les gels sont levés en `finally`. Captures (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est
 * posé, sinon dans la sortie du test — hors dépôt.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Montage {
	ctx: APIRequestContext;
	a: { id: number; number: string };
	b: { id: number; number: string };
	ecriture: number;
	libelle: string;
	borne: string;
}

/** Deux comptes à numéro unique et une écriture datée avant la borne (`a` au débit). */
async function monter(page: Page, ctx: APIRequestContext): Promise<Montage> {
	const jour = todayInZurich();
	const borne = ajouterJoursIso(jour, -1);
	const date = ajouterJoursIso(jour, -3);
	test.skip(
		date.slice(0, 4) !== jour.slice(0, 4),
		'du 1er au 3 janvier, l’écriture d’avant la borne tomberait hors de l’exercice semé',
	);
	const suffixe = `${Date.now()}`.slice(-5) + `${Math.floor(Math.random() * 10)}`;
	const creer = async (prefixe: string, accountType: string) => {
		const res = await ctx.post('/api/v1/accounts', {
			data: { number: `${prefixe}${suffixe}`, name: `Plus strict ${prefixe}`, accountType, postable: true },
		});
		expect(res.ok(), `création du compte : ${res.status()}`).toBeTruthy();
		return (await res.json()) as { id: number; number: string };
	};
	const a = await creer('G', 'Asset');
	const b = await creer('H', 'Revenue');
	const libelle = `Écriture du plus strict ${suffixe}`;
	const created = await ctx.post('/api/v1/journal-entries', {
		data: {
			entryDate: date,
			journal: 'OD',
			description: libelle,
			lines: [
				{ accountId: a.id, debit: '42.00', credit: '0.00' },
				{ accountId: b.id, debit: '0.00', credit: '42.00' },
			],
		},
	});
	expect(created.status(), await created.text()).toBe(201);
	const ecriture = ((await created.json()) as { id: number }).id;
	void page;
	return { ctx, a, b, ecriture, libelle, borne };
}

async function geler(ctx: APIRequestContext, id: number, data: Record<string, string>) {
	const res = await ctx.post(`/api/v1/accounts/${id}/freeze`, { data });
	expect(res.status(), await res.text()).toBe(200);
}

async function lever(ctx: APIRequestContext, id: number, data: Record<string, null>) {
	await ctx.post(`/api/v1/accounts/${id}/freeze/release`, {
		data: { ...data, motif: 'Fin du test E2E' },
	});
}

test('gel complet : la fiche dit le motif et son remède, ni Modifier ni Supprimer', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let m: Montage | undefined;
	try {
		m = await monter(page, ctx);
		await geler(ctx, m.a.id, { fullThrough: m.borne });
		await page.goto(`/journal-entries/${m.ecriture}`);
		// Revue de code P1 (M2) : le motif `ACCOUNT_FROZEN_FULL` garde la parole et son
		// remède ; la phrase des gels ne le répète pas.
		const motif = page.getByTestId('modification-blocked-reason');
		await expect(motif).toContainText(
			`Le compte ${m.a.number} de cette écriture est gelé complètement`,
		);
		await expect(motif).toContainText('lever le gel');
		await expect(page.getByTestId('edit-permission-notice')).toHaveCount(0);
		await expect(page.getByTestId('edit-entry')).toHaveCount(0);
		await expect(page.getByTestId('delete-entry')).toHaveCount(0);
		await page.screenshot({ path: capturePath(testInfo, '2-gel-complet') });

		// Deux gels : le gel des montants de l'autre compte, nommé par « Aussi : ».
		await geler(ctx, m.b.id, { amountsThrough: m.borne });
		await page.reload();
		await expect(page.getByTestId('edit-permission-others')).toContainText('Aussi :');
		await expect(page.getByTestId('edit-permission-others')).toContainText(
			`Les montants du compte ${m.b.number} sont gelés`,
		);
		await page.screenshot({ path: capturePath(testInfo, '2-deux-gels') });
	} finally {
		if (m) {
			await lever(ctx, m.a.id, { fullThrough: null });
			await lever(ctx, m.b.id, { amountsThrough: null });
		}
		await disposeContextSafe(ctx);
	}
});

test('gel des montants : « Modifier » sans « Supprimer », le libellé se modifie', async ({
	page,
}, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let m: Montage | undefined;
	try {
		m = await monter(page, ctx);
		await geler(ctx, m.a.id, { amountsThrough: m.borne });
		await page.goto(`/journal-entries/${m.ecriture}`);
		const avis = page.getByTestId('edit-permission-notice');
		await expect(avis).toContainText(`Les montants du compte ${m.a.number} sont gelés`);
		await expect(avis).toContainText(
			// Story 82-2b (C-82-2-25) : la phrase nomme aussi le code TVA.
			'le journal, le libellé, le code TVA et les comptes analytiques restent modifiables',
		);
		await expect(page.getByTestId('delete-entry')).toHaveCount(0);
		await page.screenshot({ path: capturePath(testInfo, '2-gel-montants') });

		await page.getByTestId('edit-entry').click();
		await expect(page.locator('#entry-description')).toHaveValue(m.libelle);
		await expect(page.getByTestId('journal-entry-amounts-frozen')).toBeVisible();
		await expect(page.locator('#entry-date')).toBeDisabled();
		await expect(page.getByTestId('journal-entry-line-debit-0')).toBeDisabled();
		await page.screenshot({ path: capturePath(testInfo, '2-gel-montants-formulaire') });

		await page.fill('#entry-description', `${m.libelle} corrigé`);
		const reponse = page.waitForResponse(
			(r) => r.url().endsWith(`/api/v1/journal-entries/${m!.ecriture}`) && r.request().method() === 'PUT',
		);
		await page.getByTestId('journal-entry-submit').click();
		expect((await reponse).status()).toBe(200);
		const relu = await ctx.get(`/api/v1/journal-entries/${m.ecriture}`);
		expect(((await relu.json()) as { description: string }).description).toBe(`${m.libelle} corrigé`);
	} finally {
		if (m) await lever(ctx, m.a.id, { amountsThrough: null });
		await disposeContextSafe(ctx);
	}
});
