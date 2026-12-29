# Story 113.3 : changement de mot de passe et rejeu d'un jeton, les angles restés ouverts (#958)

Status: done

*Epic 113 (sécurité), story 113-3 ; issue [#958](https://github.com/guycorbaz/kesh/issues/958) (`bug`, **P1**). **Sans migration**, **sans changement du contrat de l'API** (aucun champ, aucune route, aucun code d'erreur neuf). Fiche réécrite le 2026-12-22 (Opus 5.5) après les passes de validation P1 à P4 ; code lu sur `epic/113-securite` à `056074232`. **Passe après la 113-2 et la 113-5** : les lignes citées bougeront, T0 les relit.*

## Décisions de Guy (2026-12-22)

- **D1** — La 113-3 part dans la **v0.29.1** (devenue la v0.30.0 le 2026-12-27), release de fin de l'Epic 113, et non dans la v0.29.0.
- **D2** — La fiche ne dit rien au-delà de l'issue #958 : son périmètre est celui de l'issue et de son commentaire.
- **D3** — Décision d'organisation de la story, consignée au relevé de l'orchestrateur (voir D5).
- **D4** — Q1 (libellé « vol de jeton ») : recommandation acceptée ; la clé d'action reste, le libellé affiché change (AC10, T6).
- **D5** — Décision d'organisation de la story, consignée au relevé de l'orchestrateur.
- **D6** — **Pas de garde lexicale** pour l'atomicité (elle recyclait à chaque passe) : elle se prouve par les seuls tests de panne (une panne provoquée entre les deux écritures laisse tout inchangé ; rouge sans le correctif). La mutation M4 est une mutation de comportement.

## Questions pour Guy

Règle unique : **sans réponse, la recommandation s'applique** ; les AC et les tâches ci-dessous sont écrits recommandations appliquées, et le Dev Agent Record dit si Guy a répondu autrement.

1. **Q1** — tranchée par D4. Libellés retenus : FR « Jeton de session réutilisé, sessions fermées », DE « Sitzungstoken erneut verwendet, Sitzungen geschlossen », IT « Token di sessione riutilizzato, sessioni chiuse », EN « Session token reused, sessions closed ». La clé `auth.session_theft_detected` reste (filtres, exports, `audit_labels.rs:103`, test `les_deux_actions_sont_au_vocabulaire`).
2. **Q2 — L'entrée du rejeu : coder ou écrire ?** La variante la plus simple écrirait l'angle mort au manuel, sans code. *Recommandation, appliquée par AC5, AC6 et T4* : **coder** (révocation et entrée dans une même transaction, repli sur la révocation seule si l'entrée est refusée) : l'issue est P1 et le correctif tient en une fonction.

## Story

En tant qu'**utilisateur de Kesh**,
je veux que **le changement de mon mot de passe — écriture, fermeture de mes sessions, ouverture d'une session neuve — se fasse d'un bloc, ou ne se fasse pas**, et que **la fermeture de mes sessions sur un jeton réutilisé laisse sa trace au journal**,
afin qu'**aucune réponse d'erreur ne cache un mot de passe changé avec des sessions restées ouvertes**.

## Relevé au code, angle par angle (prémisses de l'issue)

| # | Angle de l'issue | Verdict | Preuve |
|---|---|---|---|
| A1 | Panne après le commit de `change_password` : 500 sur un mot de passe changé, sessions ouvertes | **vrai** | `routes/auth.rs:823-836` (transaction : mot de passe + `auth.password_changed`, commit `:834-836`) ; puis, hors transaction, `revoke_all_for_user(&state.pool, …)?` `:839-840`. Un échec de `:840` rend 500, mot de passe changé, sessions ouvertes. |
| A2 | Entrée « vol de jeton » au mieux, perdue sur une coupure entre révocation et entrée | **vrai** | `auth.rs:538` : `revoke_all_for_user_counting_live(&state.pool, …)` valide sa propre transaction (`refresh_tokens.rs:269`, commit `:288`) ; puis `tracer_vol_de_jeton` `:554-555`, autre transaction (`:670-690`). |
| A3 | Clés révoquées, échues, `kesh_mcp_` sur `PUT /auth/password` : non testées | **vrai** | `auth_audit_e2e.rs:297` et `:328` testent une clé `read-write` et `read` **actives** seulement. Le refus d'une clé révoquée ou échue est prouvé en général (`api_keys_e2e.rs:292` `expired_pat_returns_401`, `:316` `revoked_pat_returns_401`, prédicats `api_keys.rs:133-134`), pas sur cette route ; `kesh_mcp_` n'est ni un PAT (`middleware/auth.rs:142`) ni un JWT lisible (`:154`). Attendu : 401 `UNAUTHENTICATED` au middleware, avant la route. |
| A4 | `ContexteAcces::mcp` prend trois `i64` consécutifs | **vrai** | `services/acces.rs:108`, `pub fn mcp(company_id: i64, user_id: i64, cle_id: i64, portees)`. Le test du contexte ne couvre pas le numéro de clé (AC9). |
| A5 | Libellé « vol de jeton » | D4 | `messages.ftl` fr-CH `:4258`, de-CH `:4174`, en-CH `:4180`, it-CH `:4175` ; manuel `tracabilite-journal-d-audit.tex:213`, `:237`, `:240`. |
| A6 | Commentaire de l'issue : le test d'`EXPLAIN` vérifie les deux constantes SQL, non leur emploi | **vrai** (LOW) | `kesh-db/tests/refresh_tokens_repository.rs:322` ; rien n'interdit qu'une fonction écrive en ligne un `UPDATE refresh_tokens … WHERE user_id = ?` sans `FORCE INDEX`. |

## Ensemble clos des sites touchés

- **A1** : `change_password_with` (`auth.rs:785`), étapes 3 à 5 (`:820-875`) ; un seul site.
- **A2** : `revoke_all_for_user_counting_live` a **un** appelant (`auth.rs:538`) ; `tracer_vol_de_jeton` **un** (`auth.rs:555`), inscrit aux gardes `audit_acteur_garde.rs:233` et `:338` par son nom : **le garder**.
- **A4** : `git grep -n "ContexteAcces::mcp(" -- crates` : un site de production (`services/cles_mcp.rs:110`), quatre constructions de test (`mcp_prompts_e2e.rs:297`, `services_motif.rs:1052`, `:1061`, `services_rollout.rs:473`) ; les lignes de `mcp_gardes_lexicales.rs` (`:145`, `:198`, `:323`, `:338`, `:519`) sont des chaînes que la garde `contexte_acces_mcp_construit_par_authentifier_seul` (`:316`) cherche par le **nom** : elles restent vraies tant que `cles_mcp.rs` se lit `acces: ContexteAcces::mcp(`.
- **A5** : `git grep -n "session_theft_detected\|vol de jeton\|Vol de jeton" -- crates frontend/src docs/manual docs/api-external.md` : `audit_labels.rs:103`, `auth.rs:668`, `:681`, `:693`, `audit_route_registry.rs:520-521`, `remember_device_e2e.rs:846`, `:870`, les quatre `messages.ftl`, `tracabilite-journal-d-audit.tex:213`, `:237` ; et, **sans changement** (la clé d'action reste), `auth_audit_e2e.rs:2`, `:29` (`const SESSION_THEFT`), `:353`, `:498`, `:558`. Le frontend ne porte aucun libellé propre.
- **A6** : `refresh_tokens.rs`, constantes `REVOKE_LIVE_FOR_USER_SQL` (`:246`) et `REVOKE_REST_FOR_USER_SQL` (`:255`).

## Critères d'acceptation

*Changement de mot de passe (A1)*

1. **AC1 (d'un bloc)** : `PUT /auth/password` écrit le nouveau mot de passe, l'entrée `auth.password_changed`, la révocation de toutes les sessions de l'utilisateur (`password_change`) et la session neuve **dans une seule transaction** ; le jeton d'accès s'encode **avant** le commit ; le hachage Argon2 reste avant la transaction (`auth.rs:811`).
2. **AC2 (échec de la révocation)** : panne posée par `common::panne_de_base::poser(pool, "UPDATE", "refresh_tokens", "revoked_reason", "'password_change'")` ⇒ 500 ; l'ancien mot de passe vaut, le nouveau non ; la session d'origine reste ouverte ; aucune entrée `auth.password_changed` ; aucun `Set-Cookie`. Déclencheur retiré (`retirer`) avant les assertions de connexion.
3. **AC3 (panne pendant le changement)** : panne `poser(pool, "INSERT", "refresh_tokens", "user_id", "<id>")` ⇒ 500 ; mêmes assertions qu'AC2 (session d'origine **non** révoquée ; mot de passe inchangé).

*Rejeu d'un jeton (A2)*

4. **AC4 (même transaction — preuve au dépôt)** : un test de `refresh_tokens_repository.rs` appelle `revoke_all_for_user_counting_live_in_tx` dans une transaction puis l'annule : aucune session n'est révoquée ; un second test, sur un jeu connu (deux sessions vivantes et une échue du même utilisateur, une session d'un autre), valide la transaction et affirme le compte **absolu** rendu (2) et l'état des quatre lignes.
5. **AC5 (même transaction — par les tests, D6)** : l'atomicité du rejeu se prouve par AC4 (retour arrière provoqué : aucune session révoquée) et AC6 (panne de l'entrée : la révocation tient seule), sans garde lexicale. Angle mort assumé : une forme à deux transactions successives (révocation validée, puis entrée) donne le même état observable grâce au repli ; seule la perte de l'entrée sur une coupure entre les deux n'est pas prouvée, cas rare qui ne fausse ni les comptes ni les données.
6. **AC6 (la révocation tient seule)** : si l'entrée est refusée, la transaction s'annule et la révocation se refait seule sur le pool (avertissement au journal du serveur) : `vol_de_jeton_entree_impossible_la_revocation_tient` (`auth_audit_e2e.rs:491`) reste vert **sans modification** ; `vol_de_jeton_une_entree_puis_plus_rien` (`:458`), `rejeu_dans_la_grace_aucune_entree` (`:524`), `jeton_de_session_fermee_aucune_entree` (`:536`), `une_session_echue_n_est_pas_comptee` (`:383`), `sans_session_vivante_aucune_entree` (`:413`) restent verts.

*Clés sur `PUT /auth/password` (A3)*

7. **AC7** : une clé `read-write` **révoquée**, une clé **échue** (`expires_at` passé par SQL) et une clé **`kesh_mcp_`** active reçoivent **401** `UNAUTHENTICATED` sur cette route ; mot de passe inchangé (connexion à l'ancien : 200), aucune entrée `auth.password_changed`, aucun `Set-Cookie`.

*Contexte MCP (A4)*

8. **AC8 (typage)** : `ContexteAcces::mcp` ne prend plus trois `i64` positionnels : les identifiants passent par une structure à **champs nommés** (par exemple `IdentiteCleMcp { company_id, user_id, cle_id }`), les portées à part. La ligne de `cles_mcp.rs` garde `acces: ContexteAcces::mcp(` ; la garde `contexte_acces_mcp_construit_par_authentifier_seul` passe sans affaiblissement.
9. **AC9 (le contexte rendu)** : `authentifier_rend_le_contexte_de_la_cle` (`cles_mcp_e2e.rs:226`) vérifie aussi `cle.acces.origine_trace() == OrigineTrace::Mcp(id)`. Société, utilisateur et clé ont chacun leur compteur : le montage les décale pour qu'ils valent **trois valeurs distinctes** — une société leurre avant celle du test (`societe(pool, "Leurre")`, patron de `livres`, `:104-113` ; société du test = 2), l'utilisateur du test, créé sans leurre (utilisateur = 1), et **deux** clés leurres avant la clé du test (clé = 3). Une assertion affirme les trois valeurs attendues, distinctes deux à deux ; M6 (permutation) est alors tuée.

*Libellé (A5, D4)*

10. **AC10** : les quatre locales portent le nouveau libellé ; la clé d'action et le test de vocabulaire sont inchangés ; le manuel le cite.

*Index (A6)*

11. **AC11 (garde d'emploi de l'index, A6)** : un test `#[test]` (sans base) de `refresh_tokens_repository.rs` lit `src/repositories/refresh_tokens.rs` et affirme qu'aucune chaîne SQL qui pose `revoked_at` et dont le `WHERE` contient `user_id = ?` sans contenir `token = ?` n'existe hors des deux constantes `REVOKE_LIVE_FOR_USER_SQL` et `REVOKE_REST_FOR_USER_SQL`. Trois sondes sur des chaînes factices : deux positives (détectées) — une révocation en ligne `… WHERE user_id = ?` et la même à l'ordre inversé `… WHERE revoked_at IS NULL AND user_id = ?` — et une **négative** (acceptée) : `UPDATE refresh_tokens SET revoked_at = NOW(3) WHERE token = ? AND user_id = ?`, qui filtre aussi par `user_id` mais par `token`.

*Généraux*

12. **AC12** : aucune migration (`ls crates/kesh-db/migrations/*.sql | wc -l` inchangé) ; aucune réponse de l'API ne change de forme (les 401 et 500 existent sur ces routes) ; gate complet vert.

*12 AC en tout.*

## Tâches

- [x] **T0** — Reprendre `epic/113-securite` après la fusion de la 113-2 et de la 113-5 ; relire chaque ligne citée ; relever la réponse à Q2.
- [x] **T1 — Tests d'abord** (commit « test rouge », `refs #958`) : **rouges sans le correctif** : AC2, AC3 (`auth_audit_e2e.rs`) et AC4 (`refresh_tokens_repository.rs`, rouge à la compilation) ; **tests de non-régression, verts d'emblée, prouvés par mutation** : AC7 (`auth_audit_e2e.rs`), AC9 (`cles_mcp_e2e.rs`, rouge sous M5) et AC11 (`refresh_tokens_repository.rs`, rouge sous M6). AC2, AC3, AC7 dans `auth_audit_e2e.rs` (pannes par le helper `tests/common/panne_de_base.rs`, `poser`/`retirer`, sans `CREATE TRIGGER` écrit à la main ; révocation de clé par `DELETE /api/v1/settings/api-keys/{id}` avec le corps `{"version":1}` (patron de `api_keys_e2e.rs:316`), clé MCP par `common::mcp::cle`) ; AC4 et AC11 dans `kesh-db/tests/refresh_tokens_repository.rs` ; AC9 dans `cles_mcp_e2e.rs`. Chaque test nomme sa mutation. Chemins du schéma : `#[sqlx::test(migrations = "../kesh-db/test-schema")]` dans `kesh-api`, `#[sqlx::test(migrations = "./test-schema")]` dans `kesh-db` ; AC11 est un `#[test]`.
- [x] **T2 — Dépôt `kesh-db`** (`refresh_tokens.rs`) : `revoke_all_for_user_in_tx`, `revoke_all_for_user_counting_live_in_tx`, `create_in_tx`, signatures `&mut Transaction<'_, MySql>` (patron de `revoke_all_in_tx`, `:359`) ; les variantes sur le pool **appellent** les variantes `_in_tx` (DRY) ; mêmes constantes SQL (AC11). **Gate complet dès ce patch** (exception `kesh-db`).
- [x] **T3 — `change_password_with`** : étapes 3 à 5 dans une transaction (AC1) ; `jwt::encode_session` avant le commit ; doc-comment de la séquence (`auth.rs:758`) réécrit.
- [x] **T4 — Rejeu** : `refresh` (`auth.rs:537-556`) : transaction, `revoke_all_for_user_counting_live_in_tx`, puis `tracer_vol_de_jeton(&mut tx, …)` si `vivantes > 0`, commit ; sur refus de l'entrée : rollback, `tracing::warn!`, puis `revoke_all_for_user_counting_live` sur le pool (AC6). **Garder le nom `tracer_vol_de_jeton`** ; doc-comment `:668-669` et commentaire `:549` réécrits.
- [x] **T5 — Contexte MCP** : AC8 ; adapter `cles_mcp.rs:110` et les quatre constructions de test.
- [x] **T6 — Libellé** (D4) : quatre `messages.ftl` ; manuel (§ *Manuel*).
- [x] **T7 — Propagation** : greper, **aux sites nommés ici**, les valeurs touchées — `au mieux` / `best-effort` / `hors transaction` près d'une révocation ou de `tracer_vol_de_jeton` dans `routes/auth.rs` (dont `:549`, `:668`, et `:702`, où `tracer_connexion_marquee` renvoie au « motif de [`tracer_vol_de_jeton`] » : le renvoi devient faux, réécrire la phrase sans ce renvoi), `docs/manual/`, `docs/api-external.md` ; `Vol de jeton`, `Token-Diebstahl`, `Furto di token`, `Token theft` ; chaque site nommé est corrigé ou déclaré au Dev Agent Record. Le périmètre de T7 est celui de la fiche : tout autre résultat du grep va dans une note locale de l'orchestrateur, hors du Dev Agent Record.
- [x] **T8 — Manuel et guide de l'API** : § *Manuel*.
- [x] **T9 — Gates** : ciblé entre deux passes (`cargo nextest run -E 'binary(auth_audit_e2e) | binary(auth_e2e) | binary(cles_mcp_e2e) | binary(refresh_tokens_repository) | binary(audit_acteur_garde) | binary(mcp_gardes_lexicales)'`) — **sauf** après un patch de `kesh-db` : gate complet ; gate complet et E2E complet au dernier commit de code.

## Mutations (chacune tuée par un test nommé)

- **M1** révocation de `change_password` sortie de la transaction et placée **après le `commit`**, sur le pool (placée avant, elle échoue avant l'écriture du mot de passe) : `mot_de_passe_inchange_si_la_revocation_echoue` (AC2).
- **M2** l'étape de `change_password` qu'exerce AC3 sortie de la transaction, **après le `commit`**, sur le pool (placée avant la transaction, elle échouerait avant toute écriture et AC3 resterait vert) : `mot_de_passe_inchange_si_la_session_neuve_echoue` (AC3).
- **M3** rejeu : repli retiré (le refus de l'entrée annule tout et remonte) : `vol_de_jeton_entree_impossible_la_revocation_tient` (existant, AC6 ; sessions encore actives).
- **M4** mutation de comportement : `revoke_all_for_user_counting_live_in_tx` valide la transaction avant de rendre la main (`sqlx::query("COMMIT").execute(&mut **tx)` inséré après le premier `UPDATE`) : `revocation_en_transaction_annulee_ne_revoque_rien` (AC4), qui provoque le retour arrière et trouve les sessions révoquées.
- **M5** `user_id` et `cle_id` permutés à la construction de `cles_mcp.rs` (`created_by_user_id` ↔ `mcp_key_id`) : `authentifier_rend_le_contexte_de_la_cle` (AC9).
- **M6** une variante `_in_tx` écrite avec un `UPDATE refresh_tokens … WHERE user_id = ?` en ligne, sans `FORCE INDEX` : `revocations_par_utilisateur_passent_par_les_constantes` (AC11).

*6 mutations.* **Sans mutation propre, déclaré** : (1) les trois tests d'AC7 — les prédicats `revoked_at IS NULL` et d'échéance (`api_keys.rs:133-134`) sont déjà tués par `api_keys_e2e.rs:292` et `:316` ; le jeton `kesh_mcp_` n'est refusé par aucune ligne isolée ; AC7 apporte la preuve **sur la route** (non-régression). (2) L'encodage du jeton d'accès avant le commit (AC1) : un échec d'encodage ne se provoque pas en test ; vérifié à la revue. (3) Le rejeu en deux transactions successives : même état observable que la forme voulue (AC5, angle mort assumé). Pour `change_password`, la forme à deux transactions est tuée par M1 et M2.

## Manuel

Règles visibles, **une fois chacune**, renvoi `\ref` ailleurs. Marqueurs **R1878 à R1880** : `git grep -lE 'R187[89]|R188[0-3]'` sur toutes les branches locales et `origin/*` le 2026-12-22 : seule occurrence, cette fiche. Contrôle à la fusion : `git grep -ohE '% R18(7[89]|80)\b' docs/manual | sort | uniq -c` = une ligne chacun.

- `docs/manual/fr/chapitres/administration/securite.tex`, liste de § *Authentification JWT + refresh tokens* (`sec:auth-jwt`, `:27-36`), après « La déconnexion révoque… » : **R1878** — le changement de son mot de passe se fait d'un bloc (mot de passe, entrée au journal, fermeture de toutes les sessions de l'utilisateur, y compris celle en cours, ouverture d'une session neuve) ; si une étape échoue, Kesh répond par une erreur et rien n'a changé : l'ancien mot de passe vaut, les sessions restent ouvertes.
- Même fichier, puce du changement de mot de passe des clés (`:106`) : **R1879**, comme application de la règle générale (`:113`, *Expiration / révocation*), en une proposition avec renvoi : une clé révoquée, échue ou une clé du serveur MCP y est refusée avant, en `401 UNAUTHENTICATED`.
- Même fichier, `:152` (R1270) : la phrase « Cette entrée est écrite au mieux : si elle échoue, la révocation et le refus tiennent, et seul le journal du serveur en garde la trace » se réécrit : **R1880** — l'entrée s'écrit avec la fermeture des sessions, d'un bloc ; si l'entrée seule est refusée, les sessions sont tout de même fermées et seul le journal du serveur en garde la trace. Le nom affiché de l'entrée (D4) y est cité une fois.
- `docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex:213` et `:237` (R030) : le nouveau libellé ; `:240` se reformule (« Un jeton réutilisé ne veut pas toujours dire un vol : une coupure du réseau ou une mise en veille peut suffire. »). `:242` (R031) reste juste.
- `docs/api-external.md` : à la suite de `:98`, une phrase : clé révoquée, échue ou `kesh_mcp_` sur `PUT /auth/password` ⇒ `401 UNAUTHENTICATED` ; et, en une phrase, le changement de mot de passe d'un bloc (renvoi au manuel d'administration).
- Contrôle PDF : les PDF se régénèrent à la release ; dans la story, contrôle au `.tex` ; à la release, PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : `user-manual.pdf` ne contient plus « Vol de jeton » et contient « Jeton de session réutilisé » au moins une fois (sonde positive) ; `admin-manual.pdf` ne contient plus « Cette entrée est écrite au mieux ».

## Recette visuelle

Aucun contrôle neuf ; le libellé d'une entrée du journal d'audit change (D4) : une capture de l'écran du journal montrant l'entrée, sur une base de démonstration (thème clair), hors dépôt (`kesh-gate-logs/e113/`), jointe au Dev Agent Record et au prompt de la revue.

## Version, modules, splitting

**v0.30.0** (D1, numéro décalé le 2026-12-27), sans migration ; contrat inchangé (les codes 401 et 500 existaient sur ces routes). **Modules à code de production** : `kesh-api` (`routes/auth.rs`, `services/acces.rs`, `services/cles_mcp.rs`), `kesh-db` (`repositories/refresh_tokens.rs`, `repositories/users.rs`), `kesh-i18n` : **trois**, sous la borne de cinq. Règle de splitting : non déclenchée ; si la validation **recycle** (passe N+1 de sévérité égale ou supérieure, défauts nés du correctif précédent), le signal se déclare au Project Lead avec deux moitiés possibles, dans la même release : 113-3a (A1, A2 : `kesh-db`, `auth.rs`, R1878, R1880) et 113-3b (A3 à A6 : tests des clés, structure de contexte, garde d'emploi, libellé).

## Recoupements

- **113-2 (passe d'abord)** : retire `refresh_token` de la construction `RefreshResponse` de `change_password_with`, juste sous les étapes 3 à 5 que réécrit la 113-3 ; change aussi les lectures de `refreshToken` dans `auth_audit_e2e.rs`, `users_e2e.rs` (8 lignes) et `tests/common/mod.rs` (32 lignes), fichiers où la 113-3 ajoute ou dont elle dépend (T0 reprend la branche après sa fusion) ; modifie aussi `refresh` (retrait de la lecture du cookie, vers `:499` et `:638`), fonction que la T4 de la 113-3 réécrit, en hunks distincts ; ajoute une ligne à `securite.tex` (vers `:62`) et deux à `docs/api-external.md` (vers `:2924`), zones distinctes de `:84`, `:106`, `:152` et `:98`. La 113-3 part de sa version ; le second arrivé résout en gardant les deux côtés.
- **113-5** : `auth_audit_e2e.rs` et `cles_mcp_e2e.rs` figurent parmi les binaires qu'elle recompile ; aucun changement de logique attendu, rebase simple.
- **113-6a**, **113-6b** : au-dessus de la 113-3, dans la même release.
- **113-1**, **112-1** : `securite.tex` (zones distinctes) ; garder les deux côtés.
- **112-2** (`tests/audit_acteur_garde.rs`) : la 113-3 garde le nom `tracer_vol_de_jeton` et son compte d'écritures (1) : aucune ligne de la garde ne change.

## Notes de version

v0.30.0 — Le changement de mot de passe se fait désormais d'un bloc : en cas d'erreur, rien n'est changé. La fermeture des sessions sur un jeton de session réutilisé s'inscrit au journal dans le même geste ; si l'entrée seule est refusée, les sessions sont tout de même fermées. L'entrée du journal s'intitule désormais « Jeton de session réutilisé, sessions fermées ». Correction de #958.

Un compte désactivé ne peut plus changer son mot de passe ; et si le mot de passe a été changé ou réinitialisé entre-temps, la demande de changement est refusée : il faut la refaire, avec le mot de passe en vigueur (`PUT /auth/password`, `401 UNAUTHENTICATED`, code existant). *(Phrase versée le 2026-12-29, après la mise à jour des installations ; décision du Project Lead du 2026-12-24 : ligne ordinaire, sans ⚠️.)*

## Dev Notes

- **Angle mort assumé** (cas rare, ni comptes ni données faussés) : une coupure de la connexion **pendant** le commit laisse l'état inconnu du client (500) — vrai de toute transaction ; à ne pas coder.
- Verrous : la révocation passe par `FORCE INDEX (idx_refresh_tokens_user_id)` (`refresh_tokens.rs:246-255`) : dans la transaction du geste, seules les lignes de l'utilisateur visé sont verrouillées.
- Le déclencheur de `panne_de_base` frappe une ligne mise à jour : l'utilisateur visé doit avoir une session ouverte, sans quoi la panne ne se produit pas et le test passe à vide (AC2, AC3).
- Ne pas logger de jeton ; motifs de révocation limités par `chk_refresh_tokens_revoked_reason` : aucun motif neuf.

### References

- [Source: crates/kesh-api/src/routes/auth.rs#493-650, #668-712, #754-895]
- [Source: crates/kesh-db/src/repositories/refresh_tokens.rs#79-130, #214-294, #359 ; crates/kesh-db/src/repositories/api_keys.rs#121-136]
- [Source: crates/kesh-api/src/services/acces.rs#108 ; services/cles_mcp.rs#110 ; tests/cles_mcp_e2e.rs#104-113, #226 ; tests/mcp_gardes_lexicales.rs#316-340]
- [Source: crates/kesh-api/tests/auth_audit_e2e.rs#297-350, #383-540 ; tests/common/panne_de_base.rs ; tests/api_keys_e2e.rs#292, #316 ; tests/audit_acteur_garde.rs#233, #338 ; crates/kesh-db/tests/refresh_tokens_repository.rs#322]
- [Source: docs/manual/fr/chapitres/administration/securite.tex#27-36, #106, #113, #152 ; utilisateur/tracabilite-journal-d-audit.tex#213, #237, #240, #242 ; docs/api-external.md#98]
- [Source: _bmad-output/planning-artifacts/epic-113-securite.md]

## Dev Agent Record

### Agent Model Used

Opus 5.5 (2026-12-22).

### Debug Log References

Relevé local de l'orchestrateur (T0, mutations, journaux des contrôles) : hors dépôt.

### Completion Notes List

- T0 : lignes relues sur `epic/113-securite` à `017a8b3ae` (113-2 fusionnée) ; décalages d'une ou deux lignes, aucune prémisse changée. Q2 : recommandation appliquée (coder).
- T1 : tests écrits d'abord (commit `ede6ec543`) ; rouges sans le correctif : AC2, AC3, AC4 (compilation) ; AC7, AC9, AC11 verts d'emblée (non-régression).
- T2 à T6 : `create_in_tx`, `revoke_all_for_user_in_tx`, `revoke_all_for_user_counting_live_in_tx` (les variantes sur le pool les appellent) ; changement de mot de passe d'un bloc ; rejeu : révocation et entrée dans une transaction, repli sur la révocation seule ; `IdentiteCleMcp` ; libellé dans les quatre locales.
- **Écart à D4 (de-CH)** : « Sitzungen geschlossen » est refusé par la garde `la_cloture_d_exercice_ne_parle_pas_comme_un_panneau` (kesh-i18n, « geschlossen » réservé aux panneaux) ; libellé posé : « Sitzungstoken erneut verwendet, Sitzungen beendet », vocabulaire de `admin-remember-device-disabled`. **Accepté par Guy le 2026-12-23.**
- T7 : sites nommés traités (`auth.rs` : commentaire du rejeu, doc-comment de `tracer_vol_de_jeton`, renvoi de `tracer_connexion_marquee` réécrit sans lui ; manuel ; guide de l'API). Restent, sans changement voulu : la clé d'action `auth.session_theft_detected` et les mentions « vol de jeton » des commentaires de tests et de `audit_route_registry.rs:520-521` (motif d'une décision, non un libellé affiché).
- T8 : R1878, R1879, R1880 au manuel d'administration ; R030 et `:240` au manuel utilisateur ; `docs/api-external.md`. Contrôle des marqueurs : `git grep -ohE '% R18(7[89]|80)\b' docs/manual | sort | uniq -c` = une ligne chacun.
- Mutations : toutes tuées par leur test nommé.
- Recette visuelle : le libellé de l'entrée du journal d'audit change (D4) ; **captures non faites**.
- T9 : au serveur d'exécution, le 2026-12-24, après le dernier commit de code : `gate-ci.sh` 9960 passés, 0 échec ; frontend vert ; E2E complet 883 passés, 9 échecs, soit les sept de la KF-029, `account-links.spec.ts:809`, jugé à l'entrée de clôture du Change Log, et `invoice-comment-lines.spec.ts:67` (`toHaveURL` dépassé à 5 s après l'enregistrement), hors de la liste nominative de `docs/testing.md` et non rejoué seul ; il est vert à l'E2E complet suivant joué sur un code qui contient la story (2026-12-26).
- Contrôles : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ; gate ciblé vert : `binary(auth_audit_e2e) | binary(auth_e2e) | binary(cles_mcp_e2e) | binary(refresh_tokens_repository) | binary(audit_acteur_garde) | binary(mcp_gardes_lexicales) | binary(services_motif) | binary(services_rollout) | binary(mcp_prompts_e2e) | binary(remember_device_e2e) | binary(textes_coherents)`, la bibliothèque `kesh-api` et `kesh-i18n`. **Gate complet et E2E complet non lancés** (exception `kesh-db` de T2 comprise) : au serveur d'exécution, par l'orchestrateur.
- **Revue de code, passe 3 (2026-12-24)** : l'écriture du mot de passe porte aussi, dans la transaction, la condition sur le mot de passe que la requête vient de vérifier (`users::update_password_if_active_and_unchanged_in_tx`) ; aucune ligne écrite ⇒ le refus déjà rendu à un compte inactif (`401 UNAUTHENTICATED`, rien d'écrit, aucun cookie). Test `changement_refuse_si_le_mot_de_passe_a_change_entre_temps` (`auth_audit_e2e.rs`), vu rouge avant le correctif, vert après, avec son témoin positif ; mutation (condition retirée) tuée par ce test, fichier restauré et touché avant de rejouer. Règle écrite une fois au manuel (puce R1881) et au guide de l'API (§ 4, avec l'ordre des deux refus 401).
- **R022 du manuel utilisateur (#1965)** : la reformulation portée par cette branche a été confiée à cette story par l'orchestrateur ; elle y reste (story 114-3 pour le message lui-même).
- **Contrôles de la passe 3, exactement ce qui a tourné** (station, `mem-guard`, base de la story) : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ; nextest `binary(auth_audit_e2e) | binary(auth_e2e) | binary(auth_cookies_e2e) | binary(users_e2e) | binary(password_recovery_e2e) | binary(rbac_e2e) | binary(remember_device_e2e) | binary(session_idle_e2e) | binary(session_settings_e2e) | binary(account_lock_session_reset_e2e) | binary(audit_acteur_garde) | binary(audit_label_registry) | binary(audit_route_registry) | binary(audit_log_e2e) | binary(onboarding_audit_e2e) | binary(textes_coherents) | package(kesh-db)` : **2936 passés, 0 échec, 3 sautés**. **Non joués** : gate complet (`gate-ci.sh`, exception `kesh-db` comprise), E2E complet, frontend (aucun fichier touché), PDF des manuels — à l'orchestrateur.

### File List

- `crates/kesh-db/src/repositories/refresh_tokens.rs`
- `crates/kesh-db/tests/refresh_tokens_repository.rs`
- `crates/kesh-db/src/repositories/users.rs`
- `crates/kesh-api/src/routes/auth.rs`
- `crates/kesh-api/src/services/acces.rs`
- `crates/kesh-api/src/services/cles_mcp.rs`
- `crates/kesh-api/tests/auth_audit_e2e.rs`
- `crates/kesh-api/tests/cles_mcp_e2e.rs`
- `crates/kesh-api/tests/mcp_prompts_e2e.rs`
- `crates/kesh-api/tests/services_motif.rs`
- `crates/kesh-api/tests/services_rollout.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/administration/securite.tex`
- `docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex`
- `docs/api-external.md`
- `crates/kesh-api/src/routes/users.rs`
- `crates/kesh-api/tests/users_e2e.rs`
- `crates/kesh-api/tests/password_recovery_e2e.rs`
- `crates/kesh-api/tests/common/panne_de_base.rs`
- `docs/manual/fr/chapitres/administration/premier-demarrage.tex`

## Change Log

- 2026-12-22 — Fiche rédigée (Opus 5.5), statut `drafted`.
- 2026-12-22 — Passe P1 (Sonnet) : 0/1/4/5 ; fiche réécrite, bornée à #958 (D1 : v0.29.1 ; D2). Preuve de la même transaction du rejeu par le dépôt et une garde d'emploi réécrite pour accepter le repli (la lecture d'`innodb_trx` est retirée) ; questions écrites sous une règle unique, AC sans condition ; calendrier rattaché à la v0.29.1 ; helper `panne_de_base` réutilisé ; renvoi `auth.rs:702` dans T7 ; citations recalées ; « toutes les sessions » ; prédicats des clés déjà tués par `api_keys_e2e.rs` (AC7 sans mutation propre). 12 AC, 7 mutations, R1878-R1880. Validation P2 à lancer (Opus).
- 2026-12-22 — Passe P2 (Opus) : 0/1/2/12, remédiée. Relevé A1 et M2/M3 réécrits en comportement voulu ; garde d'AC5 sur le corps sans blanc, jeton exact distinct de `_in_tx`, sondes dont un appel coupé par rustfmt (M3b) ; contrôle PDF sur `user-manual.pdf` et `admin-manual.pdf`, aplatis, avec sonde positive ; LOW : compte absolu au lieu de la parité (AC4), chemins du schéma par crate et AC11 en `#[test]`, clé leurre (AC9), inventaire A5 complété, note de version, R030 `:240` reformulée, R1878 placée aux sessions et R1879 en application de `:113`, encodage avant le commit déclaré sans mutation, Q1 tranchée (D4), recoupement 113-2 complété, citations `:758` et `:288`. Le fichier d'epic et `sprint-status.yaml` restent à aligner hors de cette fiche (V2-113-3-12).
- 2026-12-22 — Passe P3 (Sonnet) : 0/1/4/6, remédiée ; variante simple D5. Garde d'AC5 : commentaires retirés, jeton `.rollback()`, quatrième sonde ; AC9 : identifiants décalés, valeurs attendues dites ; AC11 : motif précisé, sonde négative sur `refresh_tokens.rs:317-318` ; M1 (position après le commit) et M4 (exécution sur le pool) réalisables ; relevé A2 ramené à l'issue ; note de version avec le repli ; recoupement 113-2 complété. Recompte : 12 AC, 8 mutations, trois modules, R1878-R1880. Validation P4 à lancer (Opus).
- 2026-12-22 — Passe P4 (Opus) : 0/1/3/4, remédiée ; D6. Garde lexicale d'AC5 retirée avec ses sondes et la mutation M3b (AC5 prouvée par AC4 et AC6, angle mort du rejeu en deux transactions écrit) ; M4 réécrite en mutation de comportement ; T7 bornée aux sites de la fiche ; AC11 recalé (critère, sonde négative, ordre inversé) ; M2 précisée (après le `commit`) ; décisions rangées D1 à D6. **Contenu neuf décidé par Guy en cours de boucle** (D5, D6) : il **ouvre une boucle neuve** de validation à partir de la passe P5 (CLAUDE.md § Review Iteration Rule). Recompte : 12 AC, 6 mutations, trois modules, R1878-R1880. Validation P5 à lancer (Sonnet).
- 2026-12-22 — Passe P5 (Sonnet) : 0/0/0/6 — boucle neuve close sur une passe sans finding au-dessus de LOW ; LOW corrigés en un lot.
- 2026-12-22 — Développement (Opus 5.5) : T0 à T8, gate ciblé vert, statut `review` ; écart de libellé de-CH (garde existante) à confirmer.
- 2026-12-24 — Revue de code, passe 2 (Fable 5.2, complète, contexte frais ; périmètre : diff `017a8b3ae..fff6f8c56` et les fonctions qu'il touche) : 0 CRITICAL, 1 HIGH, 1 MEDIUM, 5 LOW, soit 7. Findings traités ; décisions de Guy du 2026-12-24. Les cinq LOW corrigés en un lot (textes et une assertion de test). En plus, R022 du manuel utilisateur reformulée pour #1965 (story 114-3, même release). `main` repris dans la branche. Remédiation (Fable 5.2) : contrôles ciblés, sans gate complet ni E2E (détail et nombres au relevé de l'orchestrateur) ; passe suivante à lancer.
- 2026-12-24 — Revue de code, passe 3 (Opus 5.5, complète, contexte frais ; périmètre : diff `3d809959e...068fbaa6a` et les fonctions qu'il touche) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, soit 5. Le MEDIUM est corrigé dans la story ; test vu rouge puis vert, mutation tuée ; manuel et guide de l'API à jour. Les quatre LOW en un lot : libellé de-CH accepté par Guy le 2026-12-23 ; R022 (#1965) gardée, confiée à cette story par l'orchestrateur. Remédiation (Fable 5.2) : `fmt` et `clippy` verts, nextest ciblé et `kesh-db` entier 2936 passés, 0 échec, 3 sautés ; gate complet et E2E non joués (à l'orchestrateur) ; la dernière remédiation touche du code de production : passe suivante à lancer.
- 2026-12-24 — Revue de code, clôture de la boucle (une entrée pour l'ensemble). Tendance des findings au-dessus de LOW par passe : passe 1 (complète) 0 ; passe 2 (complète) 1 HIGH et 1 MEDIUM ; passe 3 (Opus 5.5, complète) 1 MEDIUM ; passe 4 (Fable 5.2, complète, contexte frais ; périmètre : diff `main...65b42aa17`) 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW. LOW par passe : 6, 5, 4, 7. Les LOW de texte de la passe 4 sont corrigés dans la fiche (énoncés ramenés à la règle, module `kesh-db` complété), vérifiés par grep, sans passe de plus ; la sonde de test recopiée (DRY, hors périmètre) va en issue. Reste dû avant `done` : gate complet (exception `kesh-db`), frontend et E2E complet, joués par l'orchestrateur sur le serveur d'exécution.
- 2026-12-26 — Story close. Gate complet vert, deux rouges de l'E2E hors de la liste nominative (T9) : `invoice-comment-lines.spec.ts:67`, et `account-links.spec.ts:809`, rouge trois fois sur sept sur la branche, est un dépassement du délai du test sous charge de la machine, sans lien avec la branche (aucune requête au serveur pendant l'attente ; la branche ne touche aucun fichier de `frontend/`). Prouvé sur `main` : rejoué seul sous charge du processeur, 2,0 min une fois, puis deux dépassements du délai de 120 s. Le remède est dans le test (plafond relevé), par une correction à part. Statut `done`.

