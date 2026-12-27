# Story 113.6a : renouvellement d'une session et réinitialisation d'urgence, d'un bloc (#958)

Status: done

*Epic 113 (sécurité), story 113-6a ; issue de rattachement [#958](https://github.com/guycorbaz/kesh/issues/958) (`bug`, **P1**). **Release : v0.29.1**, avec la 113-3 et la 113-6b. **Sans migration.** **Contrat de l'API : sans rupture** (D3). Elle se développe au-dessus de la 113-3 ; la 113-6b se développe au-dessus d'elle.*

## Décisions du Project Lead

- **D1** (Guy, 2026-12-24) — La story 113-6 se découpe en **113-6a** (renouvellement, réinitialisation d'urgence) et **113-6b** (connexion, déconnexion, réglage « rester connecté »), par la règle de splitting préventif du `CLAUDE.md`. Les deux partent ensemble, dans la v0.29.1 (décision du 2026-12-27).
- **D2** (Guy, 2026-12-24) — **Réinitialisation d'urgence : si une étape échoue, rien ne change et Kesh ne démarre pas** ; il faut lever la cause et relancer, ou retirer les variables de `.env` pour démarrer sans réinitialiser.
- **D3** (Guy, 2026-12-24) — Le refus `401 INVALID_REFRESH_TOKEN`, code existant, se documente au guide de l'API ; aucune rupture du contrat.
- **D4** (Guy, 2026-12-24) — **Si une erreur de la base interrompt l'opération : `500`, écrit au journal du serveur avec le nom de l'opération ; pas de rejeu automatique.**
- **D5** (Guy, 2026-12-24) — Les tests décisifs se prouvent par exécution : rouges par leur assertion avant le correctif, verts après, rouges sous les mutations qui leur sont rattachées.

## Story

En tant qu'**utilisateur de Kesh**,
je veux que **le renouvellement d'une session et la réinitialisation d'urgence du mot de passe administrateur s'écrivent d'un bloc**,
afin que **le renouvellement et les gestes qui ferment les sessions d'un compte suivent une même règle**.

## Périmètre

Deux modules de production (`kesh-db`, `kesh-api`) ; aucune migration ; aucun changement du frontend ; aucun libellé i18n neuf.

| Opération | Fichier | Critères |
|---|---|---|
| Renouvellement (`POST /api/v1/auth/refresh`) | `crates/kesh-api/src/routes/auth.rs` | AC1 à AC3 |
| Présentation d'un jeton déjà renouvelé | `crates/kesh-api/src/routes/auth.rs` | AC4 |
| Réinitialisation d'urgence au démarrage | `crates/kesh-api/src/auth/bootstrap.rs` | AC5, AC6 |
| Dépôt | `crates/kesh-db/src/repositories/refresh_tokens.rs`, `users.rs` | AC8 |

Hors périmètre : la connexion, la déconnexion et le réglage « rester connecté » (113-6b).

## Critères d'acceptation

1. **AC1** — `POST /api/v1/auth/refresh` s'écrit dans **une seule transaction**. Le compte se lit dans cette transaction : le rôle et la société du jeton d'accès en viennent. Un renouvellement refusé rend **`401 INVALID_REFRESH_TOKEN`**, sans `Set-Cookie`, sans session neuve. Les cookies ne se posent qu'après le commit.
2. **AC2** (D4) — Une erreur de la base au renouvellement rend **`500 INTERNAL_ERROR`**, sans `Set-Cookie` ni texte interne ; dans la transaction, le journal du serveur nomme l'opération et son étape ; la session se renouvelle encore. Le serveur ne rejoue pas la demande.
3. **AC3** — Le renouvellement et les gestes qui ferment les sessions d'un compte suivent la règle commune, décrite au doc-comment de `refresh` ; un test le vérifie sur les routes réelles.
4. **AC4** — La présentation d'un jeton déjà renouvelé garde sa réponse (`401 INVALID_REFRESH_TOKEN`), sa fermeture des sessions du compte et son entrée `auth.session_theft_detected` ; elle suit la règle commune.
5. **AC5** (D2) — Le nouveau mot de passe, l'entrée `admin_break_glass_reset` et la fermeture des sessions du compte (motif `password_change`) s'écrivent dans la **même** transaction. Si l'une échoue, `ensure_admin_user` rend une erreur et rien n'a changé ; Kesh ne démarre pas. L'erreur ne contient ni mot de passe ni empreinte ; le message « Recovery effectué » ne s'écrit qu'après le commit.
6. **AC6** — Les quatre tests `bootstrap_recovery_*` restent verts ; après une réinitialisation réussie, le compte n'a plus aucune session vivante.
7. **AC7** — Les tests existants du renouvellement, de « rester connecté » et du battement restent verts sans modification de leurs assertions. Un renouvellement sur un compte inactif rend `401`.
8. **AC8** — Les trois fonctions `_in_tx` neuves du dépôt sont documentées et testées ; celle qui révoque une session la désigne par son identifiant.
9. **AC9** (D5) — Chaque test décisif échoue, sur le code d'avant, par son assertion ; chaque mutation est tuée par un test nommé.
10. **AC10** — Les règles visibles sont au manuel d'administration et au guide de l'API.

## Tâches

- [x] **T1** — Tests décisifs, rouges d'abord (AC1 à AC5, AC9).
- [x] **T2** — Dépôt (AC8).
- [x] **T3** — Renouvellement (AC1 à AC3).
- [x] **T4** — Jeton déjà renouvelé (AC4).
- [x] **T5** — Réinitialisation d'urgence (AC5, AC6).
- [x] **T6** — Manuel et guide de l'API (AC10).
- [x] **T7** — Propagation : valeurs touchées grepées dans le code, les doc-comments, les tests, `docs/` et les quatre catalogues.
- [x] **T8** — Mutations (AC9).
- [x] **T9** — Gates.

## Manuel

- **R1341** (`premier-demarrage.tex`) : la réinitialisation se fait d'un bloc ; si une étape échoue, rien n'est changé et Kesh ne démarre pas ; ce qu'il faut faire. Les deux puces voisines portent la réserve « quand la réinitialisation aboutit ».
- **Guide de l'API** (`docs/api-external.md`) : `401 INVALID_REFRESH_TOKEN`, ses cas et ce que le client en fait ; la conduite après un `500`.
- À la release, `admin-manual.pdf` aplati ne contient plus « remplace quand même le mot de passe ».

## Notes de version

- Le renouvellement d'une session se fait d'un bloc.
- La réinitialisation d'urgence du mot de passe administrateur ferme les sessions du compte dans la même opération que le changement : si une étape échoue, rien ne change et Kesh ne démarre pas (erreur au journal) ; il faut lever la cause et relancer.
- Sans migration. API : le refus `401 INVALID_REFRESH_TOKEN`, code existant, est documenté au guide.

## Dev Agent Record

### Agent Model Used

Fable 5.2, 2026-12-26.

### Completion Notes List

- Onze tests neufs : dix dans `auth_audit_e2e`, un dans `refresh_tokens_repository` ; une assertion ajoutée à `bootstrap_recovery_diff_hash_resets`.
- Les neuf tests décisifs ont été vus rouges sur le code d'avant, chacun par son assertion, puis verts ; les cinq tests à répéter, verts cinquante fois sur cinquante. Quinze mutations, toutes tuées par le test annoncé.
- Écart au dessin, décidé au développement : la session renouvelée est désignée par son identifiant (AC8).
- Gates du 2026-12-26 : `gate-ci.sh` 9987 passés, 0 échec, 43 ignorés ; frontend vert ; E2E complet 887 passés, 7 échecs, les sept de la KF-029 (#97).

### File List

- `crates/kesh-db/src/repositories/refresh_tokens.rs`, `users.rs`
- `crates/kesh-db/src/test_fixtures.rs`
- `crates/kesh-db/tests/refresh_tokens_repository.rs`
- `crates/kesh-api/src/routes/auth.rs`
- `crates/kesh-api/src/auth/bootstrap.rs`
- `crates/kesh-api/tests/auth_audit_e2e.rs`
- `crates/kesh-api/tests/common/mod.rs`, `barriere.rs` (nouveau)
- `docs/manual/fr/chapitres/administration/premier-demarrage.tex`
- `docs/api-external.md`

## Change Log

- 2026-12-24 — Fiche rédigée (Fable 5.2).
- 2026-12-26 — Validation terminée : passe 1 (Opus 5.5) 1 MEDIUM et 12 LOW, passe ciblée 5 LOW, passe 2 (Fable 5.2) 13 LOW, passe ciblée 4 LOW ; findings traités, un écarté (réfuté).
- 2026-12-26 — Développement (Fable 5.2).
- 2026-12-26 — Revue de code terminée. Tendance : passe 1 (Opus 5.5, complète) 1 MEDIUM et 7 LOW ; passe 2 (Fable 5.2, complète) 5 LOW ; passe 3 (Sonnet 5.5, ciblée) aucun. Findings traités. Gates verts ; story close.
- 2026-12-27 — Jointe à la v0.29.1 (décision du Project Lead) ; fiche ramenée à ses résultats.
