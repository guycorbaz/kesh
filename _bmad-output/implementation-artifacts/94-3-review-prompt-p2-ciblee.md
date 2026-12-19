# Prompt — revue de code P2 de la story 94-3, passe ciblée

Passe ciblée, contexte frais, en français, sur la seule remédiation de la P1 : le dernier commit de code de la branche `story/94-3-frontend-dette-composants` (`git diff <tête de la P1 = 98cc98142>..HEAD`). La P1 (Opus) a rendu 0/0/0/7 ; son rapport est dans `kesh-gate-logs/e94/94-3/revue-P1.md`, à lire **après** ta propre lecture du diff.

## Axes, chacun à déclarer exercé ou non exercé

1. Les trois imports retirés (`EntryDocuments.test.ts`, `GeneralLedgerView.documents.test.ts`, `EntryDocumentsViewer.test.ts`) sont-ils vraiment morts ? Un `grep -nF` par symbole restant.
2. Le réexport de `formatInstant` est retiré de `reports.api.ts` : `grep -rnF "formatInstant" frontend/src` ne montre-t-il aucun importeur de `reports.api` ? L'assertion de `swiss-date.test.ts` est-elle retirée sans laisser d'import mort ?
3. L'assertion du nom `facture-F-2026-005.pdf` (`invoice-pdf-page.test.ts`) prouve-t-elle le nom, sans fragiliser le test (espion de `click` restauré par `restoreAllMocks`) ?
4. Doc-comment de `formatInvoiceTotal` replacé devant sa fonction, `dueToCentime` ayant gardé le sien ; commentaires de `swiss-date.ts`, `isExpired`, `balance.ts`, en-tête de `download.test.ts` : vrais au code ?
5. Fiche : la section « Les cinq issues » est-elle vraie au code et aux textes des issues (lecture seule) ? Le texte de recette dit-il exactement ce que montrent les captures ?
6. Manuel : `docs/manual/` (PDF compris, aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '`) ne dit rien de la libération de l'URL ni de l'ancre ; aucun passage ne contredit le code.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh` d'écriture, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non.
