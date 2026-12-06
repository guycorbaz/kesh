# Story 91-1c : les textes qui nomment un lieu de *Paramètres* ou d'*Administration*, réécrits hors de l'écran Paramètres

Status: backlog

> **Née de la validation P1 de la 91-1a1** (finding H-1, option « découper », décision de Guy du 2026-12-06 ; rapport
> `kesh-gate-logs/e91/91-1a1-validation-P1.md`). **Elle part dans la même release que la 91-1b**, qui retire du menu les
> entrées « Facturation », « Utilisateurs » et « Modèles d'e-mail » du groupe Administration : sans elle, tous les
> textes ci-dessous renverraient à un lieu qui n'existe plus. Elle part de la 91-1a1 fusionnée (les onglets existent)
> et vient avec la 91-1b, avant ou après elle dans la même release.

*Fiche écrite le 2026-12-06 sur la branche `epic/91-nettoyage-menu-parametres`, par inscription d'une décision de Guy. C'est un **squelette** : le relevé ci-dessous se recompte au T0, la fiche se valide par `bmad-create-story validate` avant son développement. Epic 91. Issue : aucune à ce jour (**défaut de texte, P3** ; à ouvrir avec l'accord de Guy au kickoff de la story, après vérification qu'aucune issue ouverte ou fermée ne la couvre). Release visée : celle de la 91-1b (v0.25.0 si les deux sont closes à la coupure, sinon v0.26.0). **Aucune migration. Aucun changement du contrat de l'API** (seuls des textes de messages changent). **Aucun droit changé.***

## Story

En tant qu'utilisateur de Kesh,
je veux que chaque message, aide ou refus qui me renvoie à un réglage nomme le lieu où ce réglage se trouve vraiment,
afin de ne jamais être envoyé vers une entrée de menu qui n'existe plus.

## Contexte

- La **91-1a1** range *Paramètres* en cinq onglets (Organisation, Comptabilité, Facturation, E-mails, Utilisateurs) et
  réécrit les textes de ses propres écrans. La **91-1b** retire du menu « Administration → Facturation / Utilisateurs /
  Modèles d'e-mail ». Tout texte qui cite encore ces chemins devient une **promesse fausse**, que la règle du
  2026-12-05 veut corrigée vite.
- La validation P1 de la 91-1a1 (H-1) a montré que ces textes dépassent de loin les catalogues et le manuel : messages
  Rust, tests Rust qui les épinglent, replis Svelte des autres domaines, guide de l'API. Les inclure à la 91-1a1 aurait
  franchi la **règle de splitting préventif** (plus de cinq modules). Guy a choisi de **découper** (2026-12-06).

## Périmètre

Réécrire en « Paramètres → *onglet* » tout texte **hors de l'écran *Paramètres*** qui cite « Administration →
Facturation / Utilisateurs / Modèles d'e-mail », ou un lieu de *Paramètres* devenu onglet ou disparu. Une clé de
catalogue et son repli (Svelte ou Rust) se réécrivent **ensemble**, dans la même story.

1. **Messages de `kesh-api`** : `src/errors.rs`, `src/routes/onboarding.rs`, `src/routes/company_invoice_settings.rs`,
   `src/routes/invoice_pdf_service.rs`.
2. **`kesh-db`** : `src/errors.rs`, `src/repositories/company_invoice_settings.rs`.
3. **`kesh-qrbill`** : `src/pdf.rs`. **`kesh-seed`** : `src/lib.rs`.
4. **Tests Rust qui épinglent ces textes** : sept fichiers (`kesh-api/tests/` : `company_invoice_settings_postable_e2e.rs`,
   `designated_account_type_e2e.rs`, `invoice_echeancier_e2e.rs`, `invoice_pdf_e2e.rs`,
   `number_format_unrenderable_e2e.rs`, `onboarding_path_b_e2e.rs` ; `kesh-db/tests/invoices_validate_vat.rs`).
5. **Replis Svelte des autres domaines** : `InvoiceForm.svelte`, `WriteOffDialog.svelte`, `group-settlement-max.ts`,
   `VatPurchaseAssistant.svelte`, `OnboardingDone.svelte`, `OnboardingFinalizeScreen.svelte`, `premier-exercice.ts`,
   `failed-proposal-label.ts`, `notify.ts`, `routes/(app)/invoices/[id]/+page.svelte`,
   `routes/(app)/settings/opening-balances/+page.svelte`, `routes/onboarding/+page.svelte` (hors replis des écrans que
   la 91-1a1 réécrit elle-même).
6. **Catalogues** (quatre locales) : les clés de ces messages citant « Administration → Facturation / Utilisateurs /
   Modèles », dont celles qui désignent les comptes TVA (`error-settlement-vat-payable-account-is-receivable`,
   `vat-purchase-config-required`, `onboarding-done-todo-vat`) ; **la répartition clé par clé avec la 91-1a1 se fait au
   T0**, par la règle « une clé et son repli, ensemble ».
7. **`docs/api-external.md`** : 7 lignes portent un chemin (l. 57 « Paramètres → Clés API » est de la 91-1b).
8. **« Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs »** (M-1 et Q9 de la 91-1a1 : « ok ») :
   réécrits en **« Paramètres → Facturation »** pour l'intervalle ; la **97-1** les réécrit ensuite en « Paramètres →
   TVA » et « Paramètres → Rappels ». Sites connus : `messages.ftl` fr-CH l. 401, 429, 4926, 4957-4959 et leurs replis
   (`VatPurchaseAssistant.svelte:270`, `FeeAccountMissingNotice.svelte:41`, `failed-proposal-label.ts:560-584`,
   `errors.rs:7094`) ; le test `SettleInvoiceDialog.test.ts:556` épingle l'un d'eux.

### Relevé des sites (recompté sur ce worktree le 2026-12-06, à recompter au T0)

Motif commun : `P='Administration → (Facturation|Utilisateurs|Modèles)|Paramètres → (Exercices|Verrou|Session|E-mail|Comptes bancaires)'`.

| Ensemble | Commande | Résultat du 2026-12-06 |
|---|---|---|
| Rust, production | `git grep -cE "$P" -- 'crates/*/src/*' 'crates/*/src/**'` | 47 lignes dans 8 fichiers : `kesh-api/src/errors.rs` 24, `routes/onboarding.rs` 15, `routes/company_invoice_settings.rs` 1, `routes/invoice_pdf_service.rs` 1 ; `kesh-db/src/errors.rs` 3, `repositories/company_invoice_settings.rs` 1 ; `kesh-qrbill/src/pdf.rs` 1 ; `kesh-seed/src/lib.rs` 1 (plus 3 lignes de `kesh-i18n/src/loader.rs`, gardes à relire) |
| Rust, tests | `git grep -cE "$P" -- 'crates/*/tests/*'` | 19 lignes dans 7 fichiers (5, 4, 3, 3, 2, 1, 1) |
| Svelte et TypeScript, hors tests | `git grep -cE "$P" -- frontend/src \| grep -v '\.test\.\|\.spec\.'` | 18 lignes dans 12 fichiers (liste du point 5) |
| Guide de l'API | `git grep -nE "Administration → (Facturation\|Utilisateurs\|Modèles)\|Paramètres → " -- docs/api-external.md` | 7 lignes (l. 57, 669, 758, 764, 1435, 1726, 1727) |
| Catalogue fr-CH | `git grep -cE "$P\|Paramètres → (Taux de TVA\|Rappels)" -- 'crates/kesh-i18n/locales/*'` | 40 lignes fr-CH ; 32 portent « Administration → Facturation / Utilisateurs / Modèles » (recomptées avec `git grep -nE "Administration → (Facturation\|Utilisateurs\|Modèles)"`) ; une partie est à la 91-1a1 (T0) |
| Taux de TVA et Rappels | `git grep -nE "Paramètres → (Taux de TVA\|Rappels débiteurs)" -- crates frontend/src docs/api-external.md` | catalogue fr-CH l. 401, 429, 4926, 4957-4959 ; replis et un test listés au point 8 |

Le relevé du **motif** ne prouve pas la fermeture de la classe : au T0, inventorier aussi les sites qui **ne résolvent
pas** (textes qui désignent le lieu sans les mots du motif : « dans les paramètres », « la page Facturation »), chacun
résolu ou écrit comme angle mort assumé.

## Dépendances

- **Après la 91-1a1** (les onglets existent ; les clés de ses propres écrans sont réécrites par elle).
- **Avec la 91-1b**, dans la même release : la 91-1b retire `nav-invoicing`, `nav-users` et `nav-email-templates` du
  menu ; la 91-1c ne doit pas partir **après** elle dans une release ultérieure.
- **Avant la 97-1** (qui réécrit une seconde fois les comptes TVA, les taux et les rappels, en « Paramètres → TVA » et
  « Paramètres → Rappels »).
- Indépendante des 91-2, 91-4 et 91-5. **Recoupement** : la 91-5 (textes des refus) touche aussi `kesh-i18n` ; blocs
  distincts, le second arrivé résout.

## Modules (règle de splitting)

Code de production touché : `kesh-api`, `kesh-db`, `kesh-qrbill`, `kesh-seed`, `kesh-i18n` (catalogues), `frontend`
(replis, plusieurs domaines) : **six modules, au-dessus de la borne de cinq**. **Signal de splitting déclaré au Project
Lead** (règle de splitting préventif) : la validation de la fiche tranche, soit par **dérogation** (« Dérogation règle de
splitting » : pas de cycle, changements strictement textuels, **un seul motif mécanique** appliqué fichier par fichier,
revue par fichier), soit par découpage en deux stories (Rust et catalogues ; replis Svelte et guide de l'API). **Pas
de nouvelle règle métier** : le motif est le même partout.

## Critères d'acceptation (esquisse, à valider)

1. Aucun message de `kesh-api`, `kesh-db`, `kesh-qrbill` ni `kesh-seed` ne cite « Administration → Facturation /
   Utilisateurs / Modèles d'e-mail » ni un lieu de *Paramètres* disparu ; chaque message nomme l'onglet qui existe.
2. Aucun repli Svelte des autres domaines ne cite ces lieux, et chaque repli égale le catalogue fr-CH de sa clé.
3. Les quatre locales de chaque clé touchée sont réécrites ; G3 et G3-bis (`loader.rs`) sont verts.
4. Les sept fichiers de tests Rust (et `SettleInvoiceDialog.test.ts`) épinglent les **nouveaux** textes ; aucune
   assertion n'est affaiblie.
5. « Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs » deviennent « Paramètres → Facturation »
   (catalogues, replis, Rust, test) pour l'intervalle.
6. `docs/api-external.md` : les 7 lignes du relevé nomment l'onglet qui existe.
7. L'ensemble clos des sites du T0 est résolu ou déclaré angle mort ; le grep de propagation sur `crates/`,
   `frontend/src`, `docs/`, les manuels (PDF compris, aplatis avant de greper) ne trouve plus aucun des lieux disparus.
8. **Manuel** : aucune phrase du manuel ne cite ces lieux (la 91-1a1 réécrit le corps ; ce point vérifie la
   cohérence avec les messages réécrits ici). Aucune règle visible neuve.

## Tâches

- [ ] **T0 — Relevé** : recompter chaque commande du tableau ; répartir les clés de catalogue avec la 91-1a1 (une clé et
  son repli ensemble) ; inventorier les sites non résolus ; vérifier qu'aucune issue ne couvre déjà ces textes ;
  déclarer le signal de splitting.
- [ ] **T1 — Rust et catalogues** : messages, clés des quatre locales, tests Rust (points 1 à 4, 6).
- [ ] **T2 — Replis Svelte** : points 5 et 8.
- [ ] **T3 — Guide de l'API** : point 7.
- [ ] **T4 — Gates** : gate complet, `npm run check`, lint d'ownership i18n, tests unitaires du frontend ; E2E complet
  au dernier commit de code ; recette visuelle sans objet (aucun contrôle visible neuf ; un texte de refus se
  capture sur un cas réel si le gate le permet).
- [ ] **T5 — Manuel** : contrôle de cohérence (AC 8), PDF compris.

## Notes de version

- Les messages et l'aide qui renvoyaient à « Administration → Facturation », « Administration → Utilisateurs » ou
  « Administration → Modèles d'e-mail » nomment désormais l'onglet de *Paramètres* qui porte ces réglages.

## Décision datée

- **2026-12-06, Guy** (validation P1 de la 91-1a1, H-1) : option « **découper** » ; la story 91-1c est créée, elle part
  dans la même release que la 91-1b. M-1 et Q9 : « ok » (« Paramètres → Taux de TVA » et « Rappels débiteurs »
  réécrits en « Paramètres → Facturation » pour l'intervalle).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`backlog`) par inscription de la décision de Guy du 2026-12-06 (H-1 « découper », M-1 et Q9
  « ok ») ; relevé des sites recompté sur le worktree de l'Epic 91 ; signal de splitting (six modules) déclaré.
