import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createAndValidateInvoiceViaApi,
	createInvoiceWithLinesViaApi,
	todayInZurich,
} from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import {
	afficherAncienNomLong,
	nomDe120,
	verifierDefilementDuTableau,
	verifierHauteurParMode,
	verifierLargeurDeListe,
	verifierNomLong,
} from './helpers/largeur';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	// Clear localStorage after each test to prevent token bleed to next test
	await clearAuthStorage(page);
});

/**
 * Tests E2E — Factures brouillon (Story 5.1)
 *
 * Prérequis seed DB :
 * - admin bootstrap (admin / admin123)
 * - une `companies` active
 *
 * Les tests créent leurs propres contacts et factures avec suffixes uniques.
 */

async function login(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

async function createContactViaApi(page: import('@playwright/test').Page, name: string): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name,
				isClient: true,
				isSupplier: false,
				defaultPaymentTerms: '30 jours net',
			},
		});
		expect(res.ok(), `createContactViaApi failed: ${res.status()}`).toBeTruthy();
		const json = await res.json();
		return json.id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function createProductViaApi(
	page: import('@playwright/test').Page,
	name: string,
	unitPrice: string,
	vatRate: string,
): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/products', {
			data: { name, unitPrice, vatRate },
		});
		expect(res.ok(), `createProductViaApi failed: ${res.status()}`).toBeTruthy();
		const json = await res.json();
		return json.id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('Factures — liste', () => {
	test('affiche le titre et le bouton Nouvelle facture', async ({ page }) => {
		await login(page);
		await page.goto('/invoices');
		await expect(page.getByRole('heading', { name: 'Factures' })).toBeVisible();
		await expect(page.getByRole('button', { name: /Nouvelle facture/ })).toBeVisible();
	});

	// Note (D-6-1-D) : avec le seed E2E actuel (bootstrap admin seul), la liste
	// /invoices est vide → ce test axe valide uniquement l'empty state. Une fois
	// Story 6-4 (`seed_accounting_company`) en place, étendre pour couvrir l'état
	// peuplé (badges statut, contraste lignes de tableau, etc.).
	test('axe-core sans violations sur la liste factures (empty state)', async ({ page }) => {
		await login(page);
		await page.goto('/invoices');
		await page.waitForLoadState('networkidle');
		const results = await new AxeBuilder({ page }).analyze();
		expect(results.violations).toEqual([]);
	});
});

/**
 * Story 21-6a (#231, D10) — badge « suspendu » + filtre en liste factures.
 *
 * Avant cette story, suspendre une facture la faisait disparaître de la liste
 * à rappeler sans qu'aucune surface de lecture ne la signale : elle devenait
 * introuvable, donc impossible à réactiver.
 */
test.describe('Factures — suspension des rappels (21-6a)', () => {
	/** Suspend une facture via l'API 21-5a (le toggle UI arrive en 21-6c). */
	async function pauseInvoiceViaApi(
		page: import('@playwright/test').Page,
		invoiceId: number,
		note: string,
	): Promise<void> {
		const ctx = await authedApiContext(page);
		try {
			const get = await ctx.get(`/api/v1/invoices/${invoiceId}`);
			expect(get.ok(), `get invoice failed: ${get.status()}`).toBeTruthy();
			const { version } = await get.json();
			const res = await ctx.put(`/api/v1/invoices/${invoiceId}/dunning-pause`, {
				data: { version, note },
			});
			expect(res.ok(), `dunning-pause failed: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
	}

	test('badge « suspendu » visible et filtre tri-état fonctionnel', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);

		const pausedName = uniq('Suspendu SA');
		const activeName = uniq('Actif SA');
		const pausedContact = await createContactWithAddressViaApi(page, pausedName);
		const activeContact = await createContactWithAddressViaApi(page, activeName);
		const pausedInvoice = await createAndValidateInvoiceViaApi(page, pausedContact);
		await createAndValidateInvoiceViaApi(page, activeContact);

		await pauseInvoiceViaApi(page, pausedInvoice, 'litige en cours');

		// Sans filtre : les deux factures, et le badge signale la suspendue.
		await page.goto('/invoices');
		const pausedRow = page.locator('tbody tr', { hasText: pausedName });
		const activeRow = page.locator('tbody tr', { hasText: activeName });
		await expect(pausedRow).toBeVisible();
		await expect(activeRow).toBeVisible();
		await expect(pausedRow.getByTestId('invoice-paused-badge')).toBeVisible();
		await expect(activeRow.getByTestId('invoice-paused-badge')).toHaveCount(0);

		// La note de suspension est lisible en infobulle (seule surface visuelle en v1)…
		await expect(pausedRow.getByTestId('invoice-paused-badge')).toHaveAttribute(
			'title',
			/litige en cours/,
		);
		// …ET annoncée aux lecteurs d'écran. `title` seul ne suffit pas : son
		// annonce est notoirement peu fiable, et un `aria-label` réduit à
		// « Suspendu » priverait définitivement l'utilisateur non-voyant du
		// motif de la suspension. Choix délibéré, verrouillé ici (cf. Dev
		// Agent Record, déviation AC 18).
		await expect(pausedRow.getByTestId('invoice-paused-badge')).toHaveAttribute(
			'aria-label',
			/litige en cours/,
		);

		// Filtre « Suspendus » → la facture active disparaît.
		await page.getByTestId('invoice-paused-filter').selectOption('paused');
		await expect(pausedRow).toBeVisible();
		await expect(activeRow).toHaveCount(0);
		await expect(page).toHaveURL(/paused=paused/);

		// Filtre « Actifs » → la suspendue disparaît.
		await page.getByTestId('invoice-paused-filter').selectOption('not-paused');
		await expect(activeRow).toBeVisible();
		await expect(pausedRow).toHaveCount(0);
		await expect(page).toHaveURL(/paused=not-paused/);

		// Retour à « Tous » → défaut, param absent de l'URL.
		await page.getByTestId('invoice-paused-filter').selectOption('all');
		await expect(pausedRow).toBeVisible();
		await expect(activeRow).toBeVisible();
		await expect(page).not.toHaveURL(/paused=/);
	});

	test('le filtre survit à un rechargement (synchro URL bidirectionnelle)', async ({ page }) => {
		await login(page);
		await page.goto('/invoices?paused=paused');
		await expect(page.getByTestId('invoice-paused-filter')).toHaveValue('paused');
	});

	// Changer de filtre depuis une page > 1 doit ramener à la première page :
	// sinon l'offset survit à un jeu de résultats rétréci et l'utilisateur voit
	// une liste vide en croyant que le filtre est cassé.
	test('changer le filtre remet la pagination à zéro', async ({ page }) => {
		await login(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Pagination SA'));
		await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
		// Une liste de 45 factures, simulée : la page 2 existe, et la page ne se replie pas
		// d'elle-même sur la première (une page au-delà du total le fait, Story 98-3).
		await page.route(
			(url) => url.pathname === '/api/v1/invoices',
			async (route) => {
				const url = new URL(route.request().url());
				const offset = Number(url.searchParams.get('offset') ?? '0');
				url.searchParams.set('offset', '0');
				url.searchParams.delete('paused');
				const res = await route.fetch({ url: url.toString() });
				await route.fulfill({ response: res, json: { ...(await res.json()), offset, total: 45 } });
			},
		);
		await page.goto('/invoices?offset=20');
		await expect(page.getByTestId('invoice-pagination-prev')).toBeEnabled();
		await expect(page).toHaveURL(/offset=20/);
		// La pagination reste affichée pendant la relecture (98-4, C-9) : sans attendre la réponse, le test
		// finirait avec une requête interceptée encore en vol.
		const relue = page.waitForResponse((r) => {
			const url = new URL(r.url());
			return url.pathname === '/api/v1/invoices' && url.searchParams.has('paused');
		});
		await page.getByTestId('invoice-paused-filter').selectOption('paused');
		await expect(page).not.toHaveURL(/offset=/);
		expect(new URL((await relue).url()).searchParams.get('offset') ?? '0').toBe('0');
		await expect(page.getByTestId('invoice-pagination-prev')).toBeDisabled();
	});

	// Story 114-5 (#2063) : au clavier, quand « Suivant » s'éteint à la dernière page, le focus passe
	// sur « Précédent » au lieu de retomber sur la page.
	test('le focus passe sur Précédent quand Suivant s’éteint', async ({ page }) => {
		await login(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Focus pagination SA'));
		await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
		// 45 factures simulées, pages de 20 : depuis offset 20, « Suivant » mène à la dernière page.
		await page.route(
			(url) => url.pathname === '/api/v1/invoices',
			async (route) => {
				const url = new URL(route.request().url());
				const offset = Number(url.searchParams.get('offset') ?? '0');
				url.searchParams.set('offset', '0');
				const res = await route.fetch({ url: url.toString() });
				await route.fulfill({ response: res, json: { ...(await res.json()), offset, total: 45 } });
			},
		);
		await page.goto('/invoices?offset=20');
		const next = page.getByTestId('invoice-pagination-next');
		await expect(next).toBeEnabled();
		await next.focus();
		// Les assertions ci-dessous ne dépendent que de l'état client : sans attendre la relecture
		// offset=40, le test finirait avec une requête interceptée encore en vol.
		const relue = page.waitForResponse((r) => {
			const url = new URL(r.url());
			return url.pathname === '/api/v1/invoices' && url.searchParams.get('offset') === '40';
		});
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(/offset=40/);
		await expect(next).toBeDisabled();
		await relue;
		// Après la relecture : le focus tient sur « Précédent ».
		await expect(page.getByTestId('invoice-pagination-prev')).toBeFocused();
	});

	test('une valeur de filtre invalide dans l’URL retombe sur le défaut', async ({ page }) => {
		await login(page);
		await page.goto('/invoices?paused=bogus');
		// La whitelist client neutralise la valeur : aucun 400, retour à « all ».
		await expect(page.getByTestId('invoice-paused-filter')).toHaveValue('all');
	});

	// Étend le test axe historique de ce fichier, qui n'exerçait que l'empty
	// state (son commentaire demandait explicitement d'aller jusqu'à l'état
	// peuplé). Ce test a effectivement attrapé un défaut réel du badge 21-6a :
	// il colorait le texte avec la MÊME variable que la teinte de fond → 3.69:1,
	// sous le minimum AA. Corrigé (11.4:1).
	//
	// #256 CLOS : les boutons d'action des lignes (icône seule, `aria-hidden`)
	// portent désormais un `aria-label` explicite, et le badge `.unpaid` adopte
	// le patron AA-safe (texte primaire sur tint neutre). Le `disableRules
	// (['button-name'])` historique est donc retiré — ce test enforce maintenant
	// `button-name` ET `color-contrast` sur la liste peuplée (garde anti-régression).
	//
	// Story 98-1 (#1970) : un brouillon et une annulée s'y ajoutent, pour que le contraste
	// des trois pastilles d'état de la liste soit mesuré sur le rendu réel. La liste se
	// borne au contact du test : ses trois factures sont sur la première page.
	test('axe-core sans violations sur la liste peuplée (pastilles d’état, badge suspendu)', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const name = uniq('A11y SA');
		const contact = await createContactWithAddressViaApi(page, name);
		const invoice = await createAndValidateInvoiceViaApi(page, contact);
		await pauseInvoiceViaApi(page, invoice, 'contrôle a11y');
		await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
		const cancelled = await createAndValidateInvoiceViaApi(page, contact);
		const ctx = await authedApiContext(page);
		try {
			const avoir = await ctx.post('/api/v1/credit-notes', {
				data: { invoiceId: cancelled, date: todayInZurich() },
			});
			expect(avoir.ok(), `avoir : ${avoir.status()} ${await avoir.text()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}

		await page.goto(`/invoices?contactId=${contact}`);
		await expect(page.getByTestId('invoice-paused-badge').first()).toBeVisible();
		for (const status of ['draft', 'validated', 'cancelled']) {
			await expect(
				page.locator(`[data-testid="invoice-status-badge"][data-status="${status}"]`),
			).toHaveCount(1);
		}
		await page.waitForLoadState('networkidle');
		const results = await new AxeBuilder({ page }).analyze();
		expect(results.violations).toEqual([]);
	});
});

/**
 * Story 21-6c (#231) — Toggle de suspension + historique des rappels sur la
 * fiche facture. FRONTEND PUR (endpoints livrés 21-5a).
 *
 * Le scénario clé était l'**anti-régression du piège n°1** : pause/resume
 * renvoient un `DunningPauseResponse` (version incrémentée), pas la facture
 * entière — si la nouvelle version n'était pas ré-appliquée, la prochaine action
 * version-portante prenait un 409.
 *
 * ⚠️ **Story 24-3 (#372) — ce risque a disparu par conception du côté du
 * règlement**, qui ne porte plus de version : enregistrer un règlement n'est pas
 * modifier la facture, c'est y ajouter un fait. Le cas continue de valoir, mais
 * il prouve désormais autre chose — que **pause et règlement sont orthogonaux**,
 * dans les deux sens. Le piège n°1 reste réel pour les actions qui portent
 * encore une version (validation, suppression, modification).
 */
test.describe('Factures — suspension & historique sur la fiche (21-6c)', () => {
	/** Enregistre un rappel manuel (papier) via l'API 21-5a — peuple l'historique. */
	async function recordManualReminderViaApi(
		page: import('@playwright/test').Page,
		invoiceId: number,
		levelNumber: number,
		note: string,
	): Promise<void> {
		const ctx = await authedApiContext(page);
		try {
			// #421 : la route refuse une date d'envoi d'un jour de Zurich à venir ;
			// un midi fixe pouvait être futur. Une heure avant l'appel est passée
			// à toute heure.
			const sentAt = new Date(Date.now() - 3_600_000).toISOString().slice(0, 19);
			const res = await ctx.post(`/api/v1/invoices/${invoiceId}/reminders/manual`, {
				// #249 : sentAt = NaiveDateTime (jamais date nue).
				data: { levelNumber, sentAt, note },
			});
			expect(res.ok(), `manual reminder failed: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
	}

	test('toggle suspension bout-en-bout + pas de 409 sur l’action suivante', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);

		const contact = await createContactWithAddressViaApi(page, uniq('Toggle SA'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact);

		await page.goto(`/invoices/${invoiceId}`);

		// État initial : active → bouton « Suspendre », pas de badge.
		await expect(page.getByTestId('invoice-paused-badge')).toHaveCount(0);
		await page.getByTestId('dunning-pause-button').click();

		// Modale : saisir un motif, confirmer.
		await page.getByTestId('dunning-pause-note').fill('litige client');
		await page.getByTestId('dunning-pause-confirm').click();

		// Badge « Suspendu » visible, motif en infobulle, bouton bascule « Reprendre ».
		await expect(page.getByTestId('invoice-paused-badge')).toBeVisible();
		await expect(page.getByTestId('invoice-paused-badge')).toHaveAttribute(
			'title',
			/litige client/,
		);
		await expect(page.getByTestId('dunning-resume-button')).toBeVisible();

		// Reprise directe (pas de modale, D-c1) → le badge disparaît. Prouve la
		// ré-application de version À TRAVERS pause→resume (chaque toggle rejoue
		// une version incrémentée : sans ré-application, le 2e appel prendrait 409).
		await page.getByTestId('dunning-resume-button').click();
		await expect(page.getByTestId('invoice-paused-badge')).toHaveCount(0);
		await expect(page.getByTestId('dunning-pause-button')).toBeVisible();

		// Re-suspendre, puis anti-régression piège n°1 : après pause (version
		// incrémentée serveur), régler la facture DOIT réussir.
		//
		// ⚠️ **Story 24-3 (#372) — le risque de 409 a disparu PAR CONCEPTION**,
		// et le cas en sort renforcé plutôt qu'affaibli. Il vérifiait qu'une
		// action « version-portante d'un autre type » survivait au bump de
		// version d'une pause ; le règlement ne porte plus de version du tout,
		// parce qu'enregistrer un règlement n'est pas modifier la facture, c'est
		// y ajouter un fait. Ce que le cas prouve désormais : la pause et le
		// règlement sont **orthogonaux**, dans les deux sens.
		await page.getByTestId('dunning-pause-button').click();
		await page.getByTestId('dunning-pause-confirm').click();
		await expect(page.getByTestId('invoice-paused-badge')).toBeVisible();
		await page.getByTestId('settle-open').click();
		await page.getByTestId('settle-type').selectOption('internal_account');
		await page.getByTestId('settle-account').selectOption({ index: 1 });
		await page.getByTestId('settle-confirm').click();
		// Succès prouvé : le bouton de règlement s'efface (la facture est soldée).
		// Son annulation se fait par contre-passation, depuis la ligne du
		// règlement (Story 25-3-a-1, #414).
		await expect(page.getByTestId('settle-open')).toHaveCount(0);
		// Le badge de suspension persiste (la pause n'a pas été perdue).
		await expect(page.getByTestId('invoice-paused-badge')).toBeVisible();
		// BH1 (review P1) : facture payée = hors dunning → boutons Suspendre/Reprendre masqués.
		await expect(page.getByTestId('dunning-pause-button')).toHaveCount(0);
		await expect(page.getByTestId('dunning-resume-button')).toHaveCount(0);
	});

	test('reprise d’une facture supprimée entre-temps → retour liste (fiche fantôme)', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);

		const contact = await createContactWithAddressViaApi(page, uniq('Fantôme SA'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact);
		// Suspendre via l'API pour que le bouton « Reprendre » soit rendu.
		const ctxPause = await authedApiContext(page);
		try {
			const get = await ctxPause.get(`/api/v1/invoices/${invoiceId}`);
			const { version } = await get.json();
			const res = await ctxPause.put(`/api/v1/invoices/${invoiceId}/dunning-pause`, {
				data: { version, note: 'à supprimer' },
			});
			expect(res.ok()).toBeTruthy();
		} finally {
			await disposeContextSafe(ctxPause);
		}

		await page.goto(`/invoices/${invoiceId}`);
		await expect(page.getByTestId('dunning-resume-button')).toBeVisible();

		// La facture est supprimée par un autre acteur (autre onglet/utilisateur).
		// ⛔ Story 25-2-b-2 (#440) — en DEUX temps désormais : une facture validée
		// ne se supprime plus directement, elle se **dévalide** d'abord. Le
		// parcours que ce test mesure — la fiche fantôme — ne change pas ; son
		// chemin, si. *Une facture disparaît toujours, mais plus d'un seul geste.*
		const ctxDel = await authedApiContext(page);
		try {
			const avant = await ctxDel.get(`/api/v1/invoices/${invoiceId}`);
			const { version } = await avant.json();
			const dev = await ctxDel.post(`/api/v1/invoices/${invoiceId}/unvalidate`, {
				data: { version },
			});
			expect(dev.ok(), `unvalidate failed: ${dev.status()}`).toBeTruthy();
			const del = await ctxDel.delete(`/api/v1/invoices/${invoiceId}`);
			expect(del.ok(), `delete failed: ${del.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctxDel);
		}

		// Reprendre → 404 → retour liste (patron fiche fantôme, review P1 ECH1) :
		// pas de blocage sur une fiche introuvable.
		await page.getByTestId('dunning-resume-button').click();
		await expect(page).toHaveURL(/\/invoices$/);
	});

	test('suspension : une erreur transitoire garde la modale ouverte + préserve le motif', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);

		const contact = await createContactWithAddressViaApi(page, uniq('Transient SA'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact);

		await page.goto(`/invoices/${invoiceId}`);

		// Forcer un 500 transitoire sur le PUT dunning-pause (une seule fois).
		let intercepted = 0;
		await page.route('**/api/v1/invoices/*/dunning-pause', async (route) => {
			intercepted += 1;
			await route.fulfill({
				status: 500,
				contentType: 'application/json',
				body: JSON.stringify({ code: 'INTERNAL', message: 'boom' }),
			});
		});

		await page.getByTestId('dunning-pause-button').click();
		await page.getByTestId('dunning-pause-note').fill('motif précieux');
		await page.getByTestId('dunning-pause-confirm').click();

		// Review P1 ECH2 : la modale reste ouverte, l'erreur inline s'affiche, et le
		// motif tapé n'est PAS perdu (pas de fermeture + reset).
		expect(intercepted).toBeGreaterThan(0);
		await expect(page.getByTestId('dunning-pause-confirm')).toBeVisible();
		await expect(page.getByTestId('dunning-pause-note')).toHaveValue('motif précieux');
	});

	test('historique des rappels affiché (canal manuel, ligne visible)', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);

		const contact = await createContactWithAddressViaApi(page, uniq('Histo SA'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact);
		// Le manuel n'exige PAS une facture échue, seulement validée + non payée.
		await recordManualReminderViaApi(page, invoiceId, 1, 'recommandé A+');

		await page.goto(`/invoices/${invoiceId}`);

		const history = page.getByTestId('reminder-history');
		await expect(history).toBeVisible();
		const rows = history.getByTestId('reminder-history-row');
		await expect(rows).toHaveCount(1);
		await expect(rows.first()).toContainText('Manuel');
	});

	// axe scopé (AC 18) : sous-arbre de la fiche facture (badge suspendu +
	// historique + boutons Suspendre/Reprendre). Story 58-5 (#253) : `color-contrast` et
	// `button-name` sont enforcées (#253 et #256 : le badge `.unpaid` et les boutons d'action
	// sont corrigés, comme le test voisin de la liste peuplée l'enforce déjà).
	test('axe-core sans violations sur la fiche (badge suspendu + historique)', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);

		const contact = await createContactWithAddressViaApi(page, uniq('Axe 6c SA'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contact);
		await recordManualReminderViaApi(page, invoiceId, 1, 'axe');

		await page.goto(`/invoices/${invoiceId}`);
		// Suspendre pour rendre le badge présent dans le sous-arbre audité.
		await page.getByTestId('dunning-pause-button').click();
		await page.getByTestId('dunning-pause-confirm').click();
		await expect(page.getByTestId('invoice-paused-badge')).toBeVisible();
		await expect(page.getByTestId('reminder-history')).toBeVisible();
		await page.waitForLoadState('networkidle');

		const results = await new AxeBuilder({ page }).include('[data-testid="invoice-detail"]').analyze();
		expect(results.violations).toEqual([]);
	});
});

test.describe('Factures — création brouillon', () => {
	test('crée une facture avec une ligne libre et la persiste', async ({ page }) => {
		await login(page);
		const contactName = uniq('Client');
		await createContactViaApi(page, contactName);

		await page.goto('/invoices/new');
		await expect(page.getByRole('heading', { name: 'Nouvelle facture' })).toBeVisible();

		// Sélection du contact via le combobox
		// Strict-mode fix (KF #57 cascade-cleared) : `getByRole('combobox')` matche
		// 2 éléments (contact picker + VAT rate select `data-testid=invoice-line-vat-rate`).
		// Discriminer par le libellé « Contact » du picker (relié à son champ depuis la 71-4, #1232).
		await page.locator('#invoice-contact').click();
		await page.locator('#invoice-contact').fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();

		// Ligne libre par défaut : remplir description, quantité, prix
		const firstRow = page.locator('tbody tr').first();
		await firstRow.locator('input[type="text"]').first().fill('Conseil stratégique');
		const numericInputs = firstRow.locator('input[inputmode="decimal"]');
		await numericInputs.nth(0).fill('4.5');
		await numericInputs.nth(1).fill('200.00');

		await page.getByRole('button', { name: 'Créer la facture' }).click();
		// Depuis Story 5.x (review P5), la création redirige vers la vue DÉTAIL.
		await expect(page).toHaveURL(/\/invoices\/\d+$/);
		await expect(page.getByRole('heading', { name: 'Facture' })).toBeVisible();
		// Persistance : la facture apparaît dans la liste (nom du contact).
		await page.goto('/invoices');
		await expect(page.locator('tbody').getByText(contactName)).toBeVisible({ timeout: 5000 });
	});

	// Story v0190-correction (#1162, AC4 et AC7) — un texte tapé dans le champ client et non
	// choisi ne fait pas partir la facture, ni par *Entrée*, ni par le bouton (D4 : le texte
	// reste, le message le dit) ; le client choisi dans la liste est celui que la facture
	// porte. Les lignes sont remplies AVANT la frappe :
	// le formulaire est valide à l'*Entrée*, si bien que l'ancien code l'envoyait (V2-1).
	test('un texte tapé dans le champ client, non choisi, ne fait pas partir la facture (#1162)', async ({
		page
	}) => {
		await login(page);
		const contactName = uniq('Client v0190c');
		await createContactViaApi(page, contactName);

		await page.goto('/invoices/new');
		await expect(page.getByRole('heading', { name: 'Nouvelle facture' })).toBeVisible();
		const champ = page.locator('#invoice-contact');
		await champ.click();
		await champ.fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();
		await expect(champ).toHaveValue(contactName);

		const firstRow = page.locator('tbody tr').first();
		await firstRow.locator('input[type="text"]').first().fill('Conseil v0190c');
		const numericInputs = firstRow.locator('input[inputmode="decimal"]');
		await numericInputs.nth(0).fill('1');
		await numericInputs.nth(1).fill('100.00');

		// Compteur des créations : plus sûr que l'URL seule.
		let creations = 0;
		page.on('request', (r) => {
			if (r.method() === 'POST' && new URL(r.url()).pathname === '/api/v1/invoices') creations++;
		});

		const texte = `zzz-${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
		await champ.click();
		const reponse = page.waitForResponse(
			(r) =>
				new URL(r.url()).pathname === '/api/v1/contacts' &&
				new URL(r.url()).searchParams.get('search') === texte
		);
		await champ.fill(texte);
		await reponse;
		// La réponse rendue : aucune option. (L'ancien code fermait la liste à ce stade,
		// constaté au rouge du développement : attendre « Aucun contact » ici aurait fait
		// rougir le test AVANT l'Entrée, sans prouver le défaut.)
		await expect(champ).toHaveValue(texte);
		await expect(page.getByRole('option', { name: /Client v0190c/ })).toHaveCount(0);
		await champ.press('Enter');
		// Entrée sur un brouillon non résolu rouvre la liste, qui le dit. (L'ancien code
		// envoyait la facture et affichait sa vue détail : ce test y rougit.)
		await expect(page.getByRole('listbox')).toContainText('Aucun contact');
		await expect(page).toHaveURL(/\/invoices\/new$/);
		expect(creations).toBe(0);

		// D4 (décision de Guy du 2026-11-17, AC7) : « Martin » tapé, non choisi, clic sur
		// *Créer la facture* → rien ne part, le message le dit, le texte reste affiché.
		await champ.fill('Martin');
		await page.getByRole('button', { name: 'Créer la facture' }).click();
		// Le message (« Choisissez le client dans la liste ») par son `data-testid` : la garde
		// KF-043 refuse un sélecteur figé sur un libellé traduit.
		await expect(page.getByTestId('invoice-form-error')).toBeVisible();
		await expect(champ).toHaveValue('Martin');
		await expect(page).toHaveURL(/\/invoices\/new$/);
		expect(creations).toBe(0);

		// Le client choisi dans la liste lève le refus.
		await champ.click();
		await champ.fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();
		await expect(champ).toHaveValue(contactName);

		await page.getByRole('button', { name: 'Créer la facture' }).click();
		await expect(page).toHaveURL(/\/invoices\/\d+$/);
		// Une seule création : celle du dernier clic, non celles de l'Entrée et du refus.
		expect(creations).toBe(1);
		await page.goto('/invoices');
		await expect(page.locator('tbody').getByText(contactName)).toBeVisible({ timeout: 5000 });
	});

	// Story 36-3b (#1171, AC6) — un prix unitaire « 1.250 » est refusé comme ambigu, sans
	// qu'aucune requête parte ; « 1'250 » part `1250` et le serveur l'enregistre 1250.
	test('refuse un prix unitaire ambigu « 1.250 » et envoie « 1\'250 » comme 1250 (#1171)', async ({
		page
	}) => {
		await login(page);
		const contactName = uniq('Client prix ambigu');
		await createContactViaApi(page, contactName);

		await page.goto('/invoices/new');
		await expect(page.getByRole('heading', { name: 'Nouvelle facture' })).toBeVisible();
		await page.locator('#invoice-contact').click();
		await page.locator('#invoice-contact').fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();

		const firstRow = page.locator('tbody tr').first();
		await firstRow.locator('input[type="text"]').first().fill('Prix ambigu E2E');
		const numericInputs = firstRow.locator('input[inputmode="decimal"]');
		await numericInputs.nth(0).fill('1');
		await numericInputs.nth(1).fill('1.250');

		// Armé avant le clic : compte toute création qui partirait.
		const posts: string[] = [];
		const compter = (r: import('@playwright/test').Request) => {
			if (r.method() === 'POST' && new URL(r.url()).pathname === '/api/v1/invoices') {
				posts.push(r.postData() ?? '');
			}
		};
		page.on('request', compter);
		await page.getByRole('button', { name: 'Créer la facture' }).click();
		// Laisser à une requête le temps de partir, puis constater qu'aucune n'est partie.
		await page.waitForTimeout(1000);
		expect(posts, `création partie : ${posts.join(' | ')}`).toEqual([]);
		page.off('request', compter);
		await expect(page.getByText(/Ligne 1 : prix unitaire ambigu/)).toBeVisible();
		await expect(page.getByTestId('invoice-line-unit-price-ambiguous')).toBeVisible();
		await expect(page).toHaveURL(/\/invoices\/new$/);

		await numericInputs.nth(1).fill("1'250");
		await expect(page.getByTestId('invoice-line-unit-price-ambiguous')).toHaveCount(0);
		const requete = page.waitForRequest(
			(r) => r.method() === 'POST' && new URL(r.url()).pathname === '/api/v1/invoices'
		);
		const reponse = page.waitForResponse(
			(r) => r.request().method() === 'POST' && new URL(r.url()).pathname === '/api/v1/invoices'
		);
		await page.getByRole('button', { name: 'Créer la facture' }).click();
		const corps = (await requete).postData() ?? '';
		expect(corps).toContain('"unitPrice":"1250"');
		expect((await reponse).status()).toBe(201);
		await expect(page).toHaveURL(/\/invoices\/\d+$/);

		const id = Number(new URL(page.url()).pathname.split('/').pop());
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.get(`/api/v1/invoices/${id}`);
			expect(res.ok(), `GET facture ${id} : ${res.status()}`).toBeTruthy();
			const facture = await res.json();
			expect(facture.lines[0].unitPrice).toBe('1250.0000');
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	// Story 21-1 (#245) — pré-remplissage échéance + libellé depuis le délai
	// de paiement structuré du contact, à la sélection dans le formulaire.
	test('pré-remplit échéance et conditions depuis le délai du contact (#245)', async ({
		page
	}) => {
		await login(page);
		const contactName = uniq('Client PTD');
		// Contact avec délai structuré 30 jours (helper étendu Story 21-1).
		await createContactWithAddressViaApi(page, contactName, undefined, undefined, 30);

		await page.goto('/invoices/new');
		await expect(page.getByRole('heading', { name: 'Nouvelle facture' })).toBeVisible();

		// Avant sélection : échéance et conditions vides.
		await expect(page.locator('#invoice-due-date')).toHaveValue('');
		await expect(page.locator('#invoice-payment-terms')).toHaveValue('');

		await page.locator('#invoice-contact').click();
		await page.locator('#invoice-contact').fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();

		// Échéance = date du jour + 30 (calcul UTC identique à addDaysIso). La date du jour
		// est celle du POSTE, comme la propose le formulaire depuis la 0.17.4 (#889) — la date
		// UTC rendait la veille entre minuit et 1 h (2 h en été) et ce test rougissait. Le
		// navigateur des specs est à Zurich (`timezoneId`) : le jour du poste est le jour suisse
		// (Story 35-5c, non plus le fuseau du processus Node).
		const expectedDue = ajouterJoursIso(todayInZurich(), 30);
		await expect(page.locator('#invoice-due-date')).toHaveValue(expectedDue);
		// Libellé serveur (langue contact héritée = FR sur le seed E2E).
		await expect(page.locator('#invoice-payment-terms')).toHaveValue('Payable à 30 jours net');

		// Le garde non-destructif du prefill (`!dueDate`/`!paymentTerms` dans
		// `onContactSelect`) n'est pas ré-exercé ici : la ré-ouverture du
		// ContactPicker après une sélection est une interaction E2E fragile
		// (le dropdown ne se rouvre pas de façon déterministe sur un contact
		// déjà sélectionné). Le garde est un simple conditionnel — couvert par
		// le fait qu'en édition de facture (`initialInvoice` peuplé) le prefill
		// ne tire jamais.
	});

	test('crée une facture avec projet analytique (Story 19-4)', async ({ page }) => {
		await login(page);
		const contactName = uniq('Client Projet');
		await createContactViaApi(page, contactName);

		// Projet actif via l'API (code unique par run).
		const code = `E2E194-${Date.now() % 1000000}`;
		const setupCtx = await authedApiContext(page);
		let projectId: number;
		try {
			const resp = await setupCtx.post('/api/v1/projects', {
				data: { parentId: null, code, name: 'Projet E2E 19-4', description: null, startDate: null, endDate: null }
			});
			expect(resp.ok()).toBeTruthy();
			projectId = (await resp.json()).id;
		} finally {
			await disposeContextSafe(setupCtx);
		}

		await page.goto('/invoices/new');
		await expect(page.getByRole('heading', { name: 'Nouvelle facture' })).toBeVisible();

		await page.locator('#invoice-contact').click();
		await page.locator('#invoice-contact').fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();

		const firstRow = page.locator('tbody tr').first();
		await firstRow.locator('input[type="text"]').first().fill('Prestation projet');
		const numericInputs = firstRow.locator('input[inputmode="decimal"]');
		await numericInputs.nth(0).fill('1');
		await numericInputs.nth(1).fill('500.00');

		// Sélecteur projet document-level (arbre 2 niveaux).
		await page.getByTestId('invoice-project').selectOption({
			label: `${code} — Projet E2E 19-4`
		});

		// Capturer la réponse du POST pour vérifier la persistance ground-truth.
		const [resp] = await Promise.all([
			page.waitForResponse(
				(r) => r.url().includes('/api/v1/invoices') && r.request().method() === 'POST'
			),
			page.getByRole('button', { name: 'Créer la facture' }).click()
		]);
		expect(resp.ok()).toBeTruthy();
		const created: { id: number; projectId: number | null } = await resp.json();
		expect(created.projectId).toBe(projectId);

		// La vue détail affiche le libellé du projet.
		await page.goto(`/invoices/${created.id}`);
		await expect(page.getByTestId('invoice-project')).toHaveText(`${code} — Projet E2E 19-4`);
	});

	test('crée une facture avec 1 ligne libre + 1 ligne catalogue et persiste après reload (AC #1, #2)', async ({
		page,
	}) => {
		await login(page);
		const contactName = uniq('ClientCombo');
		const productName = uniq('Prod');
		await createContactViaApi(page, contactName);
		await createProductViaApi(page, productName, '150.00', '8.10');

		await page.goto('/invoices/new');

		// Contact
		// Strict-mode fix (KF #57 cascade-cleared) : `getByRole('combobox')` matche
		// 2 éléments (contact picker + VAT rate select `data-testid=invoice-line-vat-rate`).
		// Discriminer par le libellé « Contact » du picker (relié à son champ depuis la 71-4, #1232).
		await page.locator('#invoice-contact').click();
		await page.locator('#invoice-contact').fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();

		// Ligne libre (celle par défaut)
		const firstRow = page.locator('tbody tr').first();
		await firstRow.locator('input[type="text"]').first().fill('Prestation libre');
		const firstRowNumerics = firstRow.locator('input[inputmode="decimal"]');
		await firstRowNumerics.nth(0).fill('2');
		await firstRowNumerics.nth(1).fill('100.00');

		// Ligne depuis catalogue
		await page.getByRole('button', { name: /Depuis catalogue/ }).click();
		await expect(page.getByRole('dialog')).toBeVisible();
		await page.getByPlaceholder(/Rechercher un produit/).fill(productName);
		await page
			.getByRole('dialog')
			.getByRole('button')
			.filter({ hasText: productName })
			.first()
			.click();

		// Le formulaire doit maintenant contenir 2 lignes, la 2e pré-remplie
		await expect(page.locator('tbody tr')).toHaveCount(2);
		const secondRow = page.locator('tbody tr').nth(1);
		await expect(secondRow.locator('input[type="text"]').first()).toHaveValue(productName);
		const secondRowNumerics = secondRow.locator('input[inputmode="decimal"]');
		// Prix catalogue stocké à 4 décimales (`150.0000`), ouvert lisible depuis la
		// Story v0171 (#878, `onProductSelect` → `readableAmount(p.unitPrice, 2)`).
		await expect(secondRowNumerics.nth(1)).toHaveValue('150.00');

		// Soumettre
		await page.getByRole('button', { name: 'Créer la facture' }).click();
		// Depuis Story 5.x (review P5), la création redirige vers la vue DÉTAIL.
		await expect(page).toHaveURL(/\/invoices\/\d+$/);

		// La persistance des lignes se vérifie sur la page d'ÉDITION (le
		// testid invoice-lines-table appartient au formulaire InvoiceForm).
		const detailUrl = page.url();
		await page.goto(`${detailUrl}/edit`);

		// Reload dur — l'état doit être identique. Scope à la table de lignes via testid
		// (un autre <tbody> peut exister sur la page : tableau récap, picker produits, etc.).
		await page.reload();
		const linesTable = page.locator('[data-testid="invoice-lines-table"]');
		await expect(linesTable).toBeVisible();
		// Les descriptions du formulaire vivent dans des <input> — asserter la
		// VALUE (toContainText ne voit pas les valeurs d'inputs).
		const rows = linesTable.locator('tbody tr');
		await expect(rows).toHaveCount(2);
		await expect(rows.nth(0).locator('input[type="text"]').first()).toHaveValue(
			'Prestation libre'
		);
		await expect(rows.nth(1).locator('input[type="text"]').first()).toHaveValue(productName);
	});
});

// ---------------------------------------------------------------------------
// Story 5.3 — Téléchargement PDF QR Bill
// ---------------------------------------------------------------------------

// Story 20-4 : helpers API extraits vers helpers/api-fixtures.ts (DRY —
// partagés avec invoice-send-email.spec.ts).
test.describe('Factures — téléchargement PDF (Story 5.3)', () => {
	test('télécharge le PDF d\'une facture validée (golden path)', async ({ page, context }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('PDF Client'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		await page.goto(`/invoices/${invoiceId}`);
		await expect(page.getByRole('heading', { name: 'Facture' })).toBeVisible();

		// Intercepte l'appel direct à l'endpoint PDF (plus robuste que window.open).
		// Use authedApiContext (KF #54) — page.request.* n'a pas le Bearer header.
		const pdfCtx = await authedApiContext(page);
		try {
			const pdfRes = await pdfCtx.get(`/api/v1/invoices/${invoiceId}/pdf`);
			expect(pdfRes.status()).toBe(200);
			expect(pdfRes.headers()['content-type']).toContain('application/pdf');
			const buf = await pdfRes.body();
			expect(buf.slice(0, 7).toString('utf8')).toMatch(/^%PDF-1\./);
		} finally {
			await disposeContextSafe(pdfCtx);
		}
	});

	test('bouton visible uniquement si status=validated', async ({ page }) => {
		await login(page);
		const contactName = uniq('PDF Draft');
		await createContactWithAddressViaApi(page, contactName);
		// Facture brouillon non validée
		await page.goto('/invoices/new');
		// Strict-mode fix (KF #57 cascade-cleared) : `getByRole('combobox')` matche
		// 2 éléments (contact picker + VAT rate select `data-testid=invoice-line-vat-rate`).
		// Discriminer par le libellé « Contact » du picker (relié à son champ depuis la 71-4, #1232).
		await page.locator('#invoice-contact').click();
		await page.locator('#invoice-contact').fill(contactName);
		await page.getByRole('option', { name: new RegExp(contactName) }).first().click();
		const firstRow = page.locator('tbody tr').first();
		await firstRow.locator('input[type="text"]').first().fill('Item');
		const inputs = firstRow.locator('input[inputmode="decimal"]');
		await inputs.nth(0).fill('1');
		await inputs.nth(1).fill('50');
		await page.getByRole('button', { name: 'Créer la facture' }).click();
		await expect(page).toHaveURL(/\/invoices\/\d+$/); // redirection détail (Story 5.x P5)

		// On est déjà sur le détail du brouillon → pas de bouton PDF.
		// NB : l'accessible name du bouton vient de son aria-label
		// (« Télécharger la facture N au format PDF »).
		await expect(page.getByRole('button', { name: /Télécharger.*PDF/i })).toHaveCount(0);
	});

	test('erreur 400 INVOICE_NOT_PDF_READY affichée comme toast', async ({ page }) => {
		// AC17 : le cas d'erreur INVOICE_NOT_PDF_READY doit s'afficher sous
		// forme de toast côté UI. Le backend E2E (`invoice_pdf_e2e.rs`) couvre
		// déjà la détection backend ; ici on vérifie que le frontend affiche
		// correctement l'erreur en interceptant la réponse du serveur.
		await login(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('PDF Err'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		// Intercepte l'appel PDF pour renvoyer un 400 INVOICE_NOT_PDF_READY.
		await page.route(`**/api/v1/invoices/${invoiceId}/pdf`, async (route) => {
			await route.fulfill({
				status: 400,
				contentType: 'application/json',
				body: JSON.stringify({
					error: {
						code: 'INVOICE_NOT_PDF_READY',
						message: "Aucun compte bancaire principal n'est configuré pour cette entreprise.",
					},
				}),
			});
		});

		await page.goto(`/invoices/${invoiceId}`);
		await page.getByRole('button', { name: /Télécharger.*PDF/i }).click();

		// Toast d'erreur affichant le message INVOICE_NOT_PDF_READY.
		await expect(
			// Story 35-2a (#955, D1) — le message du serveur, localisé et qui dit
			// quoi corriger, est affiché tel quel ; la clé FTL
			// invoice-pdf-error-invoice-not-pdf-ready ne sert plus qu'au message vide.
			page.getByText(/compte bancaire principal n'est configuré pour cette entreprise/i),
		).toBeVisible({ timeout: 5000 });
	});
});

// ---------------------------------------------------------------------------
// Story 24-2 (#371) — le résiduel traverse la frontière HTTP
//
// ⚠️ Ce que SEUL un E2E vérifie ici. Vitest teste le rendu sur un DTO déjà
// construit, les tests Rust testent le calcul — et ni l'un ni l'autre ne voit
// une clé qui se perd entre les deux. `amountSettled` et `amountDue` sont
// `Option<Decimal>` côté Rust : `None` doit arriver en `null`, une valeur en
// chaîne décimale, et le tout en camelCase. C'est exactement le mode d'échec qui
// a coûté un aller-retour sur la 24-1.
// ---------------------------------------------------------------------------

test('facture : le résiduel traverse la frontière HTTP (Story 24-2)', async ({ page }) => {
	await login(page);
	const contactId = await createContactWithAddressViaApi(page, `Résiduel ${Date.now()}`);
	const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get(`/api/v1/invoices/${invoiceId}`);
		expect(res.ok(), `GET invoice: ${res.status()}`).toBeTruthy();
		const invoice = await res.json();

		// Les deux clés existent — en camelCase, et NON absentes.
		expect(invoice).toHaveProperty('amountSettled');
		expect(invoice).toHaveProperty('amountDue');

		// Facture jamais encaissée : rien de réglé, tout reste dû.
		expect(Number(invoice.amountSettled)).toBe(0);
		expect(Number(invoice.amountDue)).toBe(Number(invoice.totalTtc));
		expect(Number(invoice.amountDue)).toBeGreaterThan(0);
	} finally {
		await disposeContextSafe(ctx);
	}

	// ⛔ Rien de réglé ⇒ le bloc « Déjà réglé / Reste dû » reste ABSENT. Sur une
	// facture intacte il n'apprendrait rien et répéterait le total ; le bruit
	// ferait passer inaperçu le cas où ces lignes disent quelque chose.
	await page.goto(`/invoices/${invoiceId}`);
	await expect(page.getByTestId('invoice-amount-due')).toHaveCount(0);
});

// Story 90-1 (#1874, AC 1) — la ligne d'une facture à TVA, dans la liste, lit le même
// total TVA comprise que sa fiche (« Total TTC »), et non le hors taxe.
test('liste des factures : la ligne lit le même Total TTC que la fiche (90-1)', async ({ page }) => {
	await login(page);
	const contactId = await createContactWithAddressViaApi(page, uniq('TTC Liste'));
	const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

	// 4.5 × 200.00 à 8.1 % : 900.00 HT, 972.90 TTC.
	await page.goto(`/invoices?contactId=${contactId}`);
	const cellule = page.getByTestId('invoice-row-total');
	await expect(cellule).toHaveCount(1);
	await expect(cellule).toHaveText('972.90');
	await expect(page.getByRole('columnheader', { name: 'Total TTC', exact: true })).toBeVisible();

	await page.goto(`/invoices/${invoiceId}`);
	// Story 85-4b (AC-6) : le pied commun nomme ce total « Total à payer ».
	const pied = page.getByTestId('invoices-footer-total-amount');
	await expect(pied).toHaveText('972.90');
});

// Story 98-4 (#1975) — Tab, Entrée et Espace ne se jouent pas dans jsdom : le tri au clavier se prouve ici.
test('liste des factures : on trie au clavier, et le focus reste sur l’en-tête (98-4)', async ({ page }) => {
	await login(page);
	const contactId = await createContactWithAddressViaApi(page, uniq('Tri clavier'));
	await createInvoiceWithLinesViaApi(page, contactId, 1, 'draft');
	await createInvoiceWithLinesViaApi(page, contactId, 2, 'draft');
	await page.goto(`/invoices?contactId=${contactId}`);
	await expect(page.getByTestId('invoice-row-date')).toHaveCount(2);

	const contact = page.getByTestId('invoices-sort-contact');
	const total = page.getByTestId('invoices-sort-total');
	const enTete = page.locator('th', { has: total });
	await expect(enTete).toHaveAttribute('aria-sort', 'none');
	await contact.focus();
	await page.keyboard.press('Tab');
	await expect(total).toBeFocused();

	const lue = (sens: string) =>
		page.waitForResponse((r) => r.url().includes('sortBy=TotalTtc') && r.url().includes(`sortDirection=${sens}`));
	const croissant = lue('Asc');
	await page.keyboard.press('Enter');
	expect((await croissant).ok()).toBeTruthy();
	await expect(page).toHaveURL(/sortBy=TotalTtc/);
	await expect(enTete).toHaveAttribute('aria-sort', 'ascending');
	await expect(total).toBeFocused();

	const decroissant = lue('Desc');
	await page.keyboard.press('Space');
	expect((await decroissant).ok()).toBeTruthy();
	await expect(enTete).toHaveAttribute('aria-sort', 'descending');
	await expect(total).toBeFocused();
});

// Story 98-4, revue P2 (AC10) — un nom très long passe à la ligne ; s'il ne se coupe pas, le tableau défile.
test('liste des factures : un nom de 120 caractères ne cache ni le montant ni les actions (98-4)', async ({
	page,
}) => {
	await login(page);
	const nom = nomDe120(true);
	const court = uniq('Ancien');
	const contact = await createContactViaApi(page, court);
	await afficherAncienNomLong(page, '/api/v1/invoices', court, nom);
	await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
	await page.goto(`/invoices?contactId=${contact}`);
	const total = page.getByTestId('invoice-row-total');
	await expect(total).toHaveCount(1);
	// Le dernier bouton de la ligne d'un brouillon : *Supprimer*, pour l'administrateur.
	await verifierNomLong(page, nom, total, page.locator('tbody tr button').last());

	const courtColle = uniq('Colle');
	const colle = await createContactViaApi(page, courtColle);
	await afficherAncienNomLong(page, '/api/v1/invoices', courtColle, nomDe120(false));
	await createInvoiceWithLinesViaApi(page, colle, 1, 'draft');
	await page.goto(`/invoices?contactId=${colle}`);
	await expect(total).toHaveCount(1);
	await verifierDefilementDuTableau(page);
});

// Story 98-4, revue P1 (L1) — toute la cellule d'un en-tête triable trie, comme avant, et elle seule.
test('liste des factures : toute la cellule de l’en-tête trie, la voisine non (98-4)', async ({ page }) => {
	await login(page);
	const contactId = await createContactWithAddressViaApi(page, uniq('Cellule'));
	await createInvoiceWithLinesViaApi(page, contactId, 1, 'draft');
	await page.goto(`/invoices?contactId=${contactId}`);
	await expect(page.getByTestId('invoice-row-date')).toHaveCount(1);
	await verifierLargeurDeListe(page);
	// Un brouillon, vu par l'administrateur : la ligne porte ses trois actions, Supprimer compris.
	await verifierHauteurParMode(page);

	const enTete = page.locator('th', { has: page.getByTestId('invoices-sort-contact') });
	const voisine = enTete.locator('xpath=following-sibling::th[1]');
	const boite = (await enTete.boundingBox())!;
	// La colonne voisine (N°, qui ne se trie pas), à son bord gauche : rien ne bouge.
	await voisine.click({ position: { x: 3, y: 10 } });
	await expect(enTete).toHaveAttribute('aria-sort', 'none');
	// Le bord droit de la cellule Contact, loin du libellé.
	await enTete.click({ position: { x: boite.width - 3, y: 4 } });
	await expect(enTete).toHaveAttribute('aria-sort', 'ascending');
	await expect(page).toHaveURL(/sortBy=ContactName/);
});

test('liste des factures : la bulle de l’icône Voir s’affiche au focus du clavier (98-4)', async ({ page }) => {
	await login(page);
	const contactId = await createContactWithAddressViaApi(page, uniq('Bulle'));
	await createInvoiceWithLinesViaApi(page, contactId, 1, 'draft');
	await page.goto(`/invoices?contactId=${contactId}`);
	const voir = page.getByTestId('invoice-open');
	await expect(voir).toHaveCount(1);
	const bulle = page.locator('[data-slot="tooltip-content"]');
	await expect(bulle).toHaveCount(0);
	// Du dernier en-tête triable, Tab mène à la première action de la première ligne.
	await page.getByTestId('invoices-sort-total').focus();
	await page.keyboard.press('Tab');
	await expect(voir).toBeFocused();
	await expect(bulle).toBeVisible();
	await expect(bulle).toHaveText((await voir.getAttribute('aria-label')) as string);
});
