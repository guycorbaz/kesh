# Story 84-7 : Solde de l'Epic 84

Status: done

*Epic 84 « Les décomptes TVA déposés » (TVA-4 de la conception). Fiche écrite le 2026-12-09 en mode non
interactif, sur le contenu retenu par l'orchestrateur (trois entrées de la liste des issues proposées de l'epic,
plafond du fichier d'epic § « Story de solde — plafond » : **3 issues**). Les choix sont écrits sous « Choix autonomes
et questions produit » (C-7-k, Q-7-k), à reporter au registre par l'orchestrateur. Story déjà découpée au kickoff
(C-0-6) : elle ne se découpe pas davantage. Elle part de `epic/tva-4-depots` **une fois 84-6a et 84-6b fusionnées** ;
les attentes envers les fiches sœurs sont à la section « Dépendances » et se recontrôlent à l'étape 0 (T0).*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'Epic 84 ont laissée dans leur périmètre — un interblocage dépôt ↔
écrivain du journal qui ne doit jamais finir en 500, un brouillon rectificatif rendu orphelin par la concordance
annuelle sans que rien ne le dise, un ordre de lecture d'instant qu'aucun test ne garde — et relire d'un tenant le
manuel et le contrat de l'API de l'epic**,
afin que **l'epic entre dans `main` sans dette connue dans son périmètre, avec une seule voix dans sa documentation
et ses notes de version prêtes pour la release**.

## Contexte

- **Contenu retenu** (liste des issues proposées de l'epic, entrées marquées « RETENUE PAR 84-7 ») :
  1. **Entrée 12 (P2, `bug`)** — écrivains du journal en concurrence d'un dépôt de décompte (`POST
     /vat-returns/{id}/file`). Le dépôt tient la sentinelle `companies` (rang 1 de C-0-8/C-0-13) puis attend
     l'exercice (rang 3) ; un écrivain du journal tient l'exercice (`FOR UPDATE`) puis prend, à l'`INSERT INTO
     journal_entries`, le verrou partagé de la clé étrangère `company_id` sur `companies` : cycle, InnoDB annule la
     plus légère (1213). Sans rejeu, la victime rend **500**. Constat d'origine : revue de code P1 de 84-3a, L2
     (« hors périmètre, à vérifier : validation de facture, rapprochement… non vérifié ici »).
  2. **Entrée 22 (P3, `bug`)** — concordance annuelle déposée avec un brouillon rectificatif en attente (dépôt périmé
     accusé, `blocking: period_draft_pending`) : la regel de C-0-16 (`mark_reopened_refiled_in_tx`) remet la période
     à `filed` et laisse le brouillon **orphelin** ; son dépôt rend `409 VAT_RETURN_NOT_CORRECTABLE` (`not_reopened`)
     avec un message (« rouvrez-la de nouveau ») qui ne dit pas pourquoi ; rien ne l'a dit au dépôt de la
     concordance. Constat : revue de code P1 de 84-5, L1.
  3. **Entrée 24 (P4, dette de test)** — l'instant de la réouverture lu **après** ses verrous (C-4a-16, C-0-18)
     n'est discriminé par aucun test : les horloges de test sont arrêtées, lire l'instant avant ou après les verrous
     rend la même valeur (le doc-comment du test 84-4a le dit lui-même, `vat_returns_corrections_e2e.rs:1268-1271`).
     Constat : revue de code P3 de 84-5, L2.
- **Ligne du fichier d'epic** : « dette des stories de l'epic ; manuel et `docs/api-external.md` relus d'un tenant ;
  notes de version assemblées ». Le CHANGELOG ne s'écrit pas en cours d'epic : les notes de version s'assemblent
  dans le fichier d'epic (§ « Notes de version »).
- **Aucune migration.** Aucune route neuve. Contrat de l'API : **ajouts seulement** (une notice, un champ de
  `details`, un message plus précis), aucun code retiré ni renommé.
- **Les autres entrées de la liste** restent des issues à ouvrir par le mainteneur (« on trace toujours ») ; cette
  story n'en absorbe aucune autre. La section « Issues peu coûteuses des modules touchés » du fichier d'epic reste
  sans objet (aucune liste reçue) : aucune issue prise à ce titre (C-7-9).
- **Principes appliqués** : « signaler, jamais bloquer, sauf certitude » (entrée 22 : notice au dépôt de la
  concordance, refus seulement là où il existe déjà et où il est certain) ; un décompte déposé ne se réécrit jamais
  (rien ne supprime le brouillon orphelin d'office : l'utilisateur le supprime, C-7-4).

## Acceptance Criteria

### A. Interblocage dépôt ↔ écrivain du journal (entrée 12)

1. **Inventaire fermé des écrivains du journal, écrit dans la fiche** (Dev Notes § « Inventaire des sites non
   résolus », à compléter et signer à T1). L'ensemble est celui du registre `LIB_ROUTES`
   (`crates/kesh-api/tests/audit_route_registry.rs:536`) : toute route classée `Rejouee` ou `Exemptee(…)`, plus
   tout écrivain du journal hors route (tâches de fond, MCP, `kesh-seed`). Pour **chacun**, la fiche écrit : la
   primitive d'écriture appelée, si sa transaction tient une ressource des rangs 2 à 5 de C-0-13 (`vat_years`,
   exercice, version de décompte, écriture) **avant** son verrou sur `companies` (clé étrangère de l'`INSERT`, ou
   verrou direct ; classe au § Inventaire), l'enveloppe de rejeu (fichier:ligne) et si elle **englobe l'écriture** (angle mort (iii bis) du
   registre, `audit_route_registry.rs` doc du module). Verdict par ligne : *rejoué*, *exempté (raison)*, ou
   *à envelopper*.
2. **Tout écrivain classé « à envelopper » est enveloppé** (`kesh_db::retry::retry_on_deadlock` pour une écriture
   « une fonction de dépôt », `crate::retry::retry_app_on_deadlock` pour une transaction ouverte dans le handler),
   dans le respect des règles des deux enveloppes (une tentative = une transaction neuve, fermeture `Fn`, aucune
   conversion d'erreur sqlx dans la fermeture, aucun effet de bord hors transaction ; `crates/kesh-db/src/retry.rs`
   doc de `retry_on_deadlock`, `crates/kesh-api/src/retry.rs` en-tête), et sa ligne du registre passe à
   `Rejouee`. *Relevé de la fiche (à confirmer à T1)* : aucune route n'est à envelopper — les trente-cinq routes
   `Rejouee` ont toutes un appel d'enveloppe dans leur handler (liste au § Inventaire), `reconciliation::post_accept`
   par `retry_with` (`RETRY_WITH_AUTORISE`) ; la seule `Exemptee` de `lib.rs` est `admin::full_import`. Si T1 le
   confirme, l'AC-2 se tient sans changement de code de production, et le Change Log le dit.
3. **Les routes `SansEcritureAuJournal` non rejouées qui pourraient former le même cycle** sont triées dans le même
   inventaire : une route qui, dans une transaction, verrouille une ressource **de l'ordre unique C-0-13 autre que la
   sentinelle** — `vat_years` (rang 2), un exercice (rang 3), une version de décompte (rang 4), une écriture ou ses
   lignes (rang 5), ou l'exercice et l'écriture du journal — **puis** prend un verrou sur la ligne de la société
   (clé étrangère d'un `INSERT`, ou d'un `UPDATE` qui change `company_id`, d'une ligne liée à `companies` ; ou verrou
   direct, `FOR UPDATE`, `LOCK IN SHARE MODE`, `UPDATE companies`) est un écrivain au sens de ce cycle, même sans
   écrire au journal. Un site qui prend la sentinelle **en premier** (rang 1, C-0-8) est résolu par
   construction : il se sérialise avec le dépôt au lieu de le croiser. Verdict écrit pour chacune des routes non
   rejouées du registre (liste au § Inventaire), **les routes de l'Epic 84 comprises** (création et suppression d'un
   brouillon, création d'un brouillon de concordance, pièces de 84-6a : aucune n'est `Rejouee` au registre, certaines
   sont enveloppées quand même par `retry_app_on_deadlock`) ; toute route trouvée dans ce cas est enveloppée (AC-2)
   ou, si le rejeu n'achète rien de mesurable, écrite comme angle mort assumé avec sa raison (point (iv) du
   registre).
4. **Preuve dynamique, écrivain victime (déterministe)** — test `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot`
   (fichier `crates/kesh-api/tests/vat_returns_e2e.rs`) : une transaction de test **alourdie** (lest, patron
   `transaction_lourde`) prend la sentinelle de la société (`bank_accounts::acquire_company_sentinel_lock`) ; la
   route `POST /api/v1/journal-entries` (écriture codée datée de la période d'un brouillon de dépôt) est lancée en
   tâche, prend l'exercice et est vue en attente sur l'`INSERT INTO journal_entries`
   (`kesh_db::test_fixtures::attendre_une_requete_en_cours`) ; la transaction de test appelle alors la **vraie**
   fonction de verrous du dépôt `kesh_db::repositories::vat_returns::lock_for_filing_in_tx` (rang 1 déjà tenu,
   rang 2, puis rang 3 sur l'exercice : cycle) et **doit** l'obtenir (`.expect`, sinon c'est elle la victime et le
   test ne prouve rien) ; elle annule ; la route rejoue et rend **201**. Témoin du rejeu exigé :
   l'événement `warn!` de cible `kesh_db::retry` portant `operation = "journal_entries::create_with_policy"`
   (`common::capture_rejeu`). Sans l'enveloppe (mutation M1), la route rend **500** : le test rougit.
5. **Preuve dynamique, dépôt victime (déterministe)** — test `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain`
   (même fichier) : une transaction de test alourdie tient l'exercice (même texte que l'étape « exercice » de
   `create_in_tx_inner`, `crates/kesh-db/src/repositories/journal_entries.rs:691`) ; `POST
   /api/v1/vat-returns/{id}/file` est lancé, prend la sentinelle et `vat_years`, et est vu en attente sur l'exercice
   (motif `["fiscal_years", "FOR UPDATE"]`) ; la transaction de test insère alors une écriture de la société
   (`INSERT INTO journal_entries …` : verrou partagé de la clé étrangère sur `companies`, tenue par le dépôt) et
   **doit** aboutir ; elle annule ; le dépôt rejoue et rend **200**. Témoin : `operation = "vat_returns::file"`.
   Sans l'enveloppe de `vat_returns.rs:703` (mutation M2), **500**.
6. **Le test probabiliste existant passe par la route réelle** (revue P1 de 84-3a, L3) :
   `depot_et_creation_concurrents_aboutissent_tous_deux` (`vat_returns_e2e.rs:1911`) remplace son écrivain en SQL
   brut par `POST /api/v1/journal-entries` (avec la garde de 84-2). **Les seules paires admises** (écrivain, dépôt)
   sont `(201, 409 VAT_RETURN_STALE)` — l'écriture est commise avant le dépôt, dont le recalcul la voit : le brouillon
   a été figé sans elle, et le dépôt, lancé **sans** `acknowledgeStale`, est refusé — et `(409 VAT_PERIOD_FILED,
   200)` — le dépôt a gagné, l'écrivain lit la période déposée (84-2) ; **jamais 500**, jamais `(201, 200)` (une
   écriture commise, datée de la période, ne laisse pas le brouillon déposable sans accusé) ni `(409, 409)` (C-7-2).
   Le test perd la temporisation de l'ancien écrivain, qui forçait le croisement : il ne le force plus (les AC-4 et
   AC-5 le prouvent), et son doc-comment le dit au lieu de « SQL brut ».
7. **Documentation du rejeu à jour** : le doc-comment du module `audit_route_registry.rs` (points (ii), (iii bis) et
   (vi)) nomme les deux tests neufs comme preuves dynamiques de `journal_entries::create_journal_entry` et de
   `vat_returns::file_vat_return` ; le doc-comment de `routes/vat_returns.rs` (en-tête, « ce rejeu est un moyen »)
   renvoie aux deux tests. Si l'AC-2 a changé une partition du registre, les assertions de
   `the_replay_partition_is_what_the_story_declares` sont **recomptées** depuis le tableau, jamais incrémentées.

### B. Brouillon rectificatif orphelin après une concordance (entrée 22)

8. **Notice au dépôt de la concordance.** Quand le dépôt d'une concordance annuelle (`POST /vat-returns/{id}/file`,
   `kind = annual`) regèle une version rouverte (C-0-16) qui a un **brouillon rectificatif** (`kind = correction`,
   `status = draft`, `supersedes_id` = la version regelée), la réponse porte une notice neuve
   **`CORRECTION_DRAFT_ORPHANED`**, `params: { periods: [{ period, returnId }] }` (`returnId` = le brouillon), avec
   son `message` traduit (C-4a-17). Texte (fr-CH) : « Brouillons rectificatifs devenus sans objet (périodes
   { $periods }) : la concordance a déclaré les corrections de ces périodes et les a regelées ; ces brouillons ne se
   déposent plus. Supprimez-les ; si une correction reste à faire, rouvrez la période. » La notice se range **après**
   `PERIOD_REOPENED` dans `NOTICE_CODES` (`crates/kesh-core/src/accounting/vat_annual.rs:1035`, 8 → 9). Le calcul se
   fait **dans la transaction du dépôt, après** `mark_reopened_refiled_in_tx` (les brouillons de l'année sont déjà
   verrouillés au rang 4 par `lock_for_filing_in_tx` d'un `annual`, A-1) ; aucun verrou neuf.
9. **Audit** : `vat_return.filed` de la concordance porte en plus, dans ses `details`,
   `orphaned_correction_drafts: [{ return_id, period, supersedes_id }]` (snake_case ; tableau vide s'il n'y en a
   pas), et le code `CORRECTION_DRAFT_ORPHANED` dans `notices` quand il y a lieu. Aucune action d'audit neuve
   (C-0-17).
10. **Refus clair au dépôt du brouillon orphelin.** `POST /vat-returns/{id}/file` d'un rectificatif dont la version
    remplacée a été **regelée par une concordance** (statut `filed`, `reopened_at` renseigné — seule la concordance
    fait passer `reopened → filed`, A-1 — et concordance de l'année `filed`) rend toujours `409
    VAT_RETURN_NOT_CORRECTABLE`, `reason: "not_reopened"` (contrat inchangé), avec **en plus** `details.annualReturnId`
    (l'identifiant de la concordance) et le message `error-vat-return-not-correctable-annual` : « La concordance
    annuelle { $year } a déclaré les corrections de cette période et l'a regelée : ce brouillon rectificatif ne se
    dépose plus. Supprimez-le ; si une correction reste à faire, rouvrez la période. » Hors de ce cas, message et
    `details` inchangés (`annualReturnId` absent). **Place de la détection, une seule** : dans `deposer`, juste
    **après** `lock_for_filing_in_tx` (`routes/vat_returns.rs:524`) et **avant** `controler_periode_libre_in_tx` et le
    recalcul (étape 5) : le brouillon a `supersedes_id`, sa version remplacée est parmi les versions de la période déjà
    verrouillées (rang 4) et lues par `list_by_year_on` sur la transaction, la concordance de l'année par
    `depots_tva::concordance_deposee_in_tx` (`services/depots_tva.rs:1595`) ; aucun verrou neuf. Le `map_err` de
    `mark_filed_in_tx` (`:575-586`) est synchrone et ne peut pas lire la base : il n'est pas le lieu de la
    détection, et reste le repli (état non orphelin, message inchangé). Motif de la place : un brouillon orphelin
    dont le grand livre a bougé rendrait sinon `VAT_RETURN_STALE` (étape 5, accusable) **avant** d'atteindre
    `not_reopened` — l'utilisateur accuserait l'écart pour rien (C-7-3). Le variant `AppError::VatReturnNotCorrectable`
    gagne un champ optionnel `annual: Option<(i64, i16)>` (identifiant et année de la concordance ; l'année est
    l'argument `{ $year }` du message, rendu par `t_args`) ; ses deux sites de construction
    (`routes/vat_returns.rs:579` et `:917`) passent `None` hors de ce cas.
11. **Le brouillon orphelin reste supprimable** (`DELETE /vat-returns/{id}`, `204`, audit `vat_return.draft_deleted`
    inchangé) ; Kesh ne le supprime pas d'office (C-7-4). Après suppression, la période peut être rouverte puis
    corrigée comme toute période (C-0-12) : test de bout en bout. Rouvrir la période **sans** supprimer le brouillon
    le rend de nouveau déposable (sa version remplacée repasse `reopened`) : la notice dit « rouvrez la période » pour
    ce cas, et le test le vérifie : dernière étape du volet « brouillon à jour » de
    `le_brouillon_orphelin_se_refuse_en_nommant_la_concordance` (après le refus, réouverture de la version regelée
    `200`, puis dépôt du brouillon `200`).
12. **Écran** : la notice s'affiche à la réponse du dépôt de la concordance comme les autres
    (`VAT_RETURN_NOTICE_CODES`, `frontend/src/lib/features/vat-returns/vat-returns-labels.ts:60`, + libellé dans
    `vatReturnNoticeLabel`, clé `vat-returns-notice-correction-draft-orphaned`) ; `vatReturnNoticeAction` rend,
    s'il n'y a qu'**un** brouillon, un lien vers lui (`returnId`, même forme que `ANNUAL_RECONCILIATION_FILED`,
    `:172-179`), et aucun lien s'il y en a plusieurs (C-7-5). Le refus de l'AC-10 garde l'action actuelle de
    `correctionRefusalAction` (`vat-returns-correction.ts:112`, `reload`) et affiche le message du serveur.
13. **Captures d'écran** (thème clair, base de démonstration, hors dépôt sous
    `kesh-gate-logs/epic-tva/epic-84/e847/`) : (a) la notice au dépôt de la concordance, avec son lien ; (b) le refus
    au dépôt du brouillon orphelin ; jointes au Dev Agent Record et au prompt de la revue de code.

### C. L'instant de la réouverture lu après ses verrous (entrée 24)

14. **Horloge réglable de test** : `HorlogeReglable` dans `crates/kesh-api/tests/common/horloge.rs` (instant partagé
    sous `Arc<Mutex<DateTime<Utc>>>`, `regler(instant)`, implémente `kesh_core::horloge::Horloge`) et un montage qui
    l'accepte : `common::tva::etat_avec_horloge(pool, Arc<dyn Horloge>)` et `setup_avec_horloge(pool, Arc<dyn
    Horloge>)` (`setup_a` monte lui-même son serveur par `servir(etat(…))`, `tests/common/tva.rs:124-135` : le montage
    à horloge réglable doit donc être un second point d'entrée), dont `etat(pool, Some(instant))` et
    `setup_a(pool, Some(instant))` deviennent des cas particuliers à `HorlogeFixe` (avec `None`, l'horloge par défaut
    de `AppState::new_for_tests`, comme aujourd'hui) — contrat et appelants inchangés, DRY (C-7-6). Aucun code de production ne la connaît (garde
    `date_du_jour_garde.rs` inchangée et verte).
15. **Test discriminant** `la_reouverture_lit_l_instant_apres_ses_verrous` (`vat_returns_corrections_e2e.rs`) :
    serveur à `HorlogeReglable` sur T1 ; une transaction de test tient la sentinelle de la société ; `POST
    /vat-returns/{id}/reopen` est lancé et vu en attente sur `companies … FOR UPDATE` ; le test règle l'horloge sur
    **T2 = T1 + 1 h**, puis valide sa transaction ; la réouverture rend 200 et `reopened_at = T2` (milliseconde).
    Sous la mutation M5 (« instant lu avant les verrous » : `state.horloge.maintenant()` lu avant `begin` dans
    `rouvrir`, `routes/vat_returns.rs:779-810`), `reopened_at = T1` : le test rougit. Sans concordance déposée (la
    borne `filed_at + 1 ms` de C-4a-16 ne s'applique pas) — elle reste tenue par le test existant
    `la_reouverture_lit_la_concordance_et_l_instant_apres_les_verrous`, dont le doc-comment est mis à jour (« l'ordre
    de la lecture de l'instant est gardé par `la_reouverture_lit_l_instant_apres_ses_verrous` »).
16. *Recommandé, non exigé* (C-7-7) : le même test pour l'instant du dépôt (`filed_at`, `routes/vat_returns.rs:564`,
    C-0-18) si son coût est celui d'une variante (même montage, même horloge) ; sinon, une ligne au Change Log.

### D. Documentation, notes de version, transverses

17. **Manuel FR relu d'un tenant contre le code de l'epic** (`.tex` seulement, aucun PDF) :
    `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` § `sec:decompte-tva` à `sec:concordance-tva`
    (lignes 521 à 700 au relevé, plus la section des pièces de 84-6b), les mentions de l'epic dans
    `ecritures-comptables.tex` (cause « décompte déposé »), `administration/securite.tex` (rôles, routes),
    `administration/sauvegarde-et-restauration.tex` (pièces au `.keshbackup`, 84-6a) et
    `administration/conformite-legale-suisse.tex` (conservation). Une seule voix : mêmes noms d'écrans et de boutons
    que l'interface (lus dans les catalogues fr-CH), mêmes codes de refus que `errors.rs`, aucune phrase d'une story
    contredite par une autre ; la notice et le refus de l'AC-8 / AC-10 y sont écrits (sous-section de la
    concordance). Chaque écart corrigé est listé au Change Log (fichier, phrase avant/après en une ligne).
18. **`docs/api-external.md` relu d'un tenant** (ligne de tableau `:247`, § « Les décomptes déposés » `:2639` et
    suivants, table des codes `:3077-3086`, et la section des pièces de 84-6a) contre `lib.rs` (routes et rôles),
    `errors.rs` (codes, `details`) et les sérialisations : chaque route de l'epic, son rôle, ses refus et ses
    notices ; la notice `CORRECTION_DRAFT_ORPHANED` et `details.annualReturnId` de `VAT_RETURN_NOT_CORRECTABLE`
    ajoutés (mention « depuis la release de l'Epic 84 »). Écarts listés au Change Log.
19. **Notes de version de l'epic assemblées** dans `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`
    § « Notes de version », depuis les sections « Notes de version » des dix fiches (84-1 `:695`, 84-2 `:786`, 84-3a
    `:832`, 84-3b `:619`, 84-4a `:775`, 84-4b `:708`, 84-5 `:1109`, 84-6a `:450`, 84-6b `:446`, et celle-ci), dédoublonnées,
    en une seule voix, rangées *Ajouté / Modifié / Corrigé / Sécurité* ; en tête, les trois avertissements déjà
    posés par le fichier d'epic (sauvegarde avant la mise à jour — migration ; changement de contrat de l'API ;
    type 3 du XML servi). Le `CHANGELOG.md` n'est **pas** écrit.
20. **i18n, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) : clés neuves
    `vat-return-notice-correction-draft-orphaned` (serveur), `error-vat-return-not-correctable-annual` (serveur),
    `vat-returns-notice-correction-draft-orphaned` et, si l'AC-12 rend un lien, `vat-returns-notice-draft-link`
    (écran) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** par la garde, non additionné ;
    la garde de parité des catalogues verte.
21. **RBAC, multi-société, audit** : aucune route neuve ; les routes touchées gardent leurs rôles (dépôt : Comptable
    et Administrateur ; réouverture : Administrateur, fermée aux clés) et la société de la session. Les tests de
    l'AC-8 et de l'AC-10 posent en plus une concordance et un brouillon dans une **seconde société** et vérifient
    qu'ils n'apparaissent ni dans la notice ni dans `details` (C-7-8).

## Tasks / Subtasks

- [x] **T0 — Étape 0 : dépendances lues au code** (§ Dépendances, D-1 à D-7), lignes citées au Change Log ; arrêt et
  « À reprendre de 84-x » si l'une manque.
- [x] **T1 — Inventaire (AC-1, AC-3)** : compléter et signer la table du § Inventaire (une ligne par écrivain, verdict
  et preuve lue au code) ; reprendre la liste des routes non rejouées ; consigner le résultat au Change Log.
- [x] **T2 — Tests d'abord (AC-4, AC-5, AC-6)** : extraire `transaction_lourde` dans `tests/common/interblocage.rs`
  (C-7-1) et la réemployer dans `rejeu_interblocage_e2e.rs` ; écrire les deux tests déterministes et la refonte du
  test probabiliste ; faire tourner les mutations M1 et M2 (rouges), puis rétablir.
- [x] **T3 — Envelopper (AC-2)** ce que T1 aura classé « à envelopper » (attendu : rien) ; registre et partitions
  recomptés ; doc-comments (AC-7).
- [x] **T4 — Tests d'abord (AC-8 à AC-11)** dans `vat_annual_e2e.rs` (à partir de
  `le_depot_perime_par_une_ligne_et_par_un_brouillon`, `:988`) : notice, audit, refus, suppression, réouverture de
  bout en bout, seconde société.
- [x] **T5 — Notice** : `NOTICE_CORRECTION_DRAFT_ORPHANED` dans `kesh-core` (`vat_annual.rs`, champ de
  `FaitsDesNotices`, fonction pure `notices`, tests unitaires purs de rang et de paramètres ; les tests existants qui comptent sur `NOTICE_CODES` suivent :
  `vat_annual_tests.rs:1301-1336`, `les_notices_dans_l_ordre` (assertion `codes == NOTICE_CODES` et `n[1]`, désormais la notice neuve),
  `concordance_annuelle.rs:933-948` (une phrase par code)) ; calcul des brouillons
  orphelins dans `notices_du_depot_in_tx` (`services/concordance_annuelle.rs:566`) ou à son appel
  (`routes/vat_returns.rs:629`) ; `details` d'audit ; traduction (`notice_traduite`) ; les autres appelants de
  `notices_de_la_concordance` (`:562`, `:751`) ne changent pas (le champ neuf reste vide hors du dépôt).
- [x] **T6 — Refus** : `details.annualReturnId` (champ optionnel de `AppError::VatReturnNotCorrectable`,
  `errors.rs:1166-1176`, mapping `:5397-5415`) et message `error-vat-return-not-correctable-annual` ; tests de
  `errors.rs` mis à jour.
- [x] **T7 — Écran (AC-12)** : code, libellé, lien ; tests Vitest (`vat-returns-labels.test.ts` : liste des codes,
  libellé, lien à un brouillon, aucun lien à deux) ; E2E : une étape ajoutée à
  `frontend/tests/e2e/vat-annual-reconciliation.spec.ts` si son montage le permet à faible coût (sinon Vitest + test
  Rust suffisent, écrit au Change Log, C-7-10) ; captures (AC-13).
- [x] **T8 — Horloge réglable et test (AC-14 à AC-16)**, mutation M5 rouge puis rétablie.
- [x] **T9 — i18n quatre locales (AC-20)**, `sitesTotal` recompté.
- [x] **T10 — Manuel FR et `docs/api-external.md` (AC-17, AC-18)**, écarts listés.
- [x] **T11 — Notes de version (AC-19)** dans le fichier d'epic.
- [x] **T12 — Gates** au dernier commit de code : nextest complète (`nextest.sh 7 final`, place 1), gate frontend
  (`front.sh 7 final`), E2E partiel des specs touchées (`e2e.sh`) ; chiffres déclarés tels qu'ils ont tourné.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

| Test | Fichier | Rougit sans |
|---|---|---|
| `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot` | `crates/kesh-api/tests/vat_returns_e2e.rs` | l'enveloppe de `POST /journal-entries` (M1) |
| `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` | même fichier | l'enveloppe de `vat_returns::file` (M2) |
| `depot_et_creation_concurrents_aboutissent_tous_deux` (refondu) | même fichier | — (garde d'absence de 500 par la route réelle ; ne prétend pas discriminer) |
| `concordance_signale_le_brouillon_rectificatif_orphelin` | `crates/kesh-api/tests/vat_annual_e2e.rs` | la notice (M3) ; le champ d'audit |
| `le_brouillon_orphelin_se_refuse_en_nommant_la_concordance` (deux volets, **ordre commun** : montage `annee_avec_t2_corrige` (`vat_annual_e2e.rs:282` : T1 à T4 déposés, T2 rouvert, puis une vente codée saisie dans le T2 — sans elle, le delta est nul et la création de la concordance est refusée en `VAT_ANNUAL_RECONCILIATION_NOT_READY` (`no_difference`, `services/concordance_annuelle.rs:510-515`)) ; la concordance annuelle est créée **avant** le brouillon rectificatif — créée après, elle est refusée en `VAT_ANNUAL_RECONCILIATION_NOT_READY` (`period_draft_pending`, `services/concordance_annuelle.rs:497-511`) ; **dans les deux volets** le dépôt de la concordance se fait avec `acknowledgeIrreversible: true` **et** `acknowledgeStale: true` (`routes/vat_returns.rs:543`, `:557`) : le brouillon en attente est à lui seul un écart (`blocking: period_draft_pending`, `est_vide` faux, C-5-8, `vat_annual_e2e.rs:988`), sans eux le dépôt est refusé (`VatAnnualIrreversible` ou `VAT_RETURN_STALE`) avant la regel et ni la notice ni le refus ne sont atteints ; volet 1, brouillon à jour — puis réouverture sans suppression et dépôt `200` (AC-11) ; volet 2, brouillon rendu périmé par une écriture codée datée de la période, saisie **après** la création du brouillon, **avant** le dépôt de la concordance, période encore rouverte (C-0-20 : écart accusable, le réglage de l'année n'a pas changé) ; après la regel, le gel de 84-2 refuserait une écriture dans la période (`VAT_PERIOD_FILED`) ; le refus du brouillon reste `not_reopened`, non `VAT_RETURN_STALE`) | même fichier | `annualReturnId` et le message (M4) ; la détection avant le recalcul |
| `le_brouillon_orphelin_se_supprime_puis_la_periode_se_corrige` | même fichier | — (bout en bout : suppression `204`, réouverture `200`, nouveau rectificatif `201`, dépôt `200`) |
| volet seconde société dans les deux tests de l'AC-8 / AC-10 | même fichier | un filtre `company_id` absent |
| `notices_rangent_le_brouillon_orphelin_apres_les_periodes_rouvertes` (pur) | `crates/kesh-core/src/accounting/vat_annual.rs` (tests) | le rang de `NOTICE_CODES` |
| `la_reouverture_lit_l_instant_apres_ses_verrous` | `crates/kesh-api/tests/vat_returns_corrections_e2e.rs` | la lecture après verrous (M5) |
| Vitest : code, libellé, lien | `frontend/src/lib/features/vat-returns/vat-returns-labels.test.ts` | le code dans `VAT_RETURN_NOTICE_CODES`, le bras du libellé, le lien |

## Mutations prescrites (chacune rougit au moins un test nommé, relevé au Change Log)

- **M1** — retirer `retry_on_deadlock` de `create_journal_entry` (`routes/journal_entries.rs:1267`, appel direct) →
  `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot` rouge (500).
- **M2** — retirer `retry_app_on_deadlock` de `file_vat_return` (`routes/vat_returns.rs:703`) →
  `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` rouge (500).
- **M3** — ne pas calculer les brouillons orphelins (liste vide) → `concordance_signale_le_brouillon_rectificatif_orphelin`
  rouge.
- **M4** — ne pas renseigner `annualReturnId` (ou garder l'ancien message) →
  `le_brouillon_orphelin_se_refuse_en_nommant_la_concordance` rouge.
- **M5** — lire `state.horloge.maintenant()` avant `begin` dans `rouvrir` → `la_reouverture_lit_l_instant_apres_ses_verrous`
  rouge.

## Dev Notes

### État du code lu (worktree `e84-epic`, branche `epic/tva-4-depots`, tête `a4ae2d9c5`, 84-5 fusionnée ; 84-6a et 84-6b non encore fusionnées)

- **Rejeu** : `kesh_db::retry::retry_on_deadlock` (`crates/kesh-db/src/retry.rs:152`), `retry_on_deadlock_with`
  (`:164`) ; enveloppe `AppError` `retry_app_on_deadlock` (`crates/kesh-api/src/retry.rs:40`). Le module
  `kesh_db::retry` documente le cycle exercice ↔ compte et renvoie au registre des routes pour l'inventaire.
- **Registre** : `enum Rejeu { Rejouee, SansEcritureAuJournal, Exemptee }` (`audit_route_registry.rs:515`),
  `LIB_ROUTES` (`:536`), volets (c) et (c bis) (enveloppe dans le corps du handler ; `retry_with` réservé à
  `post_accept`). Le point (vi) (`:173-185`) décrit déjà le rejeu du dépôt comme « un moyen, non une défense ».
  Le point (iv) est l'angle mort « route `SansEcritureAuJournal` victime d'un cycle avec un écrivain » — c'est
  exactement la classe de l'AC-3.
- **Le cycle** : écrivain — `create_in_tx_inner` verrouille l'exercice (`crates/kesh-db/src/repositories/journal_entries.rs:691`,
  `SELECT … FROM fiscal_years WHERE id = ? AND company_id = ? FOR UPDATE`), lit les faits du gel de 84-2 (lecture
  verrouillante de `vat_returns`, C-0-8 annoté), puis `INSERT INTO journal_entries` (`:1006`/`:1023`, clé étrangère
  `company_id`) ; le doc-comment de `update` (`:2590-2630`) liste déjà le cycle « exercice ↔ `companies` ». Dépôt —
  `lock_for_filing_in_tx` (`crates/kesh-db/src/repositories/vat_returns.rs:433`) : sentinelle (`sentinelle_et_localisation`,
  `:130`), puis `verrouiller_rangs_2_a_4` (`:159`) : `vat_years` `FOR UPDATE`, exercices qui chevauchent la période
  `FOR UPDATE` (`:176-185`), versions.
- **Écrivains enveloppés (relevé)** : `routes/journal_entries.rs:779` (contre-passation), `:1267` (création),
  `:1847` (conversion), `:1916` (`PUT`), `:2135` (attributs de ligne), `:2183` (`DELETE`) ; `routes/invoices.rs:1031`
  (validation), `:1082`, `:1367` (règlement), `:1446`, `:1520`, `:1658` ; `routes/supplier_invoices.rs:932` à
  `:1064` ; `routes/credit_notes.rs:223` ; `routes/payment_batches.rs:429` (confirmation) ; `routes/reconciliation.rs:5847`
  (manuel), `:6344` (éclatement), `:6839` (annulation), `post_accept` par `retry_with` ; `routes/paypal.rs:53`,
  `wise.rs:773`, `stripe.rs:553` ; `routes/letterings.rs:215`, `:275` ; `routes/opening_balances.rs:505`, `:688` ;
  `routes/bank_accounts.rs:1447`, `:1716` ; `routes/vat_recoding.rs:622`, `:995` ; `routes/fx_revaluation.rs:235` ;
  `routes/fiscal_years.rs:525` (clôture), `:586` (réouverture d'exercice). Primitives de production qui écrivent au
  journal, toutes atteintes depuis ces handlers : `journal_entries::create_in_tx` / `create` / `create_with_policy`
  / `create_opening_entry` / `reverse*`, appelées par `invoices.rs:2596`, `invoice_settlements_write.rs:421`, `:805`,
  `:1202`, `supplier_invoices.rs:2306`, `:2719`, `:3226`, `:3550`, `credit_notes.rs:799`, `fx_revaluation.rs:943`,
  `journal_entry_conversions.rs:628`, `:751`, `reconciliation_cancel.rs:973`, `grouped_settlements.rs:2024`, `:2217`,
  `vat_recoding.rs:1998` à `:2500`, `accounts.rs` (tests seulement), `routes/reconciliation.rs:3447` à `:6471`,
  `routes/provider_accept.rs:1892`, `routes/wise.rs:1202`. Hors routes : `kesh-seed/src/pieges.rs:527` (démo, rejeu
  propre à `kesh-seed`, `is_seed_retryable`) ; le serveur MCP n'écrit pas dans les livres ; `exchange_rates/recuperation.rs`
  n'écrit pas au journal et est enveloppé.
- **Dépôt d'une concordance** : `routes/vat_returns.rs:620-655` — `mark_reopened_refiled_in_tx` (`kesh-db
  vat_returns.rs:635`), puis `notices_du_depot_in_tx` (`services/concordance_annuelle.rs:566`), puis les `details`
  d'audit (`refiled_return_ids`). Notices de la concordance : `kesh-core/src/accounting/vat_annual.rs:1025-1035`
  (`NOTICE_CODES`, 8), `FaitsDesNotices` (`:1064`), `notices` (`:1098`, pure, « signaler, jamais bloquer »).
- **Refus d'un rectificatif** : `mark_filed_in_tx` rend `RefusDecompte::NonCorrigeable { status, kind, revision }`,
  mappé en `AppError::VatReturnNotCorrectable { reason: "not_reopened", … }` (`routes/vat_returns.rs:575-586`) ;
  variante `errors.rs:1166-1176`, réponse `:5397-5415` (clé `error-vat-return-not-correctable`).
- **Réouverture** : `rouvrir` (`routes/vat_returns.rs:779-830`) : `begin`, `lock_for_update_in_tx`, refus, version,
  `concordance_deposee_in_tx`, puis `instant_de_reouverture(state.horloge.maintenant().naive_utc(), …)` (`:807-810`),
  fonction pure `services/depots_tva.rs:1704-1717`. Horloges de test : `HorlogeFixe` seulement
  (`kesh-core/src/horloge.rs:45`), posée par `common::horloge::avec_horloge` ; montage `common::tva::etat` (`:107`).
- **Écran** : `VAT_RETURN_NOTICE_CODES` (`vat-returns-labels.ts:60`), `vatReturnNoticeLabel`, `vatReturnNoticeAction`
  (`:163`) ; `correctionRefusalAction` (`vat-returns-correction.ts:112`).
- **Tests existants à réemployer** : patron « route victime » (`rejeu_interblocage_e2e.rs:1-25`, `transaction_lourde`
  `:218`, `requete_en_tache` `:237`) ; `common::capture_rejeu` ; `attendre_une_requete_en_cours` ; dans
  `vat_returns_e2e.rs`, `la_vue_du_recalcul_s_ouvre_apres_les_verrous` (`:1136`) et le test probabiliste (`:1911`) ;
  `vat_annual_e2e.rs:988` (scénario du brouillon accusé) ; `vat_returns_corrections_e2e.rs:1272` (réouverture sous
  sentinelle).

### Ce qui doit être préservé

- L'ordre unique des verrous (C-0-8, C-0-13) : aucun verrou neuf, aucun déplacement (la notice et le refus lisent
  sous les verrous déjà pris).
- Le contrat de l'API : `VAT_RETURN_NOT_CORRECTABLE` garde `reason: "not_reopened"` et ses champs ; les notices
  existantes gardent leur ordre ; `PERIOD_REOPENED` reste la première notice de la concordance.
- Les tests de 84-3a, 84-4a, 84-5 verts sans changement d'assertion, sauf le test probabiliste refondu (AC-6), les assertions de rang de `NOTICE_CODES` (T5) et la
  liste de `NOTICE_CODES` (8 → 9) et de `VAT_RETURN_NOTICE_CODES`.
- Les règles des enveloppes de rejeu (aucun effet de bord dans la fermeture : la notice et l'audit sont dans la
  transaction).

### Inventaire des sites non résolus (AC-1, AC-3 — à compléter et signer à T1)

**Classe** : « une transaction qui tient une ressource des rangs 2 à 5 (`vat_years`, exercice, version de décompte,
écriture) sans avoir pris la sentinelle d'abord, **puis** prend un verrou sur la ligne de la société — par la clé
étrangère d'un `INSERT` (ou d'un `UPDATE` qui change `company_id`) d'une ligne liée à `companies`, ou directement
(`SELECT … FROM companies … FOR UPDATE` / `LOCK IN SHARE MODE`, `UPDATE companies`) —, en concurrence d'un dépôt qui
tient `companies` puis attend une ressource des rangs 2 à 5, ne rend jamais 500 ». Un site est **résolu** s'il est
enveloppé d'un rejeu qui englobe l'écriture, ou s'il ne peut pas former le cycle (il prend la sentinelle, ou un
verrou sur `companies`, **avant** toute ressource des rangs 2 à 5, ou il ne tient aucune ressource des rangs 2 à 5
avant son verrou sur `companies`), ou s'il est un angle mort écrit.

| Ensemble | Sites | Relevé de la fiche (à confirmer) |
|---|---|---|
| Routes `Rejouee` (35) | `audit_route_registry.rs:650-880` | toutes enveloppées dans le corps (volet (c)) ; **à vérifier ligne à ligne** que l'enveloppe englobe l'écriture (angle mort (iii bis)) |
| `Exemptee` de `lib.rs` | `admin::full_import` | exempté (restauration, geste exclusif) — garder |
| `Exemptee` des routes de test | `/seed`, `/reset` | jamais montées en production |
| `SansEcritureAuJournal` non rejouées | *(liste exacte : les entrées du registre dont le handler n'appelle aucune enveloppe — à extraire par T1 depuis le registre et les handlers)*, en particulier : `bank_imports::create`, `bank_statements_manual::create`, `paypal_imports::create`, `wise_imports::create`, `stripe_imports::create`, `*_downloads::create`, `reconciliation::post_reject`, `post_unreject_transaction`, `payment_batches::cancel_payment_batch`, `imported_supplier_invoices::post_inbox_import`, `discard_import`, `invoice_pdf::refreeze_invoice_pdf`, `dunning_reminders::*`, `vat::*`, `vat_settings::*`, `vat_codes::*` (sauf `delete`), `projects::*`, `contacts::*` | attendu : aucune ne tient une ressource des rangs 2 à 5 avant son verrou sur `companies` ; `vat::*` et `vat_settings::*` prennent la sentinelle **en premier** (`routes/vat.rs:329`, `vat_settings.rs:662`), même ordre que le dépôt, sans cycle |
| Routes de l'Epic 84, non `Rejouee` au registre (`SansEcritureAuJournal`) | `vat_returns::create_vat_return` (brouillon initial, rectificatif de période, brouillon de concordance), `delete_vat_return`, les pièces de 84-6a (`POST /{id}/documents`) ; **enveloppées quand même** : `file_vat_return` (`routes/vat_returns.rs:703`), `reopen_vat_return` (`:889`), `create_vat_return_correction` (`:981`) | sentinelle **d'abord** (C-0-8) partout : suppression, réouverture, rectificatif par `lock_for_update_in_tx` (rangs 1, 2 et 4 ; `delete_draft_in_tx`, `kesh-db vat_returns.rs:393`) ; création d'un brouillon par `acquire_company_sentinel_lock` en tête de `creer_brouillon_in_tx` (`services/depots_tva.rs:1220`) puis `create_draft_in_tx` (`kesh-db vat_returns.rs:290-291`) ; création d'une concordance par `acquire_company_sentinel_lock` (`services/concordance_annuelle.rs:535`) ; dépôt par `lock_for_filing_in_tx` (rangs 1 à 5) — sérialisés avec le dépôt, sans cycle ; la création lit le grand livre sans verrou ; pièces enveloppées par 84-6a (C-6a-16) — **à lire au code fusionné, ligne citée** |
| Écrivains hors route | `kesh-seed` (`onboarding::seed_demo`, `reset`) ; tâches de fond (`auto_backup.rs`, `exchange_rates/recuperation.rs`) ; serveur MCP | `kesh-seed` rejoué (`is_seed_retryable`) ; les tâches de fond n'écrivent pas au journal ; MCP sans écriture dans les livres |

Tout site trouvé non résolu est soit enveloppé (AC-2), soit écrit ici comme angle mort avec sa raison et
l'issue qui le suit (« on trace toujours » — l'issue est proposée à l'orchestrateur, jamais ouverte par l'agent).

#### Relevé de T1 (signé au développement, 2026-12-10)

Relevé au code de la branche `story/84-7-solde` (tête `c0d86b1ee` : 84-6a, 84-6b et la release v0.26.0 fusionnées),
par relevé de tous les `FOR UPDATE` / `LOCK IN SHARE MODE` hors `mod tests` (175 sites, 49 sur les tables des rangs 2
à 5), de toutes les écritures sur ces tables (36 sites) et remontée de leurs appelants jusqu'aux handlers, puis
relecture des chemins. Le détail, ligne par ligne (fichier:ligne de l'enveloppe, de l'ouverture et du commit de chaque
transaction), est au journal de la story : `kesh-gate-logs/epic-tva/epic-84/84-7/inventaire-t1.md` (hors dépôt).

| Ensemble | Résultat | Verdict |
|---|---|---|
| Routes `Rejouee` | **36**, non 35 (la fiche ; l'assertion du registre dit « trente-six », `audit_route_registry.rs:1745`) | toutes *rejouées* : l'enveloppe est dans le corps du handler et sa fermeture ouvre et commite la transaction qui écrit au journal (aucune transaction empruntée hors d'elle) — p. ex. `routes/journal_entries.rs:1267` → `kesh-db journal_entries.rs:464-469` ; `reconciliation::post_accept` par `retry_with` (`reconciliation.rs:2174`, `RETRY_WITH_AUTORISE`). Aucune à envelopper : **l'AC-2 se tient sans changement de code de production** |
| `Exemptee` | `admin::full_import` (`lib.rs`), `/seed`, `/reset` (routes de test) | *exempté* — inchangé |
| `SansEcritureAuJournal` (155 de `LIB_ROUTES` + 3 de test) | celles qui tiennent une ressource des rangs 2 à 5 : `vat_returns::*` et les pièces (sentinelle d'abord, `kesh-db vat_returns.rs:136` ou `services/depots_tva.rs:1224`, `concordance_annuelle.rs:535` ; dépôt, réouverture, rectificatif et pièces en plus enveloppés, `routes/vat_returns.rs:703`, `:889`, `:981`, `vat_return_documents.rs:437`) ; `vat::*`, `vat_codes::install_swiss_set`, `vat_settings::*` (sentinelle d'abord : `vat.rs:329`, `:405`, `:494`, `kesh-db vat_codes.rs:570`, `vat_settings.rs:662` à `:937`) ; `fiscal_years::*` (enveloppées, `fiscal_years.rs:308`, `:343`, `:441`, `:525`, `:586` — `update_rate_kinds` a exactement la forme du cycle, l'enveloppe la résout) ; `companies::update_currency_settings` (`companies` d'abord, `kesh-db companies.rs:1037`, et enveloppée) ; `accounts::*` (`companies` d'abord par `lock_company_currency_in_tx` ; ne verrouillent que `journal_entry_lines`, que le dépôt ne prend pas) ; `onboarding::finalize`, `reset` (sentinelle et rejeu) ; `reconciliation::post_link_*` (enveloppées, `:7387`, `:7699`) | toutes *résolues* (sentinelle d'abord, ou enveloppe) |
| | toutes les autres (administration, fiches, réglages de facturation et de relance, banque et imports, `post_reject`, `post_unreject_transaction`, `cancel_payment_batch`, `invoice_pdf`, `dunning_reminders`, `projects`, `contacts`, `PUT /companies/current/ide`, `vat_codes` hors installation…) | *aucune ressource des rangs 2 à 5* : pas de cycle possible |
| Écrivains hors route | `auto_backup` (instantané de lecture, `_kesh_backup_schedule` seul), `exchange_rates/recuperation` (lecture non verrouillante, enveloppée), serveur MCP (aucune écriture dans les livres ; `mcp_prompts` prend `companies` d'abord), `kesh-seed::reset_demo` (sentinelle et `is_seed_retryable`) | résolus |
| | **`kesh-seed::seed_demo` → `fiscal_years::create_for_seed`** (`kesh-db fiscal_years.rs:476-505`, appelé `kesh-seed/src/lib.rs:295`) : `fiscal_years` `FOR UPDATE` puis verrou partagé sur `companies` (`INSERT … SELECT … FROM companies`, `:1764`), sans sentinelle ni rejeu | **angle mort assumé** : la route n'est servie qu'à l'étape 2 de l'onboarding (`routes/onboarding.rs:259`), quand la société n'a ni exercice ni décompte — aucun dépôt de la même société ne peut la croiser. Issue proposée (P4, dette) |

Non vérifié (écrit comme tel) : la prise réelle d'une ressource des rangs 2 à 5 par les brouillons de factures client
et fournisseur (routes enveloppées de toute façon) ; `kesh-seed/src/pieges.rs` (derrière la feature `pieges`).
Signé : agent de développement de 84-7.

### Sécurité, RBAC, multi-société

Aucune route neuve, aucun rôle changé. La notice et le refus lisent des décomptes de la société de la session
(`company_id` dans chaque requête) ; les tests de l'AC-21 le prouvent. Aucun texte ne nomme une personne ni une
entreprise.

### Pas de dérogation à la règle de splitting

Modules touchés : `kesh-core` (notice pure), `kesh-api` (route du dépôt, erreurs, tests), `kesh-i18n` (catalogues),
`frontend` (libellé, lien), documentation (`docs/`, fichier d'epic). Cinq modules au plus, aucun changement de règle
métier au-delà d'une notice et d'un message ; `kesh-db` n'est pas modifié (la nextest complète reste exigée au
dernier commit de code, comme pour toute story).

### Project Structure Notes

- Aucune migration, aucun fichier sous `crates/kesh-db/migrations/` ; aucun PDF de manuel ; aucun `CHANGELOG.md`.
- `tests/common/interblocage.rs` neuf (C-7-1) ; `HorlogeReglable` dans `tests/common/horloge.rs` (existant).

### References

- Conception : § 0 (signaler, jamais bloquer), § 4 (concordance), § 6.1-6.2, § 11 risque 5.
- Registre : C-0-8, C-0-13, C-0-16, C-0-17, C-0-18, C-4a-16, C-4a-17, A-1, A-7, A-12.
- `CLAUDE.md` § Review Iteration Rule (« Inventorier les sites non résolus »), § Test Locally First (gate ciblé, gate
  complet), § Priorités des défauts (« on trace toujours »).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 84-3a | `lock_for_filing_in_tx(tx, company_id, id, expected_version)` public dans `kesh_db::repositories::vat_returns`, rangs 1 à 5 dans l'ordre C-0-13 (sentinelle, `vat_years`, exercices `FOR UPDATE`, versions) — appelée telle quelle (avec la `version` du brouillon) par le test de l'AC-4 ; `file_vat_return` enveloppé `retry_app_on_deadlock("vat_returns::file", …)` (`routes/vat_returns.rs:703`) ; instant `filed_at` lu après les verrous (`:564`) ; test `depot_et_creation_concurrents_aboutissent_tous_deux` présent (`vat_returns_e2e.rs:1911`). |
| **D-2** | 84-2 | La garde du gel sur `POST /journal-entries` : `409 VAT_PERIOD_FILED` pour une ligne codée datée d'une période déposée (issue admise de l'AC-6) ; lecture verrouillante des faits du gel **après** l'exercice (C-0-13) — c'est ce qui place l'attente de l'écrivain sur l'`INSERT` et non sur `vat_returns` dans l'AC-4 (si T0 lit autre chose, adapter le motif d'attente, non la règle). |
| **D-3** | 84-4a | `rouvrir` lit l'instant après `lock_for_update_in_tx` (`routes/vat_returns.rs:807-810`) ; `instant_de_reouverture` pure (`services/depots_tva.rs:1704`) ; `VatReturnNotCorrectable` réemployé à la création d'un rectificatif (A-12) — l'AC-10 ne change que le dépôt ; notices traduites `{ code, params, message }` (C-4a-17). |
| **D-4** | 84-5 | `mark_reopened_refiled_in_tx` rend les versions regelées (`kesh-db vat_returns.rs:635`) ; `lock_for_filing_in_tx` d'un `annual` verrouille au rang 4 **toutes** les versions de l'année, brouillons rectificatifs compris (A-1) ; `notices_du_depot_in_tx` (`concordance_annuelle.rs:566`) ; `NOTICE_CODES` de `vat_annual.rs` à 8 ; le dépôt périmé accusé avec `blocking: period_draft_pending` passe (C-5-8, `vat_annual_e2e.rs:988`) ; tests de concurrence `concurrence_*` (`vat_annual_e2e.rs:1487-1617`) verts. |
| **D-5** | 84-4b, 84-5 (écran) | `VAT_RETURN_NOTICE_CODES` à six codes (A-7), `vatReturnNoticeLabel`, `vatReturnNoticeAction` avec le lien de `ANNUAL_RECONCILIATION_FILED` ; repli générique pour un code inconnu ; `correctionRefusalAction` (`VAT_RETURN_NOT_CORRECTABLE` → `reload`) ; la réponse du dépôt d'une concordance affiche ses notices (84-5 AC-21). |
| **D-6** | 84-6a | **Fusionnée avant le début de cette story.** Section des pièces de `docs/api-external.md` et du manuel d'administration (sauvegarde) écrites ; `POST /{id}/documents` et `GET …/documents…` dans `lib.rs` et le registre ; audit `vat_return.document_added`. 84-7 les relit (AC-17, AC-18) et assemble leurs notes de version, sans en changer le code. |
| **D-7** | 84-6b | **Fusionnée avant le début de cette story.** Section du manuel utilisateur sur les pièces (sous `sec:decompte-tva`) ; panneau des pièces sur le décompte déposé et la concordance. 84-7 relit et assemble. Si 84-6a ou 84-6b n'est pas fusionnée à T0 : arrêt, l'orchestrateur décide (la relecture d'un tenant n'a de sens que sur l'epic entier). |
| **D-8** | Epic 83 | La reprise de fin d'Epic 83 (83-2b à 83-6) se fait avant les gates de fin d'epic (C-0-19) : si elle est déjà dans la branche à T0, la relecture du manuel (AC-17) s'étend aux sections de l'Epic 83 qui bordent celles de l'Epic 84 (formulaire, XML : `sec:decompte-tva-xml` et voisines) — le périmètre est alors **ces sections et elles seules** ; sinon, 84-7 ne relit que l'Epic 84 et le Change Log le dit. Aucune autre attente. |

## Notes de version

- **Corrigé** — Le dépôt d'un décompte TVA et une écriture saisie au même instant ne rendent plus d'erreur serveur :
  celle des deux opérations qui perd l'interblocage est rejouée (preuve par test, des deux côtés).
- **Corrigé** — Au dépôt de la concordance annuelle, Kesh signale les brouillons rectificatifs devenus sans objet
  (période regelée par la concordance) et dit de les supprimer ; leur dépôt est refusé avec un message qui nomme la
  concordance.
- **API** (ajouts) : notice `CORRECTION_DRAFT_ORPHANED` au dépôt d'une concordance ; `details.annualReturnId` de `409
  VAT_RETURN_NOT_CORRECTABLE` quand la concordance a regelé la version remplacée.

## Choix autonomes et questions produit

### Choix

- **C-7-1** — `transaction_lourde` extraite dans `tests/common/interblocage.rs` et réemployée par
  `rejeu_interblocage_e2e.rs` et `vat_returns_e2e.rs` (DRY), plutôt qu'une troisième copie. Alternative : copie
  locale (patron « harnais recopié », C70). Réversible.
- **C-7-2** — Le test probabiliste refondu (AC-6) ne prétend discriminer que l'absence de 500 et la cohérence des
  issues ; la preuve du rejeu est portée par les deux tests déterministes (AC-4, AC-5), qui fixent la victime par le
  lest. Alternative : boucle de N essais sur le test probabiliste (lente, non déterministe).
- **C-7-3** — Refus du brouillon orphelin : code et `reason` inchangés (`not_reopened`), `annualReturnId` ajouté et
  message spécifique, détectés avant le recalcul (AC-10), plutôt qu'une `reason` neuve (`declared_by_annual`), qui étendrait une liste close du
  contrat. Réversible (ajout de champ).
- **C-7-4** — Kesh ne supprime pas d'office le brouillon orphelin au dépôt de la concordance : il le signale (notice)
  et l'utilisateur le supprime. Motif : « signaler, jamais bloquer » et « un appariement propose » ; un brouillon
  peut avoir été envoyé au portail par erreur, son sort revient à l'utilisateur. Alternative écartée : suppression
  automatique dans la transaction du dépôt (efface une donnée de l'utilisateur sans geste de sa part) ; refus du
  dépôt de la concordance (bloquerait un fait déjà accompli au portail, contraire à C-0-15).
- **C-7-5** — Lien de la notice : vers le brouillon s'il n'y en a qu'un, aucun lien s'il y en a plusieurs (la phrase
  nomme les périodes). Alternative : un lien par période (composant de liens multiples, absent aujourd'hui).
- **C-7-6** — `HorlogeReglable` vit dans les tests (`tests/common/horloge.rs`), jamais dans `kesh-core` : aucun code
  de production ne doit pouvoir la construire (garde `date_du_jour_garde.rs`). `common::tva::etat` reçoit une
  `Arc<dyn Horloge>` ; l'appel par instant garde son contrat.
- **C-7-7** — Le test « instant lu après les verrous » du dépôt (`filed_at`) est recommandé, non exigé : l'entrée 24
  ne vise que la réouverture ; si la variante coûte peu, elle est ajoutée.
- **C-7-8** — Volet multi-société ajouté aux deux tests de l'entrée 22, plutôt qu'un test séparé.
- **C-7-9** — Aucune issue « peu coûteuse » prise (aucune liste reçue, fichier d'epic) ; le plafond de 3 est atteint
  par les trois entrées retenues.
- **C-7-10** — E2E Playwright de la notice ajouté seulement si `vat-annual-reconciliation.spec.ts` dépose déjà une
  concordance à faible coût ; sinon Vitest (libellé, lien) + test Rust (réponse) couvrent la frontière, écrit au
  Change Log. Motif : le scénario demande une réouverture, une concordance périmée et un rectificatif, montage long
  en E2E.

### Questions produit

- **Q-7-1** — Faut-il, au-delà de la notice, **marquer** à l'écran un brouillon rectificatif devenu sans objet
  (badge dans l'historique de la période) ? *Tranchée comme la conception* : non dans cette story — la notice au
  dépôt et le refus clair suffisent à « signaler » ; un marquage permanent serait une issue (enhancement, P4) à
  proposer par l'orchestrateur. Suivi : à proposer.
- **Q-7-2** — Le dépôt d'une concordance avec un brouillon rectificatif en attente doit-il être **refusé** plutôt
  qu'accusé ? *Tranchée* : non — C-0-15 (« J'ai déposé » enregistre un fait) et C-5-8 font de `period_draft_pending`
  un écart accusable ; seule la notice s'ajoute. Suivi : non.

## Dev Agent Record

### Agent Model Used

Agent de développement de 84-7 (mode non interactif, skill `bmad-dev-story`) ; inventaire T1 relevé par un
sous-agent en lecture seule, relu et signé par l'agent de développement.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-84/e847/` : `t2-rouge.log`, `cible-1.log`, `mutations.log`,
`mutations-2.log`, `clippy-1.log`, `clippy-final.log`, `final.log`, `vitest-*.log`, `front-final*`, `e2e-final/` ;
inventaire T1 : `kesh-gate-logs/epic-tva/epic-84/84-7/inventaire-t1.md` (et ses scripts) ; captures :
`kesh-gate-logs/epic-tva/epic-84/84-7/captures/`.

### Completion Notes List

- **A (entrée 12)** — Inventaire signé (§ Inventaire, « Relevé de T1 ») : 36 routes `Rejouee` (non 35), toutes
  enveloppées dans le corps et la fermeture englobe l'écriture ; aucune `SansEcritureAuJournal` ne forme le cycle
  (sentinelle d'abord, ou enveloppe, ou aucune ressource des rangs 2 à 5) ; seul site hors route non résolu :
  `kesh-seed::seed_demo` (`fiscal_years::create_for_seed`), angle mort assumé (étape 2 de l'onboarding : ni exercice
  ni décompte), issue proposée. **AC-2 tenu sans changement de code de production** ; partitions du registre
  inchangées (aucun recompte nécessaire). Preuves dynamiques : `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot`
  (l'écrivain victime, attente vue sur `INSERT INTO journal_entries`, vraie `lock_for_filing_in_tx` dans la
  transaction de test) et `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` (le dépôt victime) ; le test
  probabiliste passe par `POST /journal-entries` et n'admet que les deux paires de C-7-2. `transaction_lourde`
  extraite dans `tests/common/interblocage.rs`, réemployée par `rejeu_interblocage_e2e.rs`, `vat_returns_e2e.rs` et
  aussi `account_vat_defaults_e2e.rs` (troisième copie trouvée, même corps). Doc-comments (ii), (iii bis), (vi) du
  registre et en-tête de `routes/vat_returns.rs` à jour.
- **B (entrée 22)** — `NOTICE_CORRECTION_DRAFT_ORPHANED` (9 codes, rang 2, après `PERIOD_REOPENED`),
  `BrouillonOrphelin { period, returnId }`, champ `brouillons_orphelins` de `FaitsDesNotices` ;
  `brouillons_orphelins_in_tx` (service, sur la transaction du dépôt, après `mark_reopened_refiled_in_tx`, aucun
  verrou neuf) ; `notices_du_depot_in_tx` reçoit les orphelins, `notices_de_la_concordance` garde sa signature
  (enveloppe de `notices_de_la_concordance_avec`) ; audit `orphaned_correction_drafts` (tableau vide sinon) ; refus
  `refus_du_brouillon_orphelin_in_tx` juste après `lock_for_filing_in_tx`, avant le recalcul : `409
  VAT_RETURN_NOT_CORRECTABLE`, `reason: "not_reopened"`, `status: "filed"`, `kind`/`revision` de la version remplacée,
  `details.annualReturnId`, message `error-vat-return-not-correctable-annual` (année passée en texte : un nombre
  Fluent porterait le séparateur des milliers). Écran : code, libellé, lien vers le brouillon s'il n'y en a qu'un ;
  `vatAnnualNoticeLabel` route le code vers la phrase commune (sans quoi le dialogue du dépôt de la concordance
  aurait pris la phrase du serveur). E2E : deux étapes ajoutées à `vat-annual-reconciliation.spec.ts` (notice et lien
  au dépôt ; refus au dépôt du brouillon) — le montage le permettait à faible coût (C-7-10).
- **C (entrée 24)** — `HorlogeReglable` (tests seulement), `etat_avec_horloge`, `setup_avec_horloge` ; `etat` et
  `setup_a` inchangés pour leurs appelants. `la_reouverture_lit_l_instant_apres_ses_verrous` et, C-7-7 (coût d'une
  variante), `le_depot_lit_l_instant_apres_ses_verrous`.
- **Mutations** (relevé) : M1 → `ecriture_rejouee…` rouge (500 au lieu de 201) ; M2 → `depot_rejoue…` rouge (500 au
  lieu de 200) ; M3 → `concordance_signale…` rouge (`["PERIOD_REOPENED", "FISCAL_YEAR_OPEN"]`) ; M4 (détection
  retirée) → volet 1 rouge (`annualReturnId` nul), volet 2 rouge (`VAT_RETURN_STALE` au lieu de
  `VAT_RETURN_NOT_CORRECTABLE` : la place avant le recalcul est gardée) ; M5 → `la_reouverture_lit_l_instant…` rouge
  (`10:00:00.000` au lieu de `11:00:00.000`). M1-M3 appliquées ensemble (`mutations.log`, 3 rouges, 5 verts), M4-M5
  ensemble (`mutations-2.log`, 3 rouges, 2 verts) ; toutes rétablies (`journal_entries.rs` rétabli depuis l'index,
  sa seule modification étant la mutation). Le test pur de rang a rougi par non-compilation (constante absente) ;
  Vitest rouge constaté (`vitest-rouge.log` : 3 échecs ; `vitest-annual-rouge.log` : 1 échec).
- **Gates réellement exécutés** : voir le Change Log (entrée « Développement »).

### File List

- `crates/kesh-core/src/accounting/vat_annual.rs`, `vat_annual_tests.rs`
- `crates/kesh-api/src/errors.rs`, `routes/vat_returns.rs`, `services/concordance_annuelle.rs`, `services/depots_tva.rs`
- `crates/kesh-api/tests/common/interblocage.rs` (neuf), `common/mod.rs`, `common/horloge.rs`, `common/tva.rs`
- `crates/kesh-api/tests/vat_returns_e2e.rs`, `vat_annual_e2e.rs`, `vat_returns_corrections_e2e.rs`,
  `rejeu_interblocage_e2e.rs`, `account_vat_defaults_e2e.rs`, `audit_route_registry.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/vat-returns/vat-returns-labels.ts`, `vat-returns-labels.test.ts`, `vat-annual.ts`,
  `vat-annual.test.ts`, `VatReturnFileDialog.svelte` ; `frontend/src/lib/shared/i18n-keys.test.ts` ;
  `crates/kesh-i18n/src/loader.rs` (gardes G8, G8-bis) ; `frontend/tests/e2e/vat-annual-reconciliation.spec.ts`
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `administration/securite.tex`, `administration/conformite-legale-suisse.tex`
- `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md` (notes de version) ; cette fiche

## Change Log

- 2026-12-09 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-09 — **Validation P1** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW** avant
  remédiation, tous issus de la fiche d'origine (aucun recyclage). MEDIUM remédiés : (M1) AC-6, la clause de cohérence
  du test probabiliste était contradictoire — remplacée par les deux seules paires admises `(201, 409 STALE)` et
  `(409 FILED, 200)` ; (M2) AC-10, la détection « avant `mark_filed_in_tx` ou dans le `map_err` » n'était pas
  réalisable (fermeture synchrone) et laissait un brouillon orphelin périmé rendre `VAT_RETURN_STALE` avant
  `not_reopened` — détection fixée après `lock_for_filing_in_tx` et avant le recalcul, champ `annual` du variant
  d'erreur (l'année du message), second volet de test (brouillon périmé) ; (M3) AC-3 et Inventaire, la classe des
  sites était bornée à « exercice ou écriture » alors que le cycle vaut pour toute ressource des rangs 2 à 5, et les
  routes de l'Epic 84 (création, suppression, pièces ; enveloppées mais `SansEcritureAuJournal`) manquaient — classe
  élargie, ligne d'inventaire ajoutée. LOW remédiés : signature de `lock_for_filing_in_tx` (D-1, quatrième paramètre
  `expected_version`), `etat`/`setup_a` (AC-14, `etat_avec_horloge` et `setup_avec_horloge`, plus de refonte
  contradictoire), tests existants sur `NOTICE_CODES` (T5), réouverture sans suppression du brouillon (AC-11),
  périmètre de la relecture du manuel (D-8), perte du croisement forcé par le test probabiliste (AC-6), sites des
  `notices_de_la_concordance` (T5). Statut laissé à `drafted` (MEDIUM trouvés).
- 2026-12-09 — **Validation P2 (ciblée sur la P1)** (passe ciblée, modèle C) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW**,
  tous des résidus ou des imprécisions de la remédiation P1. Remédiations P1 vérifiées justes au code : AC-6 (paires
  `(201, 409 VAT_RETURN_STALE)` et `(409 VAT_PERIOD_FILED, 200)` : l'exercice `FOR UPDATE` des deux côtés sérialise,
  la vue du recalcul s'ouvre après les verrous, `routes/vat_returns.rs:524`) ; AC-10 (détection après
  `lock_for_filing_in_tx` `:524`, avant `controler_periode_libre_in_tx` qui exclut déjà `supersedes_id`,
  `services/depots_tva.rs:1313-1315` ; brouillon et versions de la période verrouillés au rang 4, concordance
  sérialisée par le verrou du brouillon qu'elle prend aussi (A-1) ; deux sites de construction du variant, `:579` et
  `:917`, seuls ; `t_args` présent, `errors.rs:94`) ; D-1 (`kesh-db vat_returns.rs:433-438`). (M1) Inventaire :
  la définition de « résolu » (« il ne tient aucun exercice ni aucune écriture ») et le relevé attendu des routes non
  rejouées (« aucune ne verrouille un exercice ni une écriture ») étaient restés à la classe étroite que la P1 venait
  d'élargir — critère de résolution contradictoire avec la classe ; réécrits sur les rangs 2 à 5. LOW remédiés : la
  classe (AC-1, AC-3, Inventaire) ne nommait comme second verrou que la clé étrangère d'un `INSERT`/`UPDATE` — ajout
  du verrou direct sur `companies` et précision « `UPDATE` qui change `company_id` » (aucun site actuel ne le prend
  après un rang 2 à 5 : `fiscal_years.rs:367`, `opening_complement.rs:580`, `companies.rs:1223`,
  `journal_entries.rs:1372` le prennent en tête) ; ligne d'inventaire des routes de l'Epic 84 (les créations ne
  passent pas par `lock_for_update_in_tx` mais par `acquire_company_sentinel_lock`, `depots_tva.rs:1220`,
  `concordance_annuelle.rs:535`) ; second volet de l'AC-10 (l'écriture qui rend le brouillon périmé se saisit
  période rouverte, avant la concordance, sinon le gel la refuse) ; test de l'AC-11 nommé (réouverture sans
  suppression) ; AC-14 (parenthèse tautologique, `setup_a(pool, None)` hors `HorlogeFixe`) et lignes du test de
  `NOTICE_CODES` (T5, `vat_annual_tests.rs:1301-1336`). Statut laissé à `drafted` (MEDIUM trouvé).
- 2026-12-09 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle C) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW**.
  Remédiations P2 vérifiées justes au code : (M1) définition de « résolu » et relevé attendu réécrits sur les rangs 2 à 5
  (C-0-13 : société → `vat_years` → exercices → `vat_returns` → écritures, `epic-84-choix-autonomes.md`) ; (L1) verrou direct
  sur `companies` : `fiscal_years.rs:367` (`LOCK IN SHARE MODE`), `opening_complement.rs:580`, `companies.rs:1223`,
  `journal_entries.rs:1372`, `project_reassignment.rs:112` (`FOR UPDATE`), chacun pris en tête de sa fonction ; (L2) création
  d'un brouillon par `acquire_company_sentinel_lock` en tête de `creer_brouillon_in_tx` (`services/depots_tva.rs:1218-1220`)
  puis `create_draft_in_tx` (`kesh-db vat_returns.rs:290-291`), création d'une concordance (`services/concordance_annuelle.rs:535`),
  suppression par `lock_for_update_in_tx` (`kesh-db vat_returns.rs:393`), dépôt par `lock_for_filing_in_tx` (`:432-439`) ;
  (L3, L4) AC-11 : réouverture de la version regelée permise (`refus_de_reouverture`, `depots_tva.rs:1550`, et
  `controler_reouverture`, `kesh-core` : statut `filed`, non annuelle) ; (L5) `setup_a` monte son serveur par `servir(etat(…))`
  (`tests/common/tva.rs:124-135`) et `etat(pool, None)` garde l'horloge de `AppState::new_for_tests`. Lignes de
  `NOTICE_CODES` et de `les_notices_dans_l_ordre` (`kesh-core/src/accounting/vat_annual_tests.rs:1301`) et phrases par code
  (`services/concordance_annuelle.rs:933-948`) vérifiées. Grep des symptômes corrigés (« ni aucune écriture », « en une
  ligne », « SQL brut », « 1307 », « setup_a(pool, None) ») : aucun résidu dans le texte vivant ; ne restent que les entrées
  datées du Change Log, qui restent telles qu'écrites.
  (M1) Second volet de l'AC-10 (table des tests, ligne `le_brouillon_orphelin_se_refuse…`) : l'écriture rend la concordance
  elle-même périmée dès qu'elle est saisie après la création de la concordance ; le dépôt de celle-ci, sans
  `acknowledgeStale: true` et `acknowledgeIrreversible: true`, est refusé (`routes/vat_returns.rs:543` `VatAnnualIrreversible`,
  `:557` `VatReturnStale`) avant la regel : le refus `not_reopened` du brouillon n'était jamais atteint. Précisé dans la
  ligne (ordre : concordance créée puis écriture, dépôt avec les deux accusés). Statut laissé à `drafted` (MEDIUM trouvé).
- 2026-12-09 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle C) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW**.
  Remédiation P3 vérifiée juste au code : `routes/vat_returns.rs:543` (`VatAnnualIrreversible`, avant le recalcul) et
  `:557` (`VatReturnStale`, `acknowledgeable()` = réglage inchangé, `depots_tva.rs:314`) ; le refus `not_reopened`
  du brouillon orphelin n'est atteint qu'après la regel. Grep des symptômes (« acknowledgeStale », « `:543` ») : aucun
  autre résidu vivant. (M1) La ligne omettait l'ordre et l'étendue des accusés : la concordance créée avec un brouillon
  de période en attente est refusée (`concordance_annuelle.rs:497-511`) — elle se crée donc **avant** le brouillon ;
  et ce brouillon en attente rend le dépôt périmé (`blocking`, `est_vide`) dans le volet 1 aussi, qui exige les deux
  accusés (C-5-8). Ligne réécrite (ordre commun, accusés dans les deux volets). Statut laissé à `drafted` (MEDIUM trouvé).
- 2026-12-09 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle C) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW**.
  Remédiation P4 vérifiée juste au code : création d'une concordance avec un brouillon de période en attente refusée
  (`services/concordance_annuelle.rs:497-508`, `period_draft_pending`) ; `blocking` non vide rend `est_vide` faux
  (`services/depots_tva.rs:288`, rempli par `ecarts_de_la_concordance_in_tx`, `concordance_annuelle.rs:691-703`) et
  `acknowledgeable()` ne dépend que du réglage (`depots_tva.rs:314`) : les deux accusés sont exigés dans les deux volets
  (`routes/vat_returns.rs:543`, `:557`). Scénario déroulé au code, sans refus intermédiaire : rectificatif créé avec une
  concordance en brouillon (`201`, comme `vat_annual_e2e.rs:988`) ; écriture du volet 2 admise (le gel ne retient que
  `filed`, `kesh-db vat_returns.rs:999` ; le T2 `reopened` et la concordance `draft` ne gèlent rien) ; regel
  (`mark_reopened_refiled_in_tx`, `kesh-db vat_returns.rs:635-685`, version de T2 incrémentée, brouillon intact) ; dépôt
  du brouillon : `lock_for_filing_in_tx` passe (brouillon, version inchangée), détection placée avant
  `controler_periode_libre_in_tx` et le recalcul ; volet 1, réouverture de la version regelée permise
  (`refus_de_reouverture`, `depots_tva.rs:1550`, aucun refus pour un brouillon en attente) puis dépôt `200`
  (`mark_filed_in_tx` : version remplacée `reopened`). (L1) La ligne ne disait pas que la concordance exige un delta non
  nul (`no_difference`, `concordance_annuelle.rs:510-515`) : montage `annee_avec_t2_corrige` (`vat_annual_e2e.rs:282`,
  vente saisie dans le T2 rouvert) nommé. Grep des symptômes (« ordre commun », « acknowledgeStale », « period_draft_pending ») :
  aucun résidu vivant contradictoire. Validation terminée : statut `ready-for-dev`.
- 2026-12-10 — **Développement** (agent de développement, mode non interactif, branche `story/84-7-solde`, partie de
  `epic/tva-4-depots` à `c0d86b1ee`).
  **Étape 0 (T0), lignes lues et ce qui en est fait** :
  D-1 — `kesh-db vat_returns.rs:434-439` `pub async fn lock_for_filing_in_tx(tx, company_id, id, expected_version:
  i32)` (sentinelle `:131-136`, `verrouiller_rangs_2_a_4` `:160-204`) : appelée telle quelle par l'AC-4 ;
  `routes/vat_returns.rs:703` (avant la story) `retry_app_on_deadlock("vat_returns::file", …)` ; `:564` `filed_at`
  lu après les verrous ; `vat_returns_e2e.rs:1911` le test probabiliste — conformes.
  D-2 — `kesh-db journal_entries.rs:689-691` exercice `FOR UPDATE`, puis `:701-722` lectures verrouillantes du gel,
  puis `:1005-1031` `INSERT INTO journal_entries` : le motif d'attente de l'AC-4 est `["INSERT INTO
  journal_entries"]`, conforme ; `le_depot_gele_l_ecriture_et_la_periode` rend `VAT_PERIOD_FILED`.
  D-3 — `routes/vat_returns.rs:807-810` (avant la story) `instant_de_reouverture(state.horloge.maintenant()…)` après
  `lock_for_update_in_tx` ; `services/depots_tva.rs:1704` pure ; `corriger` construit `VatReturnNotCorrectable`
  (`:917`) — conformes.
  D-4 — `kesh-db vat_returns.rs:636` `mark_reopened_refiled_in_tx` ; `concordance_annuelle.rs:566`
  `notices_du_depot_in_tx` ; `vat_annual.rs:1035` `NOTICE_CODES: [&str; 8]` ; `vat_annual_e2e.rs:988` le dépôt
  périmé accusé avec `period_draft_pending` — conformes.
  D-5 — `vat-returns-labels.ts:60` six codes, `vatReturnNoticeAction` `:163`, `vat-returns-correction.ts:112`
  `NOT_CORRECTABLE` → `reload` — conformes ; **écart trouvé** : `vat-annual.ts:236` `vatAnnualNoticeLabel` (phrase
  du dialogue de dépôt d'une concordance) rendait la phrase du serveur pour un code inconnu ; le code neuf y est
  routé vers la phrase commune (Vitest `vat-annual.test.ts`).
  D-6, D-7 — 84-6a et 84-6b fusionnées (`9026c6ae5`, `13144d0c9`) : relecture sur l'epic entier.
  D-8 — Epic 83 repris dans la branche (`3e90e2b42`, release v0.26.0) : la relecture du manuel s'étend à
  `sec:decompte-tva-xml` (seule section bordière touchée : renvoi du rectificatif du fichier XML vers la correction
  d'un décompte déposé).
  `reprises-croisees.md` (lignes qui touchent 84-7) : l. 70 — les routes de pièces de 84-6a sont enveloppées
  (`vat_return_documents.rs:437`) et au registre (`(vi)`, `vat_return_documents::post_document`) : vérifié, inscrit à
  l'inventaire ; l. 69 — le manuel promet les pièces d'une concordance : vrai (`rapports-comptables.tex`, § pièces,
  « la concordance annuelle »). `interfaces-partagees.md` : forme des notices `[{ code, params }]` (l. 68) et
  `PERIOD_REOPENED { periods }` (l. 79) — la notice neuve suit la même forme, `periods: [{ period, returnId }]`.
  Registre : C-0-8, C-0-13 (ordre unique : aucun verrou neuf), C-0-16, C-0-17 (aucune action d'audit neuve), C-0-18,
  C-0-21 (aucun dialogue neuf) — respectés ; la fiche ne contredit aucune décision C-0-*.
  **T1** : inventaire signé (§ Inventaire, « Relevé de T1 ») — 36 routes `Rejouee` (la fiche disait 35 : écart de
  relevé, le registre en compte 36), aucune à envelopper, AC-2 tenu sans code de production ; un angle mort assumé
  hors route (`kesh-seed::seed_demo`), issue proposée.
  **Écarts à la fiche** : (1) le second volet de `le_brouillon_orphelin_se_refuse_en_nommant_la_concordance` est un
  test à part, `le_brouillon_orphelin_perime_se_refuse_en_nommant_la_concordance` (un `#[sqlx::test]` = une base ;
  corps commun `brouillon_orphelin_refuse`) ; (2) la seconde société (C-7-8) est posée par SQL (concordance déposée,
  T2 regelé, brouillon rectificatif) avant la concordance de la première, pour que ses identifiants soient plus
  petits et que l'absence de filtre `company_id` se voie ; elle n'est pas posée dans
  `le_brouillon_orphelin_se_supprime_puis_la_periode_se_corrige` (non exigé) ; (3) une assertion ajoutée (non
  modifiée) à `le_depot_exige_l_accuse_puis_regele_le_t2` : `orphaned_correction_drafts == []` (le cas vide de
  l'AC-9) ; (4) `account_vat_defaults_e2e.rs` réemploie aussi `transaction_lourde` (troisième copie) ; (5) les gardes
  G8 et G8-bis de `kesh-i18n/src/loader.rs` (« rouvrir » sans l'ordre des exercices) exemptent les trois clés neuves
  qui rouvrent une période de TVA (39 → 42), relevé par la nextest complète ; (6) le fichier
  `vat_returns_e2e.rs` a été réécrit une fois par `head` + texte (remplacement du test probabiliste) au lieu de
  l'outil d'édition — contenu identique à celui voulu, signalé par honnêteté.
  **Relecture d'un tenant (AC-17, AC-18), écarts corrigés** : `api-external.md` — notice
  `ANNUAL_RECONCILIATION_FILED` : « tableau vide tant que Kesh ne sert pas encore le dépôt de la concordance
  annuelle » → « les chiffres qu'elle a déclarés pour la période, lus dans son instantané déposé » (faux depuis
  84-5) ; ordre des notices de la concordance : + `CORRECTION_DRAFT_ORPHANED` ; dépôt de la concordance : +
  `orphaned_correction_drafts` et le paragraphe du brouillon sans objet ; dépôt d'un rectificatif et table des codes :
  + `details.annualReturnId`. Manuel — `rapports-comptables.tex` : + paragraphe « Un brouillon rectificatif devenu sans
  objet » (concordance) ; « Si les chiffres ont changé depuis la préparation (…) » → « (…) ou si un brouillon
  rectificatif est en attente » ; § XML, rectificatif : + renvoi à la correction d'un décompte déposé ;
  `securite.tex` : la réouverture (Administrateur, fermée aux clés, `vat_return.reopened`) et le rectificatif
  manquaient → ajoutés ; `vat_return.filed` de la concordance « l'accusé et les périodes regelées » → « …, les
  périodes regelées et les brouillons rectificatifs devenus sans objet » ; `conformite-legale-suisse.tex` (R234) :
  « Kesh ne garde pas les décomptes déposés » (faux depuis l'epic) → « Kesh garde chaque décompte déposé, ses
  versions et ses pièces, et prépare la concordance annuelle depuis ces dépôts ». Vérifiés sans écart : routes et rôles
  (`lib.rs:596-802`, `:1535-1565` contre le tableau `:249` et les tableaux de section), `ecritures-comptables.tex`
  (cause « décompte déposé »), `sauvegarde-et-restauration.tex` (pièces au `.keshbackup`). Non documentés, laissés :
  `VAT_RETURN_KIND_MISMATCH`, `VAT_RETURN_PERIOD_MISMATCH`, `VAT_RETURN_REOPEN_REASON_REQUIRED` (bras défensifs de
  `DbError::VatReturnRefused`, que les routes devancent par leurs propres refus — non vérifié exhaustivement : à
  regarder en revue).
  **Gates** : voir l'entrée suivante.
- 2026-12-10 — **Gates réellement exécutés** (place 1, dev2 ; journaux `kesh-gate-logs/epic-tva/epic-84/e847/`).
  Commits : `01bd14028` (tests et code), `67f2ee51c` (docs), `161de3178` (gardes G8 et G8-bis), `b2525eb52` (dialogue
  du dépôt défilant — **dernier commit de code**, Svelte seul).
  - En cours : `cargo fmt --check` vert ; clippy `-D warnings` vert (`clippy-1`, `clippy-final` à `67f2ee51c`,
    `clippy-final-2` à `b2525eb52`) ; nextest ciblée AC-4/5/6 3/3 (`t2-rouge`) ; mutations M1-M3 (`mutations`, 3
    rouges attendus, 5 verts) et M4-M5 (`mutations-2`, 3 rouges attendus, 2 verts) ; Vitest ciblé rouge puis vert
    (`vitest-rouge` 3 échecs, `vitest-annual-rouge` 1 échec, `vitest-vert2` 27/27). Une nextest ciblée (`cible-1`)
    a été interrompue par un délai mis par l'agent lui-même (`timeout 590`) : 1007 réussis, 8 tués par le signal,
    aucun échec ; non comptée.
  - **nextest complète** (profil ci) : à `67f2ee51c`, **8816/8818** — les deux échecs, `kesh-i18n`
    `les_prescriptions_de_reouverture_disent_l_ordre` et `…_sont_bornees` (gardes G8/G8-bis : les clés neuves disent
    « rouvrez » sans l'ordre des exercices), corrigés par `161de3178` ; à `161de3178` : **8818/8818**, 28 ignorés
    (`final-2.log`, 1620 s). `b2525eb52` ne touche aucun fichier Rust : la nextest de `161de3178` vaut pour lui.
  - **Gate frontend** (`front.sh`) à `b2525eb52` : check, lint-i18n-ownership, Vitest **8922/8922** (507 fichiers),
    build — verts (`final-2/`). Même résultat à `161de3178` (`final/`).
  - **E2E partiel** (`vat-annual-reconciliation`, `vat-returns`, `vat-return-correction`) : à `161de3178`, 2/3 — la
    concordance rouge, les boutons du dialogue de dépôt poussés hors de l'écran par la notice neuve (le dialogue ne
    défilait pas) ; corrigé par `b2525eb52` ; à `b2525eb52` : **3/3** (`e2e-final-2/`).
  - **Captures** (thème clair, AC-13) : `kesh-gate-logs/epic-tva/epic-84/84-7/captures/`
    `10-brouillon-rectificatif-sans-objet.png` (la notice et son lien, au dépôt de la concordance) et
    `11-brouillon-sans-objet-refuse.png` (le refus qui nomme la concordance) ; le dossier reçoit aussi les captures
    des deux autres specs du même passage (même variable `KESH_E2E_CAPTURES_DIR`). Le prompt de développement fixe ce
    dossier ; la fiche disait `e847/`.
  Statut : `review`.
- 2026-12-10 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW**, remédiés en
  un lot (aucune ligne de code de production ne change ; seule la mutation M6 a touché temporairement
  `routes/vat_returns.rs`, rétablie, `git diff` vide sur ce fichier) :
  - **L1** — le volet « seconde société » de `concordance_signale_le_brouillon_rectificatif_orphelin` est vert par
    construction (le brouillon de la seconde société remplace sa propre version, jamais dans les versions regelées) :
    **seul le refus discrimine** un filtre `company_id` absent (`brouillon_orphelin_refuse` : la concordance de la
    seconde société, posée d'abord, viendrait en premier dans `list_by_year_on`, `ORDER BY period, revision, id`). Écrit
    au doc-comment du test ; la ligne « volet seconde société … rougit sans un filtre `company_id` absent » du tableau
    des tests prescrits ne vaut que pour le refus.
  - **L2** — `transaction_lourde` reste copiée hors de l'epic : cinq fonctions (`vat_recoding_e2e.rs:1690`,
    `wise_reconciliation_e2e.rs:2410`, `paypal_reconciliation_e2e.rs:2118`, `stripe_reconciliation_e2e.rs:1907`,
    `vat_pairing_e2e.rs:1633`) et trois lests en ligne (`wise_import_e2e.rs:1052`, `paypal_import_e2e.rs:1347`,
    `session_settings_e2e.rs:309`). Hors du périmètre (fichiers d'autres epics) : issue proposée (dette, P4).
  - **L3** — mutation **M6** jouée (`filed_at` lu avant `begin` dans `deposer`) : `le_depot_lit_l_instant_apres_ses_verrous`
    **rouge** (`10:00:00.000` au lieu de `11:00:00.000`), `la_reouverture…` verte (`mutation-m6.log`) ; rétablie.
  - **L4** — notes de version de l'epic : les deux « Corrigé » (défauts jamais publiés : le dépôt et la concordance
    naissent dans cette release) fondus dans *Ajouté* ; rubrique **Sécurité** ajoutée (réouverture réservée à
    l'Administrateur et fermée aux clés, rangs des écritures, conservation des dépôts et des pièces, type jugé aux
    octets, audit). La section « Notes de version » de cette fiche garde sa rédaction d'origine (hors des zones que le
    développement modifie) ; le fichier d'epic fait foi.
  - **L5** — `securite.tex` : « Trois actions d'audit les inscrivent » → « Ces trois gestes s'inscrivent au journal
    d'audit » ; « Le \textbf{rouvrir} est réservé » → « Sa \textbf{réouverture} est réservée ».
  - **L6** — `rapports-comptables.tex`, *Supprimer un brouillon* : « (ou à *Rouverte*, pour le brouillon d'un
    rectificatif) » → « (… dont la période est encore rouverte ; un brouillon rectificatif devenu sans objet laisse la
    période *Déposée*) ».
  - **L7** — `rapports-comptables.tex`, brouillon sans objet : « rouvrez la période : le brouillon redevient
    déposable, ou préparez-en un nouveau » → « rouvrez la période et préparez de préférence un nouveau rectificatif ; le
    brouillon gardé redevient déposable, mais reprend la période entière, ce que la concordance a déjà déclaré compris »
    (renvoi à *Après la concordance annuelle*) ; propagé à `api-external.md` (même conseil).
  - **L8** — doc-comment de `vatAnnualNoticeLabel` (nomme le second code routé) ; justification de l'exemption G8-bis
    (« aucun exercice, aucune borne »).
  Gates : voir le rapport `done/84-7-remed-p1.md` (fmt, clippy, nextest ciblée des binaires touchés, Vitest ciblé,
  `front.sh 7 p1`).
