# Epic 90 — registre des choix autonomes

Tenu selon `docs/agents-orchestration.md` § 1 : mis à jour par union, un numéro en doublon se renumérote.

## Story 90-3 (#1876)

### C-90-3-1 — Les tests Rust qui comptaient sur les frais d'origine les reposent par SQL

- **Contexte** : sous la décision Q1 = A, le seed pose trois niveaux à 0.00. `dunning_reminders_e2e.rs` (`manual_reminder_level_jump_and_guards`, snapshot `40.00` du niveau 3) et `invoice_send_email_e2e.rs` (`seed_dunning`, frais 0/20/40) comptaient sur 20.00 et 40.00.
- **Retenu** : après le seed, un `UPDATE dunning_levels` pose les frais d'avant la story, sans désigner de compte. L'état des données est exactement celui que ces tests avaient avant la story ; leur sujet (rappels, aperçu, envoi) n'est pas le compte des frais.
- **Écarté** : désigner le compte par la fixture puis poser les frais par l'API — cela change la préparation de tests qui règlent des factures avec frais et pourrait déplacer ce qu'ils vérifient.
- **Réversible** : oui, préparatif de test seulement.

### C-90-3-2 — Les aides Playwright du compte des frais passent dans `helpers/api-fixtures.ts`

- **Contexte** : trois specs (`reminder-fees`, `montants-ambigus`, `dunning`) doivent désigner un compte avant de poser des frais. `feeIncomeAccount` et `setFeeAccount` vivaient dans `reminder-fees.spec.ts`.
- **Retenu** : déplacées dans `helpers/api-fixtures.ts`, avec une aide neuve `feeAccountAndSeededFees` (compte neuf, puis frais 20.00 et 40.00 aux niveaux 2 et 3). Règle DRY du `CLAUDE.md`.
- **Écarté** : recopier les aides dans chaque spec.
- **Réversible** : oui.

### C-90-3-3 — Version annoncée dans `docs/api-external.md`

- **Contexte** : la ligne neuve du tableau des codes porte « *(Depuis la vX.Y.Z.)* », comme ses voisines.
- **Retenu** : « v0.25.0 », le milestone de l'epic. Le numéro reste provisoire jusqu'au tag ; l'intégration le corrige s'il change (`git grep 'v0.25.0' docs/api-external.md`).
- **Réversible** : oui.
