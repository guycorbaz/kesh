# Validation P2 de la fiche 53-5 (story de solde de l'Epic 53) — prompt

Tu fais la **passe P2 de validation** de la fiche `_bmad-output/implementation-artifacts/53-5-solde-dette-epic.md`, dans le
worktree `/home/gcorbaz/devel/kesh-53-5` (workflow `bmad-create-story`, mode *validate*). Contexte frais. Lis `CLAUDE.md`,
`docs/agents-orchestration.md` § 6, `_bmad-output/planning-artifacts/epic-53-ecritures-justes.md`, et les issues #1653, #1656,
#1657 (`gh issue view N --comments`).

Contexte : l'Epic 53 est réduit et se clôt avec une release des corrections P1 (décision du Project Lead du 2026-11-28). La
story de solde est plafonnée à trois issues de dette de l'epic (décision de Guy du 2026-11-23).

## Interdits

Lecture seule : tu n'écris **que** ton rapport. Aucune modification de fichier du dépôt, aucun commit, aucun push, aucune
commande `gh` qui écrit, aucun `scripts/prepare-release.sh` ni script mutant, aucun build, test, `npm`, `cargo`, `docker`.

## Axes (tous à exercer, et à déclarer exercés ou non)

1. Prémisses au code : chaque site cité (`fichier:ligne`) par `grep -nF` ; chaque issue encore ouverte au code.
2. Correctifs : justes, complets ; pour #1656, la phrase nouvelle dit-elle vrai pour **chaque** geste (create, update,
   archive_guarded, reactivate) ? Inventaire des sites non résolus.
3. AC et tests : chaque mutation nommée (M1 à M4) rougirait-elle vraiment ? La garde de #1657 n'est-elle pas vraie par
   construction ? Ses sondes négatives portent-elles sur le texte réel ?
4. Périmètre : plafond de trois issues, dette de l'epic seulement, aucune règle métier ni migration.
5. Manuel : `docs/manual/` (rien de visible ne change ? le confirmer), PDF aplati si un texte est cité.
6. Gates (deux modules : gate complet et E2E complet au dernier commit de code), `test_schema_guard.rs`, décomptes.

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/e53/s535/53-5-validation-p2.md` : findings numérotés avec sévérité et preuve ; décompte ;
axes exercés et non exercés. Réponds par le décompte et les findings au-dessus de LOW, en une ligne chacun.

## Contexte de la P2

La P1 (Opus) a rendu 0/0/3/9, remédiée au commit `e2a23f318` (rapport : `/home/gcorbaz/devel/kesh-gate-logs/e53/s535/53-5-validation-p1.md`). Passe complète en contexte frais : vérifie que la remédiation tient (forme de M3 qui compile et son équivalence ; limite complète de la garde dans AC-8 et AC-11 ; exception `kesh-db` des gates ; `blur()` de #1653 écarté avec sa raison ; cinq sites d'AC-6 ; diff d'AC-5 borné) et cherche ce que la P1 n'a pas vu. Signale tout défaut qui naîtrait d'un correctif précédent.
