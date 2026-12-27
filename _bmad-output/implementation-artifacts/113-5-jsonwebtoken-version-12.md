# Story 113.5 : la dépendance `jsonwebtoken` passe de la version 9 à la version 12 (#1383)

Status: done

*Epic 113 (sécurité, v0.29.0), story 113-5 ; issue [#1383](https://github.com/guycorbaz/kesh/issues/1383) (`enhancement`, étiquette **P2** à ce jour, **P1** par décision de Guy du 2026-12-21 : voir Q1 de l'epic). **Sans migration, sans changement du contrat de l'API, sans changement visible.** Fiche rédigée le 2026-12-22 (Sonnet 5.5), code lu sur `epic/113-securite` à `636d54175` ; **révisée le 2026-12-22** (Opus 5.5) après l'arrêt du développement sur la condition de T0, code relu sur `story/113-5-jsonwebtoken-version-12` à `50716bbbb`. Confidentialité (fichier d'epic) : cette fiche ne dit rien de plus que l'issue publique.*

**D3 (proposée à Guy le 2026-12-22, premier recyclage) : filtre du diff retiré, contrôle par décompte, recherche et compilation.**

## Décisions de Guy du 2026-12-22

- **D2 — Une seule story, par dérogation à la règle de splitting** (voir § *Dérogation règle de splitting*). La source de la 12.0.0 change la signature de `EncodingKey::from_secret` et de `DecodingKey::from_secret` (elles rendent un `Result`) : les **82 sites** de `crates/` aujourd'hui (83 avec le test HS384 de T1) doivent changer (§ *Inventaire clos*). L'adaptation des sites de test est une **étape mécanique** (T3) : `.expect("secret de test")` ajouté à chaque appel de test, par script, contrôlée par un décompte et par la compilation. Le code de production traite l'erreur proprement (T2, § *Production*).
- **D1 — Moteur cryptographique : `rust_crypto`.** Depuis la 10.0.0 la bibliothèque n'a plus de moteur par défaut ; la 12.0.0 le confirme (`Cargo.toml` : `aws_lc_rs = ["dep:aws-lc-rs"]`, `rust_crypto = ["dep:ed25519-dalek", "dep:hmac", "dep:p256", "dep:p384", "dep:rsa", "dep:sha2"]`, `default = ["use_pem"]`). Kesh ne signe que du HS256 (`auth/jwt.rs:106`, `:146`). `rust_crypto` : Rust pur, aucune chaîne C de plus dans l'image Docker ni dans la CI. Ce choix fait entrer une seconde version de `rsa` (AC1).

## Dérogation règle de splitting

La règle (CLAUDE.md § *Règle de splitting préventif*) voudrait une story zéro sur deux binaires pilotes, puis des stories de déploiement. Ici, le découpage laisserait une **fusion intermédiaire qui ne compile pas** : dès que `Cargo.toml` passe à la 12, chacun des 82 sites cesse de compiler (`from_secret` rend un `Result`, que `encode` et `decode` n'acceptent pas comme clé) ; une story qui n'adapterait que les pilotes casserait `cargo build --workspace --all-targets` pour les 69 autres binaires et les deux modules `common`. Inversement, adapter les sites de test **avant** la montée est impossible sous la 9.3.1 (`from_secret` y rend `Self`, sans `.expect`). Le changement est donc indivisible ; sa largeur est tenue par le caractère **mécanique** de T3 (une seule transformation, scriptée, comptée), relu comme un tout et non fichier par fichier. Décision de Guy du 2026-12-22.

## Questions restantes pour Guy (sans réponse, la recommandation s'applique et le Dev Agent Record le dit)

1. ~~Largeur~~ : tranchée par D2.
2. **Ordre.** Après la 113-2 (quatre fichiers communs : `admin_full_import_e2e.rs`, `auth_e2e.rs`, `remember_device_e2e.rs` et `session_idle_e2e.rs`, relevés par `git diff --name-only origin/epic/113-securite...origin/story/113-2-jeton-renouvellement-cookie-seul` croisé avec les sites `from_secret` ; aucune ligne de production commune) ; la 113-3 ne touche pas `auth/jwt.rs`. *Recommandation* : ordre de l'epic (113-2, 113-5, 113-3). Aucune décision écrite à ce jour.
3. **Reconnexion à la mise à jour ?** Voir AC3 : la fiche prouve qu'un jeton émis par la 9.3.1 reste lu ; si le développeur trouve que non, la reconnexion s'écrit aux notes de version et Guy en est averti avant la fusion.

## Story

En tant qu'**administrateur d'une installation Kesh**,
je veux que **la bibliothèque qui signe et vérifie les jetons de session soit à jour**,
afin de **ne plus porter une dépendance d'authentification en retard de trois versions majeures**, sans que personne ne perde sa session.

## Prémisse vérifiée au code

- **Déclaration** : `crates/kesh-api/Cargo.toml:47`, `jsonwebtoken = "9"` ; `Cargo.lock` : **9.3.1**, dépendances `base64`, `js-sys`, `pem`, `ring`, `serde`, `serde_json`, `simple_asn1`. Aucun autre crate ne la déclare. **`deny.toml` ne cite pas `jsonwebtoken`** (trois exceptions : lopdf #791, rsa #1385, url) : aucune exception à retirer. Le motif du P1 est la décision du 2026-12-21, non un avis RustSec.
- **Le seul fichier de production** : `crates/kesh-api/src/auth/jwt.rs`. `encode_session_claims` (`:144-151`) : `Header::new(Algorithm::HS256)`, `EncodingKey::from_secret(secret)` (`:148`), erreur déjà rendue en `AppError::Internal("jwt encode: …")` ; `decode_session` (`:161-169`) : `Validation::new(Algorithm::HS256)`, `leeway = 60`, `required_spec_claims`, `DecodingKey::from_secret(secret)` (`:166`), erreur rendue en `AppError::Unauthenticated("jwt decode: …")`. `encode` (`:88-111`) et `decode` (`:178-181`) sont `#[cfg(test)]`. Appelants de production : `routes/auth.rs:351`, `:617`, `:865`, `:1031`, `routes/setup.rs:291` (encodage, par `?`) ; `middleware/auth.rs:154` (décodage, par `?`).
- **Le secret n'est jamais vide en production** : `KESH_JWT_SECRET` de moins de 32 octets refuse le démarrage (`config.rs:733-734`, `ConfigError::WeakJwtSecret`, message `:86-91`) ; le constructeur de test applique le même invariant (`config.rs:482`). Le refus au démarrage existe donc déjà : la 12 n'en demande pas un second.
- **Ce que la source de la 12.0.0 change pour Kesh** (lue par le développeur à T0, § *Dev Agent Record*) :
  - **rupture employée** : `EncodingKey::from_secret(secret: &[u8]) -> Result<Self>` (`encoding.rs:34`) et `DecodingKey::from_secret(secret: &[u8]) -> Result<Self>` (`decoding.rs:95`), qui rendent `Err(ErrorKind::InvalidKeyFormat)` pour un secret vide, et lui seul (`encoding.rs:35-37`, `decoding.rs:96-98`) ; en 9.3.1 elles rendaient `Self` ;
  - **inchangés** : `encode`, `decode`, `Validation::new`, `leeway`, `required_spec_claims`, `Header::new`, `Algorithm::HS256` ;
  - **moteur** : choisi à la compilation quand `rust_crypto` est seul activé ; sans moteur, panique (`crypto/mod.rs:226`, panique de `get_default()`) ; `CryptoProvider::try_get_default()` existe (`crypto/mod.rs:108`) ;
  - **édition 2024, `rust-version = "1.88.0"`** (`Cargo.toml:13-14`) : sous la chaîne de l'image (`rust:1.97`).

## Inventaire clos des sites `from_secret` (82)

Commande : `git grep -n from_secret -- crates` à `50716bbbb`, **82 lignes**, toutes sur une seule ligne de code (aucun appel coupé : `grep -E 'from_secret\($'` vide). Rangement : **3** sites hors module `tests` de `jwt.rs` (`:148`, `:166` production ; `:108` dans `encode`, `#[cfg(test)]`, traité comme la production parce qu'il rend déjà un `Result<_, AppError>`) ; **1** dans le module `tests` de `jwt.rs` (`:373`) ; **2** dans les modules `common` ; **76** dans **71** binaires de test (68 binaires à un site, `remember_device_e2e.rs` et `session_idle_e2e.rs` à deux, `auth_e2e.rs` à quatre : 68 + 4 + 4 = 76). Total : 3 + 1 + 2 + 76 = **82**. **Sites de test à adapter** : 1 + 2 + 76 = **79** (aujourd'hui) ; après T1, 83 sites et 80 à adapter ; à l'intégration avec l'Epic 111, 84 et 81. Répartition des adaptations : T2 les 3 sites de production et les 2 sites du module `tests` de `jwt.rs` (`:373` et le test HS384) ; T3 les 2 modules `common` et les 76 sites des binaires, soit **78**. Arguments rencontrés : `TEST_JWT_SECRET` (75), `secret` (4, production et `encode`), `TEST_JWT_SECRET.as_bytes()` (2), `TEST_SECRET` (1).

```
# production (src/auth/jwt.rs, hors module tests)
crates/kesh-api/src/auth/jwt.rs:108:        &EncodingKey::from_secret(secret),
crates/kesh-api/src/auth/jwt.rs:148:        &EncodingKey::from_secret(secret),
crates/kesh-api/src/auth/jwt.rs:166:    jsonwebtoken::decode::<SessionClaims>(token, &DecodingKey::from_secret(secret), &validation)
# module tests de jwt.rs
crates/kesh-api/src/auth/jwt.rs:373:            &jsonwebtoken::EncodingKey::from_secret(TEST_SECRET),
# modules common
crates/kesh-api/tests/common/mcp.rs:701:        &jsonwebtoken::EncodingKey::from_secret(TEST_JWT_SECRET.as_bytes()),
crates/kesh-api/tests/common/tva.rs:218:        &EncodingKey::from_secret(TEST_JWT_SECRET),
# binaires de test (71 fichiers, 76 sites)
crates/kesh-api/tests/account_currency_e2e.rs:93:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/account_groups_e2e.rs:115:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/account_summary_e2e.rs:135:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/account_vat_defaults_e2e.rs:128:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/accounts_e2e.rs:122:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/accounts_export_e2e.rs:128:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/accounts_parent_guard_e2e.rs:125:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/admin_auto_backup_e2e.rs:323:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/admin_backup_e2e.rs:123:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/admin_full_export_e2e.rs:119:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/admin_full_import_e2e.rs:135:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/admin_pat_denied_e2e.rs:757:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/api_keys_e2e.rs:116:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/audit_log_e2e.rs:132:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/auth_e2e.rs:252:        &jsonwebtoken::DecodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/auth_e2e.rs:747:        &EncodingKey::from_secret(secret),
crates/kesh-api/tests/auth_e2e.rs:930:        &jsonwebtoken::DecodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/auth_e2e.rs:1399:        &jsonwebtoken::DecodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/bank_accounts_closed_e2e.rs:139:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/bank_accounts_e2e.rs:119:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/bank_imports_e2e.rs:116:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/bank_profiles_e2e.rs:113:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/bank_statements_manual_e2e.rs:117:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/cles_mcp_e2e.rs:624:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/closing_checks_e2e.rs:101:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/company_invoice_settings_postable_e2e.rs:120:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/contacts_client_reste_client_e2e.rs:123:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/contrepartie_tva_e2e.rs:127:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/credit_card_e2e.rs:109:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/currency_settings_e2e.rs:102:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/customer_account_e2e.rs:163:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/dates_bornes_e2e.rs:108:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/dunning_config_e2e.rs:101:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/dunning_reminders_e2e.rs:114:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/email_templates_e2e.rs:110:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/exchange_rates_api_e2e.rs:83:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/exchange_rates_fetch_e2e.rs:129:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/exports_global_e2e.rs:146:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/fx_revaluation_e2e.rs:95:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/homepage_summary_e2e.rs:175:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/inbox_import_e2e.rs:158:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/journal_entries_foreign_currency_e2e.rs:89:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/journal_entries_fx_ecrans_e2e.rs:94:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/letterings_e2e.rs:809:        &jsonwebtoken::EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/mcp_admin_routes_e2e.rs:140:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/mcp_transport_e2e.rs:229:        &EncodingKey::from_secret(TEST_JWT_SECRET.as_bytes()),
crates/kesh-api/tests/paypal_download_e2e.rs:442:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/paypal_import_e2e.rs:115:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/paypal_reconciliation_e2e.rs:121:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/project_reports_e2e.rs:111:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs:142:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_e2e.rs:143:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_group_e2e.rs:124:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_link_e2e.rs:141:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_link_entry_e2e.rs:160:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_manual_e2e.rs:129:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_rules_e2e.rs:122:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_split_e2e.rs:122:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs:136:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/rejeu_interblocage_e2e.rs:143:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/remember_device_e2e.rs:176:    jsonwebtoken::decode::<Value>(token, &DecodingKey::from_secret(TEST_JWT_SECRET), &v)
crates/kesh-api/tests/remember_device_e2e.rs:490:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reports_e2e.rs:127:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/reports_export_e2e.rs:133:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/services_motif.rs:155:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/services_rollout.rs:150:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/session_idle_e2e.rs:173:    jsonwebtoken::decode::<Value>(token, &DecodingKey::from_secret(TEST_JWT_SECRET), &v)
crates/kesh-api/tests/session_idle_e2e.rs:194:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/stripe_download_e2e.rs:336:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/stripe_import_e2e.rs:118:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/stripe_reconciliation_e2e.rs:122:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/vat_codes_e2e.rs:108:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/vat_form_export_e2e.rs:789:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/vat_settings_e2e.rs:114:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/wise_import_e2e.rs:114:        &EncodingKey::from_secret(TEST_JWT_SECRET),
crates/kesh-api/tests/wise_reconciliation_e2e.rs:120:        &EncodingKey::from_secret(TEST_JWT_SECRET),
```

## Critères d'acceptation

1. **AC1 (la dépendance)** : `crates/kesh-api/Cargo.toml` déclare `jsonwebtoken = { version = "12", default-features = false, features = ["rust_crypto"] }` : `default-features = false` retire `use_pem` (`pem`, `simple_asn1`), que Kesh n'emploie pas (`git grep -niE "_pem|from_(rsa|ec|ed)_" -- crates` vide à la révision) ; si la compilation le dément, garder les fonctionnalités par défaut et le dire au Dev Agent Record. `Cargo.lock` régénéré ne porte **qu'une** `jsonwebtoken` (`grep -c '^name = "jsonwebtoken"' Cargo.lock` = 1, version 12.0.0 ou ultérieure 12.x). **Versions tirées par la 12.0.0 avec `rust_crypto`** (projet jetable de T0) : `rsa` 0.10.0, `hmac` 0.13.0, `sha2` 0.11.3, `ed25519-dalek` 3.0.0, `p256` 0.14.0, `p384` 0.14.0, `base64` 0.23.1. **Doublons** : le contrôle `cargo tree -d` liste les doublons de `Cargo.lock` (au moins `rsa` 0.9.10 par `sqlx-mysql` et 0.10.0, `hmac`, `sha2`, et vraisemblablement `digest`, `crypto-common`, `signature`, `pkcs8`, `spki`, `der` et des crates neuves comme `crypto-bigint`, `curve25519-dalek`, `elliptic-curve`, `ecdsa`) ; chacun se justifie (version tirée par `rust_crypto`) ou se retire ; la liste complète de `cargo tree -d` et le nombre de paquets neufs de `Cargo.lock` (diff) sont relevés au Dev Agent Record et dits à Guy. **Contrôle `cargo deny check advisories`** vert. RUSTSEC-2023-0071 est tranché d'après la base d'avis locale (`~/.cargo/advisory-dbs/advisory-db-3157b0e258782691/crates/rsa/RUSTSEC-2023-0071.md`, `[versions] patched = [">= 0.10.0"]`) : `rsa` 0.10.0 est corrigée, l'avis ne vise que 0.9.10 (`sqlx-mysql`), donc **`deny.toml` inchangé attendu** (le commentaire `deny.toml:22` reste vrai) ; `cargo deny` se lance quand même, seul il tranche les versions des crates neuves (`curve25519-dalek`, `crypto-bigint`, `ecdsa`, `ed25519-dalek`) ; un avis neuf entré par une autre crate ajoutée se traite à l'entrée. Le `deny.toml` ne contrôle pas les doublons (seule la section `advisories` sert, `deny.toml:2-3`) : ils se disent, ils ne bloquent pas.
2. **AC2 (le comportement de `jwt.rs`, inchangé)** : les tests de `jwt.rs` (module `tests`, `:183-384`) sont verts **sans assertion modifiée** ; un jeton émis par `encode_session` se relit par `decode_session` sous le moteur choisi (aucune panique de fournisseur absent), y compris dans le processus d'un test d'intégration qui ne passe jamais par `main`.
3. **AC3 (continuité des sessions)** : un test unitaire de `jwt.rs` décode un **jeton littéral émis par la 9.3.1** (secret `TEST_SECRET`, claims `sub`, `role`, `company_id`, `iat`, `exp` fixé à **4102444800** (an 2100) à la main dans les `SessionClaims` passés à `encode_session_claims` ; avec et sans `idle_exp` et `remember`), **produit avant le changement de version** (T1) et collé tel quel. Il doit passer sous la 12. S'il échoue, STOP : reconnexion obligatoire, question restante 3.
4. **AC4 (les refus conservés)** : sous la 12, sont refusés (`AppError::Unauthenticated`) : mauvais secret (existe : `jwt.rs:284`), échéance dépassée au-delà de 60 s (`:294`), jeton illisible (`:322`), `company_id` absent (`:360`) ; **neufs** : `decode_session_refuse_un_jeton_hs384` (un jeton signé en **HS384** avec le bon secret, tue M1b ; écrit à T1 avec `EncodingKey::from_secret(TEST_SECRET)` : c'est un site de test de plus, compté partout) ; le test d'en-tête `encode_session_emet_un_en_tete_hs256` (`decode_header`). **Tests de non-régression de la bibliothèque, sans mutation tuable, retirés** (angle mort assumé : aucune des huit mutations ne les tue) : `alg: none` (ne se désérialise pas dans `Algorithm`, le refus vient de la bibliothèque), `sub` entier (refusé par serde, `sub: String`, `jwt.rs:41-43`), jeton sans `exp` (refusé par serde, `exp: i64`). Relevé à la rédaction (`git grep -nE 'HS384|HS512|alg.{0,4}none' -- crates/kesh-api/src/auth` et les cinq binaires d'authentification) : `jwt.rs:82` et `:155`, deux commentaires, aucun test ; la tolérance de 30 s acceptée existe déjà (`:308`).
5. **AC5 (le secret invalide, en production)** : `encode_session_claims` et `decode_session` **propagent** l'erreur de `from_secret` en `AppError::Internal` (§ *Production*), sans `unwrap`, `expect` ni panique ; deux tests neufs du module `tests` de `jwt.rs` le prouvent : `encode_session_claims_refuse_un_secret_vide` (`encode_session_claims(&claims, b"")` rend `Err(AppError::Internal(_))`) et `decode_session_refuse_un_secret_vide` (`decode_session(jeton_valide, b"")` rend `Err(AppError::Internal(_))`, et non `Unauthenticated` : un secret vide est une faute du serveur, non du client). Aucun autre site de production n'appelle `from_secret` (inventaire).
6. **AC6 (les 71 binaires et 2 modules `common`, étape mécanique)** : chacun des **80** sites de test (79 de l'inventaire plus le site du test HS384 de T1, dans le module `tests` de `jwt.rs` ; les deux sites de `jwt.rs` se traitent à T2, les 78 autres à T3) porte `.expect("secret de test")` et rien d'autre ne change dans ces fichiers. **Contrôle, sur l'arbre après `cargo fmt`** (`cargo fmt` coupe trois sites de test en plusieurs lignes parce que l'ajout de 25 caractères dépasse 100 colonnes : `common/mcp.rs:701`, `remember_device_e2e.rs:176`, `session_idle_e2e.rs:173`) : (a) `git grep -c 'expect("secret de test")' -- crates` vide avant T2 (vérifié à la révision) ; après T3 et `cargo fmt`, `git grep -o 'expect("secret de test")' -- crates | wc -l` = **80** (occurrences de la chaîne, non lignes complètes ; les 2 sites de `jwt.rs` compris, posés à T2) ; (b) aucun site `from_secret(` qui ne soit suivi, **fin de ligne et retours à la ligne compris**, de `.expect(` ou de `.map_err(` : `git grep -lz 'from_secret(' -- crates | xargs -0 perl -0777 -ne 'while(/from_secret\((?:[^()]|\([^()]*\))*\)(?!\s*\.(?:expect|map_err)\()/g){print "$ARGV\n"}' | wc -l` doit rendre **0** après T3 (zéro site fautif, y compris les trois sites coupés par rustfmt et les trois sites de production traités à T2 par `.map_err(`). Rejouée sur l'arbre d'aujourd'hui, elle rend **82** (aucun site traité) ; rejouée sur un fichier d'essai (trois sites traités, dont un coupé sur deux lignes, plus deux non traités), elle rend 0 puis 2 ; (c) `git diff --stat` de T3 ne nomme que les 71 binaires et les 2 modules `common` (ni `jwt.rs`, traité à T2, ni `Cargo.toml` ni `Cargo.lock`, commités à T2) ; `cargo build --workspace --all-targets` compile, puis le gate. Sorties copiées au Dev Agent Record. **Trois états des chiffres : aujourd'hui, 82 sites, 79 à adapter, 71 binaires ; après T1, 83 sites et 80 à adapter, 71 binaires ; à l'intégration avec l'Epic 111, 84 sites, 81 à adapter et 72 binaires** (§ *Recoupements*, `reconciliation_carte_credit_e2e.rs:128`). Les suites d'authentification (`auth_e2e`, `auth_cookies_e2e`, `auth_audit_e2e`, `session_idle_e2e`, `remember_device_e2e`, `admin_pat_denied_e2e`, `api_keys_e2e`, `mcp_transport_e2e`, `mcp_admin_routes_e2e`, `cles_mcp_e2e`, `rbac_e2e`) sont vertes.
7. **AC7 (frontière)** : aucun changement de l'API HTTP (`git diff` hors `Cargo.*`, `deny.toml`, `jwt.rs`, tests, la fiche et `sprint-status.yaml` : vide), aucune migration, aucun changement de message visible : les préfixes `jwt encode:` et `jwt decode:` demeurent ; le préfixe neuf `jwt key:` (AC5) passe par `AppError::Internal`, dont le détail ne sort pas dans la réponse (`errors.rs:4269`, et le test `:10943` qui vérifie qu'un détail interne n'est pas servi : à relire au développement).
8. **AC8 (manuel)** : voir § *Manuel*.

## Production

**Choix : propagation, pas de second refus au démarrage.** Le refus au démarrage existe déjà, plus strict que la 12 (moins de 32 octets, `config.rs:733-734`) : `from_secret` ne peut échouer en production. Ajouter un contrôle de démarrage qui appellerait `from_secret` redoublerait `WeakJwtSecret` sans rien protéger de plus. Les deux fonctions rendent déjà un `Result<_, AppError>` dont les appelants propagent par `?` (§ *Prémisse*) : la variante la plus simple est un `map_err` local, **sans changer aucune signature ni aucun appelant** :

- `encode_session_claims` (`jwt.rs:148`) : `EncodingKey::from_secret(secret).map_err(|e| AppError::Internal(format!("jwt key: {e}")))?` ;
- `decode_session` (`jwt.rs:166`) : la clé construite d'abord, de même, puis `jsonwebtoken::decode` inchangé : l'erreur de clé est `Internal` (500), l'erreur de jeton reste `Unauthenticated` (401) ;
- `encode` (`jwt.rs:108`, `#[cfg(test)]`) : même `map_err`, pour garder la forme de `encode_session_claims` (DRY : un petit assistant privé `cle_hmac_encodage` / `cle_hmac_decodage` est permis s'il sert les trois sites).

## Tâches

- [x] **T0** — Lire la source de la 12 sans modifier le dépôt (projet jetable hors dépôt, `cargo fetch`). **Fait le 2026-12-22** : constat au § *Dev Agent Record* ; il a déclenché la condition d'arrêt (signature changée) et D2.
- [x] **T1 — Test rouge d'abord, et le littéral de la 9.3.1** (commit « test rouge », `refs #1383`), **avant** de toucher `Cargo.toml` : générer sous la 9.3.1 les jetons littéraux d'AC3 (petit test jetable, **non commité**, qui construit des `SessionClaims` (`pub`, `jwt.rs:64`) avec `exp: 4102444800` et les passe à `encode_session_claims(&claims, TEST_SECRET)` (`:144`) en imprimant le résultat ; `encode_session` ne convient pas, il calcule `exp = now + lifetime`, `:115-139`) ; coller le résultat dans le test d'AC3 ; ajouter AC3 et les tests neufs d'AC4 (`decode_session_refuse_un_jeton_hs384` et `encode_session_emet_un_en_tete_hs256`, chacun nommant sa mutation), et les voir passer sous la 9.3.1. Les deux tests d'AC5 s'écrivent aussi ici et **rougissent** sous la 9.3.1 (la 9.3.1 accepte un secret vide : `encode_session_claims(…, b"")` rend `Ok`) : c'est le test rouge de la story.
- [x] **T2 — La montée** : `Cargo.toml:47` (AC1) ; `Cargo.lock` régénéré (`cargo update -p jsonwebtoken`, `base64` 0.23.1 y étant déjà) ; `cargo tree -d` relevé (AC1) ; `deny.toml` inchangé attendu (AC1) ; `jwt.rs` adapté selon § *Production* (trois sites de production, `:108`, `:148`, `:166`) **et** ses deux sites de test (`:373` et celui du test HS384 : `.expect("secret de test")`), pour que la cible de test de la bibliothèque `kesh-api` compile : `cargo test -p kesh-api --lib auth::jwt` passe alors, et les tests d'AC5 et d'AC3 y sont verts. Le reste du dépôt (les 78 sites des binaires et des modules `common`) ne compile pas encore ; **T2 se commite, puis T3** (deux commits séparés), le gate ne tourne qu'après T3. Chaque commit compile pour ce qu'il annonce : T1 sous la 9.3.1 (tout), T2 la bibliothèque et ses tests unitaires, T3 tout le dépôt.
- [x] **T3 — Étape mécanique, 78 sites de test** : un script (gardé au Dev Agent Record, par exemple `perl -pi -e 's/from_secret\(((?:[^()]|\([^()]*\))*)\)/from_secret($1).expect("secret de test")/g'`) appliqué aux seuls fichiers de l'inventaire hors `jwt.rs` : les 71 binaires, `tests/common/mcp.rs` et `tests/common/tva.rs` (`jwt.rs` est entièrement traité à T2 : le script ne le touche jamais). Puis `cargo fmt --all` (trois sites coupés, nommés à AC6), contrôles (a) et (b) d'AC6 (décompte `-o` = 80, recherche des sites fautifs = 0), sorties copiées, `cargo build --workspace --all-targets`. Commit séparé « étape mécanique », qui ne porte que cette transformation et le `cargo fmt`.
- [x] **T4 — Propagation** : `grep -rnE "jsonwebtoken|\b9\.3\b" docs crates/*/README.md Dockerfile .github` (valeur, pas formulation) ; le doc-comment de `jwt.rs:17-25` corrigé : il laisse croire que la bibliothèque contrôle `company_id`, alors que `required_spec_claims` ne retient que `exp`, `nbf`, `aud`, `iss`, `sub` (à relire dans `validation.rs` de la 12) et que `company_id` et `iat` sont imposés par serde (champs non facultatifs de `Claims`, `jwt.rs:41-50`).
- [ ] **T5 — Gates** *(gate ciblé fait, voir Dev Agent Record ; gate complet, E2E complet et contrôle manuel de continuité : orchestrateur, serveur d'exécution)* : ciblé entre deux passes (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(auth_e2e) | binary(mcp_transport_e2e) | binary(session_idle_e2e) | binary(remember_device_e2e)'` + les tests de `jwt.rs`) ; **gate complet et E2E complet** au dernier commit de code (l'authentification est touchée). Pas de recette visuelle. Contrôle manuel de la continuité, la recette de montée se reconnectant par mot de passe (`scripts/recette-montee.sh:934`, `login()` `:370-376`) : sur l'installation jetable, garder l'`accessToken` obtenu **avant** la mise à jour et le réemployer sur `GET /api/v1/auth/me` **après**, dans la durée `KESH_JWT_EXPIRY_MINUTES` (défaut 15) ; attendu `200`.

## Mutations (production : `auth/jwt.rs` et `Cargo.toml`, chaque test doit rougir)

Recompte à la révision : M1a à M5 restent valables (aucune ne touche `from_secret` ; numéros de ligne relus à `50716bbbb`, inchangés) ; M6a et M6b sont neuves. **Huit mutations** (M1a, M1b, M2, M3, M4, M5, M6a, M6b).

- **M1a** `decode_session` : `Validation::new(Algorithm::HS512)` : les aller-retour (`jwt.rs:190`, `:207`) et AC3 rougissent. **M1b** `validation.algorithms = vec![Algorithm::HS256, Algorithm::HS384]` : `decode_session_refuse_un_jeton_hs384` (AC4) rougit.
- **M2** `validation.validate_exp = false` (`jwt.rs:162-164`) : `decode_fails_on_expired_token_beyond_leeway` (`:294`) rougit. La ligne `required_spec_claims = …` (`:164`) n'a pas de mutation tuable (`Validation::new` exige déjà `exp`, la bibliothèque ignore `company_id` et `iat`, serde refuse tout claim absent) : **angle mort assumé**, à re-vérifier dans `validation.rs` de la 12 (T4).
- **M3** `leeway = 0` ou `600` (`:163`) : les tests de tolérance (`:294`, `:308`) rougissent.
- **M4** `encode_session_claims` : `Header::new(Algorithm::HS512)` (`jwt.rs:146`) : l'aller-retour de session (`:207`) et `encode_session_emet_un_en_tete_hs256` rougissent. Le `Header::new` de `encode` (`:106`, `#[cfg(test)]`) n'est pas de la production.
- **M5** retirer `rust_crypto` du `Cargo.toml` : `encode_decode_round_trip` (`:190`) et les autres tests qui encodent paniquent (`crypto/mod.rs:226`) ou ne compilent pas.
- **M6a** `decode_session` : l'erreur de clé rendue en `AppError::Unauthenticated` au lieu de `Internal` : `decode_session_refuse_un_secret_vide` rougit.
- **M6b** `encode_session_claims` : `.expect("clé")` au lieu de la propagation : `encode_session_claims_refuse_un_secret_vide` rougit (panique au lieu d'un `Err`).

## Manuel

Aucune règle visible ne change : un jeton de session reste valable à la mise à jour, aucun écran ne bouge, aucune configuration ne change. `KESH_JWT_SECRET` (32 octets au moins, refus au démarrage) est déjà au manuel d'administration (`git grep -nE 'KESH\\\\?_JWT\\\\?_SECRET' -- docs/manual/fr`, qui rend **17 lignes** dans `configuration.tex`, `installation.tex`, `mise-a-jour-de-kesh.tex`, `sauvegarde-et-restauration.tex` et `securite.tex`, dont `configuration.tex:96` (« 32 octets au moins ») et `:147` (refus sous 32 octets) ; aucune ne parle de la bibliothèque, du moteur ni de la signature : elles décrivent le secret, qui ne change pas, donc aucune ne demande de changement ; relu à T4) ; la 12 refuse un secret vide, que Kesh refuse déjà. Si AC3 échoue et qu'une reconnexion s'impose, la règle s'écrit au chapitre de mise à jour (`mise-a-jour-de-kesh.tex`). **Aucune ligne de manuel attendue ; T4 en garde la preuve (grep).**

## Version, modules

Aucune migration ; contrat de l'API inchangé ; release `b` déjà acquise (113-2). **Modules de production** : `kesh-api` seul (`Cargo.toml`, `auth/jwt.rs`), plus `deny.toml` à la racine si AC1 l'exige. Les 73 fichiers de tests changent par l'étape mécanique (T3) et ne comptent pas comme modules ; la largeur est couverte par D2 (§ *Dérogation règle de splitting*).

## Recoupements

- **113-2** : `tests/auth_e2e.rs` (la 113-2 y migre 11 lignes ; déjà fusionnée dans cette branche, `50716bbbb`), `tests/admin_full_import_e2e.rs` (un site, `:135`), et `tests/remember_device_e2e.rs`, `tests/session_idle_e2e.rs` (deux sites chacun, `common::refresh_cookie`) ; l'étape mécanique touche quatre lignes `from_secret` d'`auth_e2e.rs`, une d'`admin_full_import_e2e.rs` et deux de chacun des deux autres ; aucune ligne de production commune.
- **Toute story ouverte qui ajoute un test fabriquant un jeton** (`from_secret` dans un binaire de `crates/kesh-api/tests/`) entre en conflit **sémantique** sans conflit de texte : sous la 12 son site ne compile pas. **Cas déjà présent : un 83e site dans l'Epic 111** (`crates/kesh-api/tests/reconciliation_carte_credit_e2e.rs:128`, story 111-9 ; `epic/112` et `epic/113` en comptent 82). Aucun conflit de texte, mais `cargo build --workspace --all-targets` casse à l'intégration sur ce binaire, et les chiffres d'AC6 deviennent 84 / 81 / 72 binaires. **Tâche d'intégration** : la story qui entre en second applique la même transformation (`.expect("secret de test")`) à ce site. **Consigne pour la branche de release** : après fusion des epics, `git grep -nA1 'from_secret(' -- crates` et recomptage (`git grep -o 'expect("secret de test")' -- crates | wc -l` = nombre de sites moins les trois sites de `jwt.rs` hors module `tests`) ; un `grep -v` ligne à ligne est faussé par les coupures de rustfmt ; ne doivent rester sans `.expect` que ces trois sites, traités à T2.
- **Contributeur (Epics 85-87)** : la PR #2208 n'ajoutait aucun site `jsonwebtoken` à la passe P1 (ses tests passent par `common/tva.rs`, compté) ; à recontrôler à la branche de release par la consigne ci-dessus, et `Cargo.lock` se régénère après fusion.
- **113-4 (`zip`)** : `Cargo.toml` et `Cargo.lock` de `kesh-api` ; lignes distinctes.
- **`deny.toml`** : inchangé attendu (AC1) ; un avis neuf d'une crate ajoutée est le seul motif de le toucher.

## Notes de version

*(À publier après la mise à jour du NAS.)* Sécurité : la bibliothèque qui signe et vérifie les jetons de session passe de la version 9 à la version 12. Sans effet visible : les sessions ouvertes avant la mise à jour restent valables (à confirmer par le contrôle manuel de T5 ; sinon : reconnexion nécessaire une fois).

## Dev Notes

- **Le secret reste ≥ 32 octets** (`config.rs:733`) : la 12 rejette un secret vide ; Kesh le refusait déjà au démarrage. Le traitement de l'erreur dans `jwt.rs` (§ *Production*) ne sert qu'à ne jamais paniquer.
- **`.expect("secret de test")` est réservé aux tests** : aucun `expect` ni `unwrap` sur `from_secret` dans le code de production (`git grep -n 'from_secret' -- crates/kesh-api/src | grep -E 'expect|unwrap'` ne doit nommer que les deux sites du module `tests` de `jwt.rs`, `:373` à la révision et celui du test HS384).
- **Ne pas élargir `Validation`** : HS256 seul, `required_spec_claims` identiques, `leeway` 60 s (sur `exp` seulement ; `idle_exp` est contrôlée par l'appelant).
- **Le jeton littéral d'AC3 ne contient aucun secret réel** : `TEST_SECRET` des tests, jamais `KESH_JWT_SECRET` d'une installation.
- Aucun test d'intégration neuf attendu.

### References

- [Source: crates/kesh-api/Cargo.toml#47 ; deny.toml#2-3, #19-26]
- [Source: crates/kesh-api/src/auth/jwt.rs#11, #17-30, #88-111, #144-151, #161-169, #183-384 ; src/config.rs#86-91, #482, #733-734 ; src/middleware/auth.rs#154 ; src/routes/auth.rs#351, #617, #865, #1031 ; src/routes/setup.rs#291 ; src/errors.rs#4269, #10943]
- [Source: crates/kesh-api/tests/common/mcp.rs#701 ; common/tva.rs#218]
- [Source: jsonwebtoken-12.0.0 (registre cargo local) : Cargo.toml#13-14, `[features]` ; src/encoding.rs#34-38 ; src/decoding.rs#95-104 ; src/crypto/mod.rs#108, #226, #230]
- [Source: _bmad-output/planning-artifacts/epic-113-securite.md]

## Dev Agent Record

### Agent Model Used

Opus 5.5 (développement, 2026-12-22).

### Debug Log References

- **T0 (2026-12-22), source lue** : `~/.cargo/registry/src/*/jsonwebtoken-12.0.0/`, téléchargée par un projet jetable hors dépôt (`jsonwebtoken = { version = "12", features = ["rust_crypto"] }`). Constat : `EncodingKey::from_secret` et `DecodingKey::from_secret` rendent `Result<Self>` (`encoding.rs:34`, `decoding.rs:95` ; `Self` en 9.3.1), erreur `InvalidKeyFormat` pour un secret vide seulement ; `encode`, `decode`, `Validation::new`, `leeway`, `required_spec_claims`, `Header::new` inchangés ; fournisseur choisi à la compilation avec `rust_crypto` seul, panique sans moteur (`crypto/mod.rs:159`, `:232` [lignes fausses à la date de T0, recalées le 2026-12-22 : panique `:226`, message `:230`]), `CryptoProvider::try_get_default()` (`:108`) ; édition 2024, `rust-version` 1.88 ; `rust_crypto` tire `rsa` 0.10.0, `hmac` 0.13.0, `sha2` 0.11.3, `ed25519-dalek` 3.0.0, `p256`/`p384` 0.14.0, `base64` 0.23.1 ; `default = ["use_pem"]`, `default-features = false` possible. **Condition d'arrêt atteinte** (signature employée changée, 82 sites) : développement arrêté sans modifier le dépôt, compte rendu à l'orchestrateur ; D2 (Guy, 2026-12-22).

- **Étape 0** : `origin/epic/113-securite` (`35c886383`) déjà fusionnée (`git merge-base --is-ancestor` vrai). Lignes citées relues dans `jwt.rs` : `:108`, `:148`, `:166`, `:373`, module `tests` `:183-384`, inchangées. `Cargo.toml:47` = `jsonwebtoken = "9"`, inchangé.
- **T1 (`718323317`)** : littéraux d'AC3 produits sous la 9.3.1 par un test jetable non commité (`encode_session_claims` sur des `SessionClaims` à `iat` 1766400000, `exp` 4102444800 ; trois variantes : sans `idle_exp`, avec `idle_exp` 4102444000, avec `remember`), collés dans `decode_session_lit_un_jeton_emis_par_la_9_3_1`. Sous la 9.3.1, `cargo test -p kesh-api --lib auth::jwt` : 13 verts, **2 rouges** attendus (`encode_session_claims_refuse_un_secret_vide`, `decode_session_refuse_un_secret_vide`).
- **T2 (`4f1c9ed76`)** : `jsonwebtoken = { version = "12", default-features = false, features = ["rust_crypto"] }` (compile sans `use_pem`) ; `cargo update -p jsonwebtoken` : 9.3.1 → **12.0.0**, `grep -c '^name = "jsonwebtoken"' Cargo.lock` = 1. Diff du verrou : **38 paquets neufs** (base16ct, block-buffer 0.12.3, cmov, const-oid 0.10.3, cpubits, crypto-bigint 0.7.12, crypto-common 0.2.2, crypto-primes, ctutils, curve25519-dalek 5.1.0 et -derive, der 0.8.3, digest 0.11.3, ecdsa 0.17.1, ed25519 3.0.0, ed25519-dalek 3.0.0, elliptic-curve 0.14.3, ff, fiat-crypto, group, hmac 0.13.0, hybrid-array, p256 0.14.0, p384 0.14.0, pem-rfc7468 1.0.0, pkcs1 0.8.0, pkcs8 0.11.0, primefield, primeorder, rfc6979, rsa 0.10.0, rustc_version, sec1, serdect, sha2 0.11.3, signature 3.0.0, spki 0.8.1, wnaf), **2 retirés** (`pem` 3.0.6, `simple_asn1` 0.6.4). `jwt.rs` : deux assistants privés `cle_hmac_encodage` / `cle_hmac_decodage` (permis par § *Production*, DRY), `map_err` en `AppError::Internal("jwt key: …")`, signatures et appelants inchangés ; les trois sites de production passent par eux (deux appels `from_secret` au lieu de trois). Sous la 12 : **15 verts**, AC3 compris (aucune reconnexion).
- **AC1, `cargo tree -d -e normal,build`** (noms dédoublonnés) : 45 lignes avant, 76 après. **Doublons neufs, tous tirés par `rust_crypto`** (génération RustCrypto suivante face à celle de `sqlx-mysql`/`reqwest`) : block-buffer 0.10.4/0.12.3, const-oid 0.9.6/0.10.3, cpufeatures 0.2.17/0.3.1, crypto-common 0.1.7/0.2.2, der 0.7.10/0.8.3, digest 0.10.7/0.11.3, hmac 0.12.1/0.13.0, pem-rfc7468 0.7.0/1.0.0, pkcs1 0.7.5/0.8.0, pkcs8 0.10.2/0.11.0, rand_core 0.6.4/0.10.1, **rsa 0.9.10/0.10.0**, sha2 0.10.9/0.11.3, signature 2.2.0/3.0.0, spki 0.7.3/0.8.1 (et `subtle` 2.6.1, même version, listée deux fois par jeu de fonctionnalités). Aucun ne se retire sans changer de moteur. `cargo tree -i rsa@0.10.0` : `jsonwebtoken v12.0.0` ← `kesh-api` seul ; `cargo tree -i rsa@0.9.10` : `sqlx-mysql` (inchangé). **`cargo deny check advisories` : `advisories ok`** ; `deny.toml` inchangé.
- **Contrôles d'AC6, sortie réelle, avant T2 (arbre après T1)** :
  ```
  $ git grep -c 'expect("secret de test")' -- crates
  (sortie vide, code 1)
  $ git grep -o from_secret -- crates | wc -l
  83
  $ (b) git grep -lz 'from_secret(' -- crates | xargs -0 perl -0777 -ne '…' | wc -l
  83
  ```
- **T3 (`f074b796d`)** : script `perl -pi -e 's/from_secret\(((?:[^()]|\([^()]*\))*)\)/from_secret($1).expect("secret de test")/g'` sur les 73 fichiers de `git grep -l 'from_secret(' -- crates ':!crates/kesh-api/src/auth/jwt.rs'` (71 binaires, 2 `common`), puis `cargo fmt --all` (coupures : `common/mcp.rs`, `remember_device_e2e.rs`, `session_idle_e2e.rs`, comme annoncé). `git diff --stat` du commit : `73 files changed, 91 insertions(+), 82 deletions(-)`, tous sous `crates/kesh-api/tests/`. **Après T3** :
  ```
  $ git grep -o 'expect("secret de test")' -- crates | wc -l
  80
  $ git grep -o from_secret -- crates | wc -l
  82
  $ (b) … | wc -l
  0
  ```
  82 et non 83 : les assistants de T2 font un appel `from_secret` de production de moins (écart à la fiche, sans effet sur (a) ni (b)).
- **T4 (`e1dcf8c9e`)** : `grep -rnE "jsonwebtoken|\b9\.3\b" docs crates/*/README.md Dockerfile .github` : trois lignes de spécifications (`kesh-specifications.txt:804`, `:2363`, `kesh-prd-v0.2.md:167`) qui nomment la bibliothèque sans version, inchangées. `validation.rs:251-260` de la 12 relu : seuls `exp`, `sub`, `iss`, `aud`, `nbf` sont contrôlés, les autres noms ignorés (`continue`) ; doc-comment de `REQUIRED_SPEC_CLAIMS` corrigé. Manuel : `git grep -nE 'KESH\\?_JWT\\?_SECRET' -- docs/manual/fr` rend **19 lignes** (17 à la rédaction ; le manuel a grandi), aucune ne parle de la bibliothèque : aucune ligne de manuel. AC7 : `errors.rs:4269-4275`, `AppError::Internal` journalise le détail et sert « Erreur interne » : le préfixe `jwt key:` ne sort pas.
- **Compilation** : `cargo build -p kesh-api --all-targets` (mem-guard) vert, 7 min 11 s ; `cargo clippy -p kesh-api --all-targets -- -D warnings` vert.
- **Mutations** (`kesh-gate-logs/s113-5/mutations.sh`, journal `mutations.log` ; copie, mutation, `cargo test -p kesh-api --lib auth::jwt`, restauration, `touch`) : **toutes rouges**. M1a (HS512) : 7 rouges dont AC3 ; M1b (HS256+HS384) : `decode_session_refuse_un_jeton_hs384` ; M2 (`validate_exp = false`) : `decode_fails_on_expired_token_beyond_leeway` ; M3 `leeway = 0` : `…within_leeway`, `leeway = 600` : `…beyond_leeway` ; M4 (en-tête HS512) : `encode_session_emet_un_en_tete_hs256` et deux aller-retour ; M6a (clé en `Unauthenticated`) : `decode_session_refuse_un_secret_vide` ; M6b (`.expect("clé")`) : `encode_session_claims_refuse_un_secret_vide` ; M5 (`features = []`, verrou sauvegardé et restauré) : 13 rouges (panique du fournisseur absent). Arbre propre après la série.
- **Gate ciblé** (base `kesh_113_5`) : `cargo fmt --all -- --check` vert ; clippy ci-dessus ; `cargo nextest run -p kesh-api -E 'binary(auth_e2e) | binary(mcp_transport_e2e) | binary(session_idle_e2e) | binary(remember_device_e2e) | (binary(kesh_api) & test(auth::jwt))'` : **145 tests, 145 verts** (auth_e2e 55, mcp_transport_e2e 37, remember_device_e2e 25, session_idle_e2e 13, `auth::jwt` 15). **Gate complet, E2E complet et contrôle manuel de continuité (T5) non lancés ici** : orchestrateur.
- **Recette visuelle** : aucun contrôle visible ne change ; pas de captures.

### Completion Notes List

- AC1 à AC7 tenus au gate ciblé ; AC3 vert sous la 12 : les sessions ouvertes avant la mise à jour restent valables (question restante 3 sans objet, à confirmer par le contrôle manuel de T5).
- Écart à la fiche : 82 occurrences de `from_secret` après T3 au lieu de 83 (assistants privés de § *Production*) ; manuel : 19 lignes `KESH_JWT_SECRET` au lieu de 17.
- Doublons neufs (15 paires RustCrypto, `rsa` compris) à dire à Guy ; `cargo deny check advisories` vert.

### File List

- `Cargo.lock`
- `crates/kesh-api/Cargo.toml`
- `crates/kesh-api/src/auth/jwt.rs`
- `crates/kesh-api/tests/common/mcp.rs`, `crates/kesh-api/tests/common/tva.rs`
- 71 binaires de `crates/kesh-api/tests/` (liste : inventaire clos de la fiche, binaires)
- `_bmad-output/implementation-artifacts/113-5-jsonwebtoken-version-12.md`, `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Clôture

- 2026-12-22 : story close. Gate complet sur 95aa2b122 (run 113-5, voie 1) : gate-ci 9579 passés, 0 échec ; frontend vert. Son E2E a subi la cascade « pool timed out » de #1666 (126 échecs, premier `paypal-import:190`), qui ne se juge pas : l'E2E entier a été rejoué sur e805a0909 (run 113-5-rejeu, veille du pool active) : 859 passés, 7 échecs, exactement les sept de la KF-029, 0 « pool timed out ». e805a0909 ne change qu'un doc-comment par rapport à 95aa2b122.
- Revue de code : P1 (Sonnet) 0/0/0/2, boucle close.

## Change Log

- 2026-12-22 — Fiche rédigée (Sonnet 5.5), statut `drafted` : la 12 n'est pas téléchargée (lue : 9.3.1, 10.3.0, journal amont jusqu'à la 12.0.0) ; sites recomptés (75 fichiers : 71 binaires, 2 modules communs, `jwt.rs`, `Cargo.toml`) ; aucune exception de `deny.toml` à retirer ; pas de découpage proposé (aucune ligne de test attendue), pilotes en tête de T1 ; cinq mutations ; quatre questions pour Guy (moteur, largeur, ordre, reconnexion). Validation à lancer.
- 2026-12-22 — Passe P2 (Sonnet) : 0/0/0/6 ; LOW corrigés en un lot : V2-113-5-1 ordre T0/T1 rendu exécutable (source de la 12 lue dans un projet jetable hors dépôt, `cargo fetch` y télécharge la 12 ; secours docs.rs ; T0, T1, T2 dans cet ordre) ; -2 grep de l'AC4 recadré (`HS384|HS512|alg.{0,4}none`, périmètre `src/auth` et cinq binaires), exécuté à la rédaction : deux lignes de commentaire seulement (`jwt.rs:82`, `:155`), sortie copiée dans l'AC4 ; -3 `:308` retiré des tests neufs (existe) ; -4 M4 vise `jwt.rs:146` (production), `:106` déclaré test ; -5 « test de fumée AC2 » = `encode_decode_round_trip` (`:189`) et pairs, sans test neuf ; -6 littéral d'AC3 produit par `encode_session_claims` avec `exp: 4102444800` fixé à la main (`encode_session` calcule `exp = now + lifetime`). Lignes relues : `jwt.rs:64`, `:106`, `:115-141`, `:144-146`, `:186-209`. Statut `drafted`.
- 2026-12-22 — Passe P1 (Opus) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW, remédiée (Sonnet 5.5), statut `drafted`. **Décision de Guy du 2026-12-22 reportée** : moteur `rust_crypto` (D1) ; l'ordre (113-2, 113-5, 113-3) reste une recommandation sans décision écrite ; la question laissée aux contributeurs est fermée (PR #2208 : aucun emploi de `jsonwebtoken`, `git diff` compté à 0). **Corrections** : (1) condition d'arrêt à T0, T1, AC5 et T3 (signature changée ou plus que les deux pilotes touchés : arrêt, compte rendu, splitting, aucun des 71 binaires modifié) ; (2) AC1 exige `cargo tree -i rsa` après la montée, T2 et Recoupements complètent la `reason` de `deny.toml:23` si un second chemin vers `rsa` apparaît, contrôlée par `cargo deny check advisories` ; versions de la 12 à relire (le constat sur `hmac`, `sha2`, `rsa` valait pour la 10.3.0) ; (3) mutations : M2 remplacée par `validate_exp = false` (la ligne `required_spec_claims` est équivalente, **prémisse du finding confirmée** : `validation.rs:35` et `:115` de la 9.3.1 lus, `Claims` à champs non facultatifs `jwt.rs:41-50` ; déclarée angle mort assumé), M1 scindée (M1a HS512, M1b plusieurs algorithmes, seule M1b fait rougir le test HS384), M4 vise l'aller-retour et un test neuf nommé (`encode_session_emet_un_en_tete_hs256`) ; doc-comment `jwt.rs:17-25` à corriger ; (4) cinq sites de décodage nommés ; (5) « AC3 en réel » : la recette de montée se reconnecte (`recette-montee.sh:934`, `:370-376`), geste manuel écrit (`accessToken` d'avant réemployé sur `GET /auth/me`, route lue `lib.rs:1698`). Prémisses relues au code, aucune fausse. Non lu : la source de la 12 (absente de la station).
- 2026-12-22 — Passe P3 ciblée (Haiku, commit d58b9eddd) : 0/0/0/2, LOW de référence corrigés au texte par l'orchestrateur, vérifiés par grep, sans passe de plus : `sub` émis en `jwt.rs:128` ; corps d'`encode_session` `:115-139`. **Boucle de validation terminée** : P1 0/0/3/3, P2 0/0/0/6, P3 0/0/0/2 (Opus, Sonnet, Haiku). Statut `ready-for-dev`.
- 2026-12-22 — **Arrêt sur la condition de T0 ; D2 dérogation (Guy) ; fiche révisée, boucle de validation neuve** (Opus 5.5). La source de la 12.0.0 (lue à T0, Dev Agent Record) fait rendre un `Result` à `EncodingKey::from_secret` et `DecodingKey::from_secret` : 82 sites (`git grep -n from_secret -- crates` à `50716bbbb`, inventaire clos copié : 3 production ou assimilés, 1 module `tests` de `jwt.rs`, 2 `common`, 76 dans 71 binaires). D2 (Guy, 2026-12-22) : une seule story par dérogation à la règle de splitting (fusion intermédiaire qui ne compilerait pas), section écrite. Réécrits : AC1 (versions de la 12, doublons `rsa` 0.9.10/0.10.0, `hmac`, `sha2`, `default-features = false`, `cargo deny`) ; AC5 neuf (propagation en `AppError::Internal`, deux tests nommés) ; AC6 (étape mécanique : 79 `.expect("secret de test")`, décompte 0 avant / 79 après, filtre du diff) ; AC7 (préfixe `jwt key:`) ; T1 (tests d'AC5 = test rouge), T2 (montée + trois sites de `jwt.rs`), T3 (script, commit séparé) ; recoupements (conflit sémantique des tests neufs d'autres stories, grep d'intégration). Phrases retirées : « aucune ligne de test à changer », condition d'arrêt, binaires pilotes, « sans qu'aucun des 71 binaires ne change ». Production : propagation, pas de second refus au démarrage (`config.rs:733-734` refuse déjà moins de 32 octets). Mutations : M1a-M5 inchangées et valables ; M6a, M6b neuves (huit lignes). Question restante 1 tranchée. Statut `ready-for-dev` → `drafted`.
- 2026-12-22 — Boucle 2, passe P1 (Sonnet) : 0/0/2/6, remédiée (Opus 5.5), statut `drafted`. **MEDIUM** : VB1-1 contrôle d'AC6 et T3 compatibles avec `cargo fmt` (décompte `-o` sur l'arbre après `cargo fmt`, filtre du diff avant `cargo fmt`, trois sites nommés ; longueurs rejouées : 101, 113, 113 colonnes) ; VB1-2 83e site de l'Epic 111 déclaré (`reconciliation_carte_credit_e2e.rs:128`), chiffres 82/79/71 ici et 83/80/72 à l'intégration, tâche d'intégration et consigne de la branche de release. **LOW en un lot** : RUSTSEC-2023-0071 tranché sur la base d'avis locale (`rsa` corrigée en >= 0.10.0, `deny.toml` inchangé attendu) ; liste des doublons remplacée par le contrôle `cargo tree -d` ; citations `crypto/mod.rs` recalées (panique `:226`, message `:230`, relues) ; trois tests d'AC4 sans mutation tuable retirés (angle mort assumé) ; T3 traite la ligne de `jwt.rs` par motif et numéro relu ; ligne 31 du fichier d'epic non modifiée. Prémisses relues au code, aucune fausse.
- 2026-12-22 — Boucle 2, passe P2 (Opus) : 0/0/2/3, remédiée ; D3 proposée (Guy, variante simple au premier recyclage : filtre du diff retiré d'AC6, contrôle par décompte, recherche et compilation). **MEDIUM** : VB2-1 site `from_secret` du test `decode_session_refuse_un_jeton_hs384` compté partout (83 sites, 80 à adapter, `-o` de la chaîne `expect` = 80 après T3 ; 84, 81 et 72 binaires à l'intégration ; deux lignes de `jwt.rs` à T3) ; VB2-2 filtre retiré, T2 puis T3 en deux commits, phrase sur rustfmt retirée. **LOW** : VB2-3 `cargo tree -d` à T2 ; VB2-4 grep du manuel à soulignés échappés (conclusion inchangée) ; VB2-5 recoupement 113-2 sur `remember_device_e2e.rs` et `session_idle_e2e.rs`, « 111-3 » corrigé en « 113-3 », module `tests` `:183-384`. Statut `drafted`.

- 2026-12-22 — Boucle 2, passe P3 ciblée (Haiku) : 0/0/4/1, remédiée. **MEDIUM** : VB3-1 recoupement 113-2 à quatre fichiers (`admin_full_import_e2e.rs` ajouté, « seulement » retiré) ; VB3-2 trois états des chiffres (aujourd'hui 82/79, après T1 83/80, à l'intégration 84/81 et 72 binaires), `-o` de `from_secret` = 82 aujourd'hui ; VB3-3 T2 adapte aussi les deux sites de test de `jwt.rs` (la bibliothèque et ses tests compilent à chaque commit, T3 = 78 sites) ; VB3-4 commande (b) remplacée par un contrôle multiligne (perl `-0777`) rejoué : 82 aujourd'hui, 0 attendu après T3. **LOW** : VB3-5 grep du manuel : 17 lignes, aucune à changer. Statut `drafted`.- 2026-12-22 — **Boucle 2, passe P4 (Sonnet) : 0/0/0/4 — boucle close sur une passe sans finding au-dessus de LOW.** LOW corrigés au texte par l'orchestrateur, vérifiés par grep, sans passe de plus : recoupement « 84 / 81 / 72 » ; `cargo test -p kesh-api --lib auth::jwt` ; régénération du verrou par `cargo update -p jsonwebtoken` (`base64` 0.23.1 déjà présent) ; AC7 admet la fiche et `sprint-status.yaml`. Tendance de la boucle 2 : P1 Sonnet 0/0/2/6, P2 Opus 0/0/2/3 (premier recyclage : D3 proposée à Guy, filtre du diff retiré), P3 Haiku ciblée 0/0/4/1, P4 Sonnet 0/0/0/4. Statut `ready-for-dev`.
- 2026-12-22 — **Développement (Opus 5.5)**, statut `review` : T1 (test rouge, littéraux de la 9.3.1), T2 (jsonwebtoken 12.0.0, `rust_crypto`, `jwt.rs`), T3 (étape mécanique, 78 sites, contrôles (a) 80 et (b) 0), T4 (doc-comment, aucune ligne de manuel) ; huit mutations rouges ; gate ciblé vert (145 tests) ; gate complet et E2E à l'orchestrateur.
- 2026-12-22 — **Revue de code P1 (Sonnet) : 0/0/0/2 — boucle close sur une passe sans finding au-dessus de LOW.** CR1-1 corrigé par l'orchestrateur : le doc-comment de `decode_session` nomme ses deux erreurs (commentaire seul, sans passe de plus). CR1-2 en angle mort assumé : un `leeway` porté de 60 à 90 s survivrait aux tests (jetons à -30 s et -120 s) ; défaut antérieur à la story, cas qui ne fausse ni les comptes ni les données.
