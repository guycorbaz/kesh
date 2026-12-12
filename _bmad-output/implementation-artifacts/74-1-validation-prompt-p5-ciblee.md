Écris en français. Tu fais la passe de validation **P5, ciblée**, de la fiche de la Story 74-1 de Kesh, en contexte frais : **une seule lentille**, braquée sur **le seul commit de la remédiation précédente** (`a6d7e7238`, « validation P4 »), selon `CLAUDE.md` § *La passe ciblée*.

**Worktree** : le worktree de la story (branche `story/74-1-garde-compte-prestataire`). Fiche : `_bmad-output/implementation-artifacts/74-1-garde-compte-prestataire.md`. Lis `CLAUDE.md` § *Review Iteration Rule* et § *La passe ciblée*.

**Lentille — chasseur de régressions** : lis `git show a6d7e7238` en entier. Pour chaque hunk, vérifie au code (lis les lignes citées) :
1. que l'affirmation neuve est exacte (ex. `bank_accounts.rs:2454-2470`, `les_reverifications_verrouillent_en_partage` et sa boucle ; `routes/bank_accounts.rs:998` et le cycle décrit à D1 ; l'absence de lecture des marques de version par `scripts/prepare-release.sh` et `crates/kesh-api/tests/textes_coherents.rs` — **lis ces fichiers, ne les exécute pas**) ;
2. que la remédiation ne contredit aucune autre section de la fiche (D1 à D11, AC1 à AC11, tâches, mutations, Notes de version, registre `epic-74-choix-autonomes.md` C-741-10) : greppe la valeur de chaque élément modifié (noms de test, de constante, numéros de mutation, compte en EUR) dans toute la fiche ;
3. que le rappel ajouté aux *Notes de version* est juste et ne promet rien qu'aucun outil ne fait.

**Sortie** :
- Findings classés CRITICAL / HIGH / MEDIUM / LOW, chacun avec la ligne lue qui l'établit.
- Applique toi-même les remédiations dans la fiche seulement (et le registre des choix si un choix change), puis greppe le symptôme dans toute la fiche.
- Ajoute au Change Log une entrée datée 2026-12-03 : « Validation P5 (ciblée, commit a6d7e7238) : C/H/M/L = a/b/c/d », les findings, les axes exercés et non exercés. Ne réécris aucune entrée antérieure.
- Un commit : `docs(story-74-1) : validation P5 ciblée (refs #1468)`.

**Interdits** : aucune écriture hors du worktree (chemins absolus, `&&` après `cd`, pas de fichier dans `/tmp`) ; pas de `cargo`, `npm`, `docker`, `curl`, `python3`, `git push`, `gh`, `scripts/prepare-release.sh` ni aucun script du dépôt, `git stash`, `--no-verify`, `core.hooksPath` ; aucun code de production modifié. Dans les fichiers versionnés et le message de commit : aucun nom de personne ni d'entreprise, aucun chemin absolu de la station, aucune mention d'IA ou de modèle, pas de `Co-Authored-By` ; issues en `refs #N` seulement.

**Rapport final** (via SubagentHandback) : décompte, findings en une ligne, axes exercés et non exercés, hash du commit.
