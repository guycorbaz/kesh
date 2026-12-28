# Story 120-6a : rappels, réconciliation et PDF de rapports (lot de 8 issues)

Status: draft

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Issue de la coupe de la 120-6 après sa passe 1 ; les montants du PDF de facture sont à la 120-6b. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Ni migration, ni changement d'API, ni calcul de TVA.*

## Story

En tant qu'utilisateur qui relance ses débiteurs, réconcilie sa banque et remet des PDF,
je veux que l'écran garde mon travail après un échec et que les rapports impriment tout, sans rien recouvrir,
afin de ne pas enregistrer deux fois un rappel ni remettre un document illisible.

## Comment lire cette fiche

- **Une section par issue.**
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.

Chemins : `F` = `frontend/src/lib/features` ; `M` = `frontend/src/routes/(app)/invoices/reminders/+page.svelte` ; `Q` = `crates/kesh-qrbill` ; `K` = `crates/kesh-report/src/pdf.rs`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2279 | P3 | `F/reconciliation/ReconciliationProposals.svelte` |
| 2 | #2291 | P3 | `F/reminders/ManualReminderDialog.svelte` |
| 3 | #2293 | P4 | `F/reminders/ManualReminderDialog.svelte` |
| 4 | #2292 | P3 | `F/reminders/ReminderBatchReport.svelte`, `M` |
| 5 | #2274 | P3 | `M`, catalogues |
| 6 | #1637 | P4 | `K` |
| 7 | #1642 | P4 | `K` |
| 8 | #2075 | P3 | `K` ; export dans `Q/src/pdf.rs` et `lib.rs` |

Quatre modules de production : `reconciliation`, `reminders` (et sa page), `kesh-report`, `kesh-qrbill` (un export, aucun rendu changé).

## § 1 — #2279 : un échec d'*Accepter* ou de *Rejeter* efface la liste

**Défaut.** `errorMsg` sert à la lecture (`load`) et aux gestes (`onAccept`, `onReject`). Le rendu l'affiche **à la place** de la liste (l. 889) : une coupure pendant un lot fait disparaître les propositions, la sélection et les traitements d'écart, sans bouton pour les ramener.

**Voulu.** Un geste en échec laisse la liste et la sélection. Une lecture en échec se relit.

**Correctif.** Deux états.

- `errorMsg` reste celui de la lecture : à la place de la liste, un `Notice` de ton erreur, `data-testid="reconciliation-error"`, avec *Réessayer* → `load()`.
- `gestureError`, neuf, écrit par les deux `catch` : un `Notice` **au-dessus** de la liste, `data-testid="reconciliation-gesture-error"`. Effacé au départ d'un geste et au départ de `load()`, par une **écriture sans lecture** : l'`$effect` suit ce que `load()` lit avant son premier `await` (piège écrit dans la fonction).

Recommencer après une réponse perdue est sans danger : le serveur refuse une transaction déjà traitée (`reconciliation-errors-already-reconciled`, `…-transaction-not-pending`), ligne par ligne, et le lot relit ensuite la liste.

**Test rouge** (`ReconciliationProposals.test.ts`) : deux lignes, une cochée, `acceptProposals` rejetée ; attendu : les deux lignes, la coche, l'erreur au-dessus. De même pour *Rejeter*. Lecture en échec : avis, *Réessayer* rend la liste. Les assertions existantes sur `reconciliation-error` après un geste passent à l'identifiant neuf : les reprendre **une à une**, sans affaiblir celles qui portent sur la lecture. Les assertions **négatives** qui suivent un geste (`queryByTestId('reconciliation-error')` nul, l. 1014, 3172, 3521, et 706) deviendraient vraies à vide : elles vérifient l'absence des **deux** identifiants. La l. 611, sans geste, garde le sien.

**Manuel** (`utilisateur/reconciliation-bancaire.tex`, après « Un refus n'empêche pas les autres ») : « Si Kesh ne répond pas, la liste et vos coches restent. Vous pouvez recommencer~: une transaction déjà traitée est refusée, jamais traitée deux fois. Si une ligne devait solder un reste en perte, vérifiez la facture~: son reste peut être encore ouvert, à solder depuis sa fiche. »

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

## § 6 — #1637 : un nom en capitales larges recouvre le montant

**Défaut.** `K` borne les noms en **caractères**, ou pas du tout :

| Site | Borne actuelle | Pire cas |
|---|---|---|
| bilan et résultat à plat, compte en devise (`draw_account_row`) | 34 caractères | 34 « W » |
| bilan et résultat à plat, compte en CHF (`draw_account_row`) | **aucune** ; un nom compte jusqu'à 255 caractères | tout nom long |
| bilan et résultat par groupes (`LibelleGroupe::de`) | 48, ou 34 en devise, moins le retrait | 48 « W » gras |
| balance à plat (`draw_tb_flat_rows`) | 22 (`TB_NAME_MAX_CHARS`) | 22 « W » : 73 mm, fin à 108 mm, sur l'ouverture |
| balance par groupes (`LibelleGroupe::de`) | 22, ou 30 sans numéro, moins le retrait | idem |

**Correctif.** Une seule fonction : le nom borné en caractères comme aujourd'hui (les tests de fidélité lisent ces bornes par `limite_nom_groupe` et `limite_nom_groupe_balance`), puis **abrégé encore** tant que sa largeur mesurée dépasse la place, sur le modèle de `titre_de_rapport_analytique`. Place : du départ du nom, retrait compris, jusqu'à 1 mm avant le plus long montant plausible, « -12'345'678.90 » dans la graisse de la ligne, aligné sur son bord droit. Le suffixe « (solde propre) » ou « (comptes seuls) » reste entier là où il l'est aujourd'hui. Les cinq sites du tableau l'appellent.

Le compte en CHF à plat n'a pas de borne en caractères et n'en reçoit pas : la mesure seule. C'est le même geste ; seul un nom qui touchait le montant s'abrège.

**Test rouge** (`K`, tests internes) : pour chaque site, des « W » à la borne (255 pour le compte en CHF à plat), avec et sans suffixe, maigre et gras : la fin mesurée du nom précède le début du plus long montant plausible. Témoins : « Provisions pour impôts différés » reste entier au bilan ; à la balance, 22 lettres minuscules restent entières.

**Manuel** (`utilisateur/rapports-comptables.tex`, note des exports) : après la liste des bornes, « Un nom trop large pour sa colonne, en capitales par exemple, s'abrège plus tôt, pour ne pas recouvrir le montant. » Et « celui d'un compte que l'export à plat n'abrège pas » devient « celui d'un compte que l'export à plat n'abrège que s'il touche le montant ».

## § 7 — #1642 : un titre de groupe en devise reste seul en bas de page

**Défaut.** `draw_tb_grouped_rows` réserve 2 lignes au titre d'un groupe **ouvert**, dans tous les cas (`if fx.is_some() { 2.0 } else { lignes_liees(ligne) }`). C'est trop peu dès qu'une seconde ligne en devise s'ajoute :

- sous-totaux sur le titre : le titre et le premier compte ont chacun leur seconde ligne, il en faut 4 ;
- sous-totaux en pied : le titre n'a pas de montant (`fx` vide), mais le premier compte a sa seconde ligne, il en faut 3 ;
- titres emboîtés : le premier titre ne compte que le second, qui part ensuite avec son compte et laisse le premier seul.

Une ligne de plus, le remède de l'issue, ne couvre que le deuxième cas.

**Correctif.** Une fonction `lignes_a_garder(lignes, i)` : si la ligne `i` est le titre d'un groupe ouvert, la somme des lignes imprimées depuis `i` jusqu'à la première qui n'est **pas** un tel titre, comprise ; sinon les seules lignes de `i`. Une ligne imprimée compte 2 si elle porte sa seconde ligne en devise, 1 sinon, selon la même condition que le dessin (`ligne.devise()` **et** `porte_montant`). La balance l'appelle, et `draw_grouped_rows` aussi, où chaque ligne compte 1 : le bilan a le même défaut sur les titres emboîtés. `lignes_liees` disparaît.

**Test rouge** (`K`, tests internes) : groupe ouvert en USD amené au bas de la page par un nombre variable de lignes ; pour chaque nombre, le titre et le premier compte, seconde ligne comprise, sont sur la même page. Trois cas : sous-totaux sur le titre, en pied, titres emboîtés ; le dernier aussi au bilan. Témoin : un groupe simple en CHF ne change pas de page.

**Manuel** : rien, il promet déjà que « le titre d'un groupe ouvert ne reste pas seul ».

## § 8 — #2075 : le libellé du grand livre est coupé à 26 caractères

**Défaut.** `K` (l. 2530) : `truncate_with_ellipsis(&line.description, 26)`. Un libellé compte jusqu'à 500 caractères ; le PDF en perd la fin, souvent le nom ou la période.

**Correctif.** Retour à la ligne à la largeur mesurée, comme la désignation d'une facture.

- Largeur : de `LEDGER_COL_DESC` (63 mm) à la contrepartie (111 mm), moins 2 mm, soit 46 mm en corps 8.
- Coupe : `couper_ligne_a` de `Q/src/pdf.rs` convient (entre deux mots, un mot trop long se coupe où il tient) ; l'exporter sous un nom public documenté, plutôt que la recopier. Elle ne coupe qu'à l'espace : réduire d'abord toute suite de blancs, retours à la ligne et tabulations compris, à une espace (`split_whitespace`). Sinon un retour à la ligne, que le PDF n'imprime pas, collerait deux mots.
- Première rangée : date, pièce, journal, contreparties et montants, à leur place d'aujourd'hui. Rangées suivantes : le libellé seul, au pas `LINE_HEIGHT_MM`. La seconde ligne en devise vient après la dernière.
- Le mouvement ne se coupe pas entre deux pages : la garde du saut (`cursor_y − 2 × LINE_HEIGHT_MM − seconde_ligne`) compte les rangées en plus. 500 caractères larges donnent une trentaine de rangées, moins d'une page ; un test le vérifie sur 500 « W ».
- La réserve d'ouverture d'un compte (`ensure_space_for_rows(4.0)`, ou `5.0` en devise) promet le bandeau, l'ouverture **et** un mouvement : y ajouter les rangées en plus du premier mouvement. Sinon une page peut porter le bandeau, l'ouverture et « À reporter » seuls.
- Un libellé vide après coupe garde une rangée.

**Test rouge** (`K`, tests internes) : libellé de 80 caractères, tous ses mots au PDF, dans l'ordre, sans « … », montants sur la première rangée ; même cas sur un compte en devise ; mouvement de quatre rangées au bas d'une page : entier sur la suivante, « À reporter » et « Report » justes ; premier mouvement de quatre rangées au bas d'une page : le compte entier commence sur la suivante ; libellé avec un retour à la ligne : deux mots séparés. Les références `mono_devise/*/grand_livre.pdf.txt` ne contiennent aucun « … » : elles doivent rester **vertes sans réenregistrement** (`KESH_FIXTURES_ENREGISTRER` ne se lance pas).

**Manuel** (même note qu'au § 6) : retirer « libellé » de la liste des textes abrégés du grand livre et ajouter « Le libellé d'un mouvement s'y imprime entier, sur autant de lignes qu'il faut. »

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
6. **#1637** — au bilan, au résultat et à la balance, à plat comme par groupes, aucun nom ne recouvre un montant jusqu'à « -12'345'678.90 », au pire cas « W ».
7. **#1642** — à la balance et au bilan par groupes, un titre de groupe ouvert garde sur sa page son premier compte entier, dans les deux positions de sous-total et sous des titres emboîtés.
8. **#2075** — le grand livre en PDF imprime chaque libellé entier, jusqu'à 500 caractères ; un mouvement ne se coupe pas entre deux pages, et un compte ne commence pas sans son premier mouvement.
9. `git diff` vide sur `crates/kesh-db/`, sur les routes de `kesh-api` et sur les références de rendu (`crates/kesh-qrbill/tests/fixtures/`, `crates/kesh-report/tests/fixtures/`).

## Tâches

- [ ] Relire les prémisses au commit de départ ; noter les lignes déplacées.
- [ ] § 1 à § 8, un commit chacune.
- [ ] Manuel : § 1, 4, 5, 6, 8 (`.tex` seulement, sans PDF).
- [ ] Captures et PDF avant et après, données inventées, hors du dépôt : bilan, balance et grand livre ; fenêtres du § 3 et du § 5 ; erreurs du § 1.
- [ ] Gate complet et E2E complet à la clôture ; `textes_coherents`.

## Pièges des compteurs

- `notice-inventory.test.ts` : `F/reconciliation/ReconciliationProposals.svelte: 2` (entrée neuve) ; la page des rappels passe de 2 à 3.
- `i18n-keys.test.ts` : `sitesTotal` (6687 au commit lu) se recompte après le lot.
- `rendu_avant_apres.rs` : rien ici, aucun rendu de `kesh-qrbill` ne change.
- `textes_coherents.rs` : lu à cause des catalogues et du manuel ; aucune liste à étendre.

## Recoupements

- **Epic 70 (loyers), qui reprendra cet epic.**
  - `ReconciliationProposals.svelte` et son test y changent beaucoup ; le bloc d'erreur et les deux `catch` y gardent leur forme : reporter le § 1 tel quel.
  - `Q/src/lib.rs` y ajoute des exports, comme le § 8 : garder les deux.
- **120-6b** : `Q/src/pdf.rs`, ici un seul export, là le dessin des montants : sans conflit de fond.
- **120-8** : elle dit toucher aussi `kesh-report` ; à comparer avant le développement.
- **120-3** : `DunningPauseDialog.svelte` n'est qu'à la 120-3. Catalogues communs : garder les deux blocs.

## Angles morts assumés

- **§ 1** : si la réponse d'un lot se perd, le solde en perte d'une ligne acceptée n'est pas rejoué ; la facture reste visiblement ouverte, le manuel le dit.
- **§ 5** : un refus passager (503) ferme aussi la fenêtre et perd la note ; c'est le prix pour ne jamais enregistrer deux fois.
- **§ 5** : l'avis se perd quand on quitte la page ; l'historique de la fiche fait foi.
- **§ 6** : un montant de plus de huit chiffres avant la virgule peut encore toucher un nom long. Les bornes en caractères du journal (27) et des en-têtes ne changent pas ; leur pire cas est écrit au code (#1425).
- **§ 8** : le grand livre abrège encore la pièce (9 caractères : avec plusieurs exercices, « exercice/numéro » d'un exercice au nom long peut perdre le numéro) et les contreparties (10). L'écran et le CSV les donnent entières ; le manuel le dit déjà. Le journal (7) ne s'abrège jamais : le plus long nom en compte six.

## Notes de version (à reprendre au CHANGELOG)

- Le grand livre en PDF imprime le libellé entier de chaque mouvement (#2075).
- PDF des rapports : un nom long ou en capitales ne recouvre plus le montant (#1637) ; le titre d'un groupe ne reste plus seul en bas de page, à la balance en devise comme sous des titres emboîtés (#1642).
- Réconciliation : si *Accepter* ou *Rejeter* échoue, la liste et les coches restent (#2279).
- Rappel manuel : sans réponse du serveur, Kesh invite à vérifier l'historique au lieu de laisser recommencer (#2274) ; la saisie est figée pendant l'enregistrement (#2291) et la fenêtre tient sur un petit écran (#2293).
- Le compte rendu d'un envoi de rappels en lot donne le numéro des factures (#2292).

## Questions au Project Lead

Aucune.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction (fiche 120-6, dix issues). Toutes relues au code et retenues. |
| 2026-12-28 | Passe 1 de la 120-6 (complète) : 0 CRITICAL, 2 HIGH, 3 MEDIUM, 7 LOW. Coupée en 120-6a et 120-6b sur décision de l'orchestrateur. Remédiés ici : M2 (réserve calculée sur les lignes qui suivent, titres emboîtés et bilan compris), M3 (cinq sites, le compte en CHF à plat traité, même geste), L3, L4, L5, L6. |

## Dev Agent Record

*(vide)*
