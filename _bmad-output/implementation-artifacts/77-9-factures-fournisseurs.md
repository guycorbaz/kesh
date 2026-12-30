# Story 77-9 : Manuel utilisateur, factures fournisseurs et paiements en langage clair (#1507)

Status: review terminée le 2026-12-29 (validée en six passes, revue en trois ; restent les captures et la livraison)

Epic 77 (porteur : #1507). Documentation seule : aucune migration, aucun code de production, aucun changement d'API.
Fiche écrite le 2026-12-29 (Opus 5.6), remédiée le même jour après les passes 1 à 6, sur `d9ccdb02c`, qui contient la 0.32.0. Règles : `77-9-inventaire-regles.md`.

## Story

En tant que personne qui paie des factures sans être comptable, je veux que le manuel dise comment saisir, payer et corriger une facture
fournisseur, afin de ne jamais en saisir une deux fois ni la payer deux fois.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` | réécrit, en quatre temps |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex` | reçoit, dans l'annexe des versions, ce qui est encore utile des mentions de version du corps |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` | une ligne à la note des chapitres réécrits, avec la **dernière** des quatre stories |
| `docs/manual/fr/screenshots/` | huit captures |

Hors périmètre : la réconciliation bancaire, l'écriture de TVA d'un achat (chapitre des rapports), le lettrage, le réglage du dossier d'import et la
sauvegarde (manuel d'administration). Le chapitre y renvoie. Les textes d'écran ne changent pas.

**Mesure avant** : 1400 lignes, 16 890 mots, 662 phrases, moyenne 23,9 mots, la plus longue 170 mots (l. 849), 248 phrases au-dessus du seuil,
29 paragraphes de plus de cinq phrases, 30 erreurs de structure, 45 lignes qui citent une version.

## Découpage proposé

L'inventaire compte 226 règles, au-dessus de la borne de 120. Quatre stories, dans l'ordre **a, b, c, d**, l'une après l'autre, sur **une seule
branche** : elles entrent **ensemble**, un chapitre n'entrant que terminé.

| Story | Contenu | Règles |
|---|---|---|
| 77-9a | saisir, doublons, montants, coordonnées, code TVA, valider, brouillon | 80 |
| 77-9b | liste, règlement, contre-prestations reçues, repassage en brouillon, annulation | 54 |
| 77-9c | lots pain.001, téléchargement, confirmation, retenue, libération, tableau « Que faire quand » | 53 |
| 77-9d | dossier d'import, documents à traiter, document d'une facture | 39 |

Les marqueurs R3100 à R3299 sont tous pris ; la suite est à R3400-R3419, réservés à ce chapitre (R3407 et suivants libres ; R3300 à R3399 sont à
une autre story). Ils ne suivent pas les stories : l'inventaire dit lequel va où. R3189 (annuler le règlement d'une
facture payée par un lot) est à la 77-9c ; R3165 (réponse perdue au règlement) à la 77-9b. Tant que la suite n'est pas écrite, un renvoi vise une
étiquette **qui existe déjà** : a et b renvoient à `sec:lot-telecharge` et à `sec:paiements-fournisseurs`, présentes dans l'ancien texte. La 77-9c
fait pointer sur `sec:lot-que-faire` le renvoi de R3181 au lot exécuté.

Le fichier reste unique : une seule `\section`, aucun changement à
`user-manual.tex` ni à `docs/manual/chapitres.txt`.

## Plan du chapitre

Une `\subsection` par geste, en trois parties. Une étiquette existante garde son nom et se pose sur la section qui reprend sa matière.

| Story | Section (geste) | Étiquettes gardées |
|---|---|---|
| | *Factures fournisseurs et paiements* : le parcours en cinq lignes (saisir, valider, payer, confirmer, corriger) | `sec:factures-fournisseurs`, `sec:fournisseurs` |
| a | Saisir une facture | `sec:saisie-facture-fournisseur` |
| a | Éviter une facture en double | `sec:doublons-fournisseur` |
| a | Choisir le code TVA d'une ligne | `sec:code-tva-facture-fournisseur` |
| a | Modifier, valider ou supprimer un brouillon | `sec:brouillon-fournisseur` |
| a | Classer le papier par le numéro interne | `sec:numero-interne-fournisseur` |
| b | Retrouver une facture dans la liste | neuve : `sec:liste-factures-fournisseur` |
| b | Payer une facture depuis sa fiche | `sec:regler-facture-fournisseur` |
| b | Annuler un règlement | neuve : `sec:annuler-reglement-fournisseur` |
| b | Payer en contre-prestations reçues | `sec:paiement-recu-fournisseur` |
| b | Corriger une facture : la repasser en brouillon | `sec:repasser-brouillon` |
| b | Annuler une facture qui n'était pas due | `sec:annuler-facture-fournisseur` |
| b | Une facture fournisseur au total sous le centime (**titre cité par l'écran**, ftl:3921 : inchangé) | `sec:facture-fournisseur-sous-centime` |
| c | Créer un lot de paiement | `sec:paiements-fournisseurs`, `sec:lot-compte-debite`, `sec:lot-nom-trop-long` |
| c | Télécharger le fichier et le déposer à la banque | neuve : `sec:lot-fichier` |
| c | Confirmer un lot | neuve : `sec:lot-confirmer` |
| c | Libérer une facture ou annuler un lot (la retenue s'y explique d'abord) | `sec:lot-telecharge` |
| c | Que faire quand un paiement ne se passe pas comme prévu | neuve : `sec:lot-que-faire` |
| d | Importer le dossier | `sec:import-factures` |
| d | Lire et trier les documents à traiter | `sec:apercu-lecture-seule` (sur la puce de l'aperçu) |
| d | Créer la facture d'un document | neuve : `sec:facture-depuis-document` |
| d | Joindre ou détacher un document | neuve : `sec:document-facture-fournisseur` |

`sec:lot-telecharge` est citée ailleurs à propos de la retenue, de la libération et de l'annulation d'un lot : elle se pose donc sur cette section, et
non sur le téléchargement. Dans « Que faire quand », un tableau *Situation / Que faire*, une ligne par règle du bloc C6 de l'inventaire.

## Renvois entrants à préserver

Fichiers sous `docs/manual/fr/chapitres/utilisateur/`, avec la ligne du renvoi.

| Étiquette | Citée par |
|---|---|
| `sec:factures-fournisseurs` | reconciliation-bancaire:16, bienvenue-dans-kesh:14, faq-et-depannage-utilisateur:165, lettrage-et-postes-ouverts:144, rapports-comptables:1223 |
| `sec:saisie-facture-fournisseur` | annexes:117, facturation:214 |
| `sec:doublons-fournisseur` | conseils-d-utilisation-au-quotidien:91 |
| `sec:code-tva-facture-fournisseur` | annexes:109, rapports-comptables:1280 |
| `sec:brouillon-fournisseur` | faq-et-depannage-utilisateur:291, reconciliation-bancaire:16, exercices-comptables:111 |
| `sec:repasser-brouillon` | ecritures-comptables:559, 968, 1049, faq-et-depannage-utilisateur:292, comptabilite-analytique:188 |
| `sec:regler-facture-fournisseur` | comptes-bancaires:311, comptes-prestataires:254, ecritures-comptables:869, lettrage-et-postes-ouverts:30, facturation:132, reconciliation-bancaire:131, 206 |
| `sec:paiement-recu-fournisseur` | rapports-comptables:666 |
| `sec:facture-fournisseur-sous-centime` | annexes:152, reconciliation-bancaire:16, 237 |
| `sec:annuler-facture-fournisseur` | faq-et-depannage-utilisateur:293, ecritures-comptables:869, 947, lettrage-et-postes-ouverts:147 |
| `sec:paiements-fournisseurs` | reconciliation-bancaire:16, 18, comptes-bancaires:264, facturation:1542 |
| `sec:lot-compte-debite` | annexes:142 |
| `sec:lot-telecharge` | reconciliation-bancaire:18, 287, comptes-bancaires:373, 393, annexes:161, rapports-comptables:655 |
| `sec:import-factures` | annexes:117, exercices-comptables:108 |
| `sec:apercu-lecture-seule` | ecritures-comptables:523, rapports-comptables:491 |

`sec:fournisseurs`, `sec:numero-interne-fournisseur` et `sec:lot-nom-trop-long` ne sont citées par aucun autre chapitre.

## Tests qui lisent ce chapitre

`crates/kesh-api/tests/textes_coherents.rs`, sauf mention contraire.

| Garde | Ce qu'elle exige |
|---|---|
| `aucun_dossier_surveille` (l. 754) | la phrase « L'import ne se déclenche pas tout seul », **sur une seule ligne du source**, et seul ce chapitre la porte ; « dossier surveillé » interdit |
| `MULTI_SOCIETE_ASSUME` (l. 2138) | « deux sociétés d'un même groupe aux noms presque identiques » une fois et une seule |
| `le_manuel_dit_l_ordre_de_reouverture` (l. 1922) | « en commençant par le plus récent » sept fois au moins dans le manuel ; huit aujourd'hui, dont trois ici : **en garder deux au moins** |
| `le_manuel_et_l_ecran_d_import_disent_vrai` (l. 2871) | « Compte de banque » interdit en gras, en italique ou entre guillemets |
| G29 (l. 5470, 5623) | une seule `\section` par fichier, une étiquette, le fichier à la liste des chapitres |
| G2, G4, G19, G20, G25, G26 | termes interdits (« Réglages »), adresses au tag de la release, noms de tiers |
| `kesh-api/tests/configuration_transmise.rs:1233` | variables d'environnement citées : ne plus en citer ici |
| `kesh-db/src/repositories/vat_rates.rs:1079` | aucun ancien taux de TVA hors du bloc 2018-2023 |

## Redites à réduire

| Règle | Écrite aujourd'hui | S'écrira |
|---|---|---|
| le refus d'un doublon | l. 43-79, 354-361, 382-384, 417-434, 483-488, 777-779, 864-868, 1313-1317, 1363-1373 | `sec:doublons-fournisseur` |
| la facture retenue par un lot | l. 472-475, 503-511, 551-557, 627-629, 860-863, 901-920, 963-977, 1083-1085, 1104-1123 | `sec:lot-telecharge` |
| quand confirmer un lot exécuté | l. 555, 693, 915-920, 1063-1066, 1107-1108 | « Que faire quand », `sec:lot-que-faire` |
| sortir une facture d'un lot en cours | l. 472-475, 553-555, 860-863, 918-919 | `sec:lot-telecharge` |
| verrou, exercice clôturé, TVA déposée | l. 443-454, 479-496, 606-625, 785-798, 849-860 | un tableau par geste, avec le remède au chapitre des exercices |
| le total sous le centime | l. 108-117, 701-771, 1087-1102 | la règle à la saisie, le cas ancien dans sa section |
| la réponse perdue | l. 566-587, 1075-1085, 1291-1299 | une phrase par geste |
| le taux de la dette fiscale nette, les contre-prestations reçues | l. 256-272 | chapitre des rapports, et `sec:paiement-recu-fournisseur` |
| le sous-dossier `failed/` | l. 1168-1178, 1322-1327 | *Importer le dossier* |
| la sauvegarde des documents | l. 1389-1399 | manuel d'administration |

## Affirmations fausses ou incomplètes à corriger

Les 33 règles *corriger* de l'inventaire. Les plus graves :

- l. 28-30 : Kesh « ne refuse pas » un taux hors vigueur. **Faux** : il le refuse à l'enregistrement et à la validation (R1875 dit déjà le contraire,
  l. 125).
- l. 361-364 : un compte analytique archivé est refusé dès l'enregistrement, pas seulement à la validation.
- l. 606-607 : « un paiement n'en porte pas » (de TVA), alors qu'en contre-prestations reçues il en transfère.
- l. 172-174 : le montant attendu ne serait pas contrôlé en décimales : l'écran en refuse plus de quatre (le serveur, non).
- l. 1063 et 1069 : un lot dont le débit est importé ne se confirmerait pas. **Trop strict** : quand chaque paiement a son propre débit, le lot se
  confirme, puis chaque transaction se rattache à son règlement. `reconciliation-bancaire.tex` (l. 18 et 131) a raison ; il ne change pas.
- l. 555-557 et 985-989 : la retenue ne bloque pas un paiement hors lot, et la libération ne retire rien à la banque. C'est dit au passage, sans la
  mise en garde.
- l. 915-920 : deux refus de la confirmation seulement, et non « rien n'est écrit ».
- l. 468-500 et 849-862 : les listes de refus omettent la transition de TVA ; la seconde, l'achat rapproché ; la première, le compte gelé.
- Conditions du compte de paiement, date de confirmation d'un lot et bornes de l'import : absentes ou sans valeur.

## Critères d'acceptation

Chaque story les tient sur sa part du chapitre.

- **AC1** : chaque règle *garder*, *corriger*, *renvoyer* ou *ajouter* de l'inventaire a son marqueur `% R###` ; une règle *retirer* n'en a pas. 18
  des 19 marqueurs existants restent, chacun une fois ; R1876 sort avec sa règle. Total du chapitre : 224 (R3407 ajoutée à la revue de code, passe 1).
- **AC2** : aucune règle utile de l'ancien texte perdue. La revue **relit l'ancien texte paragraphe par paragraphe et liste toute phrase sans
  règle** ; l'inventaire en donne la première relecture, avec les phrases abandonnées et leur motif. En plus, les sondes de § *Sondes des
  avertissements de paiement* sont vertes à la fin de la 77-9d ; celles de la 77-9c et de R3213 dès la fin de leur story.
- **AC3** : `scripts/langage-clair.py` : aucune phrase au-dessus du seuil, aucun paragraphe de plus de cinq phrases, aucune erreur de structure, aucun
  terme à éviter.
- **AC4** : ni version, ni numéro d'issue, ni code d'erreur, ni variable d'environnement dans le corps. Aucun logiciel tiers hors de ceux que Kesh lit.
- **AC5** : une règle s'écrit une fois ; les redites du tableau ci-dessus sont des renvois. En particulier : **quand confirmer un lot** ne se dit que
  dans « Que faire quand » (R3400, R3246), et **comment sortir une facture d'un lot** que dans la section de la libération (R3253, R3219, R3250).
  Partout ailleurs, une phrase de renvoi, sans le geste. Contrôle : § *Recherche des gestes sur un lot*.
- **AC6** : toutes les étiquettes entrantes existent et mènent à la règle qu'on y cherche.
- **AC7** : un tableau *Situation / Que faire* répond, sans quitter la section, à chacun de ces cas (77-9c). Seule exception :
  le geste de libération, par un renvoi à `sec:lot-telecharge`.
  1. la banque a tout exécuté et le relevé n'est pas encore importé (R3400) ;
  2. la banque rejette un paiement **avant** la confirmation (R3259) ;
  3. **tous** les paiements sont rejetés ou supprimés (R3214) ;
  4. un rejet se découvre **après** la confirmation (R3215, R3189) ;
  5. le débit du lot est importé, le lot étant encore « Créé » : un débit par paiement, ou un débit unique pour plusieurs factures (R3246, R3255) ;
  6. le fichier est perdu, avant ou **après** une libération (R3216) ;
  7. une facture est retenue : lot « Créé », elle ne se règle pas autrement (R3181) ; lot confirmé ou annulé, elle se règle hors lot, après le
     contrôle à l'e-banking (R3258), y compris si elle est retenue définitivement (R3217) ;
  8. le lot est déjà confirmé et la banque l'a débité en une seule ligne : la transaction se rejette, elle ne se comptabilise pas (R3401).

  La section dit aussi ce que la retenue n'empêche pas, et que la libération ne retire rien à la banque (R3258, R3219, R3218).
- **AC8** : les gardes du tableau sont vertes ; le manuel se construit sans référence indéfinie ; aucun PDF commité.

### Sondes des avertissements de paiement

Ces phrases sont **imposées** au chapitre, chacune une seule fois (la majuscule de tête, le gras et l'italique sont libres). Depuis la racine du
dépôt, `python3 - <<'EOF'` … `EOF` ; un code de sortie non nul est un échec. Sur l'ancien texte, toutes manquent sauf R3249 : c'est attendu.

```python
import re, sys
f = "docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex"
t = re.sub(r"(?<!\\)%.*", "", open(sys.argv[1] if len(sys.argv) > 1 else f).read())
t = re.sub(r"\\(?:textbf|emph)\{([^{}]*)\}", r"\1", t).replace("~", " ").replace("’", "'")
t = re.sub(r"\s+", " ", t).lower()
sondes = {
    "R3213": "n'annulez pas son règlement si l'exercice de l'achat est clôturé",
    "R3218": "ne déposez jamais à la banque la copie d'un fichier dont une facture a été libérée, ni le fichier d'un lot confirmé",
    "R3219": "supprimez d'abord le paiement dans l'e-banking, même prévu à une date future",
    "R3231": "vérifiez la liste des lots avant de recommencer",
    "R3249": "ne ressaisissez pas une facture retenue",
    "R3255": "un lot dont un débit figure au relevé ne s'annule jamais par le motif « rejetés ou supprimés »",
    "R3256": "une déclaration fausse peut faire payer deux fois",
    "R3258": "vérifiez d'abord dans l'e-banking que le virement du lot n'est ni exécuté ni programmé",
    "R3401": "rejetez la transaction, ne la comptabilisez pas une seconde fois",
    "R3189": "annulez ce règlement seulement si aucun virement n'a été exécuté",
    "R3297": "ne créez pas une seconde facture depuis un document détaché",
}
manque = [r for r, p in sondes.items() if t.count(p) != 1]
print("sondes manquantes ou en double :", manque)
sys.exit(bool(manque))
```

Qui change une phrase change la sonde dans le même commit, et la revue relit l'avertissement.

### Recherche des gestes sur un lot (AC5)

Depuis la racine du dépôt, en fin de 77-9b, de 77-9c et de 77-9d. Le script **liste**, il ne juge pas : la revue lit chaque ligne.

- *dehors* (hors des deux sections) : une phrase de renvoi, avec son `\ref`, ou une description (état, droit, message cité). Jamais une consigne.
- Limite : le script coupe aussi aux `\paragraph` ; un paragraphe d'une des deux sections, sans étiquette, se lit donc « dehors ».
- *dedans* : `sec:lot-telecharge` ne conseille pas quand confirmer ; `sec:lot-que-faire` ne détaille pas la libération.

```python
import re, sys
f = "docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex"
t = re.sub(r"(?<!\\)%.*", "", open(sys.argv[1] if len(sys.argv) > 1 else f).read())
motif = r"confirmez|confirmer le lot|puis confirmer|\blib(?:ér|èr)|annulez(?:-l[ea]s?\b| (?:d'abord )?(?:le|ce) lot)|sort(?:ez|ir)(?:-l[ea]s?\b|[^.]*?du lot)"
lieux = ("sec:lot-telecharge", "sec:lot-que-faire")
n = {"dedans": 0, "dehors": 0}
for s in re.split(r"(?=\\(?:sub)*section\{|\\paragraph\{)", t):
    ou = "dedans" if any(f"\\label{{{l}}}" in s for l in lieux) else "dehors"
    s = re.sub(r"\\(?:textbf|emph)\{([^{}]*)\}", r"\1", s).replace("~", " ").replace("’", "'")
    s = re.sub(r"\s+", " ", s)
    for m in re.finditer(motif, s, re.I):
        n[ou] += 1
        print(ou, "|", s[max(0, m.start() - 60):m.end() + 60])
print(n)
```

**Essai du motif, le 2026-12-29.** Il doit trouver la faute qu'il garde ; il la trouve.

| Texte | Résultat |
|---|---|
| inventaire **fautif** (`0dab5c5bd`), colonne *Contenu*, hors des blocs C5 et C6 | R3181 (« annulez le lot », « libér », « confirmez ») et R3245 (« confirmez », « sortez la facture du lot ») : les deux règles en faute hors de C6 ; R3220 (« puis confirmer ») ; R3218, R3243, R3244 : descriptions ; R3163, R3297 : hors sujet |
| inventaire corrigé, même périmètre | R3181, R3195, R3220 et R3245 par leurs seuls renvois ; R3218, R3243, R3244 : descriptions ; R3163, R3297 : annuler une **facture**, hors sujet |
| ancien chapitre | 19 occurrences dehors, dont « Si la banque a exécuté le lot, confirmez-le » (l. 555) et les redites des l. 472-475, 693, 860-863 et 915-920 |
| ancien contrôle (« confirmez le lot », « libérez ») sur l'ancien chapitre | aucune de ces redites : il ne prouvait rien |

## Tâches

- [ ] Validation de la fiche ; réponse de Guy à Q1 ; découpage au `sprint-status.yaml` par l'orchestrateur.
- [x] Par story : réécrire, poser les marqueurs. Preuves relues au code en partie seulement (voir le Dev Agent Record).
- [x] Par story : reporter à l'annexe des versions ce qui sort du corps et sert encore ; ne pas y dépasser quinze versions.
- [ ] Par story : prendre ses captures ; mesurer avant et après ; lancer les gardes et construire le manuel hors du dépôt.
- [x] Tâche « manuel » : la story est le manuel ; vérifier que chaque règle visible y figure.
- [x] 77-9a : R3403 (100 fournisseurs) et R3404 (« Transition d'état interdite ») disent une **limite temporaire**. Avant l'entrée du chapitre, relire
  le code : si les défauts sont corrigés (#2336 et #2337, prévues en v0.34.0), ne pas les écrire. Sinon, la story qui corrige le défaut retire la
  phrase et son marqueur.
- [x] Dernière story : la ligne de `bienvenue-dans-kesh.tex`, le recompte du chapitre entier, le contrôle des renvois croisés.

## Captures à prendre

Données de démonstration, thème clair, une par tâche au plus, en partie (b).

| Story | Capture |
|---|---|
| a | saisie d'une facture avec le code TVA proposé |
| a | fiche d'un brouillon et ses trois boutons |
| b | règlement d'une facture depuis sa fiche |
| b | liste avec le contrôle *Statut* |
| c | création d'un lot, une facture grisée |
| c | fiche d'un lot téléchargé, bouton *Libérer* |
| d | documents à traiter avec un rapport d'import |
| d | saisie à côté du document |

## Les questions à Guy

**Q1. Que conseiller pour l'avoir d'un fournisseur ?** Kesh n'en enregistre pas : quantités et prix doivent être positifs, et aucun écran n'existe. Le
manuel n'en dit rien aujourd'hui. Il doit le dire ; reste le conseil. La question est posée à Guy ; les deux formes sont prêtes, aucune
n'est retenue :

- (a) dire seulement que Kesh ne le fait pas, et renvoyer à la fiduciaire : « Kesh n'enregistre pas l'avoir d'un fournisseur. Demandez à votre
  fiduciaire comment le comptabiliser. » ;
- (b) si l'avoir arrive avant le paiement : repasser la facture en brouillon et la saisir au montant réduit, l'avoir joint au papier ;
  après le paiement, une écriture manuelle, à voir avec la fiduciaire. Limite de (b) : si la période de la facture est déposée ou verrouillée, le
  repassage est refusé.

R3125 porte la réponse, quelle qu'elle soit.

## Angles morts assumés

- L'ordre dans lequel l'écran signale plusieurs champs faux.
- Le cas d'une facture rouverte, puis payée depuis sa fiche, dont le dialogue d'annulation parle encore du lot (l. 1125-1127).
- Un total tout près du plafond, jugé avant l'application des codes TVA (l. 132).
- Les anciens lots créés avec une facture sous le centime (l. 735-738, 1090-1102).
- Un règlement de plusieurs factures en prend 50 au plus, un lot 500 : au-delà de 50 factures débitées en une seule ligne, le cas du débit unique
  n'aboutit pas d'un seul geste.
- La confirmation d'un lot dont le compte serait devenu le solde d'un prestataire : la création le refuse déjà.
- Une facture mal saisie, payée par un lot confirmé que la banque a débité en une seule ligne : aucun débit ne se rattache à son seul règlement, et
  la fiche exige une déclaration qui serait fausse. Aucun chemin propre dans Kesh : R3407 renvoie à la fiduciaire.

## Constats hors périmètre (code et textes d'écran, non corrigés)

- **C1** : un prix nul, un contact qui n'est plus fournisseur et un compte analytique archivé s'affichent « Transition d'état interdite »
  (`kesh-api/src/errors.rs:10754`) : le vrai motif est perdu ; de même à la confirmation d'un lot au compte archivé. À l'écran de
  **modification**, ces mêmes causes s'affichent « Cette facture a été modifiée depuis son ouverture » (ftl:3872, `[id]/edit/+page.svelte:183-210`),
  dès qu'un champ diffère : enregistrer de nouveau rend le même avis, sans fin. Issue ouverte (#2337,
  v0.34.0) ; le manuel dit la limite en attendant (R3404).
- **C2** : la saisie et la modification demandent 200 fournisseurs, mais le serveur en rend **100 au plus** (`kesh-api/src/services/carnet.rs:31, 112`,
  `new/+page.svelte:140`, `[id]/edit/+page.svelte:114`). Au-delà, un fournisseur manque à la liste, sans avis. Issue ouverte
  (#2336, v0.34.0) ; le manuel dit la limite en attendant (R3403).
- **C3** : le message ftl:3736 parle de « la date du jour », alors que l'annulation est datée de l'achat ; ftl:4050 cite une version ;
  ftl:3848 parle de deux périodes ; ftl:7839 annonce un traitement « à confirmer » (la 0.32.0 le fait).
- **C4** : *Date de règlement effective* n'a ni borne ni obligation à l'écran (`payment-batches/[id]/+page.svelte:432`) ; la route, elle, la borne
  (`routes/payment_batches.rs:437`).
- **C5** : la fiche d'un lot montre deux noms techniques, *MsgId* (ftl:4196) et *EndToEndId* (`payment-batches/[id]/+page.svelte:379`, non traduisible).
- **C6** : deux textes d'écran disent de confirmer un lot exécuté sans la réserve du débit unique : ftl:3740 (« Si la banque l'a exécuté, confirmez le
  lot. ») et ftl:4172. Qui les suit quand la banque débite plusieurs factures en une ligne arrive au cas R3401. Un débit par facture, demandé à la banque dans le
  fichier (`BtchBookg`), ferait disparaître le cas : #2346. Livré, il change R3246, R3400 et R3401.
- **C7** : un compte bancaire sans transaction s'archive même s'il a un lot en cours (`routes/bank_accounts.rs:2247-2282` ne compte que les
  transactions ; `db bank_accounts.rs:830-875`). L'archivage est définitif : le lot ne se confirme plus. La clôture, elle, le refuse. R3294 le dit. Issue : #2347. Angle mort
  assumé : sur un compte archivé, le débit ne s'importe plus (`routes/bank_imports.rs:1053`), donc le règlement par la réconciliation (R3255) non plus.

## Notes de version

Manuel utilisateur : le chapitre « Factures fournisseurs et paiements » est réécrit en langage clair.

## Dev Agent Record

Développement du 2026-12-29 (Opus 5.6), sur `release/2026-12-30` (`a02d39387`). Commits : `38d7f94d7` (a), `dd56101d6` (b), `ba04296a7` (c), `b68348aae` (d),
`eeb694b4f` (trois retouches après lecture du PDF).

**Mesures** (`scripts/langage-clair.py`, chapitre entier) :

| | Avant | Après |
|---|---|---|
| lignes du source | 1400 | 896 |
| phrases | 662 | 825 |
| mots par phrase, moyenne / médiane | 23,9 / 21 | 9,5 / 9 |
| phrase la plus longue | 170 mots | 25 mots |
| phrases au-dessus du seuil | 248 | 0 |
| paragraphes de plus de cinq phrases | 29 | 0 |

**Contrôles sur le texte final** : 21 sous-sections, aucune erreur de structure, aucun terme à éviter ; 223 marqueurs attendus, 223 trouvés, aucun
en double ; les onze sondes une fois chacune. AC5 : 27 occurrences dedans, 10 dehors, lues une à une : des renvois et des descriptions, plus le geste
même de la section « Confirmer un lot », dont la première étape renvoie à « Que faire quand ». Gardes `textes_coherents` et `mcp_matrice_manuel` :
89 tests, 89 verts, cible cargo propre à cet arbre (le journal dit « Compiling kesh-api (…/kesh-77-9/…) »). `make fr` : aucune référence indéfinie ;
PDF remis à leur état commité.

**Après la remédiation de la passe 1 de revue** : 916 lignes, 872 phrases, moyenne 9,6 mots, la plus longue 25 ; 0 phrase au-dessus du seuil, 0 terme à
éviter ; 224 marqueurs sur 224 ; onze sondes ; AC5 : 27 dedans, 9 dehors ; `make fr` sans référence indéfinie, PDF remis à leur état commité ; gardes
89 sur 89, même cible cargo.

**Relecture** : chaque règle comparée à sa phrase ; les tableaux de refus du paiement, du repassage, de l'annulation et de la confirmation, comparés
aussi à l'ancien texte.

**Écarts et points à savoir** :

- **Captures : aucune des huit n'est prise** (l'application n'a pas été lancée). Aucune n'est inventée, aucun emplacement vide n'est posé.
- Annexe des versions inchangée : toutes les mentions de version du chapitre étaient antérieures à la 0.22.0, hors de sa fenêtre de quinze versions.
- R3125 : forme (a) écrite, sans réponse de Guy à Q1. La forme (b) reste ci-dessus.
- R3403 et R3404 relues au code : les deux défauts y sont encore, les phrases restent.
- R3258 est au tableau « Que faire quand », seul endroit de sa consigne ; `sec:lot-telecharge` y renvoie.
- Aucune règle de l'inventaire n'est démentie par le code relu (lots, règlement, blocages d'annulation) ; toutes les preuves n'ont pas été rouvertes.

## Change Log

- 2026-12-29 : fiche et inventaire créés (201 règles, R3100 à R3293 et 19 marqueurs existants). Aucun test lancé, chapitre inchangé.
- 2026-12-29, remédiation de la passe 1 de validation (Sonnet sur `35670c7fe` : 0 CRITICAL, 5 HIGH, 10 MEDIUM, 6 LOW ; remédiation Opus 5.6). Les
  prémisses, relues au code et au chapitre, sont toutes confirmées ; aucune réfutée. Point de cohérence tranché au code :
  `reconciliation-bancaire.tex` a raison, notre chapitre est trop strict (R3246). Les sept preuves non ouvertes par la passe (R3126, R3156, R3194,
  R3264, R3276, R3283, R3286) sont ouvertes : les règles tiennent, trois preuves précisées (R3156, R3276, R3283). Ancien chapitre relu paragraphe
  par paragraphe (l. 1 à 1400) : phrases rattachées et abandonnées, à la fin de l'inventaire. Ordre a, b, c, d sur une seule branche ;
  `sec:lot-telecharge` sur la libération ; AC1, AC2 et AC7 réécrits ; sondes ajoutées.
  Décomptes, recomptés depuis les tableaux : **219 règles** au lieu de 201 (200 de R3100 à R3299, 19 déjà marquées) ; garder 160, corriger 30,
  renvoyer 11, retirer 4, ajouter 14 ; par story 77, 53, 51, 38 ; 215 marqueurs attendus. Aucun test du dépôt lancé, chapitre inchangé.
- 2026-12-29, remédiation de la passe 2 de validation (Opus 5.6 sur `50a844b22` : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 8 LOW ; remédiation Opus 5.6, en un
  lot). Prémisses relues au code : aucune réfutée. Deux remèdes ajustés : R3205, où verrouiller la période sert à faire **refuser** le geste, non à le
  permettre ; R3401, où la transaction rejetée empêche encore de clore le compte bancaire (`reconciliation-bancaire.tex` l. 101-103). R3258 retrouve sa
  condition ; AC7 passe à huit cas ; une onzième sonde (R3401) ; deux limites temporaires (R3403, R3404).
  Décomptes, recomptés depuis les tableaux : **226 règles** au lieu de 219 (207 de R3100 à R3299 et de R3400 à R3406, 19 déjà marquées) ; garder 162,
  corriger 33, renvoyer 12, retirer 3, ajouter 16 ; par story 80, 54, 53, 39 ; 223 marqueurs attendus. Aucun test du dépôt lancé, chapitre inchangé.
- 2026-12-29, remédiation de la passe 3, ciblée (sur `0dab5c5bd` : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW ; remédiation Opus 5.6, en un lot). Cause du
  MEDIUM : un geste redit dans plusieurs règles. Quand confirmer un lot ne se dit plus que dans « Que faire quand » (R3400, R3246), et comment sortir
  une facture d'un lot que dans C5 (R3253, R3219, R3250) ; toutes les règles « confirmer, annuler, libérer un lot » sont relues, AC5 le contrôle.
  Une prémisse réfutée en partie : L3, une quantité nulle ou négative reçoit son propre motif (`routes/limits.rs:58-69`), non « Transition d'état
  interdite » ; et l'écran de modification nomme déjà la facture validée ailleurs (`[id]/edit/+page.svelte:198`). Reste vrai à la validation, au
  règlement et sur un lot : R3404 dit de recharger. Constat C6 ajouté (textes d'écran).
  Décomptes, recomptés depuis les tableaux, inchangés : 226 règles ; garder 162, corriger 33, renvoyer 12, retirer 3, ajouter 16 ; par story 80, 54,
  53, 39 ; 223 marqueurs attendus. Aucun test du dépôt lancé, chapitre inchangé.
- 2026-12-29, remédiation de la passe 4, ciblée (sur `6a7fd4ea3` : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW ; remédiation Opus 5.6, en un lot). R3404
  recyclait : elle revient à une phrase, sans conseil de recharger ; l'écran de modification va au constat C1. AC5 reçoit un motif de recherche,
  essayé sur le texte fautif. L5 précisé au code : un fournisseur proposé à côté d'un document se retient, même au-delà des 100 ; R2022 en est corrigée
  (*Retenir*, dans le panneau, ne vaut qu'après une réponse perdue). #2346 citée pour le débit unique.
  Constat C7 ajouté (archivage d'un compte qui a un lot en cours).
  Décomptes, recomptés depuis les tableaux, inchangés : 226 règles ; garder 162, corriger 33, renvoyer 12, retirer 3, ajouter 16 ; par story 80, 54,
  53, 39 ; 223 marqueurs attendus. Aucun test du dépôt lancé, chapitre inchangé.
- 2026-12-29, remédiation de la passe 5, ciblée (sur `791780a9c` : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW ; remédiation Opus 5.6, en un lot). R3294 ne
  porte plus de geste, seulement des renvois ; R3255 dit que les factures sont déjà payées, pour suffire seule. Motif d'AC5 élargi aux formes
  pronominales et rejoué sur tout l'inventaire. #2347 citée à C7.
  Décomptes, recomptés depuis les tableaux, inchangés : 226 règles ; garder 162, corriger 33, renvoyer 12, retirer 3, ajouter 16 ; par story 80, 54,
  53, 39 ; 223 marqueurs attendus. Aucun test du dépôt lancé, chapitre inchangé.
- 2026-12-29, **validation terminée** en six passes. Findings CRITICAL/HIGH/MEDIUM/LOW, passes 1 à 6 : 0/5/10/6, 0/0/4/8, 0/0/1/5, 0/0/2/6, 0/0/1/3,
  0/0/0/2. Passe 1 Sonnet ; passe 6 ciblée, Opus 5.6, sur la remédiation de la passe 5. Ses deux LOW, de texte seul, sont appliqués tels que
  rédigés (R3294 : la suite ne vaut que pour le compte archivé ; R3195 : la facture « en cause », aucun message ne la nomme) et vérifiés par
  `grep`, sans passe de plus. Décomptes inchangés. Branche rejouée sur `release/2026-12-30` (`a02d39387`). Statut : ready-for-dev, puis in-progress.
- 2026-12-29, **développement** des quatre stories (Opus 5.6) : chapitre réécrit, 223 marqueurs, onze sondes, 89 gardes vertes. Captures non prises.
- 2026-12-29, remédiation de la passe 1 de revue, en deux moitiés (sur `7efde2401` : 0 CRITICAL, 2 HIGH, 7 MEDIUM, 18 LOW ; remédiation Opus 5.6, en
  un lot). Prémisses relues au code : aucune réfutée. H1 : le chemin d'une facture payée à corriger, argent parti, est une règle neuve (R3407), écrite
  une fois dans « Que faire quand ». Pour un paiement de lot, il passe par l'annulation du rapprochement, qui n'exige aucune déclaration (test `l11b`
  de `payment_batches_telechargement_e2e.rs`), non par *Annuler le règlement*. AC2 fait paragraphe par paragraphe (`kesh-gate-logs/e77/77-9/ac2.md`) :
  les règles perdues sont rétablies. Trois angles morts ajoutés.
  Décomptes, recomptés depuis les tableaux : **227 règles** au lieu de 226 ; ajouter 17 au lieu de 16 ; bloc C 54 au lieu de 53 ; **224 marqueurs**.
- 2026-12-29, remédiation de la passe 2 de revue, complète (Opus 5.6 sur `b1e1a9779` : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW ; remédiation Opus 5.6, en
  un lot, remèdes appliqués tels que rédigés). Aucune prémisse réfutée. R3407 : les cas où ne rien défaire passent en tête, le geste devient quatre
  étapes sous le tableau. « Repasser en brouillon » garde ses propres étapes pour une facture validée dont l'argent est déjà parti.
  Décomptes, recomptés, inchangés : 227 règles, 224 marqueurs.
  Statut : review.
- 2026-12-29, clôture de la revue. Passe 1 (Sonnet, deux moitiés) 0/2/7/18 ; passe 2 (Opus) 0/0/2/6 ; passe 3 ciblée (Sonnet) 0/0/0/3, trois retouches
  de texte appliquées par l'orchestrateur. Reste : huit captures, reprise de `main` et livraison.
- 2026-12-29, après la clôture : deux rangées de refus (décompte de TVA déposé) distinguent l'erreur, qui demande un rectificatif, de
  l'avoir ou de l'escompte, passé dans une période ouverte (relevé par la validation de la 77-12, accord avec `sec:decompte-tva-corriger`).
