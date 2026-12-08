# Prompt de la passe de validation P2 — fiche 77-13 (Comptabilité analytique, Export de souveraineté)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. La P1 (Opus) a rendu 0/0/6/8 ; tout a été remédié, et la remédiation a ajouté
des règles et trois fichiers au périmètre. Cherche partout, d'abord dans ce qui vient d'être écrit.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-13-analytique-exports.md` (branche
`story/77-13-analytique-exports`, à sa tête). Elle prépare la réécriture en langage clair de deux chapitres du manuel utilisateur
(`docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` et `exports-de-souverainete.tex`). **Tu juges la fiche, tu ne modifies rien.**

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*),
`docs/manual/guide-de-redaction.md`, la ligne 77-13 de `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`, puis la fiche, puis
les deux chapitres actuels. Ne lis le Change Log qu'après ton propre relevé : il dit ce que la P1 a trouvé, non ce qui est juste.

## Axes (pour chacun : **exercé** ou **non exercé**, avec ce que tu as lu)

1. **Remédiation de la P1** (`git diff 24504cd7d..HEAD`). Chaque règle changée contre le code : R005, R010, R016, R017, R020, R024 à R026, R031, R032,
   R034, R036, R037, R039, R045, R049 à R051 (analytique) ; R001, R007, R010, R015, R016, R018, R019 (export). Un remède écrit doit aboutir quand on
   suit le code ; un message cité doit être au catalogue fr-CH, mot pour mot, et être celui que l'écran montre.
2. **Archivage** : pour chaque écran qui porte un compte analytique (écriture, facture client, facture fournisseur, avoir, règlement, écriture manuelle,
   ventilation, règle, PayPal, Stripe, Wise), que se passe-t-il quand le compte est archivé ? Compare à R015 à R017, R049, R050.
3. **Inventaire** : OA01 à OA37, OE01 à OE34, preuve ouverte à la ligne citée, état et sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un finding.
4. **Règles omises** : droits, refus, bornes, effets sur les rapports, formats. Lis `routes/projects.rs`, `routes/exports.rs`,
   `exports/{global,metadata,csv_tables}.rs`, `repositories/{projects,project_reassignment}.rs`, `kesh-report/src/project_report.rs`,
   `services/rapports.rs`, et les écrans Svelte correspondants.
5. **Questions Q1 et Q2** : chaque fait est-il exact (écritures de vente, d'achat et de règlement, décision DC8, test cité, accès des clés) ? La question
   est-elle neutre et peut-on y répondre sans lire le code ?
6. **Périmètre ajouté** (D9, D1) : `tracabilite-journal-d-audit.tex` l. 72-73, `administration/securite.tex` l. 78,
   `administration/sauvegarde-et-restauration.tex` l. 133 et 234. Une seule phrase suffit-elle ? Un autre texte dit-il le contraire ?
7. **Promesses et AC** : rejoue P1 à P8 sur texte aplati (`tr '\n' ' ' < f | tr -s ' ' | grep -o…`). Chaque « Avant » est-il juste ? Chaque « 0 après »
   est-il atteignable avec les règles à écrire, messages d'écran compris ? Chaque AC se vérifie-t-il par une commande, sans en contredire un autre ?
8. **Numérotation, plan, décomptes** : 51 et 29 marqueurs, sans trou ni doublon ; chaque règle dans une section du plan ; tout renvoi R… de la fiche vise la
   bonne règle du bon chapitre (l'export a été renuméroté). Recompte l'inventaire et la colonne N depuis les tableaux.
9. **Étiquettes et recoupement** : chaque `sec:…` cité existe ou est déclaré neuf ; le tableau de la 80-1a est juste.
10. **Gardes** : G2, G4-bis, G4-ter, G18, G18-ter, G25, G26, G29 de `crates/kesh-api/tests/textes_coherents.rs`, et les autres lecteurs des manuels.
11. **Issues** (`gh issue view`, `gh issue list --state all --search`, lecture seule) : classement des issues citées, oubli éventuel.
12. **Manuel, PDF compris** : les autres chapitres de `docs/manual/fr/` contre la fiche et le code, sur `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' |
    tr -s ' '` et `admin-manual.pdf`, aplatis **avant** de greper. Chaque règle visible a-t-elle sa place au manuel ?

## Interdits

Aucun fichier modifié ni créé. Ni `cargo`, ni `npm`, ni `make`, ni `docker`, ni `scripts/prepare-release.sh`, ni aucun script qui écrit. Aucune
écriture sur GitHub (`gh issue create`, `comment`, `close`, `edit`). Pas de sous-agent. Permis : `grep`, `git log/diff/show`, `gh … list/view`, `pdftotext` vers
la sortie standard, `python3 -I scripts/langage-clair.py`.

## Rendu

Findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec la ligne de la fiche, l'extrait de code qui le prouve et la correction proposée. Un
finding CRITICAL ou HIGH qui affirme une absence se vérifie d'abord par `grep -nF`. Un cas rare qui ne fausse ni les comptes ni les données s'écrit
en une phrase ou se déclare angle mort : ne demande pas de code. Termine par le **compte C/H/M/L** et par la **liste des axes exercés et non
exercés** : sans elle, la passe ne compte pas.
