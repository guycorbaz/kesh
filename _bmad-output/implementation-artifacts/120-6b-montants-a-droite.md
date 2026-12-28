# Story 120-6b : montants alignés à droite sur les PDF de facture, d'avoir et de rappel

Status: in-progress

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Issue de la coupe de la 120-6 après sa passe 1. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Ni migration, ni changement d'API, ni calcul de TVA : aucun montant ne change, seule sa place.*

## Story

En tant qu'indépendant qui remet des factures à ses clients,
je veux que les montants s'alignent à droite et restent dans le tableau,
afin que la facture se lise et s'additionne d'un coup d'œil.

## Comment lire cette fiche

- **Deux issues, un seul geste** : #1423 (P4, montants alignés à gauche) et #1399 (P4, un total long dépasse le filet), corrigée par le même alignement.
- **Trois commits, dans cet ordre** : l'outil de preuve, vert sur le rendu d'avant ; le rendu ; l'option de la recette de montée. `refs #N`, aucun mot-clé de fermeture.

Chemins : `Q` = `crates/kesh-qrbill` ; `RM` = `scripts/recette-montee.sh`.

## § 1 — #1423 et #1399 : le rendu

**Défaut.** `Q/src/pdf.rs` pose chaque montant par son bord **gauche** (`COL_UNIT` 130 mm, `COL_TOT` 180 mm) : les décimales ne s'alignent pas (#1423), et un total long dépasse le filet du tableau, qui finit à 190 mm (#1399).

**Décision de Guy** (2026-12-27) : oui à l'alignement à droite des montants. La quantité et le taux de TVA restent à gauche, comme aujourd'hui : choix de l'orchestrateur, que Guy n'a pas eu à trancher.

**Correctif.** Une fonction unique, « ce texte finit à *bord* » (`x = bord − largeur_mm(texte, taille, gras)`), et deux constantes :

- `BORD_TOT` = `PAGE_W − 20` = 190 mm, le bout du filet ;
- `BORD_UNIT` = 157 mm, 3 mm avant la colonne TVA (160 mm).

| Site | Ce qui bouge |
|---|---|
| `dessiner_en_tetes_de_colonnes` | en-têtes *Prix unitaire* et *Total* |
| `dessiner_ligne` | prix unitaire, total |
| `dessiner_report` | la somme |
| `dessiner_bloc_de_fin` | montants du pied, total, montants du rappel |

**Ne bougent pas** : désignation, quantité, taux de TVA, tous les libellés, les conditions, les mentions, les filets, la section de paiement, l'ordre des opérations. `COL_UNIT` reste l'abscisse des libellés du report et du rappel.

**Recouvrements à vérifier par `largeur_mm`**, test interne, 1 mm de blanc au moins, avec les libellés réels des **quatre catalogues** :

| À gauche | À droite |
|---|---|
| la quantité 9'999.00 (110 mm) | l'en-tête du prix unitaire, le plus long étant *Prezzo unitario* ; un prix de 99'999'999.99 |
| « 8,1 % » et « 8.1 % » (160 mm) | un total de 99'999'999.99, qui commence vers 170 mm |
| chaque libellé du pied (110 mm), dont « TVA 8,1 % sur CHF 9'999'999.99 » | « CHF 9'999'999.99 » |
| chaque libellé du report et du rappel (130 mm), le plus long étant *Rimanenza da pagare* | « CHF 9'999'999.99 », et « -CHF 9'999'999.99 » pour le déjà réglé |

Le total de 999'999'999.99 ne laisse que 0,4 mm après le taux : angle mort, non un cas du test. Si un couple du tableau n'a pas son millimètre, s'arrêter et le dire : la géométrie ne se change pas en passant.

### Prouver que seul l'alignement change

L'empreinte d'un rendu contient un condensat de **toutes** les opérations de contenu : elle change dès qu'une abscisse bouge, sans dire laquelle. Réarrêter des empreintes neuves figerait le rendu neuf mais ne prouverait rien. La preuve se fait à l'envers : **on défait le seul déplacement voulu, et l'on doit retrouver l'ancienne empreinte, au bit près.**

1. **Un outil de test**, `montants_ramenes_a_gauche(pdf, en_tetes) -> pdf`, dans `Q/src/fixtures.rs` (fonctionnalité `test-support`). Il relit les opérations de chaque page (police et corps par `Tf`, position par `Td`, texte par `Tj`) et ne déplace un texte que s'il remplit **les deux** conditions :
   - il **est un montant** (deux décimales, milliers à l'apostrophe, dans l'une des formes rendues : `1'234.50`, `-1'234.50`, `CHF 1'234.50`, `-CHF 1'234.50` au déjà réglé, `CHF +0.02` et `CHF -0.02` à l'arrondi ; devise CHF ou EUR) ou l'un des deux en-têtes, donnés par leur texte dans la langue du rendu ;
   - `x + largeur_mm(texte, corps, gras)` égale 190 ou 157 mm, à 0,01 mm.

   Il remet alors au `Td` l'abscisse de 180 ou de 130 mm telle que `printpdf` l'écrit (`Mm(…).into_pt()`), et rien d'autre, puis réécrit le contenu de la page.
   - La condition sur le **texte** est nécessaire : « Page n / N » finit déjà à 190 mm (`dessiner_numero_de_page`, `Q/src/pdf.rs:966`) et ne doit pas bouger. Un libellé aligné à droite par erreur n'est pas ramené non plus : la preuve rougit.
   - `empreinte.rs`, comparateur gelé, **ne change pas**.
   - Les bords s'écrivent dans l'outil en dur, non par les constantes de production : sinon les deux côtés viendraient de la même source.
2. **La comparaison.** Les tests qui comparent un rendu à une référence passent le PDF par l'outil, puis comparent à la référence **existante, inchangée**. Condensat égal veut dire : mêmes textes, mêmes ordonnées, mêmes polices, corps, couleurs, filets et code QR, même ordre. Une abscisse déplacée ailleurs, un filet touché ou un montant changé font rougir.
3. **Rien n'est resté à gauche.** Un texte oublié à gauche laisse l'outil sans effet et l'empreinte égale : c'est le seul trou de la preuve. Une fonction d'aide le ferme, sur tout rendu **avant** son passage par l'outil : aucun montant ni en-tête *Total* ne part de 180 mm, aucun montant ni en-tête *Prix unitaire* de 130 mm. Elle entre **au commit du rendu**, non à celui de l'outil, où tout part encore de là.
4. **La preuve se prouve** : avec le rendu d'avant, l'outil ne change rien (identité, empreinte égale) ; c'est l'état de son commit. Mutations à jouer et à consigner, sur le rendu neuf : un montant abaissé de 0,1 mm ; un filet raccourci ; un libellé du pied aligné à 190 mm. Les trois doivent rougir. Le rendu d'avant à éprouver comprend une pièce de **plusieurs pages** (S2) : c'est elle qui porte « Page n / N ».

**Conséquence : aucune référence n'est recapturée ni ajoutée.** Tous les dossiers restent à l'octet près : `avant-0.20.0`, `apres-85-6`, `apres-85-11`, `une-page-avant-1374`, `une-page-apres-85-11`, `avant-108-6`, dans `Q/tests/fixtures/` et `crates/kesh-api/tests/fixtures/`. Contrôle : `git diff --stat` vide sur les deux. `KESH_REFERENCES=ecrire` ne se lance pas, et l'outil ne sert qu'en mode `comparer` : une capture future doit écrire le vrai rendu, non un rendu ramené.

*Si la réécriture d'une page ne redonne pas le condensat à l'identique (étape 4, avant tout changement de rendu), s'arrêter et le dire : ne pas passer à une comparaison plus faible sans accord.*

### Tests à reprendre

- `Q/tests/rendu_avant_apres.rs` (dont `aucun_montant_ne_change`, qui lit la colonne à 180 mm), `rendu_une_page.rs`, `rendu_numero_long.rs`, `crates/kesh-api/tests/pdf_avant_apres_e2e.rs` : un passage par l'outil, là où le PDF est rendu.
- `Q/tests/rendu_plusieurs_pages.rs` et les tests internes de `pdf.rs` : le passage se fait **aux seuls sites qui lisent un texte par son abscisse**, non dans un lecteur commun. **Jamais** dans un test qui mesure des recouvrements ou des débords (`lire_le_pdf`, `textes_mesures`, et le test neuf ci-dessus) : ils doivent voir le vrai rendu. Attention aux gardes « rien à une colonne chiffrée » (l. 4834, 7329 ; `COLONNES_CHIFFREES` d'`invoice_pdf_e2e.rs:1308` et d'`invoice_line_types_e2e.rs:809`, dans `crates/kesh-api/tests/`) : sans le passage, elles deviendraient **vraies à vide**.
- `Q/src/fixtures.rs` (`montants_comparables`, `classer_les_ecarts`) : inchangés, ils reçoivent des textes ramenés.
- Test neuf, **rouge d'abord** : 1.00 et 1'234.50 finissent tous deux à 190 mm ; un total de 9'999'999.99 ne dépasse pas le filet (#1399).

### Ce que voit l'utilisateur

- **Un PDF figé ne change pas** : il est servi depuis son fichier (`serve_frozen`, `issued_invoice_pdf.rs`).
- Prennent l'alignement neuf : une facture figée après la mise à jour, un PDF perdu puis refigé, tout rappel et **tout avoir**, rendu à chaque téléchargement (`credit_notes.rs:438`).

**Manuel** (`utilisateur/facturation.tex`, § *Le pied et les mentions*, règles) : « Les prix unitaires, les totaux, les montants du pied et ceux d'un rappel sont alignés à droite. Un PDF déjà figé garde sa présentation~; un avoir déjà émis, rendu à chaque téléchargement, prend celle-ci, montants inchangés. »

## § 2 — La recette de montée : déclarer un changement de rendu

**Défaut.** La phase 6 de `RM` (l. 1050 à 1091) compare cinq PDF rendus par l'image précédente et par le binaire neuf, au pixel près. Tous portent des montants : ils changeront tous, et la recette, obligatoire pour une release à migration, sortira en code 16. `--diff-attendu` ne porte que sur les données.

**Correctif.** Une option sans valeur, `--rendus-changes`, qui **déclare** le changement. Avec elle :

- **toujours exigés** : cinq paires, deux PDF valides, le numéro de la pièce, le même nombre de pages, une trame non vide de chaque côté, aucune erreur de `mutool` ;
- **le même texte**, comparé par **mots triés** (`tr -s '[:space:]' '\n' | sort`) : `mutool draw -F txt` range les textes selon leur place, si bien qu'un montant déplacé peut changer de rang sans changer. Un mot en plus, en moins ou différent échoue comme aujourd'hui, en code 16 ;
- **le bulletin de versement reste au pixel près** : quand la dernière page d'une facture (F2, F4, F6, F8 ; l'avoir n'en a pas) diffère, le bas de sa trame doit être égal des deux côtés, par `tail -c 9229320 | md5sum` (1240 rangées de 2481 pixels, trois octets chacun, soit les 105 mm du bulletin, à 300 dpi) ; sinon code 16, « bulletin de versement différent » ;
- **le reste de la trame n'est pas exigé égal** : les pages qui diffèrent s'écrivent, pièce par pièce, à l'écran et au verdict : ` ; rendus : CHANGEMENT DÉCLARÉ (F2 p. 1, F4 p. 1, …)`, ou `(aucune page)` si rien ne diffère, ce qui dit une option périmée.

**Sans l'option, rien ne change** : mêmes contrôles, même code, même verdict à l'octet près (le script complémentaire de la release le compare en entier).

L'en-tête du script (phase 6) et sa liste d'options le disent. L'option ne sert qu'à la release qui porte ce changement ; elle s'ôte de la commande à la suivante. Ce qu'elle ne voit plus est aux angles morts ; le § 1 le prouve par les empreintes.

**Test** (`scripts/tests/recette-montee.test.sh`, partie 3, près de S6). Le scénario S6 est le témoin : trame différente sans l'option, code 16.

| Scénario | Réglage | Attendu |
|---|---|---|
| S23a | haut de la page de F4 différent, bas égal, avec l'option | 0, « CHANGEMENT DÉCLARÉ (F4 p. 1) » |
| S23b | texte différent, avec l'option | 16, « texte rendu différent » |
| S23c | mêmes mots, autre ordre : avec l'option, puis sans | 0, puis 16 |
| S23d | bas de la page de F4 différent (`RENDU_ECART=oui`, qui écrit en fin de trame), avec l'option | 16, « bulletin de versement différent » |
| S23e | nominal, avec l'option | 0, « CHANGEMENT DÉCLARÉ (aucune page) » |

Deux réglages neufs du `mutool` factice : `TEXTE_REORDONNE` (S23c), et pour S23a un écart en tête de trame suivi de 9 229 320 octets égaux. Le verdict sans l'option est déjà comparé en entier par S17a. Peser la durée contre l'enveloppe de 600 s ; au besoin, ranger le bloc dans la partie la plus courte.

**Documentation** (`docs/testing.md`, § *La recette de montée et de retour*, un point après « Les documents et les PDF ») : « **`--rendus-changes`** déclare que la release change à dessein le dessin des PDF. La phase 6 exige alors les mêmes pages, les mêmes mots et le même bulletin de versement au pixel près, sans comparer le reste de la trame, et le verdict nomme les pages qui diffèrent. Sans elle, la trame doit être identique. À n'employer que pour la release qui porte le changement, dont l'effet se prouve par ailleurs ; v0.32.0 : montants alignés à droite (#1423). Scénarios S23a à S23e. »

## Critères d'acceptation

1. **#1423** — prix unitaires et leur en-tête finissent à 157 mm ; totaux, report, pied et rappel, et l'en-tête *Total*, à 190 mm, à 0,01 mm près, sur facture, avoir et rappel.
2. **#1399** — un total de 9'999'999.99 ne dépasse pas le filet.
3. **Seul l'alignement change** — montants ramenés à gauche, chaque rendu comparé aujourd'hui par empreinte exacte le reste ; les comparaisons classées ou partielles (références de versions plus anciennes) restent vertes, sans catégorie nouvelle ; aucun fichier de référence modifié, ajouté ni retiré ; les trois mutations rougissent.
4. **Aucun recouvrement** — chaque couple du tableau du § 1 garde 1 mm de blanc.
5. **La recette** — sans `--rendus-changes`, codes et verdict inchangés ; avec elle, un texte, un nombre de pages ou un bulletin de versement différent échoue toujours, et le verdict nomme les pages changées.
6. `git diff` vide sur `crates/kesh-db/migrations/`, sur `Q/src/empreinte.rs` et sur les routes de `kesh-api`.

## Tâches

- [x] Relire les prémisses au commit de départ ; noter les lignes déplacées.
- [x] Outil de preuve et passage des tests par lui, **verts sur le rendu d'avant** ; commit.
- [x] Tests d'alignement, de débord et de recouvrement (rouges, sauf ce qui tient déjà), puis le rendu et la fonction d'aide de l'étape 3 ; commit.
- [x] Les trois mutations, consignées avec leur test tué.
- [x] § 2 : scénarios rouges, option, documentation ; commit.
- [x] Manuel (`.tex` seulement, sans PDF).
- [x] PDF avant et après, données inventées, hors du dépôt : facture avec TVA, facture de deux pages, rappel avec frais, avoir.
- [ ] Dire à la release que la commande de la recette porte `--rendus-changes`, que son script complémentaire doit attendre le verdict correspondant, et que `docs/manual/{fr,en}/images/brochure/facture-qr.png`, qui montre une facture, est à reprendre.
- [ ] Gate complet et E2E complet à la clôture ; `textes_coherents`.

## Pièges des compteurs

- `rendu_avant_apres.rs` et ses voisins : § 1 ; `sources.sha256` date chaque capture et ne se met pas à jour.
- `textes_coherents.rs` : lu à cause du manuel ; aucune liste à étendre. Aucun texte i18n neuf, aucun compteur du frontend.

## Recoupements

- **Epic 70 (loyers), qui reprendra cet epic** : `Q/src/pdf.rs` y est inchangé. Ses tests de PDF de loyer qui liraient une colonne à 130 ou 180 mm passeront par l'outil ; à contrôler à la réunion.
- **120-6a** : n'ajoute qu'un export à `Q/src/pdf.rs`.
- **Recette** : une autre story qui ajouterait un scénario prend le numéro libre suivant.

## Angles morts assumés

- L'outil de preuve et la production mesurent par la même table de chasses (`largeur_mm`) : une table fausse ne se verrait qu'aux PDF avant et après.
- Un prix ou un total de neuf chiffres avant la virgule, ou un taux à deux décimales devant un total de huit chiffres, peut toucher la colonne voisine.
- Avec `--rendus-changes`, la recette ne voit ni deux montants échangés, ni un mot déplacé dans la page ou d'une page à l'autre, ni un trait changé hors du bulletin ; les empreintes du § 1 le voient, sur des pièces de test.

## Notes de version (à reprendre au CHANGELOG)

- Sur les factures, avoirs et rappels en PDF, les prix et les totaux sont alignés à droite et ne dépassent plus le tableau (#1423, #1399). **Une facture dont le PDF est déjà figé garde son PDF** ; un avoir déjà émis, rendu à chaque téléchargement, prend la nouvelle présentation, montants inchangés.

## Questions au Project Lead

Aucune.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction (fiche 120-6, dix issues) : #1399 et #1423 en un geste, preuve par retour à l'empreinte d'avant, sans recapture. |
| 2026-12-28 | Passe 1 de la 120-6 (complète) : 0 CRITICAL, 2 HIGH, 3 MEDIUM, 7 LOW. Coupée en 120-6a et 120-6b sur décision de l'orchestrateur. Remédiés ici : H1 (l'outil ne ramène que les montants et les deux en-têtes, par leur texte), H2 (option déclarée de la recette, § 2), M1 (recouvrements bornés, libellés réels), L1, L2, L7. |
| 2026-12-28 | Passe 2 (complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW, tous remédiés : M1 (étape 3 réduite à « rien n'est resté à gauche », au commit du rendu ; critère 3 limité aux comparaisons exactes), L1 à L8. Retranchés : comparaison des listes, trois scénarios, deux mutations. Ajouté : bulletin de versement exigé au pixel près par la recette. |
| 2026-12-28 | Passe 3 (ciblée, Sonnet) : 0/0/0/2, texte seul, remédiés par l'orchestrateur : taille de la trame (2481 pixels), et part de Guy distinguée de celle de l'orchestrateur. Validation terminée. |
| 2026-12-28 | Développement, passe « écrire d'abord » (Opus 5.6) : code, tests, manuel et recette écrits, rien compilé ni joué. |
| 2026-12-28 | Revue de code P1 (complète) : 0 CRITICAL, 2 HIGH, 0 MEDIUM, 1 LOW, prémisses vérifiées, tous remédiés : durée de vie `&'static str` d'un test, saut de ligne du `mutool` factice, commentaires des deux bornes de libellés. |
| 2026-12-28 | Au premier jeu, S23a rougit : `tail -c N` d'uutils 0.10 rend des octets de trop depuis un tube. Le bulletin se lit désormais par décalage (`tail -c +K`), la trame comptée d'abord ; la fiche écrivait `tail -c 9229320`. |
| 2026-12-28 | Revue de code P2 (ciblée) : 0/0/0/1, remédié au seul fichier de test : l'écart de S23d tombe sur le premier octet du bulletin. Mutation d'`OCTETS_BULLETIN` : un octet de moins, ou 100, rougit S23d ; un octet de trop, S23a. Partie 3 rejouée, verte. Boucle terminée : HIGH 2 puis 0, LOW 1 puis 1. |

## Dev Agent Record

**Modèle** : Opus 5.6. Écrit d'abord sans rien compiler, puis joué après la revue P1.

**Prémisses** relues à `038047778` : confirmées (`COL_UNIT` 130 mm, `COL_TOT` 180 mm, montants posés par leur bord gauche, « Page n / N » finissant à 190 mm). Recouvrements calculés sur la table des chasses, hors test : le plus serré est *Rimanenza da pagare* devant CHF 9'999'999.99, 1,67 mm.

**Ce qui a tourné** (`kesh-qrbill` entier par nextest, huit tests ignorés comme avant)

| État | Résultat |
|---|---|
| Outil de preuve sur le rendu d'avant | 243 verts sur 243 : l'outil est l'identité |
| Tests neufs sur le rendu d'avant (`e103a86c5`, durée de vie corrigée) | 4 rouges sur 247, les quatre tests neufs |
| Rendu neuf, dernier code | 247 verts sur 247 ; clippy de la crate vert |
| Mutation : total abaissé de 0,1 mm | 22 rouges, dont `neuf_pieces_chiffrees_se_rendent_comme_apres_85_11` |
| Mutation : filet du pied raccourci de 1 mm | 7 rouges, dont `dix_pieces_d_une_page_se_rendent_comme_avant_la_pagination` |
| Mutation : libellés du pied alignés à 190 mm | 9 rouges, dont `le_pied_complet_imprime_net_base_par_taux_et_brut` |
| Recette, partie 3, script d'avant l'option | S23 rouges, « S23c sans l'option » vert |
| `pdf_avant_apres_e2e`, `invoice_pdf_e2e`, `invoice_line_types_e2e`, rendu d'avant puis rendu neuf | 50 verts sur 50, deux fois |
| `textes_coherents` | 87 verts sur 87 |
| clippy de `kesh-qrbill` et `kesh-api`, `fmt` du dépôt | verts |
| Recette, partie 3, dernier code | verte, 211 s sur 600 s, station chargée |

**PDF avant et après** : les 58 pièces de `capture_qr_facture`, comparées par les fonctions mêmes de la recette avec le vrai `mutool` : mêmes pages, mêmes mots, trame de 2481 × 3508, bulletin identique partout ; seul diffère le bas de l'avoir de plusieurs pages, qui n'a pas de bulletin. Planche regardée : facture, rappel, facture de deux pages, avoir.

**Écarts à la fiche**

- `tail -c +K` et non `tail -c 9229320` : `tail -c N` d'uutils 0.10 rend, depuis un tube, des octets de trop selon le découpage des écritures.
- Cinq commits de code et non trois : test et correctif séparés, au rendu comme à la recette (consignes communes), pour montrer les rouges.
- « Rien n'est resté à gauche » est une assertion **à l'entrée de l'outil** et non une fonction à part : aucun site ne peut l'oublier. Elle épargne un texte qui part de l'abscisse d'avant *et* finit au bord (montant large d'exactement 10 ou 27 mm).
- Test de plus : `l_outil_ne_ramene_que_les_montants_et_les_deux_en_tetes`, sur des PDF fabriqués.
- `COL_TOT` disparaît de la production, où plus rien ne le lisait.

**Pour la release** : la commande de la recette porte `--rendus-changes` ; le verdict finit alors par ` ; rendus : CHANGEMENT DÉCLARÉ (…)`, que le script complémentaire doit attendre ; `docs/manual/{fr,en}/images/brochure/facture-qr.png` est à reprendre.

**Non prouvé** : ni gate complet, ni E2E, ni vraie recette de montée avec `--rendus-changes`.

**Fichiers** : `crates/kesh-qrbill/src/{pdf,fixtures}.rs`, `crates/kesh-qrbill/tests/rendu_{avant_apres,une_page,numero_long,plusieurs_pages}.rs`, `crates/kesh-api/tests/{pdf_avant_apres_e2e,invoice_pdf_e2e,invoice_line_types_e2e}.rs`, `scripts/recette-montee.sh`, `scripts/tests/recette-montee.test.sh`, `docs/testing.md`, `docs/manual/fr/chapitres/utilisateur/facturation.tex`.
