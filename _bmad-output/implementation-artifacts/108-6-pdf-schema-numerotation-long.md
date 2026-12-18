# Story 108.6 : un numéro de facture long ne déborde plus du bloc de métadonnées du PDF (#293)

Status: drafted

<!-- Fiche rédigée le 2026-12-18 (Sonnet 5.5) avec `bmad-create-story`, sur `epic/108-corrections-0271`, partie de `origin/main` `7bbe9e61a` (Release 0.27.0). Reprend la 106-8 : le kickoff d'origine (`epic-106-corrections-bugs.md:36`) citait `pdf.rs:405-430` ; la 106-2 (#1363, #1374) a réécrit le fichier, toutes les lignes ci-dessous sont relues dans ce worktree. -->

*Epic 108 (corrections de la v0.27.1), story 108-6, ex-106-8 ; issue **#293** (`bug`, **P3**, milestone v0.27.1, provisoire). **Sans migration, sans changement du contrat de l'API** (aucune route, aucun champ, aucun code d'erreur). Défaut de **présentation** : montants, totaux, TVA, écritures, contenu du code QR ne changent pas.*

## Story

En tant que comptable dont le schéma de numérotation est long (par exemple `FACTURE-CLIENT-{YEAR}-{SEQ:04}`), je veux que le numéro de facture, et sur un avoir la référence de la facture d'origine, restent entiers et dans la feuille sur le PDF, pour que la pièce que je remets au client ne perde ni ne déborde son numéro.

- **Un seul module de production** : `kesh-qrbill` (`src/pdf.rs`, + doc-comment de `types.rs` si nécessaire). Tests dans `kesh-qrbill` et `kesh-api`. La règle de splitting (plus de cinq modules) n'est pas atteinte.
- **Taille : S à M.** Une fonction de coupe existe déjà (`couper_ligne_a`) ; le travail est dans l'**épreuve avant/après**.

## Le constat, relu au code de ce worktree

- **Le bloc de métadonnées de droite** : `build_meta_lines` (`crates/kesh-qrbill/src/pdf.rs:403-486`) rend cinq lignes au plus, de `META_X = 120 mm` (`pdf.rs:1141`), 9 pt, pas `META_LINE_STEP = 4,5 mm` (`pdf.rs:333`) : **N° de facture** (`:434-440`, non bornée), **N° client** (`:455-468`, **bornée à `META_MAX_CHARS = 32` caractères**, `pdf.rs:364`, `:424`), **date** (`:469-476`), **référence d'origine** (avoirs seulement, `:477-486`, non bornée), **échéance** (`:487-495`). Le dessin boucle sur ces lignes (`pdf.rs:763-765`), une chaîne par ligne, **sans aucune coupe ni mesure**.
- **La largeur disponible** : de 120 mm à la marge droite de 190 mm (`PAGE_W = 210`, `pdf.rs:38` ; marge de 20 mm, comme le filet du tableau, `COMMENTAIRE_LARGEUR = PAGE_W - 20 - 20`, `pdf.rs:~2290`) : **70 mm** (doc-comment de `META_MAX_CHARS`, `pdf.rs:336-345`). La feuille s'arrête à 210 mm : le texte qui dépasse 90 mm sort de la page.
- **Les pages de suite** : l'en-tête court (`dessiner_en_tete_court`, `pdf.rs:816-855`) imprime aussi « libellé: numéro » à `META_X`, à l'ordonnée `PAGE_H - 25`, **sans coupe** (`:839-846`) ; les en-têtes de colonnes d'une page de suite sont à `TABLEAU_Y_SUITE = PAGE_H - 40` (`pdf.rs:1149`) : **trois lignes** de 4,5 mm tiennent entre les deux (`PAGE_H - 25`, `-29,5`, `-34`).
- **Les bornes réelles du numéro** : le format est validé par `kesh-core/src/invoice_format.rs` : caractères `A-Z a-z 0-9 - _ / . # : { } ` espace et tabulation (`:~123-128`, `is_allowed_char`), gabarit ≤ 64 **octets** (`MAX_TEMPLATE_LEN`, `:30`), rendu ≤ 64 **octets** (`MAX_RENDERED_LEN`, `:32`, contrôle `:393`) ; colonne `invoice_number VARCHAR(64)` (`migrations/20260416000001_invoices.sql:19`). Un numéro tient donc en **64 caractères au plus** (moins si `{FY}` porte des lettres accentuées). Les avoirs ont leur propre format, mêmes bornes. **La référence d'origine est le numéro de la facture d'origine** (`kesh-api/src/routes/credit_notes.rs:325-326`) : mêmes bornes.
- **La largeur dépend des glyphes, non des octets** : `largeur_mm(texte, taille, gras)` (`kesh-qrbill/src/largeurs.rs:514`, table AFM Helvetica) mesure ; 64 chiffres (556/1000 em) : ≈ 113 mm ; 64 `W` (944/1000 em) : ≈ 192 mm. Avec le libellé (« N° de facture: » ≈ 20 mm ; « Rechnungsnummer: » ≈ 31 mm ; « Réf. facture d'origine: » ≈ 33 mm), **un numéro de 24 capitales ou plus (`FACTURE-CLIENT-2026-0001`) dépasse déjà les 70 mm** ; sur une facture de démonstration `F-2026-0042` (≈ 40 mm la ligne) rien ne change. *(Chiffres d'ordre de grandeur ; l'étape 0 les fixe par `largeur_mm`.)*
- **Le défaut est connu et écrit au code** : doc-comment de `build_meta_lines` (`pdf.rs:~392-401`) et test `system_generated_meta_lines_are_not_truncated` (`pdf.rs:4753`) renvoient à #293. **Le motif de la 16-3b** (ne pas appliquer la borne de 32 caractères aux lignes système, qui couperait « Réf. facture d'origine: F-2026-0042 ») reste juste : la correction demande une borne **de largeur**, propre à ces lignes.
- **Ce que la 106-2 a fait d'un texte trop long** : la désignation s'imprime **entière**, coupée **en largeur** à 87 mm (`couper_ligne_a`, `pdf.rs:2365-2392`), jamais tronquée ; le seul refus est celui d'un bloc plus haut qu'une page (`controler_les_lignes`, `pdf.rs:1285`) ; les PDF figés gardent leurs octets (`issued_invoice_pdf::get_or_freeze`, `kesh-api/src/routes/issued_invoice_pdf.rs:95-106` : `is_frozen` → `serve_frozen`, **aucun rendu**). **Le même motif s'applique** : couper en largeur, ne rien perdre. **Le refus ne s'applique pas** : au pire cas (64 `W` en de-CH, ≈ 225 mm la ligne), le numéro se coupe en 4 lignes de 70 mm, qui tiennent sur la page 1 (onze lignes de 4,5 mm au plus depuis `PAGE_H - 27` : dernière ligne à `PAGE_H - 77`, au-dessus du tableau à `PAGE_H - 130`).
- **Inventaire clos des sites où `invoice_number` / `origin_reference` s'impriment** (`grep -n "invoice_number\|origin_reference" crates/kesh-qrbill/src/pdf.rs`, relevé du 2026-12-18) : (1) `pdf.rs:436` et (2) `:477` — bloc de la page 1 : **à corriger** ; (3) `pdf.rs:840` — en-tête court : **à corriger** ; (4) `:189`, `:200`, `:257`, `:268` — titre et identifiant du document (métadonnées du fichier, non dessinées) : **hors périmètre** ; (5) le message non structuré de la QR (« Facture <numéro> ») : **déjà coupé** par la section de paiement (S9 de `rendu_avant_apres.rs`), **hors périmètre**. Aucun autre site.
- **Autres lignes du bloc** : date et échéance (≤ 25 caractères, de-CH « Fälligkeit: 14.05.2026 » ≈ 40 mm) ne débordent pas ; elles passent par la même fonction sans changer.

## Questions de la rédaction, retenues par l'orchestrateur (2026-12-18)

Q1 et Q2 sont retenues selon leur recommandation : elles suivent le précédent de la 106-2, que Guy a réglé (texte trop long coupé en largeur sans rien perdre, PDF figés inchangés), et le cas de Q2 relève de la règle « les cas rares s'écrivent ». Signalé à Guy au compte rendu de son retour ; s'il en décide autrement, l'AC1 et l'étape 2 se réécrivent avant le développement.


- **Q1 — Que faire d'un numéro trop large ?** *C'est un choix de produit : la fiche ne tranche pas.* **Faits** : le numéro est le texte qui distingue la facture, et son **compteur est à la fin** ; une troncature par « … » le ferait **disparaître** (« FACTURE-CLIENT-2026-… ») et deux factures s'imprimeraient pareil. Un refus à la saisie du schéma n'est pas possible sans refuser des schémas aujourd'hui acceptés, puisque la largeur dépend des glyphes (de 24 capitales à 64 chiffres pour 70 mm), et la validation des schémas ne mesure pas des millimètres. **Variantes** : (a) **couper le texte en largeur sur plusieurs lignes** (comme la désignation depuis la 0.27.0) ; (b) tronquer par « … » ; (c) réduire la police ; (d) refuser le schéma. **Recommandation : (a), la plus simple qui ne perd rien** : la ligne « libellé: numéro » se coupe à 70 mm (mot entier, ou au dernier caractère qui tient pour un mot sans espace), chaque ligne prend un pas de 4,5 mm, les lignes qui suivent descendent d'autant ; **une ligne qui tient reste telle quelle, à l'octet** (pas de renormalisation des espaces). (b) est la plus courte à coder mais fait perdre le compteur ; (c) change la taille d'un texte d'identification ; (d) refuse des pièces valides.
- **Q2 — Les pages de suite.** Même coupe qu'à la page 1 (recommandé : une seule règle, une seule fonction), avec un cas extrême **assumé, non codé** (décision de Guy du 2026-12-04) : un numéro qui exigerait **quatre lignes ou plus** (au moins une trentaine de capitales larges `W`/`M` après le libellé, ou 64 `W`) chevauche les en-têtes de colonnes de la page de suite. Rien de faux dans les comptes ni les données ; écrit au manuel, en une phrase. *Variante plus lourde, non retenue* : borner à trois lignes, la dernière finissant par « … ».

*(Les deux questions ne bloquent pas la rédaction : la fiche est écrite pour la recommandation ; si Guy choisit autrement, l'AC1 et l'étape 3 se réécrivent, pas le reste.)*

## Décisions (sur la recommandation de Q1 et Q2)

- **D1 — Une seule fonction de coupe**, `lignes_de_metadonnee(ligne: &str) -> Vec<String>`, employée par `build_meta_lines` et par `dessiner_en_tete_court` (DRY) : si `largeur_mm(ligne, 9,0, false) <= META_LARGEUR` (= `PAGE_W - 20,0 - META_X` = 70 mm, constante neuve, qui **remplace** la lecture « 70 mm » du doc-comment) la ligne est rendue **telle quelle** ; sinon `couper_ligne_a(ligne, META_LARGEUR, 9,0)` (`pdf.rs:2365`).
- **D2 — Le pas** : chaque ligne rendue, première ou continuation, prend `META_LINE_STEP` ; la **première ordonnée** et l'ordre des lignes ne changent pas (le numéro de client reste entre le numéro et la date, `pdf.rs:455`).
- **D3 — Le numéro de client reste borné à 32 caractères** (`META_MAX_CHARS`, `pdf.rs:364`) : angle mort assumé, hors périmètre (les pièces déjà rendues avec une borne en caractères ne changent pas ; un second changement de ce site n'a aucun défaut à corriger derrière lui : la ligne ne dépasse pas). Le doc-comment de `META_MAX_CHARS` se corrige (il dit que les autres lignes ne sont pas bornées).
- **D4 — Aucun refus, aucun code d'erreur, aucun message, aucune clé i18n.**
- **D5 — Un PDF figé ne change pas** (il n'est jamais rendu de nouveau, `issued_invoice_pdf.rs:95-106`) ; seuls changent les PDF **rendus après la livraison** : facture validée non encore figée au premier téléchargement, regel d'un fichier absent, envoi par courriel, avoir, rappel, et le rendu d'une page de suite.

## Critères d'acceptation

1. **AC1 — une ligne qui tient ne change pas.** Toute pièce dont la ligne « libellé: numéro » (et « libellé: référence d'origine ») mesure au plus 70 mm se rend **à l'identique de l'état d'avant la story** : empreinte (`kesh_qrbill::empreinte`) égale à la référence capturée à l'étape 0, **y compris** un numéro à espaces doubles et la frontière exacte (la plus large ligne qui tient). Les neuf références `tests/fixtures/avant-0.20.0/` (S1 à S6, S8, S9 ; S7 hors comparaison, 106-2) et les dix `une-page-avant-1374/` (P01 à P10) restent vertes **sans être régénérées**.
2. **AC2 — la ligne qui déborde se coupe, sans rien perdre.** Pour une facture de démonstration dont la ligne du numéro dépasse 70 mm (frontière + 1 caractère, `FACTURE-CLIENT-2026-0001`, 64 chiffres, en fr-CH et en de-CH) : le texte de la page 1 se compose de lignes de 70 mm au plus ; **la concaténation des lignes (jointes par une espace pour une coupe entre mots, sans rien pour une coupe dans un mot) redonne le numéro entier** ; chaque ligne finit à `x ≤ 190 mm` (mesuré par `largeur_mm`) ; les lignes qui suivent (client, date, référence d'origine, échéance) descendent d'**exactement** autant de fois 4,5 mm que le numéro a de lignes de plus.
3. **AC3 — l'avoir.** Une référence d'origine qui déborde se coupe de même ; le numéro de l'avoir et sa référence peuvent se couper tous deux : onze lignes au plus, la dernière au-dessus de `TABLEAU_Y` (167 mm), vérifié sur le pire cas (64 `W` des deux côtés, de-CH).
4. **AC4 — les pages de suite.** Sur une pièce de plusieurs pages (rappel ou facture à lignes nombreuses, `rendu_plusieurs_pages.rs`), le numéro d'un en-tête court qui déborde se coupe à 70 mm ; jusqu'à **trois** lignes, aucun texte ne touche les en-têtes de colonnes (`TABLEAU_Y_SUITE`) ; une ligne qui tient reste telle quelle.
5. **AC5 — rien d'autre ne bouge.** Pour chaque scénario de l'AC2 à l'AC4, par rapport à la référence d'avant : mêmes pages, polices, ressources, `MediaBox` ; **tout texte hors du bloc de droite** (abscisse ≠ 120 mm) identique en texte et en ordonnée ; seuls les textes de l'abscisse 120 mm sous le titre diffèrent (même méthode que `s7_la_designation_longue_se_coupe_en_deux_rangees`, `rendu_avant_apres.rs:553`).
6. **AC6 — les PDF déjà émis gardent leurs octets.** Au niveau HTTP (`invoice_frozen_pdf_e2e.rs`) : une facture figée par l'ancien rendu, dont le numéro déborde, est **servie octet pour octet** après la livraison (SHA-256 égal à celui du fichier posé), alors qu'un rendu neuf de la même pièce diffère ; un second téléchargement redonne le même fichier. Le fichier posé est celui que l'ancien code a rendu (étape 0), gardé en fixture.
7. **AC7 — le numéro de client ne change pas.** Même borne, même texte, même ordonnée qu'avant (les tests `client_number_*`, `pdf.rs:4500-4740`, restent verts non modifiés, sauf renvoi à #293 dans leurs commentaires).
8. **AC8 — le manuel dit la règle une fois.** Voir la tâche « Manuel ».
9. **AC9 — aucun refus, aucun effet sur les comptes.** Une facture de numéro long se valide, se télécharge, s'envoie et se fige comme avant (200, mêmes montants) ; aucun code d'erreur neuf.

## Tâches

0. **Étape 0 — capturer l'avant, avant tout code de production.** Dans le worktree, sur la tête de l'epic **sans** changement de `pdf.rs` : écrire d'abord le test `crates/kesh-qrbill/tests/rendu_numero_long.rs` (scénarios N1 à N8 ci-dessous, données de démonstration inventées : société « Robert Schneider SA », client « Pia Rutschmann », comme `rendu_avant_apres.rs:99-107`), puis capturer par `KESH_REFERENCES=ecrire cargo test -p kesh-qrbill --test rendu_numero_long -- --ignored capturer` (une exécution, hors CI) vers `tests/fixtures/avant-108-6/`, avec le `sources.sha256` (`empreinte::sources_sha256`) ; relire par `comparer`. **Commit de capture séparé**, avant le premier changement de `pdf.rs` (« Ancrage » comme à la 49-1b). Scénarios : **N1** numéro court (`F-2026-0042`) ; **N2** numéro à espaces doubles, qui tient ; **N3** la **frontière** : la plus large ligne « libellé: numéro » qui tient en 70 mm (texte trouvé par `largeur_mm`, écrit en dur) ; **N4** frontière + 1 caractère ; **N5** `FACTURE-CLIENT-2026-0001` ; **N6** 64 chiffres, de-CH ; **N7** avoir : numéro court, référence d'origine à 64 caractères, et pire cas 64 `W`/64 `W` ; **N8** facture de plusieurs pages, numéro de 40 caractères (en-tête court). *(Pas de chiffre réel, ni de numéro de production.)*
1. **Tests rouges d'abord** (étape 0 faite) : AC2 à AC5 dans `rendu_numero_long.rs` (comparaison à l'avant : N1 à N3 identiques, N4 à N8 changés comme dit) ; tests unitaires de `lignes_de_metadonnee` dans `pdf.rs` (ligne qui tient rendue telle quelle, espaces doubles intactes ; mot sans espace coupé au dernier caractère qui tient ; jointure redonne l'entrée ; `META_LARGEUR = 70`) ; **remplacer** `system_generated_meta_lines_are_not_truncated` (`pdf.rs:4753`) par un test « la référence d'origine longue est entière sur plusieurs lignes ».
2. **Production** (`crates/kesh-qrbill/src/pdf.rs`) : constante `META_LARGEUR` ; `lignes_de_metadonnee` (D1) ; `build_meta_lines` : la fermeture `push` pousse **une entrée par ligne rendue**, pas d'`ordonnée` par ligne (D2) ; `dessiner_en_tete_court` (`pdf.rs:839-846`) : même fonction, pas `META_LINE_STEP` ; doc-comments de `build_meta_lines` et de `META_MAX_CHARS` corrigés (le motif n'est plus « borne ouverte, suivi dans #293 »).
3. **AC6** : fixture du PDF figé par l'ancien rendu (une pièce de démonstration au numéro long, quelques Ko), test dans `invoice_frozen_pdf_e2e.rs`.
4. **Manuel** (voir plus bas), `crates/kesh-qrbill/README.md` s'il décrit le bloc.
5. **Recette visuelle** : captures (thème clair, base de démonstration, hors dépôt, `kesh-gate-logs/e108/`) de la page 1 et d'une page de suite pour N3, N4, N5 et N7, rendues par l'ancien code (étape 0) et le nouveau, côte à côte.
6. **Gate** : `cargo fmt`, clippy, `cargo nextest run -E 'binary(rendu_numero_long) | binary(rendu_avant_apres) | binary(rendu_plusieurs_pages)'` entre deux passes ; gate complet et E2E complet à la clôture ; **le story file n'affirme que ce qui a tourné**.

## Mutations qui doivent faire rougir les tests

- **M1** — remplacer le seuil `<= META_LARGEUR` par `< META_LARGEUR - 1,0` dans `lignes_de_metadonnee` : N3 (frontière) change d'empreinte, AC1 rouge.
- **M2** — rendre `lignes_de_metadonnee` systématique (toujours `couper_ligne_a`, même quand la ligne tient) : N2 (espaces doubles) rouge.
- **M3** — ne pas faire descendre les lignes suivantes (un seul `META_LINE_STEP` par entrée logique) : AC2 (décalage exact) rouge.
- **M4** — retirer l'appel de `dessiner_en_tete_court` : N8 rouge (le numéro reste sur une ligne, `x + largeur > 190`).
- **M5** — remettre `truncate_display(&line, META_MAX_CHARS)` à toutes les lignes (`bounded` à `true`) : N5 rouge (le numéro est perdu) et le test unitaire « avoir » rouge.
- **M6** — appliquer la coupe au numéro de client : `client_number_*` (AC7) rouges.
- Après chaque mutation restaurée par `cp`/`mv`, **toucher le fichier** (cargo garde sinon le binaire muté).

## Tâche « Manuel » (règles visibles à écrire, une fois)

Fichier : `docs/manual/fr/chapitres/utilisateur/facturation.tex`, **sous-section « La numérotation des factures et des avoirs »** (`:497-535`, la règle y est déjà dite pour les 64 octets, `R154`-`R156`) ; **une seule puce neuve**, les autres endroits (« Le PDF figé », « Une facture sur plusieurs pages ») **renvoient** par `\S\ref{sec:numerotation-factures}` et ne répètent pas (consigne de Guy du 2026-12-15) :

- un numéro de facture, sur le PDF, s'imprime entier ; **s'il est plus large que l'espace du bloc de droite (70 mm, soit une vingtaine de capitales après le libellé), il se coupe sur plusieurs lignes** ; la référence de la facture d'origine d'un avoir de même ; les lignes suivantes (client, date, échéance) descendent d'autant ;
- les **pages de suite** coupent de même ; **cas extrême assumé** : un numéro qui demande quatre lignes ou plus (soixante-quatre capitales larges, ou presque) chevauche les titres de colonnes d'une page de suite ; rien de faux dans les comptes ;
- le **numéro de client** reste coupé à 32 caractères sur le PDF (libellé compris), il est entier dans la fiche du contact (R134, déjà au manuel : à vérifier, ne pas répéter) ;
- **un PDF figé garde son numéro tel qu'il s'imprimait** : on renvoie à la puce existante (R205, `facturation.tex:634`) ; ne pas la dupliquer.

Vérifier aussi `R154` et `R205` contre le code (PDF des manuels **aplatis** avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), et que le manuel ne dit nulle part que le numéro « se tronque » ou « déborde ». Manuels DE, IT et EN : plus tard (décision de Guy du 2026-12-06). PDF régénérés à la release seulement.

## Notes de version

*Corrigé* : sur le PDF d'une facture ou d'un avoir, un numéro de facture long (schéma de numérotation de plus d'une vingtaine de capitales) ou la référence de la facture d'origine d'un avoir ne sort plus de la feuille : il se coupe sur plusieurs lignes, sans rien perdre. Les PDF déjà émis (figés) ne changent pas ; seuls les PDF rendus de nouveau (premier téléchargement d'une facture validée, avoir, rappel) prennent la mise en page corrigée. Aucune migration.

## Angles morts assumés (cas rares : écrits, non codés)

- Un numéro qui demande **quatre lignes ou plus** chevauche les titres de colonnes d'une page de suite (Q2) ; la page 1 l'absorbe.
- Un numéro peut contenir une **tabulation** (`is_allowed_char`) : sa largeur est nulle dans la table (`largeurs.rs:517`), comme avant ; non traité.
- Le **numéro de client** garde sa borne en caractères (D3) ; il peut rester plus étroit que la place disponible pour un libellé court.
- Les autres champs qui s'impriment sans coupe (nom du destinataire, conditions de paiement) : inventaire de la 106-2 (site 6), hors périmètre ; autre débordement du PDF : #1229.

## Dev Notes

- **Fichiers touchés** : `crates/kesh-qrbill/src/pdf.rs` (production), `crates/kesh-qrbill/tests/rendu_numero_long.rs` (neuf) et `tests/fixtures/avant-108-6/` (neuf, références **capturées avant le code**), `crates/kesh-api/tests/invoice_frozen_pdf_e2e.rs` (+ une fixture de PDF figé), `docs/manual/fr/chapitres/utilisateur/facturation.tex`. **Aucune** table, route, clé i18n, migration.
- **À préserver** : l'ordre des lignes du bloc (client entre le numéro et la date), la première ordonnée (`PAGE_H - 27`), la garde `HeaderOverflow`, `paginer`, `ordonnee_premiere_ligne`.
- **Mesure** : la chaîne mesurée est celle que `use_text` dessine ; le numéro est en ASCII (ou lettres Latin-1 d'un `{FY}` accentué) : aucune normalisation de `texte_imprime` n'est ajoutée (comportement d'avant).
- **Voie** : un seul agent à la fois sur `pdf.rs` ; la 106-2 qui le touchait est livrée (0.27.0). **Aucune compilation lourde** à la rédaction ; à l'exécution, `scripts/mem-guard.sh` et le verrou de gate.
- **Revue** (Review Iteration Rule) : le prompt de chaque passe nomme le manuel (`docs/manual/`, PDF compris, aplatis avant de greper) et exige la liste des axes exercés / non exercés ; axes : frontière de 70 mm, identité des pièces qui tiennent (N1-N3, S1-S9, P01-P10), pages de suite, avoir, pire cas, pièces figées, manuel contre code ; inventaire des sites qui impriment un numéro (clos ci-dessus).

## Change Log

- 2026-12-18 — fiche rédigée (Sonnet 5.5) ; Q1 et Q2 en attente de Guy ; aucune validation lancée.

## Dev Agent Record

*(à remplir au développement)*
- 2026-12-18 : Q1 et Q2 retenues par l'orchestrateur (précédent de la 106-2) ; statut `drafted`, validation à suivre.
