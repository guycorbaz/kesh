/**
 * Story 82-2b (AC-1) — client du geste « attributs de ligne » : la route `PATCH` de 82-2a,
 * le corps tel quel (ni champ ajouté ni champ retiré), la réponse rendue.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const patch = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: {
		get: vi.fn(),
		post: vi.fn(),
		put: vi.fn(),
		delete: vi.fn(),
		patch: (...a: unknown[]) => patch(...a),
	},
}));

import { patchLineAttributes } from './journal-entries.api';
import type { LineAttributesRequest } from './journal-entries.types';

describe('patchLineAttributes (82-2b, AC-1)', () => {
	beforeEach(() => patch.mockReset());

	it('envoie le corps tel quel à la route PATCH de l’écriture et rend la réponse', async () => {
		const body: LineAttributesRequest = {
			version: 3,
			lines: [{ lineId: 812, vat: { codeId: 14, role: 'base', group: 1 } }, { lineId: 813, projectId: null }],
		};
		patch.mockResolvedValue({ id: 42, version: 4 });
		const r = await patchLineAttributes(42, body);
		expect(patch).toHaveBeenCalledWith('/api/v1/journal-entries/42/line-attributes', body);
		expect(r).toEqual({ id: 42, version: 4 });
	});
});
