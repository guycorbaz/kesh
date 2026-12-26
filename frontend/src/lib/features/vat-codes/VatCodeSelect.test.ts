/**
 * Story 81-1d (#394, AC-3) — le composant `VatCodeSelect` : combobox clavier (flèches,
 * *Entrée*, *Échap*, *Tab*), choix à la souris, « Aucune », « Autres codes… » qui déplie sans
 * choisir, recherche dans le champ, champ strict, valeur gardée, libellé recalculé au
 * changement de `codes`, `disabled` et `hint`, attributs ARIA, *Échap* et souris **dans le
 * dialogue de l'application**.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';

// Story 86-2 (test A4) : le client des activités simulé — `listNetRates` est un espion.
const { activitesApi } = vi.hoisted(() => ({
	activitesApi: { listVatActivities: vi.fn(), listNetRates: vi.fn() },
}));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => activitesApi);
import { ActivitesDeLaSociete, reinitialiserActivites } from '$lib/features/vat-activities/vat-activities-store.svelte';

const NOMS: Record<string, string> = {
	'vat-code-std-tva': 'Ventes au taux normal',
	'vat-code-std-export': 'Exportation de biens',
	'vat-code-std-ipi': 'Impôt préalable — investissements et charges',
	'vat-code-std-ipired': 'Impôt préalable — investissements et charges (taux réduit)',
	'vat-code-std-ipiheb': 'Impôt préalable — investissements et charges (taux spécial)',
	'vat-code-std-subv': 'Subventions et taxes de séjour',
};

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		const brut = NOMS[k] ?? fallback;
		return args ? brut.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : brut;
	},
	i18nLocale: () => 'fr-CH',
}));

import Harness from './VatCodeSelectHarness.svelte';
import { aLaDate, jeuSuisse, par } from './jeu-suisse.test-helper';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');
const id = (code: string) => par(JEU, code).id;

const champ = () => screen.getByTestId('h-vat-code') as HTMLInputElement;
const etat = () => screen.getByTestId('h-state').textContent;
const choix = () => JSON.parse(screen.getByTestId('h-chosen').textContent ?? '[]');
const listbox = () => document.getElementById('h-vat-code-listbox');
const optionsVisibles = () =>
	Array.from(document.querySelectorAll('#h-vat-code-listbox [role="option"]')).map((o) => o.id);
const designee = () => champ().getAttribute('aria-activedescendant');
const touche = (key: string) => fireEvent.keyDown(champ(), { key });

describe('VatCodeSelect — ouverture, ARIA', () => {
	it('combobox fermé : rôle, nom accessible, aria-expanded, aria-controls ; texte de la valeur', () => {
		render(Harness, { codes: JEU, initial: id('IPI') });
		const c = champ();
		expect(c.id).toBe('h-vat-code');
		expect(c.getAttribute('role')).toBe('combobox');
		expect(c.getAttribute('aria-label')).toBe('Code TVA');
		expect(c.getAttribute('aria-expanded')).toBe('false');
		expect(c.getAttribute('aria-controls')).toBe('h-vat-code-listbox');
		expect(c.value).toBe('Impôt préalable — investissements et charges, 8,1 % (IPI · 405)');
		expect(listbox()).toBeNull();
	});

	it('Flèche bas depuis le champ fermé : ouvre et désigne la PREMIÈRE option (« Aucune »)', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await touche('ArrowDown');
		expect(champ().getAttribute('aria-expanded')).toBe('true');
		expect(listbox()?.getAttribute('role')).toBe('listbox');
		expect(designee()).toBe('h-vat-code-opt-none');
		expect(document.getElementById('h-vat-code-opt-none')?.getAttribute('aria-selected')).toBe('true');
	});

	it('groupes par genre : role="group" à aria-label qui ENVELOPPE ses options ; l’en-tête n’est pas désignable', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await fireEvent.click(champ());
		const groupes = Array.from(document.querySelectorAll('#h-vat-code-listbox [role="group"]'));
		expect(groupes.map((g) => g.getAttribute('aria-label'))).toEqual(['Impôt préalable', 'Acquisitions', 'Corrections']);
		expect(groupes[0].querySelector('[role="option"]')?.id).toBe(`h-vat-code-opt-${id('IPI')}`);
		// Navigation : Aucune, puis le premier code — l'en-tête de genre est sauté.
		await touche('ArrowDown');
		await touche('ArrowDown');
		expect(designee()).toBe(`h-vat-code-opt-${id('IPI')}`);
		// « Autres codes… » vient après les principales, replié.
		expect(optionsVisibles().at(-1)).toBe('h-vat-code-opt-others');
		expect(screen.getByTestId('h-vat-code-others').textContent?.trim()).toBe('Autres codes…');
		expect(screen.queryByTestId('h-vat-code-option-TVA')).toBeNull();
	});

	// Story 81-5a, revue de code P1 (M-2) : un champ étroit coupe le libellé ; le libellé
	// complet se lit au survol (`title`), et la recherche en cours ne le remplace pas.
	it('champ fermé : le libellé complet en `title`, gardé pendant la frappe', async () => {
		render(Harness, { codes: JEU, initial: id('IPI') });
		const complet = 'Impôt préalable — investissements et charges, 8,1 % (IPI · 405)';
		expect(champ().getAttribute('title')).toBe(complet);
		await fireEvent.input(champ(), { target: { value: 'expo' } });
		expect(champ().getAttribute('title')).toBe(complet);
	});

	// Revue de code P3 de la 81-5a, L-2 : sans code, le `title` dit « Aucune » comme le champ ;
	// un texte vide ne pose aucun `title` (revue de code P2, L-2).
	it('sans code : `title` « Aucune » ; texte vide : aucun `title`', () => {
		const sans = render(Harness, { codes: JEU });
		expect(champ().getAttribute('title')).toBe('Aucune');
		sans.unmount();
		NOMS['vat-codes-select-none'] = '';
		try {
			render(Harness, { codes: JEU });
			expect(champ().value).toBe('');
			expect(champ().hasAttribute('title')).toBe(false);
		} finally {
			delete NOMS['vat-codes-select-none'];
		}
	});
});

describe('VatCodeSelect — choix', () => {
	it('au clavier : Entrée choisit l’option désignée, appelle onchoose, ferme ; la valeur est l’identifiant', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await touche('ArrowDown');
		await touche('ArrowDown');
		await touche('Enter');
		expect(etat()).toBe(String(id('IPI')));
		expect(choix()).toEqual([id('IPI')]);
		expect(listbox()).toBeNull();
		expect(champ().value).toMatch(/\(IPI · 405\)$/);
	});

	it('à la souris : un clic choisit', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await fireEvent.click(champ());
		await fireEvent.mouseDown(screen.getByTestId('h-vat-code-option-IPIRED'));
		expect(etat()).toBe(String(id('IPIRED')));
		expect(choix()).toEqual([id('IPIRED')]);
	});

	it('« Aucune » donne null et appelle onchoose(null)', async () => {
		render(Harness, { codes: JEU, initial: id('IPI') });
		await fireEvent.click(champ());
		await fireEvent.mouseDown(screen.getByTestId('h-vat-code-none'));
		expect(etat()).toBe('null');
		expect(choix()).toEqual([null]);
		expect(champ().value).toBe('Aucune');
	});

	it('Entrée sans option désignée : rien n’est choisi, la liste s’ouvre (36-1, #1095)', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await touche('Enter');
		expect(etat()).toBe('null');
		expect(choix()).toEqual([]);
		expect(listbox()).not.toBeNull();
		await touche('Enter');
		expect(etat()).toBe('null');
		expect(choix()).toEqual([]);
	});

	it('Tab quitte sans choisir', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense', initial: id('IPM') });
		await touche('ArrowDown');
		await touche('ArrowDown');
		await touche('Tab');
		expect(listbox()).toBeNull();
		expect(etat()).toBe(String(id('IPM')));
		expect(choix()).toEqual([]);
	});
});

describe('VatCodeSelect — « Autres codes… »', () => {
	it('déplie sans choisir, désigne le premier code déplié ; « Masquer… » replie et reste désignée', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense', initial: id('IPI') });
		await fireEvent.click(champ());
		const autres = screen.getByTestId('h-vat-code-others');
		expect(autres.getAttribute('role')).toBe('option');
		expect(autres.hasAttribute('aria-expanded')).toBe(false);
		// Désigner « Autres codes… » au clavier, puis Entrée.
		await touche('ArrowUp');
		expect(designee()).toBe('h-vat-code-opt-others');
		await touche('Enter');
		expect(etat()).toBe(String(id('IPI')));
		expect(choix()).toEqual([]);
		expect(screen.getByTestId('h-vat-code-others').textContent?.trim()).toBe('Masquer les autres codes');
		expect(screen.getByTestId('h-vat-code-option-TVA')).toBeTruthy();
		// Le premier code déplié : le premier des ventes (ordre reçu).
		expect(designee()).toBe(`h-vat-code-opt-${JEU.find((c) => c.kind === 'sale')!.id}`);
		// Replier par la souris : désignée, repliée, toujours rien de choisi.
		await fireEvent.mouseDown(screen.getByTestId('h-vat-code-others'));
		expect(screen.queryByTestId('h-vat-code-option-TVA')).toBeNull();
		expect(designee()).toBe('h-vat-code-opt-others');
		expect(choix()).toEqual([]);
	});

	it('valeur courante parmi les autres : dépliées d’office', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense', initial: id('SUBV') });
		await fireEvent.click(champ());
		expect(screen.getByTestId('h-vat-code-option-SUBV')).toBeTruthy();
		expect(screen.getByTestId('h-vat-code-others').textContent?.trim()).toBe('Masquer les autres codes');
	});
});

describe('VatCodeSelect — recherche dans le champ', () => {
	// Story 83-4a : « 405 » trouve aussi les acquisitions de la famille « investissements » (chiffre
	// de déduction 405), après l'impôt préalable (ordre des groupes).
	it('« 405 » : les trois IPI* et les APSETRI* ; « Aucune » retirée pendant la recherche, offerte champ vidé', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await fireEvent.click(champ());
		expect(screen.getByTestId('h-vat-code-none')).toBeTruthy();
		await fireEvent.input(champ(), { target: { value: '405' } });
		expect(screen.queryByTestId('h-vat-code-none')).toBeNull();
		const codes = optionsVisibles().filter((x) => !x.endsWith('-others'));
		expect(codes).toEqual(
			['IPI', 'IPIHEB', 'IPIRED', 'APSETRI', 'APSETRIRED'].map((c) => `h-vat-code-opt-${id(c)}`),
		);
		await fireEvent.input(champ(), { target: { value: '' } });
		expect(screen.getByTestId('h-vat-code-none')).toBeTruthy();
	});

	it('genre de vente : les IPI* sous « Autres codes… », dépliées d’office', async () => {
		render(Harness, { codes: JEU, accountType: 'Revenue' });
		await fireEvent.click(champ());
		await fireEvent.input(champ(), { target: { value: '405' } });
		expect(screen.getByTestId('h-vat-code-others').textContent?.trim()).toBe('Masquer les autres codes');
		expect(screen.getByTestId('h-vat-code-option-IPI')).toBeTruthy();
	});

	it('aucun résultat : « Aucun code ne correspond » dans la région role="status"', async () => {
		render(Harness, { codes: JEU });
		const region = document.getElementById('h-vat-code-no-match');
		expect(region?.getAttribute('role')).toBe('status');
		expect(region?.textContent?.trim()).toBe('');
		await fireEvent.click(champ());
		await fireEvent.input(champ(), { target: { value: 'zzz' } });
		expect(screen.getByTestId('h-vat-code-no-match').textContent?.trim()).toBe('Aucun code ne correspond');
		expect(champ().getAttribute('aria-describedby')).toContain('h-vat-code-no-match');
	});

	it('recherche abandonnée (texte quelconque puis sortie) : la valeur ne change pas, le texte revient (35-7)', async () => {
		render(Harness, { codes: JEU, initial: id('IPI') });
		await fireEvent.click(champ());
		await fireEvent.input(champ(), { target: { value: 'export' } });
		await fireEvent.blur(champ());
		expect(etat()).toBe(String(id('IPI')));
		expect(champ().value).toMatch(/\(IPI · 405\)$/);
		await fireEvent.click(champ());
		await fireEvent.input(champ(), { target: { value: '' } });
		await fireEvent.blur(champ());
		expect(etat()).toBe(String(id('IPI')));
		expect(choix()).toEqual([]);
	});

	it('Entrée après une recherche : choisit le code désigné (le premier trouvé, désigné à la vue)', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await fireEvent.click(champ());
		await fireEvent.input(champ(), { target: { value: 'ipired' } });
		expect(designee()).toBe(`h-vat-code-opt-${id('IPIRED')}`);
		await touche('Enter');
		expect(etat()).toBe(String(id('IPIRED')));
	});
});

describe('VatCodeSelect — valeurs gardées, libellé, désactivé', () => {
	it('valeur enregistrée inactive : marquée, gardée après le choix d’un autre code', async () => {
		const liste = JEU.map((c) => (c.code === 'IPM' ? { ...c, active: false } : c));
		render(Harness, { codes: liste, accountType: 'Expense', stored: id('IPM'), initial: id('IPM') });
		expect(champ().value).toMatch(/\(IPM · 400\) \(inactif\)$/);
		await fireEvent.click(champ());
		expect(screen.getByTestId('h-vat-code-option-IPM').textContent).toMatch(/\(inactif\)/);
		await fireEvent.mouseDown(screen.getByTestId('h-vat-code-option-IPI'));
		await fireEvent.click(champ());
		// Toujours offerte, et re-choisissable.
		await fireEvent.mouseDown(screen.getByTestId('h-vat-code-option-IPM'));
		expect(etat()).toBe(String(id('IPM')));
	});

	it('le libellé se recalcule à un changement de `codes` (date) ; la valeur reste', async () => {
		const r = render(Harness, { codes: JEU, initial: id('TVA') });
		expect(champ().value).toBe('Ventes au taux normal, 8,1 % (TVA · 303)');
		await r.rerender({ codes: aLaDate(jeuSuisse(), '2023-06-01') });
		await tick();
		expect(champ().value).toBe('Ventes au taux normal, 7,7 % (TVA · 302)');
		expect(etat()).toBe(String(id('TVA')));
	});

	it('`disabled` et `hint` : champ désactivé, phrase reliée par aria-describedby, aucune ouverture', async () => {
		render(Harness, { codes: JEU, disabled: true, hint: 'Un compte de TVA ne porte pas de code TVA par défaut.' });
		expect(champ().disabled).toBe(true);
		const h = screen.getByTestId('h-vat-code-hint');
		expect(h.id).toBe('h-vat-code-hint');
		expect(h.textContent?.trim()).toBe('Un compte de TVA ne porte pas de code TVA par défaut.');
		expect(champ().getAttribute('aria-describedby')).toContain('h-vat-code-hint');
		await touche('ArrowDown');
		expect(listbox()).toBeNull();
	});

	it('provenance « account » : « Selon compte : … » ; la valeur liée reste l’identifiant', () => {
		render(Harness, { codes: JEU, initial: id('IPI'), provenance: 'account' });
		expect(champ().value).toMatch(/^Selon compte : Impôt préalable/);
		expect(etat()).toBe(String(id('IPI')));
	});
});

describe('VatCodeSelect — dans le dialogue de l’application (M-2, L-4, L-9)', () => {
	it('Échap liste ouverte : la liste se ferme, le dialogue reste ; liste fermée : le dialogue se ferme', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense', dansUnDialogue: true });
		await screen.findByTestId('h-dialog');
		await touche('ArrowDown');
		expect(listbox()).not.toBeNull();
		await touche('Escape');
		expect(listbox()).toBeNull();
		await tick();
		expect(screen.getByTestId('h-dialog-open').textContent).toBe('true');
		expect(screen.queryByTestId('h-dialog')).not.toBeNull();
		await touche('Escape');
		await waitFor(() => expect(screen.getByTestId('h-dialog-open').textContent).toBe('false'));
	});

	it('choix d’une option à la souris dans le dialogue ; la liste est en place (dans le dialogue)', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense', dansUnDialogue: true });
		const dialogue = await screen.findByTestId('h-dialog');
		await fireEvent.click(champ());
		expect(dialogue.contains(listbox())).toBe(true);
		await fireEvent.mouseDown(screen.getByTestId('h-vat-code-option-IPIHEB'));
		expect(etat()).toBe(String(id('IPIHEB')));
		expect(screen.getByTestId('h-dialog-open').textContent).toBe('true');
	});
});

describe('VatCodeSelect — revue P1 (L-1, L-3)', () => {
	it('L-1 : un clic sur un en-tête de genre ne retire pas le focus (mousedown écarté), la liste reste', async () => {
		render(Harness, { codes: JEU, accountType: 'Expense' });
		await fireEvent.click(champ());
		const entete = document.querySelector('#h-vat-code-listbox [role="group"] > div[aria-hidden="true"]') as HTMLElement;
		expect(entete).not.toBeNull();
		// `fireEvent` rend `false` quand le gestionnaire a appelé `preventDefault()`.
		expect(await fireEvent.mouseDown(entete)).toBe(false);
		expect(listbox()).not.toBeNull();
	});

	it('L-3 : la désignation suit son entrée quand la liste change, et retombe à -1 si elle disparaît', async () => {
		const r = render(Harness, { codes: JEU, accountType: 'Expense' });
		await touche('ArrowDown');
		await touche('ArrowDown');
		await touche('ArrowDown');
		const troisieme = designee();
		const deuxieme = optionsVisibles()[1];
		expect(troisieme).toBe(optionsVisibles()[2]);
		// Le code de la deuxième option disparaît de la liste : la désignée reste la même entrée.
		await r.rerender({ codes: JEU.filter((c) => `h-vat-code-opt-${c.id}` !== deuxieme) });
		await tick();
		expect(designee()).toBe(troisieme);
		// Puis la désignée elle-même disparaît : plus rien n'est désigné (Entrée ne choisit rien).
		await r.rerender({ codes: JEU.filter((c) => `h-vat-code-opt-${c.id}` !== troisieme && `h-vat-code-opt-${c.id}` !== deuxieme) });
		await tick();
		expect(designee()).toBeNull();
	});
});

// Story 86-2 (AC-11, C-2-4, test A4, M11) — le sélecteur lit l'activité d'un code dans le magasin
// des activités, seulement si un code en porte une ; il montre le taux légal de la catégorie à la
// date, jamais le taux net de l'année (le magasin n'en porte aucun, et `listNetRates` n'est pas lu).
describe('Story 86-2 — code d’activité au sélecteur', () => {
	const ACT = {
		...par(JEU, 'TVA'),
		id: 77,
		code: 'XYZ',
		label: 'Ventes — Conseil',
		methods: ['net_tax_rate' as const, 'flat_rate' as const],
		activityId: 123,
		atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
	};

	beforeEach(() => {
		reinitialiserActivites();
		vi.clearAllMocks();
		activitesApi.listVatActivities.mockResolvedValue([
			{
				id: 123,
				activityNumber: '123',
				label: 'Conseil',
				active: true,
				inUse: true,
				version: 1,
				createdAt: '2026-01-01T00:00:00',
				updatedAt: '2026-01-01T00:00:00',
			},
		]);
		activitesApi.listNetRates.mockResolvedValue([{ year: 2026, rate: '6.20', method: 'net_tax_rate', warnings: [] }]);
	});

	it('A4 : « act. 123 », taux légal « 8,1 % », jamais « 6,2 », listNetRates jamais appelé (M11)', async () => {
		render(Harness, { codes: [...JEU, ACT], initial: 77, method: 'net_tax_rate' });
		await waitFor(() => expect(champ().value).toContain('act. 123'));
		await tick();
		await new Promise((r) => setTimeout(r, 0));
		expect(champ().value).toContain('8,1 %');
		expect(champ().value).not.toContain('6,2');
		expect(activitesApi.listNetRates).not.toHaveBeenCalled();
		expect(activitesApi.listVatActivities).toHaveBeenCalledTimes(1);
	});

	// Revue de code P1 (L6) : un échec du chargement des activités se signale sous le champ.
	it('chargement des activités en échec : signal sous le champ', async () => {
		activitesApi.listVatActivities.mockRejectedValue({ code: 'X', status: 500, message: 'panne' });
		render(Harness, { codes: [...JEU, ACT], initial: 77, method: 'net_tax_rate' });
		await waitFor(() => expect(screen.getByTestId('h-vat-code-activity-unloaded').textContent).toContain('non chargée'));
		// Revue de code P2 (L2) : le signal est relié au champ.
		expect(champ().getAttribute('aria-describedby')).toContain('h-vat-code-activity-unloaded');
	});

	// Revue de code P2 (L1) : une relecture échouée après un chargement réussi ne fait pas dire au
	// champ que les codes s'affichent sans leur activité — ils l'affichent.
	it('relecture échouée, activités déjà connues : aucun signal', async () => {
		await ActivitesDeLaSociete.charger();
		activitesApi.listVatActivities.mockRejectedValueOnce({ code: 'X', status: 500, message: 'panne' });
		await ActivitesDeLaSociete.recharger().catch(() => {});
		expect(ActivitesDeLaSociete.enEchec()).toBe(true);
		render(Harness, { codes: [...JEU, ACT], initial: 77, method: 'net_tax_rate' });
		await waitFor(() => expect(champ().value).toContain('act. 123'));
		expect(screen.queryByTestId('h-vat-code-activity-unloaded')).toBeNull();
	});

	it('aucun code d’activité dans la liste : le magasin n’est pas lu', async () => {
		render(Harness, { codes: JEU, initial: id('IPI') });
		await tick();
		await new Promise((r) => setTimeout(r, 0));
		expect(activitesApi.listVatActivities).not.toHaveBeenCalled();
	});
});
