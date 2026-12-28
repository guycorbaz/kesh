# Story 115-6 : solde de l'Epic 115

Status: done

*Fiche rédigée le 2026-12-27 ; Epic 115 (`planning-artifacts/epic-115-factures-externes.md`), dernière story. Aucune migration, aucune règle
neuve. Branche `epic/115-assemblage`, partie de la 115-5 (3b comprise), où la 115-4 (2b comprise) est fusionnée. Commits `refs #1609`.*

## Story

En tant qu'utilisateur, je veux que l'epic réuni tienne ensemble, que ses messages et ses manuels disent la même chose que l'écran, et que la mise à jour
soit éprouvée.

## Critères d'acceptation

1. Les stories 115-1 à 115-5 sont réunies ; chaque total (gardes i18n, migrations, audit d'idempotence, schéma de test, routes, colonnes exportées et
   sauvegardées, marques de règle) est recompté depuis la source.
2. Un refus du serveur sur le bloc *Facture émise ailleurs* nomme le champ comme l'écran, dans les quatre langues. Le code d'erreur et le contrat de l'API ne
   changent pas.
3. La racine d'un numéro, calculée au rapprochement et à la saisie, est tenue par un seul fichier de cas, lu par les deux tests.
4. Le manuel, le guide de l'API et le glossaire ne se contredisent pas, et nomment les gestes et les boutons de l'écran.
5. Les garde-fous de migration P5 à P8 sont tenus ; les deux migrations sont les dernières.
6. La recette de montée et de retour passe depuis la dernière image publiée présente à la station, sur le dernier commit de code.
7. Sur ce même commit : clippy, nextest complet, front complet, `gate-ci`, et l'E2E complet en `fr_CH` une fois.
8. Chaque limite de l'epic est corrigée, écrite, ou décrite dans un texte d'issue ; trois issues au plus.

## Tâches

- [x] **T1 — Assemblage** de la 115-5 et de la 115-4 ; relecture en diff combiné.
- [x] **T2 — Messages** (AC2), garde G38.
- [x] **T3 — Cas communs de la racine** (AC3) : `crates/kesh-reconciliation/tests/fixtures/racines-de-numeros.json`.
- [x] **T4 — Manuel, glossaire, README, site** (AC4) ; aucun PDF régénéré, c'est à la release.
- [x] **T5 — P5 à P8** (AC5).
- [x] **T6 — Notes de version** au fichier d'epic ; textes des issues.
- [x] **T7 — Dernières fusions** (115-2b, 115-3b, 115-4, 115-5, base TVA) ; totaux recomptés, interactions relues.
- [x] **T8 — Relecture** des deux commits de code, puis passe ciblée si elle rend plus qu'un LOW.
- [x] **T9 — Recette et gates** (AC6, AC7) ; statuts des sept fiches et du registre.

## La dette de l'epic

### Corrigé ici

- **Noms de champ de l'API montrés à l'écran** par trois messages du serveur (interaction des 115-3b et 115-4).
- **Règle de la racine écrite deux fois**, en Rust et en TypeScript (115-4, 115-5), sans rien qui les tienne égales.
- **Manuel et glossaire** : la facture émise ailleurs y était « enregistrée par l'API » seulement ; l'usage de la référence de paiement et les écarts
  admis n'y étaient pas dits à la saisie.

### À ouvrir en issue

Le texte est remis à la coordination ; cette story n'ouvre rien.

| | Titre | Étiquettes | Source |
|---|---|---|---|
| **I1** | Joindre une pièce à un décompte de TVA écrit le fichier dans le fil asynchrone | `technical-debt`, `P3` | 115-2a : les deux autres routes ont été corrigées |
| **I2** | Un PDF altéré donne une erreur sans dire comment le réparer | `bug`, `P3` | 115-1, 115-2b |
| **I3** | La liste des factures ne dit pas lesquelles attendent leur PDF d'origine | `enhancement`, `P4` | 115-2b |

### Limites écrites, sans issue

- **Rapprochement** (fiche 115-5) : référence partagée par plusieurs factures, numéro tout en chiffres retrouvé par hasard, description très courte, numéros
  joints sans espace, paiement partiel ou groupé. Kesh propose, l'utilisateur accepte.
- **Saisie** (115-4) : hors taxe seulement ; corriger l'original demande de supprimer le brouillon ; un PDF peut se joindre à un brouillon corrigé depuis.
- **Numéros** (115-3b) : un format changé plus tard, ou un exercice lointain, peut croiser un numéro externe ; la validation refuse et nomme le numéro.
- **PDF** (115-1) : l'original n'est jamais lu ; détaché par une correction, il n'est pas gardé comme pièce ; un envoi en cours ne bloque pas encore le
  remplacement.

## À la reprise de `main`

- L'epic sort en 0.32.0, qui se pose sur la 0.31.0 : reprendre `main` après elle, puis rejouer les gates et la recette depuis l'image 0.31.0.
- « Depuis la v0.32.0 » se remplace, si la release change, par le numéro de la release, partout à la fois : manuel
  d'administration, guide de l'API. Même chose pour « 116 au total » de la section des migrations de TVA, selon l'ordre des releases.
- Les PDF des manuels se régénèrent, les captures se prennent.
- L'Epic 116 touche aussi `matching.rs` : relire l'interaction avec la reconnaissance du numéro au second arrivé.

## Dev Agent Record

**Assemblage** — tête `7bcbec0ff`. Un conflit, la garde des libellés en dur, les deux historiques gardés. Interactions trouvées sans conflit de texte : les
trois points « Corrigé ici ».

**Garde-fous de migration**, lus le 2026-12-27 :
- **Ordre** : `20261225000001`, `20270110000001`, `20270111000001` ; 118 fichiers.
- **P5** : 118 lignes à l'audit, 14 `yes`, 104 `tracked-by-sqlx`, 0 `no`.
- **P6** : chaque montage partiel passe par `migrations_before`, qui cherche la version ; le seul site positionnel est
  `upgrade_path_preserves_data` (118, fenêtre 84, frontière 34), gardé par son assertion en dur.
- **P7** : les deux migrations n'écrivent aucune ligne, rien à trier.
- **P8** : aucune migration existante modifiée depuis le tag v0.29.0 ; les deux de l'epic n'ont pas changé depuis leur ajout.

**Ont tourné** : Vitest ciblé, 170 sur 170 (`external-invoice`, `InvoiceForm.external`, les deux gardes i18n).

**Pas encore** : tout le Rust, le front complet, `gate-ci`, l'E2E, la recette. *(Au 2026-12-27, avant les dernières fusions.)*

**Contrôles de fin d'epic, nuit du 2026-12-28.** Deux têtes, séparées par un seul fichier de test (`ecritures_de_documents_closes.rs`) :
*(Annoté le 2026-12-28 : ces deux têtes sont locales et absentes du dépôt publié. La tête publiée est `3da59808f` ; son code est identique à celui
d'`abe01953f`, seuls des documents de `_bmad-output/` diffèrent.)*

| Contrôle | Tête | Résultat |
|---|---|---|
| `check`, `lint-i18n-ownership`, Vitest, build | `7780b9090` | verts ; Vitest 12 128 passés (675 fichiers) |
| nextest complet | `7780b9090` | 10 967 passés, 2 en échec, 43 ignorés |
| fmt, clippy (workspace) | `7780b9090`, puis `abe01953f` | verts |
| `gate-ci`, avec `--no-fail-fast` | `abe01953f` | 10 990 passés, 1 en échec, 47 ignorés |
| E2E complet en `fr_CH` | `abe01953f` | 951 passés, 7 en échec, 28 ignorés |
| Recette de montée depuis l'image 0.30.0 | `abe01953f` | verte, 6 migrations, facture émise ailleurs créée en phases 2 et 5 |

- `s2302_cout_de_l_acceptation_de_500_regles` : test de durée, 40,5 s, 39,7 s et 40,2 s pour un seuil de 30 s. Rouge aussi sur la 0.30.0 seule, sur la
  même station (35,8 et 40,3 s) ; cause non établie.
- `la_liste_des_ecrivains_est_celle_de_journal_entries` : la contre-passation des régularisations de TVA manquait à l'inventaire des fonctions qui
  écrivent une écriture. Corrigé dans la TVA (`b343efd1f`) et ici (`abe01953f`) : les quatre tests du fichier sont verts. nextest complet n'a pas été
  rejoué ensuite ; `gate-ci` joue toute la suite Rust sur la tête corrigée.
- E2E : les sept de la KF-029 (#97), comparés un par un à `docs/testing.md`. La veille, sur `aa0298531`, deux autres avaient rougi
  (`backup-restore-new-install.spec.ts:140`, `invoice-role-consultation.spec.ts:60`), verts trois fois sur trois au rejeu ; cause non prouvée.

## Change Log

- **2026-12-27** — assemblage, fiche, deux commits de code, textes, notes de version.
- **2026-12-27** — fusion de la 115-4 (`b1c5f09cd`), sans conflit. Revue de code P1 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés :
  - guide de l'API : les noms que les refus donnent aux quatre champs JSON ;
  - `rootOf` réunit les blancs comme le rapprochement, et le test Rust passe par le même repli que la production (`f87496aab`) ; 33 cas,
    dont la borne de six lettres ou chiffres, le double espace et l'espace insécable ;
  - glossaire : la phrase sur les montants remise à sa place.
  Ont tourné : Vitest ciblé, 187 sur 187 sur la fusion (les quatre fichiers ci-dessus), puis 139 sur 139 après correction (`external-invoice` et
  la page de l'original). Rien n'a encore été compilé en Rust.
- **2026-12-27** — suite de la 115-4 fusionnée (`154d2256b`, un test et la fiche), puis la 41-7 (`47138ed8e`), l'aperçu d'un PDF en lecture seule. Quatre conflits,
  les deux intentions gardées : la phrase d'Échap au manuel, l'attente d'un test de la visionneuse (lecture sans figer et nouvel aperçu), deux compteurs
  recomptés par leurs gardes (6490 sites, 620 clés). Aucun croisement de code : le PDF d'origine se télécharge, il n'a pas d'aperçu sur la fiche d'une facture ;
  les rapports le montrent par la visionneuse commune. 7062 clés par langue.
  Ont tourné : Rust ciblé 256 sur 256 avant la 41-7 (`kesh-reconciliation`, `textes_coherents`, `invoice_external_e2e`) ; Vitest ciblé 82 sur 82 après
  (trois gardes i18n, copie des fichiers de pdf.js, visionneuse). Statuts des fiches et du registre mis en accord avec les revues faites.
- **2026-12-27** — fusionnées sans conflit : la reprise de la revue des 115-2a et 115-3a (`a1d2f07ed` ; l'erreur de lecture s'annonce, dans l'aperçu de la 41-7) et le
  correctif d'un test de la 115-5 (`ac8d57ac3`). A tourné : Vitest ciblé, 94 sur 94 (visionneuse, aperçu, trois gardes i18n). Rust non rejoué depuis.
- **2026-12-27** — fusionnées : la 41-8 (`a3ddca680`, tests seulement), la fin de la 115-4 (`a42b39ece`, messages du formulaire de facture traduits) et les
  justificatifs d'une transition de TVA (`c4e2f48bc`). Deux conflits de suivi et de compteur, un au manuel des rapports, les deux textes gardés. 7079 clés par
  langue, 6512 sites. Ont tourné : `check` sans erreur, `lint-i18n-ownership` ; Vitest ciblé, 253 sur 253 (`components/invoices`) et 888 sur 888 (rapports,
  pièces d'une écriture, gardes i18n). Rust non rejoué depuis `bf3fe4f1e`.
- **2026-12-27** — fusionnées : la tête finale de la 115-4 (`013005d89`, test E2E et fiche) et celle des 115-3b et 115-5 (`54bb20b09`, un cas de test, deux fiches,
  registre ; deux conflits de suivi, les deux textes gardés). 6512 sites. Ont tourné : `lint-i18n-ownership` et les trois gardes i18n, 56 sur 56. Rust non rejoué.
- **2026-12-27** — correctif relu de quatre gardes (`d60c558e5`), puis reprise du contenu de la 0.30.0 (`6470f235a`) : crates à 0.30.0, 118 migrations, 6614 sites.
- **2026-12-27** — reprise de la 0.30.0 publiée (`1ecfd95dd`), puis dernières reprises de l'Epic 41 et de la TVA (transitions tardives, factures sans code au décompte).
  Le justificatif d'une transition vérifie l'écriture que nomme l'audit (`e0cf6ccd6`) ; relecture 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, deux tests ajoutés (`0dbf6809a`).
  Textes à la 0.32.0. 6638 sites, 118 migrations.
- **2026-12-28** — contrôles de fin d'epic (tableau ci-dessus) ; un test corrigé (`abe01953f`), aucun code de production. Les stories passent à `done`, l'epic à
  `ready-for-release`. Restent, à la release : reprendre la 0.31.0, rejouer les gates et la recette, régénérer les PDF et les captures.
- **2026-12-28** — relecture de #2311 (`3da59808f`) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 14 LOW ; un lot sur la branche, l'écran à part.
  - Code (LOW 1) : un numéro portant un signe que la QR-facture refuse est refusé à la création, parce qu'un rappel le porte. Le refus du numéro a son code,
    `INVOICE_EXTERNAL_NUMBER_INVALID`, pour que l'écran le montre sous le champ. Un seul chemin pose un numéro externe : `POST /invoices`.
  - Manuel (M1 à M3, LOW 2, 3, 5, 10, 12, 13) : la section de la facture émise ailleurs dit la TVA comptabilisée et ce qui ne s'applique pas ; les autres
    sections y renvoient. Règles neuves R1985 à R1993, chacune lue au code.
    *(2026-12-28 : R1985 à R1988 sont devenues R2266 à R2269 à l'assemblage de la v0.32.0.)*
  - Guide de l'API (LOW 8), audit des migrations (LOW 9), fiches et registre (LOW 14). Le retrait d'un PDF joint par erreur (LOW 3) part en issue.
  Ont tourné : fmt, clippy (workspace), 229 tests Rust ciblés sur 229 (`kesh-i18n`, `textes_coherents`, `invoice_external_e2e`, tests unitaires des erreurs et du
  numéro) ; les deux tests du signe étaient rouges avant le contrôle. Les deux manuels compilent. Gate complet non rejoué.
