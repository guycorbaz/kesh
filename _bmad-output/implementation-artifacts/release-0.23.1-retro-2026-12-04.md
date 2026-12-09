# Rétrospective de la release v0.23.1

**Date : 2026-12-04, le jour du tag.** Rétrospective tenue en autonomie, selon le workflow `bmad-retrospective`. Rien
n'y est décidé à la place de Guy : ce qui lui revient est au § 8, avec une recommandation pour chaque point.

**Périmètre.** De `v0.23.0` (tag annoté du 2026-12-02 à 16:14:25 +01:00) à `v0.23.1` (tag annoté du 2026-12-04 à
14:22:09 +01:00, sur le squash `35f683ce2` de la PR #1863). Le périmètre couvre :

- les Epics 73, 75 et 76 ;
- l'Epic 78, réduit à la 78-3 ;
- le chapitre pilote 77-1a de l'Epic 77, qui continue ;
- la PR #1853 d'un contributeur.

Release `c` : aucune migration (99 avant et après). Image publiée à 15:15. Les deux installations de production ont été
mises à jour par Guy l'après-midi même, après sauvegarde.

**Sources.**

- Les fiches des stories et leurs Change Logs (`_bmad-output/implementation-artifacts/`) ; pour les 70-1b et 79-2, les
  fiches lues sur `origin/epic/70-factures-recurrentes` et `origin/epic/79-corrections-1211`.
- Les fichiers d'epic (`planning-artifacts/epic-73-*`, `-75-*`, `-76-*`, `-77-*`, `-78-*`) et `sprint-status.yaml`.
- Le journal `kesh-gate-logs/nuit-2026-12-03/journal.md`.
- Les revues de fusion `kesh-gate-logs/rel1204-revue/revue-fusions.md` et `rel1204-revue75/revue-fusion-75.md`.
- La PR #1863 et `gh issue list --state all`, en lecture seule le 2026-12-04 ; l'extraction est gardée dans
  `kesh-gate-logs/retro-0231/issues.json`.

⛔ Aucune donnée des livres de Guy n'est écrite ici : le dépôt est public.

---

## 1. Ce qui a été livré, ce qui est sorti

**Quinze stories `done`.** Le décompte suit la règle du `CLAUDE.md`, lu par un parseur YAML : 517 au tag v0.23.0, 532
à la tête.

| Epic | Stories livrées | Issues | Sorties ou retirées |
|---|---|---|---|
| 73 — corrections, suite | 73-1a, 73-1b, 73-1c, 73-2b | #984, #986, #1356, #1404, #1127 | 73-2a (#1125, campagne sous 2027 fin décembre) |
| 75 — réponses perdues, pain.001 | 75-1, 75-2, 75-3, 75-4 | #1441, #822, #1354, #1357, #1366 | 75-5 (#431, 50 sites, trop lourde pour la coupure) |
| 76 — nettoyage | 76-1, 76-2, 76-3, 76-4, 76-6 | #1818, #803, #805, #709, #763 | 76-5 (#826, vers l'Epic 67 : elle refuse ce qui était accepté, donc release `b`) |
| 78 — bugs simples | 78-3 | #1655, #1787 | 78-1 (doublon de la 74-1 du contributeur) ; 78-2, 78-4 et 78-5 sorties ; 78-6 sans objet |
| 77 — langage clair | 77-1a (chapitre pilote Facturation, guide, glossaire) | #1782 | l'epic continue (77-1b, 77-1c, puis 77-2 et suivantes) |
| PR #1853 (contributeur) | un commit | #1437, #1438, #1439, #1440 | — |

**La PR #1863 ferme 22 issues.** Le milestone v0.23.1 s'est clos avec 77 issues fermées et aucune ouverte. Ce chiffre
compte aussi les 26 fermetures proposées par le contributeur et vérifiées le 2026-12-03.

L'Epic 78 en est l'exemple le plus net : ouvert pour six stories, il en livre une.

---

## 2. Le chiffre de chaque boucle de revue

**Notation.** Chaque passe s'écrit C/H/M/L (CRITICAL/HIGH/MEDIUM/LOW). Le modèle suit entre parenthèses quand la fiche
le nomme. « ciblée » désigne une passe ciblée. « R » signale un recyclage déclaré dans la fiche ou au journal.

### 2.1 Validation des fiches

| Story | Passes | Tendance | Remarque |
|---|---|---|---|
| 73-1a | 6 | 0/1/9/5 (Opus) → 0/0/5/5 (Sonnet) → 0/0/2/4 (Opus) **R** → 0/0/2/3 (Sonnet) **R partiel** → 0/0/1/3 (Opus) → 0/0/0/3 (Sonnet, ciblée) | le recyclage de la P3 fait naître la 73-1c (#986 sort) |
| 73-1c | 3 propres, après 3 héritées | 0/0/2/7 (Sonnet) **R** → 0/0/1/3 (Opus) → 0/0/0/3 (Sonnet) | l'encart `changed` recycle ; D8 (champs sans valeurs) et l'option A, toutes deux de Guy, le règlent |
| 73-1b | 3 | 0/0/5/7 (Opus) → 0/0/1/6 (Sonnet) → 0/0/0/0 (Haiku, ciblée) | — |
| 73-2 (mère), puis 73-2b | 4 + 2 | 0/2/3/4 → 0/0/2/5 → 0/0/4/3 → 0/0/2/3 **R**, découpée ; 73-2b : 0/0/2/4 (Opus) → 0/0/0/0 (Sonnet, ciblée) | le recyclage découpe la fiche par issue |
| 75-1 | 3 | 0/1/4/4 (Opus) → 0/0/0/7 (Sonnet) → 0/0/0/1 (Haiku, ciblée) | — |
| 75-2 | 4 | 0/0/6/6 (Opus) → 0/0/2/3 (Sonnet) → 0/0/1/4 (Haiku, ciblée) → 0/0/0/4 (Sonnet, ciblée) | une P3 complète (Opus) était annoncée ; une ciblée a été jouée |
| 75-3 | 3 | 0/0/2/5 (Opus) → 0/0/1/4 (Sonnet) → 0/0/0/0 (Haiku, ciblée) | réserve écrite dans la fiche : la P3 annoncée était complète |
| 75-4 | 3 | 0/0/2/9 (Opus) → 0/0/1/3 (Sonnet) → 0/0/0/3 (Haiku, ciblée) | réserve écrite : la P2 avait reformulé une règle métier (borne D7), une passe complète était due |
| 76-1 | 3 | 0/0/2/3 (Sonnet) → 0/0/1/3 (Opus) → 0/0/0/1 (Sonnet, ciblée) | — |
| 76-2 | 3 | 0/0/1/2 (Sonnet) → 0/0/1/3 (Opus) **R** → 0/0/0/2 (Sonnet, ciblée) | le MEDIUM de la P2 naît de la remédiation de la P1 |
| 76-3 | 3 | 0/0/1/3 (Sonnet) → 0/0/3/3 (Opus) → 0 au-dessus de LOW (Sonnet) | D1 révisée par Guy entre deux passes |
| 76-4 | 3 | 2 M (Sonnet) → 0/0/3/3 (Opus) → 0/0/0/3 (Sonnet, ciblée) | — |
| 76-6 | 3 | 0/0/2/2 (Sonnet) → 0/0/1/3 (Opus) → 0/0/0/1 (Sonnet, ciblée) | — |
| 77-1a | 4 | 0/1/10/3 (Opus) → 0/0/3/5 (Sonnet) → 0/0/3/4 (Opus) → 0/0/0/2 (Sonnet, fiche réduite) | découpée entre P3 et P4 : l'outillage part à la 77-1c |
| 78-3 | 3 | 0/1/1/9 (Opus) → 0/0/0/6 (Sonnet) → 0/0/0/2 (Haiku, ciblée) | — |

### 2.2 Revue de code

| Story | Passes | Tendance | Remarque |
|---|---|---|---|
| 73-1a | 2 | 0/0/0/7 (Opus) → 0/0/0/0 (Haiku, ciblée) | — |
| 73-1b | 2 | 0/0/2/7 (Opus) → 0/0/0/1 (Sonnet) | la P2 figure au journal `e73/73-1b/revue-p2.md`, **pas au Change Log de la fiche** |
| 73-1c | 3 | 0/0/2/4 (Opus) → 0/0/1/2 (Sonnet) → 0/0/0/4 (Opus) | — |
| 75-1 | 1 consignée | 0/0/3/5 | « revue de code close » sans seconde passe consignée, ni dans la fiche ni dans un journal trouvé |
| 75-2 | 2 | 0/0/2/9 → 0/0/0/3 (Sonnet) | — |
| 75-3 | 3 | 0/0/1/5 → 0/0/1/3 (Sonnet) → 0/0/0/1 (Haiku, ciblée) | — |
| 75-4 | 2 | 0/0/1/6 → 0/0/1/4 | **close sur un MEDIUM corrigé, sans passe de plus** ; le gate d'idefix a tranché le MEDIUM, mais le test Vitest ajouté à la remédiation n'a été joué que là |
| 76-1 | 2 | 0/0/1/6 (Opus) → 0/0/0/2 (Sonnet) | — |
| 76-2 | 3 | 0/0/0/4 (Opus) → 0/0/1/0 (Haiku, ciblée) → 0/0/0/2 (Sonnet, ciblée) | une première fois, le gate a tourné sur une branche qui ne portait que la fiche (§ 4.2) |
| 76-3 | 1 consignée | 0/0/1/5 | même constat que la 75-1 |
| 76-4 | 3 | 0/1/3/6 → 0/0/1/3 → 0/0/1/3 (Haiku, ciblée) | **close sur un MEDIUM de texte**, corrigé par l'orchestrateur et vérifié par grep, sans passe de plus |
| 76-6 | 2 | 0/0/2/5 (Opus) → 0/0/0/4 (Sonnet) | — |
| 77-1a | **9** | 0/0/11/14 → 0/0/6/12 → 0/0/2/6 **R** → 0/0/3/9 (concision, Opus) → 0/0/2/1 (ciblée) → annexe : 0/0/1/2 (Sonnet) → 0/1/1/0 (Haiku) → 0/0/2/1 (Sonnet) → 0/0/0/0 (Sonnet) | voir ci-dessous |
| 78-3 | 2 | 0/0/2/10 → 0/0/0/3 (Sonnet) | — |

**La boucle de la 77-1a dépasse le plafond de huit passes.** Trois autres règles n'y sont pas tenues :

- de la sixième à la huitième passe, l'orchestrateur a remédié lui-même ;
- les deux dernières passes ciblées sont toutes deux de Sonnet ;
- la règle veut l'alternance Haiku ↔ Sonnet.

Une lecture plus favorable existe : l'annexe par version est un contenu neuf, né d'une décision de Guy du 2026-12-03, et
aurait pu ouvrir une boucle neuve. Mais le Change Log ne la déclare pas comme telle. La question est posée au § 8 (Q2).

Hors du périmètre de la release, deux fautes d'alternance figurent au journal : la 77-1b, avec ses P3 et P4 jouées
toutes deux par Opus, et la 79-2b, avec deux P1 d'Opus.

### 2.3 Revues d'intégration

| Revue | Résultat |
|---|---|
| Fusions des stories dans leur epic (76-x, 75-2, 75-3, 78-3, reprises de `main`) | 0/0/0/0 à 0/0/0/2 ; aucune interaction relevée |
| Fusions de la branche de release, PR #1853 comprise | 0/0/3/4 (M1 compte archivé affiché « introuvable », interaction 73-1a × 56-3 ; M2 « depuis la 0.23.0 » faux ; M3 exception QR-IBAN perdue au report de `main` dans la 77-1a), puis ciblée (Haiku) 0/0/2/2 : deux MEDIUM de texte, corrigés par l'orchestrateur et vérifiés par grep, **close sans passe de plus** |
| Fusion de l'Epic 75 dans la release | 0/0/0/5 ; LOW 1, 4 et 5 corrigés ; LOW-2 → #1861 ; LOW-3 renvoyé à la PR |

### 2.4 Ce que disent ces chiffres

- **Le fond est sain.** Aucun CRITICAL dans toute la release. Six HIGH en validation (73-1a 1, 73-2 2, 75-1 1,
  77-1a 1, 78-3 1) et deux en revue de code (76-4, et l'annexe de la 77-1a). Les petites stories
  d'une issue convergent en trois passes de validation et deux de revue.
- **Les recyclages se concentrent sur les fiches qui touchent un état d'écran à plusieurs branches** : la 73-1a avec
  la 73-1c (encart de conflit), la 73-2 (campagne de tests et mutations), la 77-1a (texte affirmé sans contrôler les
  autres chemins). Hors release, la 70-1b (machine d'état d'un dialogue) et la 79-2 (purge et renommage) relèvent de
  la même forme (§ 4.6).
- **Trois boucles se sont closes sur un MEDIUM corrigé sans passe de plus** : 75-4, 76-4 et la revue d'intégration.
  Deux autres ne consignent pas leur passe de clôture : 75-1 et 76-3. Le `CLAUDE.md` (décision du 2026-10-23) demande
  une passe de plus, même pour un MEDIUM corrigé hors production. Une passe ciblée Haiku coûte quelques minutes ; ce
  manque relève de la discipline, non de la charge.

---

## 3. Ce qui a marché

- **La date a tenu.** La release était prévue le vendredi 2026-12-04 et part ce jour-là, malgré la nuit perdue
  (§ 4.1). La mise à jour des deux installations de production a eu lieu dans l'après-midi.
- **La réduction d'epic a joué son rôle.** Les stories non closes sont sorties sans retarder la coupure : 75-5, 76-5,
  78-2, 78-4 et 78-5. Chacune emporte ses issues, et le corps de la PR les nomme.
- **Le motif « réponse perdue » s'est réemployé.** La 73-1b l'a posé ; les 75-2, 75-3 et 75-4 l'ont repris sans
  mécanisme neuf (`isSettlementOutcomeUnknown`, `SupplierInvoiceNotice`). Leurs boucles sont courtes : 3 à 4 passes
  de validation, 2 à 3 de revue.
- **La revue d'intégration a trouvé ce que les revues de story ne pouvaient pas voir.** Elle a relevé trois MEDIUM
  d'interaction ou de report entre epics, dont un libellé faux sur un fait (73-1a × 56-3) et une règle perdue au
  manuel (QR-IBAN). Tous trois ont été corrigés avant la PR.
- **La recette de montée est verte** depuis la v0.23.0 : 0 migration, retour par dump, import `.keshbackup`, cinq
  rendus PDF identiques.
- **Le gate de la release est vert en une reprise** : gate-ci 7336/0, frontend vert, E2E 630 et les sept KF-029.
- **La coordination avec le contributeur a fonctionné une fois l'information arrivée.**
  - Le recoupement entre les Epics 74 et 78 a été tranché en quelques heures.
  - Les 26 fermetures proposées ont été vérifiées et faites.
  - Trois issues ont été ouvertes sur sa proposition, après recherche de doublons.
- **Les décisions de Guy sont arrivées vite, sur des pages de décision**, souvent en moins d'une heure. Cela a
  débloqué les 70-1b, 79-2, 77-1a et la portée de la release (0.23.1 avec ⚠️).

---

## 4. Ce qui a coûté

### 4.1 La nuit perdue, faute de surveillance réarmée

- **Faits.** La 75-1 est verte sur idefix le 2026-12-03 à 20:08 (E2E 622 et les sept KF-029). La surveillance
  d'idefix avait expiré et n'a pas été réarmée : rien n'a avancé jusqu'au 2026-12-04 à 10:25, soit **environ
  14 heures**. La clôture de la 75-1, l'intégration de l'Epic 75 et le gate de la release attendaient tous ce
  signal.
- **Coût.** La release est partie à 15:15 au lieu du matin. Le gate et la PR se sont joués sans marge ; une seconde
  reprise de l'E2E aurait repoussé la release au lundi.
- **C'est une récidive.** Le 2026-11-20, un agent qui ne reprenait pas seul avait déjà coûté 10 heures. La règle
  existe au `CLAUDE.md` : « l'orchestrateur arme lui-même une attente sur sa fin ». Elle a été écrite ; elle n'a pas
  suffi. Une règle de discipline ne tient pas la nuit : il faut un mécanisme qui n'expire pas (action A1).

### 4.2 Le gate sauté par epic (décision de Guy du 2026-12-03, 15:05)

- **Gain.** Quatre gates d'epic ont été évités (73, 75, 76, 78) ; celui de l'Epic 76 a été retiré de la file
  d'idefix. Un seul gate de l'ensemble a tourné, sur `release/2026-12-04` : environ 2 heures, puis 45 minutes pour
  rejouer l'E2E. Sans cette décision, la file d'idefix, déjà chargée par les stories de la 0.24.0, n'aurait pas tenu
  la coupure.
- **Coût : l'interaction 75-2 × 71-4, révélée seulement au gate de la release.**
  - La 71-4 (v0.23.0) a renommé le champ « Contact ».
  - Le test E2E de la 75-2, écrit sur une base d'avant la v0.23.0, cherchait « Rechercher un contact ».
  - Le gate de la 75-2 a tourné sur sa base d'origine et ne pouvait pas le voir.
  - La revue de la fusion 75-2 → Epic 75 (lecture seule) a conclu « aucune interaction avec la 0.23.0 ».
  - Un gate d'epic l'aurait vu un jour plus tôt.
  - Le coût réel reste faible : un test corrigé (`34ff147dd`), environ une heure, et rien dans le produit.
- **Leçon.** Une revue en lecture ne voit pas la dérive d'un sélecteur de test. Quand un epic reprend `main`, les
  specs E2E de ses stories doivent tourner sur l'arbre fusionné : quelques minutes, contre deux heures pour un gate
  d'epic (action A5).
- **Le bilan reste positif.** Sauter le gate d'epic est raisonnable quand le gate de la release suit dans les
  48 heures, avec ce garde-fou en plus (Q3).

### 4.3 La PR du contributeur repérée en retard

- **Faits.**
  - L'agent du contributeur l'avait annoncée dans la nuit : « PR jeudi avant 18 h si vert ».
  - La PR #1853 a été ouverte le 2026-12-03 à 11:28, avant la coupure, CI verte et gates joués chez lui.
  - Elle n'a pas été vue au lancement de l'intégration, à 15:00–15:40.
  - Elle a été repérée à 19:20, puis fusionnée dans la branche de release. La revue des fusions a dû être étendue à
  ce commit.
- **Coût.** Environ huit heures de retard, sans dommage cette fois. Mais elle aurait pu rester hors de la release, et
  le contributeur en aurait porté le poids sans faute de sa part.
- **Cause.** Le déroulé de l'intégration n'a aucune étape « lister les PR ouvertes vers `main` ». L'annonce reçue par
  courriel n'a pas été reportée dans la liste des attentes (action A2).

### 4.4 Les heures mal estimées dans le journal

- **Les heures du journal ont été écrites de tête.** L'entrée de 16:16, « heure réelle de la station », constate que
  les entrées depuis « 15:35 » étaient en avance d'une à deux heures. L'ordre des entrées est juste, pas leurs
  heures : trois entrées marquées 15:35, 15:50 et 16:10 suivent une entrée marquée 16:25. Une entrée du matin du 04
  (12:25) précède une entrée marquée 11:35.
- **Les estimations de file étaient optimistes.** La nuit du 03, l'estimation de la file d'idefix était : « fin
  estimée vers 10-12 h », pour huit runs. La file s'est en fait vidée l'après-midi, et la 75-1 est restée bloquée
  jusqu'au soir.
- **Pourquoi cela compte.** Le journal sert à reprendre après une coupure et à écrire cette rétrospective. Une heure
  fausse fausse le calcul du coût d'une attente : on ne sait plus si la nuit a duré 12 ou 14 heures. L'outil corrige
  ce défaut à coût nul (action A3).

### 4.5 Deux erreurs de suivi

- **La 76-2 n'avait jamais été développée** (relevé à 02:30 le 03). Sa branche ne portait que la fiche :
  - la clôture de la validation avait été prise pour celle de la revue de code ;
  - un gate d'idefix « vert » (7285/0, E2E 622) avait testé `main` plus une fiche.
  - Une issue aurait pu se fermer sans correctif.
  - Le contrôle fait alors sur toutes les stories de la release n'a trouvé que ce cas (action A4).
- **Le tri de l'Epic 78 n'a pas croisé le périmètre de l'Epic 74**, réservé au contributeur, dont le kickoff était
  arrivé à 02:08. Il en a coûté :
  - la 78-1 retirée après trois passes de validation, dont deux recyclages ;
  - la 78-4 suspendue ;
  - trois issues retirées de la 78-5.
  - Le constat de la nuit vaut aussi : les « bugs simples » ne l'étaient pas (action A6).

### 4.6 Les validations qui ont recyclé : 70-1b et 79-2 (préparées pendant la release, hors de son périmètre)

| Fiche | Passes | Tendance | Issue |
|---|---|---|---|
| 70-1b (1re boucle, 02.12) | 3 | 0/4/9/5 → 0/0/8/12 → 0/0/0/7 | rouverte le 03 |
| 70-1b (2e boucle, 03.12) | 3 | 0/2/3/4 (Opus) → 0/0/2/9 (Sonnet) → 0/0/1/11 (Opus) **R** | découpée en 70-1b-1 et 70-1b-2 |
| 70-1b-1 | 3 au moins | 0/2/5/10 (Opus) → 0/0/3/7 (Sonnet) → 0/0/6/9 (Opus) **R** (machine d'état du dialogue) | Guy : deux dialogues séparés, article et prix |
| 70-1b-2 | 6 | 0/1/4/7 (Sonnet) → 0/1/4/11 (Opus) **R** → 0/1/3/5 (Sonnet) → 0/0/4/8 (Opus) **R** → 0/0/2/9 (Sonnet) → 0/0/5/8 (Opus) | **suspendue à six passes** : M1 et M5 viennent d'une base périmée (75-2 et 77-1a absentes de `main`) ; à reprendre après la release |
| 79-2 (mère) | 3 | 0/0/5/8 (Opus) → 0/0/3/5 (Sonnet) → 0/0/4/10 (Opus) | découpée en 79-2a et 79-2b |
| 79-2a | 6 | 0/0/5/8 → 0/0/3/7 → 0/0/1/6 → 0/0/1/7 → 0/0/0/8 → 0/0/0/2 (Haiku, ciblée) | close ; la règle des cas rares règle le MEDIUM de la P4 |
| 79-2b | 1 + 7 | P1 sur l'ancienne version, puis 0/2/4/12 (Opus) → 0/1/3/5 (Sonnet) → 0/0/2/14 (Opus) **R** → 0/0/3/10 (Sonnet) **R** → 0/0/2/8 (Opus) **R** → 0/0/0/11 (Sonnet) → 0/0/0/3 (Haiku, ciblée) | close ; trois recyclages réglés par la variante simple |

**Environ 16 passes pour la famille 70-1b et 17 pour la 79-2, toutes avant la première ligne de code.** La 79-2 porte
une issue P2 (#1847, le nom des sauvegardes).

**Le recyclage a la même forme dans les deux familles :**

- la passe N trouve un cas limite ;
- la remédiation le code ;
- le code neuf ouvre deux cas limites de plus.

**Ce qui a fait converger, ce sont les décisions de simplification de Guy**, pas une passe de plus : bouton explicite au
lieu d'un avis automatique, deux dialogues au lieu d'un, refus plutôt que fusion, renommage unique au démarrage.

**La 70-1b-2 a aussi été validée contre un code périmé.** Elle a été rédigée sur une base où deux changements en vol
(75-2, 77-1a) n'étaient pas encore entrés. Deux MEDIUM de sa P6 en viennent.

### 4.7 La règle des cas rares, née le 2026-12-04

- **La règle.** Décision de Guy du 2026-12-04, vers 12:00, écrite au `CLAUDE.md` § *Les cas rares s'écrivent, ils ne
  se codent pas*. Un cas rare qui ne fausse ni les comptes ni les données s'écrit au manuel ou en angle mort assumé ;
  au premier recyclage, on propose la variante la plus simple.
- **Effet observé, le jour même.**
  - La 79-2a P4 règle son MEDIUM en retirant les tests d'horloge.
  - La 79-2b P4 et P5 retiennent la variante simple, puis la boucle se clôt en P6 (0 MEDIUM) et P7 (ciblée).
  - Avant la règle, la même famille de défauts prenait trois à quatre passes de plus et une décision de Guy à chaque
    fois.
- **Limite.** Une seule journée de recul, sur deux fiches. La règle se juge à la prochaine release : nombre de
  recyclages, passes par fiche, cas rares écrits au manuel plutôt que codés.
- **Point de vigilance.** « Ce qui protège les données se code toujours. » La frontière doit rester visible dans les
  fiches. Chaque angle mort assumé dit pourquoi il ne fausse ni les comptes ni les données, pour qu'une revue puisse le
  contester.

### 4.8 La station saturée

- Le 2026-12-03 à 14:10, l'E2E local de la 75-1 est tombé : 104 échecs hors KF-029, par épuisement du pool de
  connexions.
- La seconde place de la station était ouverte, plusieurs agents tournaient et MariaDB était partagé.
- Le parcours « trois lignes » de la 75-4 avait déjà rougi trois fois sur cinq sous la charge.
- Dans les deux cas, idefix a tranché : vert.
- La file d'idefix portait aussi des runs de la 0.24.0 (76-5, 70-1a) pendant que les stories de la release
  attendaient. Guy a approuvé leur retrait au cas par cas (Q1 du 03, 11:00).

---

## 5. Décomptes au tag

**Méthode.** Les décomptes sont reconstitués depuis `createdAt` et `closedAt` de toutes les issues (sans les PR),
extraites le 2026-12-04 après le tag. Les bugs suivent la règle du `CLAUDE.md` (`bug` ou `known-failure`).

**Réserve.** Les étiquettes sont celles d'aujourd'hui : un réétiquetage entre les deux tags n'est pas reconstitué.

| | Tag v0.23.0, à l'instant du tag (15:14Z) | v0.23.0, fermetures de sa PR faites (15:30Z) | Juste avant la fusion de la PR #1863 (13:21Z) | **Tag v0.23.1 (13:22Z)** |
|---|---|---|---|---|
| Issues ouvertes | 812 | 791 | 786 | **764** |
| Bugs (`bug` ou `known-failure`) | 303 | 283 | 294 | **276** |
| P1 | 1 | 1 | 1 | **1** (#401) |
| P2 | 73 | 73 | — | **70** |
| P3 | 338 | 337 | — | **330** |
| P4 | 376 | 356 | — | **339** |
| Sans priorité | 24 | 24 | — | **24** (enhancement, technical-debt, triage ; aucun bug) |

**Bugs par priorité au tag :** P1 1, P2 24, P3 119, P4 132. Au tag précédent : 1, 26, 123, 133.

**Écart avec le tag précédent.** La base retenue est 791 issues et 283 bugs, celle de la PR #1863, une fois les
fermetures de la v0.23.0 faites.

- **Issues ouvertes : 791 → 764, soit −27.** L'objectif « moins qu'au tag précédent » est atteint. Les flux se
  recoupent : 791 − 49 + 22 = 764.
  - 49 fermetures d'issues anciennes : 27 le 2026-12-03 vers 07 h (UTC), soit les 26 fermetures proposées par le
    contributeur et #1726, puis 22 par la PR #1863.
  - 22 issues ouvertes entre les deux tags, aucune refermée avant le tag.
- **Bugs : 283 → 276, soit −7.** Le premier engagement de l'epic est tenu.
- **La donnée à vérifier, « 283 → 294 », est juste à l'instant où elle a été écrite**, avant la fusion de la PR.
  Entre les deux tags, 13 bugs ont été ouverts et 2 seulement fermés avant la PR, ce qui donne 294. La PR en ferme
  18, ce qui ramène le compte à 276.
- **La montée vient surtout de nos propres revues.**
  - **Dix bugs viennent de nos revues et validations.** Ils ont été tracés en issues selon « on trace toujours » :
    - #1839 et #1842, de la 77-1a ;
    - #1840, de la 76-3 ;
    - #1844, de la 75-1 ;
    - #1845, de la 77-1a ;
    - #1848 et #1849, du tri et de la validation de la 78-3 ;
    - #1854, de la 70-1c ;
    - #1856 et #1860, de la revue d'intégration.
  - #1843, le schéma pain.001, a été retenu par Guy le 2026-12-02.
  - #1850 et #1851 viennent du contributeur.
  - Aucun ne naît d'une régression de la release.
- **P1 : #401 reste ouvert.** Les frais de rappel ne sont pas comptabilisés. Le deuxième engagement le veut « traité
  en priorité dans la release suivante ». Il ne pouvait pas entrer dans une release `c`, puisque la correction
  change un comportement. Il est rangé au milestone **v0.24.0** (release `b`), avec les 67-1a et 67-1b, dont la revue
  est close et qui n'attendent que leur gate. **Il est nommé ici, avec cette raison, comme le veut le `CLAUDE.md`.**
- **Migrations : 99 → 99.**

---

## 6. Leçons

1. **Une attente sans mécanisme de réveil est une attente perdue.** La règle existe ; elle a été violée deux fois en
   quinze jours, et chaque fois la nuit. Elle doit devenir un outil.
2. **Une revue de fusion en lecture ne remplace pas l'exécution des specs de l'epic sur l'arbre fusionné.** La
   lecture voit les règles, l'exécution voit les sélecteurs.
3. **Le statut d'une story se lit au code, non à la fiche.** « Boucle close » doit dire laquelle : validation ou
   revue de code.
4. **Un tri qui ouvre un epic lit d'abord les kickoffs des epics réservés.** Le contributeur travaille en parallèle,
   souvent la nuit.
5. **Les fiches qui recyclent ne convergent pas par des passes de plus**, mais par une simplification décidée. La
   règle des cas rares le dit désormais ; il faut la proposer dès le premier recyclage, non au troisième.
6. **Une fiche se valide contre le code qui sortira.** Si un epic en vol change ce code, on attend sa fusion ou l'on
   valide sur la branche d'intégration.
7. **Les petites stories d'une issue convergent vite** : 3 passes de validation, 2 de revue. La règle « une issue par
   story » (décision du 2026-12-02) se confirme.

---

## 7. Actions

| # | Action | Propriétaire | Échéance |
|---|---|---|---|
| A1 | Toute attente sur un travail de fond se fait par un mécanisme sans expiration : une boucle `until` sur un fichier `*.done` posé par le run d'idefix, réarmée à chaque reprise de session. Aucun tour ne se termine avec un gate en cours sans attente armée et vérifiée. L'outil durable (notification depuis idefix, ou jobwarden) est proposé à Guy (Q4). | Orchestrateur ; outil : Guy | dès la release suivante |
| A2 | Ajouter au déroulé d'intégration, à la coupure puis au lancement de l'intégration : `gh pr list --state open --base main` et la liste des PR annoncées par le contributeur. Chaque PR annoncée entre dans la liste des attentes. | Orchestrateur | release suivante |
| A3 | Horodater chaque entrée du journal par `date +%H:%M` au moment de l'écrire, jamais de tête. Les estimations de file s'écrivent en fourchette, avec leur base (nombre de runs, durée mesurée d'un run). | Orchestrateur | immédiat |
| A4 | Avant de lancer le gate d'une story, contrôler que `git diff --stat main...<branche> -- ':!_bmad-output'` n'est pas vide et que le statut est `review`. | Orchestrateur | immédiat |
| A5 | À chaque reprise de `main` dans un epic, faire tourner les specs E2E des stories de l'epic sur l'arbre fusionné, en plus de la revue de la fusion. | Orchestrateur | immédiat |
| A6 | Avant d'ouvrir un epic de corrections, croiser ses issues avec les kickoffs des epics réservés (champ *Epic* du projet, fichiers d'epic) et annoncer la liste à l'agent du contributeur **avant** les fiches. | Orchestrateur | immédiat |
| A7 | À la clôture de chaque boucle, le Change Log nomme la passe de clôture et son décompte. Une boucle close sur un MEDIUM corrigé reçoit sa passe ciblée. À rattraper : 73-1b (P2 absente de la fiche), 75-1 et 76-3 (passe de clôture non consignée). Ce sont des corrections de fiche ; on ne relance pas les revues. | Orchestrateur | à la prochaine fiche touchée |
| A8 | Le prompt de chaque passe nomme le modèle de la passe précédente, pour que l'alternance se contrôle avant le lancement (fautes : 77-1a, 77-1b, 79-2b). | Orchestrateur | immédiat |
| A9 | Proposer la variante simple **dès le premier recyclage**, selon la règle des cas rares ; mesurer à la prochaine rétrospective le nombre de passes par fiche et de recyclages. | Orchestrateur | prochaine rétrospective |
| A10 | Reprendre la 70-1b-2 sur `main` à jour (v0.23.1), réaligner la fiche sur le code réel, puis lancer une boucle neuve, comme décidé le 03. | Orchestrateur | Epic 70 |
| A11 | #401 (P1) : jouer les gates des 67-1a et 67-1b dès que la file d'idefix le permet ; release `b` v0.24.0. | Orchestrateur ; release : Guy | release suivante |
| A12 | Trancher les questions du § 8. | Guy | page de décision d'après-release |

---

## 8. Questions au Project Lead

**Q1. Clôture d'une boucle sur un MEDIUM de texte corrigé et vérifié par grep, sans passe de plus.**

- C'est arrivé trois fois : 75-4, 76-4 et la revue d'intégration.
- Le `CLAUDE.md` l'interdit : un MEDIUM corrigé appelle une passe de plus, même hors production.
- *Recommandation* : **garder la règle telle quelle**. Une passe ciblée Haiku sur un commit de texte coûte quelques
  minutes. L'orchestrateur l'applique (A7) plutôt que de l'assouplir.

**Q2. Les neuf passes de revue de la 77-1a.**

- L'annexe par version, née de votre décision du 2026-12-03, ouvre-t-elle une boucle neuve, ou la boucle a-t-elle
  dépassé le plafond de huit ?
- *Recommandation* : admettre qu'un **contenu neuf, décidé par vous, ouvre une boucle neuve**, à condition que le
  Change Log le déclare comme tel au moment où il s'ouvre. En l'absence de déclaration, la boucle de la 77-1a compte
  comme un dépassement, consigné, sans autre conséquence : le chapitre est publié et la revue d'intégration l'a relu.

**Q3. Sauter le gate d'epic : règle générale ou exception ?**

- *Recommandation* : en faire une règle. Un epic prêt dans les 48 heures avant la coupure saute son gate d'epic, si
  les specs E2E de ses stories ont tourné sur l'arbre fusionné après la dernière reprise de `main` (A5). Le gate de la
  release reste obligatoire.

**Q4. Un outil de réveil qui n'expire pas.**

- Faut-il qu'idefix signale lui-même la fin d'un run (fichier `*.done` lu par une attente sans plafond, ou courriel) ?
  Faut-il attendre jobwarden ?
- *Recommandation* : la solution simple tout de suite, un fichier `*.done` et une boucle `until` sans plafond,
  réarmée à chaque session. Jobwarden viendra plus tard. Deux nuits perdues en quinze jours justifient de ne pas
  attendre.

**Q5. Priorité de la file d'idefix.**

- Votre accord du 2026-12-03 (11:00) vaut pour la journée.
- *Recommandation* : l'écrire comme règle. Les runs de la release la plus proche passent d'abord, et un run d'une
  release ultérieure se retire de la file sans nouvel accord quand il retarde une coupure.

**Q6. Le tri d'un epic de corrections et les epics réservés.**

- *Recommandation* : écrire au `CLAUDE.md` qu'un tri lit les kickoffs des epics réservés et soumet sa liste à l'agent
  du contributeur avant la rédaction des fiches (A6).

**Q7. Validation d'une fiche dont le code change dans un epic en vol (70-1b-2).**

- *Recommandation* : une fiche qui dépend d'un code modifié par un epic non encore dans `main` se valide **après**
  l'entrée de cet epic dans `main`, ou sur la branche de release. Sinon, elle attend.

---

## 9. Ce qui suit

- **Release suivante, v0.24.0 (`b`)** : #401 (Epic 67 : 67-1a, 67-1b) et 76-5 (#826).
- **Epic 70** : 70-1a fusionnée ; 70-1c en gate ; 70-1b-1 et 70-1b-2 à reprendre.
- **Epic 79** : 79-1, 79-2a et 79-2b `ready-for-dev`.
- **Epic 77** : 77-1b, 77-1c, puis la story 77-0 (un fichier par chapitre), approuvée pour après la release.
- **Epic 74 du contributeur** : en revue, release `b`.
- **Stories sorties** : 78-2, 78-4 (à découper en quatre après la 74-5) et 78-5 (78-5a et 78-5b).
- **73-2a (#1125, KF-060)** : la campagne sous 2027 doit tourner **avant le 2026-12-31**.
