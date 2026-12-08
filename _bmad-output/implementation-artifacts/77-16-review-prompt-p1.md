# Prompt de la revue de code P1 — story 77-16 (À propos de ce manuel, Présentation de Kesh)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : la première passe d'une revue n'est jamais ciblée ni confiée à
Haiku. Le développement a livré sur la branche `story/77-16-admin-a-propos-presentation`. Aucun code de production, aucune migration,
aucun E2E : la story change deux `.tex`, une entrée de glossaire (`utilisateur/annexes.tex`) et ses artefacts.

## Mission

Relis, en relecteur adversarial, le diff de la branche contre `epic/77-documentation-langage-clair`
(`git diff origin/epic/77-documentation-langage-clair...HEAD -- docs/manual`) : `a-propos-de-ce-manuel.tex`,
`presentation-de-kesh.tex`, `annexes.tex` (une ligne). Cite dans ton rapport le guide `docs/manual/guide-de-redaction.md` et le manuel
(`docs/manual/`, PDF compris).

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*), le guide de
rédaction, la fiche `77-16-admin-a-propos-presentation.md` (F1 à F10, AC1 à AC12, Dev Agent Record) et `77-16-inventaire-regles.md`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Chaque règle de l'inventaire contre le texte.** Pour chacune des 24 lignes *possédées*, trouve son marqueur `% R###` dans le
   `.tex` et dis si la phrase écrite dit ce que dit l'inventaire. Pour les 6 renvois, le renvoi existe-t-il dans le texte (étiquette,
   nom de chapitre) ? Pour les 30 lignes retirées, la formule retirée est-elle bien absente des deux chapitres (`grep -nF`) ? Recompte
   les marqueurs (`grep -o 'R[0-9]\{3\}'`, doublons) et compare au décompte de l'inventaire.
2. **Chaque règle contre le code.** Pour chaque ligne possédée, ouvre la preuve (`docker-compose.yml`, `company.rs`, `LICENSE`,
   `supplier_invoices.rs`, `kesh-style.sty`, `sauvegarde-et-restauration.tex:177`, `bienvenue-dans-kesh.tex:29`, `gh release view`
   en lecture seule…) et dis, ligne lue, si la phrase est vraie, complète et sans excès. Cherche en priorité R012, R015, R020, R044,
   R054, R057, R058, R059, R060.
3. **Promesses fausses restantes.** Relis les pages rendues (PDF recompilé hors du dépôt, ou à défaut le `.tex`) comme un lecteur
   pressé : une phrase promet-elle plus que le code ? Le texte contredit-il un chapitre voisin (Installation, Prérequis, Mise à jour,
   Bienvenue) ?
4. **Versions prises en charge et retour en arrière.** A1-4 renvoie-t-il sans répéter (`grep -ciE "six derniers mois|reçoit des
   corrections"` = 0) ? Les étiquettes citées existent-elles et résolvent-elles dans le PDF ?
5. **Langage clair.** Mesure (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999 --detail`, lecture
   seule), un concept par section, trois parties, voix active, impératif des étapes, une règle écrite une fois, aucune annonce, libellé
   exact de l'écran pour les noms d'écran (comparer au catalogue fr-CH), aucun nom de tiers hors Docker, MariaDB, Nginx, Caddy.
6. **Gardes.** G18 (fragment une fois, total 16), G19, G26, G29 : le texte écrit en déclenche-t-il une ? Lis le code des gardes
   (`crates/kesh-api/tests/textes_coherents.rs`) ; ne les lance pas.
7. **Glossaire et note.** L'entrée *Installation* est-elle bien placée et sans terme à éviter ? La note liste-t-elle les quatre
   chapitres, dans l'ordre du manuel, par renvois qui résolvent ?
8. **Version, issue, numéro.** Aucune mention de version ni d'issue dans le corps (`grep -nE '[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}'`).
9. **Périmètre.** Aucun autre fichier que ceux de la fiche ne change (`git diff --stat`) ; aucun PDF commité.

## Interdits

Aucune commande qui écrit : pas de `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, pas de `sed -i`, `tee`,
redirection vers un fichier du dépôt, pas de `make`, `cargo`, `npm`, `docker`, pas de `scripts/prepare-release.sh` ni d'autre script
qui modifie le dépôt. Écris seulement sous le répertoire temporaire de ta session. Aucune écriture sur GitHub (lecture par `gh`
permise, 5 secondes entre deux appels). Aucun sous-agent. Ne corrige rien : décris.

## Rendu

Un rapport unique, en français, trié par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chaque finding avec fichier et ligne lus (extrait
cité), la raison, une remédiation en une phrase ; tout finding CRITICAL ou HIGH d'absence se prouve par `grep -nF` cité. Termine par le
compte `C/H/M/L` et la liste explicite des **axes exercés** et **axes non exercés** (1 à 9), avec la raison de chaque axe non exercé.
Un « 0 finding » sans cette liste ne compte pas comme une passe ; l'orchestrateur reprendra lui-même les axes non exercés.
