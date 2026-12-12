// Story 74-4a (AC-7 à AC-10) — la bulle d'information « i » d'un compte : aucune requête avant l'ouverture, une
// par ouverture, le contenu, l'accessibilité, les liens en nouvel onglet.
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { catalogueDe } from '$lib/shared/i18n-repli-catalogue';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, vars?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k: string) => String(vars?.[k] ?? '')),
}));
const auth = vi.hoisted(() => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Consultation' } as unknown },
}));
vi.mock('$lib/app/stores/auth.svelte', () => auth);
const api = vi.hoisted(() => ({ getAccountSummary: vi.fn() }));
vi.mock('./reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('./reports.api')>();
	return { ...orig, getAccountSummary: api.getAccountSummary };
});

// Revue P1 (B2) — le montage paresseux se mesure : chaque `Popover.Root` monté est compté (un composant Svelte 5
// est une fonction ; l'enveloppe appelle l'original).
const roots = vi.hoisted(() => ({ count: 0 }));
vi.mock('bits-ui', async (importOriginal) => {
	const orig = await importOriginal<typeof import('bits-ui')>();
	const Root = ((...args: Parameters<typeof orig.Popover.Root>) => {
		roots.count++;
		return orig.Popover.Root(...args);
	}) as typeof orig.Popover.Root;
	return { ...orig, Popover: { ...orig.Popover, Root } };
});

import AccountInfo from './AccountInfo.svelte';
import type { AccountSummaryDto } from './reports.types';

function summary(over: Partial<AccountSummaryDto> = {}): AccountSummaryDto {
	return {
		accountId: 12,
		number: '1020',
		name: 'Banque',
		accountType: 'Asset',
		active: true,
		date: '2026-06-30',
		// Story 74-6 : le nom par défaut, celui que Kesh donne (`nomParDefaut`).
		fiscalYear: { id: 3, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31' },
		from: '2026-01-01',
		balanceSide: 'debit',
		opening: '1000.00',
		balance: '1234.50',
		movementCount: 6,
		lastMovements: [
			{
				lineId: 91,
				entryId: 77,
				entryDate: '2026-06-28',
				entryNumber: 41,
				fiscalYearName: '2026',
				description: 'Loyer',
				debit: '0.00',
				credit: '800.00',
				amount: '-800.00',
			},
			{
				lineId: 90,
				entryId: 76,
				entryDate: '2026-06-01',
				entryNumber: 40,
				fiscalYearName: '2026',
				description: '',
				debit: '50.00',
				credit: '0.00',
				amount: '50.00',
			},
		],
		...over,
	};
}

const pause = async () => {
	await new Promise((r) => setTimeout(r, 0));
	await tick();
};

beforeEach(() => {
	api.getAccountSummary.mockReset();
	auth.authState.currentUser = { userId: '1', username: 'a', role: 'Consultation' };
});

describe('AccountInfo (74-4a)', () => {
	it('AC-7 : aucune requête au montage, une à chaque ouverture, avec la date du contexte', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		render(AccountInfo, { accountId: 12, number: '1020', name: 'Banque', date: '2026-06-30' });
		await pause();
		// Mutation : lecture lancée au montage → rouge.
		expect(api.getAccountSummary).not.toHaveBeenCalled();
		const btn = screen.getByTestId('account-info');
		// Montage paresseux (validation P2, M2) : un bouton natif, aucun déclencheur `bits-ui`, ni avant ni après
		// l'ouverture. Mutation : `Popover.Trigger` rendu d'office → rouge.
		expect(btn.hasAttribute('data-popover-trigger')).toBe(false);
		await fireEvent.click(btn);
		await pause();
		expect(api.getAccountSummary).toHaveBeenCalledTimes(1);
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(12, '2026-06-30');
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await pause();
		await fireEvent.click(btn);
		await pause();
		expect(api.getAccountSummary).toHaveBeenCalledTimes(2);
	});

	it('AC-7 (montage paresseux) : aucun `Popover.Root` avant la première ouverture, un seul ensuite', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		roots.count = 0;
		// Un journal : vingt lignes, vingt « i », aucun `Popover.Root`.
		const rendus = Array.from({ length: 20 }, (_, k) =>
			render(AccountInfo, { accountId: 100 + k, testId: `ai-${k}` }),
		);
		await pause();
		// Mutation : `armed` vrai d'office (un `Popover.Root` par ligne) → rouge.
		expect(roots.count).toBe(0);
		await fireEvent.click(screen.getByTestId('ai-3'));
		await pause();
		expect(roots.count).toBe(1);
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await pause();
		await fireEvent.click(screen.getByTestId('ai-3'));
		await pause();
		// Rouverte : le même `Popover.Root`, non remonté.
		expect(roots.count).toBe(1);
		for (const r of rendus) r.unmount();
	});

	it('AC-9 : la région d’état annonce le chargement', async () => {
		api.getAccountSummary.mockImplementation(() => new Promise(() => {}));
		render(AccountInfo, { accountId: 12, number: '1020' });
		await fireEvent.click(screen.getByTestId('account-info'));
		await pause();
		const status = screen.getByTestId('account-info-status');
		expect(status.getAttribute('role')).toBe('status');
		expect(status.textContent).toContain('Chargement…');
	});

	it('revue P1 (E1) : *Tab* au bout de la bulle la ferme et passe au champ qui suit la « i » ; *Maj+Tab* au début rend la « i »', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		const avant = document.createElement('input');
		const host = document.createElement('div');
		const apres = document.createElement('input');
		// Revue P2 (B1, E1) — un champ masqué entre la « i » et le suivant est sauté.
		const cache = document.createElement('input');
		cache.hidden = true;
		document.body.append(avant, host, cache, apres);
		render(AccountInfo, { target: host, props: { accountId: 12, number: '1020' } });
		const btn = screen.getByTestId('account-info');
		btn.focus();
		await fireEvent.click(btn);
		await new Promise((r) => setTimeout(r, 20));
		// Revue P2 (A6) — D7 (c) : à l'ouverture, le focus entre dans la bulle.
		const content = screen.getByTestId('account-info-content');
		await waitFor(() => expect(content.contains(document.activeElement)).toBe(true));
		const ledger = screen.getByTestId('account-info-ledger');
		ledger.focus();
		// Mutation : gestionnaire de *Tab* retiré → la bulle reste ouverte, le focus ne va pas au champ suivant.
		await fireEvent.keyDown(ledger, { key: 'Tab' });
		await waitFor(() => expect(screen.queryByTestId('account-info-content')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(apres));

		await fireEvent.click(btn);
		await new Promise((r) => setTimeout(r, 20));
		const first = screen.getByTestId('account-info-movement-91');
		first.focus();
		// *Tab* au milieu de la bulle : rien n'est intercepté.
		await fireEvent.keyDown(first, { key: 'Tab' });
		expect(screen.getByTestId('account-info-content')).toBeTruthy();
		await fireEvent.keyDown(first, { key: 'Tab', shiftKey: true });
		await waitFor(() => expect(screen.queryByTestId('account-info-content')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(btn));
		avant.remove();
		host.remove();
		cache.remove();
		apres.remove();
	});

	/**
	 * Revue P3 (T1) — *Tab* au bout de la bulle, avec `entre` posé entre la « i » et `apres` : rend l'élément focalisé
	 * après la fermeture.
	 */
	async function tabHorsDeLaBulle(entre: HTMLElement, apres: HTMLElement): Promise<Element | null> {
		api.getAccountSummary.mockResolvedValue(summary());
		const host = document.createElement('div');
		document.body.append(host, entre, apres);
		// Revue P4 (T2) — le document est nettoyé même quand une attente échoue ; Story 74-6 (D6) : le montage
		// lui-même est dans le `try`, un `render` qui lève ne laisse rien dans le document.
		let unmount: (() => void) | undefined;
		try {
			({ unmount } = render(AccountInfo, { target: host, props: { accountId: 12, number: '1020' } }));
			const btn = screen.getByTestId('account-info');
			btn.focus();
			await fireEvent.click(btn);
			await new Promise((r) => setTimeout(r, 20));
			const ledger = screen.getByTestId('account-info-ledger');
			ledger.focus();
			await fireEvent.keyDown(ledger, { key: 'Tab' });
			await waitFor(() => expect(screen.queryByTestId('account-info-content')).toBeNull());
			await new Promise((r) => setTimeout(r, 0));
			return document.activeElement;
		} finally {
			unmount?.();
			host.remove();
			entre.remove();
			apres.remove();
		}
	}

	it('revue P3 (T1) : un champ d’un `fieldset` désactivé est sauté', async () => {
		const fs = document.createElement('fieldset');
		fs.disabled = true;
		fs.append(document.createElement('input'));
		const apres = document.createElement('input');
		// Mutation : `:disabled` retiré du filtre → la cible choisie est le champ du `fieldset` désactivé, dont jsdom
		// refuse le focus ; le repli le rend à la « i » (bouton), non à `apres` : rouge (Story 74-6, observé).
		expect(await tabHorsDeLaBulle(fs, apres)).toBe(apres);
	});

	it('revue P4 (T1) : le lien d’un `fieldset` désactivé reste tabulable', async () => {
		const fs2 = document.createElement('fieldset');
		fs2.disabled = true;
		const lien = document.createElement('a');
		lien.href = '#suite';
		fs2.append(lien);
		// Un lien dans un `fieldset` désactivé reste tabulable.
		expect(await tabHorsDeLaBulle(fs2, document.createElement('input'))).toBe(lien);
	});

	it('revue P3 (T1) : un élément que `checkVisibility` dit invisible est sauté', async () => {
		const invisible = document.createElement('input');
		(invisible as unknown as { checkVisibility: () => boolean }).checkVisibility = () => false;
		const apres = document.createElement('input');
		// Mutation : filtre `checkVisibility` retiré → le focus va au champ invisible, rouge.
		expect(await tabHorsDeLaBulle(invisible, apres)).toBe(apres);
	});

	it('revue P3 (T1) : une cible qui refuse le focus le rend à la « i »', async () => {
		const sourd = document.createElement('input');
		sourd.focus = () => {};
		// Mutation : repli `button.focus()` retiré → le focus reste dans la bulle fermée (le corps), rouge.
		const focused = await tabHorsDeLaBulle(sourd, document.createElement('input'));
		expect(focused?.getAttribute('data-testid')).toBe('account-info');
	});

	it('AC-7 : une réponse lente d’une ouverture précédente n’écrase pas la suivante', async () => {
		let first: (v: AccountSummaryDto) => void = () => {};
		api.getAccountSummary
			.mockImplementationOnce(() => new Promise((r) => (first = r)))
			.mockResolvedValueOnce(summary({ name: 'Seconde' }));
		render(AccountInfo, { accountId: 12, number: '1020' });
		const btn = screen.getByTestId('account-info');
		await fireEvent.click(btn);
		await pause();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await pause();
		await fireEvent.click(btn);
		await pause();
		expect(screen.getByTestId('account-info-name').textContent?.trim()).toBe('Seconde');
		// Mutation : garde de la réponse périmée retirée → « Première » s'affiche.
		first(summary({ name: 'Première' }));
		await pause();
		expect(screen.getByTestId('account-info-name').textContent?.trim()).toBe('Seconde');
	});

	it('date absente ou illisible : aucune date envoyée (le jour, côté serveur)', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		const r = render(AccountInfo, { accountId: 12, date: '2026-02-30' });
		await fireEvent.click(screen.getByTestId('account-info'));
		await pause();
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(12, undefined);
		r.unmount();
		// Année hors de la plage du serveur (saisie partielle) : le jour.
		render(AccountInfo, { accountId: 13, date: '0002-03-04' });
		await fireEvent.click(screen.getByTestId('account-info'));
		await pause();
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(13, undefined);
	});

	it('AC-8 : le nom en tête, les deux soldes, les mouvements, le grand livre', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		render(AccountInfo, { accountId: 12, number: '1020', name: 'Banque', date: '2026-06-30' });
		await fireEvent.click(screen.getByTestId('account-info'));
		await pause();
		const name = screen.getByTestId('account-info-name');
		// Mutation : numéro rendu en tête → rouge.
		expect(name.textContent?.trim()).toBe('Banque');
		expect(screen.getByTestId('account-info-opening-label').textContent?.trim()).toBe(
			"Solde d'ouverture de l'exercice 2026",
		);
		expect(screen.getByTestId('account-info-balance-label').textContent?.trim()).toBe('Solde au 30.06.2026');
		expect(screen.getByTestId('account-info-opening').textContent).toMatch(/1.000\.00/);
		expect(screen.getByTestId('account-info-balance').textContent).toMatch(/1.234\.50/);
		const items = screen.getByTestId('account-info-movements').querySelectorAll('li');
		// L'ordre du serveur, rendu tel quel (le plus récent d'abord).
		expect(items).toHaveLength(2);
		const loyer = screen.getByTestId('account-info-movement-91');
		expect(loyer.getAttribute('href')).toBe('/journal-entries/77');
		expect(loyer.textContent).toBe('Loyer');
		// D9 de l'Epic 56 : un lien d'écriture n'a pas de `title`.
		expect(loyer.getAttribute('title')).toBeNull();
		expect(items[0].textContent).toContain('28.06.2026');
		expect(items[0].textContent).toMatch(/-800\.00/);
		// Libellé vide : le numéro de la pièce.
		expect(screen.getByTestId('account-info-movement-90').textContent).toBe('#40');
		const ledger = screen.getByTestId('account-info-ledger');
		expect(ledger.getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=12&from=2026-01-01&to=2026-06-30',
		);
		expect(ledger.textContent).toBe('Ouvrir le grand livre');
		expect(ledger.getAttribute('target')).toBeNull();
	});

	it('AC-8 : sans exercice, sans mouvement ; compte en devise', async () => {
		api.getAccountSummary.mockResolvedValue(
			summary({
				fiscalYear: null,
				from: '2024-01-15',
				date: '2024-01-15',
				lastMovements: [],
				movementCount: 0,
				currency: 'USD',
				openingCurrency: '0',
				balanceCurrency: '150.00',
			}),
		);
		render(AccountInfo, { accountId: 12 });
		await fireEvent.click(screen.getByTestId('account-info'));
		await pause();
		expect(screen.getByTestId('account-info-opening-label').textContent?.trim()).toBe(
			"Solde d'ouverture au 15.01.2024",
		);
		expect(screen.getByTestId('account-info-no-movement').textContent?.trim()).toBe(
			"Aucun mouvement jusqu'au 15.01.2024.",
		);
		expect(screen.getByTestId('account-info-balance-currency').textContent).toMatch(/USD 150\.00/);
	});

	/** Story 74-6 (AC-4) — le libellé du solde d'ouverture pour un exercice donné. */
	async function libelleOuverture(fiscalYear: AccountSummaryDto['fiscalYear']): Promise<string | undefined> {
		api.getAccountSummary.mockResolvedValue(summary({ fiscalYear }));
		const { unmount } = render(AccountInfo, { accountId: 12 });
		try {
			await fireEvent.click(screen.getByTestId('account-info'));
			await pause();
			return screen.getByTestId('account-info-opening-label').textContent?.trim();
		} finally {
			unmount();
		}
	}

	it('Story 74-6 (AC-4) : nom par défaut → les années ; nom saisi → entre guillemets, sans « exercice Exercice »', async () => {
		// Mutation : condition `nomParDefaut` retirée (le nom passé tel quel) → « … de l'exercice Exercice 2026 », rouge.
		expect(
			await libelleOuverture({ id: 1, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31' }),
		).toBe("Solde d'ouverture de l'exercice 2026");
		expect(
			await libelleOuverture({ id: 2, name: 'Exercice 2025/2026', startDate: '2025-07-01', endDate: '2026-06-30' }),
		).toBe("Solde d'ouverture de l'exercice 2025/2026");
		// Mutation : un nom saisi rendu par la clé des années → « … de l'exercice Exercice CI 2020-2030 », rouge.
		const saisi = await libelleOuverture({
			id: 3,
			name: 'Exercice CI 2020-2030',
			startDate: '2020-01-01',
			endDate: '2030-12-31',
		});
		expect(saisi).toBe("Solde d'ouverture de « Exercice CI 2020-2030 »");
		expect(saisi).not.toMatch(/exercice Exercice/i);
		// Un nom saisi qui ne commence pas par « Exercice » : entre guillemets aussi (D2).
		expect(
			await libelleOuverture({ id: 4, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31' }),
		).toBe("Solde d'ouverture de « 2026 »");
	});

	it('AC-8 : exercice sans mouvement ; erreur, la bulle reste ouverte', async () => {
		api.getAccountSummary.mockResolvedValueOnce(summary({ lastMovements: [], movementCount: 0 }));
		render(AccountInfo, { accountId: 12 });
		const btn = screen.getByTestId('account-info');
		await fireEvent.click(btn);
		await pause();
		expect(screen.getByTestId('account-info-no-movement').textContent?.trim()).toBe(
			"Aucun mouvement sur l'exercice jusqu'au 30.06.2026.",
		);
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await pause();
		api.getAccountSummary.mockRejectedValueOnce(new Error('500'));
		await fireEvent.click(btn);
		await pause();
		expect(screen.getByTestId('account-info-status').textContent).toContain(
			"Les informations du compte n'ont pas pu être lues.",
		);
		expect(screen.getByTestId('account-info-content')).toBeTruthy();
	});

	it('AC-9 : nom accessible, aria-expanded, rôle de dialogue, Échap rend le focus, survol = nom seul', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		render(AccountInfo, { accountId: 12, number: '1020', name: 'Banque' });
		const btn = screen.getByTestId('account-info');
		// Mutation : `aria-label` sans numéro → rouge.
		expect(btn.getAttribute('aria-label')).toBe('Informations sur le compte 1020');
		// Mutation : `title` « 1020 — Banque » → rouge.
		expect(btn.getAttribute('title')).toBe('Banque');
		expect(btn.getAttribute('type')).toBe('button');
		expect(btn.getAttribute('aria-expanded')).toBe('false');
		expect(btn.getAttribute('aria-haspopup')).toBe('dialog');
		// Un clic réel donne le focus au bouton ; jsdom ne le fait pas.
		btn.focus();
		await fireEvent.click(btn);
		await pause();
		expect(btn.getAttribute('aria-expanded')).toBe('true');
		const content = screen.getByTestId('account-info-content');
		// Mutation : `role` retiré → rouge.
		expect(content.getAttribute('role')).toBe('dialog');
		const labelledBy = content.getAttribute('aria-labelledby');
		expect(labelledBy && document.getElementById(labelledBy)?.textContent?.trim()).toBe('Banque');
		expect(screen.getByTestId('account-info-status').getAttribute('role')).toBe('status');
		await fireEvent.keyDown(document.activeElement ?? content, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByTestId('account-info-content')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(btn));
	});

	it('AC-9 : sans nom ni numéro, libellés génériques', () => {
		render(AccountInfo, { accountId: 12 });
		const btn = screen.getByTestId('account-info');
		expect(btn.getAttribute('title')).toBe('Informations sur le compte');
		expect(btn.getAttribute('aria-label')).toBe('Informations sur le compte');
	});

	it('AC-10 : `newTab` — les liens de la bulle en nouvel onglet, mention lue', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		render(AccountInfo, { accountId: 12, newTab: true });
		await fireEvent.click(screen.getByTestId('account-info'));
		await pause();
		for (const id of ['account-info-movement-91', 'account-info-ledger']) {
			const a = screen.getByTestId(id);
			expect(a.getAttribute('target')).toBe('_blank');
			expect(a.getAttribute('rel')).toBe('noopener');
			expect(a.querySelector('.sr-only')?.textContent).toContain("(s'ouvre dans un nouvel onglet)");
		}
	});

	it('rien sans compte, rien sans utilisateur connecté', () => {
		const { container } = render(AccountInfo, { accountId: null });
		expect(container.querySelector('button')).toBeNull();
		auth.authState.currentUser = null;
		const r2 = render(AccountInfo, { accountId: 12 });
		expect(r2.container.querySelector('button')).toBeNull();
	});

	it('validation P3 (M2) : un clic à côté ferme sans reprendre le focus au champ cliqué', async () => {
		api.getAccountSummary.mockResolvedValue(summary());
		const champ = document.createElement('input');
		document.body.appendChild(champ);
		render(AccountInfo, { accountId: 12, number: '1020' });
		const btn = screen.getByTestId('account-info');
		btn.focus();
		await fireEvent.click(btn);
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.getByTestId('account-info-content')).toBeTruthy();
		champ.focus();
		await fireEvent.pointerDown(champ, { button: 0, clientX: 500, clientY: 500, pointerType: 'mouse' });
		await fireEvent.pointerUp(champ);
		await fireEvent.click(champ);
		await waitFor(() => expect(screen.queryByTestId('account-info-content')).toBeNull());
		await new Promise((r) => setTimeout(r, 20));
		// Mutation : `button.focus()` sans condition, ou `trapFocus` par défaut → le focus quitte le champ, rouge.
		expect(document.activeElement).toBe(champ);
		champ.remove();
	});
});

/**
 * Story 74-6 (AC-6) — les catalogues, et non seulement les textes de secours : les tests ci-dessus simulent `i18nMsg`
 * par le texte de secours, que le catalogue remplace en production. La valeur fr-CH égale le secours du composant, et
 * aucune locale ne remet le mot « exercice » devant un nom saisi. Racine résolue depuis CE fichier (#1645).
 */
describe('Story 74-6 (AC-6) — catalogues des libellés d’exercice', () => {
	const ICI = dirname(fileURLToPath(import.meta.url));
	const RACINE_FTL = resolve(ICI, '../../../../../crates/kesh-i18n/locales');
	const SECOURS: { cle: string; fichier: string; appel: string; texte: string }[] = [
		{
			cle: 'reports-account-info-opening',
			fichier: 'AccountInfo.svelte',
			appel: `'reports-account-info-opening', "Solde d'ouverture de l'exercice { $years }"`,
			texte: "Solde d'ouverture de l'exercice { $years }",
		},
		{
			cle: 'reports-account-info-opening-named',
			fichier: 'AccountInfo.svelte',
			appel: `'reports-account-info-opening-named', "Solde d'ouverture de « { $name } »"`,
			texte: "Solde d'ouverture de « { $name } »",
		},
		{
			cle: 'reports-nav-heading-part-named',
			fichier: 'ReportPeriodHeading.svelte',
			appel: `'reports-nav-heading-part-named', 'Du { $from } au { $to } (partie de « { $name } »)'`,
			texte: 'Du { $from } au { $to } (partie de « { $name } »)',
		},
	];

	it('la valeur fr-CH égale le texte de secours écrit dans le composant (mutation : catalogue gardé → rouge)', () => {
		const fr = catalogueDe(RACINE_FTL, 'fr-CH');
		for (const { cle, fichier, appel, texte } of SECOURS) {
			expect(readFileSync(join(ICI, fichier), 'utf-8'), `${fichier} : secours de ${cle}`).toContain(appel);
			expect(fr.get(cle), cle).toBe(texte);
		}
	});

	it('aucune locale ne place « exercice » devant un nom saisi (mutation : de-CH « Teil des Geschäftsjahres » → rouge)', () => {
		for (const locale of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			const cat = catalogueDe(RACINE_FTL, locale);
			for (const cle of ['reports-account-info-opening-named', 'reports-nav-heading-part-named']) {
				const valeur = cat.get(cle);
				expect(valeur, `${locale} ${cle}`).toContain('{ $name }');
				expect(valeur, `${locale} ${cle}`).not.toMatch(
					/(exercice|geschäftsjahr|esercizio|fiscal year)[^{}]*\{ \$name \}/i,
				);
			}
		}
	});
});
