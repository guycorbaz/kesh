# fix-1847 — validation de la fiche, P2 (passe complète, Sonnet, contexte frais)

Tu valides, en adversaire, la fiche de la story de correction `fix-1847` de Kesh (`_bmad-output/implementation-artifacts/fix-1847-nom-sauvegarde.md`), selon le workflow `bmad-create-story` en mode *validate* (invoque le skill, étapes dans l'ordre). Deuxième passe, après la remédiation `f785da536` de la P1 (rapport `/home/gcorbaz/devel/kesh-gate-logs/fix1847/validation-P1.md`, à lire APRÈS ta propre lecture) : vérifie que chaque constat de la P1 est fermé, et cherche surtout ce que la remédiation a pu introduire (nouveaux AC-10 et AC-11, repli `installation` si la société est introuvable, place de la lecture par rapport à `backup_lock`, marqueur R1268). Réponses de Guy du 2026-12-12 inscrites : Q1 sans objet (Kesh est mono-société), Q2 non, Q3 non ; elles ne se rouvrent pas. Le tiret initial de `slugify` est tracé en #2068. Lis d'abord `CLAUDE.md` en entier (§ Review Iteration Rule, « Les cas rares s'écrivent », § Qualité du code, « Toute règle visible s'écrit au manuel », § Versions de l'API).

Worktree : `/home/gcorbaz/devel/kesh-fix1847`, branche `fix/1847-nom-sauvegarde` (partie de `main`, v0.26.1). Issue : #1847 (`gh issue view 1847 --comments`, lecture seule). Décision de Guy du 2026-12-02, confirmée le 2026-12-12 : `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, jeton sûr, repli `installation`, heure de Zurich. Elle ne se rouvre pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Inventaire des sites** : refais-le toi-même depuis le symptôme (`grep -rn "keshbackup\|kesh-installation" crates frontend/src frontend/tests scripts docs/manual`), sans partir de la liste de la fiche ; chaque site « change » ou « ne change pas, parce que » ; un site oublié ou mal classé est un constat. Vérifie la prémisse « la rétention et la purge retrouvent les fichiers du serveur par expression régulière ».
2. **Réutilisation** : `crate::util::slugify` (comportement réel : coupe, caractères, repli, tiret initial), `kesh_core::horloge::heure_suisse`, `build_content_disposition` (encodage, caractères refusés) : la fiche les décrit-elle exactement ?
3. **Société nommée** (Q1) : ce que fait `get_company_for` pour un administrateur, une clé d'API, une installation multi-sociétés ; la recommandation est-elle sûre ?
4. **Contrat de l'API** (Q3) : le nom dans `Content-Disposition` est-il documenté quelque part (`docs/api-external.md`, OpenAPI, manuels, guide) ? Lecture `c` justifiée ?
5. **Critères d'acceptation** : testables, complets (nom, repli, heure de Zurich, longueur, en-tête encodé), aucun en contradiction avec la décision.
6. **Tests et mutations** prévus : chacun rougirait sans le code qu'il garde.
7. **Manuel** (`docs/manual/fr/`, PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible écrite ; marqueurs R1263-R1267 libres sur toutes les branches distantes ; aucune promesse fausse ; ni numéro d'issue ni « depuis la version ».
8. **Angles morts** : chacun est-il vraiment rare et sans effet sur les données ? Le tiret initial de `slugify` : à tracer en issue (hors périmètre) ?
9. **Questions au Project Lead** : bien posées, recommandation présente, aucune tranchée à la place de Guy.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix1847/validation-P2.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.
