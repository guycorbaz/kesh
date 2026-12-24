// Story 106-5 (#1369, T4) — `getProject(id)` lit `GET /api/v1/projects/{id}` : la relecture d'un
// compte analytique après un conflit de version se fait par son identifiant, indépendamment du
// filtre « archivés » de la liste.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { apiClient } from '$lib/shared/utils/api-client';
import { getProject } from './projects.api';

afterEach(() => vi.restoreAllMocks());

describe('projects.api — getProject (Story 106-5)', () => {
	it('appelle GET /api/v1/projects/{id}', async () => {
		const project = { id: 7, version: 3 };
		const spy = vi.spyOn(apiClient, 'get').mockResolvedValue(project);
		await expect(getProject(7)).resolves.toBe(project);
		expect(spy).toHaveBeenCalledTimes(1);
		expect(spy).toHaveBeenCalledWith('/api/v1/projects/7', { retry: false });
	});
});
