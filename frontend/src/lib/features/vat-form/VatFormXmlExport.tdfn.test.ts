// Story 86-5b (AC-10, M4) — la raison du bouton XML inactif suit la cause : le taux net manquant
// seul a sa phrase ; toute autre cause garde la raison d'avant.
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import { formulaireTdfn } from './vat-form.test-helper';

vi.mock('./vat-xml.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('./vat-xml.api')>()),
	downloadVatXml: vi.fn(),
}));

import VatFormXmlExport from './VatFormXmlExport.svelte';

const manquant = { code: 'VAT_NET_RATE_MISSING', lineId: 24, activityId: 9, blocking: true };
const nonServie = { code: 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD', lineId: 25, blocking: true };

function rendre(warnings: { code: string; lineId: number; blocking: boolean }[]) {
	render(VatFormXmlExport, { year: 2025, period: 1, form: formulaireTdfn({ warnings }), onShowUncounted: vi.fn() });
}

describe('VatFormXmlExport — taux net manquant (Story 86-5b)', () => {
	it('taux net manquant seul : bouton inactif, raison du taux net', () => {
		rendre([manquant]);
		expect((screen.getByTestId('vat-form-export-xml') as HTMLButtonElement).disabled).toBe(true);
		expect(screen.getByTestId('vat-form-xml-blocked-reason').textContent).toBe(
			'Le taux net d’une activité manque pour l’année : le fichier XML ne peut pas être produit.',
		);
	});

	it('une autre cause (seule ou avec le taux net) : la raison d’avant', () => {
		rendre([manquant, nonServie]);
		expect(screen.getByTestId('vat-form-xml-blocked-reason').textContent).toContain('lignes non comptées');
	});
});
