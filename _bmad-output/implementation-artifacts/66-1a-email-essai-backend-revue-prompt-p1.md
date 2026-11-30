# Revue de code P1 de la story 66-1a (e-mail d'essai, serveur, #1771) — prompt

Passe **P1 de revue de code**, worktree `/home/gcorbaz/devel/kesh-66-1`, branche `story/66-1a-email-essai-backend` (workflow
`bmad-code-review`, couches Blind Hunter, Edge Case Hunter, Acceptance Auditor). Contexte frais. Lis `CLAUDE.md`,
`docs/agents-orchestration.md` § 6, la fiche `_bmad-output/implementation-artifacts/66-1a-email-essai-backend.md` (D7 à D11 ;
règle des refus simplifiée) et le diff `git diff 287deea33...3a7e5ed4d` (dernier commit de code). Mutations :
`/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/dev-66-1a/mutations/` ; gate :
`/home/gcorbaz/devel/kesh-gate-logs/idefix/20261128-202652-story_66-1a-email-essai-backend-tout/` ; captures du spécimen :
`…/dev-66-1a/captures/`.

Interdits : lecture seule ; aucun commit, push, `gh` qui écrit, script mutant, build, test.

Axes (déclarer exercés et non exercés) : (1) **sécurité** : aucun secret dans réponse, audit, journal (assainissement pour tous
les codes) ; route Administrateur seul, fermée aux clés ; cadence ; pas de relais ; (2) **le spécimen** : en-tête réel de la
société, jamais son IBAN ni QR-IBAN, `bank_accounts` jamais lu ; PDF des factures et avoirs inchangés (empreintes) ; (3)
**classification** selon D11 et les sept titres ; échéance ; `phase` hors du JSON ; (4) « rien dans les livres » (AC9) ; (5) chaque
AC et sa mutation (49 jouées : les preuves tiennent-elles ?) ; (6) écarts déclarés (messages de validation en français littéral,
`emit_audit` extrait, langue en majuscules) ; (7) `docs/api-external.md` et la phrase de `admin-manual.tex:3557` contre le code,
PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; note « depuis la v0.20.2 » : la release de l'Epic 66 suit la 0.20.2,
signale-le ; (8) gates contre journaux, commits.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1a-revue-p1.md` (findings, sévérité, preuve ; décompte ; axes). Réponds
par le décompte et les findings au-dessus de LOW, court.
