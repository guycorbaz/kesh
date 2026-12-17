# Story 83-3 — La concordance réelle (fiche mère)

Status: split

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (Epic 81 fusionné ; 83-1 en
validation, non développée ; tête 7e80b426e). Contexte relu au code de cette tête ; les numéros de ligne cités sont
ceux de ce commit. Découpée dès la fiche (règle de splitting préventif) : 83-3a et 83-3b. Le 2026-12-06, la fille d'écran 83-3b a été
regroupée avec celle de 83-4 en `83-3b-concordance-corrections-ecran.md` (C-0-7). -->

## Story

En tant qu'**assujetti à la TVA qui tient ses livres dans Kesh**,
je veux **que Kesh compare, pour une période, l'impôt de mon formulaire de décompte au mouvement complet de mes
comptes de TVA due et d'impôt préalable, et me liste, ligne par ligne, chaque écriture qui explique l'écart**,
afin qu'**une TVA passée hors du formulaire, ou comptée au formulaire hors des comptes de TVA, ne se cache plus
derrière une attestation de cohérence** (#392 : « ce n'est pas une réconciliation, c'est une tautologie »).

- Epic **83** (« Le décompte tiré du grand livre, et son XML », TVA-3 de la conception), story **3.3** de la
  conception (§ 3.2, § 12 ligne 3.3 ; note sur la TVA étrangère § 5.2 ligne TVA-3.3 ; risque 7 du § 11).
- **Issues** : la PR de l'epic portera `closes #392` ; les commits des deux filles portent `refs #392` seulement.
- **Aucune migration.**

## Ce que la conception demande (recopié, fait foi pour le développement)

1. **§ 3.2** — « La concordance compare, pour une période, l'impôt du formulaire au **mouvement complet** des comptes
   de TVA due et d'impôt préalable. Elle ne fait aucune jointure aux documents. Chaque écart se liste ligne à
   ligne : une ligne sur un compte de TVA **sans code** ; une ligne codée `tax` hors d'un compte de TVA ; un groupe
   dont la TVA s'écarte de base × taux de plus d'un centime par ligne ; une écriture de décompte d'une autre période
   (§ 6.3) ; en reçu, le solde des comptes différés rapproché des créances et dettes ouvertes. »
2. **§ 3.2** — « Le test `credit_note_excludes_vat_from_report` (`crates/kesh-report/tests/vat_report_reconciliation.rs`)
   est réécrit pour rougir sur l'ancien comportement. » (Le test est aujourd'hui à la ligne 539.)
3. **§ 9.2** — route `GET /api/v1/vat-periods/:year/:period/concordance`.
4. **Note internationale § 5.2, ligne TVA-3.3** — « la concordance ne lit que les comptes de rôle **suisse** » : une
   ligne sur un compte `Foreign*` n'est pas un écart du décompte suisse.
5. **Risque 7** — « La concordance bruyante : l'historique antérieur à la première année réglée porte des lignes de
   TVA sans code. La concordance se borne aux années assujetties réglées. »
6. **#392** (texte de l'issue) — « comparer le rapport au **solde du compte de TVA due**, sans filtre partagé. Et
   corriger le test, qui grave aujourd'hui le défaut. »

## Découpage (règle de splitting préventif, dès la fiche)

D'un tenant, la story toucherait **six** modules : `kesh-core` (calcul pur), `kesh-db` (lecture du grand livre),
`kesh-api` (service, route, trace), `kesh-i18n` (quatre catalogues), le paquet npm `frontend` (section d'écran) et
`docs/` (`api-external.md`, manuel utilisateur). C'est plus de cinq : découpage.

| Fille | Fichier | Contenu | Modules | Dépend de |
|---|---|---|---|---|
| **83-3a** — Concordance : calcul et route | `83-3a-concordance-serveur.md` | calcul pur, lecture indépendante du grand livre, route `…/concordance`, trace, test #392 réécrit, `api-external.md` | `kesh-core`, `kesh-db`, `kesh-api`, `docs/api-external.md` | 83-1 (service et calcul), 83-2 (retrait de l'ancien rapport et de son test) |
| **83-3b** — Concordance et corrections à l'écran | `83-3b-concordance-corrections-ecran.md` | section « Concordance » de l'écran du décompte, libellés des écarts (quatre locales), manuel utilisateur, captures ; **depuis le regroupement (C-0-7)**, aussi l'écran et le PDF des corrections de l'impôt préalable et de la part non déductible (ex-83-4b) | `frontend`, `kesh-i18n`, `docs/manual/fr`, `kesh-report`, `kesh-api` (libellés du PDF) | 83-3a, 83-4a, 83-2 (écran, PDF) |

Chaque fille reste sous le seuil (quatre et trois modules ; cinq pour 83-3b depuis le regroupement). Les deux se
développent l'une après l'autre ; **83-3a ne touche aucun fichier d'écran** ; 83-3b ne touche aucun fichier Rust de
la concordance (le seul Rust qu'elle touche est le PDF du formulaire, pour les corrections de 83-4).

## Partage avec 83-2 (tranché pour éviter le recouvrement de fichiers) — C-3-1

- **La concordance a sa section à l'écran du décompte, et c'est 83-3b qui la dessine**, non 83-2. 83-2 ne dessine
  aucune concordance (l'ancien bloc « Écart de réconciliation » de `VatReportView.svelte` disparaît avec l'ancien
  rapport, en 83-2).
- 83-3b écrit **ses propres fichiers** (composant, client d'API, types, tests) dans le dossier de fonctionnalité que
  83-2 crée pour l'écran du décompte, et **un seul point de contact** avec un fichier de 83-2 : l'import et la balise
  du composant dans la page (ou la vue) du décompte — deux lignes, déclarées.
- Côté serveur, 83-3a n'écrit **rien** dans `kesh-report` : le calcul vit dans `kesh-core`, à côté du formulaire de
  83-1 ; l'ancien rapport (`vat_report.rs`) et ses tests (`tests/vat_report_*.rs`) sont retirés par 83-2.
- **Le test `credit_note_excludes_vat_from_report` réécrit vit dans `crates/kesh-api/tests/vat_concordance_e2e.rs`**
  (83-3a), sous le nom `credit_note_vat_seen_by_concordance`, avec un commentaire qui cite l'ancien nom et #392.
  L'ancien fichier `crates/kesh-report/tests/vat_report_reconciliation.rs` disparaît avec l'ancien rapport (83-2) ;
  si, au début du développement de 83-3a, il existe encore, 83-3a retire **la seule fonction**
  `credit_note_excludes_vat_from_report` (elle grave le défaut) et le note au Change Log.

## Choix autonomes (C-3-k) — à reporter au registre `epic-83-choix-autonomes.md` par l'orchestrateur

- **C-3-1** — Découpage en 83-3a (serveur) et 83-3b (écran) ; la section d'écran de la concordance est à 83-3b, non à
  83-2 ; un seul point de contact avec la page de 83-2. Alternative : section dessinée par 83-2 (elle devrait
  attendre la route de 83-3a, et deux stories écriraient le même composant). Réversible.
- **C-3-2** — **Le membre « grand livre » se lit par une requête propre**, indépendante de celle du formulaire (aucun
  filtre partagé : c'est le défaut même de #392) : toutes les lignes, codées ou non, des comptes de rôle
  `VatPayable` et `VatRecoverable` (archivés compris), plus les lignes de code `CH` hors de ces comptes, des
  écritures datées de la période calendaire. Alternative : relire `form.lines` (filtre partagé : écartée).
- **C-3-3** — **La concordance s'explique entièrement, ligne par ligne** : pour chaque ligne, l'effet sur le compte
  (mouvement) moins l'effet au formulaire (contributions de la ligne) ; une ligne dont l'un des deux côtés diffère est
  un écart, avec ses deux effets. Par construction, **différence (grand livre − formulaire) = Σ des effets des
  écarts**, au centime près, sur chaque côté — invariant testé en propriété. Un résidu non expliqué est un invariant
  rompu (`500`, journalisé), non un écart. Alternative : comparer deux totaux et laisser l'utilisateur chercher
  (c'est ce que faisait l'ancien rapport). Réversible : une fonction pure.
- **C-3-4** — **Liste fermée des genres d'écart** (`GenreEcartConcordance::ALL`, cinq genres, testée dans les deux
  sens) : ligne sans code sur un compte de TVA ; ligne de TVA codée hors d'un compte de TVA ; ligne de TVA codée sur
  le compte de l'autre côté (ex. une TVA d'achat au crédit de la TVA due) ; ligne codée sur un compte de TVA que le
  formulaire ne compte pas (avec son motif) ; groupe dont la TVA s'écarte de base × taux. Les deux genres du milieu
  ne sont pas nommés par la conception : sans eux, l'invariant de C-3-3 ne tient pas (une ligne codée du mauvais côté
  déplace l'impôt d'un membre à l'autre).
- **C-3-5** — **Écriture de décompte d'une autre période : prévue sans être inventée.** Elle n'existe qu'à l'Epic 84
  (`vat_returns`, rôle `VatSettlement`, § 6.3). Dans 83-3, une écriture qui vire la TVA due vers le compte de
  décompte est une ligne **sans code** sur un compte de TVA, et elle se liste comme telle ; l'Epic 84 ajoutera un
  sixième genre à la liste fermée (et un champ de l'écart qui nomme la période du décompte), en reconnaissant ses
  écritures par leur lien à `vat_returns`. Aucun champ, aucune table, aucun genre n'est déclaré d'avance.
- **C-3-6** — **Comptes différés** (`VatPayableDeferred`, `VatRecoverableDeferred`) : **non lus** par le membre
  grand livre. Le mode reçu est refusé par le formulaire (`409 VAT_FORM_UNAVAILABLE`, `consideration_not_served`,
  83-1 AC-3), donc par la concordance ; le cinquième point du § 3.2 (solde des comptes différés rapproché des créances
  et dettes ouvertes) est à l'Epic 87. Une ligne de rôle `base_deferred` ou `tax_deferred` posée sur un compte de TVA
  suisse (impossible par l'API, possible par un changement de rôle du compte) se liste comme « codée non comptée ».
- **C-3-7** — **Comptes étrangers** (`ForeignVatPayable`, `ForeignVatRecoverable`) : jamais lus ; une ligne de code
  étranger n'entre dans la lecture que si elle est posée sur un compte de TVA suisse (écart « codée non comptée »,
  motif `foreign_code`).
- **C-3-8** — **Bornée aux années assujetties réglées** (risque 7) : la concordance n'est servie que là où le
  formulaire l'est — elle appelle le service de 83-1 et hérite de ses refus (`409 VAT_FORM_UNAVAILABLE` avec ses
  quatre `reason`, `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR`). Aucun code d'erreur neuf. À l'intérieur d'une
  période servie, le mouvement se lit sur la **période calendaire** entière (comme la lecture du formulaire) : une
  ligne de TVA d'un jour non inscrit est un écart, motif `outside_registration` — elle ne se déclare pas, et ne
  disparaît pas sans le dire.
- **C-3-9** — L'écart base × taux **réemploie l'avertissement de la saisie** (`avertissements_du_groupe`,
  `kesh-core/src/accounting/vat_lines.rs:534`, rendue publique), qui compare déjà côté par côté, tolère un centime
  par ligne de base, et applique la part déductible du code (scission de 81-4b : la part non déductible portée à la
  charge, sans code, n'est pas un écart). Il ne change pas la différence (effets nuls) ; une concordance qui ne
  porte que de tels écarts a le statut `amount_deviations_only`, non `balanced`, ni `discrepancies` (risque 9 : un
  écart volontaire reste possible). Alternative : recoder la comparaison (DRY : écartée).
- **C-3-10** — **Comptes désignés et rôles** : jusqu'à l'Epic 85, les factures et avoirs écrivent leur TVA, sans
  code, sur le compte **désigné** (`company_invoice_settings.default_vat_payable_account_id`), que la concordance ne
  lit que s'il porte le rôle `VatPayable`. Si le compte désigné de TVA due ou d'impôt préalable n'est pas celui du
  rôle, la concordance le **signale** (`designatedAccountMismatches`), sans changer ses chiffres. Alternative : lire
  aussi les comptes désignés (deux définitions du « compte de TVA » : écartée ; les contrôles de 81-4b jugent par
  rôle).
- **C-3-11** — Trace `report.generated`, `report_type` `vat-concordance`, mêmes détails que le formulaire ; exigences
  celles du formulaire (tous rôles, clés d'API). Pas d'outil MCP (C-1-13).

## Questions produit (Q-3-k) — à reporter au registre

- **Q-3-1** — Écriture de décompte de **la même** période (Epic 84, § 6.3) : elle vire tout le mouvement de la période
  au compte de décompte et ramènerait le mouvement du grand livre à zéro. L'Epic 84 devra-t-il l'exclure du membre
  grand livre (elle solde la période) ou la lister ? Suivi en 83-3 : rien (elle n'existe pas) ; à trancher au kickoff
  de l'Epic 84.
- **Q-3-2** — La part déductible lue est celle **du code aujourd'hui** (`vat_codes.deductible_pct`), comme à la
  saisie : changer la part d'un code après coup fait apparaître des écarts base × taux sur les écritures passées.
  83-4 (part déductible au formulaire et à la concordance) peut-il dater la part ? Suivi : part du code.
- **Q-3-3** — L'écriture du bilan d'ouverture (`create_opening_entry`, premier exercice) porte, sans code, le solde
  reporté de la TVA due : dans la première période assujettie, elle se liste comme écart « sans code ». Faut-il la
  reconnaître et l'écarter ? Suivi : listée (elle explique honnêtement la différence ; aucun marqueur ne distingue
  aujourd'hui l'écriture d'ouverture).
- **Q-3-4** — Jusqu'à l'Epic 85, **toute** facture validée et tout avoir écrivent une TVA sans code : chaque période
  d'un utilisateur qui facture dans Kesh aura des écarts « sans code » tant que ces écritures ne sont pas recodées
  (Epic 82). C'est le comportement juste (le formulaire ne les compte pas), et c'est ce que la concordance doit
  montrer ; l'écran (83-3b) le dit en une phrase. Rien à décider, sauf si le mainteneur veut un regroupement par
  document à l'écran.

## Notes de version (assemblées depuis les filles)

Voir 83-3a et 83-3b.

## Change Log

- 2026-12-06 — Fiche mère créée (`split`) : 83-3a (serveur) et 83-3b (écran) ; choix C-3-1 à C-3-11, questions Q-3-1
  à Q-3-4.
- 2026-12-06 — Regroupement : la fille d'écran `83-3b-concordance-ecran.md` et celle de 83-4
  (`83-4b-corrections-impot-prealable-ecran-pdf.md`) sont réunies en **83-3b — Concordance et corrections à l'écran**
  (`83-3b-concordance-corrections-ecran.md`), les deux anciens fichiers retirés ; motif : la borne de dix stories de
  l'epic et les fichiers communs (vue du décompte, catalogues, manuel) — C-0-7. Choix et questions inchangés.
