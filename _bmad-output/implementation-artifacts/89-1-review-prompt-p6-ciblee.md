# Prompt — revue de code P6 de la story 89-1, passe ciblée, une lentille

Tu relis, en **passe ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la
remédiation de la P5** de la story 89-1 (lot de paiements pain.001 transmis : annulation, état inconnu
après restauration ; Kesh, comptabilité suisse, Rust/Axum, SvelteKit 5). Une seule lentille, contexte frais, rapport
en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-89-1`.

1. **Le commit ciblé** : `git -C /home/gcorbaz/devel/kesh-89-1 show 4123c18b8`. Il touche
   `frontend/src/lib/features/payment-batches/payment-batch-helpers.ts` (`downloadWarningKind` : `confirmed` testé
   en premier, avant `downloaded` et `unknown`) et son Vitest, un commentaire de `frontend/src/routes/(app)/payment-batches/[id]/+page.svelte`, le manuel
   (`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`), le Change Log et le Dev Agent
   Record de la fiche.
2. Pour le contexte seulement : `payment-batch-helpers.ts` en entier, les composants qui appellent
   `downloadWarningKind` (`git grep -n downloadWarningKind`), les quatre catalogues i18n des textes d'avertissement.
3. Le rapport P5 `/home/gcorbaz/devel/kesh-gate-logs/e89/89-1/revue-P5-ciblee.md`, **après** ta propre lecture.

## Axes

1. **Régression du correctif** : l'ordre `confirmed` avant `unknown` change-t-il l'avertissement d'un autre état
   (lot `generated` inconnu, lot `cancelled`, lot confirmé déjà téléchargé, lot confirmé jamais téléchargé) ? Le texte
   affiché dit-il encore « ne le déposez pas » à chaque cas où un dépôt ferait payer deux fois (règle P1 : un double
   virement doit être impossible) ?
2. **Le test neuf** peut-il rougir sur ce qu'il annonce ? Couvre-t-il les trois états d'un lot confirmé (jamais
   téléchargé, téléchargé, inconnu) et le lot créé téléchargé ?
3. **Manuel contre code** : les deux phrases modifiées décrivent-elles exactement ce que l'écran affiche, dans chaque
   état ? Lis les `.tex` ; le PDF n'est pas régénéré sur la branche (règle des PDF), ne le cherche pas.
4. **Compte rendu** : le Change Log P4 de la fiche dit-il vrai (fichiers, décomptes) ? Recompte depuis le diff.

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucun fichier temporaire ;
  aucune redirection (`>`, `>>`, `tee`, `2>`, `&>`).
- Aucun `rm`, `kill`, `pkill` ; aucun `git` qui écrit (`commit`, `checkout`, `reset`, `stash`, `push`…).
- **Rien qui compile ou exécute** : ni `node`, `npm`, `npx`, `python3`, `cargo`, `docker`, `mariadb`, `curl`, `make`,
  `bash -c`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun script du dépôt ou de `kesh-gate-logs`. Aucune
  commande `gh`, aucun accès réseau.
- Permis : `git show`, `git diff`, `git log`, `git grep`, `grep`, `sed -n`, `cat`, `ls`, `find` (sans `-exec`), `wc`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (double paiement possible, écriture fausse, perte de données), HIGH (comportement faux visible, promesse
fausse du manuel sur un geste risqué), MEDIUM (comportement faux sans risque, test qui ne prouve pas ce qu'il dit),
LOW (texte, style, angle mort mineur). Pour chaque finding : identifiant (`T1`…), sévérité, fichier et ligne, preuve
copiée, scénario, correctif, dans ou hors périmètre.

Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e89/89-1/revue-P6-ciblee.md`. Il commence par le décompte
`C/H/M/L`, puis les findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans
cette liste ne compte pas.
