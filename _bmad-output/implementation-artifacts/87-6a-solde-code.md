# Story 87-6a : Solde de l'Epic 87, code et tests

Status: split

*Découpée en 87-6a1 (`87-6a1-solde-serveur.md`) et 87-6a2 (`87-6a2-solde-ecrans.md`) le 2026-12-24, à la validation P1 (H-1).*

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche courte écrite le 2026-12-24
après le découpage de la story de solde 87-6 par le coordinateur de l'epic : **87-6a** (code de production, tests,
outillage, les trois issues du plafond, A-1) et **87-6b** (textes : i18n, documentation, commentaires, notes de version ;
part en dernier). Branche `story/87-6a-solde-code`, partie de `c6ca54fdd` (toutes les stories de l'epic jusqu'à 87-3b et
la reprise de la v0.29.0). Source : le relevé du 2026-12-24 (`kesh-gate-logs/epic-tva/epic-87/87-6-releve.md`, points
numérotés 1 à 28, cités ci-dessous « relevé n° k »), les reprises croisées versées après lui, le rapport de reprise de la
v0.29.0 et la fiche d'origine `87-6-solde.md` (`split`), dont cette fiche reprend la méthode de plafond (AC-2 à AC-6 de
l'origine) sans la recopier. Aucune migration, aucune route neuve, aucun changement de contrat de l'API (un champ de
`details` au plus, déclaré). Choix sous « Choix » (C-6a-k), à reporter au registre par l'orchestrateur.*

## Story

En tant que **mainteneur de Kesh**,
je veux **corriger les reprises de code et de test que les revues de l'epic ont renvoyées au solde, fermer au plus trois
issues de dette choisies d'avance, et établir si une société en contre-prestations reçues qui cesse d'être assujettie
peut encore régler ses factures ouvertes**,
afin que **l'epic entre dans `main` sans dette de code connue qu'on pouvait corriger à bon compte, et que sa seule limite
P2 (A-1) soit soit contournable par un chemin écrit et testé, soit signalée au coordinateur avant le tag**.

## Périmètre et plafond

- **Plafond : 3 issues** (fichier d'epic, § « Story de solde — plafond ») : les trois du relevé § 2, proposées et
  arrêtées par le coordinateur le 2026-12-24 (AC-13 à AC-15). Le plafond **ne porte que sur les issues**.
- **Reprises hors plafond** (décision du coordinateur) : les LOW de revue renvoyés au solde, de nature code de
  production, test ou outillage (AC-1 à AC-9), et les tests de la reprise de la v0.29.0 (AC-10, AC-11).
- **Retiré comme déjà fait** (vérifié au code de `c6ca54fdd`) : relevé n° 14 (bras `(None, None)` de `coder_le_repli`).
  `grep -rn coder_le_repli crates` ne rend plus que le commentaire `invoice_settlements_write.rs:1074` : « l'appel
  défensif de l'Epic 87, `coder_le_repli`, cède à la décision unique de la release » ; le bras rend désormais le repli
  sans code (`:1075-1079`), sans appel à justifier. Le test de ce bras relève de l'AC-10.
- Un P1 trouvé en chemin (erreur d'écriture de TVA en reçu) ne se solde pas : il s'arrête et se signale au coordinateur,
  hors plafond (C-6-3 de l'origine).

## Acceptance Criteria

### A. Reprises de code, de test et d'outillage (hors plafond)

1. **Un message par motif de `VAT_DEFERRED_BALANCE_INCONSISTENT`** (relevé n° 3, fusionné avec le n° 4 : mêmes clés).
   Aujourd'hui `errors.rs:9116-9133` rend un seul texte par pièce (`invoices-settlement-vat-deferred-inconsistent`,
   `supplier-invoices-pay-vat-deferred-inconsistent`) quel que soit `details.reason` (sept motifs). Le message s'aiguille
   sur le motif (clés neuves, quatre locales, repli serveur), y compris au rapprochement
   (`reconciliation-failed-vat-deferred-inconsistent`, `failed-proposal-label.ts`). Les termes « rapprochement groupé » /
   « Sammelabgleich » de ces clés (fr-CH:7032-7033, de-CH:6928-6929, et de-CH:6939 `supplier-invoices-cancel-blocked-
   paid-with-vat-transfer`) deviennent ceux de l'interface (« plusieurs factures », « Mehrere Rechnungen begleichen »),
   quatre locales. `details` inchangé. Test : un cas par motif atteignable (au moins deux motifs distincts, client et
   fournisseur), le texte attendu ; mutation : aiguillage retiré, le test rougit.
2. **Panneau des acomptes** (relevé n° 7, 8 et 13, même composant `VatInstalmentPanel.svelte`) : (a) `onSequenceChange`
   (`:125-128`) revalide `dueDateError` quand l'échéance proposée change (aujourd'hui le refus reste sous un champ rempli) ;
   (b) le bouton *Enregistrer* ne se déplace plus quand le refus disparaît à la sortie du champ (`onblur`, `:286-289`) —
   réserver la place du message, ou tout autre moyen qui garde le premier clic sûr ; constaté à l'écran avant et après,
   captures ; (c) `VatInstalmentPanel.test.ts:228` joue `popstate` avec un `delta` (branche réelle), en plus de la branche
   « url ». Tests Vitest pour (a) et (c), test de position (ou E2E partiel) pour (b).
3. **`EXISTS` corrélé ligne par ligne** (relevé n° 9) : `vat_form.rs:100`, `vat_concordance.rs:77`. Mesurer d'abord
   (année chargée synthétique, `EXPLAIN` et durée, chiffres au Change Log) ; réécrire (jointure ou agrégat préalable) **si**
   la mesure le justifie, à résultats identiques prouvés par les tests du formulaire et de la concordance existants et un
   test d'égalité ancien/nouveau sur le jeu chargé. Sans gain mesuré, rien ne change et le Change Log le dit.
4. **Taux 0 de repli dans `parts_de_solde_eteintes`** (relevé n° 10, en partie traité) : il ne reste que
   `invoice_settlements_write.rs:1364` (`.unwrap_or(Decimal::ZERO)`, code sans taux à la date) et `:1366` (`None =>
   Decimal::ZERO`, code introuvable dans la société). Étape 0 : dire si l'un ou l'autre est atteignable (ligne lue). Non
   atteignable : un test fige le chemin servi et le repli devient une erreur d'invariant (`DbError::Invariant`) plutôt
   qu'une part à 0 %. Atteignable : c'est une écriture de TVA fausse (P1), arrêt et signal au coordinateur (C-6a-2).
5. **Concordance : reste négatif aux périodes intermédiaires** après un geste antidaté sur une pièce écrite en reçu
   (relevé n° 11, 87-3a P7 L-3 ; totaux justes). Étape 0 : reproduire par un test. Reproduit : corriger (le reste d'une
   période ne lit que les gestes datés au plus tard de sa fin) et garder le test ; non reproduit : le test reste, le
   Change Log le dit.
6. **`already_deferred` sur une pièce au reste nul** (relevé n° 12, 87-3a P7 L-4 ; reçu → convenu → reçu,
   `vat_mode_transition.rs:225`) : la pièce au reste différé nul n'est pas dite `already_deferred` (elle est ignorée, ou
   classée selon la règle de 87-3a relue au code). Test de la séquence complète.
7. **Pièce mixte** (relevé n° 15, 87-3a P8 L-3) : `vat_mode_transitions_e2e.rs:1900` ne joue la facture fournisseur à TVA
   d'importation que de convenu à reçu. Ajouter le sens reçu → convenu et la contre-passation de la transition : la TVA
   d'importation n'est jamais différée ni transférée, le reste l'est.
8. **`scripts/recette-montee.sh:429`** (relevé n° 16) : `vat_instalments` ajoutée à `TABLES`, et toute autre table créée
   par les Epics 85, 104, 86 et 87 depuis la dernière recette, relevée par `ls crates/kesh-db/migrations` contre la liste
   (chaque table absente attribuée : ajoutée, ou exclue avec sa raison). Contrôle : `bash -n`, et la liste comparée à
   `SHOW TABLES` d'une base de dev migrée.
9. **En-tête de `LineAttributesDialog`** (87-3b P3 ciblée, N-1, versé après le relevé) : sur une écriture de transition
   (`isVatTransitionEntry`, `LineAttributesDialog.svelte:148`), le texte d'en-tête ne dit plus que le code TVA se
   corrige ; il dit ce qui reste modifiable (texte varié, clé neuve, quatre locales). Test Vitest des deux cas ; capture.

### B. Tests venus de la reprise de la v0.29.0 (à garder s'ils ne sont pas déjà faits par la remédiation de la revue d'intégration ; l'étape 0 le vérifie, ligne lue)

10. **La garde `servi` prouvée par un test** (`invoice_settlements_write.rs:1112-1116`). `t7_quater` (`vat_write_off_e2e.rs:803`)
    attend désormais des lignes codées (année reçue servie). Mutation : forcer `servi = true` ; un test doit rougir — en
    principe `t7_ter_annee_du_solde_en_tdfn_repli` (`:768`, année du solde en TDFN, non servie). Si `t7_ter` reste vert
    (sa ligne de TVA étant refusée plus tôt, rang 5, sans atteindre la garde), ajouter un cas où l'année du solde n'est
    pas servie et où le recodage atteindrait la garde, et prouver la mutation rouge, puis rétablie.
11. **111-2, compte différé devenu parent** : dans une année en reçu, une facture client et une facture fournisseur
    ouvertes portent leur TVA sur le compte différé, qui devient ensuite parent (plus imputable). Tests : règlement
    (encaissement et rapprochement), paiement fournisseur, transition (87-3a), concordance. Attendu, pour chaque geste :
    soit il passe juste, soit il est refusé avec un code et un message qui nomment le compte et le remède (redésigner un
    compte enfant imputable pour le rôle, ou rendre le compte imputable), **et ce remède débloque le geste** (test du
    remède). Un règlement bloqué sans issue est un défaut à corriger ici ; si la correction change une règle métier ou
    touche les comptes, arrêt et signal au coordinateur.

### C. A-1 — fin d'assujettissement avec des factures ouvertes (sur le modèle de la P7 de 87-3a)

12. **Le chemin manuel**. Cas : société en méthode effective, contre-prestations reçues, qui cesse d'être assujettie
    (fin d'inscription au 31 mars, par exemple) avec une facture client et une facture fournisseur ouvertes ; tout
    encaissement daté après la fin est refusé (`VAT_CODE_NOT_REGISTERED`, rang 3, 87-2a § A-1). (1) **Établir si un chemin
    existe**, au code et par un essai : par exemple une écriture codée au dernier jour assujetti qui passe la TVA différée
    des pièces ouvertes en TVA due (et l'impôt préalable différé en impôt préalable), puis l'encaissement après la fin.
    ⚠️ Piège à lever d'abord : les restes différés se lisent sur les écritures **de la pièce** (vente, avoirs, règlements :
    `vat_transfert.rs:196`, `:252`, `:290`), non au solde du compte ; une écriture manuelle sur le compte différé ne les
    éteint pas, et l'encaissement tenterait encore le transfert. Le chemin peut donc passer par un autre geste (règlement
    par compte interne au dernier jour assujetti, puis encaissement hors facture ; ou autre), à décrire tel qu'essayé.
    (2) **S'il tient** : un test de bout en bout — dernier décompte (période qui contient la fin) juste, comptes différés
    à zéro, factures payées, aucune ligne codée après la fin —, et le refus `VAT_CODE_NOT_REGISTERED` du chemin direct
    joué dans le même test ; le message de ce refus en reçu nomme le chemin (clé, quatre locales) ; le chemin est écrit
    pour 87-6b (manuel `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, et `docs/api-external.md`), texte
    fourni au Change Log. (3) **S'il n'existe pas** : **arrêt du développement de cet AC et alerte au coordinateur**
    (rapport : essais faits, refus rencontrés, lignes lues) ; le reste de la story continue. Dans tous les cas A-1 reste
    une issue P2 ouverte, limite connue nommée à la rétrospective et aux notes de version.

### D. Les trois issues du plafond

13. **(87-2a n° 5) Rôles différés au détail d'une écriture** : une ligne `tax_deferred` ne s'affiche plus « TVA · TVA »
    comme une `tax`, et `base_deferred` se distingue de `base` (libellés distincts, quatre locales, sans contrat neuf).
    Test Vitest des quatre rôles ; capture.
14. **(87-5b n° 1) Notice d'écart d'une candidate acompte** : `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS`, servie par 87-5a sur
    `vatLiability.notices` de la candidate et de `accepted[]`, s'affiche sous la ligne proposée et au bilan du
    rapprochement (même phrase que l'écran des acomptes, une seule définition). Test Vitest ; E2E partiel du rapprochement
    si le spec existe ; capture.
15. **(87-5a L-6) Delta d'un rectificatif** : après un rectificatif d'une année annuelle avec acomptes, le résumé des
    acomptes **dit** que le delta du rectificatif se paie à part (mention d'écran seulement, aucun champ neuf au contrat,
    calculs inchangés). Test Vitest ; capture.

### E. Contrôle et gates

16. **Contrôle du plafond** (méthode de l'AC-4 de l'origine) : le Change Log écrit, pour chaque issue retenue, sa ligne
    du relevé § 2, le critère d'éligibilité (i à v de l'origine, AC-2), son rang (relevé § 2, propositions 1 à 3), le test
    qui rougit sans le correctif et la mutation qui le prouve ; puis la ligne **« retenues : 3 ≤ 3 »** (ou moins si une
    issue se révèle non éligible à l'étape 0 : elle passe alors au « laissé ouvert », aucune autre ne la remplace sans
    accord du coordinateur). Contrôle mécanique : nombre de `C-6a-k` de type « retenue » = N. Les reprises (AC-1 à
    AC-11) et A-1 n'entrent pas dans N. Chaque correctif de production rouvre la boucle sur une passe ciblée (règle du
    mainteneur, `CLAUDE.md` § *La passe ciblée*).
17. **Gates** (consigne du 20.12) : nextest ciblée sur les binaires touchés, plus `textes_coherents` et les gardes i18n
    (catalogues changés : `sitesTotal` de `i18n-keys.test.ts` recompté par la garde) ; **nextest complète** dès qu'un
    dépôt `kesh-db` est touché (AC-3, AC-4, probablement AC-5, AC-6, AC-11) ; front complet (`front.sh` : check, lint
    i18n, Vitest, build) et E2E partiel des specs des écrans touchés (AC-2, AC-9, AC-13 à AC-15) ; captures (thème clair)
    de chaque état touché, hors dépôt (`kesh-gate-logs/`). Chiffres déclarés tels qu'ils ont tourné ; jamais « rejoué au
    push ». `scripts/gate-ci.sh` et l'E2E complet restent à la fin de l'epic (coordinateur).

## Tasks / Subtasks

- [ ] **T0 — Étape 0** : relire au code de la tête de branche chaque ligne citée (AC-1 à AC-15), ligne lue au Change
  Log ; vérifier que la revue d'intégration de la reprise v0.29.0 n'a pas déjà fait AC-10 ou AC-11 ; décider AC-4.
- [ ] **T1 — A-1 (AC-12)** en premier : son issue peut changer la suite (alerte au coordinateur).
- [ ] **T2 — Tests d'abord** pour AC-1 à AC-15, mutation rouge puis rétablie.
- [ ] **T3 — Corrections**, une passe ciblée par correctif de production.
- [ ] **T4 — Contrôle du plafond (AC-16)**, table « laissé ouvert » relue.
- [ ] **T5 — Gates (AC-17)** au dernier commit de code, captures.

## Hors 87-6a

| Point | Va à | Raison |
|---|---|---|
| Relevé n° 1 (`vat-settings-deferred-missing`), n° 2 (apostrophes), n° 5 (messages fournisseur de la transition et repli serveur), n° 6 (« premier code », doc et doc-comment `vat_transfert.rs:334`) | 87-6b | textes et commentaires |
| Relevé n° 17 à 23, 27, 28 (`api-external.md`, manuels dont `mise-a-jour-de-kesh.tex`, `presentation-de-kesh.tex:42`, `bienvenue-dans-kesh.tex:30`, `annexes.tex:185`, glyphe « ↔ », amendements de fiche) | 87-6b | documentation |
| Relevé n° 24, 25, 26 (annotations historiques, doc de `differer`, lignes vides de fiches) | 87-6b | commentaires et fiches |
| 87-3b P3 : captures DE de la concordance et IT de la colonne Mode, libellés DE « Supprimer » et « Transition » | 87-6b | textes ; l'AC-9 (code) reste ici |
| `datasheet.tex`, `marketing-brochure.tex` (« à venir »), `website/index.html:185`, grep de « pas encore servi » (README compris) | 87-6b | textes ; le site se publie à la fusion dans `main` |
| AC-7 à AC-15 de l'origine (relecture du manuel et de l'API, notes de version, réalignements 85 et 104, table RBAC, compteurs) | 87-6b | relecture d'un tenant, après le code |
| Texte du chemin A-1 au manuel et à l'API | 87-6b | 87-6a fournit le texte (AC-12 (2)) |
| Règle de l'avoir sous transition vivante ; annulation fournisseur datée du jour (D-19) | laissé ouvert, 87-7 (backlog) | attend la réponse du décideur TVA à Q-3a-4 |
| TDFN et taux forfaitaire en reçu, art. 79, 81, 107 OTVA (87-3a n° 1, 87-2a A-2) | laissé ouvert, epic des transitions de méthode | hors epic |
| `scripts/gate-ci.sh`, E2E complet, PDF, `CHANGELOG.md`, README | fin d'epic et release | coordinateur |

## Table « laissé ouvert » (AC-6 de l'origine)

| Constat (relevé § 2) | Raison | Issue proposée | Label | Priorité |
|---|---|---|---|---|
| 87-2a A-1 (fin d'assujettissement, règlement refusé) | change une règle, touche les comptes (AC-2 iv, v) | « [TVA reçu] Fin d'assujettissement avec créances ouvertes : règlement refusé » (+ le chemin de l'AC-12 s'il tient) | bug | P2 |
| 87-2a A-2, A-5 ; 87-3a n° 1 | règle métier ou epic dédié | à ouvrir (texte du relevé) | bug | P2, P3 |
| 87-5a M-2 (acompte hors rapprochement) ; 87-1a (code d'une ligne différée) | route ou contrat (iii) | à ouvrir | enhancement | P2, P3 |
| 87-5a L-7 (échéances légales perdues) | change la règle de l'AC-15 de 87-5a (iv) | à ouvrir | bug | P3 |
| 87-1b L4 + 87-5b L-1 (FO11, `PagePanel`) | composant commun hors modules (ii) | à ouvrir | bug | P3 |
| 87-4 M4, L9, L11, L17 ; charte 87-5b ; 87-1b L6 ; 87-5b n° 2 ; 87-2a n° 6 ; 87-2b n° 1 ; 87-3a n° 2, n° 3 | hors plafond (rang après les trois retenues) | à ouvrir (textes du relevé et d'`issues-a-ouvrir.md`) | selon le comportement (`bug` seulement s'il est visible et faux) | P3, P4 |

Aucune issue n'est ouverte ni fermée par l'agent ; l'orchestrateur les ouvre.

## Dev Notes

- **Règle du solde de main** (reprise v0.29.0, point 1) : un seul `parts_avec_attributs` (`solde_tva`), qui pose aussi
  `vat_code_id` ; `!differe` de 87-2a gardé ; un solde en reçu ne recode pas le différé. Ne pas rouvrir ces choix.
- **AC-11** : la règle d'imputabilité vient de l'Epic 111 (111-2, `accounts.rs`, `account_parent_change.rs`) ; ne pas
  la changer, seulement dire et débloquer.
- **AC-12** : modèle de la P7 de 87-3a, `fournisseur_le_chemin_apres_contre_passation` (`vat_mode_transitions_e2e.rs`) :
  un chemin n'existe que s'il est joué de bout en bout par un test.
- Modules touchés (au plus) : `kesh-api` (errors, tests), `kesh-db` (`invoice_settlements_write`, `vat_form`,
  `vat_concordance`, `vat_transfert`), `kesh-core` (`vat_mode_transition`), `kesh-i18n` (catalogues), frontend
  (acomptes, rapprochement, journal), `scripts/` : AC-2 (iv) de l'origine tenu module par module, chaque AC dans un seul
  module métier ; pas de dérogation à la règle de splitting.

## Dépendances

- 87-1a à 87-3b fusionnées et reprise v0.29.0 (`c6ca54fdd`) : acquis. Revue d'intégration de la reprise
  (`integ-3b-0290-review`) : son rapport n'existe pas à la rédaction ; l'étape 0 en lit la remédiation pour l'AC-10 et
  l'AC-11.
- 87-6b part après cette story ; l'AC-12 (2) lui fournit le texte du chemin A-1.

## Notes de version

Rien d'assemblé ici (87-6b assemble). Une ligne par point visible :

- *Corrigé* : le refus d'un règlement dont le différé de TVA ne se solde pas dit maintenant la cause précise.
- *Corrigé* : saisie d'un acompte — le refus d'échéance disparaît quand l'échéance proposée change, et le bouton
  *Enregistrer* ne se déplace plus.
- *Modifié* : le détail d'une écriture distingue les lignes de TVA et de base différées.
- *Ajouté* : le rapprochement montre l'écart entre le montant payé et l'acompte facturé.
- *Modifié* : après un rectificatif, le résumé des acomptes dit que la différence se paie à part.
- *Modifié* : la fenêtre des attributs d'une écriture de transition ne propose plus de corriger le code TVA.
- (selon AC-11 et AC-12) le refus et le remède d'un compte différé devenu parent ; le chemin de fin d'assujettissement.

## Choix

- **C-6a-1** (choix) — Plafond : les trois issues arrêtées par le coordinateur (relevé § 2) ; reprises et A-1 hors
  plafond.
- **C-6a-2** (choix) — Une écriture de TVA fausse découverte en chemin (AC-4, AC-11, AC-12) est P1 : arrêt et signal,
  hors plafond.
- **C-6a-3** (retenue) — 87-2a n° 5, rôles différés au détail d'une écriture (rang 1).
- **C-6a-4** (retenue) — 87-5b n° 1, notice d'écart d'une candidate acompte (rang 2).
- **C-6a-5** (retenue) — 87-5a L-6, mention du delta d'un rectificatif (rang 3).

## Dev Agent Record

### Agent Model Used

### Completion Notes List

### File List

## Change Log

- 2026-12-24 — Fiche courte créée (`ready-for-dev`) au découpage de 87-6 en 87-6a et 87-6b (décision du coordinateur).
  Relevé n° 14 retiré comme fait (ligne lue : `invoice_settlements_write.rs:1074`). Points ouverts relus au code de
  `c6ca54fdd` : n° 3 (`errors.rs:9116-9133`), n° 7 (`VatInstalmentPanel.svelte:125-128`), n° 9 (`vat_form.rs:100`,
  `vat_concordance.rs:77`), n° 10 (`invoice_settlements_write.rs:1364`, `:1366`), n° 13 (`VatInstalmentPanel.test.ts:228`),
  n° 15 (`vat_mode_transitions_e2e.rs:1900`, seul cas mixte), n° 16 (`recette-montee.sh:429`, sans `vat_instalments`) ;
  n° 8, 11, 12 non reproduits à la rédaction (étape 0).
- 2026-12-24 — **Validation P1** (`87-6a-validate-p1.md`) : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 9 LOW. H-1 (neuf modules) : fiche découpée en 87-6a1 et 87-6a2, statut `split` ; les MEDIUM et LOW sont remédiés dans la fiche qui les porte (Change Log de chacune). Historique ci-dessus inchangé.
