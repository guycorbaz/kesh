# Story 77-16 : Manuel d'administration, « À propos de ce manuel » et « Présentation de Kesh » (#1507)

Status: done

*Fiche rédigée le 2026-12-09 (Opus 5.5) selon le gabarit de `bmad-create-story`, worktree `kesh-77-16`, branche
`story/77-16-admin-a-propos-presentation` partie de `epic/77-documentation-langage-clair` à `8d4f2b5d6` (qui porte `main` v0.25.1 et la
77-17 livrée). Epic 77, grand epic par dérogation, livré chapitre par chapitre
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`). Modèle : la fiche de la 77-17
(`77-17-admin-prerequis-installation.md`) et ses chapitres réécrits. **Aucune migration, aucun code de production, aucun changement
d'API.** Aucune compilation ni aucun gate lancé pour écrire la fiche ; les mesures sont celles de `scripts/langage-clair.py` (lecture
seule) ; les preuves sont des lectures de code citées avec leur ligne, dans `77-16-inventaire-regles.md`.*

## Story

En tant qu'administrateur qui ouvre le manuel, je veux deux courts chapitres qui disent à qui il s'adresse, ce qu'il faut savoir
avant de commencer, à quelle version il correspond et ce que Kesh est, afin de ne lire que ce qui est vrai et de passer vite à
l'installation.

En tant que relecteur, je veux que chaque affirmation des deux chapitres soit prouvée au code, à la configuration ou au dépôt, et
que les promesses que Kesh ne tient pas soient retirées, afin que le manuel ne promette rien de faux.

## Périmètre exact

Deux chapitres du manuel d'administration, **entiers**, et eux seuls (epic : A1 et A2) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Étiquettes |
|---|---|---|
| `a-propos-de-ce-manuel.tex` | 50 | aucune aujourd'hui, aucun renvoi entrant ; la story pose `sec:a-propos-manuel` (F2) |
| `presentation-de-kesh.tex` | 47 | aucune aujourd'hui, aucun renvoi entrant ; la story pose `sec:presentation-kesh` (F2) |

Plus : une entrée de glossaire (F7, `utilisateur/annexes.tex`) et la ligne de chaque chapitre dans la note « chapitres réécrits »,
qui vit dans `a-propos-de-ce-manuel.tex` (F6). **Hors périmètre** : le contenu de `mise-a-jour-de-kesh.tex` (77-21),
`conformite-legale-suisse.tex` (77-23), `configuration.tex` (77-18) et `annexes.tex` (77-25), qui reçoivent seulement les notes de
« Notes pour les autres stories ».

## Contexte relevé (à `8d4f2b5d6`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999`) :

  | Fichier | Phrases | Au-dessus du seuil | Plus longue | Termes à éviter | Erreurs de structure |
  |---|---|---|---|---|---|
  | `a-propos-de-ce-manuel.tex` | 25 | 1 | 28 mots (l. 14) | 0 | 3 |
  | `presentation-de-kesh.tex` | 29 | 6 | 38 mots (l. 31) | 1 (« QR Bill », l. 10) | 4 |

  Les mesures **après** vont au Dev Agent Record, avec la commande. Le script ne voit ni les listings ni les citations.
- **Les chapitres n'ont aucune étiquette** et aucun autre fichier ne les cite par `\ref` (`grep -rn 'sec:a-propos\|sec:presentation'
  docs/manual` vide). Rien à conserver ; deux étiquettes à poser pour la note.
- **Recoupements** : les Epics 95 et 96 (corrections des factures et du rapprochement) ne touchent aucun des deux fichiers ; les Epics
  94, 97 et 98 n'ont ni fichier d'epic ni story dans `sprint-status.yaml` à `8d4f2b5d6` : **à reprendre à l'étape 0** (`grep -rn
  'a-propos-de-ce-manuel\|presentation-de-kesh' _bmad-output/planning-artifacts`, les epics TVA 81 à 88 compris). Seul recoupement
  réel : **la note « chapitres réécrits » est partagée par toutes les stories du manuel d'administration** (77-18 à 77-24) ; le second
  arrivé résout en gardant les deux lignes, dans l'ordre du manuel.
- **Une garde lit ces chapitres** : G18 (`textes_coherents.rs:1670`) exige, **une seule fois** dans le manuel d'administration, la
  phrase « Un dossier = une instance : l'interface ne crée pas de seconde société » (fragment assumé, `:1686-1689`), et compte
  exactement 16 occurrences du motif `MULTI_SOCIETE` dans la documentation (`:1536-1554`, total `:1585`). Le texte neuf **garde cette
  phrase mot pour mot** (F3) et n'écrit aucune des formes du motif ailleurs (« plusieurs sociétés », « autre société », « entre
  dossiers », « multi-société », « même instance »…).

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Plan : quatre sections par chapitre**, un concept chacune, trois parties chacune (guide, points 5 et 15). Les titres actuels
  (« Public cible », « Objectif du logiciel »…) disparaissent. Les règles citées sont celles de l'inventaire.

  | Section | (a) Ce que c'est | (b) Comment faire | (c) Règles et limites |
  |---|---|---|---|
  | **A1-1** Pour qui est ce manuel | qui lit ; le manuel utilisateur est un autre document | l'ordre de lecture : Prérequis, Installation, Configuration, Premier démarrage, Sauvegarde | R001 |
  | **A1-2** Ce qu'il faut savoir avant de commencer | un terminal, Docker, un proxy HTTPS en production | rien à faire : les chapitres suivants donnent chaque commande | R008, R061 ; renvois R007, R010 (proxy en production, `sec:servir-https`) |
  | **A1-3** Lire ce manuel | les conventions ; la note des chapitres réécrits | rien à faire | R012, R013, R015, R019 |
  | **A1-4** La version décrite par ce manuel | version, adresse des versions publiées, PDF | lire le numéro de version au bas de l'écran de Kesh, le comparer | R016, R017, R020, R021 ; renvoi R022 (F4, chiffres du numéro compris) |
  | **A2-1** Ce qu'est Kesh | comptabilité en partie double pour PME, indépendants, associations ; application web | lire le manuel utilisateur, chapitre *Bienvenue dans Kesh* | R023, R057 ; renvoi R055 |
  | **A2-2** Pour qui est Kesh | les trois types d'organisation ; un cabinet installe Kesh une fois par client | rien à faire | R035, R036, R038, R039, R054, R060, R062 ; renvoi R056 |
  | **A2-3** Ce qui tourne sur votre machine | deux conteneurs (Kesh, MariaDB), ou Kesh seul sur un NAS Synology | rien à faire : l'installation les crée | R044, R058, R059 ; renvoi R042 |
  | **A2-4** La licence | EUPL 1.2 | le lien vers le texte de la licence (le lien actuel) | R049, R051, R053 |

  Jeu de parties vides : « Rien à faire : … » (guide, point 15), jamais une étape évidente.
- **F2 — Étiquettes.** Poser `\label{sec:a-propos-manuel}` et `\label{sec:presentation-kesh}` sur les `\section`, pour que la note les
  cite par `\S\ref`. Les renvois entrants du texte neuf visent des étiquettes qui existent : `sec:prerequis-systeme`,
  `sec:installation`, `sec:configuration`, `sec:mise-a-jour`, `sec:versions-prises-en-charge` (`mise-a-jour-de-kesh.tex:18`),
  `sec:lire-numero-version` (`:65`), `sec:revenir-version-precedente` (`:869`). Les chapitres sans étiquette (Premier démarrage,
  Sauvegarde et restauration, Sécurité…) se nomment en italique, sans renvoi : on ne touche pas aux fichiers des autres stories (Q4).
  **Pas de `\ref` vers le manuel utilisateur** (deux PDF séparés) : on nomme son chapitre, comme le fait l'ancien texte.
- **F3 — G18.** La phrase « Un dossier = une instance : l'interface ne crée pas de seconde société. » se garde **verbatim** en A2-2
  (R038), seule occurrence du fragment ; l'écrire autrement obligerait à changer la garde (Q1). La phrase positive « une instance par
  dossier » que la garde exige du manuel vit à `configuration.tex:422` : la 77-18 la conserve (note).
- **F4 — Versions prises en charge et retour en arrière : une seule place, le chapitre Mise à jour.** La règle (seule la dernière
  version reçoit des corrections, montée directe depuis six mois, deux temps au-delà) vit à `mise-a-jour-de-kesh.tex:18-26` ; le geste de
  revenir à la version précédente à `:869`. A1-4 n'en répète **aucun mot** : elle dit que ces règles sont au chapitre Mise à jour, par
  les renvois `sec:versions-prises-en-charge` et `sec:revenir-version-precedente` (R022, type renvoi). Contrôle : `grep -c "six derniers
  mois\|reçoit des corrections"` sur les deux chapitres = 0. La 77-21 conserve les quatre étiquettes citées (note).
- **F5 — Sept promesses fausses retirées, sans issue** (décision de Guy du 2026-12-05) : R006 (« valider la posture » de conformité),
  R018 (« modalités de mise à jour » dans la note finale, qui n'en dit rien), R024 (« conforme aux exigences du CO »), R028
  (réconciliation « automatique »), R032 et R048 (« multi-tenant » : une installation porte une société), R045 (« seule la liste échoue »
  sur une base trop ancienne : non prouvé). Plus : « Docker Hub `latest` » (R046) contredit la version fixée de l'installation. R052 (copyleft en jargon juridique) sort aussi, mais n'est pas une promesse fausse : classe périmée.
  Contrôle négatif sur la phrase mot pour mot (AC3).
- **F6 — La note « chapitres réécrits »** (`a-propos-de-ce-manuel.tex:42-49`) passe en A1-3 (partie (a)), liste les chapitres dans l'ordre
  du manuel : *À propos de ce manuel*, *Présentation de Kesh*, *Prérequis système*, *Installation*, chacun par `\S\ref`. Elle ne cite
  ni version ni issue. La phrase « Les autres chapitres gardent leur rédaction ancienne » reste.
- **F7 — Glossaire.** Une entrée `\keshterme{Installation}{Un Kesh et sa base de données, qui portent une seule société.}{}` dans `utilisateur/annexes.tex` (ordre alphabétique, après
  *IDE*). **Aucun terme à éviter** : « tenant » et « instance » ne s'y mettent pas, car G18 impose « instance » (F3) et la
  correction de `configuration.tex:398` (« Configuration multi-tenant ») et d'`annexes.tex` (« Tenant », « Company ») revient aux
  77-18 et 77-25 (note). Le chapitre emploie « installation » partout, sauf la phrase de G18.
- **F8 — Conventions (A1-3) = ce que les chapitres font.** Les chapitres réécrits écrivent les commandes en bloc de code et les
  fichiers en `\keshpath` ; `\keshkey` n'y sert jamais et `\keshcommand` plus que dans les anciens chapitres (R012, R014). Le texte dit
  ce qui est vrai **aujourd'hui** ; l'angle mort est assumé : tant que des chapitres anciens subsistent, `\keshcommand` et les encadrés
  y restent ; la story de solde (77-31) relit cette section au dernier chapitre.
- **F9 — Noms de tiers.** Le texte nomme seulement ce que l'administrateur installe : Docker, MariaDB, Nginx, Caddy (proposition Q1 de
  la 77-17, que la validation de la 77-17 a laissée ouverte). Aucun autre nom ; G26 reste vert.
- **F10 — Pas de capture, pas de version, pas de numéro d'issue.** Aucun écran n'est décrit. Les mentions « depuis la v0.1 »
  (R048) sortent sans entrée d'annexe : la fenêtre des quinze dernières versions va de v0.25.1 à v0.17.7 (`git tag`), et 0.1 est
  hors fenêtre.

## Critères d'acceptation

- **AC1 — Les trois parties.** Chaque section de F1 porte ses trois parties ; `structure` ne rend aucune erreur et compte 26
  marqueurs `% R###` distincts, ceux des lignes *possédées* de l'inventaire. Aucun `\subsubsection` ni `\paragraph`.
- **AC2 — Aucune promesse sans preuve.** Chaque règle écrite figure à `77-16-inventaire-regles.md` avec fichier et ligne ; le total des
  marqueurs égale celui des lignes *possédées* (renvois et retirées n'en portent pas).
- **AC3 — Promesses retirées.** `grep -niE "conforme aux exigences|valider la posture|réconciliation automatique|multi-tenant|modalités de
  mise à jour|QR Bill|:latest|Ctrl\+S|957|727|\bCO\b|Code des obligations"` sur les deux chapitres ne rend rien ; `grep -c "Un dossier = une instance"` rend 1.
- **AC4 — Versions prises en charge.** A1-4 renvoie à `sec:versions-prises-en-charge` et `sec:revenir-version-precedente` sans en répéter
  le contenu (F4) ; les deux étiquettes résolvent à la compilation.
- **AC5 — Langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ;
  `glossaire` : aucun terme à éviter. Mesures avant et après au Dev Agent Record, avec la commande.
- **AC6 — Pas de version ni d'issue.** `grep -nE '[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}'` sur les deux chapitres ne rend aucune
  ligne (la licence s'écrit « EUPL 1.2 », deux nombres seulement).
- **AC7 — La note.** Elle liste les quatre chapitres réécrits dans l'ordre du manuel, chacun par `\S\ref` qui résout ; les étiquettes
  de F2 existent.
- **AC8 — Les gardes.** `textes_coherents` vert, dont **G18** (fragment une fois, total 16, « une instance par dossier » présent),
  G2, G4, G19, G20, G25, G26 et G29 (aucun `\input` ni ligne de `chapitres.txt` ne change) ; `configuration_transmise` vert. La CI de
  la 77-1c (liste fermée, D16) n'existe pas encore : le chapitre ne s'y inscrit pas.
- **AC9 — Compilation.** Sur une copie de travail hors du dépôt, `make admin user` compile sans erreur ni `Overfull \hbox` nouveau,
  `\keshdebuttroisparties` en tête et `\keshfintroisparties` en queue ; PDF non commités.
- **AC10 — Le manuel, PDF compris.** Le PDF recompilé du manuel d'administration, aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`),
  est lu **dans les pages des deux chapitres seulement** : elles ne contiennent aucun des termes d'AC3 et disent ce que dit le `.tex`.
  Le reste du manuel garde ses anciens termes jusqu'à sa réécriture (notes aux 77-18, 77-21, 77-23, 77-25).
- **AC11 — Glossaire.** L'entrée *Installation* existe ; `glossaire` ne trouve aucun terme à éviter de plus dans les chapitres
  réécrits des deux manuels (`bienvenue-dans-kesh.tex` compris).
- **AC12 — Pas d'E2E.** Documentation seule : ni E2E ni gate complet (décision du Project Lead) ; gate ciblé seulement.

## Tâches

- [ ] **Étape 0** : relire la fiche contre le code à la base de la branche ; refaire les lectures de l'inventaire dont la ligne a pu
  bouger ; recontrôler les recoupements (Epics 94, 97, 98, TVA 81 à 88) ; recompter le décompte de l'inventaire ; mesurer avant ;
  vérifier avec `gh release view` que le PDF du manuel d'administration est joint à la dernière version (R020, lecture seule).
- [ ] T1 — Réécrire `a-propos-de-ce-manuel.tex` (A1-1 à A1-4, note comprise) ; mesurer ; commit.
- [ ] T2 — Réécrire `presentation-de-kesh.tex` (A2-1 à A2-4) ; mesurer ; commit.
- [ ] T3 — Entrée de glossaire (F7) ; contrôle du glossaire sur les chapitres réécrits ; commit.
- [ ] T4 — **Manuel** : relever les redites que ces chapitres laissent ailleurs et les noter (voir « Notes pour les autres stories ») ;
  recompter l'inventaire ; **grep du symptôme** sur tout le dépôt : « multi-tenant », « automatique » (réconciliation), « Docker Hub »,
  « QR Bill », dans les manuels, le README, `website/`, les quatre locales (`grep -rniE` cité au Dev Agent Record).
- [ ] T5 — Gate ciblé `textes_coherents` et `configuration_transmise`, compilation hors du dépôt, lecture du PDF aplati (AC10) ;
  poussée de la branche à chaque étape franchie.

## Gates

Documentation seule ; toute compilation et tout test passent par la place de la station et par `scripts/mem-guard.sh` (comme la 77-17) :

- entre deux étapes : `scripts/mem-guard.sh cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'` ;
- compilation : copie de `docs/manual/` sous `kesh-gate-logs/e77/77-16/`, `make admin user` dans la copie (PDF non commités) ;
- au dernier commit : le même gate ciblé, vert sur la tête de la branche. Le story file n'écrit que ce qui a tourné.
- Revue : `bmad-code-review` selon la règle d'itération (contexte frais, modèles alternés, axes exercés et non exercés déclarés) ; le
  prompt de chaque passe cite `docs/manual/guide-de-redaction.md` et le manuel d'administration, **PDF compris**, aplati avant de greper.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les chapitres « À propos de ce manuel » et « Présentation de Kesh » sont réécrits en langage clair,
  section par section (ce que c'est, comment faire, règles et limites).
- Le manuel ne promet plus ce que Kesh ne fait pas : conformité légale assurée, réconciliation automatique, plusieurs sociétés par
  installation.
- La présentation dit ce que permet la licence, qu'elle n'offre aucune garantie, et qu'une installation porte une seule société.

## Notes pour les autres stories (aucune modification de leurs fichiers ici)

- **77-21** (`mise-a-jour-de-kesh.tex`) : **conserver** `sec:mise-a-jour`, `sec:versions-prises-en-charge`, `sec:lire-numero-version`,
  `sec:revenir-version-precedente` (citées par A1-4). **Promesse fausse à retirer** à la ligne 14 : « ils ne sont pas joints à la release
  GitHub » (les PDF y sont joints, `CLAUDE.md` 4-ter ; R020). Le paragraphe `:360` possède le minimum de MariaDB 10.7 (R043).
- **77-23** (`conformite-legale-suisse.tex:6`) : « Kesh satisfait intégralement les exigences de l'Art. 957a CO » est une promesse que
  Bienvenue et `CLAUDE.md` dénient (R006, R024) ; à retirer dans la story qui réécrit ce chapitre, sans issue.
- **77-18** (`configuration.tex`) : conserver « une instance par dossier client » (`:422`, exigée par G18) ; le titre « Configuration
  multi-tenant » (`:398`) et le mot « company » vont au terme *installation* (F7).
- **77-25** (`administration/annexes.tex:45, 56`) : les entrées « Company » et « Tenant » sont à revoir avec le terme *installation*.
- **77-20** (`sauvegarde-et-restauration.tex:177`) : la règle « le compose nomme ses conteneurs » y a son détail ; A2-2 (R054) n'en dit que l'essentiel et renvoie implicitement à ce chapitre ; conserver la phrase.
- **Tous les chapitres du manuel d'administration** : la note « chapitres réécrits » est en A1-3, chaque story y ajoute sa ligne (F6).

## Décisions du Project Lead (2026-12-09, validation P1)

- **Q1 tranchée** : la phrase de G18 reste verbatim ; **Q4 tranchée** : les chapitres sans étiquette se nomment sans `\ref`.
- **Q2 tranchée** : « Tels quels, les fichiers fournis ne servent qu'une installation par machine. Pour une seconde, il faut les adapter ;
  ce manuel ne décrit pas comment. » (R054).
- **Q3 tranchée** : aucune citation de loi (comme la 77-23) : « Kesh tient une comptabilité en partie double. Il ne propose pas de
  comptabilité simplifiée. » et « Kesh ne produit pas de comptes selon IFRS ni Swiss GAAP RPC. »

## Questions pour le Project Lead

Aucune question ouverte.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `a-propos-de-ce-manuel.tex`, `presentation-de-kesh.tex`, `utilisateur/annexes.tex` (une entrée),
`77-16-inventaire-regles.md`. Deux chapitres courts, huit sections : bien en deçà de la règle de splitting.

### Ce qui doit rester vrai

- `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` ne changent pas (G29).
- G18 : le fragment verbatim une fois, le total à 16, « une instance par dossier » dans le manuel.
- Aucun numéro d'issue, aucune mention de version dans le corps ; aucune règle de F4 répétée.

### Références

- `docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `docs/manual/README.md`, `docs/manual/chapitres.txt`.
- `77-17-admin-prerequis-installation.md` (modèle), `utilisateur/bienvenue-dans-kesh.tex` (ton, note de chapitres réécrits).
- `crates/kesh-api/tests/textes_coherents.rs` (G18, G19, G26, G29), `crates/kesh-api/tests/common/manuel.rs` (`normaliser`).
- Issues : #1507 (epic). Aucune issue de documentation ouverte ne vise ces deux chapitres (recherche à refaire à l'étape 0).

## Dev Agent Record

### Agent Model Used

Sonnet 5.5 (développement, 2026-12-09), sur la fiche validée (P1 Opus 0/0/6/4, P2 Sonnet 0/0/0/2).

### Completion Notes List

- Les deux chapitres sont réécrits selon F1 : huit sections de trois parties, 26 marqueurs `% R###` distincts (11 en A1, 15 en A2) après la revue P1,
  `structure` : 0 erreur. Étiquettes `sec:a-propos-manuel` et `sec:presentation-kesh` posées ; la note « chapitres réécrits » (en A1-3)
  liste les quatre chapitres. Entrée de glossaire *Installation* après *IDE*, sans terme à éviter.
- **Mesures** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999`) :

  | Fichier | Phrases avant → après | Au-dessus du seuil avant → après | Plus longue avant → après | Termes à éviter | Erreurs de structure avant → après |
  |---|---|---|---|---|---|
  | `a-propos-de-ce-manuel.tex` | 25 → 39 | 1 → 0 | 28 → 25 mots | 0 → 0 | 3 → 0 |
  | `presentation-de-kesh.tex` | 29 → 27 | 6 → 0 | 38 → 22 mots | 1 → 0 | 4 → 0 |

  Paragraphes de plus de cinq phrases : 0 avant et après. Le glossaire compte 52 entrées. `glossaire` sur `facturation.tex` rend 1 terme à
  éviter : défaut antérieur à la story, hors périmètre.
- **Greps** (fichiers des deux chapitres) : AC3 (y compris 957, 727, `\bCO\b`, « Code des obligations ») : aucune ligne ; « Un dossier = une
  instance » : 1 occurrence ; AC4 (« six derniers mois », « reçoit des corrections ») : 0 ; AC6 (numéros de version, d'issue) : 0 ;
  motif `MULTI_SOCIETE` : seule la phrase de G18 ; aucun marqueur en double.
- **Compilation hors du dépôt** : copie de `docs/manual/` sous `kesh-gate-logs/s77-16/manual/`, `make admin` puis `make user` : trois
  passes, stable, aucune référence indéfinie, aucun `Overfull` dans les pages des deux chapitres (les `Overfull` du journal viennent du
  sommaire et de chapitres voisins, antérieurs). Pages rendues relues en image (`pdftoppm`) : titres, trois intertitres, listes, note,
  liens corrects ; texte aplati des pages des deux chapitres : aucun terme d'AC3, « Un dossier = une instance » une fois, aucun `??`.
  PDF non commités.
- **Gate ciblé** `cargo nextest run -p kesh-api -E 'binary(textes_coherents) | binary(configuration_transmise)'` par la file de la
  station : **vert sur `9ef848c69`** : `79 tests run: 79 passed` (G18, G19, G26, G29 et `configuration_transmise` compris), journal `kesh-gate-logs/s77-16/gate-textes2.log`.
- **Écarts à la fiche** : (1) A2-2 (b) renvoie au parcours de production de l'*Onboarding* (le texte de la fiche disait « choisir le
  type » sans lieu) ; (2) A1-1 place R001 en partie (c), la partie (a) ne disant que l'objet du manuel ; (3) R020 reste prouvée pour
  les deux dernières versions (`gh release view`, lecture seule), l'étape 0 n'ayant pas rouvert les versions antérieures.
- Aucun autre fichier modifié que ceux de la fiche et la ligne 14 de `mise-a-jour-de-kesh.tex` (revue P1, L4).

### File List

- `docs/manual/fr/chapitres/administration/a-propos-de-ce-manuel.tex`
- `docs/manual/fr/chapitres/administration/presentation-de-kesh.tex`
- `docs/manual/fr/chapitres/utilisateur/annexes.tex` (une entrée de glossaire)
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex` (un membre de phrase retiré, ligne 14)
- `_bmad-output/implementation-artifacts/77-16-*.md`, `sprint-status.yaml`

## Change Log

- 2026-12-09 : fiche rédigée (Opus 5.5) ; inventaire de 58 lignes ; validation non commencée (voir l'entrée suivante).
- 2026-12-09 : validation P1 (Opus, tête `a8244fc24`) 0/0/6/4, remédiée en un lot (aucun `.tex`). MEDIUM : M1 (R054 reformulée, règle déjà à
  `sauvegarde-et-restauration.tex:177`, note à la 77-20), M2 (R035 et R039 sans citation de loi ; 957, 727 et CO au grep d'AC3), M3 (A1-2 :
  proxy HTTPS en production), M4 (R052 retirée, R051 reformulée, R053 gardée), M5 (R060 : TVA, alignée sur `bienvenue-dans-kesh.tex:29`),
  M6 (AC10 borné aux deux chapitres). LOW : L1 (R059 : aucun contrôle de la version de MariaDB ; R045 réduite), L2 (R012 : « en police
  fixe, dans un bloc ou dans le texte » ; **recompté : 26 blocs dans `installation.tex`, 31 avec `prerequis-systeme.tex`**), L3 (F7 après
  *IDE*, définition seule), L4 (A2-4 garde le lien actuel). Q1 et Q4 retenues avec le défaut. Preuves rouvertes une à une, toutes
  tenues aux lignes citées : R023, R025 à R031, R033, R036, R040, R041, R047. Inventaire recompté : 60 lignes (R001 à R060), 24 possédées, 6 renvois, 30 retirées. Classes : doublon 14, fausse 1, promesse non tenue 7, périmée 7, vraie 31. Propagation :
  décomptes (AC1, `sprint-status.yaml`), F1, F5, F7, AC3, AC10, notes de version, notes aux autres stories. Une passe P2 ciblée reste à
  lancer (`77-16-validate-prompt-p2.md`, Sonnet).
- 2026-12-09 : validation P2 ciblée (Sonnet, `bed2a77d1`) 0/0/0/2, validation terminée. LOW corrigés : R008 (« 26 blocs `\begin{lstlisting}` » au lieu de « 52 `lstlisting` », recompté) et F5 (R052 sortie de l'intitulé, citée à part). Tendance : P1 0/0/6/4, P2 0/0/0/2 ; modèles Opus puis Sonnet ; aucun reclassement. Statut `ready-for-dev`.
- 2026-12-09 : développement terminé (Sonnet 5.5), statut `review` ; revue de code à lancer (`77-16-review-prompt-p1.md`, Opus).
- 2026-12-09 : revue de code P1 (Opus, `ba6f9169c`) 0/0/2/5, remédiée en un lot. MEDIUM : M1 (A1-4 : le numéro de version se lit « au bas de
  l'écran de Kesh », pied de page `(app)/+layout.svelte:490-496` ; `sec:lire-numero-version` passe en règle : ce que disent les chiffres), M2
  (A1-2 : « Ce manuel donne les commandes pour installer Kesh avec Docker. Il ne décrit pas l'installation de Docker. », R061). LOW : L1
  (R038 : « Chaque société demande sa propre installation. », G18 inchangée), L2 (R059 : base de la NAS à vérifier), L3 (A2-2 : assistant de la
  première connexion, R062 : le type ne se modifie plus, `routes/companies.rs:170, 308, 390`), L4 (`mise-a-jour-de-kesh.tex:14` : membre de
  phrase « ils ne sont pas joints à la release GitHub » retiré, seule ligne touchée, l'Epic 96 y écrivant aussi), L5 (A1-4 : « S'il est plus
  récent, téléchargez le manuel de votre version. »). Inventaire recompté : 62 lignes, 26 possédées, 6 renvois, 30 retirées ; mesures après :
  0 phrase au-dessus du seuil, 0 erreur de structure, 0 terme à éviter ; compilation hors dépôt sans référence indéfinie, pages relues en
  image. Gate `textes_coherents` : l'attente en file sur l'ancienne tête est arrêtée et remise sur la nouvelle (journal
  `kesh-gate-logs/s77-16/gate-textes2.log`). Une passe P2 ciblée reste à lancer (`77-16-review-prompt-p2-ciblee.md`, Sonnet).
- 2026-12-09 — **Revue P2 ciblée** (Sonnet, sur `9ef848c69`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 1 LOW, boucle terminée. Le LOW (dire à `mise-a-jour-de-kesh.tex:14` que les PDF sont aussi joints à la release) est laissé à la 77-21, qui réécrit ce chapitre. Reste `textes_coherents`, en file sur la station.
- 2026-12-09 : gate ciblé `textes_coherents` + `configuration_transmise` vert sur `9ef848c69` (79/79).
- 2026-12-09 — 79 tests ciblés verts (`textes_coherents` et `configuration_transmise`). Les quatre chapitres des 77-16 et 77-23 réunis se compilent sans référence indéfinie. Le gate complet est celui de la CI de la PR commune. Statut `done`.
