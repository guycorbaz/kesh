/**
 * Fixtures API partagées entre specs Playwright (Story 20-4 — extraites
 * d'`invoices.spec.ts`, DRY : consommées aussi par `invoice-send-email.spec.ts`).
 *
 * Toutes passent par `authedApiContext` (cookies HttpOnly clonés du browser
 * context — exige un `login(page)` préalable) et ciblent le backend
 * `KESH_BACKEND_URL`.
 */
import { expect } from '@playwright/test';
import type { APIRequestContext, Page } from '@playwright/test';
import { authedApiContext, clearAuthStorage, disposeContextSafe } from './test-state';
import { ajouterJoursIso } from './dates';

/**
 * Story 34-5 (#951) — la version que la facture porte au moment de l'appel, lue par
 * `GET` comme le ferait un client : `POST /invoices/{id}/settlements` l'exige, et un
 * corps sans elle est refusé en 422.
 */
export async function invoiceVersionViaApi(
	ctx: APIRequestContext,
	invoiceId: number,
): Promise<number> {
	const res = await ctx.get(`/api/v1/invoices/${invoiceId}`);
	expect(res.ok(), `lecture de la facture ${invoiceId}: ${res.status()}`).toBeTruthy();
	return ((await res.json()) as { version: number }).version;
}

/** Mot de passe des utilisateurs créés par `createUser`. */
export const USER_PASSWORD = 'MotDePasse12345';

/**
 * Crée un utilisateur du rôle donné (`Admin`, `Comptable`, `Consultation`), en se
 * connectant comme l'Admin du seed ; se déconnecte ensuite et rend son nom. Son mot de
 * passe est `USER_PASSWORD`. Extraite d'`audit-log.spec.ts` (Story v016-2b, #816) :
 * `bank-manual-statement.spec.ts` l'emploie aussi.
 */
export async function createUser(page: Page, role: string): Promise<string> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	const ctx = await authedApiContext(page);
	const username = `${role.toLowerCase()}-${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
	try {
		const res = await ctx.post('/api/v1/users', {
			data: { username, password: USER_PASSWORD, role },
		});
		expect(res.ok(), `création de l'utilisateur ${role} : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
	return username;
}

/**
 * Échéance suffisamment passée pour être éligible au niveau 1 (seuil `today - 15j` :
 * grâce 5 + délai niveau 1 = 10). Story 21-6c — promue depuis `reminders.spec.ts`
 * (M1) pour être réutilisée par `homepage-reminders.spec.ts` sans duplication.
 */
export function overdueDate(days = 25): string {
	return ajouterJoursIso(todayInZurich(), -days);
}

/**
 * Contact `Personne` PDF-ready (adresse structurée #213, firstName/lastName
 * obligatoires). `email`/`salutation` optionnels (Story 20-4 : le round-trip
 * d'envoi exige un contact AVEC e-mail et civilité genrée — le backend
 * refuse l'envoi sans e-mail, 400 CONTACT_EMAIL_MISSING). `city` remplace la
 * localité (Story 35-2a : une localité que la QR-facture refuse ; la saisie d'un
 * contact ne contrôle que les longueurs).
 */
export async function createContactWithAddressViaApi(
	page: Page,
	name: string,
	email?: string,
	salutation?: 'Monsieur' | 'Madame' | 'Neutre',
	paymentTermsDays?: number,
	city?: string,
): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Personne',
				name,
				firstName: 'Pia',
				lastName: name,
				isClient: true,
				isSupplier: false,
				addressStructured: {
					street: 'Marktgasse',
					building: '28',
					postalCode: '9400',
					city: city ?? 'Rorschach',
					country: 'CH',
				},
				defaultPaymentTerms: '30 jours net',
				// #245 : délai structuré optionnel (prime sur le texte libre).
				...(paymentTermsDays !== undefined
					? { defaultPaymentTermsDays: paymentTermsDays }
					: {}),
				...(email !== undefined ? { email } : {}),
				...(salutation !== undefined ? { salutation } : {}),
			},
		});
		expect(res.ok(), `createContactWithAddress failed: ${res.status()}`).toBeTruthy();
		return (await res.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Le QR-bill exige un compte bancaire principal (le seed `with-company`
 * n'en configure pas depuis v014-1). 409 toléré (déjà créé). */
export async function ensurePrimaryBankAccountViaApi(page: Page): Promise<void> {
	const ctx = await authedApiContext(page);
	try {
		const resp = await ctx.post('/api/v1/bank-accounts', {
			data: {
				bankName: 'Banque E2E PDF',
				iban: 'CH9300762011623852957',
				isPrimary: true,
			},
		});
		expect([200, 201, 409]).toContain(resp.status());
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Crée une facture 1 ligne et la valide. Retourne son id. */
/**
 * Crée et valide une facture.
 *
 * `dueDate` optionnel (défaut = aujourd'hui) : passer une échéance passée permet
 * de produire une facture ÉLIGIBLE À UN RAPPEL. Seuil niveau 1 (config seedée
 * par défaut) = `today - 15j` (grâce 5 + délai niveau 1 = 10). Story 21-6b.
 *
 * La date de facture est alignée sur `dueDate` quand celui-ci est fourni : la
 * validation #245 (`due_date >= date`) rejette une échéance antérieure à la
 * date de facture — une facture échue est donc émise ET échue dans le passé.
 */
export async function createAndValidateInvoiceViaApi(
	page: Page,
	contactId: number,
	dueDate?: string,
): Promise<number> {
	const today = todayInZurich();
	const invoiceDate = dueDate ?? today;
	const ctx = await authedApiContext(page);
	try {
		const createRes = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: invoiceDate,
				dueDate: dueDate ?? today,
				paymentTerms: '30 jours net',
				lines: [
					{
						description: 'Conseil stratégique',
						quantity: '4.5',
						unitPrice: '200.00',
						vatRate: '8.10',
					},
				],
			},
		});
		expect(createRes.ok(), `create invoice failed: ${createRes.status()}`).toBeTruthy();
		const invoice = await createRes.json();
		const validateRes = await ctx.post(`/api/v1/invoices/${invoice.id}/validate`);
		expect(validateRes.ok(), `validate failed: ${validateRes.status()}`).toBeTruthy();
		return invoice.id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 56-2 (AC-7) — une facture **validée** de `n` lignes **sans TVA**, aux montants ronds (la
 * validation refuse une facture que son PDF ne contient pas : six lignes sans TVA y tiennent). Les
 * lignes suivent le compte de produit par défaut de la société. `status: 'draft'` la laisse en brouillon.
 * Rend son id.
 */
export async function createInvoiceWithLinesViaApi(
	page: Page,
	contactId: number,
	n: number,
	status: 'validated' | 'draft' = 'validated',
): Promise<number> {
	const today = todayInZurich();
	const ctx = await authedApiContext(page);
	try {
		const createRes = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: today,
				dueDate: today,
				paymentTerms: '30 jours net',
				lines: Array.from({ length: n }, (_, i) => ({
					description: `Prestation ${i + 1}`,
					quantity: '1',
					unitPrice: `${(i + 1) * 100}.00`,
					vatRate: '0.00',
				})),
			},
		});
		expect(createRes.ok(), `create invoice failed: ${createRes.status()}`).toBeTruthy();
		const invoice = (await createRes.json()) as { id: number };
		if (status === 'validated') {
			const validateRes = await ctx.post(`/api/v1/invoices/${invoice.id}/validate`);
			expect(validateRes.ok(), `validate failed: ${validateRes.status()}`).toBeTruthy();
		}
		return invoice.id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 56-2 (AC-7) — émet l'avoir total d'une facture validée (`POST /credit-notes`), daté du jour.
 * Rend son id.
 */
export async function createCreditNoteViaApi(page: Page, invoiceId: number): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/credit-notes', { data: { invoiceId, date: todayInZurich() } });
		expect(res.ok(), `create credit note failed: ${res.status()}`).toBeTruthy();
		return ((await res.json()) as { id: number }).id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 56-2 (AC-7) — une écriture équilibrée de `n` lignes (`n` pair), datée de `entryDate` (par défaut
 * le jour à Zurich) : des paires débit sur un compte de classe 10, crédit sur un compte de classe 3.
 * Rend son id et les identifiants de ses lignes, dans l'ordre, lus par l'API.
 */
export async function createJournalEntryWithLinesViaApi(
	page: Page,
	description: string,
	n: number,
	entryDate: string = todayInZurich(),
): Promise<{ id: number; lineIds: number[] }> {
	const ctx = await authedApiContext(page);
	try {
		const accRes = await ctx.get('/api/v1/accounts?includeArchived=false');
		expect(accRes.ok(), `list accounts: ${accRes.status()}`).toBeTruthy();
		const accounts: Array<{ id: number; number: string }> = await accRes.json();
		const debit = accounts.find((a) => /^10[0-9]{2}$/.test(a.number)) ?? accounts[0];
		const credit = accounts.find((a) => /^3[0-9]{3}$/.test(a.number)) ?? accounts[1];
		const lines = Array.from({ length: n }, (_, i) =>
			i % 2 === 0
				? { accountId: debit.id, debit: '10.00', credit: '0.00' }
				: { accountId: credit.id, debit: '0.00', credit: '10.00' },
		);
		const res = await ctx.post('/api/v1/journal-entries', {
			data: { entryDate, journal: 'OD', description, lines },
		});
		expect(res.ok(), `create entry: ${res.status()}`).toBeTruthy();
		const id = ((await res.json()) as { id: number }).id;
		const detail = (await (await ctx.get(`/api/v1/journal-entries/${id}`)).json()) as {
			lines: Array<{ id: number; lineOrder: number }>;
		};
		const lineIds = [...detail.lines].sort((a, b) => a.lineOrder - b.lineOrder).map((l) => l.id);
		return { id, lineIds };
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 25-6-a (#388) — poste une écriture équilibrée à deux lignes (compte de
 * classe 10 au débit, de classe 3 au crédit), datée du jour : la plus récente,
 * donc en tête de la tuile « Dernières écritures ». Renvoie son id.
 */
export async function createJournalEntryViaApi(
	page: Page,
	description: string,
	amount = '321.40',
): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const accRes = await ctx.get('/api/v1/accounts?includeArchived=false');
		expect(accRes.ok(), `list accounts: ${accRes.status()}`).toBeTruthy();
		const accounts: Array<{ id: number; number: string }> = await accRes.json();
		const debit = accounts.find((a) => /^10[0-9]{2}$/.test(a.number)) ?? accounts[0];
		const credit = accounts.find((a) => /^3[0-9]{3}$/.test(a.number)) ?? accounts[1];
		const res = await ctx.post('/api/v1/journal-entries', {
			data: {
				// Date LOCALE (Zurich), pas UTC : entre minuit et 2 h, la date UTC est
				// la veille — et le 1er janvier, un autre exercice.
				entryDate: todayInZurich(),
				journal: 'OD',
				description,
				lines: [
					{ accountId: debit.id, debit: amount, credit: '0.00' },
					{ accountId: credit.id, debit: '0.00', credit: amount },
				],
			},
		});
		expect(res.ok(), `create entry: ${res.status()}`).toBeTruthy();
		return ((await res.json()) as { id: number }).id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 30-1b (#686) — le compte bancaire du relevé `iban`, créé au besoin et câblé sur le
 * compte `1000` du grand livre. Rend son id. Partagé par `reconciliation-link.spec.ts` et
 * `reconciliation-supplier.spec.ts` (revue de code P1 de la 30-1b, A1 : la copie locale de
 * la première a été retirée).
 */
export async function wiredBankAccountViaApi(page: Page, iban: string): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		type Ba = { id: number; iban: string; version: number; journalAccountId: number | null };
		const find = async (): Promise<Ba | undefined> => {
			const list = await ctx.get('/api/v1/bank-accounts');
			expect(list.ok()).toBeTruthy();
			return ((await list.json()) as Ba[]).find((b) => b.iban === iban);
		};
		let ba = await find();
		if (!ba) {
			const res = await ctx.post('/api/v1/bank-accounts', {
				data: { bankName: 'UBS Test', iban, qrIban: null, isPrimary: true },
			});
			expect(res.ok(), `bank-account create: ${res.status()}`).toBeTruthy();
			ba = await find();
		}
		if (ba!.journalAccountId === null) {
			const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as Array<{
				id: number;
				number: string;
			}>;
			const ledger = accounts.find((a) => a.number === '1000');
			expect(ledger, 'compte 1000 du préréglage').toBeTruthy();
			const wired = await ctx.patch(`/api/v1/bank-accounts/${ba!.id}`, {
				data: { journalAccountId: ledger!.id, version: ba!.version },
			});
			expect(wired.ok(), `bank-account wiring: ${wired.status()}`).toBeTruthy();
		}
		return ba!.id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 30-1b (#686) — un fournisseur et une facture fournisseur **validée** d'une ligne
 * (sans TVA) de `amount`, créés par l'API (patron de `payment-batches.spec.ts`). Le compte
 * créanciers est désigné aux réglages s'il ne l'est pas (le seed `with-company` ne le désigne
 * pas). `paymentReference` et `number` sont facultatifs (la facture « sans QR » n'en porte
 * aucun). Rend `{ supplierId, supplierInvoiceId }`.
 */
export async function createSupplierInvoiceViaApi(
	page: Page,
	opts: {
		supplierName: string;
		number: string | null;
		paymentReference: string | null;
		invoiceDate: string;
		dueDate: string | null;
		amount: string;
		/** Facultatif : sans coordonnées, la facture n'entre pas dans un lot de paiement. */
		creditorIban?: string;
	},
): Promise<{ supplierId: number; supplierInvoiceId: number }> {
	const ctx = await authedApiContext(page);
	try {
		const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as Array<{
			id: number;
			number: string;
			accountType: string;
			active: boolean;
			postable: boolean;
		}>;
		const payable = accounts.find((a) => a.number === '2000');
		const expense = accounts.find((a) => a.accountType === 'Expense' && a.active && a.postable);
		expect(payable && expense, 'comptes 2000 et de charge').toBeTruthy();
		const settings = await (await ctx.get('/api/v1/company/invoice-settings')).json();
		if (settings.defaultPayableAccountId == null) {
			const put = await ctx.put('/api/v1/company/invoice-settings', {
				data: { ...settings, defaultPayableAccountId: payable!.id },
			});
			expect(put.ok(), `compte créanciers : ${put.status()}`).toBeTruthy();
		}
		const supRes = await ctx.post('/api/v1/contacts', {
			data: {
				contactType: 'Entreprise',
				name: opts.supplierName,
				isClient: false,
				isSupplier: true,
			},
		});
		expect(supRes.ok(), `fournisseur : ${supRes.status()}`).toBeTruthy();
		const supplierId = (await supRes.json()).id as number;
		const invRes = await ctx.post('/api/v1/supplier-invoices', {
			data: {
				contactId: supplierId,
				supplierInvoiceNumber: opts.number,
				invoiceDate: opts.invoiceDate,
				dueDate: opts.dueDate,
				paymentReference: opts.paymentReference,
				creditorIban: opts.creditorIban,
				lines: [
					{
						description: 'Fourniture',
						quantity: '1',
						unitPrice: opts.amount,
						vatRate: '0',
						expenseAccountId: expense!.id,
					},
				],
			},
		});
		expect(invRes.ok(), `facture fournisseur : ${invRes.status()} ${await invRes.text()}`).toBeTruthy();
		const draft = (await invRes.json()) as { id: number; version: number };
		// Story v017-4a (#849) : la création rend un BROUILLON ; la facture se
		// valide ensuite, comme la créait la 0.17.0-rc1 (validée, à payer).
		const valRes = await ctx.post(`/api/v1/supplier-invoices/${draft.id}/validate`, {
			data: { version: draft.version },
		});
		expect(valRes.ok(), `validation : ${valRes.status()} ${await valRes.text()}`).toBeTruthy();
		return { supplierId, supplierInvoiceId: draft.id };
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story v017-4a (#849, AC-30) — un relevé **saisi à la main** par l'API
 * (`POST /api/v1/bank-imports/manual`) : une seule ligne de **débit** de `amount`, datée
 * `bookingDate`, sur le compte bancaire `bankAccountId` ; solde de départ `0.00`, solde
 * d'arrivée `-amount` — **équilibré au centime**. La période couvre le mois de la date.
 * Rend l'identifiant de l'import.
 */
export async function createManualDebitStatementViaApi(
	page: Page,
	opts: {
		bankAccountId: number;
		bookingDate: string;
		amount: string;
		counterpartyName: string | null;
		details: string;
	},
): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const [y, m] = opts.bookingDate.split('-');
		const lastDay = new Date(Date.UTC(Number(y), Number(m), 0)).getUTCDate();
		const cents = Math.round(Number(opts.amount) * 100);
		const closing = (-cents / 100).toFixed(2);
		const res = await ctx.post('/api/v1/bank-imports/manual', {
			data: {
				bankAccountId: opts.bankAccountId,
				periodFrom: `${y}-${m}-01`,
				periodTo: `${y}-${m}-${String(lastDay).padStart(2, '0')}`,
				openingBalance: '0.00',
				closingBalance: closing,
				lines: [
					{
						bookingDate: opts.bookingDate,
						details: opts.details,
						counterpartyName: opts.counterpartyName,
						amount: opts.amount,
						direction: 'debit',
					},
				],
				confirmDuplicateFile: true,
				confirmDuplicateLines: true,
				confirmOpeningBalanceGap: true,
			},
		});
		expect(res.status(), `relevé saisi : ${await res.text()}`).toBe(201);
		return (await res.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 43-3 (#823), extrait à la Story 43-6 (DRY : `reconciliation-group.spec.ts` et
 * `project-reassignment.spec.ts`) — un relevé **saisi à la main** d'une seule ligne de
 * **crédit** de `amount` (patron de `createManualDebitStatementViaApi`). Rend l'import et
 * la transaction.
 */
export async function createManualCreditStatementViaApi(
	ctx: APIRequestContext,
	opts: { bankAccountId: number; bookingDate: string; amount: string; counterpartyName: string; details: string },
): Promise<{ importId: number; txId: number }> {
	const [y, m] = opts.bookingDate.split('-');
	const lastDay = new Date(Date.UTC(Number(y), Number(m), 0)).getUTCDate();
	const res = await ctx.post('/api/v1/bank-imports/manual', {
		data: {
			bankAccountId: opts.bankAccountId,
			periodFrom: `${y}-${m}-01`,
			periodTo: `${y}-${m}-${String(lastDay).padStart(2, '0')}`,
			openingBalance: '0.00',
			closingBalance: opts.amount,
			lines: [
				{
					bookingDate: opts.bookingDate,
					details: opts.details,
					counterpartyName: opts.counterpartyName,
					amount: opts.amount,
					direction: 'credit',
				},
			],
			confirmDuplicateFile: true,
			confirmDuplicateLines: true,
			confirmOpeningBalanceGap: true,
		},
	});
	expect(res.status(), `relevé : ${await res.text()}`).toBe(201);
	const importId = ((await res.json()) as { id: number }).id;
	const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as {
		transactions: Array<{ id: number }>;
	};
	return { importId, txId: detail.transactions[0].id };
}

/** La date du jour à Zurich, `AAAA-MM-JJ` : entre minuit et 2 h, la date UTC est la veille. */
export function todayInZurich(): string {
	return new Date().toLocaleDateString('sv-SE', { timeZone: 'Europe/Zurich' });
}

/**
 * Story 33-3b — crée l'exercice civil de douze mois de l'année `year` (défaut : l'année du jour, à
 * Zurich). Pour une société sans exercice (`with-company-no-fy`), ou pour un exercice futur (70-1b-2 :
 * une facture datée dès décembre de l'année suivante). Par défaut, la création échoue si l'exercice
 * existe déjà (contrôle de précondition des appelants d'avant). Avec `{ tolerateExisting: true }`
 * (70-1b-2 : le seed `with-company` porte un exercice 2020-2030), s'il en existe un qui couvre toute
 * l'année `year`, rien n'est créé. Renvoie l'année.
 */
export async function createFiscalYearViaApi(
	page: Page,
	year?: string,
	opts: { tolerateExisting?: boolean } = {},
): Promise<string> {
	const annee = year ?? todayInZurich().slice(0, 4);
	const ctx = await authedApiContext(page);
	try {
		if (opts.tolerateExisting) {
			const liste = await ctx.get('/api/v1/fiscal-years');
			expect(liste.ok(), `list fiscal years: ${liste.status()}`).toBeTruthy();
			const existants = (await liste.json()) as Array<{ startDate: string; endDate: string }>;
			if (existants.some((e) => e.startDate <= `${annee}-01-01` && e.endDate >= `${annee}-12-31`)) {
				return annee;
			}
		}
		const res = await ctx.post('/api/v1/fiscal-years', {
			data: { name: `Exercice ${annee}`, startDate: `${annee}-01-01`, endDate: `${annee}-12-31` },
		});
		expect(res.ok(), `create fiscal year: ${res.status()} ${await res.text()}`).toBeTruthy();
		return annee;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 70-1b-2 — crée un article par l'API ; son premier prix est daté du jour de sa création.
 * Session administrateur. Rend son id.
 */
export async function createProductViaApi(
	page: Page,
	name: string,
	unitPrice: string,
	opts: { vatRate?: string; productType?: string } = {},
): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/products', {
			data: {
				name,
				description: null,
				unitPrice,
				vatRate: opts.vatRate ?? '0.00',
				productType: opts.productType ?? 'rent',
			},
		});
		expect(res.ok(), `createProductViaApi: ${res.status()} ${await res.text()}`).toBeTruthy();
		return ((await res.json()) as { id: number }).id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 70-1b-2 — ajoute un prix daté à un article par l'API. Relit la `version` de l'article avant
 * chaque ajout (elle change à chaque prix). Session administrateur.
 */
export async function addPriceViaApi(
	page: Page,
	productId: number,
	validFrom: string,
	unitPrice: string,
): Promise<void> {
	const ctx = await authedApiContext(page);
	try {
		const lu = await ctx.get(`/api/v1/products/${productId}`);
		expect(lu.ok(), `lecture de l'article : ${lu.status()}`).toBeTruthy();
		const version = ((await lu.json()) as { version: number }).version;
		const res = await ctx.post(`/api/v1/products/${productId}/prices`, {
			data: { validFrom, unitPrice, version },
		});
		expect(res.ok(), `addPriceViaApi: ${res.status()} ${await res.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 70-1b-3 — archive un article par l'API : relit sa `version`, puis `PUT …/archive`. Comme
 * `addPriceViaApi`. Session administrateur.
 */
export async function archiveProductViaApi(page: Page, productId: number): Promise<void> {
	const ctx = await authedApiContext(page);
	try {
		const lu = await ctx.get(`/api/v1/products/${productId}`);
		expect(lu.ok(), `lecture de l'article : ${lu.status()}`).toBeTruthy();
		const version = ((await lu.json()) as { version: number }).version;
		const res = await ctx.put(`/api/v1/products/${productId}/archive`, { data: { version } });
		expect(res.ok(), `archiveProductViaApi: ${res.status()} ${await res.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 33-3b — poste une charge : débit d'un compte de charges, crédit d'un compte de
 * classe 10. Par défaut, le premier compte de charges et la date du jour à Zurich ; `number`
 * désigne un compte de charges, créé s'il n'existe pas ; `date`, un autre jour. Renvoie l'id
 * de l'écriture et le compte.
 */
export async function createExpenseEntryViaApi(
	page: Page,
	description: string,
	amount: string,
	opts: { number?: string; date?: string } = {},
): Promise<{ id: number; accountId: number; accountNumber: string }> {
	const ctx = await authedApiContext(page);
	try {
		const accRes = await ctx.get('/api/v1/accounts?includeArchived=false');
		expect(accRes.ok(), `list accounts: ${accRes.status()}`).toBeTruthy();
		const accounts: Array<{ id: number; number: string; accountType: string }> = await accRes.json();
		let expense = accounts.find(
			(a) => a.accountType === 'Expense' && (opts.number === undefined || a.number === opts.number),
		);
		if (!expense && opts.number !== undefined) {
			const created = await ctx.post('/api/v1/accounts', {
				data: { number: opts.number, name: `Charge ${opts.number}`, accountType: 'Expense' },
			});
			expect(created.ok(), `create account: ${created.status()}`).toBeTruthy();
			expense = (await created.json()) as { id: number; number: string; accountType: string };
		}
		const credit = accounts.find((a) => /^10[0-9]{2}$/.test(a.number));
		expect(expense, 'montage : un compte de charges').toBeTruthy();
		expect(credit, 'montage : un compte de classe 10').toBeTruthy();
		const res = await ctx.post('/api/v1/journal-entries', {
			data: {
				entryDate: opts.date ?? todayInZurich(),
				journal: 'OD',
				description,
				lines: [
					{ accountId: expense!.id, debit: amount, credit: '0.00' },
					{ accountId: credit!.id, debit: '0.00', credit: amount },
				],
			},
		});
		expect(res.ok(), `create expense entry: ${res.status()}`).toBeTruthy();
		return {
			id: ((await res.json()) as { id: number }).id,
			accountId: expense!.id,
			accountNumber: expense!.number,
		};
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 43-3 — les deux comptes désignés qui préremplissent le compte de l'écart, et l'arrondi à
 * 5 centimes des pièces émises (posé par le seed : il ramène le reste dû d'une facture à un
 * multiple de 5 centimes, et aucun reste à fraction de centime ne se forme).
 */
export interface DesignatedAccounts {
	defaultRoundingAccountId?: number | null;
	defaultBankFeesAccountId?: number | null;
	roundTo5Centimes?: boolean;
	/** Story 56-4 — le compte de TVA due (l'icône « Grand livre » de la facturation). */
	defaultVatPayableAccountId?: number | null;
	/** Story 101-9b — le compte de pertes sur créances (la perte du rapprochement). */
	defaultBadDebtAccountId?: number | null;
	/** Story 101-9a/9b — le seuil de l'écart porté au compte d'arrondi. */
	differenceRoundingThreshold?: string;
}

/**
 * Story 43-3 (#823) — désigne le compte de différences d'arrondi et le compte de frais
 * bancaires, et, depuis la Story 56-4, le compte de TVA due — les seuls champs passés
 * (`PUT /company/invoice-settings`, les autres réglages repris tels quels). Rend les
 * valeurs d'avant, que l'appelant **restaure en `finally`** par un second appel : la base E2E
 * est partagée entre les specs.
 */
export async function setDesignatedAccountsViaApi(
	page: Page,
	accounts: DesignatedAccounts,
): Promise<DesignatedAccounts> {
	const ctx = await authedApiContext(page);
	try {
		const settings = await (await ctx.get('/api/v1/company/invoice-settings')).json();
		const before: DesignatedAccounts = {
			defaultRoundingAccountId: settings.defaultRoundingAccountId ?? null,
			defaultBankFeesAccountId: settings.defaultBankFeesAccountId ?? null,
			roundTo5Centimes: settings.roundTo5Centimes,
			defaultVatPayableAccountId: settings.defaultVatPayableAccountId ?? null,
			defaultBadDebtAccountId: settings.defaultBadDebtAccountId ?? null,
			differenceRoundingThreshold: settings.differenceRoundingThreshold,
		};
		const put = await ctx.put('/api/v1/company/invoice-settings', {
			data: { ...settings, ...accounts },
		});
		expect(put.ok(), `comptes désignés : ${put.status()} ${await put.text()}`).toBeTruthy();
		return before;
	} finally {
		await disposeContextSafe(ctx);
	}
}

// ---------------------------------------------------------------------------------------------------
// Story 43-3 (#823), extraits à la Story 56-3 (AC-5, DRY : `reconciliation-group.spec.ts` et
// `account-links.spec.ts`) — le décor d'un règlement groupé : un compte de charge unique, des factures
// client validées, la modale du règlement groupé et l'ajout d'une facture, deux factures et un crédit.
// ---------------------------------------------------------------------------------------------------

export type PlanAccount = { id: number; number: string; name: string; accountType: string; active: boolean; postable: boolean };

/**
 * Un compte de charge imputable, créé à un numéro unique (les comptes désignés de l'écart). Le
 * numéro commence par `prefix` (Story 56-4 : `99…` le range au bas du plan comptable) ; la
 * réponse porte aussi la `version` du compte (son archivage la demande).
 */
export async function expenseAccount(
	ctx: APIRequestContext,
	name: string,
	prefix = 'G',
): Promise<PlanAccount & { version: number }> {
	const number = `${prefix}${Date.now().toString().slice(-6)}${Math.floor(Math.random() * 10)}`;
	const res = await ctx.post('/api/v1/accounts', {
		data: { number, name, accountType: 'Expense' },
	});
	expect(res.ok(), `compte ${name} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as PlanAccount & { version: number };
}

/**
 * Une facture client validée d'une ligne sans TVA, de `quantity × unitPrice`, datée `date`.
 * Rend son id, son numéro et son reste dû (le total, lu par l'API).
 */
export async function clientInvoice(
	ctx: APIRequestContext,
	contactId: number,
	unitPrice: string,
	date: string,
	quantity = '1',
): Promise<{ id: number; number: string; total: string }> {
	const created = await ctx.post('/api/v1/invoices', {
		data: {
			contactId,
			date,
			dueDate: date,
			paymentTerms: '30 jours net',
			lines: [{ description: 'Prestation 43-3', quantity, unitPrice, vatRate: '0.00' }],
		},
	});
	expect(created.ok(), `facture : ${created.status()} ${await created.text()}`).toBeTruthy();
	const { id } = (await created.json()) as { id: number };
	const validated = await ctx.post(`/api/v1/invoices/${id}/validate`);
	expect(validated.ok(), `validation : ${validated.status()}`).toBeTruthy();
	const inv = (await validated.json()) as { invoiceNumber: string };
	// Le reste dû (TTC) lu sur la fiche : `totalAmount` est le HT (`routes/invoices.rs`).
	const fiche = (await (await ctx.get(`/api/v1/invoices/${id}`)).json()) as { amountDue: string };
	return { id, number: inv.invoiceNumber, total: fiche.amountDue };
}

/**
 * Un loyer sans TVA (Stories 116-1 et 116-2a) : une fiche de bail au nom de `contactId`, à `amount` par
 * mois depuis le premier mois de `months` (`AAAA-MM`), puis la facture de chaque mois, préparée et
 * validée. Exige le menu « Loyers et baux » (`reglerLoyersEtBaux`). Rend les factures, dans l'ordre.
 */
export async function rentInvoicesViaApi(
	ctx: APIRequestContext,
	contactId: number,
	amount: string,
	months: string[],
): Promise<Array<{ id: number; number: string }>> {
	const post = async <T>(url: string, data: Record<string, unknown>): Promise<T> => {
		const res = await ctx.post(url, { data });
		expect(res.ok(), `${url} : ${res.status()} ${await res.text()}`).toBeTruthy();
		return (await res.json()) as T;
	};
	const unique = `${Date.now().toString().slice(-6)}${Math.floor(Math.random() * 10)}`;
	const account = await post<{ id: number }>('/api/v1/accounts', {
		number: `R${unique}`,
		name: 'Produits des loyers',
		accountType: 'Revenue',
	});
	const building = await post<{ id: number }>('/api/v1/buildings', { name: `Rue du Lac ${unique}`, address: null });
	const unit = await post<{ id: number }>(`/api/v1/buildings/${building.id}/units`, {
		label: 'Studio 3',
		usage: 'dwelling',
	});
	const start = `${months[0]}-01`;
	const lease = await post<{ id: number }>('/api/v1/leases', {
		contactId,
		unitId: unit.id,
		rentAccountId: account.id,
		startDate: start,
		amounts: [{ validFrom: start, rentAmount: amount }],
	});
	const invoices: Array<{ id: number; number: string }> = [];
	for (const month of months) {
		const lot = await post<{ accepted: Array<{ leaseId: number; invoiceId: number }> }>(
			'/api/v1/leases/invoices/prepare',
			{ month },
		);
		const id = lot.accepted.find((a) => a.leaseId === lease.id)!.invoiceId;
		const validated = await post<{ invoiceNumber: string }>(`/api/v1/invoices/${id}/validate`, {});
		invoices.push({ id, number: validated.invoiceNumber });
	}
	return invoices;
}

/** Additionne des montants décimaux en centimes entiers (montants à deux décimales). */
export function sumCents(...amounts: string[]): number {
	return amounts.reduce((s, a) => s + Math.round(Number(a) * 100), 0);
}

/** Ouvre la modale du règlement groupé sur la transaction `txId`. */
export async function openGroup(page: Page, bankAccountId: number, txId: number) {
	await page.goto('/reconciliation');
	await page.getByTestId('bank-account-select').selectOption(bankAccountId.toString());
	const ligne = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${txId}"]`);
	await expect(ligne).toBeVisible({ timeout: 10000 });
	await ligne.getByTestId('group-settlement-button').click();
	const modal = page.getByTestId('group-settlement-modal');
	await expect(modal).toBeVisible();
	return { ligne, modal };
}

/** Cherche par `q`, puis ajoute la facture `invoiceId`. */
export async function add(modal: ReturnType<Page['getByTestId']>, q: string, invoiceId: number) {
	await modal.getByTestId('group-search-input').fill(q);
	const bouton = modal.locator(`[data-testid="group-add"][data-invoice-id="${invoiceId}"]`);
	await expect(bouton).toBeVisible({ timeout: 10000 });
	await bouton.click();
	await expect(
		modal.locator(`[data-testid="group-imputed-row"][data-invoice-id="${invoiceId}"]`),
	).toBeVisible();
}

/** Le décor client : deux factures de deux clients, un crédit de `sum + deltaCents`. */
export async function clientScene(page: Page, iban: string, tag: string, deltaCents: number) {
	const unique = `${Date.now()}-${tag}`;
	const today = todayInZurich();
	const bankAccountId = await wiredBankAccountViaApi(page, iban);
	const ctx = await authedApiContext(page);
	const a = await createContactWithAddressViaApi(page, `Groupe A ${unique}`);
	const b = await createContactWithAddressViaApi(page, `Groupe B ${unique}`);
	const base = 10000 + (Date.now() % 20000);
	const fa = await clientInvoice(ctx, a, (base / 100).toFixed(2), today);
	const fb = await clientInvoice(ctx, b, ((base + 3700) / 100).toFixed(2), today);
	const amount = ((sumCents(fa.total, fb.total) + deltaCents) / 100).toFixed(2);
	const { importId, txId } = await createManualCreditStatementViaApi(ctx, {
		bankAccountId,
		bookingDate: today,
		amount,
		counterpartyName: `Groupe A ${unique}`,
		details: `Règlement groupé ${unique}`,
	});
	return { ctx, unique, bankAccountId, fa, fb, a, b, amount, importId, txId };
}

// ---------------------------------------------------------------------------------------------------
// Story 37-5, extraits à la Story 56-4 (AC-6, DRY : `fx-revaluation.spec.ts` et
// `account-links-k9.spec.ts`) — le décor de la réévaluation : société passée en multi-devises, un compte
// USD, un exercice 2025, le cours mensuel de décembre 2025, et USD 1000 écrits à 0.85. Le montage suppose
// une société sans exercice (`with-company-no-fy`) : celui du preset `with-company` chevaucherait 2025.
// ---------------------------------------------------------------------------------------------------

/** Crée un compte, rend son identifiant. */
export async function createAccountViaApi(ctx: APIRequestContext, data: Record<string, unknown>): Promise<number> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `compte ${data.number} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

/** L'identifiant du compte qui porte ce numéro. */
export async function accountIdViaApi(ctx: APIRequestContext, number: string): Promise<number> {
	const res = await ctx.get('/api/v1/accounts');
	const found = ((await res.json()) as { id: number; number: string }[]).find((a) => a.number === number);
	expect(found, `compte ${number}`).toBeTruthy();
	return found!.id;
}

/** Une écriture : `amount` USD au débit du compte USD, au cours `rate` (`chf` en francs), contre le capital. */
export async function writeUsdViaApi(
	ctx: APIRequestContext,
	usd: number,
	capital: number,
	date: string,
	amount: string,
	chf: string,
	rate: string,
): Promise<void> {
	const res = await ctx.post('/api/v1/journal-entries', {
		data: {
			entryDate: date,
			journal: 'OD',
			description: `E2E 37-5 — USD ${amount}`,
			lines: [
				{ accountId: usd, debit: chf, credit: '0', foreign: { amount, rate, rateSource: 'manual' } },
				{ accountId: capital, debit: '0', credit: chf },
			],
		},
	});
	expect(res.ok(), `écriture : ${res.status()} ${await res.text()}`).toBeTruthy();
}

/** Les identifiants du décor de la réévaluation. */
export interface FxRevaluationScene {
	fyId: number;
	usdId: number;
	capitalId: number;
}

/**
 * Le décor de la réévaluation, sur une société sans exercice : comptes de change, activation du
 * multi-devises (irréversible), compte USD `1027`, exercice 2025, cours mensuel de décembre 2025 (source
 * factice : USD 0.8800), puis USD 1000 à 0.85 le 15.06.2025 — un compte en devise non réévalué (écart 30.00).
 */
export async function mountFxRevaluation(ctx: APIRequestContext): Promise<FxRevaluationScene> {
	const transit = await createAccountViaApi(ctx, { number: '1092', name: 'Conversion', accountType: 'Asset' });
	const gain = await createAccountViaApi(ctx, { number: '6951', name: 'Gains de change', accountType: 'Revenue' });
	const loss = await createAccountViaApi(ctx, { number: '6941', name: 'Pertes de change', accountType: 'Expense' });
	const company = await ctx.get('/api/v1/companies/current');
	const version = ((await company.json()) as { company: { version: number } }).company.version;
	const activate = await ctx.put('/api/v1/companies/current/currency-settings', {
		data: {
			multiCurrencyEnabled: true,
			fxGainAccountId: gain,
			fxLossAccountId: loss,
			fxTransitAccountId: transit,
			version,
		},
	});
	expect(activate.ok(), `activation : ${activate.status()} ${await activate.text()}`).toBeTruthy();
	const usdId = await createAccountViaApi(ctx, {
		number: '1027',
		name: 'Banque USD',
		accountType: 'Asset',
		currency: 'USD',
	});
	const capitalId = await accountIdViaApi(ctx, '2000');
	const fy = await ctx.post('/api/v1/fiscal-years', {
		data: { name: 'Exercice 2025 E2E', startDate: '2025-01-01', endDate: '2025-12-31' },
	});
	expect(fy.ok(), `exercice : ${fy.status()} ${await fy.text()}`).toBeTruthy();
	const fyId = ((await fy.json()) as { id: number }).id;
	// Le cours mensuel de décembre 2025 (source factice : USD 0.8800).
	const month = await ctx.post('/api/v1/exchange-rates/fetch', { data: { year: 2025, month: 12 } });
	expect(month.ok(), `cours de décembre : ${month.status()} ${await month.text()}`).toBeTruthy();
	await writeUsdViaApi(ctx, usdId, capitalId, '2025-06-15', '1000', '850.00', '0.85');
	return { fyId, usdId, capitalId };
}

/** Un compte de produit imputable, en CHF, à un numéro unique : le compte des frais de rappel (Story 67-1b). */
export async function feeIncomeAccount(ctx: APIRequestContext): Promise<number> {
	const number = `R${Date.now().toString().slice(-6)}${Math.floor(Math.random() * 10)}`;
	const res = await ctx.post('/api/v1/accounts', {
		data: { number, name: 'Frais de rappel encaissés', accountType: 'Revenue' },
	});
	expect(res.ok(), `compte des frais : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

/** Désigne (ou efface, `null`) le compte de produit des frais aux réglages des rappels (Story 67-1b). */
export async function setFeeAccount(ctx: APIRequestContext, id: number | null): Promise<void> {
	const s = (await (await ctx.get('/api/v1/company/dunning-settings')).json()) as {
		gracePeriodDays: number;
		version: number;
	};
	const res = await ctx.put('/api/v1/company/dunning-settings', {
		data: { gracePeriodDays: s.gracePeriodDays, feeIncomeAccountId: id, version: s.version },
	});
	expect(res.ok(), `réglages des rappels : ${res.status()} ${await res.text()}`).toBeTruthy();
}

/**
 * Story 90-3 (#1876) — forge, **directement en base** (route de test `KESH_TEST_MODE`), l'état
 * d'avant la 90-3 : des frais de rappel sans compte de produit désigné. L'API le refuse
 * désormais (`PUT` des niveaux comme des réglages) ; des données d'avant la 90-3 peuvent
 * pourtant le porter encore.
 *
 * ⚠️ Vide la désignation de **toutes** les sociétés de la base de test : sûr seulement parce
 * que la suite tourne sur un seul worker (`workers: 1`, `playwright.config.ts`) et que la
 * spec appelante est en mode `serial`. Ne pas l'appeler depuis une suite parallèle.
 */
export async function clearFeeAccountInDb(ctx: APIRequestContext): Promise<void> {
	const res = await ctx.post('/api/v1/_test/fee-account/clear');
	expect(res.status(), `retrait du compte des frais : ${await res.text()}`).toBe(204);
}

/**
 * Story 90-3 (#1876) — les niveaux d'origine n'ont plus de frais, et des frais ne s'enregistrent
 * pas sans compte de produit des frais utilisable. Désigne un compte neuf, puis pose les frais
 * d'avant la story (niveau 2 : 20.00, niveau 3 : 40.00) ; rend l'identifiant du compte.
 */
export async function feeAccountAndSeededFees(ctx: APIRequestContext): Promise<number> {
	const id = await feeIncomeAccount(ctx);
	await setFeeAccount(ctx, id);
	const levels = (await (await ctx.get('/api/v1/dunning-levels')).json()) as {
		id: number;
		levelNumber: number;
		delayDays: number;
		feeAmount: string;
		version: number;
	}[];
	const wanted: Record<number, string> = { 2: '20.00', 3: '40.00' };
	for (const l of levels) {
		const fee = wanted[l.levelNumber];
		if (fee === undefined || l.feeAmount === fee) continue;
		const res = await ctx.put(`/api/v1/dunning-levels/${l.id}`, {
			data: { delayDays: l.delayDays, feeAmount: fee, version: l.version },
		});
		expect(res.ok(), `frais du niveau ${l.levelNumber} : ${res.status()} ${await res.text()}`).toBeTruthy();
	}
	return id;
}

/**
 * Le compte de caisse 1000 du seed. Extrait d'`invoices-settle-version.spec.ts` (Story 99-4, #1984) :
 * `invoices-paiement.spec.ts` règle aussi des factures par l'API.
 */
export async function caisse(ctx: APIRequestContext): Promise<number> {
	const accounts = (await (await ctx.get('/api/v1/accounts')).json()) as {
		id: number;
		number: string;
	}[];
	const found = accounts.find((a) => a.number === '1000');
	expect(found, 'compte 1000 du seed').toBeTruthy();
	return found!.id;
}

/**
 * `POST` d'un règlement de `amount` par la caisse, à la `version` donnée, daté du jour à Zurich.
 * Rend la réponse brute (l'appelant juge le statut).
 */
export async function settleByApi(ctx: APIRequestContext, id: number, amount: string, version: number) {
	return ctx.post(`/api/v1/invoices/${id}/settlements`, {
		data: {
			settlementType: 'internal_account',
			accountId: await caisse(ctx),
			amount,
			settledOn: todayInZurich(),
			version,
		},
	});
}
