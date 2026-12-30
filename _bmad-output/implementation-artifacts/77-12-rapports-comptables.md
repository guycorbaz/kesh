# Story 77-12 : Chapitre « Rapports comptables » (rapports et TVA)

Status: in-progress (écriture, revues et chapitre TVA terminés ; reste la réponse sur R4316, question 2)

Epic 77 (#1507), ligne U17. Documentation, plus le chemin d'une garde de test.
Inventaire des règles : `77-12-inventaire-regles.md` (plage R3800 à R4499).

## Story

En tant qu'utilisateur qui n'est pas comptable, je veux lire mes rapports, puis déclarer, corriger
et payer ma TVA par étapes courtes, afin de ne déposer aucun décompte faux.

## Périmètre

- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (1395 lignes, environ
  34 000 mots, dont plus des trois quarts sur la TVA).
- Le guide `docs/manual/guide-de-redaction.md` s'applique en entier.
- Aucune règle de TVA ne change. Une contradiction se signale, elle ne se tranche pas.
- Le chapitre ne traite pas la clôture d'un exercice : elle est au chapitre des exercices. Seule la
  concordance annuelle de TVA en dépend (bloc F).
- Hors périmètre : le code, les catalogues i18n, les autres chapitres (sauf un renvoi cassé), les
  PDF (régénérés à la release), l'annexe des versions, sauf
  ceci : la mention « 0.23.0 » (devise en tête de chaque page) passe à son entrée si cette
  version y figure encore à la livraison ; « 0.7 » en est sortie, aucune entrée n'est ajoutée.

Mesure avant (`python3 -I scripts/langage-clair.py mesure|glossaire|structure … --label
sec:rapports`) : 1164 phrases ; moyenne 27,4 mots, médiane 23, la plus longue 167 ; 523 phrases
au-dessus de 25 mots ; 36 paragraphes de plus de 5 phrases ; 234 erreurs de structure ; 2 marqueurs
(R1926, R1887) ; 7 termes à éviter.

## Un chapitre ou deux ?

Recommandé : deux chapitres, « Rapports comptables » et « TVA » (`utilisateur/tva.tex`, étiquette
`sec:tva`), l'un après l'autre. **Décidé par Guy le 2026-12-29 : la TVA a son chapitre, juste après « Rapports comptables ».**

- Lecteur : l'écran range la TVA hors des rapports ; une société non assujettie saute un chapitre.
- Un seul chapitre laisserait les exports des rapports après 800 lignes de TVA.
- Coût : un fichier neuf, son `\input`, sa ligne à `chapitres.txt`, un chemin de test
  (`textes_coherents.rs:2030`). Les étiquettes ne changent pas.

## Découpage

L'inventaire porte 630 règles, dont 503 à écrire (*garder*, *corriger*, *ajouter*). Une étape
zéro et six stories, chacune revue pour elle-même. La lettre d'une story de TVA est celle de son bloc ;
la lettre b ne sert plus, le bloc B étant fondu dans la 77-12a.

| Story | Contenu | Blocs | Règles | À écrire |
|---|---|---|---|---|
| 77-12a | Rapports : période, bilan, résultat, balance, grand livre, devises, balance âgée, journaux, exports | A, B | 162 | 124 |
| 77-12c | Paramètres TVA, activités, parts, codes TVA | C | 91 | 73 |
| 77-12d | Contre-prestations reçues, changement de mode, limites | D | 90 | 80 |
| 77-12e | Décompte d'une période, dette fiscale nette, concordance, fichier XML | E | 101 | 70 |
| 77-12f | Dépôt, correction, concordance annuelle, pièces | F | 86 | 66 |
| 77-12g | Comptabiliser, payer, échéances, acomptes, achats codés | G | 100 | 90 |

**Étape zéro** (après la réponse de Guy ; elle n'est plus un préalable à la 77-12c, écrite à l'emplacement
actuel du texte dans `rapports-comptables.tex`) : un seul commit déplace le texte, sans changer un
mot, de `\subsection{Paramètres TVA}` à la ligne qui précède `\subsection{Visualisation et exports}`. Il
ajoute le fichier, son `\section`, son `\input`, sa ligne à `chapitres.txt`, et change le chemin de la
garde. Les bornes sont des titres : les numéros de ligne bougent.

**La 77-12a peut commencer tout de suite.** Sa rédaction n'a pas besoin du déplacement : elle ne touche que
ce qui précède *Paramètres TVA* et ce qui suit *Visualisation et exports*. Sa **clôture**, elle, l'attend :
les macros `\keshdebuttroisparties` et `\keshfintroisparties` encadrent un chapitre entier, et la TVA est
au milieu. Si Guy préfère un seul chapitre, la 77-12a ne se clôt qu'après la 77-12g. Avant la clôture,
`structure` se joue sur une copie sans la TVA. Dans ce cas, il n'y a pas d'étape zéro, et `T` des sondes
vaut `R`.

- Les stories c à g se suivent dans `tva.tex` ; la 77-12a leur est indépendante. Si le déplacement arrive
  pendant sa rédaction, elle le reprend et ne garde que ses deux parties.
- Chaque story de TVA réécrit des sous-sections entières et laisse le reste intact. La 77-12g pose les
  macros du chapitre TVA.
- `bienvenue-dans-kesh.tex` liste les chapitres réécrits : la 77-12a y ajoute le sien à sa clôture, la
  77-12g le sien.
- `sprint-status.yaml` n'a qu'une clé pour la 77-12 : l'orchestrateur y met les six.

## Plan des chapitres, par gestes

« Rapports comptables »

| Story | Section (geste) | Étiquettes gardées |
|---|---|---|
| a | Choisir un rapport (tableau des onglets, R3885) et sa période | — |
| a | Lire le bilan | — |
| a | Lire le compte de résultat | — |
| a | Regrouper et déplier les comptes | `sec:rapports-groupes` |
| a | Comprendre un compte montré de l'autre côté | `sec:rapports-miroirs` |
| a | Contrôler la balance | — |
| a | Voir le détail d'un compte | `sec:grand-livre` |
| a | Lire un compte en devise | `sec:rapports-devise` |
| a | Suivre les factures en retard | `sec:balance-agee` |
| a | Lire les journaux et ouvrir une pièce justificative | `sec:journal-justificatifs` |
| a | Exporter un rapport | `sec:rapports-exports` |

« TVA »

| Story | Section (geste) | Étiquettes gardées |
|---|---|---|
| c | Comprendre la TVA dans Kesh (l'ordre des gestes de l'année) | — |
| c | Régler la TVA de la société | `sec:parametres-tva` |
| c | Régler les activités et leurs taux nets | `sec:activites-tva`, `sec:limites-tdfn` |
| c | Tenir les codes TVA | `sec:codes-tva` |
| c | Choisir un code TVA | `sec:selecteur-code-tva` |
| d | Déclarer la TVA au paiement (contre-prestations reçues) | `sec:recu-tva` |
| d | Changer de mode au 1er janvier | `sec:recu-transition` |
| d | Limites connues des contre-prestations reçues | `sec:recu-limites` |
| e | Lire le décompte d'une période | `sec:decompte-tva` |
| e | Lire un décompte au taux de la dette fiscale nette | `sec:decompte-tva-tdfn` |
| e | Comparer le décompte avec les livres | `sec:decompte-tva-concordance` |
| e | Télécharger le fichier XML | `sec:decompte-tva-xml` |
| f | Déposer un décompte | `sec:depot-tva` |
| f | Corriger un décompte déposé | `sec:decompte-tva-corriger` |
| f | Établir la concordance annuelle | `sec:concordance-tva` |
| f | Garder les pièces du dépôt | `sec:pieces-depot-tva` |
| g | Comptabiliser un décompte | `sec:decompte-tva-comptabiliser` |
| g | Payer la TVA ou recevoir un remboursement | `sec:decompte-tva-payer` |
| g | Suivre les échéances | `sec:echeancier-tva` |
| g | Saisir les acomptes | `sec:acomptes-tva` |
| g | Lire l'écriture d'un achat codé | `sec:factures-fournisseur-codees` |

`sec:rapports` et `sec:tva` (neuve) restent sur le `\section` de leur chapitre (G29). L'écran écrit
« Justificatifs » : ce mot ne sert qu'en citation, le terme du glossaire est « pièce justificative ».

Le titre « **Limites connues des contre-prestations reçues** » se garde mot pour mot : le produit le
cite (`ftl:5572, 6229, 7293`, `invoice-warnings.ts:106`, `src/errors.rs:2796`), et un test le vérifie
(`vat_mode_transitions_e2e.rs:3203`). Les autres titres suivent le plan.

Tableaux uniques, un par sujet :

1. **Erreur ou ajustement ?** (f, `sec:erreur-ou-ajustement`, neuve). Partout dans le chapitre : une
   **erreur** d'un décompte déposé donne un décompte rectificatif ; un **ajustement** (avoir, escompte,
   perte) va dans une période ouverte. Cas à prévoir : période jamais déposée (on la corrige avant de
   déposer) ; contre-prestations reçues (rien à ajuster sur une facture non encaissée) ; rectificatif après
   la concordance (ne pas déclarer deux fois) ; passage à la TDFN ; transition de mode ; différence trouvée
   en bouclant l'année (question 2). La concordance annuelle exige que toutes les périodes soient déposées
   dans Kesh, ne se dépose qu'une fois et ne se corrige pas.
2. **Pourquoi une ligne n'est pas comptée** (e) : la cause, le geste.
3. **Ce que Kesh sert selon la méthode et le mode** (c) : formulaire, dépôt, XML, écriture. Il
   remplace quatre listes de limites.
4. **Ce que Kesh refuse** : un tableau `keshrefus` par section qui en a.

Le tableau 1 n'existe qu'à la 77-12f. D'ici là, les stories c, d et e renvoient à
`sec:decompte-tva-corriger`, où l'ancien texte dit déjà la règle.

## Renvois entrants à préserver

Relevé à la base de cette fiche. La 77-6 et la 77-9 changent plusieurs lignes : refaire le relevé à
l'étape 0 de chaque story.

| Étiquette | Citée par (chapitres du manuel utilisateur) |
|---|---|
| `sec:rapports-miroirs` | plan comptable, premiers pas, tableau de bord |
| `sec:grand-livre` | lettrage, plan comptable, premiers pas |
| `sec:journal-justificatifs` | écritures, facturation |
| `sec:rapports-exports` | conseils |
| `sec:parametres-tva` | carnet d'adresses, facturation, gestion de votre compte |
| `sec:activites-tva` | écritures, facturation |
| `sec:codes-tva` | annexes, carnet d'adresses, écritures, facturation, gestion de votre compte, onboarding |
| `sec:selecteur-code-tva` | écritures, facturation, plan comptable |
| `sec:recu-tva` | annexes, bienvenue, écritures, facturation, factures fournisseurs, plan comptable, réconciliation |
| `sec:recu-transition` | annexes, écritures, exercices, facturation, factures fournisseurs |
| `sec:recu-limites` | facturation, factures fournisseurs |
| `sec:decompte-tva` | annexes, bienvenue, écritures, facturation |
| `sec:decompte-tva-tdfn` | annexes, bienvenue, écritures, factures fournisseurs |
| `sec:decompte-tva-concordance` | réconciliation |
| `sec:depot-tva` | bienvenue, écritures, factures fournisseurs, réconciliation |
| `sec:decompte-tva-corriger` | écritures, factures fournisseurs |
| `sec:concordance-tva` | bienvenue |
| `sec:pieces-depot-tva` | écritures |
| `sec:decompte-tva-comptabiliser` | bienvenue, écritures, plan comptable, réconciliation |
| `sec:decompte-tva-payer` | FAQ, réconciliation |
| `sec:echeancier-tva` | annexes |
| `sec:acomptes-tva` | annexes, réconciliation |
| `sec:factures-fournisseur-codees` | bienvenue, factures fournisseurs |

Citées seulement dans le chapitre : `sec:rapports-groupes`, `sec:rapports-devise`,
`sec:limites-tdfn`. Sans renvoi : `sec:rapports`, `sec:balance-agee`, `sec:decompte-tva-xml`. Toutes
se gardent.

Le chapitre analytique renvoie au chapitre « Rapports comptables » par son nom : ce nom ne change
pas. Le manuel d'administration, « Les factures déjà écrites sans code TVA », est cité par le
produit (`ftl:7702`) : on y renvoie, on ne le recopie pas.

## Tests qui lisent ce chapitre

Dans `crates/kesh-api/tests/textes_coherents.rs`, sauf mention.

- `la_reprise_d_une_facture_transitionnee_remplace_le_signalement` (l. 2028) lit **ce fichier par
  son chemin** (l. 2030). Elle interdit « Les factures à faire vérifier », « ne re-diffère » et
  « re-différée ». Elle exige mot pour mot : « Une facture passée par plusieurs changements de mode
  est reprise à chaque transition, pour la part encore due. » (R4139). La 77-12c change le chemin,
  la 77-12d garde la phrase.
- G27 exige chaque montant de l'exemple entre `% exemple-presentation:debut` et `:fin` (R3864).
  L'exemple reste, la prose autour se réduit.
- G1 (`crates/kesh-db/src/repositories/vat_rates.rs`) veut les taux de 2018 à 2023 dans un seul bloc
  `% taux-2018-2023:debut` / `:fin` (l. 1198), dans un seul chapitre (R4060).
- G12 exige au moins 7 fois « en commençant par le plus récent » dans tout le manuel : compter avant
  et après.
- G29 : un seul `\section` par chapitre, avec son `\label` ; `chapitres.txt` dans l'ordre du maître.
- G2 (« Réglages » interdit), G19 (adresses au tag), G4 bis et ter, G18 bis, G25, G26, G37 et
  `MULTI_SOCIETE_TOTAL` lisent le manuel entier.
- Deux commentaires du code nomment la section *Paramètres TVA* (`vat_settings.rs:294`,
  `droit.rs:105`) : ces mots, le seuil de libération et les exceptions restent dans la section.

La rédaction ne lance pas de test si la machine est prise ; la CI de la PR les joue.

## Redites à réduire (TVA)

Pour les rapports, les sorts *renvoyer* de l'inventaire suffisent.

| Sujet | Aujourd'hui | Un seul endroit |
|---|---|---|
| Limites du taux de la dette fiscale nette | activités, décompte, dépôt, comptabilisation | tableau par méthode |
| Erreur, ajustement, rectificatif | décompte, transition, dépôt, corriger, concordance | tableau « Erreur ou ajustement ? » |
| Lignes non comptées | avertissements, dette fiscale nette, dépôt, XML | tableau de la 77-12e |
| Gel après le dépôt | dépôt, concordance, comptabilisation | `sec:depot-tva` |
| Brouillon dépassé par les livres | deux paragraphes du dépôt | `sec:depot-tva` |
| Statut, échéance, intérêts d'un paiement | panneau *Paiement*, échéancier, acomptes | `sec:decompte-tva-payer` |
| Compte interne en contre-prestations reçues | deux fois | `sec:recu-limites` |
| Achat codé | 73 lignes, reprises au chapitre fournisseurs | `sec:code-tva-facture-fournisseur` |

## Accord avec les chapitres voisins

- **Factures fournisseurs (77-9)** : R3135 à R3147, R3166 et R3167 disent le code, la TVA facturée et
  la part non déductible. La 77-12g y renvoie (R4446) et ne garde que l'écriture obtenue (R4447).
  L'étiquette `sec:code-tva-facture-fournisseur` n'existe qu'après la fusion de la 77-9 : la 77-12g
  se rédige après. R3144 renvoie en retour à `sec:factures-fournisseur-codees`.
- **Réconciliation (77-11)** : le rapprochement d'un paiement de TVA et son annulation y sont écrits.
  La 77-12g donne le compte et le résultat, puis renvoie.
- **Écritures (77-6)** : le code sur une ligne, l'activité d'une exportation et les effets d'un gel y
  sont écrits.
- **Facturation** : avoirs, escompte, perte et solde du reste.

## Limites et retraits

- Les affirmations fausses sont les lignes *corriger* de l'inventaire, avec leur preuve.
- Limites déclarées qui restent, chacune en une phrase, car les taire pourrait fausser une déclaration :
  R4109, R4110, R4140, R4157, R4296, R4297, R4360. R4100, R4104 et R4124 se disent en une phrase commune.
- Tout retrait d'une règle de TVA a été relu : aucun ne change un montant ou un chiffre déclaré. Si le
  développement en trouve un, la règle se garde.

## Critères d'acceptation

1. Chaque règle *garder*, *corriger* ou *ajouter* figure une seule fois, avec son marqueur `% R####`
   (deux au plus par rangée). R1926 et R1887 se gardent.
2. Chaque règle *renvoyer* est un renvoi ; chaque règle *retirer* est absente.
3. « Je me suis trompé, que faire ? » n'a qu'une réponse par situation, dans un seul tableau. Aucune
   phrase ne laisse croire qu'une erreur déposée se reporte au décompte suivant.
4. Toute phrase de TVA est vraie pour les deux modes et les trois méthodes, ou dit pour lesquels elle
   vaut.
5. Aucun conseil ne fait déclarer ou payer deux fois la même TVA.
6. Le texte ne promet rien pour ce que Kesh refuse : décompte au taux forfaitaire ; dette fiscale
   nette avec contre-prestations reçues.
7. Chaque sigle et chaque terme de TVA est expliqué à sa première apparition (AFC, TDFN,
   contre-prestations convenues et reçues).
8. Aucun numéro de version ni d'issue, aucune adresse d'API, aucun logiciel tiers hors de ceux que
   Kesh lit.
9. Les étiquettes citées ailleurs, le titre et la phrase exigés par le produit et les tests sont
   gardés. Les sondes sont jouées à la fin de chaque story.
10. `langage-clair.py` : aucune phrase au-dessus de 25 mots dans les sections livrées, sauf une phrase
    exigée par un test ; mesure avant et après au Dev Agent Record.
11. Repère de longueur : les deux chapitres réunis font moins de la moitié des mots actuels. Aucune
    règle ne se perd pour l'atteindre.
12. Le commit de déplacement (étape zéro) ne change aucun mot : le `diff` des lignes triées, avant et
    après, ne montre que l'en-tête du fichier neuf.

## Tâches

- [ ] Étape 0 de chaque story : relire au code les règles d'argent et de TVA ; refaire le relevé des
      étiquettes entrantes.
- [x] 77-12a : rapports (blocs A et B), texte écrit.
- [x] 77-12a : clôture après le déplacement (macros du chapitre, `bienvenue-dans-kesh.tex`, captures).
- [x] Étape zéro de la TVA : le déplacement, un seul commit.
- [x] 77-12c : réglages, activités, codes, tableau par méthode ; texte écrit, avant le déplacement.
- [x] 77-12d : contre-prestations reçues, transition, limites ; texte écrit.
- [x] 77-12e : décompte, dette fiscale nette, comparaison avec les livres, fichier XML ; texte écrit.
- [x] 77-12f : dépôt, tableau « Erreur ou ajustement ? », correction, concordance annuelle, pièces ; texte écrit.
- [ ] 77-12f : clôture après la réponse de Guy sur R4316 (question 2) ; ajuster alors la rangée du tableau, R4019, R4218
      et R4293.
- [x] 77-12g : comptabiliser, payer, échéances, acomptes, écriture d'un achat ; texte écrit. Renvois en deux sauts
  visés sur la section finale : `annexes.tex` (R4566), carnet d'adresses, écritures, gestion de compte.
- [x] 77-12g : revue terminée.
- [ ] Manuel : chaque règle visible est écrite ; PDF non commités.

## Sondes

`R=…/rapports-comptables.tex`, `T=…/tva.tex` (`docs/manual/fr/chapitres/utilisateur/`), `I` =
l'inventaire. `B` borne la story par ses blocs : `B='A|B'` pour la 77-12a, `B=C` pour la c, etc.

1. Marqueurs : `diff <(awk -F'|' -v b="$B" '/^## Bloc/{split($0,x," ");ok=(x[3]~"^("b")$")} ok&&/^\| R[0-9]/&&$6~/^ *(garder|corriger|ajouter)/{gsub(/ /,"",$2);print $2}' $I | sort) <(grep -h '%' <les sections livrées> | grep -oE 'R(3[89]|4[0-4])[0-9]{2}|R1926|R1887' | sort)` : vide.
2. Correction : `grep -nE 'rectificatif|rouvr|ajustement|période suivante|période ouverte|concordance annuelle' $T` : hors du tableau unique et des deux sections qu'il sert (`sec:decompte-tva-corriger`, `sec:concordance-tva`), chaque ligne est un renvoi.
3. Versions, issues, API : `grep -nE '[Vv]ersion|\\#[0-9]+|Epic|/api/|\b0\.[0-9]+\.[0-9]+' $R $T | grep -vE '^[^:]+:[0-9]+:\s*%'` : il ne reste que « version » d'un décompte ou d'un formulaire.
4. Étiquettes : `grep -rhoE '\\label\{[^}]*\}' docs/manual/fr | sort` avant et après : aucune ne disparaît. Puis aucun `\ref` sans `\label`.

La revue de chaque story relit en plus, avec leur preuve au code : les boutons (« grisé », « inactif »,
« paraît »), les mots « toujours », « jamais », « aucun », « tout », et chaque phrase qui nomme un mode ou
une méthode, contre le tableau par méthode.

## Captures à prendre

Base de démonstration, thème clair. Les trois premières sont des emplacements `TODO`.

1. `rapport-bilan.png` : bilan à plat.
2. `rapport-resultat.png` : compte de résultat à plat.
3. `balance-agee.png` : trois clients, deux tranches au moins.
4. Paramètres TVA : tableau des années, avec le bouton *Transition* (nouvelle).
5. Codes TVA : la liste (nouvelle).
6. Transition proposée, avant la confirmation (nouvelle).
7. Case à cocher des lignes non comptées, au dépôt (nouvelle).

Les autres images appelées sont dans `docs/manual/fr/screenshots/`. Le rédacteur en garde une ou deux
par geste, et vérifie que chacune montre encore l'écran actuel.

## Les questions à Guy

1. **Un chapitre TVA à part ?** Répondu le 2026-12-29 : oui, juste après « Rapports comptables ». Recommandé. La rédaction de la 77-12a n'attend pas la réponse ; sa clôture
   et toute la TVA l'attendent.
2. **Différence trouvée en bouclant l'année.** La règle reste : erreur, décompte rectificatif ; ajustement,
   période ouverte. Le chapitre actuel ajoute une voie : l'erreur trouvée à la clôture se corrige à sa date
   dans la période rouverte, et la concordance annuelle la déclare, sans rectificatif. Kesh le permet.
   Le manuel garde-t-il cette voie pour les seules différences trouvées en bouclant l'année ?
   La clôture de la 77-12f attend la réponse (R4316). D'ici là, R4019 (77-12c), R4218 (77-12e) et R4293
   (77-12f) citeront le rectificatif, et la concordance selon la réponse.
3. **Échéancier et acomptes.** Un seul acompte saisi fait disparaître de l'échéancier toutes les autres
   échéances légales d'acompte de l'année. Le manuel le dira. Faut-il aussi changer le code ?

## À vérifier au texte légal

Aucun texte de loi n'a été relu : le chapitre n'affirme rien de plus que l'écran sur ces points.

- Art. 37 al. 5 LTVA : qui a droit au taux forfaitaire (R3987).
- Taux forfaitaire : périodicités permises (R3988).
- Art. 37 al. 4 LTVA et art. 79 OTVA : durées avant un changement de méthode, correction au passage à la
  TDFN (R3997, R4024).
- Art. 129 OTVA, art. 41 et 72 LTVA : rectificatif, ajustement, concordance (R4298, R4316).
- Délais de 180 et 240 jours (R4313) ; acomptes, minimums, seuils de 50 % et 35 % (R4434, R4445).
- Motif de paiement « J2025 » de la concordance (R4328) : écrit à l'écran, source à trouver.
- Chiffres du formulaire que le code marque « à confirmer » (R4038) ; chiffre des codes T0011 à T0020
  (R4297) ; usage du chiffre 415 en TDFN (R4296).
- Imputation d'un achat contre-passé après le passage à la TDFN (R4218).
- Pratique de l'AFC, à vérifier auprès d'elle : import d'un rectificatif ou d'une concordance par le portail
  (R4251, R4318) ; échéance à une date arrondie (R4414).
- Art. 10 al. 2 let. a LTVA : une société sous le seuil est-elle libérée d'office, sauf renonciation ? Le manuel n'affirme
  rien et renvoie à la fiduciaire (R4424, R4429, R4430, qui rapportent les avis de l'écran).
- Point ouvert, à trancher avec R4316 : période où compte l'avoir qui corrige une facture fausse déjà déclarée (art. 27
  LTVA). Le manuel renvoie à la fiduciaire ; la ligne de l'erreur exclut ce qu'un avoir a déjà corrigé.
- Écart de quelques centimes au chiffre 500, né d'arrondis de factures justes : quoi en faire (R4257).
- Période déposée hors de Kesh avec d'autres chiffres que les siens : marche à suivre pour la concordance
  (R4320).

## Angles morts

- Règles retirées sans preuve cherchée, comme dit à l'inventaire : R3946, R4288, R4339.
- Limites R4100, R4110 et R4140 : établies à la lecture du code par la 77-12d (Dev Agent Record), sans test qui
  les rejoue. La borne « un ou deux centimes » de R4100 n'est pas prouvée : le manuel écrit « quelques centimes ».
- Règles de conseil ou de procédure, sans contrôle de Kesh : R4121, R4218, R4298, R4303.
- Seuil des organisations sans but lucratif et prévision à douze mois : non calculés par Kesh (R4431).

## Constats hors périmètre

- Échéancier : voir la question 3 (`core/vat_calendar.rs:463-477`). Pour une année sans inscription, un
  acompte déjà saisi reste listé, alors que l'écran dit qu'il n'y a pas d'échéance (R4413).
- Transition : l'aperçu n'annonce ni un verrou de période qui couvre une régularisation (R4102), ni un
  compte de TVA d'un mauvais type (R4141). La confirmation échoue alors, et rien n'est écrit.
- Grand livre : le choix « Tous les comptes mouvementés » (`ftl:4278`) rend aussi les comptes à solde sans
  mouvement (R3897).
- La tranche « 90+ » de la balance âgée commence à 91 jours (R3925).
- `ftl:6725` annonce qu'un écart « entrera dans une période suivante » : contraire à la règle de l'erreur
  (R4285). `ftl:6715` parle d'une « écriture correctrice datée d'une période ouverte », sans distinguer
  l'ajustement de l'erreur (R4277).
- `ftl:7822` promet que le libellé et les comptes analytiques d'une écriture de transition se corrigent ; le
  serveur le refuse (R4129).
- Contre-prestations reçues, acquisition d'avant un changement de taux payée après : le formulaire la classe
  au taux nouveau et le XML annonce un montant dû faux (#2352). Choix de l'orchestrateur, dit à Guy : le calcul ne change pas, le manuel
  écrit la limite (R4174).
- L'avertissement « ligne étrangère ignorée » (`core/vat_form.rs:1603-1608`) ne paraît jamais au décompte : la
  lecture ne prend que les codes suisses (`db/vat_form.rs:108`) (R4170).
- La comptabilisation d'un décompte rouvert s'annule, mais ne se refait pas sur cette version : seul le
  rectificatif déposé se comptabilise (R4380). Le dialogue d'annulation (`ftl:6968`) promet pourtant que le
  décompte « pourra être comptabilisé à nouveau ».
- `ftl:6604` invite à modifier un brouillon : un brouillon se supprime, il ne se modifie pas (R4283).
- `ftl:6496` conseille, en TDFN, le code d'achat sans impôt préalable, que le sélecteur n'offre pas dans cette
  méthode (`fe/vat-codes/vat-code-select.ts:174-181`) (R4212, R4448).

## Notes de version

Manuel utilisateur : le chapitre « Rapports comptables » est réécrit en langage clair, et la TVA a son
propre chapitre.

## Dev Agent Record

### 77-12a (2026-12-29)

- Base : fusion de `docs/77-6-9-11-reunis` (`3b4440b37`), sans conflit.
- 124 règles écrites sur 124 (blocs A et B), une fois chacune, sonde 1 vide. Le texte de TVA est inchangé
  (`diff` vide entre *Paramètres TVA* et la section des exports).
- Mesure des seules parties A et B, avant puis après : 305 et 374 phrases ; moyenne 24,1 et 9,6 mots ; la plus
  longue 167 et 25 ; au-dessus de 25 mots 110 et 0 ; paragraphes de plus de 5 phrases 8 et 0 ; 7857 et 4365
  mots (`wc -w`). Après : 0 erreur de structure, 0 terme à éviter. La mesure et la structure se jouent sur une
  copie sans la TVA.
- Étiquettes : aucune ne disparaît ; trois sont neuves (`sec:rapports-bilan`, `sec:rapports-resultat`,
  `sec:rapports-balance`), pour le tableau des onglets.
- Étape 0 : relus au code le cumul du bilan, le résultat de la période, l'ouverture et la clôture de la balance
  et du grand livre, les tranches de la balance âgée, la date du complément, les lignes de total du CSV. Aucun écart
  avec l'inventaire.
- Règles des exports du rapport affiché (R3818 à R3821) écrites à la section des exports ; R3944 (adresse de la
  page) à la première section.
- Contrôles : `make fr` sans renvoi indéfini, PDF remis à l'état commité ; `textes_coherents` et
  `mcp_matrice_manuel` : 89 tests verts. Gate complet non lancé.
- Annexe : l'en-tête répété en tête de chaque page passe à l'entrée 0.23.0.
- Captures : `mi-bilan`, `mi-resultat`, `mi-balance`, `rd-bilan-usd`, `rd-balance-usd` et `rd-grand-livre-usd`
  montrent un ancien écran (bouton *Générer*, dates vides, ancien mot de l'analytique). Elles ne sont plus appelées ; leurs
  fichiers restent. À refaire : `mi-bilan` et `rd-grand-livre-usd`, plus `grand-livre` (nouvelle).
  `rapport-bilan-groupes` reste, avec un onglet TVA disparu depuis : à refaire avec les autres.

### 77-12c (2026-12-29)

- 73 règles écrites sur 73 (bloc C, R1887 compris), une fois chacune, sonde 1 vide. Le reste du chapitre est
  inchangé.
- Mesure des deux passages réécrits, avant puis après : 172 et 352 phrases ; la plus longue 89 et 25
  mots ; au-dessus de 25 mots 78 et 0 ; paragraphes de plus de 5 phrases 5 et 0 ; 4901 et 3146 mots
  (`wc -w`). Après : 0 erreur de structure, 0 terme à éviter.
- Étiquettes : aucune ne disparaît ; une est neuve, `sec:tva-comprendre`, pour le tableau par méthode et mode.
- Étape 0 : relus au code les réglages, refus et motifs, les activités, taux nets et parts, les règles et le jeu
  de codes (31 recomptés), le sélecteur, et ce que Kesh sert par méthode et mode. Aucun écart avec l'inventaire.
- Écarts au plan : un titre provisoire, « Contre-prestations reçues et changement de mode », précède l'ancien
  texte du bloc D, qui serait sinon passé sous les activités ; la 77-12d le remplace. Le tableau par méthode
  porte R4023 et R4025. Quatre phrases sans règle à l'inventaire : la définition de l'impôt sur les acquisitions ; le
  renvoi à l'écran *Taux de TVA*, que d'autres chapitres font mener à `sec:parametres-tva` ; ce que Kesh fait quand
  le réglage d'une année manque ; les trois années terminées et réglées en TDFN qu'exige l'avertissement des taux.
  La remédiation de la revue passe 1 en ajoute quatre : les comptes de TVA et le rôle des comptes d'attente à désigner
  dans la mise en place ; les activités à créer en TDFN ou au taux forfaitaire ; la nouvelle année et ses taux nets à
  régler chaque année ; le bouton *Transition*, d'un mode à l'autre en méthode effective.
- Contrôles : `make fr` sans renvoi indéfini, PDF remis à l'état commité ; `textes_coherents` et
  `mcp_matrice_manuel` : 89 tests verts ; `le_manuel_cite_les_taux_poses_par_kesh` (`kesh-db`) vert. Gate
  complet non lancé.
- Captures à prendre : `tva-parametres` et `tva-codes-liste` (nouvelles), en commentaire dans le texte.

### 77-12d (2026-12-29)

- 80 règles écrites sur 80 (bloc D), une fois chacune, sonde 1 vide. Le reste du chapitre est inchangé. Trois
  sous-sections remplacent le titre provisoire.
- Mesure du passage réécrit, avant puis après : 139 et 239 phrases ; moyenne 28,4 et 10,4 mots ; la plus
  longue 117 et 24 ; au-dessus de 25 mots 61 et 0 ; paragraphes de plus de 5 phrases 4 et 0 ; 4164 et
  2888 mots (`wc -w`). Après : 0 erreur de structure, 0 terme à éviter.
- Étiquettes : aucune ne disparaît, aucune n'est neuve. Le titre « Limites connues des contre-prestations
  reçues » et la phrase de R4139, exigés par des gardes, sont gardés mot pour mot.
- Étape 0, les trois limites :
  - R4100, établie : `core/vat_mode_transition.rs`, `repartir`, arrondit chaque état au centime ; la somme est
    exacte par construction ;
  - R4110, établie : sur un compte de charge, la part sans impôt d'un escompte ou d'une perte n'est pas codée
    (`db/invoice_settlements_write.rs`, `untaxed_part`), alors que la régularisation la porte. L'effet demande
    donc une transition confirmée en retard, ce que le texte précise ;
  - R4140, établie, avec une cause plus précise : `core/vat_form.rs`, `ventes_anciennes_des_groupes`, reconnaît
    l'ancien taux à un centime près par ligne. Au-delà, le montant compte au chiffre du taux du jour ; l'impôt vient des lignes,
    le total des livres reste exact. Le fichier XML, qui recalcule l'impôt, annonce en
    revanche un autre montant dû (revue passe 1, M2) ; le texte dit de ne pas le déposer.
- Le chemin par compte interne, écrit deux fois auparavant, l'est une seule fois, en étapes. Phrases sans marqueur,
  reprises de l'ancien texte : ce qui reste possible en TDFN et au taux forfaitaire, quand la marche se ferme, la
  facture qui quitte la balance âgée.
- Contrôles : `make fr` sans renvoi indéfini, PDF remis à l'état commité ; `textes_coherents` et
  `mcp_matrice_manuel` : 89 tests verts. Gate complet non lancé.
- Captures à prendre : `tva-comptes-differes` et `tva-transition-apercu` (nouvelles), en commentaire dans le texte.

### 77-12e (2026-12-29)

- 70 règles écrites sur 70 (bloc E), une fois chacune, sonde 1 vide. Les blocs A à D et F sont inchangés. Un titre
  provisoire sans étiquette, « Dépôt, correction et paiement du décompte », tient le bloc F, qui serait sinon passé
  sous le fichier XML ; la 77-12f le remplace. C'est la seule erreur que compte la mesure de structure.
- Mesure du passage réécrit, avant puis après : 216 et 243 phrases ; moyenne 31,5 et 10,3 mots ; la plus longue 161
  et 23 ; au-dessus de 25 mots 109 et 0 ; paragraphes de plus de 5 phrases 11 et 0 ; 7190 et 2894 mots
  (`wc -w`). 0 terme à éviter.
- Étape 0 : les règles sont relues au code (`core/vat_form.rs`, `db/vat_form.rs`, `services/concordance_tva.rs`,
  `services/vat_xml.rs`), sans écart avec l'inventaire.
- La limite #2352 (R4174) est dite une fois, sous « Un changement de taux, en contre-prestations reçues »
  (`sec:decompte-tva`), où renvoyait déjà la section des changements de taux. Le fichier XML y renvoie.
- Écart au plan : le tableau unique « Pourquoi une ligne n'est pas comptée » devient deux tableaux de gestes, l'un
  pour les lignes que la méthode ne compte pas, l'autre pour les écarts avec les livres : les gestes diffèrent.
- Étiquettes : aucune ne disparaît, aucune n'est neuve.
- Capture `tva-tdfn-formulaire-par-activite` retirée du texte : trop haute, elle débordait de la page. À reprendre
  sur le formulaire seul (commentaire dans le texte). Les quatre autres captures gardées sont celles de l'ancien texte
  ou du dossier.
- Contrôles : `make fr` sans renvoi indéfini, PDF remis à l'état commité ; `textes_coherents` et
  `mcp_matrice_manuel` : 89 tests verts. Gate complet non lancé.

### 77-12f (2026-12-29)

- 66 règles écrites sur 66 (bloc F), une fois chacune, sonde 1 vide. Les blocs A à E et G sont inchangés. Un titre
  provisoire sans étiquette, « Comptabilisation et paiement du décompte », tient le bloc G ; la 77-12g le remplace. C'est
  la seule erreur que compte la mesure de structure.
- Mesure du passage réécrit, avant puis après : 174 et 223 phrases ; moyenne 26,4 et 8,6 mots ; la plus longue 86 et 25 ;
  au-dessus de 25 mots 81 et 0 ; paragraphes de plus de 5 phrases 3 et 0 ; 5003 et 2354 mots (`wc -w`).
- **R4316, forme neutre** : une erreur trouvée en bouclant l'année se voit avec la fiduciaire, rectificatif ou
  concordance annuelle. La réponse de Guy (question 2) la remplacera. R4218 (77-12e) et R4019 (77-12c) nomment encore
  les deux voies ; R4293 renvoie au tableau.
- Étape 0 : règles relues au code (`core/vat_returns.rs`, `core/freezes.rs`, `core/vat_annual.rs`, `core/vat_form.rs`,
  `services/depots_tva.rs`, `services/concordance_annuelle.rs`, `db/vat_returns.rs`), sans écart avec l'inventaire. Les
  règles des pièces (R4329 à R4343) reposent sur les preuves de l'inventaire et les libellés de l'écran.
- Étiquettes : aucune ne disparaît ; `sec:erreur-ou-ajustement` est neuve, dans « Corriger un décompte déposé », et
  affiche donc le numéro de cette section.
- Phrase ajoutée sans règle à l'inventaire : après la concordance, faire vérifier un rectificatif avant de le déposer,
  puisqu'il peut déclarer une différence deux fois.
- Captures : `tva-depot-05` et `tva-depot-06` gardées. Les images de la réouverture et du rectificatif dépassent la page :
  à reprendre sur le seul panneau. Deux nouvelles à prendre : la case des lignes non comptées et la concordance annuelle.
- Contrôles : `make fr` sans renvoi indéfini, PDF remis à l'état commité ; `textes_coherents` et
  `mcp_matrice_manuel` : 89 tests verts. Gate complet non lancé.

### 77-12g (2026-12-29)

- 90 règles écrites sur 90 (bloc G), une fois chacune, sonde 1 vide. Les blocs A à F sont inchangés. Le titre provisoire
  « Comptabilisation et paiement du décompte » est retiré ; cinq sections remplacent les deux morceaux du bloc.
- Mesure du passage réécrit : mots (`wc -w`) 4905 avant, 2805 après ; phrases au-dessus de 25 mots 85 avant, 0 après ;
  paragraphes de plus de 5 phrases 6 avant, 0 après.
- Étape 0 : règles relues au code (`core/vat_settlement.rs`, `core/vat_payment.rs`, `core/vat_calendar.rs`,
  `core/vat_instalments.rs`, `core/purchase.rs`, `core/vat_received.rs`, `services/decompte_ecriture.rs`,
  `services/paiement_tva.rs`, `routes/vat_instalments.rs`, `VatReturnPaymentPanel.svelte`), sans écart avec
  l'inventaire. R4353, R4378, R4433, R4441 et R4449 reposent sur les preuves de l'inventaire.
- Écarts déclarés : une phrase sans règle à l'inventaire dit ce qu'est le seuil de 100 000 CHF ; le compte différé est
  restreint aux achats en Suisse (`differer` laisse passer importation et acquisition).
- Renvois en deux sauts : « Taux de TVA » vise `sec:prix-taux-ligne` à trois endroits, R4566 vise `sec:tva-comprendre`.
- Étiquettes : aucune ne disparaît, aucune n'est ajoutée. Les cinq captures du bloc sont gardées.
- Contrôles : `make fr` sans renvoi indéfini, PDF remis à l'état commité ; `textes_coherents` et
  `mcp_matrice_manuel` : 89 tests verts. Un premier passage avait rougi sur des montants sans devise : CHF ajouté au
  tableau des achats. Gate complet non lancé.

### Chapitre TVA (2026-12-29)

- Déplacement : 1538 lignes, de « Comprendre la TVA dans Kesh » à « Lire l'écriture d'un achat codé ». Critère 12 tenu :
  le `diff` des lignes triées ne montre que l'en-tête de `tva.tex` ; le bloc déplacé et le reste du chapitre sont identiques.
- Étiquettes : aucune ne disparaît ; `sec:tva` est neuve. Marqueurs distincts : 124 aux rapports, 379 à la TVA.
- Ajouts : les macros des deux chapitres ; la phrase d'ouverture de la TVA, qui dit à qui elle s'adresse ; les deux lignes
  de *Ce que fait Kesh*. Quatre `\Needspace` passent avant leur intertitre, qui se collait sinon au sous-titre suivant.
- Liste des chapitres réécrits : s'y ajoutent *Rapports comptables* et *TVA*, puis *Réconciliation bancaire* et *Lettrage et
  postes ouverts* (77-11, revue terminée, absents jusqu'ici). Les 26 chapitres y sont : la phrase « Les autres chapitres
  gardent leur rédaction ancienne » est retirée.
- Renvois du manuel d'administration : huit nommaient des sections de TVA par leur ancien titre ou sans leur chapitre. Ils
  nomment le chapitre *TVA* et le titre actuel.
- Écart au plan : l'ordre des sections est celui de l'ancien emplacement. *Tenir les codes TVA* et *Choisir un code TVA* restent
  donc vers la fin, au lieu de suivre les activités. Accepté par l'orchestrateur le 2026-12-29 : l'ordre reste.
- Second lot : la liste des chapitres réécrits, complète, est retirée du manuel utilisateur, avec les deux mentions de la
  réécriture à l'annexe des versions ; celle du manuel d'administration, incomplète, reste. Au style commun, la colonne des
  numéros du sommaire est élargie (« 19.10 » se collait au titre). Deux commentaires du code (`vat_settings.rs`,
  `droit.rs`) nomment le chapitre et la section actuels.
- Contrôles : `structure`, `glossaire` et `mesure` sans écart ; `make fr` sans renvoi indéfini, PDF remis à l'état commité ;
  `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise` et `audit_route_registry` : 139 tests verts. Gate
  complet non lancé.

## Change Log

- 2026-12-29 : fiche et inventaire créés. Le découpage en sept stories et le chapitre TVA sont signalés
  au Project Lead.
- 2026-12-29 : validation, passe 1 complète (Opus 5.6, deux lentilles) : rapports 0 CRITICAL, 0 HIGH,
  6 MEDIUM, 14 LOW ; TVA 0 CRITICAL, 2 HIGH, 11 MEDIUM, 14 LOW. Prémisses HIGH et MEDIUM relues au code.
  Remédiés en un lot, sauf l'écart avec le chapitre 77-9, traité par l'orchestrateur. Six stories et une
  étape zéro ; fiche allégée ; liste des points à vérifier au texte légal.
- 2026-12-29 : même lot, relecture au code des règles *garder* des blocs C à G. 307 lignes relues
  sur extraits par deux lecteurs (Sonnet) et l'auteur de la fiche : celles que l'état de travail classait
  *garder*, dont 17 déjà touchées par la passe 1. 50 passent à *corriger* : une fausse (R4170), une dont la
  conséquence était fausse (R4073), les autres sans leur condition (méthode, mode, état du décompte). Avec la
  passe 1, 55 règles *garder* des blocs C à G sont devenues *corriger*, sur 307 au départ. Une dizaine de
  preuves refaites. R4100, R4110 et R4140 restent des limites déclarées par le chapitre, non établies au code.
- 2026-12-29 : validation, passe 2 (deux lentilles) : fiche et blocs A à D 0 CRITICAL, 0 HIGH, 2 MEDIUM,
  13 LOW ; blocs E à G 0 CRITICAL, 0 HIGH, 5 MEDIUM, 9 LOW. Prémisses MEDIUM relues au code. Remédiés en un
  lot, sauf deux points du chapitre 77-9, laissés à l'orchestrateur. Limite des acquisitions décidée : le
  calcul ne change pas, le manuel l'écrit (#2352).
- 2026-12-29 : validation, passe 3 ciblée (Haiku) : 0/0/1/3. Le MEDIUM vise une ligne de la 77-9, déjà corrigée sur la branche
  des chapitres réunis. Les trois LOW de texte sont corrigés ici. Observation vérifiée au code : en TDFN et contre-prestations reçues,
  un achat écrit toujours de l'impôt préalable (`core/purchase.rs:603`) ; mode non servi, dit au manuel d'administration
  (« En contre-prestations reçues, rien ne change »), à joindre à #2254. Validation terminée : passes 1 (0/2/17/28), 2 (0/0/7/22), 3 (0/0/1/3).
- 2026-12-29 : 77-12a écrite (blocs A et B, 124 règles). Sa clôture attend le déplacement du texte de TVA.
- 2026-12-29 : 77-12c écrite (bloc C, 73 règles), à l'emplacement actuel du texte. Le déplacement éventuel de la TVA
  se fera après, en un seul commit, selon la réponse de Guy.
- 2026-12-29 : 77-12a, revue passe 1 complète : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 14 LOW. Prémisse du MEDIUM relue au
  code (`rep/balance_sheet.rs:152-167, 267-280`) : le rôle seul place un compte dans les capitaux propres. Les
  quinze points sont corrigés en un lot, après la fusion des chapitres réunis (77-25 comprise).
- 2026-12-29 : 77-12d écrite (bloc D, 80 règles). Les limites R4100, R4110 et R4140 sont établies au code.
- 2026-12-29 : 77-12a, revue passe 2 ciblée (Haiku) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW. Les LOW A et B, de texte,
  sont corrigés ; le LOW C, facultatif, est laissé. Revue terminée : passe 1 (Sonnet) 0/0/1/14, passe 2 ciblée
  (Haiku) 0/0/0/3.
- 2026-12-29 : 77-12c, revue passe 1 complète (Opus 5.6) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 10 LOW. Prémisses des MEDIUM
  relues au code : chiffre 323 et formulaire sans 400 ni 405 (`kesh-vat/src/droit.rs:64-74`), activités au même taux et
  doute (`core/vat_activity_shares.rs`, règle 6), refus après le passage (R4158), comptes de TVA
  exigés (`db/invoices.rs`) et année jamais reconduite (seul `db/vat_settings.rs` insère dans `vat_years`). Corrigés en un lot ;
  L9 est reporté à la clôture. Deux écarts à la rédaction proposée : « ventes imposables » au M1, puisqu'une exportation
  ne va pas au chiffre 323 ; au L3, le retour au décompte annuel avertit même quand l'année juste avant
  manque (`core/vat_settings.rs:1100-1117`).
- 2026-12-29 : 77-12e écrite (bloc E, 70 règles). La limite #2352 y est dite une fois.
- 2026-12-29 : 77-12c, revue passe 2 ciblée (Sonnet 5.6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW. Prémisse du MEDIUM
  vérifiée au texte : la transition de reçues à convenues n'exige aucun règlement d'avance (`sec:recu-transition`).
  Les cinq points sont corrigés.
- 2026-12-29 : 77-12d, revue passe 1 complète (Opus 5.6) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 14 LOW. Prémisses des MEDIUM
  relues au code : une facture payée ne se solde plus (`db/invoice_settlements_write.rs`, `invoiceAlreadyPaid`) ; le
  montant dû du fichier est recalculé (`services/vat_xml.rs`, `payable_tax: None`) ; l'avertissement vise aussi le solde,
  l'avoir et une transition plus récente (`db/vat_mode_transitions.rs`, `gestes_depuis_in`). Les dix-sept points sont
  corrigés en un lot ; L11 corrige l'inventaire. Le M2 touche aussi deux phrases du bloc E (R4174, R4257). Deux refus
  de `facturation.tex` ne conseillent plus de dater d'une période ouverte ce qui appartient à un décompte déposé.
- 2026-12-29 : 77-12f écrite (bloc F, 66 règles). R4316 y a une forme neutre, en attendant la réponse de Guy.
- 2026-12-29 : 77-12c, revue passe 3 ciblée (Haiku) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, sans rien à corriger. Revue
  terminée : passe 1 (Opus) 0/0/4/10, passe 2 (Sonnet) 0/0/1/4, passe 3 (Haiku) 0/0/0/2.
- 2026-12-29 : 77-12d, revue passe 2 ciblée (Sonnet) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, de texte, corrigés. Revue
  terminée : passe 1 (Opus) 0/0/3/14, passe 2 (Sonnet) 0/0/0/4.
- 2026-12-29 : 77-12g écrite (bloc G, 90 règles). Toutes les règles du chapitre sont écrites ; les renvois en deux
  sauts sont corrigés.
- 2026-12-29 : 77-12e, revue passe 1 complète : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 11 LOW, corrigés. Prémisses des MEDIUM
  relues au code (`core/vat_concordance.rs`, `core/vat_form.rs`, `core/vat_lines.rs`) et au manuel d'administration, qui
  porte seul la règle « quoi recoder, quoi corriger, à quelle date » ; le chapitre y renvoie. Écarts avec la rédaction du
  rapport : L3 nomme aussi la facture fournisseur payée, que le code refuse (`SupplierInvoicePaid`) ; phrases coupées à
  25 mots. M3 est étendu au refus du fichier XML.
- 2026-12-29 : 77-12f, revue passe 1 complète : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 12 LOW. M1, M3, M4, M5 et les LOW corrigés,
  prémisses des MEDIUM relues au code (`core/vat_settlement.rs`, `services/depots_tva.rs`, `kesh-vat/checks.rs`). M2 :
  remède du rapport écarté, car il tranchait un point de loi ; la forme retenue supprime la double déclaration et laisse
  la question ouverte. L2 déplace la ligne voisine de celle de l'avoir, sans en changer le texte. L9 et M5 touchent aussi
  R4210 (bloc E) et R4025 (bloc C). Le refus R4266 dit « levez-en la cause », comme M3 de la 77-12e.
- 2026-12-29 : 77-12e, revue passe 2 ciblée (Sonnet) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW, corrigés. Prémisse du MEDIUM
  relue au code : le recodage est refusé en contre-prestations reçues (`ReceivedMode`) ; le geste est donc borné aux
  contre-prestations convenues, et l'écriture se modifie dans l'autre mode. L3, sans rédaction au rapport, dit de
  corriger le code ou le compte de la ligne.
- 2026-12-29 : 77-12f, revue passe 2 ciblée (Sonnet) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés. Revue terminée :
  passe 1 (Opus) 0/0/5/12, passe 2 (Sonnet) 0/0/0/3. La réponse de Guy sur R4316 reste attendue.
- 2026-12-29 : 77-12g, revue passe 1 complète (Opus 5.6) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 12 LOW, corrigés. Prémisses des
  MEDIUM relues au code et aux écrans (`db/vat_liabilities.rs`, `services/paiement_tva.rs`, `core/vat_calendar.rs`,
  `core/vat_form.rs`, `VatCalendarScreen.svelte`, `vat-returns-labels.ts`). Inventaire corrigé à R4376. L3 ne tranche pas
  l'art. 10 LTVA : le point est à la liste des textes à vérifier.
- 2026-12-29 : 77-12e, revue passe 3 ciblée (Haiku) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, de texte, corrigés. Revue
  terminée : passe 1 (Opus) 0/0/5/11, passe 2 (Sonnet) 0/0/1/3, passe 3 (Haiku) 0/0/0/2.
- 2026-12-29 : 77-12g, revue passe 2 ciblée (Sonnet 5.6) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW, corrigés. Prémisse de M1
  relue au code (`motif_d_indisponibilite`, `core/vat_form.rs`). M2 a une forme plus courte que celle du rapport, au
  même sens. Que le montant du PDF du portail déduise ou non les acomptes reste inconnu : à vérifier auprès de l'AFC.
- 2026-12-29 : 77-12g, revue passe 3 ciblée (Haiku 5.5) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW, corrigés. MEDIUM : le
  lecteur compare le montant du PDF à l'impôt déclaré, sans rien supposer de la pratique de l'AFC. LOW-b : le renvoi va au
  dépôt, qui porte les étapes ; la condition de R4320 (mêmes chiffres) et « sans renvoyer le fichier » y sont jointes,
  car ces étapes font aussi envoyer le fichier au portail.
- 2026-12-29 : 77-12g, revue passe 4 ciblée (Sonnet) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW, corrigés mot pour mot. La
  règle des acomptes part du total dû (impôt déclaré moins les acomptes versés), sans comparer avec le montant du PDF.
- 2026-12-29 : 77-12g, revue passe 5 ciblée (Haiku) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW. L'orchestrateur reclasse le
  MEDIUM en LOW : « ce montant » suivait immédiatement le total dû, seul le mot était à préciser. Les trois LOW, de
  texte, sont corrigés. Revue terminée : passe 1 (Opus) 0/0/6/12, passe 2 (Sonnet) 0/0/2/4, passe 3 (Haiku) 0/0/1/2,
  passe 4 (Sonnet) 0/0/1/1, passe 5 (Haiku) 0/0/0/3 après reclassement.
- 2026-12-29 : décision de Guy, la TVA devient un chapitre à part, après « Rapports comptables » (question 1). Étape zéro faite
  en un commit, sans changer un mot ; macros, ouverture, liste des chapitres réécrits et renvois dans un second. R4316 reste
  ouverte.
- 2026-12-29 : chapitre *TVA* à part (décision de Guy) ; passe ciblée (Sonnet) sur les deux commits qui suivent le déplacement : 0/0/0/3, corrigés (texte seul), et une quatrième mention « avant cette version » de `facturation.tex`. Revue terminée. R4316 attend un avis de TVA.
