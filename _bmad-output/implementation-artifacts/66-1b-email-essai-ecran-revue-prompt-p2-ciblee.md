# Revue de code P2 ciblée de la story 66-1b — prompt

Passe **ciblée**, contexte frais, une lentille : **le commit de correction des LOW de la revue P1**, `f72fcb91d`. Worktree
`/home/gcorbaz/devel/kesh-66-1b`. Lis le rapport P1 (`/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1b-revue-p1.md`),
`git show f72fcb91d`, le journal de la mutation M15 (`…/dev-66-1b/mutations/`), la capture 06 refaite
(`…/dev-66-1b/captures/`), le gate `/home/gcorbaz/devel/kesh-gate-logs/idefix/20261129-094245-story_66-1b-email-essai-ecran-tout/`.

Interdits : lecture seule ; aucun commit, push, `gh` qui écrit, build, test, `make`, script mutant.

Axes : (1) L2 : la puce du manuel (`admin-manual.tex`) dit-elle juste le comportement du code pour `INVOICE_PDF_HEADER_OVERFLOW` ?
(2) L3 : la région vivante annonce-t-elle « Envoi… » sans doubler l'annonce du résultat ? test et M15 prouvent-ils ? (3) L4 :
infobulle, harmonisation « e-mail » dans les quatre locales (sans toucher d'autre clé), capture 06 ; (4) défaut neuf introduit
par le commit ? Déclare les axes exercés et non exercés ; pour toute présence ou absence, copie la sortie de `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1b-revue-p2-ciblee.md`. Réponds par le décompte, court.
