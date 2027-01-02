/**
 * Tests E2E — Page « Rappels » (Story 21-6b, Epic 21 #231).
 *
 * ⚠️ PRÉ-REQUIS : backend en KESH_TEST_MODE **avec vars SMTP factices** →
 * MockMailer capturant + `GET /api/v1/_test/sent-emails`. Recette : docs/testing.md.
 *
 * Couvre : liste groupée par débiteur, envoi unitaire (aperçu → e-mail capturé),
 * envoi lot (liste périmée comprise, Story 118-8), rappel manuel, contact sans e-mail (badge + non-cochable),
 * anti-double-submit (bouton disabled en vol → un seul e-mail), réponse perdue pendant
 * un envoi (Story 118-1 : avis d'issue inconnue), fenêtre retenue pendant l'envoi (118-2).
 */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	fetchSentEmails,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createAndValidateInvoiceViaApi,
	overdueDate,
	invoiceVersionViaApi,
	todayInZurich,
} from './helpers/api-fixtures';
import { intercepterUneFois } from './helpers/une-fois';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

/** Le numéro d'une facture validée, tel que la page des rappels l'affiche. */
async function invoiceNumberViaApi(page: Page, invoiceId: number): Promise<string> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get(`/api/v1/invoices/${invoiceId}`);
		expect(res.ok(), `facture : ${res.status()}`).toBeTruthy();
		return ((await res.json()) as { invoiceNumber: string }).invoiceNumber;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('Page Rappels (Story 21-6b)', () => {
	test('liste groupée + envoi unitaire → e-mail capturé', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Débiteur SA');
		const contact = await createContactWithAddressViaApi(page, name, 'debiteur@example.ch', 'Madame');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		const row = group.getByTestId('reminder-row');
		await expect(page.getByText(name).first()).toBeVisible();
		await expect(row.first()).toBeVisible();

		const before = (await fetchSentEmails(page)).length;

		// Ouvrir la modale d'envoi unitaire → aperçu serveur chargé.
		await row.first().getByTestId('reminder-send-open').click();
		await expect(page.getByTestId('reminder-send-to')).toContainText('debiteur@example.ch');
		await expect(page.getByTestId('reminder-send-confirm')).toBeEnabled();

		await page.getByTestId('reminder-send-confirm').click();
		// L'e-mail est capturé (avec PDF joint).
		await expect
			.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 })
			.toBe(before + 1);
		const sent = (await fetchSentEmails(page)).at(-1)!;
		expect(sent.to).toBe('debiteur@example.ch');
		expect(String(sent.attachmentFilename)).toMatch(/\.pdf$/);
	});

	// Story 25-4-b2 (#416, AC 10) — une facture RÉGLÉE EN PARTIE : l'aperçu du
	// rappel réclame le reste dû, pas le TTC. 4.5 × 200.— à 8.1 % = 972.90 ;
	// réglée de 400.— → reste 572.90, montant qui n'existait nulle part avant la
	// story (le texte réclamait 972.90 + frais). Seule la frontière HTTP réelle
	// dit que la grandeur traverse jusqu'à l'écran.
	test('facture réglée en partie : l’aperçu réclame le reste dû', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Partiel SA');
		const contact = await createContactWithAddressViaApi(page, name, 'partiel@example.ch', 'Madame');
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact, overdueDate());
		const ctx = await authedApiContext(page);
		try {
			const accounts = await ctx.get('/api/v1/accounts?includeArchived=false');
			expect(accounts.ok(), `comptes: ${accounts.status()}`).toBeTruthy();
			const cash = (
				(await accounts.json()) as {
					id: number;
					number: string;
					accountType: string;
					active: boolean;
					postable: boolean;
				}[]
			).find((a) => a.active && a.postable && a.accountType === 'Asset' && a.number.startsWith('10'));
			expect(cash, 'un compte de liquidités imputable').toBeTruthy();
			const settled = await ctx.post(`/api/v1/invoices/${invoiceId}/settlements`, {
				data: {
					settlementType: 'internal_account',
					accountId: cash!.id,
					amount: '400.00',
					settledOn: todayInZurich(),
					version: await invoiceVersionViaApi(ctx, invoiceId),
				},
			});
			expect(settled.ok(), `règlement: ${settled.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		await group.getByTestId('reminder-row').first().getByTestId('reminder-send-open').click();
		await expect(page.getByTestId('reminder-send-confirm')).toBeEnabled();
		await expect(page.getByRole('dialog').locator('textarea')).toHaveValue(/572\.90/);
	});

	test('contact sans e-mail : badge + case désactivée + envoi absent, manuel possible', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Sans Email SA');
		// Pas d'e-mail sur ce contact.
		const contact = await createContactWithAddressViaApi(page, name);
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		await expect(group.getByTestId('reminder-no-email-badge').first()).toBeVisible();
		// Case de sélection désactivée.
		await expect(group.getByTestId('reminder-batch-checkbox').first()).toBeDisabled();
		// Bouton d'envoi e-mail absent.
		await expect(group.getByTestId('reminder-send-open')).toHaveCount(0);
		// Rappel manuel disponible.
		await expect(group.getByTestId('reminder-manual-open').first()).toBeVisible();
	});

	test('rappel manuel → cycle avancé', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Manuel SA');
		const contact = await createContactWithAddressViaApi(page, name, 'manuel@example.ch');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		const row = group.getByTestId('reminder-row');
		await row.first().getByTestId('reminder-manual-open').click();
		await expect(page.getByTestId('manual-reminder-confirm')).toBeVisible();
		await page.getByTestId('manual-reminder-confirm').click();
		// Toast succès (la modale se ferme) — la ligne reste (niveau avancé).
		await expect(page.getByTestId('manual-reminder-confirm')).toHaveCount(0, { timeout: 10000 });
	});

	// Story 120-6a (#2293) — sur une fenêtre basse, seuls les champs défilent.
	test('rappel manuel à 360 × 480 : le titre et « Enregistrer » restent dans l’écran', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Petit Écran SA');
		const contact = await createContactWithAddressViaApi(page, name, 'petit@example.ch', 'Madame');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		await group.getByTestId('reminder-row').first().getByTestId('reminder-manual-open').click();
		const dialog = page.getByRole('dialog');
		await expect(page.getByTestId('manual-reminder-confirm')).toBeVisible();

		await page.setViewportSize({ width: 360, height: 480 });
		await expect(dialog.getByRole('heading')).toBeInViewport({ ratio: 1 });
		await expect(page.getByTestId('manual-reminder-confirm')).toBeInViewport({ ratio: 1 });
		// Le dernier champ s'atteint par le défilement, sans pousser le titre ni les boutons dehors.
		const note = dialog.locator('textarea');
		await note.scrollIntoViewIfNeeded();
		await expect(note).toBeInViewport({ ratio: 1 });
		await expect(dialog.getByRole('heading')).toBeInViewport({ ratio: 1 });
		await expect(page.getByTestId('manual-reminder-confirm')).toBeInViewport({ ratio: 1 });
	});

	test('envoi lot → rapport { accepted, failed }', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Lot SA');
		const contact = await createContactWithAddressViaApi(page, name, 'lot@example.ch');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		const row = group.getByTestId('reminder-row');
		const before = (await fetchSentEmails(page)).length;

		await row.first().getByTestId('reminder-batch-checkbox').check();
		await expect(page.getByTestId('reminder-selected-count')).toHaveText('1 sélectionnée(s)');
		await page.getByTestId('reminder-batch-send').click();

		await expect(page.getByTestId('reminder-batch-report')).toBeVisible({ timeout: 10000 });
		await expect
			.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 })
			.toBe(before + 1);
	});

	/**
	 * Story 118-8 (#2272) — deux onglets sur la même liste. Le second lot part d'une liste périmée :
	 * le serveur refuse la facture, dit à partir de quand, et la liste relue ne la montre plus.
	 */
	test('lot depuis une liste périmée : « Trop tôt pour ce rappel », un seul e-mail', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Deux Onglets SA');
		const to = `onglets-${Date.now()}@example.ch`;
		const contact = await createContactWithAddressViaApi(page, name, to);
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		const second = await page.context().newPage();
		const cocher = async (p: Page) => {
			await p.goto('/invoices/reminders');
			const row = p.locator('div.rounded', { hasText: name }).getByTestId('reminder-row');
			await row.first().getByTestId('reminder-batch-checkbox').check();
			return row;
		};
		await cocher(page);
		const row = await cocher(second);

		await page.getByTestId('reminder-batch-send').click();
		await expect(page.getByTestId('reminder-batch-report')).toBeVisible({ timeout: 10000 });
		await expect(page.getByTestId('reminder-batch-failed-row')).toHaveCount(0);

		await second.getByTestId('reminder-batch-send').click();
		const echec = second.getByTestId('reminder-batch-failed-row');
		await expect(echec).toHaveText(/Trop tôt pour ce rappel : possible dès le \d{2}\.\d{2}\.\d{4}/);
		await expect(row).toHaveCount(0);
		expect((await fetchSentEmails(page)).filter((e) => e.to === to)).toHaveLength(1);
		await second.close();
	});

	/**
	 * AC 25 — anti-double-submit (AC de premier plan). Le backend n'a AUCUNE
	 * garde ; un double-clic non protégé enverrait deux e-mails réels au débiteur.
	 *
	 * Portée du test (honnêteté de couverture) : il verrouille l'INVARIANT MÉTIER
	 * (« un seul e-mail part ») ET la **couche B** (le bouton passe `disabled`
	 * pendant le vol — c'est la protection porteuse : un `<button disabled>` natif
	 * ne redispatche aucun `click`). Les couches A (garde `handleConfirm`) et C
	 * (garde de ré-entrance `if (sendingUnit) return`) sont de la défense en
	 * profondeur : elles couvrent la course où B ne serait pas encore rendu, non
	 * reproductible en E2E séquentiel — vérifiées par revue de code, pas par ce
	 * test. La couche D (modale non fermable en vol) a son test, plus bas (118-2).
	 */
	test('anti-double-submit : le bouton se désactive en vol, un seul e-mail', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('AntiDouble SA');
		const contact = await createContactWithAddressViaApi(page, name, 'anti@example.ch');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		const row = group.getByTestId('reminder-row');
		const before = (await fetchSentEmails(page)).length;

		// Ralentit le POST d'envoi (laisse le temps d'observer le disabled).
		await page.route('**/reminders/send', async (route) => {
			await new Promise((r) => setTimeout(r, 800));
			await route.continue();
		});

		await row.first().getByTestId('reminder-send-open').click();
		const confirm = page.getByTestId('reminder-send-confirm');
		await confirm.click();
		// Immédiatement après le clic, le bouton est disabled (couche B).
		await expect(confirm).toBeDisabled();
		// Un 2e clic ne peut pas passer (bouton disabled) — tenter quand même.
		await confirm.click({ force: true }).catch(() => {});

		await expect
			.poll(async () => (await fetchSentEmails(page)).length, { timeout: 10000 })
			.toBe(before + 1);
		// Toujours exactement un seul e-mail (pas de double-envoi).
		expect((await fetchSentEmails(page)).length).toBe(before + 1);
	});

	/**
	 * Story 118-1 (#2270) — la réponse d'un envoi se perd. La coupure est réelle :
	 * `route.fetch()` envoie la requête au serveur, puis `route.abort()` jette sa réponse.
	 * L'e-mail est parti et le rappel est enregistré ; la page ne le sait pas, le dit, et relit.
	 */
	test('réponse perdue après un envoi réussi : avis, un seul e-mail, la facture a quitté la liste', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Reponse Perdue SA');
		const to = `perdue-${Date.now()}@example.ch`;
		const contact = await createContactWithAddressViaApi(page, name, to);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact, overdueDate());
		const number = await invoiceNumberViaApi(page, invoiceId);

		await page.route('**/reminders/send', async (route) => {
			const response = await route.fetch();
			expect(response.status(), 'le serveur a bien envoyé et enregistré').toBe(201);
			await route.abort('connectionreset');
		});

		await page.goto('/invoices/reminders');
		const row = page.locator('div.rounded', { hasText: name }).getByTestId('reminder-row');
		await row.first().getByTestId('reminder-send-open').click();
		await page.getByTestId('reminder-send-confirm').click();

		const notice = page.getByTestId('reminders-outcome-unknown');
		await expect(notice).toBeVisible();
		await expect(notice).toContainText(number);
		await expect(page.getByTestId('reminder-send-confirm')).toHaveCount(0);
		// Relire : la facture a quitté la liste, son rappel est parti. L'avis reste.
		await page.getByTestId('reminders-outcome-unknown-reread').click();
		await expect(page.getByTestId('reminders-outcome-unknown-reread')).toBeEnabled();
		await expect(row).toHaveCount(0);
		await expect(notice).toContainText(number);
		expect((await fetchSentEmails(page)).filter((e) => e.to === to)).toHaveLength(1);

		// L'historique de la facture le confirme.
		await page.goto(`/invoices/${invoiceId}`);
		await expect(page.getByTestId('reminder-history-row')).toHaveCount(1);
	});

	test('504 avant le serveur : avis, aucun e-mail ; la facture peut être renvoyée, l’avis disparaît', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Passerelle SA');
		const to = `passerelle-${Date.now()}@example.ch`;
		const contact = await createContactWithAddressViaApi(page, name, to);
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact, overdueDate());
		const number = await invoiceNumberViaApi(page, invoiceId);
		const recus = async () => (await fetchSentEmails(page)).filter((e) => e.to === to).length;

		// Une seule fois : le second envoi va au serveur.
		await intercepterUneFois(
			page,
			'**/reminders/send',
			(route) => route.fulfill({ status: 504, contentType: 'text/html', body: '<h1>504</h1>' }),
		);

		await page.goto('/invoices/reminders');
		const row = page.locator('div.rounded', { hasText: name }).getByTestId('reminder-row');
		await row.first().getByTestId('reminder-send-open').click();
		await page.getByTestId('reminder-send-confirm').click();

		const notice = page.getByTestId('reminders-outcome-unknown');
		await expect(notice).toContainText(number);
		await expect(row).toHaveCount(1);
		expect(await recus()).toBe(0);

		await row.first().getByTestId('reminder-send-open').click();
		await page.getByTestId('reminder-send-confirm').click();
		await expect.poll(recus, { timeout: 10000 }).toBe(1);
		await expect(row).toHaveCount(0);
		await expect(notice).toHaveCount(0);
	});

	/**
	 * Story 118-2 (#2155) — la fenêtre d'envoi ne se ferme pas tant que la réponse n'est pas là.
	 * L'envoi est retenu, puis refusé (réponse simulée) : le refus se lit dans la fenêtre restée
	 * ouverte. Après lui, elle se ferme, et le bouton de la ligne la rouvre.
	 */
	test('clic hors de la fenêtre et Échap pendant l’envoi : elle reste ouverte, le refus se lit', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Fenetre SA');
		const contact = await createContactWithAddressViaApi(page, name, 'fenetre@example.ch');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		let refuser!: () => void;
		const retenue = new Promise<void>((r) => (refuser = r));
		await page.route('**/reminders/send', async (route) => {
			await retenue;
			await route.fulfill({
				status: 409,
				contentType: 'application/json',
				body: JSON.stringify({
					error: { code: 'REMINDER_AMOUNTS_CHANGED', message: 'Refus simulé des montants' },
				}),
			});
		});

		await page.goto('/invoices/reminders');
		const row = page.locator('div.rounded', { hasText: name }).getByTestId('reminder-row').first();
		await row.getByTestId('reminder-send-open').click();
		const confirm = page.getByTestId('reminder-send-confirm');
		await confirm.click();
		await expect(confirm).toBeDisabled();

		// Un clic sur le voile, puis Échap. La bibliothèque traite le clic après 10 ms : laisser à une
		// fermeture le temps de se produire, avant de rendre la réponse.
		await page.mouse.click(5, 5);
		await page.keyboard.press('Escape');
		await page.waitForTimeout(500);
		await expect(confirm).toBeVisible();

		// Tab, dans les deux sens, n'atteint jamais la page derrière la fenêtre : Entrée y suivrait un
		// lien en plein envoi. Le focus va à la fenêtre, ou à rien (`body`).
		const ailleurs = () =>
			page.evaluate(() => {
				const a = document.activeElement;
				return a && a !== document.body && !a.closest('[data-slot="dialog-content"]')
					? a.outerHTML.slice(0, 120)
					: null;
			});
		for (const touche of [...Array(8).fill('Tab'), ...Array(8).fill('Shift+Tab')]) {
			await page.keyboard.press(touche);
			expect(await ailleurs(), `focus après ${touche}`).toBeNull();
		}

		refuser();
		await expect(page.getByTestId('reminder-send-error')).toContainText('Refus simulé des montants');
		// La fenêtre tient dans l'écran (1280 × 720), message compris.
		const dialogue = page.getByRole('dialog');
		for (const element of [
			dialogue.locator('[data-slot="dialog-title"]'),
			dialogue.locator('[data-slot="dialog-close"]'),
			page.getByTestId('reminder-send-error'),
			dialogue.locator('[data-slot="dialog-footer"] button').first(),
			confirm,
		])
			await expect(element).toBeInViewport({ ratio: 1 });

		// Après le refus, le clic au dehors ferme de nouveau, et la ligne rouvre sans le message.
		await expect(confirm).toBeEnabled();
		await page.mouse.click(5, 5);
		await expect(confirm).toHaveCount(0);
		await row.getByTestId('reminder-send-open').click();
		await expect(confirm).toBeEnabled();
		await expect(page.getByTestId('reminder-send-error')).toHaveCount(0);
	});

	/**
	 * AC 24 — garde du cap 20 côté UI (miroir du 422 BATCH_TOO_LARGE backend) :
	 * au-delà de 20 factures sélectionnées, le message de cap s'affiche et le
	 * bouton d'envoi lot est désactivé (aucune requête vouée au 422 ne part).
	 */
	test('cap 20 : au-delà de 20 sélectionnées, message + bouton lot désactivé', async ({ page }) => {
		test.slow(); // 21 factures créées via API → run plus long
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Cap SA');
		const contact = await createContactWithAddressViaApi(page, name, 'cap@example.ch');
		for (let i = 0; i < 21; i++) {
			await createAndValidateInvoiceViaApi(page, contact, overdueDate());
		}

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		const checkboxes = group.getByTestId('reminder-batch-checkbox');
		await expect(checkboxes).toHaveCount(21);
		const count = await checkboxes.count();
		for (let i = 0; i < count; i++) await checkboxes.nth(i).check();

		await expect(page.getByTestId('reminder-selected-count')).toHaveText('21 sélectionnée(s)');
		await expect(page.getByTestId('reminder-cap-warning')).toBeVisible();
		await expect(page.getByTestId('reminder-batch-send')).toBeDisabled();
	});

	/**
	 * AC 21 / D18 — le rappel manuel autorise le SAUT de niveau (contrairement à
	 * l'envoi unitaire, borné au prochain). Sur une facture au niveau 1, le
	 * `<select>` manuel doit proposer TOUS les niveaux configurés (3 par défaut),
	 * pas seulement le niveau 1.
	 */
	test('rappel manuel : le sélecteur propose le saut vers tous les niveaux configurés', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('Saut SA');
		const contact = await createContactWithAddressViaApi(page, name, 'saut@example.ch');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		const group = page.locator('div.rounded', { hasText: name });
		await group.getByTestId('reminder-row').first().getByTestId('reminder-manual-open').click();
		// Config seedée par défaut = 3 niveaux. Le sélecteur doit offrir TOUS les
		// niveaux configurés (≥ 3) malgré nextLevel=1 : avec la régression D18
		// (borné à nextLevel), il n'y aurait qu'une seule option → échec. `≥`
		// plutôt que `===` pour ne pas se coupler en dur au nombre exact du seed.
		const optionCount = await page.getByTestId('manual-reminder-level').locator('option').count();
		expect(optionCount).toBeGreaterThanOrEqual(3);
	});

	test('a11y : page peuplée sans violation axe dans le sous-arbre de la story', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('A11y SA');
		const contact = await createContactWithAddressViaApi(page, name, 'a11y@example.ch');
		await createAndValidateInvoiceViaApi(page, contact, overdueDate());

		await page.goto('/invoices/reminders');
		await expect(page.getByTestId('reminders-list')).toBeVisible();
		await page.waitForLoadState('networkidle');
		// Scopé au sous-arbre de la story. `button-name` réactivé (#256 clos —
		// les boutons de la liste portent un `<span class="sr-only">`). Story 58-5 (#253) :
		// `color-contrast` est enforcée aussi.
		const results = await new AxeBuilder({ page }).include('[data-testid="reminders-list"]').analyze();
		expect(results.violations).toEqual([]);
	});
});
