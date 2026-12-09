# Prompt — validation P3 ciblée de la fiche `99-3-factures-fournisseurs-statut-a-l-ecran` (#1584)

Tu relis, **en lecture seule**, **le seul commit de la dernière remédiation** de la fiche `_bmad-output/implementation-artifacts/99-3-factures-fournisseurs-statut-a-l-ecran.md` (Kesh, comptabilité suisse ; SvelteKit 5, Rust/Axum). Une seule lentille : **les modifications du commit sont-elles exactes, cohérentes entre elles et avec le reste de la fiche ?** Aucune refonte, aucun nouveau périmètre.

- **Modèle : Haiku, contexte frais, passe ciblée.** Langue du rapport : français.
- Worktree `kesh-99-3`, branche `story/99-3-factures-fournisseurs-statut`. Le diff à lire : `git show HEAD -- _bmad-output/implementation-artifacts/99-3-factures-fournisseurs-statut-a-l-ecran.md` (un **diff unique** ; ne pas indexer d'autres commits). Le code de l'écran (98-4) se lit en lecture seule dans `kesh-98-4` (`story/98-4-tableau-commun`, tête `64faee492`).

## Interdits

Aucun fichier écrit. **Ni `cargo`, `npm`/`npx`, `make`, aucun `scripts/*`** (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`), **ni `docker`, `mariadb`, `sqlx`**, ni `git commit|checkout|stash|restore|reset|push|merge|worktree`, ni `gh` en écriture, ni `sed -i`, `tee`, ni `>` ou `>>` vers un fichier du dépôt. Rien dans `~/kesh/`. Permis : `git show|log|diff|grep`, `grep`, `sed -n`, `cat`, `gh … view`. Pas de sous-agent. **Aucun fichier de rapport** : rends le rapport dans ta réponse.

## Ce que le commit change (à vérifier un à un)

1. « R500 à R506 » devenu « R500 à R507 » **partout** : `grep -nF "R506"` sur la fiche ne doit rester que sur la règle R506 elle-même ; le nombre de règles (« 8 règles de manuel ») égale R500 à R507.
2. Angle mort « deux clics » remplacé par un test de page : le test est-il dans **T1**, l'**AC10** et la mutation **M14** (le total « 14 mutations » égale M1 à M14, chacune nommée une fois) ? L'angle mort ne promet-il rien que le test n'établisse ?
3. **AC6** : `?status=draft&status=open` (première valeur seule, `searchParams.get`) et `?status=DRAFT` (défaut) : exacts au code de la 98-4 (`+page.svelte:75-78`, `STATUSES.find`) ? Cohérents avec la « Lecture tolérante » du comportement voulu ?
4. **T5** : « sans aucun depuis la version » (trois occurrences, 0.17.0, 0.17.2, 0.20.0) : exact au manuel `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex:605-616` (`grep -nF "epuis la version"`) ? Les lignes citées sont-elles les bonnes ? L'annexe `annexes.tex:74` existe-t-elle ?
5. **Change Log** : une entrée, décomptes exacts (0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW), aucune entrée passée réécrite sauf le remplacement de R506 par R507.
6. **Propagation** : le symptôme corrigé (R506, « sans effet », `13 mutations`, `7 règles`) subsiste-t-il ailleurs dans la fiche ou dans `99-3-validation-prompt-p1.md` et `-p2.md` (grep de la valeur) ?

Pour chaque finding : sévérité (CRITICAL, HIGH, MEDIUM, LOW), preuve `chemin:ligne` avec extrait (`grep -nF` pour toute absence affirmée), remède minimal. **Termine par la liste des axes exercés et non exercés** ; un « 0 finding » sans cette liste ne compte pas.
