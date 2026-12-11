/**
 * Story 100-1 (#2056) — imprimer le plan comptable (PDF) et l'exporter (CSV), avec ou sans les
 * comptes archivés.
 *
 * Le PDF d'E2E est en profil release (compressé) : le test contrôle la signature `%PDF-`, le nom du
 * fichier et le CSV ; le texte du PDF est lu par le test d'intégration non compressé
 * (`crates/kesh-api/tests/accounts_export_e2e.rs`).
 *
 * Pattern download : `waitForEvent('download')`, `saveAs`, puis `fs.readFile` — jamais `path()`.
 */

import { expect, test, type Page } from '@playwright/test';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createAccountViaApi, createUser, USER_PASSWORD } from './helpers/api-fixtures';

const NUMERO_ARCHIVE = '6789';
const NUMERO_ACTIF = '6788';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, username: string, password: string): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Deux comptes dédiés, dont un archivé. */
async function preparerComptes(page: Page): Promise<void> {
	await login(page, 'admin', 'admin123');
	const ctx = await authedApiContext(page);
	try {
		await createAccountViaApi(ctx, { number: NUMERO_ACTIF, name: 'Export actif', accountType: 'Expense' });
		const id = await createAccountViaApi(ctx, {
			number: NUMERO_ARCHIVE,
			name: 'Export archive',
			accountType: 'Expense',
		});
		const res = await ctx.put(`/api/v1/accounts/${id}/archive`, { data: { version: 1 } });
		expect(res.ok(), `archivage : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
}

async function telecharger(page: Page, testid: string): Promise<{ nom: string; octets: Buffer }> {
	const attente = page.waitForEvent('download');
	await page.getByTestId(testid).click();
	const download = await attente;
	const fichier = path.join(os.tmpdir(), `kesh-100-1-${Date.now()}-${Math.random()}`);
	await download.saveAs(fichier);
	const octets = fs.readFileSync(fichier);
	fs.unlinkSync(fichier);
	return { nom: download.suggestedFilename(), octets };
}

test('Comptable : le plan se télécharge en PDF et en CSV, avec ou sans les archivés', async ({ page }) => {
	await preparerComptes(page);
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);
	await page.goto('/accounts');
	await expect(page.getByTestId('account-print-pdf-button')).toBeVisible();
	const caseImpression = page.getByTestId('account-print-include-archived');
	await expect(caseImpression).not.toBeChecked();

	// PDF, case décochée.
	const pdf = await telecharger(page, 'account-print-pdf-button');
	expect(pdf.octets.subarray(0, 5).toString('latin1')).toBe('%PDF-');
	expect(pdf.nom).toMatch(/^kesh-plan-comptable-.*-\d{4}-\d{2}-\d{2}\.pdf$/);

	// CSV sans archivés : le compte archivé n'y est pas.
	const sans = await telecharger(page, 'account-export-csv-button');
	expect(sans.nom).toMatch(/^kesh-plan-comptable-.*-\d{4}-\d{2}-\d{2}\.csv$/);
	const csvSans = sans.octets.toString('utf8');
	expect(csvSans.startsWith('﻿Niveau;NumeroCompte;NomCompte;Type;Etat')).toBe(true);
	expect(csvSans).toContain(`;${NUMERO_ACTIF};Export actif;charge;ouvert`);
	expect(csvSans).not.toContain(NUMERO_ARCHIVE);

	// Case cochée : il y est, marqué « archive ».
	await caseImpression.check();
	const avec = await telecharger(page, 'account-export-csv-button');
	expect(avec.octets.toString('utf8')).toContain(`;${NUMERO_ARCHIVE};Export archive;charge;archive`);
	const pdfAvec = await telecharger(page, 'account-print-pdf-button');
	expect(pdfAvec.octets.subarray(0, 5).toString('latin1')).toBe('%PDF-');
	expect(pdfAvec.octets.length).toBeGreaterThan(0);

	// La case d'impression ne suit pas celle de l'écran, ni l'inverse.
	await expect(page.getByTestId('account-show-archived-toggle')).not.toBeChecked();
});

test('Consultation : les mêmes boutons, le même téléchargement', async ({ page }) => {
	const lecteur = await createUser(page, 'Consultation');
	await login(page, lecteur, USER_PASSWORD);
	await page.goto('/accounts');
	await expect(page.getByTestId('account-print-pdf-button')).toBeVisible();
	await expect(page.getByTestId('account-export-csv-button')).toBeVisible();
	await expect(page.getByTestId('account-create-button')).toHaveCount(0);

	const pdf = await telecharger(page, 'account-print-pdf-button');
	expect(pdf.octets.subarray(0, 5).toString('latin1')).toBe('%PDF-');
	const csv = await telecharger(page, 'account-export-csv-button');
	expect(csv.octets.toString('utf8')).toContain('NumeroCompte');
});
