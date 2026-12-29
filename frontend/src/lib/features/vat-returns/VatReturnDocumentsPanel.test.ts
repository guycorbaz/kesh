// Story 84-6b (AC-1 à AC-13) — le panneau des pièces d'un dépôt : rendu par statut, lecture sans
// course, colonnes et échappement, XML différent, aucune suppression, téléchargement et ses refus,
// formulaire d'ajout (genre, fichier, bouton), contrôle du vide et de la borne, envoi et réponses,
// refus placés sous le formulaire, issue inconnue, rôles, `returnId` changé pendant un envoi.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	list: vi.fn(),
	add: vi.fn(),
	download: vi.fn(),
	notifySuccess: vi.fn(),
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
	notifyError: vi.fn(),
	auth: { currentUser: { role: 'Comptable' } as { role: string } | null },
	messages: {} as Record<string, string>,
}));

vi.mock('./vat-return-documents.api', () => ({
	listVatReturnDocuments: m.list,
	addVatReturnDocument: m.add,
	downloadVatReturnDocument: m.download,
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: m.notifySuccess,
	notifyInfo: m.notifyInfo,
	notifyWarning: m.notifyWarning,
	notifyError: m.notifyError,
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: m.auth }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec(m.messages)(k, f, a),
		i18nLocale: () => 'fr-CH',
	};
});

import VatReturnDocumentsPanel from './VatReturnDocumentsPanel.svelte';
import { VAT_DOCUMENT_MAX_BYTES, VAT_DOCUMENT_UPLOAD_TIMEOUT_MS } from './vat-return-documents';
import type { AddVatReturnDocumentResponse, VatReturnDocument } from './vat-return-documents.types';
import { differee } from './vat-returns.test-helper';

const SHA = '0123456789abcdef'.repeat(4);

function piece(p: Partial<VatReturnDocument> = {}): VatReturnDocument {
	return {
		id: 1,
		kind: 'portal_pdf',
		originalFilename: 'quittance.pdf',
		mimeType: 'application/pdf',
		sizeBytes: 10_500_000,
		sha256: SHA,
		uploadedAt: '2026-01-20T09:05:00',
		uploadedBy: { id: 1, username: 'comptable1' },
		xmlMatchesSnapshot: null,
		...p,
	};
}

function reponse(p: Partial<AddVatReturnDocumentResponse> = {}): AddVatReturnDocumentResponse {
	return { document: piece(), duplicate: false, xmlMatchesSnapshot: null, warnings: [], ...p };
}

function erreur(status: number, code: string, message = `message ${code}`) {
	return { status, code, message };
}

const onStale = vi.fn();

function rendre(p: { returnId?: number; status?: string } = {}) {
	return render(VatReturnDocumentsPanel, { returnId: p.returnId ?? 42, status: p.status ?? 'filed', onStale });
}

function fichier(nom: string, taille: number, type = 'application/pdf'): File {
	const f = new File(['%PDF-1.4'], nom, { type });
	Object.defineProperty(f, 'size', { value: taille });
	return f;
}

async function choisirFichier(f: File) {
	const input = screen.getByTestId('vat-return-documents-file-input') as HTMLInputElement;
	Object.defineProperty(input, 'files', { value: [f], configurable: true });
	await fireEvent.change(input);
}

async function choisirGenre(kind: string) {
	await fireEvent.click(screen.getByTestId(`vat-return-documents-kind-${kind}`));
}

/**
 * Tout blanc (espaces insécables d'`Intl.NumberFormat` compris, classe `\s`) ramené à une espace
 * simple — aucun espace fin écrit dans le test (garde G1 de `gardes-assertions.test.ts`).
 */
const espaces = (t: string | null | undefined) => (t ?? '').replace(/\s+/g, ' ');

const joindre = () => screen.getByTestId('vat-return-documents-submit') as HTMLButtonElement;
const erreurDuFormulaire = () => screen.queryByTestId('vat-return-documents-form-error');

beforeEach(() => {
	for (const f of [m.list, m.add, m.download, m.notifySuccess, m.notifyInfo, m.notifyWarning, m.notifyError, onStale]) f.mockReset();
	m.auth.currentUser = { role: 'Comptable' };
	m.messages = {};
	m.list.mockResolvedValue([]);
});

describe('AC-1 — un panneau sur tout décompte non brouillon', () => {
	it('brouillon : la phrase, ni liste ni formulaire, aucune lecture', async () => {
		rendre({ status: 'draft' });
		expect(screen.getByTestId('vat-return-documents').textContent).toContain('Les pièces se joignent une fois le décompte déposé.');
		expect(screen.queryByTestId('vat-return-documents-form')).toBeNull();
		expect(screen.queryByTestId('vat-return-documents-table')).toBeNull();
		expect(m.list).not.toHaveBeenCalled();
	});

	for (const status of ['filed', 'reopened', 'superseded']) {
		it(`${status} : le panneau « Pièces du dépôt », lu au montage`, async () => {
			rendre({ status });
			expect(screen.getByTestId('vat-return-documents').textContent).toContain('Pièces du dépôt');
			await waitFor(() => expect(screen.getByTestId('vat-return-documents-none')).toBeTruthy());
			expect(m.list).toHaveBeenCalledWith(42);
			expect(screen.getByTestId('vat-return-documents-form')).toBeTruthy();
		});
	}
});

describe('AC-2 — lecture sans course', () => {
	it('chargement (role=status), puis liste vide', async () => {
		const d = differee<VatReturnDocument[]>();
		m.list.mockReturnValue(d.promise);
		rendre();
		expect(screen.getByTestId('vat-return-documents-loading').getAttribute('role')).toBe('status');
		d.resolve([]);
		await waitFor(() => expect(screen.getByTestId('vat-return-documents-none').textContent).toContain('Aucune pièce jointe pour ce dépôt.'));
	});

	it('erreur (role=alert, message du serveur)', async () => {
		m.list.mockRejectedValue(erreur(404, 'VAT_RETURN_NOT_FOUND', 'Décompte introuvable'));
		rendre();
		const e = await screen.findByTestId('vat-return-documents-error');
		expect(e.getAttribute('role')).toBe('alert');
		expect(e.textContent).toContain('Décompte introuvable');
	});

	it('revue P1 (L4) : erreur → Réessayer relit ; aucun formulaire pendant le chargement ni l’erreur', async () => {
		const d = differee<VatReturnDocument[]>();
		m.list.mockReturnValueOnce(d.promise).mockResolvedValueOnce([piece()]);
		rendre();
		expect(screen.queryByTestId('vat-return-documents-form')).toBeNull();
		d.reject(erreur(500, 'INTERNAL_ERROR', 'Base indisponible'));
		await screen.findByTestId('vat-return-documents-error');
		expect(screen.queryByTestId('vat-return-documents-form')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-return-documents-retry'));
		await screen.findByTestId('vat-return-documents-row-1');
		expect(m.list).toHaveBeenCalledTimes(2);
		expect(screen.getByTestId('vat-return-documents-form')).toBeTruthy();
	});

	it('liste', async () => {
		m.list.mockResolvedValue([piece()]);
		rendre();
		expect(await screen.findByTestId('vat-return-documents-row-1')).toBeTruthy();
	});

	it('une réponse arrivée pour un décompte précédent est ignorée', async () => {
		const ancienne = differee<VatReturnDocument[]>();
		const nouvelle = differee<VatReturnDocument[]>();
		m.list.mockReturnValueOnce(ancienne.promise).mockReturnValueOnce(nouvelle.promise);
		const r = rendre({ returnId: 1 });
		await r.rerender({ returnId: 2, status: 'filed', onStale });
		nouvelle.resolve([piece({ id: 20, originalFilename: 'nouvelle.pdf' })]);
		await screen.findByTestId('vat-return-documents-row-20');
		ancienne.resolve([piece({ id: 10, originalFilename: 'ancienne.pdf' })]);
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.queryByTestId('vat-return-documents-row-10')).toBeNull();
		expect(screen.getByTestId('vat-return-documents-row-20')).toBeTruthy();
		expect(m.list).toHaveBeenNthCalledWith(1, 1);
		expect(m.list).toHaveBeenNthCalledWith(2, 2);
	});
});

describe('AC-3 — colonnes', () => {
	it('genre, nom, taille, date, auteur, empreinte abrégée, Télécharger', async () => {
		m.list.mockResolvedValue([piece()]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-documents-row-1');
		const t = espaces(ligne.textContent);
		expect(t).toContain('PDF du portail');
		expect(t).toContain('quittance.pdf');
		expect(t).toContain('10,5 Mo');
		expect(t).toContain('20.01.2026 10:05');
		expect(t).toContain('comptable1');
		const empreinte = within(ligne).getByTestId('vat-return-documents-sha');
		expect(empreinte.textContent).toBe(`${SHA.slice(0, 12)}…`);
		expect(empreinte.getAttribute('title')).toBe(SHA);
		expect(empreinte.getAttribute('aria-label')).toContain(SHA);
		expect(within(ligne).getByTestId('vat-return-documents-download-1').textContent).toContain('Télécharger');
	});

	it('l’ordre de la réponse, non retrié', async () => {
		m.list.mockResolvedValue([piece({ id: 5, originalFilename: 'z.pdf' }), piece({ id: 3, originalFilename: 'a.pdf' })]);
		rendre();
		await screen.findByTestId('vat-return-documents-row-5');
		const ids = screen.getAllByTestId(/^vat-return-documents-row-/).map((e) => e.dataset.testid);
		expect(ids).toEqual(['vat-return-documents-row-5', 'vat-return-documents-row-3']);
	});

	it('nom accentué et nom contenant <b> rendus en texte', async () => {
		m.list.mockResolvedValue([
			piece({ id: 1, originalFilename: 'Décompte été ñ.pdf' }),
			piece({ id: 2, originalFilename: '<b>gras</b>.pdf' }),
		]);
		rendre();
		const l2 = await screen.findByTestId('vat-return-documents-row-2');
		expect(screen.getByTestId('vat-return-documents-row-1').textContent).toContain('Décompte été ñ.pdf');
		expect(l2.textContent).toContain('<b>gras</b>.pdf');
		expect(l2.querySelector('b')).toBeNull();
	});

	// Story 120-10 (#2284) — un ancien nom, enregistré avec U+202E, se lit dans l'ordre de ses caractères ;
	// un nom choisi, avant l'envoi, aussi. Mutation : `isolateName` retiré d'un des quatre endroits.
	it('un nom trompeur se lit dans l’ordre de ses caractères : liste, bouton, fichier choisi, zone', async () => {
		m.list.mockResolvedValue([piece({ originalFilename: 'quittance\u202Elmx.pdf' })]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-documents-row-1');
		expect(within(ligne).getByTestId('vat-return-documents-name').textContent).toBe('quittancelmx.pdf');
		expect(screen.getByTestId('vat-return-documents-download-1').getAttribute('aria-label')).toBe('Télécharger quittancelmx.pdf');

		await choisirFichier(fichier('facture\u202Elmx.pdf', 2048));
		const choisi = screen.getByTestId('vat-return-documents-file-name').textContent;
		expect(choisi).toContain('facturelmx.pdf');
		expect(choisi).not.toContain('\u202E');
		const zone = screen.getByTestId('vat-return-documents-drop-zone').getAttribute('aria-label');
		expect(zone).toContain('facturelmx.pdf');
		expect(zone).not.toContain('\u202E');
	});

	it('auteur absent : un tiret', async () => {
		m.list.mockResolvedValue([piece({ uploadedBy: { id: 9, username: null } })]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-documents-row-1');
		expect(within(ligne).getByTestId('vat-return-documents-author').textContent?.trim()).toBe('—');
	});
});

describe('AC-4 — le XML envoyé qui n’est pas celui de l’instantané', () => {
	it('false : avertissement visible, jeton de couleur d’avertissement', async () => {
		m.list.mockResolvedValue([piece({ kind: 'xml_sent', xmlMatchesSnapshot: false })]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-documents-row-1');
		const a = within(ligne).getByTestId('vat-return-documents-xml-differs');
		expect(a.textContent).toContain('Ce XML n’est pas celui que Kesh a figé au dépôt');
		expect(a.className).toContain('text-warning');
		expect(within(ligne).queryByTestId('vat-return-documents-xml-matches')).toBeNull();
	});
	it('true : mention discrète', async () => {
		m.list.mockResolvedValue([piece({ kind: 'xml_sent', xmlMatchesSnapshot: true })]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-documents-row-1');
		expect(within(ligne).getByTestId('vat-return-documents-xml-matches').textContent).toContain('Identique au XML du dépôt');
		expect(within(ligne).queryByTestId('vat-return-documents-xml-differs')).toBeNull();
	});
	it('null : rien', async () => {
		m.list.mockResolvedValue([piece({ kind: 'xml_sent', xmlMatchesSnapshot: null })]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-documents-row-1');
		expect(within(ligne).queryByTestId('vat-return-documents-xml-matches')).toBeNull();
		expect(within(ligne).queryByTestId('vat-return-documents-xml-differs')).toBeNull();
	});
});

describe('AC-5 — aucune suppression, et pourquoi', () => {
	it('aucun élément interactif de suppression ; la note de conservation', async () => {
		m.list.mockResolvedValue([piece(), piece({ id: 2, kind: 'xml_sent', xmlMatchesSnapshot: false })]);
		m.auth.currentUser = { role: 'Admin' };
		rendre();
		await screen.findByTestId('vat-return-documents-row-2');
		const panneau = screen.getByTestId('vat-return-documents');
		const interactifs = [
			...within(panneau).queryAllByRole('button'),
			...within(panneau).queryAllByRole('link'),
			...within(panneau).queryAllByRole('menuitem'),
		];
		expect(interactifs.length).toBeGreaterThan(0);
		for (const el of interactifs) {
			const nom = `${el.getAttribute('aria-label') ?? ''} ${el.textContent ?? ''} ${el.getAttribute('data-testid') ?? ''}`.toLowerCase();
			expect(nom).not.toMatch(/supprimer|delete|remove/);
		}
		expect(screen.getByTestId('vat-return-documents-retention').textContent).toContain(
			'Les pièces d’un dépôt ne se suppriment pas : la loi impose de les conserver dix ans',
		);
	});
});

describe('AC-6 — téléchargement', () => {
	it('appelle le téléchargement ; bouton inactif pendant la lecture', async () => {
		const p = piece();
		m.list.mockResolvedValue([p]);
		const d = differee<void>();
		m.download.mockReturnValue(d.promise);
		rendre();
		const b = (await screen.findByTestId('vat-return-documents-download-1')) as HTMLButtonElement;
		await fireEvent.click(b);
		expect(m.download).toHaveBeenCalledWith(42, p);
		expect(b.disabled).toBe(true);
		d.resolve();
		await waitFor(() => expect(b.disabled).toBe(false));
		expect(m.notifyError).not.toHaveBeenCalled();
	});

	it('410 VAT_RETURN_DOCUMENT_GONE : le message du serveur, sans relecture', async () => {
		m.list.mockResolvedValue([piece()]);
		m.download.mockRejectedValue(erreur(410, 'VAT_RETURN_DOCUMENT_GONE', 'Le fichier n’est plus la pièce conservée'));
		rendre();
		await fireEvent.click(await screen.findByTestId('vat-return-documents-download-1'));
		await waitFor(() => expect(m.notifyError).toHaveBeenCalledWith('Le fichier n’est plus la pièce conservée'));
		expect(m.list).toHaveBeenCalledTimes(1);
	});

	it('404 VAT_RETURN_DOCUMENT_NOT_FOUND : le message du serveur et la relecture', async () => {
		m.list.mockResolvedValue([piece()]);
		m.download.mockRejectedValue(erreur(404, 'VAT_RETURN_DOCUMENT_NOT_FOUND', 'Pièce introuvable'));
		rendre();
		await fireEvent.click(await screen.findByTestId('vat-return-documents-download-1'));
		await waitFor(() => expect(m.notifyError).toHaveBeenCalledWith('Pièce introuvable'));
		await waitFor(() => expect(m.list).toHaveBeenCalledTimes(2));
	});
});

describe('AC-7 — le formulaire d’ajout', () => {
	it('aucun genre présélectionné sans pièce ; Joindre inactif sans genre ni fichier', async () => {
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		for (const k of ['xml_sent', 'portal_pdf', 'other']) {
			expect((screen.getByTestId(`vat-return-documents-kind-${k}`) as HTMLInputElement).checked).toBe(false);
		}
		expect(joindre().disabled).toBe(true);
		await choisirFichier(fichier('a.pdf', 100));
		expect(joindre().disabled).toBe(true);
		await choisirGenre('portal_pdf');
		expect(joindre().disabled).toBe(false);
	});

	it('présélection du premier genre absent (XML présent → PDF du portail)', async () => {
		m.list.mockResolvedValue([piece({ kind: 'xml_sent' })]);
		rendre();
		await screen.findByTestId('vat-return-documents-row-1');
		await waitFor(() => expect((screen.getByTestId('vat-return-documents-kind-portal_pdf') as HTMLInputElement).checked).toBe(true));
	});

	it('accept suit le genre', async () => {
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		const input = screen.getByTestId('vat-return-documents-file-input') as HTMLInputElement;
		await choisirGenre('xml_sent');
		expect(input.accept).toBe('.xml,application/xml,text/xml');
		await choisirGenre('portal_pdf');
		expect(input.accept).toBe('.pdf,application/pdf');
	});

	it('Joindre inactif pendant un envoi', async () => {
		const d = differee<AddVatReturnDocumentResponse>();
		m.add.mockReturnValue(d.promise);
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		await choisirGenre('other');
		await choisirFichier(fichier('a.pdf', 100));
		await fireEvent.click(joindre());
		expect(joindre().disabled).toBe(true);
		d.resolve(reponse({ document: piece({ kind: 'other' }) }));
		await waitFor(() => expect(m.notifySuccess).toHaveBeenCalled());
	});
});

describe('AC-8 — vide et borne côté écran', () => {
	it('0 octet : refus de l’écran, aucun appel', async () => {
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		await choisirGenre('other');
		await choisirFichier(fichier('vide.pdf', 0));
		expect(erreurDuFormulaire()?.textContent).toContain('vide');
		await fireEvent.click(joindre());
		expect(m.add).not.toHaveBeenCalled();
	});

	it('la borne + 1 : refus de l’écran avec la taille maximale, aucun appel', async () => {
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		await choisirGenre('other');
		await choisirFichier(fichier('gros.pdf', VAT_DOCUMENT_MAX_BYTES + 1));
		const t = espaces(erreurDuFormulaire()?.textContent);
		expect(t).toContain('Ce fichier dépasse la taille maximale de 10 Mio');
		expect(t).toMatch(/\(10.485.760 octets\)/);
		await fireEvent.click(joindre());
		expect(m.add).not.toHaveBeenCalled();
	});

	it('revue P1 (L1) : un fichier refusé de peu ne se lit pas « dépasse 10,5 Mo » à côté de « 10,5 Mo »', async () => {
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		await choisirFichier(fichier('juste.pdf', 10_486_000));
		const t = espaces(erreurDuFormulaire()?.textContent);
		expect(t).toContain('10 Mio');
		expect(t).not.toContain('10,5 Mo');
	});

	it('revue P1 (L3) : le nom accessible de la zone de dépôt dit le fichier choisi', async () => {
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		const zone = screen.getByTestId('vat-return-documents-drop-zone');
		expect(zone.getAttribute('aria-label')).toBe('Glissez la pièce ici ou cliquez pour choisir un fichier');
		await choisirFichier(fichier('quittance-été.pdf', 100));
		expect(zone.getAttribute('aria-label')).toContain('quittance-été.pdf');
	});

	it('exactement la borne : envoyé', async () => {
		m.add.mockResolvedValue(reponse());
		rendre();
		await screen.findByTestId('vat-return-documents-none');
		await choisirGenre('portal_pdf');
		const f = fichier('limite.pdf', VAT_DOCUMENT_MAX_BYTES);
		await choisirFichier(f);
		expect(erreurDuFormulaire()).toBeNull();
		await fireEvent.click(joindre());
		await waitFor(() => expect(m.add).toHaveBeenCalledWith(42, 'portal_pdf', f));
	});
});

async function envoyer(kind = 'portal_pdf', f = fichier('a.pdf', 100)) {
	await screen.findByTestId(/vat-return-documents-(none|row-\d+)/);
	await choisirGenre(kind);
	await choisirFichier(f);
	await fireEvent.click(joindre());
	return f;
}

describe('AC-9 — l’envoi', () => {
	it('201 : succès, liste relue, formulaire remis à zéro (input vidé)', async () => {
		m.add.mockResolvedValue(reponse());
		rendre();
		await envoyer();
		await waitFor(() => expect(m.notifySuccess).toHaveBeenCalledWith('Pièce jointe.'));
		await waitFor(() => expect(m.list).toHaveBeenCalledTimes(2));
		expect((screen.getByTestId('vat-return-documents-file-input') as HTMLInputElement).value).toBe('');
		expect(screen.queryByTestId('vat-return-documents-file-name')).toBeNull();
		expect(m.notifyWarning).not.toHaveBeenCalled();
	});

	it('200 doublon : information, liste relue, aucune erreur', async () => {
		m.add.mockResolvedValue(reponse({ duplicate: true }));
		rendre();
		await envoyer();
		await waitFor(() => expect(m.notifyInfo).toHaveBeenCalledWith('Cette pièce est déjà jointe à ce dépôt.'));
		await waitFor(() => expect(m.list).toHaveBeenCalledTimes(2));
		expect(m.notifyError).not.toHaveBeenCalled();
		expect(m.notifySuccess).not.toHaveBeenCalled();
	});

	it('200 doublon sous un autre genre : l’avertissement remplace l’information', async () => {
		m.add.mockResolvedValue(
			reponse({
				duplicate: true,
				warnings: [{ code: 'VAT_DOCUMENT_ALREADY_ATTACHED', message: 'serveur', details: { existingKind: 'portal_pdf', requestedKind: 'other' } }],
			}),
		);
		rendre();
		await envoyer('other');
		await waitFor(() =>
			expect(m.notifyWarning).toHaveBeenCalledWith('Ce fichier était déjà joint comme PDF du portail : il y reste sous ce genre.'),
		);
		expect(m.notifyInfo).not.toHaveBeenCalled();
	});

	it('XML différent : l’avertissement de l’AC-4 en notification, une seule fois', async () => {
		m.add.mockResolvedValue(
			reponse({
				document: piece({ kind: 'xml_sent', xmlMatchesSnapshot: false }),
				xmlMatchesSnapshot: false,
				warnings: [{ code: 'VAT_XML_SENT_DIFFERS', message: 'serveur' }],
			}),
		);
		rendre();
		await envoyer('xml_sent', fichier('a.xml', 100, 'application/xml'));
		await waitFor(() => expect(m.notifySuccess).toHaveBeenCalled());
		const xml = m.notifyWarning.mock.calls.filter((c) => String(c[0]).includes('Ce XML n’est pas celui que Kesh a figé au dépôt'));
		expect(xml).toHaveLength(1);
	});

	it('xmlMatchesSnapshot false sans code d’avertissement : signalé quand même', async () => {
		m.add.mockResolvedValue(reponse({ document: piece({ kind: 'xml_sent' }), xmlMatchesSnapshot: false }));
		rendre();
		await envoyer('xml_sent', fichier('a.xml', 100, 'application/xml'));
		await waitFor(() => expect(m.notifyWarning).toHaveBeenCalledWith(expect.stringContaining('Ce XML n’est pas celui que Kesh a figé')));
	});

	it('code inconnu : son message en avertissement', async () => {
		m.add.mockResolvedValue(reponse({ warnings: [{ code: 'VAT_NOUVEAU', message: 'Message neuf du serveur' }] }));
		rendre();
		await envoyer();
		await waitFor(() => expect(m.notifyWarning).toHaveBeenCalledWith('Message neuf du serveur'));
	});
});

describe('AC-10 — refus du serveur et issue inconnue', () => {
	it('413 VAT_DOCUMENT_TOO_LARGE : sous le formulaire, genre et fichier gardés', async () => {
		m.add.mockRejectedValue(erreur(413, 'VAT_DOCUMENT_TOO_LARGE', 'Trop grand (serveur)'));
		rendre();
		await envoyer();
		const e = await screen.findByTestId('vat-return-documents-form-error');
		expect(e.getAttribute('role')).toBe('alert');
		expect(e.textContent).toContain('Trop grand (serveur)');
		expect((screen.getByTestId('vat-return-documents-kind-portal_pdf') as HTMLInputElement).checked).toBe(true);
		expect(screen.getByTestId('vat-return-documents-file-name').textContent).toContain('a.pdf');
		expect(m.notifyError).not.toHaveBeenCalled();
	});

	it('400 VAT_DOCUMENT_INVALID_TYPE : message et indication de genre', async () => {
		m.add.mockRejectedValue(erreur(400, 'VAT_DOCUMENT_INVALID_TYPE', 'Le fichier n’est pas un PDF'));
		rendre();
		await envoyer();
		const e = await screen.findByTestId('vat-return-documents-form-error');
		expect(e.textContent).toContain('Le fichier n’est pas un PDF');
		expect(screen.getByTestId('vat-return-documents-invalid-type-hint').textContent).toContain('Vérifiez le genre choisi');
	});

	it('409 VAT_RETURN_NOT_FILED : message, et le décompte relu par onStale', async () => {
		m.add.mockRejectedValue(erreur(409, 'VAT_RETURN_NOT_FILED', 'Pas déposé'));
		rendre();
		await envoyer();
		await waitFor(() => expect(onStale).toHaveBeenCalledTimes(1));
		expect(screen.getByTestId('vat-return-documents-form-error').textContent).toContain('Pas déposé');
	});

	for (const [status, code] of [
		[400, 'VALIDATION_ERROR'],
		[404, 'VAT_RETURN_NOT_FOUND'],
		[403, 'FORBIDDEN'],
	] as const) {
		it(`${status} ${code} : message tel quel, sans indication ni onStale`, async () => {
			m.add.mockRejectedValue(erreur(status, code, `refus ${code}`));
			rendre();
			await envoyer();
			const e = await screen.findByTestId('vat-return-documents-form-error');
			expect(e.textContent).toContain(`refus ${code}`);
			expect(screen.queryByTestId('vat-return-documents-invalid-type-hint')).toBeNull();
			expect(onStale).not.toHaveBeenCalled();
		});
	}

	it('issue inconnue (TIMEOUT) : liste relue, message sous le formulaire, fichier et genre gardés', async () => {
		m.add.mockRejectedValue(erreur(0, 'TIMEOUT', 'délai'));
		rendre();
		await envoyer();
		const e = await screen.findByTestId('vat-return-documents-form-error');
		expect(e.textContent).toContain('La réponse n’est pas arrivée. Vérifiez la liste');
		await waitFor(() => expect(m.list).toHaveBeenCalledTimes(2));
		expect(screen.getByTestId('vat-return-documents-file-name').textContent).toContain('a.pdf');
		expect((screen.getByTestId('vat-return-documents-kind-portal_pdf') as HTMLInputElement).checked).toBe(true);
	});
});

describe('revue P2 (issue 14) — 5xx à l’envoi d’une pièce', () => {
	for (const [status, code] of [
		[500, 'INTERNAL_ERROR'],
		[503, 'SERVICE_UNAVAILABLE'],
	] as const) {
		it(`${status} ${code} (panne au COMMIT) : issue inconnue, liste relue, fichier gardé, aucun rejeu`, async () => {
			m.add.mockRejectedValue(erreur(status, code, 'Indisponible.'));
			rendre();
			await envoyer();
			const e = await screen.findByTestId('vat-return-documents-form-error');
			expect(e.textContent).toContain('La réponse n’est pas arrivée. Vérifiez la liste');
			expect(e.textContent).not.toContain('Indisponible.');
			await waitFor(() => expect(m.list).toHaveBeenCalledTimes(2));
			expect(screen.getByTestId('vat-return-documents-file-name').textContent).toContain('a.pdf');
			expect(m.add).toHaveBeenCalledTimes(1);
		});
	}
});

describe('AC-11 — RBAC à l’écran', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : formulaire d’ajout`, async () => {
			m.auth.currentUser = { role };
			rendre();
			await screen.findByTestId('vat-return-documents-none');
			expect(screen.getByTestId('vat-return-documents-form')).toBeTruthy();
		});
	}
	it('Consultation : liste et Télécharger, pas de formulaire', async () => {
		m.auth.currentUser = { role: 'Consultation' };
		m.list.mockResolvedValue([piece()]);
		rendre();
		await screen.findByTestId('vat-return-documents-row-1');
		expect(screen.getByTestId('vat-return-documents-download-1')).toBeTruthy();
		expect(screen.queryByTestId('vat-return-documents-form')).toBeNull();
	});
});

describe('AC-2 — returnId changé pendant un envoi', () => {
	it('formulaire remis à zéro ; la réponse de l’ancien envoi ne fait qu’une notification', async () => {
		const d = differee<AddVatReturnDocumentResponse>();
		m.add.mockReturnValue(d.promise);
		const r = rendre({ returnId: 1 });
		await envoyer();
		expect(m.add).toHaveBeenCalledWith(1, 'portal_pdf', expect.any(File));
		await r.rerender({ returnId: 2, status: 'filed', onStale });
		await waitFor(() => expect(m.list).toHaveBeenLastCalledWith(2));
		const lecturesAvant = m.list.mock.calls.length;
		expect(screen.queryByTestId('vat-return-documents-file-name')).toBeNull();
		expect(((await screen.findByTestId('vat-return-documents-submit')) as HTMLButtonElement).disabled).toBe(true);
		d.resolve(reponse());
		await waitFor(() => expect(m.notifySuccess).toHaveBeenCalledWith('Pièce jointe.'));
		await new Promise((res) => setTimeout(res, 0));
		expect(m.list.mock.calls.length).toBe(lecturesAvant);
		expect(erreurDuFormulaire()).toBeNull();
	});

	it('l’échec de l’ancien envoi ne fait qu’une notification, rien sous le formulaire', async () => {
		const d = differee<AddVatReturnDocumentResponse>();
		m.add.mockReturnValue(d.promise);
		const r = rendre({ returnId: 1 });
		await envoyer();
		await r.rerender({ returnId: 2, status: 'filed', onStale });
		d.reject(erreur(413, 'VAT_DOCUMENT_TOO_LARGE', 'Trop grand'));
		await waitFor(() => expect(m.notifyError).toHaveBeenCalledWith('Trop grand'));
		expect(erreurDuFormulaire()).toBeNull();
		expect(onStale).not.toHaveBeenCalled();
	});
});

describe('envoi : options de l’appel portées par le client (AC-9)', () => {
	it('le délai exporté vaut cinq minutes (l’appel est testé dans vat-return-documents.api.test.ts)', () => {
		expect(VAT_DOCUMENT_UPLOAD_TIMEOUT_MS).toBe(300_000);
	});
});
