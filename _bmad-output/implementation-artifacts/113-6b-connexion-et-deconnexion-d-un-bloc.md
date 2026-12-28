# Story 113.6b : connexion, déconnexion et réglage « rester connecté », d'un bloc (#958)

Status: done

*Epic 113 (sécurité), story 113-6b ; issue de rattachement [#958](https://github.com/guycorbaz/kesh/issues/958) (`bug`, **P1**). **Release : v0.30.0**, avec la 113-3 et la 113-6a, dont elle dépend. **Sans migration.** **Contrat de l'API : sans rupture** (D2, D3).*

## Décisions du Project Lead

- **D1** (Guy, 2026-12-24) — Story issue du découpage de la 113-6 (fiche 113-6a, D1).
- **D2** (Guy, 2026-12-24) — Le refus `401 INVALID_CREDENTIALS`, code existant, se documente au guide de l'API pour la connexion ; aucune rupture du contrat.
- **D3** (Guy, 2026-12-24) — **Déconnexion : un jeton déjà renouvelé ferme toutes les sessions du compte**, côté serveur ; les autres appareils se reconnectent. La règle R017 du manuel de l'utilisateur le dit ; les notes de version portent une ligne ordinaire, sans ⚠️.
- **D4** (Guy, 2026-12-24) — L'interface ne change pas. La limite du jeton d'accès, déjà écrite au manuel (R1275), reste.
- **D5** (Guy, 2026-12-24) — Le renouvellement lit le réglage « rester connecté » comme la connexion, dans sa transaction.
- **D6** (Guy, 2026-12-24) — Erreur de la base et preuve des tests : mêmes règles qu'à la 113-6a (D4 et D5 de sa fiche).

## Story

En tant qu'**utilisateur de Kesh**,
je veux que **la connexion et la déconnexion s'écrivent d'un bloc, et que le réglage « rester connecté » se lise dans l'opération qui ouvre la session**,
afin qu'**elles suivent la même règle que le renouvellement et les gestes qui ferment les sessions d'un compte**.

## Périmètre

Deux modules de production (`kesh-db`, `kesh-api`) ; aucune migration ; aucun changement du frontend ; aucun libellé i18n neuf.

| Opération | Fichier | Critères |
|---|---|---|
| Connexion (`POST /api/v1/auth/login`) | `crates/kesh-api/src/routes/auth.rs` | AC1, AC2, AC4 |
| Déconnexion (`POST /api/v1/auth/logout`) | `crates/kesh-api/src/routes/auth.rs` | AC2, AC3 |
| Renouvellement, lecture du réglage | `crates/kesh-api/src/routes/auth.rs` | AC4 |
| Battement d'activité (`POST /api/v1/auth/activity`) | `crates/kesh-api/src/routes/auth.rs` | AC9 |
| Dépôt | `crates/kesh-db/src/repositories/installation_settings.rs`, `refresh_tokens.rs` | AC6 |

## Critères d'acceptation

1. **AC1** — La session de `POST /api/v1/auth/login` s'ouvre dans **une transaction**, sous la règle commune de la 113-6a. Le compte est relu dans cette transaction, et la réponse le décrit tel qu'il vient d'être relu. Une connexion refusée rend **`401 INVALID_CREDENTIALS`**, comptée par le limiteur de débit. La vérification du mot de passe reste hors de la transaction.
2. **AC2** (D6) — Une erreur de la base à la connexion ou à la déconnexion rend **`500 INTERNAL_ERROR`**, sans cookie de session neuf ni texte interne ; dans la transaction, le journal du serveur nomme l'opération et son étape. Le serveur ne rejoue pas la demande.
3. **AC3** (D3) — `POST /api/v1/auth/logout` s'écrit dans **une transaction**, sous la règle commune. Elle rend `204` et des cookies expirés, reste idempotente et n'exige pas de jeton d'accès. Elle ne ferme que la session présentée ; avec un jeton **déjà renouvelé**, elle ferme **toutes les sessions du compte**. Les sessions des autres comptes ne changent pas.
4. **AC4** (D5) — La connexion et le renouvellement lisent le réglage dans la transaction qui ouvre la session, avant le compte. Couper la fonction ferme toutes les sessions « rester connecté ». Fonction coupée, la demande est ignorée sans erreur.
5. **AC5** — Les tests existants restent verts sans modification de leurs assertions. Exceptions, dans le seul `refresh_tokens_repository.rs` : les appels des deux fonctions qu'AC6 adapte ou retire, et un test sans objet, retiré.
6. **AC6** — Les deux fonctions `_in_tx` neuves du dépôt et celle du battement sont documentées et testées ; celle qui reste sans appelant est retirée.
7. **AC7** (D6) — Chaque test décisif échoue, sur le code d'avant, par son assertion ; chaque mutation est tuée par un test nommé.
8. **AC8** — Les règles visibles sont aux deux manuels et au guide de l'API.
9. **AC9** — `POST /api/v1/auth/activity` ne prolonge que la session du compte et du jeton présentés, vivante et ordinaire. Ses réponses, ses refus et leur ordre ne changent pas.

## Tâches

- [x] **T1** — Tests décisifs, rouges d'abord (AC1 à AC4, AC7, AC9).
- [x] **T2** — Dépôt (AC6).
- [x] **T3** — Connexion (AC1, AC2, AC4).
- [x] **T4** — Déconnexion (AC2, AC3).
- [x] **T5** — Renouvellement, lecture du réglage ; battement d'activité (AC4, AC9).
- [x] **T6** — Manuel et guide de l'API (AC8).
- [x] **T7** — Propagation : valeurs touchées grepées dans le code, les doc-comments, les tests, `docs/` et les quatre catalogues.
- [x] **T8** — Mutations (AC7).
- [x] **T9** — Gates.

## Manuel

- **Déconnexion** (`securite.tex`, `sec:auth-jwt`) : la règle de D3, avec un renvoi à la limite du jeton d'accès (R1275).
- **R1272b** (`securite.tex`) : la règle passe à « Couper la fonction » (R1273), qui dit que la coupure ferme toutes les sessions « rester connecté ».
- **R017** (`premiers-pas.tex`) : la portée de la déconnexion, en termes simples.
- **Guide de l'API** (`docs/api-external.md`) : `401 INVALID_CREDENTIALS` pour la connexion ; la règle de la déconnexion ; la conduite après un `500`.

## Notes de version

- La connexion et la déconnexion se font d'un bloc.
- Se déconnecter laisse ouvertes les sessions des autres appareils, sauf dans un cas rare où, par sécurité, toutes les sessions du compte se ferment : il faut alors se reconnecter.
- Couper « rester connecté » ferme toutes les sessions concernées, sans exception.
- Sans migration. API : le refus `401 INVALID_CREDENTIALS` de la connexion, code existant, et la règle de `POST /auth/logout` sont documentés au guide.

## Dev Agent Record

### Agent Model Used

Opus 5.6, 2026-12-26 et 2026-12-27.

### Completion Notes List

- Seize tests neufs : quinze dans `auth_audit_e2e`, un dans `refresh_tokens_repository`. Les onze tests décisifs ont été vus rouges sur le code d'avant, chacun par son assertion, puis verts. Vingt et une mutations, toutes tuées par le test annoncé.
- AC5 : aucune assertion existante modifiée.
- Gates du 2026-12-27 : `gate-ci.sh` 10 002 passés, 0 échec, 43 ignorés ; frontend vert ; E2E complet 887 passés, 7 échecs, les sept de la KF-029 (#97).

### File List

- `crates/kesh-api/src/routes/auth.rs`
- `crates/kesh-api/tests/auth_audit_e2e.rs`, `crates/kesh-api/tests/common/barriere.rs`
- `crates/kesh-db/src/repositories/installation_settings.rs`, `refresh_tokens.rs`, `users.rs` (commentaires)
- `crates/kesh-db/tests/refresh_tokens_repository.rs`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/securite.tex`, `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex`

## Change Log

- 2026-12-24 — Fiche rédigée (Fable 5.2) ; réponses du Project Lead reportées (D3 à D5).
- 2026-12-26 — Validation terminée : passe 1 (Fable 5.2) 2 MEDIUM et 10 LOW, passe ciblée 4 LOW, passe 3 (Opus 5.6) 2 MEDIUM et 9 LOW, passe 4 (Sonnet 5.6, ciblée) 4 LOW ; findings traités. Le battement d'activité entre dans le périmètre à la passe 3 (AC9).
- 2026-12-27 — Développement (Opus 5.6).
- 2026-12-27 — Revue de code terminée. Tendance : passe 1 (Sonnet 5.6, complète) 6 LOW ; passe 2 (Opus 5.6, ciblée) 4 LOW. Findings traités. Gates verts ; story close.
- 2026-12-27 — Jointe à la v0.29.1 (décision du Project Lead) ; fiche ramenée à ses résultats.
