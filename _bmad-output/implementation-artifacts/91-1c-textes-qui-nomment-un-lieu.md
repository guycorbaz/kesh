# Story 91-1c : les textes qui nomment un lieu de *Paramètres* ou d'*Administration*, réécrits hors de l'écran Paramètres

Status: backlog

> **Née de la validation P1 de la 91-1a1** (finding H-1, option « découper », décision de Guy du 2026-12-06 ; rapport
> `kesh-gate-logs/e91/91-1a1-validation-P1.md`). **Elle part dans la même release que la 91-1b**, qui retire du menu les
> entrées « Facturation », « Utilisateurs » et « Modèles d'e-mail » du groupe Administration : sans elle, tous les
> textes ci-dessous renverraient à un lieu qui n'existe plus. Elle part de la 91-1a1 fusionnée (les onglets existent)
> et vient avec la 91-1b, avant ou après elle dans la même release.
>
> **Couplage de release (validation P2 de la 91-1a1).** Les textes doivent être vrais **à la fin de l'Epic 91**, qui part
> en une seule release, et non entre deux stories de l'epic. **La 91-1a1, la 91-1b et la 91-1c partent ensemble** : la
> 91-1c ne peut pas sortir de l'epic à la coupure si la 91-1a1 ou la 91-1b y reste, et réciproquement. Le partage des
> textes avec la 91-1a1 est **clos** par la règle et la commande de relevé du § *Règle de partage* ci-dessous (identiques dans la 91-1a1) : chaque
> texte n'a qu'une story. **La fiche 91-1b n'existe pas encore** : le fichier d'epic lui impose ce couplage et le menu cible dont les textes dépendent.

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

Réécrire **tout texte, dans n'importe quel fichier versionné qui n'est pas à la 91-1a1** (règle du § *Règle de partage*), qui nomme un emplacement du menu ou de *Paramètres* : tous les « Administration → … » et tous les « Paramètres → … », au texte cible de la règle (menu cible de la 91-1b). Les points 1 à 9 listent les familles connues ; la **commande de relevé** fait foi. Le périmètre d'origine : tout texte **hors de l'écran *Paramètres*** qui cite « Administration →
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
   `routes/(app)/settings/opening-balances/+page.svelte`, `routes/onboarding/+page.svelte`. **Aucune exception** : la
   91-1a1 ne réécrit aucun de ces replis (règle du § *Règle de partage*).
6. **Catalogues** (quatre locales) : les clés de ces messages citant « Administration → Facturation / Utilisateurs /
   Modèles », dont celles qui désignent les comptes TVA (`error-settlement-vat-payable-account-is-receivable`,
   `vat-purchase-config-required`, `onboarding-done-todo-vat`) ; **la répartition avec la 91-1a1 est
   close** (§ *Règle de partage*), par la règle « une clé et son repli, ensemble, dans une seule story » ; elle porte aussi
   `error-fiscal-year-missing`, `opening-balances-locked-no-fiscal-year` et `onboarding-finalize-remedy-link`.
7. **`docs/api-external.md`** : 7 lignes portent un chemin (dont la l. 57, « Paramètres → Clés API » : **91-1c seule**, cible « Administration → Intégrations, onglet Clés API », M-1 de la P3). **Et deux
   documents de l'administrateur (M-3 de la P2)** : `.env.example` l. 160-162 et `crates/kesh-api/README.md` l. 47
   (« Administration → Paramètres, section Session ») deviennent « Paramètres → Utilisateurs » (le délai d'inactivité
   est dans l'onglet *Utilisateurs*).
7 bis. **G3** (`crates/kesh-i18n/src/loader.rs:1127-1158`, et son commentaire l. 1132) : réécrit avec la clé
   `invoice-default-revenue-account-unusable` et son repli `InvoiceForm.svelte` — il exige « Paramètres → Facturation »
   dans les quatre locales (la 91-1a1 ne le touche pas). Les entrées de `SECTIONS_PARAMETRES` que plus aucun texte ne cite
   se retirent ici (la 91-1a1 n'a fait qu'y ajouter les cinq onglets).
8. **« Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs »** (M-1 et Q9 de la 91-1a1 : « ok ») :
   réécrits en **« Paramètres → Facturation, carte *Taux de TVA* » (ou *Rappels débiteurs*)**, le chemin vrai à la fin
   de l'Epic 91 ; la **97-1** les réécrit ensuite en « Paramètres → TVA » et « Paramètres → Rappels ». Le manuel hors du
   chapitre *Paramètres* est à la 91-1c (point 9). Sites connus : `messages.ftl` fr-CH l. 401, 429, 4926, 4957-4959 et leurs replis
   (`VatPurchaseAssistant.svelte:270`, `FeeAccountMissingNotice.svelte:41`, `failed-proposal-label.ts:560-584`,
   `errors.rs:7094`) ; le test `SettleInvoiceDialog.test.ts:556` épingle l'un d'eux.

9. **Manuel hors du chapitre *Paramètres*** (la 91-1a1 n'écrit que ce chapitre) : les **92 lignes candidates** de la commande du § 11 de la 91-1a1, triées une à une (résolue, laissée à la 97-1 ou sans objet), dont les 37 « Administration → Facturation » (comptes TVA compris : `conformite-legale-suisse.tex:59`, `onboarding.tex:51`, `plan-comptable.tex:259`), les lieux des taux de TVA et des rappels, les « Administration → <entrée que la 91-1b déplace> » et « Paramètres → Clés API » (`securite.tex:69`, `gestion-de-votre-compte.tex:25`), et les légendes de capture qui nomment un lieu ; **PDF compris**, aplatis avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; la liste des lignes que la 97-1 reprend s'écrit au Dev Agent Record.

### Règle de partage et commande de relevé

Principe : les textes sont vrais **à la fin de l'Epic 91** (une seule release), non entre deux stories. Seuls les textes qui dépendent de l'Epic 97 (rappels, taux de TVA) doivent rester vrais au-delà : ils disent le chemin réel à la fin de l'Epic 91, « Paramètres → Facturation, carte… » ; la 97-1 les réécrit.

**Règle de partage (identique dans la 91-1a1 et la 91-1c ; elle remplace la table énumérée, qui fuyait : validation P3, H-1 et M-1).** Un texte appartient à la story qui possède **le fichier où il est écrit** ; on ne dresse plus la liste des textes, on applique la règle et la commande de relevé ci-dessous.

- **91-1a1** : les clés de catalogue que demandent **ses propres écrans** (`frontend/src/routes/(app)/settings/**` hors `opening-balances/`, `frontend/src/routes/(app)/users/**` et `frontend/src/lib/features/settings/**`), leurs replis, les tests qui épinglent ces textes, et **le seul chapitre du manuel qui décrit *Paramètres*** (`docs/manual/fr/chapitres/utilisateur/parametres.tex`, neuf).
- **91-1c** : **tout autre texte**, dans n'importe quel fichier versionné, qui nomme un emplacement du menu ou de *Paramètres*. Cela couvre tous les « Administration → … » (Facturation, Utilisateurs, Modèles d'e-mail, Comptes bancaires, Profils bancaires, Sauvegarde, Exercices, Plan comptable…) et tous les « Paramètres → … » : catalogues (clés demandées hors des écrans ci-dessus) et replis, Rust (production et tests), manuel hors du chapitre *Paramètres*, `.env.example`, README, `docs/api-external.md` (dont la l. 57, « Paramètres → Clés API », **à la 91-1c seule**), tests qui épinglent ces textes.
- Une clé de catalogue et son repli se réécrivent **ensemble**, dans la même story, celle qui possède le fichier du repli ; une clé demandée par un écran de la 91-1a1 est à la 91-1a1.
- **Texte cible** : le chemin réel **à la fin de l'Epic 91**, d'après le menu cible de la 91-1b (fichier d'epic, § *Menu cible de la 91-1b* ; A6). Forme préférée : le nom de la page sans chemin de menu (« la page Comptes bancaires »), qui survit à la tranche 2 ; à défaut, le chemin ci-dessous.

  | Texte actuel | Texte cible à la fin de l'Epic 91 |
  |---|---|
  | Administration → Facturation / Utilisateurs / Modèles d'e-mail | Paramètres → Facturation / Utilisateurs / E-mails |
  | Administration → Paramètres (, section Session / Comptabilité / Organisation) | Paramètres → Utilisateurs (délai d'inactivité) / Comptabilité / Organisation |
  | Administration → Comptes bancaires / Profils bancaires / Plan comptable / Exercices comptables / Soldes de départ / Comptes analytiques / Règles d'affectation | Référentiels → *même entrée* (groupe d'attente, A6) ; ou « la page … » |
  | Administration → Sauvegarde complète / Restaurer-Importer | Administration → Sauvegarde et restauration |
  | Administration → Serveur MCP / Envois ; Paramètres → Clés API | Administration → Intégrations (onglet Serveur MCP / Envois / Clés API) |
  | Administration → Export global | Administration → Export des données |
  | Paramètres → Exercices comptables / Verrou de période | la page Exercices comptables (verrou en tête) |
  | Paramètres → Comptes bancaires | la page Comptes bancaires |
  | Paramètres → Taux de TVA / Rappels débiteurs, et les comptes TVA | Paramètres → Facturation, carte *Taux de TVA* / *Rappels débiteurs* (comptes TVA : « Paramètres → Facturation ») ; la **97-1** les réécrit en « Paramètres → TVA » et « Paramètres → Rappels » |

- **Angles morts assumés** (écrits, non codés) : les migrations appliquées, qui ne se touchent pas (P8), dont le commentaire de `20261104000001_installation_settings.sql:3` ; les entrées par version (CHANGELOG, `mise-a-jour-de-kesh.tex`, annexe « Ce qui a changé ») ; `docs/kesh-specifications.txt`, spécification d'origine non réécrite ; les `Settings →` de GitHub (`docs/ci.md:200`, `website/README.md:38`), qui ne sont pas des lieux de Kesh.

**Commande de relevé** (part du symptôme, tout le dépôt versionné ; à relancer au T0 et avant chaque passe, sortie écrite dans le journal) :

```sh
git grep -InE '(Administration|Amministrazione|Paramètres|Settings|Einstellungen|Impostazioni) *(→|->|>|\$\\rightarrow\$) |(Administration|Amministrazione) → (Paramètres|Settings|Einstellungen|Impostazioni), (section|Abschnitt|sezione)|[Ss]ection \\?(emph|textbf)?\{?(Session|Comptabilité|Organisation)' -- . \
  ':(exclude)_bmad-output' ':(exclude)_bmad' ':(exclude).claude' \
  ':(exclude)crates/kesh-db/migrations' ':(exclude)CHANGELOG.md' \
  ':(exclude)docs/known-failures.md' ':(exclude)docs/change_request.md' \
  ':(exclude)docs/manual/*/chapitres/*/mise-a-jour-de-kesh.tex' ':(exclude)docs/manual/*/chapitres/utilisateur/annexes.tex' | wc -l
```

Exclusions motivées : `_bmad-output` et `_bmad` (fiches et cadre, qui citent les chemins sans les promettre) ; migrations (P8) ; historique (CHANGELOG, fichiers archivés, entrées par version). Sans le `| wc -l`, la commande rend les lignes, que la répartition ci-dessus trie par **chemin de fichier** (catalogues : par clé, selon qu'un écran de la 91-1a1 la demande). **Décompte du 2026-12-06 sur ce worktree : 555 lignes, dont 34 à la 91-1a1 et 521 à la 91-1c.**

| | 91-1a1 (34) | 91-1c (521) |
|---|---|---|
| Catalogues (quatre locales) | 8 | 280 (70 par locale) |
| Rust, production | 0 | 99 |
| Rust, tests | 0 | 22 |
| Svelte et TypeScript, hors tests | 10 | 36 |
| Tests unitaires du frontend | 16 | 9 |
| E2E | 0 | 13 |
| Manuel (`docs/manual/`) | 0 (le chapitre *Paramètres* est neuf) | 35 |
| `docs/api-external.md` | 0 | 7 |
| Autres documents (`docs/user-guide`, `.env.example`, `website/`, `docs/testing.md`, audit des migrations, `docs/kesh-specifications.txt`, `docs/ci.md`) | 0 | 20, dont les angles morts ci-dessus |

Un décompte brut, faux positifs compris : il se recompte au T0. Le relevé **part du symptôme** (les flèches), non d'une liste de fichiers ou de clés ; ce qu'il ne désigne pas (texte qui nomme le lieu sans flèche : « dans les paramètres », « la page Facturation », « section X » sans chemin) est l'ensemble des **sites non résolus** que le T0 inventorie, chacun résolu ou écrit comme angle mort.

## Dépendances

- **Après la 91-1a1** (les onglets existent ; les clés de ses propres écrans sont réécrites par elle).
- **Avec la 91-1a1 et la 91-1b, ensemble** (validation P2 de la 91-1a1) : la 91-1c ne sort pas de l'Epic 91 si l'une des
  deux y reste, et réciproquement ; les trois partent dans la même release. **Avec la 91-1b**, dans la même release : la 91-1b retire `nav-invoicing`, `nav-users` et `nav-email-templates` du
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
   Utilisateurs / Modèles d'e-mail » ni un lieu de *Paramètres* disparu ; chaque message nomme l'onglet qui existe ; **aucun « Administration → <entrée que la 91-1b déplace> »** ne subsiste (cibles de la table du § *Règle de partage*).
2. Aucun repli Svelte des autres domaines ne cite ces lieux, et chaque repli égale le catalogue fr-CH de sa clé.
3. Les quatre locales de chaque clé touchée sont réécrites, aux **textes cibles de la table** (§ *Règle de partage*) ; **G3
   est réécrit** vers « Paramètres → Facturation » et vert, G3-bis vert ; `.env.example` et `crates/kesh-api/README.md`
   disent « Paramètres → Utilisateurs ».
4. Les sept fichiers de tests Rust (et `SettleInvoiceDialog.test.ts`) épinglent les **nouveaux** textes ; aucune
   assertion n'est affaiblie.
5. « Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs » deviennent « Paramètres → Facturation, carte… »
   (catalogues, replis, Rust, test), le chemin vrai à la fin de l'Epic 91 ; la 97-1 les réécrit.
6. `docs/api-external.md` : les 7 lignes du relevé nomment l'onglet qui existe.
7. L'ensemble clos des sites du T0 est résolu ou déclaré angle mort ; **la commande de relevé du § *Règle de partage* ne rend plus que les lignes de la 91-1a1 (34 le 2026-12-06, recomptées) et les angles morts assumés** ; le grep de propagation sur `crates/`,
   `frontend/src`, `docs/`, les manuels (PDF compris, aplatis avant de greper) ne trouve plus aucun des lieux disparus.
8. **Manuel** : aucune phrase du manuel **hors du chapitre *Paramètres*** (écrit par la 91-1a1) ne cite un lieu disparu ou déplacé : les 92 lignes candidates sont triées (point 9), PDF compris ; cohérence avec les messages réécrits ici. Aucune règle visible neuve.

## Tâches

- [ ] **T0 — Relevé** : recompter chaque commande du tableau ; relancer la **commande de relevé** et répartir ses lignes par la règle (une clé et
  son repli ensemble) ; **exclure `crates/kesh-db/migrations/` de tout grep de propagation** (le commentaire de `20261104000001_installation_settings.sql:3` ne se touche pas : P8) ; relever les sites « (Administration → Paramètres, section Comptabilité) » d'`onboarding.rs` (l. 1395, 1987, 1992), qui deviennent « Paramètres → Comptabilité », et les commentaires de `session_settings.rs:2` et `lib.rs:432` (L-10 de la P3) ; inventorier les sites non résolus ; vérifier qu'aucune issue ne couvre déjà ces textes ;
  déclarer le signal de splitting.
- [ ] **T1 — Rust et catalogues** : messages, clés des quatre locales, tests Rust (points 1 à 4, 6) ; **G3 réécrit**
  (point 7 bis) ; clés partagées aux textes cibles de la table.
- [ ] **T2 — Replis Svelte** : points 5 et 8.
- [ ] **T3 — Guide de l'API, `.env.example` et README de `kesh-api`** : point 7.
- [ ] **T4 — Gates** : gate complet, `npm run check`, lint d'ownership i18n, tests unitaires du frontend ; E2E complet
  au dernier commit de code ; recette visuelle sans objet (aucun contrôle visible neuf ; un texte de refus se
  capture sur un cas réel si le gate le permet).
- [ ] **T5 — Manuel** : tri des 92 lignes candidates hors du chapitre *Paramètres* (point 9, AC 8), captures qui nomment un lieu, PDF compris.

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
- 2026-12-06 — **Validation P2 de la 91-1a1 (Opus) 0/1/5/7** ; recyclage constaté (M-1, M-2 et M-4 naissent du partage avec la 91-1c) : principe « vrai à la fin de l'epic » et partage clos avec la 91-1a1 (table du § *Partage clos*, couplage de release 91-1a1/91-1b/91-1c) ; la 91-1c reçoit G3, `error-fiscal-year-missing`, `opening-balances-locked-no-fiscal-year`, `onboarding-finalize-remedy-link`, `.env.example` et le README de `kesh-api` ; passe P3 (Sonnet) à suivre.
- 2026-12-06 — **Validation P3 de la 91-1a1 (Sonnet) 0/1/4/10 ; partage par règle et commande de relevé (l'énumération fuyait) ; passe P4 (Opus) à suivre.** La table énumérée est remplacée, à l'identique de la 91-1a1, par une règle (le texte appartient à qui possède son fichier) et une commande de relevé qui part du symptôme : 555 lignes le 2026-12-06, dont 521 ici (catalogues 280, Rust 99 + 22 de tests, Svelte et TypeScript 36 + 9 de tests, E2E 13, manuel 35, `docs/api-external.md` 7, autres documents 20). Entrent ici : tout « Administration → <entrée que la 91-1b déplace> » et « Paramètres → Clés API » (M-1 ; l. 57 de `docs/api-external.md` ici seule), le manuel hors du chapitre *Paramètres* (H-1 ; point 9), les sites « section X » d'`onboarding.rs` et l'exclusion des migrations (L-10).
