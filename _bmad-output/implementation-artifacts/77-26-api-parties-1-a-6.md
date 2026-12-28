# Story 77-26 : guide de l'API, parties 1 à 6 en langage clair (#1507)

Status: done

*Fiche courte, branche `docs/77-26-api-parties-1-a-6`, reprise sur `main` à la v0.31.0. Aucun code, aucune migration, aucun PDF.*

## Motif et périmètre

Le lecteur est un développeur qui veut réussir son premier appel en dix minutes. L'ancienne § 4 répétait le même refus en onze encadrés.
`docs/api-external.md` change, du titre à la fin de la § 6, et une phrase de `administration/securite.tex` (renvoi aux notes de version). **Les parties 7 à 10 sont identiques à `main`** (comparées par `diff`).
Tous les titres d'origine sont gardés mot pour mot. Neufs : « Les opérations fermées aux clés », « Changer de mot de passe avec une
session », « Les dates », « 6.5 Quand l'appel échoue ».

## Inventaire des règles

« api » : `crates/kesh-api/src/`. Sort : G gardée, C corrigée, N neuve, R retirée.

| Règle | Sort | Preuve |
|---|---|---|
| Mêmes routes que l'interface, une société par clé, rôle relu à chaque requête, créateur désactivé → `401` | G | api `auth/api_key.rs` (`validate_pat`), `kesh-db` `repositories/api_keys.rs:123` |
| Trace au nom de la clé | G ; l'exception du serveur MCP sort du § 1 (une clé MCP n'est pas une clé d'API) | api `audit.rs` |
| `project` = compte analytique | G | texte d'origine |
| Le cookie `kesh_access_token` passe avant l'en-tête | N | api `middleware/auth.rs` (`require_auth`) |
| 36 caractères, préfixe sensible à la casse, `kesh_mcp_` → `401`, empreinte SHA-256 | G ; « 160 bits d'entropie » R | api `auth/api_key.rs` |
| Réponse de `GET /auth/me` | N | api `routes/auth.rs` (`MeResponse`, `me`) |
| Chemin de l'écran | C : *Administration* → *Paramètres* → section *Clés API* → *Gérer* (le texte disait « Paramètres → Clés API ») | `+layout.svelte:167`, `settings/+page.svelte` |
| Nom ≤ 255, expiration en fin de jour UTC, révocation définitive | N | api `routes/api_keys.rs` ; `settings/api-keys/+page.svelte:182` |
| Clé révoquée par la réparation de la 0.13.0 | G | texte d'origine, manuel d'administration |
| Méthodes de `read` et `read-write`, plafond du rôle | G | api `middleware/auth.rs` (`is_safe_method`), `middleware/rbac.rs` |
| Ce qu'une clé `read` écrit malgré tout | N dans ce guide | manuel d'administration, `sec:api-keys` |
| Administration fermée | C : liste incomplète, refaite depuis la source | api `lib.rs`, bloc `admin_routes` et ses deux `route_layer` |
| Clés, journal d'audit, mot de passe, export, import bancaire, groupes, codes TVA en lot, PayPal, Stripe | G, réunis en un tableau | appels d'`ensure_not_pat` et sites d'`ApiKeyOperationForbidden` |
| `POST /auth/activity` fermée | N | api `routes/auth.rs:1315` |
| Créateur devenu Consultation → `403 FORBIDDEN` | G, étendue à toutes les routes de `comptable_routes` | api `lib.rs` |
| Changement de mot de passe d'un bloc, deux `401` (v0.31.0) | G, sous-titre à part | texte de `main` |
| Ce que valait chaque route avant sa fermeture | R, avec toute mention « depuis la version X » (revue P1, M4) | notes de version, annexe des versions du manuel d'administration |
| Dates : plage et refus par route | G, en tableau | api `dates_recues.rs`, `tests/dates_bornes_e2e.rs` |
| Expiration de clé `9999-12-31T23:59:59-05:00` | R : la création est fermée à l'API et l'écran n'envoie qu'un jour | api `routes/api_keys.rs` |
| Pas d'en-têtes CORS | N | aucune couche CORS dans api `lib.rs` |
| Liste paginée (20, 100 au plus), champs obligatoires d'un contact, `201` | N | api `services/carnet.rs:29-31`, `routes/contacts.rs` |
| Exemples | C : lisent `items`, contrôlent l'échec en JavaScript, adresse e-mail sous un domaine réservé | api `routes/mod.rs` (`ListResponse`) |
| Configuration « serveur MCP générique » | R : `type: http` désigne un serveur MCP, or `/api/v1` n'en est pas un | api `routes/mcp.rs` |
| Serveur MCP et clé d'API, `-32001` | G | api `mcp/textes.rs:84` |
| Refus en texte (`400`, `415`, `422`) et `423 SETUP_REQUIRED` | N | extracteur `Json` d'Axum ; api `middleware/auth.rs` |

## À la fusion

La v0.32.0 ajoute des sections à ce guide. Une route nouvelle fermée aux clés prend **une ligne** dans l'un des deux tableaux du § 4.

## Hors périmètre, pour la 77-27 et la 77-29

- § 7 compte « neuf exceptions » fermées aux clés : `/settings/api-keys` et `/auth/activity` y manquent.
- § 9 répète le tableau du § 4 et parle encore de la « v0.2 ».
- § 10 annonce des erreurs en JSON, sans les refus en texte de l'extracteur.

## Dev Agent Record

Contrôles joués : voir le Change Log. Les exemples n'ont pas été lancés contre une instance ; leur syntaxe est contrôlée (`bash -n`,
`ast.parse`, `node --check`, `json.loads`) et leurs champs sont lus au code. `langage-clair.py` ne lit pas le Markdown : la longueur des
phrases a été mesurée par un script jetable, aucune au-dessus de 25 mots.

## Change Log

- 2026-12-28 : parties 1 à 6 réécrites, gardes groupées vertes (125 sur 125, dont `textes_coherents` 82, `configuration_transmise` 35, `mcp_matrice_manuel` 2) ; `lexique_sondes` (`kesh-db`, ne lit pas ce guide), gate complet et E2E non joués ; revue à lancer.
- 2026-12-28 : revue P1 (Sonnet, 0/0/5/6) remédiée : M1 à M5, L1 à L3, L5 et L6 ; L4 va à la 77-27. Gardes de texte vertes (125 sur 125) ; passe suivante à lancer.
- 2026-12-28 : revue P2 ciblée (Opus, 0/0/1/5) remédiée, texte seul : M1 (guide et `securite.tex`), L1 à L5. `textes_coherents` à rejouer sur cette tête, résultat non connu au commit ; passe suivante à lancer.
- 2026-12-28 : revue P3 ciblée (Haiku, 0/0/1/3) remédiée au plus simple, texte seul : la phrase sur les notes de version, impossible à prouver route par route, est retirée du guide et de `securite.tex` ; le refus d'une clé `read` qui écrit est dit avec celui de l'administration ; deux phrases allégées. Passe 4 ciblée à lancer.
- 2026-12-28 : revue P4 ciblée (Sonnet, 0/0/0/2) : revue close. Une tournure du guide précisée ; le `401` de `/mcp` suppose une requête bien formée, point antérieur à la story, laissé. Tendance des passes 1 à 4 : 0/0/5/6, 0/0/1/5, 0/0/1/3, 0/0/0/2 ; modèles : Sonnet, Opus, Haiku, Sonnet.
