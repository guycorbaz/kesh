import { apiClient } from '$lib/shared/utils/api-client';
import type {
	CompanyCurrentResponse,
	CompanyJson,
	EmailTestRequest,
	EmailTestResponse,
	SessionSettings,
	UpdateCompanyAddressRequest,
	UpdateCompanyContactDetailsRequest,
	UpdateCompanyEmailRequest,
	UpdateCompanyIdeRequest,
	UpdateCompanyNameRequest,
	UpdateCurrencySettingsRequest,
	UpdateLeasesSettingsRequest,
	UpdateSessionSettingsRequest
} from './settings.types';

/**
 * Story 37-1 (AC-3) — règle la comptabilité multi-devises et ses trois comptes
 * (gains, pertes, conversion). Administrateur seul, verrou optimiste (409
 * `OPTIMISTIC_LOCK_CONFLICT`). L'activation est **irréversible** et passe les
 * exercices ouverts en multi-devises. Rend la société à jour.
 */
export async function updateCurrencySettings(
	req: UpdateCurrencySettingsRequest
): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/currency-settings', req);
}

/**
 * Story 80-6 (AC-8) — règle « Gérer des loyers et des baux », qui montre ou cache le groupe « Loyers et
 * baux » du menu. Administrateur seul, verrou optimiste. Rend la société à jour.
 */
export async function updateLeasesSettings(req: UpdateLeasesSettingsRequest): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/leases-settings', req);
}

export async function fetchCompanyCurrent(): Promise<CompanyCurrentResponse> {
	return apiClient.get<CompanyCurrentResponse>('/api/v1/companies/current');
}

/**
 * Met à jour l'e-mail de contact de la société (Reply-To des factures
 * envoyées par e-mail) — Admin-only, verrou optimiste (Story 20-3b2).
 */
export async function updateCompanyEmail(req: UpdateCompanyEmailRequest): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/email', req);
}

/**
 * Met à jour le téléphone et le site web de la société — rendus sur le PDF de
 * facture (Story 16-3a, #151). Admin-only, verrou optimiste, même patron que
 * `updateCompanyEmail`.
 */
export async function updateCompanyContactDetails(
	req: UpdateCompanyContactDetailsRequest
): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/contact-details', req);
}

/**
 * Corrige l'adresse de la société après l'assistant (Story 33-5, #909). Admin-only,
 * verrou optimiste, même patron que `updateCompanyContactDetails`.
 */
export async function updateCompanyAddress(req: UpdateCompanyAddressRequest): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/address', req);
}

/**
 * Corrige le nom de la société (Story v0190-nom-societe, #1097). Admin-only, verrou
 * optimiste, même patron que `updateCompanyAddress`.
 */
export async function updateCompanyName(req: UpdateCompanyNameRequest): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/name', req);
}

/**
 * Ajoute, corrige ou efface le numéro IDE de la société (Story 96-6, #1959). Admin-only, verrou
 * optimiste ; `ideNumber: null` efface. Le serveur seul juge la forme et la clé de contrôle.
 */
export async function updateCompanyIde(req: UpdateCompanyIdeRequest): Promise<CompanyJson> {
	return apiClient.put<CompanyJson>('/api/v1/companies/current/ide', req);
}

/**
 * Pose ou **avance** le verrou de période (Admin + Comptable, Story 24-4c).
 *
 * ⚠️ Ce point d'entrée ne peut pas reculer la borne : le serveur refuse toute
 * date antérieure ou égale à la borne courante. Reculer relève de
 * `releaseBooksLock`, réservé à l'Admin avec motif.
 */
export async function lockBooks(through: string): Promise<CompanyJson> {
	return apiClient.post<CompanyJson>('/api/v1/companies/current/books-lock', { through });
}

/**
 * **Recule ou retire** le verrou de période (Admin seul, motif obligatoire).
 * `through = null` retire le verrou entièrement.
 */
export async function releaseBooksLock(
	through: string | null,
	motif: string
): Promise<CompanyJson> {
	return apiClient.post<CompanyJson>('/api/v1/companies/current/books-lock/release', {
		through,
		motif
	});
}

/**
 * Story v0172-session (0.17.3, CR #891) — lit la durée d'inactivité de la
 * session et ses bornes (Administrateur seul).
 */
export async function fetchSessionSettings(): Promise<SessionSettings> {
	return apiClient.get<SessionSettings>('/api/v1/admin/session-settings');
}

/**
 * Enregistre la durée d'inactivité (verrou optimiste ; 409
 * `OPTIMISTIC_LOCK_CONFLICT` sur une version périmée, 400 hors bornes).
 */
export async function updateSessionSettings(
	req: UpdateSessionSettingsRequest
): Promise<SessionSettings> {
	return apiClient.put<SessionSettings>('/api/v1/admin/session-settings', req);
}

/**
 * Délai de l'e-mail d'essai (Story 66-1b, F12) : les 25 s au plus du serveur
 * (10 s de connexion, 15 s d'envoi) plus 15 s de marge pour le rendu du PDF,
 * l'audit et le réseau. Le défaut du client (30 s) laisse trop peu de marge et
 * son dépassement bascule l'écran en « serveur dégradé » ; une heure serait
 * démesurée pour une opération bornée. Pas de `retry: false` : un `POST` n'est
 * jamais rejoué par le client.
 */
export const EMAIL_TEST_TIMEOUT_MS = 40_000;

/**
 * Envoie l'e-mail d'essai (Story 66-1b, #1771) — Administrateur en session
 * seul. `200` dans les deux issues : l'échec du transport se lit dans le corps
 * (`status: 'failed'`).
 */
export async function sendTestEmail(req: EmailTestRequest): Promise<EmailTestResponse> {
	return apiClient.post<EmailTestResponse>('/api/v1/admin/email-test', req, {
		timeoutMs: EMAIL_TEST_TIMEOUT_MS
	});
}
