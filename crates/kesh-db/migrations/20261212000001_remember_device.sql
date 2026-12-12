-- Story 2067a (#2067) — sessions « rester connecté » : le serveur.
--
-- `refresh_tokens.remember_device` : la marque d'une session « rester
-- connecté ». Pour une ligne marquée, `expires_at` porte l'échéance ABSOLUE
-- (connexion + D) et non une échéance d'inactivité ; le battement ne l'écrit
-- jamais, le renouvellement la recopie.
--
-- `_kesh_installation_settings` : l'interrupteur de la fonction (activée par
-- défaut) et la durée maximale D, de 1 à 30 jours (30 par défaut), réglés par
-- l'Administrateur dans Administration → Paramètres → Session. Aucune ligne
-- n'est posée : tant que rien n'est enregistré, le dépôt rend les défauts du
-- code (comme pour la durée d'inactivité).
--
-- Aucune clause AFTER : une position relative à une colonne d'une autre
-- migration rendrait l'équivalence de schéma dépendante de l'ordre
-- d'application.
--
-- Politique (CLAUDE.md § Migration breaking policy) : NON BREAKING —
-- `ADD COLUMN` avec défaut ; un binaire 0.26.x lit ces deux tables par colonnes
-- explicites et écrit sans les colonnes neuves (défauts) : pas de bump de
-- `kesh_version_min_required`. Comme toute migration, elle empêche la 0.26.1 de
-- démarrer (sqlx : migration appliquée inconnue) ; le retour passe par la
-- sauvegarde d'avant la mise à jour, ou par le SQL suivant puis le retrait de
-- la ligne de `_sqlx_migrations` :
--   ALTER TABLE _kesh_installation_settings
--       DROP CONSTRAINT chk_kesh_installation_settings_remember_days,
--       DROP COLUMN remember_device_days,
--       DROP COLUMN remember_device_enabled;
--   ALTER TABLE refresh_tokens DROP COLUMN remember_device;
--
-- Idempotence : tracked-by-sqlx (docs/migrations-idempotence-audit.md).
-- Triage P7 : aucune écriture de données (DDL seul), rien à trier.

ALTER TABLE refresh_tokens
    ADD COLUMN remember_device BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE _kesh_installation_settings
    ADD COLUMN remember_device_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN remember_device_days INT NOT NULL DEFAULT 30,
    ADD CONSTRAINT chk_kesh_installation_settings_remember_days
        CHECK (remember_device_days BETWEEN 1 AND 30);
