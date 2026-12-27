# Story 80-5b : le PDF réuni des loyers du mois, serveur

Status: done (close le 2026-12-27)

*Née le 2026-12-26 de la coupe de l'ancienne 80-5b, « les loyers du mois, écran et PDF », décidée par le Project Lead le
même jour. L'écran est à la **80-5c** (`80-5c-loyers-du-mois-ecran.md`), qui garde l'historique entier et le tableau des
anciens numéros. Aucune règle ne change. Sources : le fichier d'epic (§ 80-5b), les contrats des fiches 80-5a et 80-5a-bis,
le code relu à `3caae68d2`. Le serveur des 80-5a et 80-5a-bis n'est pas livré : ses noms se recontrôlent au T0.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au tag).
Branche : `story/80-5b-pdf-du-mois-serveur`, partie de `epic/80-baux-loyers` après la 80-5a-bis. **Aucune migration, aucun
écran.** Dépend de : 80-5a-bis (donc 80-5a). Bloque : 80-5c. Elle se mène sans attendre la 80-4c-bis ni la 80-6.

## Ce qui est déjà décidé

Les numéros sont ceux d'avant la coupe ; les autres décisions sont à la 80-5c.

- **D3 — Le PDF du lot tient en un fichier, avec toutes les factures imprimables** (Project Lead, 2026-12-26 ; remplace le
  « tout ou refus » de la première rédaction). Celles qui ne s'impriment pas sont écartées et nommées à l'écran, avec
  leur cause ; l'utilisateur ne peut pas croire complet un fichier qui ne l'est pas ; un fichier vide ne se produit pas.
  La facture d'un bail à ordre permanent n'y est pas, et l'écran le dit.
- **D6 — Un PDF émis est figé** (`issued_invoice_pdf`) : le lot assemble les documents émis, il ne les rend pas une
  seconde fois.
- **D9 — Une facture n'appartient qu'à un mois : celui où sa période commence.** C'est ce mois, et lui seul, qui la
  compte, la valide et l'imprime. Ailleurs, elle se voit pour information. *Motif : une facture trimestrielle imprimée
  trois fois peut être payée trois fois.*

## Story

En tant que petit bailleur,
je veux que Kesh réunisse en un fichier les factures de loyer validées d'un mois, et dise lesquelles n'y sont pas,
afin de les imprimer d'un coup sans en oublier une.

## État des lieux (relu au code le 2026-12-26)

- **État du mois** : `GET /api/v1/leases/invoices?month=` (80-5a-bis, AC-1), dont la lecture en base se réemploie.
- **PDF d'une facture** — `crates/kesh-api/src/routes/issued_invoice_pdf.rs`, `get_or_freeze` : seul chemin vers le
  document émis, il le fige au premier appel, **quel que soit le rôle**. `invoice_pdf.rs`, `get_invoice_pdf` :
  `GET /api/v1/invoices/{id}/pdf`. `invoice_pdf_service.rs` : `adresse_complete`, `refus_pdf`.
  Une facture qui ne se rend pas donne `400 INVOICE_NOT_PDF_READY`, dont la **cause n'est que dans le message**, ou un
  autre `400` ; un fichier figé perdu, `410` (`InvoicePdfGone`) ; un fichier figé altéré, une erreur interne (`500`),
  alors que le refigeage dit `409 INVOICE_PDF_INTEGRITY` pour le même constat.
- **Erreur → `(code, message, details)`** : `blocker_de` (`routes/fx_revaluation.rs`), dont la 80-5a (AC-11) extrait le
  helper partagé.
- **Aucun assemblage de PDF** n'existe. `lopdf` 0.31.0 est au `Cargo.lock` par `printpdf` 0.7, qui le réexporte.
  `kesh-qrbill` n'emploie `printpdf::lopdf` que pour ses tests (`empreinte.rs`, `analyse_filigrane.rs`, sous la feature
  `test-support`) : l'assemblage en est le **premier emploi en production**. Aucun paquet neuf.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-api`, `kesh-qrbill`, `kesh-i18n`. `kesh-db` ne doit pas s'y ajouter : le PDF du mois réemploie la lecture
de l'état du mois que la 80-5a-bis livre, bail archivé et ordre permanent compris, sans requête neuve.

## Critères d'acceptation

Les noms de codes, de routes et de fonctions sont des propositions ; un nom changé se change partout. **AC-1 à AC-3 sont le
contrat que la 80-5c emploie** : il ne s'écrit qu'ici.

1. **AC-1 — Deux lectures, une seule fonction.** `documents_du_mois(ctx, mois)` prend les factures de loyer **validées**
   dont la période **commence** ce mois-là (D9), par identifiant croissant, et sépare les imprimables des absentes. Elle
   traite un document à la fois : le sommaire **ne garde pas** les octets. Deux
   routes l'appellent, aux mêmes rôles et aux mêmes clés que `GET /api/v1/invoices/{id}/pdf` :
   - `GET /api/v1/leases/invoices/pdf/contents?month=AAAA-MM`, le **sommaire** : `{ month, complete, printable:
     [{ invoiceId, invoiceNumber }], absent: [{ invoiceId, invoiceNumber, leaseId, reason, errorCode, message }] }`.
     `reason` : `standingOrder` (`errorCode` et `message` nuls) ou `notPrintable`. `complete` est faux dès qu'une
     absente est `notPrintable` ;
   - `GET /api/v1/leases/invoices/pdf?month=AAAA-MM`, le **fichier** : `application/pdf`, assemblage des documents
     imprimables. Il se nomme `loyers-AAAA-MM.pdf`, ou **`loyers-AAAA-MM-incomplet.pdf`** si `complete` est faux.

   Chaque document vient de `get_or_freeze(…, Usage::Download)` : le premier appel fige donc ceux qui ne le sont pas,
   comme un téléchargement ordinaire, et le second relit les mêmes octets. Le fichier assemblé n'est ni stocké ni figé :
   c'est une copie d'impression.

   **Le mois** a les bornes de l'état du mois (80-5a-bis, AC-1 ; 80-5a, AC-9), jugées avant toute lecture : illisible,
   `400` ; hors de `ANNEE_MIN`-01 au mois suivant, `400 LEASE_MONTH_NOT_ALLOWED`, `details { month, lastMonth }`.
2. **AC-2 — Absentes.** La facture d'un bail à ordre permanent, sans la rendre. Et toute facture que `get_or_freeze`
   refuse pour une cause **qui lui est propre**. *Le partage* : toute erreur **4xx** (adresse incomplète, caractère
   refusé par la QR-facture, compte bancaire absent, trop de lignes, fichier figé perdu, facture annulée, dévalidée ou
   changée entre-temps… ; mais une facture annulée **après** l'émission de son PDF se sert telle qu'émise : Dev Notes),
   plus deux erreurs que la route d'une facture rend en 5xx : le fichier figé **altéré**
   (`INVOICE_PDF_INTEGRITY` ; le module expose cette cause au lot, sans changer la réponse de cette route) et
   `PDF_GENERATION_FAILED`. Toute **autre 5xx** est globale : ni sommaire ni fichier. Le code et le **message**
   viennent du helper de la 80-5a (AC-11). Aucune règle d'adresse ne s'ajoute : une facture dont le PDF est déjà figé
   s'imprime quelle que soit l'adresse d'aujourd'hui.
3. **AC-3 — Deux refus propres au PDF**, outre celui du mois (AC-1). *Aucune facture imprimable* : le sommaire répond quand même, avec ses absentes ; la route du
   fichier répond `409 LEASE_BATCH_PDF_EMPTY`, jamais un fichier vide. *Plus de 500 factures* validées du mois, sans
   compter les ordres permanents, qui ne se rendent pas : `400 LEASE_BATCH_PDF_TOO_LARGE` aux deux routes, avant tout
   rendu, pour protéger la mémoire.
4. **AC-4 — L'assemblage** : `kesh-qrbill`, module `assemblage`, `assembler(&[Vec<u8>]) -> Result<Vec<u8>,
   QrBillError>`, fonction pure par `printpdf::lopdf`. Toutes les pages, dans l'ordre, format A4 gardé ; le contenu de
   chaque page est **inchangé**, bulletin compris ; un seul document rend ses propres octets. Un document illisible :
   erreur, jamais une page de moins. L'appel tourne hors du fil asynchrone (`spawn_blocking`). Un assemblage en échec
   (`QrBillError::PdfGeneration`) rend `500 PDF_GENERATION_FAILED` sur la route du fichier, et aucun fichier : à ce stade,
   l'erreur n'est plus propre à une facture (AC-2), elle est globale.
5. **AC-5 — Registre et guide** : le registre des routes ne balaie pas les `GET` ; les deux routes, qui écrivent au
   premier rendu, se nomment donc à côté de `GET /invoices/{id}/pdf` dans ses commentaires d'angle mort
   (`audit_route_registry.rs`, point (v) et commentaire de `invoice_pdf::get_invoice_pdf`), et le compte du registre ne
   change pas. `docs/api-external.md` : les deux routes, leurs refus,
   celui du mois hors bornes et ses `details` compris, l'échec de l'assemblage (`500`), les absentes et leurs raisons ; que **le sommaire
   fige déjà** les PDF, bien qu'il ne rende que du JSON ; un client **lit le sommaire avant le fichier**, qui ne porte
   que les factures imprimables et dont le nom dit s'il est incomplet.
6. **AC-6 — Textes** : les deux refus de l'AC-3, quatre locales, aucune chaîne en dur ; contrôle par `textes_coherents.rs`.
7. **AC-7 — Manuel d'administration** : tâche T4. Les règles que l'utilisateur voit s'écrivent à la 80-5c, avec l'écran.

## Textes (fr-CH, de-CH, it-CH, en-CH)

**PDF, serveur** (`error-lease-batch-pdf-*`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `empty` | Aucune facture de loyer à imprimer pour ce mois. | Keine Mietzinsrechnung zum Drucken für diesen Monat. | Nessuna fattura di pigione da stampare per questo mese. | No rent invoice to print for this month. |
| `too-large` | Le PDF du mois porte au plus 500 factures : téléchargez chaque facture depuis sa fiche. | Das PDF des Monats enthält höchstens 500 Rechnungen: Laden Sie jede Rechnung auf ihrer Seite herunter. | Il PDF del mese contiene al massimo 500 fatture: scaricate ogni fattura dalla sua scheda. | The PDF of the month holds at most 500 invoices: download each invoice from its own page. |

## Tests et mutations

Tests rouges d'abord.

- **`kesh-qrbill`**, `assemblage` : `assemble_trois_documents_dans_l_ordre` (pages comptées, texte de chacune) ;
  `contenu_de_chaque_page_inchange` (flux de contenu comparé à l'original, polices et images résolues) ;
  `facture_de_plusieurs_pages` ; `un_seul_document_rend_ses_octets` ; `document_illisible_refuse`.
- **`kesh-api`**, `tests/lease_invoices_pdf_e2e.rs` : `pdf_du_mois_assemble_les_validees` ;
  `trimestre_imprime_une_seule_fois` (janvier à mars : présent en janvier, absent du sommaire et du fichier de février
  et de mars) ; `plus_de_500_factures_refusees` (borne jugée par une fonction pure, 500 et 501, appelée avant tout
  rendu ; les ordres permanents n'y comptent pas) ; `brouillon_et_annulee_absents` ; `ordre_permanent_absent` (et
  `complete` reste vrai) ; `adresse_incomplete_absente` ; `adresse_effacee_apres_emission_presente` ;
  `une_facture_non_imprimable_ecartee_et_nommee` (caractère refusé : les autres sont au fichier, l'absente au sommaire
  avec son message) ; `fichier_fige_perdu_ou_altere_ecarte` ; `sommaire_et_fichier_concordent` (les numéros lus dans le
  texte du PDF sont exactement ceux de `printable`) ; `le_nom_du_fichier_dit_incomplet` ;
  `toutes_non_imprimables_aucun_fichier` ; `aucune_facture_a_imprimer` ; `generation_en_echec_ecarte_la_facture` et
  `panne_de_lecture_reste_globale` (le partage de l'AC-2, sur sa fonction pure) ;
  `octets_figes_inchanges_apres_le_lot`
  (empreintes avant et après) ; `autre_societe_absente` ; droits, clé de lecture, mois hors bornes.
- **`kesh-api`**, module de la route du fichier, là où l'erreur d'`assembler` se traduit (par `map_qrbill_error`,
  `invoice_pdf_service.rs`) : `assemblage_en_echec_rend_500`. Des octets illisibles y rendent `500
  PDF_GENERATION_FAILED`, sans fichier ; la facture n'est pas rangée parmi les absentes.

**Mutations obligatoires**, bornées à ce qui touche l'argent, l'isolation des sociétés et le figement des PDF (appliquer,
constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | exclusion de l'ordre permanent retirée | `ordre_permanent_absent` |
| M2 | exclusion de l'adresse appliquée aussi à un PDF figé | `adresse_effacee_apres_emission_presente` |
| M3 | PDF rendu de nouveau au lieu de `get_or_freeze` | `octets_figes_inchanges_apres_le_lot`, avec un contact renommé après l'émission |
| M4 | ordre des documents inversé | `assemble_trois_documents_dans_l_ordre` |
| M5 | filtre de société retiré | `autre_societe_absente` |
| M6 | une facture non imprimable rend l'erreur globale | `une_facture_non_imprimable_ecartee_et_nommee` |
| M7 | fichier altéré laissé en erreur globale | `fichier_fige_perdu_ou_altere_ecarte` |
| M8 | « commence » changé en « couvre » dans `documents_du_mois` | `trimestre_imprime_une_seule_fois` |
| M9 | `PDF_GENERATION_FAILED` laissé en erreur globale | `generation_en_echec_ecarte_la_facture` |

## Tâches

- [x] **T0 — Départ** : relire les 80-5a et 80-5a-bis **livrées**, en particulier le helper d'erreur et la lecture de l'état
  du mois ; mesurer la taille d'un PDF émis et celle d'un lot de cinquante, à consigner.
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Assemblage** dans `kesh-qrbill` (AC-4) ; commit.
- [x] **T3 — Sommaire et fichier du PDF** (AC-1 à AC-3), registre et guide de l'API (AC-5) ; commit.
- [x] **T4 — Textes et manuel d'administration** (AC-6, AC-7 ; `.tex` seulement) : `mise-a-jour-de-kesh.tex`, § « Passer à la
  0.31.0 » (les deux routes `GET`, qui figent des PDF) ; commit.
- [x] **T5 — Recette du fichier** et les 9 mutations : trois factures dont une de deux pages, imprimées en PDF, bulletins
  comparés à ceux des PDF séparés ; données inventées, captures hors du dépôt (`kesh-gate-logs/`) ; commit.
- [x] **T6 — Gates** : base remise à zéro, gate complet, contrôles du frontend, E2E complet au dernier commit de code ;
  Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Pourquoi un sommaire, puis le fichier.** Un corps `application/pdf` ne porte pas la liste des absentes. *Écartés* : un
  en-tête HTTP (taille bornée par les mandataires) ; un JSON qui porterait le PDF en base64 (un tiers de plus en mémoire,
  jusqu'à 500 factures) ; une page de garde dans le fichier (elle s'imprimerait avec les factures) ; un nouveau rendu de
  toutes les factures (contredit D6). Le premier appel rend et fige, le second assemble : rien ne se rend deux fois.
- **Entre les deux lectures**, une seconde : une facture validée, corrigée ou annulée dans l'intervalle ferait différer le
  fichier de la liste. De même, une facture annulée après la lecture de la liste, mais dont le PDF est déjà émis,
  s'imprimerait encore. Cas rares, écrits et non codés ; le nom du fichier, lui, est jugé au moment où il se fait.
- **Le `GET` écrit** au premier rendu : c'est déjà le cas de la facture seule (arbitrage 8 de la 25-6-b). Un figement
  interrompu à mi-lot est sans conséquence, la relance adopte les documents figés.
- **Les assertions sur le PDF** se font sur les flux de contenu, non sur l'image : la recette compare les bulletins à
  l'œil.
- **Mémoire et durée** : 500 documents d'une centaine de kilo-octets au plus tiennent en mémoire ; la mesure du T0 le
  confirme. Le premier sommaire fige, donc écrit : la configuration de serveur frontal donnée au manuel coupe à 300 s. La
  relance adopte ce qui est déjà figé.
- **Angles morts assumés** (revue de code, passe 1). *Mémoire* : la borne de 500 factures vaut par requête, non entre
  requêtes ; plusieurs lots demandés en même temps s'additionnent (environ 110 Mo au plus haut pour 500, mesurés). *Recto
  verso* : les factures se suivent sans page blanche ; imprimée des deux côtés, la première page d'une facture peut sortir
  au dos de la précédente. L'écran et le manuel utilisateur disent d'imprimer en recto (80-5c) ; insérer une page
  blanche serait une décision du Project Lead, à qui l'orchestrateur la soumet.
- **Périmètre exclu** : tout écran, et ce qu'il dit des absentes (80-5c) ; envoi par e-mail ; courriers ; filigrane ou page
  de garde.
- **Recoupements** : `kesh-qrbill` avec la story de #2218 ; `audit_route_registry.rs` et `docs/api-external.md` avec les 80-5a
  et 80-5a-bis ; catalogues avec tout epic d'écran.

## Questions au Project Lead

**Tranchées par lui le 2026-12-26** : le PDF porte toutes les factures imprimables, les autres sont écartées et nommées
(D3) ; la fiche se coupe en deux, serveur puis écran. Aucune question ouverte.

## Notes de version

- **Guide de l'API** : routes `GET /api/v1/leases/invoices/pdf` et `GET /api/v1/leases/invoices/pdf/contents` (ajout). La
  phrase pour l'utilisateur est à la 80-5c.

## Change Log

- 2026-12-26 — **Née de la coupe** de la fiche « les loyers du mois, écran et PDF », décidée par le Project Lead. Le tableau
  des anciens numéros et l'historique des passes sont au Change Log de la 80-5c. **Aucune règle ne change.** Findings déjà
  remédiés que cette fiche porte : passe 1 (Opus 5.6), B4 à B9 pour leur part du serveur ; passe 2 (Fable 5.2), C10
  (`lopdf`), C12 (le sommaire fige), C13 (borne de 500), C15 (facture annulée au PDF déjà émis). Trois modules,
  7 critères, 7 tâches (T0 à T6), 9 mutations, aucune question ouverte.

- 2026-12-26 — **Validation après la coupe** (complète, avec la 80-5c ; contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`). Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2 (B1, B2), prémisses relues au
  code, corrigés en texte seul. **B1** : bornes et refus du mois écrits à l'AC-1 et au guide (AC-5) ; un test les exigeait
  déjà. **B2** : un assemblage en échec rend `500 PDF_GENERATION_FAILED`, aucun fichier (AC-4, AC-5). Tendance de la fiche
  entière avant la coupe : 1 MEDIUM et 12 LOW, puis 2 et 13, puis 2 et 7 ; ici, 0 et 2, aucun recyclage. **Validation
  terminée** : aucun finding au-dessus de LOW. Compte inchangé : trois modules, 7 critères, 7 tâches, 9 mutations.

- 2026-12-26 — **Passe ciblée** sur `94bea2fef` (avec la 80-5c ; Sonnet ; rapport hors dépôt, `kesh-gate-logs/e80/`) :
  0/0/0/1. **L7** corrigé : un test unitaire de l'échec d'assemblage côté route (`assemblage_en_echec_rend_500`). Aucune
  règle ne change ; la fiche reste prête. Compte inchangé.

- 2026-12-26 — **Seconde passe ciblée**, sur `a1d51529d` (avec la 80-5c ; Haiku ; même dossier de rapports) : 0/0/0/1.
  **L-e** corrigé : le test de l'assemblage en échec est situé dans `kesh-api`, où l'erreur se traduit. Texte seul,
  contrôlé au grep ; la fiche reste prête. Compte inchangé.

- 2026-12-27 — **Développée** (Opus 5.6). Aucune règle ne change ; écarts et gates au Dev Agent Record.

- 2026-12-27 — **Revue de code terminée en une passe** : passe 1, complète (contexte frais, Sonnet 5.6), sur `c29cc9fdb`,
  0/0/0/3 ; rapport hors dépôt, `kesh-gate-logs/e80/`. **L1** (recto verso) et **L3** (mémoire entre requêtes) : angles
  morts écrits aux Dev Notes, « Imprimez en recto » ajouté à la 80-5c. **L2** (attributs hérités non éprouvés) : un test
  neuf, vu rouge par mutation. Aucun code de production ne change depuis la passe, donc aucune passe de plus. *Joué après
  la passe* : `fmt`, `clippy --workspace --all-targets`, `assemblage` (9), `lease_invoices_pdf_e2e` (19), les cinq tests
  unitaires du module de la route, mutations M6, M7, M9 et H. *Reste* : gate complet, contrôles du frontend et E2E
  complet, communs au lot des loyers.

- 2026-12-27 — **Réunion des loyers** : `story/80-lot-loyers` (`9a75ba4cf` : 80-4c, 80-4c-bis, 80-6, 80-5a, 80-5a-bis, 116-5,
  116-6) fusionnée ici (`c9837f7df`). Aucun code du PDF ne change : la 116-5 n'y touche que des commentaires et des tests. *Joué
  sur la fusion* : `fmt`, `clippy --workspace --all-targets`, 6936 tests ciblés (6936 verts ; `kesh-db` entier compris),
  contrôles du frontend et 11333 tests Vitest. *Reste* : gate complet et E2E complet.
- 2026-12-27 — **clôture** : gate complet et E2E complet verts, communs à la réunion des loyers : `gate-ci.sh` 10 364 passés, 0 échec, 43 ignorés sur `c9837f7df` ; E2E 926 passés, 28 ignorés, 7 échecs, tous de la KF-029, sur `7e04451b4` (la fiche de la 80-5b seule les sépare).

## Dev Agent Record

### Agent Model Used

Opus 5.6 (`claude-opus-5-6`), 2026-12-27.

### Debug Log References

Hors dépôt, `kesh-gate-logs/s80-5b/` : PDF réuni, PDF séparés, sommaire, images des pages, journaux.

### Completion Notes List

**T0, relu au code livré.** `blocker_de` est devenu `corps_d_erreur` (`errors.rs`) ; `invoice_pdf_service.rs` est sous
`routes/`. L'état du mois ne garde qu'une facture par bail : le PDF part donc de la liste brute, par `baux_et_loyers`,
extraite de `lire_l_etat` et commune aux deux. `uq_invoices_lease_rent` garantit une seule facture de loyer par bail et par
début de période.

**Ce qui est livré.**
- `kesh_qrbill::assembler` : un document neuf où chaque objet atteint depuis une page se recopie sous un identifiant neuf.
  `lopdf` **écarte en silence** un objet illisible : un nombre de pages différent de celui annoncé, ou un objet désigné
  et absent, refuse l'assemblage. Un seul document rend ses propres octets.
- `routes/lease_invoices_pdf.rs` : `documents_du_mois`, seul chemin du sommaire (qui jette les octets) et du fichier (qui les
  garde). Une erreur du client et `PDF_GENERATION_FAILED` n'écartent que leur facture ; toute autre erreur du serveur
  arrête le lot.
- `issued_invoice_pdf::get_or_freeze_for_batch` distingue un PDF altéré (`INVOICE_PDF_INTEGRITY`) d'une panne de lecture ;
  `get_or_freeze` rend toujours `500` pour une facture seule.
- Mise en commun : `PdfContext::new`, `reponse_pdf` (facture, avoir, loyers), montage des tests de loyers dans
  `tests/common/loyers.rs` (assertions de `lease_invoices_e2e.rs` inchangées).

**Écarts à la fiche.**
- La période « commence ce mois » se juge sur le mois de `lease_period_start`, non sur l'égalité avec le 1er : le résultat
  est le même tant que toute période commence un 1er.
- Le manuel d'administration dit aussi, à la portée des clés (`securite.tex`), que ces lectures figent.
- Aucun numéro de règle du manuel employé (R2160 à R2179 libres) : ils ne marquent que le manuel utilisateur, à la 80-5c.

**Mutations** : les neuf jouées, toutes rouges sur leur test, source restaurée et tests repassés au vert. M6, M7 et M9 l'ont
été après la revue de code, avec une dixième hors tableau, **H** : la boucle qui rend à la page ses attributs hérités
(`assemblage.rs`) retirée, `attributs_herites_portes_par_la_page` rougit.

**Recette du fichier** (serveur réel, données inventées, QR-IBAN) : trois factures imprimables, dont une de trois pages, un
ordre permanent et une adresse incomplète. Les cinq pages du fichier réuni sont identiques au pixel (150 ppp) à celles des
PDF séparés ; trois codes QR lus, dans l'ordre, montants et numéros conformes aux factures, trois références distinctes ;
`mutool` et `gs` lisent le fichier sans erreur. Le sommaire nomme les deux absentes, le fichier se dit `-incomplet`.

**Mesures** (binaire de développement) : un PDF émis, 90 à 103 Ko. Cinquante factures : 4,7 Mo ; sommaire 0,7 s au premier
appel, fichier 0,6 s. Cinq cents : 47 Mo ; sommaire 8,3 s, fichier 3,1 s ; mémoire du serveur de 138 à 247 Mo au plus haut.

**Contrôles joués.** Rouge d'abord : 26 des 27 tests neufs rouges (le 27e, `objet_perdu_a_la_lecture_refuse`, attend une
erreur, que le bouchon rendait toujours), `lease_invoices_e2e` vert. Code écrit : 1725 tests ciblés (`kesh-qrbill`,
`kesh-i18n`, unitaires de `kesh-api` et ses binaires touchés), 1724 verts et un rouge de montage
(`aucune_facture_a_imprimer`), corrigé. À la fin : `fmt` et `clippy --workspace --all-targets` verts, `lease_invoices_e2e`
(72), `lease_invoices_pdf_e2e` (19) et `assemblage` (8, puis 9 après la revue) verts. **Restent à l'orchestrateur** : gate complet, contrôles du
frontend, E2E complet (T6). Le manuel n'a pas été composé en PDF.

### File List

- `_bmad-output/implementation-artifacts/80-5b-pdf-du-mois-serveur.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/routes/credit_notes.rs`
- `crates/kesh-api/src/routes/invoice_email.rs`
- `crates/kesh-api/src/routes/invoice_pdf.rs`
- `crates/kesh-api/src/routes/invoice_pdf_service.rs`
- `crates/kesh-api/src/routes/issued_invoice_pdf.rs`
- `crates/kesh-api/src/routes/lease_invoices.rs`
- `crates/kesh-api/src/routes/lease_invoices_pdf.rs`
- `crates/kesh-api/src/routes/mod.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/common/loyers.rs`
- `crates/kesh-api/tests/common/mod.rs`
- `crates/kesh-api/tests/lease_invoices_e2e.rs`
- `crates/kesh-api/tests/lease_invoices_pdf_e2e.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `crates/kesh-qrbill/src/assemblage.rs`
- `crates/kesh-qrbill/src/lib.rs`
- `crates/kesh-qrbill/tests/assemblage.rs`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- `docs/manual/fr/chapitres/administration/securite.tex`
