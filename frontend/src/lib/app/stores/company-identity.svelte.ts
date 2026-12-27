/**
 * Store du nom de la comptabilité ouverte (Svelte 5 runes) — #1582 — et de son réglage « Gérer des
 * loyers et des baux » (Story 80-6, AC-14), que lit le menu.
 *
 * Le nom est `company.name`, tel que les Réglages l'enregistrent et que le PDF
 * l'imprime (jamais une recomposition de `firstName` et `lastName`, D1). Il est lu
 * par le layout `(app)` au montage (`load`), mis à jour par les Réglages quand la
 * société est adoptée (`set`, D8) et vidé au démontage (`clear`, AC8).
 *
 * Un échec de lecture n'abîme rien : le nom reste absent et l'erreur va à la
 * console (D9). Une lecture tardive ne l'emporte jamais sur un `set()` ou un
 * `clear()` survenu pendant son vol (numéro de séquence).
 */
import { fetchCompanyCurrent } from '$lib/features/settings/settings.api';
import type { CompanyJson } from '$lib/features/settings/settings.types';

let _name = $state<string | null>(null);
let _managesLeases = $state(false);
// ⚠️ Un `let` ordinaire, volontairement pas un `$state` : un `$effect` qui appelle `load()`
// dépendrait de ce que `load()` écrit et se relancerait (`effect_update_depth_exceeded`).
let seq = 0;

/** Nom rogné ; vide ou non textuel → `null` (D2). */
function normalize(value: unknown): string | null {
	if (typeof value !== 'string') return null;
	const trimmed = value.trim();
	return trimmed === '' ? null : trimmed;
}

/** Pose ce que le cadre montre de la société ; `null` : rien de lu. */
function show(company: CompanyJson | null): void {
	_name = normalize(company?.name);
	_managesLeases = company?.managesLeases ?? false;
}

export const companyIdentity = {
	/** Nom de la comptabilité ouverte, ou `null` (inconnu, en lecture, vide ou en échec). */
	get name(): string | null {
		return _name;
	},

	/** Réglage « Gérer des loyers et des baux » ; faux tant que rien n'est lu, et après un échec. */
	get managesLeases(): boolean {
		return _managesLeases;
	},

	/**
	 * Lit la société courante. Remet d'abord le nom à `null` et le réglage à faux, de façon synchrone : pendant
	 * la lecture, ou après son échec, rien ne s'affiche plutôt qu'un nom périmé (AC8).
	 * Ne propage jamais d'erreur (D9).
	 */
	async load(): Promise<void> {
		const mine = ++seq;
		show(null);
		try {
			const response = await fetchCompanyCurrent();
			if (mine !== seq) return;
			show(response.company);
		} catch (err) {
			if (mine !== seq) return;
			show(null);
			console.error('company identity: lecture de la société impossible', err);
		}
	},

	/** Pose la société adoptée par les Réglages (D8). Une lecture en vol devient sans effet. */
	set(company: CompanyJson): void {
		seq++;
		show(company);
	},

	/** Oublie la société (démontage du layout). Une lecture en vol devient sans effet. */
	clear(): void {
		seq++;
		show(null);
	}
};
