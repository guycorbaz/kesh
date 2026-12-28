/**
 * Story 41-7 (#235) — l'aperçu d'un PDF est une lecture seule, inerte.
 *
 * Ce que seul un navigateur constate : les pages dessinées, l'absence de tout élément et de tout effet, le
 * défilement et le zoom, l'original rendu par *Télécharger*. PDF synthétiques (`helpers/pdf-synthetiques.ts`),
 * joints à une écriture et ouverts depuis sa fiche ; les autres écrans ont leurs propres specs.
 */
import { readFile } from 'node:fs/promises';
import { expect, test, type Locator, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import jsQR from 'jsqr';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createJournalEntryViaApi, todayInZurich } from './helpers/api-fixtures';
import { readFixture } from './helpers/inbox';
import {
	ELEMENTS_INTERACTIFS,
	FIDELE,
	NUMERISATION,
	pdfAvecChamp,
	pdfDePng,
	pdfFidele,
	pdfInteractif,
	pdfNumerise,
	type Rect,
} from './helpers/pdf-synthetiques';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.beforeEach(async ({ page }) => {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const cadre = (page: Page) => page.getByTestId('pdf-preview-pages');
const pagePdf = (page: Page, n: number) => cadre(page).locator(`[data-page="${n}"]`);

/** Le nombre d'éléments actifs de toute la page de Kesh. */
const actifs = (page: Page) => page.locator('a, form, iframe, object, embed, script').count();

/** Joint le PDF à une écriture neuve, dont il rend l'identifiant. */
async function joindre(page: Page, nom: string, buffer: Buffer): Promise<number> {
	const id = await createJournalEntryViaApi(page, `E2E 41-7 ${nom} ${Date.now()}`, '41.70');
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post(`/api/v1/journal-entries/${id}/documents`, {
			multipart: { file: { name: nom, mimeType: 'application/pdf', buffer } },
		});
		expect(res.status(), await res.text()).toBe(201);
	} finally {
		await disposeContextSafe(ctx);
	}
	return id;
}

/**
 * Joint le PDF, ouvre la fiche de l'écriture puis l'aperçu, et attend la première page dessinée.
 * `avantVoir` s'exécute sur la fiche affichée, juste avant l'aperçu.
 */
async function ouvrir(page: Page, nom: string, buffer: Buffer, avantVoir?: () => Promise<void>): Promise<void> {
	const id = await joindre(page, nom, buffer);
	await page.goto(`/journal-entries/${id}`);
	const voir = page.locator('[data-testid^="entry-pieces-view-"]');
	await expect(voir).toBeVisible();
	await page.waitForLoadState('networkidle');
	await avantVoir?.();
	await voir.click();
	await expect(pagePdf(page, 1)).toHaveAttribute('data-drawn', 'true');
	await expect(page.getByTestId('pdf-preview-refusal')).toHaveCount(0);
}

/** La part de pixels foncés ou colorés d'un rectangle de la page (points PDF). */
async function encre(page: Page, n: number, taille: readonly [number, number], r: Rect): Promise<number> {
	return pagePdf(page, n)
		.locator('canvas')
		.evaluate(
			(el, { taille: [largeur, hauteur], r: [x, y, w, h] }) => {
				const c = el as HTMLCanvasElement;
				const [ex, ey] = [c.width / largeur, c.height / hauteur];
				const [pw, ph] = [Math.floor(w * ex), Math.floor(h * ey)];
				const d = c
					.getContext('2d')!
					.getImageData(Math.floor(x * ex), Math.floor((hauteur - y - h) * ey), pw, ph).data;
				let n = 0;
				for (let i = 0; i < d.length; i += 4) if (Math.min(d[i], d[i + 1], d[i + 2]) < 200) n++;
				return n / (pw * ph);
			},
			{ taille, r },
		);
}

test('un PDF interactif synthétique ne crée aucun élément et ne produit aucun effet', async ({ page, baseURL }) => {
	const effets = new Set<string>();
	let avant = 0;
	// Posés avant le clic sur *Voir* : un effet à l'ouverture compte aussi.
	await ouvrir(page, 'interactif.pdf', pdfInteractif(), async () => {
		avant = await actifs(page);
		const contexte = page.context();
		contexte.on('page', () => effets.add('fenêtre'));
		contexte.on('request', (r) => {
			if (/^https?:/.test(r.url()) && !r.url().startsWith(baseURL!)) effets.add('requête');
		});
		page.on('framenavigated', () => effets.add('navigation'));
		page.on('dialog', (d) => {
			effets.add('dialogue');
			void d.dismiss();
		});
		await contexte.route(
			(url) => url.hostname.endsWith('.invalid'),
			(route) => route.fulfill({ contentType: 'text/html', body: 'hors de Kesh' }),
		);
	});
	for (const r of ELEMENTS_INTERACTIFS) expect(await encre(page, 1, [400, 160], r)).toBeGreaterThan(0.9);

	const apercu = page.getByTestId('document-preview-pdf');
	await expect(apercu.locator('a, form, input, select, textarea, iframe, object, embed, script')).toHaveCount(0);
	const duCadre = await cadre(page).evaluate((el) => [...new Set([...el.querySelectorAll('*')].map((e) => e.localName))]);
	expect(duCadre.sort()).toEqual(['canvas', 'div']);
	// Ni ailleurs dans la page.
	expect(await actifs(page)).toBe(avant);

	const boite = (await pagePdf(page, 1).boundingBox())!;
	const echelle = boite.width / 400;
	for (const [x, y, w, h] of ELEMENTS_INTERACTIFS) {
		await page.mouse.click(boite.x + (x + w / 2) * echelle, boite.y + (160 - y - h / 2) * echelle);
	}
	await cadre(page).focus();
	await page.keyboard.press('Enter');
	await page.keyboard.press('Space');
	await page.keyboard.press('Tab');
	expect(await cadre(page).evaluate((el) => el.contains(document.activeElement))).toBe(false);
	await page.waitForTimeout(500);
	expect([...effets]).toEqual([]);

	// Témoins : provoqué hors de l'aperçu, chaque effet est bien vu par le détecteur.
	await page.evaluate(() => alert('témoin'));
	expect([...effets]).toEqual(['dialogue']);
	await page.evaluate(() => void window.open('about:blank'));
	await expect.poll(() => [...effets].sort()).toEqual(['dialogue', 'fenêtre']);
	await page.evaluate(() => void (location.href = 'https://temoin.example.invalid/'));
	await expect.poll(() => [...effets].sort()).toEqual(['dialogue', 'fenêtre', 'navigation', 'requête']);
});

test('fidèle : polices, tampon, cases, numérisation et code d’une QR-facture', async ({ page }) => {
	await ouvrir(page, 'fidele.pdf', pdfFidele());
	const taille = [400, 200] as const;
	expect(await encre(page, 1, taille, FIDELE.helvetica)).toBeGreaterThan(0.03);
	expect(await encre(page, 1, taille, FIDELE.symboles)).toBeGreaterThan(0.03);
	expect(await encre(page, 1, taille, FIDELE.tampon)).toBeGreaterThan(0.9);
	expect(await encre(page, 1, taille, FIDELE.caseCochee)).toBeGreaterThan(0.2);
	expect(await encre(page, 1, taille, FIDELE.caseNonCochee)).toBe(0);

	await ouvrir(page, 'numerisee.pdf', pdfNumerise());
	expect(await encre(page, 1, taille, NUMERISATION.noir)).toBeGreaterThan(0.95);
	expect(await encre(page, 1, taille, NUMERISATION.blanc)).toBe(0);

	await ouvrir(page, 'qr.pdf', pdfDePng(await readFixture('spc_e2e_invoice.png')));
	const image = await pagePdf(page, 1)
		.locator('canvas')
		.evaluate(async (el) => {
			const c = el as HTMLCanvasElement;
			// En base64 : des millions de nombres mettraient plusieurs secondes à passer au test.
			const lecteur = new FileReader();
			lecteur.readAsDataURL(new Blob([c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data]));
			await new Promise((fini) => (lecteur.onload = fini));
			return { largeur: c.width, hauteur: c.height, pixels: (lecteur.result as string).split(',')[1] };
		});
	const lu = jsQR(new Uint8ClampedArray(Buffer.from(image.pixels, 'base64')), image.largeur, image.hauteur);
	expect(lu?.data.startsWith('SPC')).toBe(true);
});

test('l’avis paraît en atteignant la page qui porte un champ, et reste', async ({ page }) => {
	await ouvrir(page, 'champ.pdf', pdfAvecChamp());
	await expect(page.getByTestId('pdf-preview-count')).toHaveText('Pages : 3');
	const avis = page.getByTestId('pdf-preview-form-fields');
	await page.waitForTimeout(300);
	await expect(avis).toHaveCount(0);
	// La zone d'annonce est rendue avant l'avis : `getByRole` ne voit pas un élément retiré de l'arbre d'accessibilité.
	const annonces = page.getByTestId('document-preview-pdf').getByRole('status');
	await expect(annonces).toHaveCount(1);
	await expect(annonces).toHaveText('');
	await cadre(page).focus();
	await page.keyboard.press('End');
	await expect(pagePdf(page, 3)).toHaveAttribute('data-drawn', 'true');
	await expect(avis).toContainText('Ce PDF contient des champs de formulaire.');
	await expect(annonces).toContainText('champs de formulaire');
	await page.keyboard.press('Home');
	await expect(pagePdf(page, 1)).toHaveAttribute('data-drawn', 'true');
	// La page éloignée a rendu sa mémoire.
	await expect(pagePdf(page, 3)).toHaveAttribute('data-drawn', 'false');
	expect(await pagePdf(page, 3).locator('canvas').evaluate((c) => (c as HTMLCanvasElement).width)).toBe(0);
	await expect(avis).toBeVisible();
});

/** Où le cadre voit la page : `true` pour chaque bord de la page qui est dans le cadre. */
async function bordsVus(zone: Locator, feuille: Locator) {
	const c = (await zone.boundingBox())!;
	const p = (await feuille.boundingBox())!;
	const vu = (v: number, debut: number, fin: number) => v >= debut - 1 && v <= fin + 1;
	return {
		gauche: vu(p.x, c.x, c.x + c.width),
		droite: vu(p.x + p.width, c.x, c.x + c.width),
		haut: vu(p.y, c.y, c.y + c.height),
		bas: vu(p.y + p.height, c.y, c.y + c.height),
	};
}

test('à 300 %, la molette et le clavier atteignent tous les bords ; la page lue reste au zoom', async ({ page }) => {
	await ouvrir(page, 'zoom.pdf', pdfAvecChamp());
	const zone = cadre(page);
	const [premiere, derniere] = [pagePdf(page, 1), pagePdf(page, 3)];
	const plus = page.getByTestId('pdf-preview-zoom-in');

	// La page lue, ici la deuxième, reste au même endroit quand le zoom change.
	await zone.evaluate((el) => (el.scrollTop = (el.querySelector('[data-page="2"]') as HTMLElement).offsetTop + 40));
	const lue = () =>
		zone.evaluate((el) => {
			const p = el.querySelector('[data-page="2"]') as HTMLElement;
			return (el.scrollTop - p.offsetTop) / p.offsetHeight;
		});
	const avant = await lue();
	await plus.click();
	await expect.poll(async () => Math.abs((await lue()) - avant)).toBeLessThan(0.01);

	while ((await plus.getAttribute('aria-disabled')) !== 'true') await plus.click();
	await expect(pagePdf(page, 2)).toHaveAttribute('data-drawn', 'true');
	await expect.poll(async () => Math.abs((await lue()) - avant)).toBeLessThan(0.01);
	const depasse = await zone.evaluate((el) => [el.scrollWidth / el.clientWidth, el.scrollHeight / el.clientHeight]);
	expect(depasse[0]).toBeGreaterThan(2.9);
	expect(depasse[1]).toBeGreaterThan(2.9);

	// Au redimensionnement aussi, dans les deux sens (Kesh ne descend pas sous 1280 px de large).
	const largeur = async () => (await pagePdf(page, 2).boundingBox())!.width;
	const etroite = await largeur();
	await page.setViewportSize({ width: 1500, height: 720 });
	await expect.poll(largeur).toBeGreaterThan(etroite + 300);
	await expect.poll(async () => Math.abs((await lue()) - avant)).toBeLessThan(0.01);
	await page.setViewportSize({ width: 1280, height: 720 });
	await expect.poll(async () => Math.abs((await largeur()) - etroite)).toBeLessThan(2);
	await expect.poll(async () => Math.abs((await lue()) - avant)).toBeLessThan(0.01);

	// Le cadre entier à l'écran, pour que le pointeur soit dedans.
	await zone.evaluate((el) => el.scrollIntoView({ block: 'center' }));
	const fenetre = await page.evaluate(() => [scrollX, scrollY]);
	const c = (await zone.boundingBox())!;
	await page.mouse.move(c.x + c.width / 2, c.y + c.height / 2);
	// Cran après cran : Firefox borne un cran à une hauteur de cadre, et l'avis de la dernière page, en paraissant,
	// raccourcit le cadre d'une ligne.
	const rouler = async (dx: number, dy: number, atteint: () => Promise<boolean>) => {
		for (let i = 0; i < 60 && !(await atteint()); i++) {
			await page.mouse.wheel(dx, dy);
			await page.waitForTimeout(100);
		}
		await expect.poll(atteint, `molette ${dx}, ${dy}`).toBe(true);
	};
	await rouler(2000, 0, async () => (await bordsVus(zone, derniere)).droite);
	await rouler(0, 2000, async () => (await bordsVus(zone, derniere)).bas);
	await rouler(-2000, 0, async () => (await bordsVus(zone, premiere)).gauche);
	await rouler(0, -2000, async () => (await bordsVus(zone, premiere)).haut);

	await zone.focus();
	const tenir = async (touche: string, atteint: () => Promise<boolean>) => {
		for (let i = 0; i < 200 && !(await atteint()); i++) await page.keyboard.press(touche);
		expect(await atteint(), touche).toBe(true);
	};
	await tenir('ArrowRight', async () => (await bordsVus(zone, premiere)).droite);
	await page.keyboard.press('End');
	await expect.poll(async () => (await bordsVus(zone, derniere)).bas).toBe(true);
	await tenir('ArrowLeft', async () => (await bordsVus(zone, derniere)).gauche);
	await page.keyboard.press('Home');
	await expect.poll(async () => (await bordsVus(zone, premiere)).haut).toBe(true);
	expect(await page.evaluate(() => [scrollX, scrollY])).toEqual(fenetre);
});

test('dans le dialogue des Rapports, le zoom ne change pas la largeur du cadre', async ({ page }) => {
	const id = await joindre(page, 'dialogue.pdf', pdfAvecChamp());
	const ctx = await authedApiContext(page);
	let exercice: { id: number; startDate: string; endDate: string };
	try {
		const jour = todayInZurich();
		const exercices = (await (await ctx.get('/api/v1/fiscal-years')).json()) as (typeof exercice)[];
		exercice = exercices.find((e) => e.startDate <= jour && jour <= e.endDate)!;
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.goto(`/reports?tab=journals&fy=${exercice.id}&from=${exercice.startDate}&to=${exercice.endDate}`);
	await page.getByTestId(`journal-entry-documents-${id}`).click();
	await expect(pagePdf(page, 1)).toHaveAttribute('data-drawn', 'true');

	const largeur = (l: Locator) => l.evaluate((el) => el.clientWidth);
	const [duCadre, deLaPage] = [await largeur(cadre(page)), await largeur(pagePdf(page, 1))];
	expect(duCadre).toBeGreaterThan(600);
	const [plus, moins] = [page.getByTestId('pdf-preview-zoom-in'), page.getByTestId('pdf-preview-zoom-out')];
	while ((await plus.getAttribute('aria-disabled')) !== 'true') await plus.click();
	// Plus long que le délai du redessin après un changement de largeur : une boucle aurait le temps de paraître.
	await page.waitForTimeout(1000);
	expect(await largeur(cadre(page))).toBe(duCadre);
	expect(Math.abs((await largeur(pagePdf(page, 1))) - 3 * deLaPage)).toBeLessThan(4);
	while ((await moins.getAttribute('aria-disabled')) !== 'true') await moins.click();
	await page.waitForTimeout(1000);
	expect(await largeur(cadre(page))).toBe(duCadre);
	expect(await largeur(pagePdf(page, 1))).toBe(deLaPage);
});

test('*Télécharger* rend l’original, octet pour octet ; noms, clavier et axe', async ({ page }) => {
	const original = pdfAvecChamp();
	await ouvrir(page, 'facture-mai.pdf', original);
	await expect(cadre(page)).toHaveRole('region');
	await expect(cadre(page)).toHaveAccessibleName('Aperçu de facture-mai.pdf, lecture seule');
	await expect(pagePdf(page, 1).locator('canvas')).toHaveRole('img');
	await expect(pagePdf(page, 1).locator('canvas')).toHaveAccessibleName('Page 1 sur 3');

	const attente = page.waitForEvent('download');
	await page.getByTestId('pdf-preview-download').focus();
	await page.keyboard.press('Enter');
	const recu = await attente;
	expect(recu.suggestedFilename()).toBe('facture-mai.pdf');
	expect((await readFile(await recu.path())).equals(original)).toBe(true);

	await page.keyboard.press('Tab');
	await expect(cadre(page)).toBeFocused();
	const axe = await new AxeBuilder({ page })
		.withTags(['wcag2a', 'wcag2aa'])
		.include('[data-testid="document-preview-pdf"]')
		.analyze();
	expect(axe.violations).toEqual([]);
});
