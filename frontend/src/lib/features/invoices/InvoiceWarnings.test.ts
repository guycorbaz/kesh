/**
 * Story 86-4b (AC-4, règle VO7) — le bandeau des avertissements d'un document : le taux net manquant
 * se rend par morceaux, les trois noms du chemin liés pour l'Administrateur, « demandez à
 * l'administrateur… » sans lien pour un autre rôle. Le rôle est lu par le bandeau : retirer le
 * quatrième argument (`peutAllerAuxActivites`) fait rougir le cas Administrateur.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
}));
const auth = vi.hoisted(() => ({ role: 'Admin' }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return { role: auth.role, username: 'u', userId: '1' };
		},
	},
}));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({ listVatActivities: vi.fn(async () => []) }));

import InvoiceWarnings from './InvoiceWarnings.svelte';

const MANQUANT = { code: 'VAT_NET_RATE_MISSING', line: 1, group: 1, activityId: 4, year: 2027 };

afterEach(() => cleanup());

describe('InvoiceWarnings — taux net, règle VO7', () => {
	it('Administrateur : chemin à trois liens, aucun « demandez »', () => {
		auth.role = 'Admin';
		const r = render(InvoiceWarnings, { props: { warnings: [MANQUANT] } });
		const li = r.getByTestId('invoice-warning-VAT_NET_RATE_MISSING');
		const liens = [...li.querySelectorAll('a')].map((a) => a.getAttribute('href'));
		expect(liens).toEqual(['/settings', '/settings/vat', '/settings/vat#vat-activities']);
		expect(li.textContent).toContain('Ligne 1');
		expect(li.textContent).not.toContain('demandez');
	});

	it('Comptable : « demandez à l’administrateur… », aucun lien de chemin', () => {
		auth.role = 'Comptable';
		const r = render(InvoiceWarnings, { props: { warnings: [MANQUANT] } });
		const li = r.getByTestId('invoice-warning-VAT_NET_RATE_MISSING');
		expect(li.querySelectorAll('a')).toHaveLength(0);
		expect(li.textContent).toContain('demandez à l’administrateur');
	});

	it('un avertissement d’un autre code garde sa phrase, sans lien', () => {
		auth.role = 'Admin';
		const r = render(InvoiceWarnings, {
			props: { warnings: [{ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'expense_nature_account' } }] },
		});
		const li = r.getByTestId('invoice-warning-VAT_DOCUMENT_NOT_CODED');
		expect(li.textContent).toContain('Le compte de nature est un compte de charge');
		expect(li.querySelectorAll('a')).toHaveLength(0);
	});
});

describe('InvoiceWarnings — statut TVA à confirmer (87-8)', () => {
	it.each([
		['Admin', false],
		['Comptable', true],
	])('%s : renvoi à l’administrateur = %s', (role, attendu) => {
		auth.role = role;
		const r = render(InvoiceWarnings, {
			props: { warnings: [{ code: 'VAT_STATUS_TO_CONFIRM', details: { reason: 'year_not_set', year: 2026 } }] },
		});
		const phrase = r.queryByTestId('invoice-warning-vat-ask-admin');
		expect(phrase?.textContent ?? null).toBe(
			attendu ? "Vous n'avez pas accès à ces réglages : demandez à votre administrateur." : null,
		);
	});
});
