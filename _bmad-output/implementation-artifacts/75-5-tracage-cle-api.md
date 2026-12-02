# Story 75-5-tracage-cle-api : une action faite par une clé d'API est journalisée à la clé, partout où une clé peut agir (#431)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5), worktree kesh-75-5, base `36ecc85b5`. Validation non lancée. Prompts des passes : `75-5-tracage-cle-api-validation-prompt-pN.md`, à côté de la fiche. -->

## Story

En tant que **titulaire dont un agent ou un script écrit dans Kesh par une clé d'API REST** (`read-write`),
je veux que **chaque geste de cette clé soit journalisé à la clé** (`actor_type = 'api_key'`, numéro de la clé, créateur en `user_id`),
afin que **le réviseur qui filtre la piste de contrôle sur les intégrations les voie tous, et que le journal ne dise plus « une personne » quand une machine a agi** (CO art. 957-964, OLICo art. 9).

- Issue : [#431](https://github.com/guycorbaz/kesh/issues/431) (`bug`, P2), ouverte le 2026-09-10 ; ce que la story ferme est dit en *Décisions* (D6).
- **Epic 75**, release du **vendredi 2026-12-04**. **Coupure : jeudi 2026-12-03 au soir.** Voir D7 : cette story ne se livre pas par morceaux.
- **Aucune migration, aucun changement de contrat de l'API** (réponses et routes inchangées ; seul le contenu de `audit_log.actor_type` / `actor_api_key_id` change, pour les clés). **Rien d'écrit en base** : pas de réécriture des entrées passées (D5).
- Ressources de la story : API de dev **port 3755**, bases **`kesh_755`** (dev et gates) et **`kesh_e2e_755`** (E2E), pas de redémarrage du conteneur MariaDB (`docs/agents-orchestration.md`).

## Vérification préalable : l'issue est-elle déjà corrigée ? — non, mais aux deux tiers

Relu sur `36ecc85b5` (`main` après la v0.22.0, plus l'ouverture de l'epic). L'issue est **ancienne** (2026-09-10, onze commentaires) et **a beaucoup avancé** ; ce qui suit est l'état réel, non celui du texte de l'issue.

**Déjà fait (à ne pas refaire) :**

1. **Le mécanisme** (Story 35-8a1) : `Acteur { user_id, api_key_id }` (`crates/kesh-db/src/entities/audit_log.rs:173`), `NewAuditLogEntry::par(acteur, …)` (`:263`), `impl From<&CurrentUser> for Acteur` (`crates/kesh-api/src/audit.rs:38`), et `from_current_user` qui n'est plus qu'un appel de `par` (`audit.rs:76-87`).
2. **La garde** `crates/kesh-api/tests/audit_acteur_garde.rs` : table close `SITES` (fichier, fonction englobante, motif → nombre, raison), liste close `REFERENCES`. Recomptée à ce jour : **89 entrées, 96 sites**, dont **50 sites de raison `AConvertir`** dans **14 repositories** (`audit_acteur_garde.rs:197-385`), 31 `AdminSansCle`, 4 `PreAuth`, 3 `Systeme`, 3 `Definition`, 2 `Restauration`, 2 `Mcp`, 1 `Fixture`.
3. **Les écritures du journal** (35-8a2) : création, modification, suppression, contre-passation, rapprochements ; **la dévalidation d'une facture fournisseur** ; **l'annulation d'un règlement** (36-4, #1131) ; **les lettrages** ; **les rapports** (les huit fonctions d'audit de `services/rapports.rs:1139-1482` portent `for_actor` avec `auteur.cle_api()` : la limite « L2 » citée par le commentaire du 2026-10-24 n'existe plus) ; **le modèle d'e-mail** (`email_templates.rs`) ; `invoice.emailed` et les deux autres sites `for_actor` d'`invoices.rs` (`:2870`, `:2962`, `:3032`).

**Toujours présent (confirmé au code, à la ligne) :**

4. **Le cas cité par l'issue** : `routes/companies.rs:706-712` passe `current_user.user_id` brut à `companies::lock_books`, qui écrit `books.locked` par `NewAuditLogEntry::user` (`repositories/companies.rs:1241`, fonction `lock_books`). La route `books-lock` est dans `comptable_routes` : une clé `read-write` y accède. **Le journal dit qu'une personne a verrouillé les livres.**
5. **Les 50 sites `AConvertir`** par famille (recompté depuis la table de la garde) : `supplier_invoices.rs` 10, `invoices.rs` 7, `invoice_settlements_write.rs` 6, `accounts.rs` 4, `credit_notes.rs` 4, `bank_profiles.rs` 3, `contacts.rs` 3, `payment_batches.rs` 3, `products.rs` 3, `reconciliation_rules.rs` 3, `companies.rs` 1 (`lock_books`), `fiscal_years.rs` 1 (`build_audit_entry`, partagé par la création, la mise à jour, la clôture et la réouverture), `journal_entries.rs` 1 (`create_opening_entry`, bilan d'ouverture), `opening_complement.rs` 1 (solde d'ouverture). Parmi eux, **quatorze sites `Acteur::utilisateur` / `api_key_id: None`** qui ne sont pas des traces mais des **écritures comptables** passées sans la clé (`validate_invoice`, `unvalidate`, `settle_invoice`, `write_off_invoice`, `create_credit_note`, `cancel_in_tx`, `validate_in_tx`, `pay_in_tx`, ouvertures).
6. **L'incohérence du commentaire du 2026-09-12** : `DELETE /reconciliation/rules/{id}` écrit `reconciliation_rule.deleted` en `'user'` quand la règle était active (`repositories/reconciliation_rules.rs:482`, dans `if transitioned`) et en `'api_key'` quand elle était déjà inactive (`routes/reconciliation_rules.rs:605-607`, `from_current_user`). Toujours vraie.
7. **Les manuels le disent encore** : `docs/manual/fr/admin-manual.tex:3010` et `:3675` (« L'attribution n'est pas encore complète… »), `docs/manual/fr/user-manual.tex:5511-5530` (« pour une partie des opérations seulement… (\#431) »). Le CHANGELOG porte trois entrées partielles (`CHANGELOG.md:230`, `:259`, `:260`).
8. **Les commentaires de l'issue qui sont obsolètes** : « sept audits des rapports » (fait, point 3) ; « les stories 48-6 à 48-9 » (clés `backlog` de `sprint-status.yaml`, jamais écrites : **cette story les remplace**, voir D6).

**Conclusion** : l'issue est ouverte à bon droit pour **50 sites / 14 repositories**. Aucune partie de ce qui reste n'est couverte par un commit ou une PR fusionnés.

## Ce qui se lit au code

1. **Le défaut est dans le chemin, non dans la route.** Un repository qui reçoit `user_id: i64` ne peut pas savoir qu'une clé agit. La remédiation est celle de la 35-8a : le repository prend `acteur: Acteur`, la route passe `Acteur::from(&current_user)`, la trace s'écrit par `NewAuditLogEntry::par(acteur, …)`. Les écritures passées dans le même geste (`Acteur::utilisateur(user_id)`) reçoivent l'acteur entier. **Le critère d'une conversion n'est pas le rôle mais « une clé peut-elle atteindre ce chemin »** : `require_not_pat` n'est posé qu'une fois, sur `admin_routes` (`crates/kesh-api/src/lib.rs:615` aujourd'hui ; la ligne a dérivé de `:319` dans l'issue à `:330`, puis à `:615`).
2. **Les appelants autres que les routes** (grep des 50 fonctions hors `routes/` et `repositories/`, recompté) : `kesh-seed/src/pieges.rs` (fixture `pieges`, `Fixture` à la garde : `accounts::create`, `contacts::create`, `invoices::create`, `validate_invoice`, `set_dunning_pause`, `supplier_invoices::create_validated`…), `kesh-seed/src/lib.rs:245` (`companies::update`, hors liste), `kesh-db/src/backup.rs` (`#[cfg(test)]`, `:2497`, `:2528`), `kesh-db/src/retry.rs:148` (doc-test). **Les appelants de test sont nombreux** : ils passent `user_id` à des fonctions qui prendront un `Acteur`. Ordre de grandeur de la 35-8b (« ≈ 140 fichiers, ≈ 1000 appels », fiche écrite le 2026-11-12, **avant** les conversions de la 35-8a2 et de la 36-4) : à recompter à l'étape 0, par `cargo check --workspace --all-targets`, qui les trouve tous.
3. **`services/` (MCP)** : aucune des 50 fonctions d'écriture n'est appelée depuis `services/` ni `mcp/` (grep fait à la rédaction ; seul `settlement_cancel_blocker`, une lecture, y apparaît, `services/factures.rs:589`) ; à reprendre à l'étape 0. Le serveur MCP reste sa raison `Mcp` (#1057, D4).
4. **Les tests existants à imiter** : `crates/kesh-api/tests/common/audit_traces.rs` (lecture `(action, actor_type, actor_api_key_id, user_id)` `:20-36`, assertions d'attribution `:78` et `:101`, `create_key_via_http` `:139`) ; `invoice_unvalidate_e2e.rs`, `supplier_settlement_cancel_e2e.rs`, `reconciliation_e2e.rs` (clé et session côte à côte).
5. **Les routes sans test d'attribution** : à l'étape 0, pour chaque famille de l'AC1, vérifier qu'un test d'API existe ; **on n'ajoute pas une trace à du code que rien n'exerce** (leçon de la 25-1b : trois routes `contact_persons` sans aucun test). Les `contacts`, `products`, `bank_profiles`, `payment_batches` et `fiscal_years` sont à vérifier en premier.

## Décisions

- **D1 — Le motif est celui de la 35-8a, sans rien d'autre** : `acteur: Acteur` en paramètre du repository, `NewAuditLogEntry::par` à la trace, `Acteur::from(&current_user)` à la route. Pas de nouveau type, pas de nouveau constructeur, pas de `user_id` + `Option<i64>` séparés (c'est la forme qui permet de jeter la clé). `user_id` écrit reste **le créateur de la clé** (imputabilité, Story 17-2a).
- **D2 — Périmètre : les 50 sites `AConvertir`, et eux seuls.** Une raison finale reste finale (D4). Un site partagé entre une route comptable et une route admin (`fiscal_years::build_audit_entry`, réouverture admin comprise) est converti en entier : on ne scinde pas une fonction pour qu'une moitié reste muette.
- **D3 — La suppression d'une règle de rapprochement porte le même acteur dans ses deux cas** (règle active : `reconciliation_rules.rs:482` ; règle déjà inactive : `routes/reconciliation_rules.rs:605`). Le `from_current_user` de la route est conservé, **le dépôt cesse de contredire la route**. *Motif : un filtre sur `actor_type = 'api_key'` ne doit pas dépendre de l'effet de l'opération.*
- **D4 — Restent hors de #431, par raison finale de la garde, et c'est écrit au manuel** : `Mcp` (le serveur MCP : une clé MCP n'est pas une clé REST, suivi à **#1057**) ; `AdminSansCle` (31 sites derrière `require_not_pat` ou `ensure_not_pat` : une clé ne peut pas y agir, la garde le prouve par `REFERENCES`) ; `PreAuth`, `Systeme`, `Restauration`, `Definition`, `Fixture`. **Décision de périmètre prise ici, à confirmer par le Project Lead** : la 35-8b (D1) voulait convertir aussi l'admin pour que la défense ne repose plus sur la place de `require_not_pat` ; cela doublerait la story pour un gain nul tant que la garde tient (31 entrées ajoutées aux 50). Si le Project Lead la veut, elle se fait en story à part, après la release.
- **D5 — Aucune réécriture du passé.** Les entrées écrites avant la release gardent `'user'` : une piste d'audit qui se corrige elle-même n'est plus une piste (le manuel le dit déjà pour la 0.17.7 et la 0.17.8, et le redit). Pas de script, pas de migration, aucune écriture en base.
- **D6 — Une issue, une release.** Cette story est **la seule** qui ferme #431 (le rappel de Guy du 2026-11-19 : « pas d'issue résolue par morceaux »). Elle **remplace** les clés 48-6 à 48-9 de `sprint-status.yaml` (découpage par domaine qui n'a jamais eu de fiche) ; elles passent `superseded` **à la clôture**, non avant. Le commit de fusion porte `closes #431` dans le **titre de la PR** seulement (jamais dans un commit).
- **D7 — Pas de livraison partielle.** Volume : 50 sites, 14 repositories, au moins une trentaine de routes, des centaines d'appels de test. C'est une story de *rollout* au sens de la règle de splitting (mécanique, revue fichier par fichier), tenue à **trois modules** (`kesh-db`, `kesh-api`, `kesh-seed`) plus la documentation. **Si elle n'est pas close (boucle de revue terminée, gate complet et E2E complet verts) le jeudi 2026-12-03 au soir, elle sort entière de la release** vers la suivante ; on ne fusionne pas un lot et l'on ne ferme pas l'issue à moitié. Les lots ci-dessous ordonnent le travail par impact, pas des livraisons.
- **D8 — Ordre des lots, par impact sur l'usage réel du Project Lead** (factures clients, paiements, contacts) puis par ce que l'issue nomme :
  1. **Lot A — le cité et le contradictoire** : `companies::lock_books` (route `books-lock`), `reconciliation_rules` (3 sites, D3), `journal_entries::create_opening_entry`, `opening_complement` — la garde y perd ses premières entrées.
  2. **Lot B — la facturation client** : `invoices` (7), `invoice_settlements_write` (6), `credit_notes` (4) ; les écritures passées dans ces gestes reçoivent l'acteur.
  3. **Lot C — les achats et les paiements** : `supplier_invoices` (10), `payment_batches` (3).
  4. **Lot D — le catalogue** : `contacts` (3), `products` (3), `accounts` (4), `bank_profiles` (3), `fiscal_years` (1), puis la garde, le manuel, le CHANGELOG.
  Un commit par lot (étape franchie, branche poussée), gate **complet** à chaque commit (la story touche `kesh-db`).

## Critères d'acceptation

1. **AC1 — Un test d'API par famille de geste, par clé, puis par session** (`create_key_via_http`, `audit_traces.rs`) : pour chacun des gestes suivants, la trace porte `actor_type = 'api_key'`, `actor_api_key_id` = la clé, `user_id` = son créateur ; le même geste par session reste `'user'`, `actor_api_key_id` nul.
   - lot A : verrou des livres (`POST /companies/current/books-lock`), création, modification et suppression d'une règle de rapprochement ;
   - lot B : création, modification, validation, dévalidation d'une facture (avec la suppression de son écriture), pause des rappels, règlement, solde du reste, avoir ;
   - lot C : facture fournisseur (brouillon, modification, validation, paiement, annulation), lot de paiement (création, confirmation, annulation) ;
   - lot D : contact, article, compte (création, modification, archivage, réactivation), profil bancaire, exercice (création et clôture).
   **Les écritures comptables passées par ces gestes portent aussi la clé** (la ligne `journal_entry.created` ou équivalente de la validation, du règlement, de l'avoir, de l'achat).
2. **AC2 — D3 : les deux cas de la suppression d'une règle** (active, puis déjà inactive) donnent **le même `actor_type`** par clé, et le même par session.
3. **AC3 — La garde** `audit_acteur_garde.rs` : plus aucune entrée `AConvertir` ; la variante `Raison::AConvertir` retirée avec ses constantes ; la table finale ne contient que `PreAuth`, `Systeme`, `Restauration`, `Definition`, `Mcp`, `AdminSansCle`, `Fixture` ; le total des entrées et des sites **recomptés depuis la source** et écrits au Change Log avec leur ventilation (somme cohérente), `REFERENCES` à jour ; sondes de la garde rejouées. Les sites `Fixture` de `kesh-seed/src/pieges.rs` qui s'ajoutent (conversion des appels de fixture) sont inventoriés par la garde, non masqués.
4. **AC4 — Non-régression** : aucune réponse d'API changée (les tests de contrat existants verts), `user_id` inchangé dans toutes les traces, aucune trace perdue ni doublée (le nombre de lignes d'`audit_log` par geste est identique avant et après, assertion dans les tests d'AC1) ; `audit_label_registry.rs`, `audit_route_registry.rs`, `test_schema_guard.rs` verts.
5. **AC5 — Le manuel dit la vérité** (voir *Documentation*) : les trois sites du manuel et la section `docs/api-external.md` ; PDF régénérés et contrôlés **aplatis** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : plus aucune occurrence de « pas encore complète », « pour une partie des opérations seulement », « suite à l'issue \#431 », « (\#431) » à ces endroits.
6. **AC6 — Les gates** : gate complet (`scripts/gate-ci.sh`) à chaque commit de code ; **E2E complet** au dernier commit de code (montage de `docs/testing.md`, base `kesh_e2e_755`, port 3755) ; recette visuelle **sans objet** (aucun contrôle visible n'est ajouté ni modifié : la colonne « auteur » du journal affiche déjà « clé API » ; à confirmer à l'étape 0 par une capture de l'écran du journal sur base de démonstration, pour les deux marques).

## Tests à écrire, et la preuve du rouge

- **Nouveau fichier** `crates/kesh-api/tests/audit_acteur_cle_e2e.rs` (un fichier par binaire de test, helpers de `common/audit_traces.rs`), AC1 et AC2, **écrit d'abord sur la base de la branche** : tous rouges par `'user'` (journal `kesh-gate-logs/75-5/rouges.log`, pas de rouge « déduit » : le nombre de tests rouges est recompté). Chaque test joue le geste **par la clé puis par la session**, relit `audit_log` par `(action, entity_id)` et compare le triplet `(actor_type, actor_api_key_id, user_id)`.
- **Un test unitaire de la garde** pour chaque motif qui disparaît (la garde n'accepte plus `AConvertir` : une entrée de cette raison réintroduite la fait rougir).
- **Mutations** (une par lot, chacune tuée par son test d'AC1, rejouées après `touch` du fichier restauré : cargo garde sinon le binaire muté) :
  - M1 `companies::lock_books` revient à `NewAuditLogEntry::user` (lot A) ;
  - M2 `reconciliation_rules::soft_delete_by_id_for_company` revient à `user` (D3, cas « règle active ») ;
  - M3 `invoices::unvalidate` repasse `Acteur::utilisateur` à la suppression de l'écriture (lot B) ;
  - M4 `invoice_settlements_write::settle_invoice` rend un acteur sans clé à l'écriture du règlement (lot B) ;
  - M5 `supplier_invoices::pay_in_tx` repasse `api_key_id: None` (lot C) ;
  - M6 `contacts::create` revient à `user` (lot D) ;
  - M7 une entrée `AConvertir` réintroduite dans la garde, ou un `::user` ajouté dans une fonction convertie (AC3).
- **Un détecteur ne se fie pas à sa propre liste** : l'étape 0 recompte les sites **non résolus** par le grep du symptôme, sur **tout le dépôt** — `grep -rn "NewAuditLogEntry::user(\|Acteur::utilisateur(\|api_key_id: None\|for_actor(.*None" crates/*/src` — et le compare à la table de la garde ; tout écart (site neuf depuis la rédaction, fichier qui n'est pas sous `crates/*/src`) est traité ou écrit comme angle mort.

## Documentation

- **`docs/manual/fr/admin-manual.tex`** (la piste d'audit) : `:3010` (paragraphe « Le journal d'audit attribue à la clé d'API… ») et `:3675` (point *Journal d'audit* du § clés d'API, l'avertissement « n'est pas encore complète » et l'énumération des gestes) **réécrits** : **depuis la release, tout geste d'une clé REST `read-write` est attribué à la clé** ; ce qui reste au nom du créateur est dit **en toutes lettres** (le serveur MCP, #1057 ; les entrées écrites avant la release, qui ne se corrigent pas, D5) ; les gestes d'administration refusent la clé (403) et n'en portent donc jamais. L'historique par version (« depuis la v0.17.7… », `:2995`) reste tel quel, c'est le journal des changements de comportement ; la phrase « Correction suivie à l'issue \#431 » est retirée. **Les trois autres questions du motif de la 25-1b** se vérifient aussi, car chacune a trouvé un site différent : couverture, champs, attribution, **exportabilité** (le ZIP d'export ne porte pas `audit_log`, #386 : ne pas le promettre).
- **`docs/manual/fr/user-manual.tex:5511-5530`** (le tableau du journal d'audit, « et « clé API » si elle a été faite par une clé d'API — pour une partie des opérations seulement ») : réécrit dans le même sens ; la phrase sur le serveur MCP est conservée (`:5529`).
- **`docs/api-external.md`** : l'attribution à la clé n'est dite que geste par geste (`:436`, `:482`, `:534`, `:846`, `:885`). **Ajouter au § 4 *Portées*** (`:71`) un paragraphe qui pose la règle générale (toute écriture faite par une clé `read-write` est tracée `actor_type = 'api_key'` avec le numéro de la clé ; le créateur est `user_id` ; la consultation du journal reste fermée aux clés, `:88`) et ses exceptions (MCP, entrées antérieures). Une règle générale écrite une fois évite d'avoir à la répéter par route.
- **DE, IT, EN** : les `README.md` de `docs/manual/{de,it,en}/` seuls y sont ; **vérifier à l'étape 0 par `ls` qu'aucun `.tex` ne s'y trouve**, faute de quoi le grep du symptôme (« 431 », « actor_type », « audit ») s'y étend.
- **Grep de propagation, avant la passe suivante de chaque boucle** : la **valeur** (`\b431\b`, `actor_type`, `api_key`, « clé API ») sur tout le dépôt — code, commentaires de la garde (en-tête `:7-114` qui décrit encore `AConvertir` et le « déploiement (Epic 36) »), doc-comments de `entities/audit_log.rs` (`:150-198`), fiches, `docs/`, `website/`, CHANGELOG — puis **chaque occurrence classée** (corrigée, ou écrite comme historique). Le texte du site `website/` n'a rien à dire a priori : le confirmer par grep.
- **PDF** : seul le `.tex` est commité sur la branche de story ; les PDF se régénèrent à la release (règle des fichiers communs) ; le contrôle d'AC5 se fait sur un PDF régénéré **hors dépôt**, pour la passe.

## Notes de version (prêtes pour le CHANGELOG — **assemblées à l'intégration, non écrites dans le CHANGELOG par la story**)

> **Le journal d'audit attribue à la clé d'API tout ce qu'elle fait** (refs [#431](https://github.com/guycorbaz/kesh/issues/431)) : le verrou des livres, les factures clients (création, modification, validation, dévalidation, pause des rappels), les règlements et soldes saisis sur la facture, les avoirs, les factures fournisseurs, les lots de paiement, les règles de rapprochement, les contacts, les articles, les comptes, les profils bancaires, les exercices et les soldes d'ouverture, ainsi que les écritures que ces gestes passent, portent désormais la marque « clé API » et le numéro de la clé, au lieu du seul nom de son créateur. La suppression d'une règle de rapprochement porte la même marque que la règle ait été active ou non. **Les entrées écrites avant cette version ne se corrigent pas** : elles gardent la marque « utilisateur ». Les routes et les réponses de l'API ne changent pas. Reste au nom du créateur de la clé : les appels du serveur MCP, qui ont leur propre action au journal ([#1057](https://github.com/guycorbaz/kesh/issues/1057)). *Aucune migration.*

## Fichiers touchés et modules (règle de splitting)

**Trois modules** (≤ 5, la règle de splitting n'est pas franchie) plus la documentation : `crates/kesh-db` (14 repositories + `entities/audit_log.rs` pour les doc-comments), `crates/kesh-api` (routes comptables et leurs handlers, la garde `tests/audit_acteur_garde.rs`, le nouveau `tests/audit_acteur_cle_e2e.rs`), `crates/kesh-seed` (`pieges.rs`, `lib.rs`, appels des fonctions converties). Documentation : `docs/manual/fr/admin-manual.tex`, `user-manual.tex`, `docs/api-external.md`. **Ni frontend, ni i18n, ni migration** : aucune clé i18n, aucun contrôle visible.

Fichiers communs de l'epic 75 : `CHANGELOG.md` non touché (assemblé) ; `sprint-status.yaml` (bloc de l'epic 75 seulement) ; `audit_acteur_garde.rs` (aucune autre story de l'epic 75 n'y écrit ; 75-2 à 75-4 touchent le frontend).

## Tâches

- [ ] Étape 0 : relire les constats ci-dessus sur la base réelle (ils datent de `36ecc85b5`) ; recompter les sites par le grep du symptôme sur tout le dépôt ; recompter les appels de test à convertir (`cargo check --workspace --all-targets`) ; vérifier par `ls` les manuels DE/IT/EN ; confirmer par une capture l'AC6 (journal, deux marques) ; **écrire la table de départ au Change Log**.
- [ ] Créer les bases `kesh_755` et `kesh_e2e_755`, port 3755 ; écrire `audit_acteur_cle_e2e.rs` en rouge (AC1, AC2), `rouges.log` ; commit.
- [ ] Lot A (cité et contradictoire) ; gate complet ; commit ; push de la branche de story.
- [ ] Lot B (facturation client) ; gate complet ; commit ; push.
- [ ] Lot C (achats et paiements) ; gate complet ; commit ; push.
- [ ] Lot D (catalogue, exercices) ; la garde (AC3) ; commit.
- [ ] Mutations M1 à M7, chacune tuée ; restaurées avec `touch`.
- [ ] Manuel, `api-external.md`, grep de propagation (AC5) ; PDF régénéré hors dépôt et contrôlé aplati.
- [ ] Gate complet ; E2E complet au dernier commit de code ; Dev Agent Record ; statut `review`.

## Dev Notes

- **Un commit par lot, gate complet à chacun** (`kesh-db` touché : exception de la règle « gate ciblé entre deux passes »). La remise à zéro de la base de gate est inconditionnelle avant chaque gate complet (`docker compose` depuis le dépôt principal, jamais depuis le worktree ; l'agent n'y touche pas et travaille sur `kesh_755`).
- **Ce qui doit rester vrai** : `user_id` reste le créateur de la clé ; aucune trace perdue ni doublée ; aucune réponse d'API changée ; fixtures synthétiques seulement (aucune donnée de `~/kesh/`, lecture seule).
- **Une fonction atteinte par une route comptable et par une route admin** reste convertie en entier (D2) ; une fonction que la garde classe `AdminSansCle` et qu'une route comptable se met à appeler fait rougir `REFERENCES` : c'est voulu.
- **`kesh-seed/src/pieges.rs`** : les appels de fixture passent `Acteur::utilisateur(…)`, comptés par la garde en `Fixture` (raison déjà posée) ; ils ne s'appellent que depuis des tests.
- **Retry sur deadlock** (`retry_on_deadlock`) : le libellé et la fermeture appellent la même fonction convertie ; l'`Acteur` est `Copy`, il traverse la fermeture sans cloner.
- **Pas de mot-clé de fermeture dans un commit** (`refs #431`) ; `closes #431` au titre de la PR seulement ; après fusion : `gh issue view 431 --json state --jq .state`. Au tag, relire les commentaires de l'issue : ceux qui annoncent encore du reste (48-6 à 48-9, rapports) sont rectifiés par le mainteneur, pas par la story.
- Références : issue #431 et ses commentaires ; fiches 35-8a, 35-8a1, 35-8a2, 35-8b ; Stories 17-2a, 25-1b, 36-4, 15-8 ; `docs/agents-orchestration.md`, `docs/testing.md`.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

- Fiche rédigée par le workflow `bmad-create-story` (analyse du code de `36ecc85b5`). Rien n'a été compilé ni exécuté : les faisabilités (signatures converties, nombre d'appels de test) sont **lues, non prouvées**, et à l'étape 0.

### File List

## Change Log

- 2026-12-02 — Fiche rédigée (Epic 75, release du vendredi 2026-12-04). Vérification préalable : #431 encore présente pour **50 sites / 14 repositories** ; mécanisme, garde et trois familles (écritures du journal, annulations de règlements, rapports) déjà faits. Remplace 48-6 à 48-9. Point d'attention déclaré au Project Lead : le volume (D7) rend la story sans livraison partielle ; D4 (l'admin reste hors périmètre) est à confirmer. Validation non lancée.
