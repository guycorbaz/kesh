# Story 85-8a2 : Le rappel se rend toujours, et la règle de méthode vaut pour toute proposition

Status: done

*Epic 85 « Les documents codés » (TVA-5). Story **née du découpage de 85-8a** (décision du coordinateur du
2026-12-16 : 85-8a → 85-8a1 + 85-8a2) ; elle reprend les **parties A et B** de 85-8a — le repli du rappel et
`offert_a_la_methode` pour tout genre de document —, **sans écran**. La partie C (avertissement d'un code d'achat sur
un compte de produit) et le correctif de l'avoir et du solde qui recopient un code d'achat sont dans **85-8a1**, qui
passe en priorité (défaut comptable) ; le solde proprement dit est **85-8b**. Ordre : 85-8a1, puis 85-8a2, puis
85-8b. La dérogation à la règle de splitting de 85-8a disparaît : la story touche **trois modules** de production
(`kesh-qrbill`, `kesh-core`, et les tests de `kesh-api`), plus deux commentaires du `frontend` (T4).*

## Story

En tant que **comptable qui tient les livres d'une société assujettie (toutes méthodes) et envoie des rappels**,
je veux **que le rappel d'une facture validée se rende toujours, et que Kesh ne propose jamais le code « sans impôt
préalable » là où il ne distingue rien (dette fiscale nette, taux forfaitaire)**,
afin que **ni un rappel ni une proposition ne me mettent devant un refus ou un code inutile, et que la proposition ne
dépende pas du chemin de saisie**.

## Contexte

Deux correctifs, dans l'ordre de la décision du coordinateur (`REPRISE.md`, § « Découpage de 85-8 » et lignes « Pour
85-8 » ; `issues-a-ouvrir.md`, l. 85-89) :

1. **Le rappel n'est jamais refusé au rendu** (C-6-22 appliqué au bloc du rappel ; au sens de la garde de géométrie `TooManyLines` : le pré-filtre à neuf lignes de `render_document`, qui refuse la pièce avant toute géométrie, ne change pas, AC-1 et AC-10). La 85-6 a posé C-6-22 : *un rendu
   ne refuse jamais une pièce déjà validée* ; elle l'a appliqué aux conditions de paiement (réduites à une ligne
   « … »), et a renvoyé le rappel ici (Change Log de 85-6, revue de code P3, commit `c108eeee5` :
   « réduction des conditions déjà appliquée au rappel, même fonction ; ne suffit pas : il faut une règle de repli
   propre au bloc du rappel, au-delà de quelques lignes. Limite R059 du manuel inchangée. »). Le bloc du rappel ajoute
   **jusqu'à quatre lignes** de 4,5 mm sous le total (déjà réglé, reste à payer, frais de rappel, note des frais —
   `reminder_lines`, `crates/kesh-qrbill/src/pdf.rs:2593-2634`) ; la validation d'une facture **ne réserve pas** ce
   bloc (`controler_les_lignes`, `pdf.rs:1232`, doc l. 1218-1221 : « sans bloc de rappel : un rappel d'une facture
   qui remplit juste sa page peut être refusé au rendu ») ; la réduction des conditions ne libère au mieux que les
   lignes de conditions au-delà de la première. Le test `reminder_block_is_reserved_in_the_capacity_guard`
   (`pdf.rs:3753`) **exige aujourd'hui** qu'un rappel soit refusé là où sa facture tient. Le manuel le dit comme une
   limite (`facturation.tex:332`, marque `% R059`).
2. **`offert_a_la_methode` sur les chemins sans genre de document.** La règle de méthode du code d'achat « sans impôt
   préalable » (`offert_a_la_methode`, `crates/kesh-core/src/accounting/vat_lines_documents.rs:76-78` ; prédicat
   `est_sans_impot_prealable`, l. 315-320, lu par ses attributs : genre `purchase`, ni catégorie ni chiffre, suisse)
   n'est appliquée par la proposition **que pour le genre `Achat`** (`GenreDeDocument::admet_a_la_methode`,
   l. 59-65, appelée par `proposer_code`, `crates/kesh-core/src/accounting/vat_lines.rs:320-327`). Les chemins qui
   proposent **sans genre** (`genre_de_document: None`) proposent donc ce code à une date en TDFN ou au forfait, où
   aucun impôt préalable ne se déduit et où il ne distingue rien. Relevés : intégration de 85-7b, L1 (« proposition
   sans genre du code « sans impôt préalable » en TDFN, affichée comme valeur gardée » par le sélecteur, qui ne l'offre pas,
   `vat-code-select.ts:221-228`) ; 85-7b P4 LOW-2 ; décision du coordinateur : un test par chemin, **seule exception**
   le fournisseur de paiement d'une société **non inscrite**, qui garde ce code (85-7a, C-0-17 : il n'exige pas
   l'assujettissement).

**Ce que la story ne fait pas** : aucune migration ; aucun changement de règle du sélecteur (il filtre déjà le code
sans impôt préalable, `codeOffertALaMethode`) ; aucune clé i18n neuve (C-8a2-4) ; aucun écran ; aucun changement du
contrat de l'API au sens d'un champ (la proposition rend `null` là où elle rendait le code : changement de
comportement documenté, AC-10) ; rien de ce que portent **85-8a1** (code d'achat sur un compte de produit, avoir et
solde, M-2) et **85-8b** (« type » → « rôle », guillemets du manuel, manuel d'administration, notes assemblées).

## Critères d'acceptation

### Partie A — le rappel ne se refuse jamais (kesh-qrbill)

1. **AC-1 — Invariant.** Pour toute pièce dont le rendu de la **facture** réussit (`generate_qr_bill_pdf*` sans
   `reminder`), le rendu du **rappel** de la même pièce (mêmes lignes, même pied, mêmes mentions, mêmes notes, mêmes
   conditions, `reminder` quelconque) réussit aussi : **jamais** `QrBillError::TooManyLines` pour un rappel dont la
   facture se rend. La garde `ty < plancher` reste en place comme défense et oracle (elle ne doit plus jamais
   déclencher pour un rappel).
2. **AC-2 — Règle de repli du rappel, ordonnée et cumulative** (C-8a2-1). Le rendu d'un rappel cherche la **première**
   disposition qui loge les lignes de la pièce, dans cet ordre ; chaque étape garde les précédentes :
   - **Étape 0** — rien ne change : le bloc complet sous le total, comme aujourd'hui (l'empreinte `S5-rappel` de
     `tests/fixtures/apres-85-6/` ne bouge pas).
   - **Étape 1** — *« déjà réglé » à gauche* (seulement s'il y a eu un règlement) : le libellé et le montant de
     « déjà réglé » passent **sur la ligne « reste à payer »**, à gauche, partant de `col_desc`, au corps
     `CONDITIONS_TAILLE` (9 pt), en une ligne qui finit avant `col_unit − CONDITIONS_ECART` ; le bloc perd une
     ligne ; aucune information perdue.
   - **Étape 2** — *la note des frais à gauche* (seulement s'il y a des frais) : la note
     (`invoice-pdf-reminder-fees-note`) passe **sur la ligne « frais de rappel »**, à gauche, partant de `col_desc`,
     en une ligne réduite par `raccourcir_a(…, POINTS_DE_SUSPENSION_DU_CORPS)` à la largeur libre (de `col_desc` à
     `col_unit − CONDITIONS_ECART`), au corps des mentions (`MENTION_TAILLE`) ; le bloc perd une ligne.
   - **Étape 3** — *les conditions de paiement à une ligne « … »* : la réduction existante de C-6-22 (`pdf.rs:845-877`),
     désormais une étape de la même fonction (DRY, AC-4) ; sans effet (étape sautée) quand les conditions tiennent déjà
     sur une ligne ou manquent.
   - **Étape 4** — *le bloc condensé à gauche du total* (C-8a2-7), atteinte seulement si le bloc a au moins une ligne
     (un rappel sans règlement ni frais n'ajoute rien à sa facture : étape 0) : plus aucune ligne sous le total pour le rappel ;
     **à la place des conditions de paiement** (qui ne s'impriment pas sur ce rappel), des segments séparés par « · »,
     dans cet ordre : « ‹reste à payer› ‹montant› » (toujours ; le total dû si aucun règlement, soit `amount_due`),
     « ‹frais de rappel› ‹montant› » (si frais), « ‹déjà réglé› ‹montant› » (si règlement). Les deux premiers sont
     **obligatoires** (AC-9) : jamais omis, jamais coupés ; « déjà réglé » est **facultatif**, ajouté entier ou omis
     (jamais coupé au milieu d'un montant). Placement, au corps `CONDITIONS_TAILLE`, dans la zone libre de `col_desc`
     à `col_desc + largeur_des_conditions(x_du_pied)` : (i) sur la ligne du total ; (ii) si le segment des frais n'y
     tient pas après le premier, il passe dans la même zone **à gauche de la dernière ligne du pied** (libre : le
     pied s'imprime à `x_du_pied`, `pdf.rs:967-971`), quand le pied a au moins une ligne imprimée ; (iii) sans ligne de
     pied, la ligne du total passe au corps `MENTION_TAILLE`. « Déjà réglé » se place, entier, sur la première de ces
     lignes (la ligne du total, puis la dernière ligne du pied, même si les frais sont déjà sur la première) où il
     tient — la largeur des segments déjà posés sur cette ligne et le « · » compris doit rester dans la zone libre —, sinon il est omis. La note des frais n'est pas imprimée à cette étape (le montant de la QR
     comprend les frais). *Mesure à la rédaction (Helvetica, largeurs AFM)* : en italien, pied complet
     (`largeur_des_conditions(110.0)` = 87 mm), « Rimanenza da pagare CHF 286.20 · Spese di sollecito CHF 20.00 »
     mesure ≈ 93 mm : une seule ligne à 9 pt ne suffit pas même pour des montants ordinaires ; au pire
     (`99'999'999.99`, frais `99'999.99`) ≈ 61 mm + 47 mm sur deux lignes avec pied, ≈ 92 mm à 7,5 pt sur 107 mm
     sans pied.
   L'étape 4 ne consomme **aucune** hauteur au-delà de celle de la facture (conditions comprises à une ligne) : elle
   tient toujours dès que la facture tient — c'est ce qui rend l'AC-1 vraie **par construction**.
3. **AC-3 — Lisibilité garantie de l'étape 4.** Les deux segments obligatoires (« reste à payer » et « frais de
   rappel », chacun avec son montant) s'impriment **toujours entiers**, dans les quatre langues (`fr`, `de`, `it`,
   `en` : libellés de `crates/kesh-i18n/locales/*/messages.ftl`, fr l. 902-905, de/it/en l. 845-848), pour un reste
   de `99'999'999.99` et des frais de `99'999.99`, dans les trois configurations du pied (complet imprimé :
   `x_du_pied` = 110 ; compact ; sans pied : 130) : test sur les quatre locales × trois configurations. Aucun segment
   ne chevauche le libellé du pied ni du total : chacun finit avant `x_du_pied − CONDITIONS_ECART` (fin de la zone
   libre).
4. **AC-4 — Une seule fonction de repli** (DRY). La réduction des conditions de C-6-22 (aujourd'hui en ligne dans
   `draw_invoice_section`, `pdf.rs:845-877`) et la règle du rappel ne font **qu'une** fonction pure, appelée par le
   dessin, qui rend la disposition retenue (étape, lignes du bloc sous le total, textes à gauche, conditions) ; la
   facture sans rappel n'a que l'étape 3. `Reserve.rappel` compte des **lignes** (le bloc retenu), non plus un
   `Option<&ReminderPdf>` ; `reminder_block_height` (l. 2637) suit ou disparaît. `controler_les_lignes` reste sans
   rappel (la validation ne réserve pas le bloc : inutile désormais) ; sa doc (l. 1218-1221) est réécrite (le rappel
   ne peut plus être refusé).
5. **AC-5 — Manuel R059.** `docs/manual/fr/chapitres/utilisateur/facturation.tex:332` : la limite disparaît ; la règle
   dit ce qui se réduit et dans quel ordre (une phrase par étape au plus, marque `% R059` gardée), et que le rappel
   d'une facture validée se rend toujours dès que la facture elle-même se rend (AC-1 ; une pièce validée avant la v0.20.0 qui ne tient plus reste refusée, facture comme rappel). La marque `% R059` n'est gardée que sur cet item (elle figure aussi dans d'autres chapitres, qu'on ne touche pas). Elle dit aussi (AC-9) que le montant dû, l'échéance, les frais et la section de paiement ne disparaissent jamais, et que les conditions de paiement de la facture d'origine peuvent manquer à la dernière étape. La phrase « un rappel peut alors être refusé (voir plus haut) » de `facturation.tex:528` (en-tête : un numéro ajouté) est relue au code : elle **tient** (`INVOICE_PDF_HEADER_OVERFLOW` vaut pour le rappel, `errors.rs:4210`, `pdf.rs:772`) et son renvoi « voir plus haut » vise l'item de `facturation.tex:472` (R099), non la limite R059 retirée ; elle ne change pas. Pas de PDF commité.

### Partie B — `offert_a_la_methode` sur les chemins sans genre (kesh-core, kesh-api)

6. **AC-6 — La règle de méthode vaut pour toute proposition à une date assujettie** (C-8a2-2). Dans
   `core_vat_lines::proposer_code`, branche `StatutTva::Assujetti`, le prédicat des rangs « compte » et « équivalence »
   applique `offert_a_la_methode(c, methode)` **quel que soit** `genre_de_document` (`None`, `Vente`, `Achat`). La
   branche `NonAssujetti` ne change pas : hors assujettissement, le code reste proposé (exception du fournisseur de
   paiement d'une société non inscrite, 85-7a, C-0-17) — et cela vaut pour tout chemin, ce que la fiche assume
   (C-8a2-3). `GenreDeDocument::admet_a_la_methode` devient sans objet : retirée (ses quatre assertions de
   `vat_lines_documents_tests.rs:843-846` passent sur `offert_a_la_methode` ou sur `proposer_code`), ou gardée comme
   simple `admet` si un appelant subsiste au grep. Le code **saisi** et le rang **article** restent tels quels (le
   saisi n'est jamais filtré ; l'article est un rang de vente, où ce code n'est jamais admis).
7. **AC-7 — Un test par chemin**, chacun **rouge sans le correctif** (société en TDFN — et au forfait pour au moins le
   premier —, compte de charge dont le défaut est le code sans impôt préalable, retrouvé **par ses attributs**, jamais
   par son nom) :
   - (a) **route** `GET /api/v1/vat-codes/proposal?accountId=…&date=…` **sans contexte** : `vatCodeId: null`
     (dans `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, près de `la_proposition_d_un_code`, l. 1194) ;
   - (b) **écriture manuelle** : le même appel est celui de la saisie (`proposeVatCode(accountId, date)`,
     `frontend/src/lib/features/vat-codes/vat-codes.api.ts:46-64`, appelé par `JournalEntryForm.svelte:630-642`) ; le
     test (a) le couvre côté serveur ; côté écran, aucune règle locale (aucun code proposé hors serveur : relevé
     `grep defaultVatCodeId frontend/src/lib/features`) — **pas de test d'écran**, écrit au Change Log ;
   - (c) **assistant TVA de l'écriture** (Epic 82, `POST /api/v1/journal-entries/vat-assistant`,
     `routes/journal_entries.rs:1545-1560`, qui appelle `vat_lines::proposer_code`) : sans `vatCodeId`, la réponse ne
     porte pas le code (source et code nuls) — `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs` ;
   - (d) **fournisseur de paiement / rapprochement** (`contrepartie_tva::resoudre_codage_in_tx`,
     `routes/contrepartie_tva.rs:281`, appelé par `provider_accept.rs:1522` et `reconciliation.rs:4964`) : la ligne de
     contrepartie n'est pas codée de ce code en TDFN — `crates/kesh-api/tests/contrepartie_tva_e2e.rs`, à côté de
     `banque_tdfn_base_seule` (l. 594) et des frais PayPal (`paypal_frais_chf_et_frais_en_devise`, l. 1253) : un test
     banque **et** un test frais de prestataire ;
   - (d′) **aperçu de la revue** (avant toute acceptation : `MemoRevue::codage`, `routes/contrepartie_tva.rs:764`, qui
     appelle `resoudre_codage_in_tx` ; lu par les propositions de rapprochement, `reconciliation.rs:1813`, et par les
     revues des prestataires, `remplir_vat_revue` : `provider_accept.rs:558`, `stripe.rs:139`, `wise.rs:506`) : la
     revue n'affiche plus ce code en TDFN (`vat` de la ligne sans code proposé) — **un test par HTTP sur
     `GET /api/v1/paypal/review`** et **un sur `GET /api/v1/reconciliation/proposals`**, tous deux dans
     `crates/kesh-api/tests/contrepartie_tva_e2e.rs` (le spec Playwright `provider-vat-review.spec.ts` montre la revue
     par une réponse simulée, `page.route` : il ne peut pas rougir sur ce changement et n'est pas le test) ; Stripe et
     Wise passent par la même `remplir_vat_revue`, couverte par le test PayPal (écrit au Change Log) ;
   - (e) **exception** : même montage, société **non inscrite** à la date (à côté de `banque_non_assujettie`,
     l. 635) : le code **reste** proposé et la ligne s'écrit comme avant le correctif (le test relit le comportement
     actuel à l'étape 0 et le fige) ;
   - (f) **recodage** (Epic 82, `crates/kesh-db/src/repositories/vat_recoding.rs:773`, `entree_du_compte`
     l. 885-908 : `genre_de_document: None`) : une ligne de charge d'une année en TDFN dont le compte a ce défaut
     n'est plus proposée à ce code ; raison `DefaultNotValid` (`classer_candidate`,
     `kesh-core/src/accounting/vat_recoding.rs:207-221`) — test dans `crates/kesh-api/tests/vat_recoding_e2e.rs` ;
   - (f′) **appariement** (Epic 82, `vat_recoding.rs:1026`, même `entree_du_compte`) : chemin distinct, test distinct
     dans `crates/kesh-api/tests/vat_pairing_e2e.rs` — la ligne de charge d'une écriture en TDFN ne porte plus ce code
     comme proposition (`LigneEcriture` de l'appariement, `vat_recoding.rs:1023-1028`) ; l'effet observable (raison
     ou ligne « à rattacher ») est relu à l'étape 0 et figé par le test ;
   - (g) **cœur** : tests purs dans `crates/kesh-core/src/accounting/vat_lines_tests.rs` (ou
     `vat_lines_documents_tests.rs`, près de `l_achat_sans_impot_prealable`, l. 821) : `proposer_code` avec
     `genre_de_document: None` en `Effective` (proposé), `NetTaxRate` et `FlatRate` (non proposé, et l'équivalent pour
     la méthode est proposé s'il existe), `NonAssujetti` (proposé) ; même table pour `Some(Achat)` (inchangé) et
     `Some(Vente)` (jamais proposé).
8. **AC-8 — Inventaire des sites non résolus** (classe fermée « une proposition qui pose ce code hors méthode
   effective »). Au développement, `grep -rn "proposer_code(\|proposer_code_du_defaut(" crates --include=*.rs` (hors
   tests) est **recompté** et chaque appelant est écrit au Change Log avec son genre et le test qui le couvre. Relevé
   à la rédaction (`epic/tva-5-documents`, tête `669a40528`) :

   | Appelant | Genre | Couvert par |
   |---|---|---|
   | `kesh-db/src/repositories/vat_lines.rs:231` (`proposer_code`, route sans contexte, assistant) | `None` | AC-7 (a), (c) |
   | `kesh-api/src/routes/vat_codes.rs:716` (route, sans contexte) | `None` | AC-7 (a) |
   | `kesh-api/src/routes/journal_entries.rs:1546` (assistant TVA) | `None` | AC-7 (c) |
   | `kesh-api/src/routes/contrepartie_tva.rs:281` (`resoudre_codage_in_tx`) ← acceptation : `provider_accept.rs:1522`, `reconciliation.rs:4964` | `None` | AC-7 (d), (e) |
   | même fonction ← aperçu de la revue : `contrepartie_tva.rs:764` (`MemoRevue::codage`) ← `reconciliation.rs:1813`, `remplir_vat_revue` | `None` | AC-7 (d′) |
   | `kesh-db/src/repositories/vat_recoding.rs:773` (recodage) | `None` | AC-7 (f) |
   | `kesh-db/src/repositories/vat_recoding.rs:1026` (appariement) | `None` | AC-7 (f′) |
   | `kesh-db/src/repositories/sale_documents_vat.rs:82` | `Some(Vente)` | AC-7 (g) (jamais admis) |
   | `kesh-db/src/repositories/supplier_documents_vat.rs:60` | `Some(Achat)` | inchangé (85-7b) |

   Le correctif étant dans `proposer_code` (cœur), **aucun appelant ne le contourne** ; un appelant neuf qui écrirait
   sa propre proposition hors de `proposer_code` serait le seul site non résolu — aucun au relevé. Côté écran, le
   miroir `codeOffertALaMethode` (`vat-code-select.ts:140`) reste la règle du sélecteur, inchangée.
   *(Annoté le 2026-12-17, revue de code P1, LOW-2 : la ligne « appariement → AC-7 (f′) » ne désigne pas une
   couverture du correctif. En TDFN et au forfait, ce chemin n'a **aucun effet observable** de la proposition :
   `raison_d_ecriture` rend `NET_RATE_VAT_LINE` avant toute proposition (`kesh-core/src/accounting/vat_recoding.rs:186-189`),
   et une écriture sans ligne de TVA n'est pas listée. Le test (f′), renommé
   `l_appariement_ecarte_toute_ecriture_tdfn_avant_la_proposition` (`vat_pairing_e2e.rs`), est une **garde de
   l'ordre** de ce retour anticipé ; il ne rougit pas sans le correctif. Le site reste résolu par `proposer_code`.)*


### Partie A (suite) — ce qui ne disparaît jamais d'un rappel

9. **AC-9 — Q-8a2-1 : les conditions de paiement de la facture d'origine peuvent disparaître d'un rappel, rien
   d'autre** (décision du coordinateur du 2026-12-16, Q-8a-1). En dernier recours (étape 4), et **seulement** là, les
   conditions de paiement de la facture d'origine ne s'impriment pas sur le rappel. **Ne disparaissent jamais, à aucune
   étape** : (a) le **montant dû** (« reste à payer », ou le total dû si aucun règlement) ; (b) le **délai** —
   l'échéance imprimée à l'en-tête de la pièce (`invoice-pdf-due-date`, `pdf.rs:516-523`, hors du bloc sous le total,
   que le repli ne touche pas) : **relevé à la validation P1, un rappel n'a pas de délai propre** — le PDF d'un rappel
   imprime l'échéance de la facture (`due_date: invoice.due_date`, `routes/invoice_pdf_service.rs:679`), `ReminderPdf`
   ne porte aucune date (`kesh-qrbill/src/types.rs:193-202`), la table `invoice_reminders` n'a pas de colonne de délai
   (`20260715000001_invoice_reminders.sql`), et `delay_days` d'un niveau est le délai **avant** l'envoi
   (`routes/dunning_levels.rs:29`), non un délai imprimé (Q-8a2-2) ; (c) les **frais de rappel** et leur montant (la
   note des frais peut se réduire, jamais le montant ; segment obligatoire de l'étape 4, AC-2, AC-3) ; (d) la
   **section de paiement** (QR-facture et récépissé). **Un test le prouve** (`un_rappel_garde_ce_qui_ne_disparait_jamais`) :
   pour chacune des étapes 0 à 4 (pièces construites comme celles du test du repli, **avec** une échéance), dans les
   **quatre** langues (l'italien est la plus longue à l'étape 4) et avec le pied complet, le texte extrait du PDF
   contient le montant dû, l'échéance, le montant des frais (quand il y en a), et la section de paiement est présente
   (page de QR, montant de la QR celui passé par l'appelant) ; à l'étape 4 seulement, les conditions sont absentes.
   La somme « montant de la QR = reste dû + frais » est posée par `kesh-api` (`invoice_pdf_service.rs:638-647`) : un
   test de `kesh-api` qui l'affirme déjà est cité au Change Log à l'étape 0, sinon il est écrit. Le manuel le dit
   (AC-5).
9-bis. **AC-9-bis — Aucune pièce dont le rappel se rendait avant l'epic n'est refusée après** (ajout du coordinateur
   du 2026-12-16 : des livres réels sont en production). La version de référence est la **dernière publiée avant
   l'epic** (tag relu à l'étape 0, `git tag --sort=-v:refname | head`). Étape 0, écrite au Change Log : pour chaque
   cause de refus d'un rappel qui reste après cette story (pré-filtre à neuf lignes, lignes qui ne tiennent plus,
   `INVOICE_PDF_HEADER_OVERFLOW`), établir au code du tag de référence (`git show <tag>:<fichier>`) si la **même
   pièce** était déjà refusée : (i) **oui** → antérieur à l'epic : une issue au registre `issues-a-ouvrir.md`, avec le
   motif, suffit (sauf limite déjà tracée : le pré-filtre à neuf lignes l'est par #1374, renvoi écrit au Change Log) ; (ii) **non**, une pièce qui passait au tag est refusée après l'epic (pied plus haut, mentions,
   conditions, format codé) → **régression de l'epic, corrigée dans cette story**.
   **Relevé de la validation P7 (tag `v0.26.1`, le dernier publié ; `pdf.rs` et `invoice_pdf_service.rs` identiques à
   `v0.26.0` hors `Cargo.toml`) — le cas (ii) existe à la tête de l'epic, avant cette story** : au tag, le rappel
   réservait l'ancien récapitulatif plus le bloc (`v0.26.1:crates/kesh-qrbill/src/pdf.rs:913-924`,
   `plancher_des_lignes(content_floor, recap.len(), inv.reminder.as_ref())`, l. 752), les conditions n'étaient pas
   réservées (l. 864-872, ordonnée bornée) ; à la tête, une pièce **non codée** prend le pied **complet** dès qu'il loge
   la facture, décidé **sans** le bloc de rappel (`format_du_pied`, `pdf.rs:1311-1348`, C-6-14), et son rappel réserve
   ce pied complet — une ligne de plus que l'ancien récapitulatif (*Brut*, `lignes_du_pied`, l. 1421-1426). Exemple
   compté : un taux positif, sans arrondi, bloc complet (réglé et frais, quatre lignes) — au tag, place du rappel
   **3** lignes (plancher 148 mm), de la facture 6 ; à la tête, facture au format complet (place 5), rappel **2**
   (plancher 152,5 mm) : une pièce de 3 lignes dont le rappel se rendait au tag est refusée (`TooManyLines`). Les
   deux autres causes ne régressent pas : le pré-filtre est le même (9, `v0.26.1:…/invoice_pdf_service.rs:80`) ; la
   colonne gauche de l'en-tête garde son nombre de lignes (le N° TVA prend la place de l'IDE, sinon va à droite,
   `pdf.rs:645-654`) ; une pièce d'avant l'epic n'a ni code (aucune mention), ni case d'autoliquidation (`NULL` :
   décochée), ni note. **Le correctif est l'AC-1/AC-2 lui-même**, non un format propre au rappel : le pied complet
   coûte une ligne de 4,5 mm de plus que l'ancien, et tout bloc non vide a une étape qui en libère exactement une
   (étape 1 s'il y a un règlement, étape 2 s'il y a des frais ; un bloc vide ne coûte rien). **Énumération des
   configurations (P8)** : avec `k` taux positifs, `z` taux à 0 % et `r` = 1 si l'arrondi est non nul, l'ancien
   récapitulatif compte `1 + k + z + r` lignes (vide si la pièce n'a ni taux ni arrondi, `recap_lines`,
   `v0.26.1:…/pdf.rs:2152-2190`), le pied complet `2 + k + r` (vide sans taux positif ni arrondi,
   `lignes_du_pied`, `pdf.rs:1371-1425`) : écart `1 − z` ligne. `z ≥ 1` ou pied vide : le pied complet ne coûte pas plus
   qu'au tag ; `z = 0` avec `k ≥ 1` ou `r = 1` (un taux, deux taux, un arrondi seul) : une ligne de plus, libérée par
   l'étape 1 ou 2 si le bloc est non vide (`REMINDER_LINE_STEP` = `PIED_PAS` = 4,5, `pdf.rs:2551`, `1067` : égalité
   exacte en `f32`, tous les pas sont des multiples de 0,5), sans effet si le bloc est vide (le rappel n'ajoute rien à sa
   facture, qui se rend). Les conditions ne coûtent rien (réduites à une ligne par l'étape 3, comme le fait déjà le rendu
   de la facture, `pdf.rs:845-877`), ni les mentions ni les notes (pièce d'avant l'epic : aucune) ; une pièce que le
   format complet ne loge pas pour sa facture prend le compact (`1 + k + r` lignes, jamais plus que l'ancien) ; zéro, un
   ou deux taux, arrondi, quatre langues (le nombre de lignes ne dépend pas de la langue) : aucune configuration ne
   reste refusée. Le rappel garde le pied
   de sa facture (C-6-14 — rendre le rappel au format compact quand sa facture est au format complet le
   contredirait). **Un test le prouve** (`le_rappel_d_une_piece_d_avant_l_epic_se_rend`, `pdf.rs`, module `tests`) :
   pièces non codées (aucun `code_id` au pied), pour {aucun pied (ni taux ni arrondi) ; un taux positif ; deux taux ;
   un taux et un arrondi ; **un arrondi seul** (société non assujettie, total arrondi aux 5 centimes : le pied complet
   *Net*, *Brut*, *Arrondi* compte trois lignes contre deux, *Sous-total* et *Arrondi*, au tag) ; un taux positif et
   un taux à 0 % ; un taux à 0 % seul} × les trois blocs non vides {réglé et frais ; réglé seul ; frais seuls}, chacune pleine à la limite du
   tag — `n` = place du rappel au tag, calculée au test par la formule du tag écrite en clair (première ligne
   159 mm, pas 5 mm, plancher `SEP_Y + 15 + (4,5 × lignes de l'ancien récapitulatif + 1) + 4,5 × lignes du bloc`)
   et vérifiée sur l'exemple ci-dessus (3) —, conditions courtes et de 200 caractères, dans les quatre langues : le
   rappel se rend, et le pied imprimé est celui de la facture de la même pièce. Mutation **M-A6** (section
   *Mutations*).
   *(Annoté le 2026-12-17, revue de code P1, LOW-3 : la formule de l'ancien récapitulatif écrite ci-dessus,
   `1 + k + z + r`, est fausse ; l'ancien récapitulatif ne comptait jamais les taux nuls
   (`v0.26.1:crates/kesh-qrbill/src/vat.rs:132`, `if vat_rate <= Decimal::ZERO { continue; }`) et comptait donc
   **`1 + k + r`** lignes. L'écart au pied complet `2 + k + r` est d'une ligne pour toute pièce à pied non vide, quel
   que soit `z` ; la conclusion (l'étape 1 ou 2 libère cette ligne, aucune configuration ne reste refusée) est
   inchangée. Relevé à l'étape 0 du développement (Dev Agent Record), texte d'origine laissé tel quel.)*
   *(Annoté le 2026-12-18, reprise de `main` v0.27.0, décision du coordinateur : **AC-9-bis sans objet.** La
   pagination de `main` (fix-1374, #1374 ; 106-2, #1363) donne au PDF autant de pages qu'il en faut : un rappel ne se
   refuse plus faute de place, et le repli du bloc du rappel (C-6-22, AC-1 à AC-4 de cette fiche) a été retiré par la
   fusion `841825d89`. Le pied, les mentions et les conditions reviennent dans la pagination par la story 85-11
   (`85-11-pied-code-pagination.md`). Registre : `epic-85-choix-autonomes.md`, C-REPRISE-2. Texte ci-dessus laissé
   tel quel.)*

### Documentation, contrat

10. **AC-10 — `docs/api-external.md`** : le paragraphe « Achat sans impôt préalable » (l. 1024-1033) généralise la
   règle : à une date en TDFN ou au forfait, le code n'est **proposé par aucun chemin** — `GET /vat-codes/proposal`
   avec ou sans contexte (`vatCodeId: null`), `POST /journal-entries/vat-assistant`, l'acceptation d'un rapprochement
   et des frais de prestataire (PayPal, Wise, Stripe), le recodage ; hors assujettissement, il reste proposé. **Et** `docs/api-external.md:1119` : la phrase « Le **rappel** d'une facture qui remplit juste sa page peut, lui, être refusé faute de place (`400 INVOICE_TOO_MANY_LINES_FOR_PDF`) … » est remplacée : le rappel d'une facture dont le PDF se rend se rend aussi (⚠️ comportement : le refus faute de place disparaît pour le rappel d'une telle facture) ; seul reste refusé, sous ce code, le rappel d'une pièce dont la facture elle-même ne se rend plus — plus de 9 lignes (pré-filtre `depasse_le_prefiltre`, `invoice_pdf_service.rs:432-433`, appliqué par `render_document` à la facture comme au rappel), ou lignes qui ne tiennent plus sur la page pour une pièce validée avant la v0.20.0 ou modifiée entre le contrôle et la validation (AC-1 ne vaut que pour une pièce dont la facture se rend). **Et** `docs/api-external.md:3577` (ligne `INVOICE_TOO_MANY_LINES_FOR_PDF` de la table des erreurs) : seule la clause « pour un rappel (le contrôle de la validation ne réserve pas son bloc) » est retirée, et la phrase devient « ce refus ne se rencontre plus que pour une pièce — facture ou rappel — validée avant la v0.20.0 ou dont le brouillon a été modifié entre le contrôle et la validation » ; « Mêmes routes que `INVOICE_NOT_PDF_READY` », « toujours au-delà de 9 lignes pour une facture ou un rappel » et « Au lot de rappels : `INVOICE_NOT_PDF_READY`, la même phrase dans `details.message` » **restent** (le rappel peut encore rendre ce refus dans ces cas, par la route unitaire `POST /invoices/{id}/reminders/send` comme par le lot). La ligne 3576 (`INVOICE_NOT_PDF_READY`, « le lot rend aussi sous ce code […] les refus que la route unitaire nomme `INVOICE_TOO_MANY_LINES_FOR_PDF` et `INVOICE_PDF_HEADER_OVERFLOW` ») reste juste et **ne change pas** ; la ligne 3579 (`INVOICE_PDF_HEADER_OVERFLOW`, qui vaut encore pour le rappel : `errors.rs:4210`, `pdf.rs:772`) ne change pas. Relevé au code : `grep -nF 'INVOICE_TOO_MANY_LINES_FOR_PDF' docs/api-external.md` rend les lignes 1119, 3576 et 3577 ; aucune autre mention dans `docs/manual` ni dans les quatre catalogues `crates/kesh-i18n/locales`.
   Phrase « ⚠️ comportement » dans la section des changements de l'Epic 85, sans numéro de version (convention de l'epic :
   « depuis la release de l'Epic 85 », remplacée au tag par 85-8b / la liste de contrôle de la release).
11. **AC-11 — Manuel FR** : `rapports-comptables.tex:944-953` (« Posé comme code par défaut d'un compte de charge, il
   est proposé à la saisie comme tout autre code… Une facture fournisseur ne le propose pas dans une année au taux de
   la dette fiscale nette… ») → « Kesh ne le propose nulle part dans une année au taux de la dette fiscale nette ou au
   taux forfaitaire (saisie, assistant, rapprochement, frais de prestataire, recodage, facture fournisseur) ; hors
   inscription, il reste proposé. » ; `factures-fournisseurs-et-paiements.tex:198-199` relu (déjà juste pour la
   facture fournisseur) ; aucun autre site (grep `sans impôt préalable` sur `docs/manual/fr`, relevé à la validation
   P1 : six occurrences dans deux fichiers, `rapports-comptables.tex` et `factures-fournisseurs-et-paiements.tex` ;
   recompté au développement et écrit au Change Log). Pas de PDF.
12. **AC-12 — Ni audit, ni RBAC, ni multi-société neufs.** Aucune route ni action d'audit ajoutée ; les routes
   touchées par les tests (proposition, assistant, acceptations) gardent leur RBAC et leur filtre de société
   (aucune ligne de leur garde ne change). Les traces d'audit existantes de l'acceptation (`override_none`, la
   proposition écartée, `contrepartie_tva.rs:302-321`) suivent la proposition : en TDFN, plus de proposition
   écartée pour ce code — écrit au Change Log, testé par (d).

## Tâches

- [ ] **T0 — Étape 0** : relire au code chaque ligne citée (pdf.rs l. 845-877, 1094-1113, 1218-1221, 2593-2642,
  3753 ; vat_lines.rs l. 276-340 ; vat_lines_documents.rs l. 55-78 ; contrepartie_tva.rs l. 270-330) ; recompter
  l'AC-8 ; lire comment `sources.sha256` de `tests/fixtures/apres-85-6/` est contrôlé (`pdf_avant_apres_e2e.rs:421`,
  `rendu_avant_apres.rs`) et s'il faut le recapturer après le changement de `pdf.rs` (REPRISE : « à recapturer
  seulement si une story change le rendu des références » — l'étape 0 du rappel ne change pas `S5`) ; relever le
  comportement actuel de `banque_non_assujettie` (AC-7 (e)) ; relever d'où vient l'échéance du rappel (AC-9 (b)) ;
  relever si 85-8a1 est fusionnée (elle touche `vat_lines.rs` et `rapports-comptables.tex` : le second arrivé garde
  les deux intentions) ; relever le montage du test de la revue PayPal et des propositions de
  rapprochement (AC-7 (d′), `contrepartie_tva_e2e.rs`) et l'effet observable de l'appariement (AC-7 (f′)) ; citer le test de `kesh-api` qui
  affirme « QR = reste dû + frais » d'un rappel (AC-9) ; reprendre au tag publié le plus récent le relevé de l'AC-9-bis
  (si un tag plus récent que `v0.26.1` existe, refaire le décompte) et l'écrire au Change Log.
- [ ] **T1 — Tests d'abord, partie A** (AC-1 à AC-3, AC-9, AC-9-bis) : écrire les tests rouges (section *Tests prescrits*) ;
  inverser `reminder_block_is_reserved_in_the_capacity_guard`.
- [ ] **T2 — Repli du rappel** (AC-2, AC-4) : fonction pure de disposition, `Reserve.rappel` en lignes, dessin des
  textes à gauche (étapes 1, 2) et de la ligne condensée (étape 4), conditions de C-6-22 rebranchées ; doc de
  `controler_les_lignes` ; commentaire du pré-filtre de `kesh-api` (`invoice_pdf_service.rs:194`, « plus le bloc de rappel »).
- [ ] **T3 — Tests d'abord, partie B** (AC-7) : (a) à (g), rouges sur la tête.
- [ ] **T4 — Règle de méthode dans `proposer_code`** (AC-6) ; sort d'`admet_a_la_methode` ; docs des fonctions
  (`offert_a_la_methode` : « toute proposition à une date assujettie », plus « ligne de facture fournisseur »
  seulement ; `EntreeProposition::genre_de_document`) ; commentaires seuls du miroir écran, devenus faux
  (`frontend/src/lib/features/vat-codes/vat-code-select.ts:135-137` « placé par une proposition (facture
  fournisseur) », l. 221 « que la proposition de la facture fournisseur lit aussi ») : « toute proposition à une date
  assujettie » — aucune ligne de code de l'écran ne change.
- [ ] **T5 — Mutations** (section *Mutations*), journal sous `e858a2/`.
- [ ] **T6 — Documentation** : manuel (AC-5, AC-11), `docs/api-external.md` (AC-10) ; les sites du manuel et de
  `docs/api-external.md` touchés sont listés au Change Log, pour que 85-8b ne les réécrive pas (85-8b, D-2 (v)).
- [ ] **T7 — Captures** : PDF des étapes 0 à 4 d'un rappel (exemple `crates/kesh-qrbill/examples/capture_qr_facture.rs`,
  étendu de cinq cas de rappel), images sous `kesh-gate-logs/epic-tva/epic-85/e858a2/captures/`, jointes au Change Log
  et au prompt de revue.
- [ ] **T8 — Gates** (consignes communes) : `cargo fmt --check` ; clippy par `lourd.sh` ; nextest complète par
  `place.sh` + `nextest.sh 8a2 …` ; E2E partiel (`e2e.sh`, specs des rappels et du rapprochement : `reminders`,
  `dunning-roundtrip`, `reminder-fees`, `provider-vat-review`, `vat-assistant` — noms relevés à l'étape 0) au dernier
  commit de code.
- [ ] **T9 — Notes de version** (section ci-dessous) et Change Log.

## Tests prescrits (écrits avant le code ; chacun rouge sans lui)

**kesh-qrbill (`src/pdf.rs`, module `tests`)** — helpers existants : `invoice_fixture`, `piece`, `chiffrees`,
`controle_de`, `textes_du_pdf`, `reminder`, `facture_deux_taux`, `coder`, `largeur_mm`.

- `un_rappel_se_rend_des_que_sa_facture_se_rend` (AC-1) — remplace `reminder_block_is_reserved_in_the_capacity_guard`
  (qui affirme l'inverse) : pour `n` de 1 à 12, et pour chacune des configurations {sans pied ; pied codé à deux taux
  avec mention ; conditions courtes ; conditions de 200 caractères ; avec et sans notes}, et chacun des quatre blocs
  {réglé + frais ; réglé seul ; frais seuls ; rien}, `facture_ok ⇒ rappel_ok`, et il existe au moins un `n` où la
  facture est **pleine à la ligne près** (`controle_de` accepte `n`, refuse `n + 1`).
- `rappel_complet_sur_une_facture_pleine_a_la_ligne_pres` (AC-1, AC-2 étape 4) : facture codée (pied complet, une
  mention), lignes = place exacte du contrôle, conditions longues, bloc complet (réglé 1000.00, reste 286.20,
  frais 20.00) → rendu accepté ; aucun texte de rappel sous le total ; à gauche du total, une ligne qui commence par
  « Amount due CHF 286.20 » (fixture en anglais : libellés de `QrBillI18n::default()`), segments entiers, sans
  chevaucher « Total » ; aucune ligne de conditions.
- `le_repli_s_arrete_a_la_premiere_etape_qui_suffit` (AC-2) : quatre pièces construites pour que l'étape 1, 2, 3, puis
  4 soit la première qui loge (lignes = place à l'étape k, pas à k − 1) ; pour chacune, les textes attendus et
  seulement eux : étape 1 → « Already paid » et son montant sur l'ordonnée de « Amount due », à `col_desc`,
  finissant avant `col_unit − CONDITIONS_ECART` ; étape 2 → note réduite
  terminée par « … » (U+2026) sur l'ordonnée de « Reminder fees », largeur < `col_unit − col_desc` ; étape 3 →
  conditions à une ligne « … » et bloc à deux lignes ; étape 4 → ligne condensée. Et une pièce à l'étape 0 : rendu
  identique à aujourd'hui (l'empreinte `S5-rappel` de `tests/fixtures/apres-85-6/` passe, test existant).
- `la_ligne_condensee_garde_le_reste_a_payer_dans_les_quatre_langues` (AC-3) : `i18n_de(l)` pour `fr`, `de`, `it`,
  `en` × {pied complet imprimé ; pied compact ; sans pied}, reste `99'999'999.99`, frais `99'999.99`, règlement
  `99'999'999.99` : le reste à payer **et** les frais s'impriment entiers, chacun avec son montant ; « déjà réglé »,
  s'il ne tient pas, est omis, jamais coupé (aucun texte ne se termine par un chiffre suivi de « … ») ; aucun segment
  ne passe `x_du_pied − CONDITIONS_ECART` ; et, en italien au pied complet, avec des montants ordinaires (reste
  286.20, frais 20.00), les frais sont sur la dernière ligne du pied (cas mesuré à l'AC-2).
- `une_facture_sans_rappel_ne_change_pas` : le test existant `un_rendu_ne_refuse_jamais_une_piece_validee_pour_ses_conditions`
  (l. 7577) et `la_reduction_des_conditions_part_du_texte_source` (l. 7630) restent verts sans modification (DRY de
  l'AC-4).
- `un_rappel_garde_ce_qui_ne_disparait_jamais` (AC-9) : les cinq pièces du test du repli (étapes 0 à 4), en anglais
  et en français : montant dû, échéance de l'en-tête, montant des frais présents dans le texte extrait ; section de
  paiement présente, montant de la QR égal au dû augmenté des frais ; conditions de paiement absentes à l'étape 4
  seulement.
- `le_rappel_d_une_piece_d_avant_l_epic_se_rend` (AC-9-bis) : pièces non codées pleines à la limite du rappel au tag
  `v0.26.1` (formule du tag écrite au test, exemple 3 lignes vérifié), dont l'arrondi seul et les taux à 0 % ; le rappel
  se rend, avec le pied de sa facture.
  Rouge sur la tête de l'epic (cas (ii) relevé à la P7).

**kesh-core** : AC-7 (g) — table `proposer_code` × {genre `None`, `Vente`, `Achat`} × {`Effective`, `NetTaxRate`,
`FlatRate`, non assujetti} × {défaut = code sans impôt préalable, défaut = impôt préalable ordinaire} ; en TDFN avec
une équivalence active pour la méthode, l'équivalent est proposé (source `equivalence`). Fixtures fictives
(`CodeLu` construits par attributs), aucun nom du jeu suisse.

**kesh-api** : AC-7 (a), (c), (d), (d′), (e), (f), (f′), par HTTP, montage `common::tva_contrepartie` (codes retrouvés par genre,
catégorie et méthodes : `code_du_jeu`, ou un code propre `code_propre` aux attributs du code sans impôt préalable).

## Mutations (jouées au développement, rouges puis rétablies, journal `e858a2/mut-*.log`)

- **M-A1** : l'étape 4 retirée (le repli s'arrête à l'étape 3) → `rappel_complet_sur_une_facture_pleine…` et
  `un_rappel_se_rend_des_que_sa_facture_se_rend` rouges (`TooManyLines`).
- **M-A2** : étapes 1 et 3 échangées → `le_repli_s_arrete_a_la_premiere_etape_qui_suffit` rouge (conditions réduites
  alors que l'étape 1 suffisait).
- **M-A3** : segment coupé au lieu d'être omis (`raccourcir_a` sur la ligne condensée) →
  `la_ligne_condensee_garde_le_reste_a_payer…` rouge.
- **M-A5** : le segment des frais traité comme facultatif (omis s'il ne tient pas sur la ligne du total, sans passer
  à la ligne du pied) → `la_ligne_condensee_garde_le_reste_a_payer…` (italien, pied complet) et
  `un_rappel_garde_ce_qui_ne_disparait_jamais` (italien, étape 4) rouges.
- **M-B1** : `offert_a_la_methode` rendu à la seule branche `Achat` (état d'avant) → AC-7 (a), (c), (d), (d′), (f), (f′), (g) rouges.
- **M-B2** : `offert_a_la_methode` appliqué aussi hors assujettissement → AC-7 (e) et la ligne « non assujetti » de (g)
  rouges.
- **M-A4** : l'étape 4 qui omet le segment du reste à payer → `un_rappel_garde_ce_qui_ne_disparait_jamais` rouge ;
  et, séparément, l'échéance de l'en-tête retirée quand la pièce porte un rappel (`pdf.rs:516-523`) → le même test
  rouge (l'en-tête n'est pas dessiné par l'étape 4 : la mutation se joue à l'en-tête).
- **M-A6** (AC-9-bis) : le repli réduit à l'étape 0 pour une pièce non codée (état de la tête de l'epic) →
  `le_rappel_d_une_piece_d_avant_l_epic_se_rend` rouge (`TooManyLines`) ; et, séparément, le format du pied du rappel
  forcé au compact quand la facture est au format complet → le même test rouge (pied différent de celui de la
  facture, C-6-14).


## Dev Notes

### Partie A — où et comment

- **Géométrie** (`pdf.rs`) : `col_desc = left`, `col_qty = left + 90`, `col_unit = left + 110`, `col_tot = left + 160`
  (l. 774-778) ; pas du rappel `REMINDER_LINE_STEP = 4.5` (l. 2551) ; `LIGNE_PAS = 5.0` ; `plancher_des_lignes`
  (l. 1100-1113) ajoute `reminder_block_height` (l. 2637-2642, nombre de lignes × 4,5 mm). Les libellés du bloc sont
  à `col_unit` (étiquettes courtes, `REMINDER_LABEL_MAX_CHARS = 23`), la note à `col_desc` en pleine largeur
  (`REMINDER_NOTE_MAX_CHARS = 78`) — dessin l. 1013-1030. L'espace **à gauche de `col_unit`** sur les lignes « reste à
  payer » et « frais » est libre : c'est là que vont « déjà réglé » (étape 1) et la note (étape 2).
- **Réduction existante** (C-6-22, l. 845-877) : `place(lignes_de_conditions)` calcule la place par
  `place_des_lignes(plancher_des_lignes(content_floor, &Reserve{…, rappel}))`. Elle devient l'étape 3 de la fonction
  pure unique (AC-4) — nom au choix du développement, par exemple `disposition_sous_le_total(besoin, &base, rappel,
  conditions, i18n, largeurs) -> Disposition` ; elle essaie les étapes dans l'ordre et rend la première qui loge,
  ou l'étape 4 (qui loge toujours si la facture loge). Le dessin lit la disposition ; il ne recalcule rien.
- **Pourquoi la facture ne réserve toujours pas le bloc** : avec l'étape 4, réserver serait refuser à la validation
  une facture que son rappel saurait rendre ; la validation reste celle de 85-6 (C-6-11, C-6-14).
- **Étape 4 et conditions** : le rappel est dû maintenant ; les conditions de la facture d'origine (délai de paiement)
  y ont moins de sens que le reste à payer. Elles ne sont omises qu'à l'étape 4, la dernière (C-8a2-1).
- **Libellés** : ceux du bloc (`invoice-pdf-settled`, `invoice-pdf-amount-due`, `invoice-pdf-reminder-fees`,
  `invoice-pdf-reminder-fees-note`, `types.rs:351-355`) ; séparateur « · » écrit dans le code (invariant de langue,
  déjà employé par les libellés des codes TVA de l'écran) ; aucune clé neuve (C-8a2-4). Montants par la même
  closure `money` que `reminder_lines` (l. 2594-2603) — à extraire en fonction si deux sites l'emploient (DRY).
- **WinAnsi** : « · » (U+00B7) et « … » (U+2026) sont dans WinAnsi (le second est déjà imprimé par 85-6,
  `POINTS_DE_SUSPENSION_DU_CORPS`) ; vérifier au code la garde « sans hors-WinAnsi » de 85-6 (AC-13 de 85-6) et
  l'y faire passer.
- **Ce qui reste hors de la story** : la facture sur plusieurs pages (#1374, epic séparé) ; l'avoir sans contrôle de
  capacité à la création (registre, issue P3 au-delà du plafond de 85-8).

### Partie B — où et comment

- Correctif d'une ligne dans `proposer_code` (`vat_lines.rs:320-326`) : le prédicat `admis` de la branche
  `Assujetti` devient `genre.is_none_or(|g| g.admet(c)) && offert_a_la_methode(c, methode)`. Le prédicat de la
  branche `NonAssujetti` (l. 311-317) et le rang article (l. 285-305) ne bougent pas.
- **Équivalence** : `equivalent_pour_la_methode(entree.equivalences, methode, admis)` reçoit le même `admis` : un
  équivalent pour la méthode qui serait lui-même « sans impôt préalable » est sauté aussi (cohérent).
- **Effet aval** : `contrepartie_tva::resoudre_codage_in_tx` (l. 270-330) : `lue.code` devient `None` en TDFN pour ce
  défaut → `Codage::sans_lecture` (ligne non codée, comme pour un défaut absent) ; `ChoixTva::SansCode` ne crée plus
  d'ombre (`proposition_ecartee`) pour ce code. Le choix explicite (`ChoixTva::Code(id)`) n'est pas filtré (la règle
  porte sur la proposition, non sur le refus — C-8a2-2).
- **Assistant** : `vat_assistant` (`journal_entries.rs:1545-1560`) reçoit `proposition.code_id = None` → code `None`,
  source `None` ; l'écran masque déjà l'assistant d'un achat hors méthode effective (`vat-assistant.ts:237-252`).
- **Recodage** : `classer_candidate` rend `DefaultNotValid` (défaut présent, société assujettie, rien de proposé) —
  libellé existant de l'écran du recodage, aucune clé neuve.
- Jamais de nom de code en dur : tests et code passent par `est_sans_impot_prealable` (attributs).


### Fichiers touchés (prévision)

| Fichier | Partie | Nature |
|---|---|---|
| `crates/kesh-qrbill/src/pdf.rs` | A | code + tests |
| `crates/kesh-qrbill/examples/capture_qr_facture.rs` | A | captures |
| `crates/kesh-core/src/accounting/vat_lines.rs` (`proposer_code`), `vat_lines_documents.rs`, leurs tests | B | code + tests |
| `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `contrepartie_tva_e2e.rs`, `vat_pairing_e2e.rs` (ou test du recodage relevé à T0) | B | tests |
| `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `rapports-comptables.tex` | A, B | manuel |
| `docs/api-external.md` (l. 1024-1033, 1119 et 3577) | A, B | contrat |
| `crates/kesh-api/src/routes/invoice_pdf_service.rs` (doc du pré-filtre, l. 194 « plus le bloc de rappel » ; l. 238 relue) | A | commentaires seuls |
| `frontend/src/lib/features/vat-codes/vat-code-select.ts` | B | commentaires seuls (T4) |

**Modules** (règle des cinq au plus) : `kesh-qrbill`, `kesh-core` en production ; `kesh-api` en tests ; `frontend`
pour deux commentaires seuls (T4) — **quatre** (`kesh-api` compte aussi un commentaire de production, `invoice_pdf_service.rs`, AC-5).
Aucune dérogation à la règle de splitting (celle de 85-8a disparaît avec le découpage).

### Recoupements

- **85-8a1** (sœur, passe avant) touche `kesh-core/src/accounting/vat_lines.rs` (`CodeAvertissementTva`,
  `controler_lignes`), `docs/api-external.md` et `rapports-comptables.tex` ; 85-8a2 y touche `proposer_code`, le
  paragraphe « Achat sans impôt préalable » et les l. 944-953 : fonctions et passages distincts. Le second arrivé garde
  les deux intentions et rejoue ses tests.
- **85-8b** (écrite en parallèle) touche aussi `facturation.tex` (guillemets `«~…~»`) : le second arrivé garde les deux
  intentions ; 85-8a2 ne touche que la règle R059 (l. 332) et rien d'autre de ce fichier.
- **Epic 106 du mainteneur** (106-2 désignation sur plusieurs lignes, 106-8 métadonnées) passe par
  `kesh-qrbill/src/pdf.rs` avant l'Epic 85 (REPRISE, note du 2026-12-16) : si `lignes_imprimees` compte plusieurs
  lignes par désignation, la règle de repli n'en dépend pas (elle compare `besoin` à `place`) ; le second arrivé
  résout, tests de l'AC-1 rejoués.
- `sources.sha256` de `apres-85-6/` : voir T0.

### Références

- `REPRISE.md` (§ « Découpage de 85-8 », « Pour 85-8 (rappel, C-6-22…) », intégration 85-7b L1/L2) ;
  `issues-a-ouvrir.md` l. 85-89 ; fiche mère `85-8a-correctifs-code.md` (statut `split`).
- Fiche 85-6 : AC-4, AC-5, AC-6, C-6-14, C-6-22, Change Log revue P3 (`c108eeee5`).
- Fiche 85-7a : C-0-17 (registre), MEDIUM-1 de la revue P4 (`proposable_avec_la_tva`) ; fiche 85-7b : revue P3
  MEDIUM-1 (`admet_a_la_methode`, `codeOffertALaMethode`).
- Conception : § 1.3 (ordre de proposition), principe 8 de l'epic (signaler ce dont on est sûr).

## Dépendances (à recontrôler par la validation)

- **85-6** (fusionnée) : `controler_les_lignes` sans rappel, `format_du_pied` sans rappel (C-6-14 : le rappel prend le
  format de sa facture), réduction des conditions `pdf.rs:845-877`, `raccourcir_a` et `POINTS_DE_SUSPENSION_DU_CORPS`,
  `CONDITIONS_TAILLE`, `MENTION_TAILLE`, `largeur_des_conditions`, `x_du_pied`. La story les **réemploie** ; elle ne
  change ni la validation ni le format du pied.
- **85-6b1** (fusionnée) : la mention d'autoliquidation compte comme une mention ; aucune incidence sur le bloc du
  rappel.
- **85-7a / 85-7b** (fusionnées) : `est_sans_impot_prealable`, `offert_a_la_methode`, `forme_admise_achat`,
  `GenreDeDocument::Achat`, `proposable_avec_la_tva` ; le sélecteur `codeOffertALaMethode`. La story attend d'elles
  que le genre `Achat` filtre déjà la méthode (inchangé ici, la règle devient générale).
- **85-4a** (fusionnée) : `GenreDeDocument::Vente`, `code_de_vente_admis` (le code sans impôt préalable n'y passe
  jamais).
- **85-8a1** (sœur, passe avant) : aucune attente forte ; recoupements ci-dessus.
- **85-8b** (sœur) : elle porte les notes assemblées, le refus « type » → « rôle » et les guillemets ; elle
  **reprend les notes de version** de cette fiche. 85-8a2 n'écrit rien de ce qui est à elle.
- **85-1, 85-2, 85-3, 85-4b, 85-5** : aucune attente.

## i18n, audit, RBAC, multi-société, écran

- **i18n** : aucune clé neuve (C-8a2-4).
- **Audit** : aucune action neuve ; effet sur `override_none` écrit (AC-12).
- **RBAC, multi-société** : aucune route neuve ni modifiée ; les tests HTTP passent par les rôles existants et une
  seconde société n'est pas requise.
- **Écran** : aucun. Captures : PDF du rappel (T7).

## Notes de version (à assembler par 85-8b)

- **Rappels** : le rappel d'une facture validée se rend dès que la facture se rend, même quand elle remplit sa page (une pièce validée avant la v0.20.0 qui ne tient plus reste refusée, facture comme rappel). Faute de
  place, Kesh resserre le bloc du rappel dans cet ordre : « déjà réglé » sur la ligne du reste à payer, la note des
  frais sur la ligne des frais (réduite par « … »), les conditions de paiement à une ligne, puis, en dernier, le
  reste à payer, les frais et le déjà-réglé à gauche du total (et de la dernière ligne du pied s'il le faut), à la
  place des conditions ; le montant dû, l'échéance, les frais et la section de paiement restent toujours. La limite « le rappel
  d'une facture qui remplit sa page peut être refusé » disparaît.
- **TVA, code « sans impôt préalable »** : dans une année au taux de la dette fiscale nette ou au taux forfaitaire, il
  n'est plus proposé nulle part — saisie d'une écriture, assistant TVA, rapprochement bancaire, frais de prestataire
  de paiement, recodage (il ne l'était déjà plus pour la facture fournisseur). Hors inscription, il reste proposé.
  ⚠️ API : `GET /vat-codes/proposal` (sans contexte) et `POST /journal-entries/vat-assistant` rendent `null` au lieu
  de ce code à ces dates.

## Choix autonomes et questions produit

- **C-8a2-1** — *Ordre du repli du rappel.* Contexte : il faut libérer jusqu'à 18 mm sans refuser. Retenu : d'abord ce
  qui ne perd rien (déjà réglé à gauche), puis la note (réduite), puis les conditions (réduite, comme C-6-22), enfin
  le bloc condensé à gauche du total à la place des conditions (C-8a2-7) — seule étape qui garantit l'AC-1. Alternatives :
  conditions d'abord (ordre de 85-6 : perd du texte de la facture avant le texte du rappel) ; refuser au-delà
  (contraire à C-6-22) ; réserver le bloc à la validation (refuserait des factures que le rappel saurait rendre) ;
  plusieurs pages (#1374, hors epic). Réversible : fonction pure unique, ordre en un endroit. *Précision de la
  validation P1* : la limite levée ici était écrite comme une décision du mainteneur du 2026-11-20
  (`pdf.rs:1219-1220`, doc de `controler_les_lignes`) ; elle est remplacée par l'extension de C-6-22 au rappel,
  décidée par le coordinateur (REPRISE, « Pour 85-8 ») — la doc réécrite (AC-4) le dit.
- **C-8a2-2** — *La règle de méthode porte sur la proposition, pas sur le refus.* Un code choisi explicitement n'est
  pas refusé en TDFN (il est valable en toutes méthodes, C-0-17) ; seule la proposition change, partout. Alternative :
  refuser le code hors effective (ferait échouer des saisies existantes). Réversible.
- **C-8a2-3** — *Exception hors assujettissement, pour tout chemin.* La décision du coordinateur nomme le fournisseur
  de paiement d'une société non inscrite ; la règle étant celle de `offert_a_la_methode` (« hors assujettissement,
  la règle ne s'applique pas »), elle vaut pour tous les chemins à une date non assujettie. Testé sur le chemin
  nommé (AC-7 (e)) et en pur (AC-7 (g)).
- **C-8a2-4** — *Aucune clé i18n neuve pour le rappel condensé* : segments composés des libellés existants et du
  séparateur « · » invariant. Alternative : une clé gabarit par locale (quatre clés, garde i18n) — sans gain de sens.
- **C-8a2-5** — *Le recodage suit la règle* (non nommé par le coordinateur, même classe : proposition sans genre).
  Alternative : l'exempter (laisserait un chemin proposer ce que les autres ne proposent plus — incohérent).
- **C-8a2-6** — *Découpage de 85-8a* (décision du coordinateur, 2026-12-16). 85-8a est découpée : 85-8a1 (code
  d'achat sur un compte de produit, correctif de l'avoir et du solde qui recopient le code d'achat ; priorité, défaut comptable), 85-8a2
  (cette fiche : parties A et B, sans écran), puis 85-8b. La dérogation à la règle de splitting disparaît. Réversible :
  sans objet (fiches séparées).
- **Q-8a2-1** (ex-Q-8a-1) — *Les conditions de paiement peuvent-elles manquer sur un rappel (étape 4) ?* **Tranchée
  par le coordinateur (2026-12-16) : oui, en dernier recours, avec une garde** — le montant dû, le délai (Q-8a2-2) du
  rappel, les frais et la section de paiement ne disparaissent jamais ; un test le prouve (AC-9, M-A4, M-A5) ; le manuel le
  dit (AC-5).

- **C-8a2-7** — *Étape 4 : deux segments obligatoires, une ligne de plus prise à gauche du pied* (validation P1,
  HIGH-1). Contexte : la garde de Q-8a2-1 exige que les frais ne disparaissent jamais ; une seule ligne de 87 mm ne
  loge pas, en italien, « reste à payer » et « frais » même pour des montants ordinaires (mesure à l'AC-2). Retenu :
  reste et frais obligatoires ; les frais passent à gauche de la dernière ligne du pied (zone libre, aucune hauteur
  de plus) ; sans pied (107 mm), corps des mentions. Alternatives : omettre les frais (contraire à la garde) ;
  libellé « frais compris » dans le reste (perd le montant des frais) ; une ligne sous le total (consommerait de la
  hauteur et casserait l'AC-1). Réversible : dans la fonction pure unique.
- **Q-8a2-2** — *Quel est le « nouveau délai du rappel » que la garde protège ?* Relevé à la validation P1 : aucun ;
  un rappel imprime l'échéance de sa facture (AC-9 (b)). **Tranchée par le coordinateur (confirmée le 2026-12-16) :
  aucun délai propre au rappel n'entre dans cette story, pas d'issue ; le lieu naturel est la demande de changement
  sur les niveaux de rappel (CR #2097).** Raisonnement de départ, **comme la conception** (ne pas ajouter de
  fonctionnalité dans un correctif) : la garde porte sur l'échéance que le PDF imprime, à l'en-tête, hors du bloc
  que le repli réduit ; un délai propre au rappel serait une fonctionnalité, hors de la story. Confirmée.

*Questions restantes : aucune* (Q-8a2-2 tranchée et confirmée par le coordinateur). (Q-8a-2 et Q-8a-3 de 85-8a sont dans 85-8a1.)

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-85/e858a2/` : `rouge.log` (tests rouges), `vert1.log`,
`vert-api.log`, `qrbill.log`, `check.log`, `clippy.log`, `mut-*.log` (mutations), `final.log` (nextest
complète), `final/` (gate frontend), `e2e-final*` (E2E partiel), `capture.log`. Captures :
`kesh-gate-logs/epic-tva/epic-85/85-8a2/captures/` (hors dépôt).

### Étape 0 — recontrôles (lignes lues)

- **Clôture au plafond de huit passes — recontrôle de la P8** : `pdf.rs:1383` (tête `9fef3d5e2`) lu :
  `if pied.taux_positifs().next().is_none() && rounding.is_zero() {` (pied vide sans taux positif ni
  arrondi) ; `git show v0.26.1:crates/kesh-qrbill/src/pdf.rs` l. 2159 lu :
  `if inv.vat_lines.is_empty() && rounding.is_zero() {`. **Écart à la fiche relevé** : au tag, `vat_lines`
  ne contenait **jamais** de taux nul — `vat_lines_pdf` passait par `vat_breakdown_by_rate`, qui saute
  tout taux ≤ 0 (`v0.26.1:crates/kesh-core/src/accounting/vat.rs:132`, `if vat_rate <= Decimal::ZERO {
  continue; }`). L'ancien récapitulatif comptait donc `1 + k + r` lignes (0 sans taux positif ni
  arrondi), non `1 + k + z + r` ; l'écart du pied complet est d'**une** ligne dès que le pied s'imprime,
  `z` n'y change rien (la fiche disait « `z ≥ 1` : ne coûte pas plus »). La conclusion tient, plus
  nettement : l'étape 1 ou 2 libère cette ligne. La formule du tag écrite au test est la vraie (`1 + k +
  a`), avec ce renvoi en commentaire. **Second écart relevé par M-A6a** : au tag les conditions de paiement
  n'étaient pas réservées ; à la tête, leurs lignes au-delà de la première le sont — une pièce sans pied,
  bloc complet, conditions de 200 caractères, pleine à la place du tag (5 lignes), est refusée par l'état de
  la tête sans repli ; l'étape 3 la loge. Couvert par la matrice.
- **Matrice de l'AC-9-bis** (`le_rappel_d_une_piece_d_avant_l_epic_se_rend`) : {aucun pied ; un taux ; deux
  taux ; un taux et un arrondi ; un arrondi seul ; un taux et un taux à 0 % ; un taux à 0 % seul} × {réglé
  et frais ; réglé seul ; frais seuls} × {conditions courtes, 200 caractères} × {fr, de, it, en} : 168 cas,
  pièces non codées pleines à la place du tag (exemple de la fiche vérifié : 3) — **toutes se rendent**, avec
  le pied imprimé de leur facture. Rouge sur la tête (`rouge.log` : « [8.10] … 3 lignes : rappel
  TooManyLines(3) »).
- **Aucune régression restante** : aucune configuration ne reste refusée. Refus antérieurs à l'epic : le
  pré-filtre à neuf lignes (`v0.26.1:…/invoice_pdf_service.rs:80`, identique) → renvoi à **#1374**, pas
  d'issue neuve ; `INVOICE_PDF_HEADER_OVERFLOW` : relevé de la P7 relu (même nombre de lignes à gauche), non
  refait. Tag de référence : `git tag --sort=-v:refname | head -1` = `v0.26.1` (aucun plus récent).
- **85-8a1** : non fusionnée dans `epic/tva-5-documents` (son commit `f9a53f5e7` est sur sa seule branche) ;
  recoupements dans `vat_lines.rs` (fonctions distinctes) et `rapports-comptables.tex` (passages
  distincts) : au second arrivé.
- **`sources.sha256`** de `tests/fixtures/apres-85-6/` : écrit seulement à la capture
  (`KESH_REFERENCES=ecrire`, `rendu_avant_apres.rs:417-428`) ; la relecture compare les empreintes. L'étape
  0 ne change pas `S5-rappel` : `neuf_pieces_chiffrees_se_rendent_comme_a_la_85_6` et
  `aucun_montant_ne_change(_par_le_http)` verts → **pas de recapture**.
- **`banque_non_assujettie`** (comportement actuel) : un défaut ne demandant pas l'assujettissement est
  proposé et écrit en base seule ; figé pour le code sans impôt préalable par
  `banque_non_inscrite_sans_impot_prealable_propose`, vert sur la tête et après.
- **Échéance du rappel** (AC-9 (b)) : `build_meta_lines`, `pdf.rs:516-523`, `inv.due_date` (celle de la
  facture), hors du bloc que le repli touche.
- **« QR = reste dû + frais »** (AC-9) : test existant cité —
  `invoice_pdf_service.rs:2037`, `reminder_qr_carries_the_amount_due_and_keeps_the_reference` (201.00 =
  181.00 + 20.00) ; aucun test neuf.
- **Revue PayPal et propositions de rapprochement** (AC-7 (d′)) : `monter_paypal` (année 2020 effective)
  décliné en `monter_paypal_a(pool, méthode)` ; `Banque::candidat` lit `GET /reconciliation/proposals`.
- **Appariement** (AC-7 (f′)) : effet observable relu — `apparier` rend `NET_RATE_VAT_LINE` pour toute
  écriture à ligne de TVA en TDFN ou au forfait **avant** de lire les propositions des bases
  (`kesh-core/src/accounting/vat_recoding.rs:186-189` et `577-579`), et une écriture sans ligne de TVA n'est
  pas listée : la proposition de ce code n'a **aucun effet visible** sur l'appariement. Le test le fige
  (vert avant et après) — **écart à la fiche** : il ne peut pas rougir sans le correctif.
- **Registre `issues-a-ouvrir.md`** : l. 89 (« Pour 85-8 (85-7b P4 LOW-2) … `offert_a_la_methode` aux chemins
  sans genre … seule exception le fournisseur de paiement d'une société non inscrite ») → partie B ;
  l. 139 (« Pour 85-8 (rappel, C-6-22) … règle de repli propre au bloc … manuel R059 ») → partie A. Fichier
  d'epic : noms partagés relus, aucun touché ; registre C-0-17 respecté (exception non inscrite).
- **AC-8 — recompte** (`grep -rn "proposer_code(\|proposer_code_du_defaut(" crates --include=*.rs`, hors
  tests et définitions) : `kesh-api/src/routes/journal_entries.rs:1546` (assistant, `None` → AC-7 (c)) ;
  `kesh-api/src/routes/contrepartie_tva.rs:281` (`None` → (d), (d′), (e)) ; `kesh-api/src/routes/vat_codes.rs:716`
  (route sans contexte, `None` → (a)) ; `kesh-db/src/repositories/vat_lines.rs:231` (`None` → (a), (c)) et
  `:538` (l'appel du cœur dans `proposer_code_du_defaut`, genre transmis) ;
  `kesh-db/src/repositories/supplier_documents_vat.rs:60` (`Some(Achat)`, inchangé) ;
  `kesh-db/src/repositories/sale_documents_vat.rs:82` (`Some(Vente)` → (g)) ;
  `kesh-db/src/repositories/vat_recoding.rs:773` (recodage, `None` → (f)) et `:1026` (appariement, `None` →
  (f′)). Tous passent par `proposer_code` du cœur : aucun site non résolu.
- **(b) écriture manuelle** : `grep defaultVatCodeId frontend/src/lib/features` → seulement des
  `accountDefault=` de sélecteurs et `vat-default.ts` (champ du compte) : aucune proposition locale — pas
  de test d'écran ; couvert côté serveur par (a).
- **Manuel** : `grep -c "sans impôt préalable" docs/manual/fr` → 3 dans `rapports-comptables.tex`, 3 dans
  `factures-fournisseurs-et-paiements.tex` (six, comme relevé) ; `factures-fournisseurs-et-paiements.tex:198`
  relu, juste, non touché.

### Completion Notes List

- **Partie A** : `disposition_sous_le_total` (fonction pure unique, AC-4) — la réduction des conditions de
  C-6-22 devient l'étape 3 ; étapes 1 (« déjà réglé » à gauche du reste, 9 pt, libellé réduit s'il le
  fallait), 2 (note des frais à gauche des frais, 7,5 pt, `raccourcir_a`), 4 (`ligne_condensee` : reste et
  frais obligatoires, frais sur la dernière ligne du pied s'ils ne tiennent pas, corps des mentions sans
  pied, « déjà réglé » entier ou omis ; séparateur « · »). `Reserve.rappel` compte des lignes ;
  `reminder_block_height` retirée ; `montant_du_rappel` extrait (DRY, bloc et ligne condensée) ;
  `ReminderLine.sorte` ajoutée. Le dessin lit la disposition ; à l'étape 0 l'ordre des opérations est
  inchangé (empreintes de la 85-6 égales). Doc de `controler_les_lignes` et commentaires de
  `invoice_pdf_service.rs` (l. 194, 238) réécrits.
- **Partie B** : `proposer_code`, branche assujettie : `genre.is_none_or(|g| g.admet(c)) &&
  offert_a_la_methode(c, méthode)` ; `GenreDeDocument::admet_a_la_methode` retirée (aucun appelant restant ;
  ses quatre assertions passent sur `offert_a_la_methode`). Docs de `offert_a_la_methode`,
  `EntreeProposition::genre_de_document`, `proposer_code` ; deux commentaires de `vat-code-select.ts`.
- **AC-12** : en TDFN, plus d'ombre `override_none` pour ce code (testé :
  `banque_tdfn_sans_impot_prealable_non_propose`, trace sans `vat`).
- **Test existant adapté** : `a_la_place_exacte_aucun_texte_ne_se_superpose` (85-6) cherchait toujours les
  conditions sur la ligne du total ; à la place exacte de sa facture, un rappel arrive désormais à l'étape 4,
  où la ligne condensée les remplace (AC-9) : l'assertion accepte l'une ou l'autre. Test
  `reminder_block_is_reserved_in_the_capacity_guard` retiré (il affirmait l'inverse de l'AC-1), remplacé par
  `un_rappel_se_rend_des_que_sa_facture_se_rend`.
- **Mutations** (journal `e858a2/mut-*.log`), chacune rouge puis rétablie : M-A1 (étape 4 retirée) → 5
  rouges dont `rappel_complet…` et `un_rappel_se_rend…` ; M-A2 (étape 3 jouée avant l'étape 1) →
  `le_repli_s_arrete…` ; M-A3 (« déjà réglé » coupé au lieu d'omis) → `la_ligne_condensee…` et
  `rappel_complet…` ; M-A5 (frais omis hors ligne du total) → `la_ligne_condensee…` (« fr complet : frais
  absents ») et `un_rappel_garde…` (« it étape 4 : frais ») ; M-A4 (reste omis de la ligne condensée) →
  `un_rappel_garde…` (« fr étape 4 : montant dû ») ; M-A4 bis (échéance retirée de l'en-tête d'un rappel)
  → `un_rappel_garde…` (« fr étape 0 : échéance ») ; M-A6a (repli à l'étape 0 pour une pièce non codée) →
  `le_rappel_d_une_piece…` (TooManyLines) ; M-A6b (pied compact forcé au rappel) → `le_rappel_d_une_piece…`
  (pied différent) ; M-B2 (règle de méthode hors assujettissement) → la ligne « non assujettie » du cœur,
  (e) et (a, 2023). **M-B1** (règle à la seule branche `Achat`) est l'état de la tête : sa preuve est le
  journal `rouge.log` (cœur, (a), (c), (d), (d′), (f) rouges) ; (f′) n'y rougit pas (voir étape 0).
- **Gates réellement exécutés** (au commit de code `4c6d8cf4f`, dernier commit de code) :
  `cargo fmt --all -- --check` vert ; `lourd.sh 8a2 clippy cargo clippy --workspace --all-targets -- -D
  warnings` vert (sur `8252319f2`), puis `leger.sh 8a2 clippy-final cargo clippy -p kesh-qrbill --all-targets
  -- -D warnings` vert au commit `4c6d8cf4f` (l'exemple compris) ; nextest
  complète `place.sh 2 nextest.sh 8a2 final` : **9099 exécutés, 9099 passés, 31 ignorés** ; `front.sh 8a2
  final` : check, lint-i18n-ownership, build verts, Vitest **9319 tests, 527 fichiers** ; E2E partiel
  `place.sh 2 e2e.sh 8a2 e2e-final 3859` (fr_CH) sur `reminders`, `dunning-roundtrip`, `reminder-fees`,
  `reminder-batch-refus-pdf`, `provider-vat-review`, `vat-assistant` : **33 passés**, 0 échec.
- **Captures** (thème clair, PDF et PNG, `85-8a2/captures/`) : étape 0 `85-8a2-rappel-etape-0`, étape 1
  `…-0m-1l`, étape 2 `…-0m-2l`, étape 3 `…-0m-3l` et `…-0m-4l`, étape 4 `…-0m-5l`, `…-1m-4l`, `…-1m-5l` ;
  extraits recadrés `crop-*.png`.
- **Écarts à la consigne d'outillage** : deux éditions de source hors de l'outil d'édition — le prédicat de
  `proposer_code` (script d'une ligne, contenu identique à celui que l'outil aurait écrit) et l'import
  `ReminderPdf` de l'exemple (`sed`). Signalés ; aucun effet sur le contenu.

### File List

- `crates/kesh-qrbill/src/pdf.rs` (code + tests)
- `crates/kesh-qrbill/examples/capture_qr_facture.rs` (captures)
- `crates/kesh-core/src/accounting/vat_lines.rs`, `vat_lines_documents.rs`, `vat_lines_documents_tests.rs`
- `crates/kesh-api/src/routes/invoice_pdf_service.rs` (commentaires seuls)
- `crates/kesh-api/tests/common/tva_contrepartie.rs`, `contrepartie_tva_e2e.rs`,
  `journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`,
  `vat_pairing_e2e.rs`
- `frontend/src/lib/features/vat-codes/vat-code-select.ts` (commentaires seuls)
- `docs/manual/fr/chapitres/utilisateur/facturation.tex` (R059, l. 335), `rapports-comptables.tex`
  (l. 954-957), `docs/api-external.md` (l. 1026-1041 « Achat sans impôt préalable », l. 1121 rappel, l. 3581
  table des erreurs) — sites listés pour que 85-8b ne les réécrive pas.

## Change Log

- 2026-12-16 — Création par découpage de 85-8a (parties A et B, ACs 1 à 8 et 10 à 12 de la fiche mère reprises tels
  quels ; AC-9 neuf : la garde de Q-8a2-1). Fiche mère passée `split`. Statut `drafted`.
- 2026-12-16 — **Validation P1** (passe complète, modèle A). Avant remédiation : 0 CRITICAL, 1 HIGH, 4 MEDIUM, 7 LOW.
  HIGH-1 : l'étape 4 laissait omettre le segment des frais, que la garde du coordinateur interdit de perdre — en
  italien, pied complet, il ne tient pas sur la ligne du total même pour des montants ordinaires (≈ 93 mm pour 87) →
  AC-2 étape 4 réécrite (deux segments obligatoires, frais à gauche de la dernière ligne du pied, corps des mentions
  sans pied), AC-3 étendue (deux segments, trois configurations du pied), C-8a2-7, M-A5. MEDIUM-1 : le « nouveau délai
  du rappel » de l'AC-9 n'existe pas (le rappel imprime l'échéance de sa facture) → AC-9 (b) dit le fait, Q-8a2-2,
  test à quatre langues avec échéance. MEDIUM-2 : recodage et appariement, deux chemins, un seul test → AC-7 (f) et
  (f′). MEDIUM-3 : l'aperçu de la revue (`MemoRevue::codage`) manquait à l'inventaire → AC-7 (d′), lignes de l'AC-8.
  MEDIUM-4 : M-A4 jouait une mutation de l'en-tête à l'étape 4, qui ne le dessine pas → réécrite. LOW remédiés :
  largeur de l'étape 1 testée ; référence « AC-7 du Change Log » de l'AC-11 corrigée ; numéros de ligne de
  `vat_lines.rs` ; commentaires du miroir écran (T4) ; décision du mainteneur du 2026-11-20 nommée (C-8a2-1) ; sites
  touchés listés pour 85-8b (T6) ; specs E2E `reminder-fees` et `vat-assistant` (T8). Statut `drafted` (findings
  au-dessus de LOW).
- 2026-12-16 — **Validation P2** (passe complète, modèle B). Avant remédiation : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW.
  Remédiation P1 relue : largeurs recalculées sur la table AFM de `largeurs.rs` (italien, 9 pt : reste 286.20 = 49,2 mm,
  frais 20.00 = 40,9 mm, les deux avec « · » = 92,8 mm > 87 ; pire cas 59,3 + 46,8 mm, 108,8 mm sur une ligne > 107 ;
  sans pied à 7,5 pt 90,6 mm < 107) : justes ; `x_du_pied` 110 / 130, `largeur_des_conditions`, zone libre du pied,
  `format_du_pied` sans rappel (C-6-14) : justes ; l'étape 4 ne consomme pas de hauteur (conditions à 0 ou 1 ligne : même
  plancher). MEDIUM-1 : `docs/api-external.md:1119` dit encore que le rappel peut être refusé (`INVOICE_TOO_MANY_LINES_FOR_PDF`) →
  AC-10 étendu. MEDIUM-2 : l'AC-7 (d′) renvoyait à `provider-vat-review.spec.ts`, qui simule la revue (`page.route`) →
  test par HTTP sur `GET /paypal/review` et `GET /reconciliation/proposals` dans `contrepartie_tva_e2e.rs`. LOW remédiés :
  commentaire de production `invoice_pdf_service.rs:194` (AC-5 et table des fichiers) ; étape 1 (corps, largeur) ; étape 3
  sautée quand sans effet ; étape 4 seulement si le bloc a une ligne ; place de « déjà réglé » ; marque R059 ; nom de
  code du jeu retiré du contexte. Q-8a2-2 marquée tranchée par le coordinateur. Statut `drafted` (findings
  au-dessus de LOW).
- 2026-12-16 — **Validation P3** (passe ciblée sur la remédiation de la P2, modèle C). Avant remédiation : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 3 LOW. Remédiation de la P2 relue au code : `GET /api/v1/paypal/review` et
  `GET /api/v1/reconciliation/proposals` existent (`crates/kesh-api/src/lib.rs:1213` et `:1257`), et
  `contrepartie_tva_e2e.rs` a déjà les helpers `revue()` (l. 1144) et `candidats()` (l. 344) ; `remplir_vat_revue`
  est appelé par `provider_accept.rs:558`, `stripe.rs:139`, `wise.rs:506` ; `memo.codage` par `reconciliation.rs:1813`
  et `contrepartie_tva.rs:764` : justes. MEDIUM-1 : la P2 avait grepé le symptôme sur la seule ligne 1119 ;
  `grep -nF 'INVOICE_TOO_MANY_LINES_FOR_PDF' docs/api-external.md` rend aussi la ligne 3577 (table des erreurs,
  « pour un rappel (le contrôle de la validation ne réserve pas son bloc) ») → AC-10 étendu. LOW remédiés :
  résidu « SANSIP » à C-8a2-6 (l. 487) ; « tient » de « déjà réglé » à l'étape 4 précisé (largeur des segments
  posés) ; `facturation.tex:528` (rappel refusable faute de place d'en-tête) relu par AC-5. Vérifié sans écart : les
  deux sites de `reminder_lines` (`pdf.rs:2589`, « reste à payer » seulement avec un règlement, frais et note seulement
  si non nuls) cadrent avec la règle « étape 4 seulement si le bloc a une ligne ». Statut `drafted` (un MEDIUM
  relevé par cette passe ; passe P4 requise après remédiation).
- 2026-12-16 — **Validation P4** (passe ciblée sur la P3, modèle B). Avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW.
  MEDIUM-1 : l'AC-10 laissait la ligne 3576 de `docs/api-external.md` « relue, réécrite seulement si fausse » alors qu'elle
  l'est après la story (`le lot rend aussi sous ce code … les refus que la route unitaire nomme INVOICE_TOO_MANY_LINES_FOR_PDF`),
  et la ligne 3577 garde « Mêmes routes que INVOICE_NOT_PDF_READY » (qui liste `reminders/send`) et « Au lot de rappels :
  INVOICE_NOT_PDF_READY » → AC-10 réécrit avec les trois retouches exactes (grep de la valeur : 1119, 3576, 3577 ; aucune autre
  occurrence dans docs/manual, locales, hors `pdf-error.ts` du frontend, qui ne cite pas le rappel). LOW-1 : AC-5 laissait
  `facturation.tex:528` à relire ; relu : la phrase tient (en-tête, R099 à la l. 472 ; « voir plus haut » ne vise pas R059) →
  verdict écrit. Vérifiés sans écart : « tient » de l'étape 4 cohérent avec C-8a2-7 et la garde (AC-9) ; « SANSIP » absent ;
  aucun nom de personne, chemin de station ni `Co-Authored-By`. Décompte : 0/0/1/1 ; passe ciblée, modèle B. Statut `drafted`
  (un MEDIUM ; passe P5 ciblée requise).
- 2026-12-16 — **Validation P5 (ciblée sur la P4)**, passe ciblée, modèle A. Avant remédiation : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 3 LOW. MEDIUM-1 : les retouches de la P4 aux lignes 3576 et 3577 de `docs/api-external.md` retiraient le
  rappel de `INVOICE_TOO_MANY_LINES_FOR_PDF` (« hors les routes de rappel », « Au lot de rappels » retiré, 3576 réduite à
  `INVOICE_PDF_HEADER_OVERFLOW`) ; or le rappel garde ce refus quand sa facture elle-même ne se rend pas : pré-filtre
  `depasse_le_prefiltre` appliqué par `render_document` au rappel comme à la facture (`invoice_pdf_service.rs:432-433`),
  pièce validée avant la v0.20.0 ou modifiée entre contrôle et validation (AC-1 ne vaut que si la facture se rend) →
  AC-10 réécrit : 1119 nuancée, 3577 ne perd que la clause « pour un rappel (…) », 3576 inchangée. Symptôme grepé
  (« se rend toujours ») : AC-5 et les notes de version nuancées de même. LOW-1 : la fiche citait « ligne 3578 » pour
  `INVOICE_PDF_HEADER_OVERFLOW`, qui est à la ligne 3579 (3578 : `INVOICE_LINES_DO_NOT_FIT_PDF`) → corrigé. LOW-2 : le
  verdict sur `facturation.tex:528` tient (relu : l. 528 « peut alors être refusé (voir plus haut) », l. 472 R099 ;
  `errors.rs:4210`, `pdf.rs:772` conformes). LOW-3 (signalé, non corrigé ici) : l'entrée de la P4 et l'en-tête de la fiche
  portent la date 2026-12-16, postérieure au jour de leur écriture ; à corriger par l'orchestrateur. Aucun nom de personne
  ni de modèle. Décompte : 0/0/1/3 ; passe ciblée, modèle A. Statut `drafted` (un MEDIUM ; passe P6 ciblée requise).
- 2026-12-16 — **Validation P6 (ciblée sur la P5)**, passe ciblée, modèle B. Avant remédiation : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 2 LOW. Relu au code : pré-filtre `depasse_le_prefiltre` (`invoice_pdf_service.rs:198`), appliqué par
  `render_document` (l. 432-433) à la facture comme au rappel, donc AC-1 (« si la facture se rend, son rappel se rend »)
  exacte ; `AppError::InvoiceTooManyLinesForPdf` rendu `400 INVOICE_TOO_MANY_LINES_FOR_PDF` (`errors.rs:4822-4824`), classé
  par lot dans `invoice_email.rs:1125` ; lignes 1119, 3576, 3577, 3579 de `docs/api-external.md` cohérentes avec la
  nuance (3578 = `INVOICE_LINES_DO_NOT_FIT_PDF`). Jeton `INVOICE_TOO_MANY_LINES_FOR_PDF` grepé dans toute la fiche :
  AC-10, Change Log seulement ; AC-5 et notes de version nuancées. LOW-1 : le point 1 du Contexte (« jamais refusé au
  rendu ») ne portait pas la nuance → précisé (garde de géométrie ; pré-filtre inchangé). LOW-2 : AC-10, ligne 1119,
  listait « validée avant la v0.20.0 » comme cause en soi → reformulé (lignes qui ne tiennent plus). Aucun nom de
  personne ni de modèle. Décompte : 0/0/0/2 ; passe ciblée, modèle B. Statut `ready-for-dev`.
- 2026-12-16 — **Ajout du coordinateur** (orchestrateur) : AC-9-bis, non-régression du rappel d'une pièce d'avant l'epic (livres réels en production) ; statut ramené à `drafted` pour une passe ciblée.
- 2026-12-16 — **Validation P7 (ciblée sur la P6)**, passe ciblée, modèle A. Lentille : les deux LOW de la P6 (relus,
  justes : Contexte point 1 et AC-10 l. 1119 conformes à `invoice_pdf_service.rs:432-433` et `docs/api-external.md:1119`,
  `3577`) et l'ajout de l'AC-9-bis (`4de130033`), relu au code du tag `v0.26.1`. Avant remédiation : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 2 LOW. MEDIUM-1 : l'AC-9-bis laissait le cas (ii) hypothétique ; il **existe** à la tête de l'epic (pièce
  non codée au pied complet, décidé sans le bloc de rappel, C-6-14 : une ligne de plus que l'ancien récapitulatif ;
  exemple compté, un taux, bloc complet : place du rappel 3 au tag, 2 à la tête) → relevé écrit à l'AC-9-bis ; le
  correctif est l'AC-1/AC-2 (étape 1 ou 2 libère la ligne). MEDIUM-2 : le remède proposé (« rappel au format compact
  d'avant, comme la facture ») reposait sur une prémisse fausse (la facture d'une pièce non codée prend le pied complet
  dès qu'il loge, `format_du_pied`, `pdf.rs:1311-1348`) et contredisait C-6-14 ; la mutation conditionnelle visait ce
  remède → remède retiré, test précisé (configurations, formule du tag écrite au test, pied identique à la facture),
  mutation M-A6 écrite, test ajouté aux *Tests prescrits*, T0 et T1 mis à jour. LOW-1 : le pré-filtre à neuf lignes
  est déjà tracé (#1374) → renvoi au lieu d'une issue neuve. LOW-2 : tag de référence nommé (`v0.26.1`, identique à
  `v0.26.0` pour le rendu), décompte à refaire à T0 si un tag plus récent paraît. En-tête et pré-filtre sans
  régression (relevé à l'AC-9-bis). Aucun nom de personne ni de modèle. Décompte : 0/0/2/2 ; passe ciblée, modèle A.
  Statut `drafted` (deux MEDIUM ; passe P8 ciblée requise).
- 2026-12-16 — **Validation P8 (ciblée sur la P7)**, passe ciblée, modèle B. Lentille : la remédiation de la P7
  (`fb83171cd`), relue au code du tag `v0.26.1` (`pdf.rs:741-752`, `913-924`, `2152-2190`, `2256-2262` : récapitulatif
  `1 + k + z + r` lignes, bloc de rappel réservé, conditions non réservées) et de la tête (`format_du_pied`
  `1311-1348`, `lignes_du_pied` `1371-1425`, `plancher_des_lignes` `1100-1114`, réduction des conditions `845-877`,
  constantes `1067`, `2551`). La conclusion de la P7 (« l'AC-1/AC-2 corrige le cas (ii) ») est **vraie** pour toutes les
  configurations énumérées (écart du pied complet à l'ancien récapitulatif : `1 − z` ligne, libérée par l'étape 1 ou 2 ;
  bloc vide, pied vide, `z ≥ 1`, pied compact, conditions longues, mentions et notes absentes, langues : sans refus
  nouveau). Avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW. MEDIUM-1 : la matrice du test omettait l'**arrondi
  seul** (société non assujettie, total arrondi aux 5 centimes : trois lignes de pied complet contre deux au tag, donc
  la même régression que « un taux ») et les taux à 0 % (pied moins haut qu'au tag) ; un repli qui ne testerait que la
  présence d'un taux positif aurait passé la matrice → énumération écrite à l'AC-9-bis et matrice complétée (arrondi
  seul, un taux et un taux à 0 %, un taux à 0 % seul), *Tests prescrits* alignés. Renvoi à #1374 relu : juste (pré-filtre
  à neuf lignes, `v0.26.1:…/invoice_pdf_service.rs:80`). Mutation M-A6 : couvre l'étape 0 pour toutes les cellules à
  `z = 0` ; la seconde branche (format compact forcé) rougit par l'égalité du pied. Grep de la valeur (« aucun pied »,
  « un taux et un arrondi ») : seuls sites, l'AC-9-bis et les *Tests prescrits*, alignés. Aucun nom de personne ni de
  modèle. Décompte : 0/0/1/0 ; passe ciblée, modèle B. **Le recontrôle de cette remédiation se fera à l'étape 0 du
  développement** (dernière passe permise, plafond de huit) : relire `lignes_du_pied` (`pdf.rs:1371-1425`, ligne 1383
  `if pied.taux_positifs().next().is_none() && rounding.is_zero()` pour l'arrondi seul) et `recap_lines` du tag
  (`v0.26.1:crates/kesh-qrbill/src/pdf.rs:2159`, `if inv.vat_lines.is_empty() && rounding.is_zero()`), citer les lignes lues
  au Change Log. Statut `drafted`.
- 2026-12-16 — **Validation close au plafond de huit passes** (orchestrateur ; règle de clôture au plafond) : la P8 a corrigé un MEDIUM (matrice du test `le_rappel_d_une_piece_d_avant_l_epic_se_rend` : arrondi seul, taux à 0 %) sans passe de plus ; **recontrôle obligatoire à l'étape 0 du développement**, ligne lue citée au Change Log (`pdf.rs:1383`, `v0.26.1:pdf.rs:2159`, et la matrice de l'AC-9-bis). Statut `ready-for-dev`.
- 2026-12-17 — **Développement** (modèle A). Tests d'abord : `c2e016fa6` (12 rouges, 10 verts attendus,
  `rouge.log`) ; code `8252319f2` ; documentation et captures `4c6d8cf4f` (dernier commit de code : l'exemple
  des captures). Étape 0 et écarts au Dev Agent Record : recontrôle de la clôture au plafond (`pdf.rs:1383`,
  `v0.26.1:pdf.rs:2159` cités ; l'ancien récapitulatif ne comptait jamais les taux nuls,
  `v0.26.1:…/vat.rs:132` — formule `1 + k + r`, non `1 + k + z + r`, conclusion inchangée) ; matrice de
  l'AC-9-bis jouée (168 cas, tous rendus) ; aucune régression restante, pré-filtre renvoyé à #1374 ; (f′)
  figé sans pouvoir rougir (appariement aveugle à la proposition en TDFN et au forfait). Mutations M-A1 à
  M-A6, M-B2 jouées rouges puis rétablies ; M-B1 = état de la tête (`rouge.log`). Gates : nextest complète
  9099/9099 (31 ignorés), front vert (Vitest 9319), E2E partiel 33/33, clippy et fmt verts. Statut `review`.
- 2026-12-17 — **Revue de code P1**, passe complète, modèle A. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, tous
  du périmètre, prémisses relues au code et justes ; corrigés en un lot (règle : un LOW de la story se corrige dans
  la story). LOW-1 : `DEFAULT_NOT_VALID` et la proposition disent aussi « non offert à la méthode » (le code sans
  impôt préalable hors méthode effective) — `docs/api-external.md` (table et phrase de la proposition du recodage,
  `GET /vat-codes/proposal`, `vatCodeId` de l'assistant), doc de `RaisonSansProposition::DefaultNotValid` et de
  `classer_candidate`, doc de `get_vat_code_proposal`, manuel `ecritures-comptables.tex` (« défaut non valide pour
  la méthode de l'année ») ; valeur grepée (`actif et valide pour la méthode`, `inactif ou non valide`,
  `valide pour la méthode, sinon`) : les cinq sites traités, la clé i18n `vat-recoding-reason-default-not-valid`
  laissée (son conseil reste juste). LOW-2 : test (f′) renommé
  `l_appariement_ecarte_toute_ecriture_tdfn_avant_la_proposition`, doc précisant qu'il garde l'ordre du retour
  anticipé `NET_RATE_VAT_LINE` et ne rougit pas sans le correctif ; AC-8 annoté. LOW-3 : annotation datée sous
  l'AC-9-bis, formule corrigée `1 + k + r` (`v0.26.1:…/vat.rs:132`), texte d'origine laissé. LOW-4 :
  `un_rappel_se_rend_des_que_sa_facture_se_rend` réassère la réciproque (facture refusée ⇒ rappel refusé).
  LOW-5 : `un_rappel_garde_ce_qui_ne_disparait_jamais` exige le libellé des frais avec leur montant, quatre
  langues, cinq étapes (libellé seul et montant sur la même ligne aux étapes 0 à 3, segment « libellé montant » à
  l'étape 4 ; la note des frais, qui commence par le libellé en anglais, ne le satisfait pas). LOW-6 : constantes
  `TABLEAU_GAUCHE`, `COL_QTY_X`, `COL_UNIT_X` (`pdf.rs`), employées par `draw_invoice_section`, `x_du_pied`,
  `disposition_sous_le_total` et deux tests de largeur des conditions ; valeurs inchangées (20, 110, 130 mm) ; les
  abscisses lues dans le PDF par les tests restent en clair (oracle indépendant). Rien rejeté, rien renvoyé en
  issue. Production touchée : `pdf.rs` (constantes, sans changement de valeur) et commentaires de doc. Gates : fmt
  vert ; clippy `--workspace --all-targets -D warnings` vert (sur l'état du lot, donc après 8252319f2) ; nextest
  ciblé (`kesh-qrbill`, `kesh-core`, `vat_pairing_e2e`, `vat_recoding_e2e`) 1205/1205 (4 ignorés) ; nextest
  complète 9099/9099 (31 ignorés). Aucun `.ts` ni écran touché : ni front ni E2E. Statut `review`.
- 2026-12-17 — **Revue de code P2** (passe ciblée sur `952aba7b5`, modèle B, avec mutations décidées par le coordinateur) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW**. Mutations rougies puis rétablies : réciproque LOW-4 (`e858a2/mut-p2-1.log`), libellé des frais LOW-5 (`e858a2/mut-p2-2.log`). **Boucle close** : P1 0/0/0/6 (six LOW corrigés en un lot, `952aba7b5`) → P2c 0/0/0/0. Statut `done`.
- 2026-12-17 — **Reprise de l'epic (85-8a1)** : fusion de `epic/tva-5-documents` (85-8a1 fusionnée, `ee45441d6`) dans
  la branche de la story, commit de fusion `d99a7f8a5`. Trois conflits, de même forme : chaque story ajoutait un
  test en fin de fichier, les deux partageant l'accolade fermante — `journal_entries_vat_assistant_e2e.rs`
  (`tdfn_le_code_sans_impot_prealable_n_est_pas_propose` et `s8a1_un_code_d_achat_sur_un_produit_est_signale`),
  `journal_entries_vat_e2e.rs` (`la_proposition_sans_contexte_suit_la_regle_de_methode` et le bloc 85-8a1 :
  `vente_codee_sans_tva`, `s8a1_un_code_d_achat_sur_un_produit_est_signale`), `vat_recoding_e2e.rs`
  (`le_code_sans_impot_prealable_n_est_propose_qu_en_methode_effective` et
  `s8a1_un_code_d_achat_sur_un_produit_est_signale`). Résolution : les deux tests gardés, celui de 85-8a2 d'abord ;
  aucun nom en double (fonctions recomptées par fichier), aucun renommage. Fusionnés sans conflit et relus :
  `vat_lines.rs` (cœur), `vat_recoding.rs`, `diminutions_tva.rs`, `repositories/vat_lines.rs`,
  `api-external.md`, `ecritures-comptables.tex`, `rapports-comptables.tex`, `facturation.tex`. Aucune
  contradiction entre la règle de méthode (`offert_a_la_methode`, le code sans impôt préalable non proposé hors
  méthode effective) et l'avertissement `VAT_PURCHASE_CODE_ON_REVENUE` / le repli `purchase_code_on_sale` :
  l'une règle ce qui est **proposé**, l'autre signale ce qui est **porté** par une ligne de produit, quelle que
  soit la méthode ; le test de recodage de 85-8a1 pose un code d'achat sans catégorie en défaut d'un produit dans
  une année en méthode effective, où la règle de 85-8a2 le laisse proposé — il reste valide ; les autres tests de
  85-8a1 passent des codes explicites. Gates : `cargo fmt --check` vert ; clippy `--workspace --all-targets -D
  warnings` vert (`e858a2/clippy-res.log`) ; nextest ciblé (`journal_entries_vat_assistant_e2e`,
  `journal_entries_vat_e2e`, `vat_recoding_e2e`, `kesh-core`, `kesh-qrbill`) 1227/1227, 4 ignorés
  (`e858a2/res.log`). Gate complet à l'intégration.
- 2026-12-18 — **Annotation (reprise de `main` v0.27.0, décision du coordinateur)** : le repli du bloc du rappel
  (AC-1 à AC-4) est retiré par la fusion `841825d89` ; la pagination de `main` le rend inutile. **AC-9-bis devient sans
  objet** (note sous l'AC-9-bis ; registre, C-REPRISE-2). Le pied et les mentions reviennent par la story 85-11.
  Historique de cette fiche non réécrit.
