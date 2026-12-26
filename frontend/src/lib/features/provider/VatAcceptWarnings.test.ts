// Story 86-3 (AC-14, règle VO7 ; correctif de la revue d'intégration, MEDIUM-1) — le compte rendu
// d'une acceptation (prestataire, rapprochement) : le taux net manquant donne à l'Administrateur
// le chemin *Paramètres → TVA → Activités*, ses trois noms liés ; un Comptable lit « demandez à
// l'administrateur… », sans lien. Le lien vers l'écriture reste dans les deux cas.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/svelte';

const { auth } = vi.hoisted(() => ({
	auth: { currentUser: { role: 'Admin' } as { role: string } | null },
}));

vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

import VatAcceptWarnings from './VatAcceptWarnings.svelte';

const MANQUANT = {
	warning: { code: 'VAT_NET_RATE_MISSING', line: 2, group: 1, activityId: 7, year: 2026 },
	journalEntryId: 42,
};

function rendre() {
	render(VatAcceptWarnings, { props: { warnings: [MANQUANT], testId: 'provider' } });
	return screen.getByTestId('provider-accept-warning');
}

describe('VatAcceptWarnings — taux net manquant (règle VO7)', () => {
	beforeEach(() => {
		auth.currentUser = { role: 'Admin' };
	});

	it('Administrateur : le chemin du menu, ses trois noms liés, sans « demandez… »', () => {
		const avis = rendre();
		expect(avis.textContent).toContain('à saisir sous Paramètres → TVA → Activités');
		expect(avis.textContent).not.toContain('demandez à l’administrateur');
		const liens = screen.getAllByTestId('provider-accept-warning-path-link');
		expect(liens.map((a) => [a.textContent, a.getAttribute('href')])).toEqual([
			['Paramètres', '/settings'],
			['TVA', '/settings/vat'],
			['Activités', '/settings/vat#vat-activities'],
		]);
		expect(avis.querySelector('a[href="/journal-entries/42"]')).not.toBeNull();
	});

	it('Comptable : « demandez à l’administrateur… », sans chemin ni lien vers les réglages', () => {
		auth.currentUser = { role: 'Comptable' };
		const avis = rendre();
		expect(avis.textContent).toContain('demandez à l’administrateur de saisir le taux net de l’activité');
		expect(avis.textContent).not.toContain('Paramètres');
		expect(screen.queryAllByTestId('provider-accept-warning-path-link')).toHaveLength(0);
		expect(avis.querySelector('a[href="/journal-entries/42"]')).not.toBeNull();
	});

	it('un autre code : le texte de la table, sans lien de chemin', () => {
		render(VatAcceptWarnings, {
			props: {
				warnings: [{ warning: { code: 'VAT_PURCHASE_CODE_ON_REVENUE', line: 1, group: 1 }, journalEntryId: null }],
				testId: 'provider',
			},
		});
		expect(screen.getByTestId('provider-accept-warning').textContent).toContain(
			'Ligne 1 : un code d’achat ou d’acquisition sur un compte de produit',
		);
		expect(screen.queryAllByTestId('provider-accept-warning-path-link')).toHaveLength(0);
	});
});
