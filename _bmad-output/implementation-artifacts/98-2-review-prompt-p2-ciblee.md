# Prompt de la revue de code P2 ciblée — story 98-2

Passe **ciblée**, une lentille, **Haiku**, contexte frais, sur le **seul commit de remédiation** de la revue P1
(`git show <commit de remédiation>`, diff unique aplati). Ne lance aucun script mutant (`scripts/prepare-release.sh`, etc.) et n'écris aucun fichier.

## Lentille

Les deux LOW de la P1 sont-ils corrigés sans effet de bord ? L1 : chaque ligne de total de rapport (hors `VatReportView`, angle mort
assumé de la fiche) porte `border-text-muted` ; grepe `border-t` dans `frontend/src/lib/features/reports/*.svelte` et inventorie les
sites qui ne le portent pas, chacun justifié ou non. L2 : `flex-col` sur `Tooltip.Content` d'`AccountingTooltip.svelte` ne casse pas
la disposition (lecture du composant `ui/tooltip`). Le manuel (`docs/manual/`, PDF compris, aplati par
`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) dit-il autre chose sur les filets ou l'infobulle ?
Vérifie par `grep -nF` toute absence alléguée.

## Rapport

Findings par sévérité, et la liste des axes **exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
