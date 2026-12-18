/**
 * Story 82-3c (AC-1 bis, C-82-3c-9) — le contrat entre la **coque** de l'écran
 * (`VatRecodingScreen.svelte`) et ses **onglets** : la coque tient la période, les codes par
 * date, la méthode de l'année, le dialogue d'accusé et le compte rendu ; un onglet tient ses
 * filtres propres, sa page et sa sélection, et confie l'envoi à la coque (`appliquer`).
 * 82-4b ajoute son onglet par la table `ONGLETS` de la coque, sans retoucher ce contrat.
 */

import type { Component } from 'svelte';
import { goto } from '$app/navigation';
import { page } from '$app/state';
import type { VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { CodesParDate } from './vat-recoding-codes.svelte';
import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
import type { Avertissement } from './vat-recoding';
import type { CorpsLot, InfoEcriture, ReponseLot } from './vat-recoding-envoi';

/** La période partagée par les onglets (dates `AAAA-MM-JJ`). */
export interface Periode {
	from: string;
	to: string;
}

/** Les libellés du compte rendu, paramètres de `VatRecodingReport` (82-4b : « appariées »). */
export interface LibellesRapport {
	/** « N écritures recodées ». */
	reussies: (n: number) => string;
	/** « M refusées ». */
	refusees: (n: number) => string;
	/** « la contre-passation n° … n'a pas été recodée ». */
	paireUnCote: (numero: string) => string;
	/** La ligne d'un refus ou d'un avertissement : « Écriture n° … : motif ». */
	ligne: (numero: string, motif: string) => string;
	/** Le bouton du rejeu de l'accusé : « Confirmer et réessayer ». */
	rejeu: () => string;
}

/** L'accusé que l'aperçu annonce avant l'envoi. */
export interface AccuseAnnonce {
	/** Écritures concernées. */
	nombre: number;
	/** Borne du verrou la plus tardive (`AAAA-MM-JJ`), ou `null`. */
	borne: string | null;
	/** Plage des dates des écritures concernées. */
	du: string;
	au: string;
}

/**
 * Ce qu'un onglet confie à la coque pour appliquer sa sélection. Générique sur le corps du lot
 * (Story 82-4b : le recodage, `CorpsApplication` par défaut ; l'appariement, `CorpsAppariement`).
 */
export interface DemandeApplication<C extends CorpsLot = CorpsLot> {
	/** Les lots, sans accusé (la coque le pose après la confirmation). */
	lots: C[];
	/** L'accusé annoncé par l'aperçu, ou `null` si aucune écriture ne l'exige. */
	accuse: AccuseAnnonce | null;
	/**
	 * L'appel d'un lot. Écrit en méthode (paramètre bivariant) : une demande d'un corps précis
	 * se range parmi les demandes de la coque.
	 */
	envoyer(corps: C): Promise<ReponseLot>;
	/** Ce que l'onglet sait d'une écriture envoyée. */
	info: (entryId: number) => InfoEcriture | null;
	libelles: LibellesRapport;
	/**
	 * La mise en texte d'un avertissement au compte rendu ; absente : celle du recodage
	 * (`avertissementApercu`). L'appariement passe la sienne (C-82-4b-10).
	 */
	avertir?: (w: VatEntryWarning) => Avertissement;
	/** Relit la page affichée après le compte rendu. */
	relire: () => void | Promise<void>;
}

/** Ce que la coque offre à ses onglets. */
export interface ContexteRecodage {
	/** La période partagée (objet réactif tenu par la coque). */
	periode: Periode;
	/** Les chargeurs de codes par date d'écriture. */
	codes: CodesParDate;
	/** La méthode de l'année civile de `date` ; `null` sans année réglée ou en échec de lecture. */
	methodeALaDate: (date: string) => VatMethod | null;
	/** Vrai dès que la lecture des réglages a abouti ou échoué. */
	readonly reglagesLus: boolean;
	/** Vrai pendant tout un envoi (aucun double envoi). */
	readonly envoiEnCours: boolean;
	/** Envoie la sélection d'un onglet : accusé, lots, compte rendu, relecture. */
	appliquer: <C extends CorpsLot>(onglet: string, demande: DemandeApplication<C>) => Promise<void>;
}

/** Les propriétés d'un composant d'onglet. */
export interface ProprietesOnglet {
	ctx: ContexteRecodage;
	/** Change quand la coque vide les résultats de l'onglet (application dans un autre). */
	remise: number;
}

/**
 * Story 82-4b — passe à l'onglet `id` de l'écran : `?vue=` posé sur l'URL courante (ses autres
 * paramètres gardés), sans défilement ni perte du focus (`goto`, sans `replaceState`). Chemin
 * commun de la barre de la coque et du lien de la raison `VAT_LINE_TO_PAIR`.
 */
export function allerALaVue(id: string): Promise<void> {
	const url = new URL(page.url);
	url.searchParams.set('vue', id);
	return goto(url, { noScroll: true, keepFocus: true });
}

/** Le bouton de l'onglet `id` dans la barre de la coque (`null` sans barre). */
export function boutonDOnglet(id: string): HTMLElement | null {
	return document.getElementById(`vat-recoding-tab-${id}`);
}

/** Un onglet de l'écran. */
export interface Onglet {
	/** Valeur de `?vue=`. */
	id: string;
	libelle: () => string;
	composant: Component<ProprietesOnglet>;
}
