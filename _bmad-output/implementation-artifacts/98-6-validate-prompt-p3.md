# 98-6 — validation de la fiche, P3 (passe complète, Opus, contexte frais)

Tu valides, de façon adversariale, la fiche de la story 98-6 de Kesh (champ de date au format suisse, issue #1978) avant son développement. Worktree `/home/gcorbaz/devel/kesh-98-6` (branche `story/98-6-champ-de-date-suisse`, partie de `epic/100-socle-interface-suite`). Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code, « Les cas rares s'écrivent »), puis la fiche `_bmad-output/implementation-artifacts/98-6-champ-de-date-suisse.md` en entier : les décisions de Guy du 2026-12-11 (Q1 à Q5 ; Q3 : année toujours sur quatre chiffres) font foi, ne les remets pas en cause.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Prémisses au code** : chaque fichier:ligne cité par la fiche existe et dit ce qu'elle dit (champs de date des deux écrans pilotes, `formulaire des projets` de la 98-5, filtres des Factures et `sortieDeFiltre`, `estDateStockable`, utilitaires de `shared/utils`, `type="date"` restants : recompte `grep -rnF 'type="date"' frontend/src`).
2. **Règles d'analyse** : complètes et non contradictoires (séparateurs, ISO, jour/mois sur un ou deux chiffres, année sur quatre, 1000 à 9999, calendrier réel, espaces, vide) ; chaque règle a son test et sa mutation.
3. **Comportement** : lecture au `blur` et à Entrée ; `commit()` à l'envoi (boutons qui font `preventDefault` sur `mousedown`) ; valeur gardée et drapeau `invalide` ; message ; focus ; filtre des Factures qui garde sa dernière date ; aucun envoi d'une date illisible au serveur ; le formulaire des projets refuse-t-il l'envoi tant qu'un champ est illisible ?
4. **Accessibilité et i18n** : libellé, `aria-invalid`, `aria-describedby`, indication du format ; clés dans les quatre langues ; `lint-i18n-ownership` (clés possédées par `components/ui` ou `shared`) ; `sitesTotal`.
5. **Garde** `dates-inventory.test.ts` : recense-t-elle bien les `type="date"` restants et échoue-t-elle quand un site s'ajoute ; une assertion vraie par construction ?
6. **Tests et mutations** : chaque critère d'acceptation tenu par un test qui rougirait sans le code ; mutations suffisantes.
7. **Manuel** (`docs/manual/fr/`, PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible listée par la tâche manuel (format, refus, message, pas de calendrier) ; aucun texte actuel qui promet le calendrier ou un autre format.
8. **Périmètre et splitting** : nombre de modules, découpage justifié ; angles morts assumés exacts ; notes de version ; recette visuelle couvrant chaque état.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/validation-P3.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P3

9. **Variantes simples retenues par Guy le 2026-12-11 au premier recyclage** (Change Log, dernière entrée ; remédiation `git diff 3ca7dcce6 cfe3bd865` ; rapports `validation-P1.md` et `validation-P2.md` à lire APRÈS ta propre lecture) : (a) plus de `reset()`, champs de date du panneau des projets recréés par `{#key}` sur un compteur d'ouverture (Nouveau, Modifier, Annuler) : tous les chemins d'ouverture et de fermeture du panneau sont-ils couverts (lis `settings/projects/+page.svelte`), `commit()` à l'envoi reste-t-il juste ; (b) « Depuis »/« Jusqu'à » comparés seulement si les deux dates sont lisibles, sur les deux écrans (`dateRangeError` de `invoices/+page.svelte`) ; (c) section « Dérogation règle de splitting » (story unique, décision de Guy). Ces choix ne se rouvrent pas : cherche seulement s'ils sont décrits de façon complète et cohérente, et tout défaut né de leur rédaction. Signale tout recyclage.
