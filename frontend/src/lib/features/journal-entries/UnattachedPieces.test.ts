/**
 * Story 41-5 (#235, AC8 à AC10, AC16) — le bandeau « Pièces à rattacher » et le dialogue de rattachement
 * (mutations M9 à M11, M17, M18).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, f: string, a?: Record<string, string | number>) =>
		f.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(a?.[k] ?? '')),
	i18nLocale: () => 'fr-CH',
}));
const notify = vi.hoisted(() => ({
	notifySuccess: vi.fn(),
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
	notifyError: vi.fn(),
}));
vi.mock('$lib/shared/utils/notify', () => notify);
const api = vi.hoisted(() => ({
	listUnattachedPieces: vi.fn(),
	attachEntryPiece: vi.fn(),
	deleteEntryPiece: vi.fn(),
	downloadEntryPiece: vi.fn(),
}));
vi.mock('./entry-pieces.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('./entry-pieces.api')>()),
	...api,
}));
const search = vi.hoisted(() => vi.fn());
const detail = vi.hoisted(() => vi.fn());
vi.mock('./journal-entries.api', () => ({ fetchJournalEntries: search, getJournalEntry: detail }));

import UnattachedPieces from './UnattachedPieces.svelte';
import type { EntryPiece } from './entry-pieces.api';

const piece = (id: number, over: Partial<EntryPiece> = {}): EntryPiece => ({
	id,
	journalEntryId: null,
	fileName: `ticket-${id}.pdf`,
	sizeBytes: 3,
	contentType: 'application/pdf',
	sha256: 'a'.repeat(64),
	uploadedAt: '2026-03-20T09:00:00',
	formerEntry: { number: 142, date: '2026-03-15', description: 'Loyer mars' },
	...over,
});
const ecriture = (id: number) => ({ id, entryNumber: id + 100, entryDate: '2026-03-15', description: `Écriture ${id}` });
const page = (ids: number[], total = ids.length) => ({ items: ids.map(ecriture), total, offset: 0, limit: 20 });
const OK = { verdict: 'allowed', cause: null };
const non = (code: string, details: object) => ({ verdict: 'refused', cause: { code, label: null, details } });
/** Le détail d'une écriture, réduit à ses deux verdicts. */
const gels = (attachDocument: object = OK, deleteDocument: object = OK) => ({ editPermission: { attachDocument, deleteDocument } });
const err = (code: string, status: number, message = `refus ${code}`) => ({ code, status, message });
const tid = (id: string) => screen.queryByTestId(id) as HTMLElement | null;
const settle = () => new Promise((r) => setTimeout(r, 0));
function differe<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((a, b) => ((resolve = a), (reject = b)));
	return { promise, resolve, reject };
}

async function monter(pieces: EntryPiece[], canWrite = true, fallbackFocus?: () => HTMLElement) {
	api.listUnattachedPieces.mockResolvedValue(pieces);
	const r = render(UnattachedPieces, { props: { canWrite, fallbackFocus } });
	await settle();
	return r;
}

beforeEach(() => {
	search.mockResolvedValue(page([1, 2]));
	detail.mockResolvedValue(gels());
	api.attachEntryPiece.mockResolvedValue({ document: {}, duplicate: false });
	api.deleteEntryPiece.mockResolvedValue(undefined);
	api.downloadEntryPiece.mockResolvedValue(undefined);
});
afterEach(() => {
	cleanup();
	vi.resetAllMocks();
});

describe('le bandeau (AC8, AC10)', () => {
	it('rien à rattacher : absent', async () => {
		await monter([]);
		expect(tid('unattached-pieces')).toBeNull();
		expect(tid('unattached-pieces-error')).toBeNull();
	});

	it('le nombre au titre, le fichier et son origine ; cinq lignes sans défilement, six avec', async () => {
		await monter([1, 2, 3, 4, 5].map((n) => piece(n)));
		expect(tid('unattached-pieces')!.textContent).toContain('Pièces à rattacher (5)');
		expect(tid('unattached-piece-1')!.textContent).toContain('ticket-1.pdf');
		expect(tid('unattached-piece-1')!.textContent).toContain('Écriture n° 142 du 15.03.2026, « Loyer mars »');
		expect(tid('unattached-pieces-list')!.className).not.toContain('overflow-y-auto');
		cleanup();
		await monter([1, 2, 3, 4, 5, 6].map((n) => piece(n)));
		expect(tid('unattached-pieces-list')!.className).toContain('overflow-y-auto');
	});

	it('Consultation : Télécharger seul (M9)', async () => {
		await monter([piece(1)], false);
		expect(tid('unattached-piece-download-1')!.getAttribute('aria-label')).toBe('Télécharger : ticket-1.pdf');
		expect(tid('unattached-piece-attach-1')).toBeNull();
		expect(tid('unattached-piece-delete-1')).toBeNull();
	});

	it('échec : une ligne et « Réessayer », qui relit', async () => {
		api.listUnattachedPieces.mockRejectedValueOnce(err('X', 500, 'Panne.'));
		render(UnattachedPieces, { props: { canWrite: true } });
		await waitFor(() => expect(tid('unattached-pieces-error')?.textContent).toContain('Panne.'));
		api.listUnattachedPieces.mockResolvedValue([piece(1)]);
		await fireEvent.click(tid('unattached-pieces-retry')!);
		await waitFor(() => expect(tid('unattached-piece-1')).toBeTruthy());
		expect(tid('unattached-pieces-error')).toBeNull();
	});

	it('télécharger : la pièce ; un 404 le dit et relit, un autre refus le dit seulement', async () => {
		await monter([piece(1)]);
		await fireEvent.click(tid('unattached-piece-download-1')!);
		expect(api.downloadEntryPiece.mock.calls[0][0]).toMatchObject({ id: 1, fileName: 'ticket-1.pdf' });
		api.downloadEntryPiece.mockRejectedValueOnce(err('JOURNAL_ENTRY_DOCUMENT_GONE', 410));
		await fireEvent.click(tid('unattached-piece-download-1')!);
		await waitFor(() => expect(notify.notifyError).toHaveBeenCalledTimes(1));
		expect(api.listUnattachedPieces).toHaveBeenCalledTimes(1);
		api.downloadEntryPiece.mockRejectedValueOnce(err('JOURNAL_ENTRY_DOCUMENT_NOT_FOUND', 404));
		await fireEvent.click(tid('unattached-piece-download-1')!);
		await waitFor(() => expect(api.listUnattachedPieces).toHaveBeenCalledTimes(2));
	});

	it('télécharger : le focus que le navigateur retire au bouton désactivé lui revient, ou va au titre (41-6, R3)', async () => {
		// jsdom garde le focus d'un bouton désactivé, un navigateur non : le `blur` est rejoué ici.
		const retirerLeFocus = () => (document.activeElement as HTMLElement).blur();
		await monter([piece(1), piece(2)]);
		const bouton = tid('unattached-piece-download-1')!;
		api.downloadEntryPiece.mockImplementationOnce(async () => retirerLeFocus());
		bouton.focus();
		const rendre = vi.spyOn(bouton, 'focus');
		await fireEvent.click(bouton);
		await waitFor(() => expect(document.activeElement).toBe(bouton));
		expect(rendre).toHaveBeenCalledWith({ preventScroll: true });

		api.downloadEntryPiece.mockImplementationOnce(async () => {
			retirerLeFocus();
			throw err('JOURNAL_ENTRY_DOCUMENT_NOT_FOUND', 404);
		});
		api.listUnattachedPieces.mockResolvedValue([piece(2)]);
		await fireEvent.click(bouton);
		await waitFor(() => expect(tid('unattached-piece-1')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces à rattacher (1)' })));
	});

	it('télécharger : le bouton disparu pendant le téléchargement, le focus va au titre (41-6, R3)', async () => {
		await monter([piece(1), piece(2), piece(3)]);
		const enCours = differe<void>();
		api.downloadEntryPiece.mockImplementationOnce(() => {
			(document.activeElement as HTMLElement).blur();
			return enCours.promise;
		});
		const bouton = tid('unattached-piece-download-1')!;
		bouton.focus();
		await fireEvent.click(bouton);
		// Un autre téléchargement fait relire la liste, où la première pièce n'est plus.
		api.downloadEntryPiece.mockRejectedValueOnce(err('JOURNAL_ENTRY_DOCUMENT_NOT_FOUND', 404));
		api.listUnattachedPieces.mockResolvedValue([piece(3)]);
		await fireEvent.click(tid('unattached-piece-download-2')!);
		await waitFor(() => expect(tid('unattached-piece-1')).toBeNull());
		expect(document.activeElement).toBe(document.body);
		enCours.resolve();
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces à rattacher (1)' })));
	});

	it('télécharger : un focus parti ailleurs entre-temps y reste', async () => {
		await monter([piece(1), piece(2)]);
		const autre = tid('unattached-piece-download-2')!;
		api.downloadEntryPiece.mockImplementationOnce(async () => autre.focus());
		tid('unattached-piece-download-1')!.focus();
		await fireEvent.click(tid('unattached-piece-download-1')!);
		await settle();
		expect(document.activeElement).toBe(autre);
	});

	it('l’avis d’une réponse perdue s’efface au geste suivant (41-6, R4)', async () => {
		await monter([piece(1), piece(2)]);
		api.deleteEntryPiece.mockRejectedValueOnce(err('TIMEOUT', 0));
		await fireEvent.click(tid('unattached-piece-delete-1')!);
		await waitFor(() => expect(tid('entry-piece-delete-confirm')).toBeTruthy());
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(tid('entry-pieces-warning')?.textContent).toContain('« ticket-1.pdf » est peut-être effacée'));
		await waitFor(() => expect(tid('entry-piece-delete-dialog')).toBeNull());
		await fireEvent.click(tid('unattached-piece-delete-2')!);
		await waitFor(() => expect(tid('entry-piece-delete-confirm')).toBeTruthy());
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledTimes(1));
		expect(tid('entry-pieces-warning')).toBeNull();
	});

	it('réponse perdue après le départ de la page : une notification le dit (41-6, R4)', async () => {
		const { unmount } = await monter([piece(1)]);
		const lente = differe<void>();
		api.deleteEntryPiece.mockReturnValueOnce(lente.promise);
		await fireEvent.click(tid('unattached-piece-delete-1')!);
		await waitFor(() => expect(tid('entry-piece-delete-confirm')).toBeTruthy());
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		unmount();
		lente.reject(err('TIMEOUT', 0));
		await waitFor(() => expect(notify.notifyWarning).toHaveBeenCalledTimes(1));
		expect(notify.notifyWarning.mock.calls[0][0]).toContain('« ticket-1.pdf » est peut-être effacée');
		expect(api.listUnattachedPieces).toHaveBeenCalledTimes(1);
	});

	it('effacer : confirmé, puis relu', async () => {
		await monter([piece(1), piece(2)]);
		await fireEvent.click(tid('unattached-piece-delete-1')!);
		await waitFor(() => expect(tid('entry-piece-delete-dialog')!.textContent).toContain('Effacer « ticket-1.pdf » ?'));
		api.listUnattachedPieces.mockResolvedValue([piece(2)]);
		await fireEvent.click(tid('entry-piece-delete-confirm')!);
		await waitFor(() => expect(tid('unattached-piece-1')).toBeNull());
		expect(api.deleteEntryPiece).toHaveBeenCalledWith(1);
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces à rattacher (1)' })));
	});
});

describe('rattacher (AC9)', () => {
	const confirmer = () => tid('attach-piece-confirm') as HTMLButtonElement;
	async function ouvrir(p = piece(1)) {
		await monter([p, piece(9)]);
		await fireEvent.click(tid(`unattached-piece-attach-${p.id}`)!);
		await waitFor(() => expect(tid('attach-piece-dialog')).toBeTruthy());
	}

	it('dates préremplies à celle de l’ancienne écriture, recherche faite ; le fichier et son origine', async () => {
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-results')).toBeTruthy());
		expect((tid('attach-piece-date-from') as HTMLInputElement).value).toBe('15.03.2026');
		expect((tid('attach-piece-date-to') as HTMLInputElement).value).toBe('15.03.2026');
		expect(search).toHaveBeenCalledTimes(1);
		expect(search).toHaveBeenCalledWith({
			description: undefined,
			dateFrom: '2026-03-15',
			dateTo: '2026-03-15',
			limit: 20,
			offset: 0,
		});
		const texte = tid('attach-piece-dialog')!.textContent ?? '';
		expect(texte).toContain('Rattacher « ticket-1.pdf »');
		expect(texte).toContain('Écriture n° 142 du 15.03.2026');
		expect(texte).toContain('N° 101 du 15.03.2026 — Écriture 1');
	});

	it('une seule écriture trouvée : aucune n’est choisie, Rattacher inactif (M10)', async () => {
		search.mockResolvedValue(page([1]));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		expect((tid('attach-piece-entry-1') as HTMLInputElement).checked).toBe(false);
		expect(confirmer().disabled).toBe(true);
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await waitFor(() => expect(confirmer().disabled).toBe(false));
	});

	const phrase = () => tid('attach-piece-delete-refused')!;
	const CLOS = non('FISCAL_YEAR_CLOSED', { fiscalYearName: 'Exercice 2025' });
	const VERROU = non('PERIOD_LOCKED', { through: '2026-03-31' });

	it('exercice clos ou période verrouillée : la phrase et sa cause avant l’envoi, annoncées, puis rattacher passe', async () => {
		detail.mockImplementation(async (id: number) => gels(OK, id === 1 ? CLOS : VERROU));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		// La région existe avant son texte : un lecteur d'écran le lit quand il arrive.
		const region = phrase();
		expect(region.getAttribute('aria-live')).toBe('polite');
		expect(region.textContent!.trim()).toBe('');
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await waitFor(() =>
			expect(phrase().textContent!.trim()).toBe(
				'Une pièce jointe à cette écriture ne peut pas être effacée : « Exercice 2025 » est clôturé.',
			),
		);
		expect(phrase()).toBe(region);
		expect(confirmer().getAttribute('aria-describedby')).toBe(region.id);
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await waitFor(() => expect(phrase().textContent).toContain('La période est verrouillée jusqu’au 31.03.2026.'));
		expect(api.attachEntryPiece).not.toHaveBeenCalled();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(api.attachEntryPiece).toHaveBeenCalledWith(1, 2));
	});

	it('effacement permis : aucune phrase', async () => {
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await waitFor(() => expect(confirmer().disabled).toBe(false));
		expect(phrase().textContent!.trim()).toBe('');
		expect(confirmer().hasAttribute('aria-describedby')).toBe(false);
	});

	it('Rattacher attend les verdicts ; ceux d’un choix abandonné sont ignorés', async () => {
		const lente = differe<unknown>();
		const suivante = differe<unknown>();
		detail.mockReturnValueOnce(lente.promise).mockReturnValueOnce(suivante.promise);
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		await fireEvent.click(tid('attach-piece-entry-1')!);
		expect(confirmer().disabled).toBe(true);
		await fireEvent.click(tid('attach-piece-entry-2')!);
		// L'attente se dit, et se voit.
		expect(phrase().textContent!.trim()).toBe('Chargement…');
		expect(phrase().className).not.toContain('sr-only');
		lente.resolve(gels(OK, CLOS));
		await settle();
		expect(phrase().textContent!.trim()).toBe('Chargement…');
		expect(confirmer().disabled).toBe(true);
		suivante.resolve(gels(OK, VERROU));
		await waitFor(() => expect(confirmer().disabled).toBe(false));
		expect(phrase().textContent).toContain('verrouillée');
	});

	it('gel complet : la raison sur la ligne, le choix à refaire, rien n’est envoyé', async () => {
		const complet = non('ACCOUNT_FROZEN_FULL', { accountNumber: '1000', through: '2026-06-30' });
		detail.mockImplementation(async (id: number) => (id === 2 ? gels(complet, complet) : gels()));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		tid('attach-piece-entry-2')!.focus();
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await waitFor(() =>
			expect(tid('attach-piece-refused-2')!.textContent).toBe(
				'On ne peut pas joindre de pièce : Le compte 1000 est gelé complètement jusqu’au 30.06.2026.',
			),
		);
		expect(phrase().textContent!.trim()).toBe('');
		expect((tid('attach-piece-entry-2') as HTMLInputElement).checked).toBe(false);
		expect(confirmer().disabled).toBe(true);
		// Le bouton radio désactivé rend le focus à sa ligne.
		await waitFor(() => expect(document.activeElement).toBe(tid('attach-piece-row-2')));
	});

	it('gel complet lu quand le focus est déjà ailleurs : il y reste', async () => {
		const complet = non('ACCOUNT_FROZEN_FULL', { accountNumber: '1000', through: '2026-06-30' });
		const lente = differe<unknown>();
		detail.mockReturnValueOnce(lente.promise);
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		await fireEvent.click(tid('attach-piece-entry-2')!);
		// Le dialogue prend le focus après son ouverture : l'attendre, puis le déplacer.
		await waitFor(() => expect(document.activeElement).toBe(tid('attach-piece-dialog')));
		tid('attach-piece-description')!.focus();
		lente.resolve(gels(complet, complet));
		await waitFor(() => expect(tid('attach-piece-refused-2')).toBeTruthy());
		await settle();
		expect(document.activeElement).toBe(tid('attach-piece-description'));
	});

	it('verdicts illisibles : l’échec se dit et le choix est à refaire ; écriture disparue : la recherche aussi', async () => {
		detail.mockRejectedValueOnce(err('X', 500, 'Panne.'));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await waitFor(() => expect(tid('attach-piece-refusal')?.textContent).toContain('Panne.'));
		expect((tid('attach-piece-entry-1') as HTMLInputElement).checked).toBe(false);
		expect(confirmer().disabled).toBe(true);
		expect(search).toHaveBeenCalledTimes(1);
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await waitFor(() => expect(confirmer().disabled).toBe(false));
		expect(tid('attach-piece-refusal')).toBeNull();
		detail.mockRejectedValueOnce(err('NOT_FOUND', 404));
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await waitFor(() => expect(search).toHaveBeenCalledTimes(2));
		expect(tid('attach-piece-refusal')!.textContent).toContain('refus NOT_FOUND');
	});

	it('vingt et une écritures : vingt, et la phrase ; vingt : sans phrase', async () => {
		const ids = Array.from({ length: 20 }, (_, i) => i + 1);
		search.mockResolvedValue(page(ids, 21));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-results')!.querySelectorAll('li')).toHaveLength(20));
		expect(tid('attach-piece-more')!.textContent).toContain('Les 20 premières écritures sur 21');
		search.mockResolvedValue(page(ids, 20));
		await fireEvent.click(tid('attach-piece-search-submit')!);
		await waitFor(() => expect(tid('attach-piece-more')).toBeNull());
	});

	it('une recherche neuve : ses critères, et le choix à refaire ; une date illisible se dit sans chercher', async () => {
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await fireEvent.input(tid('attach-piece-date-to')!, { target: { value: '31.03.2026' } });
		await fireEvent.input(tid('attach-piece-description')!, { target: { value: ' Loyer ' } });
		await fireEvent.click(tid('attach-piece-search-submit')!);
		await waitFor(() => expect(search).toHaveBeenCalledTimes(2));
		expect(search.mock.calls[1][0]).toMatchObject({ description: 'Loyer', dateFrom: '2026-03-15', dateTo: '2026-03-31' });
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		expect(confirmer().disabled).toBe(true);
		await fireEvent.input(tid('attach-piece-date-to')!, { target: { value: 'demain' } });
		await fireEvent.click(tid('attach-piece-search-submit')!);
		await waitFor(() => expect(tid('attach-piece-dialog')!.textContent).toContain('Saisissez une date'));
		expect(search).toHaveBeenCalledTimes(2);
	});

	it('une réponse de recherche en retard est ignorée (M11)', async () => {
		const lente = differe<unknown>();
		search.mockReturnValueOnce(lente.promise);
		await ouvrir();
		search.mockResolvedValue(page([5]));
		await fireEvent.click(tid('attach-piece-search-submit')!);
		await waitFor(() => expect(tid('attach-piece-entry-5')).toBeTruthy());
		lente.resolve(page([1]));
		await settle();
		expect(tid('attach-piece-entry-5')).toBeTruthy();
		expect(tid('attach-piece-entry-1')).toBeNull();
	});

	it('recherche sans résultat, puis en échec', async () => {
		search.mockResolvedValue(page([]));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-none')).toBeTruthy());
		search.mockRejectedValue(err('X', 500, 'Panne.'));
		await fireEvent.click(tid('attach-piece-search-submit')!);
		await waitFor(() => expect(tid('attach-piece-search-error')!.textContent).toContain('Panne.'));
	});

	/** *Rattacher* s'active une fois les verdicts lus. */
	async function rattacher() {
		await waitFor(() => expect(confirmer().disabled).toBe(false));
		await fireEvent.click(confirmer());
	}
	async function choisirEtRattacher() {
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await rattacher();
	}

	it('écriture disparue : la recherche se refait, le refus reste (L-1)', async () => {
		api.attachEntryPiece.mockRejectedValue(err('NOT_FOUND', 404));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		search.mockResolvedValue(page([1]));
		await fireEvent.click(tid('attach-piece-entry-2')!);
		// Tapé, mais pas cherché : la recherche refaite garde les critères de la première.
		await fireEvent.input(tid('attach-piece-description')!, { target: { value: 'autre' } });
		await rattacher();
		await waitFor(() => expect(tid('attach-piece-refusal')?.textContent).toContain('refus NOT_FOUND'));
		await waitFor(() => expect(tid('attach-piece-entry-1')).toBeTruthy());
		expect(tid('attach-piece-entry-2')).toBeNull();
		expect(search).toHaveBeenCalledTimes(2);
		expect(search.mock.calls[1][0]).toEqual(search.mock.calls[0][0]);
		expect(confirmer().disabled).toBe(true);
	});

	it('écriture gelée : elle ne se rechoisit plus, une autre oui ; une recherche neuve la rend (L-1)', async () => {
		api.attachEntryPiece.mockRejectedValue(err('JOURNAL_ENTRY_DOCUMENT_FROZEN', 409));
		await choisirEtRattacher();
		await waitFor(() => expect(tid('attach-piece-refused-2')).toBeTruthy());
		expect(tid('attach-piece-refusal')).toBeNull();
		expect((tid('attach-piece-entry-2') as HTMLInputElement).disabled).toBe(true);
		expect((tid('attach-piece-entry-1') as HTMLInputElement).disabled).toBe(false);
		// Un deuxième essai garde la raison du premier refus sur sa ligne.
		api.attachEntryPiece.mockRejectedValue(err('FORBIDDEN', 403));
		await fireEvent.click(tid('attach-piece-entry-1')!);
		await rattacher();
		await waitFor(() => expect(tid('attach-piece-refusal')!.textContent).toContain('refus FORBIDDEN'));
		expect(tid('attach-piece-refused-2')!.textContent).toBe('refus JOURNAL_ENTRY_DOCUMENT_FROZEN');
		await fireEvent.click(tid('attach-piece-search-submit')!);
		await waitFor(() => expect((tid('attach-piece-entry-2') as HTMLInputElement | null)?.disabled).toBe(false));
	});

	it('réponse perdue, puis la pièce absente de la liste relue : le focus va au titre du bandeau (L-3)', async () => {
		api.attachEntryPiece.mockRejectedValue(err('TIMEOUT', 0));
		await ouvrir();
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		const relue = differe<unknown>();
		api.listUnattachedPieces.mockReturnValue(relue.promise);
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await rattacher();
		await waitFor(() => expect(document.activeElement).toBe(tid('unattached-piece-attach-1')));
		relue.resolve([piece(9)]);
		await waitFor(() => expect(tid('unattached-piece-1')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces à rattacher (1)' })));
	});

	it('relecture en échec après une réponse perdue : le focus ne tombe pas sur la page', async () => {
		api.attachEntryPiece.mockRejectedValue(err('TIMEOUT', 0));
		const repli = document.createElement('button');
		document.body.append(repli);
		await monter([piece(1)], true, () => repli);
		await fireEvent.click(tid('unattached-piece-attach-1')!);
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		const relue = differe<unknown>();
		api.listUnattachedPieces.mockReturnValue(relue.promise);
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await rattacher();
		await waitFor(() => expect(document.activeElement).toBe(tid('unattached-piece-attach-1')));
		relue.reject(err('X', 500));
		await waitFor(() => expect(tid('unattached-pieces-error')).toBeTruthy());
		await waitFor(() => expect(document.activeElement).toBe(repli));
		// « Réessayer » disparaît avec l'échec : même repli, le titre du bandeau revenu.
		tid('unattached-pieces-retry')!.focus();
		api.listUnattachedPieces.mockResolvedValue([piece(9)]);
		await fireEvent.click(tid('unattached-pieces-retry')!);
		await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Pièces à rattacher (1)' })));
		repli.remove();
	});

	it('un nom à marque de direction se lit dans l’ordre de ses caractères, au bandeau, aux boutons, au dialogue et dans la notification (#2284)', async () => {
		await monter([{ ...piece(1), fileName: 'a\u202Efdp.exe' }]);
		const lu = 'afdp.exe';
		expect(tid('unattached-piece-1')!.textContent).toContain(lu);
		for (const geste of ['download', 'attach', 'delete']) {
			const nom = tid(`unattached-piece-${geste}-1`)!.getAttribute('aria-label');
			expect(nom, geste).toContain(lu);
			expect(nom, geste).not.toContain('\u202E');
		}
		await fireEvent.click(tid('unattached-piece-attach-1')!);
		await waitFor(() => expect(tid('attach-piece-entry-2')).toBeTruthy());
		expect(tid('attach-piece-dialog')!.textContent).toContain(`Rattacher « ${lu} »`);
		await fireEvent.click(tid('attach-piece-entry-2')!);
		await rattacher();
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith(`Pièce rattachée : ${lu}`));
	});

	it('succès : l’écriture choisie, dialogue fermé, bandeau relu (M17)', async () => {
		await choisirEtRattacher();
		await waitFor(() => expect(api.listUnattachedPieces).toHaveBeenCalledTimes(2));
		expect(api.attachEntryPiece).toHaveBeenCalledWith(1, 2);
		expect(notify.notifySuccess).toHaveBeenCalledWith('Pièce rattachée : ticket-1.pdf');
		await waitFor(() => expect(tid('attach-piece-dialog')).toBeNull());
	});

	it('doublon : l’écran le dit', async () => {
		api.attachEntryPiece.mockResolvedValue({ document: {}, duplicate: true });
		await choisirEtRattacher();
		await waitFor(() => expect(notify.notifyInfo.mock.calls[0]?.[0]).toContain('portait déjà le fichier « ticket-1.pdf »'));
		expect(notify.notifySuccess).not.toHaveBeenCalled();
		expect(api.listUnattachedPieces).toHaveBeenCalledTimes(2);
	});

	// Le tableau des réponses du serveur, colonne « Rattacher » : le dialogue reste. La raison se dit une fois :
	// sur la ligne de l'écriture qui ne convient pas, au bas du dialogue sinon.
	for (const [code, status, choixGarde, lieu] of [
		['JOURNAL_ENTRY_DOCUMENT_FROZEN', 409, false, 'attach-piece-refused-2'],
		['JOURNAL_ENTRY_DOCUMENT_LIMIT', 409, false, 'attach-piece-refused-2'],
		['NOT_FOUND', 404, false, 'attach-piece-refusal'],
		['FORBIDDEN', 403, true, 'attach-piece-refusal'],
		['VALIDATION_ERROR', 400, true, 'attach-piece-refusal'],
	] as const) {
		it(`${code} : le message, le dialogue reste, choix ${choixGarde ? 'gardé' : 'à refaire'}`, async () => {
			api.attachEntryPiece.mockRejectedValue(err(code, status));
			await choisirEtRattacher();
			await waitFor(() => expect(tid(lieu)?.textContent).toContain(`refus ${code}`));
			expect(tid('attach-piece-dialog')!.textContent!.split(`refus ${code}`)).toHaveLength(2);
			expect(confirmer().disabled).toBe(!choixGarde);
			await waitFor(() => expect((tid('attach-piece-entry-2') as HTMLInputElement | null)?.checked).toBe(choixGarde));
			expect(api.listUnattachedPieces).toHaveBeenCalledTimes(1);
		});
	}

	it('refus sur la ligne : elle vient à l’écran, la liste a pu défiler (41-6)', async () => {
		const vues: string[] = [];
		Element.prototype.scrollIntoView = function () {
			vues.push(this.textContent ?? '');
		};
		try {
			api.attachEntryPiece.mockRejectedValue(err('JOURNAL_ENTRY_DOCUMENT_LIMIT', 409));
			await choisirEtRattacher();
			await waitFor(() => expect(vues).toEqual([expect.stringMatching(/Écriture 2\s+refus JOURNAL_ENTRY_DOCUMENT_LIMIT/)]));
		} finally {
			delete (Element.prototype as Partial<Element>).scrollIntoView;
		}
	});

	// … et le dialogue se ferme, le bandeau se relit (M18).
	for (const [code, status, dit] of [
		['JOURNAL_ENTRY_DOCUMENT_NOT_FOUND', 404, 'notifyInfo'],
		['JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED', 409, 'notifyError'],
		['TIMEOUT', 0, 'avis'],
		['INTERNAL_ERROR', 500, 'avis'],
	] as const) {
		it(`${code} : ${dit}, dialogue fermé, bandeau relu`, async () => {
			api.attachEntryPiece.mockRejectedValue(err(code, status));
			await choisirEtRattacher();
			if (dit === 'avis') {
				await waitFor(() => expect(tid('entry-pieces-warning')?.textContent).toContain('« ticket-1.pdf » est peut-être rattachée'));
				expect(notify.notifyWarning).not.toHaveBeenCalled();
			} else await waitFor(() => expect(notify[dit]).toHaveBeenCalledTimes(1));
			await waitFor(() => expect(tid('attach-piece-dialog')).toBeNull());
			expect(api.listUnattachedPieces).toHaveBeenCalledTimes(2);
			expect(notify.notifySuccess).not.toHaveBeenCalled();
		});
	}

	it('Annuler rend le focus à « Rattacher », sans rien envoyer', async () => {
		await ouvrir();
		await fireEvent.click(tid('attach-piece-cancel')!);
		await waitFor(() => expect(tid('attach-piece-dialog')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(tid('unattached-piece-attach-1')));
		expect(api.attachEntryPiece).not.toHaveBeenCalled();
	});
});
