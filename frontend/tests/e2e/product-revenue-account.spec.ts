import { expect, test } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';

/**
 * Tests E2E — compte de produit sur la fiche produit (Story 16-2b, AC-B8).
 *
 * # Ce que ces tests prouvent, et que rien d'autre ne prouve
 *
 * Vitest vérifie que `InvoiceForm` **construit** le bon `revenueAccountId` ; les
 * tests Rust de 16-2a vérifient que le backend **valide** et **persiste**. Aucun
 * des deux ne vérifie que la valeur **traverse la frontière HTTP** depuis la
 * fiche produit : une clé oubliée du payload, un nom divergent entre TS et
 * serde, un `PUT` full-replace qui efface — tout cela passe les deux suites et
 * casse en production.
 *
 * ⚠️ **Convention Playwright du dépôt** : le fichier DOIT s'appeler `*.spec.ts`.
 * Un `*.test.ts` dans `tests/e2e/` est **silencieusement ignoré**.
 *
 * # Les quatre exécutions, et le canal de chacune
 *
 * 1. **catalogue → facture** — le produit est créé **PAR L'INTERFACE**. C'est ce
 *    scénario, et lui seul, qui exerce le **payload HTTP** de la fiche et
 *    discrimine donc la mutation 4 (retrait du champ du payload).
 * 2. **compte archivé → marqueur et refus** — le compte est assigné **par
 *    l'API**, délibérément : par l'interface, ce scénario passerait aussi par le
 *    payload et rougirait sous la mutation 4, qui n'en annonce qu'un.
 * 3. **archiver puis ROUVRIR la fiche produit** — le seul qui exerce le
 *    `fetchAccounts(true)` **du catalogue**. Les scénarios 1 et 2 passent par
 *    celui d'`InvoiceForm`, un appel **distinct** que cette story ne touche pas :
 *    sans ce troisième scénario, la mutation 2 n'aurait aucun tueur E2E.
 * 4. **éditer puis « Nouveau produit »** — l'héritage silencieux d'un article à
 *    l'autre, que `openCreate()` doit couper.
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

function uniqSuffix(): string {
	return `${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

/**
 * Compte de produit imputable, hors des plages du plan seedé.
 *
 * ⚠️ Le numéro est **déterministe et propre à chaque test** (`slot`), jamais
 * tiré au hasard : `accounts` porte `uq_accounts_company_number`, et deux
 * tirages aléatoires qui se percutent font échouer la création — un échec
 * intermittent, donc bien pire qu'un échec franc.
 */
async function mkRevenueAccount(
	ctx: import('@playwright/test').APIRequestContext,
	suffix: string,
	slot: number
): Promise<{ id: number; number: string; name: string; version: number }> {
	const number = String(39100 + slot);
	const res = await ctx.post('/api/v1/accounts', {
		data: { number, name: `Compte produit ${suffix}`, accountType: 'Revenue', postable: true, role: null },
	});
	expect(res.ok(), `création compte ${number} échouée: ${res.status()}`).toBeTruthy();
	return (await res.json()) as { id: number; number: string; name: string; version: number };
}

/** Ouvre le dialogue de création depuis la liste. */
async function openCreateDialog(page: import('@playwright/test').Page) {
	// `getByRole` et non `text=` : « Nouveau produit » apparaît aussi dans le
	// titre du dialogue et dans le message d'état vide.
	await page.getByRole('button', { name: 'Nouveau produit' }).click();
}

/** Ouvre le dialogue d'édition de l'article nommé. */
async function openEditDialog(page: import('@playwright/test').Page, productName: string) {
	await page
		.locator('tr', { hasText: productName })
		.getByRole('button', { name: 'Modifier' })
		.click();
}

/**
 * Choisit un compte dans l'`AccountAutocomplete` de la fiche produit.
 *
 * Même geste que l'E2E de 16-1b : saisir le NUMÉRO puis cliquer l'option — le
 * dropdown ne se peuple qu'à la saisie, et `fill()` seul ne sélectionne rien.
 */
async function pickAccount(
	page: import('@playwright/test').Page,
	account: { number: string; name: string }
) {
	const field = page.locator('#form-revenue-account');
	await field.click();
	await field.fill(account.number);
	await page.getByRole('option').filter({ hasText: account.name }).first().click();
	await expect(field).toHaveValue(`${account.number} — ${account.name}`);
}

/**
 * Remplit le dialogue de la fiche produit et enregistre — **et attend la réponse
 * du serveur**.
 *
 * ⚠️ Sans cette attente, l'appelant qui relit la liste par l'API juste après
 * court contre le POST : sous la charge de la suite complète, la relecture partait
 * avant la création et rendait une liste vide (`defaultRevenueAccountId`
 * `undefined`). Échec intermittent, vert rejoué seul — classé à tort en
 * « pollution d'état » jusqu'au 2026-10-03.
 */
async function fillProductForm(
	page: import('@playwright/test').Page,
	name: string,
	account?: { number: string; name: string }
) {
	await page.fill('#form-name', name);
	await page.fill('#form-price', '250.00');
	if (account) {
		await pickAccount(page, account);
	}
	// ⚠️ Le libellé dépend du mode : « Créer » à la création, « Enregistrer » à
	// l'édition (`+page.svelte:714-717`). La regex couvre les deux.
	const saved = page.waitForResponse(
		(r) =>
			r.url().includes('/api/v1/products') &&
			['POST', 'PUT'].includes(r.request().method())
	);
	await page.getByRole('button', { name: /^(Créer|Enregistrer)$/ }).click();
	expect((await saved).ok(), 'la fiche produit doit être enregistrée').toBeTruthy();
}

// ===========================================================================
// 1 — catalogue → facture. Produit créé PAR L'INTERFACE (discrimine mut. 4).
// ===========================================================================

test('fiche produit avec compte → facture depuis catalogue → la ligne porte le compte', async ({
	page,
}) => {
	await login(page);
	const suffix = uniqSuffix();
	const ctx = await authedApiContext(page);

	try {
		const account = await mkRevenueAccount(ctx, suffix, 1);
		const productName = `Article E2E ${suffix}`;

		// --- Le produit est créé PAR L'INTERFACE : c'est ce geste, et lui seul,
		// qui fait transiter le champ par le payload HTTP de la fiche.
		await page.goto('/products');
		await openCreateDialog(page);
		await fillProductForm(page, productName, account);

		// Relu depuis l'API : le champ a bien traversé la frontière HTTP.
		const list = await ctx.get(`/api/v1/products?search=${encodeURIComponent(productName)}`);
		expect(list.ok()).toBeTruthy();
		const body = (await list.json()) as { items: Array<{ id: number; defaultRevenueAccountId: number | null }> };
		const created = body.items.find((p) => p.defaultRevenueAccountId !== null);
		expect(
			created?.defaultRevenueAccountId,
			'le compte doit avoir traversé le payload de la fiche produit'
		).toBe(account.id);

		// --- La facture montée depuis cet article porte le compte sur sa ligne.
		const contactRes = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name: `Client ${suffix}`,
				isClient: true,
				isSupplier: false,
			},
		});
		expect(contactRes.ok()).toBeTruthy();
		const contact = (await contactRes.json()) as { id: number };

		const invRes = await ctx.post('/api/v1/invoices', {
			data: {
				contactId: contact.id,
				date: '2026-06-15',
				// ⚠️ Au moins UNE ligne : le formulaire d'édition d'un brouillon
				// vide ne monte pas le bloc de lignes, donc pas le bouton
				// « Depuis catalogue ». La ligne du catalogue sera la DERNIÈRE,
				// d'où le `.last()` sur les champs de compte.
				lines: [
					{ description: 'Ligne initiale', quantity: '1', unitPrice: '100.00', vatRate: '0.00' },
				],
			},
		});
		expect(invRes.ok()).toBeTruthy();
		const invoice = (await invRes.json()) as { id: number };

		await page.goto(`/invoices/${invoice.id}/edit`);
		await page.getByRole('button', { name: 'Depuis catalogue' }).click();
		await page.getByRole('button', { name: new RegExp(productName) }).click();

		const accountField = page.locator('input[aria-autocomplete="list"]').last();
		await expect(
			accountField,
			'la ligne créée depuis le catalogue doit porter le compte de l’article'
		).toHaveValue(new RegExp(account.number));
	} finally {
		await disposeContextSafe(ctx);
	}
});

// ===========================================================================
// 2 — compte archivé → marqueur et refus. Compte assigné PAR L'API.
// ===========================================================================

test('article dont le compte a été archivé : la ligne est marquée et l’enregistrement refusé', async ({
	page,
}) => {
	await login(page);
	const suffix = uniqSuffix();
	const ctx = await authedApiContext(page);

	try {
		const account = await mkRevenueAccount(ctx, suffix, 2);

		// ⚠️ Assigné PAR L'API, pas par l'interface : ce scénario n'a rien à
		// prouver sur le payload, et y passer le ferait rougir sous la mutation 4.
		const prodRes = await ctx.post('/api/v1/products', {
			data: {
				name: `Article archivé ${suffix}`,
				unitPrice: '250.00',
				vatRate: '8.10',
				defaultRevenueAccountId: account.id,
			},
		});
		expect(prodRes.ok(), `création produit échouée: ${prodRes.status()}`).toBeTruthy();
		const product = (await prodRes.json()) as { id: number; name: string };

		// Le compte est archivé APRÈS coup, depuis le plan comptable.
		const archiveRes = await ctx.put(`/api/v1/accounts/${account.id}/archive`, {
			data: { version: account.version },
		});
		expect(archiveRes.ok(), `archivage échoué: ${archiveRes.status()}`).toBeTruthy();

		const contactRes = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name: `Client ${suffix}`,
				isClient: true,
				isSupplier: false,
			},
		});
		const contact = (await contactRes.json()) as { id: number };
		const invRes = await ctx.post('/api/v1/invoices', {
			data: {
				contactId: contact.id,
				date: '2026-06-15',
				// ⚠️ Au moins UNE ligne : le formulaire d'édition d'un brouillon
				// vide ne monte pas le bloc de lignes, donc pas le bouton
				// « Depuis catalogue ». La ligne du catalogue sera la DERNIÈRE,
				// d'où le `.last()` sur les champs de compte.
				lines: [
					{ description: 'Ligne initiale', quantity: '1', unitPrice: '100.00', vatRate: '0.00' },
				],
			},
		});
		const invoice = (await invRes.json()) as { id: number };

		await page.goto(`/invoices/${invoice.id}/edit`);
		await page.getByRole('button', { name: 'Depuis catalogue' }).click();
		await page.getByRole('button', { name: new RegExp(product.name) }).click();

		// D-B1 : afficher + signaler + bloquer. Le compte est recopié tel quel —
		// retomber en silence sur le défaut société CACHERAIT que la fiche
		// produit est à corriger.
		const accountField = page.locator('input[aria-autocomplete="list"]').last();
		await expect(accountField, 'le libellé du compte archivé reste affiché').toHaveValue(
			new RegExp(account.number)
		);
		await expect(page.locator('text=/Compte invalide/').first()).toBeVisible();
		await expect(page.getByTestId('create-invoice-button')).toBeDisabled();

		// AC-B4 exige « refuse l'enregistrement **en nommant la ligne** » — trois
		// volets, pas deux. Le `disabled` ci-dessus ne prouve que le troisième à
		// moitié : il est la **disjonction de six conditions**
		// (`InvoiceForm.svelte:887`), donc un bouton grisé pour une tout autre
		// raison — réglages non chargés, compte débiteur absent — satisferait
		// l'assertion sans que le compte de produit y soit pour rien.
		//
		// C'est le bandeau qui NOMME, et lui seul (`:754`, clé
		// `invoice-lines-revenue-account-invalid`). La ligne venue du catalogue
		// est la **seconde** : « Ligne initiale » occupe la première.
		// *(Volet ajouté en passe 1 de revue.)*
		await expect(
			page.locator('text=/Compte de produit invalide sur les lignes suivantes/').first(),
			"AC-B4 : le refus doit NOMMER la ligne, pas seulement griser le bouton"
		).toBeVisible();
		await expect(
			page.locator('text=/Compte de produit invalide sur les lignes suivantes\\s*:\\s*2/').first(),
			'la ligne nommée doit être la 2e — celle qui vient du catalogue'
		).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

// ===========================================================================
// 3 — archiver puis ROUVRIR la fiche produit (seul tueur E2E de la mutation 2).
// ===========================================================================

test('rouvrir la fiche d’un article dont le compte a été archivé : le libellé reste affiché', async ({
	page,
}) => {
	await login(page);
	const suffix = uniqSuffix();
	const ctx = await authedApiContext(page);

	try {
		const account = await mkRevenueAccount(ctx, suffix, 3);
		const productName = `Article rouvert ${suffix}`;

		const prodRes = await ctx.post('/api/v1/products', {
			data: {
				name: productName,
				unitPrice: '250.00',
				vatRate: '8.10',
				defaultRevenueAccountId: account.id,
			},
		});
		expect(prodRes.ok()).toBeTruthy();

		const archiveRes = await ctx.put(`/api/v1/accounts/${account.id}/archive`, {
			data: { version: account.version },
		});
		expect(archiveRes.ok()).toBeTruthy();

		// --- Le geste que ce scénario est SEUL à exercer : rouvrir la fiche.
		//
		// `fetchAccounts(true)` du catalogue est un appel DISTINCT de celui
		// d'`InvoiceForm`. Sans le flag, le compte archivé n'est plus résoluble
		// et le champ PARAÎT VIDE — et D-B2 garantit qu'aucun marqueur ne
		// viendrait le nuancer sur cette fiche.
		await page.goto('/products');
		await openEditDialog(page, productName);

		await expect(
			page.locator('#form-revenue-account'),
			'le libellé du compte archivé doit rester affiché, pas un champ vide'
		).toHaveValue(new RegExp(account.number));
	} finally {
		await disposeContextSafe(ctx);
	}
});

// ===========================================================================
// 4 — éditer puis « Nouveau produit » : pas d'héritage silencieux.
// ===========================================================================

test('éditer un article avec compte puis « Nouveau produit » : le sélecteur est vide', async ({
	page,
}) => {
	await login(page);
	const suffix = uniqSuffix();
	const ctx = await authedApiContext(page);

	try {
		const account = await mkRevenueAccount(ctx, suffix, 4);
		const productName = `Article source ${suffix}`;

		const prodRes = await ctx.post('/api/v1/products', {
			data: {
				name: productName,
				unitPrice: '250.00',
				vatRate: '8.10',
				defaultRevenueAccountId: account.id,
			},
		});
		expect(prodRes.ok()).toBeTruthy();

		await page.goto('/products');
		await openEditDialog(page, productName);
		await expect(page.locator('#form-revenue-account')).toHaveValue(new RegExp(account.number));

		// Fermer, puis ouvrir la création — les champs sont des `$state` de
		// niveau PAGE, ils survivent à la fermeture du dialogue.
		await page.keyboard.press('Escape');
		await openCreateDialog(page);

		await expect(
			page.locator('#form-revenue-account'),
			'sans le reset d’openCreate(), le nouvel article HÉRITERAIT du compte du précédent — ' +
				'et D-B2 garantit que rien ne le signalerait'
		).toHaveValue('');
	} finally {
		await disposeContextSafe(ctx);
	}
});

// Story 36-1 (#1095, AC5 b) — Entrée dans le compte de produit de la fiche. La
// soumission implicite d'un `<form>` n'existe que dans un vrai navigateur.
test('(#1095) Entrée sur un texte sans correspondance n’enregistre pas l’ancien compte de l’article', async ({
	page,
}) => {
	await login(page);
	const suffix = uniqSuffix();
	const ctx = await authedApiContext(page);
	let productId: number;
	let account: { id: number; number: string; name: string };

	try {
		account = await mkRevenueAccount(ctx, suffix, 5);
		const prodRes = await ctx.post('/api/v1/products', {
			data: {
				name: `Article Entrée ${suffix}`,
				unitPrice: '250.00',
				vatRate: '8.10',
				defaultRevenueAccountId: account.id,
			},
		});
		expect(prodRes.ok()).toBeTruthy();
		productId = (await prodRes.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}

	let puts = 0;
	page.on('request', (r) => {
		if (r.method() === 'PUT' && r.url().endsWith(`/api/v1/products/${productId}`)) puts += 1;
	});

	await page.goto('/products');
	await openEditDialog(page, `Article Entrée ${suffix}`);
	const field = page.locator('#form-revenue-account');
	await expect(field).toHaveValue(new RegExp(account!.number));

	await field.fill('zzz');
	await field.press('Enter');
	// L'une des deux issues — le message (correctif) ou le dialogue refermé (le
	// défaut : le formulaire est parti) —, puis l'assertion qui les distingue.
	const message = page.getByTestId('account-no-match');
	// Story 85-4b (AC-19) : le formulaire est un panneau de la page, non plus une fenêtre.
	await expect(message.or(page.locator('body:not(:has([data-testid="product-form-panel"]))'))).toBeVisible();
	await expect(page.getByTestId('product-form-panel')).toBeVisible();
	await expect(message).toBeVisible();
	await expect(field).toHaveValue('zzz');
	expect(puts).toBe(0);

	const ctx2 = await authedApiContext(page);
	try {
		const relu = await (await ctx2.get(`/api/v1/products/${productId!}`)).json();
		expect(relu.defaultRevenueAccountId).toBe(account!.id);
	} finally {
		await disposeContextSafe(ctx2);
	}
});
