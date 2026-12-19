// Story 110-7 (#1011, #997) — l'avis d'un conflit de version se lit champ par champ : la région vive
// du bloc nomme chaque champ avec sa valeur, et chaque ligne sous un champ porte l'identifiant
// que `aria-describedby` désigne.
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args[k])) : fallback,
}));

import CompanyConflictNotice from './CompanyConflictNotice.svelte';
import { conflictLineId, type CompanyConflictNoticeState } from './company-conflict';

afterEach(() => cleanup());

const AVIS: CompanyConflictNoticeState = {
	changed: ['street'],
	merged: ['postalCode'],
	stored: { street: 'Avenue Neuve', postalCode: '1004' },
};
const LABELS = { street: 'Rue', postalCode: 'NPA' };
const TESTID = 'settings-company-address-conflict';

describe('CompanyConflictNotice — région vive du bloc (#1011)', () => {
	it('(a) elle nomme chaque champ avec sa valeur : le conflit et le champ repris', () => {
		const { getByTestId } = render(CompanyConflictNotice, { notice: AVIS, testid: TESTID, labels: LABELS });
		const region = getByTestId(`${TESTID}-notice`).closest('[role="status"]') as HTMLElement;
		expect(region.textContent).toContain('Rue — enregistré entre-temps : Avenue Neuve');
		expect(region.textContent).toContain('NPA — repris de l’enregistrement entre-temps : 1004');
	});

	it('sans avis : la région vive existe, vide', () => {
		const { container } = render(CompanyConflictNotice, { notice: null, testid: TESTID, labels: LABELS });
		const region = container.querySelector('[role="status"]') as HTMLElement;
		expect(region).not.toBeNull();
		expect(region.textContent?.trim()).toBe('');
	});
});

describe('CompanyConflictNotice — la ligne d’un champ porte son identifiant (#997)', () => {
	it('(b) « enregistré entre-temps » comme « repris »', () => {
		const a = render(CompanyConflictNotice, { notice: AVIS, testid: TESTID, field: 'street' });
		expect(a.getByTestId(`${TESTID}-changed-street`).id).toBe(conflictLineId(TESTID, 'street'));
		cleanup();
		const b = render(CompanyConflictNotice, { notice: AVIS, testid: TESTID, field: 'postalCode' });
		expect(b.getByTestId(`${TESTID}-merged-postal-code`).id).toBe(conflictLineId(TESTID, 'postalCode'));
	});
});
