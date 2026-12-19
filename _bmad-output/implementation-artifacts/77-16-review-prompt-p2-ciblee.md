# Prompt de la revue de code P2 (ciblée) — story 77-16

Passe **ciblée**, **modèle Sonnet** (la P1 était Opus), **contexte frais**. Une seule lentille : **cohérence après patch**. Elle porte sur
**le seul commit de remédiation de la P1** (le commit qui suit `ba6f9169c` sur `story/77-16-admin-a-propos-presentation`) :
`git diff ba6f9169c HEAD` (lecture seule). Cite dans ton rapport le guide `docs/manual/guide-de-redaction.md` et le manuel
(`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Ce qu'a corrigé le commit

M1 (A1-4 : « au bas de l'écran de Kesh », renvoi `sec:lire-numero-version` en règle), M2 (A1-2 : R061, Docker non décrit), L1 (R038 :
« Chaque société demande sa propre installation. »), L2 (R059 : base de la NAS), L3 (A2-2 : assistant de la première connexion, R062),
L4 (`mise-a-jour-de-kesh.tex:14`, un membre de phrase retiré), L5 (A1-4 : « S'il est plus récent… »). Inventaire : 62 lignes, 26
possédées, 6 renvois, 30 retirées.

## Axes (tous obligatoires)

1. **Les phrases neuves contre la source.** Pour R061, R062, R059, R038 (seconde phrase), R016 (pied de page) et la ligne 14 de
   `mise-a-jour-de-kesh.tex` : ouvre la preuve citée (`frontend/src/routes/(app)/+layout.svelte:490-496`, `messages.ftl:198`,
   `routes/companies.rs:170, 308, 390`, `onboarding.tex:110`, `bienvenue-dans-kesh.tex:30`) et dis si elle porte la phrase.
2. **Propagation.** Greper dans tout le dépôt versionné l'ancienne valeur : « 24 » (marqueurs), « R060 » comme dernier numéro, « Lisez le
   numéro de version de votre installation », « ne sont pas joints », « vérifiez-la avant d'installer ». Un site garde-t-il l'ancien
   état (fiche, inventaire, prompts, `sprint-status.yaml`, manuels, README, `website/`) ?
3. **Décomptes.** Recompte les marqueurs `% R###` des deux `.tex` (attendu : 11 + 15 = 26, sans doublon), les lignes de l'inventaire
   (62 : 26/6/30) et compare à AC1, F1, au Dev Agent Record et à `sprint-status.yaml`.
4. **Périmètre de L4.** Le diff de `mise-a-jour-de-kesh.tex` se limite-t-il à ce seul membre de phrase ? La phrase qui reste est-elle
   grammaticale ?
5. **Gardes et mesure.** Les phrases neuves écrivent-elles une forme du motif `MULTI_SOCIETE` (`textes_coherents.rs:1536-1554`) ?
   `python3 -I scripts/langage-clair.py mesure|glossaire|structure` (lecture seule) reste-t-il à 0 ?

## Interdits

Aucune commande qui écrit : ni `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, ni `sed -i`, `tee`, redirection vers
un fichier du dépôt, ni `make`, `cargo`, `npm`, `docker`, ni `scripts/prepare-release.sh` ni aucun script qui modifie le dépôt.
Aucune écriture sur GitHub. Aucun sous-agent. Ne corrige rien : décris.

## Rendu

Rapport unique, en français, par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chaque finding avec fichier et ligne lus et une remédiation en
une phrase ; tout finding CRITICAL ou HIGH d'absence se prouve par `grep -nF` cité. Termine par le compte `C/H/M/L` et la liste des
**axes exercés** et **non exercés** (1 à 5), avec la raison de chaque axe non exercé. Sans cette liste, le « 0 finding » ne compte pas.
