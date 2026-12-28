# Story 41-4b : les pièces jointes parmi les justificatifs

Status: done

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issues #235 et #1741.
Aucune migration, aucune route neuve. Dépend de 41-3 (la table). S'écrit en parallèle avec 41-4a, dont elle suit le
contrat. Code lu sur `f2859c9e2`. Commits `refs #235` ou `refs #1741`. La version 4 du modèle est
acceptée par le mainteneur.*

## Story

En tant qu'utilisateur, je veux que la liste des justificatifs d'une écriture montre aussi les fichiers que j'y ai joints,
et que le Journal et le grand livre signalent ces écritures comme les autres.

En tant qu'utilisateur d'un export, je ne veux pas attendre un calcul dont l'export ne se sert pas (#1741).

## Prémisses vérifiées au code

1. **Une seule union**, dans `kesh-report/src/documents.rs` (`union_des_rattachements`, six branches, `BRANCHES = 6`),
   sert les deux lectures : la liste d'une écriture (`documents_of_entry`) et l'ensemble des écritures à justificatif
   d'une période (`entries_with_documents`). Une branche de plus sert donc les deux.
2. Un genre a un code (0 à 3), un ordre d'affichage, un nom JSON. Le test `genres_dans_l_ordre_d_affichage` affirme que
   le code **4 est refusé** : il change ici, vers 5.
3. `entries_with_documents` est appelée par les deux générateurs, `journal_report.rs:208` et `general_ledger.rs:957`,
   **quel que soit l'usage** : écran, CSV, PDF, outil MCP. Seul l'écran montre `hasDocuments` ; les exports ne le lisent
   pas, l'outil MCP ne le recopie pas.
4. Le service sait distinguer l'écran de l'export (`usage.format_export()`). L'outil MCP demande aussi un affichage
   (`mcp/outils/grand_livre.rs:151-162`) ; `ContexteAcces::canal()` (`acces.rs:133`) le reconnaîtrait, mais il règle ce
   qu'une requête a le **droit** de lire, non ce dont elle a besoin : d'où un champ explicite. Le Journal n'a pas d'outil MCP.
5. L'unicité `(journal_entry_id, sha256)` de la table (41-3) sert d'index à la jointure.

## Contrat

Un genre de plus, `entryDocument`, code 4, trié **en dernier** :

```json
{ "kind": "entryDocument", "id": 31, "number": null, "fileName": "contrat.docx" }
```

- `id` est celui de la **pièce** ; `fileName` son nom d'origine, toujours présent ; `pdfStatus`, `vatReturnId` et
  `documentKind` absents. Lecture par `GET /journal-entry-documents/{id}` (41-4a).
- Une pièce **à rattacher** n'est le justificatif d'aucune écriture.
- `hasDocuments` reste vrai si et seulement si la liste est non vide.

## Critères d'acceptation

- **AC1 — Liste.** Une écriture qui porte des pièces les rend, triées par `id`, après ses autres justificatifs. Une
  écriture sans pièce rend la même réponse qu'avant, octet pour octet.
- **AC2 — `hasDocuments`** est vrai au Journal et au grand livre, sur chaque ligne, pour une écriture dont le seul
  justificatif est une pièce jointe.
- **AC3 — Sociétés.** Une pièce d'une société posée sur l'écriture d'une autre, ce que le schéma admet, ne sort nulle part.
- **AC4 — #1741.** Les exports CSV et PDF du Journal et du grand livre et l'outil MCP `kesh_grand_livre` ne lisent plus les
  justificatifs. Leurs sorties ne changent pas. Les deux écrans les lisent toujours.
- **AC5** — Le reste du contrat est inchangé : `sourceDocument` du détail compris.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche.
- [x] **T1 — Tests rouges** (tableau ci-dessous).
- [x] **T2 — L'union** : septième branche, `journal_entry_documents` jointe par `journal_entry_id`, filtre de société sur
  les deux tables ; `BRANCHES` à 7 ; le genre, son code, son nom. Les commentaires du module disent « aucune table de pièces
  jointes », « six colonnes » et « six branches » : à récrire, avec une ligne au tableau des règles. De même « six rattachements »
  (`tests/documents.rs:2`), et l'écriture de décompte annulée, qui n'a pas de pièce **du dépôt** (`documents.rs:32-34`) ;
  « une requête par rapport » (`:11`) et « appelée une fois par » (`:156`) deviennent « au plus une », et l'équivalence de
  `hasDocuments` avec la liste (`:16`) ne vaut que s'il est lu.
  Greper « six branches », « six rattachements » et « n'ont pas de pièce » ; celui de `journal_entry_documents_e2e.rs:6` reste, ce
  fichier étant la preuve que rien n'a bougé.
- [x] **T3 — #1741** : un champ `with_documents: bool` à `LedgerOptions`, un paramètre du même nom à
  `journal_report::generate`. Faux : l'ensemble est vide, aucune requête, et `has_documents` veut alors dire « non
  lu » : l'écrire sur les deux champs. `LedgerOptions` garde son `Default`, qui **ne lit pas** les justificatifs : le
  compilateur ne montre que les littéraux complets (le service, `tests/documents.rs:351, 918`, `tests/ligne_codee.rs:113`) et les
  appelants du Journal. Au service, `with_documents` vaut vrai **à l'affichage** pour le Journal ; pour le grand livre, à
  l'affichage **et** si `DemandeGrandLivre` le demande, champ que la route de l'écran pose à vrai, celle de l'export et
  l'outil MCP à faux. Les tests existants que le compilateur montre passent `true` ; les autres n'affirment rien des
  justificatifs.
- [x] **T4 — `docs/api-external.md`** : la liste des justificatifs (`:2116-2136` : l'ordre, l'exemple, un point pour
  `entryDocument` ; à `:2132`, l'écriture de décompte annulée n'a pas de pièce **du dépôt**) ; `hasDocuments` (`:336`) ; une phrase : **un client qui refuse une valeur inconnue de `kind` doit
  accepter celle-ci**.
- [x] **T5 — Gates**.

## Tests et mutations

Dans `kesh-report/tests/documents.rs`, sauf mention. Les pièces s'y posent par `insert_in_tx` (41-3).

| Test | Mutation qui doit le faire rougir |
|---|---|
| **Neuf** : une facture et deux pièces sur la même écriture : l'ordre, `id`, nom, champs absents du JSON | **M1** code 4 rendu comme `vatReturnDocument` |
| **Neuf** : une pièce seule : liste, `entries_with_documents`, Journal, grand livre ; une écriture voisine sans pièce : rien | **M2** retirer la branche de l'union |
| **Neuf** : une pièce à rattacher : aucune écriture ne la montre | — (la jointure l'assure) |
| **Neuf** : la pièce d'une société sur l'écriture d'une autre | **M3** retirer le filtre de société de la pièce |
| Unitaires de `documents.rs` : paramètres, filtres de société, ordre et code des genres | **M4** `BRANCHES` laissé à 6 |
| **Neuf**, `services_motif.rs` : la table `journal_entry_documents` supprimée de la base éphémère, **la même demande, `with_documents` à vrai**, réussit à l'export et échoue à l'affichage ; de même le Journal | **M5** retirer la condition d'usage dans le service, pour chaque rapport |
| **Neuf**, `mcp_outils_e2e.rs` : même montage, `kesh_grand_livre` répond | **M6** l'outil MCP demande les justificatifs |
| `ac6_le_champ_est_additif_et_les_exports_l_ignorent` (existant) | — |
| **Neuf**, `reports_e2e.rs`, à côté de `s55_3a_…` (`:2713`) : par HTTP, liste et `hasDocuments` des deux rapports | M2 aussi |
| `journal_entry_documents_e2e.rs` : **inchangé** et vert | — |

Le montage « table supprimée » prouve que l'union n'est pas lue, sa septième branche nommant la table : il ne dépend ni
d'une durée, ni d'un compteur. Le service écartant déjà l'export, la valeur que pose la route d'export est sans effet.

## Gates ciblés

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings`, qui compile tous les appelants des
  générateurs.
- `cargo nextest run -p kesh-report`, puis `cargo nextest run -p kesh-api -E 'binary(reports_e2e) |
  binary(journal_entry_documents_e2e) | binary(services_motif) | binary(mcp_outils_e2e) |
  binary(mcp_gardes_lexicales) | binary(textes_coherents)'`.
- Gate complet et E2E complet à la clôture.

## Captures

Aucune : l'écran suit en 41-5.

## Limites

- **L'écran ne connaît pas encore `entryDocument`** : ses `switch` n'ont pas de défaut. 41-4b et 41-5 sortent dans la même
  release, et rien n'est fusionné dans `main` entre les deux.
- **Le manuel suit en 41-5**, dont `rapports-comptables.tex`, `sec:journal-justificatifs`, qui énumère les justificatifs.
- L'outil MCP du grand livre ne signale toujours pas les justificatifs.
- Le coût de la septième branche n'est pas mesuré ; elle suit l'index de sa clé, comme les six autres.

- **Réemploi d'un identifiant** (transition de TVA, lu au code, non reproduit) : une facture reprise par une transition contre-passée,
  repassée en brouillon puis supprimée, peut céder son identifiant à une facture neuve si elle portait le plus grand de sa table
  et que la sauvegarde est restaurée dans une installation neuve. L'ancienne écriture de transition montrerait alors la facture
  neuve. À tracer par une issue.

## Fichiers

`kesh-report/src/{documents,journal_report,general_ledger}.rs` ; `kesh-api/src/services/rapports.rs`,
`routes/reports.rs`, `mcp/outils/grand_livre.rs` ; les tests cités et les autres appelants des générateurs ;
`docs/api-external.md`.

*Croisement* : 41-4a et la 114-1 de la 0.29.1 touchent aussi `docs/api-external.md`, et 41-3 y a ajouté un paragraphe.

## Notes de version

*(Changement additif.)* La liste des justificatifs d'une écriture rend aussi les fichiers joints, sous
`kind: "entryDocument"`. Un client de l'API qui refuse une valeur inconnue doit l'accepter. Les exports du Journal et du
grand livre ne cherchent plus les justificatifs, dont ils ne se servent pas.

L'écriture d'une **transition de TVA** (art. 106 OTVA) montre aussi la facture qu'elle concerne : le PDF de la facture client,
le document de la facture fournisseur, même une fois l'écriture contre-passée. API : ces écritures portent `hasDocuments`, sans
champ ni genre nouveau.

## Dev Agent Record

*2026-12-26, code au commit `818514347`.*

- **T0** : prémisses 1 à 5 relues à la tête de la branche (`cc4068ea2`), justes. L'unicité `(journal_entry_id, sha256)`
  est là, et la table porte la même collation que les autres tables de l'union.
- **Réalisé** : septième branche de l'union et genre `entryDocument` (code 4) ; `LedgerOptions::with_documents`,
  paramètre `with_documents` de `journal_report::generate`, champ `with_documents` de `DemandeGrandLivre` ;
  `docs/api-external.md`. Sept tests neufs (quatre dans `kesh-report/tests/documents.rs`, un dans chacun de
  `services_motif.rs`, `mcp_outils_e2e.rs`, `reports_e2e.rs`).
- **Écart à T1** : les tests n'ont pas été joués rouges avant le code (une seule série de gates) ; les mutations
  tiennent ce rôle.
- **Gate ciblé** : `fmt` et `clippy` du workspace verts ; `nextest -p kesh-report` 378 passés, 1 ignoré ;
  `nextest -p kesh-api` sur les six binaires de la fiche, 240 passés.
- **Mutations**, toutes rouges : M1 (3 échecs), M2 (branche retirée, `BRANCHES` à 6 : 3 échecs, et le test par HTTP),
  M3 (2), M4 (19), M5 jouée en deux, journaux (M5a) puis grand livre (M5b), M6.
- **Non joués** : gate complet et E2E complet, à la fin de l'epic.

*2026-12-27, ajout sur la base commune avec la TVA : les justificatifs d'une écriture de transition.*

- **Réalisé** : huitième et neuvième branches de l'union (facture client, document fournisseur), qui lisent la trace
  `vat_transition.posted` du journal d'audit par `JSON_TABLE`, seul lien entre l'écriture et sa pièce. Même règle
  qu'`ecritures_de_transition` : toute écriture nommée, contre-passée ou non ; la contre-passation n'a pas de justificatif.
  Société filtrée sur chaque table, trace comprise. Un `details_json` nul, tronqué ou d'une autre forme ne rattache rien.
- **`EXPLAIN`** (MariaDB 10.11.19, 8 007 lignes d'audit) : chaque branche lit 7 lignes d'`audit_log` par
  `idx_audit_log_entity`, puis l'écriture, la pièce et le document par clé ; 1,5 à 3,3 ms. L'ordre est imposé
  (`STRAIGHT_JOIN`) : sans lui, l'optimiseur lisait les documents fournisseur avant la trace.
- **Pièce revenue en brouillon** après la contre-passation : la facture client n'est plus montrée, le document fournisseur
  l'est encore. Fixé par un test, dit au guide de l'API.
- **Tests** : `kesh-report/tests/documents.rs` 21 passés (dont quatre neufs), trois neufs dans
  `vat_mode_transitions_e2e.rs` sur de vraies transitions, `textes_coherents` 81 passés ; clippy vert sur les deux binaires
  touchés, `fmt` vert.
- **Non joués** pour cet ajout : gate complet et E2E complet, à l'assemblage.

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25** — Validation P1, complète : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW, tous corrigés. Le MEDIUM : `LedgerOptions`
  dérive `Default`, le compilateur ne montre donc pas tous ses appelants.
- **2026-12-25** — Validation P2, ciblée sur la remédiation : 0/0/0/2, les deux LOW corrigés (motif du champ explicite, trois
  phrases de doc). Validation terminée : 0/0/1/8, puis 0/0/0/2.
- **2026-12-26** — Développée ; gate ciblé vert, mutations M1 à M6 rouges. Statut `review`.
- **2026-12-26** — Revue de code P1 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, tous corrigés (dont les commentaires de
  `get_journal_entry_documents` et de `justificatifs`, et un contrôle de l'affichage table présente dans
  `services_motif`). `fmt` et `clippy` du workspace verts ; `services_motif` et `textes_coherents`, 111 passés ;
  documents de `kesh-report`, 20 passés. Revue close, statut `done`.
- **2026-12-27** — Ajout des justificatifs d'une écriture de transition de TVA, sur la base commune. Revue de code P1 de cet
  ajout : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW, repris en un lot de tests et de textes, sans changement du comportement
  (le réemploi d'un identifiant est écrit aux Limites).
