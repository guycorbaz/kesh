# Story 85-5 : Diminutions codées — avoirs et soldes

Status: done

Epic 85 « Les documents codés » (TVA-5, stories 5.3 et 5.4 de la conception, réunies : registre C-0-3). **refs #391**
(fermée par l'Epic 83, registre C-0-10). Aucune migration (colonnes de 85-2).

## Story

En tant que **comptable d'une société assujettie**,
je veux **que l'avoir et le solde d'une facture (escompte, perte sur débiteur) écrivent des lignes codées qui héritent
du code et du taux de la vente**,
afin que **la diminution de contre-prestation entre dans le décompte de sa propre période, au bon chiffre (235 pour
une vente imposable, le chiffre de la vente pour une exportation), sans recodage**.

## Contexte

- Conception § 1.6 (« les diminutions de contre-prestation sont codées avec le code de la vente, au débit ; elles
  comptent au chiffre 235 et réduisent le 3xx de leur taux » ; « la ventilation figée des soldes passe d'une
  ventilation par taux à une ventilation par code »), § 4 (ajustement daté de la période où il est comptabilisé,
  art. 41 LTVA).
- Décisions : **une diminution hérite du code de la ligne diminuée** (une exportation diminuée réduit 200 et 220,
  jamais 235 ; le code de diminution est réservé aux ventes imposables — `codes-tva-final.md`, C-1a-15 de l'Epic 83) ;
  **une contre-passation reprend le taux et le code de l'écriture qu'elle annule** ; l'ancien chiffre du formulaire
  reste en usage tant qu'il existe (une diminution d'une vente d'une période ancienne va au chiffre et au taux anciens :
  le formulaire le tient, C-1a-14, Q-1-8 de l'Epic 83, `ventes_anciennes_des_groupes`, `kesh-core/…/vat_form.rs:1519`).
- Formulaire (Epic 83, `kesh-core/src/accounting/vat_form.rs:1453` `contributions_de_vente`) : base d'un code de vente
  au **débit** → 235 et réduction du 3xx ; base déclarée (`vat_base_amount`) d'une ligne `tax` signée par son côté
  (C-1-6, C-1-20 : seulement sans ligne de base dans le groupe ; lu à `vat_form.rs:1685` et `:1707-1721`).
- Avoir : `credit_notes::create_credit_note` (`credit_notes.rs:396`) contre-passe la facture **entière** ; reprend les
  taux des lignes, jugés à la date de la facture (`ensure_rates_valid`, `VatRateBasis::InvoiceDate`, `:499-504` ; choix
  C-2-2 de tva1-2a) ; générateur **`generate_credit_note_journal_lines`** (`:274`), `credit_note_vat_by_rate` (`:198`,
  TVA recalculée **par ligne**). L'écriture de l'avoir est créée par `journal_entries::create_in_tx(…, false)` **sans
  `reverses_entry_id`** : ce n'est pas une « contre-passation » au sens du journal, donc `controle_tva_requis(…,
  contre_passation = false)` (`kesh-core vat_lines.rs:438`, appel `journal_entries.rs:934-947`) lui **applique les
  contrôles de fond de l'Epic 81** dès qu'une ligne est codée (réglage TVA de la date, code actif, valide pour la
  méthode…), avec `codes_avant` vide. 85-1 y lit déjà la TVA sur l'écriture de vente (`sale_vat_lines`).
- Solde : `write_off_invoice` (`invoice_settlements_write.rs:618`), parts `write_off_vat_shares` (`vat.rs:227`, par
  taux, **seul appelant** de production : `invoice_settlements_write.rs:736`), lignes `write_off_journal_lines`
  (`invoice_settlements.rs:396` : débit nature = montant − TVA, fraction de centime au compte d'arrondi, débit TVA par
  part, crédit créance), JSON figé `write_off_vat_json` / `parse_write_off_vat` (`invoice_settlements.rs:489`, `:512`,
  clés `ratePercent`, `baseHt`, `vatAmount`). 85-1 y lit la TVA sur l'écriture de vente.
- **Où `write_off_vat` est lu** (inventaire à la source) : le rapport TVA historique (`kesh-report/src/vat_report.rs:317`,
  agrège par taux), l'export CSV `invoice_settlements` (`kesh-api/src/exports/csv_tables.rs:1975`, la colonne en JSON
  brut), la piste d'audit du solde (`invoice_settlements_write.rs:899`). **Aucune route ne l'expose** :
  `InvoiceSettlementResponse` (`kesh-api/src/routes/invoices.rs:1564`) ne porte ni la ventilation ni son champ, et
  `docs/api-external.md` n'en parle pas. L'annulation d'un solde ne le lit pas (elle contre-passe les lignes de
  l'écriture, `reverse_in_tx`, qui recopie code, rôle, groupe et base déclarée : `journal_entries.rs:4752-4820`).
- Contrôle de l'Epic 81 (`kesh-core vat_lines.rs:595`) : **un code de vente au débit d'une charge est refusé**
  (`VAT_SALE_CODE_ON_EXPENSE_DEBIT`). Le compte de la nature d'un solde (escompte, perte) peut être une charge.
  Rang 10 (`:822-840`) : une ligne de TVA sans base dans un groupe sans ligne de base est refusée **sauf** si elle porte
  une base déclarée.
- Écran existant : le dialogue de l'avoir est une simple confirmation sans lignes
  (`routes/(app)/invoices/[id]/+page.svelte:2281-2310`) ; les lignes d'un avoir se lisent à
  `routes/(app)/credit-notes/[id]/+page.svelte:183-200` ; `WriteOffDialog.svelte` et `InvoiceSettlements.svelte` ne
  montrent **aucune TVA** aujourd'hui (ni par taux ni par code).

## Définitions de la story

- **Écriture de vente codée** : au moins une ligne de l'écriture de la facture porte un attribut `vat` (base **ou**
  TVA). Ce n'est ni « validée après 85-4a » (une facture validée dans une année non servie est non codée, C-0-4), ni
  « porte une ligne de TVA » (une facture entièrement à 0 %, exportations seules, n'a aucune ligne de TVA mais des bases
  codées). Prédicat unique `ecriture_de_vente_codee(…)`, lu sur l'écriture, partagé par l'avoir et le solde ; 85-1 garde
  son propre critère pour ne lire que la TVA. Lecture simple, scopée par `company_id`, **sans refus** : elle ne lit
  rien d'autre que la présence d'un attribut (la garantie C-1-9 de 85-1, « une écriture retouchée ne fait pas refuser
  un solde qui ne corrige aucune TVA », reste vraie). ⚠️ Une écriture de vente **recodée** par le geste « attributs de
  ligne » de l'Epic 82 (`line_attributes.rs:809`) est codée au sens de ce prédicat alors que les lignes du document ne
  portent aucun code (facture d'avant 85-2 : `invoice_lines.vat_code_id` nul) : l'avoir la reprend telle quelle
  (miroir, AC-3) ; le solde la traite à AC-5 (repli signalé, jamais un 409).
- **Document codé** : chaque ligne chiffrée de la facture porte un `vat_code_id`. C'est ce que lit le solde (AC-5), dont
  la ventilation part des lignes du document.
- **Repli sans code** : l'avoir ou le solde s'écrit comme aujourd'hui (lignes sans attribut `vat`).

## Acceptance Criteria

### Règle commune : coder ou replier, jamais refuser (avoir et solde)

1. **AC-1** — Fonction unique (nom au développement ; `kesh-db`, à côté de `vat_lines::controler_tva_in_tx`) qui décide
   du codage d'une diminution, **dans l'ordre**, à la **date de la diminution** (celle de l'avoir ou du solde).
   **Portée** : l'avoir, toujours ; le solde, **seulement** si sa nature corrige la TVA (`nature.corrects_vat()` :
   escompte, perte) **et** si **l'entrée** de la ventilation d'AC-5 compte au moins une part dont la **base arrondie au centime est non nulle** (taxée,
   ou sans TVA : ces dernières ne sont pas dans la **sortie**, AC-7). Frais
   bancaires, reste d'arrondi et escompte dont la base de **chaque** part s'arrondit à zéro ne passent pas par la décision :
   aucune lecture, aucun avertissement, écriture actuelle (même condition que la lecture de la vente de 85-1, C-1-9).
   0. **Réservée à 86-4a** (point d'accroche, C-5-15 ; 85-5 ne l'écrit pas) : avant l'étape 1, 86-4a lit la forme de la
      vente et traite les cas de son AC-13 : (a) et (b) (date au taux net, `ServiAuTauxNet`) et (c) (vente au taux
      net contre-passée à une date hors du taux net, que les étapes 1 à 4 ne peuvent pas atteindre) ; tout le reste
      continue aux étapes 1 à 4. Pour que l'insertion ne change aucune autre ligne de cette fiche, la fonction
      de décision est écrite ainsi : (i) elle reçoit **les lignes de l'écriture de vente déjà lues** par
      `invoice_settlements::sale_entry_lines` (AC-3), **lues une seule fois** par l'appelant (l'avoir ou le solde)
      et passées à la suite sans relecture, et le statut de la date ; l'étape 1 et le prédicat
      `ecriture_de_vente_codee` sont des fonctions pures de ces lignes ; (ii) elle rend un **type somme à
      variantes nommées** (écrire la liste au développement : coder, replier avec ou sans avertissement, au minimum), que les
      appelants (`create_credit_note`, `write_off_invoice`) lisent par un `match` **exhaustif sans bras par défaut**, si bien que
      la variante de 86-4a fait rougir la compilation de ces deux sites ; (iii) les étapes 1 à 4 s'enchaînent dans une
      suite d'étapes ordonnée où l'étape 0 s'insère **en tête** sans toucher aux suivantes ; une issue de l'étape 0
      n'évalue aucune des étapes 1 à 3 (elle lit le **même** statut, reçu en paramètre, sans le relire) ; le
      **jugement du gel** de la version codée (celui du paragraphe « Le gel n'est jamais contourné par le repli »
      ci-dessous) est une fonction **séparée des contrôles de l'étape 4**, appelable par l'étape 0 sans passer par les
      étapes 1 à 3 (elle reçoit les lignes de la vente déjà lues (i) et la date de la diminution, en dérive l'état de
      la version codée — date, comptes, présence d'un code : `EtatEcriture`, `kesh-core freezes.rs:553` — sans passer
      par les contrôles, et s'appelle à la même position que l'étape 4, paragraphe « Position » ci-dessous) : l'étape 4
      appelle les contrôles puis cette fonction ; 86-4a n'appelle **que** cette fonction au
      cas (b) (« jugement de la version codée avant repli, celui de 85-5 AC-1, inchangé ») : appeler aussi les
      contrôles y rendrait un refus de rang 4 (codes de la vente non valides pour la méthode de la date) donc un
      avertissement `code_unusable` au lieu de `sale_method_differs`. Elle s'en passe au cas (c), dont l'écriture sans
      code est jugée par `create_in_tx` comme toute écriture (86-4a, AC-20).
   1. écriture de vente non codée (pour le solde : ou document non codé, AC-5) → repli ; **avertissement**
      `VAT_DOCUMENT_NOT_CODED`, `details.reason = "origin_not_coded"`, **si et seulement si** le verdict du prédicat lu
      pour les étapes 2 et 3 (même statut, même lecture) rend vrai
      `ServiceDocumentsCodes::est_assujetti_en_methode_effective()` (85-4a AC-8, C-4a-26) ; sinon aucun avertissement
      (la diminution d'une vente non codée ne se compte pas au 235 : le recodage de l'Epic 82 traite l'origine et la
      diminution ensemble — C-5-2). **Aucune variante du verdict n'est énumérée ici** (lire `Servi` ou
      `NonServi(Received)` deviendrait faux dès que 86-4a range le taux net dans `Servi` : alternative écartée par
      C-4a-26) ; 86-4a et 87-1a font évoluer le verdict et l'accesseur dans le prédicat seul (C-4a-20), et 86-4a
      enveloppe la décision pour le taux net et le taux forfaitaire (C-5-13) ;
   Les étapes 2 et 3 sont **une seule lecture** du prédicat partagé de 85-4a (AC-8, C-4a-20),
   `kesh_core::accounting::vat_lines::service_documents_codes(&statut)`, le statut lu par
   `vat_settings::status_at_on` à la date de la diminution, dans la transaction ; **aucune copie** de la condition ici
   (ni test de méthode ni de mode écrit dans les dépôts de 85-5) :
   2. `ServiceDocumentsCodes::NonAssujetti` (date non assujettie) → repli, **sans** avertissement (C-0-4) ;
   3. `ServiceDocumentsCodes::NonServi(raison)` (année non servie en documents codés) → repli +
      `VAT_DOCUMENT_NOT_CODED`, `details.reason = raison.code()` (`net_tax_rate` \| `flat_rate` \| `received`, mêmes
      valeurs que 85-4a AC-9 ; la priorité de la méthode sur le mode est écrite **dans le prédicat**, non ici) ;
      `Servi` → étape 4. Le verdict se lit par un **`match` exhaustif sans bras `_`** sur `ServiceDocumentsCodes`
      (et `raison` par `raison.code()` seul, jamais par ses variantes) : la variante `ServiAuTauxNet` et la forme
      `Received { au_taux_net }` que 86-4a ajoute (86-4a AC-2, C-4a-7) font rougir la compilation de ce site, au lieu
      d'être prises en silence pour `Servi` ou pour le repli (la clause de l'étape 1, elle, passe par l'accesseur).
      **Interfaces** (C-5-12, C-5-13) : 87-1a étend le prédicat au mode
      reçu en méthode effective et retire la raison `received` d'ici sans autre changement de cette fiche ; 86-4a
      enveloppe cette décision pour les années au taux net ou forfaitaire ;
   4. sinon, les lignes codées sont construites et **jugées par les contrôles de l'Epic 81** (`controler_tva_in_tx`,
      sans écrire) : un refus de rang 2 à 8, rang 6 bis compris (code désactivé depuis la vente, code non valide pour
      la méthode, compte de produit retypé en charge depuis…) → repli + `VAT_DOCUMENT_NOT_CODED`,
      `reason = "code_unusable"`, `details.refusal` = le code stable du refus ; un refus de rang 1 (code inconnu : la
      clé étrangère de la vente l'exclut), 9 ou 10 est un défaut de construction → `DbError::Invariant` (500), jamais un
      repli.
   **Le gel n'est jamais contourné par le repli** : avant tout repli de l'étape 4, le gel de l'Epic 84 juge la version
   **codée** (`vat_gel_facts`, `Lecture::Verrouillante`, comme l'étape 1-tva de `create_in_tx`) ; une période déposée →
   `409 VAT_PERIOD_FILED`, la diminution n'est pas écrite sans code. **Position** : le jugement de l'étape 4 (contrôles
   et gel) se fait **après** les verrous du flux — avoir : après l'étape (5) de `create_credit_note` (comptes (3 ter),
   exercice (4), séquence (5)) ; solde : après l'exercice (6) —, juste avant `create_in_tx`, pour garder l'ordre
   « exercice, comptes, puis `vat_returns` en partagé » (C-0-13) ; les comptes verrouillés sont les mêmes pour la
   version codée et pour le repli (lignes lues sur la vente, AC-3 et AC-5), si bien qu'un repli décidé après les
   verrous n'a rien à verrouiller de plus. Les étapes 1 à 3 sont décidées sur le statut de la date (aucune ligne codée
   n'est jugée, aucune TVA n'est déclarée).
   Les réponses de `POST /api/v1/credit-notes` et de `POST /api/v1/invoices/{id}/write-off` portent les avertissements
   dans un champ additif **`warnings`** — le nom des réponses d'écriture (`JournalEntryResponse.warnings`,
   `routes/journal_entries.rs:281`) et des réponses de facture de 85-4a (AC-6, C-4a-12) ; tableau vide si rien.
   Forme : celle de 85-4a AC-6 pour un avertissement de document (`{code, details}`, sans `line`). **L'audit** de la
   création de l'avoir (`credit_notes.rs:929-943`) et du solde (`invoice_settlements_write.rs:899`) porte les mêmes
   avertissements en `vatWarnings` (conception § 0, principe 5 ; 85-4a AC-6) et, pour une écriture codée, rien de plus
   (les attributs sont sur l'écriture). L'écran les montre après l'émission (AC-11).
   **Avertissements base × taux de l'Epic 81** (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`, rendus par
   `create_in_tx` dans `vat_warnings`, comparés au taux **à la date** : `kesh-core vat_lines.rs:641-654`) : **non
   repris** dans les réponses ni l'audit de l'avoir et du solde (C-5-8). Ils avertiraient à tort toute diminution d'une
   vente à l'ancien taux (une vente de 2023 à 7,7 diminuée en 2026 : attendu 8,1), ce que l'Epic 83 a refusé de faire
   (Q-1-8, interprétation de `epic-83-choix-autonomes.md:674` : « avertir aussi la diminution : bruit sur une écriture
   juste ») ; les montants de l'avoir sont ceux de la vente, contrôlée à sa date, et ceux du solde leur prorata.

### L'avoir

2. **AC-2** — Chaque ligne d'avoir (`credit_note_lines`) porte `vat_code_id`, `vat_rate`, `price_type` et le compte de
   produit de sa ligne de facture ; `credit_notes.vat_rounding` celle de la facture. **Ces recopies sont écrites par
   85-2** (AC-9, « copies d'identité », `create_credit_note`) : 85-5 n'y touche pas et bâtit **la règle et ses
   tests** (le taux reste jugé à la **date de la facture**, règle existante conforme à la décision : un avoir daté après
   un changement de taux garde le taux de la facture). Type de prix : seul `net` existe tant que la story 8.3 de
   l'Epic 88 n'est pas livrée (C-0-7) ; l'avoir **lit l'écriture de vente** (AC-3) et ne recalcule rien depuis le prix,
   si bien que l'avoir d'une ligne TTC n'exige **aucun** calcul de 8.3 (interface du fichier d'epic : « reprise du type
   par la diminution, déjà portée par 85-5 » — portée ici par la copie du type et par la lecture de l'écriture).
3. **AC-3** — **Écriture de vente codée, repli non décidé** : l'écriture de l'avoir, **datée de l'avoir**, est le
   **miroir ligne par ligne de l'écriture de vente** — lue sur l'écriture (gelée, comme la créance et l'arrondi,
   `sale_receivable_account`, `sale_rounding_account`), non recalculée depuis les lignes de la facture. **Source** : un
   lecteur unique des lignes de l'écriture de vente (`invoice_settlements::sale_entry_lines`, nom au développement, à
   côté de `sale_vat_lines` et mêmes conventions : portée par `je.company_id`, aucun verrou, ordre de `jel.id`), qui
   rend pour chaque ligne le compte, le débit, le crédit et ses attributs `vat` (code, rôle, groupe, base déclarée) —
   `SaleVatLine` de 85-1 porte le rôle (`vat_role`, C-1-10 de 85-1) mais ni la base déclarée, ni les lignes de base ; 85-5 ne l'étend pas au-delà de ce rôle.
   Le miroir inverse débit et crédit de chaque ligne et garde son compte et ses attributs : chaque ligne de base au
   débit avec son compte, son code, son rôle et son groupe ; chaque ligne de TVA au débit sur son compte, son code, son
   groupe et sa base déclarée éventuelle ; créance au crédit ; arrondi inversé (une écriture qui ne garde le signe
   d'aucune ligne ne peut pas se déséquilibrer). Raison de la lecture : une facture `per_rate` (85-3) a une TVA qui
   n'est pas la somme des TVA par ligne que recalcule `credit_note_vat_by_rate` ; seul le miroir annule exactement.
   **Recoupement**, avant d'écrire : (i) `sale_vat_lines` (85-1) se retrouve, avec `expected` = la TVA du pied de la
   facture (règle de la facture, 85-3), et ses lignes sont exactement les lignes de TVA lues (comptes et montants) —
   donc la TVA de l'écriture d'avoir égale celle de son document ; (ii) la créance et l'arrondi lus sont ceux de
   `sale_receivable_account` et `sale_rounding_account` ; (iii) le total des bases au débit par compte égale le total
   des lignes de la facture par compte (D5 de la Story 16-1a) ; (iv) le total au débit égale le total au crédit ; sinon
   `409 SALE_VAT_NOT_FOUND` (code de 85-1, son message vaut pour « la TVA ou les bases de la vente ») et rien n'est
   écrit. Une vente recodée par l'Epic 82 (définitions) passe ce recoupement comme une autre : ses comptes et montants
   n'ont pas changé ; les lignes de l'avoir (document) gardent alors les codes recopiés de la facture (nuls), l'écriture
   porte ceux de la vente (c'est elle qui compte au formulaire). L'ensemble des comptes verrouillés
   en (3 ter) est celui des lignes lues (comptes de produit, de TVA, créance, arrondi), hors changement de mode (AC-3 (b), C-5-12) : `credit_note_emits_vat` ne sert
   plus à le décider pour une écriture codée.
   Le formulaire compte l'avoir dans la période de l'avoir : 235 et 3xx réduit pour une vente imposable, 200 et 220
   réduits pour une exportation (test d'intégration avec `calculer_formulaire`, deux cas). Test « s'annulent compte par
   compte **et code par code** » (étend le test existant de la Story 16-1a, D5). L'écriture n'est **pas** liée à
   l'écriture de vente par `reverses_entry_id` (comportement actuel, C-5-6) : le formulaire la lit comme une
   diminution ordinaire, ce que `ventes_anciennes_des_groupes` sait faire sans le drapeau.
   **Interface avec le mode reçu (87-1a, AC-7 ; C-5-12)** : quand le mode change entre la vente et l'avoir
   (convenu ↔ reçu), la règle est **écrite par 87-1a**, par la fonction unique `appliquer_mode_recu_aux_lignes` ; 85-5
   n'en duplique rien et lui ménage trois choses : (a) le lecteur `sale_entry_lines` rend le **rôle** de chaque ligne
   sous un type **extensible** (87-1a y ajoute `tax_deferred` et `base_deferred`) et le miroir **recopie** le rôle lu
   (inversé de côté seulement), sans le nommer en dur ; (b) le miroir se construit en une liste de lignes (`Vec<NewJournalEntryLine>`)
   **modifiable jusqu'au jugement** d'AC-1 étape 4 : le point d'appel de la fonction de 87-1a et le verrouillage des
   comptes que le mode change sont **écrits par 87-1a** (AC-7 : en reçu → convenu, le compte de TVA due des réglages
   entre dans le verrou de (3 ter) ; en convenu → reçu, les candidats différés se lisent en partagé juste après (3 ter),
   avant l'exercice (4)) ; 85-5 garantit seulement que les contrôles et le gel de l'étape 4, faits après l'étape (5),
   jugent la liste **finale** ; (c) le recoupement ci-dessus se fait **sur le miroir
   avant ce point d'appel**, contre la vente (rôles et comptes de la vente) : il ne juge jamais la version du mode de
   l'avoir.
4. **AC-4** — **Repli de l'avoir** (AC-1 : écriture de vente non codée — toutes les factures d'avant l'epic et celles
   des années non servies —, date non assujettie, année non servie à la date de l'avoir, code inutilisable) : l'avoir
   garde l'écriture actuelle (lignes sans code ; TVA sur le compte de la vente, 85-1 ; TVA recalculée par la règle
   existante), et porte, selon le cas, l'avertissement d'AC-1. Coder l'avoir seul d'une origine non codée compterait une
   diminution sans vente au décompte. Une vente au taux net ou forfaitaire, et l'avoir daté d'une telle année, relèvent
   de 86-4a (C-5-13) : ce repli ne les attrape pas une fois 86-4a livrée.

### Le solde

5. **AC-5** — `write_off_vat_shares` devient **une seule fonction** de ventilation par code (pas de seconde fonction à
   côté) : entrée, une liste `(code_id: Option<i64>, taux, base HT, TVA)` lue sur le pied de la facture **avec sa
   règle** (85-3 ; `per_line` pour les pièces existantes, montants inchangés) — les `par_code` de chaque `par_taux`
   quand l'écriture de vente **et** le document sont codés (définitions), les `par_taux` (`code_id = None`) sinon —, au
   prorata du montant soldé sur le total figé de la facture (`Pied.total`, arrondi compris : la créance) ; chaque part
   porte `vat_code_id` (`Option`), le taux, la base et la TVA, arrondies au centime, les parts à TVA nulle **omises de
   la sortie**, le reliquat laissé au compte de la nature (comportement actuel). Les entrées à base non nulle et TVA
   nulle (exportation…) restent visibles à l'appelant dans l'entrée : c'est là qu'AC-7 les lit. Pour une facture
   codée, chaque part est **rapprochée de la ligne de TVA de la vente de son code** (`sale_vat_lines`, 85-1, forme
   codée) : c'est elle qui donne le compte — ce qui lève la limite « un seul compte de TVA » de 85-1 (C-1-6, AC-6) ; un
   code sans ligne, ou une TVA du pied par code qui ne se retrouve pas au centime sur les lignes de TVA de ce code →
   `409 SALE_VAT_NOT_FOUND`, rien d'écrit. **Écriture codée sur un document non codé** (vente recodée par l'Epic 82,
   définitions) : la ventilation ne connaît pas les codes ; repli (lignes actuelles, 85-1) + `VAT_DOCUMENT_NOT_CODED`,
   `reason = "origin_not_coded"` dans les conditions de l'AC-1 étape 1 (société assujettie en effective à la date) — jamais un 409 : le recodage de
   l'Epic 82 traite la diminution comme il a traité l'origine (C-5-2). `VatRateShare` reçoit
   `vat_code_id: Option<i64>`.
6. **AC-6** — **Lignes du solde d'une facture codée** (repli non décidé) : par part, une ligne de **TVA** au débit sur le
   compte de TVA de la vente (85-1), **le rôle lu** sur cette ligne (`SaleVatLine.vat_role`, l'un des rôles de
   `SALE_VAT_LINE_ROLES` de 85-1, C-1-10 ; aujourd'hui `VatLineRole::Tax`), recopié et jamais écrit en littéral, code de la vente, `vat_group` = numéro du groupe de ce code
   **dans l'écriture du solde** (1, 2… dans l'ordre des codes de la vente ; les groupes d'une écriture sont propres à
   l'écriture), `vat_base_amount` = la **base de la part** (strictement positive, arrondie au centime ; contrainte
   `chk_jel_vat_base_amount`), **sans ligne de base codée** ; le compte de la nature reste une ligne ordinaire sans code
   (montant − TVA, comme aujourd'hui), de même que la fraction de centime. Motif (C-5-1) : le compte de la nature peut
   être une charge, où un code de vente au débit est refusé (`vat_lines.rs:595`) ; la base déclarée porte la
   diminution au formulaire (C-1-6, C-1-20 de l'Epic 83 : base déclarée sans ligne de base ; rang 10 satisfait par la
   base déclarée). Les contrôles de l'Epic 81 passent (test) : aucun refus. La comparaison base × taux de la part
   (`tolerance_base_par_taux(1)`) n'est **pas** garantie dans le centime — la base et la TVA d'une part sont arrondies
   chacune au centime et la TVA du code l'est déjà au pied, si bien que l'écart peut atteindre un peu plus d'un centime
   (≤ 0,005 + 0,005 + 0,005 × taux) ; ce n'est qu'un avertissement, non repris (AC-1, C-5-8). Facture non codée ou
   repli (AC-1) : lignes actuelles. *(Amendé par **C-5-21**, revue de code P1 : « sans ligne de base codée » ne vaut
   plus que pour les parts taxées ; une part sans TVA porte une ligne de base codée au débit du compte de la nature —
   voir AC-7. Groupes : un par couple (code, rôle), revue de code P2.)*
7. **AC-7** — *(Remplacé en partie par **C-5-21**, revue de code P1 : la part sans TVA s'écrit en ligne de base codée
   au débit du compte de la nature, répartie au plus fort reste (revue de code P2) ; la limite et `untaxed_part` ci-dessous
   ne valent plus que pour une nature de type charge.)* **Parts sans TVA** (exportation, prestation à l'étranger, vente exonérée : code sans catégorie de taux, ou
   taux 0) : elles n'écrivent **aucune** ligne de TVA, donc rien ne porte leur base déclarée — la diminution de leur
   part n'atteint pas le formulaire (200, 220…). **Limite assumée** (C-5-4, Q-5-2), non silencieuse : le solde porte
   l'avertissement `VAT_DOCUMENT_NOT_CODED`, `reason = "untaxed_part"`, `details.codeIds` (les codes des entrées
   d'AC-5 à base non nulle **dont le code n'a pas de taux** (catégorie de taux absente, ou taux nul à la date de la
   vente : jugé sur le code, non sur le montant) — elles ne sont pas dans la sortie de la ventilation). Une part
   **taxée** dont la TVA s'arrondit à zéro (petit escompte) n'est **pas** une part sans TVA : aucune ligne de TVA, aucun
   avertissement, son montant reste au compte de la nature ; le manuel l'écrit ;
   un solde dont **toutes** les parts sont sans TVA passe par la décision d'AC-1 (il lit seulement la présence des
   attributs de l'écriture de vente, étape 1), n'écrit aucune ligne de TVA, ne lit **pas les lignes de TVA** de la
   vente (C-1-9 de 85-1) et, si la décision ne le replie pas, porte ce seul avertissement ; **`untaxed_part` ne
   s'ajoute jamais à un repli** (étapes 1 à 4 : l'avertissement du repli seul, ou aucun si la date n'est pas
   assujettie) ; une
   issue de suivi s'ouvre au développement (« on trace toujours »). L'avoir, lui, reprend les bases des exportations :
   il n'a pas cette limite. Aucune ligne à 0,00 n'est écrite.
8. **AC-8** — JSON figé `write_off_vat` : forme **inchangée, une clé facultative en plus** — le tableau
   `[{"ratePercent", "baseHt", "vatAmount", "vatCodeId"?}]` (`vatCodeId` en nombre, absent pour une part non codée) ;
   `parse_write_off_vat` lit l'ancienne forme (sans la clé) et la neuve et rend le type commun (`VatRateShare`) ; une
   forme inconnue (non-tableau, clé de montant absente) reste une erreur. Les lecteurs réels (rapport TVA historique
   `vat_report.rs:317`, qui agrège par taux et n'a rien à changer ; export CSV `csv_tables.rs:1975`, JSON brut ; audit
   `invoice_settlements_write.rs:899`) passent par ce parseur ou n'ont rien à changer ; **aucun ne casse** (C-5-3 :
   additif plutôt qu'un objet versionné — un lecteur de l'export CSV et un binaire antérieur lisent encore le tableau).
9. **AC-9** — Annulation d'un solde : contre-passe l'écriture du solde (codes, groupes et bases déclarées repris par
   `reverse_in_tx`, `journal_entries.rs:4752-4820`) ; tests sur un solde sans clé `vatCodeId` (forme d'avant) et sur
   un solde neuf, et sur un solde compté dans un décompte déposé (le gel existant refuse l'annulation, aucun
   contournement).

### Contrat, écran, manuel

10. **AC-10** — Contrat de l'API (`docs/api-external.md`, tout additif) : (a) `GET /api/v1/invoices/{id}/settlements`
    rend, pour un solde, `vatShares: [{ratePercent, baseHt, vatAmount, vatCodeId}]` (relu par le parseur d'AC-8 ;
    `[]` pour un règlement ; une ventilation illisible rend `[]` et se journalise, elle ne casse pas la liste) ; (b)
    `warnings` sur les réponses de l'avoir et du solde (AC-1 ; `vatWarnings` à l'audit) ; (c) les lignes de `GET /api/v1/credit-notes/{id}`
    rendent `vatCodeId` et `priceType` (lecture seule, recopiés) ; (d) la colonne `write_off_vat` de l'export CSV
    porte la clé facultative `vatCodeId` des parts neuves. ⚠️ **Il n'existe pas de champ `writeOffVat`** : la
    formulation de l'epic « `writeOffVat` ventilé par code » se lit comme (a) et (d) (à reprendre au fichier d'epic).
    RBAC et société : routes et rôles inchangés (lecture : tout rôle authentifié, comme aujourd'hui) ; toute requête
    nouvelle est scopée par `company_id`.
11. **AC-11** — Écran. (a) Fiche de l'avoir (`credit-notes/[id]/+page.svelte`) : une colonne **Code TVA** en lecture
    seule par ligne (libellé du code lu par le sélecteur unique de l'Epic 81, composant de 85-4b), `—` pour une ligne
    sans code ; le dialogue de création de l'avoir (confirmation sans lignes) ajoute une phrase, sous le `data-testid`
    **`invoice-credit-note-vat-note`**, **vraie dans tous les cas** puisque le dialogue ne connaît ni la forme de la vente ni
    le repli : « L'avoir reprend la vente à l'identique, codes et taux compris, quand la facture est codée et que la
    date le permet ; sinon il s'écrit sans code, et Kesh le signale après l'émission quand c'est à vérifier. » (la
    condition finale est nécessaire : un repli à une date non assujettie, ou d'une vente non codée hors de la méthode
    effective, ne rend aucun avertissement, AC-1 étapes 1 et 2 ; une clé par locale ; ce n'est **pas**
    « l'avoir reprend les codes et les taux de la facture », faux au cas (c) de 86-4a, où l'écriture est écrite sans
    code, et à tout repli d'AC-4). Cas (c) : la colonne *Code TVA* de la fiche montre les codes **recopiés des lignes de
    la facture** (AC-2), l'écriture n'en porte aucun ; l'avertissement `sale_method_differs` de 86-4a, en bandeau, dit
    pourquoi (86-4b ajoute son avis au dialogue, sous `vat-method-notice-credit-note`, sans remplacer cette phrase). (b) Détail d'un solde (`InvoiceSettlements.svelte`) : les parts de `vatShares`
    (libellé du code, taux, TVA corrigée) ; le dialogue de solde (`WriteOffDialog.svelte`) ne calcule **pas** de
    prévisualisation (elle dupliquerait le calcul de 85-3 : C-5-5) et dit en une phrase, sous le `data-testid` **`write-off-vat-note`** (convention `write-off-*` du composant), que la
    TVA est corrigée par code ; **la phrase ne s'affiche que si la nature choisie corrige la TVA**
    (`corrects_vat` : escompte, perte), jamais pour les frais bancaires ni le reste d'arrondi — 86-4b la remplace,
    à la même place, sous ce `data-testid` et à ces conditions (E86-18). (c) Les avertissements d'AC-1 et d'AC-7 s'affichent après l'émission par le mécanisme de 85-4b
    (`invoice-warnings.svelte.ts`, composant `InvoiceWarnings.svelte`) : la création de l'avoir retient les `warnings` de
    sa réponse sous la clé **`credit-note:<id>`** (`retenir`) **avant** `goto('/credit-notes/{id}')`, et la fiche de
    l'avoir les prend (`prendre`) et les montre en bandeau ; le solde, qui laisse l'utilisateur sur la fiche de la
    facture, retient les siens sous `invoice:<id>` à la réponse du geste (C-5-14) ; un rechargement les efface (limite
    de 85-4b, C-4b-5). Le texte vient de la table `code → clé i18n` de 85-4b : 85-5 y ajoute les raisons
    `origin_not_coded`, `code_unusable` (avec `details.refusal`) et `untaxed_part` (aucun numéro d'epic dans une
    phrase). **Règle d'interface du 2026-12-10** (fichier d'epic) : le dialogue de l'avoir (confirmation, aucun champ)
    et celui du solde (nature, date : moins de quatre champs) **restent des fenêtres** ; elles ne gagnent qu'une phrase,
    jamais un champ de plus (C-5-11). **Écriture des taux** (décision du mainteneur du 2026-12-10, alignée sur la release des Epics 81 à 83) : le taux d'une
    part (`vatShares`, détail du solde) et celui de la colonne de la fiche de l'avoir s'écrivent par
    **`formatSwissRate(rate, locale)`** (`shared/utils/amount-format.ts`, virgule en français, point ailleurs, zéros de
    fin retirés) et le « % » du gabarit de la locale, la clé `common-vat-rate` de 85-4b (AC-18) : français `8,1 %`,
    allemand `8.1 %` (espace ordinaire), italien et anglais `8.1%`. Aucun formateur neuf (il n'y a plus de
    `formatVatRate` frontend) : 85-5 réemploie, n'en écrit pas un second (C-5-14). Les messages du serveur
    (`warnings`) citent le taux par `format_vat_rate` de 85-4a, mêmes chaînes. i18n quatre
    locales, `sitesTotal` recompté. Captures (thème clair) : avoir d'une facture à deux codes ; solde par escompte d'une
    facture codée (détail) ; avertissement de repli. Recouvre 101-4 (#1990, dialogues de la fiche d'une facture) :
    le second arrivé résout, les deux intentions gardées.
12. **AC-12** — Manuel FR (`.tex` seulement, avoirs, solde du reste, chapitre TVA : diminutions) : le code hérité, la
    période de l'avoir, 235 ou le chiffre de la vente, le repli et ses avertissements, la limite des parts sans TVA.

### Tests prescrits (AC-13)

- Avoir d'une facture codée à deux codes (vente imposable, exportation) : contre-passation ligne par ligne ;
  formulaire de la période de l'avoir : 235 et 303 réduits, 200 et 220 réduits.
- Avoir d'une facture codée **entièrement à 0 %** (aucune ligne de TVA) : codé (prédicat des définitions), 200 et 220
  réduits.
- Avoir d'une facture codée en `per_rate` dont la TVA diffère d'un centime de la somme par ligne : s'annule exactement.
- Avoir d'une facture codée de 2023 (taux 7,7) daté de 2026 : taux 7,7 gardé ; formulaire : chiffre et taux anciens
  (Q-1-8) ; la réponse et l'audit ne portent **aucun** `VAT_AMOUNT_DEVIATION` (C-5-8).
- Avoir d'une facture d'avant 85-2 dont l'écriture a été recodée par l'Epic 82 : miroir codé, lignes de l'avoir sans
  code ; formulaire de la période de l'avoir : 235 et 3xx réduits.
- `warnings` : tableau vide sur un avoir et un solde codés sans repli ; l'avertissement de repli dans la réponse **et**
  dans l'audit (`vatWarnings`) de l'avoir et du solde.
- Avoir d'une facture non codée, société assujettie en effective : écriture actuelle + `origin_not_coded` ; société non
  assujettie à la date : écriture actuelle, aucun avertissement.
- Repli : année en TDFN, en taux forfaitaire, en reçu ; code désactivé depuis la vente ; compte de produit retypé en
  charge depuis la vente → avoir émis sans code + avertissement ; **jamais** un 400 de l'Epic 81.
- Gel : avoir et solde datés d'une période déposée → `409 VAT_PERIOD_FILED` (Epic 84), **y compris quand le code est
  inutilisable** (le repli ne l'esquive pas) ; datés d'une période ouverte → admis même si la facture est d'une période
  déposée (principe 2 de l'Epic 84).
- Écriture de vente retouchée (base ou TVA absente) : `409 SALE_VAT_NOT_FOUND`, rien d'écrit.
- Solde par escompte d'une facture codée, compte de nature de type charge : aucune ligne refusée ; formulaire : 235 et
  3xx réduit.
- Perte sur débiteur, deux codes : parts par code, somme juste, reliquat au compte de la nature, un groupe par code,
  base déclarée > 0, contrôles de l'Epic 81 passés.
- Solde d'une facture à un code taxé et une exportation : une seule ligne de TVA, avertissement `untaxed_part`.
- Solde par escompte d'une facture d'exportation seule (codée) : aucune ligne de TVA, les lignes de TVA de la vente ne
  sont pas lues, avertissement `untaxed_part` seul ; même solde sur une écriture de vente non codée : repli,
  `origin_not_coded` seul, **sans** `untaxed_part` ; société non assujettie à la date : aucun avertissement.
- Solde par escompte minuscule d'une facture à un code taxé (TVA de la part arrondie à zéro, base non nulle) : aucune
  ligne de TVA, **aucun** `untaxed_part` (la part est taxée, AC-7) ; même escompte sur une exportation : `untaxed_part`.
- Décision d'AC-1 (point d'accroche de 86-4a, C-5-15) : les lignes de la vente sont lues **une seule fois** par appel
  (sonde de comptage sur le lecteur) ; un substitut d'étape 0 qui rend une issue anticipée court-circuite les étapes 1 à
  4 (aucune des étapes 1 à 3 n'est évaluée, le statut n'est pas relu ; seul le jugement du gel, fonction séparée des
  contrôles de l'étape 4, n'est fait, et seulement si l'issue l'appelle ; l'étape 0 n'appelle jamais les contrôles) et le `match` des appelants est exhaustif sans bras par défaut (test de
  compilation : une variante de plus fait échouer l'appelant) ; **M10** : relire la vente dans l'étape 1 → la sonde
  de comptage rougit.
- Prédicat unique : le test d'année non servie de l'avoir et du solde passe par la fonction de 85-4a (une sonde qui
  remplace le prédicat par une année servie fait changer les deux sites ; aucune copie de la condition dans les dépôts
  de 85-5) ; l'avertissement `origin_not_coded` d'AC-1 étape 1 suit `est_assujetti_en_methode_effective()` (une sonde
  qui le rend faux sur un verdict `Servi` supprime l'avertissement ; aucun `match` sur les variantes du verdict dans
  les dépôts de 85-5).
- Interface 87-1a : le miroir copie le rôle lu sur la vente sous un type extensible ; un test avec un lecteur factice
  qui rend un rôle inconnu de 85-5 le retrouve au miroir (aucun nom de rôle en dur) ; le jugement d'AC-1
  étape 4 porte sur la liste du miroir **après** une modification factice (substitut de
  `appliquer_mode_recu_aux_lignes`, posé en 87-1a, qui change un compte de TVA) : le compte changé est jugé par les
  contrôles et le gel.
- Écran : la fiche de l'avoir montre le bandeau retenu sous `credit-note:<id>` après la création, puis plus rien
  après un rechargement ; taux de `vatShares` écrit `8,1 %` en français, `8.1 %` en allemand (espace ordinaire) et `8.1%` en
  italien et en anglais (`formatSwissRate` et `common-vat-rate`, 85-4b AC-18) ; les dialogues de l'avoir et du solde ne gagnent aucun champ ; la phrase de l'avoir (`invoice-credit-note-vat-note`) est, en français, celle de l'AC-11 (a) mot pour mot, et sa clé existe dans les quatre locales ; la phrase du solde (`write-off-vat-note`) est présente pour un escompte et une perte, absente pour des frais bancaires et un reste d'arrondi.
- Solde par frais bancaires et par reste d'arrondi d'une facture non codée, société assujettie en effective : écriture
  actuelle, **aucun** avertissement (portée d'AC-1).
- Solde par escompte d'une facture d'avant 85-2 dont l'écriture a été recodée (Epic 82) : repli + `origin_not_coded`,
  jamais un 409.
- Solde par escompte d'une facture codée dont deux codes ont leur TVA sur deux comptes de TVA : chaque part à son
  compte (limite de 85-1 levée).
- Solde d'une vente de 2023 datée de 2026 : chiffre et taux anciens au formulaire.
- `parse_write_off_vat` : ancienne forme, forme neuve avec `vatCodeId`, forme inconnue ; export CSV et rapport TVA
  historique sur un solde neuf.
- Annulation d'un solde ancien et neuf ; annulation d'un solde compté dans un décompte déposé.
- `GET …/settlements` : `vatShares` d'un solde neuf, d'un solde ancien, `[]` d'un règlement ; multi-société (une
  facture d'une autre société : 404).
- **Mutations** : (M1) coder la ligne de nature du solde → refus « charge » sur une nature de type charge ; (M2) dater
  la contre-passation de la facture → formulaire de la mauvaise période ; (M3) donner à l'avoir le taux à sa date ;
  (M4) lire « codée » sur la présence d'une ligne de TVA → l'avoir tout à 0 % rougit ; (M5) recalculer la TVA de
  l'avoir par ligne au lieu de lire l'écriture → le cas `per_rate` rougit ; (M6) retirer la base déclarée du solde →
  rang 10 ou formulaire sans 235 ; (M7) replier sans juger le gel → le cas « code inutilisable en période déposée »
  rougit ; (M8) reprendre les avertissements base × taux de l'Epic 81 dans la réponse → le cas 2023 daté de 2026
  rougit ; (M9) décider le codage d'un solde de frais bancaires → `origin_not_coded` apparaît, le test rougit.

## Tâches

Deux lots **indépendants**, livrables et revus dans cet ordre (la dérogation ci-dessous) ; chaque lot a sa passe de
revue, son prompt versionné et son gate ; l'écran et le manuel d'un lot se font dans le lot.

- **Lot A — l'avoir** (AC-2 à AC-4, AC-11 a, AC-12 partiel) : [x] T1 tests d'abord ; [x] T2 décision de codage commune
  (AC-1) ; [x] T3 miroir de l'écriture de vente, recoupement, verrous ; [x] T4 contrat (c), écran, i18n, manuel,
  captures.
- **Lot B — le solde** (AC-5 à AC-9, AC-11 b-c, AC-12 partiel) : [x] T5 tests d'abord ; [x] T6 fonction de ventilation
  unique, lignes de TVA à base déclarée ; [x] T7 JSON additif, lecture, `vatShares`, annulation ; [x] T8 écran, i18n,
  manuel, captures, `docs/api-external.md`.

## Dépendances

- **85-1** : `sale_vat_lines` (comptes, codes et groupes des lignes de TVA de la vente), `SALE_VAT_NOT_FOUND`, le
  générateur d'avoir et les lignes de solde **sans attribut** (C-1-7 de 85-1, validée : 85-1 ne code aucune ligne et
  ne fait que lire), qui restent le **repli** de 85-5 ; 85-5 écrit tous les attributs de la version codée et lève la
  limite « un seul compte de TVA » du solde d'une vente codée (C-1-6 de 85-1). La condition « lecture seulement s'il
  y a une part » (C-1-9 de 85-1) est gardée (AC-1, portée ; AC-7).
  **85-2** : colonnes et copies d'identité. **85-3** : `pied` (`par_code`, règle de la facture). **85-4a** : écriture de
  vente codée (forme dont l'avoir est le miroir). **85-4b** : composant d'affichage du libellé d'un code et mécanisme
  d'avertissements de l'écran (clés de pièce `invoice:<id>`, `credit-note:<id>`).
  **Interfaces vers l'aval** (sans dépendance) : 87-1a (prédicat unique, avoir à mode changé, C-5-12) ; 86-4a (décision
  et miroir enveloppés pour le taux net, C-5-13).
- Epic 81 : contrôles (`controler_tva_in_tx`) et sélecteur ; Epic 83 : règles du formulaire (235, ventes anciennes,
  base déclarée) ; Epic 84 : gel ; story 8.3 de l'Epic 88 : aucune dépendance (AC-2).

## Inventaire des chemins d'écriture touchés

`create_credit_note` (seul appelant de production : `routes/credit_notes.rs:224`), `write_off_invoice` (seul appelant
de `write_off_vat_shares` et de `write_off_journal_lines`), l'annulation d'un solde (`reverse_in_tx`, inchangée). Aucun
ne contourne `journal_entries::create_in_tx` (gels des Epics 88 et 84). À clore au Dev Agent Record par
`grep -rn "create_credit_note(\|write_off_journal_lines(\|write_off_vat_shares(" crates/`.

## Dev Notes

- Modules : `kesh-core` (`vat.rs` : parts par code), `kesh-db` (`credit_notes.rs`, `invoice_settlements.rs`,
  `invoice_settlements_write.rs`, `vat_lines.rs` : décision de codage), `kesh-report` (aucun changement attendu :
  lecteur par taux), `kesh-api` (routes de l'avoir et du solde, `vatShares`, `warnings`, export CSV), frontend
  (avoir, solde), i18n, manuel. **Plus de cinq modules** : dérogation ci-dessous.
- Le recoupement des bases (AC-3) étend la doctrine de 15-6a : « mêmes comptes que l'origine, seule l'inactivité
  bloque ».

### Dérogation à la règle de splitting

L'avoir et le solde appliquent la même règle (une diminution hérite du code de la vente) sur les mêmes dépôts et la
même décision de codage (AC-1), et le registre C-0-3 les a réunis pour tenir la borne de dix stories de l'epic. Ce ne
sont **pas** pour autant le même mécanisme (miroir d'une écriture pour l'un, lignes de TVA à base déclarée et
ventilation figée pour l'autre) et la partie écran **n'est pas mince** (trois écrans, un champ d'API neuf). La
dérogation est donc maintenue **à condition** de la séparation en deux lots indépendants ci-dessus, chacun revu à part ;
**si la revue du lot A voit la règle se recycler, ou si le lot B dépasse la convergence** (sévérité égale ou
supérieure d'une passe à la suivante), l'orchestrateur découpe en 85-5a (avoir) et 85-5b (solde) — ce qui fait **onze**
stories et exige de retirer ou de fondre une autre story de l'epic (borne de dix). Risque accepté.

## Choix autonomes et questions produit

- **C-5-1** — Solde codé par **lignes de TVA à base déclarée**, sans ligne de base codée (AC-6) : le compte de la nature
  peut être une charge, et l'Epic 81 refuse un code de vente au débit d'une charge ; la base déclarée est la forme que
  la conception prévoit pour une TVA sans base dans l'écriture (§ 1.3). Alternative écartée : coder la ligne de nature
  seulement quand c'est un compte de produit (deux formes, un formulaire qui dépendrait du plan comptable).
- **C-5-2** — L'avoir d'une facture non codée n'est pas codé (AC-4), mais le repli **se signale** quand la société est
  assujettie en effective (`origin_not_coded`) : une diminution silencieusement absente du 235 est le défaut que la
  règle « signaler, jamais bloquer » interdit.
- **C-5-3** *(révisé à la validation P1)* — JSON **additif** (une clé `vatCodeId` facultative) plutôt qu'un objet
  versionné : l'export CSV, le rapport historique et un binaire antérieur lisent encore le tableau ; un objet v2 aurait
  changé la forme d'une colonne exportée sans nécessité. Alternative écartée : `{"version": 2, "shares": […]}`
  (rejetée : rupture de lecture, aucun gain — la présence de la clé suffit à distinguer les parts codées).
- **C-5-4** — Les parts **sans TVA** d'un solde (exportation, hors champ…) n'atteignent pas le formulaire : aucune ligne
  de TVA ne peut porter leur base déclarée, et une ligne de base codée au compte de la nature est refusée s'il s'agit
  d'une charge. Choix : limite signalée par avertissement, manuel et issue de suivi, plutôt qu'un codage à deux formes
  selon le plan comptable (cf. C-5-1). Réversible : un codage de la ligne de nature quand elle est un produit.
- **C-5-5** — Pas de prévisualisation de la TVA par code dans le dialogue de solde : l'écran dupliquerait le calcul du
  pied (85-3, un seul calcul) ; le détail du solde montre le résultat figé.
- **C-5-6** — L'écriture d'avoir reste **non liée** à l'écriture de vente (`reverses_entry_id` absent, comportement
  actuel) : la lier changerait le sens de l'annulation de facture, de la contre-passation du journal et du contrôle
  `controle_tva_requis`. Conséquence : les contrôles de l'Epic 81 s'appliquent à l'avoir codé, d'où AC-1.
- **C-5-7** — Un **rabais** (plan des factures, point 5 : « plus DIMCP pour les rabais ») est le solde de nature
  `discount` : il hérite du code de la vente (règle du 2026-12-06, 235 pour une vente imposable par le formulaire). Le
  code de diminution reste réservé aux écritures manuelles ; Kesh ne l'écrit pas.
- **C-5-8** *(validation P2)* — Les avertissements base × taux de l'Epic 81 que `create_in_tx` calcule sur l'écriture
  d'un avoir ou d'un solde ne sont **pas** repris dans leurs réponses ni leur audit ; seuls les avertissements de
  document (`VAT_DOCUMENT_NOT_CODED`) le sont. Motif : ils comparent au taux de la date et avertiraient à tort toute
  diminution d'une vente à l'ancien taux (Q-1-8 de l'Epic 83, qui a écarté ce bruit au formulaire et à la
  concordance) ; les montants de l'avoir sont ceux de la vente, contrôlée à sa date, ceux du solde leur prorata.
  Alternatives écartées : les reprendre tels quels (bruit sur une écriture juste) ; les filtrer en recomparant au taux
  de la vente (une seconde règle base × taux, à côté de la seule écriture de 83-4a). Réversible (aucun effet sur les
  écritures ni le formulaire).
- **C-5-9** *(validation P2)* — Champ de réponse **`warnings`** (et non `vatWarnings`) pour l'avoir et le solde : le
  nom des réponses d'écriture (`routes/journal_entries.rs:281`) et des réponses de facture de 85-4a (C-4a-12) ;
  `vatWarnings` reste la clé de l'audit. Un client lit ainsi le même champ sur toutes les réponses qui écrivent.
- **C-5-10** *(validation P2)* — Le solde ne se code que si l'écriture de vente **et** le document sont codés : sa
  ventilation part des lignes du document (le prorata et le taux), que l'écriture ne porte pas (la ligne d'écriture
  n'a pas de colonne de taux, C-1-6 de 85-1). Une vente recodée par l'Epic 82 sur une facture d'avant 85-2 se replie
  donc avec `origin_not_coded` ; l'avoir, miroir de l'écriture, la code. Alternative écartée : ventiler le solde depuis
  les groupes de l'écriture (le taux devrait se relire depuis la catégorie du code à la date de la vente : une seconde
  source du taux).
- **C-5-11** *(validation P4)* — Règle d'interface du 2026-12-10 (fichier d'epic) : le dialogue de l'avoir est une
  confirmation sans champ et celui du solde porte deux champs (nature, date ; le montant n'est qu'affiché,
  `WriteOffDialog.svelte`) : **moins de quatre champs, ils restent des fenêtres** et ne gagnent qu'une phrase
  (AC-11). Alternative écartée : un panneau de page pour le solde (aucun champ de plus à y mettre : C-5-5 refuse la
  prévisualisation). Réversible : si un champ s'ajoute un jour, la règle s'applique alors.
- **C-5-12** *(validation P4, demande de 87-1a)* — Prédicat « année servie » et mode reçu : 85-5 n'écrit aucune
  condition propre, il appelle le prédicat unique de 85-4a,
  `service_documents_codes` (AC-8 et C-4a-20 de 85-4a ; ici AC-1, étapes 2 et 3) ; 87-1a l'étend au reçu en méthode effective
  et retire la raison `received`. L'avoir à **mode changé** (convenu ↔ reçu) relève de `appliquer_mode_recu_aux_lignes`
  (87-1a, AC-7) : 85-5 écrit seulement l'interface (AC-3 : rôle recopié sous un type extensible, liste modifiable jusqu'au jugement, point d'appel et verrous écrits par 87-1a,
  recoupement avant ce point). Alternative écartée : coder le mode dans le miroir (une seconde règle, et un
  nom de rôle différé en dur). Réversible (aucun effet avant 87-1a).
- **C-5-13** *(validation P4, demande de l'Epic 86)* — 86-4a (AC-12, AC-13) enveloppe la décision d'AC-1 pour les
  années au taux net ou forfaitaire (prédicat de méthode `VatMethod::impot_au_decompte`, posé par 86-3, rejoint le
  prédicat unique) : les raisons `net_tax_rate` et `flat_rate` d'ici sont alors remplacées pour l'avoir et le solde
  par la branche TDFN ou par `sale_method_differs` (`expense_nature_account` pour la nature) ; le cas d'une vente au
  taux net contre-passée hors du taux net est pris par 86-4a (miroir des bases sans code, aucune TVA, `write_off_vat`
  vide) et **le repli d'AC-4 ne l'attrape pas** ; le recoupement d'AC-3 (iii)(iv) devient, pour une vente au taux net,
  Σ des bases = créance − arrondi (écrit par 86-4a, non dupliqué ici). 85-5 livre le point d'entrée : décision en
  une fonction unique (AC-1) et miroir en une liste modifiable. Réversible.
- **C-5-14** *(validation P4)* — Écran : l'avoir retient ses avertissements sous `credit-note:<id>` (clé nommée par
  85-4b, C-4b-5), le solde sous `invoice:<id>` (il laisse l'utilisateur sur la fiche de la facture, dont le bandeau est
  celui de ses gestes d'écriture) ; taux affichés par `formatSwissRate` et le gabarit `common-vat-rate` de 85-4b (écriture `8,1 %` en
  français, `8.1 %` en allemand, `8.1%` en italien et en anglais, décision du 2026-12-10 alignée sur la release). Alternative écartée : une clé `write-off:<id>` (un second bandeau sur la même page).
  Réversible, sans effet sur le serveur.
- **C-5-15** *(validation P9, demandes E86-22, E86-23 et E86-18 de l'Epic 86)* — Trois points d'interface avec 86-4a et
  86-4b. (1) La décision d'AC-1 reçoit les lignes de la vente lues **une fois** et rend un type somme lu sans bras par
  défaut : l'étape 0 de 86-4a (cas (a), (b), (c) de son AC-13) s'y insère en tête, avec le jugement du gel de l'étape 4
  appelable seul, sans les contrôles (cas (b)), sans réécrire les étapes 1 à 4, et le compilateur
  désigne les deux appelants si une variante s'ajoute. Alternative écartée : laisser 86-4a envelopper la décision par
  un second appel avant elle (une seconde lecture de la vente, deux endroits qui décident du codage). (2) La phrase
  du dialogue de l'avoir est conditionnelle (vraie au repli, signalé ou non, et au cas (c)) et nommée `invoice-credit-note-vat-note` ;
  la phrase du dialogue du solde est nommée `write-off-vat-note` et limitée aux natures qui corrigent la TVA, que
  86-4b remplace à l'identique (son nom de repli `invoices-write-off-vat-note` n'a plus d'objet). Alternative écartée :
  une phrase inconditionnelle « reprend les codes » corrigée par l'avis de 86-4b (fausse seule, aux cas hors TDFN). (3)
  L'accesseur `est_assujetti_en_methode_effective()` est appelé à l'AC-1 étape 1 (vérifié P9) : rien de plus à
  écrire pour E86-25. Réversible (textes, noms, forme de la fonction ; aucun effet sur les écritures).
- **Q-5-1** — Un avoir **partiel** n'existe pas aujourd'hui (l'avoir est total) ; le rabais partiel passe par le solde.
  Tranché : hors périmètre ; le jour où un avoir partiel existera, ses lignes hériteront de la même façon.
- **Q-5-2** — Faut-il que la diminution d'une part sans TVA (exportation soldée par escompte) atteigne 200 et 220 ?
  Tranché : oui en droit (art. 41 LTVA), **pas dans cette story** — la forme de l'écriture ne le permet pas sans une
  seconde forme (C-5-4) ; limite assumée, tracée, signalée.
- **C-5-16** *(développement)* — Le **jugement du gel** (`diminutions_tva::juger_gel_version_codee`) reçoit la
  **version codée** (ses lignes) et la date, non les lignes de la vente (AC-1 (iii) disait « les lignes de la vente ») :
  pour un solde, la version codée n'est pas le miroir de la vente (nature, TVA à base déclarée) ; pour l'avoir, elle
  l'est. L'état jugé (date, comptes, présence d'un code) est celui de ce qui serait écrit. 86-4a, au cas (b), passe la
  version qu'il aurait écrite. Alternative écartée : dériver l'état des lignes de la vente (un solde de parts toutes
  sans TVA, qui n'écrit aucune ligne codée, serait refusé en période déposée). Réversible.
- **C-5-17** *(développement)* — Module neuf `kesh-db/src/repositories/diminutions_tva.rs` pour la décision (AC-1 :
  « à côté de `vat_lines::controler_tva_in_tx` ») : il appelle `vat_lines::controler_lignes` et
  `journal_entries::refuser_si_periode_tva_deposee` (neuve, `pub(crate)`, l'étape 1-tva de `create_in_tx` réduite aux
  faits de TVA). Type somme `DecisionDiminution { Coder(lignes), ReplierSignale(avertissement),
  ReplierSansAvertissement }` ; étapes `Etape = fn(&ContexteDecision) -> Suite`, `ETAPES = [etape_origine,
  etape_service]`. Réversible (structure interne).
- **C-5-18** *(développement)* — Le recoupement du miroir et l'appariement par code d'un solde sont calculés **avant**
  les verrous (comptes à verrouiller), mais leur refus (`SALE_VAT_NOT_FOUND`) ne remonte que si la décision retient la
  version codée : un repli décidé (année non servie…) n'est pas refusé pour un défaut de la version qu'il n'écrit pas.
  Les comptes des deux versions se verrouillent ensemble (mêmes comptes de la vente). Le repli d'un solde garde
  l'appariement de 85-1 (un seul compte de TVA pour une vente codée) ; une vente codée à deux comptes de TVA repliée
  (année non servie) rend donc encore `SALE_VAT_NOT_FOUND` — limite de 85-1, inchangée (issue proposée).
- **C-5-19** *(développement)* — Les entrées par code (`vat::entrees_par_code`) **réunissent** les `par_code` d'un même
  code dans un taux (un code porté par deux comptes de produit forme une seule part), et la TVA du pied par code se
  recoupe au centime avec la somme des lignes de TVA de la vente de ce code, toutes sur un même compte. Groupe d'une
  part : rang du code parmi les codes des parts (1, 2… codes croissants).
- **C-5-20** *(développement)* — Écran : la colonne *Code TVA* de la fiche de l'avoir est **toujours** rendue (sept
  colonnes, `COLONNES_LIGNES = 7`, pied à `- 1`) ; les libellés se lisent à la date de la **facture** créditée (une
  lecture de la facture de plus ; à défaut, la date de l'avoir), pour que le taux du libellé soit celui de la vente.
  Le détail d'un solde montre les parts sous le mode (libellé du code, taux par `libelleTaux`, montant). Apostrophes
  typographiques (’) dans la phrase du dialogue de l'avoir, comme le reste du catalogue (la fiche les écrit droites).
- **Q-5-3** *(développement, tranchée)* — Le code « sans impôt préalable » (85-7a, C-0-17) et un avoir ou un solde :
  une facture client ne peut pas porter ce code (refus `VAT_SALE_CODE_EXPECTED` à la validation, genre `purchase`),
  donc aucun miroir ni aucune part ne l'hérite ; le test direct demandé par l'intégration de 85-7a (L2) est laissé à
  85-8 (fiche cadre), proposé en issue si 85-8 ne le prend pas.
- **C-5-21** *(revue de code P1, H1 ; décision du coordinateur du 2026-12-14 ; rouvre Q-5-2 et remplace la limite de
  C-5-4 pour une nature qui n'est pas une charge ; au registre)* — La part **sans TVA** d'un solde codé s'écrit en
  **ligne de base codée au débit du compte de la nature** (code de la vente, rôle `base`, groupe propre, montant = base
  de la part), prélevée sur le débit de la nature : le formulaire réduit le chiffre de la vente (200 et 220 pour une
  exportation) dans la période du solde. Quand le compte de la nature est une **charge** (code de vente refusé au
  débit, rang 8), la part n'est pas reportée et `untaxed_part` reste (texte sans chiffre en dur). Q-5-2 est ainsi
  tranchée « oui » pour une nature de produit ; la limite ne demeure que pour une nature de charge.

## Notes de version

- Les avoirs et les soldes (escompte, perte) d'une facture codée écrivent des lignes codées qui héritent du code et du
  taux de la vente ; ils comptent dans le décompte de leur période (235, ou le chiffre de la vente pour une
  exportation). Quand le code ne peut plus être posé (année en TDFN, en taux forfaitaire ou en reçu, code désactivé,
  vente d'avant le codage), l'avoir ou le solde s'écrit comme avant et Kesh le signale.
- Contrat (additif) : `vatShares` sur la liste des règlements d'une facture, `warnings` sur les réponses de l'avoir
  et du solde, `vatCodeId` et `priceType` sur les lignes d'un avoir, clé `vatCodeId` dans la colonne `write_off_vat` de
  l'export CSV des règlements.
- Le solde (escompte, perte) d'une exportation ou d'une vente sans TVA réduit le chiffre de la vente (200 et 220 pour
  une exportation) dans la période du solde, par une ligne de base codée au débit du compte de la nature. Limite :
  quand ce compte est une charge, la part n'est pas reportée et Kesh le signale (avertissement `untaxed_part`).
- Refus `409 VAT_PERIOD_FILED` : un avoir ou un solde codé daté d'une période de TVA déposée, et l'annulation d'une
  écriture codée dont la date tombe dans une telle période — règlement ou solde d'une facture client, dé-rapprochement
  bancaire, annulation d'une facture fournisseur. Les lectures l'annoncent (`cancellable = false`,
  `cancelBlockedBy = "VAT_PERIOD_FILED"`, la période en `cancelBlockedLabel`), et l'écran le dit à la place du bouton.

## Recontrôle à l'étape 0 du développement

Validation close au plafond de huit passes sur un MEDIUM corrigé sans passe de plus (règle du CLAUDE.md, § Review
Iteration Rule). Avant toute ligne de code, relire au code et aux fiches, et citer au Change Log la ligne lue :

1. **AC-1 étape 1** : l'avertissement `origin_not_coded` se décide par
   `ServiceDocumentsCodes::est_assujetti_en_methode_effective()` (85-4a AC-8, C-4a-26) — vérifier que l'accesseur
   existe tel que nommé (ou son nom final, livré par 85-4a), qu'il rend vrai pour `Servi` (sans forme au taux net) et
   pour `NonServi(Received)` sans forme au taux net (une fois 86-4a livrée : `Received { au_taux_net }`), faux pour
   `NonAssujetti`, `NonServi(NetTaxRate)` et `NonServi(FlatRate)` (ou, après 86-4a, pour `ServiAuTauxNet` et un reçu au
   taux net), et qu'aucun `match` sur les variantes du verdict n'est écrit dans les dépôts de 85-5 pour cette clause.
   Vérifié à la validation P9 : l'AC-1 étape 1 appelle l'accesseur (E86-25).
2. **AC-5** (écriture codée sur un document non codé) renvoie à la même clause : même appel, aucune copie.
3. **AC-11** : la forme des taux (`8,1 %`, `8.1 %`, `8.1%`) est celle que livrent `formatSwissRate` (repris de la release,
   C-0-1) et la clé `common-vat-rate` de 85-4b (AC-18) ; 85-5 n'en écrit aucune.
4. **AC-11, forme des taux** : il n'y a plus de `formatVatRate` frontend (85-4b AC-18 retire celui de
   `product-helpers.ts:43`) ; vérifier que `formatSwissRate` (`shared/utils/amount-format.ts`) existe tel que nommé et
   que les renvois de l'AC-11 et de C-5-14 vont à lui et à `common-vat-rate`. Le point d'alignement des taux de la
   clôture est rempli par l'AC-11 et C-5-14 : rien d'autre à corriger. La page `credit-notes/[id]/+page.svelte` porte
   le même couple `COLONNES_LIGNES = 6` / `colspan="5"` (l. 28, 219, 226) que la fiche d'une facture : le dériver
   de la colonne *Code* comme 85-4b le fait (C-4b-14).
5. **C-5-15** : relire la fiche 86-4a (AC-13, C-4a-6) et le code livré de la décision d'AC-1 : les lignes de la vente
   sont lues une fois et passées, le résultat est un type somme sans bras par défaut, le jugement du gel de l'étape 4 est une
   fonction appelable seule, sans les contrôles (cas (b) de 86-4a), les noms de `data-testid` de
   l'AC-11 existent (86-4b les relit à son étape 0).
6. **85-3 P2-L4, transmis par 85-4a (revue de code P1, L1)** : `ligne_pied_d_avoir`
   (`kesh-db/src/repositories/invoices.rs`) porte le `revenue_account_id` **brut** de la ligne d'avoir ; l'écriture de
   la vente porte le compte **effectif** (défaut résolu, matérialisé à la validation, étape 2 quater de
   `validate_invoice`). Avant de ventiler l'avoir par (compte, code) (`CodePied`), résoudre le compte de chaque ligne
   d'avoir comme le générateur codé de la vente (`generate_coded_invoice_journal_lines`) — 85-4a ne l'a fait que pour
   la facture.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 1 HIGH, 9 MEDIUM, 7 LOW avant remédiation.
  HIGH : l'avoir et le solde passent les contrôles de l'Epic 81 (écriture non liée, `codes_avant` vide) et la fiche ne
  repliait que les années non servies — date non assujettie, code désactivé, compte retypé refusaient une diminution :
  règle commune AC-1 (repli signalé, gel jugé avant le repli). MEDIUM : prédicat « codée » indéfini (définitions) ;
  repli silencieux d'une origine non codée (`origin_not_coded`) ; `writeOffVat` n'est exposé par aucune route et
  l'écran décrit ne montrait rien « par taux » (AC-10, AC-11 réécrits, `vatShares`) ; JSON v2 remplacé par une clé
  additive (C-5-3, lecteurs réels inventoriés) ; parts sans TVA du solde (AC-7, C-5-4, Q-5-2) ; interaction avec 85-1
  (branche codée reprise, Dépendances) ; dérogation au splitting étayée en deux lots ; source des lignes de l'avoir
  (miroir de l'écriture, AC-3) ; lignes du solde (groupe, base déclarée, fonction unique, AC-5, AC-6). LOW : nom
  `generate_credit_note_journal_lines`, copies d'identité de 85-2, interface 8.3, DIMCP et rabais (C-5-7), avoir non
  lié (C-5-6), tests et mutations, dépendance 85-4b et recoupement 101-4. Statut laissé `drafted` (un HIGH et des
  MEDIUM remédiés : passe suivante requise, § Review Iteration Rule).
- 2026-12-10 — **Validation P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 7 LOW avant remédiation.
  MEDIUM : champ de réponse `vatWarnings` contraire aux écritures (`warnings`, `routes/journal_entries.rs:281`) et à
  85-4a (C-4a-12) → `warnings`, `vatWarnings` à l'audit (AC-1, AC-10, notes, C-5-9) ; avertissements base × taux de
  l'Epic 81 non traités, faux sur une diminution à l'ancien taux → non repris (C-5-8, test, M8) ; audit de l'avoir et
  du solde absent → avertissements en `vatWarnings` (AC-1) ; décision de codage appliquée à tout solde (frais
  bancaires, arrondi, parts nulles : avertissement parasite, lecture contraire à C-1-9 de 85-1) → portée d'AC-1, test,
  M9 ; source du miroir attribuée à `SaleVatLine`, qui ne porte ni rôle, ni base déclarée, ni lignes de base → lecteur
  unique des lignes de la vente et recoupement en quatre points (AC-3) ; vente recodée par l'Epic 82 sur une facture
  d'avant 85-2 : le solde aurait rendu un 409 → « document codé » (définitions), repli signalé (AC-5, C-5-10, tests).
  LOW (remédiés) : rangs 1 et 6 bis ; priorité de la raison (méthode avant reçu, 85-4a AC-9, référence AC-8 corrigée) ;
  position du jugement du gel après les verrous du flux (ordre C-0-13) ; tolérance base × taux non garantie au centime
  (AC-6) ; entrée non codée = `par_taux` du pied avec la règle de la facture, total figé = `Pied.total` ; détection des
  parts sans TVA hors de la sortie (AC-7) ; Dépendances 85-1 à jour (C-1-7 déjà validée, C-1-6 levée, C-1-9 gardée).
  Statut laissé `drafted` (MEDIUM remédiés : passe suivante requise).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** : passe ciblée, modèle C. 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant
  remédiation. MEDIUM : la portée d'AC-1 (« la ventilation rend au moins une part, taxée ou non ») contredisait AC-5
  (parts à TVA nulle omises de la sortie) et AC-7 (« ne lit pas la vente », `untaxed_part` « seul » même sur un repli
  ou une date non assujettie, contre les étapes 1 et 2 d'AC-1) → portée sur l'entrée de la ventilation, lecture de la
  présence des attributs distinguée de celle des lignes de TVA, `untaxed_part` jamais ajouté à un repli, test
  (AC-1, AC-7, tests). LOW non remédiés : titre « jamais refuser » alors que le recoupement d'AC-3 refuse en 409
  (comportement hérité de 85-1, le titre vise la décision de codage) ; ligne d'AC-1 étape 1 plus longue que les autres.
  Remédiations de la P2 contrôlées au code, toutes justes : `warnings` (`routes/journal_entries.rs:281`), absence de
  `reverses_entry_id` de l'avoir et du solde (donc `controler_lignes` les juge, M2 fondé), `corrects_vat`
  (`invoice_settlements_write.rs:720`), numéros d'étapes `(3 ter)`/`(4)`/`(5)` de l'avoir et `(5)`/`(6)` du solde, rang
  6 bis, priorité 85-4a AC-9, C-1-6/C-1-7/C-1-9 de 85-1, C-0-13 de l'Epic 84. Statut laissé `drafted` (un MEDIUM remédié :
  passe suivante requise, § Review Iteration Rule).
- 2026-12-10 — **Validation P4 (intégration de la reprise)** : passe d'intégration, modèle A. 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 2 LOW avant remédiation. Remédiation de la P3 relue : juste sur le fond (portée sur l'entrée de la
  ventilation, `untaxed_part` jamais ajouté à un repli) ; elle laissait deux défauts. MEDIUM : `untaxed_part` détecté
  sur « base non nulle et TVA nulle » signalait aussi une part **taxée** dont la TVA s'arrondit à zéro (petit
  escompte) → détection par le code (sans taux), test (AC-7). LOW : « parts qui s'arrondissent à zéro » ambigu
  (base ou TVA) → base arrondie (AC-1) ; fiche muette sur la clé de pièce de l'avoir (`credit-note:<id>`, reprise de
  85-4b P2) → AC-11 (c), C-5-14. Points intégrés : prédicat unique de 85-4a et raison `received` retirée par 87-1a
  (AC-1 étape 3, C-5-12) ; avoir à mode changé, interface vers `appliquer_mode_recu_aux_lignes` (AC-3, C-5-12, tests) ;
  règle d'interface du 2026-12-10 (AC-11, C-5-11) ; écriture des taux `8,1 %` (AC-11, C-5-14, test) ; point 14 de la
  reprise (Epic 86 : `sale_method_differs`, cas (c), recoupement au taux net, C-5-13). Lignes lues au code :
  `credit_notes.rs:396`, `routes/credit_notes.rs:224`, `vat.rs:227`, `WriteOffDialog.svelte` (nature, date),
  `invoices/[id]/+page.svelte:2281-2310`, `product-helpers.ts:43`. Statut laissé `drafted` (un MEDIUM remédié : passe
  ciblée suivante).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** : passe ciblée, modèle C, une lentille sur le commit `0c15de731`.
  0 CRITICAL, 0 HIGH, 3 MEDIUM, 1 LOW avant remédiation. Remédiation de la P4 relue : `untaxed_part` jugé par le code,
  clé `credit-note:<id>` et mécanisme (`invoice-warnings.svelte.ts`, `retenir`/`prendre`, `InvoiceWarnings.svelte` :
  fiche 85-4b l. 198-201), règle d'interface et écriture des taux (fichier d'epic l. 160-166 ; `formatVatRate`,
  `product-helpers.ts:43-46`, rend `8.10%`), C-5-13 contre le point 14 de la reprise et 86-4a (AC-12, AC-13) : justes.
  MEDIUM : (1) le prédicat unique n'était pas nommé et sa source des raisons était décrite comme « une seule table » de
  85-4a AC-9, alors que 85-4a (AC-8, C-4a-20) fixe `service_documents_codes` → `ServiceDocumentsCodes`,
  `RaisonNonServi::code()`, priorité dans le prédicat → AC-1 étapes 2 et 3 réécrites en une lecture du prédicat,
  C-5-12 le nomme ; (2) AC-3 (b) plaçait le point d'appel de `appliquer_mode_recu_aux_lignes` avant (3 ter), contraire à
  87-1a AC-7 (candidats différés lus juste après (3 ter) en convenu → reçu) → la fiche ne fixe plus la position, renvoie
  à 87-1a et garantit le jugement de l'étape 4 sur la liste finale (AC-3, test, C-5-12) ; (3) AC-6 écrivait
  `vat_role = 'tax'` en littéral, contraire à C-1-10 de 85-1 (signalé par la P5 de 85-1) → rôle lu sur la ligne de TVA de
  la vente rapprochée, recopié. LOW : AC-4 muet sur C-5-13 (point 14 de la reprise) → renvoi ajouté. Valeurs grepées
  dans la fiche, hors ce Change Log : `'tax'` (0), `avant (3 ter)` (0), `une seule table` (0), `service_documents_codes` (2 sites).
  Statut laissé `drafted` (des MEDIUM remédiés : passe suivante requise).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** : passe ciblée, modèle C, une lentille sur le commit `0f3cf391f`.
  0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW avant remédiation. Remédiations de la P5 relues au code et aux fiches : le
  prédicat `service_documents_codes` et ses raisons (`ServiceDocumentsCodes`, `RaisonNonServi::code()`, 85-4a AC-8 et
  C-4a-20) : juste ; le point d'appel de `appliquer_mode_recu_aux_lignes` renvoyé à 87-1a AC-7 (candidats différés lus
  juste après (3 ter), avant (4)) : juste ; le rôle lu sur la ligne de TVA et `SALE_VAT_LINE_ROLES` (85-1, C-1-10) : juste,
  `VatLineRole` existe à `kesh-core/src/accounting/vat_lines.rs:46`. MEDIUM : (1) AC-1 étape 1 recopiait la condition
  « assujettie en méthode effective » que la fiche interdit de recopier (« aucune copie ») ; 85-4a AC-8 ne la nomme pas
  (aucun accesseur) → la clause est attribuée au statut lu à la date, et l'accesseur qui la porterait est renvoyé à
  85-4a (à reprendre là-bas, signalé au rapport) ; (2) AC-3 disait que `SaleVatLine` de 85-1 ne porte pas le rôle, alors
  que 85-1 (AC-1, C-1-10) le porte et que l'AC-6 de cette fiche le lit → AC-3 corrigé. LOW : AC-3 affirmait que les
  verrous de (3 ter) sont « ceux des lignes lues », sans exception au changement de mode (87-1a AC-7 y ajoute le compte
  de TVA due des réglages) → exception renvoyée à AC-3 (b) et C-5-12. Valeurs grepées dans la fiche, hors ce Change Log :
  `'tax'` (0), `avant (3 ter)` (0), `une seule table` (0), `assujettie en méthode effective` (0 hors ce Change Log : AC-1 étape 1 ne recopie
  plus la condition, clause attribuée au statut), `SaleVatLine` (AC-3 et AC-6, cohérents avec 85-1), `est celui des
  lignes lues` (AC-3, avec exception). Statut laissé `drafted` (des MEDIUM remédiés : passe suivante requise).
- 2026-12-10 — **Validation P7 (ciblée sur la P6)** : passe ciblée, modèle B, une lentille sur le commit `26b884cb4`.
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation. Remédiations de la P6 relues au code et aux fiches : rôle porté
  par `SaleVatLine` (85-1 AC-1, C-1-10 ; `VatLineRole` à `kesh-core/src/accounting/vat_lines.rs:46`) : juste ; exception
  au changement de mode des verrous de (3 ter) (87-1a AC-7, lignes 171-208) : juste. MEDIUM : AC-1 étape 1 renvoyait à
  « l'accesseur qui la porterait, à ajouter à 85-4a » — une clause normative sans nom ni test, dont la réalisation
  dépendait d'une autre fiche non modifiée (85-4a AC-8 ne rend que `Servi`, `NonServi(raison)`, `NonAssujetti`) → la
  clause se lit désormais sur le verdict du prédicat (`Servi` ou `NonServi(Received)`), sans copie de condition ni
  accesseur de plus, et l'évolution par 86-4a et 87-1a est renvoyée au prédicat (C-4a-20, C-5-13). LOW : la même
  condition restait écrite en prose à l'AC-4 (« assujettie en effective à la date ») ; la P6 n'avait grepé que
  « assujettie en méthode effective » → AC-4 renvoyé à l'AC-1 étape 1 ; les trois sites restants
  (« assujettie en effective », lignes de tests et C-5-2) décrivent le comportement et restent. Valeurs grepées dans la
  fiche, hors ce Change Log : `assujettie en effective` (4 sites : AC-4, deux lignes de tests, un choix, tous conformes à l'AC-1 étape 1), `accesseur` (1, AC-1 étape 1, pour dire qu'il n'est pas exigé),
  `assujetti en méthode effective` (1, AC-1 étape 1). À reprendre ailleurs : rien (l'ajout d'accesseur à 85-4a n'est
  plus demandé ; le rapport P6 le demandait). Statut laissé `drafted` (un MEDIUM remédié : passe suivante requise).
- 2026-12-10 — **Validation P8 (ciblée sur la P7)** : passe ciblée, modèle B, une lentille sur le commit `86fd334eb`.
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant remédiation (décompte de cette passe seule). MEDIUM : la remédiation de la
  P7 lisait la clause « assujetti en méthode effective » sur `Servi` ou `NonServi(Received)` — l'alternative que 85-4a
  écarte (C-4a-26, ligne 648 de sa fiche : « faux dès 86-4a ») depuis qu'elle a ajouté
  `ServiceDocumentsCodes::est_assujetti_en_methode_effective()` (85-4a AC-8, ligne 305, commit `266ecfc52`) → AC-1
  étape 1 appelle l'accesseur, aucune variante énumérée ; test du prédicat unique complété (sonde sur l'accesseur).
  LOW : l'entrée P7 attribue à l'« AC-4 » le renvoi qui se trouve à l'AC-5 (écriture codée sur document non codé) ;
  relevé daté laissé tel quel, annoté ici. LOW : l'AC-11 et son test décrivaient les autres langues comme « la forme
  d'avant la v0.26.0 » (`8.10%` aujourd'hui) alors que 85-4b a tranché `8.1%` (Q-4b-2, fiche 85-4b ligne 331) →
  aligné. Valeurs grepées dans la fiche, hors Change Log : `NonServi(Received)` (2 : AC-1 étape 1, citée comme
  alternative écartée ; recontrôle), `est_assujetti_en_methode_effective` (3 : AC-1, test, recontrôle), `assujettie en effective`
  (4 : AC-5, deux tests, C-5-2, conformes à l'AC-1), `avant la v0.26.0` (0), `8.10` (1, AC-11, état du code avant
  85-4b). Plafond de huit passes atteint : statut `ready-for-dev` avec la réserve « Recontrôle à l'étape 0 du
  développement ». À reprendre ailleurs : rien (85-4a porte déjà l'accesseur).
- 2026-12-10 — **Alignement de l'écriture des taux sur la release (décision du coordinateur)** : AC-11 (écriture des taux), test de l'écran, C-5-14, points 3 et 4 du recontrôle : `formatVatRate` et l'espace insécable remplacés par `formatSwissRate` et la clé `common-vat-rate` de 85-4b ; trois formes (`8,1 %`, `8.1 %`, `8.1%`). Décompte : 4 sites réécrits, 0 finding au-dessus de LOW après revue. Statut inchangé (une passe ciblée de contrôle suivra).
- 2026-12-10 — **Validation P9 (intégration de la reprise)** : passe d'intégration, modèle A ; hors plafond, la fiche
  ayant déjà eu huit passes (décision du coordinateur). 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW avant remédiation. Points
  intégrés : (E86-22) AC-1, étape 0 réservée à 86-4a, fonction de décision à lignes lues une fois et type somme lu
  sans bras par défaut (C-5-15, test, M10) ; (E86-23, E86-18) AC-11 (a) et (b), phrase de l'avoir rendue vraie au cas (c)
  et au repli, `data-testid` `invoice-credit-note-vat-note` et `write-off-vat-note`, condition `corrects_vat` de la phrase
  du solde (tests) ; (E86-25) vérifié : l'AC-1 étape 1 appelle `est_assujetti_en_methode_effective()` (85-4a AC-8,
  ligne 317 ; C-4a-26) ; point 4 du recontrôle réécrit, point 5 ajouté. MEDIUM : la phrase du dialogue de l'avoir
  (« reprend les codes et les taux ») était fausse au repli comme au cas (c) (AC-11 a). LOW : AC-1 étape 1 en une seule
  phrase illisible (réécrite, sens inchangé) ; recontrôle point 1 muet sur `Received { au_taux_net }` ; colonne
  *Code TVA* du cas (c) montrant des codes que l'écriture n'a pas (dit à l'AC-11 a). Lignes lues :
  `WriteOffDialog.svelte:145-237` (testid `write-off-*`), `invoices/[id]/+page.svelte:2301-2313` (`invoice-credit-note-*`),
  85-4a ligne 317, 86-4a (AC-13, C-4a-6, `sale_entry_lines`), 86-4b (AC-1, AC-3, `vat-method-notice-credit-note`).
  Valeurs grepées dans la fiche, hors Change Log : `reprend les codes` (2 : AC-11 a, dans la négation, et C-5-15),
  `invoices-write-off-vat-note` (1, C-5-15), `formatVatRate` (2, AC-11 et recontrôle 4, pour dire qu'il n'existe plus).
  Statut laissé `drafted` (une passe ciblée suivra). À reprendre ailleurs : 86-4b (son nom de repli
  `invoices-write-off-vat-note` n'a plus d'objet : le nom est `write-off-vat-note`).
- 2026-12-10 — **Validation P10 (ciblée sur la P9)** : passe ciblée, modèle B, une lentille sur `c10c83150`. 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 1 LOW, tous remédiés. MEDIUM : (1) AC-11 (a), la phrase de l'avoir déclarée « vraie dans tous les
  cas » finissait par « Kesh le signale après l'émission », faux au repli sans avertissement (date non assujettie,
  AC-1 étape 2 ; vente non codée hors de la méthode effective, étape 1) → « quand c'est à vérifier », motif écrit ;
  (2) AC-1 étape 0, réduite au cas (c) et interdisant à sa sortie le jugement de l'étape 4, contredisait 86-4a AC-13
  (étape 0 qui traite aussi (a) et (b), et pour (b) « le jugement de la version codée avant repli est celui de 85-5
  AC-1, inchangé ») → étape 0 aux trois cas, jugement de l'étape 4 en fonction séparée appelable par l'étape 0, statut
  reçu en paramètre et non relu (AC-1, test, C-5-15, recontrôle 5). Point de plus, venu de la P9 de 85-4a (non
  compté au décompte de cette passe, remédié) : AC-1 étapes 2 et 3, verdict lu par un `match` exhaustif sans bras `_`
  (86-4a ajoute `ServiAuTauxNet` et `Received { au_taux_net }`), raison par `raison.code()` seul. LOW : test de la phrase de l'avoir non décidable
  (« aucune affirmation sans condition ») → texte français exact et clé dans les quatre locales. Lignes lues : 86-4a
  (e86) l. 269-305 (AC-13, cas (a) (b) (c), étape 0), l. 100-105 (`Received { au_taux_net }`, accesseur), 86-4b l. 110-119 ;
  `invoices/[id]/+page.svelte:2295-2318` (testids `invoice-credit-note-*`), `:336` (`corrects_vat` à l'écran) ;
  `WriteOffDialog.svelte:145-237` ; `invoice_settlement.rs:162` (`corrects_vat`). Valeurs grepées dans la fiche, hors
  Change Log : `le signale après` (1, AC-11 a), `aucune lecture du statut` (0), `cas (c)` (étape 0 et C-5-15
  réécrits). Statut `drafted` (une passe ciblée suivra). À reprendre ailleurs : 86-4b l. 119, nom de repli
  `invoices-write-off-vat-note` (déjà signalé en P9).
- 2026-12-10 — **Validation P11 (ciblée sur la P10)** : passe ciblée, modèle C, une lentille sur `d2e23a09a`. 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 0 LOW, remédié. MEDIUM : AC-1 (iii), la fonction « séparée » que 86-4a appelle au cas (b) était le
  jugement de l'étape 4 **contrôles compris** ; or au cas (b) les codes de la vente ne sont pas valides pour la méthode
  de la date (rang 4) : les contrôles auraient rendu `code_unusable` au lieu de `sale_method_differs` (86-4a AC-13) →
  la fonction séparée est le seul **jugement du gel** (« jugement de la version codée avant repli », mot de 86-4a),
  l'étape 4 appelle les contrôles puis elle, l'étape 0 n'appelle jamais les contrôles (AC-1, test, C-5-15, recontrôle
  5). Remédiations de la P10 relues et justes : phrase de l'avoir (AC-11 a, repli sans avertissement aux étapes 1 et 2),
  `match` exhaustif des étapes 2 et 3, test de la phrase (texte exact). Lignes lues : 86-4a (e86) AC-13 (cas (a) (b)
  (c), « Où 86-4a s'insère », gel), 86-4b AC-3 ; fiche l. 83-140, 248-262, 283-292, 350-354, 510-518, 560-565. Valeurs
  grepées dans la fiche, hors Change Log : `jugement de l'étape 4` (4 sites, tous réécrits), `le signale après` (1, juste),
  `étape 0` (sites cohérents). Statut `drafted` (une passe ciblée suivra, la correction touchant la définition d'une
  fonction). À reprendre ailleurs : 86-4b AC-3 l. 119, nom de repli `invoices-write-off-vat-note` (déjà signalé P9, P10).
- 2026-12-10 — **Validation P12 (ciblée sur la P11)** : passe ciblée, modèle B, une lentille sur `81edad327`. 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 1 LOW, remédié. Remédiation de la P11 relue et juste : la fonction séparée est le seul jugement du
  gel, l'étape 4 appelle les contrôles puis elle, l'étape 0 ne les appelle jamais ; le cas (b) de 86-4a (AC-13, branche
  epic/tva-6-tdfn, l. 303 : « le jugement de la version codée avant repli est celui de 85-5 AC-1, inchangé ») rend donc
  `sale_method_differs`, jamais `code_unusable`. Sites cohérents : AC-1 (iii), test de la décision d'AC-1, C-5-15,
  recontrôle 5. LOW : les entrées et la position de la fonction du gel n'étaient pas écrites (la construction des
  lignes codées était rangée dans l'étape 4) → elle reçoit les lignes déjà lues et la date, en dérive l'état codé
  (`EtatEcriture`, `freezes.rs:553` : date, comptes, présence d'un code ; `vat_gel_facts`, `journal_entries.rs:1995`,
  ne lit que les dates) sans les contrôles, et s'appelle à la position de l'étape 4. Valeurs grepées dans la fiche,
  hors Change Log : `jugement de l'étape 4` (0 hors « Position », l. 140, juste : chemin de l'étape 4), `jugement du gel`
  (4 sites cohérents), `code_unusable` (étape 4 et AC-11, justes). Statut `ready-for-dev`. À reprendre ailleurs :
  86-4b AC-3 l. 119, nom de repli `invoices-write-off-vat-note` (déjà signalé P9 à P11).
- 2026-12-14 — **Étape 0 du développement (recontrôle)**, lignes lues :
  (1) `kesh-core/src/accounting/vat_lines_documents.rs:168` `pub fn est_assujetti_en_methode_effective(&self) -> bool`
  — vrai pour `Servi` et `NonServi(Received)`, faux pour `NonAssujetti`, `NonServi(NetTaxRate|FlatRate)` : appelé tel
  quel par `diminutions_tva::etape_origine`, aucune variante énumérée pour cette clause. (2) AC-5, document non codé :
  même étape, `document_code = false`. (3)-(4) `frontend/src/lib/shared/utils/amount-format.ts` `formatSwissRate` existe ;
  `vat-rates-at-date.svelte.ts:119` `libelleTaux` = `formatSwissRate` + `common-vat-rate` : réemployé, aucun formateur
  neuf ; `credit-notes/[id]/+page.svelte:28` `const COLONNES_LIGNES = 6` et `colspan="5"` (l. 219, 226) : passés à 7 et
  `COLONNES_LIGNES - 1` (colonne *Code TVA*). (5) C-5-15 : la décision reçoit les lignes lues une fois
  (`invoice_settlements::sale_entry_lines`, sonde `SALE_ENTRY_LINES_READS`), rend `DecisionDiminution` lu par `match`
  sans bras `_` (deux sites), gel séparé (`juger_gel_version_codee`) ; `data-testid` `invoice-credit-note-vat-note` et
  `write-off-vat-note` posés. (6) `invoices.rs:409` `ligne_pied_de_facture` porte le compte brut ; les bases attendues
  du miroir se résolvent comme le générateur (`revenue_account_id.unwrap_or(défaut)`), la TVA attendue ne dépend pas du
  compte. Transmissions (`issues-a-ouvrir.md`, « Pour 85-5 ») : commentaire `credit_notes.rs:284-285` « somme des
  arrondis par ligne » corrigé (règle de la facture) ; compte non résolu de l'avoir : (6) ; repli positionnel de
  `sale_vat_lines` à deux codes de même taux après recodage partiel (L-4) : **non couvert** — la version codée exige la
  forme codée et refuse en `SALE_VAT_NOT_FOUND`, comportement documenté (C-5-18), issue proposée ; test direct de
  SANSIP : renvoyé à 85-8 (Q-5-3). Charte d'interface lue (`origin/main`, `charte-interface.md`, `…-ecarts.md`) :
  écarts laissés écrits au fichier d'epic, § *Reprises pour l'epic d'écran*. Registre C-0-* : aucune contradiction
  relevée (C-0-4 années non servies appliqué).
- 2026-12-14 — **Développement** (lots A et B livrés ensemble, un commit de code `fc86dc015` puis un commit de test
  `267dce5fb` : la revue peut les lire en deux lots, mêmes fichiers séparés par module). Choix C-5-16 à C-5-20, Q-5-3.
  Statut `review`. Détail : Dev Agent Record.
- 2026-12-14 — **Revue de code P1** (passe complète, modèle A ; rapport `85-5-review-p1.md`) : 0 CRITICAL, 1 HIGH,
  2 MEDIUM, 9 LOW. Prémisses vérifiées au code avant chaque correctif.
  - **H1 corrigé** (défaut comptable, décision du coordinateur ; C-5-21 au registre et ici, Q-5-2 rouverte) : prémisse
    vérifiée — `vat_form.rs` ne compte une part de code non imposable que par une ligne de base, et le solde n'en
    écrivait aucune. Le solde codé écrit désormais la base de chaque part sans TVA en ligne de base codée au débit du
    compte de la nature (`vat::parts_sans_tva`, `invoice_settlements::BaseDeSolde`, `write_off_journal_lines(…,
    bases_codees)`, groupes sur les codes écrits), sauf nature de type charge (`untaxed_part` gardé, lu sur le type
    du compte sous verrou). Tests : `h1_l_escompte_d_une_exportation_reduit_200_et_220` (exportation 1000.00 validée,
    réglée de 980.00, escompte 20.00 : lignes exactes, 200 = 980 et 220 = 980, concordance sans écart ; escompte dans
    la période suivante : 200 = −20, 220 = −20), `h1_une_perte_mixte_sur_un_compte_de_produit`, `la_base_des_parts_sans_tva`
    (cœur). Mutation « ligne de base retirée » : les deux tests H1 rouges (journal `e855/mut-p1.log`).
  - **M1 corrigé** (contrat et manuel ; l'AC-1 ne fait juger le gel qu'à l'étape 4 : le code est conforme, le texte
    ne l'était pas) : `docs/api-external.md` (paragraphes et tableaux du solde et de l'avoir) et `facturation.tex`
    disent exactement quand `VAT_PERIOD_FILED` s'applique (vente et document codés, année servie, ligne codée écrite ;
    y compris le repli d'un code inutilisable ; jamais les replis des étapes 1 à 3).
  - **M2 corrigé** : l'avis `code_unusable` se lit par famille de refus (code ; compte de produit devenu une charge ;
    autre compte), sans constante (charte ME6), avec le recours d'un administrateur ; trois clés par locale
    (`invoices-not-coded-code-unusable-{code,expense,account}`), l'ancienne retirée ; `invoice-warnings.test.ts`
    réécrit (test qui rougit si une constante est affichée).
  - **LOW du périmètre corrigés** : L1 (taux écrit une fois dans le détail du solde : libellé du code, ou taux seul pour
    une part sans code ; montant après « : ») ; L5 (`untaxed_part` sans « 200 et 220 », la cause dite : nature de
    charge) ; L6 (`l_etape_4_juge_la_liste_finale` : témoin d'une liste valide qui se replie, puis la liste modifiée
    jugée) ; L7 (annulation d'un solde compté dans un décompte déposé → 409, `GET …/settlements` d'une autre société →
    404, export CSV avec `vatCodeId`) et mutations M2, M3, M10 jouées et rouges ; L8 (captures `01`/`02` d'un avoir à
    deux codes, `06-solde-bandeau`) ; L9 (ligne du tableau des refus du solde limitée au repli).
  - **Renvoyés en issue** (hors périmètre) : L2 (repli d'une vente codée à deux comptes de TVA), L3 (recodage partiel,
    deux codes de même taux), L4 (test direct SANSIP, ou 85-8).
  - **Gates** : fmt vert ; clippy `-D warnings` vert (`clippy-p1`) ; nextest ciblée `cible-p1` 1596/1596 ; **nextest
    complète `review-p1` : 9008/9008 passés, 29 ignorés** ; `front.sh review-p1` : check, lint-i18n, build verts,
    test:unit **521 fichiers, 9165 passés** ; **E2E partiel `e2e-review-p1`** (diminutions-codees, invoice-write-off,
    credit-notes, invoices-settlement-cancel) : **11 passés, 0 échec**. Mutations `mut-p1` (H1, M2, M3, M10 en lot
    disjoint) : rouges attendus, annulées.
- 2026-12-15 — **Revue de code P2** (passe complète, modèle B ; rapport `85-5-review-p2.md`) : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 2 LOW. Prémisses vérifiées au code.
  - **M-1 corrigé** — prémisse confirmée par le calcul : deux exportations de 150.00, solde de 100.01 → bases exactes
    50.005 + 50.005, arrondies une à une 100.02 > débit de la nature 100.01 → `DbError::Invariant` (500). Remède : la
    règle de répartition **existante** est réemployée — `repartir_au_plus_fort_reste` du pied (Story 85-3,
    `kesh-core/src/accounting/pied.rs`), appelée par `vat::parts_sans_tva` sur le total au centime des parts sans
    TVA ; la somme des bases égale ce total (50.01 + 50.00, égalité départagée par le code croissant). Tests :
    `les_bases_sans_tva_se_repartissent_au_plus_fort_reste` (cœur), `m1_deux_bases_sans_tva_a_cheval_sur_le_demi_centime`
    (API : écriture équilibrée à 100.01, bases 50.01 / 50.00, 200 = 199.99). Mutation (total faussé, repli à
    l'arrondi part par part) → les deux rouges, le test API en `500` (journal `e855/mut-p2.log`) ; annulée.
  - **M-2** (la concordance ne voit pas une ligne de base manquante) : hors de ce lot, porté au coordinateur par
    l'orchestrateur.
  - **L-1 corrigé** — l'avertissement `untaxed_part` (quatre locales, repli Svelte) dit que le chiffre 200 et le
    chiffre du code de la vente resteront trop élevés du montant de la part, et comment corriger : compte de
    diminution de produit, ou écriture manuelle codée (débit d'un compte de produit en base avec le code de la vente,
    crédit du compte de charge) ; manuel FR et `docs/api-external.md` alignés. Aucun autre changement d'écriture.
  - **L-2 corrigé** — prémisse : un code à la fois taxé et sans TVA aurait partagé un groupe, où la base déclarée de
    sa ligne de TVA ne compte plus (C-1-20 de l'Epic 83). Les groupes de l'écriture du solde sont désormais
    `(code, base)` : la ligne de TVA et la ligne de base d'un même code ont deux groupes. Test unitaire
    `un_code_taxe_et_sans_tva_a_deux_groupes` (cas inatteignable par une facture d'aujourd'hui, le taux venant du
    code à la date).
  - **Gates** : fmt et clippy verts (`clippy-p2`) ; nextest ciblée `cible-p2` 1579/1579 ; **nextest complète
    `review-p2` : 9011/9011 passés, 29 ignorés** ; `front.sh review-p2` : check, lint-i18n, build verts, test:unit
    **521 fichiers, 9165 passés** ; **E2E partiel `e2e-review-p2`** (diminutions-codees, invoice-write-off) :
    **6 passés, 0 échec**.
- 2026-12-16 — **Revue de code P3** (passe complète, modèle C ; rapport `85-5-review-p3.md`) : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 8 LOW. Prémisses vérifiées au code.
  - **M1 corrigé** (dans la story) — prémisse confirmée : `settlement_cancellation.rs` ne lisait aucun gel de TVA ;
    `cancellable` valait `true` et le clic rendait `409`. Un rang neuf de la queue commune d'annulation,
    `SettlementCancelBlocker::VatPeriodFiled` (code `VAT_PERIOD_FILED`, étiquette = la période déposée
    `AAAA-MM-JJ/AAAA-MM-JJ`), après les comptes archivés et avant le verrou de période (l'ordre du socle), jugé par
    **la fonction du refus** : `journal_entries::refuser_si_periode_tva_deposee`, rendue paramétrable en lecture
    (`Lecture::Verrouillante` pour la décision des diminutions, `Lecture::Conseil` pour la queue), si l'écriture porte
    une ligne codée. Sous la datation de l'origine seulement (la datation du jour n'est plus passée en production,
    Story 63-1 ; la garde lexicale `cancellation_dating_today_lexical` l'impose). Le rang vaut pour toute annulation
    par la queue (règlement ou solde, dé-rapprochement, facture fournisseur) : textes des trois familles (quatre
    locales, replis Svelte, phrase de la période en dates suisses `settlement-cancel-blocked-vat-period-filed-period`),
    exemptés des gardes de réouverture d'exercice (`loader.rs` : un décompte, non un exercice). `VAT_RETURN_FROZEN`
    n'est pas produit : la contre-passation est une écriture neuve, comptée par aucun décompte. Contrat
    (`docs/api-external.md`, ligne de la table de l'annulation et phrase du solde codé) et manuel (ligne `keshrefus`
    de *Annuler un règlement ou un solde*, la raison à la place du bouton). Test : l'AC-9 lit `cancellable = false`,
    `cancelBlockedBy = "VAT_PERIOD_FILED"`, `cancelBlockedLabel = "2026-01-01/2026-03-31"`, puis le clic en `409`
    au code fixé. Mutation (rang neutralisé) → rouge (`cancellable` `true`, journal `e855/mut-p3.log`) ; annulée.
  - **M2 corrigé** — *Notes de version* : le solde d'une exportation réduit 200 et 220, sauf nature de type charge
    (signalée) ; les refus `VAT_PERIOD_FILED` (avoir, solde, annulation du solde) écrits.
  - **LOW corrigés en lot** : L1 (recours de `untaxed_part` : un administrateur désigne un compte de diminution de
    produit, *Administration → Facturation, Solde du reste*, puis annuler et refaire le solde ; ou écriture manuelle
    codée — quatre locales, repli, manuel, api-external) ; L2 (de-CH « Die Entgeltsminderung wird… », « Konto dieser
    Ausbuchungsart » ; en-CH « the reduction is posted… », « the account of this write-off type ») ; L3
    (`vat::codes_sans_tva` retiré de la production, aide de test seulement ; doc de `write_off_vat_shares` renvoie à
    `parts_sans_tva`) ; L4 (AC-6 et AC-7 renvoient à C-5-21 ; Dev Agent Record : 13 clés par locale recomptées,
    écart du taux répété barré, C-5-21 aux écarts, gates des revues renvoyés ici) ; L5 (test
    `l5_le_gel_d_un_solde_d_exportation_seule` : nature de charge admise avec `untaxed_part`, nature de produit
    refusée `409 VAT_PERIOD_FILED` ; assertion de l'AC-9 fixée à un code) ; L6 (« le compte de la nature reste sans
    code » nuancé, « un groupe par code » → un groupe par couple (code, rôle) — manuel, api-external) ; L7 (« TVA
    corrigée — » sépare le libellé du code ; test Vitest) ; L8 (`code_unusable/account` : « un compte de l'écriture
    ne peut plus porter le code TVA de la vente », comptes désignés pour la facturation nommés — quatre locales,
    repli, test sur `VAT_BASE_LINE_ON_VAT_ACCOUNT`).
  - Montage de test : `ecriture_attendue` (`kesh-db/tests/invoice_settlement.rs`) couvre la variante neuve ; garde
    i18n `sitesTotal` 5261 → 5265 et `CLES_RELEVEES` 533 → 534, relevés par les gardes.
  - **Gates** : fmt vert ; clippy `-D warnings` vert (`clippy-p3e`) ; nextest ciblée `cible-p3` 642/642 puis
    `cible-p3b` 198/198 ; nextest complète `review-p3` (avant les deux derniers correctifs) : 9010/9013, trois rouges
    de gardes (inventaire lexical de `CancellationDating::Today`, deux gardes de réouverture d'exercice), corrigés ;
    **nextest complète `review-p3b` (au dernier état du code) : 9013/9013 passés, 29 ignorés** ; **E2E partiel
    `e2e-review-p3`** (diminutions-codees, invoice-write-off, invoices-settlement-cancel) : **8 passés, 0 échec** ;
    `front.sh review-p3` : check, lint-i18n, build verts, test:unit **521 fichiers,
    9168 passés**.
- 2026-12-16 — **Revue de code P4** (passe complète, modèle A ; rapport `85-5-review-p4.md`) : 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 4 LOW. Prémisses vérifiées au code.
  - **M1 corrigé** (contrat) — prémisses confirmées : `docs/api-external.md` disait encore, au code `VAT_PERIOD_FILED`,
    « ne l'annoncent pas encore » ; la section de la facture fournisseur et la table du dé-rapprochement ne
    l'énuméraient pas ; dans la table du règlement, sa ligne suivait `PERIOD_LOCKED`. Corrigé : phrase du code
    (les annulations l'annoncent, `blockers[]` de la réévaluation non), ligne placée avant `PERIOD_LOCKED` avec ses
    `details`, mention dans les refus et `cancelBlockedLabel` de la facture fournisseur, ligne du dé-rapprochement
    (`409` sans `details` pour un règlement groupé), `cancelBlockedLabel` des lectures du règlement et du
    rapprochement.
  - **M2 corrigé** (manuel, notes de version) — `facturation.tex` (le refus vaut pour tout règlement ou solde dont
    l'écriture porte un code), `factures-fournisseurs-et-paiements.tex` (puce avant celle du verrou),
    `reconciliation-bancaire.tex` (puce des refus et constat du rattachement) ; *Notes de version* : les trois
    familles.
  - **M3 corrigé** (tests) — `m3_le_de_rapprochement_d_une_ecriture_codee_en_periode_deposee`
    (`diminutions_codees_e2e.rs` : encaissement codé rattaché, témoin `cancellable = true` avant le dépôt, puis
    annonce `VAT_PERIOD_FILED` et période, clic `409` ; cas négatif : la même écriture au T2 non déposé, annoncée
    annulable et annulée) ; `l_annulation_d_un_achat_code_en_periode_deposee_est_annoncee`
    (`supplier_invoice_vat_codes_e2e.rs` : même schéma, achat codé du T1 déposé, puis achat codé du T2 annulé) ;
    l'assertion de `le_gel_tient_sur_chaque_geste` fixée à `VAT_PERIOD_FILED`. Mutation du garde `OriginDate`
    (`!=`) → les trois tests des trois familles rouges (journal `e855/mut-p4.log`) ; annulée.
  - **Tests existants relus** (demande du coordinateur) : aucun test n'attendait `cancellable = true` ni une
    annulation réussie pour une écriture codée datée d'une période déposée. `grep` des tests qui déposent une
    période et annulent : `diminutions_codees_e2e.rs` (AC-9, annonce et `409` ; annulation d'un solde sans dépôt :
    sans objet), `invoice_vat_codes_e2e.rs:1647` (règlement non codé, sans dépôt : sans objet),
    `supplier_invoice_vat_codes_e2e.rs` (`le_gel_tient_sur_chaque_geste` : attendait déjà `409`, assertion fixée),
    `admin_full_import_e2e.rs:5147` (sans TVA : sans objet) ; Playwright : aucune spec ne dépose une période puis
    annule ; Vitest : écrans mockés, sans objet.
  - **LOW du périmètre corrigés en lot** : L1 (« l'ordre du socle » nuancé dans `errors.rs` et
    `settlement_cancellation.rs` : avant le verrou comme le socle, après l'archivage par héritage de la queue — l'entrée
    P3 ci-dessus, relevé daté, n'est pas réécrite) ; L2 (commentaire du saut sous la datation du jour : la seule
    datation de production, le rang disparaîtra avec elle, #1759) ; L3 (dé-rapprochement groupé : `409` sans
    `details`, documenté comme `ACCOUNT_ARCHIVED` ; lui donner les `details` changerait le contrat des autres
    motifs du même refus) ; L4 (phrase soudée de la doc de `parts_sans_tva` coupée).
  - **Gates** : fmt vert ; clippy `-D warnings` vert (`clippy-p4`) ; nextest ciblée `cible-p4` 108/108 ;
    **nextest complète `review-p4` : 9015/9015 passés, 29 ignorés** ; **E2E partiel `e2e-review-p4`**
    (invoices-settlement-cancel, reconciliation-cancel, reconciliation-link-entry, diminutions-codees) :
    **12 passés, 0 échec**. Frontend non touché : pas de `front.sh`.
- 2026-12-16 — **Revue de code P5** (passe ciblée sur `449db2445`, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW
  (rapport `85-5-review-p5.md`). Constat de l'orchestrateur sur M1 : le mtime 06:51:54 des deux fichiers de test est
  celui de **tous** les `.rs` du worktree (`kesh-core/src/lib.rs` compris) — le `touch` de `cible_propre`
  (`fraicheur`, C-0-16) au démarrage de l'E2E, non une édition ; le coordinateur demande néanmoins le gate complet
  rejoué à la tête après le lot P5, qui répond à M1. LOW L-a (doc de `le_gel_tient_sur_chaque_geste`) et L-c (puce du
  manuel fournisseur) corrigés par l'orchestrateur avant la sixième passe, hors production, non commités ; L-b et L-d
  et le gate complet portés par l'agent de développement (lot P5, ci-dessous).
  - **L-b corrigé** (tests, hors production) — cas négatif « écriture **non codée** datée d'une période déposée »
    ajouté aux deux tests serveur du lot P4 : `m3_le_de_rapprochement_d_une_ecriture_codee_en_periode_deposee`
    (encaissement non codé du T1, `D banque / C débiteurs`, rattaché : annoncé annulable, annulé en `200`) et
    `l_annulation_d_un_achat_code_en_periode_deposee_est_annoncee` (achat du T1 dont l'écriture est décodée par SQL —
    montage d'une pièce antérieure au codage, une année servie exigeant un code à la validation : annoncé
    annulable, annulé en `200`).
  - **L-d corrigé** (manuel) — « (depuis la release de l'Epic~85) » retiré des deux puces
    (`factures-fournisseurs-et-paiements.tex`, `reconciliation-bancaire.tex`). Motif : le manuel utilisateur ne date
    aucune autre règle de l'Epic 85 ; seul le chapitre de mise à jour de l'administration nomme une version non
    publiée, par son epic (`sec:maj-epic-85`), et le numéro n'est connu qu'au tag. Ne rien dater dans le manuel
    utilisateur est la convention la plus sûre : rien à reprendre au tag.
  - **Gate complet à la tête `603fcadd8`** (commit `test(85-5) : revue de code P5` posé à 07:06:07, worktree propre ;
    aucune édition pendant les gates, `git status` vide à leur fin ; cette ligne de compte rendu est le seul ajout
    ensuite, dans un commit qui ne touche que la fiche) — journaux `kesh-gate-logs/epic-tva/epic-85/e855/` :
    `fmt-check-p5` (07:06:12) `cargo fmt --check` vert ; `clippy-p5` (07:06:23 → 07:13:53) `-D warnings` vert ;
    **`final-p5` (07:13:54 → 07:47:30) nextest complète : 9015/9015 passés, 29 ignorés** ; **`front.sh final-p5`
    (07:47:30 → 07:58:53)** : check, lint-i18n, build verts, test:unit **521 fichiers, 9168 passés** ; **E2E partiel
    `e2e-final-p5` (07:58:53 → 08:03:16)**, port 3856 (invoices-settlement-cancel, reconciliation-cancel,
    reconciliation-link-entry, diminutions-codees, invoice-write-off) : **14 passés, 0 échec**. Pré-vol ciblé
    `cible-p5` (avant le commit) : 3/3.
- 2026-12-16 — **Revue de code P6** (passe ciblée sur `603fcadd8` et `6fbd191bb` ; rapport `85-5-review-p6.md`) :
  0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW — **boucle close**.
  - **F1** (annotation de l'entrée P5, non réécrite) : L-a et L-c, dits « non commités » dans l'entrée P5, l'étaient
    au moment où elle a été écrite ; ils sont entrés dans `603fcadd8`.
  - **F2** (annotation de l'entrée P5) : l'heure de départ de `clippy-p5` déclarée (07:06:23) est celle du lancement
    du script, qui a d'abord attendu le verrou partagé ; la compilation a tourné d'environ 07:11:51 (`touch` de
    `cible_propre`) à 07:13:53 (« Finished … in 2m 02s »).
  - **F4** : une ligne de doc dans `l_annulation_d_un_achat_code_en_periode_deposee_est_annoncee` dit que seule
    l'écriture d'achat est décodée, les lignes de la facture restant codées sans effet (la queue ne lit que
    l'écriture). Commentaire seul ; `cargo fmt --check` vert.
  - **F3** (formule « depuis la release de l'Epic 85 » dans `docs/api-external.md`) et **F5** (E2E partiel au
    dernier commit de code) : hors périmètre, portés par l'orchestrateur.

## Dev Agent Record

### Fichiers

Serveur : `crates/kesh-core/src/accounting/vat.rs` (entrées et ventilation par code, `vat_code_id`),
`crates/kesh-db/src/repositories/diminutions_tva.rs` (neuf : décision AC-1), `crates/kesh-db/src/repositories/mod.rs`,
`crates/kesh-db/src/repositories/invoice_settlements.rs` (`sale_entry_lines`, `PartDeSolde`, JSON additif),
`crates/kesh-db/src/repositories/credit_notes.rs` (miroir, recoupement, décision, `warnings`, audit),
`crates/kesh-db/src/repositories/invoice_settlements_write.rs` (solde codé, appariements, décision, audit),
`crates/kesh-db/src/repositories/journal_entries.rs` (`refuser_si_periode_tva_deposee`),
`crates/kesh-api/src/routes/credit_notes.rs` (`vatCodeId`, `priceType`, `warnings`),
`crates/kesh-api/src/routes/invoices.rs` (`vatShares`, `warnings` du solde).
Tests : `crates/kesh-api/tests/diminutions_codees_e2e.rs` (neuf, 17 tests), `crates/kesh-db/tests/diminutions_tva.rs`
(neuf, 3), `crates/kesh-api/tests/invoice_vat_codes_e2e.rs` (solde codé), `crates/kesh-db/tests/invoice_write_off.rs`
(`PartDeSolde`), tests unitaires de `vat.rs`, `diminutions_tva.rs`, `credit_notes.rs`, `invoice_settlements.rs`.
Écran : `frontend/src/routes/(app)/credit-notes/[id]/+page.svelte`, `frontend/src/routes/(app)/invoices/[id]/+page.svelte`,
`frontend/src/lib/features/invoices/{WriteOffDialog.svelte,InvoiceSettlements.svelte,invoice-warnings.ts,write-off.ts,invoices.types.ts}`,
`frontend/src/lib/features/credit-notes/credit-notes.types.ts` ; tests `WriteOffDialog.test.ts`,
`invoice-warnings.test.ts`, `InvoiceSettlements.vat-shares.test.ts` (neuf), `diminutions-textes.test.ts` (neuf),
`credit-note-display-page.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` 5257 → 5261, puis 5265 à la
revue de code P3, relevé par la garde) ; E2E `frontend/tests/e2e/diminutions-codees.spec.ts` (neuf, 3 tests).
i18n : `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (13 clés neuves par locale, recomptées par
`git diff fc86dc015~1` : 7 au développement, 9 après la revue de code P1 — `code_unusable` en trois familles —, 13 après
la revue de code P3 — motif `VAT_PERIOD_FILED` de l'annulation).
Docs : `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/facturation.tex`,
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (sans PDF), fichier d'epic (écarts de charte).

### Gates réellement exécutés (journaux `kesh-gate-logs/epic-tva/epic-85/e855/`)

Ceux du développement ci-dessous ; ceux des revues de code P1, P2 et P3 sont à leurs entrées du Change Log.

- `cargo fmt --all -- --check` vert (après `cargo fmt --all`) ; clippy workspace `-D warnings` vert (`clippy-1`, `clippy-2`).
- nextest ciblé `cible-1` (binaires touchés + lib kesh-db + lib kesh-core) : 1630 exécutés, 1629 passés, 1 échec de
  montage (`perte_deux_codes…` : second compte `VatPayable` refusé par l'unicité du rôle → impôt préalable), corrigé ;
  `cible-2` (`binary(diminutions_codees_e2e)`) : 17/17.
- **nextest complète `final`** (au `fc86dc015`) : **9003 exécutés, 9003 passés, 29 ignorés** (kesh-mariadb-dev2).
- `front.sh final` : check 0 erreur, lint-i18n vert, build vert, test:unit **8 échecs** (`credit-note-display-page.test.ts` :
  mock i18n sans `i18nLocale`, six colonnes attendues) → corrigés (`267dce5fb`) ; **`front.sh final2`** : check 0 erreur
  (31 avertissements existants), lint-i18n vert, **test:unit 521 fichiers, 9164 passés**, build vert.
- **E2E partiel `e2e-final`** (port 3856, au `fc86dc015`, specs `diminutions-codees`, `credit-notes`,
  `invoice-write-off`, `invoices-settlement-cancel`, `invoice-vat-codes`, `credit-note-unknown-outcome`) : **16 passés,
  1 ignoré, 0 échec**. Vaut au dernier commit de code : `267dce5fb` ne change qu'un test Vitest.
- Vitest ciblés : `vitest-1` 5 fichiers 36/36, `vitest-i18n` 100/100, `vitest-2` 12/12.
- Captures (thème clair) : `kesh-gate-logs/epic-tva/epic-85/85-5/captures/` — `01-avoir-dialogue`,
  `02-avoir-code-fiche`, `03-avoir-replie-bandeau`, `04-solde-dialogue`, `05-solde-tva-par-code` (les autres fichiers du
  dossier viennent de `invoice-vat-codes.spec.ts`).

### Mutations jouées (une par une ou par lot disjoint, annulées par `git restore`)

M1 (ligne de nature codée) → 6 rouges (escompte, perte, parts sans TVA, 2023, annulation…) ; M4 (« codée » = présence
d'une ligne de TVA), M7 (gel non jugé avant repli), M8 (avertissements base × taux repris), M9 (frais bancaires décidés)
en un lot → rouges respectifs : avoir tout à 0 % et parts sans TVA ; gel (`201` au lieu de `409`) ; 2023
(`VAT_AMOUNT_DEVIATION`) ; frais (`origin_not_coded`). M5 (avoir recalculé au lieu du miroir) et M6 (base déclarée
retirée) en un lot → per_rate, miroirs, escompte, perte… rouges. Non jouées : M2 (date de la contre-passation — couverte
par l'assertion de date du premier test), M3 (taux à la date de l'avoir — le miroir ne porte aucun taux, le test 2023
vérifie 7,70 gardé), M10 (relecture dans l'étape 1 — les étapes reçoivent une tranche, structurellement sans lecteur ;
la sonde de comptage du test API vaut 1 lecture par geste).

### Inventaire des chemins d'écriture (clos)

`grep -rn "create_credit_note(\|write_off_journal_lines(\|write_off_vat_shares(" crates/` : `create_credit_note` (route
`routes/credit_notes.rs:247`), `write_off_journal_lines` (`invoice_settlements_write.rs:922`, seul appelant de
production), `write_off_vat_shares` (`invoice_settlements_write.rs:782`, `:798`, une fonction, deux entrées). Tous
écrivent par `journal_entries::create_in_tx`. L'annulation d'un solde (`reverse_in_tx`) est inchangée (test
`annulation_d_un_solde_neuf_et_ancien`).

### Écarts à la fiche

- Lots A et B livrés dans le même commit (ordre de la dérogation non suivi pour les commits ; revue séparable par
  fichiers).
- C-5-16 (gel sur la version codée), C-5-18 (L-4 non couvert, repli d'une vente codée à deux comptes).
- Le rapport TVA historique (`kesh-report/src/vat_report.rs`) n'existe plus sur cette branche : rien à vérifier ;
  l'export CSV dump le JSON brut (clé `vatCodeId` portée par construction, non testé par une route d'export).
- `GET …/settlements` d'une facture d'une autre société : 404 inchangé (garde existante de `factures::reglements`),
  aucun test neuf.
- ~~Le libellé d'une part de solde répète le taux~~ : corrigé à la revue de code P1 (L1), le taux s'écrit une fois.
- **C-5-21** (revue de code P1, H1) : la part sans TVA d'un solde codé s'écrit en ligne de base codée au débit du
  compte de la nature (AC-6 et AC-7 amendés, renvoi écrit dans les deux) ; la limite ne vaut plus que pour une nature
  de type charge. Bases réparties au plus fort reste et groupes `(code, base)` (revue de code P2).
- Revue de code P3 (M1) : l'annulation d'un solde codé daté d'une période de TVA déposée est annoncée par la lecture
  (`cancellable = false`, `VAT_PERIOD_FILED`), par la fonction du refus — rang neuf de la queue commune
  d'annulation, qui vaut aussi pour le dé-rapprochement et la facture fournisseur.
