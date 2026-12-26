# Story 119-1 : doublons de factures fournisseur, contacts, PDF et serveur (lot de 11 bugs simples)

Status: draft

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-1*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Ni migration, ni changement d'API, ni code de TVA.*

## Story

En tant qu'utilisateur de Kesh,
je veux qu'une facture fournisseur déjà saisie soit reconnue même collée depuis un PDF, que mes contacts et mes factures gardent leurs accents et leurs signes, et que les textes larges restent dans leur colonne,
afin de ne pas payer deux fois ni envoyer un document abîmé.

## Comment lire cette fiche

- **Une section par issue, indépendante des autres** : retirer une section ne change rien aux autres, sauf mention contraire.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), son test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot** : règle à décider, code d'erreur neuf, module inattendu, défaut né du correctif. On l'écrit au Change Log, on ne l'enrichit pas.
- Ordre de développement : celui des sections. **#1400 puis #942 viennent en dernier et sortent les premières** si la story tarde.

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
| #1442 | P4 | `kesh-report/src/project_report.rs` | retenue |
| #1400 | P3 | `kesh-qrbill/src/pdf.rs` | retenue **en partie** : le grec et le cyrillique restent ; hors de l'objectif |
| #942 | P3 | `kesh-qrbill/src/texte.rs`, `validation.rs` | retenue **sauf « … »** (question Q1) ; la moins simple du lot |

Cinq modules de production : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-qrbill`, `kesh-report`.

## § 1 — #1415 : un caractère invisible cache un doublon

**Défaut.** `normalize_supplier_invoice_number` (`crates/kesh-core/src/payment_text.rs:44-47`) ne retire que les blancs de `is_payment_blank` (`:24-26`). Un numéro collé qui porte U+00AD, U+2060, U+200C ou U+200D n'est pas reconnu comme le même.

**Voulu.** Ces caractères ne distinguent pas deux numéros. Un numéro qui n'est fait que d'eux vaut « sans numéro ».

**Correctif.** Dans cette fonction seule, filtrer par `crate::text::is_invisible` (`text.rs:40-45`), qui contient les sept blancs et ces quatre signes, au lieu de passer par `normalize_payment_field`. `is_payment_blank` et `normalize_payment_field` **ne changent pas** : l'écran les tient à l'identique (IBAN). Mettre à jour l'en-tête du module, qui dit que la comparaison emploie l'ensemble des blancs.

Le numéro enregistré ne change pas. Les factures déjà saisies sont couvertes : `find_duplicate` normalise les deux côtés (`crates/kesh-db/src/repositories/supplier_invoices.rs:721-745`), la modification d'un brouillon aussi (`:1528-1530`).

**Test rouge.** `payment_text.rs` : « FA{c}2026-1 » a la forme `fa2026-1` pour chacun des quatre signes ; un numéro fait du seul U+00AD rend `None`. `hors_de_l_ensemble_rien_n_est_retire` et `les_sept_blancs_de_l_ensemble_ecrit` restent verts, non modifiés.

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

## § 3 — #946 : MariaDB trop ancien, rien ne le dit au démarrage

**Défaut.** Aucune lecture de `VERSION()` dans `crates/`. Le tri par numéro interne emploie `NATURAL_SORT_KEY` (`supplier_invoices.rs:350`, `:353`), absent avant MariaDB 10.7 : cette liste rend alors 500, sans explication.

**Voulu.** Un avertissement au journal, au démarrage. Kesh démarre quand même.

**Correctif.** Dans `crates/kesh-db/src/version.rs` : une fonction pure qui lit majeur et mineur au début de la chaîne et dit si elle est sous 10.7 (chaîne illisible : `None`), et une fonction qui exécute `SELECT VERSION()`. Appel dans `crates/kesh-api/src/main.rs`, une fois le pool ouvert (après `:138`), avant les migrations : `tracing::warn!` avec la version lue, le minimum (10.7) et la conséquence. Une lecture qui échoue ou une chaîne illisible ne bloque rien et n'avertit pas.

**Test rouge.** Unitaire sur la fonction pure : `10.6.18-MariaDB` et `10.3.39-MariaDB-log` sont trop anciennes ; `10.7.0`, `10.11.6-MariaDB-ubu2204`, `11.4.2-MariaDB` non ; chaîne vide ou « abc » : `None`. `10.11` tue la comparaison de texte. Un `#[sqlx::test]` lit la version du serveur de test : pas trop ancienne.

**Manuel.** `docs/manual/fr/chapitres/administration/prerequis-systeme.tex:49`, une phrase : « Sous MariaDB 10.7, Kesh démarre mais l'écrit au journal : la liste des factures fournisseur triée par numéro interne échoue. » Ne pas toucher `mise-a-jour-de-kesh.tex`, que la TVA et l'Epic 41 modifient.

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

**Étape 0.** L'issue n'a pas reproduit le défaut. Le faire par le test rouge ci-dessous ; s'il est vert sans correctif, l'issue sort, avec la preuve.

**Voulu.** Nom et adresse sont enregistrés composés. **Le numéro de client ne change pas** : il porte une règle d'unicité (`normalize_optional`, `contacts.rs:335`, reste intact). Un contact déjà enregistré se corrige à son prochain enregistrement.

**Correctif.** Composer en NFC le texte rendu par `optional_visible`, et les quatre champs de `StructuredAddressInput` **avant** le contrôle de longueur (`check_lengths`, `:61-66`) comme à la construction (`build`, `:88-96`), par une petite fonction commune « rogner et composer ». L'assistant et l'adresse de la société en profitent sans que `onboarding.rs` ni `companies.rs` changent.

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

## § 9 — #1442 : le rendement s'arrondit au pair

**Défaut.** `rendement_pct` (`crates/kesh-report/src/project_report.rs:438`) emploie `round_dp(2)`, arrondi au pair : 12,345 donne 12,34.

**Correctif.** `round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)`, comme `homepage_summary.rs:466`.

**Test rouge.** Unitaire : revenus 123.45, coût 1000 → 12.35 (12.34 aujourd'hui) ; revenus −123.45 → −12.35.

**Manuel.** `comptabilite-analytique.tex`, puce R047 : « à deux décimales, le demi arrondi vers le haut ». Si l'on veut être exact pour un négatif : « arrondi commercial ».

## § 10 — #1400 : « Remise −50 » s'imprime « Remise 50 »

**Défaut.** `texte_de_commentaire` (`crates/kesh-qrbill/src/pdf.rs:2499-2525`), qui sert aux commentaires **et** aux désignations chiffrées, retire tout signe absent de la police : U+2212, U+2010 et U+2011 disparaissent. Le sens change.

**Voulu (Guy).** Ces trois signes s'impriment « - ».

**Correctif.** Un bras de plus dans le `match` de cette fonction : `'\u{2212}' | '\u{2010}' | '\u{2011}' => texte.push('-')`. **Pas dans `texte::repli`**, table close de 125 lettres que des tests comptent. U+2013 et U+2014 sont dans la police et restent tels quels.

**Test rouge.** Unitaire : `lignes_de_designation("Remise \u{2212}50")` rend `["Remise -50"]`, de même les deux tirets, et `lignes_de_commentaire`. Une facture figée garde son PDF ; une facture non figée change, ce que Guy accepte.

**Manuel.** `facturation.tex:704` : retirer le conseil d'écrire le signe moins au clavier, devenu faux ; R184 : les trois signes s'impriment par un trait d'union ; R185 : retirer « signe moins « − » » de la liste.

**Reste ouvert.** Le grec et le cyrillique disparaissent toujours. L'orchestrateur ouvre une issue pour cette part **avant** de fermer #1400.

## § 11 — #942 : la QR-facture refuse les guillemets courbes et le tiret demi-cadratin

**Défaut.** `est_caractere_qr` (`crates/kesh-qrbill/src/validation.rs:333-343`) n'ajoute au jeu officiel que U+2019 et U+2014, que `texte_code` replie (`texte.rs:28-40`). Un nom collé d'un traitement de texte bloque la facture. Un accent décomposé aussi.

**Voulu.** Acceptés et repliés, au code QR comme à l'imprimé du nom et de l'adresse :

| Saisi | Devient |
|---|---|
| U+2018 | `'` |
| U+201C, U+201D | `"` |
| U+2013, U+2010, U+2011, U+2212 | `-` |
| lettre et accent décomposés | lettre composée (NFC) |

**« … » (U+2026) reste refusé**, sous réserve de Q1 : trois points allongent le texte. Une valeur acceptée à 70 caractères en ferait 72 au code, et la saisie du nom de la société (`companies.rs:523`) l'accepterait pour que la facture la refuse. `texte_code` garde ainsi sa promesse de ne jamais allonger.

**Correctif.**

1. `est_caractere_qr` admet les sept signes neufs.
2. `check_charset` et `first_qr_refused_char` parcourent `value.nfc()`.
3. `texte_code` compose en NFC, puis replie. `texte_imprime` en part déjà.
4. `unicode-normalization` devient une dépendance de `kesh-qrbill` (déjà au `Cargo.lock`, par `kesh-core`).

Les longueurs se jugent comme aujourd'hui, sur la valeur saisie : le texte replié n'est jamais plus long. La route du nom de la société et l'adresse de l'assistant suivent sans changer, par `first_qr_refused_char`.

**Tests.** Rouges d'abord : paires neuves dans `texte_code_paires_litterales` ; `check_charset` admet les sept signes et « e\u{0301} ». `refus_maintenus` (`validation.rs:819`) garde U+2026 et « 张 », perd les quatre autres.

**Le caractère « – » sert d'exemple de refus dans d'autres tests.** Le remplacer par « → » (U+2192), toujours refusé :

- `validation.rs:868-869` ; `invoice_pdf_service.rs:2753` (module de tests) ;
- `kesh-api/tests/invoice_pdf_e2e.rs:993-1000` et `:1065-1070` ; `invoice_frozen_pdf_e2e.rs:1227`, `:1239` ; `invoice_send_email_e2e.rs:2466-2497` ;
- `frontend/tests/e2e/invoice-qr-caracteres.spec.ts:84-92` et `reminder-batch-refus-pdf.spec.ts:5`, `:50`, `:64`.

Les tests qui ne font que mettre en forme un message déjà reçu (`invoice_pdf_service.rs:2428`, tests unitaires du frontend) ne changent pas.

⚠️ **Trois de ces fichiers sont changés ailleurs** : `invoice_pdf_service.rs` par la TVA (une ligne, autre endroit), la 118-8 et l'Epic 115 du contributeur (en cours, routes de la facture et du PDF), `invoice_pdf_e2e.rs` par l'Epic 41, `invoice_send_email_e2e.rs` par la 118-8. Le fichier d'epic annonçait « aucun fichier commun » : c'est faux pour cette issue. Les remplacements sont d'un caractère. **Si l'on veut tenir la promesse, #942 sort du lot.**

**Manuel.** `facturation.tex` : R170 (liste des signes repliés), R172 (« Kesh refuse toujours les points de suspension en un seul signe (…) : écrivez trois points »), R173 (l'exemple « – » (U+2013) devient « → » (U+2192)), R187.

## Contrainte commune : les empreintes du rendu

`crates/kesh-qrbill/tests/rendu_avant_apres.rs` et `rendu_numero_long.rs` sont changés par la TVA : ils restent **verts et non modifiés**. Relu à la rédaction, ici et sur la branche de la TVA (`8e056edc9`) : aucun signe des § 10 et 11 n'y figure. Si une empreinte bouge, la section en cause sort.

## Tâches

- [ ] 0. Rejouer les prémisses des onze sections ; reproduire #1411.
- [ ] 1 à 11. Une par section : test rouge, correctif, manuel, commit.
- [ ] 12. Greper chaque symptôme corrigé (commentaires, manuels, tests) ; cocher la règle « manuel » de chaque section.
- [ ] 13. Contrôle de recoupement : `git diff --name-only` de la story contre les branches de la TVA, de l'Epic 41, de l'Epic 115 et de l'Epic 118.
- [ ] 14. Gate Rust complet et E2E complet à la clôture ; `textes_coherents` lancé, non modifié.
- [ ] 15. PDF avant et après (désignation « −50 », numéro de client en capitales, coordonnées larges, nom entre guillemets courbes), hors du dépôt, données inventées.

## Notes de version (à reprendre au CHANGELOG)

- Une facture fournisseur dont le numéro porte un caractère invisible, un tiret typographique ou des chiffres pleine chasse est reconnue comme doublon.
- Sur le PDF, le signe moins et les tirets insécables s'impriment ; le numéro de client et les coordonnées ne débordent plus.
- La QR-facture accepte les guillemets courbes, l'apostrophe ouvrante et le tiret demi-cadratin.
- Un niveau de rappel créé par l'API avant la première ouverture ne bloque plus la liste des rappels.
- Kesh signale au journal une version de MariaDB trop ancienne.

## Angles morts assumés

- § 2 : ligatures, exposants, indices et chiffres encerclés restent distincts.
- § 7 et § 8 : une valeur coupée perd sa fin à l'imprimé ; la fiche la garde.
- § 10 : hors des commentaires et des désignations (téléphone, conditions de paiement, unité), ces signes disparaissent toujours.
- § 11 : les guillemets allemands bas (U+201E, U+201A) et les guillemets simples U+2039, U+203A restent refusés, avec un message qui nomme le signe.

## Question au Project Lead

- **Q1 (#942)** — Un nom qui contient « … » en un seul signe reste refusé par la QR-facture, avec un message clair. L'accepter obligerait à compter autrement les longueurs dans trois endroits. **Recommandation : le laisser refusé et l'écrire au manuel**, le cas étant rare dans un nom ou une adresse.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #1416 sans NFKC (exposants distincts) ; #942 sans « … » (Q1) et avec des fichiers de tests communs ; #1400 hors de la table `repli` ; NFC de #1411 posé dans `optional_visible` et `address_input.rs`, non dans `contacts.rs`.

## Dev Agent Record

*(à remplir au développement)*
