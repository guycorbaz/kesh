# Revue de code de la story 74-5 — passe 2 (complète)

Même lentille, mêmes interdits et même rapport que la passe 1 :
`_bmad-output/implementation-artifacts/74-5-lot-rapports-frontend-review-prompt-p1.md` (lis-le en entier et suis-le, avec
{N} = 2). Tu ne lis **pas** le rapport de la passe 1 ; le Change Log de la fiche le résume, et tu ne le prends pas pour
argent comptant.

Ajouts de cette passe :

- Le code à relire comprend aussi la remédiation de la passe 1, commit `8a0746742` (diff hors dépôt :
  `kesh-gate-logs/s74-5/revue/diff-p1-remediation.patch`) : `link-class.test.ts` (ouvertures non lues, guillemets
  simples, `{linkClass}` et `{...}` illisibles, `no-underline`, `bg-` sans fond, constante à côté d'une expression,
  « Exercice entier » ancré), `GeneralLedgerView.documents.test.ts`, `ReportPeriodHeading.test.ts` (neuf),
  commentaire de `sitesTotal`.
- **Axe 8 — régressions de la remédiation** : la garde des liens resserrée rejette-t-elle à tort un lien conforme
  du dépôt (faux positif masqué par une exception trop large) ou laisse-t-elle encore passer une forme non lue ? La
  regex des ouvertures (`OUVERTURE`) et celle des balises (`TAG`) partent-elles du même point dans tous les cas (un
  `<a` dans un texte, un attribut, une chaîne d'un gabarit) ? La liste `BG_SANS_FOND` est-elle juste au regard de
  Tailwind 4 ? Le test de rendu de l'en-tête discrimine-t-il ?
