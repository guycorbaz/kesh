/**
 * Story 80-5c — les loyers d'un mois, sans écran : appartenance au mois (D9), sommes exactes, ce qui
 * se prépare, se valide (D11) et s'imprime. M1 rougit ici.
 */
import { describe, it, expect } from 'vitest';
import {
	brouillonsAEnvoyer,
	brouillonsDeCote,
	etapeDuMois,
	etatDeLigne,
	lignesDuMois,
	moisCourant,
	moisDeLAdresse,
	moisDecale,
	moisEnLettres,
	moisSuivantAdmis,
	pdfConnu,
	totauxDuMois
} from './lease-month';
import { AUTRE, bail, facture, trimestreVuPlusTard } from './lease-month.test-helper';
import type { MonthLease } from './leases.types';

const JANVIER = '2027-01';
const lignes = (baux: MonthLease[], mois = JANVIER) => lignesDuMois(baux, mois);
const brouillon = (id: number, over: Partial<MonthLease> = {}) => bail(id, { invoice: facture(id * 10), ...over });
const validee = (id: number, over: Partial<MonthLease> = {}) =>
	bail(id, { invoice: facture(id * 10, { status: 'validated', invoiceNumber: `F-${id}` }), ...over });

describe('le mois', () => {
	const MIDI = new Date('2027-01-15T12:00:00Z');
	it('est celui de Zurich, non celui d’UTC', () => {
		expect(moisCourant(new Date('2027-01-31T23:30:00Z'))).toBe('2027-02');
	});
	it('se lit dans l’adresse ; illisible ou absent, le mois courant', () => {
		const lu = (q: string) => moisDeLAdresse(new URLSearchParams(q), MIDI);
		expect(lu('month=2026-11')).toBe('2026-11');
		for (const q of ['', 'month=', 'month=2026-13', 'month=2026-1', 'month=abc', 'month=2026-01-01']) {
			expect(lu(q), q).toBe('2027-01');
		}
	});
	it('se décale par-dessus l’année', () => {
		expect(moisDecale('2027-01', -1)).toBe('2026-12');
		expect(moisDecale('2026-12', 1)).toBe('2027-01');
		expect(moisDecale('1000-01', -1)).toBe('0999-12');
	});
	it('ne va pas au-delà du mois qui suit le mois courant', () => {
		expect(moisSuivantAdmis('2027-01', MIDI)).toBe(true);
		expect(moisSuivantAdmis('2027-02', MIDI)).toBe(false);
		expect(moisSuivantAdmis('2030-01', MIDI)).toBe(false);
	});
	it('s’écrit en toutes lettres', () => {
		expect(moisEnLettres('2027-02', 'fr-CH')).toBe('février 2027');
		expect(moisEnLettres('2027-02', 'de-CH')).toBe('Februar 2027');
	});
});

describe('etatDeLigne', () => {
	it('dû et sans facture : à préparer', () => {
		expect(etatDeLigne(bail(1), JANVIER)).toEqual({ genre: 'due' });
	});
	it('la facture commencée dans le mois donne son statut, même si le bail n’est plus dû', () => {
		for (const status of ['draft', 'validated', 'cancelled'] as const) {
			const b = bail(1, { due: false, periodStart: null, invoice: facture(10, { status }) });
			expect(etatDeLigne(b, JANVIER).genre).toBe(status);
		}
	});
	it('la facture commencée plus tôt est pour information, même si le bail est dû', () => {
		const b = { ...trimestreVuPlusTard(1), due: true };
		expect(etatDeLigne(b, '2027-02')).toMatchObject({ genre: 'other-month', mois: '2027-01' });
	});
	it('non dû, sans facture, période connue : non facturé depuis son début', () => {
		expect(etatDeLigne({ due: false, invoice: null, periodStart: '2027-01-01' }, '2027-03')).toEqual({
			genre: 'missed',
			depuis: '2027-01-01',
			mois: '2027-01'
		});
		expect(etatDeLigne({ due: false, invoice: null, periodStart: null }, '2027-03')).toEqual({ genre: 'none' });
	});
});

describe('les remarques', () => {
	it('« Loyer peut-être déjà facturé » : à préparer ou brouillon du mois seulement', () => {
		const autres = { otherInvoices: [AUTRE] };
		expect(lignes([bail(1, autres), brouillon(2, autres), validee(3, autres)]).map((l) => l.peutEtreFacture)).toEqual([
			true,
			true,
			false
		]);
		expect(lignes([{ ...trimestreVuPlusTard(4), ...autres }], '2027-02')[0].peutEtreFacture).toBe(false);
	});
	it('l’adresse incomplète ne se dit que sur une ligne du mois', () => {
		expect(lignes([bail(1, { tenantAddressIncomplete: true })])[0].adresseIncomplete).toBe(true);
		const info = { ...trimestreVuPlusTard(1), tenantAddressIncomplete: true };
		expect(lignes([info], '2027-02')[0].adresseIncomplete).toBe(false);
	});
});

describe('totauxDuMois', () => {
	const chiffres = (baux: MonthLease[], mois = JANVIER) => {
		const t = totauxDuMois(lignes(baux, mois));
		return Object.fromEntries(Object.entries(t).map(([k, c]) => [k, [c.nombre, c.somme.toFixed()]]));
	};
	it('nombre et somme des trois états, puis le total', () => {
		expect(chiffres([bail(1), brouillon(2), validee(3), validee(4)])).toEqual({
			due: [1, '1500'],
			draft: [1, '1500'],
			validated: [2, '3000'],
			total: [4, '6000']
		});
	});
	it('un trimestre compte 4500 en janvier et rien en février ni en mars (M1)', () => {
		const t = trimestreVuPlusTard(1);
		expect(chiffres([t], '2027-01').total).toEqual([1, '4500']);
		expect(chiffres([t], '2027-02').total).toEqual([0, '0']);
		expect(chiffres([t], '2027-03').total).toEqual([0, '0']);
	});
	it('une annulée et un montant nul ne comptent ni en nombre ni en somme', () => {
		const annulee = bail(1, { invoice: facture(10, { status: 'cancelled' }) });
		expect(chiffres([annulee, bail(2, { netAmount: null })]).total).toEqual([0, '0']);
	});
	it('additionne exactement', () => {
		const t = totauxDuMois(lignes([bail(1, { netAmount: '0.10' }), bail(2, { netAmount: '0.20' })]));
		expect(t.total.somme.toFixed()).toBe('0.3');
	});
	it('porte sur toutes les lignes, au-delà de cinquante', () => {
		expect(chiffres(Array.from({ length: 73 }, (_, i) => bail(i + 1))).due).toEqual([73, '109500']);
	});
	it('un brouillon signalé compte au mois, mais ne s’envoie pas', () => {
		const l = lignes([brouillon(1), brouillon(2, { otherInvoices: [AUTRE] })]);
		expect(totauxDuMois(l).draft.nombre).toBe(2);
		expect(totauxDuMois(brouillonsAEnvoyer(l)).draft.somme.toFixed()).toBe('1500');
		expect(brouillonsDeCote(l).map((x) => x.bail.leaseId)).toEqual([2]);
	});
});

describe('les gestes', () => {
	it('n’envoie que les brouillons du mois, 500 au plus', () => {
		const tous = [trimestreVuPlusTard(999), ...Array.from({ length: 501 }, (_, i) => brouillon(i + 1))];
		// Vu de janvier, le trimestre est du mois ; vu de février, aucun brouillon ne l'est.
		expect(brouillonsAEnvoyer(lignes(tous.slice(1)))).toHaveLength(500);
		expect(brouillonsAEnvoyer(lignes(tous, '2027-02'))).toHaveLength(0);
	});
	it('un seul bouton plein, celui de l’étape', () => {
		const signale = brouillon(8, { otherInvoices: [AUTRE] });
		expect(etapeDuMois(lignes([bail(1), brouillon(2), validee(3)]))).toBe('prepare');
		expect(etapeDuMois(lignes([brouillon(2), validee(3)]))).toBe('validate');
		expect(etapeDuMois(lignes([validee(3)]))).toBe('pdf');
		expect(etapeDuMois(lignes([signale, validee(3)])), 'un brouillon signalé ne retient pas Valider').toBe('pdf');
		expect(etapeDuMois(lignes([bail(1, { netAmount: null }), brouillon(2)])), 'sans montant').toBe('validate');
		expect(etapeDuMois(lignes([]))).toBe('pdf');
	});
	it('un loyer resté à préparer laisse des brouillons à envoyer', () => {
		expect(brouillonsAEnvoyer(lignes([bail(1), brouillon(2)]))).toHaveLength(1);
	});
});

describe('pdfConnu', () => {
	it('range chaque brouillon sous sa phrase, l’ordre permanent hors des deux', () => {
		const k = pdfConnu(
			lignes([
				bail(1, { tenantAddressIncomplete: true }),
				brouillon(2),
				brouillon(3, { otherInvoices: [AUTRE] }),
				brouillon(4, { standingOrder: true }),
				brouillon(5, { standingOrder: true, otherInvoices: [AUTRE] }),
				brouillon(6, { tenantAddressIncomplete: true })
			])
		);
		expect([k.brouillons, k.deCote]).toEqual([2, 1]);
		expect(k.absentes.map((a) => [a.ligne.bail.leaseId, a.cause])).toEqual([
			[4, 'standing'],
			[5, 'standing'],
			[6, 'address']
		]);
		expect(k.possible).toBe(false);
	});
	it('une seule facture validée imprimable suffit', () => {
		expect(pdfConnu(lignes([validee(1)])).possible).toBe(true);
		expect(pdfConnu(lignes([validee(1, { standingOrder: true })])).possible).toBe(false);
		expect(pdfConnu(lignes([validee(1, { tenantAddressIncomplete: true })])).possible).toBe(false);
	});
	it('ignore une facture d’un autre mois', () => {
		const k = pdfConnu(lignes([{ ...trimestreVuPlusTard(1, { status: 'validated' }), standingOrder: true }], '2027-02'));
		expect(k).toEqual({ possible: false, absentes: [], brouillons: 0, deCote: 0 });
	});
});
