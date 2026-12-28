// Story 84-3b (AC-4, AC-5, AC-8, AC-9, AC-10, AC-12) — le panneau de la période : *Préparer le
// dépôt* (actif, désactivé et sa raison, appel, refus), le brouillon (éléments, rôles, rectificatif),
// le décompte déposé (entourage, aucun bouton d'écriture), la période rouverte, la suppression
// décidée sur le statut du décompte lu, le rendu allemand.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const m = vi.hoisted(() => ({
	createVatReturn: vi.fn(),
	fileVatReturn: vi.fn(),
	deleteVatReturn: vi.fn(),
	downloadVatReturnXml: vi.fn(),
	listVatReturnDocuments: vi.fn(),
	getVatSettlement: vi.fn(),
	readVatReturnPayment: vi.fn(),
	messages: {} as Record<string, string>,
}));

// Story tva4b-5 (AC-1, AC-8) — les panneaux de comptabilisation et de paiement lisent leurs données.
vi.mock('./vat-return-settlement.api', () => ({
	getVatSettlement: m.getVatSettlement,
	settleVatReturn: vi.fn(),
	cancelVatSettlement: vi.fn(),
	getVatPaymentProposal: vi.fn(),
	setVatReturnPayment: vi.fn(),
	readVatReturnPayment: m.readVatReturnPayment,
}));

// Story 84-6b (AC-1) — le panneau des pièces monté dans la vue lit ses propres données.
vi.mock('./vat-return-documents.api', () => ({
	listVatReturnDocuments: m.listVatReturnDocuments,
	addVatReturnDocument: vi.fn(),
	downloadVatReturnDocument: vi.fn(),
}));

vi.mock('./vat-returns.api', () => ({
	createVatReturn: m.createVatReturn,
	fileVatReturn: m.fileVatReturn,
	deleteVatReturn: m.deleteVatReturn,
	downloadVatReturnXml: m.downloadVatReturnXml,
}));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec(m.messages)(k, f, a),
		i18nLocale: () => 'fr-CH',
	};
});

import VatFilingPanel from './VatFilingPanel.svelte';
import { decompte, depose, erreur, formServi, periodeDeDepot, vueProposee } from './vat-returns.test-helper';
import type { VatFilingFormState, VatFilingPeriod, VatReturnDetail } from './vat-returns.types';

interface Options {
	filingPeriod?: VatFilingPeriod;
	current?: VatReturnDetail | null;
	draft?: VatReturnDetail | null;
	formState?: VatFilingFormState;
	canWrite?: boolean;
}

const onStale = vi.fn();
const onUpdated = vi.fn();
const onShowUncounted = vi.fn();

function rendre(o: Options = {}) {
	return render(VatFilingPanel, {
		year: 2025,
		filingPeriod: o.filingPeriod ?? periodeDeDepot(2),
		current: o.current ?? null,
		draft: o.draft ?? null,
		formState: o.formState ?? formServi(),
		canWrite: o.canWrite ?? true,
		onUpdated,
		onStale,
		onShowUncounted,
	});
}

beforeEach(() => {
	for (const f of [m.createVatReturn, m.fileVatReturn, m.deleteVatReturn, m.downloadVatReturnXml, onStale, onUpdated, onShowUncounted]) f.mockReset();
	m.listVatReturnDocuments.mockReset().mockResolvedValue([]);
	m.getVatSettlement.mockReset().mockResolvedValue(vueProposee());
	m.readVatReturnPayment.mockReset().mockResolvedValue(depose({ paymentStatus: 'open', paymentDueDate: '2025-08-29' }));
	m.messages = {};
});

describe('Story tva4b-5 (AC-1, AC-8, C-5-2) — comptabiliser et payer', () => {
	it('décompte déposé : les deux panneaux, lus sur le décompte affiché', async () => {
		rendre({
			filingPeriod: periodeDeDepot(2, { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' }),
			current: depose(),
		});
		expect(screen.getByTestId('vat-return-settlement')).toBeTruthy();
		expect(screen.getByTestId('vat-return-payment')).toBeTruthy();
		await waitFor(() => expect(m.getVatSettlement).toHaveBeenCalledWith(8));
		await waitFor(() => expect(m.readVatReturnPayment).toHaveBeenCalledWith(8));
	});

	it('brouillon : aucun des deux panneaux, aucune lecture', () => {
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), draft: decompte() });
		expect(screen.queryByTestId('vat-return-settlement')).toBeNull();
		expect(screen.queryByTestId('vat-return-payment')).toBeNull();
		expect(m.getVatSettlement).not.toHaveBeenCalled();
	});
});

// Story 87-5b (AC-8, T-11, M-6) — le panneau des acomptes, après ceux de 104-5, seulement quand le
// détail porte `instalments`.
describe('Story 87-5b (AC-8) — le panneau des acomptes', () => {
	const ACOMPTES = {
		invoicedTotal: '4500.00',
		paidTotal: '3000.00',
		annualTax: '10500.00',
		remainingToPay: '7500.00',
		count: 3,
		notices: [],
	};
	const deposee = () =>
		periodeDeDepot(2, { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' });

	it('détail portant `instalments` : le panneau, après le panneau Paiement', async () => {
		rendre({ filingPeriod: deposee(), current: depose({ instalments: ACOMPTES }) });
		const acomptes = screen.getByTestId('vat-return-instalments');
		const paiement = screen.getByTestId('vat-return-payment');
		expect(paiement.compareDocumentPosition(acomptes) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(screen.getByTestId('vat-return-instalments-remaining').textContent).toContain('7’500.00 à payer à l’AFC');
		expect(screen.getByTestId('vat-return-instalments-link').getAttribute('href')).toBe('/vat/instalments?year=2025');
		// Story 87-6a2 (AC-6) — la version courante ne reçoit pas le statut : jamais la mention du
		// rectificatif, même si le détail se disait remplacé.
		expect(screen.queryByTestId('vat-return-instalments-superseded-note')).toBeNull();
	});

	it('Story 87-6a2 (AC-6) — version courante au statut `superseded` : aucune mention (le statut n’est pas passé)', () => {
		rendre({ filingPeriod: deposee(), current: depose({ instalments: ACOMPTES, status: 'superseded' }) });
		expect(screen.getByTestId('vat-return-instalments')).toBeTruthy();
		expect(screen.queryByTestId('vat-return-instalments-superseded-note')).toBeNull();
	});

	it('sans `instalments` (null ou absent) : aucun panneau des acomptes, ceux de 104-5 inchangés', () => {
		rendre({ filingPeriod: deposee(), current: depose() });
		expect(screen.queryByTestId('vat-return-instalments')).toBeNull();
		expect(screen.getByTestId('vat-return-payment')).toBeTruthy();
		expect(screen.getByTestId('vat-return-settlement')).toBeTruthy();
	});
});

const prep = () => screen.getByTestId('vat-returns-prepare') as HTMLButtonElement;
const BOUTONS_D_ECRITURE = ['vat-returns-prepare', 'vat-returns-file', 'vat-returns-delete'];

describe('AC-4 — période sans dépôt', () => {
	it('bouton actif (période close, servie, sans bloquant) et sa phrase', () => {
		rendre();
		expect(prep().disabled).toBe(false);
		expect(screen.getByTestId('vat-returns-prepare-block').textContent).toContain('fige les chiffres de la période');
		expect(screen.queryByTestId('vat-returns-prepare-reason')).toBeNull();
	});

	it('désactivé, période non terminée : sa raison', () => {
		rendre({ formState: formServi({ provisional: true }) });
		expect(prep().disabled).toBe(true);
		expect(screen.getByTestId('vat-returns-prepare-reason').textContent).toContain('La période n’est pas terminée');
	});

	it('désactivé, formulaire non servi : le motif de 83-2b', () => {
		rendre({ formState: formServi({ served: false, unavailableReason: 'not_registered' }) });
		expect(prep().disabled).toBe(true);
		expect(screen.getByTestId('vat-returns-prepare-reason').textContent).toContain('Période non couverte');
	});

	it('désactivé, formulaire illisible : sa raison ; en chargement : aucune (revue P1, L2)', () => {
		const r = rendre({ formState: formServi({ served: false, error: true }) });
		expect(prep().disabled).toBe(true);
		expect(screen.getByTestId('vat-returns-prepare-reason').textContent).toContain('n’a pas pu être lu');
		r.unmount();
		rendre({ formState: formServi({ served: false }) });
		expect(prep().disabled).toBe(true);
		expect(screen.queryByTestId('vat-returns-prepare-reason')).toBeNull();
	});

	it('désactivé, avertissement bloquant : sa raison et le lien vers les lignes non comptées', async () => {
		rendre({ formState: formServi({ blocking: true }) });
		expect(prep().disabled).toBe(true);
		expect(screen.getByTestId('vat-returns-prepare-reason').textContent).toContain('avertissement à corriger');
		await fireEvent.click(screen.getByTestId('vat-returns-prepare-show-uncounted'));
		expect(onShowUncounted).toHaveBeenCalled();
	});

	it('clic : appel avec l’année et la période, bouton désactivé pendant l’appel, puis relecture', async () => {
		let fin!: () => void;
		m.createVatReturn.mockReturnValue(new Promise<void>((r) => (fin = r)));
		rendre();
		await fireEvent.click(prep());
		expect(m.createVatReturn).toHaveBeenCalledWith(2025, 2);
		expect(prep().disabled).toBe(true);
		fin();
		await waitFor(() => expect(onStale).toHaveBeenCalledTimes(1));
	});

	it.each([
		['VAT_RETURN_DRAFT_EXISTS', 409, true],
		['VAT_RETURN_ALREADY_FILED', 409, true],
		['VAT_RETURN_PERIOD_NOT_ENDED', 409, false],
		['VAT_XML_FORM_NOT_FILEABLE', 409, false],
		['VAT_XML_REJECTED', 422, false],
		['VAT_FORM_UNAVAILABLE', 409, false],
	])('refus %s : message du serveur, relecture %s', async (code, status, relit) => {
		m.createVatReturn.mockRejectedValue(erreur(status, code));
		rendre();
		await fireEvent.click(prep());
		const msg = await screen.findByTestId('vat-returns-prepare-error');
		expect(msg.textContent).toContain(`refus ${code}`);
		expect(msg.getAttribute('role')).toBe('alert');
		expect(onStale).toHaveBeenCalledTimes(relit ? 1 : 0);
	});

	it('Lecteur : aucun bouton, la phrase', () => {
		rendre({ canWrite: false });
		expect(screen.queryByTestId('vat-returns-prepare')).toBeNull();
		expect(screen.getByTestId('vat-returns-none-readonly').textContent).toContain('Aucun dépôt pour cette période.');
	});
});

describe('AC-5 — le brouillon', () => {
	const brouillon = () => periodeDeDepot(2, { status: 'draft', draftId: 7 });

	it('titre, création, montant, chiffres repliés, actions, phrase', () => {
		rendre({ filingPeriod: brouillon(), draft: decompte() });
		expect(screen.getByTestId('vat-returns-draft-title').textContent).toContain('Brouillon de dépôt');
		expect(screen.getByTestId('vat-returns-draft-created').textContent).toMatch(/Créé le 03\.07\.2025 \d{2}:\d{2}/);
		expect(screen.getByTestId('vat-returns-draft-amount').textContent).toContain('338.89 à payer à l’AFC');
		const details = screen.getByTestId('vat-returns-draft-figures-details') as HTMLDetailsElement;
		expect(details.open).toBe(false);
		expect(details.textContent).toContain('Chiffres figés dans le brouillon');
		// Chiffres de l'instantané, sans bouton de détail.
		expect(screen.getByTestId('vat-returns-draft-figures-row-200').textContent).toContain('4’321.00');
		expect(screen.queryByTestId('vat-returns-draft-figures-box-button-200')).toBeNull();
		expect(screen.getByTestId('vat-returns-download-xml')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-file')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-delete')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-draft').textContent).toContain('Kesh vous le signalera au dépôt');
	});

	it('Lecteur : seulement le téléchargement', () => {
		rendre({ filingPeriod: brouillon(), draft: decompte(), canWrite: false });
		expect(screen.getByTestId('vat-returns-download-xml')).toBeTruthy();
		for (const t of BOUTONS_D_ECRITURE) expect(screen.queryByTestId(t)).toBeNull();
	});

	it('rectificatif : titre à la révision', () => {
		rendre({ filingPeriod: brouillon(), draft: decompte({ kind: 'correction', revision: 2 }) });
		expect(screen.getByTestId('vat-returns-draft-title').textContent).toContain('Brouillon du rectificatif — version 2');
	});

	it('montant à recevoir : signe dit en lettres', () => {
		const d = decompte();
		rendre({ filingPeriod: brouillon(), draft: { ...d, totals: { ...d.totals, payableRounded: '-42.00' } } });
		expect(screen.getByTestId('vat-returns-draft-amount').textContent).toContain('42.00 à recevoir de l’AFC');
	});
});

describe('AC-8 — le décompte déposé, entourage', () => {
	const deposee = () => periodeDeDepot(2, { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' });

	it('vue en lecture seule, phrase, renvoi au verrou, note au-dessus du formulaire', () => {
		rendre({ filingPeriod: deposee(), current: depose() });
		expect(screen.getByTestId('vat-returns-filed-view')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-filed-immutable').textContent).toContain('ne se modifie plus et ne se supprime pas');
		const lien = screen.getByTestId('vat-returns-books-lock-link').querySelector('a');
		expect(lien?.getAttribute('href')).toBe('/settings');
		expect(screen.getByTestId('vat-returns-filed-ledger-note').textContent).toContain('calculé depuis vos livres actuels');
	});

	it.each([true, false])('aucun bouton d’écriture, quel que soit le rôle (écriture %s)', (canWrite) => {
		rendre({ filingPeriod: deposee(), current: depose(), canWrite });
		for (const t of BOUTONS_D_ECRITURE) expect(screen.queryByTestId(t)).toBeNull();
		expect(screen.getByTestId('vat-returns-download-xml')).toBeTruthy();
	});
});

describe('Story 84-6b (AC-1) — le panneau des pièces', () => {
	it('décompte déposé : le panneau lit les pièces du décompte affiché', async () => {
		rendre({
			filingPeriod: periodeDeDepot(2, { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' }),
			current: depose(),
		});
		const panneau = screen.getByTestId('vat-return-documents');
		expect(panneau.textContent).toContain('Pièces du dépôt');
		await waitFor(() => expect(m.listVatReturnDocuments).toHaveBeenCalledWith(8));
	});

	it('période rouverte avec un brouillon : les pièces du décompte rouvert, jamais celles du brouillon', async () => {
		rendre({
			filingPeriod: periodeDeDepot(2, { status: 'reopened', currentReturnId: 8, revision: 1, draftId: 9 }),
			current: depose({ status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Oubli' }),
			draft: decompte({ id: 9, kind: 'correction' }),
		});
		await waitFor(() => expect(m.listVatReturnDocuments).toHaveBeenCalledWith(8));
		expect(m.listVatReturnDocuments).not.toHaveBeenCalledWith(9);
	});

	it('brouillon : la phrase, aucune lecture', () => {
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), draft: decompte() });
		expect(screen.getByTestId('vat-return-documents').textContent).toContain('Les pièces se joignent une fois le décompte déposé.');
		expect(m.listVatReturnDocuments).not.toHaveBeenCalled();
	});
});

describe('AC-9 — suppression d’un brouillon', () => {
	it('initial : texte, appel avec la version, relecture', async () => {
		m.deleteVatReturn.mockResolvedValue(undefined);
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), draft: decompte({ version: 3 }) });
		await fireEvent.click(screen.getByTestId('vat-returns-delete'));
		expect(screen.getByTestId('vat-returns-delete-body').textContent).toContain('Rien n’a été déposé');
		await fireEvent.click(screen.getByTestId('vat-returns-delete-confirm'));
		expect(m.deleteVatReturn).toHaveBeenCalledWith(7, 3);
		await waitFor(() => expect(onStale).toHaveBeenCalledTimes(1));
		expect(screen.queryByTestId('vat-returns-delete-dialog')).toBeNull();
	});

	it('rectificatif d’une période rouverte : texte distinct, le bouton sur le seul brouillon', async () => {
		rendre({
			filingPeriod: periodeDeDepot(2, { status: 'reopened', currentReturnId: 8, revision: 1, draftId: 9 }),
			current: depose({ status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Oubli' }),
			draft: decompte({ id: 9, kind: 'correction', revision: 2 }),
		});
		expect(screen.getAllByTestId('vat-returns-delete')).toHaveLength(1);
		await fireEvent.click(screen.getByTestId('vat-returns-delete'));
		const corps = screen.getByTestId('vat-returns-delete-body').textContent ?? '';
		expect(corps).toContain('Le décompte déposé reste inchangé');
		expect(corps).not.toContain('Rien n’a été déposé');
	});

	it.each([
		[409, 'VAT_RETURN_IMMUTABLE'],
		[409, 'OPTIMISTIC_LOCK_CONFLICT'],
		[404, 'VAT_RETURN_NOT_FOUND'],
	])('refus %i %s : dialogue fermé, message, relecture', async (status, code) => {
		m.deleteVatReturn.mockRejectedValue(erreur(status, code));
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), draft: decompte() });
		await fireEvent.click(screen.getByTestId('vat-returns-delete'));
		await fireEvent.click(screen.getByTestId('vat-returns-delete-confirm'));
		expect((await screen.findByTestId('vat-returns-message')).textContent).toContain(`refus ${code}`);
		expect(screen.queryByTestId('vat-returns-delete-dialog')).toBeNull();
		expect(onStale).toHaveBeenCalledTimes(1);
	});

	it('autre erreur : reste dans le dialogue', async () => {
		m.deleteVatReturn.mockRejectedValue(erreur(500, 'INTERNAL_ERROR'));
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), draft: decompte() });
		await fireEvent.click(screen.getByTestId('vat-returns-delete'));
		await fireEvent.click(screen.getByTestId('vat-returns-delete-confirm'));
		expect((await screen.findByTestId('vat-returns-delete-error')).textContent).toContain('refus INTERNAL_ERROR');
		expect(onStale).not.toHaveBeenCalled();
	});

	it('aucun bouton de suppression sur un décompte lu qui n’est pas un brouillon', () => {
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), draft: decompte({ status: 'filed' }) });
		expect(screen.queryByTestId('vat-returns-delete')).toBeNull();
	});
});

describe('AC-10 — période rouverte', () => {
	const rouverte = (draftId: number | null = null) =>
		periodeDeDepot(2, { status: 'reopened', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00', draftId });
	const version = () =>
		depose({ status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Montant <b>oublié</b>' });

	it('sans brouillon : la version en lecture seule, la réouverture, son motif échappé', () => {
		rendre({ filingPeriod: rouverte(), current: version() });
		const r = screen.getByTestId('vat-returns-reopened-by');
		expect(r.textContent).toMatch(/Rouverte le 01\.08\.2025 \d{2}:\d{2} par admin : Montant <b>oublié<\/b>/);
		expect(r.querySelector('b')).toBeNull();
		expect(screen.getByTestId('vat-returns-reopened').textContent).toContain('le dépôt du rectificatif la refigera');
		expect(screen.getByTestId('vat-returns-filed-view')).toBeTruthy();
		expect(screen.queryByTestId('vat-returns-draft')).toBeNull();
	});

	it('auteur supprimé : la variante sans auteur', () => {
		rendre({ filingPeriod: rouverte(), current: { ...version(), reopenedByLabel: null } });
		expect(screen.getByTestId('vat-returns-reopened-by').textContent).not.toContain(' par ');
	});

	it('avec un brouillon : le brouillon au-dessus de la version rouverte', () => {
		rendre({ filingPeriod: rouverte(9), current: version(), draft: decompte({ id: 9, kind: 'correction', revision: 2 }) });
		const brouillon = screen.getByTestId('vat-returns-draft');
		const vue = screen.getByTestId('vat-returns-filed-view');
		expect(brouillon.compareDocumentPosition(vue) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});
});

describe('AC-12 — de-CH', () => {
	it('le panneau se rend avec le catalogue allemand', () => {
		const ftl = readFileSync(resolve(__dirname, '../../../../../crates/kesh-i18n/locales/de-CH/messages.ftl'), 'utf8');
		for (const l of ftl.split('\n')) {
			const x = /^([a-zA-Z][\w-]*)\s*=\s?(.*)$/.exec(l);
			if (x) m.messages[x[1]] = x[2];
		}
		expect(m.messages['vat-returns-prepare']).toBeTruthy();
		expect(m.messages['vat-returns-prepare']).not.toBe('Préparer le dépôt');
		rendre();
		expect(prep().textContent).toContain(m.messages['vat-returns-prepare']);
		expect(screen.getByTestId('vat-returns-prepare-block').textContent).toContain(m.messages['vat-returns-prepare-help']);
	});
});

describe('Story 86-5b (AC-10, AC-11, M4) — causes bloquantes et instantané par activité', () => {
	it('taux net manquant seul : la raison du taux net, sans lien vers les lignes non comptées', () => {
		rendre({ formState: formServi({ blocking: true, blockingCauses: { uncounted: false, netRateMissing: true } }) });
		const r = screen.getByTestId('vat-returns-prepare-reason');
		expect(r.textContent).toContain('Le taux net d’une activité manque pour l’année');
		expect(screen.queryByTestId('vat-returns-prepare-show-uncounted')).toBeNull();
	});

	it('une autre cause : la raison d’avant, avec le lien ; champ absent : comme avant', () => {
		const { unmount } = rendre({ formState: formServi({ blocking: true, blockingCauses: { uncounted: true, netRateMissing: true } }) });
		expect(screen.getByTestId('vat-returns-prepare-reason').textContent).toContain('avertissement à corriger');
		expect(screen.getByTestId('vat-returns-prepare-show-uncounted')).toBeTruthy();
		unmount();
		rendre({ formState: formServi({ blocking: true }) });
		expect(screen.getByTestId('vat-returns-prepare-show-uncounted')).toBeTruthy();
	});

	it('brouillon TDFN : les lignes par activité figées, sans bouton', () => {
		rendre({
			filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }),
			draft: decompte({
				method: 'net_tax_rate',
				suppliesPerRate: [],
				suppliesPerActivity: [
					{ box: 323, activityId: 7, activityNumber: '12345', label: 'Conseil', rate: '6.20', ownRate: true, base: '1200.00', tax: '74.40' },
				],
			}),
		});
		const l = screen.getByTestId('vat-returns-draft-figures-row-activity-7');
		expect(l.textContent).toContain('Activité 12345 — Conseil');
		expect(l.querySelector('button')).toBeNull();
		expect(screen.getByTestId('vat-returns-draft-figures-column-rate').textContent).toBe('Taux net');
	});
});
