import { expect, test, type Page, type Response } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { aucunToast } from './helpers/toasts';

/**
 * Story 33-4 (#606) — un filtre de date tapé au clavier, caractère par caractère.
 *
 * ⛔ **`pressSequentially`, jamais `fill()`** : `fill()` pose la date entière, et c'est
 * ce qui a laissé passer le défaut. Au clavier, l'année passe par `0002`, `0020`, `0202`
 * (la première assertion le prouve), années que le serveur refuse : l'écran n'interroge
 * pas tant que la date n'est pas complète, et garde la dernière requête.
 *
 * Les listes sont peuplées : une liste vidée se verrait. Les filtres `to` visent l'an
 * 9999 et les `from` l'an 2020, pour que la date finale laisse la ligne à l'écran.
 */

test.beforeAll(async () => {
	await seedTestState('with-data');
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

/** Une facture validée et une écriture : de quoi peupler les quatre listes. */
async function peupler(page: Page) {
	const api = await authedApiContext(page);
	try {
		const contacts = await (await api.get('/api/v1/contacts')).json();
		const facture = await api.post('/api/v1/invoices', {
			data: {
				contactId: contacts.items[0].id,
				date: todayInZurich(),
				lines: [{ description: 'Frappe', quantity: '1', unitPrice: '100.00', vatRate: '8.10' }],
			},
		});
		expect(facture.status(), await facture.text()).toBe(201);
		const { id } = await facture.json();
		const validee = await api.post(`/api/v1/invoices/${id}/validate`);
		expect(validee.status(), await validee.text()).toBe(200);
	} finally {
		await disposeContextSafe(api);
	}
}

interface Filtre {
	nom: string;
	url: string;
	champ: string;
	api: string;
	param: string;
	ligne: string;
	/** Le jour et le mois, puis l'année chiffre à chiffre. */
	jourMois: string;
	annee: string;
	attendueIncomplete: string;
	attendueFinale: string;
}

const de = { jourMois: '0101', annee: '2020', attendueIncomplete: '0202-01-01', attendueFinale: '2020-01-01' };
const a = { jourMois: '3112', annee: '9999', attendueIncomplete: '0999-12-31', attendueFinale: '9999-12-31' };

const FILTRES: Filtre[] = [
	// Les filtres des Factures sont des `DateInput` à la forme suisse (98-6) : ils ont leur propre test, plus bas.
	{ nom: 'échéancier', url: '/invoices/due-dates', champ: '#dd-due-before', api: '/api/v1/invoices/due-dates?', param: 'dueBefore', ligne: '[data-testid="due-dates-date"]', ...a },
	{ nom: 'écritures, début', url: '/journal-entries', champ: '#filter-date-from', api: '/api/v1/journal-entries?', param: 'dateFrom', ligne: 'tbody tr', ...de },
	{ nom: 'écritures, fin', url: '/journal-entries', champ: '#filter-date-to', api: '/api/v1/journal-entries?', param: 'dateTo', ligne: 'tbody tr', ...a },
	{ nom: 'journal d’audit, du', url: '/audit-log', champ: '[data-testid="audit-log-filter-date-from"]', api: '/api/v1/audit-log?', param: 'dateFrom', ligne: '[data-testid="audit-log-row"]', ...de },
	{ nom: 'journal d’audit, au', url: '/audit-log', champ: '[data-testid="audit-log-filter-date-to"]', api: '/api/v1/audit-log?', param: 'dateTo', ligne: '[data-testid="audit-log-row"]', ...a },
];

for (const f of FILTRES) {
	test(`${f.nom} : la frappe n’interroge pas, ne notifie rien, ne vide pas la liste`, async ({ page }) => {
		await login(page);
		await peupler(page);
		await page.goto(f.url);
		await expect(page.locator(f.ligne).first()).toBeVisible();

		const envoyees: string[] = [];
		const refus: string[] = [];
		const surReponse = (r: Response) => {
			if (!r.url().includes(f.api)) return;
			envoyees.push(new URL(r.url()).searchParams.get(f.param) ?? '');
			if (r.status() >= 400) refus.push(`${r.status()} ${r.url()}`);
		};
		page.on('response', surReponse);

		const champ = page.locator(f.champ);
		await champ.focus();
		await champ.pressSequentially(f.jourMois + f.annee.slice(0, 3), { delay: 40 });
		// La preuve que la frappe passe bien par ces années.
		await expect(champ).toHaveValue(f.attendueIncomplete);
		await page.waitForTimeout(400);
		expect(envoyees, 'aucune requête tant que la date est incomplète').toEqual([]);
		await expect(page.locator(f.ligne).first()).toBeVisible();
		await aucunToast(page);

		// `pressSequentially` refocaliserait le champ et recommencerait le segment de l'année :
		// le dernier chiffre part du clavier, à la suite des autres.
		await page.keyboard.type(f.annee.slice(3));
		await expect(champ).toHaveValue(f.attendueFinale);
		await expect.poll(() => envoyees).toContain(f.attendueFinale);
		await expect(page.locator(f.ligne).first()).toBeVisible();
		expect(refus, 'aucun refus du serveur').toEqual([]);
		expect(envoyees.every((v) => v === f.attendueFinale)).toBe(true);
		// L'événement attendu est l'arrivée des en-têtes de la réponse (`page.on('response')`) : un toast né
		// du traitement de son corps, plus tard, n'est pas vu ici (angle mort assumé, un refus l'est par `refus`).
		await aucunToast(page);

		// La sortie du champ restaure une date laissée incomplète.
		await page.locator('h1').first().click();
		await champ.focus();
		await champ.pressSequentially(f.jourMois + f.annee.slice(0, 2), { delay: 40 });
		await expect(champ).not.toHaveValue(f.attendueFinale);
		await page.locator('h1').first().click();
		await expect(champ).toHaveValue(f.attendueFinale);
		expect(refus).toEqual([]);
		page.off('response', surReponse);
	});
}

/**
 * Story 98-6 (#1978) — les filtres des Factures sont des `DateInput` : on tape `06.11.2026` caractère par
 * caractère, **aucune requête ne part avant la sortie du champ** (l'invariant de #606), puis `Tab` lit la
 * date et la requête porte `dateFrom=2026-11-06`. Les lignes des autres écrans, ci-dessus, ne changent pas.
 */
const FILTRES_FACTURES = [
	{ nom: 'factures, depuis', champ: '#invoice-date-from', param: 'dateFrom', tape: '06.11.2026', iso: '2026-11-06' },
	{ nom: 'factures, jusqu’à', champ: '#invoice-date-to', param: 'dateTo', tape: '31.12.9999', iso: '9999-12-31' },
];

for (const f of FILTRES_FACTURES) {
	test(`${f.nom} : la frappe n’interroge pas avant la sortie du champ ; la date lue part à la suisse`, async ({ page }) => {
		await login(page);
		await peupler(page);
		await page.goto('/invoices');
		const ligne = page.locator('[data-testid="invoice-row-date"]');
		await expect(ligne.first()).toBeVisible();

		const envoyees: string[] = [];
		const refus: string[] = [];
		const surReponse = (r: Response) => {
			if (!r.url().includes('/api/v1/invoices?')) return;
			envoyees.push(new URL(r.url()).searchParams.get(f.param) ?? '');
			if (r.status() >= 400) refus.push(`${r.status()} ${r.url()}`);
		};
		page.on('response', surReponse);

		const champ = page.locator(f.champ);
		await champ.focus();
		await champ.pressSequentially(f.tape, { delay: 40 });
		await expect(champ).toHaveValue(f.tape);
		await page.waitForTimeout(400);
		expect(envoyees, 'aucune requête avant la sortie du champ').toEqual([]);
		await expect(ligne.first()).toBeVisible();
		await aucunToast(page);

		await page.keyboard.press('Tab');
		await expect.poll(() => envoyees).toContain(f.iso);
		await expect(champ).toHaveValue(f.tape);
		await expect(ligne.first()).toBeVisible();
		expect(refus, 'aucun refus du serveur').toEqual([]);
		// L'événement attendu est l'arrivée des en-têtes de la réponse (`page.on('response')`) : un toast né
		// du traitement de son corps, plus tard, n'est pas vu ici (angle mort assumé, un refus l'est par `refus`).
		await aucunToast(page);
		page.off('response', surReponse);
	});
}

test('factures : la saisie sans zéros est réécrite en entier à la sortie du champ', async ({ page }) => {
	await login(page);
	await page.goto('/invoices');
	const champ = page.locator('#invoice-date-from');
	await champ.fill('4.1.2020');
	await champ.blur();
	await expect(champ).toHaveValue('04.01.2020');
	await expect(page).toHaveURL(/dateFrom=2020-01-04/);
});

test('factures : un champ illisible ne part pas au serveur, ni avec une plage inversée (variante A)', async ({ page }) => {
	await login(page);
	await peupler(page);
	await page.goto('/invoices');
	await expect(page.locator('[data-testid="invoice-row-date"]').first()).toBeVisible();
	const depuis = page.locator('#invoice-date-from');
	const jusqua = page.locator('#invoice-date-to');

	await depuis.fill('01.06.2020');
	await depuis.blur();
	await expect(page).toHaveURL(/dateFrom=2020-06-01/);

	const requetes: string[] = [];
	const surRequete = (r: { url(): string }) => {
		if (r.url().includes('/api/v1/invoices?')) requetes.push(r.url());
	};
	page.on('request', surRequete);

	await depuis.fill('abc');
	await depuis.blur();
	await expect(page.locator('#invoice-date-from-error')).toBeVisible();
	await expect(depuis).toHaveAttribute('aria-describedby', 'invoice-date-from-error');
	await expect(depuis).toHaveAttribute('aria-invalid', 'true');
	await jusqua.fill('01.03.2020');
	await jusqua.blur();
	await page.waitForTimeout(500);
	expect(requetes, 'aucune requête pendant qu’un champ est illisible').toEqual([]);
	await aucunToast(page);
	await expect(page.locator('[data-testid="invoice-row-date"]').first()).toBeVisible();
	await expect(page).toHaveURL(/dateFrom=2020-06-01/);
	await expect(page).not.toHaveURL(/dateTo=/);

	// Corrigé : une seule requête part, aux filtres courants.
	await depuis.fill('01.01.2019');
	await depuis.blur();
	await expect.poll(() => requetes.length).toBe(1);
	expect(requetes[0]).toContain('dateFrom=2019-01-01');
	expect(requetes[0]).toContain('dateTo=2020-03-01');
	page.off('request', surRequete);
});

test('factures : Depuis et Jusqu’à filtrent, l’adresse porte les dates ISO et le rechargement les remontre à la suisse', async ({ page }) => {
	await login(page);
	await peupler(page);
	await page.goto('/invoices');
	await expect(page.locator('[data-testid="invoice-row-date"]').first()).toBeVisible();
	await page.locator('#invoice-date-from').fill('01.01.2020');
	await page.locator('#invoice-date-from').blur();
	await page.locator('#invoice-date-to').fill('31.12.9999');
	await page.locator('#invoice-date-to').blur();
	await expect(page).toHaveURL(/dateFrom=2020-01-01&dateTo=9999-12-31/);
	await page.reload();
	await expect(page.locator('#invoice-date-from')).toHaveValue('01.01.2020');
	await expect(page.locator('#invoice-date-to')).toHaveValue('31.12.9999');
	// Jusqu'à antérieur à Depuis : l'erreur existante.
	await page.locator('#invoice-date-to').fill('01.01.2019');
	await page.locator('#invoice-date-to').blur();
	await expect(page.getByTestId('invoice-date-range-error')).toBeVisible();
});

test.describe('langue du navigateur en-US', () => {
	test.use({ locale: 'en-US' });

	test('les filtres des Factures montrent 04.12.2026, non « mm/dd/yyyy » (#1978)', async ({ page }) => {
		await login(page);
		await page.goto('/invoices?dateFrom=2026-12-04&dateTo=2026-12-31');
		await expect(page.locator('#invoice-date-from')).toHaveValue('04.12.2026');
		await expect(page.locator('#invoice-date-to')).toHaveValue('31.12.2026');
	});
});
