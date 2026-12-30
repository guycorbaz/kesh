# Story 77-25 : les annexes des deux manuels

Status: review terminée le 2026-12-29 (deux passes ; reste la livraison)

Epic 77 (#1507), lignes U25 et A15. Documentation seule, aucun code.
Inventaire des règles : `77-25-inventaire-regles.md` (R4500 à R4599, 79 règles).

## Story

En tant que lecteur qui n'est pas comptable, je veux trouver à la fin du manuel le sens d'un
mot, un raccourci ou une limite de Kesh, écrit juste et en peu de mots.

## Périmètre

- `docs/manual/fr/chapitres/utilisateur/annexes.tex` et `administration/annexes.tex`.
- `comptabilite-multi-devises.tex` : **les deux puces de R4561/R4562 et R4564 seulement**
  (« Activer le multi-devises », règles).
- `exercices-comptables.tex` : la ligne « report à nouveau » seulement (l. 272 avant la
  77-6 ; R4535).
- La note « Déjà réécrits » de chaque manuel ; `depannage.tex:115, 171, 221` peut recevoir un
  `\ref` vers *Support et communauté* ; `ecritures-comptables.tex` (R2910) de même vers les
  raccourcis.
- Hors périmètre : le code, les catalogues, le reste des chapitres, les PDF, les entrées de
  « Ce qui a changé, version par version ».
- Le guide `docs/manual/guide-de-redaction.md` s'applique, **sauf son point 5** (trois
  parties) : glossaire, tableau et liste de liens ne s'y prêtent pas. Les annexes ne posent
  pas `\keshdebuttroisparties`. La story ajoute cette exception au guide, en une phrase.
- Un terme par sens, celui de l'écran.

Mesure avant (2026-12-29) : utilisateur, 237 phrases, 36 au-dessus de 25 mots, 8
paragraphes de plus de cinq phrases, la plus longue de 98 mots ; administration, 43 phrases,
2 au-dessus de 25 mots. La mesure d'après se fait aussi par `--lignes`, sans l'annexe des
versions.

## Dépendances

La story s'écrit **après l'entrée des 77-6 (`210620fbf`) et 77-9 (`7e795c29d`)** dans la
branche dont elle part : reprendre cette branche avant T1, puis revérifier les numéros de
ligne. Elle y trouve R2909 et R2910, `sec:contre-passation`, `sec:ecriture-lecture-seule`,
`sec:annuler-reglement-fournisseur`. La branche de la 0.33.0 ajoute au glossaire *Fiche de
bail*, *Immeuble* et *Objet* : les garder à la fusion.

## Plan, par gestes du lecteur

Manuel utilisateur :

| Geste | Section | Étiquette | Règles |
|---|---|---|---|
| Comprendre un mot | Glossaire comptable (ordre alphabétique) | `sec:glossaire-comptable` (gardée) | R4500–R4544 |
| Savoir depuis quelle version | Ce qui a changé, version par version | `sec:evolutions-par-version` (gardée) | R4545, R4546 |
| Aller plus vite au clavier | Raccourcis clavier | `sec:raccourcis-clavier` (neuve) | R4547–R4551 |
| Savoir ce que Kesh ne fait pas | Ce que Kesh ne fait pas (tableau : limite, renvoi) | `sec:limites` (neuve) | R4560–R4569 |
| En savoir plus | Liens externes utiles | `sec:liens-externes` (neuve) | R4570, R4571 |
| Demander de l'aide | Contact et support | `sec:support-utilisateur` (neuve) | R4572 |

Manuel d'administration : Variables d'environnement et ports (deux renvois sous un titre) ;
Opérations en ligne de commande ; Glossaire ; Liens externes ; Support et communauté
(`sec:support`, neuve). Règles R4580 à R4593. Une seule story (79 règles, sous 120 ; D14),
sans capture : ni geste à l'écran ni contrôle visible.

## Critères d'acceptation

1. Chaque règle *garder*, *corriger*, *ajouter* ou *renvoyer* figure une seule fois, avec
   son marqueur `% R###` (deux au plus par ligne) ; un renvoi porte le sien sur sa ligne
   d'annexe. Exceptions : R4545 et R4546, dans une section qui n'est pas réécrite, n'en
   portent pas. Une entrée groupée porte le marqueur sur sa première entrée. R4561, R4562 et
   R4564 se marquent au chapitre du multi-devises.
2. Une règle *renvoyer* est une définition d'une ou deux phrases et un `\ref` : l'entrée de
   glossaire ne redit ni les refus ni les droits que son chapitre porte.
3. Le glossaire utilisateur et le guide s'accordent : forme `\keshterme{terme}{définition}{termes
   à éviter}` ; terme égal au lemme de `docs/i18n-glossaire.md` et au libellé fr-CH ; aucun
   terme à éviter existant ne disparaît sans raison écrite ; aucun terme de G2, G4, G5, G20 ou
   G25 en troisième colonne.
4. `scripts/langage-clair.py glossaire` lit encore le glossaire ; le nombre d'entrées avant et
   après, et les termes trouvés sur chaque chapitre réécrit, sont au Dev Agent Record : un
   terme à éviter ajouté qui fait rougir un autre chapitre se retire ou se traite.
5. Aucun numéro de version hors de l'annexe des versions, titres compris ; aucun numéro
   d'issue ; aucun logiciel tiers hors ceux que l'installation exige, et PayPal, Wise, Stripe (Synology : voir
   angles morts).
6. L'annexe des versions n'est pas réécrite ; elle porte au plus les quinze dernières
   versions au moment de la fusion (contrôle au CHANGELOG ; à la release suivante, l'entrée
   0.22.0 sort). Si la story part avec la 0.33.0, l'entrée 0.22.0 sort dans la même PR.
7. Toutes les étiquettes existantes et les titres cités restent ; chaque `\ref` se résout.
8. Les gardes de la section suivante sont vérifiées par lecture ; le gate complet les joue au
   push.

## Renvois entrants à préserver

| Étiquette ou titre | Cité par |
|---|---|
| `sec:glossaire-comptable` | `bienvenue-dans-kesh.tex:46`, `facturation.tex:5` ; `scripts/langage-clair.py:360` ; `textes_coherents.rs:82` |
| `sec:evolutions-par-version` | à conserver (guide, point 13) |
| titre « Ce qui a changé, version par version » | `mise-a-jour-de-kesh.tex:256` |
| titre « Support et communauté » | `depannage.tex:115, 171, 221` ; `textes_coherents.rs:83` |
| `sec:annexes-utilisateur`, `sec:annexes-administration` | G29 (d ter) : `\label` sur la ligne du `\section` ou la suivante |

Renvois sortants à garder : `sec:env-vars`, `sec:admin-reset`, `sec:script-sauvegarde`,
`sec:backup-dsm`, `sec:ports-exposition`, `sec:conformite-audit`.

Titre « Raccourcis clavier » : cité en texte par la 77-6 (R2910) ; le garder.

## Gardes de tests qui lisent ces fichiers

Dans `crates/kesh-api/tests/textes_coherents.rs`, sauf mention.

| Garde | Motif exigé ou interdit, ici |
|---|---|
| positif de lecture (`:82-83`) | exige `\label{sec:glossaire-comptable}` et `\subsection{Support et communauté}`, à la lettre |
| **G16 (e)** (`configuration_transmise.rs:3418-3419`) | exige une et une seule fois, hors des sections Synology, `Hyper Backup (\S\ref{sec:backup-dsm}` : c'est l'annexe d'administration ; tout autre « Hyper Backup » y rougit |
| G4, G4-bis, G4-ter | ni « Sterchi » ni « KMU » hors URL ; un numéro de compte va avec son nom d'un plan livré |
| G25 | pas de « projet » hors exceptions |
| G29 | un seul `\section` par fichier, étiqueté |
| G36 | aucune ligne ne nomme les frais de rappel avec « ne comptabilise pas » |
| G2, G5, G19, G20, G26 | termes et adresses interdits : guide, § 4 et § 14 |
| G1 des taux de TVA (`crates/kesh-db/src/repositories/vat_rates.rs:1087`) | aucun taux de 2018 à 2023 hors de son bloc (termes de TVA) |
| G12, G18, G18-bis, G22, G37 et le corpus de `configuration_transmise.rs:1233` | lisent les manuels entiers |

## Tâches

- [x] Étape 0 : reprendre la branche des 77-6 et 77-9 ; relire les preuves par sondage.
- [x] T1 — Glossaire utilisateur.
- [x] T2 — Raccourcis : étiquette et tableau court.
- [x] T3 — « Ce que Kesh ne fait pas » ; les deux puces au multi-devises ; la ligne
      d'`exercices-comptables.tex`.
- [x] T4 — Liens et contact.
- [x] T5 — Annexe d'administration ; liens ouverts à la main.
- [x] T6 — Notes « Déjà réécrits », exception au guide, `\ref`.
- [x] Manuel : chaque règle de l'inventaire est écrite ; PDF non commité.
- [x] Contrôles : `langage-clair.py` (mesure, glossaire) avant et après ; marqueurs ; sonde
      des versions ci-dessous.

Sonde des versions, hors commentaires et hors l'annexe des versions (dont les lignes se
bornent par ses deux titres) :
`grep -nE '\b[vV]?0\.[0-9]+(\.[0-9]+)?\b|[Vv]ersion[ ~]+[0-9]|\\#[0-9]+'`. Sur l'ancien
texte elle rougit (`annexes.tex:44-45`, « vers la » puis « version 0.13 » à la ligne suivante, et
la sous-section « v0.3.0 ») ; relire à la main les montants « 0.xx ».

## Les questions à Guy

1. **Les mentions de loi dans les annexes** (*Journal d'audit*, *Mise en demeure*, *TVA*,
   *LSCSE*, liens vers le CO, l'OLICo et la LSCSE). La 77-23 les a retirées de ses chapitres
   par un défaut qu'elle proposait (F3, question Q2) ; aucune décision écrite de Guy n'a été
   trouvée, et des chapitres réécrits citent encore des articles. Recommandation, retenue en
   attendant : retirer les articles des définitions, garder les noms, et ne garder que les
   liens vers le CO et l'OLICo, sans rien affirmer.

## Angles morts

- *Échap* : une fenêtre qui demande à rester sur la page traite *Échap* comme *Rester*
  (`comptes-bancaires.tex:97`).
- Les adresses externes ne sont pas contrôlées par une garde ; `fedlex.admin.ch` n'a été
  vérifié que par son statut.
- L'annexe d'administration garde « Synology » et « Hyper Backup » sur la ligne qu'exige
  G16 (e).

## Notes de version

Manuels utilisateur et administrateur : les annexes (glossaire, raccourcis, limites) sont
réécrites en langage clair.

## Dev Agent Record

- Base : fusion de `docs/77-6-9-11-reunis` (`57e72f359`), sans conflit.
- Règles : 78 appliquées sur 79 ; 70 portent leur marqueur, une fois chacune ; R4545, R4546 et les
  retraits n'en portent pas.
- Écart à la fiche : R4571 non appliquée, les deux liens d'associations professionnelles restent
  (la question est chez Guy, consigne de l'orchestrateur).
- Glossaire : 54 entrées avant, 63 après.
- `langage-clair` mesure : utilisateur 237 phrases dont 36 au-dessus de 25 mots avant ; après,
  0 au-dessus du seuil hors annexe des versions (non réécrite), troisième colonne du glossaire
  neutralisée pour la mesure. Administration : 2 avant, 0 après.
- `glossaire` : les relevés des annexes viennent de la colonne des termes à éviter et des URL ;
  aucun chapitre n'en gagne. `structure` : ne s'applique pas aux annexes (exception au guide).
- Recette du rendu : en-têtes des deux nouveaux tableaux réalignés par `\leavevmode`.

## Change Log

- 2026-12-29 : validation, passe 1 (complète, Opus) : 0 CRITICAL, 1 HIGH, 9 MEDIUM, 14 LOW.
  Remédiés en un lot, prémisses HIGH et MEDIUM relues ; 79 règles (R4542 à R4544 ajoutées, R4552 retirée) : 22 garder,
  24 corriger, 15 renvoyer, 11 ajouter, 7 retirer.
- 2026-12-29 : validation, passe 2 (ciblée, Sonnet) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW,
  appliqués (R4564 relue au code ; *QES* gardée sans article).
- 2026-12-29, clôture de la validation : passe 1 (Opus) 0/1/9/14 ; passe 2 ciblée (Sonnet) 0/0/1/5 ; passe 3 ciblée (Haiku) 0/0/1/0, reclassé LOW :
  la phrase de R4564 pouvait se lire comme un lettrage automatique. Le lettrage à la main est possible (`letterings.rs` n'écarte pas
  l'écriture de réévaluation) ; la phrase nomme désormais le geste.
- 2026-12-29 : fiche et inventaire créés (77 règles). Constats sur l'ancien texte : une
  sous-section « Nouveautés et limites (v0.3.0) » en tête de version, une mention « version
  0.13 » au glossaire, la définition de *Brouillon* fausse pour une facture dévalidée ou
  émise ailleurs, « inaltérable » au glossaire d'administration.
- 2026-12-29, clôture de la revue : passe 1 (Sonnet) 0/0/4/10 ; passe 2 ciblée (Haiku sur `38b9b28ff`) 0/0/0/4, les quatre LOW de texte corrigés sans passe de plus.
