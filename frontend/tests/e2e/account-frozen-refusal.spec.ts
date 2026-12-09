import path from 'node:path';
import { test, expect, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

/**
 * Tests E2E — le refus d'un compte gelé à la modification d'une écriture (Story 88-1b, AC-13).
 *
 * Deux comptes créés par l'API à numéro unique, une écriture datée avant la borne, le gel
 * complet d'un des comptes posé par l'API ; la fiche d'écriture → *Modifier* → le libellé
 * changé → *Valider* : le serveur refuse (`409 ACCOUNT_FROZEN`), le message nomme le compte et
 * la borne en forme suisse, et le formulaire reste ouvert (la saisie n'est pas perdue). Le gel
 * est levé en `finally`.
 *
 * Capture (thème clair) dans `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans la sortie du
 * test — hors dépôt.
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

/** `AAAA-MM-JJ` → `JJ.MM.AAAA`. */
function suisse(iso: string): string {
	const [a, m, j] = iso.split('-');
	return `${j}.${m}.${a}`;
}

test('modifier une écriture d’un compte gelé : le refus nomme le compte et la borne', async ({
	page,
}, testInfo) => {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');

	const jour = todayInZurich();
	const borne = ajouterJoursIso(jour, -1);
	const date = ajouterJoursIso(jour, -3);
	// Revue de code P1 (L5) : du 1er au 3 janvier, la date de l'écriture tomberait dans
	// l'exercice précédent, que le jeu E2E ne porte pas — le test se saute, dit pourquoi.
	test.skip(
		date.slice(0, 4) !== jour.slice(0, 4),
		'du 1er au 3 janvier, l’écriture d’avant la borne tomberait hors de l’exercice semé',
	);
	const ctx = await authedApiContext(page);
	const suffixe = Date.now().toString().slice(-5);
	let gele: { id: number; number: string } | undefined;
	try {
		const creer = async (prefixe: string, accountType: string) => {
			const res = await ctx.post('/api/v1/accounts', {
				data: {
					number: `${prefixe}${suffixe}`,
					name: `Gel E2E ${prefixe}`,
					accountType,
					postable: true,
				},
			});
			expect(res.ok(), `création du compte : ${res.status()}`).toBeTruthy();
			return (await res.json()) as { id: number; number: string };
		};
		gele = await creer('F', 'Asset');
		const produit = await creer('P', 'Revenue');
		const libelle = `Écriture gelée E2E ${suffixe}`;
		const created = await ctx.post('/api/v1/journal-entries', {
			data: {
				entryDate: date,
				journal: 'OD',
				description: libelle,
				lines: [
					{ accountId: gele.id, debit: '42.00', credit: '0.00' },
					{ accountId: produit.id, debit: '0.00', credit: '42.00' },
				],
			},
		});
		expect(created.status(), await created.text()).toBe(201);
		const ecriture = (await created.json()) as { id: number };

		// Story 88-2 (AC-6) : sous gel complet, la fiche n'offre plus « Modifier » — le
		// formulaire s'ouvre donc AVANT la pose du gel, qui survient pendant la saisie (un
		// autre utilisateur, un autre onglet) ; le refus reste celui du serveur.
		await page.goto(`/journal-entries/${ecriture.id}`);
		await page.getByTestId('edit-entry').click();
		await expect(page.locator('#entry-description')).toHaveValue(libelle);
		const pose = await ctx.post(`/api/v1/accounts/${gele.id}/freeze`, {
			data: { fullThrough: borne },
		});
		expect(pose.status(), await pose.text()).toBe(200);
		await page.fill('#entry-description', `${libelle} corrigé`);
		await page.getByTestId('journal-entry-submit').click();

		const message = page.getByText(`Le compte ${gele.number} est gelé jusqu'au ${suisse(borne)}`);
		await expect(message).toBeVisible({ timeout: 10000 });
		// Le formulaire reste ouvert, la saisie n'est pas perdue (`stay`).
		await expect(page.locator('#entry-description')).toHaveValue(`${libelle} corrigé`);
		await page.screenshot({ path: capturePath(testInfo, '1b-refus-ecriture-gelee') });

		const relu = await ctx.get(`/api/v1/journal-entries/${ecriture.id}`);
		expect(((await relu.json()) as { description: string }).description).toBe(libelle);
	} finally {
		if (gele) {
			await ctx.post(`/api/v1/accounts/${gele.id}/freeze/release`, {
				data: { fullThrough: null, motif: 'Fin du test E2E' },
			});
		}
		await disposeContextSafe(ctx);
	}
});
