import { expect, type Locator, type Page } from '@playwright/test';

/**
 * Story 98-4 (AC10) — une liste ne fait jamais défiler la page de côté. À 1280 px, ni la page ni le tableau
 * ne défilent. À 1024 px, la fenêtre défile toujours, comme partout dans Kesh, dont le cadre a une largeur
 * minimale de 1280 px (`min-w-[1280px]`, voulue par le PRD) : seuls la zone principale et le tableau s'y
 * mesurent. Rend la fenêtre à sa taille de départ.
 */
export async function verifierLargeurDeListe(page: Page): Promise<void> {
	const depart = page.viewportSize();
	const largeur = (selecteur: string, mesure: 'scrollWidth' | 'clientWidth') =>
		page
			.locator(selecteur)
			.first()
			.evaluate((e, m) => e[m], mesure);
	for (const width of [1280, 1024]) {
		await page.setViewportSize({ width, height: 900 });
		const zones = ['main', '[data-slot="table-container"]'];
		for (const zone of width === 1280 ? ['html', ...zones] : zones) {
			const visible = await largeur(zone, 'clientWidth');
			await expect
				.poll(() => largeur(zone, 'scrollWidth'), { message: `${zone} à ${width} px` })
				.toBeLessThanOrEqual(visible);
		}
	}
	if (depart) await page.setViewportSize(depart);
}

/** Un nom de 120 caractères, unique : avec espaces, il passe à la ligne ; sans, il ne se coupe pas. */
export function nomDe120(avecEspaces: boolean): string {
	const unique = `${Date.now()}${Math.floor(Math.random() * 1e6)}`;
	const mot = avecEspaces ? 'Association intercommunale ' : 'Associationintercommunale';
	return `${unique}${avecEspaces ? ' ' : ''}${mot.repeat(6)}`.slice(0, 119) + 'x';
}

/**
 * Affiche `long` à la place de `court` dans la liste lue par l'écran. Depuis #2297, l'API refuse un nom de
 * plus de 70 caractères, mais un ancien nom plus long reste en base et s'affiche : le contact se crée donc
 * sous un nom court, et seule la réponse de la liste (`chemin`, sans ses paramètres) est récrite.
 */
export async function afficherAncienNomLong(page: Page, chemin: string, court: string, long: string): Promise<void> {
	await page.route(
		(url) => url.pathname === chemin,
		async (route) => {
			const reponse = await route.fetch();
			const corps = await reponse.text();
			await route.fulfill({ response: reponse, body: corps.replaceAll(court, long) });
		},
	);
}

/**
 * Story 98-4 (AC10, revue P2) — une ligne au nom de 120 caractères avec espaces, à 1280 px : le nom prend
 * plusieurs lignes, le montant et les actions restent dans la partie visible du tableau.
 *
 * Angle mort : l'allemand, langue de l'instance, fixée au démarrage du serveur ; la recette visuelle le tient.
 */
export async function verifierNomLong(page: Page, nom: string, total: Locator, action: Locator): Promise<void> {
	const depart = page.viewportSize();
	await page.setViewportSize({ width: 1280, height: 900 });
	const cellule = page.getByRole('cell', { name: nom, exact: true });
	await expect(cellule).toHaveCount(1);
	const lignes = await cellule.evaluate((td) => {
		const r = document.createRange();
		r.selectNodeContents(td);
		return new Set([...r.getClientRects()].map((c) => Math.round(c.top))).size;
	});
	expect(lignes, 'le nom passe à la ligne').toBeGreaterThan(1);
	const bord = (l: Locator) => l.evaluate((e) => e.getBoundingClientRect().right);
	const visible = await bord(page.locator('[data-slot="table-container"]'));
	expect(visible, 'le conteneur tient dans la fenêtre').toBeLessThanOrEqual(1280);
	expect(await bord(total), 'bord droit du montant').toBeLessThanOrEqual(visible);
	expect(await bord(action), 'bord droit de l’action').toBeLessThanOrEqual(visible);
	if (depart) await page.setViewportSize(depart);
}

/** Un nom qui ne se coupe pas élargit le tableau : c'est lui qui défile, non la zone principale ni la page. */
export async function verifierDefilementDuTableau(page: Page): Promise<void> {
	const depart = page.viewportSize();
	await page.setViewportSize({ width: 1280, height: 900 });
	const depasse = (selecteur: string) =>
		page
			.locator(selecteur)
			.first()
			.evaluate((e) => e.scrollWidth - e.clientWidth);
	expect(await depasse('[data-slot="table-container"]'), 'le tableau défile').toBeGreaterThan(0);
	expect(await depasse('main'), 'la zone principale ne défile pas').toBeLessThanOrEqual(0);
	expect(await depasse('html'), 'la page ne défile pas').toBeLessThanOrEqual(0);
	if (depart) await page.setViewportSize(depart);
}

/**
 * Story 98-4 (AC9, réponse du Project Lead du 2026-12-09) — la hauteur des lignes suit le mode : 48 px en
 * Guidé, 36 px en Expert, en-tête compris, pour une ligne dont le contenu tient sur une ligne. Le mode se
 * pose sur `<html>` par `data-mode`, comme le fait l'application, sans toucher au réglage de l'installation.
 */
export async function verifierHauteurParMode(page: Page): Promise<void> {
	const avant = await page.evaluate(() => document.documentElement.getAttribute('data-mode'));
	for (const [mode, min] of [
		['guided', 48],
		['expert', 36],
	] as const) {
		await page.evaluate((m) => document.documentElement.setAttribute('data-mode', m), mode);
		const hauteurs = await page
			.locator('[data-slot="table-container"]')
			.first()
			.evaluate((c) => [...c.querySelectorAll('tr')].map((tr) => tr.getBoundingClientRect().height));
		expect(hauteurs.length, `${mode} : au moins l'en-tête et une ligne`).toBeGreaterThan(1);
		for (const h of hauteurs) {
			expect(h, `${mode} : ligne de ${h} px`).toBeGreaterThanOrEqual(min);
			expect(h, `${mode} : ligne de ${h} px`).toBeLessThanOrEqual(min + 2);
		}
	}
	await page.evaluate((m) => (m ? document.documentElement.setAttribute('data-mode', m) : undefined), avant);
}

/**
 * Story 98-8 (AC6, revue P1 M1) — la zone principale (`<main class="overflow-auto">` du gabarit
 * `(app)/+layout.svelte`) ne défile pas de côté, à 1280 et 1024 px : `main.scrollWidth <= main.clientWidth`.
 * C'est elle qui défile quand un tableau est trop large ; la largeur du document, elle, vaut toujours
 * `max(fenêtre, 1280)` (`min-w-[1280px]` du cadre) et ne dit rien du tableau. Rend la fenêtre à sa taille.
 */
export async function verifierLargeurDeMain(page: Page): Promise<void> {
	const depart = page.viewportSize();
	for (const width of [1280, 1024]) {
		await page.setViewportSize({ width, height: 900 });
		await expect
			.poll(() => page.locator('main').evaluate((m) => m.scrollWidth - m.clientWidth), {
				message: `main à ${width} px`,
			})
			.toBeLessThanOrEqual(0);
	}
	if (depart) await page.setViewportSize(depart);
}
