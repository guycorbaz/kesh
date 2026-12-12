# fix-2069 — validation de la fiche, P2 (passe complète, Sonnet, contexte frais)

Tu valides, en adversaire, la fiche `_bmad-output/implementation-artifacts/fix-2069-longueur-mot-de-passe.md` (issue #2069 : trois écrans imposent 12 caractères en dur alors que le serveur applique `KESH_PASSWORD_MIN_LENGTH`), selon le workflow `bmad-create-story` en mode *validate* (invoque le skill, étapes dans l'ordre). Deuxième passe, après la remédiation `fe35ae10c` de la P1 (rapport `/home/gcorbaz/devel/kesh-gate-logs/fix2069/validation-P1.md`, à lire APRÈS ta propre lecture) : vérifie que chaque constat est fermé et cherche ce que la remédiation a introduit. Décisions de Guy du 2026-12-12, qui ne se rouvrent pas : repli à 12 tant que la longueur n est pas lue (remplace un repli permissif), R1013 nomme aussi la récupération par e-mail ; Q2 et Q4 retenues par l orchestrateur. La story `2067` (même v0.27.0, branche `story/2067-rester-connecte`) touche aussi `/health`, les drapeaux du frontend et le décompte des champs de `/health` au manuel : signale tout recoupement non déclaré. Lis d'abord `CLAUDE.md` en entier (« Kesh se juge comme exposé à Internet », Versions de l'API, « Toute règle visible s'écrit au manuel », Review Iteration Rule, « Les cas rares s'écrivent »).

Worktree : `/home/gcorbaz/devel/kesh-fix2069`, branche `fix/2069-longueur-mot-de-passe`. Décision de Guy du 2026-12-12 : correction pour la v0.27.0, les écrans appliquent la longueur réglée, `R1013` reste. 

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Inventaire** refait depuis le symptôme (toute longueur minimale codée côté frontend et serveur : `12`, `MIN_PASSWORD`, `minlength`, `validate_password`, messages i18n), sans partir de la liste ; oubli ou mauvais classement = constat.
2. **`/health`** : contrat réel (réponses 200 et 503, champs, consommateurs : frontend, sonde Docker, supervision, manuel « cinq champs », `installation.tex:207`, `docs/api-external.md`), ajout `c` justifié ; divulgation acceptable sous la règle d'exposition à Internet.
3. **Lecture côté frontend** : `+layout.svelte`, `pollHealth`, ordre d'arrivée (l'écran peut-il s'afficher avant la réponse ?), store et setter bornés, repli en cas d'échec (Q1) sûr et sans contournement de la règle serveur.
4. **Comptage en points de code** : la fonction unique compte-t-elle comme le serveur (`password::validate_password`, lis-la : caractères Unicode, graphèmes, octets) ? Le « défaut distinct » de la page des utilisateurs est-il réel ?
5. **i18n** : clés `setup-password-min`, `auth-recovery-password-min` à `{ $min }` dans les quatre locales, replis Svelte, `sitesTotal`, `CLES_RELEVEES`, gardes de catalogue.
6. **Critères d'acceptation, tests et mutations** : réglage à 8 et à 16 couverts ; chaque test rougirait sans le code gardé.
7. **Manuel** (`docs/manual/fr/`, PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : R1013 devient vraie ; `/health` à six champs partout où il est décrit ; marqueurs libres sur toutes les branches distantes ; aucune promesse fausse.
8. **Angles morts** et **questions** : bien posés, recommandation motivée.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix2069/validation-P2.md` (bilan chiffré, axes exercés et non exercés, constats, recommandation). Réponse finale : bilan en dix lignes.
