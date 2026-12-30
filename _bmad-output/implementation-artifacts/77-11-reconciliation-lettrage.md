# Story 77-11 : Chapitres « Réconciliation bancaire » et « Lettrage et postes ouverts »

Status: review terminée le 2026-12-29 (revue en quatre passes ; restent la réunion avec la 77-9, les captures et la livraison)

Epic 77 (#1507), lignes U15 et U16. Documentation seule, aucun code.
Inventaire des règles : `77-11-inventaire-regles.md` (R3500 à R3799).

## Story

En tant qu'utilisateur qui n'est pas comptable, je veux savoir, pour chaque ligne de mon
relevé, quel geste faire et lequel défaire, afin de ne compter aucune somme deux fois.

## Périmètre

- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` (473 lignes).
- `docs/manual/fr/chapitres/utilisateur/lettrage-et-postes-ouverts.tex` (203 lignes).
- Le guide `docs/manual/guide-de-redaction.md` s'applique en entier.
- Hors périmètre : le code, les catalogues i18n, les autres chapitres (sauf un renvoi
  cassé), les PDF (régénérés à la release), l'annexe des versions.

Mesure avant : à relever au développement avec
`python3 -I scripts/langage-clair.py mesure|glossaire|structure <chapitre> --label sec:reconciliation`
(puis `sec:lettrage`), et à consigner au Dev Agent Record avec la mesure après.

## Découpage proposé

L'inventaire porte 217 règles, au-delà de 120. Quatre stories, chacune revue pour
elle-même, dans cet ordre.

| Story | Contenu | Blocs | Règles |
|---|---|---|---|
| 77-11a | « Lettrage et postes ouverts » en entier | F | 34 |
| 77-11b | Réconciliation : propositions, correspondance, accepter, rejeter, écart, « déjà comptabilisée » | A, B | 88 |
| 77-11c | Écriture manuelle, éclatement, rattacher, régler des factures | C, D | 64 |
| 77-11d | Règles d'affectation, annuler un rapprochement, clôture des renvois | E | 31 |

Les stories 77-11b à 77-11d écrivent le même fichier : elles se suivent, et le chapitre
n'entre dans `main` qu'une fois les trois closes, pour ne pas mêler deux rédactions.
La 77-11a est indépendante.

## Plan des chapitres, par gestes

Chaque sous-section suit les trois parties (concept, mise en œuvre, règles).

| Story | Section (geste) | Étiquettes gardées |
|---|---|---|
| a | Comprendre le lettrage | `sec:lettrage` |
| a | Lire les postes ouverts | — |
| a | Lettrer (à la main, sur proposition) | — |
| a | Délettrer ; table des refus ; périodes | — |
| a | Comptes bancaires et rôles | `sec:lettrage-frontiere` |
| b | Comprendre la réconciliation : qui écrit, qui rattache | `sec:reconciliation` |
| b | Lire une proposition | `sec:algorithme-matching`, `sec:facture-posterieure`, `sec:matching-fournisseur`, `sec:matching-tva`, `sec:reference-qr-rapprochement`, `sec:imputation-score-egal` |
| b | Que faire de cette ligne du relevé ? (tableau unique de tous les gestes) | `sec:que-faire-ligne` (neuve), `sec:facture-designee-qr` |
| b | Accepter, rejeter, lire les échecs | — |
| b | Traiter un écart | `sec:lignes-ecart` |
| b | Ligne « déjà comptabilisée » | `sec:deja-comptabilisee` |
| c | Passer une écriture | `sec:ecriture-manuelle`, `sec:ecriture-manuelle-facture` |
| c | Éclater | — |
| c | Rattacher (les gestes renvoient au tableau) | `sec:rattacher-reglement` |
| c | Régler des factures | `sec:reglement-groupe` |
| d | Régler et tenir les règles d'affectation | `sec:regles-affectation` |
| d | Annuler un rapprochement (seule section qui défait) | `sec:annuler-rapprochement` |

Les tableaux uniques portent une étiquette : `sec:que-faire-ligne` (R3529),
`sec:regles-masquees` (R3537), `sec:traitement-propose` (R3662). Seuls se gardent les titres
qu'un écran ou un autre chapitre nomme ; les autres suivent le plan par gestes. Le titre
« Réconciliation bancaire » ne change pas : le message d'écran
`reconciliation-labels-notice-invoice-designated-explanation` le nomme.

## Renvois entrants à préserver

| Étiquette | Citée par (chapitres du manuel utilisateur) |
|---|---|
| `sec:reconciliation` | bienvenue, comptabilité analytique, conseils, exercices, FAQ, import bancaire, tableau de bord |
| `sec:algorithme-matching` | facturation, FAQ |
| `sec:matching-fournisseur` | factures fournisseurs, FAQ |
| `sec:matching-tva` | FAQ, rapports comptables |
| `sec:reference-qr-rapprochement` | annexes, facturation, FAQ |
| `sec:facture-posterieure` | FAQ |
| `sec:facture-designee-qr` | FAQ |
| `sec:lignes-ecart` | annexes |
| `sec:deja-comptabilisee` | comptes bancaires, comptes prestataires |
| `sec:ecriture-manuelle` | annexes, comptes bancaires, conseils |
| `sec:ecriture-manuelle-facture` | FAQ |
| `sec:rattacher-reglement` | comptes bancaires, comptes prestataires, facturation, factures fournisseurs, FAQ, tableau de bord |
| `sec:reglement-groupe` | comptabilité analytique, facturation, factures fournisseurs, FAQ |
| `sec:regles-affectation` | annexes, analytique, multi-devises, comptes bancaires, comptes prestataires, factures fournisseurs, FAQ |
| `sec:annuler-rapprochement` | analytique, comptes bancaires, comptes prestataires, écritures, facturation, factures fournisseurs, FAQ, import bancaire, rapports |
| `sec:lettrage` | annexes, écritures, facturation, factures fournisseurs, FAQ, rapports |

Au développement : relever les étiquettes citées avant et après, et comparer les deux
listes. Le manuel d'administration cite le geste *Régler des factures…*
(`conformite-legale-suisse.tex`, l. 189) : le libellé se garde.

## Tests qui lisent ces chapitres

`crates/kesh-api/tests/textes_coherents.rs` lit le manuel entier. Trois points touchent
ces chapitres.

- `MULTI_SOCIETE_ASSUME` exige, **une seule fois** dans le manuel utilisateur,
  « deux sociétés d'un même groupe, deux factures du même montant » (l. 2128). La phrase
  vit dans « Lettrage » : la garder mot pour mot, ou changer la garde dans la même story.
  `MULTI_SOCIETE_TOTAL` compte les occurrences du motif : n'en ajouter aucune.
- `le_manuel_dit_l_ordre_de_reouverture` (l. 1922) exige au moins 7 fois « en commençant
  par le plus récent ». Le manuel le porte 8 fois, dont 2 dans « Réconciliation » : en
  garder au moins une.
- G2 (« Réglages » interdit), G19 (URL au tag), G29 (un seul `\section` par chapitre, avec
  son `\label`).

Le développement ne lance pas de test si la machine est prise ; la CI de la PR les joue.

## Redites à réduire

| Sujet | Aujourd'hui | Un seul endroit |
|---|---|---|
| Tout geste sur une ligne du relevé (dépense déjà réglée comprise) | encadré, correspondance, liste des lignes, rattachement, éclatement, règles | tableau « Que faire de cette ligne » (R3529) |
| Quand la règle est écartée | correspondance, acceptation, règles | tableau des règles (R3537) |
| Gestes du lot de paiement | lignes 18, 130-131, 246, 279, 287 | chapitre des factures fournisseurs |
| Traitement d'un écart | panneau, règlement groupé | tableau du règlement groupé (R3662) |
| Annuler le rejet | liste, rattachement | « Rejeter » (R3558) |
| Défaire | rattachement, règlement groupé, perte, règles | « Annuler un rapprochement » |
| Bornes des champs de règle | deux fois | une liste |

## Accord avec le chapitre « Factures fournisseurs » (77-9)

- R3246 (un débit par paiement), R3255 (« débit au relevé » ne libère rien), R3400 (lot
  exécuté, relevé pas encore importé) et R3401 (lot déjà confirmé, débit unique : rejeter)
  ne se redisent pas : ces chapitres y renvoient.
- Une seule règle pour le lot en cours : lignes L1 et L2 du tableau ; L1 renvoie à la section
  du lot, sans redire R3246. À la fusion de la 77-9, `sec:lot-telecharge` devient
  `sec:lot-que-faire` (tâche de la 77-11b).
- R3405 (facture au total sous le centime) reste à la 77-9 : pas de règle ici.
- R3401 et R3632 disent la même chose du débit unique d'un lot confirmé : rejeter, ne pas
  le repasser au journal. #2346 éviterait le cas.
- Un lot encore « Créé » ne se rejette pas avant d'avoir suivi R3246 (ligne L1).
- `sec:lot-que-faire` est une étiquette neuve de la 77-9, absente de cette base : la
  citer seulement après sa fusion.

## Affirmations fausses ou incomplètes à corriger

Les lignes *corriger* (décompte au *Recompte*) de l'inventaire. Les principales :

1. Lettrage : quatre causes empêchent de délettrer, non trois (gel complet d'un compte).
2. Lettrage : la Consultation ne voit pas la raison d'un empêchement.
3. Lettrage : le champ *Code*, les pages de 50, le décompte TVA comme pièce et les bornes
   des propositions manquent.
4. Annulation : reste soldé, seconde transaction, compte clos et compte gelé manquent aux
   refus ; « aucun exercice ouvert » y est de trop (inatteignable).
5. TVA : la phrase sur les règlements sans TVA se dit par mode, dans un tableau.
6. Rattachement : la liste des règlements est bornée à 50, comme celle des écritures.
7. Règles : le code n'exige pas un compte de charge ou de produit.
8. Mentions de version et numéros d'issue dans le corps (et le commentaire « Epic 74 »).
9. Règlement groupé : les factures admises vont jusqu'à 1 jour (clients) ou 7 jours
   (fournisseurs) après la transaction.
10. Facture fournisseur payée : en contre-prestations reçues, son annulation est refusée si le
    paiement a déclaré la TVA en attente.

## Critères d'acceptation

1. Chaque règle *garder*, *corriger* ou *ajouter* de l'inventaire figure une seule fois,
   avec son marqueur `% R###` (deux au plus par rangée) ; les marqueurs déjà posés
   (R1209 à R2273) se gardent, sauf R1983 (note de version de la règle « Contrepartie contient »),
   qui passe à l'annexe ou se retire.
2. Chaque règle *renvoyer* est un renvoi ; chaque règle *retirer* est absente, ou écrite
   aux angles morts.
3. « Que faire quand… » et tout geste qui défait ou corrige : un seul endroit, un seul
   geste par situation. Les règles qui parlent d'annuler, défaire, rejeter ou contre-passer
   sont relues ensemble avant la fin de chaque story.
4. Le texte dit le geste permis et que le message explique un refus ; il ne dit pas dans
   quels cas un bouton paraît (les rôles exceptés).
5. Aucune phrase générale qui admette une exception : sinon un tableau.
6. Aucun conseil ne conduit à payer ou à encaisser deux fois.
7. Toute phrase sur la TVA est vraie en contre-prestations convenues et reçues.
8. Aucun numéro de version ni d'issue, aucun logiciel tiers hors PayPal, Wise et Stripe ;
   les étiquettes citées ailleurs et les titres cités sont gardés.
9. `langage-clair.py` (mesure, glossaire, structure) avant et après, au Dev Agent Record.
10. Les six sondes de la section *Sondes* sont jouées à la fin de chaque story, leur sortie
    jointe au Dev Agent Record. La sonde 1 se borne aux blocs livrés (F pour la 77-11a, A et B
    pour la b, C et D pour la c, E pour la d) ; elle est entière à la d.
11. Gestes du tableau : un mouvement entre vos comptes se traite avant tout ; une écriture
    saisie à la main pour une facture ouverte ne se rattache pas telle quelle ; frais de rappel
    seuls et autre compte bancaire ne se rejettent pas ; après tout geste, une facture dont
    l'argent est parti ne reste pas payable sans que le lecteur en soit averti.

## Tâches

- [x] Étape 0 : contrôler par sondage les preuves de l'inventaire (toutes les lignes portent
      une ligne de code, sauf R3529, présentation, et R3567, retirée).
- [x] 77-11a : réécrire « Lettrage et postes ouverts ».
- [x] 77-11b : tableau « Que faire de cette ligne », propositions, correspondance,
      acceptation, écart, « déjà comptabilisée » ; citer `sec:lot-que-faire` et
      `sec:annuler-reglement-fournisseur` si la 77-9 est fusionnée.
- [x] 77-11c : écriture manuelle, éclatement, rattachement, règlement de factures.
- [x] 77-11d : règles, annulation ; comparer les étiquettes avant et après.
- [x] Manuel : chaque règle visible de la liste ci-dessus est écrite ; PDF non commité.
- [x] Recompte des marqueurs (script ci-dessous).

## Sondes

`R=…/reconciliation-bancaire.tex`, `L=…/lettrage-et-postes-ouverts.tex`
(`docs/manual/fr/chapitres/utilisateur/`), `I` = l'inventaire.

1. Marqueurs (bornés par story, voir le critère 10) : `diff <(grep -E '^\| R[0-9]{4} \|' $I | awk -F'|' '$6 ~ /^ *(garder|corriger|ajouter)/{gsub(/ /,"",$2);print $2}' | sort) <(grep -h '%' $R $L | grep -oE 'R3[5-7][0-9]{2}' | sort)` : vide à la fin (ni manque, ni double).
2. Gestes : `grep -nE '[Rr]ejet|[Aa]nnul|[Cc]ontre-pass|[Dd]éfai|[Rr]attach' $R $L` : chaque ligne reçoit une situation et un geste ; hors du tableau unique et de la section d'annulation, c'est un renvoi ; une situation n'a qu'un geste.
3. Boutons : `grep -nE 'grisé|désactivé|paraît|apparaît|n.est pas offert' $R $L` : chaque ligne avec sa preuve `disabled=` ou `{#if}`.
4. Généralités : `grep -nE '\b(toujours|jamais|aucune?|tout)\b' $R $L` : chacune justifiée.
5. Versions et issues : `grep -nE '[0-9]+\.[0-9]+\.[0-9]+|\\#[0-9]+|Epic' $R $L | grep -vE '^[^:]+:[0-9]+:\s*%'` : vide, dates et montants exceptés.
6. Étiquettes : `grep -rhoE '\\(ref|label)\{sec:[^}]*\}' docs/manual/fr | sort | uniq -c` avant et après, puis `diff`.

Essai sur les chapitres d'avant réécriture (chacune doit y rougir) : au Dev Agent Record.

## Captures à prendre

Base de démonstration, thème clair. Les quatre premières sont des emplacements `TODO`.

1. `reconciliation-auto.png` : liste des propositions, dont une ligne à écart.
2. `reconciliation-manuelle.png` : écriture manuelle.
3. `reconciliation-split.png` : éclatement.
4. `reconciliation-regles.png` : liste des règles.
5. Fenêtre *Rattacher à une écriture existante* (nouvelle).
6. Fenêtre *Régler des factures…* (nouvelle).
7. Écran *Postes ouverts* (nouvelle).

## Les questions à Guy

Non bloquante. Faut-il un paiement partiel des factures fournisseurs dans Kesh ? Aujourd'hui une
facture fournisseur ne se règle que pour son total : un paiement partiel, un escompte ou un rabais
au-delà de l'écart admis passent par un compte d'acomptes, la facture restant « à payer » et
pouvant encore entrer dans un lot. Le manuel le dit et renvoie au fiduciaire (ligne F3).

Le découpage relève de l'orchestrateur.

## Angles morts

- Écart montré différent d'un centime de l'écriture ; « règle du centime » des frais de
  rappel d'un règlement groupé.
- Libellé par défaut : coupe d'un texte de plus de 200 caractères autour de « ) - ».
- Recherche de factures : découpage des mots et des signes.
- Deux onglets ou deux clics simultanés ; délais de relecture d'une réponse lente.
- Virement annulé des deux côtés au même instant.
- Réception d'un versement : devise, compte de versement changé, écriture rattachée des
  deux côtés ou contre-passée.
- Contre-passation d'un règlement annulé puis délettrée ; retour du navigateur sur les
  postes ouverts.
- Virement éclaté sur plus de deux comptes bancaires : le second côté ne se rattache pas.
- L'écran annonce possible une annulation que refuse un exercice postérieur clos (#568).

## Constats hors périmètre

- `administration/conformite-legale-suisse.tex` l. 189 nomme le chapitre « Rapprochement
  bancaire », qui s'intitule « Réconciliation bancaire » : à corriger dans la 77-11b (une
  ligne).
- Le message `reconciliation-link-entries-empty-debit` conseille de rejeter un débit déjà
  comptabilisé. Pour le débit unique d'un lot encore « Créé », il faut d'abord suivre la
  section du lot (R3633). Le manuel le précise ; le message relève du code.
- Le message `open-items-state-paid-without-settlement` nomme une version.
- `reconciliation-failed-rule-masked-overpaid` conseille règlement puis rattachement pour
  quelques centimes en trop, ce qui laisse la banque fausse de l'écart.
- `reconciliation-labels-notice-supplier-invoice-in-batch` et les refus voisins disent
  « annulez le lot » sans la voie « confirmez puis rattachez », et « sinon écriture manuelle »
  sans réserver le cas d'une autre facture saisie.
- `reconciliation-gap-panel-window` propose de rejeter la ligne.

## Recompte

```sh
f=_bmad-output/implementation-artifacts/77-11-inventaire-regles.md
grep -cE '^\| R[0-9]{4} \|' $f
grep -E '^\| R[0-9]{4} \|' $f | awk -F'|' '{s=$6; sub(/^ */,"",s); split(s,a,/[ :,]/); print a[1]}' | sort | uniq -c
awk '/^## Bloc/{b=$3} /^\| R[0-9]{4} \|/{c[b]++} END{for(i in c)print i,c[i]}' $f
```

Au 2026-12-29 : 217 règles — 131 garder, 40 corriger, 18 renvoyer, 4 retirer, 24 ajouter.
Par bloc : A 49, B 39, C 34, D 30, E 31, F 34.

## Notes de version

Manuel utilisateur : les chapitres « Réconciliation bancaire » et « Lettrage et postes
ouverts » sont réécrits en langage clair.

## Dev Agent Record

Essai des sondes sur les deux chapitres avant réécriture (2026-12-29) :

1. Marqueurs : rouge, 195 numéros attendus et absents.
2. Gestes : 130 lignes ; rouge : « autre compte bancaire » reçoit *Rejeter* (réconciliation,
   l. 101-106) et *annulez le règlement* (l. 232).
3. Boutons : 26 lignes ; rouge : le grisage d'*Accepter* est dit avec une cause à la l. 120 et une
   autre à la l. 130, alors que le code en a quatre (`ReconciliationProposals.svelte:937`).
4. Généralités : 73 occurrences. Sonde d'inventaire, non binaire : elle reste rouge tant qu'une
   ligne listée n'est pas justifiée, ce qu'aucune n'est sur l'ancien texte.
5. Versions et issues : rouge, 28 lignes hors commentaires.
6. Étiquettes : essayée sur une copie dont `sec:facture-posterieure` a été retirée ; le `diff`
   la nomme. Sur l'ancien texte elle n'a rien à comparer.

Relecture du tableau (passe 3), de haut en bas, avec une seule ligne de relevé en main. Une
ligne trouvée par cas ; « tête » désigne la quatrième phrase, qui précède le tableau.

| Cas | Ligne |
|---|---|
| Loyer reçu, facture émise au bon montant, proposée par Kesh | tête : accepter |
| Loyer payé en partie seulement | C1 |
| Facture fournisseur payée par e-banking, paiement déjà enregistré sur sa fiche | D1 |
| Facture reçue en papier, pas encore saisie, payée par e-banking pour son montant | F1 |
| Un seul débit pour deux factures fournisseurs | F2 |
| Retrait au bancomat | F4 |
| Frais bancaires | F4 |
| Dépôt de garantie versé par un locataire | C5 (compte de dette) |
| Remboursement d'une assurance | C6 |
| Virement vers le compte d'épargne, dont le relevé est aussi importé | E1 |

La relecture a donné trois précisions, sans ligne ajoutée : E1 se borne aux comptes dont on
importe les relevés (un retrait trouvait E1 et F4) ; C3 parle du paiement d'une facture à venir
(un dépôt de garantie trouvait C3 et C5) ; C5 écarte les remboursements (celui d'une assurance
trouvait C5 et C6).

Écriture (2026-12-29), une par story : 77-11a, puis b, c, d.

Mesures `langage-clair.py` après écriture, sur les deux chapitres entiers : aucune phrase au-dessus
du seuil, aucun paragraphe de plus de cinq phrases, aucun terme à éviter, aucune erreur de
structure ; marqueurs R3 : 30 (« Lettrage ») et 165 (« Réconciliation »), soit les 195 attendus, plus les
32 marqueurs anciens gardés (tous sauf R1983). Mesure
« avant » (relevée après coup sur les fichiers du commit a02d39387) : « Réconciliation » 527
phrases, moyenne 30,4 mots, 265 au-dessus du seuil, 26 paragraphes de plus de cinq phrases ;
« Lettrage » 70 phrases, moyenne 24,7, 21 au-dessus du seuil, 2 paragraphes. Après la revue,
passe 1 : 695 phrases (moyenne 9,4) et 126 (10,3), zéro au-dessus du seuil.

Sondes à la fin : 1, diff vide sur tout l'inventaire ; 2 et 4, relues ; 3, quatre boutons grisés ou
désactivés, chacun prouvé à l'inventaire ; 5, vide ; 6, cinq étiquettes ajoutées, aucune retirée
(`sec:lettrage-ecart`, `sec:que-faire-ligne`, `sec:regles-masquees`, `sec:traitement-propose`,
`sec:accepter-propositions`).

Contrôles à chaque story : `make fr` sans renvoi indéfini (PDF remis à l'état commité), gardes
`textes_coherents` et `mcp_matrice_manuel` vertes à la fin de chacune. Une garde a rougi en
cours de 77-11c (mot « Réglages »), corrigée avant le commit. Confrontation de l'ancien et du
nouveau texte : `kesh-gate-logs/e77/77-11/ac2.md`.

### Sorties des sondes (après la revue, passe 1)

`R` : « Réconciliation bancaire » ; `L` : « Lettrage » ; le nombre est la ligne. Sonde 1 : diff
vide. Sonde 5 : vide. Sonde 6 : cinq étiquettes ajoutées, aucune retirée.

```text
Sonde 2 (gestes)
R:5 R:27 R:33 R:55 R:202 R:205 R:216 R:219 R:220 R:221 R:222 R:223 R:226 R:227 R:231 R:233 R:235
  R:237 R:240 R:276 R:288 R:289 R:305 R:309 R:315 R:322 R:323 R:324 R:348 R:365 R:374 R:382
  R:388 R:395 R:416 R:461 R:465 R:470 R:472 R:475 R:481 R:483 R:484 R:486 R:487 R:489 R:490
  R:491 R:492 R:495 R:504 R:581 R:583 R:591 R:592 R:593 R:651 R:655 R:662 R:666 R:671 R:672
  R:678 R:684 R:689 R:694 R:698 R:707 R:709 R:710 R:712 R:714 R:717 R:721 R:728 R:729 R:738 L:11
  L:15 L:22 L:24 L:63 L:81 L:120 L:123 L:124 L:151 L:152

Sonde 3 (boutons)
R:301 R:376 R:457 R:534 R:573

Sonde 4 (généralités)
R:38 R:78 R:87 R:125 R:132 R:151 R:171 R:189 R:190 R:205 R:227 R:231 R:233 R:285 R:289 R:293
  R:295 R:297 R:302 R:385 R:395 R:412 R:415 R:417 R:420 R:425 R:431 R:530 R:531 R:567 R:578
  R:583 R:603 R:621 R:629 R:696 R:723 R:739 L:21 L:63 L:82 L:116
```

## À la réunion avec la 77-9

À faire quand les deux branches sont réunies ; les étiquettes n'existent pas encore ici.

- Lignes « Lot de paiement en cours » (première) et « Aux livres, sans rien à rattacher » du
  tableau : `sec:lot-telecharge` devient `sec:lot-que-faire`.
- Ligne « Un règlement saisi pour ce virement, mais faux » : renvoyer à
  `sec:annuler-reglement-fournisseur` pour le fournisseur.
- Les autres renvois à `sec:lot-telecharge` du chapitre : les relire.

## Change Log

- 2026-12-29 : fiche et inventaire créés. Le découpage en quatre stories est signalé au
  Project Lead (209 règles).
- 2026-12-29 : passe de preuve avant validation. Les règles sans ligne lue le sont désormais
  (restent R3529, présentation, et R3567, retirée) ; les règles d'argent sont relues au code.
  Texte, preuve ou sort changés : R3513 (corriger vers garder : le chapitre disait vrai),
  R3652, R3669, R3675, R3718, R3721, R3722, R3768.
- 2026-12-29 : validation, passe 1 (complète, Opus 5.6) : 0 CRITICAL, 1 HIGH, 8 MEDIUM,
  17 LOW. Remédiés en un lot : tableau unique « Que faire de cette ligne du relevé ? » (H1,
  M1 à M6), rangées groupées R3581 à R3587 (M7), règle R3588, six sondes (M8), LOW. Les
  défauts de textes d'écran sont notés aux constats hors périmètre.
- 2026-12-29 : validation, passe 2 (complète) : 0 CRITICAL, 1 HIGH, 5 MEDIUM, 10 LOW. Remédiés
  en un lot, en réduisant le tableau de 29 à 18 lignes en cinq groupes. F5 et M1 réduits à une
  ligne (F3) qui renvoie au fiduciaire, sur décision de l'orchestrateur, avec la question à Guy.
- 2026-12-29 : validation, passe 3 (ciblée) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 8 LOW. Appliqués
  en un lot, sans ligne de plus ; L8 tenu dans R3578. Dix cas de relevé relus au tableau (Dev
  Agent Record) : E1, C3 et C5 précisées.
- 2026-12-29 : validation, passe 4 (ciblée) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW. Appliqués
  en un lot, tels que rédigés.
- 2026-12-29 : validation terminée. Passe 5 (ciblée, Opus 5.6) : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  2 LOW, appliqués. Tendance au-dessus de LOW, des passes 1 à 5 : 9, 6, 4, 2, 0. Statut :
  ready-for-dev, puis in-progress (début de l'écriture).
- 2026-12-29 : écriture des quatre stories, un commit chacune. Statut : review. La ligne « Ce
  paiement doit régler une facture ouverte », d'abord écrite à part au tableau, a été fondue dans
  la ligne du compte 2030 : lue seule, elle envoyait tout paiement au 2030.
- 2026-12-29 : revue complète, passe 1 (deux relecteurs) : 0 CRITICAL, 1 HIGH, 13 MEDIUM,
  32 LOW. Remédiés en un lot, prémisses relues au code, aucune réfutée. Règles qu'aucun
  relecteur n'avait lues, relues au code : R3582 reformulée. Confrontation de l'ancien texte
  entier (`ac2.md`). Mettent en garde après une annulation : le tableau, le rattachement et la
  section d'annulation.
- 2026-12-29 : revue, passe 2 (contexte frais) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 12 LOW.
  Appliqués en un lot, tels que rédigés. Dix cas de lecture du tableau refaits : chacun trouve
  la ligne attendue, « loyer payé en partie » sur « Une seule facture, encore due ».
- 2026-12-29, passe 3 ciblée de la revue (Sonnet sur `94a141b5a`) : 0/0/1/2. MEDIUM né de la remédiation P2 : la consigne du versement d'un
  prestataire était dans la colonne « Situation » ; elle a sa rangée (19 lignes au tableau). Deux LOW de texte. Remédiation de l'orchestrateur,
  relue par une passe 4 ciblée.
- 2026-12-29, clôture de la revue : passe 1 (Sonnet) 0/1/13/32 ; passe 2 (Opus) 0/0/2/12 ; passe 3 ciblée (Sonnet) 0/0/1/2 ; passe 4 ciblée (Haiku) 0/0/0/1, laissé.
