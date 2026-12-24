import { describe, it, expect, vi, beforeEach } from 'vitest';

const { gotoMock } = vi.hoisted(() => ({ gotoMock: vi.fn() }));
vi.mock('$app/navigation', () => ({ goto: gotoMock }));

import { openFromRow } from './open-from-row';

function clic(cible: Element): MouseEvent {
	const e = new MouseEvent('click', { bubbles: true });
	Object.defineProperty(e, 'target', { value: cible });
	return e;
}

describe('openFromRow', () => {
	beforeEach(() => gotoMock.mockClear());

	it('un clic sur la cellule ouvre le détail', () => {
		openFromRow(clic(document.createElement('td')), '/x/1');
		expect(gotoMock).toHaveBeenCalledTimes(1);
		expect(gotoMock).toHaveBeenCalledWith('/x/1');
	});

	it('un clic sur un lien ou un bouton de la ligne (ou dedans) ne navigue pas', () => {
		const a = document.createElement('a');
		const icone = document.createElement('svg');
		a.appendChild(icone);
		openFromRow(clic(a), '/x/1');
		openFromRow(clic(icone), '/x/1');
		openFromRow(clic(document.createElement('button')), '/x/1');
		expect(gotoMock).not.toHaveBeenCalled();
	});
});
