# Prompt de la revue de code P2, ciblée — story 77-17 (Prérequis système, Installation)

Passe **ciblée**, **modèle Opus**, **contexte frais**, sur **le seul commit de la remédiation** de la revue P1 (Sonnet, 0/0/2/4).
Le commit se lit par `git show HEAD`. Aucun code de production : du texte (README, site, deux chapitres LaTeX, la fiche).

## Interdits

Ne lance aucune commande qui écrit : ni `scripts/prepare-release.sh`, ni script mutant, ni `docker`, ni `git commit`/`push`/`checkout`.
Compile le manuel seulement sur une copie hors dépôt. Aucune écriture sur GitHub.

## Ce que la remédiation a changé

1. `README.md` (voie rapide) : `KESH_ADMIN_PASSWORD` posé à l'étape 2, connexion avec `admin` à l'étape 5, retrait de la variable, renvoi au manuel.
2. `website/index.html`, `website/en/index.html`, `website/installer.html`, `website/en/install.html` : même ordre et même geste.
3. `installation.tex` : `/health` refusé juste après le premier `up -d` (S11 et S15) ; adresse à employer et risque de la création sans connexion, aux deux voies de S11 ; règle de l'identifiant par défaut (R069).
4. `premier-demarrage.tex`, étape 1 : renvoi à `sec:fermer-acces`.
5. La fiche : Change Log et déclaration « lus, non éprouvés » pour `HTTPS_PROXY` et `--build`.

## Axes à exercer (déclare pour chacun : exercé ou non exercé, avec la preuve)

- Prémisses au code : `config.rs` (contrôles du mot de passe, longueur 12, placeholders, `env_nonempty`), `auth/bootstrap.rs` (matrice), `docker-compose.yml` et `docker-compose.prod.yml` (identifiant par défaut `admin`), `.env.example` (ligne `KESH_ADMIN_PASSWORD`).
- Cohérence README, site FR et EN, manuel : même ordre des étapes, même geste, « moins de 10 minutes » toujours tenu, aucune promesse que Kesh ne tient pas.
- Grep du symptôme sur tout le dépôt : `/setup` présenté comme voie par défaut, « trois secrets », « Créer l'administrateur dans le navigateur » et leurs jumelles anglaises.
- Le manuel d'administration, **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, sur une copie hors dépôt ; guillemets, chevrons et commandes bien rendus ; références résolues.
- Langage clair : `python3 -I scripts/langage-clair.py {mesure,glossaire,structure} <chapitre> --label <étiquette>` sans erreur ; phrases courtes.
- Règle de manuel : chaque règle visible nouvelle (refus de `/health`, identifiant par défaut selon le mode) figure au manuel ; les gardes `textes_coherents` et `configuration_transmise` restent vertes.
- Aucun chemin `/home/` dans ce qui est versionné ; aucun mot-clé de fermeture dans le message du commit.

## Rendu

Findings classés CRITICAL, HIGH, MEDIUM, LOW, chacun avec sa preuve (fichier:ligne, extrait). Pour tout CRITICAL ou HIGH qui affirme une absence, vérifie par `grep -nF`. Liste finale des axes **exercés** et **non exercés** : un « 0 finding » sans cette liste ne compte pas.
