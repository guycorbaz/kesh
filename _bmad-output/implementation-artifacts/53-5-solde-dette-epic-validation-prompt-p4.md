# Validation P4 de la fiche 53-5 (story de solde de l'Epic 53) — prompt

Tu fais la **passe P4 de validation** de la fiche `_bmad-output/implementation-artifacts/53-5-solde-dette-epic.md`, dans le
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

`/home/gcorbaz/devel/kesh-gate-logs/e53/s535/53-5-validation-p4.md` : findings numérotés avec sévérité et preuve ; décompte ;
axes exercés et non exercés. Réponds par le décompte et les findings au-dessus de LOW, en une ligne chacun.

## Contexte de la P4

P1 (Opus) 0/0/3/9, P2 (Sonnet) 0/0/1/3, P3 (Opus) 0/0/1/5 remédiées ; F1 de la P3 (choix du lot) résolu par une **dérogation du Project Lead du 2026-11-28** (les trois P4 restent, #1580, #1590 et #1591 passent à l'Epic 67) ; dernier commit `3ef85694c`. Rapports dans `/home/gcorbaz/devel/kesh-gate-logs/e53/s535/`. Passe complète en contexte frais : vérifie que la remédiation des LOW de la P3 tient (limites (5) à (7) d'AC-11, six lignes et plage `:1221-1225` d'AC-6, précondition du lot B avant M3, #1655 et #1787 cités) et que la dérogation est écrite, puis cherche ce que les passes n'ont pas vu.
