# Story 113.5 : la dépendance `jsonwebtoken` passe de la version 9 à la version 12 (#1383)

Status: drafted

*Epic 113 (sécurité, v0.29.0), story 113-5 ; issue [#1383](https://github.com/guycorbaz/kesh/issues/1383) (`enhancement`, étiquette **P2** à ce jour, **P1** par décision de Guy du 2026-12-21 : voir Q1 de l'epic). **Sans migration, sans changement du contrat de l'API, sans changement visible.** Fiche rédigée le 2026-12-22 (Sonnet 5.5) ; code lu sur `epic/113-securite` à `636d54175`. Confidentialité (fichier d'epic) : cette fiche ne dit rien de plus que l'issue publique.*

## Ce qui n'a pas été lu (à dire en premier)

**`jsonwebtoken` 12 n'est pas téléchargée sur la station** : le registre local ne porte que la **9.3.1** (utilisée) et la **10.3.0** (`~/.cargo/registry/cache/…/jsonwebtoken-10.3.0.crate`, que j'ai ouverte). Le journal des changements de la dépendance (`CHANGELOG.md`, dépôt amont, lu en ligne le 2026-12-22) donne la suite 10 → 12, citée ci-dessous ; **la source de la 12 reste à lire par le développeur** dès `cargo fetch` (T0). Je n'ai rien supposé de la 12 au-delà de ce journal.

## Questions pour Guy (avant le développement ; sans réponse, la recommandation s'applique et le Dev Agent Record le dit)

1. **Le moteur cryptographique.** Dès la 10.0.0, la bibliothèque **n'a plus de moteur par défaut** : « *BREAKING: now using traits for crypto backends, you have to choose between `aws_lc_rs` and `rust_crypto`* » (journal) ; la 10.3.0 le confirme (`Cargo.toml` : `aws_lc_rs = ["aws-lc-rs"]`, `rust_crypto = ["ed25519-dalek","hmac","p256","p384","rand","rsa","sha2"]`, `default = ["use_pem"]`). Kesh ne signe que du HS256 (`auth/jwt.rs:106`, `:146`). Deux options : **`rust_crypto`** (Rust pur, aucun compilateur C de plus ; ajoute `p256`, `p384`, `ed25519-dalek`, absents du `Cargo.lock` d'aujourd'hui ; `hmac`, `sha2`, `rsa 0.9.10` y sont déjà — `rsa` est l'objet de l'exception RUSTSEC-2023-0071 de `deny.toml`, sans rapport avec le HS256) ou **`aws_lc_rs`** (`aws-lc-rs` et `aws-lc-sys`, compilation C, **absents** du `Cargo.lock`). *Recommandation* : **`rust_crypto`** (pas de chaîne C de plus dans l'image Docker `rust:1.97-bookworm` et dans la CI) ; le développeur confirme à la compilation que seules les crates attendues entrent et que `cargo deny check advisories` reste vert. Non mesuré : le coût de compilation.
2. **Largeur : pas de découpage.** 71 binaires de test et 2 modules `common` (§ *Prémisse*) fabriquent des jetons, mais **par l'API que la 10.3 conserve telle quelle** : il n'y a, attendu, **aucune ligne de test à changer** (le changement est un `Cargo.toml`). *Recommandation* : **une seule story**, avec deux binaires pilotes en **premier** (T1), non un découpage. Si la lecture de la 12 contredit cela (une signature change), la fiche repasse en validation et la règle de splitting s'applique : story zéro sur `auth_e2e` et `mcp_transport_e2e`, puis déploiement mécanique sur les 69 autres.
3. **Ordre.** Après la 113-2 (même fichier `routes/auth.rs` seulement par le test `auth_e2e` ; aucune ligne de production commune). La 111-3 ne touche pas `auth/jwt.rs`. *Recommandation* : ordre de l'epic (113-2, 113-5, 113-3).
4. **Reconnexion à la mise à jour ?** Voir AC3 : la fiche prouve qu'un jeton émis par la 9.3.1 reste lu ; si le développeur trouve que non, la reconnexion s'écrit aux notes de version et Guy en est averti avant la fusion.

## Story

En tant qu'**administrateur d'une installation Kesh**,
je veux que **la bibliothèque qui signe et vérifie les jetons de session soit à jour**,
afin de **ne plus porter une dépendance d'authentification en retard de trois versions majeures**, sans que personne ne perde sa session.

## Prémisse vérifiée au code

- **Déclaration** : `crates/kesh-api/Cargo.toml:47`, `jsonwebtoken = "9"` ; `Cargo.lock:1938-1950` : **9.3.1**, dépendances `base64`, `js-sys`, `pem`, `ring`, `serde`, `serde_json`, `simple_asn1`. Aucun autre crate ne la déclare (`grep -rn jsonwebtoken crates/*/Cargo.toml Cargo.toml` : un seul site). **`deny.toml` ne cite pas `jsonwebtoken`** (trois exceptions : lopdf #791, rsa #1385, url) : **aucune exception à retirer**. Aucun avis RustSec pour cette crate n'est présent dans la base locale (`~/.cargo/advisory-dbs` : pas de dossier `jsonwebtoken`) ; le motif du P1 est la décision du 2026-12-21, non un avis relevé ici.
- **Le seul site de production** : `crates/kesh-api/src/auth/jwt.rs`. `use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation}` (`:11`) ; `encode` (`:89`, `jsonwebtoken::encode` `:105`) et `encode_session_claims` (`:144`, `:145`) : `Header::new(Algorithm::HS256)`, `EncodingKey::from_secret(secret)` ; `decode_session` (`:161-169`) : `Validation::new(Algorithm::HS256)`, `leeway = 60`, `required_spec_claims = REQUIRED_SPEC_CLAIMS.clone()` (`exp`, `sub`, `iat`, `company_id`, `:19-24`), `jsonwebtoken::decode::<SessionClaims>(…, &DecodingKey::from_secret(secret), …)`. `decode` (`:179`) n'en est que l'enrobage de test. **Le secret n'est jamais vide** : `KESH_JWT_SECRET` ≥ 32 octets, refusé sinon au démarrage (`config.rs:89-90`, `:455`) ; aucun appel `from_secret(b"")` dans le dépôt (`grep -rn 'from_secret(b""' crates` vide).
- **Les sites de test, recomptés** (`grep -rln jsonwebtoken crates/`) : **75 fichiers** = `Cargo.toml` + `jwt.rs` + **73 fichiers de `tests/`**, dont **2 modules communs** (`tests/common/mcp.rs`, `tests/common/tva.rs`) et **71 binaires de test à la racine de `tests/`** (`ls crates/kesh-api/tests/*.rs | xargs grep -l jsonwebtoken | wc -l` = 71). Usages (`grep -rhoE "jsonwebtoken::[A-Za-z_:]+|use jsonwebtoken::[^;]*" crates/kesh-api/tests`) : 73 appels `jsonwebtoken::encode` ; 69 fichiers importent `{Algorithm, EncodingKey, Header}` ; **5** appels `jsonwebtoken::decode::` et **3** `Validation::new` / `DecodingKey::from_secret` (les binaires qui *vérifient*, relevés à T0). **Ensemble clos des lecteurs de l'API de décodage hors production : ces trois à cinq sites, à nommer au Dev Agent Record.**
- **Ce que le journal de la dépendance annonce entre la 9.3.1 et la 12.0.0** (amont, `CHANGELOG.md`, non lu dans la source locale sauf la 10.3.0) :
  - **10.0.0** — moteur au choix obligatoire (`aws_lc_rs` ou `rust_crypto`, Question 1) ; `decode` reçoit une borne `Clone` (retirée en **10.2.0**) ; décodage d'octets, JWS.
  - **10.1.0**, **10.3.0**, **10.4.0** — ajouts (`dangerous::insecure_decode`, `CryptoProvider` exportable, `Validation::new_for_family`, effacement partiel des clés à la libération) ; **10.3.0 corrige une confusion de types sur `exp`/`nbf` quand ils ne sont pas exigés**.
  - **11.0.0** — ruptures : `Algorithm`, `KeyAlgorithm`, `EllipticCurve`, `ThumbprintHash` en `non_exhaustive` ; `Jwk.thumbprint` rend un `Result` ; `Header.extras` devient une structure ; **les fonctionnalités implicites des crates optionnelles sont retirées** ; `Validation.insecure_disable_signature_validation` retiré (remplacé par `dangerous::insecure_decode`) ; `EncodingKey.inner` renommé `as_bytes`, `try_get_hmac_secret` retiré ; `DecodingKey.as_bytes` et `try_get_hmac_secret` retirés au profit de `try_get_as_bytes`.
  - **12.0.0** — le décodage évite un double découpage ; **sans `CryptoProvider`, `encode` panique** au lieu d'installer un faux fournisseur ; **« fixed remaining type confusion with sub, iss, and aud »** ; **les extensions critiques inconnues sont rejetées** ; **ruptures : `EncodingKey` et `DecodingKey` rejettent les clés HMAC vides** ; mise à jour des dépendances cryptographiques.
  - **Effet sur Kesh, attendu et à vérifier à la compilation** : aucun des symboles retirés ou renommés n'est employé (`grep` des sites ci-dessus : `Algorithm::HS256`, `Header::new`, `EncodingKey::from_secret`, `DecodingKey::from_secret`, `Validation::new`, `leeway`, `required_spec_claims`, `encode`, `decode`) ; la 10.3.0 garde les signatures (`encoding.rs:32` `from_secret(secret: &[u8])`, `:156` `encode<T: Serialize>(header, claims, key)`, `decoding.rs:93`, `:273`, `validation.rs:38` `required_spec_claims: HashSet<String>`, `:43` `leeway: u64`, `:113` `new(alg)`). **Deux points de comportement du 12 à éprouver** : (a) le moteur doit être choisi **dans le `Cargo.toml`** (sans fournisseur, le journal dit que `encode` panique : à confirmer par le test de fumée AC2) ; (b) la confusion de types de `sub` : Kesh émet `sub` en chaîne (`jwt.rs:36`) et le relit en chaîne.

## Critères d'acceptation

1. **AC1 (la dépendance)** : `crates/kesh-api/Cargo.toml` déclare `jsonwebtoken` en **version 12** avec le moteur explicite retenu (Question 1) ; `Cargo.lock` régénéré ne porte **qu'une** `jsonwebtoken` (`cargo tree -i jsonwebtoken` ou `grep -c '^name = "jsonwebtoken"' Cargo.lock` = 1) ; `cargo deny check advisories` vert, **sans exception ajoutée**.
2. **AC2 (le comportement de `jwt.rs`, inchangé)** : les tests de `jwt.rs` (module `tests`, `:190-380` au moins) sont verts **sans assertion modifiée** ; un jeton émis par `encode_session` se relit par `decode_session` sous le moteur choisi (aucun panic de fournisseur absent), y compris dans le processus d'un test d'intégration qui ne passe jamais par `main`.
3. **AC3 (continuité des sessions)** : un test unitaire de `jwt.rs` décode un **jeton littéral émis par la 9.3.1** (secret `TEST_SECRET`, claims `sub`, `role`, `company_id`, `iat`, `exp` lointain — par exemple 4102444800, an 2100 —, avec et sans `idle_exp` et `remember`), **littéral produit avant le changement de version**, sur `main` ou à la tête de branche avant le `Cargo.toml` (T1), et collé tel quel. Il doit passer sous la 12. S'il échoue, STOP : reconnexion obligatoire, Question 4.
4. **AC4 (les refus conservés)** : sous la 12, sont refusés (`AppError::Unauthenticated`) : mauvais secret (existe : `jwt.rs:284`), échéance dépassée au-delà de 60 s (`:294`), jeton illisible (`:322`), `company_id` absent (`:360`) ; **neufs** (à relever d'abord par `grep -rn 'HS384\|"none"' crates/kesh-api/tests crates/kesh-api/src/auth` : seuls ceux qui n'existent pas s'ajoutent) : un jeton signé en **HS384** avec le bon secret ; un jeton **`alg: none`** non signé ; un `sub` de type entier (la confusion de types que la 12 corrige) ; un jeton sans `exp` ; tolérance de 30 s acceptée (`:308`).
5. **AC5 (les 71 binaires)** : `cargo build --workspace --all-targets` compile **sans qu'aucun des 71 binaires ni des 2 modules communs ne change**, ou, si un changement est inévitable, il est **listé fichier par fichier au Dev Agent Record** avec la ligne de la source de la 12 qui l'impose ; les suites d'authentification (`auth_e2e`, `auth_cookies_e2e`, `auth_audit_e2e`, `session_idle_e2e`, `remember_device_e2e`, `admin_pat_denied_e2e`, `api_keys_e2e`, `mcp_transport_e2e`, `mcp_admin_routes_e2e`, `cles_mcp_e2e`, `rbac_e2e`) sont vertes.
6. **AC6 (frontière)** : aucun changement de l'API HTTP (`git diff` hors `Cargo.*`, `jwt.rs` et tests : vide), aucune migration, aucun changement de messages d'erreur visibles (`AppError::Unauthenticated(format!("jwt decode: {e}"))` garde son préfixe ; le texte de `e` peut changer, il ne sort pas : à vérifier en lisant `errors.rs`).
7. **AC7 (manuel)** : voir § *Manuel*.

## Tâches

- [ ] **T0** — `cargo fetch` (hors des interdits de cette fiche, pour le développeur) puis lire **dans la source de la 12** : `Cargo.toml` (moteurs, versions des dépendances cryptographiques), `CHANGELOG.md`, `encoding.rs`, `decoding.rs`, `validation.rs`, `crypto/` (fournisseur par défaut, panique de `encode` sans fournisseur) ; corriger au Dev Agent Record tout ce que ce journal et cette fiche disent de la 12. Relever les **3 à 5 sites de décodage des tests** (`grep -rn "jsonwebtoken::decode\|DecodingKey\|Validation::new" crates/kesh-api/tests`). Décision de Guy sur la Question 1 relue.
- [ ] **T1 — Test rouge d'abord, et le littéral de la 9.3.1** (commit « test rouge », `refs #1383`) : **avant** de toucher `Cargo.toml`, générer sous la 9.3.1 les jetons littéraux d'AC3 (un petit test jetable qui imprime `encode_session(...)` avec `exp` lointain, **non commité**, résultat collé dans le test d'AC3) ; ajouter AC3 et les tests neufs d'AC4, **chacun nommant sa mutation** ; les voir passer sous la 9.3.1 (ils décrivent le comportement à conserver) ; **pilotes** : `cargo nextest run -E 'binary(auth_e2e) | binary(mcp_transport_e2e)'` avant et après.
- [ ] **T2 — La dépendance** : `Cargo.toml:47` (version 12 + moteur de la Question 1 ; `default-features = false` seulement si la 12 le permet et que `use_pem` n'est pas employé — Kesh n'emploie aucune clé PEM — **à décider à la lecture de la 12, sans le supposer**) ; `Cargo.lock` régénéré ; les adaptations de `jwt.rs` que T0 aura dites nécessaires, aucune autre.
- [ ] **T3 — Les 71 binaires et 2 modules communs** : build complet ; toute adaptation, listée (AC5).
- [ ] **T4 — Propagation** : `grep -rnE "jsonwebtoken|\b9\.3\b" docs crates/*/README.md Dockerfile .github` (valeur, pas formulation) ; `docs/ci.md` ou le guide du développeur s'ils citent la version ; le commentaire de `jwt.rs:20-22` (`Validation` possède `required_spec_claims`) relu contre la 12.
- [ ] **T5 — Gates** : ciblé entre deux passes (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(auth_e2e) | binary(mcp_transport_e2e) | binary(session_idle_e2e) | binary(remember_device_e2e)'` + les tests de `jwt.rs`) ; **gate complet et E2E complet** au dernier commit de code (l'issue demande l'E2E si l'authentification est touchée ; elle l'est). Pas de recette visuelle (aucun écran ne change). Recette de montée (`scripts/recette-montee.sh`) : **une session ouverte avant la mise à jour reste valide après** (AC3 en réel).

## Mutations (production : `auth/jwt.rs` et `Cargo.toml`, chaque test doit rougir)

- **M1** `decode_session` : `Validation::new(Algorithm::HS512)` (ou accepter plusieurs algorithmes) : le test du jeton HS384 et AC3 rougissent.
- **M2** retirer `validation.required_spec_claims = …` (`jwt.rs:164`) : `decode_fails_on_missing_company_id_claim` et « sans `exp` » rougissent.
- **M3** `leeway = 0` ou `600` (`:163`) : les tests de tolérance (`:294`, `:308`) rougissent.
- **M4** `encode` : `Header::new(Algorithm::HS512)` : AC3 (relecture du jeton émis par la 9.3.1) et le test d'aller-retour se contredisent ; le test de l'en-tête (HS256) rougit.
- **M5** retirer le moteur du `Cargo.toml` : **le test de fumée AC2 panique ou ne compile pas** (preuve que le moteur est exercé, et que la CI le voit).

## Manuel

Aucune règle visible ne change : un jeton de session reste valable à la mise à jour, aucun écran ne bouge, aucune configuration ne change (`KESH_JWT_SECRET`, 32 octets au moins : déjà au manuel d'administration, `grep -rn KESH_JWT_SECRET docs/manual/fr`, relu à T4 pour que la règle « ≥ 32 octets » demeure exacte ; la 12 refuse un secret vide, que Kesh refuse déjà). Si AC3 échoue et qu'une reconnexion s'impose, la règle s'écrit au chapitre de mise à jour (`mise-a-jour-de-kesh.tex`). **Aucune ligne de manuel attendue ; T4 en garde la preuve (grep vide).**

## Version, modules

Aucune migration ; contrat de l'API inchangé ; release `b` déjà acquise (113-2). **Modules** (production) : `kesh-api` seul (`Cargo.toml`, `auth/jwt.rs`). Les 73 fichiers de tests ne comptent pas comme modules de production ; la **règle de splitting ne s'applique pas** tant qu'aucun fichier de test n'a besoin d'être modifié (Question 2).

## Recoupements

- 113-2 : `tests/auth_e2e.rs` (la 113-2 y migre 11 lignes) ; second arrivé résout ; **les deux stories ne se chevauchent pas en production**.
- Contributeur (Epics 85-87) : sa PR peut mettre à jour des dépendances ; `Cargo.lock` se régénère après fusion. Ses tests fabriquent-ils des jetons avec la bibliothèque ? (question de l'epic à son agent).
- 113-4 (`zip`) : `Cargo.toml` et `Cargo.lock` de `kesh-api` ; fusion triviale (lignes distinctes).
- `deny.toml` : aucune ligne ne change ; si le moteur `rust_crypto` fait entrer un avis neuf, il se traite à l'entrée, non en exception d'office.

## Notes de version

*(À publier après la mise à jour du NAS.)* Sécurité : la bibliothèque qui signe et vérifie les jetons de session passe de la version 9 à la version 12. Sans effet visible : les sessions ouvertes avant la mise à jour restent valables (à confirmer à la recette de montée ; sinon : reconnexion nécessaire une fois).

## Dev Notes

- **Le secret reste ≥ 32 octets** : la 12 rejette un secret vide, Kesh le refusait déjà au démarrage ; aucun test à changer pour cela.
- **Ne pas élargir `Validation`** : HS256 seul, `required_spec_claims` identiques, `leeway` 60 s (sur `exp` seulement ; `idle_exp` est contrôlée par l'appelant, `jwt.rs:155-160`).
- **Le jeton littéral d'AC3 ne contient aucun secret réel** : `TEST_SECRET` des tests (`jwt.rs`, module `tests`), jamais `KESH_JWT_SECRET` d'une installation.
- `#[sqlx::test(migrations = "../kesh-db/test-schema")]` pour tout test d'intégration neuf (aucun attendu).

### References

- [Source: crates/kesh-api/Cargo.toml#47 ; Cargo.lock#1938-1950 ; deny.toml#14-26]
- [Source: crates/kesh-api/src/auth/jwt.rs#11, #19-24, #89-110, #144-150, #155-180, #190-380 ; src/config.rs#89, #455]
- [Source: crates/kesh-api/tests/common/mcp.rs#698 ; common/tva.rs#17, #215]
- [Source: jsonwebtoken-10.3.0 (registre local) : Cargo.toml `[features]`, src/encoding.rs#32, #156, src/decoding.rs#93, #273, src/validation.rs#38, #43, #113 ; CHANGELOG amont de la 10.0.0 à la 12.0.0]
- [Source: _bmad-output/planning-artifacts/epic-113-securite.md]

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-22 — Fiche rédigée (Sonnet 5.5), statut `drafted` : la 12 n'est pas téléchargée (lue : 9.3.1, 10.3.0, journal amont jusqu'à la 12.0.0) ; sites recomptés (75 fichiers : 71 binaires, 2 modules communs, `jwt.rs`, `Cargo.toml`) ; aucune exception de `deny.toml` à retirer ; pas de découpage proposé (aucune ligne de test attendue), pilotes en tête de T1 ; cinq mutations ; quatre questions pour Guy (moteur, largeur, ordre, reconnexion). Validation à lancer.
