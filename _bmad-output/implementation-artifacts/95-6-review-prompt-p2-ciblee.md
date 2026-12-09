# Prompt — revue de code P2 ciblée, Story 95-6

*Versionné le 2026-12-08. Passe ciblée (CLAUDE.md § « La passe ciblée ») : modèle Haiku, contexte frais, lecture seule, une seule lentille, braquée sur les seuls commits venus après la revue P1 (qui couvrait `819efeffa..4b6f7d153`).*

Worktree `/home/gcorbaz/devel/kesh-95-6`, branche `story/95-6-accueil-total-et-survol`. **Objet** : `git diff 4b6f7d153..HEAD` (aplati, un seul diff, à lire d'un bloc ; commits : remédiation P1 sauf M1, tests rouges de l'intitulé, intitulé visible). Rapport de la passe P1 : `/home/gcorbaz/devel/kesh-gate-logs/e95/95-6/revue-P1.md`. Fiche : `_bmad-output/implementation-artifacts/95-6-graphique-mensuel-total-et-survol.md`. Décision de Guy du 2026-12-08 : l'intitulé visible « Total de l'exercice » s'écrit au-dessus des deux grandes barres.

## Lentille unique : chasseur de régressions des remédiations

1. **Intitulé visible** (`MonthlyBarsCard.svelte`, `<p id="homepage-total-heading" aria-hidden="true">`) : nomme-t-il le résumé par `aria-labelledby` sans être lu deux fois ? Un `<title>` ou un `<desc>` redit-il encore « Total de l'exercice » ? `grep -nF "homepage-total-" frontend/src/lib/features/homepage/MonthlyBarsCard.svelte`. Une référence `aria-labelledby` vers un élément `aria-hidden` donne-t-elle bien un nom (règle accname) ?
2. **`<title>` racine devenu `<desc>`** (graphique mensuel, résumé) : plus aucun `<title>` enfant direct du `<svg>` du graphique et du résumé (l'anneau garde le sien, hors périmètre) ; `axe` reste vert au journal `kesh-gate-logs/e95/95-6/m1-e2e-homepage.log` (à lire, non à rejouer).
3. **Étiquettes d'axe au-delà de douze mois** : corps 18 et marge à 10 par caractère ; le test E2E 19b est-il capable de rougir (relis sa mesure : corps calculé × échelle du `viewBox`) ? la marge élargie fait-elle déborder un autre état (douze mois, plus de douze, graduations longues) ?
4. **Disposition** : l'intitulé ajoute une ligne à la colonne du résumé ; les captures `captures/*.png` (1280, 1440, 900, total négatif, tout à zéro, plus de douze mois, sept chiffres) montrent-elles un chevauchement entre l'intitulé et le montant du dessus ? Contre les textes : manuel, notes de version et fiche disent-ils ce que montrent les captures ?
5. **Textes** : clé `homepage-charts-total-title` (quatre locales, repli Svelte), `sitesTotal` (`i18n-keys.test.ts`), « Geschäftsjahres » ; titres de tests et commentaires périmés (`grep -rnF "une colonne" frontend/src/lib/features/homepage/`).
6. **Manuel (OBLIGATOIRE)** : `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` contre le code, **PDF compris**, aplati avant de greper : `pdftotext docs/manual/fr/user-manual.pdf /home/gcorbaz/devel/kesh-gate-logs/e95/95-6/p2-manuel.txt` puis `tr '\n' ' ' < p2-manuel.txt | tr -s ' '` vers un second fichier de ce dossier. L'ancienne phrase du survol est attendue dans le PDF (régénéré à la release) ; le `.tex` doit nommer l'intitulé, dire que la lecture d'écran n'est pas doublée, et ne rien promettre au clavier.
7. **Fiche** : la note de version dit-elle le bloc intitulé et la disposition ? Le Change Log nomme-t-il M1 résolu avec la date de la décision ? les modèles inscrits sont-ils ceux des étapes ?

## Ce que tu rends

Findings numérotés (CRITICAL/HIGH/MEDIUM/LOW), `fichier:ligne`, **preuve** (`grep -nF` ou extrait relu), correction proposée. **Liste des axes exercés ET non exercés** (les sept ci-dessus, un par un) : un « 0 finding » sans elle ne compte pas. Tout CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu. Rapport complet dans `/home/gcorbaz/devel/kesh-gate-logs/e95/95-6/revue-P2-ciblee.md` ; dernier message : le chemin, le bilan, une ligne par MEDIUM+.

## Interdits

N'écris aucun fichier hors `/home/gcorbaz/devel/kesh-gate-logs/e95/95-6/`. Aucune commande qui écrit dans le dépôt ou dans une base, ni qui compile ou exécute des tests : `scripts/*` (dont `scripts/prepare-release.sh`), `make`, `latexmk`, `git commit`/`add`/`checkout`/`stash`/`pull`/`push`, `sqlx`, `cargo`, `npm`, `npx`, `docker`, `gh` en écriture, SQL d'écriture. Autorisés : lecture, `grep`, `sed -n`, `git log`/`show`/`diff`, `gh api` en lecture, `pdftotext` vers le dossier des journaux.
