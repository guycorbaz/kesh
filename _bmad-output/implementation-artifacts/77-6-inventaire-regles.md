# 77-6 : inventaire des règles du chapitre « Écritures comptables »

Relevé du 2026-12-29 à `d9ccdb02c`, version 0.32.0 en préparation ; corrigé le même jour après les validations P1 (`a89f548d1`), P2 (`bd854b9a5`), P3 (`b4a6b673e`), P4 (`8021946b4`), P5 (`aadd07ea1`) et P6 (`54cf7deff`). Chapitre : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`
(1085 lignes), lu en entier. **Tout est lu, rien n'est exécuté** : ni test, ni écran ouvert. Une plage de lignes désigne la fonction qui porte la règle.

**Sorts** : *garder* (la règle est vraie, elle se réécrit) ; *corriger* (le texte est faux, incomplet, ou porte une version) ; *renvoyer* (la règle est
écrite ailleurs : une phrase et un `\ref`) ; *retirer* (motif dans la ligne) ; *ajouter* (règle visible que le chapitre ne dit pas).

**Lignes** : celles du chapitre actuel. **R** : marqueur à poser. Des lignes qui portent le même numéro s'écrivent dans la même puce, sous un seul marqueur.
R1979, R1731 et R1732 existent déjà et gardent leur numéro. Un numéro N suivi de « b » est une règle ajoutée par la P1 ou la P2 : les autres numéros N ne bougent pas.

## Décompte

| Partie | garder | corriger | ajouter | renvoyer | retirer | total | Marqueurs neufs |
|---|---|---|---|---|---|---|---|
| A | 44 | 10 | 19 | 7 | 3 | 83 | R2900 à R2958 (59), R3420 et R3421 (2) |
| B | 71 | 10 | 8 | 10 | 4 | 103 | R2959 à R3035 (75), et R3099 (1) |
| C | 70 | 2 | 5 | 5 | 0 | 82 | R3036 à R3098 (63) |
| **Tout** | 185 | 22 | 32 | 22 | 7 | **268** | 200 |

R2971 et R3006 sont libérés par une règle retirée et ne s'emploient plus ; le reste de la plage R2900 à R3099 est pris. R3420 à R3439 sont réservés à ce chapitre ; R3420 et R3421 sont employés. Aucun numéro de ces deux plages n'est pris ailleurs dans `docs/`, `_bmad-output/` ni `crates/` de cette base.

## Abréviations des preuves

- `form`, `form-helpers`, `assist` : `JournalEntryForm.svelte`, `form-helpers.ts`, `VatAssistant.svelte` ; comme les autres fichiers `.svelte` et `.ts` sans dossier, dans `frontend/src/lib/features/journal-entries/`, ou `vat-recoding/` pour les fichiers du recodage et de l'appariement.
- `fiche`, `liste` : `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte` et `journal-entries/+page.svelte`.
- `je` : `crates/kesh-db/src/repositories/journal_entries.rs` ; les autres dépôts (`companies.rs`, `line_attributes.rs`…) sont dans le même dossier.
- `rte`, `lib` : `crates/kesh-api/src/routes/journal_entries.rs` et `crates/kesh-api/src/lib.rs`.
- `gels` et `core …` : `crates/kesh-core/src/accounting/freezes.rs` et ce dossier.
- `ftl` : `crates/kesh-i18n/locales/fr-CH/messages.ftl`.
- `date-filtre.ts`, `swiss-date.ts` : `frontend/src/lib/shared/utils/` ; `mcp-time.ts` : `frontend/src/lib/features/mcp-server/` ; `horloge.rs` : `crates/kesh-core/src/`.

## Partie A : saisir, retrouver, modifier (77-6a)

### A-S1. Saisir une écriture (`sec:ecritures`, `sec:champ-compte-indisponible`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A01 | R2900 | La date tombe dans un exercice ouvert, et aucun gel ne la touche (`sec:ecriture-lecture-seule`, `sec:exercices-desordre`). À la modification, le champ se borne aux dates de l'exercice. La l. 11 ne parle que des dates de l'exercice | 11, 296-301 | je:811-826, 835, 840-870 ; form:1493-1503 ; form-helpers:145 | **corriger** |
| A02 | R2901 | Le libellé est obligatoire, 500 caractères au plus (le chapitre ne dit ni l'un ni l'autre) | 12 | rte:623-650, 764, 949-955 ; form:1114 | **corriger** |
| A03 | R2902 | Le *Journal* se choisit : Achats, Ventes, Banque, Caisse ou OD ; Achats par défaut | — | form:253, 267, 1507-1530 | **ajouter** |
| A04 | — | « Référence externe » : le champ n'existe pas | 13 | form:1493-1535 (date, journal, libellé, rien d'autre) | **retirer** |
| A05 | R2903 | Au moins deux lignes, débit égal au crédit ; *Valider* reste grisé sinon | 14 | form:1104-1121 ; rte:623-650 | garder |
| A06 | R2904 | Le compte se choisit parmi les comptes actifs et imputables, sauf un compte miroir en devise | 20 | je:334-436 ; AccountAutocomplete.svelte:229 | garder |
| A07 | — | « Description ligne » : le champ n'existe pas | 22 | form:1669-1817 | **retirer** |
| A08 | R2905 | Le *compte analytique* d'une ligne est facultatif ; la colonne n'apparaît que s'il en existe | — | form:294-295, 1704-1720 | **ajouter** |
| A09 | R2906 | Une ligne porte un débit ou un crédit, jamais les deux ; ni négatif, ni total nul | — | rte:623-650 | **ajouter** |
| A10 | R2907 | 500 lignes au plus par écriture | — | rte:761 | **ajouter** |
| A11 | R2908 | Une ligne laissée vide ne part pas ; une ligne à moitié remplie bloque l'envoi (« Ligne incomplète ») | — | form:1110-1116 | **ajouter** |
| A12 | R2909 | Ajouter une ligne : bouton, ou Entrée dans le dernier crédit ; on ne descend pas sous deux lignes | — | form:1123-1128, 1428-1434 | **ajouter** |
| A13 | R2910 | Ctrl+S enregistre comme *Valider* ; Ctrl+N ouvre la saisie depuis la liste (renvoi aux raccourcis des annexes) | — | form:1412-1426 ; liste:417-422 | **ajouter** |
| A14 | R1979 | Le champ dit « Chargement… » tant que la liste des comptes n'est pas lue | 25 | AccountAutocomplete.svelte:640-643 | garder |
| A15 | R2911 | Liste des comptes en échec : champ bloqué, « Liste des comptes indisponible », compte choisi gardé | 27 | AccountAutocomplete.svelte:383, 419, 627 | garder |
| A16 | R2911 | Rien ne s'enregistre tant que la liste manque ; un seul *Réessayer* rouvre tous les champs, saisie gardée | 27 | form:1106-1109 | garder |
| A17 | R2912 | Exemple : 1100 au débit, 3000 et 2200 au crédit, 1'081.00 | 104-112 | crates/kesh-core/assets/charts/pme.json | garder |
| A18 | R2913 | Pas de brouillon : une écriture enregistrée entre aussitôt dans les rapports | 273-275 | je:465 (aucun état) | garder |
| A19 | — | Encadré « pas de brouillon » : redit la règle précédente | 380-386 | même preuve | renvoyer |
| A20 | R2914 | Seuls l'Administrateur et le Comptable enregistrent, modifient et contre-passent une écriture ; la Consultation les lit | — | lib:826-987, 1540-1564, 1597-1618 | **ajouter** |
| A20b | R2915 | Une ligne sur un compte en devise demande aussi le montant en devise et le cours ; une écriture n'a qu'une devise étrangère (renvois `sec:ecritures-devise`, `sec:conversion-devises`) | — | form:1630, 1165 ; ftl:5056, 5075 | **ajouter** |

### A-S2. Écrire un montant (étiquette neuve `sec:montant-ecriture`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A21 | R2916 | Point ou virgule décimale, quatre décimales au plus | 21 | balance.ts:90 | garder |
| A22 | R2916 | Apostrophe des milliers par groupes de trois chiffres ; pas d'espace entre les milliers | 21 | balance.ts:90 | garder |
| A23 | R2916 | Les espaces avant et après le montant sont ignorées | 21 | balance.ts (`readJournalAmount`) | garder |
| A24 | R2917 | « 1.234 » ou « 1,234 » est refusé comme ambigu : écrire 1'234 ou 1.2340 ; les zéros de tête ne comptent pas, « 0.500 » passe | 21 | balance.ts (`isAmbiguousThousands`) | garder |
| A25 | R2918 | Un montant illisible se signale sous la ligne, seul message affiché, bordure rouge | 21 | form:1955-1980 | garder |
| A26 | R2919 | Quinze chiffres au plus avant la virgule | — | balance.ts (`readJournalAmount`) | **ajouter** |
| A27 | R2918 | Un lecteur d'écran annonce chaque champ (« Débit, ligne 2 », avec la devise s'il y a lieu), dit « invalide » et lit le message ; le halo et l'alignement sortent | 21 | form:1669-1673, 1686-1689 ; ftl:397-399 | garder |
| A28 | — | L'assistant TVA lit ses montants de même : renvoi depuis S1 de la 77-6c | 21 | assist:373 | renvoyer |

### A-S3. Si l'enregistrement s'arrête (`sec:enregistrement-arrete`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A29 | R2920 | Kesh refuse une écriture identique, quel que soit le jour de sa saisie : même date, journal, libellé (majuscules comprises), lignes, compte analytique et montant en devise, dans tout ordre. Le chapitre ne dit pas que le code TVA n'entre pas dans la comparaison | 78-81 | je:1172-1248 | **corriger** |
| A30 | R2921 | Le message cite l'écriture existante ; *Modifier la saisie* ou *Ce n'est pas un doublon, enregistrer* | 81-85 | form:1208, 2166-2174 ; ftl:5185-5191 | garder |
| A31 | R2921 | La confirmation d'un doublon s'inscrit au journal d'audit | 84-85 | je:1117 | garder |
| A32 | R2922 | Ni les contre-passations ni les contre-passées ne se comparent ; *Modifier* ne contrôle pas les doublons | 86-88 | je:1172-1248, 2761 | garder |
| A33 | R2923 | Réponse perdue : la saisie se fige, ouvrir le lien, vérifier, puis reprendre | 90-95 | form:1249-1410, 2197 ; ftl:5185-5191 | garder |
| A34 | R2923 | Reprendre sans vérifier puis confirmer peut écrire deux fois | 95-97 | form:1249-1410 | garder |
| A35 | R2924 | À la modification, réponse perdue : recharger l'écriture avant de recommencer | 97-98 | form:1249-1410 | garder |

### A-S4. Retrouver une écriture (`sec:rechercher-ecriture`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A36 | R2925 | Filtre par dates, bornes comprises | 1058 | je:1579-1649 | garder |
| A37 | R2926 | Filtre par compte, un seul ; la liste n'offre que les comptes actifs | 1059 | liste:201, 675-690 | **corriger** |
| A38 | R2927 | Filtre par montant : le total de l'écriture, bornes comprises (le chapitre ne dit pas quel montant) | 1060 | je:1579-1649 | **corriger** |
| A39 | R2928 | Une borne se lit comme un montant d'écriture (renvoi S2) ; fautive, elle n'est pas appliquée et le message le dit ; la mention de version sort | 1060 | liste:126-139 | **corriger** |
| A40 | R1731 | Filtre par journal, ou *Tous* | 1062 | liste:118 | garder |
| A41 | R2929 | Libellé par mots ; le début du dernier mot suffit | 1061, 1081 | je:1579-1649 | garder |
| A42 | R2929 | Les écritures qui portent l'un des mots sortent aussi ; les signes de ponctuation séparent les mots, et un terme fait de ces seuls signes ne trouve rien (liste des douze signes à raccourcir) | 1081 | je:1590-1606 | **corriger** |
| A43 | R2930 | Une date incomplète ne filtre pas ; quitter le champ remet la date du filtre ; de même dans l'échéancier et le journal d'audit | 1074-1077 | liste:6, 616-630 ; date-filtre.ts:38-54 | garder |
| A44 | — | Filtres de date des factures : chapitre Facturation | 1077-1078 | hors chapitre | renvoyer |
| A45 | R2931 | *Réinitialiser* vide tous les filtres | — | liste:305, 697 | **ajouter** |
| A46 | R2932 | Trier par un clic sur un en-tête ; 25, 50 ou 100 écritures par page, 50 au départ | — | liste:104, 115-119, 368-376, 729-766 | **ajouter** |
| A47 | R2933 | L'adresse de la page garde les filtres : elle s'enregistre en signet | — | liste:293-302 | **ajouter** |
| A48 | R2934 | Le numéro ouvre la fiche | 1065-1067 | liste:778 | garder |
| A49 | R2935 | L'icône de livre ouvre le grand livre du compte filtré, sur les dates du filtre ou l'exercice du jour | 1067-1071 | liste:294-359, 682-691 | garder |
| A50 | R1732 | Liste non chargée, renvoi à `sec:liste-non-chargee` | 1084 | liste:706 | garder |
| A51 | R2936 | Un bandeau dit jusqu'à quelle date les livres sont verrouillés | — | liste:510-520 | **ajouter** |

### A-S5. Lire la fiche d'une écriture (`sec:fiche-ecriture`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A52 | R2937 | Le compte d'une ligne ouvre le grand livre, lignes surlignées ; *Retour* ramène à la fiche | 279-281 | fiche:1055-1066 | garder |
| A53 | R2938 | « Modifiée » dès la première modification ; *Historique* ouvre le journal d'audit (deux rôles) | 360-362 | fiche:911-921 | garder |
| A54 | R2939 | La colonne *Code TVA* montre le code et le rôle de toute ligne codée : Base, TVA, Base différée, TVA différée ; et la *Base déclarée*, s'il y en a une. Le chapitre ne nomme que « TVA » | 254-255 | fiche:1088-1104 | **corriger** |
| A55 | R2940 | La colonne *Lettrage* porte le code du groupe, en lien | 254-255 | fiche:1107 | garder |
| A56 | R2941 | Si la facture fournisseur a un document joint, la fiche de son écriture d'achat, et celle de son règlement, portent un lien vers elle | — | fiche:993-997 ; imported_supplier_invoices.rs:409-428 | **ajouter** |
| A56b | — | Montant en devise, cours et bouton *Conversion de devises* : `sec:ecritures-devise`, `sec:conversion-devises` | — | fiche:1074-1076 ; liste:471-475 | renvoyer |

### A-S6. Modifier ou supprimer une écriture (`sec:modifier-ecriture`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A57 | R2942 | *Modifier* ouvre le formulaire prérempli ; la fiche se recharge | 285-288 | fiche:612, 746-756 | garder |
| A58 | — | Conditions tenant aux gels (exercice, exercice postérieur, verrou, gel de compte, décompte déposé) : le tableau de `sec:ecriture-lecture-seule` les porte | 292-309 | gels:398-442 | renvoyer |
| A59 | R2943 | Changer la date demande que ni l'ancienne ni la nouvelle ne soit sous un gel qui touche les montants | 300-301 | je:2846-2863, 2931-2972 | garder |
| A60 | R2944 | Ligne du tableau (A70) : l'écriture d'une pièce, ou rapprochée d'une transaction bancaire, ne se modifie, ne se supprime ni ne se contre-passe ; passer par la pièce ou par le rapprochement | 310-312 | je:1868-1920, 3626-3640, 4202-4275 | garder |
| A61 | R2945 | Ligne du tableau : une écriture contre-passée, ou une contre-passation, ne connaît plus aucun des trois gestes. Une erreur se corrige par une écriture complémentaire, saisie à la main | 313 | je:1868-1920, 3355-3357, 4242-4247 | garder |
| A62 | R2946 | Ligne du tableau : une écriture lettrée se délettre d'abord, pour la modifier comme pour la supprimer ; elle se contre-passe telle quelle. Le motif porte le lien du groupe | 314-317 | je:2137-2188, 3445-3447, 5455-5463 ; fiche:806-812 | garder |
| A63 | R2947 | Ligne du tableau : une écriture de transition TVA ne se modifie ni ne se supprime ; elle se contre-passe, à sa date | — | je:1868-1920, 5567-5590 | **ajouter** |
| A63b | R3420 | Ligne du tableau : le paiement détaché d'une facture fournisseur annulée ne se modifie ni ne se supprime ; il se contre-passe | — | je:1839-1840, 1898-1920 | **ajouter** |
| A64 | R2948 | Ligne du tableau : une réévaluation des comptes en devise ne se modifie pas, mais elle se supprime, délettrée d'abord si une ligne est lettrée. Le geste conseillé : la supprimer, puis réévaluer. Elle se contre-passe aussi, avec l'effet que dit `sec:reevaluation-devises` | — | je:2873-2875, 3367-3369, 4202-4275 ; form-helpers:233-250 ; ftl:5073 | **ajouter** |
| A65 | R2949 | Première ligne du tableau : écriture saisie à la main, écriture d'ouverture, complément de soldes de départ ; les trois gestes sont permis | 320-322 | je:1868-1920 | garder |
| A66 | R2950 | Le numéro reste ; la date change dans le même exercice | 329-331 | je:2885 | garder |
| A67 | R2951 | Les contrôles de la saisie valent pour toutes les lignes ; un compte archivé se remplace | 332-335 | je:334-436 ; form:1622 | garder |
| A68 | R2952 | Enregistrer sans rien changer n'écrit rien | — | je:2761-3147 | **ajouter** |
| A69 | R2953 | *Supprimer* : confirmation ; le numéro n'est pas réattribué, l'audit garde le contenu, les pièces restent | 338-345 | je:3294-3490 ; ftl:424-427, 7931 | garder |
| A70 | R3421 | Un seul tableau dit, par écriture, ce qui se modifie, se supprime et se contre-passe (cases à la fiche). Il vaut hors gel ; sous un gel, `sec:ecriture-lecture-seule`. La phrase « ne se modifie pas, ne se supprime pas non plus » sort : la réévaluation la dément | 345-350 | form-helpers:233-250 ; je:1868-1920, 3294-3447, 4202-4275 ; gels:398-442 | **corriger** |
| A71 | R2954 | Chaque modification s'inscrit au journal d'audit, avant et après, avec l'auteur ou la clé d'API | 352-356 | je:2761-3147 | garder |
| A72 | — | Exercice clos ou verrou : *Modifier les attributs*, `sec:modifier-attributs` | 356-360 | line_attributes.rs:474 | renvoyer |
| A73 | — | Contenu de l'historique : chapitres Traçabilité et Comptabilité analytique | 362-364 | hors chapitre | renvoyer |
| A74 | R2955 | Modifier change les rapports déjà tirés : verrouiller la période pour figer | 366-371 | rapports calculés à la volée ; companies.rs:1204 | garder |
| A75 | R2956 | Modification concurrente, ou suppression refusée en cours de route : Kesh le dit et recharge la fiche | 373-378 | form:1249-1410 ; je:2761-3147 | garder |

### A-S7. La numérotation (`sec:numerotation-ecritures`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| A76 | R2957 | Un numéro par société et par exercice, tiré d'un compteur qui ne redescend pas | 1035-1036 | journal_entry_number_sequences.rs:56-164 | garder |
| A77 | R2957 | Un numéro n'est jamais réattribué | 1038-1040 | journal_entry_number_sequences.rs:56-164 | garder |
| A78 | — | « Jusqu'à cette version, ce numéro était repris » : histoire, plus ancienne que la fenêtre de l'annexe | 1041-1042 | CHANGELOG | **retirer** |
| A79 | R2958 | Trois gestes laissent un trou : suppression, dévalidation, retour en brouillon d'une facture fournisseur (deux trous si elle était annulée) ; les mentions de version sortent | 1044-1049 | je:3294 ; invoices.rs:2410 ; supplier_invoices.rs:2346-2348 | **corriger** |
| A80 | R2958 | Le journal d'audit explique chaque trou | 1049-1051 | je:3294-3490 | garder |

## Partie B : ce qui fige, ce qui prouve, ce qui corrige (77-6b)

### B-S1. Pourquoi une écriture est en lecture seule (`sec:ecriture-lecture-seule`, `sec:gel-decompte-depose`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B01 | R2959 | Ce qui fige une écriture : exercice clos ou suivi d'un exercice clos, décompte de TVA déposé, verrou de période, gel d'un compte (complet ou des montants) ; les cinq lignes du tableau, sans donner de nombre | 390-393 | gels:267-312 | garder |
| B02 | R2960 | Un seul tableau : cinq lignes, six gestes (montants, date, suppression ; code TVA ; libellé et compte analytique ; journal ; joindre ; effacer) et la levée. Le chapitre range à tort le journal avec le libellé : sous exercice clos ou sous verrou, aucune voie ne le corrige (l. 404, 407) | 394-396, 399-411, 415-416, 459-475 | gels:398-442 ; je:2846-2863 ; line_attributes.rs:158-166 | **corriger** |
| B03 | R2961 | Définitions : montants, date et suppression, code TVA, autres attributs ; le journal en sort et a sa colonne | 413-416 | gels:718-743 ; line_attributes.rs:158-166 | **corriger** |
| B04 | R2962 | « Avec accusé » : l'Administrateur connecté seul, jamais une clé d'API, après un avertissement, pour le libellé et le compte analytique | 416-418 | line_attributes.rs:428-445, 735-755 ; rte:2256-2257 | garder |
| B05 | R2962 | Sous verrou, le code TVA est figé même pour l'Administrateur | 418-420 | gels:398-442 | garder |
| B06 | R2963 | Une écriture sans code TVA d'une période déposée garde ses montants modifiables et se supprime, sans recevoir de code, sauf si un décompte déposé la compte | 392-393, 433-434 | gels:398-442, 625-705 | garder |
| B07 | R2964 | Une écriture comptée par un décompte déposé a ses montants et ses codes TVA figés, quelle que soit sa date | 426-430 | gels:398-442, 625-652 | garder |
| B08 | R2965 | Dans une période déposée, aucune ligne codée ne se crée, ne se modifie, ne se supprime | 431-434 | gels:625-705 | garder |
| B09 | R2966 | Ce gel vaut pour tous, Administrateur et clés d'API compris | 436-437 | gels:530 | garder |
| B10 | R2967 | Corriger : écriture datée d'une période ouverte, ou réouverture du décompte ; une contre-passation datée dans la période déposée est refusée si elle porte une ligne codée | 437-442 | je:5030-5260 ; gels:625-705 | garder |
| B11 | R2967 | Le lien *Voir le décompte déposé* mène au décompte qui fige l'écriture | 442-444 | edit-permission-messages.ts:145-216 | garder |
| B12 | R2968 | Un taux suisse de la catégorie d'une ligne comptée ne se désactive plus, sa fin ne passe plus par-dessus la date de cette ligne, et aucun taux neuf ne la couvre ; le libellé reste libre, et la validité se raccourcit après la dernière ligne comptée (règle écrite nulle part ailleurs ; à déménager quand les rapports seront réécrits) | 446-451 | vat_rates.rs:672-703, 714, 749-756, 784, 818-826, 840 | garder |
| B13 | — | Le formulaire refuse, *Modifier les attributs* fait : `sec:modifier-attributs` ; facture : `sec:reimputation-analytique` | 453-457 | line_attributes.rs:474 | renvoyer |
| B14 | R2969 | Plusieurs gels : pour chaque geste, le plus strict l'emporte (l'exemple des l. 480-481 vaut pour le libellé et le compte analytique, non pour le journal) | 477-481 | gels:353-362, 461-490 | garder |
| B15 | R2970 | La fiche dit la cause et ce qui reste corrigeable ; deux phrases citées sont tronquées (« …on n'y supprime ni ne déplace rien. », « activité d'une exportation ») | 483-503 | ftl:629, 6404 ; fiche:806-856 | **corriger** |
| B16 | — | Boutons et champs offerts sous un décompte déposé : le tableau des gels et B06 le disent (R2971 libéré) | 504-508 | form:1463-1487 ; fiche:746-780 ; form-helpers:243-244 | **retirer** |
| B17 | R2972 | « Aussi : … » nomme les autres gels | 510-511 | ftl:631 ; edit-permission-messages.ts:145-216 | garder |

### B-S2. L'écriture de décompte de la TVA (`sec:ecriture-de-decompte-fiche`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B18 | R2973 | La fiche dit « Écriture de décompte de la TVA » et sa période, pour tout rôle | 513 | fiche:956-973 ; ftl:7084-7086 | garder |
| B19 | R2973 | *Voir le décompte* et *Voir les justificatifs* ; la visionneuse est décrite à `sec:journal-justificatifs` | 513 | fiche:956-975 | garder |
| B20 | R2974 | Elle se défait en annulant la comptabilisation ; les trois gestes refusés sont au tableau de `sec:modifier-ecriture` | 513 | je:1868-1920 ; ftl:571 | garder |
| B21 | R2975 | Après l'annulation, rien ne se corrige plus sur elle ni sur son inverse, code TVA compris (à dire en une phrase ; le reste du paragraphe décrit l'affichage) | 513 | line_attributes.rs:593-638 | **corriger** |

### B-S3. Pièces justificatives (`sec:pieces-justificatives`, `sec:nom-du-fichier-recu`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B22 | R2976 | Le bloc montre d'abord les justificatifs déduits, puis les fichiers joints | 517-520 | EntryPieces.svelte:107-215 ; ftl:7903 | garder |
| B23 | R2977 | *Voir* ouvre un seul document à la fois ; le reste se télécharge | 521-523 | EntryPieces.svelte:107-345 | garder |
| B24 | — | Ce que Kesh sait afficher (image, PDF) : `sec:apercu-lecture-seule` | 522-523 | DocumentPreview.svelte:9-10 | renvoyer |
| B25 | R2978 | Joindre et effacer : Administrateur et Comptable | 525 | lib:826-987 | garder |
| B26 | R2979 | 10 Mio au plus par fichier, 50 pièces par écriture, tout type | 525-527 | journal_entry_documents.rs (api):78, 85 | garder |
| B27 | R2979 | Un fichier vide est refusé | — | journal_entry_documents.rs (api):120-148 ; ftl:7916 | **ajouter** |
| B28 | R2980 | Quitter la fiche pendant l'envoi : le fichier en cours finit, Kesh nomme les suivants | 527-528 | EntryPieces.svelte:185-215 | garder |
| B29 | R2981 | Réponse perdue à l'envoi, à l'effacement ou au rattachement : vérifier la liste ; un même fichier ne s'y joint jamais deux fois | — | EntryPieces.svelte:185-215 ; ftl:7920, 7928, 7952 | **ajouter** |
| B30 | R2982 | Un fichier déjà joint n'est pas joint deux fois | 528-529 | repositories/journal_entry_documents.rs:173-193 | garder |
| B31 | R2983 | Toute écriture reçoit des pièces, sauf sous gel complet | 529-530 | gels:398-442 | garder |
| B32 | R2984 | Après la saisie d'une écriture neuve, le message porte dix secondes un lien *Joindre une pièce* | 530-531 | form:1232-1240 | garder |
| B33 | R2985 | Kesh retire du nom les caractères invisibles et de sens d'écriture, et remplace les barres obliques par un tiret bas. La règle vaut pour une pièce jointe, une pièce du dépôt d'un décompte de TVA, un relevé importé et un document fournisseur | 533-536 | document_storage.rs:313-321, 325, 1038-1098 ; inbox_import.rs:433 ; routes/bank_imports.rs:487 ; routes/vat_return_documents.rs:404 | garder |
| B34 | R2985 | Un nom de plus de 255 octets est raccourci ; il garde son extension, sauf si elle dépasse 16 octets ou si le relevé vient d'un ZIP de Wise | 536-537 | document_storage.rs:288-301, 1038-1098 ; zip_read.rs:50-58 | garder |
| B35 | R2985 | Le nom vidé d'une pièce devient « piece », avec l'extension tirée du contenu | 537-539 | document_storage.rs:325 | garder |
| B36 | — | Exercice clos ou verrou : joindre permis, effacer refusé : tableau des gels, S1 | 541-549 | gels:398-442 | renvoyer |
| B37 | R2986 | Vérifier le fichier avant l'envoi : la pièce peut ne plus s'effacer ensuite (tableau des gels) | 542-547 | EntryPieces.svelte:324-345 ; ftl:7922 | garder |
| B37b | R2986 | Effacer une pièce d'un exercice clos : l'administrateur rouvre d'abord les exercices postérieurs clos, du plus récent au plus ancien, même quand celui de l'écriture est ouvert (étapes : `sec:reouverture-exercice`) | 543-547 | gels:398-442, 267-312 | garder |
| B38 | R2987 | *Effacer* ne vise que les fichiers joints, avec confirmation | 551-552 | EntryPieces.svelte:299 ; ftl:7925 | garder |
| B39 | R2988 | Effacée, la pièce quitte Kesh et les prochaines sauvegardes, sauf si le même fichier est joint ailleurs ; le disque et les anciennes sauvegardes la gardent | 553-555 | repositories/journal_entry_documents.rs:218-294 ; ftl:7926 | garder |
| B40 | R2989 | Quand l'écriture disparaît, ses fichiers vont au bandeau *Pièces à rattacher* | 557-561 | je:3480 ; UnattachedPieces.svelte:105-180 | garder |
| B41 | R2990 | Télécharger, rattacher ou effacer ; la recherche part de l'ancienne date, vous choisissez, et Kesh dit d'avance si la pièce ne pourra plus s'effacer | 561-564 | AttachPieceDialog.svelte:71-72, 87, 121 | garder |
| B42 | R2990 | La recherche montre les 20 premières écritures : préciser les dates ou le libellé | — | AttachPieceDialog.svelte:39 | **ajouter** |
| B43 | R2991 | Le PDF remplacé d'une facture dévalidée passe aussi au bandeau | 565-567 | invoice_original_pdf.rs:23, 133 | garder |
| B44 | R2992 | Une pièce à rattacher s'efface même sous exercice clos ou verrou | 567-568 | repositories/journal_entry_documents.rs:268-294 | garder |
| B45 | R2993 | La Consultation voit et télécharge, sans joindre, rattacher ni effacer | 568-569 | lib:1597-1618 ; UnattachedPieces.svelte:105-180 | garder |
| B46 | — | La sauvegarde complète emporte les pièces, l'export comptable n'en porte que la liste : `sec:exports` (R008) et le manuel d'administration | 553-555 | exports/global.rs:694 | renvoyer |
| B47 | R2994 | Garder l'original (« justificatif » au sens d'une pièce : employer « pièce justificative », l. 551) | 571-574 | conseil, aucun code ; `glossaire` | **corriger** |

### B-S4. Modifier les attributs (`sec:modifier-attributs`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B48 | R2995 | *Modifier les attributs* sert quand *Modifier* ne suffit plus | 578-581, 603-606 | line-attributes-offer.ts:41-151 ; fiche:760-768 | garder |
| B49 | R2996 | Il change le code TVA, la base déclarée, l'activité d'une exportation, le compte analytique, le libellé | 583-588 | line_attributes.rs:474 ; ftl:6407 | garder |
| B50 | R2997 | Rôle et groupe se déduisent ; aucun code n'est proposé ; sans changement, *Enregistrer* est inactif | 588-592 | LineAttributesDialog.svelte:437-539, 652 | garder |
| B51 | R2998 | Montants, comptes, date, journal et lignes ne changent pas | 594-595 | line_attributes.rs:474 ; ftl:6407 | garder |
| B52 | R2999 | Recoder une base laisse la ligne de TVA sans base : recoder les deux ensemble | 596-597 | core vat_lines.rs:767-834 ; ftl:5578 | garder |
| B53 | R3000 | En TDFN ou au forfait, une écriture qui porte une ligne de TVA se corrige par *Modifier* ou par sa facture ; ne jamais retirer le code d'une vente | 598-601 | core vat_lines.rs:767-834 ; ftl:5571 | garder |
| B54 | R3001 | Le bouton peut manquer. Kesh peut aussi refuser à l'enregistrement : rien n'est changé, et le message dit pourquoi. Voir le tableau des gestes (`sec:modifier-ecriture`) et celui des gels (`sec:ecriture-lecture-seule`). La Consultation n'a pas ce bouton. Les listes de cas du chapitre sortent | 605-607 | line-attributes-offer.ts:41-151 ; line_attributes.rs:575-581 | **corriger** |
| B55 | — | Société non inscrite, aucune ligne codée, pas de bouton : un cas de B54 | 607-609 | line-attributes-offer.ts:41-151 | **retirer** |
| B56 | R3002 | Le libellé et le compte analytique d'une écriture de pièce, ou liée à une contre-passation, ne se changent pas ici ; le compte analytique, depuis la pièce quand elle l'offre | 612-617 | line_attributes.rs:583-638 ; LineAttributesDialog.svelte:169 | garder |
| B57 | R3003 | Sur une écriture de transition de TVA, rien ne se corrige : contre-passez-la (`sec:recu-transition`) | — | line_attributes.rs:583-592, 606-616 ; line-attributes-offer.ts:86-97, 118-125 ; je:1887-1896 | **ajouter** |
| B58 | R3004 | Exercice clos ou verrou : l'avertissement nomme l'exercice et la borne ; l'Administrateur confirme | 619-623 | LineAttributesDialog.svelte:648 ; ftl:6421-6424 | garder |
| B59 | R3005 | « Seul un Administrateur peut modifier les attributs d'une écriture d'une période close. » : demandez à un administrateur | 623-625 | LineAttributesDialog.svelte:142, 422 | garder |
| B60 | — | Liste des écritures dont le bouton paraît, puis que Kesh refuse : fondue dans B54 (R3006 libéré) | 627-630 | line_attributes.rs:575-592 ; line-attributes-offer.ts:55-67, 96-125 | **retirer** |
| B61 | R3007 | Fiche rechargée si l'écriture a changé ; avertissements de TVA après l'enregistrement ; audit avant et après | 630-636 | fiche:541-573 ; line_attributes.rs:474 | garder |

### B-S5. Le verrou de période (`sec:verrou-periode`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B62 | R3008 | Verrouiller une date interdit d'y dater une écriture, par aucun chemin | 812-820 | companies.rs:1204 ; je:840-870 | garder |
| B63 | R3008 | Une écriture de la période ne se modifie pas par *Modifier* et ne se supprime pas, dévalidation comprise ; libellé et compte analytique : `sec:modifier-attributs`, ce que le chapitre tait ici | 821-824 | gels:398-442 | **corriger** |
| B64 | R3009 | Un lettrage entièrement dans la période est figé | 825-827 | letterings.rs:588, 763 | garder |
| B65 | R3010 | L'annulation d'un règlement au lettrage figé est refusée ; reculer le verrou, puis rouvrir les exercices « en commençant par le plus récent » (motif lu par la garde G12) | 827-832 | settlement_cancellation.rs:53-116, 220-259 | garder |
| B66 | — | Annulations datées de l'écriture d'origine : réconciliation, règlements, factures fournisseurs | 832-834, 861-872 | settlement_cancellation.rs:282 | renvoyer |
| B67 | — | Trimestre déposé : rouvrir le décompte, `sec:decompte-tva-corriger` | 873-880 | gels:625-705 | renvoyer |
| B67b | R3099 | L'annulation, à sa propre date, d'une écriture qui porte un code TVA (le cas d'une facture fournisseur codée) change les chiffres du trimestre de l'écriture. Ce trimestre déclaré hors de Kesh se corrige auprès de l'AFC. Puce à part de B65, qui vaut pour toute annulation | 871-873, 879-880 | je:4494-4497, 5190-5250 | **corriger** |
| B68 | R3011 | Verrouiller : Comptable ou Administrateur ; déverrouiller : Administrateur, motif obligatoire, audit | 836-842 | lib:638, 947 ; companies.rs:1282-1290, 1389 | garder |
| B69 | R3012 | Le verrou s'avance seulement ; le reculer, ou le retirer entièrement, est un déverrouillage : même motif, et une nouvelle borne reste avant aujourd'hui | — | companies.rs:1235-1244, 1282-1310 | **ajouter** |
| B70 | R3013 | La borne est avant aujourd'hui, jour de Zurich ; l'écran propose la veille | 856-860 | companies.rs:1217 ; settings/+page.svelte:825-840 | garder |
| B71 | R3014 | La contre-passation datée du jour reste possible ; celles qui prennent une autre date (transition TVA, exercice suivant, annulation) sont en S6 et S7 | 849-850 | je:4486-4567 | garder |
| B72 | — | Exceptions : transitoires et transition TVA, dites en S6 et S7 | 850-855, 881-883 | je:5135 | renvoyer |
| B73 | R3015 | Réglage illisible : la liste et la fiche le disent, *Réessayer* | 844 | liste:521-538 ; fiche:863-869 | garder |
| B74 | R3016 | Après un verrouillage, un écran déjà ouvert peut montrer l'ancienne borne : recharger | 846 | settings/+page.svelte:231-262 | garder |
| B75 | R3017 | Clôture et verrou sont indépendants | 886-888 | companies.rs:1204-1290 (aucune lecture d'exercice) | garder |

### B-S6. La contre-passation (`sec:contre-passation`, `sec:date-du-jour`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B76 | R3018 | *Contre-passer* crée l'inverse, à la date du jour, même si l'écriture est figée ; un exercice ouvert doit contenir ce jour. Seule une transition TVA prend sa propre date (B88) | 892-894 | je:4486-4567, 5190-5250, 5254-5258, 5567-5590 ; fiche:781-789 | garder |
| B77 | R3019 | L'origine garde montants, comptes, date et libellé ; chaque fiche renvoie à l'autre | 896-898 | fiche:931-949 (le lien montre un identifiant interne : ne pas écrire qu'il donne le numéro) | garder |
| B78 | R3020 | Les codes TVA sont repris sur l'écriture inverse | — | je:5190-5250 | **ajouter** |
| B79 | R3021 | Les lignes lettrables encore ouvertes sont lettrées avec leur inverse ; une ligne déjà lettrée garde son groupe, et son inverse reste ouvert | 898-901 | je:5455-5463 | garder |
| B80 | R3022 | Ce que Kesh date ou juge « du jour » l'est au jour de Zurich, même la nuit ; les heures s'affichent à Zurich. La règle nomme ce que les autres chapitres taisent (voir le tableau « La date du jour ») | 905-926, 931-933 | horloge.rs:65-121 ; swiss-date.ts:22, 103 | **corriger** |
| B81 | R3023 | Une date que vous saisissez est proposée au jour de votre ordinateur | 922-924 | form:264 | garder |
| B82 | R3023 | À l'écran *Serveur MCP*, la création, le dernier usage et la révocation d'une clé, et la modification des réglages, sont à l'heure de votre ordinateur (écrit nulle part ailleurs) | 928-931 | mcp-time.ts:32-39 | garder |
| B83 | — | « Depuis la version 0.20.0, 0.18.0, 0.17.7 » : hors de la fenêtre de l'annexe ; les règles qu'elles portent sont en B80 à B82 | 926-928, 933-934, 936-937 | CHANGELOG | **retirer** |
| B83b | R3022 | L'export de l'échéancier reprend la date du règlement telle quelle | 934-935 | routes/invoices.rs:2376-2383 | garder |
| B84 | R3024 | L'export comptable porte le lien (`reverses_entry_id`) | 940-942 | exports/csv_tables.rs:397 | garder |
| B85 | R3025 | La voie, quand le tableau refuse la contre-passation : la pièce la corrige ; le rapprochement s'annule ; la facture client se corrige aussi par dévalidation, et l'avoir est déjà une contre-passation (`sec:avoirs`) | 944-950, 881-883 | ftl:564-572 ; blocker-messages.ts:21-161 | **corriger** |
| B86 | — | Ni deux fois, ni la contre-passation d'une contre-passation : tableau de `sec:modifier-ecriture` | 948-949 | ftl:564-565 ; je:5030-5260 | renvoyer |
| B87 | R3026 | Un compte archivé se réactive d'abord ; son numéro est donné | 949-950 | je:5173, 5677 ; ftl:573 | garder |
| B88 | R3027 | Transition TVA : contre-passée à sa propre date, avec les autres écritures de la transition pour la même facture | — | je:5135 ; ftl:584 ; `sec:recu-transition` | **ajouter** |
| B88b | R3027 | Elle est refusée si sa date est sous un gel : un administrateur lève le gel d'abord | 438-442, 853-855 | je:5135, 840-870 ; ftl:585-586 ; errors.rs:4065-4077 | garder |
| B89 | R3028 | Facture réglée, soldée, annulée ou reprise depuis la transition : Kesh avertit et offre *Contre-passer quand même* | — | SettledTransitionNotice.svelte:25-50 ; ftl:583, 587 | **ajouter** |
| B90 | — | Voies de correction et de disparition : `sec:modifier-ecriture` et *Numérotation* | 952-968 | je:3294 ; supplier_invoices.rs:2346 | renvoyer |
| B91 | — | Lettrage figé, journal d'audit, verrou plus fin que l'exercice : S5 et Traçabilité | 969-980 | redites | renvoyer |
| B92 | R3029 | La restauration d'une sauvegarde remet les livres dans l'état de l'archive | 971-972 | `sec:apres-restauration` (manuel d'administration) | garder |

### B-S7. Les transitoires de fin d'exercice (`sec:transitoires`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| B93 | R3030 | Une transitoire : quatre cas, comptes 1300 et 2300 | 984-990 | crates/kesh-core/assets/charts/pme.json:13, 32 | garder |
| B94 | R3031 | La marche : saisir au dernier jour, *Contre-passer au début de l'exercice suivant*, relire la confirmation | 993-1005 | fiche:793-804 ; ftl:575-577 | garder |
| B95 | R3031 | Datée du premier jour de l'exercice qui suit, même s'il y a un intervalle | 1000-1002 | je:4486-4567 | garder |
| B96 | R3032 | L'exercice suivant doit être créé et ouvert ; presque toute l'année, il manque | 1007-1012 | next-year-reversal.ts:39-50 ; ftl:579-581 | garder |
| B97 | R3033 | Premier jour verrouillé, ou exercice suivant celui-ci clos : Kesh refuse à l'enregistrement | 1012-1018 | next-year-reversal.ts:39-50 ; je:4486-4567 | garder |
| B98 | R3034 | Ensuite, une erreur se corrige par une écriture complémentaire (tableau de `sec:modifier-ecriture`) | 1022-1024 | je:1868-1920, 4242-4247 ; ftl:578 | garder |
| B99 | R3035 | Kesh ne signale pas une transitoire oubliée | 1026-1031 | absence de marque : fiche:793-804 | garder |

## Partie C : la TVA des écritures (77-6c)

### C-S1. L'assistant TVA (`sec:assistant-tva`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| C01 | R3036 | L'assistant saisit un achat ou une vente, à la création seulement ; rien n'est enregistré avant *Valider* | 29-35 | form:1536 ; assist:167-284 | garder |
| C02 | R3036 | Il pose le journal et un libellé si celui-ci est vide | 35-36 | form:1006-1075 ; ftl:516-517 | garder |
| C03 | R3037 | Le code vient du compte, à la date de l'écriture ; en choisir un autre le garde ; *Aucune* revient à la proposition | 39-42 | assist:167-284 | garder |
| C04 | R3038 | Codes d'achat à l'achat, de vente à la vente ; acquisition et correction se saisissent à la ligne | 42-44 | vat-assistant.ts ; ftl:5596-5597 | garder |
| C05 | R3039 | Le montant suit la convention de l'année : HT, TTC, TVA comprise ou simple montant | 45-48 | vat-assistant.ts ; ftl:506-509 | garder |
| C06 | R3040 | Réglage non lu : l'assistant dit comment il a lu ; convention changée : rien n'est inséré | 48-52 | assist:344-348, 373 ; ftl:518, 522 | garder |
| C07 | R3041 | La TVA facturée est prise telle quelle ; vide, Kesh la calcule ; un écart s'avertit (108.15 et 8.15) | 53-56 | core vat_assistant.rs:349-397 ; ftl:511 | garder |
| C08 | R3041 | Elle ne sert qu'en méthode effective et pour un code à taux ; ailleurs elle n'est pas envoyée | 56-62 | ftl:512-513 | garder |
| C09 | R3042 | Code partiellement déductible : la part non déductible va à la charge | 62-63 | core vat_assistant.rs:349-397 | garder |
| C10 | R3043 | TDFN, forfait, non assujettie : deux lignes, aucune ligne de TVA ; ni la non assujettie, ni un achat en TDFN n'ont de choix de code | 63-65 | core vat_assistant.rs:207-397 | garder |
| C11 | R3044 | Les comptes de TVA se désignent dans *Administration* → *Facturation* et doivent porter leur rôle au plan comptable (TVA due, impôt préalable), sinon l'assistant refuse ; ils ne se choisissent pas ici | 66-70 | ftl:5604-5608 | garder |
| C12 | R3045 | Refus de l'assistant : deux comptes identiques, montant qui s'arrondit à 0.00, TVA supérieure ou égale à un montant saisi TVA comprise, taux absent quand la TVA facturée est vide, aucun code en méthode effective (ni choisi, ni proposé par le compte) | — | rte:1512 ; core vat_assistant.rs:300-344 ; ftl:520, 521, 5595, 5602, 5603 | **ajouter** |
| C13 | R3045 | *Insérer les lignes* attend une saisie complète et la liste des comptes | — | assist:277-284, 744 ; ftl:523-525 | **ajouter** |
| C14 | R3046 | Un avoir se saisit à la main | 73 | core vat_assistant.rs:207 | garder |
| C15 | R3047 | En contre-prestations reçues, une écriture à la main porte des lignes ordinaires (`sec:recu-tva`) | 73-76 | core vat_lines.rs:647-834 | garder |
| C16 | R3048 | Un brouillon non vide : *Remplacer* change les lignes et le journal, et garde un libellé déjà saisi ; *Annuler* laisse tout | 100 | form:1006-1075 | garder |

### C-S2. Le code TVA d'une ligne (`sec:code-tva-lignes`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| C17 | R3049 | Une société inscrite à la date, qui a un code TVA actif, choisit le code de chaque ligne dans la colonne *Code TVA* | 116-121 | vat-code-visibility.ts:36-39 ; form:461-467 | garder |
| C18 | R3050 | Année non réglée, ou société non assujettie : aucune ligne de TVA n'est proposée, et un code imposable est refusé | 121-124 | form:551-566, 1994 | garder |
| C19 | — | Le sélecteur : `sec:selecteur-code-tva` | 128-131 | hors chapitre | renvoyer |
| C20 | R3051 | Changer la date change le taux affiché, jamais le code | 131-133 | vat-lines.ts:215, 390 | garder |
| C21 | R3052 | Le compte propose son code par défaut, ou l'équivalent de la méthode | 135-138 | form:626 | garder |
| C22 | R3053 | Un code proposé suit son compte ; un code choisi reste | 138-141 | form:626 ; vat-lines.ts:215 | garder |
| C23 | R3053 | Pas de proposition pour un compte de TVA, ni pour un compte choisi avant la colonne | 141-143 | form:626 | garder |
| C24 | R3054 | Modifier une écriture ne change aucun code et n'ajoute aucune ligne | 252-253 | form:626 (création et changement de compte seuls) | garder |
| C25 | R3055 | Refus d'une ligne codée, en tableau `keshrefus` : code inconnu ou désactivé, non assujettie, méthode, ligne de TVA mal placée, groupe, base absente | 257-262 | core vat_lines.rs:767-834, 1302-1348 ; ftl:5566-5578 | garder |
| C26 | R3056 | Code d'achat sur un compte de produit : averti à l'enregistrement, à l'assistant et au recodage ; la fiche ne l'avertit qu'après *Modifier les attributs* | 264-269 | core vat_lines.rs:1125-1142 ; fiche:558 | **corriger** |

### C-S3. La ligne de TVA (`sec:ligne-de-tva`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| C27 | R3057 | *Ajouter la ligne de TVA* calcule la TVA et l'insère au compte de TVA voulu, du même côté que la base | 145-150 | vat-lines.ts:452 | garder |
| C28 | R3057 | La ligne n'est jamais recalculée : la supprimer, puis l'ajouter de nouveau ; ajuster la contrepartie | 150-153 | vat-lines.ts:452 | garder |
| C29 | R3058 | Le bouton peut manquer. Si un avis nomme un taux, un compte de TVA ou une ligne à coder, faites ce qu'il dit (une ligne codée au code de sa base s'y lie) | 155-160 | form:516-548 ; vat-lines.ts:452 | garder |
| C30 | R3059 | Acquisitions et corrections : la ligne de TVA se saisit à la main | 160-164 | vat-lines.ts:452 (`kind`) | garder |
| C31 | R3060 | Une acquisition porte la charge, la TVA due et l'impôt préalable au même code | 166-171 | core vat_lines.rs:767-834 | garder |
| C32 | R3060 | Deux familles de codes, charges et investissements ; le sélecteur met en tête celle du compte | 167-174 | `sec:codes-tva` | garder |
| C33 | R3061 | Partiellement déductible : deux lignes, puis indépendantes ; à 0 %, la TVA se saisit dans la charge | 176-180 | vat-lines.ts:452 | garder |
| C34 | R3062 | Écart averti au-delà d'un centime par ligne de base, jamais bloquant | 184-188 | core vat_lines.rs:923, 1004-1049 ; vat-lines.ts:560-607 | garder |
| C35 | R3063 | Code imposable sans ligne de TVA : averti en méthode effective | 187-190 | vat-lines.ts:560-607 ; core vat_lines.rs:861 | garder |
| C35b | R3063 | Les avertissements du serveur s'affichent après l'enregistrement, un par ligne ; l'écriture est enregistrée | 189-190, 202-210 | form:1267-1275 | garder |
| C36 | R3064 | Ligne de TVA sans base : saisir la *Base déclarée*, montant positif | 237-239 | form:1743-1785 ; ftl:5578 | garder |
| C37 | R3064 | Elle retrouve sa base quand une ligne reprend son code ; la base déclarée s'efface alors | 239-244 | vat-lines.ts:263 | garder |
| C38 | R3065 | Les lignes de l'assistant arrivent codées, sauf la contrepartie et la part non déductible ; changer le compte ou la date ne les recalcule pas : insérez de nouveau | 246-250 | form:1006-1075 | garder |

### C-S4. TDFN et taux forfaitaires (`sec:code-tva-tdfn`, neuve)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| C39 | R3066 | TDFN et forfait : montants TVA comprise, aucune ligne de TVA | 194-197 | core vat_lines.rs:767-834 ; form:568-572 | garder |
| C40 | R3067 | Une vente prend un code d'activité ; ni code sans activité ni option | 197-201 | vat-lines.ts ; errors.rs:3254 | garder |
| C41 | R3068 | Taux net manquant, ou d'une autre méthode : averti, et inscrit au journal d'audit ; le décompte ne se calculera pas | 201-205 | core vat_lines.rs:1181 | garder |
| C42 | R3069 | Vente sans activité : avertie, puis bloquante au formulaire de la période | 205-210 | core vat_lines.rs:1254 | garder |
| C43 | — | Où saisir le taux net : `sec:activites-tva` | 210-212 | hors chapitre | renvoyer |
| C44 | R3070 | Acquisitions et corrections : ligne de base seule ; au chiffre 415, le montant de la correction | 212-214 | core vat_lines.rs:767-834 | garder |
| C45 | — | Passage de la méthode effective : `sec:decompte-tva-tdfn` | 214-216 | hors chapitre | renvoyer |
| C46 | R3071 | L'*Activité* d'une exportation (chiffre 220) est facultative, « Non ventilée » par défaut ; l'exportation reste alors au seul total (effet sur les parts : `sec:activites-tva`) | 218-224 | form:739, 1786-1796 ; vat-lines.ts:641 | garder |
| C47 | R3071 | Elle ne vaut que pour une exportation ; changer le code la retire | 224-227 | vat-lines.ts:641 | garder |
| C48 | R3072 | Année en méthode effective : remettre « Non ventilée », sinon refus | 227-231 | core vat_lines.rs:1302-1348 | garder |
| C49 | R3073 | Une activité désactivée reste affichée ; une facture exporte sans activité : la rattacher par *Modifier les attributs* ; rien ne change au formulaire | 231-235 | form:739 ; line_attributes.rs:474 | garder |

### C-S5. Recoder la TVA des écritures existantes (`sec:recodage-tva`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| C50 | R3074 | Recoder : une ligne sans code n'entre pas au décompte ; deux accès, deux rôles, une année réglée | 640-645 | liste:275-279, 477 ; vat-recoding/+page.ts:11 | garder |
| C51 | R3075 | Période (année civile par défaut) et comptes ; sans choix, ceux qui portent un code par défaut, comptes archivés compris | 647-649 | VatRecodingScreen.svelte:69-70 ; VatRecodingLinesTab.svelte:53, 61 ; repositories/vat_recoding.rs:151 | garder |
| C52 | R3075 | 200 comptes au plus | — | routes/vat_recoding.rs:48 ; ftl:6277 | **ajouter** |
| C53 | R3076 | Le recodage commence au 1er janvier de la première année réglée et couverte par une inscription ; sans une telle année, l'écran renvoie aux réglages | 650-654 | repositories/vat_recoding.rs:122-130 ; ftl:6272, 6355-6356 | garder |
| C54 | R3077 | 50, 100 ou 200 écritures par page | 654-655 | routes/vat_recoding.rs:49-52 | garder |
| C55 | R3077 | Changer de page perd la sélection, après confirmation | — | ftl:6289 | **ajouter** |
| C56 | R3078 | Rien n'est posé sans votre coche ; *Tout sélectionner sur la page* | 659-664 | VatRecodingEntry.svelte:292 ; ftl:6283 | garder |
| C57 | R3079 | États : exercice clos, gel complet, réévaluation, verrou, décompte déposé, proposition refusée ; le tableau actuel omet le décompte déposé et redit les gels (renvoi) | 666-683 | vat-recoding.ts (`etatEcriture`) ; repositories/vat_recoding.rs:1602-1639 | **corriger** |
| C58 | R3080 | Choisir un code coche la ligne ; *Aucune* la retire | 685-688 | VatRecodingEntry.svelte:292-328 | garder |
| C59 | R3081 | Pourquoi aucune proposition, et que faire (tableau) | 690-701 | core vat_recoding.rs:180-228 ; ftl:6360-6366 | garder |
| C60 | R3082 | Contre-prestations reçues, ou ligne de TVA en TDFN : pas recodable ici | 702-707 | core vat_recoding.rs:180-195 | garder |
| C61 | R3083 | TDFN : le code d'activité est proposé ; un taux net manquant n'est pas averti | 710-713 | core vat_recoding.rs:208 | garder |
| C62 | R3084 | Le code ne crée pas la ligne de TVA : la passer si elle est due | 715-719 | ftl:6314 | garder |
| C63 | R3085 | Cocher une ligne coche celles de la contre-passation, si elle est sur la page ; hors de la page, une phrase le rappelle, et le compte rendu signale une paire recodée d'un seul côté | 721-724 | vat-recoding.ts:177-190 ; VatRecodingEntry.svelte:168-170 ; ftl:6295, 6326 | garder |
| C64 | R3086 | L'envoi part par lots de 200 écritures et 1000 lignes ; le serveur rejuge, et refuse une écriture verrouillée entre-temps en donnant la borne | 726-731 | repositories/vat_recoding.rs:80-82 ; vat-recoding.ts:394-399 | garder |
| C65 | R3087 | Le compte rendu : recodées, refusées et motif ; une erreur générale arrête les lots suivants, et il le dit ; réponse d'un lot perdue : rien n'est renvoyé, la liste se relit ; audit | 735-742 | vat-recoding-envoi.ts:66-90 ; VatRecodingReport.svelte:44-61 | garder |
| C66 | R3088 | Les lignes des documents (facture, avoir, facture fournisseur) ne se recodent pas : seules leurs écritures ; les lignes des comptes de TVA passent par l'appariement | 744-747 | repositories/vat_recoding.rs:1602-1639 | garder |
| C67 | R3089 | L'écriture de décompte de la TVA ne se recode pas | — | repositories/vat_recoding.rs:430 ; ftl:6338 | **ajouter** |

### C-S6. Apparier les lignes de TVA (`sec:appariement-tva`)

| N | R | Règle | Lignes | Preuve | Sort |
|---|---|---|---|---|---|
| C68 | R3090 | Le second onglet rattache une ligne de TVA sans code à ses bases ; même période | 749-754 | VatPairingTab.svelte:259-306 | garder |
| C68b | R3090 | Dans l'onglet *Lignes sans code*, une ligne dont la TVA se rattache porte un lien vers l'appariement | 753-754 | VatRecodingEntry.svelte:228-241 ; ftl:6373 | garder |
| C69 | R3091 | Un lien se propose si base × taux retrouve la TVA à un centime par base, en une seule lecture ; la base reçoit aussi le code | 756-761 | core vat_recoding.rs:413-422, 558 | garder |
| C70 | R3092 | Aucune case cochée d'office | 761-763 | VatPairingEntry.svelte:235-238 | garder |
| C71 | R3092 | La contre-passation suit la coche, dans les deux sens | 763-765 | vat-pairing.ts:81-100 | garder |
| C72 | R3093 | *Masquer les écritures sans proposition* agit sur la page | 765-766 | VatPairingTab.svelte:299 ; ftl:6379 | garder |
| C73 | R3094 | Un lien laissé décoché ne sera plus proposé | 768-771 | ftl:6387 | garder |
| C74 | R3095 | À rattacher à la main, par le formulaire ou *Modifier les attributs* : plusieurs lectures, aucune base (celle d'une importation s'y déclare), plusieurs codes (pour une pièce, à l'une des bases, l'écart sera averti), taux manquant (tableau raison et remède) | 773-783 | core vat_recoding.rs:245-279, 497-525 ; ftl:6394-6398 | garder |
| C75 | R3096 | Hors assujettissement ou année non réglée : vérifier la date ou régler l'année | 786-788 | ftl:6400 | garder |
| C76 | — | Contre-prestations reçues, TVA différée, TDFN : une ligne, dite en S5 (trois fois la même phrase aujourd'hui) | 784-785, 789-795 | core vat_recoding.rs:180-195 | renvoyer |
| C77 | R3097 | Un groupe codé sans ligne de TVA est signalé en note | 796-797 | ftl:6391 | garder |
| C78 | R3098 | *Apparier la sélection* recalcule chaque lien ; changé, il est refusé | 801-806 | ftl:5588, 6371 | garder |
| C79 | R3098 | Appliquer dans un onglet vide l'autre | 806-807 | VatRecodingScreen.svelte:295 ; ftl:6375 | garder |
| C80 | — | En TDFN, l'écriture d'une pièce qui porte une ligne de TVA ne se corrige pas ici : `sec:decompte-tva-tdfn` dit le geste ; les mots « dans cette version » sortent | 792-794 | ftl:6364 | renvoyer |

## Phrases sans règle propre

Relecture du chapitre, paragraphe par paragraphe. Chaque phrase que l'inventaire de la première remise ne couvrait pas, ou couvrait mal :

| Lignes | Phrase | Sort |
|---|---|---|
| 21 | « Chaque champ de montant est annoncé… » ; halo, alignement à droite | A27, repris ; l'affichage sort |
| 21 | L'assistant signale un montant qui s'arrondit à 0.00 | C12 |
| 27 | « Un nouvel essai peut prendre quelques secondes » ; « Une ligne neuve, sans compte, ne peut pas être complétée » | sort : suite de A15 et A16 |
| 27 | L'assistant suit la même règle, son bouton reste grisé | C13 |
| 51-52 | « vérifiez le montant et insérez de nouveau » | C06 |
| 100 | L'écran est inactif et Ctrl+S n'envoie rien pendant la confirmation | sort : comportement de toute fenêtre |
| 163-164 | L'avis « aucune ligne de TVA » le rappelle | C35 |
| 189-190 | Avertissements du serveur après l'enregistrement | C35b, ajoutée |
| 222-224 | Une exportation non rattachée reste au total | C46, complétée |
| 230-231 | « Tant que Kesh n'a pas lu la méthode… aucun signal ne paraît » | sort : état de chargement |
| 240-241 | « une écriture posée par l'API peut porter deux groupes d'un même code » | sort : guide de l'API ; le bouton compte alors par groupe |
| 276-277 | Une ligne lettrée se délettre d'abord | A62 |
| 317 | « sauf geste concurrent sur les mêmes lignes » | sort : cas rare, A75 |
| 354-356, 902-903 | Art. 958f CO, Olico : la correction reste apparente | sort de la règle ; une phrase de la partie « ce que c'est » |
| 440-442 | Contre-passation datée dans la période déposée, refusée | B10, complétée |
| 448 | Désactiver, déplacer la fin, créer un taux : trois gestes refusés | B12, complétée |
| 480-481 | « ses autres attributs passent par l'accusé » | B14 : faux pour le journal |
| 498-503 | Écriture figée pour une autre raison : le motif, puis le gel | B15 |
| 511 | « La fiche ne dit pas deux fois la même cause » | sort : affichage |
| 513 | PDF du portail affiché d'office, XML téléchargé ; genre de décompte ; lien et phrase du gel, tus ou non | sort : affichage, dit à `sec:journal-justificatifs` |
| 552-553 | « gardez toute pièce qui prouve une écriture » | B38, un conseil |
| 564 | Kesh dit avant l'envoi si la pièce ne pourra pas s'effacer | B41, complétée |
| 564-565 | Le bandeau disparaît avec la dernière pièce | sort : va de soi |
| 609 | « il n'y aurait rien à corriger » | sort : avec B55 |
| 633-635 | « Ligne n » désigne le rang de la ligne | sort : va de soi |
| 650 | « voir plus bas » | C66 ; renvoi positionnel à remplacer |
| 653-654 | Aucune année réglée et couverte : renvoi aux réglages | C53, complétée |
| 659-660 | Numéro en lien, nouvel onglet, toutes les lignes | sort : affichage |
| 699-701 | L'écriture porte déjà des lignes codées : un code choisi à la main s'applique | C59 |
| 718-719 | Le compteur « avec avertissement » | sort : affichage |
| 722 | « décocher ne se propage pas » | C63, à dire en deux mots |
| 728 | Une écriture et sa contre-passation partent dans le même lot | sort : sans effet pour l'utilisateur |
| 738-739 | Une erreur générale arrête les lots suivants | C65, complétée |
| 746-747 | Les lignes des documents ne se recodent pas | C66, corrigée |
| 753-754 | Lien vers l'onglet d'appariement | C68b, ajoutée |
| 777-782 | Où rattacher à la main ; base d'une importation ; écart d'une pièce | C74, complétée |
| 796 | Raison dite une fois, avec le lien vers la fiche | sort : affichage |
| 812-816 | Pourquoi verrouiller | partie « ce que c'est » |
| 844 | Si la fiche avait déjà lu le verrou, elle garde la date ; une réévaluation n'offre pas *Supprimer* | sort : cas rare |
| 856-858 | Pourquoi la borne ne peut être aujourd'hui | B70, une demi-phrase |
| 860 | Veille « relevée quand vous entrez dans le champ » | sort : affichage |
| 871-880 | Trimestre verrouillé puis annulation : les totaux changent ; décompte déclaré hors de Kesh : correction auprès de l'AFC | B67 ; la seconde moitié n'est écrite nulle part ailleurs : B67b, dans sa propre puce |
| 881-883 | Écriture rapprochée : la contre-passation directe la refuse | B85, complétée |
| 900-901 | Ligne déjà lettrée : elle garde son groupe | B79, complétée |
| 910-921 | Liste de ce que Kesh date du jour | B80 et tableau « La date du jour » de la fiche |
| 934-935 | Date de paiement dans l'export de l'échéancier | B83b, ajoutée |
| 960-968 | Voies de disparition d'une écriture | A69 et A79 |
| 974-976 | Journal d'audit : écran, filtres, export, interface de programmation | B91, renvoi à `sec:tracabilite` |
| 1002-1004 | Effet de la transitoire sur les deux bilans | partie « ce que c'est » |
| 1018-1020 | Les autres conditions sont celles de la contre-passation | B85 à B87 |
| 1050-1051 | « le combler exigerait de renuméroter » | sort : justification |
| 1071 | Sans exercice lisible, pas d'icône de livre | sort : affichage |

## Non exercé

- Aucun écran ouvert : la présence d'un bouton ou d'un avis est lue au code, non constatée.
- Les règles renvoyées à un autre chapitre n'ont pas été recontrôlées là-bas ; seules les étiquettes citées l'ont été.
- `crates/kesh-api/tests/audit_route_registry.rs` lit `docs/manual/fr/admin-manual.tex` (l. 1639), pas ce chapitre.

## Règle entrée par une fusion (2026-12-29, hors du décompte ci-dessus)

| R | Règle | Preuve | Sort |
|---|---|---|---|
| R4594 | Le nom d'une pièce d'un décompte de TVA finit par l'extension de son type ; Kesh l'ajoute si elle manque | `document_storage.rs` (`nom_selon_le_type`) | écrite, `sec:nom-du-fichier-recu` ; renvoi au chapitre `tva` |
| R3422 | Quitter une écriture modifiée demande confirmation, Ctrl+N compris ; *Annuler* ne demande rien (#1317) | `JournalEntryForm.svelte` (`guardUnsavedChanges`), `journal-entries/+page.svelte` (`?new=1`) | écrite, `sec:ecritures` |
| R3423 | Requête partie ou réponse perdue : le dialogue le dit, bouton *Quitter la page* | `UnsavedChangesDialog.svelte` (`unknownOutcome`) | écrite, `sec:enregistrement-arrete` |
| R3424 | Un cours ou un code TVA lu pendant l'attente rend l'écriture non enregistrable : rien ne part, un message le dit (#1314) | `JournalEntryForm.svelte` (`reportChangedWhileWaiting`) | écrite, `sec:enregistrement-arrete` |
