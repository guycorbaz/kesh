# Story 79-2-nom-des-sauvegardes : Le nom de la sauvegarde complète porte la société, la date et l'heure (#1847)

Status: split (2026-12-03 au soir, décision du Project Lead) — découpée en **79-2a-nom-au-telechargement** et **79-2b-nom-sur-le-disque-tri-purge**, livrées dans la même release ; cette fiche ne se développe plus

Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847) (P3). **Epic 79.**

## Renvoi

La Q3 révisée du Project Lead (le nom de la société entre aussi dans le nom sur le disque, avec tri et purge par l'instant du nom) a fait entrer la story dans le domaine P1 des sauvegardes et dépasser une story saine. Elle se découpe, avec l'accord du Project Lead du 2026-12-03 au soir :

- **`79-2a-nom-au-telechargement.md`** : le nom de l'export manuel, et le nom au téléchargement des sauvegardes automatiques et d'avant import ;
- **`79-2b-nom-sur-le-disque-tri-purge.md`** : le nom sur le disque (société incluse), la reconnaissance des deux formes, le tri et la purge par l'instant lu dans le nom, les onze tests du complément P3, la recette de montée avec d'anciennes sauvegardes. Dépend de la 79-2a.

Tout le contenu de la fiche (format, constats, AC, tests, mutations, manuel) est repris dans les deux filles, avec les findings de la passe P3 appliqués. Rapports de validation : `kesh-gate-logs/792/79-2-validation-P{1,2,3}.md` et `79-2-validation-P3-complement-Q3.md`. **Trois points acceptés par le Project Lead le 2026-12-03 au soir** (voir la 79-2b) : ancienne forme reconnue en permanence pour l'avant import et l'avant mise à jour, six mois pour l'automatique (issue de dette à ouvrir par l'orchestrateur) ; un dossier de sauvegardes par instance, au manuel d'administration ; le découpage lui-même.

## Change Log

- 2026-12-03 : validation P1 (Opus) 0/0/5/8, remédiée. M1 (manuel FR seul, AC-6), M2 (tiret initial retiré dans la fonction pure, `slugify` intact, tests ajoutés), M3 (seconde phrase du manuel, affirmation sur le navigateur retirée), huit LOW appliqués ; M2 (société provisoire), M4 (plusieurs sociétés) et M5 (sauvegardes automatiques téléchargées) rédigés sous réserve, § *Questions au Project Lead*. Passe complète suivante par un autre modèle (Sonnet).
- 2026-12-03 : validation P2 (Sonnet) 0/0/3/5, remédiée. M1 (seuls `auto` et `pre-import` se téléchargent, `pre-upgrade` rend 404 ; test 6 réécrit), M2 (AC-6 : trois sites du manuel, règles 1 à 5 dont l'exception DST, désormais au manuel faute d'exception à CLAUDE.md), M3 (AC-7 : repli sur date impossible et société introuvable, `jeton_societe` partagée, mutations MUT-9 à MUT-14), LOW L1 à L5 appliqués (DRY, description exacte de la garde, horloge à compteur du test 7, instant fixé du test 3, mutations préfixées `MUT-` et ordonnées, `auto_backup.rs` ajouté aux fichiers). Décision annexe de la validation : pré-import alignée au téléchargement, **sous réserve** (Q3). Passe P3 suivante par un autre modèle (Opus).
- 2026-12-03 (au soir) : passe P3 (Opus) 0/0/4/10, plus son complément sur la Q3 révisée (risques R1 à R8, onze tests). **Annotation datée (L8, Recompter)** : la P1 comptait six libellés pour cinq MEDIUM (le libellé « M2 » y figurait deux fois : tiret initial et société provisoire) ; l'entrée de la P2 cite des « règles 1 à 5 » du manuel qu'AC-6 ne numérotait pas : ces entrées ne se réécrivent pas, elles se lisent ainsi. **La fiche est découpée** en 79-2a et 79-2b (statut `split`) ; les findings M1 à M4 et L1 à L10 de la P3 sont appliqués dans les deux filles (M1 société de l'installation, M2 un seul repli, M3 `nom_de_la_societe` + `jeton_de_societe`, M4 date de la sauvegarde au manuel, L1 « sous réserve » retirés, L2 AC-1, L3 « ni lettre ni chiffre », L4 horloge du test de téléchargement, L5 méthode du test « société introuvable », L6 fichiers touchés, L7 « hors des quatre familles », L9 notes de version, L10 instant lu au début du handler). Chaque fille repart pour une passe P1 complète.

## Décisions du Project Lead (2026-12-03)

Ces décisions lèvent les réserves de la section « Questions au Project Lead ».

- **Q1, société provisoire** : accord. Le nom prend `installation`, et le manuel d'administration écrit ce comportement.
- **Q2, plusieurs sociétés** : sans objet. Chaque société a sa propre instance de Kesh, et il n'y aura pas d'installation à plusieurs sociétés. Le manuel ne décrit donc aucune « limite » : il dit que le nom porte la société de l'installation.
- **Q3, sauvegardes téléchargées** : accord. Les sauvegardes automatiques et celles d'avant un import se téléchargent sous le nom `kesh-installation-<société>-<date>-<HHMM>`, à l'heure de Zurich. Leur nom sur le disque ne change pas.

### Q3 révisée par le Project Lead (2026-12-03, plus tard le même jour)

Cette révision **remplace** la Q3 ci-dessus, qui gardait le nom sur le disque.

- **Uniformité** : le nom de la société entre aussi dans le nom **sur le disque** des sauvegardes automatiques, d'avant import et d'avant mise à jour. Motif : avec plusieurs instances, éviter de confondre les fichiers. La forme proposée est `kesh-auto-<société>-AAAAMMJJTHHMMSSmmmZ.keshbackup` : l'instant reste en UTC à la milliseconde. Le téléchargement garde le nom lisible `kesh-installation-<société>-<date>-<HHMM>`, à l'heure de Zurich.
- **Les deux formes de nom sont reconnues**, l'ancienne et la nouvelle : liste, téléchargement et purge. Aucun effacement manuel : la règle de conservation purge les anciens fichiers à mesure que les nouveaux arrivent, et les deux formes se comptent ensemble.
- **Tri et purge par l'instant lu dans le nom**, jamais par l'ordre alphabétique. Le changement de nom de la société ne doit rien déranger. **La sauvegarde la plus récente est en haut de la liste.**
- **Tests exigés**, domaine des sauvegardes (P1 en cas de défaut) :
  - la purge ne supprime jamais un fichier plus récent qu'un fichier conservé ;
  - elle compte ensemble les deux formes de nom ;
  - un changement de nom de la société ne change ni l'ordre ni la purge ;
  - le plus récent est en tête de la liste.
