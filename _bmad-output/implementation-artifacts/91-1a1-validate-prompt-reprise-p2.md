# 91-1a1 — prompt de la passe de validation P2 de la reprise (Sonnet)

*Préparé le 2026-12-19, après la revalidation P1 (Opus, 0/1/9/4 ; rapport : `kesh-gate-logs/e91/91-1a1-revalidation-p1.md`). À lancer **après** la remédiation de la fiche par un autre agent, et après les réponses de Guy aux questions de H-1 et M-4 (et à la dérogation de M-3). Modèle : **Sonnet** (alternance : la P1 était sur Opus). Passe **complète**, en contexte frais (une première passe d'une boucle ne se cible jamais ; ici, la remédiation touche toute la fiche).*

---

Tu fais une passe de validation **complète** (`bmad-create-story validate`), en contexte frais, de la fiche
`/home/gcorbaz/devel/kesh-e91/_bmad-output/implementation-artifacts/91-1a1-parametres-onglets-libres.md`
(Epic 91, branche `epic/91-nettoyage-menu-parametres`, worktree `/home/gcorbaz/devel/kesh-e91`). Tu travailles en français soigné. Tu ne corriges **rien** : tu rends un rapport.

## À lire d'abord

- `/home/gcorbaz/devel/kesh-e91/CLAUDE.md` : § *Review Iteration Rule* (dont *Inventorier les sites NON RÉSOLUS*, *Propagation post-patch*, *Les cas rares s'écrivent*, *Recompter*), § *Règle de splitting préventif*, § *Fusions et fichiers communs*, § *Versions de l'API* (adresses sans redirection).
- `_bmad-output/planning-artifacts/charte-interface.md` (décisions de Guy des 2026-12-10 et 2026-12-15) et `charte-interface-ecarts.md` (§ *Écarts par écran*, lignes `/settings…` ; § *Regroupements en onglets (NA8)*).
- `_bmad-output/planning-artifacts/epic-91-nettoyage-menu-parametres.md`, `epic-97-parametres-onglets-tva-rappels.md`, et la fiche `91-1c-textes-qui-nomment-un-lieu.md` (règle de partage des textes, commande de relevé).
- Le rapport de la P1 : `/home/gcorbaz/devel/kesh-gate-logs/e91/91-1a1-revalidation-p1.md`, et le Change Log de la fiche (entrée de la remédiation). Tu vérifies que chaque finding de la P1 est traité **au code**, pas seulement dans le texte de la fiche.

## Axes obligatoires

1. **Existence** : chaque chemin, route, composant, `data-testid`, clé i18n, numéro de ligne et décompte cités existe et vaut ce que la fiche dit, sur la tête de la branche (`grep -nF`, `-F` obligatoire ; lecture directe pour un flux sur plusieurs fichiers). Recompte les décomptes depuis la source, avec leur périmètre : `it` et `describe` de `settings/settings-page.test.ts` et des autres fichiers de test touchés ; `SECTIONS_PARAMETRES` (`crates/kesh-i18n/src/loader.rs`) ; `sitesTotal`, `sitesNonResolus`, `relais` (`frontend/src/lib/shared/i18n-keys.test.ts`) ; lignes du § 12 (commande de relevé de la 91-1c restreinte à ses chemins) ; inventaire E2E du § 10.
2. **TVA** : les onglets et les cartes proposés couvrent **toutes** les pages de TVA (`/settings/vat`, `/settings/vat-codes`, `/settings/vat-rates`, et le décompte `/vat`, hors *Paramètres*), sans en perdre une ni laisser une carte visible à un rôle que sa page renvoie à l'accueil (#1884). Lis chaque `+page.ts` concerné.
3. **Charte** : conformité de la fiche à la charte (EP1/`PageHeader`, AC8, EP3, TE10, NA3, NA4, NA6, NA8, NA9, FO6/`DateInput`, § 14 *Composant neuf*, *Écran touché*, *Manuel*, *Déroger*) ; présence d'une section « Écarts laissés » avec ses issues ; dérogations écrites et datées. Vérifie les gardes d'inventaire de la charte qui nomment les fichiers touchés : `frontend/src/lib/components/ui/{gabarit,notice,formulaires,dates,tableaux}-inventory.test.ts`, `jetons-non-definis.test.ts`, `theme-contrastes.test.ts`.
4. **Adresses** : aucune redirection depuis une ancienne adresse si Guy ne l'a pas décidé (NA9, `CLAUDE.md` § *Versions de l'API*) ; le calcul de l'onglet courant (plus long préfixe à la frontière d'un segment) tient avec l'adresse choisie pour l'onglet par défaut.
5. **Recoupements** : Epic 97 (fichier d'epic) ; Epic 110 en cours, par `git diff --name-only origin/main...origin/epic/110-corrections-0271` et les branches `origin/story/110-*` (la 110-7 réécrit `settings/+page.svelte` : `adoptBankAccounts`, `refreshMaxLockDate`, `adoptCompany` sans troisième paramètre) ; toute autre branche distante `epic/*` ou `story/*` qui touche `frontend/src/routes/(app)/settings`, `users`, `+layout.svelte`, `lib/features/settings` ou les catalogues (`git branch -r`, puis `git diff --name-only origin/main...<branche>`).
6. **Splitting** : nombre de modules de production (crate, ou domaine `features/<d>`, `components/ui`, routes) ; plus de cinq déclenche le signal.
7. **Manuel** : `docs/manual/fr`, **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` (`admin-manual.pdf`, `user-manual.pdf`, `marketing-brochure.pdf`, `datasheet.pdf`). Relève les phrases qui nomment un emplacement de menu ou de *Paramètres* que la story rend faux (« Administration → Paramètres », « section Session », « Administration → Facturation / Utilisateurs », « Paramètres → TVA / Codes TVA / Taux de TVA », « Verrou de période »…), et vérifie que la remise de T10 à la 91-1c les couvre toutes, `securite.tex:41` et `:72` compris. La story n'écrit pas le manuel (décision de Guy du 2026-12-06) : un écart du manuel est un finding seulement s'il n'est ni remis à la 91-1c ni déclaré.
8. **Règles visibles** : chaque règle que la story crée ou déplace (qui voit, qui modifie, refus par adresse directe, interrupteur « rester connecté », verrou, cartes) figure dans la remise de T10, vérifiée au code, ligne citée.
9. **Tests** : chaque AC a un test qui rougit sous sa mutation ; aucun test existant qui monte une page démantelée ou qui reçoit une section n'est oublié (fichiers `*-load-error.test.ts`, `users-password-length-page.test.ts`, `email-templates-page.test.ts`…) ; aucune spec E2E du § 10 n'attend un état que la story supprime.

## Forme du rapport

Écris le rapport dans `/home/gcorbaz/devel/kesh-gate-logs/e91/91-1a1-revalidation-p2.md` (et nulle part ailleurs) :
- décompte CRITICAL / HIGH / MEDIUM / LOW ;
- chaque finding avec sa preuve (fichier et ligne, commande et sortie) et ce qu'il faut changer dans la fiche ;
- pour tout finding CRITICAL ou HIGH qui affirme l'absence d'un code ou la présence d'un anti-modèle : la ligne `grep -nF` qui le prouve ;
- la liste des axes **exercés et non exercés**, avec la raison de chaque axe non exercé. Un « 0 finding » sans cette liste ne compte pas comme passe ;
- les questions pour Guy, chacune avec ta recommandation.

## Interdits

Tu n'écris aucun fichier hors de `/home/gcorbaz/devel/kesh-gate-logs/e91/` (et seulement ton rapport et ses relevés). Tu ne modifies pas la fiche. Tu ne lances ni `cargo`, ni `npm`, ni `npx`, ni `docker`, ni `sqlx`, ni `scripts/prepare-release.sh`, ni `scripts/test-fast.sh`, ni `scripts/gate-ci.sh`, ni aucun script mutant ; ni `git commit`, `git push`, `git merge`, `git checkout`, `git stash`, `git reset` ; ni `gh` en écriture (issue, PR, commentaire, label) ; ni `kill`. Aucun sous-agent. `TMPDIR=/home/gcorbaz/devel/kesh-gate-logs/e91/tmp` ; rien sous `/tmp`.
