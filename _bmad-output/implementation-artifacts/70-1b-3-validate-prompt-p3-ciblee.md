# 70-1b-3 — prompt de la validation P3, passe ciblée (Haiku)

Passe ciblée, contexte frais, en français, sur le **seul commit `c968e12c2`** (`git show c968e12c2`), remédiation de la P2 (Sonnet, 0/0/1/9 : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-3/validation-P2.md`, à lire **après** ta lecture du diff). Dépôt : /home/gcorbaz/devel/kesh-70-1b-3 ; fiche `_bmad-output/implementation-artifacts/70-1b-3-bouton-prix-catalogue.md`. Lis `CLAUDE.md` § Review Iteration Rule avant.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `npm`, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall.

## Lentille unique : la garde partagée et ses preuves

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. `prixCatalogueInactif` est bien UNE expression qui sert au `disabled` du bouton ET à la garde du gestionnaire ; aucune autre condition du gestionnaire n'est restée à part.
2. Chaque mutation de cette famille (N50 « garde retirée », N8, N14, N24 à N26) est tuée par le test que la fiche nomme : lis le test décrit et dis, pour chacune, pourquoi il rougirait (ou pourquoi non). N33 à N37 et les angles morts (ii), (iii) restent cohérents.
3. L1 : `getProduct` ne passe `call` que s'il est défini ; les assertions existantes de `frontend/src/lib/features/products/products.api.test.ts` (relis les l. 27 et 32 au code) restent vraies ; AC-1 (b) attend `(501, '2027-01-15', { retry: false })`.
4. Aucun défaut né du commit : cohérence de la fiche (AC, tâches, mutations, manuel, Q10-13 et Q10-14, angles morts du 401 et de `created`).
5. Manuel : les deux règles ajoutées (le bouton ne modifie que l'écran ; le message reste affiché) sont prévues dans `docs/manual/fr/` à l'endroit nommé, et ne contredisent rien d'existant (PDF aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-3/validation-P3-ciblee.md`. Réponse finale : le bilan en cinq lignes.
