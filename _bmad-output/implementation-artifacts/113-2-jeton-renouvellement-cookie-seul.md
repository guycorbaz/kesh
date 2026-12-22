# Story 113.2 : le jeton de renouvellement ne voyage plus que par le cookie (#2070)

Status: drafted

*Epic 113 (sécurité, v0.29.0), story 113-2 ; issue [#2070](https://github.com/guycorbaz/kesh/issues/2070) (`technical-debt`, **P1** depuis le 2026-12-21). **Sans migration.** **Rupture du contrat de l'API** (un champ retiré de réponses) : ⚠️ en tête des notes de version, release `b` (CLAUDE.md § *Versions de l'API*) ; la v0.29.0 est déjà `b`. Fiche rédigée le 2026-12-22 (Sonnet 5.5) ; code lu sur `epic/113-securite` à `636d54175`. Confidentialité (fichier d'epic) : cette fiche ne dit rien de plus que l'issue publique.*

## Questions pour Guy (avant le développement ; sans réponse, la recommandation s'applique et le Dev Agent Record le dit)

1. **`PUT /auth/password` perd-il aussi le champ ?** L'issue nomme `login`, `refresh` et `setup`. Or `change_password` rend la **même structure** `RefreshResponse` que `refresh` (`routes/auth.rs:790`, construction `:884-887`, `refresh_token: new_refresh_token`) : retirer le champ de `RefreshResponse` le retire aussi du changement de mot de passe, et le garder là demanderait une seconde structure pour conserver le défaut. *Recommandation* : **oui, les quatre réponses**, même défaut, même cookie posé (`:879`) ; le guide (`crates/kesh-api/README.md:129`) montre aujourd'hui ce champ pour cette route.
2. **Les corps de requête** (`LogoutRequest`, `RefreshRequest`, `refresh_token` facultatif, `auth.rs:237-247` et `:450-457`) : le serveur accepte encore le jeton dans le corps, **après** le cookie (`:499-501`). Le manuel d'administration décrit ce chemin pour les clients hors navigateur (`securite.tex:61` : « renouvelle son jeton par le corps de la requête »). *Recommandation* : **les garder** (l'issue ne vise que les réponses ; les retirer serait une seconde rupture, et rien n'est lu dans le corps qu'un script n'ait lui-même envoyé). Un client hors navigateur lit alors le jeton dans l'en-tête `Set-Cookie` (`kesh_refresh_token`) au lieu du corps, et peut le renvoyer au corps ou par `Cookie:`. Le manuel l'écrit (AC9). Si Guy préfère les retirer, ce sera une story à part.
3. **Ordre avec la 111-3** (la fiche cite `routes/auth.rs:1200`, `forgot_password`, parmi ses hypothèses) : la 113-2 touche `LoginResponse`, `RefreshResponse` et trois constructions, loin de `forgot_password` ; *recommandation* : 113-2 d'abord (ordre de l'epic), la 111-3 reprend ; conflit de texte attendu nul.

## Story

En tant qu'**utilisateur de Kesh**,
je veux que **le jeton de renouvellement de ma session n'existe, côté navigateur, que dans le cookie `HttpOnly`**,
afin qu'**un script de la page ne puisse jamais le lire dans une réponse de l'API**.

## Prémisse vérifiée au code

- **Exacte.** `LoginResponse.refresh_token` (`routes/auth.rs:219`) est sérialisé en `refreshToken` (`rename_all = "camelCase"`, `:216`) ; `RefreshResponse.refresh_token` (`:472`) de même. Le cookie `kesh_refresh_token` est posé en parallèle (`build_auth_cookies`, `:110-130`, `HttpOnly`). Le frontend ne lit pas le champ : `login/+page.svelte:62` et `features/setup/setup.api.ts:14` ne le déclarent que dans un type ; `shared/utils/api-client.ts:139` ne valide que `expiresIn` ; `auth.svelte.ts:272` : « Pas de body refresh_token ».
- **L'ensemble clos des sites qui émettent le champ** (`grep -rnE "refresh_token" crates/kesh-api/src/routes`, recompté) : **quatre constructions, deux structures**. `LoginResponse` : `routes/auth.rs:401-404` (`login`) et `routes/setup.rs:322-324` (`/setup/admin`, la variable `refresh_token` `:299`) ; `RefreshResponse` : `auth.rs:638-641` (`refresh`) et `:884-887` (`change_password`, Question 1). Aucune autre route ne sérialise un jeton de renouvellement (`grep -rn "RefreshResponse\|LoginResponse" crates/kesh-api/src` : ces seuls sites).
- **L'ensemble clos des lecteurs du champ** (`grep -rnE "refresh_?[tT]oken" crates frontend/src frontend/tests docs scripts website README.md`, hors `kesh-db` et sans rapport avec la colonne `refresh_tokens`) :
  - **Rust, tests** — le champ lu dans un **corps de réponse** (`["refreshToken"]`) : `auth_e2e.rs` 11 lignes (`:238`, `:623`, `:663`, `:881`, `:1011`, `:1032`, `:1035`, `:1082`, `:1496`, `:1552`, `:1838`) ; `remember_device_e2e.rs` 5 (`:164`, `:307`, `:576`, `:812`, `:855`) ; `session_idle_e2e.rs` 4 (`:164`, `:346`, `:606`, `:639`) ; `auth_audit_e2e.rs` 3 (`:57`, `:420`, `:571`) ; `users_e2e.rs` 2 (`:928`, `:1433`) ; `auth_cookies_e2e.rs` 1 (`:377`, avec `.expect("… refreshToken (D1)")`). **Six binaires, 26 lignes.** Les autres occurrences de `"refreshToken"` de ces fichiers et de `admin_full_import_e2e.rs` (`:5596`, `:8432`) **envoient** un jeton dans un corps de requête (fallback conservé, Question 2) ou le tirent de la base : inchangées. `setup_admin_e2e.rs` ne lit que le cookie (`:184`, `:639`) : gagne une assertion d'absence.
  - **Frontend** — types : `routes/login/+page.svelte:62`, `features/setup/setup.api.ts:14` ; maquettes de réponse de tests : `login/login-page.test.ts:89`, `:121`, `features/setup/setup.api.test.ts:22`, `shared/utils/api-client.test.ts:192`, `:222`, `:317`, `:366`, `:531`, `:936` ; commentaires qui disent que le corps « conserve » le jeton : `api-client.ts:135-137`, `auth.svelte.ts:7`. Inchangés : `STORAGE_KEY_REFRESH_TOKEN` (`auth.svelte.ts:108`, purge d'une clé de stockage ancienne, `:257`, `:288`, `:331`), `VatAnnualReconciliation` (`refreshToken` = prop sans rapport).
  - **E2E Playwright** : aucune spec ne lit le champ (`xss-token-protection.spec.ts:70` lit `localStorage`, `setup.spec.ts:68` le cookie).
  - **Scripts** : `scripts/recette-montee.sh:374` ne lit que `.accessToken`. **Serveur MCP** (`crates/kesh-api/src/mcp/`, clés `kesh_mcp_`, « sans session », `mcp/mod.rs:3`) : aucune lecture ni émission du jeton (`grep -rniE "refresh" crates/kesh-api/src/mcp` vide). **Autres crates** : aucun.
  - **Documentation** : `crates/kesh-api/README.md` `:90` (login), `:108` (refresh), `:129` (password) montrent le champ en réponse (`:103`, `:146` : corps de requête, conservés) ; `docs/TOKEN-STORAGE-SECURITY.md:49`, `:67-68` (document historique déjà marqué obsolète en tête : ligne de renvoi, pas de réécriture) ; **`docs/api-external.md` ne documente le champ nulle part** (aucune occurrence) : il manque la règle, voir AC9 ; manuel : `securite.tex:61`, qui décrit le renouvellement par le corps.
- **Aucune migration** ; aucune route ajoutée ni retirée ; attributs du cookie (`Path=/api/v1/auth`, `HttpOnly`, `SameSite`, `Max-Age`) inchangés.

## Critères d'acceptation

1. **AC1 (login)** : la réponse de `POST /auth/login` ne porte ni `refreshToken` ni `refresh_token` ; elle porte toujours `accessToken`, `expiresIn`, `userId`, `username`, `role`, `idleTimeoutMinutes`, `idleExpiresIn`, `rememberDevice` ; le cookie `kesh_refresh_token` est posé, `HttpOnly`.
2. **AC2 (refresh)** : même assertion pour `POST /auth/refresh` ; le cookie posé est un jeton **neuf** (rotation), différent du précédent.
3. **AC3 (setup)** : même assertion pour `POST /setup/admin` ; cookie posé.
4. **AC4 (changement de mot de passe, selon Q1)** : même assertion pour `PUT /auth/password` ; cookie posé.
5. **AC5 (renouvellement par le cookie seul)** : `POST /auth/refresh`, en-tête `Cookie: kesh_refresh_token=<jeton lu dans le Set-Cookie du login>`, **corps vide**, répond `200` ; l'ancien jeton est révoqué (`revoked_reason = 'rotation'`), le neuf actif.
6. **AC6 (client hors navigateur, selon Q2)** : un jeton lu dans le `Set-Cookie` puis renvoyé **dans le corps** (`refreshToken`) renouvelle encore la session ; `logout` par le corps révoque encore. Aucune autre assertion existante ne change.
7. **AC7 (garde de forme)** : un test unitaire sérialise `LoginResponse` et `RefreshResponse` et affirme qu'**aucune clé ne contient `refresh`** (attrape un champ rajouté plus tard).
8. **AC8 (frontend)** : types et maquettes sans `refreshToken` ; `npm run check`, tests unitaires, E2E complet inchangés ; une assertion Playwright (dans `security/xss-token-protection.spec.ts`) : la réponse du `POST /auth/login` émis par l'écran ne contient pas `refreshToken` (testid de l'écran, jamais un libellé), le cookie reste `HttpOnly`.
9. **AC9 (documentation, une règle une fois)** : voir § *Manuel*.
10. **AC10 (aucune migration)** : `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé.

## Tâches

- [ ] **T0** — Relire les lignes citées à la tête de la branche ; lire la réponse de Guy aux Questions 1 et 2 ; sans réponse, appliquer les recommandations et le dire au Dev Agent Record.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2070`) :
  - [ ] Helper `common::refresh_cookie(&reqwest::Response) -> String` (lit `Set-Cookie`, `kesh_refresh_token=…`, patron `auth_cookies_e2e.rs:226`, `setup_admin_e2e.rs:639`) dans `tests/common/mod.rs`.
  - [ ] `auth_e2e.rs` : AC1, AC2, AC4 (absence du champ + cookie), AC5 (cookie seul, corps vide), AC6 (corps, jeton issu du cookie). `setup_admin_e2e.rs` : AC3. Test unitaire AC7 dans `routes/auth.rs` (module `tests`). **Chaque test nomme sa mutation** (M1-M6).
  - [ ] E2E Playwright AC8.
- [ ] **T2 — Le serveur** : retirer `refresh_token` de `LoginResponse` et `RefreshResponse` ; les quatre constructions ne passent plus que par le cookie (`build_auth_cookies` reçoit déjà le jeton) ; supprimer la variable devenue inutile de `setup.rs` si le compilateur le dit ; mettre à jour les doc-comments (`auth.rs:205-213` : retirer « `access_token`/`refresh_token` conservés en body pour rétro-compat des 19+ tests », `:469`, `setup.rs:19`) sans scénario d'attaque.
- [ ] **T3 — Migrer les 26 lectures de tests** (inventaire du § *Prémisse*) vers `common::refresh_cookie(&resp)`, sans changer ce que chaque test prouve ; `auth_cookies_e2e.rs:377-379` retire le message « (D1) ».
- [ ] **T4 — Le frontend** : retirer `refreshToken` des deux types et des maquettes ; réécrire les deux commentaires (`api-client.ts:135-137`, `auth.svelte.ts:7`).
- [ ] **T5 — Propagation** : `grep -rnE "refresh_?[tT]oken" crates frontend docs scripts` (valeur, pas formulation) : tout site restant se corrige ou se déclare ; `crates/kesh-api/README.md` `:90`, `:108`, `:129` ; `docs/TOKEN-STORAGE-SECURITY.md` : une ligne de renvoi en tête, sans réécrire l'historique.
- [ ] **T6 — Manuel et guide de l'API** : § *Manuel*.
- [ ] **T7 — Gates** : ciblé entre deux passes (`cargo nextest run -E 'binary(auth_e2e) | binary(auth_cookies_e2e) | binary(auth_audit_e2e) | binary(remember_device_e2e) | binary(session_idle_e2e) | binary(users_e2e) | binary(setup_admin_e2e)'`, `npx vitest run src/lib/shared src/lib/features/setup src/routes/login`, `npm run check`) ; **gate complet et E2E complet** au dernier commit de code. Pas de recette visuelle (aucun contrôle visible ne change).

## Mutations (le code de production, chaque test doit rougir)

- **M1** rajouter `refresh_token` à `LoginResponse` (`auth.rs:219`) : AC1 et AC7 rougissent.
- **M2** idem à `RefreshResponse` : AC2, AC4, AC7.
- **M3** rendre le jeton dans le corps de `/setup/admin` (`setup.rs:322`) : AC3.
- **M4** n'en rendre que `change_password` (garder le champ à `:884`) : AC4.
- **M5** supprimer la lecture du cookie dans `refresh` (`auth.rs:499`, ne garder que le corps) : AC5.
- **M6** ne plus poser le cookie de renouvellement à la connexion (`build_auth_cookies`, `:125`) : AC1 (cookie) et AC5.

## Manuel

Règles visibles (règle du 2026-12-01), **écrites une fois**, renvoi `\ref` ailleurs. Marqueur **R1877** (le plus haut relevé sur `epic/113`, `epic/111`, `epic/112` et la branche de la 0.28.0 le 2026-12-22 est R1876 ; la 113-1 prend R1861-R1864) ; contrôle à la fusion : `git grep -ohE '% R1877\b' docs/manual | sort | uniq -c` = 1.

- `docs/manual/fr/chapitres/administration/securite.tex:61` (« Clients hors navigateur ») : remplacer « renouvelle son jeton par le corps de la requête » par la règle exacte : **le jeton de renouvellement n'est rendu que dans le cookie `kesh_refresh_token` (en-tête `Set-Cookie`), jamais dans le corps des réponses de `login`, `refresh`, du changement de mot de passe et de l'assistant de premier administrateur ; un client hors navigateur le lit dans cet en-tête et le renvoie par `Cookie:` ou, à défaut, dans le corps de la requête (`refreshToken`)**. La phrase sur la prolongation (session non prolongée par un client hors navigateur) reste telle quelle (R1277). — **R1877**.
- `docs/api-external.md`, § *Les sessions « rester connecté »* (`:2918`) ou une rubrique voisine « Session par jeton » : la même règle, en une phrase, avec la liste des quatre routes ; **⚠️ rupture** nommée en tête des notes de version.
- Annexe « Ce qui a changé » : entrée de la v0.29.0 (à la release, pas dans la story).
- Contrôle : PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), `refresh` et `corps de la requête` ; aucune phrase ne doit dire que le jeton figure dans la réponse.

## Version, modules

Aucune migration ; rupture `b` annoncée, release `b` déjà acquise. **Modules** (production) : `kesh-api` (`routes/auth.rs`, `routes/setup.rs`) ; frontend `app/stores` (commentaire), `features/setup`, `routes/login`, `shared/utils` (types et commentaires seulement) — deux modules à code exécutable changé (un crate, aucun domaine frontend exécutable), sous la borne de cinq. Aucune règle de splitting en jeu.

## Recoupements

- 111-3 : voir Question 3. 111-1, 111-8, 111-9, 112-1, 112-2 : `docs/api-external.md`, zones distinctes ; le second arrivé résout.
- 112-1 : `securite.tex` (étiquette `\label{sec:securite}`) ; garder les deux côtés. 113-1 et 113-3 : même fichier, autres paragraphes.
- Contributeur (Epics 85-87) : aucun fichier commun ; ses tests lisent-ils `refreshToken` ? (question de l'epic à son agent).

## Notes de version

*(À publier après la mise à jour du NAS.)* ⚠️ **Contrat de l'API** : le jeton de renouvellement n'est plus rendu dans le corps des réponses de `POST /api/v1/auth/login`, `POST /api/v1/auth/refresh`, `PUT /api/v1/auth/password` et `POST /api/v1/setup/admin` (champ `refreshToken` retiré) ; il ne voyage que par le cookie `kesh_refresh_token`. Un client hors navigateur le lit dans l'en-tête `Set-Cookie`. La demande de renouvellement ou de déconnexion accepte toujours le jeton par le cookie ou par le corps.

## Dev Notes

- **Ne pas toucher aux corps de requête** (Question 2) ni à `STORAGE_KEY_REFRESH_TOKEN` (purge de stockage ancien).
- **Valeur, pas formulation** : après le patch, `grep -rnE "refreshToken|refresh_token" crates/kesh-api/src/routes frontend/src` ne doit plus montrer que les lectures de cookie et les corps de requête.
- `#[sqlx::test(migrations = "../kesh-db/test-schema")]` pour tout test neuf.
- Ne pas logger les jetons : les `Debug` manuels (`auth.rs:242-254`, `:459-465`) restent.

### References

- [Source: crates/kesh-api/src/routes/auth.rs#110-130, #205-262, #396-412, #450-480, #499-501, #632-650, #790, #872-895]
- [Source: crates/kesh-api/src/routes/setup.rs#19, #299-324]
- [Source: crates/kesh-api/tests/auth_e2e.rs ; auth_cookies_e2e.rs#226, #377 ; setup_admin_e2e.rs#184, #639 ; common/mod.rs]
- [Source: frontend/src/routes/login/+page.svelte#62 ; frontend/src/lib/features/setup/setup.api.ts#14 ; frontend/src/lib/shared/utils/api-client.ts#135]
- [Source: docs/manual/fr/chapitres/administration/securite.tex#61 ; crates/kesh-api/README.md#90-146]
- [Source: _bmad-output/planning-artifacts/epic-113-securite.md]

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-22 — Fiche rédigée (Sonnet 5.5), statut `drafted` : ensemble clos des quatre émetteurs (dont `PUT /auth/password`, que l'issue ne nomme pas) et des lecteurs (26 lignes de six binaires, types et maquettes du frontend, trois extraits de README, un paragraphe du manuel) ; six mutations ; trois questions pour Guy. Validation à lancer.
