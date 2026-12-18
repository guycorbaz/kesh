import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

/**
 * Tests E2E — Gestion des projets analytiques (Epic 19, Story 19-1).
 * Valide le câblage réel formulaire → API → arbre (create racine + sous-projet).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test.describe('Projets analytiques', () => {
	test('créer un projet racine puis un sous-projet → arbre 2 niveaux', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await login(page);
		await page.goto('/settings/projects');
		// ⚠️ L'assertion portait sur « Projets », qui n'est contenu dans le titre qu'EN FRANÇAIS
		// (`Projekte` en allemand). Elle serait restée verte ici et n'aurait cassé qu'en italien ou
		// en allemand — que la suite n'exécute pas (KF-043, #326). Le heading suffit à prouver que
		// la page a chargé ; son libellé est l'affaire du catalogue, pas du test. (Story 23-4.)
		// Le heading est ciblé par son RÔLE et sa page (l'URL désambiguïse), jamais par son
		// libellé — qui est traduit depuis la 23-4. `toBeVisible` seul ne discriminait plus rien :
		// on vérifie aussi que la liste de la page est là. (Passe 1 de revue de code.)
		await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
		await expect(page.getByTestId('project-new')).toBeVisible();

		// Projet racine.
		await page.getByTestId('project-new').click();
		await page.getByTestId('project-code').fill(`RENOV-${uniq}`);
		await page.getByTestId('project-name').fill('Rénovation chalet');
		await page.getByTestId('project-submit').click();

		const root = page
			.getByTestId('project-row')
			.filter({ hasText: `RENOV-${uniq}` });
		await expect(root).toBeVisible();

		// Sous-projet rattaché à la racine.
		await page.getByTestId('project-new').click();
		await page.getByTestId('project-code').fill(`TOIT-${uniq}`);
		await page.getByTestId('project-name').fill('Toiture');
		await page.locator('select').selectOption({ label: `RENOV-${uniq} — Rénovation chalet` });
		await page.getByTestId('project-submit').click();

		// Le sous-projet apparaît indenté sous sa racine.
		const child = page.getByTestId('project-child').filter({ hasText: `TOIT-${uniq}` });
		await expect(child).toBeVisible();
	});
});

/**
 * Story 98-5 (#1977) — un formulaire qui dit où corriger : l'erreur sous le champ, le curseur dessus,
 * le panneau de page. Données uniques par `Date.now()`.
 */
test.describe('Comptes analytiques — le formulaire qui dit où corriger', () => {
	const code = (page: import('@playwright/test').Page) =>
		page.getByRole('textbox', { name: 'Code', exact: true });
	const nom = (page: import('@playwright/test').Page) => page.getByRole('textbox', { name: 'Nom', exact: true });

	async function ouvrir(page: import('@playwright/test').Page) {
		await login(page);
		await page.goto('/settings/projects');
		await page.getByTestId('project-new').click();
		await expect(page.getByTestId('project-form')).toBeVisible();
	}

	test('1. champ vide : erreur sous le champ, aria-invalid, focus ; focus sur Code dès l’ouverture', async ({
		page,
	}) => {
		await ouvrir(page);
		await expect(code(page)).toBeFocused();
		await page.getByTestId('project-submit').click();
		await expect(code(page)).toHaveAttribute('aria-invalid', 'true');
		await expect(nom(page)).toHaveAttribute('aria-invalid', 'true');
		await expect(code(page)).toBeFocused();
		// La description accessible entière : l'aide d'abord, puis l'erreur de CE champ.
		await expect(code(page)).toHaveAccessibleDescription(
			/^32 caractères au plus\.\s*Le code du compte analytique est requis\.$/,
		);
		const idCode = (await code(page).getAttribute('id'))!;
		const champ = (await code(page).boundingBox())!;
		const message = (await page.locator(`[id="${idCode}-error"]`).boundingBox())!;
		expect(message.y).toBeGreaterThanOrEqual(champ.y + champ.height - 1);
	});

	test('2. au clavier seulement : corriger, Tab, Entrée', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		await page.getByTestId('project-submit').focus();
		await page.keyboard.press('Enter');
		await expect(code(page)).toBeFocused();
		await page.keyboard.type(`K-${uniq}`);
		await page.keyboard.press('Tab');
		// L'erreur de Code part à la sortie du champ, celle de Nom reste.
		await expect(code(page)).not.toHaveAttribute('aria-invalid', 'true');
		await expect(nom(page)).toHaveAttribute('aria-invalid', 'true');
		await expect(nom(page)).toBeFocused();
		await page.keyboard.type('Clavier');
		await page.keyboard.press('Enter');
		await expect(page.getByTestId('project-form')).toBeHidden();
		await expect(page.getByTestId('project-row').filter({ hasText: `K-${uniq}` })).toBeVisible();
	});

	test('3. code trop long : message sous Code, saisie intacte ; corrigé à 32, part à la sortie', async ({
		page,
	}) => {
		const uniq = `${Date.now()}`.slice(-8);
		await ouvrir(page);
		const long = `L${uniq}`.padEnd(33, 'x');
		await code(page).fill(long);
		await nom(page).fill('Trop long');
		await page.getByTestId('project-submit').click();
		await expect(code(page)).toHaveAttribute('aria-invalid', 'true');
		await expect(code(page)).toHaveValue(long);
		await expect(code(page)).toHaveAccessibleDescription(/dépasse 32/);
		await code(page).fill(long.slice(0, 32));
		await expect(code(page)).toHaveAttribute('aria-invalid', 'true'); // pas à la frappe
		await page.keyboard.press('Tab');
		await expect(code(page)).not.toHaveAttribute('aria-invalid', 'true');
		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-form')).toBeHidden();
		await expect(page.getByTestId('project-row').filter({ hasText: long.slice(0, 32) })).toBeVisible();
	});

	test('4. dates inversées : message sous Fin, focus sur Fin ; corrigée : créé', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		await code(page).fill(`D-${uniq}`);
		await nom(page).fill('Dates');
		await page.getByTestId('project-start').fill('31.12.2026');
		await page.getByTestId('project-end').fill('01.01.2026');
		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-end')).toHaveAttribute('aria-invalid', 'true');
		await expect(page.getByTestId('project-start')).not.toHaveAttribute('aria-invalid', 'true');
		await expect(page.getByTestId('project-end')).toBeFocused();
		await page.getByTestId('project-end').fill('01.01.2027');
		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-form')).toBeHidden();
	});

	test('5. doublon : « Ressource déjà existante » sous Code, focus sur Code, panneau ouvert', async ({
		page,
	}) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		for (let i = 0; i < 2; i++) {
			if (i === 1) await page.getByTestId('project-new').click();
			await code(page).fill(`X-${uniq}`);
			await nom(page).fill('Doublon');
			await page.getByTestId('project-submit').click();
		}
		await expect(code(page)).toHaveAttribute('aria-invalid', 'true');
		await expect(code(page)).toHaveAccessibleDescription(/Ressource déjà existante/);
		await expect(code(page)).toBeFocused();
		await expect(page.getByTestId('project-form')).toBeVisible();
	});

	test('6. panneau : Annuler, Échap, Modifier, enregistrement, focus, hauteur', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		// dans la page : aucun dialogue, la liste reste visible dessous
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await code(page).fill(`P-${uniq}`);
		await nom(page).fill('Panneau');
		// hauteur identique : champ Code et liste du parent
		const hCode = (await page.getByTestId('project-code').boundingBox())!.height;
		const hParent = (await page.getByTestId('project-parent').boundingBox())!.height;
		expect(hParent).toBe(hCode);
		// Annuler : ferme sans créer, focus sur « Nouveau »
		await page.getByTestId('project-cancel').click();
		await expect(page.getByTestId('project-form')).toBeHidden();
		await expect(page.getByTestId('project-new')).toBeFocused();
		// rouvert : vide
		await page.getByTestId('project-new').click();
		await expect(code(page)).toHaveValue('');
		// Échap, le focus dans le panneau : ferme sans créer, même focus
		await code(page).fill(`P-${uniq}`);
		await page.keyboard.press('Escape');
		await expect(page.getByTestId('project-form')).toBeHidden();
		await expect(page.getByTestId('project-new')).toBeFocused();
		await expect(page.getByTestId('project-row').filter({ hasText: `P-${uniq}` })).toHaveCount(0);
		// création réussie : focus sur « Nouveau »
		await page.getByTestId('project-new').click();
		await code(page).fill(`P-${uniq}`);
		await nom(page).fill('Panneau');
		await page.getByTestId('project-submit').click();
		const ligne = page.getByTestId('project-row').filter({ hasText: `P-${uniq}` });
		await expect(ligne).toBeVisible();
		await expect(page.getByTestId('project-new')).toBeFocused();
		// Modifier : reprend le compte ; Annuler puis Échap rendent le focus au bouton Modifier
		const modifier = ligne.getByTestId('project-edit').first();
		await modifier.click();
		await expect(code(page)).toHaveValue(`P-${uniq}`);
		await expect(code(page)).toBeFocused();
		await page.getByTestId('project-cancel').click();
		await expect(modifier).toBeFocused();
		await modifier.click();
		await page.keyboard.press('Escape');
		await expect(modifier).toBeFocused();
		// modification réussie : focus sur « Nouveau »
		await modifier.click();
		await nom(page).fill('Panneau modifié');
		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-form')).toBeHidden();
		await expect(ligne).toContainText('Panneau modifié');
		await expect(page.getByTestId('project-new')).toBeFocused();
	});

	test('7. une date à moitié saisie : message sous le champ, rien d’enregistré ; puis la date complète passe (98-6)', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		await code(page).fill(`H-${uniq}`);
		await nom(page).fill('Date incomplète');
		await page.getByTestId('project-start').click();
		await page.keyboard.type('4.12.20'); // année incomplète
		await page.getByTestId('project-end').click(); // quitte le champ
		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-form')).toBeVisible();
		const idDebut = (await page.getByTestId('project-start').getAttribute('id'))!;
		const erreurDebut = page.locator(`[id="${idDebut}-error"]`);
		await expect(erreurDebut).toBeVisible();
		await expect(page.getByTestId('project-start')).toHaveAttribute('aria-invalid', 'true');
		await expect(page.getByTestId('project-start')).toBeFocused();
		await expect(page.getByTestId('project-row').filter({ hasText: `H-${uniq}` })).toHaveCount(0);
		await page.getByTestId('project-start').fill('4.12.2026');
		await page.getByTestId('project-start').blur();
		await expect(page.getByTestId('project-start')).toHaveValue('04.12.2026');
		await expect(erreurDebut).toHaveCount(0);
		await page.getByTestId('project-submit').click();
		await expect(page.getByTestId('project-form')).toBeHidden();
		await expect(page.getByTestId('project-row').filter({ hasText: `H-${uniq}` })).toBeVisible();
	});

	test('7b. année sur deux chiffres ou absente : refusées avec le message ; texte illisible sous le champ', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		await code(page).fill(`Y-${uniq}`);
		await nom(page).fill('Année abrégée');
		for (const texte of ['4.12.26', '4.12', 'demain']) {
			await page.getByTestId('project-start').fill(texte);
			await page.getByTestId('project-submit').click();
			const idDebut = (await page.getByTestId('project-start').getAttribute('id'))!;
			await expect(page.locator(`[id="${idDebut}-error"]`)).toBeVisible();
			await expect(page.getByTestId('project-start')).toBeFocused();
		}
		await expect(page.getByTestId('project-row').filter({ hasText: `Y-${uniq}` })).toHaveCount(0);
	});

	test('7c. parcours : Début 4.12.2026 et Fin 31.12.2026, la liste montre le compte, « Modifier » rend les dates à la suisse', async ({ page }) => {
		const uniq = `${Date.now()}`;
		await ouvrir(page);
		await code(page).fill(`P98-${uniq}`);
		await nom(page).fill('Parcours dates');
		await page.getByTestId('project-start').fill('4.12.2026');
		await page.getByTestId('project-end').fill('31.12.2026');
		await page.getByTestId('project-submit').click();
		const ligne = page.getByTestId('project-row').filter({ hasText: `P98-${uniq}` });
		await expect(ligne).toBeVisible();
		await ligne.getByTestId('project-edit').click();
		await expect(page.getByTestId('project-start')).toHaveValue('04.12.2026');
		await expect(page.getByTestId('project-end')).toHaveValue('31.12.2026');
	});

	test('7d. langue du navigateur en-US : le champ montre 04.12.2026, non « mm/dd/yyyy » (#1978)', async ({ browser }) => {
		const contexte = await browser.newContext({ locale: 'en-US' });
		const page = await contexte.newPage();
		try {
			const uniq = `${Date.now()}`;
			await ouvrir(page);
			await code(page).fill(`E-${uniq}`);
			await nom(page).fill('Locale');
			await page.getByTestId('project-start').fill('4.12.2026');
			await page.getByTestId('project-start').blur();
			await expect(page.getByTestId('project-start')).toHaveValue('04.12.2026');
			expect(await page.getByTestId('project-start').getAttribute('type')).toBe('text');
		} finally {
			await contexte.close();
		}
	});

	test('8. axe : aucune violation sur le panneau vide, puis avec deux erreurs', async ({ page }) => {
		await ouvrir(page);
		const analyser = () =>
			new AxeBuilder({ page }).include('[data-testid="project-form"]').analyze();
		expect((await analyser()).violations).toEqual([]);
		await page.getByTestId('project-submit').click();
		await expect(code(page)).toHaveAttribute('aria-invalid', 'true');
		expect((await analyser()).violations).toEqual([]);
	});
});
