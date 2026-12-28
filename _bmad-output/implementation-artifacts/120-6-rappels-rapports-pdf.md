# Story 120-6 : rappels, réconciliation, montants du PDF de facture et PDF de rapports (lot de 10 issues)

Status: draft

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge, aucune largeur n'a été mesurée par un programme. Release visée : v0.32.0 (provisoire). Ni migration, ni changement d'API, ni calcul de TVA : aucun montant ne change, seule sa place.*

## Story

En tant qu'utilisateur qui relance ses débiteurs, réconcilie sa banque et remet des PDF,
je veux que l'écran garde mon travail après un échec et que les PDF alignent et n'écrasent rien,
afin de ne pas enregistrer deux fois un rappel ni remettre un document illisible.

## Comment lire cette fiche

- **Une section par issue**, sauf § 6 (#1423 et #1399 : un seul geste).
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert. Au § 6, l'outil de preuve se commite **avant** le changement de rendu.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.

Chemins : `F` = `frontend/src/lib/features` ; `M` = `frontend/src/routes/(app)/invoices/reminders/+page.svelte` ; `Q` = `crates/kesh-qrbill` ; `K` = `crates/kesh-report/src/pdf.rs`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2279 | P3 | `F/reconciliation/ReconciliationProposals.svelte` |
| 2 | #2291 | P3 | `F/reminders/ManualReminderDialog.svelte` |
| 3 | #2293 | P4 | `F/reminders/ManualReminderDialog.svelte` |
| 4 | #2292 | P3 | `F/reminders/ReminderBatchReport.svelte`, `M` |
| 5 | #2274 | P3 | `M`, catalogues |
| 6 | #1423, #1399 | P4 | `Q/src/pdf.rs` |
| 7 | #1637 | P4 | `K` |
| 8 | #1642 | P4 | `K` |
| 9 | #2075 | P3 | `K`, export dans `Q/src/lib.rs` |

Quatre modules de production : `reconciliation`, `reminders` (et sa page), `kesh-qrbill`, `kesh-report`.

## § 1 — #2279 : un échec d'*Accepter* ou de *Rejeter* efface la liste

**Défaut.** `errorMsg` sert à la lecture (`load`) et aux gestes (`onAccept`, `onReject`). Le rendu l'affiche **à la place** de la liste (l. 889) : une coupure pendant un lot fait disparaître les propositions, la sélection et les traitements d'écart, sans bouton pour les ramener.

**Voulu.** Un geste en échec laisse la liste et la sélection. Une lecture en échec se relit.

**Correctif.** Deux états.

- `errorMsg` reste celui de la lecture : à la place de la liste, un `Notice` de ton erreur, `data-testid="reconciliation-error"`, avec *Réessayer* → `load()`.
- `gestureError`, neuf, écrit par les deux `catch` : un `Notice` **au-dessus** de la liste, `data-testid="reconciliation-gesture-error"`. Effacé au départ d'un geste et au départ de `load()`, par une **écriture sans lecture** : l'`$effect` suit ce que `load()` lit avant son premier `await` (piège écrit dans la fonction).

Recommencer après une réponse perdue est sans danger : le serveur refuse une transaction déjà traitée (`reconciliation-errors-already-reconciled`, `…-transaction-not-pending`), ligne par ligne, et le lot relit ensuite la liste.

**Test rouge** (`ReconciliationProposals.test.ts`) : deux lignes, une cochée, `acceptProposals` rejetée ; attendu : les deux lignes, la coche, l'erreur au-dessus. De même pour *Rejeter*. Lecture en échec : avis, *Réessayer* rend la liste. Les assertions existantes sur `reconciliation-error` après un geste passent à l'identifiant neuf : les reprendre **une à une**, sans affaiblir celles qui portent sur la lecture.

**Manuel** (`utilisateur/reconciliation-bancaire.tex`, après « Un refus n'empêche pas les autres ») : « Si Kesh ne répond pas, la liste et vos coches restent. Vous pouvez recommencer~: une transaction déjà traitée est refusée, jamais traitée deux fois. »

## § 2 — #2291 : le rappel manuel se modifie pendant l'enregistrement

**Défaut.** `ManualReminderDialog.svelte` : niveau, frais, date et note restent actifs quand `submitting` est vrai ; l'écran peut montrer autre chose que ce qui part.

**Correctif.** `disabled={submitting}` sur les quatre champs.

**Test rouge** (`reminders-close-while-sending-page.test.ts`) : enregistrement retenu, les quatre champs inactifs ; refus : ils se réactivent, valeurs gardées.

**Manuel** : rien.

## § 3 — #2293 : la fenêtre du rappel manuel déborde d'un petit écran

**Défaut.** `Dialog.Content` n'a ni hauteur maximale ni défilement : sur une fenêtre basse, le titre et les boutons sortent de l'écran. Commencer par le constater au navigateur (par exemple 360 × 480), mesure au Dev Agent Record. Si rien ne déborde, l'issue sort du lot.

**Correctif.** Reprendre `ReminderSendDialog.svelte` : `class="flex max-h-[calc(100dvh-2rem)] flex-col"`, et un corps `-mx-1 mt-2 min-h-0 space-y-3 overflow-y-auto px-1 pb-1` pour le texte et les champs. Titre, message d'erreur et boutons restent hors du défilement.

**Test.** Aucun test unitaire ne mesure une hauteur : un test Playwright, fenêtre 360 × 480, *Enregistrer* et le titre dans l'écran. Captures avant et après.

**Manuel** : rien.

## § 4 — #2292 : le compte rendu du lot nomme `#12` au lieu du numéro

**Défaut.** `ReminderBatchReport.svelte` écrit `#{f.invoiceId}`, un identifiant interne que l'utilisateur n'a jamais vu.

**Correctif.** `submitBatch` connaît les lignes envoyées avant l'appel : garder avec le compte rendu une `Map` identifiant → `invoiceLabel(inv)`, relevée **avant** la relecture (une facture peut quitter la liste). Prop facultative `labels` ; repli `#id`. Pas de champ neuf à l'API.

**Test rouge** (`reminders-page.test.ts`) : lot de deux, un refus ; la ligne porte `F-2026-0002`, non `#2`, même si la facture a quitté la liste relue. Les tests du composant sans la prop restent verts.

**Manuel** : dans la règle du compte-rendu, « chacun avec son motif » devient « chacun avec le numéro de la facture et son motif ».

## § 5 — #2274 : un rappel manuel sans réponse se recommence en double

**Défaut.** `confirmManual` (`M:362`) ne traite que les `ApiError`, toutes comme des refus : réseau coupé, la fenêtre reste ouverte avec un message, et un second clic enregistre un second rappel (le serveur accepte deux rappels du même niveau le même jour). Une erreur qui n'est pas une `ApiError` ne dit rien du tout.

**Voulu.** Une issue inconnue ferme la fenêtre, relit la liste et invite à vérifier.

**Correctif.**

- Règle : **`isSettlementOutcomeUnknown`** (tout 5xx, délai, réseau, toute non-`ApiError`). C'est une écriture en base qu'un rejeu doublerait, et un 5xx peut suivre le `COMMIT`. La règle étroite reste celle des **envois** par e-mail : compléter le doc-comment d'`unknown-outcome.ts` d'un paragraphe, et ne pas unifier.
- Une `Map` propre, `unknownManual` (identifiant → numéro), et un avis propre : celui des envois parle d'un e-mail parti et du destinataire, faux ici. Chaque numéro est un lien vers `/invoices/{id}`, où l'historique des rappels tranche ; *Relire* relit la liste.
- Une facture sort de la `Map` quand un rappel manuel réussit pour elle.
- Un refus (4xx) garde la fenêtre ouverte et la saisie, comme aujourd'hui.

**Test rouge** (`reminders-outcome-unknown-page.test.ts`) : `TIMEOUT`, 503 et `new Error()` : fenêtre fermée, liste relue, avis avec le lien, aucun second appel ; 422 : fenêtre ouverte, message ; succès ensuite pour la même facture : avis parti. L'avis des envois ne paraît pas.

**Manuel** (`utilisateur/facturation.tex`, règles des rappels) : « Si la réponse de Kesh n'arrive pas pendant l'enregistrement d'un rappel manuel, la fenêtre se ferme et un avis nomme la facture. Le rappel est peut-être enregistré~: ouvrez la fiche et lisez l'historique des rappels avant de recommencer. »

## § 6 — #1423 et #1399 : montants du PDF alignés à droite

**Défaut.** `Q/src/pdf.rs` pose chaque montant par son bord **gauche** (`COL_UNIT` 130 mm, `COL_TOT` 180 mm) : les décimales ne s'alignent pas (#1423), et un total long dépasse le filet du tableau, qui finit à 190 mm (#1399).

**Décision de Guy** : oui à l'alignement à droite.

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

**Recouvrements à vérifier par `largeur_mm`, dans les quatre langues** : l'en-tête *Prezzo unitario* contre la quantité ; un total de 999'999'999.99 contre le taux ; le plus long libellé du pied et celui du rappel (`REMINDER_LABEL_MAX_CHARS`) contre « CHF 9'999'999.99 ». Test interne, 1 mm de blanc au moins.

### Prouver que seul l'alignement change

L'empreinte d'un rendu contient un condensat de **toutes** les opérations de contenu : elle change dès qu'une abscisse bouge, sans dire laquelle. Réarrêter des empreintes neuves figerait le rendu neuf mais ne prouverait rien. La preuve se fait à l'envers : **on défait le seul déplacement voulu, et l'on doit retrouver l'ancienne empreinte, au bit près.**

1. **Un outil de test**, `montants_ramenes_a_gauche(pdf) -> pdf`, dans `Q/src/fixtures.rs` (fonctionnalité `test-support`). Il relit les opérations de chaque page (police et corps par `Tf`, position par `Td`, texte par `Tj`). Pour chaque texte dont `x + largeur_mm(texte, corps, gras)` égale `BORD_TOT` ou `BORD_UNIT` à 0,01 mm, il remet au `Td` l'abscisse `COL_TOT` ou `COL_UNIT` telle que `printpdf` l'écrit (`Mm(…).into_pt()`), et rien d'autre. Il réécrit le contenu de la page.
   - `empreinte.rs`, comparateur gelé, **ne change pas**.
   - Les bords s'écrivent dans l'outil en dur (190 et 157), non par les constantes de production : sinon les deux côtés viendraient de la même source.
2. **La comparaison.** Les tests qui comparent un rendu à une référence passent le PDF par l'outil, puis comparent à la référence **existante, inchangée**. Condensat égal veut dire : mêmes textes, mêmes ordonnées, mêmes polices, corps, couleurs, filets et code QR, même ordre. Une abscisse déplacée ailleurs, un filet touché ou un montant changé font rougir.
3. **La liste est complète** : sur chaque rendu neuf, avant l'outil, un test exige qu'aucun **montant** ne parte encore de 180 mm ni de 130 mm, et que les textes déplacés soient exactement ceux qui, dans la référence, partent de 180 mm, plus les prix et l'en-tête à 130 mm (les libellés à 130 mm restent).
4. **La preuve se prouve** : avec le rendu d'avant, l'outil ne change rien (identité, empreinte égale) ; c'est l'état de son commit. Mutations à jouer et à consigner : bord à 189 mm ; un montant abaissé de 0,1 mm ; un filet raccourci ; la quantité déplacée. Les quatre doivent rougir.

**Conséquence : aucune référence n'est recapturée ni ajoutée.** Tous les dossiers restent à l'octet près : `avant-0.20.0`, `apres-85-6`, `apres-85-11`, `une-page-avant-1374`, `une-page-apres-85-11`, `avant-108-6`, dans `Q/tests/fixtures/` et `crates/kesh-api/tests/fixtures/`. Contrôle : `git diff --stat` vide sur les deux. `KESH_REFERENCES=ecrire` ne se lance pas.

*Si la réécriture d'une page ne redonne pas le condensat à l'identique (étape 4, avant tout changement de rendu), s'arrêter et le dire : ne pas passer à une comparaison plus faible sans accord.*

### Tests à reprendre

- `Q/tests/rendu_avant_apres.rs` (dont `aucun_montant_ne_change`, qui lit la colonne à 180 mm), `rendu_une_page.rs`, `rendu_numero_long.rs`, `crates/kesh-api/tests/pdf_avant_apres_e2e.rs` : un passage par l'outil, là où le PDF est rendu.
- `Q/tests/rendu_plusieurs_pages.rs` et les tests internes de `pdf.rs` qui lisent un texte par son abscisse : même passage dans leur lecteur commun. Attention aux gardes « rien à une colonne chiffrée » (l. 4834, 7329 ; `COLONNES_CHIFFREES` d'`invoice_pdf_e2e.rs:1308`) : sans le passage, elles deviendraient **vraies à vide**.
- `Q/src/fixtures.rs` (`montants_comparables`, `classer_les_ecarts`) : inchangés, ils reçoivent des textes ramenés.
- Test neuf, **rouge d'abord** : 1.00 et 1'234.50 finissent tous deux à 190 mm ; un total de 9'999'999.99 ne dépasse pas le filet (#1399).

### Ce que voit l'utilisateur

- **Un PDF figé ne change pas** : il est servi depuis son fichier (`serve_frozen`, `issued_invoice_pdf.rs`).
- Prennent l'alignement neuf : une facture figée après la mise à jour, un PDF perdu puis refigé, tout rappel et **tout avoir**, rendu à chaque téléchargement (`credit_notes.rs:438`).

**Manuel** (`utilisateur/facturation.tex`, § *Le pied et les mentions*, règles) : « Les prix unitaires, les totaux et les montants du pied sont alignés à droite, les décimales l'une sous l'autre. »

## § 7 — #1637 : un nom en capitales larges recouvre le montant

**Défaut.** `K` borne les noms en **caractères** : 34 en devise (`ACCOUNT_NAME_MAX_CHARS_FX`), 48 par groupes (`GROUPE_NOM_MAX_CHARS`). 48 « W » gras dépassent la place : la limite est écrite au commentaire de la constante.

**Correctif.** Garder ces bornes (les tests de fidélité les lisent par `limite_nom_groupe`), puis **abréger encore** tant que la largeur mesurée dépasse la place, sur le modèle de `titre_de_rapport_analytique`. Place : du départ du nom, retrait compris, au début du plus long montant plausible moins 1 mm (environ 171 mm, ou 130 mm en devise). Le suffixe « (solde propre) » ou « (comptes seuls) » reste entier. Deux sites : `draw_account_row` (en devise) et `LibelleGroupe::de` pour le gabarit du bilan ; à la balance, la même règle avec la largeur de sa colonne. Un nom ordinaire ne change pas.

**Test rouge** (`K`, tests internes) : 48 « W » et 48 « M » par groupes, 34 « W » en devise, à plat et par groupes, avec et sans suffixe : la fin mesurée du nom précède le début du montant. Témoin : un nom de 48 minuscules reste entier.

**Manuel** (`utilisateur/rapports-comptables.tex`, note des exports) : après la liste des bornes, « Un nom en capitales larges peut s'abréger plus tôt, pour ne pas recouvrir le montant. »

## § 8 — #1642 : un titre de groupe en devise reste seul en bas de page

**Défaut.** `draw_tb_grouped_rows` : `let liees = if fx.is_some() { 2.0 } else { lignes_liees(ligne) }`. Un titre de groupe **ouvert** dont le montant est en devise ne réserve que lui et sa seconde ligne : son premier compte passe à la page suivante.

**Correctif.** Le remède de l'issue (une ligne de plus) **ne suffit pas** : dans un groupe d'une seule devise, le premier compte porte lui aussi une seconde ligne. Réserver `lignes_liees(ligne) × 2` quand `fx` existe : 4 pour un titre ouvert, 2 sinon.

**Test rouge** (`K`, tests internes) : balance par groupes, sous-totaux sur le titre, groupe ouvert en USD, amené au bas de la page par un nombre variable de lignes ; pour chaque nombre, le titre et le premier compte, seconde ligne comprise, sont sur la même page. Témoin : un groupe en CHF ne change pas de page.

**Manuel** : rien, il promet déjà que « le titre d'un groupe ouvert ne reste pas seul ».

## § 9 — #2075 : le libellé du grand livre est coupé à 26 caractères

**Défaut.** `K` (l. 2530) : `truncate_with_ellipsis(&line.description, 26)`. Un libellé compte jusqu'à 500 caractères ; le PDF en perd la fin, souvent le nom ou la période.

**Correctif.** Retour à la ligne à la largeur mesurée, comme la désignation d'une facture.

- Largeur : de `LEDGER_COL_DESC` (63 mm) à la contrepartie (111 mm), moins 2 mm, soit 46 mm en corps 8.
- Coupe : `couper_ligne_a` de `Q/src/pdf.rs` convient (entre deux mots, un mot trop long se coupe où il tient) ; l'exporter sous un nom public documenté, plutôt que la recopier.
- Première rangée : date, pièce, journal, contreparties et montants, à leur place d'aujourd'hui. Rangées suivantes : le libellé seul, au pas `LINE_HEIGHT_MM`. La seconde ligne en devise vient après la dernière.
- Le mouvement ne se coupe pas entre deux pages : la garde du saut (`cursor_y − 2 × LINE_HEIGHT_MM − seconde_ligne`) compte les rangées en plus. 500 caractères larges donnent une trentaine de rangées, moins d'une page ; un test le vérifie sur 500 « W ».
- Un libellé vide après coupe garde une rangée.

**Test rouge** (`K`, tests internes) : libellé de 80 caractères, tous ses mots au PDF, dans l'ordre, sans « … », montants sur la première rangée ; même cas sur un compte en devise ; mouvement de quatre rangées au bas d'une page : entier sur la suivante, « À reporter » et « Report » justes. Les références `mono_devise/*/grand_livre.pdf.txt` ne contiennent aucun « … » : elles doivent rester **vertes sans réenregistrement** (`KESH_FIXTURES_ENREGISTRER` ne se lance pas).

**Manuel** (même note qu'au § 7) : retirer « libellé » de la liste des textes abrégés du grand livre et ajouter « Le libellé d'un mouvement s'y imprime entier, sur autant de lignes qu'il faut. »

## Textes i18n neufs

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reminders-manual-outcome-unknown` | Kesh n’a pas répondu : le rappel manuel est peut-être enregistré pour { $invoices }. Ouvrez la fiche et lisez l’historique des rappels avant de recommencer. | Kesh hat nicht geantwortet: Die manuelle Mahnung wurde für { $invoices } möglicherweise erfasst. Öffnen Sie die Rechnung und prüfen Sie den Mahnungsverlauf, bevor Sie es erneut versuchen. | Kesh non ha risposto: il sollecito manuale potrebbe essere stato registrato per { $invoices }. Aprire la fattura e leggere la cronologia dei solleciti prima di riprovare. | Kesh did not answer: the manual reminder may have been recorded for { $invoices }. Open the invoice and read its reminder history before trying again. |

Reprendre dans chaque langue les mots du titre de l'historique des rappels de la fiche. Clés existantes : `reconciliation-retry` (§ 1), `invoice-settle-unknown-reread` (§ 5).

## Critères d'acceptation

1. **#2279** — un lot en échec laisse la liste, les coches et les traitements ; une lecture en échec offre *Réessayer*.
2. **#2291** — pendant l'enregistrement, aucun champ du rappel manuel ne se modifie.
3. **#2293** — à 360 × 480, le titre et *Enregistrer* restent visibles.
4. **#2292** — le compte rendu d'un lot nomme les factures par leur numéro.
5. **#2274** — une issue inconnue ferme la fenêtre, relit la liste et montre un avis propre au rappel manuel ; un 4xx garde la saisie.
6. **#1423** — prix unitaires et leur en-tête finissent à 157 mm ; totaux, report, pied et rappel, et l'en-tête *Total*, à 190 mm, à 0,01 mm près, sur facture, avoir et rappel.
7. **#1399** — un total de 9'999'999.99 ne dépasse pas le filet.
8. **Seul l'alignement change** — chaque rendu, ses montants ramenés à gauche, a l'empreinte **exacte** de sa référence d'avant ; aucun fichier de référence modifié, ajouté ni retiré ; les quatre mutations rougissent.
9. **#1637** — aucun nom ne recouvre un montant, au pire cas « W ».
10. **#1642** — un titre de groupe ouvert en devise garde son premier compte entier sur sa page.
11. **#2075** — le grand livre en PDF imprime chaque libellé entier, jusqu'à 500 caractères ; un mouvement ne se coupe pas entre deux pages.
12. `git diff` vide sur `crates/kesh-db/` et sur les routes de `kesh-api`.

## Tâches

- [ ] Relire les prémisses au commit de départ ; noter les lignes déplacées.
- [ ] § 1 à § 5, un commit chacune.
- [ ] § 6 : (a) outil de preuve et passage des tests par lui, **verts sur le rendu d'avant** ; (b) test d'alignement rouge ; (c) rendu ; (d) mutations consignées.
- [ ] § 7 à § 9, un commit chacune.
- [ ] Manuel : § 1, 4, 5, 6, 7, 9 (`.tex` seulement, sans PDF).
- [ ] Captures et PDF avant et après, données inventées, hors du dépôt : facture avec TVA, facture de deux pages, rappel avec frais, avoir ; grand livre ; fenêtres du § 3 et du § 5.
- [ ] Gate complet et E2E complet à la clôture ; `textes_coherents`.

## Pièges des compteurs

- `notice-inventory.test.ts` : `F/reconciliation/ReconciliationProposals.svelte: 2` (entrée neuve) ; la page des rappels passe de 2 à 3.
- `i18n-keys.test.ts` : `sitesTotal` (6687 au commit lu) se recompte après le lot.
- `rendu_avant_apres.rs` : § 6 ; `sources.sha256` date chaque capture et ne se met pas à jour.
- `textes_coherents.rs` : lu à cause des catalogues et du manuel ; aucune liste à étendre.

## Recoupements

- **Epic 70 (loyers), qui reprendra cet epic.**
  - `ReconciliationProposals.svelte` et son test y changent beaucoup ; le bloc d'erreur et les deux `catch` y gardent leur forme : reporter le § 1 tel quel.
  - `Q/src/pdf.rs` y est inchangé ; `Q/src/lib.rs` y ajoute des exports, comme le § 9 : garder les deux. Ses tests de PDF de loyer qui liraient une colonne à 130 ou 180 mm passeront par l'outil du § 6 ; à contrôler à la réunion.
- **120-3** : `DunningPauseDialog.svelte` n'est qu'à la 120-3. Catalogues communs : garder les deux blocs.

## Angles morts assumés

- **§ 5** : un refus passager (503) ferme aussi la fenêtre et perd la note ; c'est le prix pour ne jamais enregistrer deux fois.
- **§ 5** : l'avis se perd quand on quitte la page ; l'historique de la fiche fait foi.
- **§ 6** : un prix ou un total de plus de neuf chiffres avant la virgule peut toucher la colonne voisine, comme avant.
- **§ 7** : les bornes en caractères du journal (27) et des en-têtes ne changent pas ; leur pire cas est écrit au code (#1425).
- **§ 9** : le grand livre abrège encore la pièce (9 caractères : avec plusieurs exercices, « exercice/numéro » d'un exercice au nom long peut perdre le numéro) et les contreparties (10). L'écran et le CSV les donnent entières ; le manuel le dit déjà. Le journal (7) ne s'abrège jamais : le plus long nom en compte six.

## Notes de version (à reprendre au CHANGELOG)

- Sur les factures, avoirs et rappels en PDF, les prix et les totaux sont alignés à droite et ne dépassent plus le tableau (#1423, #1399). **Une facture dont le PDF est déjà figé garde son PDF** ; un avoir déjà émis, rendu à chaque téléchargement, prend la nouvelle présentation, montants inchangés.
- Le grand livre en PDF imprime le libellé entier de chaque mouvement (#2075).
- PDF des rapports : un nom en capitales larges ne recouvre plus le montant (#1637) ; à la balance, le titre d'un groupe en devise ne reste plus seul en bas de page (#1642).
- Réconciliation : si *Accepter* ou *Rejeter* échoue, la liste et les coches restent (#2279).
- Rappel manuel : sans réponse du serveur, Kesh invite à vérifier l'historique au lieu de laisser recommencer (#2274) ; la saisie est figée pendant l'enregistrement (#2291) et la fenêtre tient sur un petit écran (#2293).
- Le compte rendu d'un envoi de rappels en lot donne le numéro des factures (#2292).

## Questions au Project Lead

1. **Aligner aussi la quantité et le taux de TVA à droite ?** Votre accord porte sur les montants. Recommandation : non, laisser ces deux colonnes. La fiche est écrite ainsi ; la question ne bloque rien.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction. Dix issues relues au code, toutes retenues ; #1399 et #1423 en un geste. Remède de #1642 corrigé (quatre lignes, non trois). Preuve du § 6 par retour à l'empreinte d'avant, sans recapture. |

## Dev Agent Record

*(vide)*
