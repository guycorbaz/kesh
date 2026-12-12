# 2067 — validation de la fiche, P1 (passe complète, Opus, contexte frais)

Tu valides, en adversaire, la fiche `_bmad-output/implementation-artifacts/2067-rester-connecte.md` (CR #2067, « Rester connecté sur cet appareil »), selon le workflow `bmad-create-story` en mode *validate* (invoque le skill, étapes dans l'ordre). Première passe. Lis d'abord `CLAUDE.md` en entier (« Kesh se juge comme exposé à Internet », Migration breaking policy P1-P8, « Toute règle visible s'écrit au manuel », Review Iteration Rule, « Les cas rares s'écrivent », splitting préventif, Versions de l'API).

Worktree : `/home/gcorbaz/devel/kesh-2067`, branche `story/2067-rester-connecte`. Décision de Guy du 2026-12-12, qui ne se rouvre pas : case « Rester connecté sur cet appareil » ; cochée, la session échappe à la durée d'inactivité mais **expire dans tous les cas au bout d'une durée absolue configurable** ; non cochée, rien ne change. Les questions Q1 à Q4 de la fiche sont ouvertes chez Guy : juge leur formulation et leurs recommandations, ne les tranche pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni docker, ni `sqlx`, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Sécurité** (axe principal) : l'échéance absolue s'impose-t-elle côté serveur à TOUTE requête, quels que soient le battement, le renouvellement, la rotation, plusieurs onglets, une horloge du navigateur fausse ? Aucun chemin ne la repousse (renouvellement, changement de réglage, restauration, import, clé d'API) ? Vol du cookie, poste partagé, rejeu d'un jeton tourné, CSRF, `SameSite`, `Secure` (la recommandation « ne pas exiger HTTPS » de Q2 est-elle défendable sous la règle d'exposition à Internet ? dis-le), révocations (déconnexion, mot de passe, désactivation, coupure de la fonction, restauration).
2. **Inventaire S1-S28** : refais-le depuis le symptôme (tout site qui lit ou écrit `expires_at`, `idle_exp`, la durée d'inactivité, le battement, `refresh_tokens`) sans partir de la liste ; site oublié ou mal classé = constat.
3. **Non-régression** : « non cochée = comportement actuel » prouvé par les tests existants sans toucher leurs assertions ; vérifie au code que la conception le permet.
4. **Migration** : nom et ordre (`20261212000001`, après une migration de l'Epic 80 non encore dans `main` : conséquence pour l'ordre des releases et l'équivalence de schéma), non breaking, P5 à P7, schéma de test, P8, `post_restore`.
5. **Critères d'acceptation** testables, complets, sans contradiction ; **tests et mutations** qui rougiraient sans le code gardé (dont l'échéance absolue après un battement et après un renouvellement).
6. **Frontend** : module d'inactivité non démarré pour une session marquée, diffusion aux autres onglets, avertissement « rester connecté » existant (#895) : cohérent ?
7. **Manuel** (`docs/manual/fr/`, PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible prévue ; marqueurs R1270-R1284 libres sur toutes les branches distantes ; `sec:duree-inactivite` et `configuration.tex:284` (« Aucune durée absolue ne borne la session d'un utilisateur actif ») à mettre à jour.
8. **Découpage** 2067a/2067b et **estimation** : tiennent-ils ? 2067b sans migration publiable seule ; 2067a seule laisse-t-elle un état incohérent pour l'utilisateur ?
9. **Questions au Project Lead** : bien posées, recommandation motivée, aucune tranchée à sa place.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/s2067/validation-P1.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : bilan en dix lignes.
