# Story 77-5 : chapitre « Plan comptable » en langage clair (#1507)

Status: done

*Fiche courte du 2026-12-27, branche `docs/77-5-plan-comptable`, partie de `39aa31c1f`. Aucun code de production, aucune migration, aucune
clé i18n, aucun E2E. Seuls les `.tex` se commitent.*

## Motif

L'ancien chapitre tenait ses règles dans des paragraphes allant jusqu'à 146 mots et répétait trois fois la liste des comptes qui ne deviennent
pas un groupe. Il décrivait une suppression de compte qui n'existe pas et donnait des exemples que Kesh refuse.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex` | réécrit : dix-huit sections en trois parties |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` | une ligne de plus à la note des chapitres réécrits |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex` | deux règles, retirées du corps avec leur mention de version, passent aux entrées 0.22.0 et 0.20.0 |

Toutes les étiquettes de l'ancien texte sont gardées. Neuves : `sec:lire-plan`, `sec:compte-imputable`, `sec:changer-type-compte`,
`sec:roles-comptes`. Le titre « Réorganiser le plan comptable » est cité par six messages d'erreur : il ne change pas. R1733 et R1244 à R1259
gardent leur numéro ; les autres vont de R001 à R180.

## Recoupements

- **`epic/80-baux-loyers`** et **`story/116-6-nom-du-payeur`** ajoutent « ou compte du loyer d'un bail » à six endroits de l'ancien texte.
  À la fusion : garder la présente rédaction et ajouter **une puce** après R024 (« Le compte du loyer d'un bail, même archivé »), puis nommer
  le bail à R100, R118 et R128. La marche pour un bail archivé (réactiver, changer le compte, archiver de nouveau) va dans R128.
- **`essai/0300-tva-41`** réécrit la section *Les rôles des contre-prestations reçues* (`sec:roles-tva-differes`), désormais employés, et
  ajoute la contre-passation d'une transition de TVA. À la fusion : remplacer le texte de cette seule section (R061, R062) et compléter R163.
- La note de `bienvenue-dans-kesh.tex` : garder les lignes des deux côtés.

## Relevé des règles

Chaque règle a été lue au code de cette base. « dépôt » : `crates/kesh-db/src/repositories/` (sans autre nom de fichier : `accounts.rs`).
« api » : `crates/kesh-api/src/`. « page » : `frontend/src/routes/(app)/accounts/+page.svelte`. « feat » :
`frontend/src/lib/features/accounts/`. « ftl » : `crates/kesh-i18n/locales/fr-CH/messages.ftl`.

| Règle | Contenu | Preuve |
|---|---|---|
| Classes, exemples | Neuf classes, numéros et noms cités | `crates/kesh-core/assets/charts/{pme,independant,association}.json` |
| R001 | Lecture par tous ; modification par deux rôles | api `lib.rs:737-773, 1487` ; page:735-738 |
| R002, R003 | Arbre et marques d'une ligne | feat `account-options.ts:212` ; page:882-930 |
| R004, R005 | Lien vers le grand livre | page:884 (`AccountLink`, `LEDGER_TODAY`) |
| R006 | Case rétablie | page:782-790 (`snapshot`) |
| R007 | Icônes | page:931-965 ; feat `freeze.ts:30-37` |
| R1733 | Liste non chargée | ftl:217-218 |
| R008, R1244 à R1246 | Impression, droits, case | page:747-763 ; api `lib.rs:1491` ; api `services/plan_comptable.rs:72-128` |
| R1247 à R1254 | Contenu du PDF | `crates/kesh-report/src/pdf/plan.rs:84-189` ; `plan_comptable.rs:43-71` |
| R1255 à R1258 | CSV | `crates/kesh-report/src/csv.rs:1248-1275` |
| R1259 | Nom du fichier | api `routes/accounts.rs:639-645` |
| R009 | Longueurs, en octets | api `routes/accounts.rs:120, 137` |
| R010, R012 | Numéro fixe, numéro pris | ftl:254, 312 ; page:1095 |
| R011 | Numéro libre | dépôt :318 (aucun contrôle entre numéro et parent) |
| R013, R019 à R028 | Comptes qui ne deviennent pas un groupe | dépôt :3700 (banque et frais), :3749 et :3786 (facturation, article), :3830 (écritures), :3859 (devise), :4234 (miroir), :3522 (change) ; réactivation : :2650-2672 |
| R014 | Devise | page:207-213 |
| R015 | Compte bancaire distinct | page:340-420 (aucun champ bancaire) |
| R016, R018 | Parent rendu non postable, puis redevenu postable | dépôt :216, :169 |
| R017 | Imputabilité normalisée | dépôt :169 |
| R029 | Saisie et modification | dépôt `journal_entries.rs:270-300, 418` |
| R030 | Compte de produit d'une ligne | dépôt `invoices.rs:914-922` |
| R031 | Compte de charge | dépôt `supplier_invoices.rs:2645-2671` |
| R032 | Contrepartie d'un règlement | dépôt `invoice_settlements_write.rs:286-310` |
| R033 | Réconciliation | api `routes/reconciliation.rs:4483-4526, 5050, 5985, 6456-6487` |
| R034 | Règle d'affectation | dépôt `reconciliation_rules.rs:207, 328` |
| R035 | Paramètres, lien bancaire | api `routes/company_invoice_settings.rs:324` ; dépôt `bank_accounts.rs:624` |
| R036 | Contrôle à l'usage | dépôt `company_invoice_settings.rs:1278-1328` ; appels : `invoices.rs:3126`, `supplier_invoices.rs:2781` |
| R037 | Avoir | dépôt `credit_notes.rs:892-897` |
| R038 | Règlement sur la créance débitée | dépôt `invoice_settlements_write.rs:190-197, 693` |
| R039 | Lien inchangé accepté | dépôt `bank_accounts.rs:609-624` |
| R040 | Règle non proposée | api `routes/reconciliation.rs:1591, 1620` |
| R041 | Fiche d'article | api `routes/products.rs:434-440` |
| R042 à R046 | Modification, parents offerts, page périmée | dépôt :1636, :1370 ; feat `account-options.ts:146` ; ftl:255 |
| R047, R048 | Retypage | dépôt :1770, :1884-1907 ; ftl:322-325 |
| R050 | Compte lié à une banque | dépôt :917-930 ; ftl:2188 |
| R051, R052 | Miroir et type | dépôt :1211 ; ftl:1484 |
| R053 | Rôle et type | dépôt :129 ; `crates/kesh-core/src/chart_of_accounts/mod.rs:227` |
| R054 | Refus à la facture suivante | dépôt `company_invoice_settings.rs:1278-1328` |
| R055 à R058 | Rôles uniques, types | `crates/kesh-db/src/entities/account.rs:192` ; `chart_of_accounts/mod.rs:227` ; ftl:251 |
| R059 | Rôle et désignation | dépôt `company_invoice_settings.rs:1334-1440` (le rôle ne sert qu'au remplissage initial) |
| R060 | Compte de décompte | api `services/decompte_ecriture.rs:45` |
| R061 à R065 | Rôles différés et étrangers | `chart_of_accounts/mod.rs:190-233` ; `crates/kesh-core/src/accounting/vat_lines.rs:560-590` |
| R066 à R074 | Code TVA par défaut | feat `vat-default.ts:50-110` ; `vat-codes/vat-code-visibility.ts:36-39` ; `AccountVatDefaultField.svelte` ; ftl:5735-5736 |
| R075 à R080, R085 à R088 | Page des codes proposés | `accounts/vat-defaults/+page.svelte:97, 168-276` ; feat `vat-default-proposals.ts:30-100` ; ftl:5746-5779 |
| R081 à R083 | Proposition | `crates/kesh-core/src/accounting/vat_defaults.rs:164, 218, 259, 288` ; `vatDefault` des trois plans |
| R084 | Mise en garde | plans livrés, `vatDefault: none` de 6000, 6900, 6950 et 8000 |
| R089 à R095 | Compte miroir : règles | dépôt :4104, :4127 ; feat `mirror.ts:21, 51` |
| R096 à R098 | Compte désigné comme miroir | dépôt `journal_entries.rs:379-418` ; dépôt :1211, :2411, :4234 ; ftl:1482-1488 |
| R099 | Phrase à la place du champ | feat `AccountMirrorField.svelte:37` ; `mirror.ts:81` ; ftl:332 |
| R100 | Miroir employé ailleurs | dépôt `journal_entries.rs:379-418` (refus même des flux automatiques) |
| R101, R102 | Deux modes | feat `group-proposals.ts` (`proposalSkeletons`) |
| R103 | Droits, clé d'API | api `lib.rs:742` ; api `routes/accounts.rs:849-857` |
| R104 à R107, R113 à R118, R122 | Propositions et messages | feat `group-proposals.ts` (`judgeAlone`, `checkProposals`, `editOf`) ; ftl:4732-4758 |
| R108, R110, R112 | Tout ou rien, rechargement, audit | dépôt :2068 ; `accounts/groups/+page.svelte` (`confirm`, `reload`) |
| R109, R111 | *Confirmer*, plafonds | feat `group-proposals.ts` (`proposalSummary`, `MAX_PROPOSALS`, `MAX_MEMBERS`) ; dépôt :1942 |
| R119 à R123 | Changement de sélection | feat `group-proposals.ts` (`editOf`, `applyEdit`) |
| R124 | Un niveau à la fois | ftl:4745 ; dépôt :1942 |
| R125 à R130 | Réorganiser | conséquences de R010, R020, R021, R023, R055 ; ftl:335, 339, 341, 1466 |
| R131, R132 | Ni solde ni banque contrôlés | dépôt :2366-2480 (aucune des deux lectures) |
| R133 | Compte archivé refusé | dépôt `journal_entries.rs:370` |
| R134 | Audit | dépôt :2473, :2737 |
| R135 | Erreur dans la fenêtre | page:182-189, 1288-1300 |
| R136 à R142 | Refus et paramètres | dépôt :2366-2440 ; page:1257-1310 ; ftl:314-319 |
| R143 | Avoirs | dépôt `credit_notes.rs:803-820, 884-905` |
| R144 à R147 | Réactivation | dépôt :2578-2740 ; page:616-660, 1319-1335 ; ftl:333, 356 |
| R148 | Droits du gel | api `lib.rs:619, 772` ; feat `freeze.ts:30-37` |
| R149 à R151 | Dates, motif, audit | dépôt :4581-4745 ; feat `freeze.ts:50` |
| R152 à R159 | Portée et effet | `crates/kesh-core/src/accounting/freezes.rs` (`level_at`, `entry_freeze`, `verdict_of`, `writer_refusal`) ; dépôt `letterings.rs:1171-1175`, `project_reassignment.rs:248-271` |
| R160 | Retour en brouillon | client : dépôt `invoices.rs:2139` ; fournisseur : dépôt `supplier_invoices.rs:2034` (`unvalidate_in_tx`) ; tous deux par `delete_in_tx`, qui refuse les deux gels (`journal_entries.rs:3193-3199` et l'appel à `refuse_frozen` de l'étape 3-ter-ter) ; ftl : `supplier-invoices-unvalidate-blocked-account-frozen` |
| R161 | Annulations à la date d'origine | dépôt `settlement_cancellation.rs:51-59`, `supplier_invoices.rs:3621-3629` |
| R162 | Lot | api `routes/reconciliation.rs:4006-4020` |
| R163, R164 | Ce qui reste permis | `freezes.rs` (`level_at`, borne incluse) ; dépôt `letterings.rs:1171-1175` (le lettrage automatique n'est pas jugé) |
| R165 | Annonce | les annulations de règlement, de paiement et de facture fournisseur lisent leur prévision dans `settlement_cancellation.rs` (`settlement_entry_cancel_blocker`), qui n'a aucun motif de gel de compte ; fiche d'une écriture : dépôt `journal_entries.rs:2429` (`modification_state`) |
| R173 | Frais de rappel, parent refusé | dépôt `company_invoice_settings.rs:104, 157-161, 178-185`, lu par `accounts.rs:3755` |
| R174 | Arrondi et soldes contrôlés à l'emploi | dépôt `company_invoice_settings.rs:851-935` ; appels `invoices.rs:2800`, `invoice_settlements_write.rs:358, 389` |
| R175 | Frais de rappel contrôlés à l'emploi | dépôt `company_dunning_settings.rs:217-240` ; appel `invoice_settlements_write.rs:345` |
| R176, R179 | Type d'un compte de change, de conversion | dépôt `accounts.rs:1103-1118, 3424-3433` |
| R177 | Types des comptes désignés | dépôt `company_invoice_settings.rs:918-928, 985-1000` ; `company_dunning_settings.rs:228` |
| R178 | Parent d'un groupe | feat `group-proposals.ts:488-495` |
| R180 | Justificatifs hors du gel | inventaire ci-dessous |
| R165, compléments | Réconciliation, brouillon, lettrage | dépôt `reconciliation_cancel.rs:645-660` ; feat fournisseur `supplier-invoice-unvalidate.ts:72` (message de la réponse) ; dépôt `letterings.rs:2360-2366, 2643` |
| R177, compléments | Produit, décompte TVA | dépôt `invoices.rs:916` ; api `routes/company_invoice_settings.rs:473-500` |
| R166 à R169 | Comptes de clôture | plans livrés (`postable: false`) ; dépôt :169 ; contre-passation permise : dépôt `journal_entries.rs:5015-5032` |
| R170 | À côté, non sous | conséquence de R020 et R023 |
| R049, R171, R172 | Conseils | — |

## Retiré ou corrigé

- **Inexistant** : la suppression d'un compte « sans écriture ni sous-compte ». Aucune route ni aucun bouton ne supprime un compte.
- **Faux** : « Classe 7 : Résultat hors exploitation et impôts ». La classe 7 porte les résultats annexes ; les impôts directs sont en classe 8.
  Les classes 8 et 9 manquaient.
- **Refusé par Kesh** : 3000.1 et 3000.2 sous 3000, désigné d'office comme compte de produit ; 1020.1 sous le compte d'une banque liée.
  Remplacés par des comptes voisins, sous le même groupe.
- **Incomplet** : pour un rôle repris pendant l'archivage, l'ancien texte demandait de le retirer à l'autre compte. Kesh offre
  *Réactiver sans le rôle*.
- **Faux** : un bouton « Réactiver » nommé. C'est une icône sans infobulle, comme le crayon et la boîte d'archives.
- La fiche d'un lettrage annonce un gel d'avance ; celle d'une facture fournisseur, non : son message ne vient qu'au refus du serveur (corrigé en passe 2).
- Mentions de version, codes d'erreur et nom d'une banque réelle : retirés. L'encadré sur les rôles pré-attribués à une ancienne mise à jour
  et celui sur les à-nouveaux passés par le 9000 sont retirés.
- Cas rare non repris : un compte actif au parent archivé, issu de données anciennes, s'imprime au premier niveau (ancien R1247).
- Capture `plan-comptable.png` : l'image n'existe pas, la ligne sort.

## Ajouté

- Longueurs du numéro et du nom ; plafonds des groupes ; refus d'archiver un groupe qui a des sous-comptes actifs ou un compte de change.
- La distinction *postable* (libellé de l'écran) et « imputable » (mot des messages), dite une fois.

## Constats hors périmètre

- L'écran d'archivage mène à *Facturation* par *Modifier les paramètres de facturation*, même pour le compte des frais de rappel, qui se règle
  dans *Paramètres* → *Rappels débiteurs*.
- Le crayon, la boîte d'archives et la flèche de réactivation n'ont pas d'infobulle ; le flocon et le cadenas en ont une.
- Le refus d'un parent désigné pour les frais de rappel renvoie à *Administration* → *Facturation* (`error-account-parent-designated-settings`).
- L'écran dit « Postable », les messages disent « imputable ».
- La section « Valider une facture » du chapitre *Facturation* n'a pas d'étiquette : les deux renvois la nomment.

## Notes de version

- Manuel utilisateur : le chapitre « Plan comptable » est réécrit en langage clair (refs #1507).

## Exemples de sous-comptes : liste close

Recherche : tout `NNN.N` ou `NNNN.N` des chapitres utilisateur et administration, montants, dates et adresses écartés à la main ; puis toute
mention de « sous-compte ». Comptes désignés d'office par les plans livrés : 1100, 1171, 2000, 2200, 2206, 3000, 3800, 3805, 6900, 6940
(rôles, `writeOffNature`, `roundingDifference` ; 3800 manque au plan association).

| Exemple | Endroit | Rangé sous | Verdict |
|---|---|---|---|
| 3000.1, 3000.2 | plan-comptable | 30 | admis : 3000 reste à côté |
| 1200.1, 1200.2 | plan-comptable | 10 | admis |
| 3200.1, 3200.2, 3300.1, 3300.2 | plan-comptable | 30 | admis |
| 4000.1, 4000.2 | plan-comptable | 40 | admis |
| 650.1, 650.2 | plan-comptable, glossaire | 650, groupe à créer | admis |
| 1040.1, 2100.1, 6950.1 | plan-comptable, rapports-comptables | aucun parent | admis |
| 6900.1 | plan-comptable, rapports-comptables | aucun parent | admis ; sous 6900, refusé, et R094 le dit |
| 3200.1 | facturation | à côté de 3200 | admis |
| 100 | plan-comptable (R124) | 10 | admis |
| compte de dette d'une carte | comptes-bancaires | 2100 | admis tant que 2100 n'a ni écriture ni lien bancaire ; aucun rôle ni désignation |
| 1100.1 | glossaire | 1100 | **refusé** : remplacé en passe 2 |

Le manuel d'administration n'a aucun exemple de sous-compte.

## Justificatifs et gel : liste close

Kesh n'a pas de table de pièces jointes : les justificatifs d'une écriture viennent de six colonnes (`crates/kesh-report/src/documents.rs:1-50`).
Routes qui en ajoutent, en remplacent ou en retirent, relevées dans `crates/kesh-api/src/lib.rs` (`document`, `pdf`, `import`, `file`) :

| Justificatif | Geste | Route | Sous gel complet |
|---|---|---|---|
| Document d'une facture fournisseur (achat, règlement) | joindre, détacher | `POST` et `DELETE /supplier-invoices/{id}/source-document` (`lib.rs:1072`) ; dépôt `imported_supplier_invoices.rs:278, 349` | permis |
| Pièce du dépôt d'un décompte de TVA | joindre ; aucune route ne la retire | `POST /vat-returns/{id}/documents` (`lib.rs:869`) ; refus du seul brouillon (`vat_return_documents.rs:213`) | permis |
| PDF d'une facture client (vente, règlement) | figé au premier rendu ; refigé par un administrateur | `GET /invoices/{id}/pdf`, `POST /invoices/{id}/pdf/refreeze` (`lib.rs:684, 1690`) ; dépôt `invoices.rs:3584, 3654` | permis |
| PDF d'un avoir | rendu à la lecture | `GET /credit-notes/{id}/pdf` | sans objet |
| Écriture | lecture seule | `GET /journal-entries/{id}/documents` (`lib.rs:1527`) | sans objet |
| Relevé bancaire, relevé de prestataire | aucun justificatif d'écriture | — | sans objet |
| Par contrecoup d'un geste comptable | retour en brouillon d'une facture client (efface son PDF), annulation d'un règlement ou d'une facture fournisseur, annulation d'une écriture de décompte (vident le lien) | dépôt `invoices.rs:2109`, `supplier_invoices.rs:3797, 4119`, `vat_returns.rs:836` | le geste est refusé (R156, R160, R161) ; aucune lecture de gel propre à la pièce |
| Par contrecoup, sans écriture gelée en cause | suppression d'un brouillon fournisseur (détache), saisie depuis un document importé (joint), envoi par courriel (fige le PDF) | dépôt `supplier_invoices.rs:1661` ; api `routes/invoice_email.rs:884` | permis |

Aucun de ces six fichiers (`routes/{vat_return_documents,imported_supplier_invoices,invoice_pdf,credit_notes}.rs`, dépôts `vat_return_documents.rs` et
`imported_supplier_invoices.rs`) ne lit un gel de compte (recherche de `account_frozen`, `refuse_frozen`, `freezes` : 0).
Le manuel dit donc la règle générale, sans liste.

## Dev Agent Record

| Mesure | Avant | Après |
|---|---|---|
| Phrases | 327 | 581 |
| Mots par phrase, moyenne | 25,6 | 9,9 |
| Plus longue phrase | 146 mots | 25 mots |
| Phrases au-dessus du seuil | 129 | 0 |
| Paragraphes de plus de cinq phrases | 9 | 0 |
| Erreurs de structure | 34 | 0 |

- `langage-clair.py` `mesure`, `glossaire`, `structure` : verts, 0 terme à éviter, 18 sous-sections, 197 marqueurs distincts.
- Manuel construit hors du dépôt (`make user`) : aucune référence indéfinie ; pages du chapitre regardées.
- `textes_coherents`, premier passage : 79 réussis, 2 rouges, dus à ce chapitre (comptes 3010 et suivants absents des plans livrés ; phrase
  « Kesh fournit trois plans comptables » attendue). Texte corrigé. Le second passage n'a jamais eu de place mem-guard ;
  il est remplacé par celui du lot de la passe 1.
- `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry` : verts (51 réussis).
- `kesh-db --lib le_manuel` : **rouge hérité de la base**. La ligne « \textbf{Taux TVA} » attendue par `vat_rates.rs:1140` manque déjà à
  `39aa31c1f` ; elle est sortie avec `dfef86ce9` (carnet d'adresses). Non corrigé ici ; vert depuis la reprise des chapitres publiés.
- **Passage final** : lot unique du 2026-12-27 sur `785b00a7f` (les deux chapitres) : `kesh-db --lib le_manuel` 1 réussi,
  `textes_coherents` 81, `mcp_matrice_manuel` 2, `configuration_transmise` 35, `audit_route_registry` 14 ; 0 échec.
- Journaux et PDF de recette : `kesh-gate-logs/e77/77-5/`.

## Change Log

- 2026-12-27 : fiche et chapitre écrits (Opus 5.6). Revue à lancer.
- 2026-12-27, passe 1 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 10 LOW ; corrigés en un lot, chaque prémisse relue au code.
  - M1 à M4 : retenus. La désignation d'un parent (`refuse_designated_parent_in_tx`) lit onze comptes, plus le compte de produit d'un article :
    les dix de `DESIGNATED_ACCOUNT_COLUMNS` et le compte de produit des frais de rappel. R023 les nomme tous, R173 ajoute le onzième.
    R118 nomme aussi les rappels et le change, que la page des groupes n'annonce pas.
  - Au-delà du rapport : le compte des frais de rappel est lui aussi contrôlé à l'emploi (R175) et doit être un produit (R177).
  - L1 à L10 : retenus, sauf un point de L7 : « même un enregistrement sans changement » n'est pas repris, car la fiche d'une écriture gelée
    complètement n'offre pas *Modifier* ; le cas ne se présente pas à l'écran.
  - R160 et R165 : établis au code ; R165 nomme désormais les annulations visées.
  - Propagation : l'exemple de `facturation.tex` créait 3200.1 comme **sous-compte** de 3200 et créditait ensuite 3200, devenu non postable ;
    « à côté du 3200 ».
- 2026-12-27, passe 2 (Opus, ciblée) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW ; tous retenus, prémisses relues au code, corrigés en un lot.
  - Règles jamais contrôlées en revue, relues au code : R002, R005, R008, R010, R011, R014, R015, R049, R074, R103, R108, R132, R134, R135,
    R141, R1244 à R1259, R1733. Toutes conformes ; deux précisées : R1257 (niveaux suivants) et R1258 (un numéro aussi).
  - Preuves : `account-options.ts:216` (R002) ; `accounts/+page.svelte:735-757, 868-880, 898-905` (R005, R1245, R1246, R1733) ;
    `pdf/plan.rs:100-185` et `pdf.rs:56, 657` (R008, R1247 à R1254) ; `csv.rs:1248-1275` et `kesh-core/src/csv.rs:34` (R1255 à R1258) ;
    `routes/accounts.rs:612-655` et `reports.rs:1192` (R1259) ; `entities/account.rs:633` (R010 : la modification ne porte pas de numéro) ;
    `accounts.rs:318-470` (R011), `:2068` (R108), `:2366-2480` (R132, R134), `:2734` (R134) ; `AccountVatDefaultField.svelte:44` (R074) ;
    `routes/accounts.rs:851` (R103) ; `company_invoice_settings.rs:446-505` et `settings/invoicing/+page.svelte:222` (R141).
- 2026-12-27, passe 3 (Sonnet, ciblée) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW ; corrigés en un lot.
  - P3-M1 : retenu, sans reprendre le texte proposé, qui énumérait encore deux cas. L'inventaire des routes montre qu'aucun justificatif ne dépend d'un
    gel : R180 le dit une fois, R158 ne cite plus les justificatifs, R159 perd son exception.
  - P3-L1 : deux lignes de plus à la liste des sous-comptes. P3-L2 : « doit avoir » au lieu de « gardent ».
- 2026-12-27, passe 4 (Opus, ciblée) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, sur la fiche seule : deux lignes « par contrecoup » au tableau des
  justificatifs.
- **Revue terminée.** Findings par passe (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/4/10 (Sonnet), 0/0/3/5 (Opus), 0/0/1/2 (Sonnet), 0/0/0/1 (Opus). Statut
  `done` au vert du lot de tests.
- 2026-12-27 : lot de tests vert, statut `done`.
