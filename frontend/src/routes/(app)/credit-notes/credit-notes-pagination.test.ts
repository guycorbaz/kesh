/**
 * Story 119-3 (#2136) : la liste des avoirs se parcourt en entier, par pages de cinquante. Elle
 * s'arrêtait au centième avoir sans le dire.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
const listMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/credit-notes/credit-notes.api', () => ({
	listCreditNotes: (q: unknown) => listMock(q)
}));

import Page from './+page.svelte';

/** Une page du serveur, réduite à son premier avoir. */
const lot = (premier: number, total = 120) => ({
	items: [
		{
			id: premier,
			contactId: 1,
			invoiceId: 5,
			creditNoteNumber: `AV-${premier}`,
			status: 'issued',
			date: '2026-03-02',
			totalAmount: '1000.00',
			totalTtc: '1081.00'
		}
	],
	total,
	offset: premier - 1,
	limit: 50
});
const tid = (id: string) => document.querySelector<HTMLButtonElement>(`[data-testid="${id}"]`);
const texte = () => document.body.textContent ?? '';
function retenir() {
	let livrer!: (v: unknown) => void;
	let refuser!: (e: unknown) => void;
	listMock.mockReturnValueOnce(new Promise((ok, ko) => ((livrer = ok), (refuser = ko))));
	return { livrer: (v: unknown) => livrer(v), refuser: (e: unknown) => refuser(e) };
}
async function ouvrir(total = 120) {
	listMock.mockResolvedValueOnce(lot(1, total));
	render(Page);
	await waitFor(() => expect(texte()).toContain('AV-1'));
}

beforeEach(() => listMock.mockReset());
afterEach(() => cleanup());

describe('avoirs — pages de cinquante (119-3, #2136)', () => {
	// MUTATION : `limit: 100` remis ; `offset` oublié ; `total` ignoré.
	it('120 avoirs : 1–50, Suivant demande la page 2, la dernière page éteint Suivant', async () => {
		await ouvrir();
		expect(texte()).toContain('1–50 sur 120');
		expect(listMock).toHaveBeenLastCalledWith({ limit: 50, offset: 0 });
		expect(tid('credit-notes-count')?.textContent).toBe('120 avoirs');
		listMock.mockResolvedValueOnce(lot(51));
		await fireEvent.click(tid('credit-notes-next')!);
		expect(listMock).toHaveBeenLastCalledWith({ limit: 50, offset: 50 });
		await waitFor(() => expect(texte()).toContain('AV-51'));
		listMock.mockResolvedValueOnce(lot(101));
		await fireEvent.click(tid('credit-notes-next')!);
		await waitFor(() => expect(texte()).toContain('AV-101'));
		expect(texte()).toContain('101–120 sur 120');
		expect(tid('credit-notes-next')!.disabled).toBe(true);
	});

	it('un seul avoir : « 1 avoir », ni plage ni boutons', async () => {
		await ouvrir(1);
		expect(tid('credit-notes-count')?.textContent).toBe('1 avoir');
		expect(tid('credit-notes-next')).toBeNull();
	});

	// MUTATION : retirer le jeton de séquence (réponse, puis erreur, dépassées).
	it.each(['réponse', 'erreur'])('une %s en retard n’écrase pas la page demandée ensuite', async (sorte) => {
		await ouvrir();
		const lente = retenir();
		await fireEvent.click(tid('credit-notes-next')!);
		listMock.mockResolvedValueOnce(lot(101));
		await fireEvent.click(tid('credit-notes-next')!);
		await waitFor(() => expect(texte()).toContain('AV-101'));
		if (sorte === 'réponse') lente.livrer(lot(51));
		else lente.refuser(new Error('trop tard'));
		await new Promise((ok) => setTimeout(ok, 0));
		expect(texte()).toContain('AV-101');
		expect(tid('credit-notes-load-error')).toBeNull();
	});

	// MUTATION : « Chargement… » à la place de la liste dès que `loading` est vrai.
	it('pendant la lecture d’une page, la liste et le bouton qui a le focus restent', async () => {
		await ouvrir();
		const lente = retenir();
		const suivant = tid('credit-notes-next')!;
		suivant.focus();
		await fireEvent.click(suivant);
		expect(tid('credit-notes-table')).not.toBeNull();
		expect(document.activeElement).toBe(suivant);
		lente.livrer(lot(51));
		await waitFor(() => expect(texte()).toContain('AV-51'));
		expect(document.activeElement).toBe(suivant);
	});

	// MUTATION : *Réessayer* relit la première page.
	it('Réessayer relit la page demandée en dernier', async () => {
		await ouvrir();
		listMock.mockRejectedValueOnce(new Error('panne'));
		await fireEvent.click(tid('credit-notes-next')!);
		await waitFor(() => expect(tid('credit-notes-retry')).not.toBeNull());
		listMock.mockResolvedValueOnce(lot(51));
		await fireEvent.click(tid('credit-notes-retry')!);
		expect(listMock).toHaveBeenLastCalledWith({ limit: 50, offset: 50 });
		await waitFor(() => expect(texte()).toContain('AV-51'));
	});
});
