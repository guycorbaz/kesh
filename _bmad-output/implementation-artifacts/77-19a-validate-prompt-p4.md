# Prompt de la passe de validation P4 — fiche 77-19a (premier accès (S1-S3, S9-S12 : premier compte, démarrage selon l'état de la base, mot de passe perdu et break-glass, KESH_PRODUCTION_RESET, assistant et rôles côté administrateur))

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : quatrième passe complète, après la remédiation `fff7d9029` de la P3 (rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/validation-P3.md`, à lire APRÈS ta propre lecture). Vérifie que chaque constat de la P3 est fermé (relevé fermé Dc13 des lignes « garde » pour la 77-19a, AC par étiquettes pour la 77-19b), et cherche surtout ce que la remédiation a introduit. Décisions de Guy du 2026-12-12 (Change Log de la fiche), qui ne se rouvrent pas : 77-19a — S10 réduite à R1211 et à des renvois, R1211 gardée, tableau des rôles retiré du chapitre et tableau résumé ajouté à `securite.tex` § RBAC ; 77-19b — renvoi en texte vers *Configuration* au lieu du `\ref` circulaire, S5 et S7 séparées. Les deux fiches ont recyclé (déclaré au Change Log, méthodes adoptées en P3) : un nouveau défaut né du dernier correctif se signale comme tel.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-19a-admin-premier-acces.md` et son inventaire `_bmad-output/implementation-artifacts/77-19a-inventaire-regles.md` (worktree `/home/gcorbaz/devel/kesh-77-19`, branche `story/77-19-admin-premier-demarrage`). Elle prépare la réécriture en langage clair d'une partie du chapitre *Premier démarrage* du manuel d'administration (`docs/manual/fr/chapitres/administration/premier-demarrage.tex`). La fiche d'origine 77-19 a été scindée le 2026-12-12 sur décision de Guy en 77-19a et 77-19b, qui écrivent dans le même `.tex` ; l'autre fiche est `_bmad-output/implementation-artifacts/77-19b-admin-email-et-rappels.md`. **Rien ne se réécrit** : tu juges la fiche.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Toute règle visible s'écrit au manuel*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-19), les fiches livrées `77-18-admin-configuration.md` et `77-24-*.md`, l'ancienne fiche `77-19-admin-premier-demarrage.md` (superseded) et l'autre fiche de la scission, puis la fiche, son inventaire et le chapitre actuel.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Règles contre le code.** Chaque ligne de l'inventaire : ouvre le fichier et la ligne cités, juge la classe (vraie, fausse, périmée, promesse, doublon, manquante) et le sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un finding. Recompte les décomptes de l'inventaire avec leur périmètre.
2. **Règles omises.** Cherche toi-même, sans partir de la liste, les règles visibles que ni le chapitre ni l'inventaire n'écrivent, dans le code qui porte ces sections (`crates/kesh-api/src/auth/`, `bootstrap`, `main.rs`, `routes/onboarding.rs`, `mail/`, `routes/` des rappels et de l'envoi, selon la fiche).
3. **Faussetés et promesses.** Celles que la fiche retire sont-elles vraiment fausses ou non éprouvées ? En reste-t-il (« garanti », « toujours », « jamais », version, numéro d'issue, loi, nom de tiers, jargon) ?
4. **Scission.** Chaque section, règle, étiquette `sec:`, fausseté, question et élément commun va-t-il à une seule des deux fiches, sans trou ni recouvrement ? Les dépendances croisées (renvoi `sec:break-glass`, cadre des trois parties, note « chapitres réécrits », annexe « Ce qui a changé ») sont-elles livrables dans l'un et l'autre ordre ? Une entrée d'annexe portée par la fiche qui ne traite pas sa matière est un finding.
5. **Plan.** Un concept par section, gabarit en trois parties, essentiel d'abord ; étiquettes conservées et leurs citations (`grep -rn "sec:" docs/manual` sur celles de la fiche) ; plages de marqueurs R1300-R1359 et R1475-R1549 réellement libres sur toutes les branches distantes (`git grep` sur `git for-each-ref refs/remotes`).
6. **Recoupements.** Relis `installation.tex`, `configuration.tex`, `depannage.tex`, `mise-a-jour-de-kesh.tex`, `securite.tex` (**jamais modifié**, Epic 96), le manuel utilisateur (onboarding, exercices) : doublon ou contradiction oubliés ?
7. **Gardes.** `crates/kesh-api/tests/textes_coherents.rs` (dont la garde des comptes cités : tout nombre de 4 chiffres du manuel utilisateur est lu comme un compte ; G14 sur la forme de `docker compose stop`), `tests/configuration_transmise*.rs` : le plan les respecte-t-il ? Ne lance pas `cargo` : lis-les.
8. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule) : une issue ouverte couvre-t-elle une règle ? Une promesse retirée avait-elle une issue ?
9. **Manuel, PDF compris.** `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` aplati avant de greper ; cherche les autres chapitres qui disent autre chose que la fiche.
10. **AC, tâches, décomptes.** Chaque AC vérifiable par une commande ; tout décompte recompté depuis la source.
11. **Questions.** Les réponses retenues le 2026-12-12 (Q2 à Q5) appliquent-elles bien des règles en vigueur ? Une décision prise seule par la fiche revient-elle au Project Lead ?

## Interdits

Aucun `.tex`, code, PDF ni catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit ; aucune écriture sur GitHub ; pas de sous-agent ; ne lis aucun fichier `.env` réel ; aucun fichier écrit hors de ton rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`, `python3 -I scripts/langage-clair.py`.

## Rendu

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/validation-P4.md`. Findings triés par sévérité, chacun avec la ligne de la fiche, la preuve citée et la correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non exercés**. Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.

## Passe 2

La P1 (Opus) a été remédiée au commit `8b429d9a0`, après la fusion de la v0.26.1 (`1d984d9f7`). Relis la fiche et l'inventaire en entier, en contexte frais, comme une première lecture ; lis le rapport de la P1 (`/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/validation-P1.md`) **après** ta propre lecture, puis dis pour chacun de ses constats s'il est fermé, et si sa correction en a fait naître un autre (recyclage, à nommer comme tel). Vérifie en particulier : les renvois aux règles déjà possédées par des chapitres livrés (chaque renvoi pointe une étiquette et un marqueur qui existent, `grep -rn`) ; un seul propriétaire par élément entre 77-19a et 77-19b, livrable dans l'un et l'autre ordre ; les décomptes de l'inventaire (lignes, règles omises, marqueurs) recomptés ; les questions ouvertes pour Guy bien posées, avec recommandation, sans être tranchées.
