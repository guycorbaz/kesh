# Prompt de la passe de validation P2 (ciblée) — fiche 77-16

Passe **ciblée**, **modèle Sonnet** (la P1 était Opus), **contexte frais**. Une seule lentille : **la remédiation de la P1, et elle
seule** (le commit qui suit `a8244fc24` sur la branche `story/77-16-admin-a-propos-presentation`). Lentille : *cohérence après
patch*, c'est-à-dire que chaque correction de la P1 a été propagée à tous les sites de la fiche (`77-16-admin-a-propos-presentation.md`)
et de l'inventaire (`77-16-inventaire-regles.md`), et qu'aucune n'a créé de contradiction.

## Mission

Lis `git diff a8244fc24 HEAD -- _bmad-output/implementation-artifacts` (lecture seule) et la remédiation décrite à l'entrée du
2026-12-09 du Change Log : M1 (R054), M2 (R035, R039 sans loi), M3 (proxy HTTPS en production), M4 (R052 retirée, R051, R053), M5
(R060, TVA), M6 (AC10 borné), L1 à L4, décisions Q1 à Q4. Cite `docs/manual/guide-de-redaction.md` et le manuel
(`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) dans ton rapport.

## Axes (tous obligatoires)

1. **Propagation du symptôme.** Pour chaque correction, greper la valeur dans tout le dépôt versionné (fiche, inventaire, prompts,
   `sprint-status.yaml`, manuels) : « 23 », « 58 », « R052 », « Q2 », « Q3 », « 957 », « 727 », « art. », « bloc de code », « 52 »,
   « LICENSE ». Reste-t-il un site qui dit l'ancienne valeur ?
2. **Décomptes.** Recompte depuis l'inventaire : lignes (60), possédées (24), renvois (6), retirées (30), classes ; AC1, F1 (les
   marqueurs cités par section), `sprint-status.yaml` et le Change Log disent-ils les mêmes nombres ? Recompte aussi « 26 blocs » et
   « 31 » (`grep -c 'begin{lstlisting}'`).
3. **Preuves des lignes neuves ou changées** : R012, R035, R039, R045, R051, R054, R059, R060, R010. Ouvre la ligne citée
   (`sauvegarde-et-restauration.tex:177`, `bienvenue-dans-kesh.tex:29`, `docker-compose.yml:5, 50, 163`…) et dis si elle porte la phrase.
4. **Gardes.** Le plan, tel que remédié, tient-il G18 (fragment verbatim une fois, total 16) ? Une phrase neuve (R054, R060, R059)
   écrit-elle une forme du motif `MULTI_SOCIETE` (`textes_coherents.rs:1536-1554`) ? Ne lance aucun test.
5. **Cohérence interne.** AC3 (grep élargi) se lit-il sans faux positif sur le texte prévu ? AC10 est-il vérifiable ? La note à la 77-20
   existe-t-elle et vise-t-elle la bonne ligne ?

## Interdits

Aucune commande qui écrit : ni `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, ni `sed -i`, `tee`, redirection
vers un fichier du dépôt, ni `make`, `cargo`, `npm`, `docker`, ni `scripts/prepare-release.sh` ni aucun script qui modifie le dépôt.
Aucune écriture sur GitHub. Aucun sous-agent. Ne corrige rien : décris.

## Rendu

Un rapport unique, en français, par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chaque finding avec fichier et ligne lus, la raison et une
remédiation en une phrase ; tout finding CRITICAL ou HIGH d'absence se prouve par `grep -nF` cité. Termine par le compte `C/H/M/L` et
la liste des **axes exercés** et **non exercés** (1 à 5), avec la raison de chaque axe non exercé. Sans cette liste, le « 0 finding » ne
compte pas.
