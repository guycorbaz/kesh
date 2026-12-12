/**
 * Politique de longueur minimale des mots de passe (#2069, Svelte 5 runes).
 *
 * Le serveur applique `KESH_PASSWORD_MIN_LENGTH` (8 à 128, défaut 12) à toute
 * saisie d'un mot de passe. Il l'expose dans `GET /health` (`passwordMinLength`,
 * présent dans les DEUX branches 200/503) ; le root layout et `pollHealth`
 * l'enregistrent ici. Les écrans (`/setup`, utilisateurs, récupération par
 * e-mail) lisent ce store et ne codent aucune longueur.
 *
 * Tant que `/health` n'a pas répondu, le store vaut **12** (le défaut du
 * serveur ; décision de Guy du 2026-12-12) : le serveur reste juge. Une valeur
 * invalide laisse le store inchangé (payload non fiable).
 *
 * ⚠️ État `$state` module-level : sûr UNIQUEMENT parce que l'app est CSR pure
 * (`ssr = false`), comme `feature-flags.svelte.ts`.
 */

/** Défaut du serveur (`KESH_PASSWORD_MIN_LENGTH`). */
const DEFAULT_MIN = 12;

let _passwordMinLength = $state<number>(DEFAULT_MIN);

export const passwordPolicy = {
	/** Longueur minimale réglée sur le serveur (12 tant que `/health` n'a pas répondu). */
	get passwordMinLength(): number {
		return _passwordMinLength;
	},

	/** Mémorise la valeur de `/health`. No-op si ce n'est pas un entier dans 8..128. */
	setPasswordMinLength(value: unknown): void {
		if (typeof value === 'number' && Number.isInteger(value) && value >= 8 && value <= 128) {
			_passwordMinLength = value;
		}
	},
};

/**
 * Miroir du serveur : la longueur se compte en points de code Unicode
 * (`chars().count()` en Rust), non en unités UTF-16 (`.length`).
 */
export function isPasswordLongEnough(password: string, min: number): boolean {
	return [...password].length >= min;
}

/**
 * Miroir de `validate_password` côté serveur : un mot de passe vide ou fait
 * seulement d'espaces est refusé (400 « ne peut pas être vide »). `\s` couvre
 * les espaces usuels ; JS et Rust divergent sur de rares caractères, dans les
 * deux sens : l'écran refuse U+FEFF, que le serveur accepte (`char::is_whitespace`
 * ne le tient pas pour blanc), et laisse passer U+0085, que le serveur refuse.
 */
export function isPasswordBlank(password: string): boolean {
	return /^\s*$/u.test(password);
}

/** Un mot de passe que les écrans laissent partir : non blanc et assez long. */
export function isPasswordAcceptable(password: string, min: number): boolean {
	return !isPasswordBlank(password) && isPasswordLongEnough(password, min);
}
