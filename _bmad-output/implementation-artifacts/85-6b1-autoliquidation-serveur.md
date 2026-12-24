# Story 85-6b1 : Mention d'autoliquidation — serveur, migration et rendu

Status: done

Epic 85 « Les documents codés » (TVA-5). Première moitié de la story 85-6b, **découpée le 2026-12-16** en 85-6b1 (serveur,
migration, rendu : cette fiche) et 85-6b2 (écran : `85-6b2-autoliquidation-ecran.md`), selon la règle de splitting
préventif (la story d'origine touchait plus de cinq modules). Chaque AC et chaque tâche de la fiche d'origine portait
[S] ou [E] : les [S] forment cette fiche, les [E] la suivante. Les AC sont renumérotés ici, l'ancien numéro de
l'ancienne fiche `85-6b-mention-autoliquidation.md` restant entre parenthèses.

Story ajoutée le 2026-12-16 (décision du décideur TVA : options (a) **et** (b) de la recherche du coordinateur sur
l'autoliquidation, `recherche-autoliquidation.md`, dossier de travail de l'epic, hors dépôt). **Seconde migration de
l'epic** (non breaking, après `20261216000001`, la migration de 85-2) : **migration : oui**. Dépend de **85-6**, qui a retiré le
déclenchement automatique de la mention (revue de code P1 de 85-6, M-2) et renvoyé Q-6-1 à cette recherche. **85-6b2
dépend de cette fiche.**

## Story

En tant que **comptable d'une société suisse qui facture des services à des entreprises de l'Union européenne**,
je veux **que Kesh me propose, facture par facture, la mention « autoliquidation par le preneur » quand une ligne porte
le code des services à un assujetti de l'UE et que le client est dans l'UE (ou à Monaco, Q-6b1-1) avec un numéro TVA, que je puisse cocher ou
décocher cette case dans les deux sens, et que la facture et ses avoirs l'impriment dans leur langue si et seulement
si elle est cochée**,
afin que **la facture remise au client respecte le droit de facturation de son État (art. 226 point 11 bis de la
directive 2006/112/CE) sans que Kesh affirme une autoliquidation que je n'ai pas confirmée, ni que je l'écrive à la
main**.

Cette fiche livre ce que le **serveur** en fait : l'attribut du code, le code dédié, la colonne de la facture, la règle
de proposition (fonction pure et vecteurs communs), le gel à la validation, l'avoir, les avertissements, l'API, les
exports, la sauvegarde, le rendu du PDF, le manuel et `docs/api-external.md` pour ce qui relève du serveur. La saisie
à l'écran est l'objet de 85-6b2.

## Contexte

### Le droit, en bref (recherche du coordinateur, § 0, § 6, § 7, § 8)

- Le droit suisse **n'exige aucune mention** ; il interdit seulement de faire figurer la TVA suisse (art. 27 al. 2
  LTVA). L'obligation vient de l'État où la prestation est imposable, et elle **s'applique à un fournisseur suisse**
  (art. 219 bis de la directive ; § 13b Abs. 2 Nr. 1 et § 14a Abs. 5 UStG). Elle vaut pour un fournisseur établi hors
  de l'UE **qu'il soit ou non inscrit au registre suisse** : la directive vise tout assujetti au sens de son art. 9.
- **Un seul cas se déduit sûrement** : un **service** (biens immatériels et logiciels compris) relevant de la règle
  générale (art. 44), à un client **assujetti établi dans l'UE** → autoliquidation **obligatoire** (art. 196) et
  mention (art. 226 point 11 bis). Tous les autres cas (vente DDP au chiffre 220 vers la France ou l'Italie, montage,
  biens déjà dans l'UE, services liés à un immeuble ou à une manifestation…) dépendent d'une **option nationale**
  (art. 194) : ils restent **un choix de l'utilisateur**.
- Le chiffre 221 réunit au moins cinq familles, dont une seule appelle à coup sûr la mention ; la vente DDP, au
  chiffre 220, peut l'appeler aussi. D'où la décision : **(a)** un code dédié porte un **attribut** « autoliquidation
  par le preneur », seul à **proposer** la case ; **(b)** une **case par facture**, proposée, modifiable dans les deux
  sens, **figée à la validation**.
- Textes de la mention (art. 226 point 11 bis, versions officielles relevées par la recherche, § 8) : français
  « Autoliquidation », allemand « Steuerschuldnerschaft des Leistungsempfängers », italien « inversione contabile »,
  anglais « Reverse charge ». La mention dans la langue de la facture suffit (art. 248 bis).
- Horizon (note de TVA internationale § 1.3, hors périmètre) : à partir du 1.7.2028, le nouvel art. 194 rend
  l'autoliquidation obligatoire chaque fois qu'un fournisseur non identifié dans l'État y livre à un client identifié,
  **biens compris**. La case couvre ces cas à la main ; étendre la proposition sera une autre story (Q-6b-4).
- Place dans la conception (`tva-internationale.md` § 7, validation P3) : le code de la ligne reste la
  **classification suisse** (221) ; la composante étrangère (juridiction du client, montant nul pour le vendeur,
  mention) ira plus tard dans une table de composantes, non breaking. L'attribut et la case de cette fiche n'en
  préjugent pas : ils ne portent que la **mention** et ne touchent ni le code de la ligne, ni le décompte.

### Ce que le code est, lu pour cette fiche (worktree de l'epic, branche `story/85-6-factures-avoirs-imprimes` pour 85-6)

- **Codes TVA** : table `vat_codes` (`20261203000001_vat_codes.sql`, l. 39-78 : `kind`, `form_box`, `rate_category`,
  méthodes, part déductible ; les règles de `form_box` et `rate_category` vivent dans `kesh-core`, non en base —
  commentaire l. 19-21). Entité `VatCode` (`crates/kesh-db/src/entities/vat_code.rs:28`), champs à écrire
  `VatCodeFields` (`:97`). Règle `valider_code` (`crates/kesh-core/src/accounting/vat_codes.rs:332`), refus
  `VatCodeRuleError` (`:249`) dont chaque variante nomme son champ (`champ()`, `:287`) ; `VatCodeRules` (`:233`,
  sept constructions dans le dépôt : `grep -rn "VatCodeRules {" crates` — `vat_codes.rs` de `kesh-core` et de
  `kesh-api`, `tests/textes_coherents.rs`). Le jeu suisse `JEU_SUISSE` (`:453`, **trente** codes depuis `SANSIP`,
  test `jeu_suisse_trente_codes_valides_et_uniques`, `:1159-1160`), constructeur `const fn c(…)` (`:421`).
  Installation : `install_swiss_set_in_tx` (`crates/kesh-db/src/repositories/vat_codes.rs:573`), qui **ajoute les
  codes absents** et ne modifie aucun code existant ; appelée par la mise en place (`onboarding.rs:1209`), la
  démonstration (`kesh-seed/src/lib.rs:435`) et `POST /api/v1/vat-codes/swiss-set` (`routes/vat_codes.rs:987`).
  Précédent : `SANSIP` (85-7a, registre C-0-17) entré au jeu **sans migration**, reconnu par ses attributs
  (`est_sans_impot_prealable`, `vat_lines_documents.rs:315`), jamais par son nom.
- **API des codes** : `VatCodeBody` (`routes/vat_codes.rs:196`), `VatCodeResponse` (`:122`, `build` `:152`), analyse
  `analyser` (`:272`, refus de règle levé au `POST`, différé au `PUT` — `Regles`, `:259`), désactivation seule
  `ne_fait_que_desactiver` (`:408`), instantané d'audit `snapshot` (`:499`). Export CSV `serialize_vat_codes_csv`
  (`crates/kesh-api/src/exports/csv_tables.rs:1031`).
- **Code lu par les documents** : `CodeLu` (`crates/kesh-core/src/accounting/vat_lines.rs:125`), construit par
  `vat_lines::code_lu` (`crates/kesh-db/src/repositories/vat_lines.rs:54`) — seule conversion `VatCode → CodeLu`.
- **Factures** : colonnes de `Invoice` dans **une seule liste**, la macro `invoice_columns!`
  (`crates/kesh-db/src/repositories/invoices.rs:91-99`) ; `NewInvoice` (`entities/invoice.rs:160`), `InvoiceUpdate`
  (`:193`) ; comparateur no-op `is_no_op_change` (`invoices.rs:1357`) ; instantané d'audit `invoice_snapshot_json`
  (`:114`, `supplyCountry`, `customerVatNumber` l. 163-164). **Gel à la validation** (85-4a, AC-12) : dans
  `validate_invoice`, le contact est relu dans la transaction (`SELECT name, address_country, vat_number FROM
  contacts`, `invoices.rs:2933-2953`), puis un **seul** `UPDATE` pose statut, numéro, écriture, arrondi,
  `supply_country` et `customer_vat_number` (`:3090-3103`) ; avertissements des valeurs figées
  `avertissements_pays_figes` (`:3065-3080`). **Dévalidation** : un seul `UPDATE` qui remet à `NULL` les colonnes
  figées (`:2014-2018`) ; refusée si la facture a un règlement ou un **avoir** (`invoices.rs`, `unvalidate`, étapes
  (1) et (2), l. ~1906-1935) — une facture créditée ne change donc plus.
- **Brouillon** : routes `create_invoice` (`crates/kesh-api/src/routes/invoices.rs:989`), `update_invoice`
  (`:1123`), `get_invoice` (`:965`, par le service partagé `services::factures::detail`) ; requêtes
  `CreateInvoiceRequest` (`:138`), `UpdateInvoiceRequest` (`:155`) ; réponse `InvoiceResponse` (`:324`,
  `supplyCountry`/`customerVatNumber` `:376-377`, `warnings` `:381`, `with_write_result` `:430`) ; préparation des
  lignes `preparer_brouillon` (`crates/kesh-db/src/repositories/sale_documents_vat.rs:247`), qui reçoit le client du
  moment (`ClientDuDocument { pays, numero_tva }`, `:219` ; route `preparer_les_lignes`, `invoices.rs:1103`) et rend
  `BrouillonPrepare { lignes, sources, avertissements }` (`:227`). Avertissements JSON `{ code, line?, details }`
  (précédent : `avertissement_pays`, `:149`).
- **Territoire** : `TERRITOIRE_SUISSE` (`crates/kesh-core/src/accounting/vat_lines_documents.rs:262`) ; constantes
  de chiffre `CHIFFRE_EXONEREES`, `CHIFFRE_A_L_ETRANGER` (`vat_form.rs`, lues par `avertissement_pays`, `:288-310`).
- **Rendu (85-6, branche en remédiation)** : `crates/kesh-core/src/accounting/mentions_tva.rs` — `MentionTva`
  (`Autoliquidation` déclarée entre `ALetranger` et `ProcedureDeDeclaration`, **jamais déclenchée** depuis la revue
  P1 M-2), `ETATS_DE_L_UE` (vingt-sept codes ISO alpha-2, `GR` non `EL`, datée au 2026-12-10), `CodeDeMention {
  genre, chiffre }`, `mentions_du_document(codes, assujetti)` ; test `l_autoliquidation_n_est_jamais_declenchee`.
  Assemblage : `crates/kesh-api/src/routes/invoice_pdf_service.rs` — `code_de_mention` (`:84`), `codes_de_mention`
  (`:94`), `TvaDuDocument::lire(pool, company_id, date, codes, pays, numero_client)` (`:136`),
  `mentions_du_controle(codes)` (`:166`), `controler_la_capacite_du_pdf(lignes, regle, arrondi, mentions,
  conditions, bundle)` (`:236`) ; rendu de la facture et du rappel (`:454`), de l'avoir
  (`routes/credit_notes.rs:389`, pays et numéro **de la facture d'origine**), contrôle de la validation
  (`routes/invoices.rs:1245-1262`). Dessin `lignes_de_mentions` (`crates/kesh-qrbill/src/pdf.rs:1388`, mentions en
  7,5 pt, pas de 3,5 mm, C-6-22). Texte au catalogue `invoice-pdf-mention-reverse-charge`
  (`kesh-i18n/locales/*/messages.ftl`, fr l. 940 : « Autoliquidation par le destinataire (reverse charge) ») et
  `I18N_KEYS` (`kesh-qrbill/src/types.rs:369`). Manuel : paragraphe « Autoliquidation » (`facturation.tex:706`,
  repère `% R480`) qui dit de l'écrire par une ligne de commentaire en attendant.
- **Sauvegarde** : absences admises `AbsenceAdmise { absence: Absence::Colonne(…), migration }`
  (`crates/kesh-db/src/backup.rs:303-373`, précédent 85-2) ; registre de rejeu `POST_RESTORE_BACKFILLS` /
  `EXEMPT_MIGRATIONS` (`post_restore.rs`, P7 : seulement pour une migration qui écrit des données).
- **Exports** : `serialize_invoices_csv` (`csv_tables.rs`, colonnes 85-2 « en fin de ligne », l. 641-644 et
  676-679 ; en-tête de test l. 2671-2672) ; `serialize_vat_codes_csv` (`:1031-1080`).
- **Vecteurs partagés Rust–TS** : précédent `crates/kesh-core/tests/fixtures/pied-vecteurs.json` (lu par
  `crates/kesh-core/src/accounting/pied_tests.rs:474` et, côté écran, `document-footer.test.ts:38`). Cette fiche écrit le fichier de vecteurs de la
  case ; 85-6b2 le lit.
- **Fixture d'écran des codes** : `frontend/src/lib/features/vat-codes/jeu-suisse.test-helper.ts` (trente codes) suit
  le jeu (AC-2) : seul fichier du frontend que cette fiche touche. Le reste de l'écran est 85-6b2.

## Dérogation à la règle de splitting préventif

Sans objet pour la fiche : la fiche d'origine demandait une dérogation (borne de l'epic, couplage serveur/écran par les vecteurs,
petite partie écran) ; **l'orchestrateur a découpé malgré tout**, le 2026-12-16, selon les étiquettes [S]/[E]. Le
couplage reste tenu par le fichier de vecteurs communs, écrit ici (AC-5) et lu par 85-6b2. ⚠️ L'epic compte ainsi
**douze** stories (85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5, 85-6, 85-6b1, 85-6b2, 85-7a, 85-7b, 85-8), au-delà de la
borne de huit à dix des consignes : décision de l'orchestrateur, écrite au fichier d'epic (« douze depuis le
2026-12-16 », relevé de la validation P2).

## Acceptance Criteria

*(Ancien numéro de la fiche 85-6b entre parenthèses.)*

### (a) L'attribut du code et le code dédié

1. **AC-1 (ancien AC-1) — L'attribut `reverse_charge` d'un code TVA.**
   - Colonne `vat_codes.reverse_charge BOOLEAN NOT NULL DEFAULT FALSE` (migration d'AC-3) ; champ `reverse_charge:
     bool` sur `VatCode`, `VatCodeFields`, `VatCodeRules`, `CodeDuJeu` et `CodeLu` (lu par `vat_lines::code_lu`, seule
     conversion `VatCode → CodeLu`), et sur `CodeDeMention` de 85-6 (`autoliquidation: bool`).
   - **Une seule conversion vers `CodeDeMention`** (validation P1) : `code_de_mention` de 85-6 est `pub(crate)` dans
     `kesh-api` (`invoice_pdf_service.rs:84` de la branche de 85-6), donc hors d'atteinte de `kesh-db`, où la proposition
     se calcule (AC-6, AC-7). La conversion passe dans `kesh-core` : `impl From<&CodeLu> for CodeDeMention` (genre,
     chiffre, attribut) ; `code_de_mention` de `kesh-api` devient `vat_lines::code_lu(c).ok().map(|l|
     CodeDeMention::from(&l))` (`None` pour une base incohérente — genre inconnu comme aujourd'hui, et désormais aussi
     juridiction mal formée ou chiffre hors bornes, que `code_lu` refuse : la mention est omise et journalisée, le
     PDF n'est pas refusé), et `kesh-db` construit ses `CodeDeMention` par le
     même `From`. Aucune autre construction de `CodeDeMention` hors des tests (inventaire, T1).
   - **Règle** (`valider_code`, `kesh-core`) : l'attribut n'est admis que sur un code de genre `sale` **sans catégorie de
     taux** dont le chiffre est **220 ou 221** (`CHIFFRE_EXONEREES`, `CHIFFRE_A_L_ETRANGER` — jamais un nom de code) :
     une vente imposable porte de la TVA suisse, ce qui contredit l'autoliquidation ; 225, 230, 280 n'ont pas de sens
     pour un client de l'UE. Refus neuf `VatCodeRuleError::ReverseChargeNotAllowed`, champ `reverseCharge`, rendu par
     l'API comme les autres refus de règle (`400 VALIDATION_ERROR` dont le message nomme `reverseCharge`), levé au
     `POST` et différé au `PUT` comme eux (une désactivation seule d'un code reste admise, `ne_fait_que_desactiver`
     compare aussi l'attribut).
   - **API** : `reverseCharge` (booléen) dans le corps de `POST` et `PUT /api/v1/vat-codes` et dans `VatCodeResponse`
     (toujours rendu). Absent au `POST` = `false` ; **absent au `PUT` = valeur enregistrée gardée** (C-6b1-3 : un client
     qui ignore le champ — la liste des codes, `settings/vat-codes/+page.svelte:147` et `payloadOf`,
     `vat-codes.api.ts:91`, avant 85-6b2 — ne l'efface pas en silence) ; `null` ou un autre type que booléen :
     `400 VALIDATION_ERROR`, champ `reverseCharge`. L'instantané d'audit du code porte `reverse_charge`
     (entrées existantes `vat_code.*`, aucune action neuve). L'export CSV `vat_codes` ajoute la colonne
     `reverse_charge` **en fin de ligne** (`true`/`false` par `fmt_bool`, comme les autres booléens du fichier —
     `csv_tables.rs:177-178` ; validation P1).
   - **Lecture du corps** (validation P2, précisée en P3) : `VatCodeBody` porte `#[serde(default, deserialize_with =
     "crate::extractors::present_or_null")] reverse_charge: Option<Option<bool>>` — le désérialiseur existant
     (`crates/kesh-api/src/extractors.rs:107`, absent → `None`, `null` → `Some(None)` ; DRY : aucun second
     désérialiseur). **Pas** d'`Option<serde_json::Value>` : serde rend `None` pour un `null` comme pour un absent, ce
     qui ne tiendrait pas AC-1 ; `Option<bool>` seul non plus (comme `active` aujourd'hui). `Some(None)` (`null`) est
     refusé par `analyser`, champ `reverseCharge` ; un autre type (`"oui"`) est refusé par l'extracteur (message
     d'aide qui liste `reverseCharge`). `UpdateVatCodeBody` aplatit `VatCodeBody` (`#[serde(flatten)]`) : les trois
     tests (absent, `null`, `"oui"`) se jouent au `POST` **et** au `PUT`. Au `POST`, absent = `false`. Au `PUT`, l'attribut effectif
     (absent = valeur lue) n'est connu qu'**après** la lecture du code : `valider_code` du `PUT` (règle différée,
     `Regles::Differees`) et `ne_fait_que_desactiver` s'évaluent sur cette valeur effective, jamais sur un `false` posé
     par `analyser` ; le refus d'un `PUT` qui change le genre ou le chiffre d'un code à attribut nomme `reverseCharge`
     (voulu : il faut envoyer `reverseCharge: false`). Les deux chaînes d'aide de `impl_validation_extractor!`
     (`VatCodeBody`, `UpdateVatCodeBody`) listent `reverseCharge`. Tests : `PUT` sans le champ avec changement de genre
     sur `PSETRUE` ; `null` ; `"oui"`.
   - **Constructions de `VatCodeRules`** : les quatre de `crates/kesh-api/tests/textes_coherents.rs` (garde G31,
     l. 5134, 5287, 5321, 5361) posent `reverse_charge: false` ; G31 reste **inchangée et verte** dans cette fiche (ses
     règles se déduisent de `valider_code` avec l'attribut à faux). **Partage du fichier** : 85-6b1 n'y ajoute que
     ce champ ; le miroir de la règle neuve à l'écran (`vat-codes.rules.ts`) et l'extension de G31
     (`regles_du_serveur` qui sonde aussi l'attribut, table de l'écran comparée) sont à **85-6b2** : entre les deux
     stories, la règle n'a pas de miroir d'écran (écart interne à l'epic, même release).
   - **Entre 85-6b1 et 85-6b2** (même release) : l'écran des codes existant n'envoie pas `reverseCharge` ; son `PUT`
     garde l'attribut (ci-dessus). 85-6b2 envoie le champ à chaque `PUT`. Test : `PUT` sans le champ sur `PSETRUE` →
     attribut toujours vrai.
   - Changer l'attribut d'un code ne touche **aucune facture** : il ne sert qu'à la proposition d'un brouillon (AC-5) ;
     la case d'une facture validée est figée (AC-7). D'où : l'attribut se change **même sur un code employé** — le
     test `change_le_sens` du `PUT` (`routes/vat_codes.rs:866-875`, genre, chiffre, catégorie, méthodes →
     `409 VAT_CODE_IN_USE`) **n'est pas** étendu à l'attribut (validation P3) ; test : `PUT` qui pose l'attribut sur un
     code 221 employé → 200.
2. **AC-2 (ancien AC-2) — Le code dédié du jeu suisse.** `JEU_SUISSE` reçoit `PSETRUE` (C-6b-3), **juste après `PSETR`** :
   genre `sale`, chiffre 221, sans catégorie, les trois méthodes (comme `PSETR`), `reverse_charge = true`. **C'est le
   seul code du jeu qui porte l'attribut** ; tous les autres l'ont à `false` (le constructeur `c(…)` le pose à
   `false`, un second constructeur nommé le pose à `true` : aucun appelant n'écrit le booléen à la main). Libellé et
   description aux clés `vat-code-std-psetrue` et `vat-code-std-psetrue-description`, quatre locales : français
   « Services à un assujetti de l'UE (autoliquidation) » / « Services à une entreprise assujettie dans l'Union
   européenne, lieu chez le preneur (art. 44 et 196 de la directive TVA) : propose la mention d'autoliquidation » ;
   la description de `PSETR` devient « Autres prestations fournies à l'étranger (sans mention d'autoliquidation
   proposée) » (libellé inchangé). Le jeu passe de **trente à trente et un codes** : le test du nombre, l'ordre du
   jeu, la couverture des chiffres et la fixture d'écran `jeu-suisse.test-helper.ts` suivent (valeurs `30` et
   « trente » greppées et recomptées). **Fixture** (précédent `SANSIP`, écrit **en dernier** pour garder les
   identifiants 1 à 30 — `SANSIP` porte le 30 — de vingt-six fichiers de test) : `PSETRUE` s'ajoute **en fin** de la liste de la fixture,
   identifiant 31, sans `reverseCharge` (le type `VatCodeResponse` de l'écran ne le porte qu'en 85-6b2, qui l'y
   ajoute avec l'attribut de la fixture) ; le tri « comme le serveur » le range à sa place. **Aucune migration de données** : une société existante reçoit le code en
   relançant l'installation du jeu (`POST /vat-codes/swiss-set`, écran *Codes TVA*), qui ajoute les codes absents
   (rapport `codesInstalled`) ; le manuel le dit. **Étape 0** : relever au code si une version publiée porte déjà le
   jeu (précédent C-0-17) et l'écrire au Dev Agent Record ; si une contrainte de la base refusait le code, la
   correction passe par la migration de cette story, jamais par `20261216000001` (P8). Test : exactement un code du
   jeu porte l'attribut, et il est reconnu par ses attributs (genre, chiffre, attribut), non par son nom.

### (b) La case par facture

3. **AC-3 (ancien AC-3) — La migration** `crates/kesh-db/migrations/20261217000001_invoice_reverse_charge.sql` — **nom
   provisoire**, à revérifier à l'**étape 0** (T0) contre `main` (`git show origin/main:crates/kesh-db/migrations`)
   et contre **toutes** les branches (`git branch -a`, puis `git ls-tree --name-only <branche>
   crates/kesh-db/migrations/` pour chacune), ainsi que les fichiers d'epic qui en réservent un (`20261215000001`
   sur `epic/104-comptabiliser`, `20261216000001` réservé par l'Epic 87, `20261218000001` par l'Epic 86 ; relevé de
   la validation P1 du 2026-12-16 : `20261217000001` n'existe sur aucune branche ni dans aucune fiche) ; le résultat
   s'écrit au Dev Agent Record, et l'horodatage change si un autre l'a pris. Il doit rester **après**
   `20261216000001` (la migration de 85-2) :
   ```sql
   ALTER TABLE vat_codes
       ADD COLUMN reverse_charge BOOLEAN NOT NULL DEFAULT FALSE
           COMMENT 'Autoliquidation par le preneur : propose la case de la facture';
   ALTER TABLE invoices
       ADD COLUMN reverse_charge BOOLEAN NULL
           COMMENT 'Case « autoliquidation par le preneur » : NULL = proposition (brouillon), sinon choix ou valeur figée';
   ```
   - En-tête au patron de `20261216000001` : (a) **non breaking** (P1, P3 : `ADD COLUMN` à défaut ou nullable, aucune
     opération de P3) → `kesh_version_min_required` inchangé, aucun bump Cargo (P2, P2-bis) ; (b) **P7 : DDL seul**,
     aucune ligne écrite, ni registre ni exemption (le détecteur de `post_restore.rs` ne la relève pas — à vérifier
     par son test) ; (c) **le SQL qui la défait** (`ALTER TABLE … DROP COLUMN reverse_charge` sur les deux tables, puis
     `DELETE FROM _sqlx_migrations WHERE version = 20261217000001`), qui perd les cases et l'attribut ; (d) fenêtre
     d'import ; (e) DDL non transactionnel. Aucune contrainte `CHECK` neuve : la règle de l'attribut vit dans
     `kesh-core` comme celles de `form_box` et `rate_category` (C-6b-4), et une facture validée avant l'epic garde
     `NULL` (aucune contrainte « validée ⇒ non nulle » ne tiendrait sur les lignes existantes).
   - **P5** : une ligne à `docs/migrations-idempotence-audit.md` (`tracked-by-sqlx`), les **deux** sites du total et
     les trois compteurs de partition **recomptés depuis le tableau** (`ls crates/kesh-db/migrations/*.sql | wc -l`,
     `grep -c '^| \`20' docs/migrations-idempotence-audit.md`). **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to"
     crates/` (85 occurrences au 2026-12-16), chaque site inspecté ; `migrations_upgrade_path.rs` relu. **P8** :
     `20261216000001` n'est pas touchée. Squash `crates/kesh-db/test-schema/` régénéré par `scripts/regen-test-schema.sh`
     (sous `place.sh`), garde `test_schema_guard.rs` verte ; `crates/kesh-db/migrations.sha384` mis à jour.
   - **Sauvegarde** : deux `AbsenceAdmise { Absence::Colonne("vat_codes", "reverse_charge") }` et
     `("invoices", "reverse_charge")`, `migration: 20261217000001`, à la suite de celles de 85-2 : une sauvegarde
     antérieure se réimporte, chaque colonne à son défaut (`FALSE`, `NULL` — une facture validée sans case, donc sans
     mention, ce qu'elle imprimait avant). Une sauvegarde postérieure restaure les deux colonnes telles quelles (copie
     par colonne). Test aller-retour : `.keshbackup` d'une facture validée cochée et d'un `PSETRUE` → import → mêmes
     valeurs, même PDF (mention présente).
4. **AC-4 (ancien AC-4) — Persistance.** `Invoice.reverse_charge: Option<bool>` (macro `invoice_columns!`, seule liste ;
   inventaire des constructions `Invoice { … }` hors macro au Dev Agent Record — relevé de la validation P1 sur la
   branche de l'epic : `services/factures.rs:402` (déstructuration), `kesh-reconciliation/src/matching.rs:333`,
   `kesh-db/src/repositories/reconciliation.rs:1610`, `routes/invoice_email.rs:1657`, `exports/csv_tables.rs:2488`,
   `routes/invoice_pdf_service.rs:1390` et `:1460` (tests ; `:1610` et `:1680` sur la branche de 85-6) et les tests
   d'intégration ; **`NewInvoice { … }` (116 constructions hors définition : 40 dans `kesh-api/tests`, 47 dans `kesh-db/tests`, 25 dans `kesh-db/src` — `mod tests` de `repositories/invoices.rs` et `backup.rs:2702` —, 2 dans `kesh-report/tests`, `kesh-seed/src/pieges.rs:576` et la route `routes/invoices.rs:1057`) et `InvoiceUpdate { … }` (18 : la route `routes/invoices.rs:1167`, seule hors des tests) reçoivent `reverse_charge: None` (la route, elle, y met le champ de la requête) : relevé au 2026-12-16 par `grep -rnE "NewInvoice \{|InvoiceUpdate \{" crates`, ventilation recomptée en validation P3, à refaire à l'étape 0** ; les `Invoice { … }` de `routes/reconciliation.rs:1029` et `reconciliation_group.rs:748` sont des
   variantes d'énumération, non des constructions) ; `NewInvoice` et `InvoiceUpdate` portent `reverse_charge: Option<bool>`,
   écrit tel quel par `create` et `update` ; `is_no_op_change` le compare (changer **seulement** la case est une
   modification : test) ; `invoice_snapshot_json` porte `reverseCharge` (`null`, `true`, `false`). L'export CSV
   `invoices` ajoute `reverse_charge` **en fin de ligne**, après `customer_vat_number` (`fmt_opt_bool` : vide pour
   `NULL`, `true`/`false` sinon, `csv_tables.rs:181-183` ; en-tête du test `serialize_invoices_csv_header_exhaustif`,
   `csv_tables.rs:2661-2674`, et son décompte « 23 colonnes sur 24 » mis à jour ; test
   `documents_codes_colonnes_en_fin_de_ligne` étendu).
5. **AC-5 (ancien AC-5) — La règle de proposition, une fonction pure unique** (`kesh-core`, module `mentions_tva` de 85-6) :
   - `proposer_autoliquidation(codes: &[CodeDeMention], pays: Option<&str>, numero_tva: Option<&str>) -> bool` :
     **vrai si et seulement si** une ligne codée porte un code à l'attribut **et** le pays est dans
     `TERRITOIRE_TVA_DE_L_UE` (neuve, `mentions_tva.rs` : `ETATS_DE_L_UE` **et** `MC`, vingt-huit codes triés, Q-6b1-1 ;
     test : elle égale `ETATS_DE_L_UE` plus `MC`, sans doublon) **et** le numéro TVA est présent et non blanc. Pays inconnu (`None`) : faux (on n'affirme que ce
     dont on est sûr). Le chiffre seul ne propose **rien** : `PSETR` (221 sans attribut) et `EXPORT` (220) ne
     proposent jamais.
   - `autoliquidation_effective(choix: Option<bool>, proposee: bool) -> bool` = `choix.unwrap_or(proposee)`.
   - La juridiction du code n'entre pas dans la règle (comme `mention_du_chiffre`, 85-6 AC-7).
   - **Vecteurs communs** `crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json` : la liste `territoireTvaUe` (ex-`etatsDeLUe`, vingt-huit codes ; que
     le test Rust compare à `TERRITOIRE_TVA_DE_L_UE` ; **le test Vitest de 85-6b2 la compare à sa constante**) et les cas `{
     nom, codes: [{ genre, chiffre, attribut }], pays, numero, attendu }` (`genre` en chaîne de `VatCodeKind`,
     `chiffre` nombre ou `null`, `attribut` booléen : le genre et le chiffre sont portés pour que la mutation M1 —
     proposition sur le chiffre 221 — rougisse ; validation P1) ; `codes` = les codes des lignes codées, `[]` pour
     une facture sans ligne codée ; `pays` et `numero` chaîne ou `null` — au moins : code dédié (`sale`, 221, vrai) +
     `DE` + numéro → vrai ; `GR` + numéro `EL…` → vrai ; `PSETR` seul (`sale`, 221, faux) + `DE` + numéro → faux ;
     `EXPORT` seul (`sale`, 220, faux) + `DE` + numéro → faux ; code dédié + `CH`, `LI`, `GB`, `US`, `null` → faux ; code dédié + `MC` + numéro → **vrai** (Q-6b1-1) ; code dédié + `MC` sans numéro → faux ;
     code dédié + `DE` sans numéro (`null`) ou numéro blanc (`"  "`) → faux ; `codes: []` → faux ; deux lignes, `PSETR`
     et code dédié → vrai. **`nom` est unique et non vide pour chaque cas** (le Vitest de 85-6b2 s'en sert dans ses messages d'échec ; le test Rust l'assure aussi). **Le format du fichier est un contrat avec 85-6b2** : toute évolution se fait ici et se
     recopie là.
6. **AC-6 (ancien AC-6) — Le brouillon, par l'API.**
   - Requêtes `POST /api/v1/invoices` et `PUT /api/v1/invoices/{id}` : champ facultatif `reverseCharge` (`true`,
     `false` ou `null` (« suivre la proposition ») ; au `POST`, absent = `null`. **Au `PUT`, absent = valeur
     enregistrée gardée**, `null` = retour à la proposition, booléen = choix (`present_or_null`, comme l'attribut d'un
     code) : un client qui omet le champ n'efface pas un choix (écrit à `docs/api-external.md`, C-6b-7 tel qu'inversé
     à la revue de code P1, L-7).
   - Toute réponse `InvoiceResponse` porte `reverseCharge` (la valeur enregistrée : `null`, `true`, `false`). Les
     réponses `POST`, `PUT` et `GET` d'un **brouillon** portent en plus `reverseChargeProposed` (booléen), la
     proposition calculée par `proposer_autoliquidation` sur les codes des lignes et le **contact du moment**
     (`address_country`, `vat_number`, comme l'avertissement pays de 85-4a). **Ailleurs le champ est absent**
     (`skip_serializing_if`, discipline de `amountDue` et `unpaidReminderFees`, `routes/invoices.rs:386-401` :
     « l'absence se lit, le zéro ment ») : facture validée (rien ne se propose plus) et toutes les autres routes qui
     rendent une `InvoiceResponse` sans la calculer — dont la **dévalidation** (`unvalidate_invoice_handler`), qui
     rend un brouillon : un `null` y affirmerait « aucune proposition » sans l'avoir calculée (validation P1) ;
     l'écran de la fiche garde la réponse de la dévalidation (`invoices/[id]/+page.svelte:667`) : la relecture par le `GET` qui lui rend la proposition est prise en charge par 85-6b2. La proposition se calcule par **une seule
     fonction** de `sale_documents_vat` (`kesh-db`), appelée par `preparer_brouillon` (POST, PUT : codes tels
     qu'ils seront écrits, proposition comprise) et par `get_invoice` pour un brouillon (lecture des codes des lignes
     en une requête scopée par société, `find_by_ids_for_company`) ; le service partagé `services::factures::detail`
     (MCP) n'est pas modifié.
   - **Signatures** (validation P2) : `preparer_brouillon` reçoit en plus le choix de la requête (`Option<bool>`) et `BrouillonPrepare` porte `reverse_charge_proposee` et les avertissements d'AC-8 ; `get_invoice` d'un brouillon lit le contact scopé par société (`address_country`, `vat_number`) et les codes des lignes, puis appelle la même fonction ; la partie pure reste `proposer_autoliquidation`.
   - Avertissements du brouillon (AC-8) ajoutés à `warnings` des réponses `POST` et `PUT`, calculés sur la case
     **effective** (choix, sinon proposition).
7. **AC-7 (ancien AC-7) — La validation fige la case.** Dans `validate_invoice`, après la relecture du contact dans la
   transaction (`invoices.rs:2933`) : la proposition se calcule, par **la même fonction** de `sale_documents_vat`
   qu'au brouillon (AC-6 ; codes lus dans la transaction, scopés par société, comme `avertissements_pays_figes`,
   `sale_documents_vat.rs:533`), sur les codes des lignes et les **valeurs que la validation fige**
   (`supply_country`, `customer_vat_number`) ; la case effective (`autoliquidation_effective(
   invoice_before.reverse_charge, proposee)`) s'écrit **dans le même `UPDATE`** que le pays et le numéro (aucun second
   `UPDATE`). Une facture validée a donc toujours `reverse_charge` non nul ; une facture validée **avant** cette story
   garde `NULL`, lu comme `false` partout. Les avertissements d'AC-8 sont rendus sur ces valeurs figées, à côté de
   ceux de `avertissements_pays_figes`. **Dévalidation** : la case **reste** telle que la facture l'a portée (elle
   devient le choix du brouillon ; C-6b-6) — l'`UPDATE` unique de `unvalidate` ne la touche pas ; test. Aucun autre
   chemin n'écrit la colonne (inventaire, AC-14).
8. **AC-8 (ancien AC-8) — Avertissements, jamais un refus** (« signaler, jamais bloquer ») ; objets `{ code, details }` du
   mécanisme de 85-4a, sans chiffre ni nom de code en dur :
   - `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` — case effective cochée alors que le client n'est pas un assujetti de l'UE
     connu : `details.case` = `country_unknown` (pays absent), `country_not_eu` (pays hors `TERRITOIRE_TVA_DE_L_UE`, Suisse
     comprise), `no_vat_number` (pays du territoire, `MC` compris, numéro absent ou blanc) ; un seul cas rendu, dans cet ordre ;
   - `REVERSE_CHARGE_CODE_UNCHECKED` — une ligne porte un code à l'attribut et la case effective est décochée ;
     `details.lines` = positions (base 1) des lignes concernées. Il se rend **aussi quand la case n'est pas proposée**
     (choix `null`, client hors du territoire TVA de l'UE ou sans numéro) : le code affirme un preneur assujetti de l'UE que le client
     ne confirme pas — à vérifier ; voulu (validation P1), le texte de 85-6b2 couvre les deux cas (« la case n'est
     pas cochée » et non « vous l'avez décochée ») ;
   - `REVERSE_CHARGE_WITH_SWISS_VAT` — case effective cochée et une ligne chiffrée (`line_type.is_priced()`) porte un
     taux `vat_rate` > 0, codée ou non (toute TVA d'une facture client est suisse) (C-6b-8, recommandé par la
     recherche, § 7) ; `details.lines`.
   Rendus au brouillon (`POST`, `PUT`, sur le contact du moment) et à la validation (valeurs figées), jamais au `GET`
   (patron de `warnings`, absent du `GET`). Une fonction pure de `kesh-core` les calcule (une liste typée, convertie
   en JSON par `sale_documents_vat`) ; elle reçoit la case effective, le pays et le numéro, et **les lignes une à
   une** (position, ligne chiffrée ou non, taux, attribut du code ou aucun) — non la liste dédoublonnée de
   `codes_de_mention`, qui perdrait les positions de `details.lines` (validation P3). Comme tout avertissement de
   85-4a, ils entrent aussi dans `vatWarnings` de l'entrée d'audit (principe 5 de la conception : « avertit … et
   écrit l'avertissement à l'audit ») par les chemins existants — `create_avec_avertissements`,
   `update_avec_avertissements` (`invoices.rs:960`, `:1433`) et l'audit de la validation (`invoices.rs:3154`) ; test :
   l'entrée d'audit d'un `POST` à case cochée pour un client suisse porte `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT`. La validation ne refuse **rien** de neuf. Leur affichage à l'écran (table
   `invoice-warnings.ts`, textes) est l'objet de 85-6b2, qui reprend ces codes et ces `details.case` tels qu'écrits ici.
9. **AC-9 (ancien AC-9) — L'avoir hérite de la case de sa facture.** Aucune colonne sur `credit_notes` (C-6b-5) : l'avoir lit
   la case **sur la facture d'origine** (validée, donc figée ; une facture créditée ne se dévalide plus, `unvalidate`
   étape (2)), comme il y lit déjà le pays et le numéro (85-6 AC-9, AC-10). `create_credit_note` n'est pas modifiée.
   Test : avoir d'une facture cochée → mention ; décochée → aucune ; facture validée avant la story (`NULL`) → aucune.

### Le rendu

10. **AC-10 (ancien AC-10) — La mention s'imprime si et seulement si la case est cochée.** `TvaDuDocument::lire` (85-6) reçoit
    la case figée (`autoliquidation: bool` = `invoice.reverse_charge == Some(true)`) ; `mentions_du_document` reçoit
    ce booléen et ajoute `MentionTva::Autoliquidation` **quand il est vrai**, à sa place dans l'ordre d'impression
    (après la mention 221 si elle est présente), **quels que soient les codes des lignes** (une vente DDP au chiffre
    220 peut la porter) **et quel que soit l'assujettissement suisse à la date** (C-6b-2 : l'obligation vient du droit
    de l'État du client et vaut pour un fournisseur non inscrit en Suisse ; les mentions des chiffres suisses, elles,
    restent soumises à l'assujettissement, 85-6 AC-8). Facture et rappel : la case de la facture ; avoir : celle de
    la facture d'origine (AC-9) ; spécimen de l'e-mail d'essai : aucune. Un **PDF figé** n'est jamais réécrit
    (`get_or_freeze`) : une facture validée et figée avant cette story garde son document. Le test
    `l_autoliquidation_n_est_jamais_declenchee` de 85-6 est **remplacé** par les tests de cette règle (la mention
    n'est jamais déclenchée **par un code ni un chiffre** : `mention_du_chiffre` ne la rend toujours pas ; seule la
    case la déclenche).
11. **AC-11 (ancien AC-11) — Le texte de la mention**, clé existante `invoice-pdf-mention-reverse-charge` (aucune clé neuve,
    `I18N_KEYS` inchangé), réécrite aux **textes normalisés** de l'art. 226 point 11 bis (recherche, § 8) : fr
    « Autoliquidation », de « Steuerschuldnerschaft des Leistungsempfängers », it « inversione contabile », en
    « Reverse charge » — **sans** référence légale ajoutée (C-6b-9) et sans « à confirmer » (Q-6-1 close par cette
    story). Langue : celle du document (85-6 AC-12). Test : les quatre textes ne portent que des caractères WinAnsi
    (garde de 85-6, `les_textes_des_mentions_sont_des_cles_en_winansi`, `kesh-qrbill/src/pdf.rs:7088` de la branche
    de 85-6 ; « ä » est en WinAnsi) et tiennent sur une ligne en 7,5 pt sur toute la largeur (`lignes_de_mentions`
    rend une ligne ; le plus long, l'allemand, 45 caractères, mesure environ 57 mm en Helvetica 7,5 pt pour 170 mm de
    `COMMENTAIRE_LARGEUR`).
    - **Les autres copies de l'ancien texte suivent** (validation P3 ; symptôme à greper par sa valeur,
      `Autoliquidation par le destinataire`, `Leistungsempfängers (Reverse`, `Inversione contabile:`, `VAT payable by
      the recipient`) : le texte anglais **de repli** de `kesh-qrbill` (`crates/kesh-qrbill/src/types.rs:452`,
      « Reverse charge: VAT payable by the recipient ») devient « Reverse charge » (son test `pdf.rs:4192`,
      `starts_with("Reverse charge")`, reste vert) ; la constante `MENTION_AUTOLIQUIDATION` de
      `crates/kesh-api/tests/pdf_pied_mentions_e2e.rs:186` (ancien texte français, lue **seulement** par des
      assertions d'absence, l. 230, 255, 294) prend le texte neuf — sans quoi ces assertions passeraient **à vide**
      (test muet) — et les tests de présence d'AC-17 la réemploient ; l'exemple du paragraphe `% R480` du manuel
      disparaît avec lui (AC-15). Inventaire au Dev Agent Record.
12. **AC-12 (ancien AC-12) — Capacité : « contrôle accepté ⇒ rendu accepté » tient.** Le contrôle de la validation
    (`routes/invoices.rs:1245`) réserve la ligne de la mention **avec prudence** (C-6-11) : quand le brouillon porte
    `reverse_charge = Some(true)`, **ou** `None` et qu'une ligne porte un code à l'attribut (la proposition peut
    devenir vraie si le contact change avant la transaction : course de 85-6 L-6), quel que soit le client du
    moment ; `Some(false)` ne réserve rien. Fonction `mentions_du_controle(codes, reserver_autoliquidation)` (85-6,
    signature étendue). Tests à la place exacte : brouillon coché, une ligne de plus que la place → refusé
    (`INVOICE_LINES_DO_NOT_FIT_PDF`) ; à la place → accepté et rendu sans `TooManyLines` ; brouillon `None` au code
    dédié d'un client suisse → la ligne est réservée (prudence) et le rendu, sans mention, tient.

### Transversal

13. **AC-13 (ancien AC-16, partie [S]) — i18n serveur, quatre locales** (`kesh-i18n/locales/*/messages.ftl`, un bloc
    `85-6b`) : libellé et description de `PSETRUE`, description de `PSETR` précisée, texte de la mention (AC-11). Les
    clés d'écran (case, note de proposition, lien de retour, ligne de fiche, case du dialogue des codes, textes des
    trois avertissements et de leurs cas) sont celles de 85-6b2 : **elles ne s'écrivent pas ici**, sauf si le
    catalogue serveur les porte déjà pour un autre usage. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
    **recompté** (non incrémenté de confiance) si les clés ou la fixture de cette fiche le font bouger ; `npm run
    lint-i18n-ownership` vert.
14. **AC-14 (ancien AC-17) — Inventaire clos des sites qui écrivent la case ou impriment la mention** (au Dev Agent
    Record, état de chacun) :
    - écrivent `invoices.reverse_charge` : `invoices::create`, `invoices::update` (choix du brouillon),
      `validate_invoice` (gel), import d'une sauvegarde (copie par colonne) ; **ne l'écrivent pas** : `unvalidate`
      (choix C-6b-6, test), la création d'un avoir, les règlements, le solde, l'envoi, le PDF, `kesh-seed`
      (`pieges.rs:576` : `None`) ;
    - écrivent `vat_codes.reverse_charge` : `vat_codes::create_in_tx` (route `POST`, installation du jeu),
      `vat_codes::update_in_tx` (route `PUT`), import d'une sauvegarde ; `install_swiss_set_in_tx` ne modifie aucun code
      existant ;
    - impriment la mention : PDF de la facture (`get_or_freeze`, `refreeze`), du rappel, de l'avoir ; **jamais** : le
      spécimen, un PDF figé existant, `mention_du_chiffre` ;
    - lisent la proposition : `preparer_brouillon`, `get_invoice` (brouillon), `validate_invoice`, le contrôle de
      capacité (prudence d'AC-12) ; **le miroir de l'écran** (85-6b2) est le seul autre lecteur, tenu par les vecteurs
      d'AC-5. Un site non résolu s'écrit comme angle mort assumé.
15. **AC-15 (ancien AC-18, partie serveur) — Manuel FR** (`.tex` seulement, jamais de PDF) :
    - `docs/manual/fr/chapitres/utilisateur/facturation.tex` : le paragraphe `% R480` (« ajoutez-la vous-même par une
      ligne de commentaire ») est **remplacé** par ce que le serveur fait : quand Kesh propose la case, quand la
      cocher soi-même (services relevant de la règle générale à un assujetti de l'UE : toujours ; vente DDP,
      livraison avec montage, biens déjà dans l'UE, services liés à un immeuble ou à une manifestation : **selon
      l'État du client**, options nationales de l'art. 194 que Kesh ne tient pas et que l'utilisateur vérifie), quand
      la décocher (client qui n'achète pas pour son entreprise, établissement du fournisseur dans l'État du client
      intervenant dans la prestation), **territoires exclus** du territoire TVA de l'UE que Kesh ne distingue pas du
      pays (îles Canaries, départements d'outre-mer, Åland, mont Athos, Livigno, Campione d'Italia, Büsingen,
      Heligoland ; Irlande du Nord à part), et, à l'inverse, **Monaco**, rattaché au territoire TVA français (art. 7
      de la directive, numéros de TVA au format français) : Kesh traite le pays `MC` comme le territoire TVA de l'Union
      pour la proposition et l'avertissement, sans en faire un pays de l'Union (Q-6b1-1) ; l'île de Man n'y est pas, les territoires exclus restent à décocher, les
      textes imprimés par langue, la case figée à la validation, gardée à la
      dévalidation, héritée par l'avoir, la mention imprimée même sans inscription TVA suisse (les paragraphes
      `% R481` et `% R484`, qui disent qu'aucune mention ne s'imprime hors inscription ni sur un avoir daté après sa
      fin, **reçoivent l'exception de l'autoliquidation**, C-6b-2 ; validation P1), les trois
      avertissements, et la réforme de 2028 (art. 194 obligatoire) en une phrase ; le tableau des places (C-6-22)
      compte la ligne de la mention ; **la description de la case à l'écran (où elle se trouve, la note « proposée »,
      le lien « Revenir à la proposition », la ligne de la fiche) est ajoutée par 85-6b2** (même fichier, autre
      paragraphe) ;
    - `rapports-comptables.tex` § `sec:codes-tva` : le code `PSETRUE`, l'attribut et sa règle (220 ou 221, sans
      taux), l'installation du jeu qui l'ajoute à une société existante ; `PSETR` pour les autres prestations à
      l'étranger (la case de l'attribut du dialogue des codes est décrite par 85-6b2).
    Contrôle par `pdftotext` aplati **à la release** seulement (PDF non commités).
16. **AC-16 (ancien AC-19) — `docs/api-external.md`** : § « Les factures client codées » — `reverseCharge` (requête et
    réponse, `null` = proposition, absent au `PUT` = valeur gardée), `reverseChargeProposed`, les trois avertissements et leurs
    cas ; § des codes TVA — `reverseCharge`, son refus, absent au `POST` = `false`, absent au `PUT` = inchangé (C-6b1-3) ; § du PDF (85-6) — la mention suit la case ; ⚠️ changement
    de contrat signalé : la colonne `reverse_charge` en fin de ligne des exports CSV `invoices` et `vat_codes`.
17. **AC-17 (ancien AC-21, partie [S]) — Tests d'abord, mutations prescrites.**
    - `kesh-core` : vecteurs d'AC-5 ; règle d'AC-1 (table : `sale` 220 et 221 sans catégorie admis ; `sale` imposable,
      205, 225, 230, 235, 280, et tous les autres genres refusés, champ `reverseCharge`) ; jeu (AC-2) ;
      `mentions_du_document` avec et sans case, assujetti ou non (AC-10) ; avertissements (AC-8, chaque cas).
    - `kesh-db` (gate complet obligatoire : migration et dépôts) : colonnes, défauts, aller-retour de sauvegarde,
      no-op, instantané, gel à la validation (contact modifié **après** la validation : la case ne bouge pas),
      dévalidation qui garde la case.
    - `kesh-api` (intégration HTTP) : POST/PUT/GET (`reverseCharge`, `reverseChargeProposed`, avertissements) ;
      validation (case figée, avertissements) ; codes (`reverseCharge`, refus, audit) ; PDF de la facture, du rappel
      et de l'avoir (texte extrait par la voie des tests de 85-6, `texte_pdf` aplati) dans les quatre langues ; mention
      **présente** pour une case cochée sans code dédié (vente 220) et à une date non assujettie ; **absente** pour une
      case décochée malgré le code dédié ; capacité (AC-12) ; exports CSV ; multi-société (code d'une autre société
      jamais lu : la proposition ignore un identifiant étranger) ; RBAC inchangé (un rôle en lecture ne modifie ni
      la case ni l'attribut : refus existants).
    - Les tests Vitest, le E2E et la mutation du miroir TS (M9) sont à 85-6b2.
    - **Mutations** (chacune rougit un test nommé au Dev Agent Record) : (M1) proposition sur le chiffre 221 au lieu
      de l'attribut → vecteur `PSETR` rouge ; (M2) sans le contrôle du pays du territoire (`TERRITOIRE_TVA_DE_L_UE`) → vecteurs `CH`, `GB`, `null`
      rouges ; (M3) sans le numéro → vecteur « sans numéro » rouge ; (M4) case non figée (proposition recalculée au
      rendu) → test « contact modifié après la validation » rouge ; (M5) mention déclenchée par l'attribut et non par
      la case → test « case décochée, code dédié, aucune mention » rouge ; (M6) avoir qui ne lit pas la case de sa
      facture → test de l'avoir rouge ; (M7) contrôle de capacité qui ne réserve pas la ligne pour `None` + code
      dédié → test de prudence rouge ; (M8) attribut admis sur un code imposable → test de la règle rouge ; (M10)
      mention soumise à l'assujettissement → test « date non assujettie, case cochée » rouge ; (M11) `unvalidate` qui
      remet la case à `NULL` → test de dévalidation rouge. *(Numéros de la fiche d'origine, conservés ; M9 est à
      85-6b2.)*

## Tâches

- [x] T0 — **Étape 0** : relire au code la tête de la branche de 85-6 (signatures de `mentions_du_document`,
  `TvaDuDocument::lire`, `mentions_du_controle`, `controler_la_capacite_du_pdf`, texte de la clé de mention, test
  `l_autoliquidation_n_est_jamais_declenchee`) et les écrire au Dev Agent Record ; horodatage de migration libre
  (`git show origin/main:crates/kesh-db/migrations`, `git branch -a` et chaque branche, AC-3) ;
  version publiée portant le jeu suisse (AC-2). *(La lecture de la charte d'interface est à 85-6b2.)*
- [x] T1 — Tests d'abord (AC-17) ; inventaire chiffré des constructions (`CodeLu` : 46 sites dans 12 fichiers ; `NewInvoice` et `InvoiceUpdate`, AC-4 ; sites du nombre de codes du jeu : `vat_codes_libelles.rs:75`, `onboarding_audit_e2e.rs:444, 448, 1420, 1807`, `admin_full_import_e2e.rs:6538`, `vat_codes_e2e.rs:260, 276, 942`, `vat_codes.rs` de `kesh-core` `:445, :1159`, `vat_codes.rs` de `kesh-db` `:548` — liste indicative, le grep de `30` et de « trente » fait foi (validation P3 : `:448` et `:276` manquaient) —, et tout test qui fixe l'identifiant d'un code du jeu installé à neuf, que `PSETRUE` décale) ; vecteurs communs (AC-5) ; inventaire d'AC-14 et des constructions de `Invoice`,
  `VatCodeRules`, `VatCodeFields`, `CodeLu`, `CodeDeMention`.
- [x] T2 — `kesh-core` : attribut et règle (`valider_code`, `VatCodeRuleError::ReverseChargeNotAllowed`), `PSETRUE`
  au jeu, `proposer_autoliquidation`, `autoliquidation_effective`, avertissements, `mentions_du_document` étendue.
- [x] T3 — Migration, P5, P6, P8, squash, `migrations.sha384`, absences de sauvegarde (AC-3).
- [x] T4 — `kesh-db` : entités, `invoice_columns!`, create/update/no-op/instantané, gel dans `validate_invoice`,
  `unvalidate` inchangé (test), `code_lu`, dépôt des codes, fonction de proposition et avertissements dans
  `sale_documents_vat`.
- [x] T5 — `kesh-api` : requêtes et réponses des factures, `get_invoice` (proposition d'un brouillon), API des
  codes (corps, réponse, analyse, désactivation seule, instantané), PDF (facture, rappel, avoir), contrôle de capacité,
  exports CSV.
- [x] T6 — i18n (clés serveur), manuel (`facturation.tex`, `rapports-comptables.tex`), `docs/api-external.md`,
  fixture `jeu-suisse.test-helper.ts` (trente et un codes).
- [x] T8 — Gates par les scripts de l'epic : `nextest.sh` complet (migration : gate complet même en boucle), `front.sh`
  (fixture), au dernier commit de code ; notes de version. *(T7, l'écran, est à 85-6b2.)*

## Dépendances (ce que cette fiche attend exactement de ses sœurs — à recontrôler en validation)

- **85-6** (factures et avoirs imprimés, en remédiation) : `MentionTva::Autoliquidation` déclarée et dessinée à sa
  place dans l'ordre d'impression ; `ETATS_DE_L_UE` dans `kesh-core` (`mentions_tva.rs`) ; `CodeDeMention`
  construit par `code_de_mention` seul (que 85-6b1 fait passer par `From<&CodeLu>`, AC-1) ; `mentions_du_document(codes, assujetti)` sans déclenchement de
  l'autoliquidation ; `TvaDuDocument::lire` appelé pour la facture, le rappel et l'avoir (l'avoir avec le pays et le
  numéro de la facture d'origine) ; `mentions_du_controle` appelé par la validation avant le numéro ; clé
  `invoice-pdf-mention-reverse-charge` présente dans les quatre catalogues et dans `I18N_KEYS` ; règle « aucune
  mention à une date non assujettie » (85-6 AC-8), **que 85-6b1 excepte pour la seule autoliquidation** (C-6b-2) ;
  paragraphe `% R480` du manuel. Si 85-6 change l'une de ces signatures avant sa fusion, 85-6b1 reprend la sienne à
  l'étape 0 (T0) ; 85-6b1 se développe **après** la fusion de 85-6 dans la branche de l'epic.
- **85-4a** : gel de `supply_country` (pays **de l'adresse**, `address_country`) et de `customer_vat_number` dans le
  `UPDATE` unique de `validate_invoice` ; `ClientDuDocument` et `preparer_brouillon` (contact du moment) ; mécanisme
  `warnings` (POST, PUT, validation ; absent du `GET`) ; `contacts.vat_number`.
- **85-2** : migration `20261216000001` **non modifiée** (P8) ; absences de sauvegarde par colonne (patron) ;
  `create_credit_note` recopie code, taux et règle de la facture (85-6b1 n'y ajoute rien).
- **85-5** : l'avoir codé et son PDF (85-6b1 ne touche pas sa création).
- **85-7a** : précédent `SANSIP` (entrée au jeu sans migration, reconnaissance par attributs) ; fixture
  `jeu-suisse.test-helper.ts` (trente codes → trente et un) ; **la garde G31 de `vat-codes.rules.ts` est étendue par
  85-6b2**.
- **85-3** : rien (le pied ne change pas). **85-1** : rien. **85-4b** (écran) : consommé par 85-6b2, non par cette
  fiche ; `GET /vat-codes` porte `reverseCharge` à partir d'ici.
- **Ce que 85-6b2 attend de cette fiche** : `reverseCharge` sur `GET /vat-codes` ; `reverseCharge` et
  `reverseChargeProposed` sur les réponses des factures ; les trois codes d'avertissement et leurs `details.case` ;
  le fichier de vecteurs `autoliquidation-vecteurs.json` et la liste `territoireTvaUe` ; le refus `reverseCharge` des codes.
- **85-8** (solde) : assemble les notes de version (ci-dessous) ; reçoit, s'il y en a, les LOW hors périmètre.
- Hors epic : la story 8.3 de l'Epic 88 n'est pas concernée ; l'epic des ventes externes par API pourra porter la case
  (`reverseCharge`) sur une facture importée — non traité ici (le PDF d'origine reste la pièce, plan point 7).

## Dev Notes

- **Générique** : aucun nom de code en production — l'attribut, le genre et le chiffre décident ; `PSETRUE` n'apparaît
  que dans `JEU_SUISSE` (données), le catalogue et les tests. La liste de l'UE n'existe qu'en deux endroits (Rust ici,
  TS dans 85-6b2) tenus égaux par les vecteurs.
- **Un appariement propose, il ne crée jamais** : la case est **proposée** ; rien n'est coché sans que l'utilisateur
  le voie, et sa décision prime dans les deux sens.
- **Le gel tient** : aucune écriture comptable neuve ; la case n'a aucun effet sur l'écriture de vente (le chiffre
  221 ou 220 de la ligne la porte au décompte comme avant) ; aucun chemin ne contourne `journal_entries::create_in_tx`.
- **RBAC** : aucune route neuve. Les factures restent à leurs rôles existants ; l'écriture des codes TVA reste
  réservée à l'Administrateur (et fermée aux clés d'API, `API_KEY_ADMIN_FORBIDDEN`). **Multi-société** : codes,
  contacts et factures lus par `company_id` ; la proposition ne lit que les codes de la société de la facture.
- **Audit** : la case entre dans l'instantané de la facture (création, modification, validation, dévalidation) et
  l'attribut dans celui du code ; aucune action d'audit neuve.
- **Modules** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, documentation, et la fixture d'écran du jeu.
- **Gates** : par les scripts de `kesh-gate-logs/epic-tva/epic-85/` uniquement ; la migration impose le gate complet
  `nextest` même en boucle de revue (CLAUDE.md, exception `kesh-db`). L'E2E complet est celui de 85-6b2 (au dernier
  commit de code de l'écran) ; cette fiche n'a pas d'écran à capturer.
- **Recoupements** : Epic 70 du mainteneur (migration `20261202000001` ; ses constructions de `NewInvoice` et
  `InvoiceUpdate` — `routes/invoices.rs:859` et `:929`, `backup.rs:2555` et ses tests sur
  `origin/epic/70-factures-recurrentes` — reçoivent `reverse_charge` du second arrivé, `None` hors de la route ; le
  générateur de factures récurrentes est passé à l'Epic 80, `origin/epic/80-baux-loyers`, où aucun n'existe encore
  au 2026-12-16 : un générateur futur crée un brouillon à `None`, que la validation résout par la proposition) ; Epic 101 (101-6, acteur d'audit des dépôts
  des factures ; 101-5, `backup.rs`) — garder les deux intentions ; epics TVA voisins (86, 87, 88, TVA-4b) —
  horodatages de migration (T0), compteurs de l'audit des migrations recomptés après fusion.

## Choix autonomes et questions produit

*(Repris de la fiche d'origine ; « commun » = écrit aussi dans 85-6b2.)*

- **C-6b-1** (**commun**) — *Une case nullable sur la facture* (`invoices.reverse_charge BOOLEAN NULL`). `NULL` = « suivre la
  proposition » au brouillon ; `TRUE`/`FALSE` = choix de l'utilisateur ou valeur figée. Motif : l'API et la validation
  calculent la proposition sans dépendre de l'écran, et une facture validée d'avant l'epic garde `NULL`, lu `false`
  (ce qu'elle imprimait). Alternatives écartées : un booléen non nul posé par l'écran (un client de l'API n'aurait
  jamais de proposition) ; deux colonnes, choix et valeur figée (une colonne de plus pour un état que `NULL` dit
  déjà). Réversible avant publication seulement (P8).
- **C-6b-2** — *La mention suit la case, non l'assujettissement suisse* (AC-10). Contexte : 85-6 AC-8 n'imprime aucune
  mention à une date non assujettie, à juste titre pour les mentions des chiffres suisses (une exonération d'une TVA
  qu'on ne perçoit pas). L'autoliquidation relève du droit de l'État du client et vaut pour tout assujetti au sens de
  la directive, inscrit ou non en Suisse. Retenu : imprimée dès que la case est cochée. Alternative écartée : la
  soumettre à l'inscription suisse (une société sous le seuil facturant des services à une entreprise de l'UE perdrait
  une mention que l'État du client exige). Réversible (une condition).
- **C-6b-3** — *Nom du code dédié* : `PSETRUE` (famille de `PSETR`, suffixe « UE »), placé juste après `PSETR` dans le
  jeu. Alternatives : `PSUE`, `AUTOLIQ` (moins lisibles dans la famille). Les identifiants des codes suivants d'une
  installation **neuve** se décalent d'un cran (la fixture d'écran, elle, l'écrit en dernier, AC-2) ; une installation existante reçoit le code
  à la fin. Réversible avant publication du jeu.
- **C-6b-4** — *Règle de l'attribut dans `kesh-core`, sans `CHECK` en base* : même partage que `form_box` et
  `rate_category` (commentaire de `20261203000001`, l. 19-21). Admis : `sale`, sans catégorie, chiffre 220 ou 221.
- **C-6b-5** — *Aucune colonne sur l'avoir* : il lit la case de sa facture d'origine, figée et non dévalidable tant que
  l'avoir existe ; une copie serait une seconde source à tenir égale. Réversible (une colonne plus tard si un avoir
  devait s'en écarter).
- **C-6b-6** (**commun**) — *La dévalidation garde la case* : la facture redevient un brouillon qui porte, comme choix, la valeur
  imprimée sur le document émis ; la remettre à `NULL` perdrait un choix explicite (une vente DDP cochée à la main).
  Coût : une valeur venue d'une proposition devient un choix ; l'avertissement d'AC-8 signale une incohérence si le
  client ou les lignes changent, et le lien « Revenir à la proposition » (85-6b2) la remet à `NULL`. Différence assumée
  avec `supply_country` et `customer_vat_number`, que la dévalidation remet à `NULL` parce qu'ils se relisent sur le
  contact. *(Revue de code P1, L-7 : un `PUT` qui omet `reverseCharge` garde ce choix — C-6b-7 inversé ; seul un
  `null` explicite le remet à la proposition.)*
- **C-6b-7** — *Au `PUT` d'une facture, un `reverseCharge` absent vaut `null`* : remplacement complet, comme les autres champs du
  `PUT` ; documenté. Alternative écartée : « absent = inchangé » (deux sémantiques dans un même corps).
  **Inversé le 2026-12-16 (revue de code P1, L-7, décision du coordinateur)** : au `PUT` d'une facture,
  `reverseCharge` se lit comme l'attribut d'un code (C-6b1-3, `present_or_null`) — **absent = valeur enregistrée
  gardée**, `null` = retour à la proposition, booléen = choix. Motif : un client de l'API (clé, MCP) ou l'écran
  d'avant 85-6b2 ne doit jamais effacer en silence un choix, notamment celui que la dévalidation garde (C-6b-6).
  85-6b2 envoie quand même le champ à chaque `PUT`. Les textes d'AC-6 et d'AC-16 qui disent « absent = `null` » sont
  remplacés par cette règle.
- **C-6b-8** (**commun** pour les textes) — *Troisième avertissement, `REVERSE_CHARGE_WITH_SWISS_VAT`* : recommandé par la
  recherche (§ 7) ; une case cochée sur une ligne à TVA suisse est presque toujours une erreur (le client ne paierait
  pas une TVA facturée). Coût : un code et un texte de plus (le texte est à 85-6b2).
- **C-6b-9** — *Textes normalisés, sans référence légale* : « art. 196 de la directive » serait faux pour les cas de
  l'art. 194 (DDP, montage) ; la mention exigée est le seul texte. Les textes remplacent ceux de 85-6 (« … par le
  destinataire (reverse charge) »), marqués « à confirmer ». L'italien garde la forme du texte légal (« inversione
  contabile »).
- **C-6b-10** (**commun**) — *Miroir TS de la proposition, tenu par des vecteurs communs* (précédent 85-3,
  `pied-vecteurs.json`) : la case se met à jour pendant la saisie, avant tout enregistrement ; le serveur reste la
  source à la validation. **Cette fiche écrit les vecteurs ; le miroir est à 85-6b2.**
- **C-6b-11** — *Contrôle de capacité prudent* (AC-12) : réserve la ligne dès que la case peut être cochée à la
  validation (`Some(true)`, ou `None` avec un code à l'attribut), comme C-6-11 pour l'inscription rétroactive. Coût :
  une pièce à la place exacte, au code dédié, pour un client suisse, est refusée alors qu'elle tiendrait.
- **C-6b-12** — *Horodatage `20261217000001`* : `20261215000001`, `20261216000001` et `20261218000001` sont pris par
  des epics voisins ; **nom provisoire**, à revérifier à l'étape 0 contre `main` et toutes les branches (AC-3), l'ordre
  se contrôle à l'intégration.
- **Q-6b-1** — *Mention à une date non assujettie* : tranchée **oui** si la case est cochée (C-6b-2). Justification
  (décision du coordinateur) : l'art. 196 de la directive rend redevable le **preneur assujetti** des services de
  l'art. 44 fournis par un assujetti non établi dans son État ; « assujetti » s'entend au sens de l'art. 9 (activité
  économique exercée de façon indépendante), si bien qu'un fournisseur suisse **non inscrit au registre suisse** reste
  un assujetti au sens de la directive : l'autoliquidation joue, et la mention de l'art. 226 point 11 bis est due selon
  le droit de facturation de l'État du client (art. 219 bis). À signaler au décideur TVA dans le rapport de l'epic.
- **Q-6b-2** (**commun**) — *Territoires exclus du territoire TVA de l'UE* (Canaries, DOM…) : Kesh ne connaît que le pays ;
  tranchée : la proposition se fonde sur le pays, le manuel liste les territoires et dit de décocher ; aucune
  détection par adresse. Alternative reportée : un champ « territoire » du contact.
- **Q-6b-3** — *Options nationales de l'art. 194 par pays* : aucune table par pays (non fiable à maintenir, recherche
  § 6.1) ; tranchée : choix de l'utilisateur, à vérifier par lui, écrit au manuel.
- **Q-6b-4** — *Réforme de 2028 (art. 194 obligatoire, biens compris)* : hors périmètre ; tranchée : la case couvre ces
  cas à la main ; **une issue P3 est à ouvrir** (« on trace toujours » ; réforme ViDA) pour réexaminer la proposition
  avant le 1.7.2028 — ouverte par l'orchestrateur (les agents n'ont pas accès à GitHub), numéro reporté au Dev Agent
  Record ; hors du plafond de dette de 85-8 (ce n'est pas une dette d'une story).
- **Q-6-1 (de 85-6)** — *Texte et déclenchement de la mention d'autoliquidation* : **close par cette story** (textes
  d'AC-11, déclenchement par la case).
- **C-6b1-1** — *Partage des tâches du manuel* (choix du découpage) : la règle, les textes et les territoires sont au
  manuel par cette fiche ; la description de l'écran (case, note, lien, ligne de fiche, case du dialogue des codes) par
  85-6b2, dans les mêmes fichiers `.tex` mais d'autres paragraphes. Motif : le serveur se livre et se relit sans
  l'écran. Réversible (une phrase déplacée).
- **C-6b1-3** — *Au `PUT` d'un code TVA, un `reverseCharge` absent garde la valeur enregistrée* (validation P1, constat
  croisé avec la validation de 85-6b2). Contexte : l'écran des codes antérieur à 85-6b2 envoie un `PUT` plein sans le
  champ ; « absent = `false` » effacerait l'attribut en silence. Retenu : absent = inchangé, explicite `true`/`false`
  écrit. Même règle, depuis la revue de code P1 (L-7), qu'au `PUT` d'une facture (C-6b-7 inversé : absent = valeur
  gardée, `null` = proposition, booléen = choix) ; seule différence : un code n'admet pas `null`, la case d'une
  facture si. Alternative écartée : refus `400` (casserait l'écran existant
  dans la branche de l'epic jusqu'à 85-6b2). Réversible.
- **Q-6b1-1** — *Monaco* (validation P3, **inversée en P4 sur décision du coordinateur**). Contexte : Monaco n'est pas
  un État membre mais appartient au territoire TVA français (art. 7 de la directive ; numéros de TVA au format FR) ; un
  service à une entreprise monégasque appelle l'autoliquidation et la mention comme pour la France. Tranchée : la
  proposition et l'avertissement `country_not_eu` se fondent sur les vingt-sept États **et `MC`** — constante neuve
  `TERRITOIRE_TVA_DE_L_UE` de 28 codes (`ETATS_DE_L_UE` de 85-6 reste à 27, non modifiée), liste `territoireTvaUe` des
  vecteurs ; vecteur `MC` + numéro → vrai. **Pas** l'île de Man (hors de l'Union pour la TVA, non comprise dans son territoire) ni les territoires
  exclus (Canaries, DOM… : manuel seulement, le code pays ne les distingue pas, Q-6b-2). Alternative écartée : rester à
  vingt-sept (P3) ; elle laissait l'utilisateur cocher à la main un cas sûr. Réversible (une constante, un vecteur).
- **C-6b1-2** — *La fixture d'écran du jeu suisse reste à cette fiche* : le passage de trente à trente et un codes
  casserait le Vitest des écrans sans elle ; c'est le seul fichier du frontend touché ici.

## Notes de version

- ⚠️ **Seconde migration de l'Epic 85** (`20261217000001_invoice_reverse_charge`, non breaking) : la sauvegarde
  complète d'avant la mise à jour reste exigée.
- Nouveau code TVA `PSETRUE` « Services à un assujetti de l'UE (autoliquidation) », au chiffre 221 : une société
  existante le reçoit en relançant l'installation du jeu suisse (*Codes TVA*).
- Une case « Autoliquidation par le preneur » sur chaque facture (visible à l'écran avec 85-6b2) : Kesh la propose
  cochée quand une ligne porte ce code et que le client est dans l'Union européenne avec un numéro TVA ; elle se coche
  ou se décoche (vente DDP, montage, client qui n'est pas une entreprise…). Elle est figée à la validation, gardée à la
  dévalidation, et l'avoir la reprend. Quand elle est cochée, la facture, le rappel et l'avoir imprimés portent la
  mention dans la langue du document (« Autoliquidation », « Steuerschuldnerschaft des Leistungsempfängers »,
  « inversione contabile », « Reverse charge »). Trois avertissements signalent une case cochée pour un client hors de
  l'UE ou sans numéro, une case décochée malgré le code, ou une case cochée sur une ligne à TVA suisse.
- ⚠️ Contrat de l'API : `reverseCharge` et `reverseChargeProposed` sur les factures ; `reverseCharge` sur les codes
  TVA (refus d'un code imposable) ; colonne `reverse_charge` en fin de ligne des exports CSV `invoices` et `vat_codes`.

## Dev Agent Record

### Agent Model Used

Agent de développement (mode non interactif), skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-85/e856b1/` — `check1`, `regen`, `clippy1`, `core1`/`core2`,
`vitest4`, `full1`, `cible1`, mutations `m1` à `m10`, `m4m6`, `m6`, `m7m11`, puis `final-clippy`, `final` (nextest),
`final/front-*` et `e2e-final/`.

### Completion Notes List

**Étape 0 (T0), lignes lues et ce qui en est fait.**

- Horodatage (AC-3, C-6b-12) : `git ls-tree origin/main crates/kesh-db/migrations/` s'arrête à
  `20261212000001_remember_device.sql` ; sur les 689 branches de `git branch -a`, la seule migration postérieure à
  `20261214000001` est `20261215000001_vat_return_payment.sql` (`epic/104-comptabiliser`) ; `git grep 20261217` dans
  `_bmad-output/planning-artifacts` de chaque branche : aucun résultat. **`20261217000001` gardé**, écrit au registre
  (C-6b-12).
- Version publiée portant le jeu (AC-2) : `JEU_SUISSE` absent de `crates/kesh-core/src/accounting/vat_codes.rs` aux
  tags `v0.23.0` à `v0.26.1` et sur `origin/main` (le fichier n'y existe pas) : aucune version publiée ne porte le
  jeu ; `PSETRUE` entre sans migration de données (précédent C-0-17) ; aucune contrainte de base ne le refuse (genre
  `sale`, `form_box` 221, sans catégorie : déjà le cas de `PSETR`).
- Signatures de 85-6 relues au code (branche de l'epic, `c5cbf83b0`) : `mentions_du_document(codes, assujetti)`
  (`mentions_tva.rs`), `CodeDeMention { genre, chiffre }`, `ETATS_DE_L_UE` (27), `code_de_mention(&VatCode)`
  (`invoice_pdf_service.rs:84`, `pub(crate)`), `codes_de_mention`, `TvaDuDocument::lire(pool, company_id, date, codes,
  pays, numero_client)`, `mentions_du_controle(codes)`, `controler_la_capacite_du_pdf(lignes, regle, arrondi,
  mentions, conditions, bundle)`, clé `invoice-pdf-mention-reverse-charge` (fr l. 940), test
  `l_autoliquidation_n_est_jamais_declenchee`, mentions en 7,5 pt (C-6-22). Conformes à la fiche ; étendues comme
  prescrit (`mentions_du_document(codes, assujetti, autoliquidation)`, `TvaDuDocument::lire(…, autoliquidation)`,
  `mentions_du_controle(codes, reserver_autoliquidation)`).
- `issues-a-ouvrir.md`, section « À transmettre », l. 91-92 : Q-6b-4 (issue P3 ViDA, à ouvrir par l'orchestrateur,
  texte repris ci-dessous) ; Q-6b-1, Q-6b-2, Q-6b-3 tranchées (manuel seulement) ; migration revérifiée (ci-dessus).
- Fichier d'epic (l. 67, 118, 124, 131, 249-250) : noms partagés respectés (colonne « autoliquidation par le
  preneur » sur la facture, attribut du code ; partage de `textes_coherents.rs` — `reverse_charge: false` aux quatre
  constructions de `VatCodeRules`, G31 inchangée ; `backup.rs` colonnes seulement). Registre : aucune décision C-0-*
  contredite.

**Ce qui est livré** (AC-1 à AC-17, partie serveur) :

- `kesh-core` : `VatCodeRules`/`CodeDuJeu`/`CodeLu`.`reverse_charge`, `VatCodeRuleError::ReverseChargeNotAllowed`
  (champ `reverseCharge`), règle dans `valider_code` (vente sans catégorie aux chiffres 220/221, par leurs
  constantes) ; `PSETRUE` après `PSETR` par un second constructeur `c_autoliquidation` (trente et un codes) ;
  `mentions_tva` : `CodeDeMention.autoliquidation`, `From<&CodeLu>` (seule conversion), `TERRITOIRE_TVA_DE_L_UE`
  (28), `proposer_autoliquidation`, `autoliquidation_effective`, `avertissements_autoliquidation` (lignes une à une),
  `mentions_du_document(…, autoliquidation)` ; vecteurs `tests/fixtures/autoliquidation-vecteurs.json` (15 cas,
  `territoireTvaUe`).
- Migration `20261217000001_invoice_reverse_charge.sql`, P5 (ligne d'audit, 109 / 109, partition 14 + 95 + 0 =
  109, recomptés par `ls | wc -l`, `grep -c`), P6 (85 sites `migrations.len()`/`apply_migrations_up_to` ; seul
  `migrations_upgrade_path.rs` positionnel : `total == 109`, `total - 75`, frontière 34 ; les autres résolus par
  version ; `migration_vat_documents_base_peuplee` passée de `MIGRATOR.run()` à « jusqu'à `vat_documents`
  incluse », résolu par version), P7 (DDL seul : rien à trier, triage vert), P8 (`20261214000001` intouchée),
  squash régénéré (`regen-test-schema.sh` sous `place.sh 2`, client sans TLS par les enveloppes `e852/bin`),
  `migrations.sha384`, deux absences de sauvegarde ; colonnes posées par `colonnes_multi_devises` des tests sur
  bases anciennes (`invoices.reverse_charge`).
- `kesh-db` : entités, `invoice_columns!`, `create`/`update`, no-op, instantané `reverseCharge`, `code_lu`, dépôt
  des codes (colonnes, `create_in_tx`, `update_in_tx`, installation du jeu avec l'attribut) ;
  `sale_documents_vat::case_autoliquidation` (**une seule fonction** : codes de la société en une requête,
  proposition, case effective, avertissements JSON), appelée par `preparer_brouillon` (nouveau paramètre `choix`,
  `BrouillonPrepare.reverse_charge_proposee`), `proposition_d_un_brouillon` (`GET`) et `validate_invoice` (case
  effective dans l'`UPDATE` unique, avertissements à côté de ceux du pays) ; `unvalidate` inchangé.
- `kesh-api` : `reverseCharge` (requêtes et `InvoiceResponse`), `reverseChargeProposed` (`skip_serializing_if`,
  `POST`/`PUT`/`GET` d'un brouillon seulement), service `factures::proposition_d_autoliquidation` (le `GET` reste
  sans `state.pool`, gardes de `services_motif.rs` ; `detail` non modifié) ; codes : `reverseCharge` par
  `present_or_null`, `null` refusé, absent = `false` au `POST`, valeur gardée au `PUT` (`attribut_effectif`, règle
  différée recalculée), désactivation seule comparant l'attribut, instantané `reverse_charge`, réponse ; PDF :
  `code_de_mention` par `code_lu` + `From`, case de la facture (facture, rappel) et de la facture d'origine (avoir),
  contrôle prudent (`Some(true)`, ou `None` + code à l'attribut) ; exports CSV en fin de ligne.
- i18n quatre locales (libellé et description de `PSETRUE`, description de `PSETR`, texte de la mention) ; repli
  anglais de `kesh-qrbill` ; constante `MENTION_AUTOLIQUIDATION` des tests ; manuel FR (`facturation.tex` :
  R480 remplacé, R1527 à R1533 neufs, R471, R481, R484, R488 et le concept étendus ; `rapports-comptables.tex` :
  jeu à trente et un, `PSETRUE`, paragraphe de l'attribut, note) ; `docs/api-external.md` (factures codées, codes
  TVA, jeu, export CSV) ; fixture d'écran (`PSETRUE` en dernier, identifiant 31, sans `reverseCharge`).

**Inventaire d'AC-14 (sites, état).**
- Écrivent `invoices.reverse_charge` : `invoices::create` et `update` (choix tel quel, route seule à y mettre la
  requête), `validate_invoice` (`UPDATE` unique, case effective), import d'une sauvegarde (copie par colonne,
  test `import_sauvegarde_sans_colonnes_autoliquidation`). Ne l'écrivent pas : `unvalidate` (test et mutation M11),
  création d'avoir, règlements, solde, envoi, PDF (gel), `kesh-seed` (`pieges.rs:576` : `None`) ; toute autre
  construction de `NewInvoice`/`InvoiceUpdate` est dans des tests (`None`).
- Écrivent `vat_codes.reverse_charge` : `create_in_tx` (`POST`, installation du jeu — `c.reverse_charge`),
  `update_in_tx` (`PUT`), import ; `install_swiss_set_in_tx` ne modifie aucun code existant (`UPDATE` des anciens
  codes retirés : ni la colonne ni l'attribut).
- Impriment la mention : `render_document` (facture par `get_or_freeze`/`refreeze`, rappel), PDF de l'avoir ;
  jamais : spécimen (`TvaDuDocument::default`), PDF figé existant, `mention_du_chiffre`.
- Lisent la proposition : `preparer_brouillon`, `get_invoice` (brouillon, par le service), `validate_invoice`,
  contrôle de capacité (prudence, par l'attribut des codes) ; miroir de l'écran à 85-6b2 (vecteurs). Aucun site
  non résolu.

**Constructions inventoriées** (T1) : `CodeLu` — 47 occurrences de `CodeLu {` (dont des `..` et `impl`), une
production (`vat_lines::code_lu`) et dix assistants ou littéraux de test complétés ; `NewInvoice` — 116 constructions
hors définition, toutes reçoivent `reverse_charge: None` sauf la route (`req.reverse_charge`) ; `InvoiceUpdate` —
18, idem ; `Invoice` — cinq littéraux de test et une déstructuration (`services/factures.rs`, champ ignoré : l'outil
MCP ne l'expose pas) ; `VatCode` — quatre littéraux de test ; `VatCodeRules` — sept (quatre de `textes_coherents.rs`
à `false`) ; `VatCodeFields` — deux (production : installation du jeu, analyse de l'API) plus un de test ;
`CodeDeMention` — la conversion `From`, plus les littéraux des tests.

**Tests (de `c5cbf83b0` à `21809046f`) : 28 tests neufs** — `kesh-core` `mentions_tva` +6 net (sept écrits, dont celui qui
remplace `l_autoliquidation_n_est_jamais_declenchee` ; correction de la revue de code P1, L-2 : « +7 »), `vat_codes` +2 ; `kesh-api` `invoice_pdf_service` +1,
`routes/vat_codes` +2, `invoice_reverse_charge_e2e` +8 (neuf), `pdf_pied_mentions_e2e` +5, `admin_full_import_e2e`
+1 ; `kesh-db` `invoice_reverse_charge` +3 (neuf). Tests d'abord : écrits avant les implémentations correspondantes
de `kesh-core` et des routes, rouges d'abord par compilation (fonctions et champs absents) ; leur pouvoir de
détection est établi par les mutations ci-dessous.

**Mutations jouées** (chacune rougit un test nommé ; code rétabli ensuite, arbre identique au commit) :
M1 (proposition sur le chiffre 221) → `la_table_de_vecteurs_de_l_autoliquidation` (cas
`prestation_a_l_etranger_sans_attribut`) ; M2 (sans contrôle du territoire) → même test (`code_dedie_suisse`) ;
M3 (sans le numéro) → même test (`code_dedie_monaco_sans_numero`) ; M4 (case non figée : `NULL` écrit à la
validation) → `la_validation_fige_la_case_et_la_devalidation_la_garde` (l. 290) ; M5 (mention par l'attribut) →
`l_autoliquidation_n_est_jamais_declenchee_par_un_code` ; M6 (avoir sans la case) →
`la_case_cochee_imprime_l_autoliquidation_dans_la_langue_du_document` (avoir) ; M7 (pas de réserve pour `None`) →
`le_controle_de_capacite_reserve_l_autoliquidation` ; M8 (attribut admis sur toute vente) →
`attribut_d_autoliquidation_admis_seulement_aux_ventes_220_et_221` — la variante « sans la condition de catégorie »
ne rougit rien : elle est **redondante** (une vente 220/221 à catégorie est déjà refusée plus haut,
`RateCategoryForbidden`), gardée en défense ; M10 (soumise à l'assujettissement) →
`date_non_assujettie_case_cochee_mention_seule` ; M11 (`unvalidate` remet `NULL`) →
`la_validation_fige_la_case_et_la_devalidation_la_garde` (l. 318).

**Gates réellement exécutés (au dernier commit de code `21809046f`)** : `cargo fmt --check` vert ; `lourd.sh 6b1
final-clippy` clippy `-D warnings` vert ; `place.sh 2 nextest.sh 6b1 final` **9083 tests, 9083 passés, 31
ignorés** ; `front.sh 6b1 final` check, lint-i18n-ownership, test:unit (**525 fichiers, 9259 tests**), build verts ;
E2E partiel (`place.sh 2 e2e.sh 6b1 … 3860`, les quatre specs voisines `vat-codes`, `invoice-vat-codes`,
`invoice-validation-pdf`, `invoice-frozen-pdf`) : un premier passage (`e2e-final`) a rougi
`vat-codes.spec.ts:96` (30 codes installés attendus, 31 reçus : le jeu a grandi) — spec corrigée (31 installés,
31 lignes, 30 ignorés), commit `4e6fd488e`, **dernier commit de code** ; second passage (`e2e-final2`) **16 passés**.
Ce commit ne touche qu'une spec Playwright, que ni nextest ni Vitest n'exécutent : les gates nextest et frontend
du commit `21809046f` valent pour lui. En cours de développement : nextest complète
`full1` (25 rouges : nombre de codes du jeu, `reverseCharge` des clés de réponse, `get_invoice` sur `state.pool`,
colonnes sur bases anciennes, corps de `unvalidate` dans un test neuf — tous corrigés), ciblée `cible1` (389/390
puis corrigé), Vitest ciblé des 26 fichiers de la fixture (881 tests verts), nextest sans base `kesh-core`,
`kesh-qrbill`, `kesh-i18n` (1190 verts ; le glossaire MWST a fait corriger « MwSt » en « MWST »).

**Écarts à la fiche.**
- `sitesTotal` de `i18n-keys.test.ts` : inchangé (aucune clé d'écran, la garde `lint-i18n-ownership` et Vitest
  verts au gate frontend).
- Aller-retour de sauvegarde (AC-3) : valeurs des deux colonnes vérifiées après import (aller-retour et sauvegarde
  ancienne) ; le « même PDF » n'est pas rejoué (le PDF figé suit la sauvegarde au format 2, chemin inchangé par la
  story).
- `get_invoice` passe par un service neuf (`factures::proposition_d_autoliquidation`) et non par le dépôt
  directement : les gardes de la 32-4b interdisent `state.pool` dans ce handler. `detail` reste inchangé.
- `case_autoliquidation` compte comme ligne chiffrée `line_type.is_priced()` (AC-8), non `est_chiffree` (qui exige
  un total positif).
- Captures d'écran : sans objet (aucun contrôle visible, la fiche le dit).

**Choix autonomes.**
- C-6b1-4 — *Comparaison du pays exacte* (code ISO tel qu'enregistré, comme l'avertissement pays de 85-4a) ; un
  numéro « présent » = non blanc après rognage. Contrat des vecteurs : le miroir de 85-6b2 fait de même.
  Réversible.
- C-6b1-5 — *Avertissements de la case sans `line`*, `details.case` ou `details.lines` (positions 1-based), dans
  l'ordre client, code non coché, TVA suisse ; `REVERSE_CHARGE_CODE_UNCHECKED` seulement sur des lignes chiffrées.
- C-6b1-6 — *Service `proposition_d_autoliquidation`* pour le `GET` (ci-dessus).
- C-6b1-7 — *Numéros de règle du manuel* : R1527 à R1533, à la suite du plus grand (R1526).

**Questions produit** : aucune neuve.

**Issue à ouvrir (orchestrateur)** — Q-6b-4, P3 `enhancement` : « Réexaminer la proposition de la case
d'autoliquidation avant le 1.7.2028 : avec ViDA (directive (UE) 2025/516), l'art. 194 de la directive TVA devient
obligatoire pour les fournisseurs non établis, biens compris. »

**Notes de version** : celles de la fiche, inchangées.

### File List

Code et tests (commit `21809046f`) :
`crates/kesh-core/src/accounting/{mentions_tva,vat_codes,vat_lines,vat_form_generateur,vat_defaults}.rs`,
`crates/kesh-core/src/accounting/{vat_assistant_tests,vat_lines_documents_tests,vat_lines_plan_tests,vat_lines_tests,vat_recoding_appariement_tests,vat_recoding_tests}.rs`,
`crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json` (neuf),
`crates/kesh-db/migrations/20261217000001_invoice_reverse_charge.sql` (neuf), `crates/kesh-db/migrations.sha384`,
`crates/kesh-db/test-schema/0001_schema_squash.sql`, `crates/kesh-db/src/backup.rs`,
`crates/kesh-db/src/entities/{invoice,vat_code}.rs`,
`crates/kesh-db/src/repositories/{invoices,sale_documents_vat,vat_codes,vat_lines,reconciliation}.rs`,
`crates/kesh-db/tests/invoice_reverse_charge.rs` (neuf), `crates/kesh-db/tests/common/mod.rs`,
`crates/kesh-db/tests/{migrations_upgrade_path,vat_codes_repository,vat_form_repository}.rs` et vingt-deux autres
fichiers de `crates/kesh-db/tests/` (`reverse_charge: None`),
`crates/kesh-api/src/routes/{invoices,invoice_pdf_service,credit_notes,vat_codes,invoice_email,contrepartie_tva_tests}.rs`,
`crates/kesh-api/src/services/factures.rs`, `crates/kesh-api/src/exports/csv_tables.rs`,
`crates/kesh-api/tests/invoice_reverse_charge_e2e.rs` (neuf),
`crates/kesh-api/tests/{pdf_pied_mentions_e2e,admin_full_import_e2e,exports_global_e2e,vat_codes_e2e,vat_codes_libelles,onboarding_audit_e2e,onboarding_path_b_e2e,textes_coherents}.rs`
et trente autres fichiers de `crates/kesh-api/tests/` (`reverse_charge: None`),
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, `crates/kesh-qrbill/src/types.rs`,
`crates/kesh-reconciliation/src/matching.rs`, `crates/kesh-report/tests/aged_receivables.rs`,
`crates/kesh-seed/src/pieges.rs`, `docs/migrations-idempotence-audit.md`,
`frontend/src/lib/features/vat-codes/jeu-suisse.test-helper.ts` ; `frontend/tests/e2e/vat-codes.spec.ts` (commit
`4e6fd488e`).

Documentation (commit suivant) : `docs/manual/fr/chapitres/utilisateur/facturation.tex`,
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/api-external.md`,
`_bmad-output/implementation-artifacts/epic-85-choix-autonomes.md` (C-6b-12), cette fiche.

## Change Log

- 2026-12-16 — Fiche créée comme 85-6b (agent de fiche, mode non interactif ; recherche du coordinateur et décision du
  décideur TVA : options (a) et (b)). Contexte établi au code du worktree de l'epic et de la branche de 85-6.
- 2026-12-16 — **Découpage** de 85-6b en 85-6b1 (cette fiche : AC [S], migration) et 85-6b2 (AC [E]) sur décision de
  l'orchestrateur (règle de splitting préventif). Aucune règle ni aucun critère ajouté ou retiré ; AC renumérotés (ancien
  numéro entre parenthèses) ; AC-16 (i18n), AC-18 (manuel) et AC-21 (tests) partagés entre les deux fiches. Statut
  `drafted`.
- 2026-12-16 — **Validation P1** (passe complète, modèle A). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  7 MEDIUM, 9 LOW**. MEDIUM remédiés : export CSV en `true`/`false` (`fmt_bool`, `fmt_opt_bool`) et non `0`/`1`
  (AC-1, AC-4) ; conversion unique `From<&CodeLu> for CodeDeMention` dans `kesh-core`, `code_de_mention` de
  `kesh-api` étant hors d'atteinte de `kesh-db` (AC-1, AC-7) ; format des vecteurs fixé avec `genre`, `chiffre`,
  `attribut`, `codes: []` pour une facture sans ligne codée (AC-5, mutation M1 observable) ;
  `reverseChargeProposed` absent hors `POST`/`PUT`/`GET` d'un brouillon, dévalidation comprise (AC-6) ; nom de
  migration provisoire, revérifié à l'étape 0 contre `main` et toutes les branches (AC-3, T0, C-6b-12) ;
  justification de Q-6b-1 (art. 196, art. 9, art. 219 bis) ; exception de l'autoliquidation aux paragraphes
  `% R481` et `% R484` du manuel (AC-15). LOW remédiés : `reverseCharge` absent au `PUT` d'un code = inchangé
  (C-6b1-3, constat croisé avec la validation de 85-6b2) ; partage de `textes_coherents.rs` (G31) entre 85-6b1 et
  85-6b2 ; `REVERSE_CHARGE_CODE_UNCHECKED` aussi sans proposition, `REVERSE_CHARGE_WITH_SWISS_VAT` précisé ;
  proposition de la validation par la même fonction qu'au brouillon ; fixture : `PSETRUE` en dernier, identifiant 31,
  sans attribut (précédent `SANSIP`) ; `update_in_tx` ; lignes des constructions `Invoice` relevées ; Q-6b-4 :
  issue P3, ouverte par l'orchestrateur ; epic à douze stories signalé ; chemin de `pied_tests.rs`. Statut laissé
  `drafted` (MEDIUM trouvés : une passe de plus est due).
- 2026-12-16 — **Validation P2** (passe complète, modèle B). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 4 LOW**. MEDIUM remédiés : lecture du corps d'un code (absent ≠ `null`, attribut effectif connu après lecture
  du code au `PUT`, règle et désactivation seule sur cette valeur, chaînes d'aide de l'extracteur) ; inventaire des
  constructions de `NewInvoice` (116) et `InvoiceUpdate` (18), absentes de T1 et d'AC-4. LOW remédiés : signatures de
  `preparer_brouillon` et du `GET` d'un brouillon (AC-6) ; phrase fausse « l'écran relit par le `GET` » après la
  dévalidation (relevé croisé de 85-6b2, repris par 85-6b2) ; `nom` de cas unique et non vide (AC-5, relevé croisé) ;
  « Dix stories » périmé dans la dérogation ; sites du nombre de codes du jeu et de `CodeLu` (T1).
- 2026-12-16 — **Validation P3** (passe complète, modèle A). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  3 MEDIUM, 9 LOW**. MEDIUM remédiés : lecture de `reverseCharge` au corps d'un code — l'alternative
  `Option<serde_json::Value>` ne distingue pas `null` d'un absent ; le désérialiseur existant `present_or_null`
  (`extractors.rs:107`) est imposé, tests au `POST` et au `PUT` (corps aplati) (AC-1) ; Monaco, territoire TVA
  français hors des vingt-sept États : proposition inchangée, manuel et vecteur `MC` (AC-5, AC-15, Q-6b1-1) ;
  copies de l'ancien texte de la mention — repli anglais de `kesh-qrbill` (`types.rs:452`) et constante
  `MENTION_AUTOLIQUIDATION` de `pdf_pied_mentions_e2e.rs:186`, lue seulement par des assertions d'absence qui
  passeraient à vide (AC-11). LOW remédiés : identifiants 1 à 30 de la fixture (AC-2) ; ventilation recomptée des
  116 `NewInvoice` et 18 `InvoiceUpdate`, `pieges.rs:576` (AC-4) ; sites du nombre de codes complétés (T1) ;
  entrées des avertissements (lignes une à une) et `vatWarnings` à l'audit (AC-8) ; attribut modifiable sur un code
  employé, `change_le_sens` non étendu (AC-1) ; recoupement Epic 70 et Epic 80 (Dev Notes) ; garde WinAnsi nommée et
  largeur du texte allemand mesurée (AC-11) ; place de l'attribut dans la conception (`tva-internationale.md` § 7,
  Contexte). Non remédié ici : noms de modèles dans les entrées P1 et P2 de ce Change Log (entrées passées, signalé
  à l'orchestrateur). Statut laissé `drafted` (MEDIUM trouvés : une passe de plus est due).
- 2026-12-16 — **Validation P4** (passe complète, modèle C). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 0 LOW**. MEDIUM remédié : Monaco — décision du coordinateur qui inverse Q-6b1-1 : la proposition et
  l'avertissement `country_not_eu` retiennent les vingt-sept États **et `MC`** par une constante neuve
  `TERRITOIRE_TVA_DE_L_UE` (28 codes ; `ETATS_DE_L_UE` de 85-6 inchangée), liste de vecteurs `territoireTvaUe`, vecteur
  `MC` + numéro → vrai, manuel (AC-5, AC-8, AC-15, Q-6b1-1, dépendances). Vérifié sans finding : `present_or_null` sous
  `#[serde(flatten)]` (le désérialiseur est appelé sur le contenu tamponné : `null` → `Some(None)`, absent → `None`) ;
  citations de code de « Ce que le code est » ; signatures de 85-6 (`mentions_du_document(codes, assujetti)`,
  `mentions_du_controle`) ; copies de l'ancien texte de la mention (catalogues, `types.rs:452`,
  `pdf_pied_mentions_e2e.rs:186`, manuel `% R480`) toutes couvertes par AC-11 et AC-15 ; Epic 101 : aucune signature
  des dépôts de factures changée. Statut `drafted` laissé (un MEDIUM trouvé : une passe de plus est due).
- 2026-12-16 — **Validation P5** (passe ciblée sur la remédiation de la P4 ; une seule lentille, contexte frais,
  lecture seule). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**. MEDIUM remédié : le manuel
  (AC-15, paragraphe des territoires exclus et de Monaco) disait que Kesh traite `MC` « comme un pays de
  l'Union » ; Monaco n'en est pas un, et la phrase, lue par un comptable, affirme un fait faux — reformulée en « comme
  le territoire TVA de l'Union, sans en faire un pays de l'Union ». LOW remédiés : l'histoire utilisateur (ligne de
  tête) disait « le client est dans l'UE » seulement, en contradiction avec AC-5 et Q-6b1-1 — « dans l'UE (ou à Monaco,
  Q-6b1-1) » ; la raison de l'exclusion de l'île de Man (Q-6b1-1) invoquait « depuis le Brexit », causalité fausse —
  reformulée en « hors de l'Union pour la TVA, non comprise dans son territoire ». Vérifié sans finding (`grep -nF`) :
  `TERRITOIRE_TVA_DE_L_UE` et `territoireTvaUe` présents aux seules lignes de AC-5, AC-8, Q-6b1-1 et Dépendances ;
  `ETATS_DE_L_UE` reste à vingt-sept (ligne des Dépendances, « 85-6 », inchangée) ; aucune occurrence résiduelle de
  `etatsDeLUe` dans cette fiche ; les occurrences de « vingt-sept » restantes sont des citations de 85-6 ou de la
  mention historique de la P3, laissée telle quelle ; le vecteur `MC` + numéro → vrai est cohérent avec AC-8
  (`country_not_eu` hors territoire seulement). Axes exercés : texte de la P4 (AC-5, AC-8, AC-15, Q-6b1-1, Dépendances,
  Change Log P4), symptôme `MC`/Monaco/`vingt-sept`/`etatsDeLUe` grepé sur les fiches 85-6, 85-6b1, 85-6b2 et l'epic.
  Non exercés : droit de l'UE en détail (le rattachement de Monaco au territoire TVA français, « art. 7 », n'est pas
  sourcé dans le dossier local : aucune occurrence de Monaco dans `kesh-gate-logs/epic-tva/*.md`), code (aucune
  remédiation de P4 ne touche le code : la constante `TERRITOIRE_TVA_DE_L_UE` n'existe pas encore). À reprendre
  ailleurs : 85-6b2, dont les lignes 64, 100 et 255 citent encore `etatsDeLUe` et dont la ligne 98 nomme la constante
  `ETATS_DE_L_UE` « miroir » (vingt-sept États et Monaco). Statut `drafted` laissé (un MEDIUM trouvé : une passe de plus
  est due).
- 2026-12-16 — **Validation P6 (ciblée sur la P5)** ; passe ciblée, modèle B ; une seule lentille, contexte frais,
  lecture seule. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Les trois remédiations de la P5
  relues : manuel AC-15 (« le territoire TVA de l'Union, sans en faire un pays de l'Union »), ligne de tête de l'histoire
  (« dans l'UE (ou à Monaco, Q-6b1-1) ») et exclusion de l'île de Man (Q-6b1-1) sont justes, cohérentes entre elles et
  avec AC-5 et AC-8, sans défaut introduit. LOW remédiés (résidus du symptôme « pays de l'UE » appliqué à `MC`, grepé
  sur la fiche) : AC-8 `no_vat_number` (« pays de l'UE » devenu « pays du territoire, `MC` compris »), AC-8
  `REVERSE_CHARGE_CODE_UNCHECKED` (« client hors de l'UE » devenu « hors du territoire TVA de l'UE »), mutation M2
  (« pays de l'UE » devenu « pays du territoire (`TERRITOIRE_TVA_DE_L_UE`) »). Non remédié, tracé : la ligne de la P5
  dit `TERRITOIRE_TVA_DE_L_UE` « présent aux seules lignes de AC-5, AC-8, Q-6b1-1 et Dépendances » ; il l'est aussi aux
  tâches (relevé daté, laissé tel quel). Fiche sœur 85-6b2 : les écarts relevés en P5 sont déjà repris (lignes 64, 98,
  100) ; rien à reprendre. Non exercés : droit de l'UE (art. 7 de la directive, statut actuel de l'île de Man, non
  sourcés dans le dossier local), code. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-16 — **Développement** (agent de développement, mode non interactif). Étape 0 relevée (horodatage
  `20261217000001` libre sur `main` et toutes les branches, gardé — C-6b-12 au registre ; aucune version publiée ne
  porte le jeu ; signatures de 85-6 conformes) ; T1 à T6 et T8 faits (Dev Agent Record). Commits `21809046f` (code,
  migration, tests) et `4e6fd488e` (spec E2E au jeu de trente et un codes), puis la documentation. Gates au dernier
  commit de code : clippy vert, nextest 9083/9083 (31 ignorés), frontend vert (Vitest 9259 tests, 525 fichiers), E2E
  partiel 16/16 ; mutations M1 à M8, M10, M11 rouges sur leurs tests nommés (M8 : la condition de catégorie est
  redondante, relevé). Choix C-6b1-4 à C-6b1-7. Statut `review`.
- 2026-12-16 — **Revue de code P1** (passe complète, modèle A ; rapport hors dépôt `85-6b1-review-p1.md`). Décompte :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW**, traités en un lot (prémisses relues au code) :
  L1 — commentaire de la règle de l'attribut (`vat_codes.rs`) : la condition de catégorie dite redondante avec
  `RateCategoryForbidden`, gardée en défense ; L2 — ventilation des tests neufs du Dev Agent Record : `mentions_tva`
  +6 net (le total, 28, était juste) ; L3 — `sprint-status.yaml` : sans objet ici (geste de l'orchestrateur) ;
  L4 — `case_autoliquidation` ignore un code incohérent en base (journalisé) au lieu de faire échouer le `GET` d'un
  brouillon, comme `code_de_mention` du PDF ; test `un_code_incoherent_n_empeche_pas_la_proposition` (contraintes
  suspendues le temps de poser le code) ; L5 — rappel testé dans les quatre langues ; l'avoir est dans la langue de
  l'installation (C-6-7), testé dans celle des tests (français), même chemin de rendu ; L6 — relance de
  l'installation sur une société aux trente codes d'avant : seul le code dédié arrive, avec l'attribut (test) ;
  L7 — **corrigé côté serveur sur décision du coordinateur** (au lieu d'une note pour 85-6b2) : au `PUT` d'une
  facture, `reverseCharge` se lit par `present_or_null` — absent = valeur enregistrée gardée, `null` = proposition,
  booléen = choix (C-6b-7 inversé, C-6b-6 annoté, commentaire de l'`UPDATE` de `unvalidate`,
  `docs/api-external.md`) ; tests des trois cas dans `brouillon_porte_la_case_et_sa_proposition` ; mutation
  « absent = `null` » → ce test rougit (l. 193, `p1-mut-l7`) ; L8 — `docs/api-external.md` : `addressCountry`,
  `vatNumber`. Aucun rejet, aucune issue. Production touchée : `vat_codes.rs` (commentaire),
  `sale_documents_vat.rs`, `routes/invoices.rs`, `repositories/invoices.rs` (commentaire). Gates : fmt vert ; clippy
  `-D warnings` vert (`clippy-p1`) ; nextest complète **9084/9084**, 31 ignorés (`review-p1`) ; ciblée sous mutation
  20/21 (la rouge attendue). Frontend et écran non touchés : ni `front.sh` ni E2E.
- 2026-12-16 — **Revue de code P2** (passe ciblée sur la remédiation P1, modèle B ; rapport hors dépôt
  `85-6b1-review-p2.md`). Décompte : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, tous deux du périmètre, sans
  production : (1) textes d'AC-6, d'AC-16 et de C-6b1-3 qui disaient encore « absent = `null` » au `PUT` d'une
  facture — réécrits à la règle de L-7 (absent = valeur gardée, `null` = proposition, booléen = choix) ; les entrées
  datées du Change Log ne sont pas touchées ; (2) test ajouté à `brouillon_porte_la_case_et_sa_proposition` : case
  enregistrée à `NULL`, `PUT` sans le champ → `NULL` gardé en base, proposition toujours rendue. Gate : nextest ciblée
  `binary(invoice_reverse_charge_e2e)` **8/8** (`review-p2b` ; un premier passage, `review-p2`, avait rougi sur une
  assertion de version fausse du test neuf — le corps retirait une ligne, ce n'était pas un no-op —, assertion
  remplacée par la lecture de la colonne). **Boucle close.** Statut `done`.
- 2026-12-18 — Annotation (décision du coordinateur) : la migration de 85-2 est renommée de `20261214000001` en
  `20261216000001_vat_documents.sql`, avant publication, pour passer après `20261215000001_vat_return_payment.sql`
  publiée par la v0.27.0 (l'Epic 87 a pris `20261219000001`, l'horodatage `20261216000001` est libre). Les phrases
  vivantes de cette fiche portent le nouveau nom ; les relevés datés (Completion Notes, validations, C-6b-12) gardent
  l'ancien. L'ordre reste `20261216000001` (85-2) puis `20261217000001` (cette story).
