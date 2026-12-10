# Prompt — validation P1 de la fiche `98-1-pastille-et-montant`, passe complète

Tu valides, **en lecture seule**, la fiche de story 98-1 de Kesh (comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5 runes, Tailwind v4), Epic 98 « Socle de l'interface », release visée du 18 décembre 2026. La story pose deux composants, `StatusBadge` et `Amount`, et les emploie sur deux listes : Factures et Factures fournisseurs. Aucune migration, aucun changement d'API, aucun libellé neuf, **aucun chiffre changé**. Décisions de Guy : D1 (règles 3 et 5) et I2, du 2026-12-05. Les choix C-1 à C-5 sont de l'orchestration : tu les juges comme tels.

- **Modèle : Sonnet** (la fiche a été écrite par Opus ; à défaut, Opus en contexte frais). La passe suivante change de modèle. **Contexte frais, passe complète** : jamais ciblée, jamais Haiku. Rapport en français. Aucun sous-agent.
- **Worktree** : celui que l'orchestrateur te donne, branche `epic/98-socle-interface`. Fiche : `_bmad-output/implementation-artifacts/98-1-pastille-et-montant.md`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-98-socle-interface.md`. Chemins absolus dans tes commandes.
- **Lis d'abord** : `CLAUDE.md` (Qualité du code, Recette visuelle, Review Iteration Rule, Inventorier les sites NON RÉSOLUS, Les cas rares s'écrivent, Règle de splitting, Documentation à synchroniser, « Toute règle visible s'écrit au manuel ») ; `docs/agents-orchestration.md` ; `docs/manual/guide-de-redaction.md` ; `_bmad-output/planning-artifacts/ux-design-specification.md`, § *Visual Design Foundation*.

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun `scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`, `scripts/recette-montee.sh`, `scripts/install-hooks.sh`), **ni** `docker`, `mariadb`, `sqlx`, `curl`, `wget`, **ni** `git add`, `commit`, `checkout`, `stash`, `restore`, `reset`, `push`, `worktree`, **ni** `gh` en écriture (`issue create|edit|comment|close`, `pr …`, `label`, `api -X`), **ni** `sed -i`, `perl -pi`, `tee`, `>`, `>>` vers un fichier, **ni** `pkill`, `killall`, `kill` par motif. Rien sous `~/kesh/`. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`, `pdftotext … -` en tube, `gh … view|list` sans rafale, et `python3 -c` pour le **seul** calcul des contrastes.

Rapport : `kesh-gate-logs/s98-1/validation-p1.md` (chemin absolu donné par l'orchestrateur), seul fichier écrit.

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

1. **Prémisses au code.** Relis chaque ligne citée. Une ligne fausse ou une prémisse démentie est un finding.
2. **États.** Les deux types couvrent-ils tous les états que le serveur renvoie (enum Rust, `CHECK` des migrations, sérialisation) ? La table C-2 est-elle complète et conforme à D1 ? `open` s'affiche-t-il *Validée* dans les quatre langues ?
3. **Contrastes.** Recalcule les cinq paires (formule WCAG 2) et compare au tableau C-1. Une valeur recopiée sans calcul ne compte pas.
4. **Jetons et Tailwind v4.** Les noms `--color-badge-<ton>` et `--color-badge-<ton>-text` produisent-ils `bg-badge-<ton>` et `text-badge-<ton>-text` sans collision ? Passent-ils `jetons-non-definis.test.ts`, lu en entier, et les extracteurs de `tests/e2e/helpers/theme.ts` ? Un autre test lit-il `app.css` (inventaire clos) ?
5. **Aucun chiffre changé.** `Amount` peut-il altérer un texte (espaces insérés par le balisage Svelte, ’, quatre décimales, négatif) ? Les tests existants comparent-ils le texte exact ?
6. **Réutilisation.** Un composant ou une aide du dépôt fait-il déjà le travail ? Faut-il vraiment cinq tons dès cette story, et deux fichiers de table plutôt qu'un ?
7. **Tests.** Chaque AC a son test, qui rougit sur `main` pour la bonne raison. Cherche les tests vrais par construction (les deux côtés tirés de la même table) et les gardes sans sonde. La garde AC8 laisse-t-elle passer une pastille écrite autrement ?
8. **Tests existants.** Inventorie les tests unitaires et E2E qui lisent ces pastilles ou ces totaux (texte, classe, rôle, couleur, `data-*`) : lesquels rougiraient ? La fiche les nomme-t-elle ?
9. **Accessibilité.** Mot toujours présent ; pastille « Suspendu » voisine ; l'extension du contrôle axe (T8) est-elle faisable sans rougir sur des défauts remis aux stories suivantes ?
10. **Aspect.** Les captures de T6 montrent-elles chaque état touché, avant et après, aux deux largeurs ? Le choix sert-il la demande « agréable » ou seulement la règle ? Vérifie qu'une facture suspendue est toujours validée (angle mort déclaré).
11. **Manuel, PDF compris.** Relis contre le code `docs/manual/fr/chapitres/utilisateur/facturation.tex` et `factures-fournisseurs-et-paiements.tex`, et les PDF aplatis : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` (motifs : « badge », « pastille », « Brouillon », « Annulée »). Chaque règle visible de la story a-t-elle sa phrase prévue à T7 ? Le manuel décrit-il ailleurs l'allure de ces listes ? Le numéro de règle est-il encore libre ?
12. **Périmètre et recoupements.** Trois modules annoncés : recompte. `git diff --name-only origin/main...<branche>` sur les branches actives : un fichier de la fiche est-il touché ailleurs ? Les écrans sont-ils bien sans lien avec la TVA ? Autre écran touché par ricochet (AC7) ?
13. **Fichier d'epic.** Recompte au moins quatre chiffres du tableau « Ce qui existe », choisis par toi, et contrôle trois lignes des recoupements. Les citations de Guy sont-elles distinctes des choix de l'orchestration ? Quelque chose y est-il tranché à sa place ?
14. **Formes.** Notes de version sans nom d'epic ; aucun mot-clé de fermeture dans les commits (`git log origin/main..HEAD --format=%B`) ; aucun chemin personnel, donnée réelle ni nom d'autre logiciel ; clés de `sprint-status.yaml` conformes.

## Rapport

Pour chaque finding : identifiant `V1-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), axe, constat **avec la ligne lue citée** (`chemin:ligne` et extrait), conséquence, remède proposé. Tout CRITICAL ou HIGH qui affirme une absence ou un anti-pattern porte sa commande `grep -nF` et sa sortie. Un cas rare qui ne fausse ni les comptes ni les données se propose en angle mort, non en code.

En fin de rapport : le décompte par sévérité, recompté ; la liste des **axes exercés** et **non exercés**, avec la raison ; les commandes lancées ; ton avis sur C-1 à C-5. Un « 0 finding » sans cette liste ne compte pas comme passe.
