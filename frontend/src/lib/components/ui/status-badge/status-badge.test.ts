/**
 * Story 98-1 (#1970) — la pastille d'état commune : sa forme, ses cinq tons, leur contraste
 * (AC1, AC3, AC4), et la garde des deux listes qui l'emploient (AC8).
 *
 * Le contraste se calcule depuis les valeurs LUES dans `app.css`, par les aides de
 * `tests/e2e/helpers/` : changer une couleur sans la mesurer fait rougir ce fichier.
 *
 * La garde AC8 analyse le source des deux pages par `svelte/compiler` et exige que la liste
 * des écarts soit VIDE. Elle ne vise que la pastille d'état et la cellule du total : les
 * numéros de la page fournisseurs gardent leur `font-mono`. Ce qu'elle ne voit pas : une
 * pastille dont les classes viendraient d'une variable du script (l'inventaire
 * `pastilles-inventory.test.ts` a la même limite).
 */
import { afterEach, describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { cleanup, render } from '@testing-library/svelte';
import { STATUS_TONE_CLASSES, StatusBadge, type StatusTone } from './index';
import { ecartsDeLaListe, type ListeGardee } from './pastilles.test-helper';
import { contrastRatio } from '../../../../../tests/e2e/helpers/contrast';
import { blocTheme, jetonDans } from '../../../../../tests/e2e/helpers/theme';

afterEach(() => cleanup());

const TONS: StatusTone[] = ['neutral', 'info', 'success', 'warning', 'danger'];
const THEME = blocTheme(readFileSync('src/app.css', 'utf8'));
const SEUIL_AA = 4.5;

function rendre(tone: StatusTone, label = 'Validée', props: Record<string, unknown> = {}) {
	const { container } = render(StatusBadge, { props: { tone, label, ...props } });
	return container.querySelector('span') as HTMLElement;
}

describe('StatusBadge — la forme et les tons (AC1, AC3)', () => {
	it('la table compte exactement les cinq tons', () => {
		expect(Object.keys(STATUS_TONE_CLASSES).sort()).toEqual([...TONS].sort());
	});

	it.each(TONS)('%s : le fond et le texte de son ton, et d’aucun autre', (ton) => {
		const couleurs = [...rendre(ton).classList].filter((c) => c.includes('badge-'));
		expect(couleurs.sort()).toEqual([`bg-badge-${ton}`, `text-badge-${ton}-text`].sort());
	});

	it('la même forme pour tous : ronde, 12 px, graisse moyenne, une seule ligne', () => {
		const formes = TONS.map((t) =>
			[...rendre(t).classList].filter((c) => !c.includes('badge-')).join(' '),
		);
		expect(new Set(formes).size).toBe(1);
		expect(formes[0].split(' ')).toEqual(
			expect.arrayContaining([
				'inline-flex',
				'items-center',
				'rounded-full',
				'px-2',
				'py-0.5',
				'text-xs',
				'font-medium',
				'whitespace-nowrap',
			]),
		);
	});

	it('le mot est écrit, sans blanc ajouté', () => {
		expect(rendre('info', 'Teilweise bezahlt').textContent).toBe('Teilweise bezahlt');
	});

	it('transmet data-testid et data-status ; une classe reçue ne change pas la forme', () => {
		const el = rendre('danger', 'Annulée', {
			'data-testid': 'x',
			'data-status': 'cancelled',
			class: 'rounded-none',
		});
		expect(el.getAttribute('data-testid')).toBe('x');
		expect(el.getAttribute('data-status')).toBe('cancelled');
		expect([...el.classList]).toContain('rounded-full');
		expect([...el.classList]).not.toContain('rounded-none');
	});
});

describe('StatusBadge — les couleurs d’app.css (AC4)', () => {
	it.each(TONS)('%s : fond et texte définis, contraste d’au moins 4,5:1', (ton) => {
		const fond = jetonDans(`badge-${ton}`, THEME);
		const texte = jetonDans(`badge-${ton}-text`, THEME);
		expect(fond, `--color-badge-${ton}`).toBeDefined();
		expect(texte, `--color-badge-${ton}-text`).toBeDefined();
		expect(contrastRatio(texte!, fond!)).toBeGreaterThanOrEqual(SEUIL_AA);
	});

	// Story 98-2 (C-6) : l'ancien fond (#fef3c7) se confondait avec la ligne « en retard » de l'Échéancier (1,00:1).
	it('warning : un fond plus soutenu que la ligne teintée de l’Échéancier', () => {
		expect(jetonDans('badge-warning', THEME)).toBe('#fde68a');
	});

	it('sonde : le calcul refuse une paire connue trop pâle (#16a34a sur blanc)', () => {
		expect(contrastRatio('#16a34a', '#ffffff')).toBeLessThan(SEUIL_AA);
	});
});

const FACTURES: ListeGardee = {
	fichier: 'src/routes/(app)/invoices/+page.svelte',
	ton: 'invoiceStatusTone(inv.status)',
	libelle: 'statusLabel(inv.status)',
	celluleTotal: 'invoice-row-total',
};
const FOURNISSEURS: ListeGardee = {
	fichier: 'src/routes/(app)/supplier-invoices/+page.svelte',
	ton: 'supplierInvoiceStatusTone(inv.status)',
	libelle: 'supplierInvoiceStatusLabel(inv.status)',
	celluleTotal: 'supplier-invoice-row-total',
};

describe('AC8 — les deux listes passent par les composants', () => {
	it.each([FACTURES, FOURNISSEURS])('$fichier : aucun écart', (liste) => {
		expect(ecartsDeLaListe(readFileSync(liste.fichier, 'utf8'), liste)).toEqual([]);
	});

	/** Une page conforme, réduite à ce que la garde lit. */
	const conforme = `<table><tbody>
		<tr><td class="font-mono">{inv.internalNumber}</td>
		<td><StatusBadge tone={invoiceStatusTone(inv.status)} label={statusLabel(inv.status)} /></td>
		<td class="py-2 text-right" data-testid="invoice-row-total"><Amount value={f(inv.totalTtc)} /></td></tr>
	</tbody></table>`;

	it('sonde : une page conforme, numéros en font-mono compris, ne rend rien', () => {
		expect(ecartsDeLaListe(conforme, FACTURES)).toEqual([]);
	});

	it('sonde : l’ancien balisage des Factures rend ses quatre écarts', () => {
		const ancien = `<table><tbody><tr>
			<td><span class="inline-flex flex-wrap items-center gap-1.5">{statusLabel(inv.status)}</span></td>
			<td class="py-2 pr-2 text-right font-mono" data-testid="invoice-row-total">
				{formatInvoiceTotal(inv.totalTtc)}
			</td></tr></tbody></table>`;
		expect(ecartsDeLaListe(ancien, FACTURES)).toEqual([
			'état sans StatusBadge',
			'état écrit hors de StatusBadge',
			'total en font-mono',
			'total sans Amount',
		]);
	});

	it('sonde : l’ancienne pastille carrée des fournisseurs est relevée, même à côté du composant', () => {
		const double = conforme.replace(
			'</td></tr>',
			'</td><td><span class="inline-block rounded border px-2 py-0.5 text-xs {badgeClass(x)}">{y}</span></td></tr>',
		);
		expect(ecartsDeLaListe(double, FACTURES)).toEqual(['pastille faite à la main']);
	});

	it('sonde : un total non aligné à droite, ou une cellule disparue, est relevé', () => {
		expect(ecartsDeLaListe(conforme.replace(' text-right', ''), FACTURES)).toEqual([
			'total non aligné à droite',
		]);
		expect(ecartsDeLaListe(conforme.replace('invoice-row-total', 'x'), FACTURES)).toEqual([
			'cellule du total introuvable',
		]);
	});
});
