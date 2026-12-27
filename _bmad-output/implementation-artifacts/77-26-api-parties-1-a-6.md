# Story 77-26 : guide de l'API, parties 1 à 6 en langage clair (#1507)

Status: in-progress

*En pause le 2026-12-27, sur demande de l'orchestrateur. `docs/api-external.md` n'est pas encore modifié.*

## Où reprendre

1. **Lu** : l'ancien texte (l. 1-232), le guide de rédaction, `middleware/auth.rs`, `middleware/rbac.rs`, `auth/api_key.rs`, `routes/api_keys.rs`, la table des routes de `lib.rs`. Format de clé, portées et ordre des refus conformes au code.
2. **À lire** : `routes/contacts.rs` (exemples, forme de la liste, code de création), `auth::me`, `audit.rs` (exception MCP), `kesh-core/src/dates.rs` et `dates_recues.rs` (§ 5), libellés fr-CH de l'écran *Clés API*.
3. **Écarts relevés** : la liste des opérations d'administration de la § 4 est incomplète (`lib.rs` l. 334-735 : sauvegardes, sessions, serveur MCP, déverrouillage des livres, dégel d'un compte, réouverture d'un décompte de TVA, annulation d'un rappel, PDF refigé, lots de paiement…) ; le cookie `kesh_access_token` passe avant l'en-tête `Authorization` ; `423 SETUP_REQUIRED` tant qu'aucun utilisateur n'existe.
4. **À écrire** : l'inventaire des règles, puis les six parties. § 4 : un tableau unique des opérations fermées aux clés (opération, route, code). Garder les numéros § 1 à § 6 : les parties 7 à 10 renvoient surtout à la § 4, et `dates_bornes_e2e.rs:1529` à la § 5.
5. **Gardes à tenir** dans ce guide : G4-ter, G6, « en commençant par le plus récent », aucune story nommée (#1274), G25 (jamais « projet »). Puis l'exécution groupée des gardes, la fiche et le registre à `review`. Aucun contrôle joué à ce jour.
