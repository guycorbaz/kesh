# 70-1b-4 — prompt de la validation P2 (passe COMPLÈTE, Opus, contexte frais)

**Pourquoi complète et non ciblée** : la remédiation de P1 change plus d'une règle (droit des clés d'API, colonne d'actions, montant
identique, focus, ordre des refus) et la fiche a été réécrite et renumérotée. Une lentille sur le seul diff ne verrait pas ce que la
réécriture a perdu.

Dépôt : `<worktree>`, branche `story/70-1b-4-remplacer-prix`, sur `integration/loyers-0340` (`402748aff`). Lis `CLAUDE.md`
(§ Review Iteration Rule, § Les cas rares s'écrivent), la fiche `_bmad-output/implementation-artifacts/70-1b-4-remplacer-prix-du-jour.md`,
la 70-1c (DP18 à DP23, matrice), puis le rapport P1 (`$GATE_LOGS/e70/70-1b-4/validation-p1.md`), **après** ta première lecture.

**LECTURE SEULE**, hors ton rapport. Interdits : `git commit`, `git push`, `git checkout`, `cargo`, `npm`, `npx`, `make`, `sqlx`,
`docker`, `scripts/prepare-release.sh` et tout script qui écrit, toute commande `gh` qui écrit, `pkill`, `killall`.

## Axes — déclare chacun EXERCÉ ou NON EXERCÉ

1. **Q1.** Le droit des clés est-il partout écrit comme une proposition ? La fiche est-elle cohérente dans la variante « oui » (matrices,
   audit, manuel, guide, textes) ? Le paragraphe « Si Guy refuse » est-il complet : cherche au code et aux documents un site qu'il oublie.
2. **P1 remédiée.** M1, L1 à L9, S2 à S5 : chacun est-il traité, et juste au code ? La réécriture a-t-elle perdu une exigence de la version
   précédente (`git show c1296d431:<fiche>`) sans le dire ?
3. **Prémisses au code**, fusion `PUT`/`DELETE` d'un même chemin, ordre de l'AC-2 (extracteur, middleware, handler, dépôt).
4. **Le `PUT` de l'article gardé fermé** au comptable et aux clés, alors que la route neuve leur est ouverte : juste, et compréhensible
   pour un intégrateur ?
5. **Données, que P1 n'a pas exercées au code** : avoirs, rappels, loyers, export, sauvegarde et restauration ; « aucune migration ».
6. **Concurrence et minuit** : remplacement contre ajout, retrait, archivage et `PUT` ; fenêtre ouverte avant minuit.
7. **Écran** : exclusion des panneaux, focus après chaque issue, zone d'ajout intacte, charte.
8. **Tests, que P1 n'a pas relus** : montages de l'AC-6, de l'IDOR, de l'E2E et du déclencheur `SIGNAL` réalisables ; chaque AC a son test,
   chacune des sept mutations rougit un test nommé.
9. **Manuel** (`docs/manual/fr/`), **PDF compris**, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` : chaque règle visible y est
   prévue une seule fois ; inventorie toutes les phrases du dépôt sur qui corrige, remplace ou retire un prix, guide de l'API compris.
10. **Textes des quatre langues** : justes, parallèles, boutons conformes aux catalogues.
11. **Simplicité** : que peut-on encore retirer ? **Décisions** : un choix de produit tranché en silence ?

Classe CRITICAL, HIGH, MEDIUM ou LOW, avec `fichier:ligne` et l'extrait ; présence ou absence prouvée par la sortie d'un `grep -nF`. Un
« 0 constat » sans la liste des axes ne compte pas comme passe.

Rapport : `$GATE_LOGS/e70/70-1b-4/validation-p2.md` : bilan chiffré, axes, constats, recommandation. Réponse finale : dix lignes.
