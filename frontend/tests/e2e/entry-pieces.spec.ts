/**
 * Story 41-5 (#235) — les pièces justificatives d'une écriture, de l'écran au serveur.
 *
 * Ce que seul un E2E constate : que les octets d'un fichier traversent la frontière HTTP dans les deux sens,
 * que les verdicts des gels arrivent à l'écran, que la pièce d'une écriture supprimée reparaît dans le bandeau
 * et se rattache, et que `hasDocuments` compte la pièce jointe.
 *
 * Le verrou de période se lève en `finally` et au début du fichier : la société est partagée entre specs.
 * Fichiers et libellés fictifs ; sélecteurs par `data-testid`.
 */

import { readFile } from 'node:fs/promises';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	createJournalEntryViaApi,
	createUser,
	invoiceVersionViaApi,
	todayInZurich,
	USER_PASSWORD,
	wiredBankAccountViaApi,
} from './helpers/api-fixtures';
import { factureValidee, figer, prixUnique } from './helpers/factures';
import { ajouterJoursIso } from './helpers/dates';
import { nomDe120, verifierLargeurDeMain } from './helpers/largeur';

const PDF = Buffer.from(
	'%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n' +
		'3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n',
);
const TEXTE = Buffer.from('Ticket fictif : été, 12.50 CHF\n\u0000\u0001', 'utf8');

const pdf = (name: string) => ({ name, mimeType: 'application/pdf', buffer: PDF });
const texte = (name: string) => ({ name, mimeType: 'text/plain', buffer: TEXTE });

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function leverLeVerrou(ctx: APIRequestContext): Promise<void> {
	await ctx.post('/api/v1/companies/current/books-lock/release', {
		data: { through: null, motif: 'Fin du test E2E 41-5' },
	});
}

/** Efface ce qui reste à rattacher : le bandeau part vide. */
async function viderLeBandeau(ctx: APIRequestContext): Promise<void> {
	const res = await ctx.get('/api/v1/journal-entry-documents');
	expect(res.ok(), `pièces à rattacher : ${res.status()}`).toBeTruthy();
	for (const p of (await res.json()) as { id: number }[]) {
		expect((await ctx.delete(`/api/v1/journal-entry-documents/${p.id}`)).status()).toBe(204);
	}
}

/** Joint par l'API, pour les scénarios qui commencent après. Rend l'identifiant de la pièce. */
async function joindreParApi(
	ctx: APIRequestContext,
	entryId: number,
	file: { name: string; mimeType: string; buffer: Buffer },
): Promise<number> {
	const res = await ctx.post(`/api/v1/journal-entries/${entryId}/documents`, { multipart: { file } });
	expect(res.status(), await res.text()).toBe(201);
	return ((await res.json()) as { document: { id: number } }).document.id;
}

/** Une écriture datée de `veille`, puis la période verrouillée jusqu'à ce jour. Rend son identifiant. */
async function ecritureSousVerrou(page: Page, ctx: APIRequestContext, libelle: string, veille: string): Promise<number> {
	// Datée d'aujourd'hui par l'aide, puis ramenée à la veille : le verrou ne va pas jusqu'au jour même.
	const id = await createJournalEntryViaApi(page, libelle, '41.53');
	const e = (await (await ctx.get(`/api/v1/journal-entries/${id}`)).json()) as {
		version: number;
		journal: string;
		description: string;
		lines: { accountId: number; debit: string; credit: string }[];
	};
	const put = await ctx.put(`/api/v1/journal-entries/${id}`, {
		data: {
			entryDate: veille,
			journal: e.journal,
			description: e.description,
			version: e.version,
			lines: e.lines.map(({ accountId, debit, credit }) => ({ accountId, debit, credit })),
		},
	});
	expect(put.ok(), `date : ${put.status()} ${await put.text()}`).toBeTruthy();
	const lock = await ctx.post('/api/v1/companies/current/books-lock', { data: { through: veille } });
	expect(lock.ok(), `verrou : ${lock.status()} ${await lock.text()}`).toBeTruthy();
	return id;
}

const ligne = (page: Page, nom: string) => page.getByTestId('entry-pieces-list').locator('li').filter({ hasText: nom });

async function numerosDuPlan(page: Page): Promise<[string, string]> {
	const ctx = await authedApiContext(page);
	try {
		const comptes = (await (await ctx.get('/api/v1/accounts?includeArchived=false')).json()) as { number: string }[];
		const premier = (re: RegExp) => comptes.find((a) => re.test(a.number))!.number;
		return [premier(/^10[0-9]{2}$/), premier(/^3[0-9]{3}$/)];
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** L'onglet Journal des Rapports, sur l'exercice le plus récent. */
async function journalUrl(page: Page): Promise<string> {
	const ctx = await authedApiContext(page);
	try {
		const fys = (await (await ctx.get('/api/v1/fiscal-years')).json()) as { id: number; startDate: string; endDate: string }[];
		const fy = fys.sort((x, y) => y.startDate.localeCompare(x.startDate))[0];
		return `/reports?tab=journals&fy=${fy.id}&from=${fy.startDate}&to=${fy.endDate}`;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	const page = await browser.newPage();
	try {
		await login(page);
		const ctx = await authedApiContext(page);
		try {
			await leverLeVerrou(ctx);
			await viderLeBandeau(ctx);
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);
	} finally {
		await page.close();
	}
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test('saisir, suivre le lien, joindre deux fichiers, voir, télécharger à l’octet près, effacer', async ({ page }) => {
	await login(page);
	const [debit, credit] = await numerosDuPlan(page);
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await page.fill('#entry-description', `E2E 41-5 saisie ${Date.now()}`);
	await page.locator('input[inputmode="decimal"]').nth(0).fill('41.50');
	await page.locator('input[inputmode="decimal"]').nth(3).fill('41.50');
	const champs = page.locator('input[aria-autocomplete="list"]');
	for (const [i, numero] of [debit, credit].entries()) {
		await champs.nth(i).fill(numero);
		await page.getByRole('listbox').getByRole('option').first().click();
	}
	await page.getByTestId('journal-entry-submit').click();
	await page.locator('[data-sonner-toast][data-type="success"] [data-button]').click();
	await expect(page).toHaveURL(/\/journal-entries\/\d+#pieces$/);
	await expect(page.getByTestId('entry-pieces')).toBeInViewport();
	await expect(page.getByTestId('entry-pieces-none')).toBeVisible();

	await page.getByTestId('entry-pieces-input').setInputFiles([pdf('facture.pdf'), texte('ticket été.txt')]);
	await expect(ligne(page, 'facture.pdf')).toBeVisible();
	await expect(ligne(page, 'ticket été.txt')).toBeVisible();

	await ligne(page, 'facture.pdf').locator('[data-testid^="entry-pieces-view-"]').click();
	await expect(page.locator('[data-page="1"]')).toHaveAttribute('data-drawn', 'true');
	// Le texte ne s'affiche pas : il se télécharge, tel qu'il est parti.
	await ligne(page, 'ticket été.txt').locator('[data-testid^="entry-pieces-view-"]').click();
	await expect(page.getByTestId('document-preview-pdf')).toHaveCount(0);
	const attente = page.waitForEvent('download');
	await page.getByTestId('document-preview-download').click();
	const recu = await attente;
	expect(recu.suggestedFilename()).toBe('ticket été.txt');
	expect((await readFile(await recu.path())).equals(TEXTE)).toBe(true);

	const axe = await new AxeBuilder({ page })
		.withTags(['wcag2a', 'wcag2aa'])
		.include('[data-testid="entry-pieces"]')
		.analyze();
	expect(axe.violations).toEqual([]);

	await ligne(page, 'facture.pdf').locator('[data-testid^="entry-pieces-delete-entryDocument-"]').click();
	await expect(page.getByTestId('entry-piece-delete-dialog')).toContainText('Effacer « facture.pdf » ?');
	await page.getByTestId('entry-piece-delete-confirm').click();
	await expect(ligne(page, 'facture.pdf')).toHaveCount(0);
	await expect(ligne(page, 'ticket été.txt')).toBeVisible();
});

test('supprimer l’écriture : la pièce passe au bandeau, puis à une autre écriture', async ({ page }) => {
	await login(page);
	const tag = Date.now();
	const origine = await createJournalEntryViaApi(page, `E2E 41-5 origine ${tag}`, '41.51');
	const cible = await createJournalEntryViaApi(page, `E2E 41-5 cible ${tag}`, '41.52');
	const ctx = await authedApiContext(page);
	try {
		const piece = await joindreParApi(ctx, origine, pdf(`bandeau-${tag}.pdf`));
		await page.goto(`/journal-entries/${origine}`);
		await expect(ligne(page, `bandeau-${tag}.pdf`)).toBeVisible();
		await page.getByTestId('delete-entry').click();
		await expect(page.getByTestId('delete-entry-pieces')).toContainText('elles ne sont pas effacées');
		await page.getByTestId('delete-entry-confirm').click();
		// La page ramène d'elle-même à la liste, une fois la suppression faite.
		await expect(page).toHaveURL(/\/journal-entries$/);

		const rang = page.getByTestId(`unattached-piece-${piece}`);
		await expect(rang).toContainText(`bandeau-${tag}.pdf`);
		await expect(rang).toContainText(`E2E 41-5 origine ${tag}`);
		await page.getByTestId(`unattached-piece-attach-${piece}`).click();
		await page.getByTestId('attach-piece-description').fill(`E2E 41-5 cible ${tag}`);
		await page.getByTestId('attach-piece-search-submit').click();
		// La recherche rend les écritures qui portent l'un des mots : la cible y est, aucune n'est choisie d'avance.
		await expect(page.getByTestId(`attach-piece-entry-${cible}`)).toBeVisible();
		await expect(page.getByTestId('attach-piece-confirm')).toBeDisabled();
		await page.getByTestId(`attach-piece-entry-${cible}`).check();
		await page.getByTestId('attach-piece-confirm').click();
		await expect(rang).toHaveCount(0);

		await page.goto(`/journal-entries/${cible}`);
		await expect(ligne(page, `bandeau-${tag}.pdf`)).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('période verrouillée : joindre passe, effacer est refusé avec la raison', async ({ page }) => {
	await login(page);
	const jour = todayInZurich();
	const veille = ajouterJoursIso(jour, -1);
	test.skip(veille.slice(0, 4) !== jour.slice(0, 4), 'le 1er janvier, la veille tombe hors de l’exercice semé');
	const ctx = await authedApiContext(page);
	try {
		const id = await ecritureSousVerrou(page, ctx, `E2E 41-5 verrou ${Date.now()}`, veille);

		await page.goto(`/journal-entries/${id}`);
		const phrase = page.getByTestId('entry-pieces-delete-refused');
		await expect(phrase).toContainText(
			'Une pièce jointe à cette écriture ne peut pas être effacée : La période est verrouillée jusqu’au',
		);
		await expect(page.getByTestId('entry-pieces-none')).toBeVisible();
		await page.getByTestId('entry-pieces-input').setInputFiles(pdf('sous-verrou.pdf'));
		await expect(ligne(page, 'sous-verrou.pdf')).toBeVisible();
		const effacer = ligne(page, 'sous-verrou.pdf').locator('[data-testid^="entry-pieces-delete-entryDocument-"]');
		await expect(effacer).toBeDisabled();
		await expect(effacer).toHaveAttribute('aria-describedby', (await phrase.getAttribute('id'))!);

		// Le serveur dit la même chose que l'écran.
		const docs = (await (await ctx.get(`/api/v1/journal-entries/${id}/documents`)).json()) as { id: number; kind: string }[];
		const piece = docs.find((d) => d.kind === 'entryDocument')!;
		const refus = await ctx.delete(`/api/v1/journal-entry-documents/${piece.id}`);
		expect(refus.status()).toBe(409);
		expect(((await refus.json()) as { error: { code: string } }).error.code).toBe('JOURNAL_ENTRY_DOCUMENT_FROZEN');
	} finally {
		await leverLeVerrou(ctx);
		await disposeContextSafe(ctx);
	}
});

test('période verrouillée : rattacher le dit au choix de l’écriture, avant l’envoi, puis passe', async ({ page }) => {
	await login(page);
	const jour = todayInZurich();
	const veille = ajouterJoursIso(jour, -1);
	test.skip(veille.slice(0, 4) !== jour.slice(0, 4), 'le 1er janvier, la veille tombe hors de l’exercice semé');
	const ctx = await authedApiContext(page);
	try {
		const tag = Date.now();
		const origine = await createJournalEntryViaApi(page, `E2E origine${tag}`, '41.56');
		const libre = await createJournalEntryViaApi(page, `E2E cible${tag} libre`, '41.57');
		const piece = await joindreParApi(ctx, origine, pdf(`verrou-${tag}.pdf`));
		expect((await ctx.delete(`/api/v1/journal-entries/${origine}`)).status()).toBe(204);
		const gelee = await ecritureSousVerrou(page, ctx, `E2E cible${tag} verrouillée`, veille);

		await page.goto('/journal-entries');
		await page.getByTestId(`unattached-piece-attach-${piece}`).click();
		await page.getByTestId('attach-piece-date-from').fill('');
		await page.getByTestId('attach-piece-date-to').fill('');
		await page.getByTestId('attach-piece-description').fill(`cible${tag}`);
		await page.getByTestId('attach-piece-search-submit').click();
		const phrase = page.getByTestId('attach-piece-delete-refused');
		const rattacher = page.getByTestId('attach-piece-confirm');

		await page.getByTestId(`attach-piece-entry-${libre}`).check();
		await expect(rattacher).toBeEnabled();
		await expect(phrase).toHaveText('');
		await page.getByTestId(`attach-piece-entry-${gelee}`).check();
		await expect(phrase).toContainText(
			'Une pièce jointe à cette écriture ne peut pas être effacée : La période est verrouillée jusqu’au',
		);
		await expect(phrase).toBeInViewport();
		await expect(rattacher).toHaveAttribute('aria-describedby', (await phrase.getAttribute('id'))!);
		const axe = await new AxeBuilder({ page }).include('[data-testid="attach-piece-dialog"]').analyze();
		expect(axe.violations.map((v) => v.id)).toEqual([]);

		await rattacher.click();
		await expect(page.getByTestId(`unattached-piece-${piece}`)).toHaveCount(0);
		await page.goto(`/journal-entries/${gelee}`);
		await expect(
			ligne(page, `verrou-${tag}.pdf`).locator('[data-testid^="entry-pieces-delete-entryDocument-"]'),
		).toBeDisabled();
	} finally {
		await leverLeVerrou(ctx);
		await disposeContextSafe(ctx);
	}
});

test('rattacher au clavier : une écriture refusée au choix rend le focus à sa ligne, Tab mène à la suivante', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const tag = Date.now();
		const origine = await createJournalEntryViaApi(page, `E2E origine${tag}`, '41.58');
		for (const n of [1, 2]) await createJournalEntryViaApi(page, `E2E clavier${tag} ${n}`, '41.59');
		const piece = await joindreParApi(ctx, origine, pdf(`clavier-${tag}.pdf`));
		expect((await ctx.delete(`/api/v1/journal-entries/${origine}`)).status()).toBe(204);

		await page.goto('/journal-entries');
		await page.getByTestId(`unattached-piece-attach-${piece}`).click();
		await page.getByTestId('attach-piece-description').fill(`clavier${tag}`);
		await page.getByTestId('attach-piece-search-submit').click();
		const choix = page.getByTestId('attach-piece-results').locator('input[type="radio"]');
		await expect(choix).toHaveCount(2);
		const id = await choix.first().inputValue();
		// Le verdict seul est simulé : c'est le focus d'un vrai navigateur qu'on éprouve ici.
		await page.route(`**/api/v1/journal-entries/${id}`, async (route) => {
			const res = await route.fetch();
			const body = await res.json();
			const cause = { code: 'ACCOUNT_FROZEN_FULL', label: '1000', details: { accountNumber: '1000', through: '2026-06-30' } };
			body.editPermission.attachDocument = { verdict: 'refused', cause };
			await route.fulfill({ response: res, json: body });
		});
		await choix.first().focus();
		await page.keyboard.press('Space');
		await expect(page.getByTestId(`attach-piece-refused-${id}`)).toContainText('gelé complètement');
		await expect(choix.first()).toBeDisabled();
		await expect(page.getByTestId(`attach-piece-row-${id}`)).toBeFocused();
		await page.keyboard.press('Tab');
		await expect(choix.nth(1)).toBeFocused();
		await page.keyboard.press('Space');
		await expect(choix.nth(1)).toBeChecked();
		await expect(page.getByTestId('attach-piece-confirm')).toBeEnabled();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('Rapports, Journal : l’icône d’une écriture qui n’a qu’une pièce jointe l’ouvre', async ({ page }) => {
	await login(page);
	const tag = Date.now();
	const avec = await createJournalEntryViaApi(page, `E2E 41-5 journal avec ${tag}`, '41.54');
	const sans = await createJournalEntryViaApi(page, `E2E 41-5 journal sans ${tag}`, '41.55');
	const ctx = await authedApiContext(page);
	try {
		await joindreParApi(ctx, avec, pdf('journal.pdf'));
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(await journalUrl(page));
	await expect(page.getByTestId(`journal-entry-header-${sans}`)).toBeVisible({ timeout: 10_000 });
	await expect(page.getByTestId(`journal-entry-documents-${sans}`)).toHaveCount(0);
	await page.getByTestId(`journal-entry-documents-${avec}`).click();
	await expect(page.locator('[data-page="1"]')).toHaveAttribute('data-drawn', 'true');
});

test('Consultation : la liste, l’aperçu et le bandeau, aucun geste', async ({ page }) => {
	await login(page);
	const tag = Date.now();
	const gardee = await createJournalEntryViaApi(page, `E2E 41-5 lecture ${tag}`, '41.56');
	const perdue = await createJournalEntryViaApi(page, `E2E 41-5 perdue ${tag}`, '41.57');
	const ctx = await authedApiContext(page);
	let orpheline: number;
	try {
		await joindreParApi(ctx, gardee, pdf('lecture.pdf'));
		orpheline = await joindreParApi(ctx, perdue, texte('perdue.txt'));
		expect((await ctx.delete(`/api/v1/journal-entries/${perdue}`)).ok()).toBeTruthy();
		const lecteur = await createUser(page, 'Consultation');
		await clearAuthStorage(page);
		await login(page, lecteur, USER_PASSWORD);

		await page.goto(`/journal-entries/${gardee}`);
		await ligne(page, 'lecture.pdf').locator('[data-testid^="entry-pieces-view-"]').click();
		await expect(page.locator('[data-page="1"]')).toHaveAttribute('data-drawn', 'true');
		await expect(page.getByTestId('entry-pieces-attach')).toHaveCount(0);
		await expect(page.getByTestId('entry-pieces').locator('[data-testid^="entry-pieces-delete-entryDocument-"]')).toHaveCount(0);

		await page.goto('/journal-entries');
		await expect(page.getByTestId(`unattached-piece-download-${orpheline}`)).toBeVisible();
		await expect(page.getByTestId(`unattached-piece-attach-${orpheline}`)).toHaveCount(0);
		await expect(page.getByTestId(`unattached-piece-delete-${orpheline}`)).toHaveCount(0);
	} finally {
		await viderLeBandeau(ctx);
		await disposeContextSafe(ctx);
	}
});

test('joindre, puis télécharger du bandeau : le focus revient au bouton, ou va au titre si la pièce a disparu', async ({ page }) => {
	await login(page);
	const id = await createJournalEntryViaApi(page, `E2E 41-6 focus ${Date.now()}`, '41.59');
	const ctx = await authedApiContext(page);
	try {
		const presente = await joindreParApi(ctx, id, texte('presente.txt'));
		const disparue = await joindreParApi(ctx, id, pdf('disparue.pdf'));
		expect((await ctx.delete(`/api/v1/journal-entries/${id}`)).ok()).toBeTruthy();
		// Le téléchargement dure : le navigateur a le temps de retirer le focus à un bouton désactivé.
		await page.route('**/api/v1/journal-entry-documents/*', async (route) => {
			await new Promise((r) => setTimeout(r, 400));
			await route.continue();
		});
		await page.route('**/api/v1/journal-entries/*/documents', async (route) => {
			if (route.request().method() === 'POST') await new Promise((r) => setTimeout(r, 400));
			await route.continue();
		});
		const autre = await createJournalEntryViaApi(page, `E2E 41-6 focus joindre ${Date.now()}`, '41.60');
		await page.goto(`/journal-entries/${autre}`);
		const joindre = page.getByTestId('entry-pieces-attach');
		await joindre.focus();
		await page.getByTestId('entry-pieces-input').setInputFiles(pdf('focus.pdf'));
		await expect(joindre).toBeDisabled();
		await expect(ligne(page, 'focus.pdf')).toBeVisible();
		await expect.soft(joindre, 'Joindre').toBeFocused();

		await page.goto('/journal-entries');

		const garde = page.getByTestId(`unattached-piece-download-${presente}`);
		await garde.focus();
		const attente = page.waitForEvent('download');
		await page.keyboard.press('Enter');
		await expect(garde).toBeDisabled();
		await attente;
		await expect(garde).toBeEnabled();
		await expect.soft(garde, 'Télécharger, réussi').toBeFocused();

		expect((await ctx.delete(`/api/v1/journal-entry-documents/${disparue}`)).status()).toBe(204);
		await page.getByTestId(`unattached-piece-download-${disparue}`).focus();
		await page.keyboard.press('Enter');
		await expect(page.getByTestId(`unattached-piece-${disparue}`)).toHaveCount(0);
		await expect.soft(page.getByTestId('unattached-pieces').getByRole('heading'), 'pièce disparue').toBeFocused();
	} finally {
		await viderLeBandeau(ctx);
		await disposeContextSafe(ctx);
	}
});

test('un nom de 120 caractères sans espace n’élargit ni la fiche ni la liste', async ({ page }) => {
	await login(page);
	const nom = `${nomDe120(false)}.txt`;
	const id = await createJournalEntryViaApi(page, `E2E 41-5 largeur ${Date.now()}`, '41.58');
	const ctx = await authedApiContext(page);
	try {
		const piece = await joindreParApi(ctx, id, texte(nom));
		await page.goto(`/journal-entries/${id}`);
		await expect(ligne(page, nom)).toBeVisible();
		await verifierLargeurDeMain(page);
		expect((await ctx.delete(`/api/v1/journal-entries/${id}`)).ok()).toBeTruthy();
		await page.goto('/journal-entries');
		await expect(page.getByTestId(`unattached-piece-${piece}`)).toBeVisible();
		await verifierLargeurDeMain(page);
	} finally {
		await viderLeBandeau(ctx);
		await disposeContextSafe(ctx);
	}
});

// Story 115-2a (#1713) — la liste de la page datait : lire le justificatif n'émet pas la facture.
test('facture dévalidée puis revalidée, la page restée ouverte : « Voir » ne la fige pas', async ({ page }) => {
	await login(page);
	await wiredBankAccountViaApi(page, 'CH9300762011623852957');
	const ctx = await authedApiContext(page);
	try {
		const contact = await createContactWithAddressViaApi(page, `Client 115-2a ${Date.now()}`);
		const f = await factureValidee(ctx, contact, prixUnique(45));
		await figer(ctx, f.id);
		await page.goto(`/journal-entries/${f.journalEntryId}`);
		const voir = page.getByTestId(`entry-pieces-view-invoice-${f.id}`);
		await expect(voir).toBeVisible();

		const version = await invoiceVersionViaApi(ctx, f.id);
		const un = await ctx.post(`/api/v1/invoices/${f.id}/unvalidate`, { data: { version } });
		expect(un.ok(), `dévalidation : ${un.status()} ${await un.text()}`).toBeTruthy();
		const re = await ctx.post(`/api/v1/invoices/${f.id}/validate`);
		expect(re.ok(), `revalidation : ${re.status()} ${await re.text()}`).toBeTruthy();

		await voir.click();
		await expect(page.getByTestId('document-preview-error')).toContainText('PDF pas encore émis');
		if (process.env.KESH_CAPTURES_DIR) {
			await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/115-2a-plus-figee.png` });
		}
		const fiche = (await (await ctx.get(`/api/v1/invoices/${f.id}`)).json()) as { pdfFrozenAt: string | null };
		expect(fiche.pdfFrozenAt).toBeNull();
	} finally {
		await disposeContextSafe(ctx);
	}
});

// Story 115-3a (#1609) — l'état vient du serveur : une facture émise ailleurs, validée sans son PDF.
test('facture émise ailleurs, sans son original : « Voir » le dit et ne lit aucun PDF', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const contactId = await createContactWithAddressViaApi(page, `Client 115-3a ${Date.now()}`);
		const date = todayInZurich();
		const creee = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date,
				dueDate: date,
				lines: [{ description: 'Prestation fictive', quantity: '1', unitPrice: '100.00', vatRate: '0.00' }],
				external: { number: `WEB-3A-${Date.now()}`, totalInclVat: '100.00', vatTotal: '0.00' },
			},
		});
		expect(creee.status(), await creee.text()).toBe(201);
		const { id } = (await creee.json()) as { id: number };
		const validee = await ctx.post(`/api/v1/invoices/${id}/validate`);
		expect(validee.ok(), `validation : ${validee.status()} ${await validee.text()}`).toBeTruthy();
		const { journalEntryId } = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { journalEntryId: number };

		const lectures: string[] = [];
		page.on('request', (r) => {
			if (new URL(r.url()).pathname.endsWith(`/invoices/${id}/pdf`)) lectures.push(r.url());
		});
		await page.goto(`/journal-entries/${journalEntryId}`);
		await page.getByTestId(`entry-pieces-view-invoice-${id}`).click();
		await expect(page.getByTestId('entry-documents-not-issued')).toContainText("L'original de cette facture manque");
		await expect(page.getByTestId('document-preview-error')).toHaveCount(0);
		expect(lectures).toEqual([]);
	} finally {
		await disposeContextSafe(ctx);
	}
});
