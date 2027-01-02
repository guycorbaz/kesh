# Bilan de la release v0.33.0 — 2026-12-31

Bilan court. Nombres relevés à la source : tags git, issues GitHub, exécutions de la CI.

## Ce qui est parti

- **v0.33.0**, tag du 2026-12-30 sur `f0271a0c4` (PR #2373), aucune migration (118), `kesh_version_min_required` 0.17.6. Le deuxième chiffre monte à cause de quatre changements du contrat de l'API.
- **Contenu** : conseils du rapprochement corrigés (#2348, #2349, #2350), Epic 121 d'un contributeur (PR #2366), déclaration d'un proxy (#173), tous les chapitres du manuel réécrits en langage clair.
- **Milestone** : 51 issues, toutes fermées ; clos le 2026-12-31.
- **Image et PDF** : `release.yml` vert, `/health` 0.33.0 au test de démarrage, six PDF joints.

## Décompte au tag

| | v0.32.0 | v0.33.0 |
|---|---|---|
| Issues ouvertes | 650 | 614 |
| Bugs | 178 | 171 |

Le lendemain, après la fermeture de #1480 : 613 issues, 171 bugs, P1 8, P2 73, P3 285, P4 211, 36 sans priorité.

**Les P1 passent de 3 à 8.** Ouverts : #1385, #2352, #2367, #2368, #2369, #2370, #2371, #2372. Sept sont des défauts anciens, trouvés par des relectures ou par l'usage, non par une régression. #2369 est corrigé et attend sa release ; #2370 est en préparation ; #2371 et #2372 sont écrits par le contributeur.

## Ce qui a marché

- **La PR du contributeur est entrée la première, puis la release**, le même soir, sans conflit.
- **L'accord donné d'avance, à condition que les contrôles soient verts**, a évité toute attente : fusion et tag moins d'une minute après le constat du vert.
- **Le geste conseillé est testé** : le tableau « Quel geste pour quel paiement » remplace les conseils dispersés dans les messages.

## Ce qui a coûté

- **Le job Backend de la CI a duré 2 h 48.** La release a été taguée à 23 h 32 pour une date au 30 : une demi-heure de plus imposait de changer la date, donc de relancer toute la CI.
- **Des défauts de même famille trouvés un par un** : le verrou du rattachement (#2369), le signal « déjà comptabilisée » (#2370), les autres comptes d'un même compte du plan (#2367, #2368).

## Actions

| | Action | Porteur |
|---|---|---|
| E1 | Partager le job Backend en deux, pour revenir sous 1 h 30 | orchestrateur, après accord du Project Lead |
| E2 | Pour un P1 de rapprochement, inventorier tous les chemins qui écrivent, non le seul chemin constaté | orchestrateur, dès #2370 |
| E3 | Donner une release à chacun des P1 encore sans milestone | Project Lead |
