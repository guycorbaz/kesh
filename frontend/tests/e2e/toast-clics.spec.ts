/**
 * #2309 — un message de réussite laisse passer le clic vers ce qu'il couvre ; ses boutons et ses
 * liens restent cliquables. L'information, l'avertissement et l'erreur, à lire, continuent
 * d'intercepter ; un avertissement garde la pause au survol et le dépliage de la pile.
 *
 * L'horloge de la page est arrêtée une fois le premier message affiché : aucun message ne
 * disparaît pendant les mesures, quelle que soit la charge de la machine.
 *
 * Le recouvrement se fabrique en réduisant la hauteur de la fenêtre jusqu'à poser le bouton
 * « Nouveau produit » (en haut à droite) sous le message (en bas à droite).
 *
 * Aucun appel de l'application ne pose d'action sur une réussite : le cas se joue en ajoutant au
 * message réel les éléments que la bibliothèque rend (`data-button`, `data-close-button`, lien).
 */
import { test, expect, type Locator, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Crée un article par l'écran : la réussite « Produit créé » s'affiche. */
async function creerArticle(page: Page): Promise<Locator> {
	await page.clock.install();
	await login(page);
	await page.goto('/products');
	await saisirArticle(page);
	const toast = page.locator('[data-sonner-toast][data-type="success"]');
	await expect(toast).toBeVisible();
	await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 2000);
	return toast;
}

/** Depuis le catalogue : saisit un article et attend que la fiche se referme. */
async function saisirArticle(page: Page) {
	await page.getByTestId('product-list-new').click();
	await page.fill('#form-name', `Article 2309 ${Date.now()}-${Math.floor(Math.random() * 1e6)}`);
	await page.fill('#form-price', '10');
	await page.getByTestId('product-form-submit').click();
	// La fiche (un panneau, non un dialogue) s'est refermée.
	await expect(page.locator('#form-name')).toHaveCount(0);
}

async function boite(locator: Locator) {
	const box = await locator.boundingBox();
	expect(box, 'élément rendu').not.toBeNull();
	return box!;
}

/** La boîte du message une fois son animation d'entrée finie. */
async function boitePosee(toast: Locator) {
	let avant = '';
	await expect
		.poll(
			async () => {
				const apres = JSON.stringify(await boite(toast));
				const stable = apres === avant;
				avant = apres;
				return stable;
			},
			{ intervals: [150] },
		)
		.toBe(true);
	return boite(toast);
}

/** Réduit la fenêtre pour que le message couvre le centre du bouton. */
async function couvrir(page: Page, bouton: Locator, toast: Locator) {
	const t = await boitePosee(toast);
	const b = await boite(bouton);
	const largeur = page.viewportSize()!.width;
	await page.setViewportSize({
		width: largeur,
		height: Math.round(b.y + b.height / 2 + 24 + t.height / 2),
	});
	await expect
		.poll(
			async () => {
				const m = await boite(toast);
				const c = await boite(bouton);
				const x = c.x + c.width / 2;
				const y = c.y + c.height / 2;
				return x > m.x && x < m.x + m.width && y > m.y && y < m.y + m.height;
			},
			{ message: 'le message couvre le centre du bouton' },
		)
		.toBe(true);
}

/** Le centre de `cible` atteint-il `cible` (et non ce qui est posé dessus) ? */
function atteint(cible: Locator): Promise<boolean> {
	return cible.evaluate((el) => {
		const r = el.getBoundingClientRect();
		const touche = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
		return touche !== null && (touche === el || el.contains(touche));
	});
}

test('une réussite laisse cliquer le bouton qu’elle couvre', async ({ page }, testInfo) => {
	const toast = await creerArticle(page);
	const bouton = page.getByTestId('product-list-new');
	await couvrir(page, bouton, toast);

	// Un clic de souris à l'endroit du bouton, comme un utilisateur : `locator.click` ferait défiler
	// la page jusqu'à dégager le bouton et masquerait le recouvrement.
	const b = await boite(bouton);
	await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2);
	// Recette visuelle, si le dossier des captures est posé : l'écran juste après le clic.
	const captures = process.env.KESH_E2E_CAPTURES_DIR;
	if (captures) {
		await page.waitForTimeout(500);
		const run = testInfo.project.outputDir.split('/').pop();
		await page.screenshot({ path: `${captures}/2309-clic-${run}.png` });
	}

	await expect(page.locator('#form-name')).toBeVisible();
	await expect(toast).toBeVisible();
});

test('les boutons et liens d’une réussite restent cliquables', async ({ page }) => {
	const toast = await creerArticle(page);
	await boitePosee(toast);
	await toast.evaluate((li) => {
		const clics: string[] = [];
		(window as unknown as { clics2309: string[] }).clics2309 = clics;
		const ajouter = (balise: 'button' | 'a', attribut: string, nom: string) => {
			const el = document.createElement(balise);
			el.setAttribute(attribut, '');
			el.setAttribute('data-testid', nom);
			el.textContent = nom;
			if (balise === 'a') el.setAttribute('href', '#message');
			el.addEventListener('click', (e) => {
				e.preventDefault();
				clics.push(nom);
			});
			li.appendChild(el);
		};
		ajouter('button', 'data-button', 'action');
		ajouter('button', 'data-close-button', 'croix');
		ajouter('a', 'data-lien', 'lien');
	});

	for (const nom of ['action', 'croix', 'lien']) {
		await page.getByTestId(nom).click({ timeout: 1500 });
	}

	expect(
		await page.evaluate(() => (window as unknown as { clics2309: string[] }).clics2309),
	).toEqual(['action', 'croix', 'lien']);
});

test('une information et un avertissement interceptent', async ({ page }) => {
	const toast = await creerArticle(page);
	const bouton = page.getByTestId('product-list-new');
	await couvrir(page, bouton, toast);
	expect(await atteint(bouton), 'réussite').toBe(true);
	// Le message réel, requalifié : la règle ne tient qu'au `data-type`.
	const li = page.locator('[data-sonner-toast]');
	for (const type of ['info', 'warning']) {
		await li.evaluate((el, t) => el.setAttribute('data-type', t), type);
		expect(await atteint(bouton), type).toBe(false);
	}
});

test('les boutons d’une réussite repliée ou masquée ne reçoivent pas le clic', async ({ page }) => {
	await creerArticle(page);
	await saisirArticle(page);
	const pile = page.locator('[data-sonner-toast]');
	await expect(pile).toHaveCount(2);
	const derriere = page.locator('[data-sonner-toast][data-front="false"]');
	await expect(derriere).toHaveAttribute('data-expanded', 'false');
	// Posé au-dessus de la pile, pour n'être couvert par aucun autre message.
	await derriere.evaluate((li) => {
		const b = document.createElement('button');
		b.setAttribute('data-testid', 'cache');
		b.style.cssText = 'position:absolute;left:0;bottom:200px;width:60px;height:20px';
		li.appendChild(b);
	});
	const cache = page.getByTestId('cache');
	await expect.poll(() => atteint(cache), { message: 'repliée' }).toBe(false);
	// Témoin : dépliée et visible, le même bouton est atteint.
	await derriere.evaluate((li) => li.setAttribute('data-expanded', 'true'));
	await expect.poll(() => atteint(cache), { message: 'dépliée' }).toBe(true);
	await page
		.locator('[data-sonner-toast][data-front="false"]')
		.evaluate((li) => li.setAttribute('data-visible', 'false'));
	await expect.poll(() => atteint(cache), { message: 'masquée' }).toBe(false);
});

test('un avertissement garde la pause au survol et le dépliage de la pile', async ({ page }) => {
	await creerArticle(page);
	await saisirArticle(page);
	const pile = page.locator('[data-sonner-toast]');
	await expect(pile).toHaveCount(2);
	await pile.evaluateAll((lis) => lis.forEach((li) => li.setAttribute('data-type', 'warning')));
	const devant = page.locator('[data-sonner-toast][data-front="true"]');
	const b = await boitePosee(devant);
	await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);

	await expect(pile.and(page.locator('[data-expanded="true"]'))).toHaveCount(2);
	// Au-delà de la durée des messages (4 s) : la disparition est suspendue.
	await page.clock.runFor(8000);
	await expect(pile).toHaveCount(2);
});

test('une erreur continue d’intercepter le clic, et sa croix la ferme', async ({ page }) => {
	await login(page);
	await page.route('**/api/v1/accounts**', (route) =>
		route.fulfill({
			status: 500,
			contentType: 'application/json',
			body: JSON.stringify({ error: { code: 'INTERNAL_ERROR', message: 'panne' } }),
		}),
	);
	await page.goto('/products');
	const erreur = page.locator('[data-sonner-toast][data-type="error"]');
	await expect(erreur).toBeVisible();
	const bouton = page.getByTestId('product-list-new');
	await couvrir(page, bouton, erreur);

	expect(await atteint(bouton)).toBe(false);
	await erreur.locator('[data-close-button]').click();
	// attend la disparition d'un toast vu
	await expect(erreur).toHaveCount(0);
});
