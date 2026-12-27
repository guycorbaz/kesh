import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	// Clear localStorage after each test to prevent token bleed to next test
	await clearAuthStorage(page);
});

/**
 * Tests E2E — Carnet d'adresses (Story 4.1)
 *
 * Prérequis seed DB :
 * - un admin bootstrap (admin / admin123)
 * - une `companies` active (créée par seed_demo ou onboarding)
 * - Pattern identique à `journal-entries.spec.ts` — les helpers `login` +
 *   `seed_demo` sont déjà utilisés par les autres specs.
 */

async function login(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function goToContacts(page: import('@playwright/test').Page) {
	await login(page);
	await page.goto('/contacts');
	await expect(page).toHaveURL(/\/contacts/);
}

test.describe('Page contacts — affichage', () => {
	test("affiche le titre et le bouton Nouveau contact", async ({ page }) => {
		await goToContacts(page);
		await expect(page.getByRole('heading', { name: /Carnet d'adresses/ })).toBeVisible();
		await expect(page.getByRole('button', { name: /Nouveau contact/ })).toBeVisible();
	});
});

test.describe('Page contacts — CRUD', () => {
	test('création nominale d\'un contact Entreprise', async ({ page }) => {
		await goToContacts(page);

		const uniqueName = `TestContact E2E ${Date.now()}`;

		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		await expect(page.getByRole('heading', { name: /Nouveau contact/ })).toBeVisible();

		await page.fill('#form-name', uniqueName);
		await page.fill('#form-email', 'test@example.ch');
		await page.getByRole('button', { name: 'Créer' }).click();

		// Le nouveau contact apparaît dans la liste.
		await expect(page.getByText(uniqueName)).toBeVisible({ timeout: 5000 });

		// Cleanup : archiver le contact pour éviter de polluer les tests suivants.
		const row = page.locator('tr', { hasText: uniqueName }).first();
		await row.getByRole('button', { name: /Archiver/ }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Archiver' }).click();
		await expect(page.getByText(uniqueName)).toHaveCount(0, { timeout: 5000 });
	});

	test("validation IDE invalide affiche un message d'erreur", async ({ page }) => {
		await goToContacts(page);

		await page.getByRole('button', { name: /Nouveau contact/ }).click();

		const uniqueName = `TestContact IDE ${Date.now()}`;
		await page.fill('#form-name', uniqueName);
		// CHE-109.322.552 = checksum invalide (dernier chiffre décalé).
		// CHE-000.000.000 est VALIDE (checksum 0 modulo 11) — ne PAS l'utiliser ici.
		await page.fill('#form-ide', 'CHE-109.322.552');

		// La validation client-side accepte le format, le bouton est actif.
		const submitBtn = page.getByRole('button', { name: 'Créer' });
		await submitBtn.click();

		// Le backend rejette avec message d'erreur (toast ou inline).
		// Le message peut venir de notifyError (toast) ou du formError inline.
		await expect(
			page.getByText(/IDE|invalid/i).first()
		).toBeVisible({ timeout: 5000 });
	});

	test('archivage avec confirmation et disparition de la liste', async ({ page }) => {
		await goToContacts(page);

		// Créer un contact ad-hoc.
		const uniqueName = `TestContact Archive ${Date.now()}`;
		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		await page.fill('#form-name', uniqueName);
		await page.getByRole('button', { name: 'Créer' }).click();
		await expect(page.getByText(uniqueName)).toBeVisible({ timeout: 5000 });

		// Archiver.
		const row = page.locator('tr', { hasText: uniqueName }).first();
		await row.getByRole('button', { name: /Archiver/ }).click();

		// Confirmation dialog.
		await expect(page.getByRole('dialog').getByText(/Archiver le contact/)).toBeVisible();
		await page.getByRole('dialog').getByRole('button', { name: 'Archiver' }).click();

		// Le contact disparaît de la liste par défaut.
		await expect(page.getByText(uniqueName)).toHaveCount(0, { timeout: 5000 });
	});

	test('filtre par type Entreprise', async ({ page }) => {
		await goToContacts(page);

		// Sélectionner le filtre type = Entreprise.
		await page.locator('#filter-type').selectOption('Entreprise');

		// Attendre le rechargement (debounce 300ms pour search, mais filtres type
		// déclenchent immédiatement via $effect).
		await page.waitForTimeout(500);

		// URL reflète le filtre.
		await expect(page).toHaveURL(/contactType=Entreprise/);
	});

	test('URL state préservé après reload', async ({ page }) => {
		await goToContacts(page);

		// Appliquer un filtre.
		await page.locator('#filter-type').selectOption('Entreprise');
		await page.waitForTimeout(500);
		expect(page.url()).toContain('contactType=Entreprise');

		// Reload.
		await page.reload();
		await page.waitForTimeout(500);

		// Le filtre est restauré.
		const selectedValue = await page.locator('#filter-type').inputValue();
		expect(selectedValue).toBe('Entreprise');
	});

	// Reportés à Story 4.2 ou post-MVP.
	test.skip('filtre combinés (type + client + search)', async () => {});
	test.skip('pagination navigation précédent/suivant', async () => {});

	// Story 21-1 (#245) — délai de paiement structuré sur la fiche contact.
	test('délai de paiement (jours) : saisie, préséance sur le texte libre, persistance', async ({
		page
	}) => {
		await goToContacts(page);

		const uniqueName = `TestContact PTD ${Date.now()}`;
		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		await page.fill('#form-name', uniqueName);

		// Le champ texte libre est actif tant que le délai est vide.
		await expect(page.locator('#form-payment-terms')).toBeEnabled();
		await page.fill('#form-payment-terms', 'texte libre legacy');

		// Renseigner le délai → le texte libre se désactive (préséance jours).
		await page.fill('#form-payment-terms-days', '30');
		await expect(page.locator('#form-payment-terms')).toBeDisabled();

		// Valeur hors bornes → bouton Créer désactivé (validation client).
		await page.fill('#form-payment-terms-days', '400');
		await expect(page.getByRole('button', { name: 'Créer' })).toBeDisabled();
		await page.fill('#form-payment-terms-days', '30');
		await expect(page.getByRole('button', { name: 'Créer' })).toBeEnabled();

		await page.getByRole('button', { name: 'Créer' }).click();
		await expect(page.getByText(uniqueName)).toBeVisible({ timeout: 5000 });

		// Rouvrir en édition : le délai est persisté, le texte libre désactivé
		// ET remplacé (review BH-2 : pas de résurrection du texte legacy —
		// le payload envoie null quand le délai est renseigné).
		const row = page.locator('tr', { hasText: uniqueName }).first();
		await row.getByRole('button', { name: /Modifier/ }).click();
		await expect(page.locator('#form-payment-terms-days')).toHaveValue('30');
		await expect(page.locator('#form-payment-terms')).toBeDisabled();
		await expect(page.locator('#form-payment-terms')).toHaveValue('');
		// Story 85-4b (AC-19) : le formulaire est un panneau de la page, non plus une fenêtre.
		await page.getByTestId('contact-form-panel').getByRole('button', { name: 'Annuler' }).click();

		// Cleanup.
		await row.getByRole('button', { name: /Archiver/ }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Archiver' }).click();
		await expect(page.getByText(uniqueName)).toHaveCount(0, { timeout: 5000 });
	});

	// Story 85-11 (AC-15) — le numéro TVA de la 85-4b entre dans le conflit de version : changé
	// ailleurs pendant la modification, il est montré sous son champ (« Enregistré
	// entre-temps », mis en forme suisse), et la saisie n'est pas écrasée. Capture d'écran si
	// `KESH_CAPTURES` nomme un dossier (recette visuelle, hors dépôt).
	test('un numéro TVA changé ailleurs : la valeur enregistrée est montrée sous le champ, la saisie reste', async ({
		page
	}) => {
		await goToContacts(page);
		const uniqueName = `TestContact TVA ${Date.now()}`;
		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		await page.fill('#form-name', uniqueName);
		await page.getByRole('button', { name: 'Créer' }).click();
		await expect(page.getByText(uniqueName)).toBeVisible({ timeout: 5000 });

		const row = page.locator('tr', { hasText: uniqueName }).first();
		await row.getByRole('button', { name: /Modifier/ }).click();
		await page.fill('#form-vat-number', 'DE222222222');

		const ctx = await authedApiContext(page);
		try {
			const found = await ctx.get(`/api/v1/contacts?search=${encodeURIComponent(uniqueName)}`);
			const contact = (await found.json()).items.find((i: { name: string }) => i.name === uniqueName);
			const put = await ctx.put(`/api/v1/contacts/${contact.id}`, {
				data: {
					contactType: contact.contactType,
					name: contact.name,
					isClient: contact.isClient,
					isSupplier: contact.isSupplier,
					addressStructured: contact.addressStructured,
					email: null,
					phone: null,
					ideNumber: null,
					vatNumber: 'CHE-109.322.551 TVA',
					clientNumber: null,
					defaultPaymentTerms: null,
					defaultPaymentTermsDays: null,
					language: null,
					salutation: contact.salutation,
					version: contact.version
				}
			});
			expect(put.ok()).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}

		await page.getByTestId('contact-form-submit').click();
		await expect(page.getByTestId('contact-conflict-changed-vat-number')).toContainText('CHE-109.322.551 TVA');
		await expect(page.locator('#form-vat-number')).toHaveValue('DE222222222');
		await expect(page.getByTestId('contact-conflict-notice')).toBeVisible();
		const captures = process.env.KESH_CAPTURES;
		if (captures) {
			await page.getByTestId('contact-form-panel').screenshot({ path: `${captures}/85-11-contact-conflit-numero-tva.png` });
		}
		await page.getByTestId('contact-form-panel').getByRole('button', { name: 'Annuler' }).click();
	});

	// Story 99-1 (#1370) — un contact modifié ailleurs pendant sa modification : le formulaire
	// reste ouvert avec la saisie, Kesh relit le contact et montre la valeur enregistrée
	// entre-temps ; le clic suivant part à la version relue. Avant, le formulaire se fermait et
	// la saisie était perdue. « Un autre utilisateur » est une écriture par l'API (même cookie).
	test('un contact modifié ailleurs : le formulaire reste ouvert, la valeur enregistrée est montrée, le second clic enregistre', async ({
		page
	}) => {
		await goToContacts(page);

		const uniqueName = `TestContact Conflit ${Date.now()}`;
		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		await page.fill('#form-name', uniqueName);
		await page.fill('#form-email', 'avant@example.ch');
		await page.getByRole('button', { name: 'Créer' }).click();
		await expect(page.getByText(uniqueName)).toBeVisible({ timeout: 5000 });

		const row = page.locator('tr', { hasText: uniqueName }).first();
		await row.getByRole('button', { name: /Modifier/ }).click();
		await page.fill('#form-phone', '021 555 00 00');

		// Un autre enregistre le même contact entre-temps : son e-mail change.
		const ctx = await authedApiContext(page);
		try {
			const found = await ctx.get(`/api/v1/contacts?search=${encodeURIComponent(uniqueName)}`);
			const contact = (await found.json()).items.find((i: { name: string }) => i.name === uniqueName);
			const put = await ctx.put(`/api/v1/contacts/${contact.id}`, {
				data: {
					contactType: contact.contactType,
					name: contact.name,
					isClient: contact.isClient,
					isSupplier: contact.isSupplier,
					addressStructured: contact.addressStructured,
					email: 'apres@example.ch',
					phone: null,
					ideNumber: null,
					clientNumber: null,
					defaultPaymentTerms: null,
					defaultPaymentTermsDays: null,
					language: null,
					salutation: contact.salutation,
					version: contact.version
				}
			});
			expect(put.ok()).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}

		await page.getByTestId('contact-form-submit').click();

		// Le formulaire reste ouvert, la saisie est intacte, la valeur d'ailleurs est reprise et nommée.
		await expect(page.getByTestId('contact-conflict-merged-email')).toContainText('apres@example.ch');
		await expect(page.getByTestId('contact-conflict-notice')).toBeVisible();
		await expect(page.getByTestId('contact-conflict-dialog')).toHaveCount(0);
		await expect(page.locator('#form-email')).toHaveValue('apres@example.ch');
		await expect(page.locator('#form-phone')).toHaveValue('021 555 00 00');

		// Le clic suivant part à la version relue et enregistre.
		await page.getByTestId('contact-form-submit').click();
		await expect(page.locator('#form-phone')).toHaveCount(0, { timeout: 5000 });
		await row.getByRole('button', { name: /Modifier/ }).click();
		await expect(page.locator('#form-email')).toHaveValue('apres@example.ch');
		await expect(page.locator('#form-phone')).toHaveValue('021 555 00 00');
		// Story 85-11 : depuis la 85-4b, le formulaire est dans le panneau de la page, plus dans
		// une fenêtre.
		await page.getByTestId('contact-form-panel').getByRole('button', { name: 'Annuler' }).click();

		// Cleanup.
		await row.getByRole('button', { name: /Archiver/ }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Archiver' }).click();
		await expect(page.getByText(uniqueName)).toHaveCount(0, { timeout: 5000 });
	});

	// Story 48-15 (#1331, AC5) — une rue trop longue n'est plus coupée en silence par
	// le navigateur : elle part entière, le serveur la refuse en le disant, la saisie
	// reste, et le contact n'est pas modifié. NPA et localité renseignés : sans eux,
	// l'écran refuse d'abord (« NPA et localité obligatoires ») et le message du
	// serveur n'apparaît jamais. Rouge si `maxlength={70}` revient sur `#form-street`
	// (M6 rejouée en E2E) : `fill` respecte l'attribut comme un collage.
	test('une rue de 71 caractères collée est refusée en le disant, non coupée', async ({ page }) => {
		await goToContacts(page);

		const uniqueName = `TestContact Rue ${Date.now()}`;
		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		await page.fill('#form-name', uniqueName);
		await page.fill('#form-street', 'Rue des Essais');
		await page.fill('#form-npa', '1000');
		await page.fill('#form-city', 'Lausanne');
		await page.getByTestId('contact-form-submit').click();
		await expect(page.getByText(uniqueName)).toBeVisible({ timeout: 5000 });

		/** Le contact, relu par l'API (non par l'écran). */
		const relire = async () => {
			const resp = await page.request.get(
				`/api/v1/contacts?search=${encodeURIComponent(uniqueName)}`
			);
			expect(resp.ok()).toBe(true);
			const { items } = (await resp.json()) as {
				items: {
					id: number;
					version: number;
					name: string;
					addressStructured: { street: string } | null;
				}[];
			};
			return items.find((c) => c.name === uniqueName);
		};

		// Revue P1 (B3, E6) : le contact s'archive dans un `finally`, par l'API, même si une
		// assertion échoue en route — la base de la suite est rendue telle qu'elle a été trouvée.
		try {
			const row = page.locator('tr', { hasText: uniqueName }).first();
			await row.getByRole('button', { name: /Modifier/ }).click();
			const rue71 = 'R'.repeat(71);
			await page.fill('#form-street', rue71);
			await expect(page.locator('#form-street')).toHaveValue(rue71);
			await page.getByTestId('contact-form-submit').click();

			// Le message est celui du serveur (`address_input.rs`, `check_lengths`), non traduit.
			await expect(page.getByTestId('contact-form-error')).toHaveText(
				'adresse : le champ rue dépasse 70 caractères (71)',
				{ timeout: 5000 }
			);
			await expect(page.locator('#form-street')).toHaveValue(rue71);

			// Le contact n'a pas changé.
			expect((await relire())?.addressStructured?.street).toBe('Rue des Essais');
		} finally {
			const contact = await relire();
			if (contact) {
				const archive = await page.request.put(`/api/v1/contacts/${contact.id}/archive`, {
					data: { version: contact.version }
				});
				expect(archive.ok()).toBe(true);
			}
		}
	});

	// #2297 — la limite se dit sous le champ, le bouton se grise, rien n'est coupé.
	test('un nom de plus de 70 caractères collé : refus dit sous le champ ; raccourci, il s’enregistre', async ({ page }) => {
		await goToContacts(page);
		await page.getByTestId('contact-new').click();
		const base = `Nom ${Date.now()} `;
		const long = base + 'x'.repeat(71 - base.length);
		await page.fill('#form-name', long);
		const refus = page.getByTestId('contact-name-too-long');
		await expect(refus).toContainText('Le nom compte 71 caractères ; 70 au plus');
		await expect(page.locator('#form-name')).toHaveValue(long);
		await expect(page.locator('#form-name')).toHaveAttribute('aria-describedby', 'form-name-error');
		await expect(page.getByTestId('contact-form-submit')).toBeDisabled();

		// Une personne : le prénom et le nom comptent ensemble.
		await page.selectOption('#form-type', 'Personne');
		await page.fill('#form-firstname', 'P'.repeat(35));
		await page.fill('#form-lastname', 'N'.repeat(35));
		await expect(refus).toContainText('comptent ensemble 71 caractères');
		await expect(page.getByTestId('contact-form-submit')).toBeDisabled();
		await page.selectOption('#form-type', 'Entreprise');

		await page.fill('#form-name', long.slice(0, 70));
		await expect(refus).toHaveCount(0);
		await page.getByTestId('contact-form-submit').click();
		await expect(page.locator('tr', { hasText: long.slice(0, 70) })).toBeVisible({ timeout: 5000 });

		const resp = await page.request.get(`/api/v1/contacts?search=${encodeURIComponent(base.trim())}`);
		const { items } = (await resp.json()) as { items: { id: number; version: number; name: string }[] };
		expect(items.map((c) => c.name)).toEqual([long.slice(0, 70)]);
		const archive = await page.request.put(`/api/v1/contacts/${items[0].id}/archive`, {
			data: { version: items[0].version },
		});
		expect(archive.ok()).toBe(true);
	});

	// Story v0200-corrections-mineures (#1336, AC5) — un e-mail de 321 caractères collé
	// n'est plus coupé à 320 : il part entier, le serveur le refuse en le disant, la saisie
	// reste, aucun contact n'est créé. Rouge si `maxlength={320}` revient sur `#form-email`
	// (M5 rejouée en E2E) : `fill` respecte l'attribut comme un collage.
	test('un e-mail de 321 caractères collé est refusé en le disant, non coupé', async ({ page }) => {
		await goToContacts(page);
		const uniqueName = `TestContact Mail ${Date.now()}`;
		const courriel = 'a'.repeat(309) + '@example.com';
		expect(courriel).toHaveLength(321);

		const relire = async () => {
			const resp = await page.request.get(
				`/api/v1/contacts?search=${encodeURIComponent(uniqueName)}`
			);
			expect(resp.ok()).toBe(true);
			const { items } = (await resp.json()) as {
				items: { id: number; version: number; name: string }[];
			};
			return items.find((c) => c.name === uniqueName);
		};

		try {
			await page.getByRole('button', { name: /Nouveau contact/ }).click();
			await page.fill('#form-name', uniqueName);
			await page.fill('#form-email', courriel);
			await expect(page.locator('#form-email')).toHaveValue(courriel);
			await page.getByTestId('contact-form-submit').click();

			// Message du serveur (`contacts.rs`, `MAX_EMAIL_LEN`), non traduit.
			await expect(page.getByTestId('contact-form-error')).toContainText(/\b320\b/, {
				timeout: 5000
			});
			await expect(page.locator('#form-email')).toHaveValue(courriel);
			expect(await relire()).toBeUndefined();
		} finally {
			const contact = await relire();
			if (contact) {
				await page.request.put(`/api/v1/contacts/${contact.id}/archive`, {
					data: { version: contact.version }
				});
			}
		}
	});

	// Story v0200-corrections-mineures (#1342, #1349, AC9) — le motif d'un bouton grisé
	// s'affiche au-dessus des boutons. Les assertions portent sur un motif NON VIDE, non sur
	// un texte : le catalogue chargé diffère des replis. Rien n'est enregistré. Rouge si
	// `blockedReason` reste vide (M9 rejouée en E2E).
	test('un bouton grisé dit pourquoi : pays seul, adresse partielle, IDE mal formé', async ({
		page
	}) => {
		await goToContacts(page);
		await page.getByRole('button', { name: /Nouveau contact/ }).click();
		const bouton = page.getByTestId('contact-form-submit');
		const motif = page.getByTestId('contact-form-blocked-reason');

		// (a) Raison sociale d'abord : le motif du nom est levé.
		await page.fill('#form-name', `TestContact Motif ${Date.now()}`);
		await expect(motif).toHaveText('');
		await expect(bouton).toBeEnabled();
		// Pays « FR » seul : seul motif possible.
		await page.fill('#form-country', 'FR');
		await expect(bouton).toBeDisabled();
		await expect(motif).toBeVisible();
		await expect(motif).not.toHaveText('');
		// NPA et localité : l'adresse est complète.
		await page.fill('#form-npa', '75002');
		await page.fill('#form-city', 'Paris');
		await expect(bouton).toBeEnabled();
		await expect(motif).toHaveText('');

		// (b) Adresse partielle : rue seule.
		await page.fill('#form-npa', '');
		await page.fill('#form-city', '');
		await page.fill('#form-country', 'CH');
		await page.fill('#form-street', 'Rue des Essais');
		await expect(bouton).toBeDisabled();
		await expect(motif).not.toHaveText('');
		await page.fill('#form-street', '');
		await expect(bouton).toBeEnabled();

		// (c) IDE mal formé.
		await page.fill('#form-ide', 'CHE-12');
		await expect(bouton).toBeDisabled();
		await expect(motif).not.toHaveText('');
	});
});

test.describe('Page contacts — réactiver un archivé (#2304)', () => {
	type Contact = { id: number; version: number; name: string; active: boolean };

	async function creer(page: import('@playwright/test').Page, name: string, clientNumber?: string) {
		await page.getByTestId('contact-new').click();
		await page.fill('#form-name', name);
		if (clientNumber) await page.fill('#form-client-number', clientNumber);
		await page.getByTestId('contact-form-submit').click();
		await expect(page.getByRole('cell', { name, exact: true })).toBeVisible();
	}

	async function archiver(page: import('@playwright/test').Page, name: string) {
		const ligne = page.getByRole('row').filter({ hasText: name });
		await ligne.getByTestId('contact-archive').click();
		await page.getByRole('dialog').getByRole('button', { name: 'Archiver' }).click();
		await expect(page.getByRole('cell', { name, exact: true })).toHaveCount(0);
	}

	/** Archive ce qui reste actif, pour ne pas gêner les tests suivants. */
	async function ranger(page: import('@playwright/test').Page, marque: string) {
		const resp = await page.request.get(`/api/v1/contacts?search=${encodeURIComponent(marque)}`);
		const { items } = (await resp.json()) as { items: Contact[] };
		for (const c of items.filter((x) => x.active && x.name.includes(marque))) {
			const r = await page.request.put(`/api/v1/contacts/${c.id}/archive`, {
				data: { version: c.version }
			});
			expect(r.ok()).toBe(true);
		}
	}

	test('archiver, inclure les archivés, réactiver, modifier', async ({ page }) => {
		await goToContacts(page);
		const marque = `Reac${Date.now()}`;
		const nom = `TestContact ${marque}`;
		try {
			await creer(page, nom);
			await archiver(page, nom);
			await page.getByTestId('contact-filter-archived').check();
			const ligne = page.getByRole('row').filter({ hasText: nom });
			await expect(ligne.getByTestId('contact-edit')).toHaveCount(0);
			// La ligne est estompée, pas son bouton : il paraîtrait inactif.
			await expect(ligne.getByRole('cell', { name: nom, exact: true })).toHaveCSS('opacity', '0.6');
			await expect(ligne.getByRole('cell').last()).toHaveCSS('opacity', '1');

			await ligne.getByRole('button', { name: `Réactiver ${nom}` }).click();
			await expect(page.getByText(`Contact « ${nom} » réactivé`)).toBeVisible();
			await expect(ligne.getByTestId('contact-reactivate')).toHaveCount(0);
			// Le focus, perdu avec la ligne relue, va au crayon de la même ligne.
			await expect(ligne.getByTestId('contact-edit')).toBeFocused();

			await page.keyboard.press('Enter');
			await page.fill('#form-phone', '021 555 01 02');
			await page.getByTestId('contact-form-submit').click();
			await expect(page.getByTestId('contact-form-panel')).toHaveCount(0);
			await page.getByTestId('contact-filter-archived').uncheck();
			await expect(page.getByRole('cell', { name: nom, exact: true })).toBeVisible();
		} finally {
			await ranger(page, marque);
		}
	});

	test('numéro de client repris : refus qui nomme le porteur, focus rendu au bouton', async ({
		page
	}) => {
		await goToContacts(page);
		const marque = `Num${Date.now()}`;
		const ancien = `TestContact Ancien ${marque}`;
		const porteur = `TestContact Porteur ${marque}`;
		try {
			await creer(page, ancien, marque);
			await archiver(page, ancien);
			await creer(page, porteur, marque);
			await page.getByTestId('contact-filter-archived').check();
			const ligne = page.getByRole('row').filter({ hasText: ancien });
			await ligne.getByTestId('contact-reactivate').click();
			await expect(
				page.getByText(new RegExp(`ne peut pas être réactivé.*« ${porteur} »`))
			).toBeVisible();
			await expect(ligne.getByTestId('contact-reactivate')).toBeFocused();
			await expect(ligne.getByTestId('contact-reactivate')).toBeEnabled();
		} finally {
			await ranger(page, marque);
		}
	});
});

test.describe('Page contacts — accessibilité', () => {
	test('axe-core sans violations sur la liste contacts', async ({ page }) => {
		await goToContacts(page);
		await page.waitForLoadState('networkidle');
		const results = await new AxeBuilder({ page }).analyze();
		expect(results.violations).toEqual([]);
	});
});
