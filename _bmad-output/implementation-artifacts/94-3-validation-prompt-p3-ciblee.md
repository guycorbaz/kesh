# Prompt : validation P3 de la fiche 94-3 (frontend, dette des composants), passe ciblée

Passe ciblée, contexte frais, en français, **une seule lentille**, sur la seule remédiation de la P2 : le commit de remédiation P2 de la fiche 94-3 sur `epic/94-nettoyage-issues-simples` (le commit « 94-3 : validation P2 remédiée… », repéré par `git log --oneline -5`), c'est-à-dire `git show <ce commit> -- _bmad-output/implementation-artifacts/94-3-frontend-dette-composants.md` (les autres fichiers du commit sont le registre, l'epic le cas échéant et ce prompt). Modèle recommandé : Haiku (les passes précédentes : P1 Opus, P2 Sonnet) ; donner un diff unique aplati. La P2 a rendu son rapport dans `kesh-gate-logs/e94/94-3/validation-P2.md` (à lire **après** ta propre lecture du diff).

## La lentille

**Chaque affirmation ajoutée par la remédiation est-elle vraie au code, au manuel et au fichier d'epic, tels que le dépôt les porte ?** Les affirmations à contrôler, une par une, avec une sortie `grep -nF` ou `sed -n` citée pour chacune :

1. D2 et AC-2 : `invoice-reminder-fees-page.test.ts` simule-t-il `invoices.api` par une fabrique fermée aux lignes `:73-86`, et clique-t-il `invoice-download-pdf` à `:594` ? La commande de D2 (`grep -rlE 'vi\.mock\(.\$lib/features/invoices/invoices\.api' frontend/src` : 28 fichiers) puis son filtre `xargs grep -lE "invoice-download-pdf|downloadPdf|refreeze-button|fetchInvoicePdf|INVOICE_PDF_GONE"` rendent-ils **exactement** les deux fichiers annoncés ? `invoice-footer-padding-page.test.ts:56-68` et `invoice-display-page.test.ts:50-62` simulent-ils `getBlob` sans déclencher le téléchargement ?
2. D3 : `payment-batch-helpers.ts:80-87` est-il `formatBatchTotal` ? `grep -rn formatSwissAmount frontend/src` rend-il 74 lignes dans 24 fichiers ? `formatPrice` (`product-helpers.ts:22-35`) rend-il `String(d)` malgré son doc-comment ? Les trois sites de la règle `eq(round(2)) ? 2 : 4` (`open-items-labels.ts:27`, `settings/opening-balances/+page.svelte:532`, `homepage-charts.ts:278`) existent-ils ? `swiss-date.test.ts:26` n'épingle-t-il bien que les imports de `settlement-cancel-blocked.ts` ?
3. AC-3 : le grep de l'AC rend-il huit lignes de `*.test.ts` dans les quatre fichiers nommés ? D5 et `format.ts:354` : la phrase « Limites suivies » y figure-t-elle telle que citée ?
4. AC-6 : `grep -n "télécharg" docs/manual/fr/chapitres/utilisateur/*.tex` ne décrit-il ni la libération de l'URL ni l'ancre ? Le fichier d'epic : la ligne « 94-3 : #1527 recoupe #1819 » a-t-elle disparu de son § Recoupements, sans rien casser d'autre dans la phrase ?
5. Section *Dérogation règle de splitting* : treize domaines et « le téléchargement seul en touche onze » sont-ils vrais ? Seul `reports.api.ts` est-il commun à D1-D2 et D3-D5 ?
6. Le Change Log dit-il vrai sur ce qui a été corrigé (aucun finding écarté) ? D1 : `advanceTimersByTimeAsync` figure-t-il ?

Les autres axes (le remède lui-même, les décisions de la P1, les traductions, le texte arrêté par Guy) ont été passés en P1 et P2 : **non exercés ici**, à déclarer comme tels. Non exercé d'office : l'exécution des tests et la recette navigateur.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `mariadb`, `sed -i`, ni script du dépôt (`scripts/prepare-release.sh`, `scripts/langage-clair.py` et tout script mutant compris). Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée. Lecture de `gh issue view` interdite (l'état d'une issue se cite depuis la fiche, sans le vérifier ici).

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non exercés (liste exigée : un « 0 finding » sans elle ne compte pas).
