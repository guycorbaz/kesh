# Story 87-6a1 : Solde de l'Epic 87, serveur et tests

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Fiche courte issue du découpage de 87-6a (`split`) le
2026-12-24, à la validation P1 de 87-6a (H-1 : neuf modules pour un seuil de cinq, `CLAUDE.md` § *Règle de splitting
préventif*). 87-6a se découpe en **87-6a1** (cette fiche : serveur, tests, outillage, A-1) et **87-6a2** (écrans et les
trois issues du plafond, `87-6a2-solde-ecrans.md`) ; 87-6b (textes) part en dernier. Branche `story/87-6a-solde-code`,
partie de `c6ca54fdd`. Source : le relevé du 2026-12-24 (`kesh-gate-logs/epic-tva/epic-87/87-6-releve.md`, « relevé
n° k »), la validation P1 de 87-6a (`87-6a-validate-p1.md`, findings cités H-1, M-k, L-k), la revue d'intégration de la
reprise v0.29.0 (`done/integ-3b-0290-review.md`, 0/0/0/3, LOW-1 et LOW-3 repris ici). Aucune migration, aucune route
neuve ; **un seul ajout au contrat de l'API**, additif : le motif `redeferral_required` de `ignored[]` et son champ
`toReverse` (AC-10), écrit à `docs/api-external.md` par 87-6b. Choix sous « Choix » (C-6a1-k).* *(Annoté le 2026-12-25,
revue P1, M-3 : deux ajouts de plus, additifs, écrits ici à `docs/api-external.md` — `warnings` à la réponse de
l'annulation d'un règlement, le genre d'écart `remaining_after_transition` à la concordance.)*

## Story

En tant que **mainteneur de Kesh**,
je veux **corriger les reprises de serveur et de test que les revues de l'epic ont renvoyées au solde, et établir si
une société en contre-prestations reçues qui cesse d'être assujettie peut encore régler ses factures ouvertes**,
afin que **l'epic entre dans `main` sans dette de serveur connue corrigeable à bon compte, et que sa limite P2 (A-1) soit
contournable par un chemin écrit et testé, ou signalée au coordinateur avant le tag**.

## Modules (cinq)

`kesh-core` (AC-4, AC-10), `kesh-db` (AC-2, AC-3, AC-4, AC-8, AC-10), `kesh-api` (AC-1, AC-5, AC-7, AC-8, AC-9 (tests seuls),
AC-10), `kesh-i18n` (AC-1), `scripts/` (AC-6 ; `docs/testing.md` suit dans le même commit). Aucun écran : ce qui s'affiche des clés neuves est le travail de 87-6a2.

## Périmètre

- **Hors plafond** : toutes les AC de cette fiche (reprises de revue, tests de la reprise v0.29.0, A-1). Les trois
  issues du plafond sont des écrans : elles sont toutes dans 87-6a2, qui porte le seul contrôle du plafond.
- **Retiré comme déjà fait** : relevé n° 14 (`coder_le_repli`) — `grep -rn coder_le_repli crates` ne rend que le
  commentaire `invoice_settlements_write.rs:1074`, l'appel a été retiré par la reprise v0.29.0.
- **Rétabli** (validation P2, M-3) : relevé n° 12 (`already_deferred` sur une pièce au reste nul, ex-AC-6 de 87-6a),
  retiré en P1 puis requalifié : la déclaration par période est fausse (C-6a1-3), **P1** ; **Kesh signale, l'utilisateur
  corrige** (AC-10, décision du coordinateur du 2026-12-24, validation P3) ; l'automatisation (re-différer) va à 87-7.
- Un P1 trouvé en chemin (écriture de TVA fausse) s'arrête et se signale au coordinateur, hors plafond (C-6a1-2).

## Acceptance Criteria

1. **Un message par motif de `VAT_DEFERRED_BALANCE_INCONSISTENT`** (relevé n° 3 et n° 4 ; M-3 ; LOW-1 de la revue
   d'intégration). `MotifIncoherence::as_str` (`kesh-core/src/accounting/vat_transfert.rs:191`, valeurs `:193-198`) rend **six**
   motifs ; côté fournisseur, `grouped_settlement` et `wrong_side` ne se produisent pas (**quatre**). Aujourd'hui `errors.rs:9116-9133`
   rend un seul texte par pièce. Le message serveur s'aiguille sur le motif : une clé par (pièce, motif) atteignable,
   quatre locales, repli serveur ; `details` inchangé. Le texte de **`wrong_side`** (compte différé qui n'a plus le rôle
   `VatPayableDeferred`, `cote_de_la_ligne` de `kesh-db/.../vat_transfert.rs` ~`:394`) dit la cause et le remède
   « rendre au compte différé le rôle *TVA due sur créances ouvertes* dans le *Plan comptable* (champ *Rôle* du compte) »,
   non plus « attributs de ligne » : le rôle se pose au plan comptable (`accounts/+page.svelte:106`,
   `VatPayableDeferred: 'TVA due sur créances ouvertes'` ; champ `account-field-role`, `:1129`), *Paramètres → TVA* ne
   fait que l'afficher et y renvoyer (`VatDeferredAccounts.svelte:100-104`) ; noms relus dans les catalogues au
   développement (le refus reste juste, C-2a-12). Les termes « rapprochement groupé » / « Sammelabgleich » des clés
   serveur `invoices-settlement-vat-deferred-inconsistent` (fr-CH:7032, de-CH:6928, en-CH:6934, it-CH:6929) et
   `supplier-invoices-pay-vat-deferred-inconsistent` (fr-CH:7044, de-CH:6940, en-CH:6946, it-CH:6941) ; les clés du
   rapprochement `reconciliation-failed-vat-deferred-inconsistent` et `reconciliation-failed-supplier-vat-deferred-inconsistent`
   sont à 87-6a2 seule ; `supplier-invoices-cancel-blocked-paid-with-vat-transfer` n'est pas une clé de ce refus et reste
   hors de cette AC) deviennent ceux de l'interface (« plusieurs factures », « Mehrere Rechnungen begleichen »). Tests : en
   table, tous les motifs par pièce (unitaire, `errors.rs`) ; bout en bout `wrong_side` : rôle retiré par la route des
   comptes → refus `wrong_side`, rôle rendu par la même route → 200. Mutation : aiguillage retiré, la table rougit. L'API et le manuel restent à 87-6b ;
   le libellé `failed[]` du rapprochement est l'AC-1 de 87-6a2.
2. **`EXISTS` corrélé ligne par ligne** (relevé n° 9 ; L-3) : `vat_form.rs:100`, `vat_concordance.rs:77`. Mesure par un
   test `#[ignore]` lancé sous `nextest.sh` (`--run-ignored only`) : année synthétique de 10 000 lignes d'écriture
   codées, durée des deux requêtes, écrite au Change Log. Réécriture (jointure ou agrégat préalable) **seulement si** la
   mesure dépasse 500 ms **et** la réécriture la divise au moins par deux ; résultats identiques prouvés par les tests du
   formulaire et de la concordance et par un test d'égalité ancien/nouveau sur le jeu chargé. Sinon rien ne change, le
   Change Log le dit.
3. **Taux 0 de repli dans `parts_de_solde_eteintes`** (relevé n° 10 ; L-1) : restent `invoice_settlements_write.rs:1364`
   (`.unwrap_or(Decimal::ZERO)`) et `:1366` (`None => Decimal::ZERO`). Étape 0 : dire si l'un est atteignable (ligne
   lue), et lire les consommateurs du `rate_percent` (`base` et `impot` portent les montants ; le taux sert la ventilation
   figée `write_off_vat`, `ratePercent`). Non atteignable : un test fige le chemin servi et le repli devient
   `DbError::Invariant`. Atteignable : qualifier l'effet au Change Log (ventilation affichée fausse : P2 ; écriture ou
   déclaration fausse : P1, arrêt et signal) avant de corriger.
4. **Concordance : reste négatif aux périodes intermédiaires** (relevé n° 11, 87-3a P7 L-3 ; L-6). Site probable :
   `kesh-core/src/accounting/vat_concordance_differes.rs` (calcul pur) et sa lecture `kesh-db/.../vat_concordance.rs`.
   Étape 0 : reproduire par un test (geste antidaté sur une pièce écrite en reçu, concordance d'une période
   intermédiaire). Reproduit : le reste d'une période ne lit que les gestes datés au plus tard de sa fin ; test gardé.
   Non reproduit : le test reste, le Change Log le dit.
5. **Pièce mixte** (relevé n° 15, 87-3a P8 L-3) : `vat_mode_transitions_e2e.rs:1900` ne joue la facture fournisseur à TVA
   d'importation que de convenu à reçu. Ajouter reçu → convenu et la contre-passation : la TVA d'importation n'est jamais
   différée ni transférée, le reste l'est.
6. **`scripts/recette-montee.sh:429`** (relevé n° 16 ; L-2) : **toute table applicative** absente de `TABLES`
   (`vat_instalments`, et les plus anciennes comme `vat_years`, `vat_registrations`, `vat_codes`, `vat_return_lines`,
   `vat_return_documents`, `exchange_rates`…) y est ajoutée, ou exclue avec sa raison écrite à côté de la liste. Relevé par
   les `CREATE TABLE` de `crates/kesh-db/migrations/*.sql` (moins les `DROP TABLE`), comparés à la liste ; table de
   comparaison au Change Log. Contrôle : `bash -n`. La liste de ce que la recette couvre (`docs/testing.md`, renvoi de
   `recette-montee.sh:426`) est mise à jour **par cette story**, dans le même commit.
7. **La garde `servi` : témoin positif et commentaire** (M-1, réduite). La mutation « `servi = true` » ne peut rougir aucun
   test réaliste : hors année servie, `decider_codage_du_solde` replie déjà sur `NotRegistered` (rang 3) et
   `TaxLineNotAllowed` (rang 5) (`solde_tva.rs:193-202`, `:336`). Donc : `t7_quater` (`vat_write_off_e2e.rs:803`) reste le
   témoin positif — la mutation `servi = false` doit le faire rougir, jouée et rétablie ; aucun test neuf ; un commentaire
   à `invoice_settlements_write.rs:1112-1116` dit « défense en profondeur, doublée par les contrôles de fond (rangs 3 et 5),
   sans cas réaliste propre » ; le doc-comment de `t7_quater` (`vat_write_off_e2e.rs:800-801`) dit que `t7_ter` tient le
   repli, non la garde.
8. **Compte différé : devenir parent, ou ne plus être imputable** (M-2 ; LOW-3 de la revue d'intégration). (a) Un compte
   différé mouvementé ne peut pas devenir parent : test du refus `ACCOUNT_PARENT_HAS_ENTRIES` (`refuse_unfit_parent_in_tx`,
   `accounts.rs:3830-3849`) au déplacement d'un compte sous lui. (b) Décocher « imputable » sur un compte différé
   mouvementé n'est refusé ni au dépôt (`postable_off`, `accounts.rs:1107-1115`, ne vise que les comptes de change) ni à
   l'écran (dialogue de modification, case `account-edit-dialog-postable`,
   `frontend/src/routes/(app)/accounts/+page.svelte:1146-1150`, `editPostable` → `:434`, PUT full-replace).
   Test : compte décoché → encaissement et paiement fournisseur **200** (`enforce_postable = false`,
   `invoice_settlements_write.rs:464`, `:1216`) ; transition refusée à la confirmation `ACCOUNT_NOT_POSTABLE` avec le
   compte nommé (`vat_mode_transitions.rs:1092`) ; case recochée → transition 200. L'annonce à l'aperçu de la transition
   reste ouverte (« laissé ouvert », P3).
9. **A-1 — fin d'assujettissement avec des factures ouvertes** (M-5 ; modèle : P7 de 87-3a,
    `fournisseur_le_chemin_apres_contre_passation`). Tout encaissement daté après la fin est refusé
    (`VAT_CODE_NOT_REGISTERED`, rang 3, 87-2a § A-1). Les restes différés se lisent sur les écritures de la pièce (vente,
    avoirs, règlements unitaires, achat côté fournisseur : `vat_transfert.rs:196`, `:252`, `:290`) **et sur les sources de
    transition** (`sources_de_transition`) ; une écriture manuelle sur le compte différé ne les éteint pas.
    (1) **Chemin probable, à essayer d'abord** : un règlement par compte interne (`settlement_type = internal_account`,
    `routes/invoices.rs:1569-1578`, `:1605` ; côté fournisseur `routes/supplier_invoices.rs:887`), **pour le montant entier
    dû** (un règlement partiel laisse un reste différé), daté au plus tard du dernier jour assujetti, qui transfère le différé en TVA due par le
    chemin ordinaire ; puis l'encaissement réel, après la fin, sur la banque contre le compte interne, hors facture.
    Conditions à tester : le dernier décompte (période qui contient la fin) n'est pas déposé (sinon `VAT_PERIOD_FILED` :
    le rectificatif est l'issue, à dire) ni gelé (`PERIOD_LOCKED`, gel d'exercice ou de période de l'Epic 88 : refus à
    l'antidatage, à dire) ; le compte interne garde la créance visible (actif, nommé) ; la facture dite
    payée n'apparaît plus aux rappels ni au solde ouvert du client : effet écrit tel quel au Change Log et pour 87-6b ;
    la créance jamais encaissée : son traitement (perte sur débiteur, art. 41 LTVA) est posé au décideur TVA (Q-6a1-2),
    non affirmé ; même chose côté fournisseur
    (paiement par compte interne, impôt préalable).
    (2) **S'il tient** : c'est la **seule** preuve du chemin, un test de bout en bout (décision du coordinateur, validation
    P3) — dernier décompte juste, comptes différés à zéro, factures payées, aucune ligne codée après la fin, encaissement
    bancaire rapproché — avec le refus du chemin direct (encaissement après la fin, `VAT_CODE_NOT_REGISTERED`) joué dans le
    même test, **tel qu'il est aujourd'hui** : aucun texte neuf du refus côté serveur, aucun contrôle anticipé, aucune
    signature changée (H-2 et M-1 de la P3 levés). Le chemin s'écrit au manuel et à l'API par 87-6b, texte fourni au
    Change Log.
    (3) **S'il n'existe pas** : **arrêt de cet AC et alerte au coordinateur** (essais, refus rencontrés, lignes lues) ; le
    reste de la story continue. Dans tous les cas A-1 reste une issue P2 ouverte, limite connue nommée à la
    rétrospective et aux notes de version.
10. **Signaler la pièce à re-différer** (relevé n° 12, 87-3a P7 L-4 ; validations P2 M-3 à P5 ; **P1**, C-6a1-3 ;
    décision du coordinateur du 2026-12-24, validation P5 : **le signalement seul** — Kesh ne re-diffère pas et ne
    dicte aucune écriture ; l'automatisation va à 87-7, P1, planifiée juste après la release de l'epic).
    **Cas** : pièce (client ou fournisseur) écrite en reçu, transitionnée reçu → convenu (sa TVA passée en TVA due ou en
    impôt préalable ordinaires, déclarée), encore ouverte à la transition convenu → reçu suivante. Aujourd'hui
    `vat_mode_transition.rs:364` la range en `already_deferred` (reste différé nul, `ventes` vide : `ventes` ne lit que
    l'écriture d'origine, `vat_mode_transitions.rs:782-810`) ; le motif est faux.
    **Attendu** : la pièce entre dans `ignored[]` avec le **motif neuf `redeferral_required`** (variante de `MotifIgnore`,
    `vat_mode_transition.rs:211`) et un champ neuf `toReverse` (présent pour ce seul motif), le montant sur le **reste dû actuel** (`PieceOuverte::du`,
    `vat_mode_transitions.rs:684`), **figé à la confirmation** : par (côté, code) `{ side, vatCodeId, vatAccountId, base, tax }`. Kesh **n'écrit rien** pour elle ; la
    confirmation reste possible et inchangée pour les autres pièces ; `already_deferred` ne reste que pour une pièce au
    reste différé non nul. Texte : **clé neuve écrite par cette story** dans les quatre catalogues de `kesh-i18n` (au plus près de ce sens), lue
    par 87-6a2 (`i18nMsg`, même clé) ; aucun champ serveur ne la porte : « Kesh ne re-diffère pas la TVA de
    cette facture : elle reste déclarée comme en convenu. Faites vérifier ce point avant de déposer le décompte. » Choix
    de `ignored[]` : la pièce n'est pas proposée et ne bloque rien ; motif et champ sont additifs (contrat écrit par
    87-6b ; écran par 87-6a2).
    **Condition** : reste différé nul, écriture d'origine à lignes différées, et somme signée des transitions vivantes de
    la pièce qui sort du différé sa TVA ou sa base (reçu → convenu non contre-passée ; deux vivantes qui s'annulent ne la
    sortent pas).
    **Calcul** (pièges des P3 à P5, lus au code) : lignes **différées de l'écriture d'origine** — `base_deferred` (base) et
    `tax_deferred` (impôt), par côté et par code ; non les écritures de transition, dont toute ligne `tax` porte une base
    déclarée (`kesh-db/src/repositories/vat_transfert.rs:586`) ; une ligne `tax` à base déclarée de l'écriture d'origine est de la TVA
    d'importation, jamais différée (`vat_received.rs:179-180`) : absente. Prorata **une seule fois** :
    `au_prorata(x, ttc, du)`, reste dû actuel, au centime (1081 = 1000 + 81 : sans paiement 81 / 1000 ;
    540.50 payés avant la première transition, ou entre les deux, → 40.50 / 500 ; 270.25 payés en 2027 → 20.25 / 250).
    Le côté (`side`) d'une ligne différée se lit par `cote_de_la_ligne` (`kesh-db/src/repositories/vat_transfert.rs:394` :
    `VatPayableDeferred` → vente). `toReverse` fait foi (un centime d'écart par règlement possible avec ce qu'a écrit la transition 2027, angle mort A-8).
    `vatAccountId` : **par (code, côté)**, le compte ordinaire où la transition vivante a passé la TVA de ce code de ce
    côté (lignes `tax` de `transition_de_la_piece_in`, `vat_mode_transitions.rs:428`). **Acquisition** : deux entrées pour
    le code, `side = sale` (compte de TVA due) et `side = purchase` (impôt préalable), chacune à son côté et à son compte ;
    la base ne se porte qu'une fois, sur l'entrée du côté de la ligne `base_deferred`, l'autre à `base = 0`. **Code sans
    impôt** : `tax = 0`, `vatAccountId` nul, base seule ; une pièce aux seuls codes sans impôt est signalée aussi.
    **Fournisseur** : pas de paiement partiel (`du = ttc`, `vat_mode_transitions.rs:751`). **Forme canonique** : le motif
    y entre (`X|genre|id|motif`), `toReverse` non.
    **Après la confirmation** (validation P5, H-3) : `transition_tva.rs:137` (`if calcul.posted.is_some() { return
    Ok(calcul); }`) ne sert plus de proposition, donc plus d'`ignored[]`, une fois la transition passée. Le signalement
    est **figé à la confirmation** dans l'audit `vat_transition.posted` : les entrées `redeferral_required` de
    `details.ignored[]` (`routes/vat_mode_transitions.rs:185-189`, aujourd'hui `kind`, `id`, `reason`) portent aussi
    `label` et `toReverse` ; puis la vue d'une transition passée les **relit** de cet audit (`transition_active_in`,
    lecteur des entrées `vat_transition.posted`, `transition_active_in`, `vat_mode_transitions.rs:330`, et `transitions_lues`, `:140`) et les sert dans `posted`
    (champ `redeferrals[]`, même forme que l'entrée d'`ignored[]`, additif). Relu, non recalculé : les montants restent
    ceux du jour de la confirmation, même après un paiement. Une année dont les seules pièces sont signalées n'a rien à
    confirmer : la proposition reste servie, le signalement avec elle.
    **Tests** (`vat_mode_transitions_e2e.rs`, horloge réglable `:55`) : (a) montant signalé juste — client sans
    paiement, paiement partiel avant la première transition, puis entre les deux ; fournisseur sans paiement ;
    acquisition (deux entrées, côtés et comptes justes, base une fois) ; pièce aux seuls codes d'exportation ; pièce mixte
    imposée et exportation ; pièce mixte à TVA d'importation (importation absente) ; (b) **persistance** : confirmer la
    transition (une autre pièce à corriger dans l'année), puis relire `GET /vat-transitions/{year}` : `posted.redeferrals[]`
    porte la même liste et les mêmes montants, y compris après un paiement de la pièce ; (c) **audit** : l'entrée
    `vat_transition.posted` porte `toReverse` et `label` pour chaque pièce signalée ; (d) mutation : `already_deferred`
    rétabli pour ce cas, (a) rougit ; mutation : `redeferrals` non relu de l'audit, (b) rougit. Aucune écriture manuelle
    n'est jouée ni prescrite.
11. **Gates** (consigne du 20.12) : **nextest complète** (dépôts `kesh-db` touchés : AC-2, AC-3, AC-4, AC-8, AC-10) par
    `nextest.sh`, plus `textes_coherents` et les gardes i18n (catalogues changés ; `sitesTotal` de `i18n-keys.test.ts`
    recompté par la garde, avec `front.sh` pour la seule garde i18n) ; aucun E2E (aucun écran). Chiffres déclarés tels
    qu'ils ont tourné. Une passe ciblée par correctif de production (`CLAUDE.md` § *La passe ciblée*).

## Tasks / Subtasks

- [x] **T0 — Étape 0** : relire chaque ligne citée au code de la tête de branche, ligne lue au Change Log ; décider AC-3.
- [x] **T1 — AC-10 (P1) et A-1 (AC-9)** en premier (signal ou alerte possibles).
- [x] **T2 — Tests d'abord** (AC-1 à AC-10), mutation rouge puis rétablie.
- [x] **T3 — Corrections** (la passe ciblée sur chacune revient à la revue de code).
- [x] **T4 — Gates (AC-11)** au dernier commit de code.

## Table « laissé ouvert » (de cette fiche)

| Constat | Raison | Issue proposée (titre) | Label | Priorité |
|---|---|---|---|---|
| Relevé n° 12, l'automatisation (re-différer à la transition, et l'avoir, l'escompte ou la perte d'une pièce déjà transitionnée) | décision du coordinateur : Kesh signale (AC-10), **87-7** automatise, P1, planifiée juste après la release de l'epic ; la limite est **nommée aux notes de version et au manuel par 87-6b** | « [TVA reçu] Pièces déjà transitionnées : re-différer, avoir, escompte » | bug | P1 |
| `SALE_VAT_NOT_FOUND` au solde d'une pièce à plusieurs transitions vivantes (P3 L-2) | lu au code : `tva_de_la_transition_in` rend `None` sauf **une seule** vivante (`vat_mode_transitions.rs:393`), et le solde d'une pièce au reste nul la lit (`invoice_settlements_write.rs:966-972`) : après convenu → reçu → convenu (87-3a), un escompte ou une perte est refusé, rien d'écrit ; même table des états que 87-7 | « [TVA reçu] Solde d'une pièce à deux transitions vivantes : `SALE_VAT_NOT_FOUND` » | bug | P2 (geste refusé sans issue écrite) |
| LOW-3, refus `ACCOUNT_NOT_POSTABLE` à la confirmation non annoncé à l'aperçu | refus épinglé (AC-8 b) ; l'annonce touche l'écran et le calcul de l'aperçu (`comptes_cibles_conseil` ne juge pas les comptes d'origine) | « [TVA reçu] Transition : compte d'origine non imputable refusé à la confirmation sans annonce à l'aperçu » | bug | P3 |
| Relevé n° 11 (AC-4) : une annulation datée de l'achat, alors que la transition a été contre-passée plus tard, laisse un écart `closed_piece_remaining` à la concordance de la période intermédiaire | l'écart est réel au grand livre à cette date et s'éteint à la période de la contre-passation ; formulaire juste | « [TVA reçu] Concordance : écart passager après l'annulation antidatée d'une facture dont la transition a été contre-passée » | enhancement | P3 |
| M-3 (revue P1), les autres chemins qui remettent de la TVA au différé après la transition : dé-rapprochement (unitaire, groupé) et annulation d'un paiement fournisseur | la concordance de l'année au convenu les montre (`remaining_after_transition`) et la transition suivante les signale ; seul l'**avertissement au moment du geste** manque, leurs réponses n'ont pas de `warnings` | *(caduque, 2026-12-25 : portée par la story 87-6c, aucune issue à ouvrir)* | — | — |
| M-3 (revue P1), pièce d'origine **au convenu** (convenu → reçu → convenu), un encaissement de l'année en reçu annulé ensuite | visible à la concordance, non signalée `redeferral_required` (la sortie du différé n'est lue que pour une écriture d'origine différée) ; même table des états que 87-7 | reprise par 87-7 | bug | P2 |
| Un règlement partiel d'une facture dont l'impôt différé n'a pas de base différée passe sans rien transférer ; le refus (`tax_without_base`) ne tombe qu'au dernier règlement (`calculer_transfert`) | règle de 87-2a, constatée à l'e2e de la revue P1 ; données anormales seulement (Kesh n'écrit pas ces lignes) ; le premier règlement ferme alors le geste « dévalidez puis revalidez », et le texte dit de faire vérifier | « [TVA reçu] Impôt différé sans base : refuser dès le premier règlement » | enhancement | P3 |
| 87-2a A-1 | change une règle (AC-9 n'écrit qu'un chemin) | « [TVA reçu] Fin d'assujettissement avec créances ouvertes : règlement refusé » | bug | P2 |

## Dev Notes

- Règle du solde de main (reprise v0.29.0) : un seul `parts_avec_attributs` (`solde_tva`) ; `!differe` de 87-2a gardé.
  Ne pas rouvrir.
- AC-8 : la règle d'imputabilité vient de l'Epic 111 (`accounts.rs`) ; ne pas la changer.
- Pas de dérogation à la règle de splitting : cinq modules.

## Dépendances

- 87-1a à 87-3b et reprise v0.29.0 (`c6ca54fdd`) : acquis. Revue d'intégration de la reprise rendue (0/0/0/3) : LOW-1
  (AC-1) et LOW-3 (AC-8) repris ici ; LOW-2, s'il porte sur un texte, est à 87-6b.
- 87-6a2 part après cette story (clés de l'AC-1, motif `redeferral_required` et `toReverse` de l'AC-10).
- 87-7 (backlog, P1, planifiée juste après la release de l'epic) reprend l'automatisation de l'AC-10.

## Notes de version

Rien d'assemblé ici (87-6b). Lignes visibles :
- *Corrigé* : le refus d'un règlement dont le différé de TVA ne se solde pas dit la cause précise et le remède.
- *Corrigé* : à la transition vers les contre-prestations reçues, une facture déjà passée du reçu au convenu n'est plus
  dite « déjà différée » : Kesh la signale avec la TVA en cause et demande de faire vérifier ce point avant le dépôt.
  *(Remplacée par 87-7b1 : la facture est reprise, 2026-12-26.)*
- *Corrigé* : annuler un encaissement d'avant le passage aux contre-prestations convenues remet sa TVA au différé, où le
  décompte ne la compte qu'au règlement suivant de la facture, à la période de ce règlement ; Kesh le dit à l'annulation, et la concordance de l'année le montre. De même à la validation
  d'une facture client ou fournisseur d'avant ce passage, faite après lui.

## Choix

- **C-6a1-1** (choix) — Toutes les AC de cette fiche sont hors plafond ; le contrôle du plafond est dans 87-6a2.
- **C-6a1-2** (choix) — Une écriture ou une déclaration de TVA fausse découverte en chemin est P1 : arrêt et signal.
- **C-6a1-3** (choix, validation P2 M-3, précisé en P3 L-4) — Verdict : **la déclaration est fausse**. Sur une pièce
  reçu → convenu → reçu encore ouverte, la TVA déclarée en 2027 n'est pas reprise en (2028, 1) ni redéclarée au
  paiement : la répartition par période diffère toujours de l'art. 106 OTVA (sauf paiement dans la première période de
  2028), l'année aussi si le paiement tombe après 2028, et le total — **tant que la créance n'est pas soldée** — si elle
  n'est jamais encaissée (81 déclarés de trop, faute d'une perte sur débiteur corrigée par ailleurs, art. 41 LTVA). P1 :
  Kesh la **signale** (AC-10), sans procédure manuelle (décision du coordinateur, validation P5) ; l'automatisation va à
  87-7 (P1, juste après la release de l'epic) ; la limite est nommée aux notes de version et au manuel (87-6b).

- **C-6a1-4** (choix, développement) — `vatAccountId` : si plusieurs transitions vivantes ont passé la TVA d'un même
  (code, côté) sur des comptes différents, le **premier** lu, dans l'ordre des écritures, est rendu.
- **C-6a1-5** (choix, AC-6) — N'entrent à `TABLES` que les tables que le peuplement de la recette écrit à coup sûr (une table
  vide arrête la recette, code 11) ; toutes les autres sont nommées avec leur raison à côté de la liste.
- **C-6a1-6** (choix, AC-3) — Le taux lu se déduit de la part (`impôt / base`) quand l'historique des taux ne le rend pas,
  au lieu de `0` ; un code absent est un `DbError::Invariant`.
- **C-6a1-7** (choix, AC-4) — L'écart signalé est conservé : il est dans le grand livre (voir Change Log). Le calcul ne change
  pas, un test le fige.
- **C-6a1-8** (choix, AC-2) — Aucune réécriture : le gain maximal, mesuré en retirant l'`EXISTS`, est loin d'un facteur deux.
- **C-6a1-9** (choix, revue P1, M-3) — Signalement seul, sans écriture ni refus : `redeferral_required` dès que le différé
  porte moins que le prorata au reste dû, `toReverse` = l'écart, borné par ce que les transitions ont sorti. Un écart
  négatif n'est pas signalé ; à l'arrondi près, l'écart peut valoir un centime.
- **C-6a1-10** (choix, revue P1, M-3) — L'avertissement de l'annulation nomme la première transition reçu → convenu active
  postérieure au règlement et la TVA que **cette** annulation remet, lue sur sa contre-passation (et non le reste différé de
  la pièce, revue P2 de 87-6a2, L-3) ; une base sans impôt seule n'avertit pas.
- **C-6a1-11** (choix, revue P1, M-2) — Les textes ne prescrivent que des gestes prouvés : dévalider puis revalider **si**
  rien ne l'empêche (les empêchements sont nommés), sinon faire vérifier ce point.
- **C-6a1-12** (choix, revue P1, L-4) — Le taux déduit d'une petite part n'est pas arrondi au taux légal le plus proche, qui
  serait deviné ; la limite est écrite à `taux_de_la_part`.
- **C-6a1-13** (choix, revue P2, M-1) — Une pièce d'une année en reçu validée (ou revalidée) après la transition vers le
  convenu porte le même avertissement que l'annulation, client et fournisseur, à la réponse et à l'audit ; jamais un refus.
- **C-6a1-14** (choix, revue P2, L-5) — Le signalement ne rend pas d'erreur : une lecture impossible laisse une trace
  (`tracing::warn!`) et aucun avertissement. Ses lectures ne posent aucun verrou.
- **C-6a1-15** (choix, revue P2, L-4) — Un seul genre, `remaining_after_transition`, au libellé neutre : la TVA est restée
  au différé dans une année au convenu, que la transition ait été passée ou jamais.

### Questions produit

- **Q-6a1-1** — **Close** (coordinateur, 2026-12-24) : l'art. 106 OTVA fait foi ; la pièce est signalée par l'AC-10 et
  re-différée par 87-7.
- **Q-6a1-2** (validation P2, L-5) — Après la fin de l'assujettissement, une créance réglée par compte interne (AC-9) qui
  n'est jamais encaissée : la perte relève-t-elle d'une correction de l'art. 41 LTVA (TVA déjà déclarée à la fin) ?
  Réponse provisoire : oui en droit, mais après la fin de l'assujettissement aucune période ne la porte dans Kesh ; l'AC-9
  ne l'écrit pas, elle se dit au manuel comme limite (87-6b).

## Dev Agent Record

### Agent Model Used

Modèle A.

### Debug Log References

Journaux hors dépôt, dossier `e876a/` des gates de l'epic. Dernier commit de code : `772e60714`, sur lequel ont tourné :

- `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` : verts ;
- **nextest complète** (profil `ci`) : **10200 passés, 0 échec, 41 ignorés** ;
- `front.sh` : `check`, `lint-i18n-ownership`, Vitest **complet 11186 passés (627 fichiers)**, `build`, verts ;
- `bash -n scripts/recette-montee.sh` : vert ;
- mesure de l'AC-2 (test ignoré), à la main, quatre fois (Change Log).
- **Non joués** : aucun E2E (aucun écran), XSD (ni formulaire ni XML touchés), recette de montée.
- Rouges rencontrés : un avertissement clippy (`explicit_auto_deref`) ; deux attentes fausses de tests neufs (statut
  `reconciled` d'une transaction rattachée ; bloc des différés absent à 2028/2, soldée en convenu).
- **Remédiation P1**, au commit `790251f46` : `fmt`, clippy verts ; nextest complète **10207 passés, 0 échec, 41 ignorés** ;
  front (`check`, `lint-i18n-ownership`, Vitest 11188 en 627 fichiers, `build`) vert.
- **Remédiation P2**, au commit `5dee59761` (dernier commit de code) : `fmt`, clippy verts ; nextest complète **10209 passés,
  0 échec, 41 ignorés** ; front vert, Vitest 11188 (627 fichiers). Aucun E2E joué.

### Completion Notes List

- **Mutations jouées une à une, toutes rouges, code restauré (`touch`)** : (1) `already_deferred` rétabli →
  `signalement_des_pieces_a_re_differer`, `signalement_fige_a_la_confirmation` et le test pur
  `piece_a_re_differer_signalee_au_reste_du` ; (2) `redeferrals` non relu de l'audit → `signalement_fige_a_la_confirmation` ;
  (3) aiguillage des motifs retiré → `vat_deferred_balance_inconsistent_un_message_par_motif` et
  `compte_differe_sans_son_role_puis_rendu` ; (4) `servi = false` → `t7_quater` (et cinq autres tests de
  `vat_write_off_e2e`).
- **Écarts de procédé** : (a) le code des AC-1, AC-3 et AC-10 a été écrit avant que ses tests aient été vus rouges ; le
  rouge des AC-1 et AC-10 est établi par les mutations, **celui de l'AC-3 ne l'est pas** (pas de mutation prescrite) ;
  (b) les tests ajoutés à `vat_mode_transition_tests.rs` l'ont été par une commande d'ajout en fin de fichier, non par
  l'outil d'édition ; les autres sources et les catalogues par l'outil d'édition ; (c) la skill `bmad-dev-story` n'a pas
  été lancée par son outil, ses étapes ont été suivies à la main.
- **Non éprouvé** : la recette de montée n'a pas été jouée (docker interdit à l'agent) ; `bash -n` seul. Le peuplement des
  huit tables ajoutées est déduit de la lecture ; la recette s'arrêtera au code 11 si l'une est vide. À jouer avant la
  release. Le repli du taux (AC-3) n'a qu'un test unitaire, aucun test de bout en bout. *(Annoté le 2026-12-25 : il en a un
  depuis la remédiation P1.)*
- Aucune dépendance de production neuve à `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN` : le test de l'AC-9
  constate seulement le refus `VAT_PERIOD_FILED` déjà en place.
- **Remédiation de la revue P1, mutations une à une, toutes rouges, code restauré** : (5) l'ancien repli du taux (taux actifs
  seuls, puis `0`) → `escompte_apres_la_desactivation_du_taux` (0 au lieu de 8,10) ; (6) taux actifs seuls → le même test
  (8,57 au lieu de 8,10) ; (7) le différé porté non soustrait → `encaissement_annule_apres_la_transition` et le test pur
  `…_l_ecart_seul` (81 au lieu de 40,50) ; (8) genre `remaining_after_transition` retiré → le même et
  `reste_apres_la_transition_vers_le_convenu` ; (9) avertissement retiré → le même ; (10) `tax` = le reste différé de la
  pièce → `deux_encaissements_annules_apres_la_transition` (40,50 au lieu de 24,30 ; c'est le code d'avant le correctif,
  vu rouge avant de l'écrire, non une mutation rejouée après). L'écart (a) ci-dessus est ainsi levé
  pour l'AC-3, et le repli du taux a désormais un test de bout en bout.
- **Écart de procédé de la remédiation** : `vat_concordance_differes.rs`, son fichier de tests,
  `invoice_settlements_write.rs`, `routes/invoices.rs` et, une fois, `vat_mode_transitions_e2e.rs` ont d'abord été édités
  par des scripts, contre la consigne (outil d'édition seulement) ; le diff a été relu ensuite, un champ mal placé corrigé.
- **Revue P4, L-2** : le cas de la facture saine de 2028 (`piece_ignoree_revalidee_apres_la_transition`) est tenu par deux
  gardes indépendantes de `differe_remis_apres_transition_in` (aucune transition postérieure ; aucune TVA différée) ;
  aucune mutation simple ne le fait rougir. Il fixe le comportement, il ne prouve aucune des deux gardes.

### File List

- `crates/kesh-core/src/accounting/vat_mode_transition.rs`, `vat_mode_transition_tests.rs`
- `crates/kesh-db/src/repositories/vat_mode_transitions.rs`, `invoice_settlements_write.rs`
- `crates/kesh-db/tests/vat_form_repository.rs`
- `crates/kesh-api/src/errors.rs`, `src/services/transition_tva.rs`, `src/routes/vat_mode_transitions.rs`
- `crates/kesh-api/tests/vat_mode_transitions_e2e.rs`, `vat_write_off_e2e.rs`, `textes_coherents.rs`
- `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`
- `scripts/recette-montee.sh`, `docs/testing.md`
- Revue P1 : `crates/kesh-core/src/accounting/vat_concordance_differes.rs`, `vat_concordance_differes_tests.rs` ;
  `crates/kesh-api/src/routes/invoices.rs`, `tests/vat_transfert_client_e2e.rs` ; `docs/api-external.md` ;
  `frontend/src/lib/features/invoices/invoice-warnings.ts` (et test),
  `frontend/src/lib/features/vat-form/VatDeferredConcordance.svelte` (et test), `vat-concordance.types.ts`,
  `frontend/src/lib/shared/i18n-keys.test.ts`
- Revue P2, en plus : `crates/kesh-db/src/repositories/invoices.rs`, `supplier_invoices.rs`

## Change Log

- 2026-12-24 — Fiche créée (`drafted`) au découpage de 87-6a (validation P1 de 87-6a, H-1), avec la remédiation de ses
  findings serveur : M-1 (AC-7 réduite), M-2 (AC-8 : parent impossible, cas « imputable décoché », vérifié au code et à
  l'écran, `+page.svelte:1037`), M-3 (AC-1 : six motifs, `wrong_side`, table de tous les motifs), M-4 (ex-AC-6 retirée,
  C-6a1-3, Q-6a1-1), M-5 (AC-9 : sources de transition, chemin probable, conditions, site du message, surfaces), L-1
  (AC-3), L-2 (AC-6), L-3 (AC-2), L-6 (AC-4), L-7 et L-8 (table et dépendances), L-9 (scripts de gate nommés).
- 2026-12-24 — **Validation P2** (`87-6a-validate-p2.md`) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW, prémisses relues au code de
  `c6ca54fdd`. M-1 (AC-1 : remède vers le *Plan comptable*, `accounts/+page.svelte:106`, `:1129`) ; M-2 (AC-9 : site
  `transfert_des_restes_in_tx`, date ajoutée, six appels nommés, un test par surface, garde `letterings_lexical.rs`) ;
  M-3 (retrait de la P1 annulé : déclaration fausse par période, P1, AC-10 neuve, C-6a1-3 et Q-6a1-1 réécrits ; gates
  renumérotés AC-11) ; L-1 (`:191`), L-2 (clés 7033 et 6929 à 87-6a2), L-3 (quatre motifs fournisseur), L-4
  (`account-edit-dialog-postable`), L-5 (montant entier, `PERIOD_LOCKED`, Q-6a1-2), L-7 (`docs/testing.md` par 6a1) ;
  L-6 est à 87-6a2.
- 2026-12-24 — **Validation P3** (`87-6a-validate-p3.md`) : 0 CRITICAL, 2 HIGH, 1 MEDIUM, 4 LOW ; signal de non-convergence
  (P2 MEDIUM, P3 HIGH) déclaré au coordinateur, qui a tranché. H-1 : AC-10 réécrite — Kesh signale (`redeferral_required`,
  `toReverse`), l'utilisateur corrige ; calcul sur les lignes différées de l'écriture d'origine, prorata unique au reste
  dû, importation exclue, somme signée des vivantes, base d'acquisition une fois ; tests client et fournisseur, paiement
  partiel avant et entre, chemin manuel de bout en bout ; automatisation à 87-7. H-2 et M-1 : AC-9 (2) réduite au test de
  bout en bout (aucun texte neuf, aucun contrôle anticipé, aucune signature changée). L-1 : horloge et 2029. L-2 :
  `SALE_VAT_NOT_FOUND` lu au code (`vat_mode_transitions.rs:393`), « laissé ouvert » P2. L-3 : garde lexicale retirée de
  l'AC (sans objet). L-4 : C-6a1-3 précisé. Q-6a1-1 close.
- 2026-12-24 — **Validation P4** (`87-6a-validate-p4.md`) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW. M-1 : forme exacte des deux
  écritures manuelles (E1, E2), contrepartie sur un compte transitoire de bilan, ni compte différé (concordance,
  en-tête de `vat_concordance_differes.rs`) ni produit (résultat) ; encaissement partiel au prorata ; acceptation par les
  rangs de `vat_lines.rs` lue au code, non exécutée, jouée au test (b). M-2 : mode de 2029 fixé en reçu, retour au
  convenu avant le paiement dit dans le texte et tracé à 87-7. M-3 : code sans impôt dans `toReverse` (`tax = 0`,
  `vatAccountId` nul), pièce sans impôt seule signalée, tests. L-1 : fournisseur sans paiement partiel, acquisition,
  importation ; L-2 : `toReverse` fait foi, centime ; L-3 : forme canonique ; L-6 : AC-9 hors de `kesh-db`. L-5 : tenu par
  le coordinateur.
- 2026-12-24 — **Validation P5** (`87-6a-validate-p5.md`) : 0 CRITICAL, 3 HIGH, 1 MEDIUM, 3 LOW ; recyclage sur l'AC-10
  déclaré ; décision du coordinateur : **procédure manuelle E1/E2 abandonnée**, signalement seul. AC-10 réécrite : motif
  et montant au jour de la transition, texte « faites vérifier », côtés d'une acquisition par entrée (M-1), `vatAccountId`
  par (code, côté) (L-3), signalement figé dans l'audit `vat_transition.posted` et relu dans `posted.redeferrals[]`
  (H-3), tests de persistance et d'audit ; test du chemin manuel retiré. H-1 et H-2 tombent avec la procédure ; L-1
  (code de vente sous « Autres codes… ») et L-2 (refus d'E1) sans objet. Automatisation à 87-7 (P1).
- 2026-12-24 — **Validation P6** (`87-6a-validate-p6.md`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM (fiche 87-6a2), 8 LOW. Ici : L-1
  (reste dû actuel, `:684`, figé à la confirmation ; effets écrits pour 87-6b : montant de l'aperçu recalculé à chaque
  lecture tant que rien n'est confirmé, pièce sortie de la liste une fois soldée, `toReverse` hors empreinte (`:608`) :
  un paiement partiel entre l'aperçu et la confirmation change le montant figé sans `VAT_TRANSITION_PROPOSAL_CHANGED`),
  L-3 (Q-6a1-1), L-4 (clés nommées dans les quatre locales, de-CH:6939 retirée), L-5 (clé du texte écrite ici, lue par
  87-6a2), L-6 (citations). **Trend** P1 0/1/6/9, P2 0/0/3/7, P3 0/2/1/4, P4 0/0/3/6, P5 0/3/1/3, P6 0/0/1/8 (CRITICAL/HIGH/MEDIUM/LOW).
  **Clôture à la P6** sur la règle du coordinateur (un MEDIUM sans effet sur un montant se recontrôle à l'étape 0, sans
  passe de plus) ; statut `ready-for-dev`.
- 2026-12-24 — **Étape 0** (lignes relues au code). **M-1 de la P6** (écran, 87-6a2) : `routes/vat_mode_transitions.rs:163`,
  `if proposition.est_vide() {` — une année aux seules pièces signalées ne confirme rien, n'écrit rien, n'audite rien ;
  `services/transition_tva.rs:153`, `if !proposition.est_vide() {`. Le serveur sert donc `pieces` vide, `ignored[]` avec
  `redeferral_required`, et `posted` absent, relu tel quel après une confirmation à vide
  (`signalement_des_pieces_a_re_differer`) : 87-6a2 a de quoi ne pas allumer `aCorrigerSansEtrePassee`.
  Côté d'une ligne différée : `kesh-db/.../vat_transfert.rs:396`, `(PieceRef::Invoice(_), Some("VatPayableDeferred")) =>
  (Cote::Vente, false)`. Rappels : `dunning_eligibility.rs:101`, `AND i.paid_at IS NULL`. Relevé n° 14 : sans objet.
- 2026-12-24 — **AC-2, mesure** (10 000 lignes codées, 5 000 écritures, binaire de test non optimisé, base en mémoire),
  quatre passages : formulaire 489, 519, 459, 527 ms ; concordance 478, 510, 461, 524 ms. Le seuil de 500 ms est à cheval ;
  la seconde condition décide : requête du formulaire en lignes brutes, meilleur de trois, **198 ms avec l'`EXISTS`, 121 ms
  sans**. Une réécriture gagnerait au plus 77 ms, soit bien moins que la moitié : **rien ne change**. Pour la
  concordance, dont l'`EXISTS` est le même, le gain maximal n'a pas été mesuré à part.
- 2026-12-24 — **AC-3** : le taux `0` de repli est **atteignable** (lu au code, non joué de bout en bout) : pièce dont seule
  l'écriture est codée, transitionnée convenu → reçu, soldée après la désactivation de son taux. Le taux se lit désormais
  tel qu'il était, sinon se déduit de la part ; seul `ratePercent` de la ventilation `write_off_vat` était faux (base et impôt portent les
  montants) : **P2**, corrigé. Code absent : inatteignable (clé étrangère `ON DELETE RESTRICT`), devenu un invariant.
- 2026-12-24 — **AC-4** : scénario joué, **écart reproduit, mais non le défaut supposé**. Le bloc ne lit déjà que des lignes
  datées au plus de la fin de la période. Achat 2027 en reçu, transition du 1.1.2028 contre-passée le 30.6.2028, facture
  annulée à la date de l'achat : le grand livre porte vraiment −81 au 31.3.2028, et la concordance le dit
  (`closed_piece_remaining`, pièce nommée) ; 2027 équilibrée, 2028/2 soldée, impôt préalable 2028/1 +81, 2028/2 −81. Aucun
  code changé, test gardé, point laissé ouvert.
- 2026-12-24 — **AC-6, comparaison** : 59 `CREATE TABLE` au squash du schéma (il égale les migrations, tenu par
  `test_schema_guard.rs`) ; **27** à `TABLES` (19 d'avant et 8 ajoutées : `vat_years`, `vat_registrations`, `vat_codes`,
  `vat_rates`, `vat_return_lines`, `invoice_number_sequences`, `credit_note_number_sequences`,
  `journal_entry_number_sequences`) ; **32** hors de la liste, chacune avec sa raison dans le script : 3 comparées à part,
  7 d'état de l'installation, 18 non peuplées (`vat_instalments`, `vat_return_documents`, `exchange_rates` comprises),
  4 au peuplement non garanti. Aucune table non classée.
- 2026-12-24 — **AC-9 : le chemin tient** (`fin_d_assujettissement_le_chemin_par_compte_interne`, `…_ferme_par_un_gel`).
  **Texte pour 87-6b** : « Une société en contre-prestations reçues dont l'assujettissement prend fin ne peut plus régler
  ses factures ouvertes à une date postérieure (`VAT_CODE_NOT_REGISTERED`). Avant de déposer le dernier décompte : (1) réglez
  chaque facture ouverte **pour tout son reste dû**, par compte interne, à la date du dernier jour d'assujettissement, sur
  un compte de bilan créé pour cela (une créance pour les factures clients, une dette pour les factures fournisseur) ; la TVA
  différée passe dans le dernier décompte. (2) Quand l'argent arrive ou part, passez l'écriture banque contre ce compte,
  hors facture, et rattachez-y la transaction bancaire. » À dire avec : la facture est alors **payée** — elle quitte la
  balance âgée (éprouvé) et les rappels (lu au code, non éprouvé), et la créance ne se suit plus que sur son compte ;
  écritures verrouillées à cette date → `PERIOD_LOCKED` ; décompte déposé → `VAT_PERIOD_FILED`, l'issue est de le rectifier ;
  créance jamais encaissée : Q-6a1-2.
- 2026-12-24 — **AC-10, effets pour 87-6b** : tant que rien n'est confirmé, `toReverse` se recalcule à chaque lecture au reste
  dû actuel, et la pièce quitte la liste une fois soldée ; à la confirmation il se fige dans l'audit et se relit dans
  `posted.redeferrals[]` ; il n'entre pas dans l'empreinte : un paiement partiel entre l'aperçu et la confirmation change le
  montant figé sans `VAT_TRANSITION_PROPOSAL_CHANGED`.
- 2026-12-24 — **Développement** : AC-1 à AC-11 réalisées ; choix C-6a1-4 à C-6a1-8 ; gates au Dev Agent Record. Statut :
  `review`.
- 2026-12-25 — **Revue P1** (`87-6a1-review-p1.md`) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW, remédiés (`3abe6f4f5`,
  `0e2a6a72b`, `82e43c480`, `790251f46`). **M-3 reproduit à l'exécution** sur le code non modifié (différé 40,50 après
  l'annulation, concordance 2028/1 équilibrée, 2029 `already_deferred` : 40,50 déclarés pour 81 dus), corrigé en
  signalement seul (C-6a1-9, C-6a1-10). M-1 : test de bout en bout du repli du taux. M-2 : gestes prouvés (C-6a1-11).
  L-2, mesure de la concordance (requête brute, 10 000 lignes) : 230 ms avec l'`EXISTS`, 154 ms sans : aucune réécriture ;
  l'entrée « AC-2, mesure » ci-dessus est ainsi complétée. Limites : dé-rapprochement et annulation d'un paiement
  fournisseur sans avertissement, écart négatif non signalé, centime d'arrondi (table « laissé ouvert », C-6a1-9).
- 2026-12-25 — **Revue P2, ciblée** (`87-6a1-review-p2.md`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. Trend **P1 0/0/3/4 → P2
  0/0/1/5**. Remédiée (`b65a97340`, contrat ; `5dee59761`). M-1 : les textes nomment rapprochement, transition,
  contre-passation et exercice clos, et disent quoi faire si Kesh refuse ; avertissement à la validation (C-6a1-13). L-1 :
  geste de `several_deferred_accounts` prouvé côté fournisseur ; `negative_remaining` et `base_without_tax` partagent celui
  de `tax_without_base`, sans test propre. L-2 : le compte à garder est dit. L-3 : écart de concordance et `toReverse` au
  test des deux annulations. L-4 : libellé neutre (C-6a1-15). L-5 : lecture sans échec (C-6a1-14), contribution lue pour les
  seules pièces nommées par une transition (coût non mesuré).
  Mutations rouges, restaurées : avertissement de validation retiré, client et fournisseur (un test chacun, joués
  ensemble) ; lecture restreinte inversée (quatre tests). La trace d'une lecture impossible est écrite, non assertée.
- 2026-12-25 — **Revue P3, ciblée** (`87-6a1-review-p3.md`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. Trend **P1 0/0/3/4 → P2
  0/0/1/5 → P3 0/0/1/5**. **M-1 confirmé à l'exécution** : la TVA portée au différé après la transition est comptée à la
  période du règlement suivant (2028/2 : 81 client, 81 fournisseur, 40,50 après deux annulations ; 2029/2 en modes alternés),
  non perdue. Texte réécrit (quatre locales, repli, `docs/api-external.md`) : période du règlement, aucune correction à la
  main, faire vérifier ; contre-passer puis repasser la transition n'est pas conseillé, faute de preuve. L-1 : lecture
  rendue impossible dans les transactions de l'annulation et de la validation d'une facture client, gestes aboutis, une trace
  chacun (la validation fournisseur n'a que le test de la fonction). L-2 : audit fournisseur asserté. L-3 : pièce saine de
  2028, aucun avertissement. L-4 : « impôt préalable différé », exercice « antérieur à un exercice clos ». L-5 : modes
  alternés, même texte. Aucune logique de production changée : textes, un commentaire, tests. Gates : `fmt`, clippy verts ;
  nextest complète **10211 passés, 0 échec, 41 ignorés** ; front vert, Vitest 11188 (627 fichiers). Aucun E2E Playwright.
- 2026-12-25 — **Revue P4, ciblée** (`87-6a1-review-p4.md`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW. Trend **P1 0/0/3/4 →
  P2 0/0/1/5 → P3 0/0/1/5 → P4 0/0/0/3 : boucle close.** L-1 : Notes de version et doc-comment de
  `RemainingAfterTransition` disent que le règlement suivant compte la TVA, à sa période. L-2 : noté au Dev Agent Record,
  rien changé. L-3 : différé à zéro et 2029/1, 3, 4 à zéro, assertés. Aucune ligne de code de production. Gates : `fmt`,
  clippy verts, nextest ciblée `binary(vat_mode_transitions_e2e)` (résultat au rapport de la remédiation). Statut : `review`,
  revue close.
- 2026-12-25 — **Intégration** : fusionnée `a7bd106db`, gate d'intégration vert (nextest 10211, Vitest 11234 ; E2E 74/75, attendu périmé de 87-2a corrigé en `3b5e4e4fc`), revue d'intégration 0/0/0/3. Statut passé à `done`.
