// #1414 — le bandeau « base indisponible » ne promet aucun réessai : une écriture
// (POST, PUT, PATCH, DELETE) n'est jamais renvoyée, et le bandeau reste allumé après
// l'abandon d'une lecture (`api-client.ts`, `fetchWithRetry`). Il invite à vérifier
// l'état de la dernière opération. Ce test lit le REPLI (catalogue absent) : l'égalité
// repli = catalogue fr-CH se contrôle par grep à la livraison (aucune garde ne la tient).

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';
import { flushSync } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import DegradedBanner from './DegradedBanner.svelte';
import { apiHealth } from '$lib/shared/utils/api-health.svelte';

afterEach(() => {
	apiHealth.clearDegraded();
	cleanup();
});

describe('DegradedBanner (#1414)', () => {
	it('dit de vérifier la dernière opération, sans promettre de réessai (mutation : ancien repli remis)', () => {
		const { getByTestId } = render(DegradedBanner);
		flushSync(() => apiHealth.setDegraded());
		const texte = getByTestId('degraded-banner').textContent ?? '';
		expect(texte).toContain('Base de données temporairement indisponible');
		expect(texte).toContain('Vérifiez l’état de votre dernière opération avant de recommencer');
		expect(texte).not.toMatch(/réessai/i);
	});

	it('hors état dégradé : aucun bandeau', () => {
		const { queryByTestId } = render(DegradedBanner);
		expect(queryByTestId('degraded-banner')).toBeNull();
	});
});
