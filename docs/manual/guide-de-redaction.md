# Guide de rédaction des manuels de Kesh

Ce guide fixe la façon d'écrire les manuels de Kesh et le guide de l'API. Il vaut pour tout texte neuf
et pour chaque chapitre réécrit. Le chapitre de la facturation du manuel utilisateur
(`\label{sec:facturation}`) est le premier écrit selon ce guide : il sert d'exemple.

**Citez ce guide dans chaque prompt de développement et de revue** qui touche un manuel ou le guide de
l'API, avec le manuel lui-même.

## 1. Le fondement

Le guide suit la norme **ISO 24495-1:2023**, *Langage clair et simple — Partie 1 : Principes
directeurs et lignes directrices*. Elle pose quatre principes : le texte est **pertinent** (il donne
au lecteur ce dont il a besoin, et rien de plus), **trouvable**, **compréhensible** et **utilisable**.
Le lecteur doit trouver ce qu'il cherche, le comprendre du premier coup et savoir quoi faire. Les seuils chiffrés reprennent l'ordre de grandeur des langues contrôlées
de la rédaction technique. La norme est une référence, non un produit.

## 2. Les seuils chiffrés

| Unité | Seuil |
|---|---|
| Phrase de description | 25 mots au plus |
| Étape d'une procédure | 20 mots au plus |
| Paragraphe | 5 phrases au plus |

Une phrase plus longue se coupe en deux. Un paragraphe plus long se coupe, ou devient une liste.

*Avant* (une phrase de 56 mots) :

> Le PDF d'une facture a autant de pages qu'il en faut : les lignes continuent d'une page à l'autre
> sans jamais se couper (une ligne chiffrée s'imprime sur une ligne, un commentaire sur autant de
> lignes que son texte en demande) ; les totaux suivent la dernière ligne […], et la section de
> paiement va en bas de la dernière page.

*Après* :

> Le PDF d'une facture a autant de pages qu'il en faut. Une ligne ne se coupe jamais entre deux
> pages. Une ligne chiffrée prend une ligne. Un commentaire prend autant de lignes que son texte.
> Les totaux suivent la dernière ligne. La section de paiement est en bas de la dernière page.

## 3. Une idée par phrase, une action par étape

- **Une idée par phrase.** Une phrase qui enchaîne deux-points et points-virgules porte souvent
  trois idées : coupez-la.
- **Une action par étape.** Une étape dit un seul geste : un clic, une saisie, un choix.
- **La voix active.** Le sujet agit : « Kesh refuse la validation », non « la validation est
  refusée ».
- **L'impératif dans les procédures.** « Cliquez sur *Valider*. », non « On clique » ni « Il faut
  cliquer ».

*Avant* : « Pour créer un avoir, ouvrez la facture validée concernée et cliquez sur « Créer un avoir »
(réservé aux rôles Comptable et Administrateur). »

*Après* :

1. Ouvrez la facture validée.
2. Cliquez sur *Créer un avoir*.

La règle des rôles va dans la partie « Règles et limites ».

## 4. Un terme par notion

- Chaque notion a un seul nom, celui du **glossaire comptable** du manuel utilisateur
  (`\subsection{Glossaire comptable}`, étiquette `sec:glossaire-comptable`).
- Chaque entrée s'écrit `\keshterme{terme}{définition}{termes à éviter}`. Les termes à éviter se
  séparent par `;`. Le PDF n'imprime que le terme et sa définition.
- Le terme du glossaire égale le lemme de `docs/i18n-glossaire.md` et le libellé fr-CH de l'écran.
- Pas de tournure idiomatique, pas de sous-entendu, pas de synonyme pour varier le style.
- **Certains termes sont interdits par une garde**, non par le glossaire : « Réglages » (G2, écrire
  « Paramètres »), « projet » (G25, écrire « compte analytique »), et les termes de G4, G5 et G20 de
  `crates/kesh-api/tests/textes_coherents.rs`. Ils ne s'écrivent pas dans la troisième colonne du
  glossaire : la garde les lirait et rougirait.

*Avant* : « Facturation QR Bill », puis « la QR-facture » trois lignes plus bas.

*Après* : « QR-facture » partout, comme à l'écran. « QR Bill » est un terme à éviter.

## 5. Un concept par section, en trois parties

Chaque section (`\subsection`) traite **un seul concept**. Elle a trois parties, dans cet ordre :

| Partie | Macro | Contenu |
|---|---|---|
| (a) Le concept | `\keshconcept` (« Ce que c'est ») | ce que c'est, à quoi il sert, ce que Kesh fait |
| (b) La mise en œuvre | `\keshmiseenoeuvre` (« Comment faire ») | les étapes numérotées (`keshetapes`), une action par étape |
| (c) Les règles et limites | `\keshregles` (« Règles et limites ») | refus, bornes, messages, droits, en liste ou en tableau |

**L'introduction d'une section** (avant la partie (a), ou la partie (a) elle-même quand elle ouvre la
section) vise **trois phrases**. Une ou deux de plus sont admises quand la section le demande : **cinq au
plus** (décision du Project Lead du 2026-12-03).

Les annexes (glossaire, tableaux, listes de liens) font exception : ni trois parties, ni `\keshdebuttroisparties`.

Partout ailleurs, les trois parties s'écrivent : `structure` les contrôle. Une partie sans contenu tient en une
phrase (point 15). Le modèle complet est dans `docs/manual/shared/gabarit-section.tex`.
Un chapitre vit dans `docs/manual/fr/chapitres/<manuel>/<nom>.tex` ; la mesure lui prend ce fichier.
Pour ajouter un chapitre, on crée son fichier, on ajoute sa ligne `\input` au fichier maître et sa ligne
`<manuel>/<nom>` à la liste des chapitres, `docs/manual/chapitres.txt`, dans la même story. Sinon le
contrôle automatique des chapitres (la garde G29) échoue. Détail : `docs/manual/README.md`, « Liste des
chapitres ».

Un chapitre réécrit en trois parties s'ouvre par `\keshdebuttroisparties`, juste après son `\section`, et
se ferme par `\keshfintroisparties`, juste avant le `\section` suivant. Entre les deux, une sous-section
commence à la page suivante quand la place manque pour son titre et ses premières lignes : aucun titre ne
reste seul en bas de page. Entre les deux, les trois intertitres s'impriment en début de ligne, en gras,
suivis du texte, et les listes sont resserrées.

La partie (b) change selon le document :

- **manuel utilisateur** : des étapes à l'écran (menu, bouton, champ) ;
- **manuel d'administration** : une suite de commandes, chacune dans un listing, avec ce qu'elle
  affiche ;
- **guide de l'API** (Markdown) : un titre `###` par partie ; la mise en œuvre y est une requête et sa
  réponse.

*Avant* : la sous-section « Validation d'une facture » mêlait les états d'une facture, l'arrondi à
5 centimes, le montant minimum et les comptes des paramètres.

*Après* : quatre sections, « La facture et ses états », « Le total arrondi à 5 centimes », « Le
montant minimum d'une facture », « Valider une facture ».

## 6. La place des règles visibles

Toute règle visible de l'utilisateur s'écrit au manuel : un refus, une borne, un message, un effet,
un droit. Elle va dans la partie (c), en liste ou en tableau, une règle par puce ; deux règles
proches peuvent partager une puce, dans les bornes du point 15. Chaque règle se vérifie au code avant
d'être écrite.

*Avant* : « La rue compte 70 caractères au plus, le numéro et le NPA 16, la localité 35 : un champ
trop long est refusé, jamais coupé, le message nomme le champ […] ».

*Après* :

| Champ | Longueur maximale |
|---|---|
| Rue | 70 caractères |
| Numéro, NPA | 16 caractères |
| Localité | 35 caractères |

- Kesh refuse un champ trop long. Il ne le coupe jamais.

## 7. La place des captures

Une capture se place dans la partie (b), au plus une par tâche. Une capture partielle (le formulaire,
le bouton, l'avis) vaut mieux qu'un écran entier.

*Avant* : la capture de l'écran *Rappels* suivait le titre de la sous-section.

*Après* : elle suit l'étape qui ouvre l'écran.

## 8. Nommer un élément de l'écran

Un élément de l'écran se nomme par son **libellé exact** du catalogue fr-CH
(`crates/kesh-i18n/locales/fr-CH/messages.ftl`), en italique (`\emph{…}`), sous cette seule forme. Un
chemin de menu s'écrit avec la flèche : *Quotidien* → *Échéancier*. Un message de l'écran se cite
entre guillemets, mot pour mot.

*Avant* : « le bouton **« Supprimer »** », « cliquez sur **« Créer un avoir »** », « le bouton
*Régler* ».

*Après* : « cliquez sur *Supprimer* », « cliquez sur *Créer un avoir* », « cliquez sur *Régler* ».

## 9. Ce que la mesure compte

| Élément | Compte pour |
|---|---|
| Un code (`\texttt`, `\keshcommand`, `\keshpath`, `\keshkey`) | un mot |
| Une formule (`$…$`) | un mot |
| Un renvoi (`\S\ref{…}`) | un mot |
| Une citation de l'écran entre guillemets « … » | un mot |
| Les commentaires LaTeX, les listings, les URL, le nom de fichier d'une capture, les titres | rien |
| La légende d'une capture | une phrase |
| Une cellule de tableau | une phrase |
| Un item de liste | un paragraphe |

Une citation longue compte pour un mot : la revue la relit.

## 10. Mesurer et contrôler

Le script `scripts/langage-clair.py` (Python 3, bibliothèque standard seule) mesure un chapitre. Un
chapitre vit dans `docs/manual/fr/chapitres/<manuel>/<nom>.tex` ; la mesure lui prend ce fichier :

```sh
python3 -I scripts/langage-clair.py mesure    docs/manual/fr/chapitres/utilisateur/facturation.tex --label sec:facturation --detail
python3 -I scripts/langage-clair.py glossaire docs/manual/fr/chapitres/utilisateur/facturation.tex --label sec:facturation
python3 -I scripts/langage-clair.py structure docs/manual/fr/chapitres/utilisateur/facturation.tex --label sec:facturation
```

Sans `--label`, le chapitre est celui du premier `\section` du fichier, étiqueté ou non.

- `mesure` : phrases au-dessus du seuil, paragraphes de plus de cinq phrases ;
- `glossaire` : termes à éviter trouvés dans le chapitre ;
- `structure` : parties manquantes, `\subsubsection` ou `\paragraph` restants, capture hors de la
  partie (b), et le nombre de marqueurs de règle `% R###`.

Un chapitre sans étiquette se mesure par ses lignes, comptées dans son fichier : `--lignes A-B` (de la ligne A à la ligne B, incluses). Le script de base ne bloque
rien en CI ; un faux positif (liste, abréviation) se relit à la main.

## 11. Le guide dans les prompts

Chaque prompt de développement et de revue d'un chapitre cite ce guide
(`docs/manual/guide-de-redaction.md`) et le manuel (`docs/manual/`, PDF compris).

## 12. Comment chaque règle se contrôle

| Règle | Contrôle |
|---|---|
| 25 mots par phrase, 20 par étape | mesurée (`mesure`) |
| 5 phrases par paragraphe | mesurée (`mesure`) |
| Un terme par notion | mesurée (`glossaire`), et relue pour les synonymes absents du glossaire |
| Les trois parties, dans l'ordre | mesurée (`structure`) |
| Capture dans la partie (b) | mesurée (`structure`) |
| Une idée par phrase, une action par étape | relue en revue |
| La voix active, l'impératif | relue en revue |
| Le libellé exact de l'écran | relue en revue, contre le catalogue fr-CH |
| Un concept par section | relue en revue, section par section |
| Chaque règle contre le code | relue en revue, fichier et ligne |
| Versions et numéros d'issue | relue en revue (point 13) |
| Aucun nom de tiers | relue en revue, et garde G26 pour sa liste |
| Concision : une règle écrite une fois, pas d'annonce | relue en revue (point 15), mots et pages mesurés à chaque passe |
| Un marqueur `% R###` à chaque règle entrée par une fusion | relue en revue : aucune marque `% report`, inventaire de l'epic fusionné dans la même PR |

**Une puce qui entre par une fusion** (un epic dont la branche reprend `main`) porte son marqueur
`% R###` dès la fusion, tiré du plus grand marqueur du manuel plus un
(`grep -rhoE "% R[0-9]+" docs/manual/fr | sed 's/% R//' | sort -n | tail -1`). La marque `% report`
n'existe plus. L'inventaire de l'epic fusionné reçoit les nouveaux marqueurs dans la même PR. Le script `langage-clair.py` compte les marqueurs `R` suivis d'au moins trois chiffres.

## 13. Versions et numéros d'issue

Le corps d'un chapitre réécrit ne cite **ni numéro d'issue** (« #710 ») **ni version** (« depuis la
version 0.17.5 »). L'historique vit au `CHANGELOG.md` et dans les notes de version.

- Une limite connue citée par son issue reste une règle : elle s'écrit en partie (c), sans le numéro.
- **Une mention de version ne va jamais dans le corps du chapitre : elle va dans l'annexe** « Ce qui a
  changé, version par version » (`sec:evolutions-par-version`). Le chapitre dit la règle d'aujourd'hui,
  et renvoie à l'annexe par `\ref` s'il le faut.
- Une règle qui **concerne des données anciennes** s'écrit par ce que l'utilisateur voit (« une facture
  dont la fiche ne porte pas *Document figé le* », « une sauvegarde ancienne, sans les documents »).
- Réécrire un chapitre qui portait une mention de version ajoute l'entrée à l'annexe.

*Avant* : « Depuis la version 0.17.7, le téléchargement refusé nomme le champ et le caractère à
corriger. »

*Après* : « Le message nomme le champ et le caractère à corriger. »

## 14. Aucun nom de tiers

Un manuel ne nomme aucun logiciel, aucune banque ni aucune entreprise tierce. Une norme se nomme comme
référence : la directive de la QR-facture, ISO 20022, ISO 24495-1.

*Avant* : « Compatible scan par les e-banking suisses et applications mobiles (suivi d'une liste de
banques). »

*Après* : « Les applications de paiement des banques suisses lisent le code QR. »

## 15. Concision

Un texte court se lit et se retrouve plus vite. Chaque mot doit servir au lecteur. La concision sert la
lisibilité : **aucun plafond de pages** ne s'impose à un chapitre. Une documentation un peu plus longue,
mais facile à lire, claire et concise, avec des copies d'écran ou des parties de copies d'écran, vaut
mieux qu'un texte tassé ; l'interligne aéré reste (décision du Project Lead du 2026-12-02).

- **Ne pas redire le concept dans les règles.** La partie (a) dit ce que c'est ; la partie (c) ne le
  répète pas.
- **Une règle s'écrit une seule fois.** Ailleurs, un renvoi suffit : « (\S\ref{sec:pdf-fige}) ».
- **Aucune phrase d'annonce ni de transition** : ni « Cette section décrit… », ni « Voici… », ni « Ci-dessous… ».
  Le titre annonce.
- **Pas de « Comment faire » vide.** Les trois parties restent (point 5, contrôle `structure`). La partie
  « Comment faire » peut tenir en une phrase, sans liste d'étapes, quand le geste est unique. S'il n'y a
  rien à faire, une phrase suffit : « Rien à faire : Kesh l'applique seul. » ou un renvoi vers la section
  qui porte le geste. Pas d'étape évidente (« Lisez le message. »).
- **Les refus voisins vont dans un tableau** à trois colonnes, plutôt qu'en suite de puces :

  | Kesh refuse… | Pourquoi | Que faire |
  |---|---|---|
  | une échéance antérieure à la date | la facture serait échue avant d'exister | corrigez l'une des deux dates |

  En LaTeX, l'environnement `keshrefus` de `kesh-style.sty` pose l'en-tête ; une ligne par refus, terminée par
  `\\` et son marqueur `% R###`.
  - **« Pourquoi »** donne la raison du refus : ce que Kesh protège, ou ce qui rendrait l'opération fausse
    (« le client l'a reçue », « l'écriture serait nulle »). Jamais le contenu du message (« le message
    nomme la ligne ») : ce que nomme le message va dans « Que faire » (« corrigez le prix de la ligne que
    nomme le message »).
  - Un refus qui couvre plusieurs cas donne un motif à chaque cas.
  - **« Que faire »** : chercher le remède dans le catalogue (`messages.ftl`) et dans le chapitre avant
    d'écrire « — ». « — » ne marque qu'un refus sans remède vérifié : on n'invente pas de remède.
  - Une ligne se lit seule : ni « idem », ni « de même » qui renvoie à la ligne voisine ; la condition et le
    lieu (*Administration* → *Facturation*) se répètent.
- **Le mot juste plutôt que le groupe de mots** : « refuse » et non « n'accepte pas de valider » ; « avant »
  et non « à une date antérieure à » ; « si » et non « dans le cas où ».
- **Deux règles proches peuvent partager une puce, une ligne de tableau ou une phrase**, dans deux bornes :
  - **au plus deux marqueurs** par puce, par ligne de tableau ou par phrase ;
  - **jamais deux règles à sujets différents** (la date de facture et l'échéance), ni **à rôles
    différents** (« Seuls le *Comptable* et l'*Administrateur* envoient » et « Seul l'*Administrateur*
    modifie ») : chacune a sa puce.

  Les deux marqueurs restent, et l'inventaire du chapitre le dit. Chaque phrase garde son verbe et se lit
  seule : « Un autre se rouvre au plus court », non « Un autre, au plus court ».

*Avant* : « Cette section décrit comment Kesh calcule l'échéance. L'échéance d'une facture est la date à
laquelle le client doit payer. Kesh calcule l'échéance à partir des conditions de paiement du client. »

*Après* : « Kesh calcule l'échéance selon les conditions de paiement du client. »
