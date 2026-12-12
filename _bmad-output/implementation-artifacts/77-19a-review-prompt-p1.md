# Prompt de la revue de code P1 — story 77-19a (Premier démarrage : le premier accès, manuel d'administration)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : première passe, jamais ciblée ni confiée à Haiku ; le
développement a été fait par Sonnet. Branche `story/77-19-admin-premier-demarrage` (worktree `/home/gcorbaz/devel/kesh-77-19`),
tête `9a22d7731`. Aucun code, aucune migration, aucun E2E : du `.tex` seulement. La 77-19b (e-mail et rappels) est **en attente**
(décision de Guy du 2026-12-12) : ses sections S4 à S8b ne sont pas à relire, mais ce qui y renvoie l'est.

## Mission

Relis en relecteur adversarial `git diff origin/main...HEAD -- docs crates` : `premier-demarrage.tex` (S1, S2, S3
`sec:break-glass`, S9, S10, S11, S11b, S12, S12b `sec:gerer-utilisateurs`), `securite.tex` (tableau des rôles,
`sec:rbac-permissions`), `depannage.tex:191`, `configuration.tex` (`sec:sortir-demonstration` et la phrase de T5),
`a-propos-de-ce-manuel.tex`.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*, « Une
promesse fausse dans la documentation », « Toute règle visible s'écrit au manuel »), `docs/manual/guide-de-redaction.md`, la fiche
`77-19a-admin-premier-acces.md` (AC, décisions, relevé fermé, Dev Agent Record) et `77-19a-inventaire-regles.md`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Règle par règle contre la source.** Pour chaque ligne possédée de l'inventaire, ouvre sa preuve (`crates/kesh-api/src/bootstrap.rs`,
   `config.rs`, routes `setup`/`onboarding`/`users`/`auth`, `crates/kesh-i18n/locales/fr-CH/messages.ftl`, le frontend
   `frontend/src/routes/setup`, `onboarding`, l'écran des utilisateurs) et dis, ligne lue, si la phrase est vraie, complète et sans
   excès. Messages recopiés mot pour mot ?
2. **Étape 0, non jouée par le développement.** Le Dev Agent Record avoue n'avoir rejoué ni le break-glass, ni `/setup`, ni la
   réinitialisation sur une installation jetable. Pour chaque phrase qui s'en réclame, établis-la **au code** (chemin complet :
   condition, message, effet) ; ce que le code seul ne tranche pas est un finding qui demande l'épreuve.
3. **D17 retirée.** Le développement a retiré « changer le mot de passe dans l'interface » au motif que Kesh n'a pas d'écran pour
   cela (la route `PUT /api/v1/auth/password` existe, `crates/kesh-api/src/lib.rs`, aucun appel dans `frontend/src`). Vérifie le
   motif ; le chapitre dit-il alors juste comment un utilisateur change son mot de passe (réinitialisation par l'administrateur,
   lien « mot de passe oublié », API) ? Toute règle de cette famille dite ailleurs (`premiers-pas`, manuel utilisateur) est-elle
   cohérente ? `R1309` libéré : le décompte des marqueurs (36) est-il juste, et unique dans le dépôt ?
4. **Le relevé fermé, non fait jeton par jeton.** Rejoue-le toi-même : chaque jeton du relevé de la fiche (valeurs, bornes,
   messages, étiquettes) greppé dans le `.tex` et dans la source.
5. **Renvois.** Chaque `\ref`/`\label` neuf ou retiré : greppe le dépôt entier (manuels FR, gardes `textes_coherents.rs`,
   `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, messages i18n qui citent un titre de section). Les
   étiquettes `sec:break-glass` et `sec:gerer-utilisateurs`, que la 77-19b citera, existent-elles une seule fois ?
6. **Recoupements.** La fiche demandait de lire les diffs des branches des epics 102, 101, 70 et 80 qui touchent ces écrans ou ces
   règles (`git diff origin/main...origin/<branche> -- docs/manual crates/kesh-api/src/routes frontend/src/routes`). Liste les
   branches existantes (`git branch -r`) et dis ce qui, dans ces diffs, rendrait le chapitre faux à leur fusion. Ne fais rien sur
   ces branches.
7. **Promesses et lecteur pressé.** Rien ne promet ce que Kesh ne fait pas ; un administrateur qui suit le chapitre ne peut pas
   laisser un compte d'urgence actif, un mot de passe par défaut, ou un rôle trop large sans le savoir.
8. **Manuel, PDF compris.** Compile une COPIE de `docs/manual` sous ton répertoire temporaire (`make admin`), aplatis le PDF
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), références indéfinies, débordements, commandes lisibles telles qu'on les tape.
9. **Guide de rédaction.** `python3 -I scripts/langage-clair.py mesure|structure|glossaire <fichier> --lignes 1-9999` sur les
   sections réécrites ; voix active, règle écrite une seule fois, ni version ni issue dans le corps, marqueurs uniques.
10. **Chiffres** du Dev Agent Record et de l'inventaire : recompte-les depuis la source.

## Interdits

- Aucune commande qui écrit dans le dépôt : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, de `sed -i`, de redirection
  vers un fichier du dépôt ; pas de `cargo`, `npm`, `docker` ; pas de `scripts/prepare-release.sh` ni d'autre script mutant.
  `make` seulement sur la copie. `scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`) est permis.
- Aucune écriture sur GitHub, aucun sous-agent, rien vers l'installation de production ; jamais de pkill/killall.

## Livrable

Un rapport dans `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/revue-P1.md` (seule écriture permise) : décompte **C / H / M / L** ;
chaque finding avec sévérité, fichier, ligne, preuve citée et correctif proposé ; puis les axes **exercés** et **non exercés**. Un
« 0 finding » sans cette liste ne compte pas. Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant
d'être rapporté.
