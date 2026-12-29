Tu es la passe **P1** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**86-3** de l'Epic 86 de Kesh (« TDFN et taux forfaitaires »). Contexte frais : tu ne connais pas les passes
précédentes, sauf par le Change Log de la fiche. Mode : **passe complète (P1)**.

Lis d'abord en entier `<journal de l'epic>/consignes-communes.md` et respecte-le à la lettre.

Worktree : `<worktree de l'epic>` (branche `epic/tva-6-tdfn`). Fiche : `_bmad-output/implementation-artifacts/86-3-saisie-tdfn-parts-activites.md`.

Mission :
1. Revue adversariale de la fiche contre (a) la conception et ses annexes (§ 0, § 1.1, § 1.3, § 1.4, § 1.6, § 2, § 3.1,
   § 5, § 6.3, § 9, § 11, § 12 « TVA-6 », addendum du 2026-12-05 ; `droit-tva.md`, en particulier § 11 « à
   confirmer » ; `codes-tva-final.md`), (b) le fichier d'epic `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`
   (noms partagés) et le registre `epic-86-choix-autonomes.md`, (c) le code réel du worktree (chaque affirmation de la
   fiche sur le code se vérifie au `grep -nF`, ligne citée), (d) les fiches dont elle dépend (sœurs de l'Epic 86 :
   86-1-activites-taux-nets-serveur.md, 86-2-activites-taux-nets-ecran.md, 86-4-documents-tdfn.md, 86-5b-formulaire-tdfn-ecran.md, 86-6-taux-forfaitaires.md, 86-7-ecriture-decompte-tdfn.md, 86-8-transitions-methode.md ; Epics 81 à 84 et 88 `8x-*.md` ; Epic 85 dans `<worktree de l'Epic 85>` en lecture seule, si
   ses fiches existent) : ce qu'elle en attend existe-t-il, sous ce nom et cette forme ? (e) le `CLAUDE.md` (P1–P8 si
   migration, i18n quatre locales, manuel, captures, E2E, API externe, audit, RBAC, multi-société, splitting).
   Cherche : AC non testables ou contradictoires, oublis, **règles propres à un utilisateur** (interdit : conception
   générique — méthodes, périodicités, convenu et reçu), **erreurs de droit** et constantes non confirmées hors de
   `kesh_vat::droit` ou écrites deux fois, un refus là où la conception dit « signaler », un appariement qui créerait
   au lieu de proposer, une ligne de TVA en TDFN, un nom de code du jeu suisse en dur, un chemin d'écriture oublié, un
   gel contourné, DRY (le symétrique existe peut-être déjà), ce que les Epics 81 à 84 ont déjà posé et que la fiche
   referait.
   Axes imposés de cette passe : arbitrage de l'orchestrateur : Q-3-5 tranchée dans le sens de 86-6 (Q-6-2) — l'art. 86 OTVA (10 % et caducité) est une règle de la TDFN, les avertissements ne valent pas pour le taux forfaitaire : aligne la fiche ; dérogation à la règle de splitting (six modules) ; C-3-8 (écart au tableau des stories : parts non affichées au formulaire d'écriture) ; cohérence avec 86-1 maintenant écrite (lectures find_for_activity_year, list_for_company_year, constantes de droit, own_rate, C-1-10 qui pose déjà VAT_NET_RATE_METHOD_MISMATCH) et 86-2 (emplacement des parts) ; droit art. 86 OTVA ; aucun refus là où la conception dit avertir.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent
   d'une remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<journal de l'epic>/86-3-validate-p1.md` : findings, **liste des axes exercés et de ceux non
   exercés**.
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple) dans la fiche ; après
   chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une question produit va dans la
   section des choix de la fiche (`C-3-<n>`, `Q-3-<n>`, numéros neufs). Une incohérence d'une **autre** fiche se
   signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P1 » : décompte C/H/M/L, mode (« passe complète » ou « passe
   ciblée »), sans nom de modèle, ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe
   rend 0 finding au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon
   laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Copie ce prompt, chemins de station retirés (aucun `<chemin de station>`),
   dans `_bmad-output/implementation-artifacts/86-3-validation-prompt-p1.md`. Commit :
   `docs(86-3) : validation P1` (la fiche et ce prompt, chemins exacts : `git add <chemins> && git commit -m "…" -- <chemins>` ;
   si `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push. Lentille de validation : aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans `<journal de l'epic>/done/86-3-validate-p1.md` (en dernier) : décompte
C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de splitting
éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final de la fiche, SHA du commit.
Rends-le aussi.
