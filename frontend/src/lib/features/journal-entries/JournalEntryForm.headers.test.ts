// Story 94-1 (#1552) — les en-têtes du tableau des lignes suivent la marge droite des cellules :
// *Crédit* ne touche plus *Compte analytique* quand la colonne analytique est affichée.

import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: vi.fn(),
	updateJournalEntry: vi.fn()
}));
vi.mock('svelte-sonner', () => ({
	toast: { error: vi.fn(), success: vi.fn() }
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));

import JournalEntryForm from './JournalEntryForm.svelte';
import type { ProjectResponse } from '$lib/features/projects/projects.types';

function monter(projects: ProjectResponse[]) {
	render(JournalEntryForm, {
		props: {
			accounts: [],
			projects,
			accountsLoadError: false,
			onRetryAccounts: vi.fn(),
			onSuccess: vi.fn(),
			onCancel: vi.fn(),
			onStale: vi.fn()
		}
	});
}

const PROJET: ProjectResponse = {
	id: 1,
	parentId: null,
	code: 'P',
	name: 'Projet',
	description: null,
	archived: false,
	startDate: null,
	endDate: null,
	version: 1,
	createdAt: '2026-01-01T00:00:00'
};

describe('JournalEntryForm — en-têtes (Story 94-1, #1552)', () => {
	it.each<[string, ProjectResponse[]]>([
		['sans colonne analytique', []],
		['avec colonne analytique', [PROJET]]
	])('%s : les en-têtes Compte, Débit et Crédit portent pr-2', (_n, projects) => {
		monter(projects);
		for (const nom of ['Compte', 'Débit', 'Crédit']) {
			const th = screen.getAllByRole('columnheader').find((h) => h.textContent?.trim() === nom);
			expect(th, nom).toBeTruthy();
			expect(th!.classList.contains('pr-2'), nom).toBe(true);
		}
		if (projects.length > 0) {
			expect(screen.getByText('Compte analytique')).toBeTruthy();
		}
	});
});
