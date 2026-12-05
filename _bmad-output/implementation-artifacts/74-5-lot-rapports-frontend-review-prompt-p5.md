# Revue de code de la story 74-5 — passe 5 (ciblée)

Même forme, mêmes interdits et même rapport que la passe 3
(`_bmad-output/implementation-artifacts/74-5-lot-rapports-frontend-review-prompt-p3.md`, à lire), braquée sur **le
seul commit `bf3938bc3`** (remédiation de la passe 4 : la liste noire `BG_SANS_FOND` remplacée par la liste blanche
`poseUnFond`), diff hors dépôt `kesh-gate-logs/s74-5/revue/diff-p4-remediation.patch`.

## Axes (à exercer tous, et à déclarer)

1. **`poseUnFond`** (`frontend/src/lib/shared/navigation/link-class.test.ts`) : la liste blanche refuse-t-elle tout
   jeton `bg-` qui ne pose pas de couleur de fond ? Admet-elle les fonds réellement employés par une balise `<a`
   du dépôt (relève-les par `grep`) ? La lecture des couleurs du thème dans `src/app.css` (regex `--color-<nom>:`,
   chemin résolu depuis le fichier de test) est-elle juste, et que devient la garde si `app.css` change de forme ? La
   regex de la palette (noms, nuances `50` à `950`) et celle des valeurs arbitraires de couleur sont-elles justes au
   regard de Tailwind 4 (`frontend/node_modules/tailwindcss/dist/`, lecture seule) ? L'opacité `/n` est-elle bien
   détachée ?
2. **Cas du test** : chaque cas ajouté discrimine-t-il (un cas qui passerait par construction est un finding) ?
3. **Change Log de la fiche** (entrée « Revue de code P4 ») : dit-elle vrai au code, à Tailwind et au journal
   `kesh-gate-logs/s74-5/revue/mutations-revue.log` ?
