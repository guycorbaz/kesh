# Story 77-6 : chapitre « Écritures comptables » en langage clair (#1507)

Status: review terminée le 2026-12-29 (revue en trois passes ; restent les captures et la livraison)

*Fiche du 2026-12-29, branche `story/77-6-ecritures-comptables`, base `d9ccdb02c`. Aucun code, aucune migration, aucune clé i18n. Seuls des `.tex`
et des captures se commitent ; les PDF se régénèrent à la release. Inventaire : `77-6-inventaire-regles.md`.*

## But

Un lecteur qui n'est pas comptable doit pouvoir saisir une écriture, la retrouver et la corriger, puis comprendre un refus, sans lire tout le chapitre.

Aujourd'hui, le chapitre compte 1085 lignes et 510 phrases, de 23 mots en moyenne ; 185 dépassent le seuil et la plus longue a 135 mots (l. 905).
Aucune des treize sous-sections ne suit les trois parties (48 erreurs de `structure`). Il décrit deux champs qui n'existent pas, tait 32 règles
visibles, dit à tort que le journal se corrige sous exercice clos ou sous verrou, et redit les gels à huit endroits.

## Découpage

L'inventaire compte **268 règles**, bien plus que 120. Trois stories, sur **une seule branche**, dans l'ordre a, b, c. Elles entrent **ensemble** :
un chapitre n'entre que terminé (tranché à la validation P1).

| Story | Contenu | Règles | Marqueurs neufs | Lignes actuelles |
|---|---|---|---|---|
| **77-6a** | saisir, écrire un montant, retrouver, lire la fiche, modifier, supprimer, numéroter | 83 | R2900 à R2958, R3420 et R3421 | 4-28, 78-98, 102-112, 271-386, 1033-1084 |
| **77-6b** | gels, écriture de décompte, pièces justificatives, attributs, verrou, contre-passation, transitoires | 103 | R2959 à R3035 (sauf R2971 et R3006, libérés), et R3099 | 388-636, 809-1031 |
| **77-6c** | assistant TVA, codes TVA des lignes, TDFN, recodage, appariement | 82 | R3036 à R3098 | 29-76, 100, 114-269, 638-807 |

Aucune ligne n'appartient à deux stories. La 77-6a pose les étiquettes où les deux autres renvoient. Le chapitre reste un seul fichier.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` | réécrit, en trois temps |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` | une ligne à la note des chapitres réécrits, avec la dernière story |
| `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` | une ligne (192) : renvoi textuel cassé, voir plus loin ; 77-6b |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex` | rien, sauf une mention de version encore dans la fenêtre (voir ci-dessous) |
| `docs/manual/fr/screenshots/` | captures neuves ou refaites |

**Mentions de version** (l. 296, 794, 864, 908, 927, 933, 936, 964, 966, 1041, 1047, 1049, 1060) : les versions nommées vont de la 0.13.0 à la 0.21.0. La plus ancienne
entrée de l'annexe est la 0.22.0. Elles sortent donc sans y entrer ; la règle d'aujourd'hui reste.

**Hors périmètre** : les autres chapitres, dont `factures-fournisseurs-et-paiements.tex` (77-9), les textes de l'écran, le guide de l'API.

## Plan du chapitre, par gestes

Chaque section suit les trois parties du guide : ce que c'est, comment faire, les règles.

| N | Section | Étiquette | Story |
|---|---|---|---|
| 1 | Saisir une écriture (avec l'exemple 1100, 3000, 2200) | `sec:champ-compte-indisponible` | a |
| 2 | Écrire un montant | `sec:montant-ecriture`, neuve | a |
| 3 | Si l'enregistrement s'arrête : écriture identique, réponse perdue | `sec:enregistrement-arrete`, neuve | a |
| 4 | Retrouver une écriture | `sec:rechercher-ecriture`, neuve | a |
| 5 | Lire la fiche d'une écriture | `sec:fiche-ecriture`, neuve | a |
| 6 | Modifier ou supprimer une écriture | `sec:modifier-ecriture` | a |
| 7 | Pourquoi une écriture est en lecture seule | `sec:ecriture-lecture-seule`, `sec:gel-decompte-depose` | b |
| 8 | L'écriture de décompte de la TVA | `sec:ecriture-de-decompte-fiche` | b |
| 9 | Modifier les attributs d'une écriture | `sec:modifier-attributs` | b |
| 10 | Contre-passer une écriture | `sec:contre-passation`, `sec:date-du-jour` | b |
| 11 | Les transitoires de fin d'exercice (titre gardé) | `sec:transitoires` | b |
| 12 | Verrouiller une période | `sec:verrou-periode` | b |
| 13 | Pièces justificatives (titre gardé) | `sec:pieces-justificatives`, `sec:nom-du-fichier-recu` | b |
| 14 | La numérotation | `sec:numerotation-ecritures`, neuve | a |
| 15 | L'assistant TVA | `sec:assistant-tva`, neuve | c |
| 16 | Le code TVA d'une ligne | `sec:code-tva-lignes` | c |
| 17 | La ligne de TVA | `sec:ligne-de-tva`, neuve | c |
| 18 | TDFN et taux forfaitaires | `sec:code-tva-tdfn`, neuve | c |
| 19 | Recoder la TVA des écritures existantes (titre gardé) | `sec:recodage-tva` | c |
| 20 | Apparier les lignes de TVA | `sec:appariement-tva` | c |

**Un seul tableau des gels** (section 7), à la place des deux d'aujourd'hui. Cases relues à `freezes.rs:398-442`, et, pour le journal, à
`journal_entries.rs:2846-2863` et `line_attributes.rs:158-166` :

| Gel | Montants, date, suppression | Code TVA | Libellé, compte analytique | Journal | Joindre une pièce | Effacer une pièce | Levée |
|---|---|---|---|---|---|---|---|
| Exercice clos, ou exercice suivant clos | refusé | refusé | Administrateur, qui confirme | **refusé** | permis | refusé | réouverture de l'exercice |
| Décompte de TVA déposé | refusé | refusé | permis | permis | permis | permis | réouverture du décompte, par un administrateur |
| Gel complet d'un compte | refusé | refusé | refusé | refusé | refusé | refusé | Administrateur, avec motif |
| Verrou de période | refusé | refusé | Administrateur, qui confirme | **refusé** | permis | refusé | Administrateur, avec motif |
| Gel des montants d'un compte | refusé | permis | permis | permis | permis | permis | Administrateur, avec motif |

- **Le journal** : sous exercice clos ou sous verrou, le formulaire refuse tout enregistrement, et *Modifier les attributs* ne porte pas de journal.
  Aucune voie ne le corrige donc, même pour l'Administrateur. Les l. 394-396, 404, 407, 415-416 et 480-481 disent le contraire.
- **L'exception** se dit sous le tableau : dans une période de TVA déposée, une écriture sans code TVA garde ses montants modifiables et se supprime.
- Le tableau dit ce que le **gel** permet ; l'écriture d'une pièce ou d'une contre-passation garde ses propres limites.
- Huit colonnes ne tiennent peut-être pas en largeur : la dernière peut alors devenir une liste sous le tableau.

**Un seul tableau des gestes** (section 6, A70), à la place de toute phrase générale. Relu à `form-helpers.ts:233-250` (`canDeleteEntry`), à
`journal_entries.rs` (`modification_guard`, l. 1868-1920 ; `update_in_tx`, l. 2868-2875 ; `delete_in_tx`, l. 3294-3447 ; `reversal_blockers`, l. 4202-4275) :

| Écriture | Modifier | Supprimer | Contre-passer |
|---|---|---|---|
| Saisie à la main, ouverture, complément de soldes de départ | oui | oui | oui |
| Une ligne est lettrée | après délettrage | après délettrage | oui |
| Un compte est archivé | oui, en remplaçant le compte | oui | après réactivation du compte |
| Réévaluation des comptes en devise | **non** | **oui** (geste conseillé) | oui |
| Transition TVA | non | non | oui, à sa propre date |
| Paiement détaché d'une facture fournisseur annulée | non | non | oui |
| Pièce : facture client, avoir, facture fournisseur, règlement ou solde | non | non | non |
| Rapprochée d'une transaction bancaire | non | non | non |
| Écriture de décompte de la TVA | non | non | non |
| Déjà contre-passée, ou contre-passation | non | non | non |

- Une écriture qui répond à plusieurs lignes suit, pour chaque geste, la plus stricte.
- Le tableau vaut **hors gel**. Un gel retire *Modifier* ou *Supprimer* selon le tableau des gels ; il n'arrête pas une contre-passation datée du jour, sauf ligne codée si ce jour est dans une période de TVA déposée (B10).
- La réévaluation est la seule écriture qui se supprime sans se modifier. Sa contre-passation est lue au code et couverte par deux tests
  (`journal_entries_foreign_currency.rs:1729-1737`, `fx_revaluation.rs:788-835`, non lancés ici) ; son effet est à `comptabilite-multi-devises.tex:672`.
- Les autres sections ne redisent pas ces verdicts : elles donnent la voie (annuler la comptabilisation, annuler le rapprochement, avoir).

### « La date du jour » (B80)

La liste des l. 910-935 ne se réduit que là où un autre chapitre dit la règle. Recherche faite dans `docs/manual/fr` :

| Élément | Dit ailleurs ? | Sort |
|---|---|---|
| Contre-passation, borne du verrou | non | ici |
| Exercice de l'accueil | `tableau-de-bord.tex:71` | renvoi |
| Facture en retard | `facturation.tex:40, 1098` | renvoi |
| Rappel manuel | `facturation.tex:1365-1368` | renvoi |
| Complément des soldes de départ | `exercices-comptables.tex:320` | renvoi |
| Solde d'ouverture bancaire | `comptes-bancaires.tex:128`, qui renvoie ici sans nommer Zurich | ici |
| Noms des fichiers : sauvegarde, export comptable, journal d'audit | `sauvegarde-et-restauration.tex:220` (manuel d'administration : à nommer en toutes lettres, un `\ref` n'y mène pas), `exports-de-souverainete.tex:140`, `tracabilite-journal-d-audit.tex:130` | renvoi |
| Nom du fichier de l'échéancier, date de règlement qu'il porte | non | ici |
| Filtres et heures du journal d'audit ; temps universel de ses fichiers | `tracabilite-journal-d-audit.tex:90, 141`, `exports-de-souverainete.tex:109` | renvoi |
| Postes ouverts, balance âgée, rapport analytique cumulé | « aujourd'hui », sans dire Zurich (`lettrage…:45`, `rapports…:27`, `comptabilite-analytique.tex:258`) | ici |
| Factures à rappeler, délai du rappel suivant, fenêtre de 30 jours de la réconciliation | non | ici |
| Date de clôture d'un compte bancaire omise à l'API, exercice de la société de démonstration, réponses du serveur MCP | non | ici |
| Année du premier exercice créé sans dates | l'écran seul (`onboarding.tex:119`) | ici |
| Heures affichées des envois et des rejets de rapprochement | non | ici |
| Expiration d'une clé d'API | `gestion-de-votre-compte.tex:100` | renvoi |
| Heures de l'écran *Serveur MCP* | non : le manuel d'administration, réécrit et clos, ne parle que de l'expiration | ici (B82) |

« Ici » ne veut pas dire une puce par élément : une règle générale (« Kesh prend partout le jour de Zurich »), puis une liste courte de ces éléments.

## Redites à réduire en renvoi

| Sujet | Écrit aujourd'hui | Écrit demain |
|---|---|---|
| Effet des gels | l. 292-309, 338-350, 356-360, 388-511, 541-549, 603-625, 671-679, 844-884 | section 7 |
| Réouverture « du plus récent au plus ancien » | l. 545-547, 829-832 | sections 12 et 13, étapes à `sec:reouverture-exercice` |
| Lecture d'un montant | l. 21, 1060 | section 2 |
| Date de Zurich | l. 856-860, 905-938 | une règle à la section 10, tableau ci-dessus |
| Voies qui font disparaître une écriture | l. 952-968, 1044-1051 | sections 6 et 14 |
| Annulations datées de l'écriture d'origine | l. 832-834, 861-883 | `sec:annuler-rapprochement`, `sec:reglement-client`, `sec:annuler-facture-fournisseur` |
| Contre-passation d'une transition de TVA | l. 439, 853, 882, 895, 909 | section 10, puis `sec:recu-transition` |
| « Rôles différés écrits par Kesh » | l. 702, 784, 789 | une ligne à la section 19 |
| Sélecteur de code TVA | l. 128-131 | `sec:selecteur-code-tva` |

**Redites avec d'autres chapitres**

| Sujet | Ici | Là-bas | Qui porte la règle |
|---|---|---|---|
| Écriture d'un exercice clos, corrigée par contre-passation ; exercice rouvert | B10, B76, A57 | `exercices-comptables.tex`, R040 et R049, qui renvoient ici | ce chapitre |
| Transitoire oubliée | dernière règle de la section 11 | `exercices-comptables.tex`, R027, qui renvoie ici | ce chapitre |
| Pièces et clôture | B36, B44 | `exercices-comptables.tex`, R1735 et R1736 | ce chapitre ; là-bas, le seul avis à la clôture |
| Étapes d'une réouverture | B37b, B65 | `exercices-comptables.tex`, R046 à R048 | les exercices |
| Lettrage de la contre-passation | B79 | `lettrage…:32-34`, qui renvoie ici | ce chapitre |
| Groupe figé avec la période | B64 | `lettrage…:148-160`, qui renvoie ici pour les annulations | la règle au lettrage ; ici, son effet sur les annulations (B65) |
| Écriture lettrée | A62 | `lettrage…:180-190` | ce chapitre pour l'écriture ; le lettrage pour *Délettrer* |
| Ce que gèle un décompte déposé | B07 à B12 | `rapports…:803, 807, 841` | ce chapitre ; à alléger là-bas à leur réécriture |
| Écriture de décompte | B18 à B21 | `rapports…:935, 937` | une phrase ici, puis `sec:decompte-tva-comptabiliser` |
| Justificatifs déduits, visionneuse | B22, B23 | `rapports…:490-491` | la liste à `sec:journal-justificatifs` ; ici, deux phrases |
| Acquisition : lignes, familles, chiffres | C31, C32 | `rapports…:1015-1020, 1149, 1242-1249` | les lignes à saisir ici ; familles et chiffres à `sec:codes-tva` |
| Vente sans activité, taux net manquant | C41, C42 | `rapports…:716, 718` | l'avertissement ici ; l'effet au décompte là-bas |
| Code d'achat sur un compte de produit | C26 | `rapports…:682` | l'avertissement ici ; l'effet au décompte là-bas |

La règle du taux qui sert à un décompte déposé (l. 446-451) n'est écrite nulle part ailleurs : elle reste ici, en une puce, et déménagera avec la
réécriture des rapports.

## Renvois entrants à préserver

Aucune étiquette ne change ni ne disparaît.

| Étiquette | Chapitres qui y renvoient |
|---|---|
| `sec:champ-compte-indisponible` | annexes, carnet d'adresses, multi-devises, facturation |
| `sec:code-tva-lignes` | rapports |
| `sec:modifier-ecriture` | analytique, comptes de prestataires, exercices, lettrage, FAQ, rapports |
| `sec:ecriture-lecture-seule` | plan comptable, factures fournisseurs, facturation |
| `sec:gel-decompte-depose` | annexes, facturation, comptes de prestataires |
| `sec:pieces-justificatives` | annexes, exercices, facturation, rapports |
| `sec:nom-du-fichier-recu` | import bancaire, factures fournisseurs, rapports |
| `sec:modifier-attributs` | traçabilité, lettrage |
| `sec:recodage-tva` | comptes de prestataires, plan comptable, facturation, rapports |
| `sec:verrou-periode` | treize chapitres |
| `sec:contre-passation` | FAQ, exercices, lettrage, réconciliation |
| `sec:date-du-jour` | exports, comptes bancaires, exercices, traçabilité, tableau de bord, facturation |
| `sec:transitoires` | exercices, tableau de bord |

**Renvois textuels**, qui citent un titre que la réécriture supprime :

| Où | Citation | Étiquette à viser | Qui corrige |
|---|---|---|---|
| `factures-fournisseurs-et-paiements.tex:96` | « Saisie d'une écriture en partie double » | `sec:montant-ecriture` (neuve) | 77-9 |
| `factures-fournisseurs-et-paiements.tex:405-406` | « Numérotation », au chapitre des écritures | `sec:numerotation-ecritures` (neuve) | 77-9 |
| `reconciliation-bancaire.tex:192` | « Les écritures de pièce et les contre-passations » | `sec:modifier-attributs` (existe) | 77-6b |

Le manuel d'administration cite trois autres titres : « Les transitoires de fin d'exercice » (`sauvegarde-et-restauration.tex:1325`), « Recoder la TVA
des écritures existantes » et « Pièces justificatives » (`mise-a-jour-de-kesh.tex:550, 576`). Le plan les **garde** : ces lignes ne changent pas. La recherche
des titres du chapitre dans `docs/manual/fr` ne trouve aucun autre renvoi textuel à corriger.

Les deux étiquettes neuves n'existent qu'à l'entrée de ce chapitre. Si la 77-9 entre avant, elle vise en attendant `sec:champ-compte-indisponible`
(l. 96) et `sec:ecritures` (l. 405-406), qui existent déjà et restent.

**Écritures en devise** : une règle à la section 1 (A20b) et un renvoi à la section 5 (A56b), vers `sec:ecritures-devise` et `sec:conversion-devises`.

`sec:ecritures`, `sec:ecriture-de-decompte-fiche` et `sec:appariement-tva` ne sont citées par aucun autre chapitre ; elles restent.

## Gardes de tests

Dans `crates/kesh-api/tests/textes_coherents.rs`, sauf la dernière.

- **G12**, `le_manuel_dit_l_ordre_de_reouverture` : le manuel utilisateur doit porter « en commençant par le plus récent » **au moins sept fois**. Il la
  porte huit fois, dont une ici (l. 832). **Garder la phrase**, mot pour mot (le test ignore les retours à la ligne). « doit d'abord le rouvrir » et « doit d'abord
  rouvrir l'exercice » sont interdits.
- **G25** : « compte analytique », jamais « projet ».
- **G19** : une adresse du dépôt porte le tag de la release.
- **G26** : aucun logiciel tiers hors de sa liste.
- Les gardes G2, G4-bis, G4-ter, G18, G18-bis, G20, G22, G23, G27 et G29 lisent les manuels en général ; aucun motif propre à ce chapitre n'a été vu.
- **G1**, dans `crates/kesh-db/src/repositories/vat_rates.rs` (l. 1060 et suivantes) : aucun taux d'avant 2024 (2,5, 3,7 ou 7,7 %) hors de son bloc marqué.

## Captures

Démonstration seulement, largeur 1600 px au plus, 200 Ko au plus, une par geste, dans la partie « Comment faire ».

| Fichier | État | Story |
|---|---|---|
| `ecriture-saisie.png` | citée, **absente** : à prendre | a |
| `ecritures-liste.png` | neuve : filtres et tri | a |
| `ecriture-fiche.png` | neuve : fiche et ses boutons | a |
| `ecriture-pieces.png` | neuve : bloc *Pièces justificatives* | b |
| `ecritures-pieces-a-rattacher.png` | neuve : bandeau | b |
| `ecriture-attributs.png` | neuve : dialogue *Modifier les attributs* | b |
| `ecriture-contre-passer.png` | neuve : confirmation | b |
| `verrou-periode.png` | neuve : *Paramètres* → *Verrou de période* | b |
| `tva-recodage-compte-rendu.png` | citée, **absente** : à prendre | c |
| `tva-saisie-colonne`, `-scission`, `-ecart`, `tva-recodage-apercu`, `-appariement` | présentes : à comparer à l'écran, à refaire s'il a changé | c |

## Critères d'acceptation

1. Chaque règle *garder*, *corriger* ou *ajouter* de l'inventaire figure au chapitre avec son marqueur ; chaque *renvoyer* a son `\ref` ; aucune règle
   *retirer* ne reste.
2. `python3 -I scripts/langage-clair.py structure`, `mesure` et `glossaire` ne rendent aucune erreur sur les sections de la story ; sur tout le chapitre
   après la dernière.
3. Une règle est écrite une seule fois. Les gels ont un seul tableau, et les gestes (modifier, supprimer, contre-passer) un autre, aux cases de cette fiche.
   Aucune phrase générale ne dit ailleurs si une écriture se modifie, se supprime ou se contre-passe. Aucune phrase ne dit dans quels cas un bouton paraît, sauf preuve sans exception.
4. Les libellés et les messages cités sont ceux du catalogue fr-CH, mot pour mot. Les deux phrases tronquées (l. 495, 501-503) sont complètes.
5. Aucune version, aucun numéro d'issue, aucun `\paragraph` ni `\subsubsection` dans les sections réécrites.
6. Toutes les étiquettes du tableau ci-dessus existent ; la compilation ne signale ni référence perdue ni capture absente pour les sections de la story.
   Aucun titre supprimé n'est encore cité dans `docs/manual/fr`, manuel d'administration compris (hors les deux lignes confiées à la 77-9).
7. R1979, R1731 et R1732 gardent leur numéro ; aucun marqueur en double dans le chapitre.
8. `textes_coherents` et la garde G1 de `kesh-db` sont verts.
9. Aucun renvoi positionnel faux : « ci-dessus », « ci-dessous » et « plus bas » deviennent un `\ref`, ou disparaissent. Sites d'aujourd'hui : l. 27, 148,
   276, 323, 393, 650, 745, 863, 882, 960, 1045 ; et deux renvois par un titre, l. 342 et 1060.
10. Tableau « Phrases sans règle propre » de l'inventaire : aucune phrase marquée « sort » ne reste ; chaque phrase rattachée à une règle est dans la puce de cette règle.

## Tâches

Pour chaque story, sur la même branche, dans l'ordre a, b, c :

- [x] Reprendre la base, puis revoir les règles dont le code a bougé depuis `d9ccdb02c`.
- [ ] Prendre les captures sur une base de démonstration.
- [x] Réécrire les sections, marqueurs compris.
- [x] Contrôler les étiquettes et les renvois entrants.
- [x] Lancer `langage-clair.py` (trois commandes) et `textes_coherents`, puis compiler le manuel sans commiter le PDF.
- [ ] Relire chaque règle contre le code et le PDF aplati ; tenir la boucle de revue.
- [x] 77-6b : retrouver la phrase de G12, compte au moins égal à sept ; corriger le renvoi de `reconciliation-bancaire.tex:192`, seul. Les l. 387-391 de ce fichier
      (TVA d'un règlement en contre-prestations reçues) se corrigent à part, dans la 0.32.0 : reprendre `main` avant, et relire B67b contre elles.
- [x] À la fin de la 77-6c : `structure`, `mesure` et `glossaire` sur tout le chapitre, recherche des renvois positionnels, une seule PR.
- [x] Dernière story : note de `bienvenue-dans-kesh.tex`.

## Pièges relevés

- La fiche d'une écriture liée affiche un identifiant interne dans « Contre-passe l'écriture n° … » : le chapitre dit que le lien mène à l'autre
  écriture, non qu'il donne son numéro.
- L'avis d'un code d'achat sur un compte de produit ne paraît sur la fiche qu'après *Modifier les attributs*, jamais à la simple lecture.
- Une facture client se corrige par un avoir **ou** par la dévalidation ; un avoir est déjà une contre-passation.
- Recodage : le code TVA est figé sous verrou, même pour l'Administrateur. Le catalogue porte encore des phrases qui promettent une confirmation
  (`messages.ftl:6298, 6300, 6339`). Le code ne peut plus les afficher : ne pas les citer.
- Écriture de transition de TVA : la fenêtre *Modifier les attributs* dit que le libellé et les comptes analytiques se corrigent (`messages.ftl:7822`) ; le
  serveur les refuse (`line_attributes.rs:583-592`). Suivre le serveur, ne pas décrire la fenêtre.
- *Nouvelle écriture* et Ctrl+N ne regardent pas le rôle dans l'écran de liste (#2340, à vérifier). Le chapitre dit qui **enregistre** (A20), ce qui reste vrai
  après la correction ; il ne dit rien du bouton en Consultation.
- Annulation (B65, B67b) : B65 parle de l'annulation en général, B67b des seules écritures à code TVA. Deux puces.
- Réévaluation des comptes en devise : *Supprimer* vaut pour toute réévaluation, non pour la seule dernière.
- Contre-prestations reçues : « pas encore pris en charge » est juste, le serveur refuse toujours le recodage (`repositories/vat_recoding.rs:1627`).

## Les questions à Guy

Aucune.

## Notes de version

Manuel de l'utilisateur : le chapitre « Écritures comptables » est réécrit en langage clair, avec un seul tableau pour savoir ce qui se modifie encore.

## Change Log

- 2026-12-29 : validation P1 (complète, Sonnet) sur `a89f548d1` : 0 CRITICAL, 2 HIGH, 8 MEDIUM, 6 LOW. Prémisses des HIGH et des MEDIUM relues au
  code et au chapitre, exactes ; corrigées en un lot, fiche et inventaire seuls. Le détail des six LOW n'a pas été reçu : il reste à rapprocher de ce lot.
  - H1 : le journal ne se corrige ni sous exercice clos ni sous verrou ; colonne à part, et une colonne « Levée » (B02, B03). H2 : A64.
  - M1 : C17. M2 : A63b. M3 : B33 à B35 (nom du fichier), B37b, B12, B88b, C11, C51, C63, C65, C66, C68b, C35b. M4 : tableau « La date du jour ».
    M5 : B82 gardée. M6 : une branche, entrée commune, plages sans chevauchement, critère 9. M7 : étiquettes pour la 77-9, et un troisième renvoi
    textuel trouvé (`reconciliation-bancaire.tex:192`). M8 : A20b.
  - Relecture du chapitre paragraphe par paragraphe : tableau « Phrases sans règle propre » de l'inventaire. Rouvertes : A27 (gardée), A78 (retirée),
    B83 (l'histoire sort, B83b garde la date de règlement), C80 (renvoi), B24 et B46 (renvois). Ajoutée de plus : B67b.
  - Inventaire : 259 règles à la première remise, 267 ici (garder 192, corriger 18, ajouter 32, renvoyer 21, retirer 4). R2959 à R3035 passent à
    la 77-6b ; de A21 à B45, les marqueurs neufs glissent d'un rang. Contrôle : chaque fichier et chaque ligne cités existent. Rien n'est exécuté.
- 2026-12-29 : validation P2 (complète) sur `bd854b9a5` : 0 CRITICAL, 1 HIGH, 4 MEDIUM, 8 LOW. Prémisses relues au code et aux `.tex` ; corrigées en un lot,
  fiche et inventaire seuls. Les six LOW de la P1 sont perdus ; la P2, complète, en tient lieu.
  - H1 : B57, rien ne se corrige sur une écriture de transition. M1 : B67b, sa propre puce, R3099. M2 : A01. M3 : A56. M4 : trois titres gardés, critère 6.
  - LOW : C12 ; A54 ; A29 (l'oubli est nommé) et C49 (rien de faux au chapitre, donc « garder ») ; B01, B02 ; B04 ; B69 ; A56b, ajoutée ; critère 10.
    Hors constat : A20 dit « enregistrent » (#2340).
  - Inventaire : 268 règles (garder 191, corriger 19, ajouter 32, renvoyer 22, retirer 4), 200 marqueurs neufs. Rien n'est exécuté.
- 2026-12-29 : validation P3 (ciblée, sur `b4a6b673e`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW. Le quatrième LOW est hors périmètre, traité à part.
  - M1 : toute règle qui dit si une écriture se modifie, se supprime ou se contre-passe est relue au code. Un tableau unique (A70, R3421) remplace la phrase
    générale ; A60 à A65 en sont les lignes, A63b prend R3420. Réécrites : A59, B06, B07, B16, B20, B54, B63, B71, B76, B85, B86 (renvoi) et la fin des transitoires.
  - LOW : A01 simplifiée ; B67b limitée aux écritures codées ; B57 et B60 disent que la fenêtre propose des champs que Kesh refuse.
  - Inventaire : 268 règles (garder 187, corriger 23, ajouter 32, renvoyer 22, retirer 4), 202 marqueurs neufs. Rien n'est exécuté.
- 2026-12-29 : validation P4 (ciblée, sur `8021946b4`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW ; les trente cases du tableau des gestes sont exactes.
  - M1 : A61 dit la voie d'une écriture déjà contre-passée, B85 renvoie l'avoir à `sec:avoirs`. LOW : B60 perd sa liste, B54 et B98 s'allègent, B88b tient en une
    phrase, B02 et B03 nomment la colonne comme la fiche.
  - Inventaire : 268 règles (garder 186, corriger 24, ajouter 32, renvoyer 22, retirer 4), 202 marqueurs neufs. Rien n'est exécuté.
- 2026-12-29 : validation P5 (ciblée, sur `aadd07ea1`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW. B54 et B60 recyclaient : les listes de cas sortent.
  - M1 : B54 porte une seule phrase et les renvois aux deux tableaux ; B55 et B60 sont retirées ; B57 se réduit au geste. LOW : B88b, A61.
  - Même traitement pour toute phrase qui disait quand un bouton ou un champ paraît : B11, B16 (retirée), B21, B32, B37, B48, B56, B59, B96, B97, C08, C13, C17, C18,
    C28, C29, C33, C47, C53. R2971 et R3006 sont libérés.
  - Inventaire : 268 règles (garder 185, corriger 22, ajouter 32, renvoyer 22, retirer 7), 200 marqueurs neufs. Rien n'est exécuté.
- 2026-12-29 : **validation terminée** à la passe P6 (ciblée, sur `54cf7deff`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, corrigés en un lot, sans passe de plus :
  B54, B89, B32, la levée d'un décompte déposé (« par un administrateur ») et le critère 3. Tendance des passes P2 à P6, CRITICAL/HIGH/MEDIUM/LOW :
  0/1/4/8, 0/0/1/4, 0/0/1/4, 0/0/1/2, 0/0/0/5. Empreintes ci-dessus : celles d'avant le rebasage du même jour sur `release/2026-12-30`.

## Dev Agent Record

Développement du 2026-12-29 (Opus 5.6), sur `release/2026-12-30`.

- **Commits** : 77-6a `47d34f1f8`, 77-6b `9345112ef`, 77-6c `7c11bc19a`.
- **Contrôles, sur le chapitre entier** : `structure`, `mesure` et `glossaire` sans erreur (20 sous-sections, phrase la plus longue 25 mots) ;
  203 marqueurs, un par règle attendue, aucun en double ; aucune étiquette perdue ni renvoi mort ; `make fr` sans référence indéfinie, PDF non commités ;
  `textes_coherents` et `mcp_matrice_manuel` 89 sur 89, tests de `vat_rates` (G1) 5 sur 5, sur une cible cargo propre à cet arbre.
- Les états intermédiaires (77-6a, 77-6b) n'ont été contrôlés que pour leurs étiquettes et leurs renvois : ni compilés, ni passés aux gardes.
- **Écarts à la fiche** :
  - Aucune capture prise (`docker` interdit au développement). Un commentaire `% TODO capture` marque chaque place. Trois images restent appelées,
    `tva-saisie-colonne`, `-scission` et `-ecart` ; elles montrent encore l'ancien intitulé « Assistant TVA achat » : à refaire.
  - `tva-recodage-apercu` et `tva-recodage-appariement` ne sont plus appelées. La première nomme « période verrouillée » des écritures qui se
    cochent, contre la règle R3079 ; la seconde dépasse le bas de la page. Les fichiers restent au dépôt.
  - Le tableau des gels a sept colonnes ; la levée est une liste sous le tableau.
  - Une phrase hors inventaire, lue à `push_where_clauses` : les filtres se combinent.
- **Aucune règle de l'inventaire n'est démentie par le code.**
- **Non prouvé** : aucun écran ouvert ; la relecture règle par règle contre le code et le PDF aplati revient à la revue.

### Revue de code P1

Deux moitiés, sur `cbef00780` : 0 CRITICAL, 4 HIGH, 6 MEDIUM, 25 LOW. Un seul lot, `e5ebf47ae`. Prémisses des HIGH et des MEDIUM relues
au code, exactes.

- **HIGH** : marche à suivre sous un gel (a+b H1) ; « Contre-passez-la » retiré pour une transition de TVA, dont la contre-passation retire la
  correction (H2) ; part non déductible à supprimer avec la ligne de TVA (c H1) ; un code enregistré ne suit pas le compte (c H2).
- **MEDIUM** : R3018, R2917, le renvoi vers *Modifier les attributs*, R2958 ; R3051 et les deux remèdes de l'appariement.
- **Règles rétablies** : code TVA sous le seul verrou, code TVA d'une écriture de pièce, solde et rapprochement au lettrage figé, effacement sous le
  verrou, colonne *Code TVA* d'une écriture codée, relecture de la proposition par l'assistant, part déductible, gels à l'appariement.
- **Retiré** : le mot « groupe » de la TVA, R3029 déplacée à la numérotation, deux redites.
- **Non suivi** : a+b LOW 12, second point. L'annexe « Raccourcis clavier » n'a pas d'étiquette (`annexes.tex:187`), et ce fichier est hors périmètre.
- **Corrige l'inventaire** : B57 (« contre-passer » n'est pas une voie de correction), C20 (« un code choisi ») et C24 (le compte ne change pas le code).
- Les deux titres supprimés que citait `factures-fournisseurs-et-paiements.tex` n'y sont plus dans l'arbre de la 77-9.
- Contrôles : `structure`, `mesure`, `glossaire` sans erreur ; 203 marqueurs uniques ; `make fr` sans référence indéfinie ; 89 sur 89 et 5 sur 5.

### Revue de code P2

Passe complète, sur `7c883f455` : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW, corrigés en un seul lot, sans réfutation.

- M1 : sous un gel, la contre-passation d'une écriture sans code TVA passe avant la levée du gel ; une écriture codée se corrige après la levée. La phrase
  « C'est la voie des écritures figées » de la section 10 suit la même règle.
- M2 : R2967 suit `sec:decompte-tva-corriger` : une erreur se corrige par un rectificatif, un ajustement s'écrit dans la période où il est comptabilisé.
- Forme changée par rapport au remède : étape 4 en deux phrases (borne de 20 mots) ; LOW 7 sans « voir plus bas » (critère 9) ; LOW 9 exclut le ZIP de
  Wise de toute la règle.
- Contrôles : `structure`, `mesure`, `glossaire` sans erreur ; 203 marqueurs uniques ; `make fr` sans référence indéfinie ; 89 sur 89 et 5 sur 5.

- 2026-12-29, clôture de la revue : passe 1 (Sonnet, deux moitiés) 0/4/6/25 ; passe 2 (Opus) 0/0/2/10 ; passe 3 ciblée (Sonnet) 0/0/0/4, quatre
  retouches de texte appliquées par l'orchestrateur. Reste : captures (dont trois images à refaire), reprise de `main`, livraison.
