# Story 110-6-rapprochement-manuel-sans-description : une écriture manuelle sans description reçoit un libellé tiré de la transaction (#935), et le rapprochement construit son acteur une fois (#1142)

Status: drafted

*Fiche rédigée le 2026-12-19 (Opus 5.5, pour l'orchestrateur), workflow `bmad-create-story`, sans développement. Tête de l'Epic 110 : `b82b2b769` (contient l'Epic 108, dont la 108-1 a modifié `routes/reconciliation.rs`). Branche de développement prévue : `story/110-6-rapprochement-manuel-sans-description`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-110-corrections-0271.md`. Release visée : **v0.27.1**, **sans migration**. Issues : **#935** (P3, `bug`, v0.27.1) ; intégrée : **#1142** (P3, `bug`, v0.27.1, même fichier). Priorité à l'ordre de l'epic : après la 110-2 (voir § *Dépendances*).*

**Décision de Guy du 2026-12-19 (Q2 de l'epic)** : pour #935, **un libellé par défaut** tiré de la transaction bancaire (sa description, à défaut « Rapprochement manuel »), plutôt qu'un refus. Le contrat documenté est honoré (le champ reste facultatif) : ni ⚠️ ni `b`.

## Story

En tant que comptable qui passe une écriture manuelle depuis la réconciliation bancaire sans rien taper dans le champ « Description » (facultatif à l'écran et dans l'API), je veux que Kesh écrive l'écriture avec le texte de la transaction du relevé comme libellé, au lieu de répondre 400 `CHECK_CONSTRAINT_VIOLATION`, afin que le geste le plus court marche ; et, en tant que développeur, que les routes de rapprochement construisent l'acteur de l'audit une seule fois.

## Ce qui se lit au code (`b82b2b769`)

1. **Le défaut (#935).** `ManualMatchBody.description: Option<String>` (`crates/kesh-api/src/routes/reconciliation.rs:5816-5826`) ; le plafond de 200 caractères (`MAX_MANUAL_DESCRIPTION_LEN`, `:5812`) se contrôle à `:5892-5898` **sur le seul `Some`** ; `post_manual_once` écrit `let description = body.description.clone().unwrap_or_default();` (`:6063`) puis passe la chaîne à `build_journal_entry_for_counterparty` (`:6138-6145`) → `journal_entries::create_in_tx`. Une description absente donne `""` ; la base la refuse (`chk_journal_entries_description_nonempty`, `crates/kesh-db/migrations/20260412000001_journal_entries.sql:31`, `CHAR_LENGTH(TRIM(description)) > 0`), et le client reçoit `400 CHECK_CONSTRAINT_VIOLATION` (mappage à `crates/kesh-api/src/errors.rs:7756`). Le validateur du cœur rejette aussi une description vide (`crates/kesh-core/src/accounting/balance.rs:189`) : **T1 relève par laquelle des deux le refus arrive**.
2. **La même défaillance existe pour une description faite de blancs** (`Some("   ")`) : la base la refuse de la même manière (`TRIM`). La fiche la traite avec l'absence (D2).
3. **L'écran** envoie `description || undefined` (`frontend/src/lib/features/reconciliation/ManualMatchModal.svelte:144`) : **le geste ordinaire (champ laissé vide) tombe donc dans le défaut**, pas seulement l'API directe. Le champ s'appelle « Description » (`reconciliation-manual-description-label`, `crates/kesh-i18n/locales/fr-CH/messages.ftl:1973`), avec un exemple en placeholder (`:1980`) ; le manuel le dit facultatif (`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:145`, « Compléter au besoin la description (200 caractères au plus) »).
4. **Une seule route est concernée** : l'issue citait deux sites (`:4722`, `:4958` à l'époque) ; au code actuel, `grep -n "unwrap_or_default" routes/reconciliation.rs` ne rend que `:6063` (qui nous concerne) et `:3615` (nom du client d'un libellé d'encaissement : sans rapport). L'éclatement (`post_split`, `accept_one_split`) porte `description: String` obligatoire par ligne (`:4385`, `:6358`) : pas de défaut à poser. `accept_one_rule` écrit son propre libellé « Règle '…' — … » (`:4963`).
5. **La transaction bancaire** n'a pas de colonne « description » : le texte libre est `details: String` (« toujours présent même vide », `crates/kesh-db/src/entities/bank_transaction.rs:93`), à côté de `counterparty_name`, `reference` (`:92`, `:98`). **La transaction est relue sous le verrou du compte** à l'étape 5 de `post_manual_once` (`tx`, `:6103-6117` : `find_strictly_pending_by_id_for_account`), après le calcul de `description` : **le défaut se calcule donc dans la tentative, sur `tx` relue**, pas avant.
6. **#1142.** Huit littéraux `Acteur { user_id, api_key_id: actor_api_key_id }` dans `routes/reconciliation.rs` : `:2799`, `:2822`, `:2850` (lots de règlements groupés), `:3632` (`accept_one_invoice`), `:4664` (`accept_one_split`), `:5288` (`accept_one_rule`), `:6167` (`post_manual_once`), `:6666` (`post_split_once`) ; un neuvième dans `reconciliation_group.rs:1082`. Chaque fonction reçoit `user_id` et `actor_api_key_id` séparément. `impl From<&CurrentUser> for Acteur` existe (`crates/kesh-api/src/audit.rs:38`) et `Acteur` est `Copy` (`crates/kesh-db/src/entities/audit_log.rs:173`). L'issue dit « cinq littéraux » : **huit au code**, dont trois dans le dispatch de lots.

## Décisions

**Décidée par Guy** : D1 (2026-12-19, Q2) : libellé par défaut tiré de la transaction, à défaut « Rapprochement manuel ».

**Prises par l'orchestrateur à la rédaction (Guy les défait s'il le veut)**
- **D2 — Ce qui compte comme « absent ».** `description` absente, `null`, vide ou faite de blancs (après `trim`) : le libellé par défaut s'applique. Une description non vide est écrite **telle qu'envoyée** (aucune réécriture de ce que l'utilisateur a saisi, blancs de tête et de fin compris : le comportement actuel ne change pas pour elle).
- **D3 — Le libellé par défaut** : le `details` de la transaction, **après `trim` et espaces internes réduits à un seul** (le texte d'un relevé porte souvent des retours à la ligne et des espaces multiples), **coupé à 200 caractères** (`MAX_MANUAL_DESCRIPTION_LEN`, comptés en caractères, non en octets) ; à défaut (vide), « Rapprochement manuel ». Le texte constant « Rapprochement manuel » vient d'une constante nommée (`DEFAULT_MANUAL_DESCRIPTION`), **non traduite** : le libellé d'une écriture est une donnée de la société, comme « Règle '…' » et « Encaissement facture … » (`:3617-3620`, `:4963`).
- **D4 — Le défaut vaut pour `POST /reconciliation/manual` seulement.** L'éclatement garde sa description obligatoire par ligne ; aucune autre route n'est changée.
- **D5 — #1142 passe par `CurrentUser::acteur()`** (méthode que pose la 110-2, `crates/kesh-api/src/audit.rs`, engagement pris envers l'agent de Beat) : les fonctions `accept_one_*`, `post_manual_once`, `post_split_once` et le dispatch reçoivent **un `Acteur`** au lieu de la paire `user_id` / `actor_api_key_id`. **Ordre** : cette partie de la story se fait **après la 110-2** (voir § *Dépendances*). Si la 110-2 a déjà converti ces sites, #1142 se ferme avec la preuve (`grep -n "Acteur {" routes/reconciliation*.rs` vide) et la story ne garde que #935.

## Critères d'acceptation

1. **Le défaut, rouge sur `main`** : `POST /reconciliation/manual` **sans** `description` (champ omis) sur une transaction dont `details = "Frais de tenue de compte"` : `201`, écriture créée, **libellé « Frais de tenue de compte »**, la transaction est rapprochée (aujourd'hui : 400 `CHECK_CONSTRAINT_VIOLATION`, rien n'est écrit).
2. **`description: null`, `""` et `"   "`** : même résultat que l'omission.
3. **Transaction sans texte** (`details` vide ou fait de blancs) : libellé « Rapprochement manuel ».
4. **Texte long ou multiligne** : un `details` de 600 caractères donne un libellé de 200 caractères ; un `details` à retours à la ligne et espaces multiples donne un libellé sur une ligne, espaces réduits ; un texte à caractères multi-octets (accents) n'est pas coupé au milieu d'un caractère.
5. **Description saisie** (non vide) : écrite telle quelle, comme avant ; au-delà de 200 caractères : refus `400 VALIDATION_ERROR` inchangé (`:5892`).
6. **L'écran** : champ vide, clic sur *Passer l'écriture* : l'écriture est passée, sans erreur (e2e Playwright, `data-testid`, jamais un libellé traduit).
7. **L'audit** (`journal_entry.created`, `reconciliation.manual…`) porte le même acteur qu'avant, **clé d'API comprise** : un appel par clé écrit toujours `actor_type = 'api_key'` (tests M10a à M13' de la 35-8a2 inchangés et verts).
8. **#1142** (si la 110-2 ne l'a pas fait) : plus aucun littéral `Acteur {` dans `routes/reconciliation.rs` ; les fonctions reçoivent un `Acteur` ; `audit_acteur_garde.rs` à jour (110-2) ; **mutation** : un `Acteur::utilisateur(user_id)` posé à un des huit sites (clé perdue) rougit un test de comportement (M10a à M13' ou leur équivalent à ce site).
9. **Mutations nommées** : le défaut remis à `unwrap_or_default()` rougit AC 1 ; le `trim` retiré rougit AC 2 (`"   "`) ; la coupe retirée rougit AC 4 ; la coupe en octets (`[..200]`) rougit le test accentué ; le calcul du défaut déplacé **avant** la relecture sous verrou (sur une copie périmée de la transaction) : couvert par un test de relecture si le dépôt en a un patron (`reconciliation_manual_e2e.rs`), sinon écrit en angle mort.
10. **Manuel** : § T4. **Contrat de l'API** : § T3. **Recette visuelle** : § T5. **Notes de version** : ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges.*

- **T0 (étape 0).** Reprendre l'Epic 110 ; relire chaque ligne citée contre l'arbre fusionné **et la 110-2 si elle est entrée** (les numéros de ligne de `reconciliation.rs` bougent) ; consigner au Dev Agent Record.
- **T1. Tests rouges.** Dans `crates/kesh-api/tests/reconciliation_manual_e2e.rs` (patron : `:473`, `:1571` et son commentaire sur la description non vide, à retirer) : AC 1 à 5, 7 ; test unitaire de la fonction pure `libelle_par_defaut(details: &str) -> String` (AC 3, 4 ; fonction **pure**, dans `reconciliation.rs` ou son module de tests) ; Vitest/Playwright AC 6 (patron `frontend/tests/e2e/reconciliation-manual-entry.spec.ts`) ; AC 9 par mutations nommées.
- **T2. Code #935.** La fonction `libelle_par_defaut`, la constante, le calcul dans la tentative (`post_manual_once`) après la relecture de `tx` ; la description reçue est lue **normalisée** (`trim` ⇒ vide ⇒ absente) avant le contrôle de longueur ; **aucun** changement de `ManualMatchBody`, de la route ni de l'écran (le champ reste facultatif, `description || undefined` reste juste). Gardes à relancer : `binary(services_motif)`, `binary(services_rollout)` si la route change de forme.
- **T2b. Code #1142** (D5, après la 110-2) : les huit sites (et `reconciliation_group.rs:1082` si la 110-2 ne l'a pas fait), un `Acteur` construit une fois à l'entrée de chaque route (`Acteur::from(&current_user)` ou `current_user.acteur()`), passé aux fonctions ; la garde `audit_acteur_garde.rs` n'est modifiée que si la 110-2 ne l'a pas fait.
- **T3. Contrat de l'API** : `docs/api-external.md` (route `POST /reconciliation/manual`, section de la réconciliation autour de `:1167-1190`) : **une phrase** : « `description` est facultatif ; absent, vide ou fait de blancs, Kesh écrit le texte de la transaction du relevé (200 caractères au plus, espaces réduits), à défaut « Rapprochement manuel » ». Aucun code d'erreur neuf, **aucun changement de contrat visible hors cette précision** : `c`, sans ⚠️.
- **T4. Manuel** (tâche « manuel » : **chaque règle visible**, une seule fois) : `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:145`, à l'étape « Compléter au besoin la description » : (1) la description est **facultative** ; (2) **laissée vide ou faite de blancs, Kesh reprend le texte de la transaction du relevé** (réduit à une ligne, 200 caractères au plus), à défaut « Rapprochement manuel » ; (3) une description saisie est écrite telle quelle ; (4) le libellé reste **modifiable après coup** comme celui de toute écriture, tant que l'exercice n'est pas clos (à vérifier au code : `PATCH` du libellé, `docs/api-external.md:584`) ; (5) **ce que la règle ne couvre pas** : l'éclatement exige toujours une description par ligne. Greper `description` dans le chapitre et dans `faq-et-depannage-utilisateur.tex` (promesse du type « le champ est obligatoire » ou refus décrit) ; **PDF aplati avant de greper**.
- **T5. Recette visuelle** (le dialogue *Écriture manuelle*, comportement visible) : captures dans `kesh-gate-logs/e110/s110-6/` (`avant-apres.html`), thème clair, base de démonstration : champ vide, après le clic (l'écriture passée, son libellé visible dans le journal) ; champ rempli ; transaction sans texte.
- **T6. Notes de version** (ci-dessous). **T7. Gates** : ciblé entre deux passes (`cargo nextest run -E 'binary(reconciliation_manual_e2e)'`, `binary(audit_acteur_garde)` si #1142, Vitest ciblé) ; gate complet au push ; E2E complet au dernier commit de code. **T8. Validation** (*Review Iteration Rule*, prompts qui nomment le manuel, PDF compris) et revue de code.

## Notes de version (pour le CHANGELOG, v0.27.1)

> **Réconciliation : une écriture manuelle sans description reçoit un libellé** ([#935](https://github.com/guycorbaz/kesh/issues/935)). Laisser le champ « Description » vide dans *Écriture manuelle* (ou omettre `description` dans `POST /api/v1/reconciliation/manual`) donnait une erreur ; Kesh reprend désormais le texte de la transaction du relevé comme libellé (« Rapprochement manuel » si elle n'en porte pas).

*Aucune migration, aucun code d'erreur neuf, contrat de l'API précisé sans rupture : `c`, sans ⚠️. #1142 est interne (non à écrire au CHANGELOG).*

## Angles morts assumés (cas rares écrits, non codés)

- Le libellé par défaut reprend le texte du relevé **tel que la banque l'écrit** (IBAN, références) : c'est un libellé de travail, que l'utilisateur corrige s'il le veut.
- Deux transactions de même texte donnent deux écritures de même libellé : l'écriture a son numéro, le libellé n'est pas unique.
- Le texte « Rapprochement manuel » n'est pas traduit (donnée de la société, comme les libellés de règles et d'encaissements).

## Fichiers touchés (prévus)

Production : `crates/kesh-api/src/routes/reconciliation.rs` (`post_manual_once`, la fonction pure, les huit littéraux), `reconciliation_group.rs:1082` (si besoin) ; tests `crates/kesh-api/tests/reconciliation_manual_e2e.rs`, `audit_acteur_garde.rs` (si #1142 n'est pas déjà fait) ; `frontend/tests/e2e/reconciliation-manual-entry.spec.ts` ; `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`. **Aucun** fichier i18n, aucun fichier frontend de production. **Modules de production : un** (`kesh-api`). Aucune migration.

## Dépendances

- **110-2 (#431, acteur au journal, large)** : même fichier, mêmes variables `user_id` / `actor_api_key_id` ; elle pose `CurrentUser::acteur()` et convertit les dépôts. **La 110-6 passe après la 110-2** (ordre de l'epic) ; **#935 ne dépend pas d'elle** et peut se faire avant, #1142 attend.
- **Epic 108** (dans la branche) : la 108-1 a changé `routes/reconciliation.rs` ; les numéros de ligne ci-dessus en viennent. **Epics 85 à 87 de Beat** (pas encore dans `main`) : `routes/reconciliation.rs` ; le second arrivé résout. **110-4** : `provider_accept.rs`, `stripe.rs`, `wise.rs` : aucun fichier commun.

## Questions au Project Lead

Aucune : la décision de Guy (Q2) tranche #935 ; D2 à D5 sont à confirmer à la validation.

## Change Log

- 2026-12-19 — Fiche rédigée (Opus 5.5). Prémisses lues au code : **un seul site** pour #935 (l'issue en citait deux, l'éclatement a une description obligatoire) ; **le geste ordinaire de l'écran tombe dans le défaut** (`description || undefined`) ; une description faite de blancs échoue pareil ; la transaction n'a pas de colonne « description » (c'est `details`) et se relit sous verrou, d'où le calcul dans la tentative ; #1142 compte **huit** littéraux (l'issue : cinq) et dépend de la 110-2. **Boucle de validation neuve** : aucune passe n'a tourné. Statut `drafted`.

## Dev Agent Record

### Agent Model Used

*(à remplir)*

### Debug Log References

*(à remplir : journaux dans `kesh-gate-logs/e110/s110-6/`)*

### Completion Notes List

*(à remplir)*

### File List

*(à remplir)*
