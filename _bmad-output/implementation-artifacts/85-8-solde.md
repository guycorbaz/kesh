# Story 85-8 : Solde de l'Epic 85

Status: ready-for-dev

*Epic 85 « Les documents codés » (TVA-5). Fiche **cadre**, écrite au kickoff : la dette réelle n'existe pas encore
(aucun code de l'epic n'est développé). Elle fixe **dès maintenant** ce qui ne dépend pas du contenu : le plafond, les
sources de la dette et les règles pour la retenir, les contrôles d'un tenant (recoupements, interface 8.3, règles
transversales, manuel, contrat de l'API, notes de version, questions à confirmer) et la clôture de l'epic (gates,
statuts). Elle laisse à la **fin d'epic** seulement ce qui n'existe pas encore : les trois entrées de dette (AC-1) et
leurs tests. Quand 85-1 à 85-7b sont terminées, elle se complète de ce contenu retenu (comme la 84-7), puis repasse une
validation sur ce contenu avant le développement.*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'Epic 85 laissent dans leur périmètre, dans un plafond fixé d'avance, et
relire d'un tenant les recoupements, le manuel, le contrat de l'API et les notes de version de l'epic**,
afin que **l'epic entre dans `main` sans dette connue dans son périmètre, avec une documentation d'une seule voix, et
passe `ready-for-release`**.

## Contexte

- Fichier d'epic, § « Story de solde — plafond » : **3 issues** de dette des stories de l'epic (LOW de revue hors
  périmètre, constats tracés pendant l'epic) ; le reste s'ouvre en issue (« on trace toujours » : on ne ferme jamais un
  défaut réel pour tenir le chiffre).
- § « Issues peu coûteuses des modules touchés » : liste demandée au mainteneur dans le message de début ; **si elle
  est arrivée avant le développement de cette story** (C-8-7), la story en prend une ou deux (P3, P4) parmi les
  factures, avoirs, articles et factures fournisseur, déclarées ici avant le développement ; sinon aucune.
- `CLAUDE.md` : § *Priorités des défauts* (tarir la source, puis solder ; l'étiquette `bug` décrit un comportement faux
  visible ; **un LOW de revue dans le périmètre de sa story se corrige dans la story, en un lot suivi d'une passe ciblée**
  (décision du mainteneur du 2026-11-27, énoncée à `CLAUDE.md` l.284) : seule la dette hors périmètre arrive ici) ; § *Travailler à
  plusieurs développeurs*, « Numérotation des versions » (huit à dix stories, solde comprise ; un P1 n'attend jamais la
  fin d'un epic) et « Ordre des releases » (**un epic est terminé** quand toutes ses stories sont closes et que le gate
  complet et l'E2E complet sont verts sur la tête de sa branche, poussée ; exception des stories closes dans les 48 h
  qui précèdent la coupure) ; § *Versions de l'API* (ajout ou rupture, ⚠️ en tête des notes) ; § *Travailler à plusieurs
  développeurs* (CHANGELOG assemblé à la release depuis les notes des fiches ; PDF des manuels non commités ; la
  revue du code d'intégration est celle de la PR de release, non de cette story).
- **Modèle** : la 84-7 (`84-7-solde.md`) : contenu retenu en tête, tests d'abord, mutations relevées, relecture du
  manuel et du contrat de l'API d'un tenant, notes assemblées dans le fichier d'epic, gates au dernier commit de code.
- **Ce que la story ne fait pas** (C-8-8) : aucune migration (la seule de l'epic est celle de 85-2) ; aucun PDF de
  manuel commité ; pas de `CHANGELOG.md` (assemblé à la release) ; pas de tag, de bump de version ni de recette de
  montée (release) ; pas de revue du code d'intégration avec `main` (PR de release) ; pas d'édition de la fiche 8.3, ni
  des fiches des Epics 70, 86, 87, 88 et 101 (leurs propriétaires) : un écart s'écrit au fichier d'epic et au rapport.

## Acceptance Criteria

1. **AC-1 — Contenu retenu** (à compléter en fin d'epic, avant la validation de contenu) : au plus **trois** entrées
   de dette **des stories de l'epic** (plafond du fichier d'epic ; C-8-2), chacune avec son origine (story, passe de
   revue, finding), son critère de fin testable et ses tests.
   a. **Sources de la relève** (T0) : les rapports de passe de l'epic et les sections « à reprendre ailleurs » (sous
      `kesh-gate-logs/epic-tva/epic-85/`), les Dev Agent Records des stories 85-1 à 85-7b, les Change Logs des fiches,
      et le fichier d'issues à ouvrir de l'epic (`issues-a-ouvrir.md`, même dossier, hors dépôt) : chaque entrée y
      porte son origine, sa priorité et son étiquette.
   b. **Ce qui compte** (C-8-3) : la dette des **stories de l'epic** laissée **hors de leur périmètre** (LOW qui sortent
      du périmètre de la story, constats tracés pendant l'epic). Un constat sur le code d'un **autre** epic (Epics 83,
      86, 87, 88…) s'ouvre en issue et n'entre pas au plafond. Un LOW resté dans le périmètre de sa story a dû être
      corrigé dans cette story : s'il ne l'a pas été, c'est un écart à signaler, non de la dette à solder ici.
   c. **Ordre de choix** (C-8-4) : un P1 n'attend jamais la fin d'un epic (il part par une release dédiée : il ne se
      solde pas ici, on le signale à l'orchestrateur) ; puis P2, puis P3 ; puis P4 et dette de test (précédent : 84-7,
      entrée 24). Un défaut de comportement a **une issue, une entrée** ; aucun regroupement de LOW d'origines
      différentes.
   d. **Ce qu'une entrée porte** (comme la 84-7) : tests d'abord, **mutation relevée** pour chaque test censé
      discriminer (le test rougit sans le correctif, relevé au Change Log) ; pour un geste d'écriture : rôle (RBAC),
      société de la session (multi-société) et audit ; pour un texte : quatre locales ; pour un contrôle visible :
      captures d'écran (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/epic-tva/epic-85/`).
   e. **Entrées non retenues** : écrites au fichier d'issues à ouvrir (hors dépôt), une issue par problème, avec
      priorité et étiquette (`bug` seulement pour un comportement faux visible, sinon `technical-debt` ou
      `documentation`), à ouvrir par le mainteneur ; jamais fermées pour tenir le chiffre.
2. **AC-2 — Recoupements avec le mainteneur**, relevés **à l'état de `main` et des branches distantes au moment du
   développement** (la fiche ne présume pas de l'ordre d'arrivée ; état relevé au Change Log) :
   - **Si l'Epic 70 ou l'Epic 101 sont entrés dans `main`** avant la fin de l'epic, la branche les a repris et cette
     story vérifie : (a) la proposition « exclu » du type de produit devenue proposition de code (Q-4a-1) ; (b) le type
     de prix valant pour tous les prix datés d'un article, et le prix retenu à la date de la facture copié avec le type
     de l'article ; (c) les dialogues de la fiche d'une facture (101-4, #1990) gardent l'effacement du message à
     l'ouverture avec les champs de code ; (d) l'acteur des clés d'API (101-6, #431) sur les sites d'écriture neufs de
     l'epic (`crates/kesh-api/tests/audit_acteur_garde.rs`, `audit_label_registry.rs`) ; (e) **101-5** (#1964,
     `backup.rs`) : l'inventaire des colonnes du `.keshbackup` de 85-2 et la réinsertion de `audit_log` ne se
     contredisent pas ; (f) **#1854 (89-7)** : le code de l'article comme source du taux, tel que 85-4a l'a lu ; (g)
     **Epic 70** (`backup.rs` : `product_prices` ajoutée à la liste des tables, fichier d'epic 101 de la branche
     distante, l.79) : la liste des tables et des colonnes du `.keshbackup` de 85-2 (`products.vat_code_id`,
     `products.price_type`) et celle de l'Epic 70 ne se contredisent pas.
   - **S'ils ne sont pas entrés**, la story n'en vérifie rien et **écrit au fichier d'epic** (§ Recoupements) la liste
     de ce que le second arrivé doit contrôler (les points (a) à (g) qui restent), avec les fichiers et les lignes
     lus : le recoupement n'est ni oublié ni présumé résolu.
   - Chaque écart est une entrée de dette (AC-1) ou une issue. La revue du code d'intégration de la PR de release
     reste celle qui cherche les interactions sans conflit de texte (hors de cette story).
3. **AC-3 — Interface avec la story 8.3 de l'Epic 88**, contrôlée **contre le fichier d'epic** (§ Interface avec
   l'Epic 88) **et**, si elle existe à ce moment, contre la fiche 8.3 (sinon, le Change Log le dit et le fichier d'epic
   reste la seule référence ; au 2026-12-10 la 8.3 est « hors de cette partie » de l'Epic 88, aucune fiche). Cinq
   points, chacun relu au code, ligne citée : (1) colonnes `price_type`, `vat_rounding`, `default_product_price_type`,
   `price_display` posées par 85-2 avec **toutes** leurs valeurs (`gross` compris), aucune migration à prévoir en 8.3 ;
   (2) la **signature** de la fonction du pied (`kesh-core`) et de la branche `gross` déclarée, telle que 85-3 l'a
   retenue au Dev Agent Record et au fichier d'epic ; (3) le refus `400 PRICE_TYPE_NOT_SERVED` (article et ligne) et
   la constante frontale `TYPES_DE_PRIX_SERVIS` (85-4b) ; (4) `per_rate` / `per_line` figés sur la pièce, miroir SQL
   des totaux, créance égale au brut du pied ; (5) l'avoir d'une ligne TTC (reprise du type, 85-5). Un écart s'écrit au
   fichier d'epic et au rapport (« à reprendre par le propriétaire de la 8.3 ») ; **la première arrivée pose la
   signature, la seconde la reprend**.
4. **AC-4 — Manuel FR d'un tenant**, `.tex` seulement, PDF régénéré **localement, non commité**, aplati avant tout
   `grep` (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`). **Fichiers** : `docs/manual/fr/chapitres/utilisateur/`
   `facturation.tex` (factures, avoirs, soldes, pied, code de ligne, type de prix), `carnet-d-adresses.tex` (numéro TVA
   du contact), `factures-fournisseurs-et-paiements.tex` (code par ligne, TVA facturée, convention, TVA
   d'importation), `rapports-comptables.tex` (sections du décompte qui touchent les documents codés et ce qui reste à
   coder) ; `docs/manual/fr/chapitres/administration/` : `mise-a-jour-de-kesh.tex` (sauvegarde avant la mise à jour,
   migration de l'epic), `sauvegarde-et-restauration.tex` (colonnes neuves du `.keshbackup`),
   `conformite-legale-suisse.tex` (mentions de l'art. 26 LTVA). Une seule voix : mêmes noms d'écrans et de boutons que
   l'interface (catalogues fr-CH), mêmes codes de refus que `errors.rs`, aucune phrase d'une story contredite par une
   autre ; les points « à confirmer » (AC-9) y sont marqués tels. **Périmètre** (C-8-5) : les sections écrites ou
   changées par l'Epic 85 ; le chapitre TVA entier et le guide de l'API de la TVA relèvent de la story 8.4 de l'Epic 88
   (fiche à part, #1692) : pas de réécriture en double ; si la 8.4 est déjà dans la branche, la relecture s'étend à ses
   passages qui touchent les documents. Chaque écart corrigé est listé au Change Log (fichier, phrase avant/après en
   une ligne).
5. **AC-5 — `docs/api-external.md` d'un tenant** : chaque champ, refus et avertissement neuf de l'epic (fichier d'epic,
   § Contrat de l'API et § Noms partagés) est décrit **une fois**, au bon endroit, avec ⚠️ pour chaque changement de
   contrat. **Recompte contre le code** : codes de refus neufs (`VAT_CODE_REQUIRED`, `PRICE_TYPE_NOT_SERVED`,
   `SALE_VAT_NOT_FOUND`, `VAT_SALE_CODE_EXPECTED`, `CONTACT_VAT_NUMBER_INVALID`, et ceux que les fiches ont ajoutés
   depuis) par `grep -c` dans `crates/kesh-api/src/errors.rs` et dans le document ; avertissements
   (`VAT_AMOUNT_DEVIATION`, `VAT_CODE_COUNTRY_MISMATCH`, `VAT_DOCUMENT_NOT_CODED` et ses raisons, `VAT_RATE_FROM_CODE`,
   `VAT_CODE_PROPOSAL_NOT_APPLIED`) ; **aucun code retiré ou renommé par une fiche en cours d'epic ne reste décrit**
   (chaque code écrit au document existe dans `errors.rs`, et réciproquement pour ceux de l'epic) ; routes et rôles
   contre `crates/kesh-api/src/lib.rs`.
6. **AC-6 — Notes de version assemblées** au fichier d'epic (§ « Notes de version ») depuis les sections « Notes de
   version » des neuf fiches, **dédoublonnées, en une seule voix**, rangées *Ajouté / Modifié / Corrigé / Sécurité*, et
   **en tête**, dans cet ordre : ⚠️ **sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des
   documents ; migration `20261216000001_vat_documents`, DDL seul, non breaking, retour à la version précédente par la
   sauvegarde) ; ⚠️ **changements de contrat de l'API**, chacun classé selon § *Versions de l'API* (**ajout** : champ ou
   code neuf ; **rupture ou correction d'un comportement contraire au contrat** : refus neuf sur une validation qui
   réussissait, `PUT /products` sans `vatCodeId` qui efface le code, totaux des pièces neuves arrondis par taux, lignes
   de TVA par code dans l'écriture) ; **limites** : documents des années en TDFN, taux forfaitaire ou contre-
   prestations reçues non codés (Epics 86, 87) ; prix TTC non servis (Epic 88, story 8.3) ; textes « à confirmer »
   (AC-9). Les issues que la PR de release ferme (#525, #1198, #396) se disent à la PR par `closes`, jamais dans un
   message de commit ; #391 est citée par `refs`. Le `CHANGELOG.md` n'est **pas** écrit.
7. **AC-7 — Registre et statuts** : registre des choix (`epic-85-choix-autonomes.md`) complet : toutes les entrées
   `C-` et `Q-` des neuf fiches et de celle-ci reportées, aucun numéro en double ; fiches des stories `done`, ligne
   `epic-85` de `sprint-status.yaml` à jour (`ready-for-release` quand l'AC-10 est tenu) ; **compteurs recomptés à la
   source**, jamais incrémentés : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (relevé par la garde),
   `ls crates/kesh-db/migrations/*.sql | wc -l` et `grep -c '^| `20' docs/migrations-idempotence-audit.md` contre les
   deux sites du total et les trois compteurs de partition du fichier d'audit (P5), `migrations.sha384`.
8. **AC-8 — Règles transversales de l'epic, relues d'un tenant** (une ligne au Change Log par règle, avec la
   commande lancée et son résultat) : (a) **prédicat unique « année servie en documents codés »** : une seule
   définition (85-4a), appelée par 85-5 et 85-7a, aucune copie de la condition (recherche de ses éléments dans
   `crates/` hors de la définition) ; (b) **inventaire fermé des chemins d'écriture des documents** (validation d'une
   facture, d'un avoir, d'un solde, d'une facture fournisseur, complétion d'une pièce importée, contre-passation) :
   chacun passe par `journal_entries::create_in_tx`, donc par les gels des Epics 88 et 84 ; les inventaires des
   fiches (85-4a, 85-5, 85-7a) sont recoupés, un chemin trouvé hors d'eux est une entrée ou une issue ; (c) **aucun nom
   de code du jeu suisse en dur dans le code de production** de l'epic (recherche des noms de code et des chiffres du
   formulaire hors tests, hors données de la migration des Epics 81 et suivants, et hors constantes nommées) ; (d)
   **écriture des taux** (fichier d'epic, § « Écriture des taux », alignée sur la release des Epics 81 à 83) : à l'écran
   (85-4b, 85-5, 85-7b) le nombre par `formatSwissRate` et le « % » du gabarit de la locale (clé `common-vat-rate`), au
   serveur et au PDF (85-4a, 85-6, 85-7a) `kesh_core::accounting::vat_lines::format_vat_rate`, mêmes chaînes —
   `8,1 %` en français, `8.1 %` en allemand (espace ordinaire), `8.1%` en italien et en anglais *(périmé : depuis 85-9, #2053, `8.1 %` dans les trois langues hors français)* ; aucun `formatVatRate`
   frontend ; un PDF figé garde sa forme ; le message de `VAT_RATE_NOT_VALID_AT_DATE` (release, `taux_affiche`) n'est
   pas réécrit par l'epic (85-4b AC-18, 85-7a AC-14) ; (e) **règle d'interface du 2026-12-10** (formulaire de quatre champs ou plus dans un panneau, fiche à
   historique en page entière) aux écrans de l'epic ; (f) **RBAC, multi-société, audit** : chaque route touchée garde
   son rôle et la société de la session, chaque geste qui écrit est audité (`vatCodeId`, `priceType`… aux détails
   existants) ; (g) **i18n** : parité des quatre catalogues (garde verte), aucune clé sans les quatre locales.
9. **AC-9 — Questions à confirmer par le décideur TVA** (rapport de l'epic) : liste unique, reprise des registres et
   des fiches, chacune avec son choix provisoire, sa réversibilité et l'endroit du manuel ou de l'API qui la marque
   « à confirmer » : langue des mentions de la facture (C-0-9) ; Liechtenstein dans le territoire suisse
   (Q-4a-2, `TERRITOIRE_SUISSE`) ; texte d'autoliquidation et mention d'exonération générique (Q-6-1, Q-6-2) ; chiffre
   « 38x » des acquisitions (Q-7a-1) ; et toute autre question « à confirmer » ajoutée par une fiche depuis. Aucune ne
   bloque la release ; aucune n'est présentée au manuel comme certaine.
10. **AC-10 — Epic terminé** : après le dernier commit de code, le **gate complet** (`scripts/gate-ci.sh`, nextest
    comprise) et l'**E2E complet** sont verts sur la tête de la branche, poussée ; les chiffres sont déclarés **tels
    qu'ils ont tourné** (périmètre et commit nommés), les échecs attendus de la KF-029 jugés fichier par fichier
    (`docs/testing.md`). Exception écrite de `CLAUDE.md` (stories closes dans les 48 h qui précèdent la coupure) :
    le gate de la release couvre. Puis `epic-85` passe `ready-for-release` (C-8-6). Un commit qui ne porte que des
    comptes rendus ou de la documentation après l'E2E ne l'oblige pas à repasser ; un commit de code, si.

## Tâches

- [ ] T0 — Étape 0 (§ Dépendances) : lire au code l'état des neuf stories, des Epics 84, 70, 101 et de la fiche 8.3 ;
      relever la dette (AC-1 a, b), retenir au plus trois entrées (AC-1 c), compléter AC-1 en tête de cette fiche,
      repasser la validation sur ce contenu.
- [ ] T1 — Dette retenue (AC-1 d) : tests d'abord, mutations rouges puis rétablies, captures.
- [ ] T2 — Recoupements et interface 8.3 (AC-2, AC-3), état relevé au Change Log, écarts au fichier d'epic.
- [ ] T3 — Règles transversales (AC-8) et questions à confirmer (AC-9).
- [ ] T4 — Manuel (AC-4), `docs/api-external.md` (AC-5), écarts listés au Change Log.
- [ ] T5 — Notes de version (AC-6), registre, statuts, compteurs (AC-7).
- [ ] T6 — Gates et statut `ready-for-release` (AC-10).

## Dépendances (à recontrôler à la validation de contenu et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 85-1 à 85-7b | Toutes `done` et fusionnées dans la branche de l'epic, chacune avec son Dev Agent Record, ses Notes de version, ses choix reportés au registre. Si l'une manque : arrêt, l'orchestrateur décide (la relecture d'un tenant n'a de sens que sur l'epic entier). |
| **D-2** | Epic 84 | Terminé et repris par la branche avant le premier développement de l'epic (fichier d'epic, kickoff) : le gel `VAT_PERIOD_FILED` (84-2) qu'attend l'AC-8 b. |
| **D-3** | 85-3, 85-4b | Signature de la fonction du pied et de la branche `gross` au Dev Agent Record de 85-3 et au fichier d'epic ; constante `TYPES_DE_PRIX_SERVIS` (85-4b, AC-12), sous ces noms. |
| **D-4** | 85-4a, 85-5, 85-7a | Le prédicat unique « année servie en documents codés » sous un nom unique, et leurs inventaires des chemins d'écriture au Dev Agent Record. |
| **D-5** | 85-4a, 85-6, 85-7a | Les questions « à confirmer » (AC-9) écrites sous leurs numéros de registre (C-0-9, Q-4a-2, Q-6-1, Q-6-2, Q-7a-1). |
| **D-6** | Epics 70, 101, 88 | État relevé à T0 (AC-2, AC-3) : entrés ou non dans `main`, fiches 101-4 à 101-6 et 8.3 présentes ou non, story 8.4 présente ou non. Aucune n'est un prérequis : l'absence se traite par la branche « non entrés » de l'AC-2 et par l'AC-3. |

## Dev Notes

### Sécurité, RBAC, multi-société

Aucune route neuve de cette story ; celles que la dette retenue toucherait gardent leurs rôles et la société de la
session (AC-1 d). Aucun texte ne nomme une personne ni une entreprise.

### Pas de dérogation à la règle de splitting

Fiche cadre ; le contenu retenu est borné à trois entrées. Si, à T0, les trois entrées touchent plus de cinq modules
au total ou changent une règle métier, **l'orchestrateur est prévenu** avant le développement (règle de splitting
préventif) et la fiche se découpe ou l'entrée sort vers une issue.

### Project Structure Notes

Aucune migration, aucun PDF, aucun `CHANGELOG.md` (§ Contexte, C-8-8). Les captures, rapports de passe et fichiers
d'issues vivent hors du dépôt (`kesh-gate-logs/`).

### References

- Fichier d'epic `epic-85-documents-codes.md` (§ Story de solde, § Interface avec l'Epic 88, § Règles transversales,
  § Contrat de l'API, § Recoupements) ; registre `epic-85-choix-autonomes.md` ; modèle `84-7-solde.md`.
- `CLAUDE.md` § Priorités des défauts, § Travailler à plusieurs développeurs (Numérotation des versions, Ordre des
  releases), § Versions de l'API, § Review Iteration Rule.

## Notes de version

*À compléter avec la dette retenue (AC-1) si elle change quelque chose pour l'utilisateur ; l'assemblage de celles de
l'epic est l'AC-6.*

## Choix autonomes et questions produit

### Choix

- **C-8-1** — Fiche cadre au kickoff, complétée en fin d'epic (comme la 84-7, écrite après les autres) : inventer de la
  dette avant le code serait faux. Ce qui ne dépend pas du contenu est fixé dès maintenant (AC-2 à AC-10).
- **C-8-2** — Plafond de 3 issues (registre C-0-12).
- **C-8-3** — Le plafond ne compte que la dette **des stories de l'epic** laissée hors périmètre ; les constats sur le
  code d'autres epics (relevés du fichier d'issues à ouvrir : factures fournisseur en TDFN, Epic 86 ; concordance et
  rapport TVA lisant le compte désigné, Epic 83 ; `contacts.country`, déjà tracé) s'ouvrent en issue sans entrer au
  plafond ; la langue de l'avoir imprimé (85-6, déclarée hors périmètre par C-6-7) en est un candidat. Motif : le
  plafond solde ce que l'epic a laissé, non les défauts qu'il a croisés. Réversible (mise au plafond par le
  mainteneur).
- **C-8-4** — Ordre de choix : jamais un P1 ici (release dédiée, `CLAUDE.md` § Travailler à plusieurs développeurs,
  « Numérotation des versions »), puis P2, P3, P4 et
  dette de test ; une entrée par défaut de comportement.
- **C-8-5** — Manuel : la story relit les sections de l'Epic 85 ; le chapitre TVA entier et le guide de l'API relèvent
  de la story 8.4 de l'Epic 88 (#1692), qui dépend de toutes les stories de TVA. Alternative écartée : tout relire ici
  (doublon avec la 8.4).
- **C-8-6** — Statut d'epic : `epic-85` passe `ready-for-release` quand toutes ses stories sont closes et que le gate
  complet et l'E2E complet sont verts sur la tête poussée ; il n'est jamais fusionné de nouveau avec `main` ensuite
  (la branche de release l'intègre).
- **C-8-7** — « Issues peu coûteuses » : aucune prise si la liste n'est pas arrivée avant le développement de cette
  story (précédent 84-7, C-7-9) ; si elle arrive, une ou deux entrées P3 ou P4, déclarées ici avant le développement,
  en plus du plafond.
- **C-8-8** — Ce que la story ne fait pas (§ Contexte) est écrit pour qu'un développeur ne le prenne pas à sa charge :
  la sauvegarde, le tag, la recette de montée et la revue du code d'intégration appartiennent à la release.

### Questions produit

*(Aucune au kickoff.)*

## Recontrôle à l'étape 0 du développement

- **AC-8 (d), écriture des taux** (contrôle ciblé de l'alignement des taux, MEDIUM remédié sans passe de plus) : relire
  le § « Écriture des taux » du fichier d'epic et les AC des fiches (85-4a AC-6, 85-4b AC-18, 85-6 AC-2, 85-7a AC-14)
  avant de contrôler l'epic contre eux ; citer au Change Log la ligne lue.

## Dev Agent Record

### Agent Model Used

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche cadre créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute
  de place). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW** avant
  remédiation, tous issus de la fiche d'origine. MEDIUM remédiés : (M1) aucune clôture d'epic (gate complet et E2E
  complet sur la tête poussée, `epic-85` `ready-for-release`) → AC-10, T6, C-8-6 ; (M2) AC-1 sans sources de la relève,
  sans règle de choix (un LOW du périmètre se corrige dans sa story, un P1 ne passe pas ici, constats d'autres
  epics hors plafond), sans exigence de mutation ni de RBAC, multi-société, audit → AC-1 a à e, C-8-3, C-8-4 ; (M3) AC-4
  sans fichiers nommés et sans frontière avec la story 8.4 de l'Epic 88 (manuel et guide de l'API de la TVA) → AC-4,
  C-8-5 ; (M4) AC-3 vide si la fiche 8.3 n'existe pas (elle n'existe pas) → contrôle contre le fichier d'epic, cinq
  points relus au code ; (M5) AC-2 conditionnel aux seuls epics entrés, 101-5 et #1854 oubliés, rien pour le cas
  « non entrés » → deux branches, points (a) à (f) ; (M6) règles transversales du fichier d'epic (prédicat unique,
  taux, règle d'interface, chemins d'écriture et gels, noms de code en dur, RBAC, i18n) sans aucun contrôle → AC-8 ;
  (M7) questions « à confirmer » sans propriétaire (C-0-9, Q-4a-2, Q-6-1, Q-6-2, Q-7a-1) et notes de version sans
  classement ajout ou rupture → AC-9, AC-6. LOW remédiés : table des dépendances (D-1 à D-6), liste et recompte de
  l'AC-5, notes de version propres, issues peu coûteuses (C-8-7), mutations, « ce que la story ne fait pas » (C-8-8),
  commandes de recompte de l'AC-7. Statut laissé à `drafted` (MEDIUM trouvés, contenu retenu à venir).
- 2026-12-10 — **Validation P2 ciblée sur la P1** (passe ciblée, modèle C ; une lentille, la remédiation de la P1,
  commit `21137e19b`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW** avant remédiation. Vérifié au code et aux fichiers
  (`grep -nF`, `ls`, `git show`) : les sept remédiations de la P1 tiennent sur le fond (fichiers de l'AC-4 présents,
  `crates/kesh-api/tests/audit_acteur_garde.rs` et `audit_label_registry.rs` présents, `crates/kesh-db/src/backup.rs`
  présent, `docs/api-external.md` présent, `crates/kesh-db/migrations.sha384` présent, `journal_entries::create_in_tx`
  présent, `VAT_PERIOD_FILED` au gel de 84-2, fiche 8.3 absente de `epic-88-gels.md` l.43, `#1692` sur la 8.4,
  C-0-4, C-0-8, C-0-9, C-0-12, C-6-7, C-7-9 (84-7), Q-4a-1, Q-4a-2, Q-6-1, Q-6-2, Q-7a-1 au registre ou aux fiches,
  entrée 24 de la 84-7 ; `réinsertion de audit_log` attestée par le fichier d'epic 101 de la branche distante, l.19).
  MEDIUM : (M-P2-1) les renvois « CLAUDE.md § Clôture d'epic » (Contexte, C-8-4, Références) ne mènent pas à la règle :
  « Clôture d'epic » (l.290 de `CLAUDE.md`) porte la revue de projet ; « un epic est terminé », l'exception des 48 h
  sont sous « Ordre des releases », « huit à dix stories » et « un P1 n'attend jamais la fin d'un epic » sous
  « Numérotation des versions » → renvois corrigés (Contexte, Références, C-8-4) ; (M-P2-2) AC-2 omet la modification
  de `backup.rs` de l'Epic 70 (`product_prices` ajoutée à la liste des tables, fichier d'epic 101 de la branche
  distante, l.79), que le recoupement (e) de 101-5 ne couvre pas → point (g) ajouté, « (a) à (f) » devient « (a) à
  (g) ». LOW : (L-P2-1) « liste des issues proposées » n'existe dans aucun document → AC-1 a nomme le fichier
  `issues-a-ouvrir.md` ; (L-P2-2) le Contexte affirmait « se corrige dans la story » comme règle de `CLAUDE.md`, qui
  dit « peut » pour un LOW qui touche la production → la règle est attribuée à la décision du mainteneur du 2026-11-27 *(erroné : voir la P3, M-P3-1)*.
  Remédiés, aucun finding au-dessus de LOW restant à remédier. Statut laissé à `drafted` (MEDIUM trouvés avant
  remédiation ; une passe de plus, sur la seule remédiation, reste à faire). Axes non exercés : la conception finale
  et ses annexes ; le contenu des fiches 101-4 à 101-6 et 70-* (seul le fichier d'epic 101 est lu sur la branche
  distante) ; `VAT_RATE_FROM_CODE` (cité par cinq fiches, absent du fichier d'epic : le recompte de l'AC-5 le tranche).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle B ; une lentille, la remédiation de la P2,
  commit `26aa20513`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW** avant remédiation. Tiennent (relus au code, `grep -nF`,
  `git show`, `sed -n`) : renvois à « Numérotation des versions » (`CLAUDE.md` l.378, l.388 « huit à dix stories », « un P1
  n'attend jamais la fin d'un epic ») et à « Ordre des releases » (l.402, l.405 « un epic est terminé », 48 h) ; « Clôture
  d'epic » (l.290) n'est plus cité nulle part ; point (g) conforme au fichier d'epic 101 de la branche distante (l.79 :
  `backup.rs` +22, `product_prices`) et à la ligne 222 du fichier d'epic 85 ; `issues-a-ouvrir.md` existe ; « (a) à (g) »
  cohérent (le « (a) à (f) » restant, l.270, est l'entrée datée de la P1, laissée). MEDIUM : (M-P3-1) la remédiation
  L-P2-2 a introduit une fausse citation : `CLAUDE.md` (l.284 de ce worktree) dit « Un LOW se corrige dans la story, non en
  issue », sans « peut » — la phrase d'origine de la P1 était juste → Contexte rétabli, avec le lot et la passe ciblée de
  la règle. LOW : (L-P3-1) le nom propre du décideur (consignes de l'epic : aucun nom de personne dans les fichiers
  versionnés) apparu au Contexte et au Change Log de la P2 → « le mainteneur ». Remédiés. Statut laissé à `drafted`
  (MEDIUM trouvé avant remédiation, introduit par la remédiation P2 ; une passe de plus, sur ce seul correctif, reste à
  faire). Axes non exercés : conception finale et annexes ; fiches 101-4 à 101-6 et 70-* ; `VAT_RATE_FROM_CODE`.
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle C ; une lentille, la remédiation de la P3,
  commit `95324eea6`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** avant remédiation. Relus au code et aux fichiers
  (`grep -nF`, `grep -nE`, `sed -n`, `git show`, `ls`) : (1) les renvois à `CLAUDE.md` tiennent : « Numérotation des
  versions » (l.378), « huit à dix stories, solde comprise » et « un P1 n'attend jamais la fin d'un epic » (l.388),
  « Ordre des releases » (l.402), « un epic est terminé » et la sortie des 48 h (l.405), « Versions de l'API » (l.392) ;
  « Clôture d'epic » (l.290) n'est plus cité que dans l'entrée historique de la P2 ; (2) M-P3-1 : la phrase de
  `CLAUDE.md` (l.284, « Un LOW se corrige dans la story, non en issue ») est désormais citée sans « peut », la
  condition de périmètre étant énoncée au Contexte ; (3) L-P3-1 : aucun nom propre dans la fiche, le registre ni le
  fichier d'epic (grep des noms de personne, des identifiants de compte et des chemins de station) ; `issues-a-ouvrir.md` présent ; point (g) conforme à la
  ligne 222 du fichier d'epic 85 et au fichier d'epic 101 de la branche distante (l.79). LOW : (L-P4-1) la remédiation
  M-P3-1 faisait dire à `CLAUDE.md` que la règle vaut « sans réserve », alors que sa l.284 la conditionne au périmètre
  de la story et renvoie le reste en issue → formule remplacée par le renvoi exact à la l.284. Remédié par texte,
  vérifié par `grep -nF`, sans passe de plus. Décompte : 0 finding au-dessus de LOW ; statut passé à `ready-for-dev`.
  Axes non exercés : conception finale et annexes ; fiches 101-4 à 101-6 et 70-* (seul le fichier d'epic 101 est lu
  sur la branche distante) ; `VAT_RATE_FROM_CODE`.
- 2026-12-10 — **Contrôle ciblé de l'alignement des taux** (passe ciblée, une lentille, sur les commits « écriture des taux alignée sur la release ») : AC-8 (d) prescrivait encore « `8,1 %` en français, forme d'avant la v0.26.0 ailleurs », contraire au § « Écriture des taux » du fichier d'epic (MEDIUM) : réécrit — `formatSwissRate` et le « % » du gabarit à l'écran, `format_vat_rate` au serveur et au PDF, mêmes chaînes (`8,1 %`, `8.1 %`, `8.1%`), PDF figé inchangé, message de `VAT_RATE_NOT_VALID_AT_DATE` non réécrit ; recontrôle à l'étape 0 ajouté. Décompte de la passe : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW, sur les sept fiches ; MEDIUM remédiés dans les fiches, LOW consignés au rapport de la passe. Statut inchangé.
- 2026-12-18 — Annotation (décision du coordinateur) : la migration de 85-2 est renommée de `20261214000001` en
  `20261216000001_vat_documents.sql`, avant publication (registre, C-0-18) ; l'AC-6 porte le nouveau nom.
