# Story 119-1 : doublons de factures fournisseur, contacts, PDF et serveur (lot de 11 bugs simples)

Status: done

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-1*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Ni migration, ni changement d'API, ni code de TVA.*

## Story

En tant qu'utilisateur de Kesh,
je veux qu'une facture fournisseur déjà saisie soit reconnue même collée depuis un PDF, que mes contacts et mes factures gardent leurs accents et leurs signes, et que les textes larges restent dans leur colonne,
afin de ne pas payer deux fois ni envoyer un document abîmé.

## Comment lire cette fiche

- **Une section par issue, indépendante des autres** : retirer une section ne change rien aux autres, sauf mention contraire.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), son test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot** : règle à décider, code d'erreur neuf, module inattendu, défaut né du correctif. On l'écrit au Change Log, on ne l'enrichit pas.
- Ordre de développement : celui des sections. **#1400 puis #942 viennent en dernier et sortent les premières** si la story tarde. § 9 passe avant § 11 ; si § 9 sort, § 11 sort aussi.

| Issue | Prio | Fichier de production | Verdict |
|---|---|---|---|
| #1415 | P4 | `kesh-core/src/payment_text.rs` | retenue, en tête |
| #1416 | P4 | même fonction | retenue |
| #946 | P2 | `kesh-db/src/version.rs`, `kesh-api/src/main.rs` | retenue |
| #2290 | P2 | `kesh-db/.../company_dunning_settings.rs` | retenue |
| #1407 | P4 | `kesh-api/src/helpers.rs` | retenue |
| #1411 | P4 | `kesh-api/src/helpers.rs`, `address_input.rs` | retenue, à reproduire d'abord |
| #2178 | P4 | `kesh-qrbill/src/pdf.rs` | retenue |
| #1229 | P4 | même fichier | retenue |
| #2296 | P2 | `kesh-payment/src/pain001/mod.rs` | ajoutée par la validation P1 ; **#942 ne part pas sans elle** |
| #1400 | P3 | `kesh-qrbill/src/pdf.rs` | retenue **en partie** : le grec et le cyrillique restent ; hors de l'objectif |
| #942 | P3 | `kesh-qrbill/src/texte.rs`, `validation.rs` | retenue **sauf « … »**, qui reste refusé ; la moins simple du lot |

Cinq modules de production : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-qrbill`, `kesh-payment`. **#1442 (`kesh-report`) est passée à la 119-5**, pour tenir cette borne.

## § 1 — #1415 : un caractère invisible cache un doublon

**Défaut.** `normalize_supplier_invoice_number` (`crates/kesh-core/src/payment_text.rs:44-47`) ne retire que les blancs de `is_payment_blank` (`:24-26`). Un numéro collé qui porte U+00AD, U+2060, U+200C ou U+200D n'est pas reconnu comme le même. Les marques de direction (U+202A à U+202E, U+2066 à U+2069) et les invisibles U+180E, U+034F et U+3164 non plus.

**Voulu.** Ces caractères ne distinguent pas deux numéros. Un numéro qui n'est fait que d'eux vaut « sans numéro ».

**Correctif.** Dans cette fonction seule, retirer tout caractère pour lequel `is_invisible(c) || is_hidden_format(c)` (`crate::text`, `text.rs:40-45` et `:86`), au lieu de passer par `normalize_payment_field`. Le premier contient les sept blancs et les quatre premiers signes ; le second, les autres. C'est le couple du § 5. `is_payment_blank` et `normalize_payment_field` **ne changent pas** : l'écran les tient à l'identique (IBAN). Mettre à jour l'en-tête du module, qui dit que la comparaison emploie l'ensemble des blancs.

Le numéro enregistré ne change pas. Les factures déjà saisies sont couvertes : `find_duplicate` normalise les deux côtés (`crates/kesh-db/src/repositories/supplier_invoices.rs:721-745`), la modification d'un brouillon aussi (`:1528-1530`).

**Test rouge.** `payment_text.rs` : « FA{c}2026-1 » a la forme `fa2026-1` pour chacun des quatre signes, puis pour un signe de chaque autre famille (U+202A, U+202E, U+2066, U+2069, U+180E, U+034F, U+3164) ; un numéro fait du seul U+00AD rend `None`. `hors_de_l_ensemble_rien_n_est_retire` et `les_sept_blancs_de_l_ensemble_ecrit` restent verts, non modifiés.

## § 2 — #1416 : tirets, chiffres pleine chasse et accents composés

**Défaut.** Même fonction : aucune forme Unicode n'est rapprochée. « FA‑12 » (U+2011) et « FA-12 » passent pour deux numéros.

**Voulu (réponse de Guy, bornée par l'orchestrateur le 2026-12-27).** Sont le même numéro : un accent composé ou décomposé ; un signe pleine chasse et son équivalent ordinaire (« １２ » et « 12 ») ; un tiret typographique et « - ». **Les exposants restent distincts** : « A² » n'est pas « A2 ». Le refus est sans appel à la saisie : un faux doublon bloquerait une vraie facture. **Donc pas de NFKC**, contrairement à ce que propose le fichier d'epic.

**Correctif.** Dans la même fonction, dans cet ordre :

1. retirer les invisibles (§ 1) ;
2. replier caractère par caractère : U+FF01 à U+FF5E vers U+0021 à U+007E (même écart, `0xFEE0`) ; U+2010 à U+2015 et U+2212 vers « - » ;
3. composer en NFC (`unicode-normalization` est déjà une dépendance de `kesh-core`) ;
4. `to_lowercase()`.

L'ordre compte : un invisible ou une lettre pleine chasse devant un accent empêcherait la composition.

**Test rouge.** `payment_text.rs`, une table : `FA‑12`, `FA–12`, `FA−12`, `ＦＡ－１２` égalent `FA-12` ; `É1` composé égale `É1` décomposé. Contre-preuves : `A²` ≠ `A2`, `№1` ≠ `No1`, `15-b` ≠ `15b`. Un cas dans `crates/kesh-db/tests/supplier_invoice_duplicate.rs`, à côté des appels directs de `find_duplicate` (`:1290`) : « FA-12 » saisi, « FA‑12 » jugé, règle 1.

**Si § 1 sort**, § 2 garde l'étape `normalize_payment_field` à la place de l'étape 1.

**Manuel (§ 1 et § 2).** `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex:45-47` : « les espaces, les majuscules et les caractères invisibles ne comptent pas ; un tiret long et un tiret court, un chiffre pleine chasse et un chiffre ordinaire, un accent composé ou décomposé sont les mêmes signes. Un exposant reste distinct : « A² » n'est pas « A2 ». »

Rien à ajouter sur les paires déjà saisies : les règles écrites restent justes. Une facture validée repasse en brouillon sans contrôle, une annulée sur confirmation (`supplier_invoices.rs:2264-2284`), et une modification n'est contrôlée que si le fournisseur, le numéro normalisé, la date ou le total change (`:1528-1534`).

**Guide de l'API.** `docs/api-external.md:2086` : « comparé sans blancs ni casse » devient « comparé sans blancs, caractères invisibles ni casse, tirets typographiques, pleine chasse et accents décomposés ramenés à leur forme ordinaire ». `:4123` : « (comparé comme ci-dessus) », sans répéter la règle.

## § 3 — #946 : MariaDB trop ancien, rien ne le dit au démarrage

**Défaut.** Aucune lecture de `VERSION()` dans `crates/`. Le tri par numéro interne emploie `NATURAL_SORT_KEY` (`supplier_invoices.rs:350`, `:353`), absent avant MariaDB 10.7 : cette liste rend alors 500, sans explication.

**Voulu.** Un avertissement au journal, au démarrage. Kesh démarre quand même.

**Correctif.** Dans `crates/kesh-db/src/version.rs` : une fonction pure qui lit majeur et mineur au début de la chaîne et dit si elle est sous 10.7 (chaîne illisible : `None`), et une fonction qui exécute `SELECT VERSION()`. Appel dans `crates/kesh-api/src/main.rs`, une fois le pool ouvert (après `:138`), avant les migrations : `tracing::warn!` avec la version lue, le minimum (10.7) et la conséquence. Une lecture qui échoue ou une chaîne illisible ne bloque rien et n'avertit pas.

**Test rouge.** Unitaire sur la fonction pure : `10.6.18-MariaDB` et `10.3.39-MariaDB-log` sont trop anciennes ; `10.7.0`, `10.11.6-MariaDB-ubu2204`, `11.4.2-MariaDB` non ; chaîne vide ou « abc » : `None`. `10.11` tue la comparaison de texte. Un `#[sqlx::test]` lit la version du serveur de test : pas trop ancienne.

**Manuel.** le plancher est déjà écrit à `mise-a-jour-de-kesh.tex:432` (« MariaDB 10.7 au minimum »), que la TVA et l'Epic 41 modifient : ne pas y toucher, ne pas répéter la règle. À `docs/manual/fr/chapitres/administration/prerequis-systeme.tex:49`, une phrase qui y renvoie : « Sous une version trop ancienne (\S…), Kesh démarre, l'écrit au journal, et la liste des factures fournisseur triée par numéro interne échoue. » Si ce paragraphe n'a pas d'étiquette à citer, renvoyer au chapitre.

## § 4 — #2290 : un niveau créé par l'API bloque la liste des rappels

**Défaut** (reproduit par l'issue). `ensure_seeded_in_tx` (`crates/kesh-db/src/repositories/company_dunning_settings.rs:334-360`) insère les niveaux 1 à 3 tant que `seeded_at` est vide, sans regarder ceux qui existent. Le niveau 1 créé d'abord par `POST /dunning-levels` heurte l'unicité : la liste des rappels et leurs réglages rendent 409 à chaque appel.

**Voulu.** Si la société a déjà au moins un niveau, Kesh n'en ajoute aucun et note le semis comme fait. Les niveaux de l'utilisateur ne changent pas. *(Tranché au fichier d'epic : Kesh n'invente pas de rappels que l'utilisateur n'a pas voulus.)*

**Correctif.** Après le contrôle de `seeded_at` (`:341-343`), lire dans la transaction s'il existe un niveau pour la société ; n'exécuter la boucle d'insertion que s'il n'y en a pas ; poser `seeded_at` dans les deux cas. Le verrou de société, pris en première ligne, sérialise déjà création et semis (`routes/dunning_levels.rs:122`). Mettre le commentaire de la fonction à jour.

**Test rouge.** `crates/kesh-db/tests/company_dunning_settings_repository.rs` : créer un niveau (délai 20) par `dunning_levels::create_for_company`, puis semer : succès, `seeded_at` posé, **un seul** niveau, délai 20. Rouge aujourd'hui (violation d'unicité). Un test HTTP dans `crates/kesh-api/tests/dunning_config_e2e.rs` joue l'ordre de l'issue : `POST` d'un niveau, puis `GET /company/dunning-settings` et `GET /dunning/reminders` rendent 200.

**Voisinage.** La 118-8 ajoute une constante en tête du même fichier et des tests au même fichier de tests : blocs distincts.

**Manuel.** `docs/manual/fr/chapitres/administration/premier-demarrage.tex:224` (R1446) : « … sans frais, sauf si un niveau existe déjà : il n'en ajoute alors aucun. »

## § 5 — #1407 : un nom fait de caractères cachés est accepté

**Défaut.** `optional_visible` (`crates/kesh-api/src/helpers.rs:78`) ne juge que `is_invisible`. Un nom fait seulement de U+2066, U+202A, U+180E, U+034F ou U+3164 est enregistré et s'affiche vide.

**Voulu.** Refusé, avec le message et le code d'aujourd'hui.

**Correctif.** `rogne.chars().all(|c| is_invisible(c) || is_hidden_format(c))` (`kesh_core::text`, `text.rs:86`). Un texte qui mêle visible et caché passe toujours. Contacts, personnes de contact et assistant sont couverts par cette seule fonction.

**Test rouge.** Étendre `optional_visible_refuses_only_the_entirely_invisible_1343` (`helpers.rs:191`) : un cas par famille, et un mélange (`\u{AD}\u{2066}`). Contre-preuves : « Jean\u{2066} » et un emoji simple passent inchangés.

**Manuel.** `carnet-d-adresses.tex:16` et `:73` : à la parenthèse, ajouter « marques de direction ». `onboarding.tex:139` dit déjà « caractères invisibles » : inchangé.

## § 6 — #1411 : un nom ou une adresse en forme décomposée perd ses accents au PDF

**Défaut.** Un « é » venu d'un texte copié sur macOS peut être fait de deux signes. Les articles et les lignes de facture le composent en NFC (`routes/products.rs:312`, `routes/invoices.rs:690`, `:736`) ; les noms (`helpers.rs:74-84`) et les adresses (`address_input.rs:88-96`) ne sont que rognés. L'accent isolé n'a pas de signe dans la police du PDF : il disparaît.

**Étape 0.** L'issue n'a pas reproduit le défaut. Le faire au PDF, non par l'API : dans les tests de `kesh-qrbill/src/pdf.rs`, rendre par `generate_credit_note_pdf_with_date` un avoir au nom de « Rene\u{0301} » et chercher « René » à l'imprimé. S'il s'y trouve, l'issue sort, avec la preuve. Une QR-facture ne convient pas : elle **refuse** ce nom aujourd'hui (`check_charset`), elle ne l'abîme pas. C'est le § 11, qui compose à l'émission, qui rend ce test vert : il se commite avec lui, et sort avec lui. Le correctif ci-dessous se prouve par le test rouge de l'API.

**Voulu.** Nom et adresse sont enregistrés composés. **Le numéro de client ne change pas** : il porte une règle d'unicité (`normalize_optional`, `contacts.rs:335`, reste intact). Un contact déjà enregistré se corrige à son prochain enregistrement.

**Correctif.** Composer en NFC le texte rendu par `optional_visible`, et les quatre champs de `StructuredAddressInput` **avant** le contrôle de longueur (`check_lengths`, `:61-66`) comme à la construction (`build`, `:88-96`), par une petite fonction commune « rogner et composer ». Les adresses de l'assistant et de la société en profitent, comme le prénom et le nom de l'assistant. **La raison sociale, non** : elle ne passe pas par `optional_visible` (`onboarding.rs:551`, `body.name.trim()` ; `companies.rs`). Ses accents décomposés sont composés à l'émission, par les § 9 et 11 ; `onboarding.rs` appartient à la 119-2 et ne change pas ici.

**Test rouge.** `crates/kesh-api/tests/contact_field_lengths_e2e.rs` ou un fichier neuf : créer un contact « Rene\u{0301} », localité « Neucha\u{0302}tel » ; la réponse porte les formes composées. Unitaire dans `address_input.rs` : une localité de 35 lettres visibles dont une décomposée est acceptée. Contre-preuve : le numéro de client décomposé est rendu tel que saisi.

**Manuel.** Rien : aucune règle visible, l'utilisateur voit le même texte.

## § 7 — #2178 : le numéro de client sort de la marge

**Défaut.** `build_meta_lines` borne la ligne du client à 32 **caractères** (`crates/kesh-qrbill/src/pdf.rs:395`, `:461-462`). Des capitales larges mesurent 76 à 82 mm pour 70 disponibles.

**Voulu.** La ligne reste dans sa colonne. Une ligne qui tient aujourd'hui s'imprime **à l'identique**.

**Correctif.** Garder la borne de 32 caractères, puis raccourcir encore si la ligne dépasse `META_LARGEUR` : une fonction `tronquer_a_largeur(texte, largeur, taille)` qui ôte des caractères en fin jusqu'à ce que le texte suivi de « … » tienne (`largeurs::largeur_mm`). Ne pas remplacer la borne par la seule largeur : des textes étroits s'imprimeraient plus longs qu'aujourd'hui. Réécrire les commentaires qui avouent l'angle mort (`:390-394`, `:441-444`).

**Test rouge.** Réécrire `une_ligne_de_client_en_capitales_larges_reste_une_seule_entree` (`:5229`), qui épingle le débordement : une seule entrée, finie par « … », de largeur ≤ `META_LARGEUR`, et la ligne suivante un pas plus bas. `an_overlong_client_number_is_truncated_on_the_whole_line` (`:5106` et suivantes) reste vert, non modifié.

## § 8 — #1229 : les coordonnées de la société débordent sur le bloc de droite

**Défaut.** Même cause : 46 caractères (`pdf.rs:354`, `:803-804`) pour les 100 mm qui séparent la marge du bloc de droite.

**Correctif.** La fonction du § 7, à 98 mm (`META_X` − 20 − 2 mm d'écart), par une constante nommée, après la borne de 46 caractères. Si § 7 sort, la fonction naît ici.

**Test rouge.** Unitaire : 46 « W » en 9 pt, la chaîne imprimée tient dans 98 mm et finit par « … » ; une adresse électronique de 46 minuscules sort inchangée. Le commentaire de calibrage (`:335-353`) se réduit à ce qui reste vrai.

**Manuel (§ 7 et § 8).** `facturation.tex`, § *Ce que le PDF imprime* : « Le numéro de client et les coordonnées de l'entreprise trop larges pour leur colonne s'impriment coupés, suivis de « … » ; les fiches gardent la valeur entière. »

## § 9 — #2296 (issue neuve) : un signe typographique rend le fichier pain.001 non conforme

*Bug P2, trouvé par la validation P1. L'orchestrateur ouvre l'issue ; le commit la cite. **§ 11 (#942) ne part jamais sans cette section** : elle laisserait entrer plus de noms fautifs dans le fichier.*

**Défaut, déjà présent.** `leaf()` (`crates/kesh-payment/src/pain001/mod.rs:111`) écrit les textes tels quels. Le schéma de SIX n'admet que le latin de base, Latin-1, le latin étendu A et « €ȘșȚț », sans aucun caractère de contrôle ni invisible (`SPSText`, `pain.001.001.09.ch.03.xsd:1553-1557`). Joué à `xmllint` sur la fixture du dépôt, au nom du fournisseur :

- refusés : U+2018, U+2019, « “ », « ” », « „ », « – », « — », « − », « … », U+202F, U+00AD, tabulation, accent décomposé, grec, cyrillique, emoji ;
- admis : U+00A0, « Œ ».

« L’Atelier », avec l'apostrophe d'un traitement de texte, suffit donc. La banque peut rejeter le lot entier. Ni montant ni compte faux.

**Voulu.** Le fichier écrit le signe ordinaire à la place du signe typographique. Les noms déjà enregistrés sont couverts ; les fiches ne changent pas.

**Correctif, à l'écriture du fichier.** Dans `pain001/mod.rs`, une fonction privée `texte_du_fichier(s)`, dans cet ordre :

1. remplacer ou retirer, caractère par caractère :

| Signe | Devient |
|---|---|
| U+2018 à U+201B, U+2032, U+2039, U+203A | `'` |
| U+201C à U+201F, U+2033 | `"` |
| U+2010 à U+2015, U+2212 | `-` |
| U+2026 | `.` (un seul point : aucun remplacement n'allonge le texte) |
| tout autre blanc hors du jeu (tabulation, saut de ligne, U+202F…) | une espace |
| autres contrôles, U+00AD, U+034F, U+061C, U+115F, U+1160, U+17B4, U+17B5, U+180B à U+180F, U+200B à U+200F, U+202A à U+202E, U+2060 à U+206F, U+3164, U+FE00 à U+FE0F, U+FEFF, U+FFA0 | retiré |

2. composer en NFC ;
3. rogner les blancs de bord.

`generate_pain001` l'applique **avant `check_len`** aux quatre textes libres : `initiating_party`, `debtor_name`, `creditor_name` et la communication (`PaymentReference::Unstructured`). La longueur se juge donc sur le texte écrit, jamais plus long que le texte enregistré (en alphabet latin) : aucun lot qui se télécharge aujourd'hui n'est refusé demain. Une communication devenue vide n'écrit pas de `RmtInf`. Les identifiants, les IBAN et la référence QRR ne passent pas par là. Kesh n'écrit aucune adresse dans ce fichier.

**La table n'est pas partagée avec `texte_code` (§ 11).** `kesh-payment` est une crate publiable sans dépendance interne (`architecture.md`, § *Validation*) : y ajouter `kesh-core` romprait cette règle. Les deux tables diffèrent d'ailleurs : la QR-facture refuse « … » et les guillemets bas, le fichier ne refuse rien. Forme la plus simple : une petite table ici, et `unicode-normalization` (déjà au `Cargo.lock`) en dépendance de `kesh-payment`. Un commentaire dans chacune nomme l'autre.

**Tests.** Rouges d'abord :

- `crates/kesh-payment/tests/pain001_xsd.rs`, par `xmllint` (`assert_valid`) : un lot dont les noms et la communication portent **chaque signe de la table** ; dont, nommés, les sept signes neufs du § 11 et un accent décomposé ;
- unitaires : `texte_du_fichier` par paires littérales ; 69 lettres et « … » → accepté, 70 caractères, fini par un point.

`pain001_special_chars.rs` et `golden_file_matches` restent verts, non modifiés : aucun de ces signes n'y figure.

**Un fichier déjà téléchargé est gardé et rendu tel quel** (`payment_batches.rs`, `pain001_xml`) : seuls les premiers téléchargements changent.

**Ce que la section ne règle pas : les caractères qu'on ne sait pas remplacer** (grec, cyrillique, emoji, « ™ », « • », « № », ligature « ﬁ », pleine chasse, vietnamien). Aujourd'hui, Kesh les écrit tels quels, le fichier n'est pas conforme et rien ne le dit. La section garde ce comportement et le dit au manuel ; la règle se décide ailleurs (§ *Question au Project Lead*).

**Manuel.** `factures-fournisseurs-et-paiements.tex`, § *Paiements par fichier pain.001* : « Dans le fichier, l'apostrophe et les guillemets typographiques deviennent droits, les tirets longs un trait d'union, « … » un point ; les caractères invisibles disparaissent. Vos fiches ne changent pas. Tout autre signe que les lettres latines d'Europe et la ponctuation courante (grec, cyrillique, emoji, « ™ », ligature « ﬁ »…) y reste tel quel : votre banque peut refuser le fichier. »

Et au § *Le compte débité*, second alinéa, qui dit déjà qu'un fichier gardé est rendu tel quel et ce qu'il faut faire s'il est refusé : y ajouter le cas d'un fichier téléchargé avant la mise à jour avec un signe typographique, **sans récrire la procédure**.

## § 10 — #1400 : « Remise −50 » s'imprime « Remise 50 »

*Étendu en revue de code P1 à deux autres signes absents de la police, U+2012 et U+2015 : cinq signes en tout, dans le code comme au manuel (R184).*

**Défaut.** `texte_de_commentaire` (`crates/kesh-qrbill/src/pdf.rs:2499-2525`), qui sert aux commentaires **et** aux désignations chiffrées, retire tout signe absent de la police : U+2212, U+2010 et U+2011 disparaissent. Le sens change.

**Voulu (Guy).** Ces trois signes s'impriment « - ».

**Correctif.** Un bras de plus dans le `match` de cette fonction : `'\u{2212}' | '\u{2010}' | '\u{2011}' => texte.push('-')`. **Pas dans `texte::repli`**, table close de 125 lettres que des tests comptent. U+2013 et U+2014 sont dans la police et restent tels quels.

**Test rouge.** Unitaire : `lignes_de_designation("Remise \u{2212}50")` rend `["Remise -50"]`, de même les deux tirets, et `lignes_de_commentaire`. Une facture figée garde son PDF ; une facture non figée change, ce que Guy accepte.

**Manuel.** `facturation.tex:704` : retirer le conseil d'écrire le signe moins au clavier, devenu faux, et **garder la rubrique `\keshmiseenoeuvre`**, que le guide de rédaction impose, avec une phrase : « Rien à faire : le PDF se produit tel quel. » ; R184 : les trois signes s'impriment par un trait d'union ; R185 : retirer « signe moins « − » » de la liste.

**Reste ouvert.** Le grec et le cyrillique disparaissent toujours. Cette part a son issue, #2298 (« Plus tard »).

## § 11 — #942 : la QR-facture refuse les guillemets courbes et le tiret demi-cadratin

**Défaut.** `est_caractere_qr` (`crates/kesh-qrbill/src/validation.rs:333-343`) n'ajoute au jeu officiel que U+2019 et U+2014, que `texte_code` replie (`texte.rs:28-40`). Un nom collé d'un traitement de texte bloque la facture. Un accent décomposé aussi.

**Voulu.** Acceptés et repliés, au code QR comme à l'imprimé du nom et de l'adresse :

| Saisi | Devient |
|---|---|
| U+2018 | `'` |
| U+201C, U+201D | `"` |
| U+2013, U+2010, U+2011, U+2212 | `-` |
| lettre et accent décomposés | lettre composée (NFC) |

**« … » (U+2026) reste refusé, et le manuel le dit** (tranché le 2026-12-27) : trois points allongent le texte. Une valeur acceptée à 70 caractères en ferait 72 au code, et la saisie du nom de la société (`companies.rs:523`) l'accepterait pour que la facture la refuse. `texte_code` garde ainsi sa promesse de ne jamais allonger.

**Correctif.**

1. `est_caractere_qr` admet les sept signes neufs.
2. `check_charset` et `first_qr_refused_char` parcourent `value.nfc()`.
3. `texte_code` compose en NFC, puis replie. `texte_imprime` en part déjà.
4. `unicode-normalization` devient une dépendance de `kesh-qrbill` (déjà au `Cargo.lock`, par `kesh-core`).

Les longueurs se jugent comme aujourd'hui, sur la valeur saisie : le texte replié n'est jamais plus long. La route du nom de la société et l'adresse de l'assistant suivent sans changer, par `first_qr_refused_char`.

**Tests.** Rouges d'abord : paires neuves dans `texte_code_paires_litterales` ; `check_charset` admet les sept signes et « e\u{0301} ». `refus_maintenus` (`validation.rs:819`) garde U+2026 et « 张 », perd les quatre autres.

**Le caractère « – » sert d'exemple de refus dans d'autres tests.** Le remplacer par « → » (U+2192), toujours refusé :

- `validation.rs:868-869` ; `invoice_pdf_service.rs:2753` (module de tests) ;
- `kesh-api/tests/invoice_pdf_e2e.rs:993-1000` et `:1065-1070` ; `invoice_frozen_pdf_e2e.rs:1227`, `:1239` ; `invoice_send_email_e2e.rs:2466-2497` et `:2621` ;
- `frontend/tests/e2e/invoice-qr-caracteres.spec.ts:84-92` et `reminder-batch-refus-pdf.spec.ts:5`, `:50`, `:64`.

**Un test d'imprimé change d'attente** : `avoir_texte_ordinaire_inchange` (`kesh-qrbill/src/pdf.rs:4246-4270`) attend « Pia – Rutschmann » ; il attendra « Pia - Rutschmann », et son commentaire suit.

**Commentaires à mettre à jour** : `est_caractere_qr` (« deux additions », `validation.rs:328`), `texte_code` et l'en-tête de `texte.rs`, `jeu_du_paragraphe_4_1_1_balaye` (« seules additions », `:761`), dont le balayage doit aussi couvrir les sept signes neufs ; avec § 10, celui de `texte_de_commentaire`, dont la liste gagne les trois signes imprimés « - ».

Les tests qui ne font que mettre en forme un message déjà reçu (`invoice_pdf_service.rs:2428`, tests unitaires du frontend) ne changent pas.

⚠️ **Trois de ces fichiers sont changés ailleurs** : `invoice_pdf_service.rs` par la TVA (une ligne, autre endroit), la 118-8 et l'Epic 115 du contributeur (en cours, routes de la facture et du PDF), `invoice_pdf_e2e.rs` par l'Epic 41, `invoice_send_email_e2e.rs` par la 118-8. Le fichier d'epic annonçait « aucun fichier commun » : c'est faux pour cette issue. Les remplacements sont d'un caractère. **Si l'on veut tenir la promesse, #942 sort du lot.**

**Manuel.** `facturation.tex` : R170 (liste des signes repliés), R172 (« Kesh refuse toujours les points de suspension en un seul signe (…) : écrivez trois points ; et les guillemets „ ‚ ‹ › : écrivez " ou « » »), R173 (l'exemple « – » (U+2013) devient « → » (U+2192)), R187.

## Contrainte commune : les empreintes du rendu

`crates/kesh-qrbill/tests/rendu_avant_apres.rs` et `rendu_numero_long.rs` sont changés par la TVA : ils restent **verts et non modifiés**. Relu à la rédaction, ici et sur la branche de la TVA (`8e056edc9`) : aucun signe des § 10 et 11 n'y figure. Si une empreinte bouge, la section en cause sort.

## Tâches

- [x] 0. Rejouer les prémisses des onze sections ; reproduire #1411 au PDF d'un avoir (§ 6) ; reporter les numéros des issues à venir (#2296, #2297, #2298).
- [x] 1 à 11. Une par section : test rouge, correctif, manuel, commit.
- [x] 12. Greper chaque symptôme corrigé (commentaires, manuels, tests) ; cocher la règle « manuel » de chaque section.
- [x] 13. Contrôle de recoupement : `git diff --name-only` de la story contre les branches de la TVA, de l'Epic 41, de l'Epic 115 et de l'Epic 118.
- [x] 14. Gate Rust complet et E2E complet à la clôture ; `textes_coherents` lancé, non modifié.
- [x] 15. PDF avant et après (désignation « −50 », numéro de client en capitales, coordonnées larges, nom entre guillemets courbes), et un pain.001 au nom « L’Atelier », validé par `xmllint`, hors du dépôt, données inventées.

## Notes de version (à reprendre au CHANGELOG)

- ⚠️ **Contrat de l'API : des appels jusqu'ici acceptés sont refusés.** Ni route, ni champ, ni code d'erreur neufs.
  - `POST /api/v1/supplier-invoices`, `PUT /api/v1/supplier-invoices/{id}`, `POST /api/v1/imported-supplier-invoices/{id}/complete` et `POST /api/v1/supplier-invoices/{id}/unvalidate` : un numéro du fournisseur qui ne diffère de celui d'une autre facture non annulée du même fournisseur, de la même année, que par un caractère invisible, un tiret typographique, un signe pleine chasse ou un accent décomposé rend `409 SUPPLIER_INVOICE_DUPLICATE`. Au repassage en brouillon d'une facture annulée (`unvalidate`), `confirmNotDuplicate: true` lève le refus ; aux trois autres, rien ne le lève : si c'est une autre facture, ajoutez un caractère visible au numéro (« 15-b »).
  - Mêmes routes : un numéro fait seulement de caractères invisibles vaut absent. Même fournisseur, même date et même total qu'une autre facture rendent alors `409 SUPPLIER_INVOICE_PROBABLE_DUPLICATE`, que `confirmNotDuplicate: true` lève.
  - `POST /api/v1/contacts`, `PUT /api/v1/contacts/{id}`, `POST /api/v1/contacts/{id}/persons` et `PUT /api/v1/contact-persons/{id}` : un prénom, un nom ou une raison sociale, et à `POST /api/v1/onboarding/coordinates` un prénom envoyé sans nom ou l'inverse, fait seulement de caractères cachés que Kesh laissait passer (marques de direction, remplissages hangûl…) rend `400 VALIDATION_ERROR`. Envoyez un nom visible.
- La règle du même numéro de facture fournisseur s'élargit : comparé jusqu'ici sans blancs ni casse, le numéro l'est aussi sans caractères invisibles, et les tirets typographiques, les signes pleine chasse et les accents décomposés y valent leur forme ordinaire. À écrire aussi dans l'entrée de la release au manuel d'administration (`mise-a-jour-de-kesh.tex`), sans toucher à celle de l'ancienne version.
- Sur le PDF, le signe moins et les tirets insécables s'impriment ; le numéro de client et les coordonnées ne débordent plus.
- Le fichier de paiement pain.001 écrit les apostrophes, guillemets et tirets typographiques en signes ordinaires : la banque ne le rejette plus pour cela. Un fichier déjà téléchargé ne change pas : s'il a été refusé, un administrateur annule le lot.
- La QR-facture accepte les guillemets courbes, l'apostrophe ouvrante et le tiret demi-cadratin.
- Un nom ou une adresse aux accents décomposés s'enregistre et s'imprime avec ses accents ; un nom fait seulement de caractères cachés est refusé.
- Un niveau de rappel créé par l'API avant la première ouverture ne bloque plus la liste des rappels.
- Kesh signale au journal une version de MariaDB trop ancienne.

## Angles morts assumés

- § 2 : ligatures, exposants, indices et chiffres encerclés restent distincts.
- § 1 : les caractères d'usage privé et non attribués restent distincts : deux numéros qui ne diffèrent que par eux ne sont pas rapprochés, et le contrôle ne les signale pas.
- § 1 : U+00AD peut tenir la place d'un vrai trait d'union dans un PDF : « FA\u{AD}12 » égale « FA12 », non « FA-12 ».
- § 4 : un niveau créé par l'API puis supprimé avant toute lecture laisse semer les trois niveaux.
- § 9 : un nom fait des seuls caractères retirés donnerait un `Nm` vide, refusé par le schéma ; § 5 empêche d'en saisir de nouveaux.
- § 9 : un nom de fournisseur de plus de 70 caractères bloque le téléchargement, comme aujourd'hui : défaut à part, #2297, v0.31.0.
- § 9 : au rapprochement bancaire, la communication d'un relevé (« FA-2026 ») ne ressemble plus à une référence enregistrée avec un tiret typographique (« FA–2026 ») : la désignation ne compte plus dans la proposition ; au besoin, la facture se rattache à la main. Rien ne régresse : un tel fichier n'était pas conforme.
- § 6 : l'écran des réglages compte les signes du nom de la société avant composition : un nom décomposé de 70 lettres au plus, mais de plus de 70 signes, y est refusé, alors que le serveur l'accepterait. Refus visible, rien de faux n'est enregistré.
- § 6 : une raison sociale de la société déjà enregistrée avec un accent décomposé le perd en tête des rapports jusqu'à ce qu'on l'enregistre de nouveau.
- § 8 : une coordonnée de 98 à 100 mm perd sa fin, alors qu'elle s'imprimait entière sans toucher le bloc de droite. Rare (capitales larges), assumé pour garder un écart.
- § 7 et § 8 : une valeur coupée perd sa fin à l'imprimé ; la fiche la garde.
- § 10 : hors des commentaires et des désignations (téléphone, conditions de paiement, unité), ces signes disparaissent toujours. De même U+2012 et U+2015 au nom et à l'adresse d'un avoir ; sur une facture, ils sont refusés avec un message.
- § 11 : un avoir n'est pas figé : réimprimé, un avoir déjà émis montre au nom et à l'adresse les signes ordinaires. Sans effet sur les comptes.
- § 11 : les guillemets allemands bas (U+201E, U+201A) et les guillemets simples U+2039, U+203A restent refusés, avec un message qui nomme le signe.

## Question au Project Lead

**Aucune pour cette story.** Q1 en est sortie : elle est portée par #2297 (v0.31.0), sur les noms que le lot ne peut pas écrire (plus de 70 caractères), où la règle « écarter la facture du lot » est posée à Guy. Rappel de la question :

**Q1 (§ 9) — un nom en grec ou en cyrillique dans un fichier pain.001.** Aujourd'hui, Kesh l'écrit tel quel ; le fichier n'est pas conforme et la banque peut le rejeter, sans que Kesh ait prévenu. Trois voies : (a) garder ce comportement et le dire au manuel ; (b) écarter la facture à la création du lot, avec un motif ; (c) remplacer le caractère. Le § 9 garde (a) et n'attend pas la réponse ; (b) demande un code d'erreur neuf.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #1416 sans NFKC (exposants distincts) ; #942 sans « … » et avec des fichiers de tests communs ; #1400 hors de la table `repli` ; NFC de #1411 posé dans `optional_visible` et `address_input.rs`, non dans `contacts.rs`.
- 2026-12-27 : « … » tranché, reste refusé et dit au manuel ; ce n'est plus une question. Aucun autre changement.
- 2026-12-27 : validation P1 (Sonnet), 0/1/1/5, remédiée. H1 : le fichier pain.001 est déjà non conforme avec un signe typographique ; § 9 neuf, dans `kesh-payment`, lié à #942. #1442 passe à la 119-5 pour tenir cinq modules. M1 : § 1 retire aussi les caractères cachés. L1 à L5 : textes seulement. Phrase fausse du § 6 corrigée (raison sociale). Q1 ouverte.
- 2026-12-27 : validation P2 (Opus), 0/0/1/8, remédiée en un lot, textes seulement. M1, né de la remédiation P1 : phrase fausse retirée du manuel prévu. L1 à L8 : test et commentaires oubliés, « … » en un seul point, table et phrase du manuel élargies, fichier déjà gardé, guide de l'API, étape 0 du § 6, rubrique vide. Q1 sort de la story. Passe ciblée à suivre sur ce commit.
- 2026-12-27 : passe 3 ciblée (Sonnet) sur `63e4032f4`, 0/0/0/3 : trois phrases de manuel (§ 9, § 10, § 11), corrigées et contrôlées au grep, sans passe de plus. **Validation terminée** : 0/1/1/5, puis 0/0/1/8, puis 0/0/0/3 (Sonnet, Opus, Sonnet).
- 2026-12-27 : développement (Opus 5.6), les onze issues faites, aucune sortie. Écarts à la fiche :
  - § 1 : `is_hidden_format` compte l'usage privé et le non attribué parmi les caractères cachés. Pris en entier, il aurait confondu deux numéros différents et refusé une vraie facture. Ils restent distincts, sur accord de l'orchestrateur, avec contre-preuve et un numéro tout en usage privé qui ne vaut pas « sans numéro ».
  - § 6 : le test de l'avoir (`avoir_compose_les_accents_decomposes`) est au commit de #942, qui le fait passer.
  - § 7 et § 8 : une phrase commune au manuel pour les deux coupures.
  - § 11 : une étiquette LaTeX neuve (`sec:caracteres-qr-facture`), à laquelle R187 renvoie au lieu de répéter la règle.
  - Trouvé par les contrôles : un import manquait dans `validation.rs` (corrigé dans le commit de #942) ; un retrait de « … » sans effet, révélé par une mutation qui survivait, est ôté de `tronquer_a_largeur` (commit de #2178).
- 2026-12-27 : revue de code P1 (Sonnet 5.6, complète) sur `d87fd77ba..c756b486e`, 0/0/0/7, remédiée en un lot (Opus 5.6).
  - L1 : le nom de la société s'enregistre composé, avant le compte de ses caractères. C'est le seul texte de la société que `kesh-report` imprime ; l'adresse l'était déjà.
  - L7 : U+2012 s'imprime « - » ; U+2015, absent de la police lui aussi, a le même sort. Phrase du manuel (R184) élargie, devenue fausse sans cela.
  - L3, L4, L5 : phrase fausse d'un commentaire de test, « Depuis la version 0.19.1 » et renvoi au minimum de MariaDB corrigés.
  - L2 et L6 : angles morts écrits. #2297 et #2298 reportées.
  - Deux tests vus rouges, puis verts. Rejoués sur le code remédié : fmt, clippy, `textes_coherents` (81), nextest ciblé (1342, 29 et 357 tests, les binaires du nom de la société et de l'assistant en plus), construction des manuels.
- 2026-12-27 : passe 2 ciblée (Opus 5.6) sur `8cbc50fa4`, 0/0/0/4, textes seulement : L1 et L3 en angles morts, L4 au § 10 ; L2 (grec et cyrillique du pain.001) est portée par #2297, que l'orchestrateur complète. **Revue de code terminée** : 0/0/0/7 (Sonnet), puis 0/0/0/4 (Opus).
- 2026-12-27 — clôture : gate complet et E2E complet verts sur `348b1294c` (119-1 et 119-6 réunies) : `gate-ci.sh` 9 983 tests passés, 0 échec ; E2E 887 passés, 28 ignorés, 7 échecs, tous de la KF-029 (`mode-expert`:26 et :41, `onboarding`:57, :77 et :150, `onboarding-path-b`:65 et :92). **Story close.**
- 2026-12-27 : revue de fusion P1 (Opus) : le contrat de l'API change, dit aux Notes de version (M1), avec la règle du même numéro élargie (L4).

## Dev Agent Record

Modèle : Opus 5.6. Un commit par issue, sur `story/119-1-doublons-contacts-pdf`, depuis `d87fd77ba`.

| Issue | Rouge vu avant le correctif |
|---|---|
| #1415 | numéro au trait d'union conditionnel gardé distinct |
| #1416 | « FA‐12 » distinct de « FA-12 » |
| #946 | **aucun** : la fonction n'existait pas ; tenue par une mutation (borne incluse) |
| #2290 | 409 sur `/api/v1/company/dunning-settings`, violation d'unicité au semis |
| #1407 | un nom fait de U+2066 accepté |
| #1411 | « Rene\u{301} » enregistré tel quel ; localité de 35 lettres refusée à 36 ; « Rene » imprimé sur l'avoir |
| #2178 | ligne du client plus large que sa colonne |
| #1229 | coordonnée de 126,8 mm pour 98 |
| #2296 | fichier refusé par le schéma de SIX (`xmllint`) |
| #1400 | « Remise −50 » imprimé « Remise 50 » |
| #942 | « l‘eau » non replié, « a‘b » et U+2010 refusés |

**Rouge.** Les tests neufs ou changés, posés sur le code de `d87fd77ba` : 20 échecs (14 dans `kesh-core`, `kesh-payment` et `kesh-qrbill`, 2 dans `kesh-db`, 4 dans `kesh-api`). Deux tests neufs sont verts dès l'origine, par nature : ce sont des contre-preuves (`l_usage_prive…_1415`, `les_signes_de_compatibilite…_1416`), chacune tenue par une mutation.

**Vert**, sur le code de `80f37d8a7` (la suite ne change que cette fiche et le registre) : `cargo fmt --all -- --check` ; `clippy --workspace --all-targets -D warnings` ; nextest ciblé, 1342 tests dans `kesh-core`, `kesh-payment` et `kesh-qrbill` entiers, 29 dans `kesh-db` (doublons, réglages de rappel, version), 206 dans `kesh-api` (cinq binaires e2e et trois modules) ; `textes_coherents` (81). Les 18 tests de `rendu_avant_apres.rs` et de `rendu_numero_long.rs` passent, fichiers non modifiés. Manuels d'administration et d'utilisation construits hors du dépôt, sans référence manquante.

**Mutations** 20 jouées, 19 tuées, comme la recette ci-dessous, avant le retrait décrit ici. La vingtième (« points doubles », #2178) survivait parce que la ligne mutée était sans effet : la ligne est retirée.

**Recette** (données inventées, hors du dépôt), PDF regardés avant et après. Avoir : la coordonnée ne recouvre plus la date, le numéro de client reste dans sa colonne, « Remise -50 » s'imprime, « “L’Atelier” Rene – Fils » devient « "L'Atelier" René - Fils ». Facture au même nom : refusée avant, produite après. pain.001 au nom « L’Atelier » : refusé par le schéma avant, valide après.

**Recoupement** (`git merge-tree`) contre les branches de la TVA, les Epics 116, 118 et 80, et les stories 118-7 et 118-8 : aucun conflit de code ; seul `sprint-status.yaml` entre en conflit avec l'une des branches de la TVA et celles de l'Epic 118.

**N'a pas tourné** : le gate Rust complet, l'E2E complet, les contrôles du frontend (deux specs E2E changées, d'un caractère d'exemple, non rejouées) ; ni le démarrage du serveur sur une MariaDB trop ancienne (l'avis au journal n'est prouvé que par la fonction de décision).

**À regarder en revue.** Une coordonnée large de peu plus de 98 mm perd désormais sa fin, alors qu'elle s'imprimait entière sans toucher le bloc de droite. Un caractère de contrôle entre deux lettres est retiré du pain.001 sans laisser d'espace.

**Issues ouvertes pour ce qui reste** : #2298 (grec et cyrillique au PDF, « Plus tard ») et #2297 (noms de plus de 70 caractères, v0.31.0).
