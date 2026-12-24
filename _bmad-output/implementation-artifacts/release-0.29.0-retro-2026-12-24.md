# Rétrospective de la release v0.29.0

**Date : 2026-12-24, le jour du tag.** Rétrospective tenue en autonomie, selon le workflow `bmad-retrospective`, sans interaction : rien n'y
est décidé à la place de Guy ; ce qui lui revient est au § 9, avec une recommandation pour chaque point. Les actions A1 à A12 (0.23.1) et
B1 à B9 (0.24.0) ne sont pas répétées ; celles de ce document se numérotent C1 à C8. Document interne : les epics s'y nomment.

**Périmètre.** De `v0.28.0` (tag du 2026-12-21 00:36 +01:00) à `v0.29.0` (tag du 2026-12-24 11:51 +01:00, squash `3d809959e` de la PR de
release #2213, ouverte à 00:36 et fusionnée à 11:51). Elle couvre :

- l'**Epic 111** (corrections de bugs, dix stories, sans migration) ;
- l'**Epic 112** (nettoyage, six stories, sans migration) ;
- l'**Epic 113** (sécurité) : 113-1, 113-2, 113-4, 113-5 livrées ; 113-3 (#958) et 113-6 partent en v0.29.1 (décision de Guy du 2026-12-22) ;
- l'**Epic 85** (TVA, PR #2208 d'un contributeur) : seulement ce que son **intégration** a appris, non son développement.

Release `b` : **deux migrations** non breaking (`20261216000001_vat_documents`, `20261217000001_invoice_reverse_charge` ; 110 → 112 fichiers `.sql`,
recompté au tag par `git ls-tree`), `kesh_version_min_required` inchangé à 0.17.6, et **une rupture du contrat de l'API** annoncée ⚠️
(113-2 : le jeton de renouvellement ne sort plus que par le cookie). Diff `v0.28.0..v0.29.0` : 819 fichiers, +82 491 / −5 119.

**Sources.** Fiches et Change Logs des 111-1 à 111-10, 112-1 à 112-5b, 113-1, 113-2, 113-4, 113-5 ; `sprint-status.yaml` (parseur YAML, comparé
entre `v0.28.0` et `main`) ; fichiers d'epic 111, 112, 113 ; bilan court `release-0.29.0-bilan-2026-12-24.md` (branche de l'après-release) ;
`kesh-gate-logs/rel0290/` (`revue-integration.md`, `resolution-2208.md`, `issues-fermees.md`, `revue-issues-apres-release.md`, les quatre revues ciblées,
`changelog-brouillon.md`) ; `gh` en lecture seule (PR #2213, milestone v0.29.0, issues citées).

**Limites.** Les passes de revue sont lues aux **lignes de Change Log** des fiches, pas aux rapports bruts. Les rapports des revues de code de
l'Epic 113 sous `kesh-gate-logs/e113/` ne sont pas relus ici. Le développement de l'Epic 85 n'est pas relu (l'epic n'est pas interne).
Aucun détail de faille n'est écrit au-delà de ce que disent les issues publiques #2070, #2072, #790, #1383 et #958.

⛔ Aucune donnée des livres de Guy ni adresse d'installation n'est écrite ici : le dépôt est public.

---

## 1. Ce qui a été livré

**36 stories `done` de plus qu'à la v0.28.0** (707 → 743, parseur YAML sur `sprint-status.yaml`) : 16 de l'Epic 85, 10 de l'Epic 111, 6 de l'Epic 112,
4 de l'Epic 113. Les Epics 111, 112 et 113 sont `ready-for-release` ; l'Epic 85 aussi (gates de fin d'epic verts le 2026-12-20 sur `0fd2a4ada`,
côté contributeur).

| Bloc | Contenu | Remarque |
|---|---|---|
| Epic 111 | 111-1 plafonds de la facture fournisseur (#825) ; 111-2 trace du compte parent devenu non imputable (#1432) ; 111-3 enquête sur « pool timed out » des E2E (#1666) ; 111-4 et 111-5 écrans masqués au rôle Consultation (#2180, #2182) ; 111-6 sauvegarde automatique à champ vide (#1813) ; 111-7 arrondi du total de ligne (#1443) ; 111-8 part de frais de rappel par règlement (#1826) ; 111-9 carte de crédit sur facture client (#1033) ; 111-10 solde (#2198 ; #2199 et #2200 tracées) | la 111-3 se clôt en **sortie B** : cause non établie, veille laissée en place, #1666 reste ouverte |
| Epic 112 | manuels et site, documentation et gardes, tests Rust, tests E2E et recette, frontend (textes, factures, accessibilité) | la 112-5 d'origine a été scindée en 5a et 5b par la règle de splitting (quatre modules, puis trois) |
| Epic 113 | 113-1 étapes de l'assistant réservées à l'Administrateur (#2072) ; 113-2 jeton de renouvellement par cookie seul (#2070, ⚠️ contrat) ; 113-4 zip 9 (#790) ; 113-5 jsonwebtoken 12 (#1383) | #958 (113-3) et 113-6 en v0.29.1 ; pas de story de solde proposée au kickoff (Q3) |
| Epic 85 (PR #2208) | codes TVA sur factures, avoirs, factures fournisseur, articles ; autoliquidation ; numéro de TVA du contact | seconde migration (`invoice_reverse_charge`) ; #396, #525, #1198 |

**Issues du milestone v0.29.0** (lecture du 2026-12-24) : 77 au total, **68 fermées**, 9 ouvertes (#2103, #2092, #2062, #2053, #1907, #1828, #1126,
#471, #459). Elles se répartissent, parmi les fermées, en 4 P1, 8 P2, 27 P3, 29 P4, dont **30 bugs**. Le tri d'avant la PR comptait 70 issues :
68 fermées, 2 partielles (#1126 et #2053), 0 non traitée ; la PR en a fermé 64, les quatre issues de sécurité se fermant à la main après la mise à jour du NAS.

**Chronologie du jour du tag (heure locale).**

| Heure | Jalon |
|---|---|
| 00:36 | PR de release #2213 ouverte (tête après gates `rel0290-final` et `rel0290-ci2`) |
| 11:51 | squash `3d809959e` fusionné et tag posé ; image publiée par `release.yml`, `/health` 0.29.0 |
| ensuite | mise à jour des deux installations de production par Guy (sauvegarde complète d'abord) |
| 12:14 à 12:17 | fermeture à la main de #2072, #2070, #790, #1383 (relue par `gh` : les quatre `CLOSED`) |

---

## 2. Le chiffre de chaque boucle de revue

Notation C/H/M/L ; « ciblée » = passe ciblée. Chiffres lus aux Change Logs des fiches ; la validation est celle de la fiche, la revue celle du code.

| Story | Validation de la fiche | Revue de code |
|---|---|---|
| 111-1 | P1 Opus 0/1/2/2 (HIGH : l'arithmétique des plafonds de la facture fournisseur) → P2 Sonnet 0/0/1/5 (**premier recyclage**, variante simple soumise à Guy, confirmée le 2026-12-21) → P3 ciblée Haiku 0/0/2/2 | P1 Opus 0/0/1/7 → P2 Sonnet 0/0/0/2 → P3 ciblée Haiku 0/0/0/1 |
| 111-2 | P1 Opus remédiée → P2 Sonnet sans finding | P1 Sonnet 0/0/0/3 → P2 ciblée Haiku 0/0/0/2 |
| 111-3 | P1 Opus remédiée → P2 Sonnet sans finding | P1 Opus 0/0/4/5 → P2 Sonnet 0/0/2/4 → P3 ciblée Haiku 0/0/1/3 (**recyclage** : le MEDIUM naît du correctif de la P2, variante simple sans code) |
| 111-4, 111-5, 111-6, 111-9 | P1 Opus → P2 Sonnet → P3 ciblée Haiku → P4 ciblée Sonnet 0/0/0/1 à 0/0/0/3 | 111-4 : P1 Opus 0/0/0/6 ; 111-5 : P1 0/0/0/3 ; 111-6 : P1 0/0/1/4 ; 111-9 : P1 0/0/2/6, P2 0/0/1/3, P3 ciblée 0/0/0/2 |
| 111-7, 111-8 | P1 Opus → P2 Sonnet sans finding | 111-7 : P1 Sonnet 0/0/0/3 ; 111-8 : P1 Opus 0/0/2/4, P2 ciblée Sonnet 0/0/0/1 |
| 111-10 | boucle 1 (P1 Opus 0/0/2/7, P2 Sonnet 0/0/3/4) ; **décisions de Guy du 2026-12-23 = contenu neuf, boucle 2** : P1 Opus 0/0/1/9 → P2 Sonnet 0/0/1/4 → P3 Opus 0/0/1/4 (premier recyclage, variante A retenue par Guy) → P4 ciblée Haiku 0/0/0/0 | P1 Opus 0/0/1/6 → P2 ciblée Haiku 0/0/0/0 |
| 112-1 | quatre passes dont P4 ciblée Sonnet 0/0/0/2 ; premier recyclage après la P2, variante simple confirmée par Guy | P1 Opus 0/0/1/7 → P2 Sonnet 0/0/0/5 → P3 ciblée Haiku 0/0/0/2 |
| 112-2 à 112-5b | P1 Opus → P2 Sonnet → P3 ciblée Haiku, sans finding au-dessus de LOW à la fin | 112-2 : 0/0/2/8 puis 0/0/0/2 ; 112-3 : 0/0/4/4 puis 0/0/0/2 ; 112-4 : 0/0/1/7 puis 0/0/0/1 ; 112-5a : 0/0/1/4 puis 0/0/0/2 ; 112-5b : 0/0/2/2 puis 0/0/0/0 |
| 113-1 | P1 Opus 0/1/3/4 → P2 Sonnet 0/0/1/3 → P3 Opus 0/0/0/2 → P4 ciblée Sonnet 0/0/0/2 | P1 Sonnet 0/0/0/2 → P2 ciblée Haiku 0/0/0/2 |
| 113-2 | P1 à P3 (P3 ciblée Haiku 0/0/0/4) | P1 Sonnet 0/0/0/3 |
| 113-4 | P1 Opus 0/2/3/3 → P2 Sonnet 0/0/3/6 → P3 Opus 0/0/1/4 → P4 ciblée Sonnet 0/0/0/1 | P1 Opus 0/0/1/5 → P2 Sonnet 0/0/0/3 (LOW de texte) |
| 113-5 | P1 0/0/3/3 → P2 0/0/0/6 → P3 ciblée Haiku 0/0/0/2 (Opus, Sonnet, Haiku) | P1 Sonnet 0/0/0/2, boucle close sur une passe sans finding au-dessus de LOW |

**Ce que disent ces chiffres.**

- **Aucun CRITICAL ni HIGH aux lignes de revue de code lues** pour les vingt stories des Epics 111, 112 et 113. Les trois HIGH sont des validations de fiche
  (111-1 P1, 113-1 P1, 113-4 P1 avec deux HIGH), c'est-à-dire du papier avant le code : même forme qu'à la 0.24.0.
- **Quatre recyclages déclarés, quatre fois la variante simple** : 111-1 et 112-1 (Guy, 2026-12-21), 111-3 (orchestrateur, sans code : l'outil ne touche
  ni comptes ni données), 111-10 (Guy, 2026-12-23). La règle du premier recyclage est appliquée ; aucune fiche n'a atteint le plafond de huit passes.
- **La boucle neuve de la 111-10 est déclarée** : les décisions de Guy du 2026-12-23 (avis sous le champ, Q2, Q3) sont un contenu neuf ; la boucle 2
  repart à P1. La fiche note que cette boucle 2 a été elle-même dépassée par une décision du même jour (avis générique, sans `$field`).
- **La règle d'alternance des modèles est tenue** sur tout ce qui est relu : Opus puis Sonnet pour les passes complètes, Haiku seulement en ciblée ; deux ciblées de suite
  changent de modèle (111-5, 111-6, 111-9, 112-1, 113-1, 113-4).
- **La revue relève surtout du texte et des tests** : dans les lignes de revue de code lues, les MEDIUM portent sur des tests qui ne prouvaient pas (une mutation à jouer,
  un témoin à ajouter) et sur des phrases du manuel ou du guide de l'API, rarement sur la production.

---

## 3. Ce que l'intégration de l'Epic 85 a appris

La PR #2208 d'un contributeur (un commit, partie de l'ancien `main`) est entrée dans `release/2026-12-23` **après** les Epics 111, 112 et 113 déjà fusionnés
(`b95c7e20e`). Fusion `--no-ff` : **37 fichiers en conflit**, tous résolus, plus **25 fichiers modifiés hors conflit** pour que l'ensemble compile et que ses
tests passent. Rapport de résolution : `kesh-gate-logs/rel0290/resolution-2208.md`.

1. **La nature des conflits est la même qu'à la 0.24.0 : mécanique, sauf là où deux intentions se rencontrent.** Compteurs d'i18n, blocs de
   `sprint-status.yaml`, numéros de règles du manuel (marqueurs `% R` renumérotés), « 112 migrations » : se règlent en comptant depuis la source. Les décisions
   de fond sont dix « À ARBITRER » écrits au rapport, dont cinq règles (a à e) tranchées par Guy le 2026-12-23.
2. **L'interaction a été trouvée par un test de bornes, au gate de la release, non par un conflit de texte.** La 111-1 testait qu'un taux de TVA à 100 %
   est accepté ; l'Epic 85 refuse désormais, par la liste des taux datés, tout taux hors vigueur. Le test `the_vat_rate_bounds_are_zero_to_one_hundred` a rougi au
   premier gate-ci (arrêté à ce premier binaire rouge) ; corrigé en `7ccd27512`. Ce sont deux epics qui changent la même règle dans deux fichiers : le cas que
   la règle « revue du code d'intégration » nomme.
3. **Un défaut préexistant à la fusion a été trouvé** : un `.expect` sur la clé de test de `reconciliation_carte_credit_e2e` (jsonwebtoken 12 de l'Epic 113 contre
   un test de la 111-9). Il est né de la rencontre de deux epics internes, non de la PR du contributeur.
4. **La revue du code d'intégration** (`revue-integration.md`, tête `7ccd27512`) : aucun CRITICAL, aucun HIGH ; **un MEDIUM** (F1 : le manuel de l'utilisateur
   nommait encore « l'Epic 85 », texte et PDF, passé sous le grep à cause du tilde LaTeX `Epic~85`) et **quatre LOW** (F2 : « valeurs limites acceptées » pour un taux
   de 100 % désormais refusé ; F3 : plafond de 10^14 jugé sur un brut conservateur que ni le manuel ni le guide ne disent ; F4 : `declaredBaseAmount` sans plafond
   propre, ouverte en #2212 ; F5 : un `expect` inatteignable sur le chemin de lecture du MCP, laissé). Remédiation relue par **quatre revues ciblées** (Haiku puis Sonnet),
   la dernière sans finding au-dessus de LOW.
5. **Un contributeur écrit « Epic N » dans les documents de l'utilisateur** : 43 lignes du guide de l'API, le titre « Passer à la release de l'Epic 85 » du manuel
   d'administration, une phrase du manuel utilisateur. Le remplacement par « v0.29.0 » s'est fait à la release, quand le numéro était sûr ; un grep sur `Epic 85` a
   raté la forme `Epic~85`. La règle « les documents de l'utilisateur ne nomment que des numéros de release » n'a de garde que pour quelques formes (C3).

---

## 4. Gates et rattrapages

Gate unique de la release sur la tête réelle, après toutes les fusions (voie ordinaire, **non** la voie rapide : chaque story avait son gate complet vert à sa clôture ; les
gates d'epic ont été couverts par celui de la release, les clôtures tombant dans les 48 h de la coupure).

| Run | Tête | Résultat |
|---|---|---|
| `rel0290-final` | `e4545498d` | recette de montée depuis l'image 0.28.0 jouée ; front vert ; **E2E 884 passés, 8 échecs : les sept de la KF-029 plus `contact-form-layout:112`** ; gate-ci arrêté au premier rouge |
| `rel0290-ci2` | `7ccd27512` | gate-ci complet : **9 947 passés, 0 échec** ; les commits suivants ne touchent que manuel, guide de l'API et PDF (`textes_coherents` 77/77) |

**Les deux rouges ont été expliqués avant d'être corrigés**, chacun au code :
- `contact-form-layout` AC2 : deux `boundingBox()` lus pendant le défilement en douceur du panneau ; le défaut **préexistait sur la tête de #2208** ; lecture en un seul `evaluate` (`da078d56a`), spec rejouée 7/7 ;
- `the_vat_rate_bounds…` : voir § 3.2.

**Ce qui a coûté.**

1. **Deux hypothèses fausses** sur le test E2E (les polices, puis un premier correctif) avant la vraie cause (le défilement en douceur) : action C1.
2. **Un gate-ci de plus** : il s'arrête au premier binaire rouge, et le rouge d'interaction n'est apparu qu'au gate de la release (action C2).
3. **Des phrases de manuel trop larges** écrites par l'orchestrateur en remédiant à la revue d'intégration, reprises après une passe ciblée (action C3).
4. **Les E2E de l'idefix se sont effondrés plus d'une fois en cours de semaine** : la 112-5a a vu 745 passés et une centaine d'échecs sur 75 « pool timed out »
   (22:23 à 22:53 UTC), la 112-5b cinq échecs de plus pendant la compilation d'une autre exécution ; chaque fois l'E2E s'est rejoué. La 111-3 est la story née de ce
   symptôme : **cause non établie** (sortie B), veille en place, #1666 ouverte, et plus aucun « pool timed out » aux runs d'après la 112-5b (113-1 : « 0 pool timed out »).
   Le coût est du temps de file, non un défaut livré ; la cause reste à trouver (Q3).
5. **Le gate de la 111-10 et de la 113-1 ont rougi sur la seule garde `textes_coherents`** (R1887 ; G6) : une phrase de manuel contre la garde, corrigée en texte seul ; il a fallu un
   second gate-ci (`111-10-ci`, `113-1-ci`) pour chacune. Le gate ciblé de ces deux stories ne l'avait pas lancée.

---

## 5. Ce qui a marché

- **Tous les rouges du gate de la release ont été expliqués avant d'être corrigés** (action 1 du bilan de la 0.28.0 : comparer le message d'erreur, pas seulement le nom du test).
- **La revue du code d'intégration a trouvé ce que les gates ne voient pas** : des phrases du manuel qui ne disaient plus exactement le code après la fusion, et un « Epic » dans un PDF.
- **Le premier recyclage a été traité par la variante simple à chaque fois** (§ 2) : la 111-1 et la 112-1 ont convergé en une passe ciblée après la décision de Guy.
- **Le canal avec l'agent du contributeur a servi au diagnostic** : le défaut E2E existait sur la tête de sa PR ; l'échange a confirmé la mesure à retenir.
- **Quatre P1 de sécurité corrigés et publiés dans la release, sans migration de leur fait** : la deuxième migration est celle de l'Epic 85. Les quatre issues se ferment le même jour, après la mise à jour.
- **Les stories de l'Epic 113 sont restées étroites** (une issue par story) ; la 113-3 a été détachée proprement au lieu de ralentir la coupure.
- **Les LOW se sont corrigés dans la story** (lot unique, passe ciblée) ; les angles morts assumés sont écrits aux fiches avec leur raison.

---

## 6. Décomptes au tag

**Méthode.** Les valeurs au tag viennent de la lecture du 2026-12-24 vers 12 h, avec les commandes de `CLAUDE.md` § *Priorités des défauts* (toutes les issues ouvertes visibles par l'API) ;
les flux se recomptent depuis le milestone v0.29.0 et les dates de création. Relu en fin de séance : 794 ouvertes, 261 bugs, 1 P1 (#958), soit les valeurs du tag moins les quatre fermetures de sécurité après la mise à jour.

| | Tag v0.28.0 | **Tag v0.29.0** | Après les quatre fermetures du jour |
|---|---|---|---|
| Issues ouvertes | 850 | **798** | 794 |
| Bugs (`bug` ou `known-failure`) | 283 | **263** | 261 |
| P1 | — (2 au kickoff de l'Epic 111, avant le reclassement de la sécurité en P1 du 2026-12-21) | **5** | 1 (#958) |
| P2 / P3 / P4 | — | 54 / 354 / 325 | — |

**Écart.**
- **Issues ouvertes : 850 → 798, soit −52** : 850 + 12 ouvertes entre les deux tags − 64 fermées par la PR = 798. Les 12 sont #2198 à #2203, #2205 à #2207 et #2210 à #2212 (dette de l'Epic 111, revues, intégration) ; huit de ces douze sont des bugs.
- **Bugs : 283 → 263, soit −20** : 283 + 8 − 28 = 263 (28 des 64 fermées sont des bugs). Avec les deux bugs fermés ensuite : 261.
- **Migrations : 110 → 112.**
- Objectifs des fichiers d'epic : **111** : neuf issues fermées dont huit bugs ; **112** : 56 fermées. La liste de fermeture compte 11 numéros pour l'Epic 111 (dont #2199 et #2200, tracées, non fermées) et 53 pour l'Epic 112 (dont #1126, partielle) :
  l'objectif de l'Epic 112 est **proche mais probablement non atteint à lui seul** ; le recompte exact par epic n'est pas fait ici (Q4). Le chiffre qui engage est celui du tag.

**Les décomptes du kickoff** (898 ouvertes et 316 bugs le 2026-12-20) précèdent les fermetures de la 0.28.0 : ils ne se comparent pas au tag sans cette réserve.

---

## 7. Les trois engagements de l'epic

1. **Le nombre de bugs baisse : tenu.** 283 → 263 (−20), puis 261 ; 28 bugs fermés par la PR contre 8 ouverts entre les tags. Aucune issue fermée au jugé : les fermetures portent preuve (`issues-fermees.md`, avec les réserves nommées : #2058 fermée sur preuve d'archive du serveur d'exécution, #1502 et #1503 outils hors dépôt).
2. **Tout P1 ouvert est traité en priorité dans la release suivante : tenu pour quatre sur cinq, un nommé avec sa raison.**
   - Traités et fermés : #2070 et #2072 (ouverts le 2026-12-12), #790 (ouvert depuis le 2026-10-27), #1383 (depuis le 2026-11-19, reclassée P1 par décision de Guy).
   - **Reste #958** (changement de mot de passe et vol de jeton : angles non couverts, depuis le 2026-11-07), milestone v0.29.1. Raison : la 113-3 suit la 113-2 (même zone d'authentification, rupture de contrat), sa fiche a été réécrite après validation (boucle neuve), elle peut se scinder ; Guy a décidé le 2026-12-22 de la livrer dans la release dédiée qui suit, ce que la règle permet (« quitte à une release dédiée »).
   - **Réserve** : la décision du 2026-12-21 (toute faille de sécurité est P1) a fait passer le nombre de P1 de 2 (kickoff de l'Epic 111) à 5 ; la release les a tenus, mais l'ordre « tous les P1 qu'on peut tenir » a laissé un P1 de 47 jours.
3. **Une fonctionnalité nouvelle si possible : tenu, par le contributeur.** L'Epic 85 (codes TVA sur les documents, autoliquidation). Les trois epics internes sont des corrections, un nettoyage et de la sécurité : aucune fonctionnalité neuve de leur fait, conformément à « la baisse des défauts reste prioritaire ».

---

## 8. Suivi des actions précédentes

| Origine | Action | État |
|---|---|---|
| B1 (0.24.0) | écrire la voie rapide au `CLAUDE.md` | **faite** : § *Cadence*, six conditions. La 0.29.0 ne l'a pas empruntée. |
| B2 (0.24.0) | date de la release = jour du tag | **tenue** : CHANGELOG daté du 2026-12-24, jour du tag (contrôle de la PR). |
| B5 (0.24.0) | la recette sans crochet n'est pas un vert | **non vérifiée ici** : la recette de montée de la 0.29.0 est jouée (journal du gate) ; `scripts/recette-montee.sh` écrit encore « crochet : NON JOUÉ » sans code non nul propre, non relu. À contrôler (C7). |
| 0.28.0, 1 | comparer le message, non le nom du test, avant de dire qu'un échec est connu | **tenue** : deux rouges expliqués au code avant correction. |
| 0.28.0, 2 | tenir le registre du courrier à chaque relève | **non vérifiable ici** (hors dépôt). |
| 0.28.0, 3 | KF-076 (#2195) corrigée en Epic 112 ou story de nettoyage | **tenue** (fermée le 2026-12-24, Q5) ; avant vérification : : la fiche 112-4 dit KF-076 prouvée corrigée (retard `page.route`, 10 rouges avant, 30/30 après) mais #2195 est **encore ouverte**, absente de la liste de fermeture et sans milestone (C6, Q5). |
| B3, B4, B6 à B9 (0.24.0) | consignes de méthode (API REST pour la base d'une PR, surveillance testée, voies d'idefix, rapport d'intégration, recette visuelle, manuel d'administration) | **non relues** : aucune n'a été citée dans les sources de la 0.29.0 ; le rapport d'intégration de #2208 existe (`resolution-2208.md`), ce qui tient B7. |

---

## 9. Actions

| # | Action | Propriétaire | Échéance |
|---|---|---|---|
| C1 | Dans les specs E2E, **lire les boîtes d'un panneau qui défile en un seul `evaluate`** (motif `boitesEnsemble`) ; balayer les autres specs à plusieurs `boundingBox()`. | Orchestrateur | prochaine story E2E |
| C2 | **Rejouer à l'intégration les tests de bornes d'un epic contre les contrôles neufs de l'autre**, avant le gate complet, quand deux epics touchent la même pièce (taux, plafonds, bornes). | Orchestrateur | prochaine intégration |
| C3 | **Contrôler « Epic N » dans les documents de l'utilisateur sous toutes ses formes**, y compris `Epic~N` de LaTeX, `docs/api-external.md`, manuels, README, site : étendre la garde (`textes_coherents`) à la forme `Epic(~| )[0-9]`, et **écrire une remédiation au plus près du code**, portée et sens de l'écart compris, avant la passe ciblée. | Orchestrateur | prochaine release |
| C4 | **Ajouter `textes_coherents` au gate rapide d'une story qui touche le manuel ou le guide de l'API** (deux gates-ci de plus à la 111-10 et à la 113-1 pour une phrase). | Orchestrateur | avec la prochaine story de texte |
| C5 | **Tenir le bornage de la veille E2E** : #1666 reste ouverte, sa veille en place ; à la prochaine cascade « pool timed out », relever `processlist` et le journal du pool au moment même, et rouvrir la 111-3. | Orchestrateur | à la prochaine cascade |
| C6 | **Vérifier #2195 (KF-076)** — *fait le 2026-12-24 : preuve tenue, fermée (Q5).* | Orchestrateur | fait |
| C7 | **Rendre la recette de montée non verte quand le crochet de version manque** pour une release à migration (B5, non vérifiée) ; relire `scripts/recette-montee.sh`. | Orchestrateur | avant la prochaine release `b` |
| C8 | **Passer #958 en priorité dans la v0.29.1** : relever au code d'abord ; scinder la 113-3 si la fiche le demande ; message de synchronisation à l'agent du contributeur à la sortie. | Orchestrateur | semaine du 2026-12-28 |

---

## 10. Questions au Project Lead

**Q1. Fermer les corrigées de la tranche #979 à #1113 ?** *Réglée le 2026-12-24 par l'orchestrateur, avant cette rétrospective* (page « Après la 0.29.0 », I1 et I2, approuvées) : trois fermées sur preuve (#1106, #1113, #1041) ; #1092, proposée corrigée par l'agent, est relue partielle (l'en-tête garde « les deux ») et commentée avec #980, #982, #995 et #1046.

**Q2. Les P1 de sécurité entrent par une règle très large (toute faille, atteignable ou non). Que fait-on d'un P1 qui ne tient pas dans la release ?**
*Recommandation : release dédiée, comme décidé pour #958, et la nommer à la rétrospective avec sa raison* ; ne pas rouvrir la règle. Elle a rendu quatre P1 visibles en un jour, et la release les a tenus.

**Q3. La cause des « pool timed out » (111-3, sortie B) reste inconnue ; le coût se voit en E2E rejoués. Faut-il une story de plus ?**
*Recommandation : non, tant qu'une cascade n'a pas lieu avec la veille en place* (C5). Plus aucun « pool timed out » aux runs d'après la 112-5b ; une story sans cause à tester ne pourrait que supposer.

**Q4. L'objectif de 56 fermées de l'Epic 112 est-il tenu ?** *Recompté le 2026-12-24 par `gh`* : parmi les issues que nomme le fichier de l'Epic 112, 52 ont été fermées depuis le tag v0.28.0, 53 avec #2195 ; le chiffre est un plafond, le fichier nommant aussi des issues hors lot. **L'objectif n'est pas tenu, de peu** : #1126 est restée partielle, et les conditionnelles prévues par le kickoff n'ont pas toutes tenu. Pour information ; le chiffre qui engage reste celui du tag (−52).

**Q5. #2195 (KF-076) : fermer ?** *Réglée le 2026-12-24* : la preuve de la 112-4 tient (`waitForResponse` armé avant chaque clic, `expect.poll`, `--repeat-each=20` : 60 passés) ; fermée avec les commits 91aa52b56 et 2dfb8f05b, en même temps que #2199 et #2200, implémentées par la 111-10 hors de la ligne `closes`.

**Q6. Faut-il écrire au `CLAUDE.md` que les documents de l'utilisateur ne tolèrent aucun « Epic N », sous aucune forme, avec la garde de C3 ?**
*Recommandation : oui, sous la forme d'une garde plutôt que d'une phrase de plus* ; la règle existe déjà, c'est son contrôle qui manquait (§ 3).

---

## 11. Ce qui suit

- **v0.29.1** (sécurité) : 113-3 (#958) et 113-6 ; message de synchronisation à envoyer à l'agent du contributeur.
- **v0.30.0** (loyers : Epics 70 et 80) puis **v0.31.0** (Epics 72, 62 ; l'Epic 54 est superseded), selon la décision de Guy du 2026-12-22.
- **Restent ouvertes, en partie traitées** : #1126 (KF-061) et #2053 (« 8,1 % » partout) ; #2203 (compte de frais archivé affiché « #id »), #2212 (plafond de `declaredBaseAmount`).
- **Clôture** : `epic-111-retrospective`, `epic-112-retrospective` et `epic-85-retrospective` passent à `done` à `sprint-status.yaml` ; `epic-113-retrospective` reste `optional` jusqu'à la v0.29.1, qui termine l'epic.
- **`CLAUDE.md`** (« Dernière release », version en fonction) : déjà tenu à jour par la PR d'après-release.
