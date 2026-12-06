# Story 91-1c : les textes qui nomment un lieu de *Paramètres* ou d'*Administration*, manuel entier compris

Status: backlog

> **⚠️ Ordre voulu par Guy le 2026-12-06 : la TVA d'abord.** Les Epics 81 à 83 du contributeur, avec la partie « gels » de
> l'Epic 88, entrent dans `main` **avant** l'Epic 91. **Le relevé de cette fiche se rejoue après eux et prend aussi leurs
> textes** : l'Epic 82 ajoute des « Administration → Facturation » dans des messages, au manuel et dans
> `docs/api-external.md`. Les décomptes ci-dessous (647 lignes, dont 612 ici) datent d'avant la TVA.

> **Née de la validation P1 de la 91-1a1** (finding H-1, option « découper », décision de Guy du 2026-12-06 ; rapport
> `kesh-gate-logs/e91/91-1a1-validation-P1.md`). **Elle part dans la même release que la 91-1b**, qui retire du menu les
> entrées « Facturation », « Utilisateurs » et « Modèles d'e-mail » du groupe Administration : sans elle, tous les
> textes ci-dessous renverraient à un lieu qui n'existe plus. Elle part de la 91-1a1 fusionnée (les onglets existent)
> et **se fait après la 91-1b** (décision de Guy du 2026-12-06), dans la même release.
>
> **Couplage de release (validation P2 de la 91-1a1).** Les textes doivent être vrais **à la fin de l'Epic 91**, qui part
> en une seule release, et non entre deux stories de l'epic. **La 91-1a1, la 91-1b et la 91-1c partent ensemble** : la
> 91-1c ne peut pas sortir de l'epic à la coupure si la 91-1a1 ou la 91-1b y reste, et réciproquement. **La fiche 91-1b n'existe pas encore** : le fichier d'epic lui impose ce couplage et le menu cible dont les textes dépendent.
>
> **Variante simple (décision de Guy du 2026-12-06, après la validation P4 de la 91-1a1).** La 91-1a1 ne fait que le
> code (onglets, adresses, redirections, ouverture du groupe Administration, clés de catalogue de ses propres écrans et
> leurs replis, tests, et les textes écrits dans ses propres fichiers). **La 91-1c reprend tous les autres textes, dont
> le manuel entier** : le chapitre *Paramètres* (neuf ou réécrit), les captures et leurs légendes, U5 et la question
> Q6 de `gestion-de-votre-compte.tex`, la légende de `comptabilite-multi-devises.tex:100`, et toutes les lignes du
> manuel qui nomment un lieu. Elle se fait **après la 91-1b** et décrit **l'état final en une fois** (droits de lecture
> de la 91-1b compris). La règle de partage, la table des textes cibles et la commande de relevé ne vivent plus que
> dans cette fiche.
>
> **Taille : coupe proposée à la validation.** La story grossit (sept modules et le manuel, § *Modules*). **À la
> validation de cette fiche, l'orchestrateur proposera au Project Lead de la couper en deux** : **91-1c**, les textes du
> logiciel (catalogues, Rust, replis, guide de l'API, README, `.env.example`) ; **91-1d**, le manuel. La coupe n'est pas
> faite ici.

*Fiche écrite le 2026-12-06 sur la branche `epic/91-nettoyage-menu-parametres`, par inscription d'une décision de Guy. C'est un **squelette** : le relevé ci-dessous se recompte au T0, la fiche se valide par `bmad-create-story validate` avant son développement. Epic 91. Issue : aucune à ce jour (**défaut de texte, P3** ; à ouvrir avec l'accord de Guy au kickoff de la story, après vérification qu'aucune issue ouverte ou fermée ne la couvre). Release visée : celle de la 91-1a1 et de la 91-1b (après la release de la TVA, à fixer). **Aucune migration. Aucun changement du contrat de l'API** (seuls des textes de messages changent). **Aucun droit changé.***

## Story

En tant qu'utilisateur de Kesh,
je veux que chaque message, aide ou refus qui me renvoie à un réglage, et chaque page du manuel, nomme le lieu où ce
réglage se trouve vraiment,
afin de ne jamais être envoyé vers une entrée de menu qui n'existe plus.

## Contexte

- La **91-1a1** range *Paramètres* en cinq onglets (Organisation, Comptabilité, Facturation, E-mails, Utilisateurs) et
  réécrit les textes de ses propres fichiers de code. La **91-1b** retire du menu « Administration → Facturation /
  Utilisateurs / Modèles d'e-mail », crée *Intégrations* et le groupe d'attente *Référentiels*, et élargit la lecture
  de TVA, Rappels et Facturation (A3). Tout texte qui cite encore les anciens chemins devient une **promesse fausse**,
  que la règle du 2026-12-05 veut corrigée vite.
- La validation P1 de la 91-1a1 (H-1) a montré que ces textes dépassent de loin les catalogues et le manuel : messages
  Rust, tests Rust qui les épinglent, replis Svelte des autres domaines, guide de l'API. Les inclure à la 91-1a1 aurait
  franchi la **règle de splitting préventif** (plus de cinq modules). Guy a choisi de **découper** (2026-12-06).
- La validation P4 de la 91-1a1 (deuxième recyclage) a montré que partager le manuel entre deux stories faisait écrire
  le même texte par l'une et par l'autre (M-2), et rendait faux, après la 91-1b, un chapitre que la 91-1b n'avait pas
  le droit de corriger (M-3). Guy a retenu la **variante simple** : tout le manuel ici, écrit une fois, après la 91-1b.

## Périmètre

Réécrire **tout texte, dans n'importe quel fichier versionné qui n'est pas à la 91-1a1** (règle du § *Règle de partage*), qui nomme un emplacement du menu ou de *Paramètres* : tous les « Administration → … » et tous les « Paramètres → … », au texte cible de la règle (menu cible de la 91-1b). Les points 1 à 10 listent les familles connues ; la **commande de relevé** fait foi. Une clé de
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
   est dans l'onglet *Utilisateurs*). **Et `docs/ci.md:153`** (`users.spec.ts` — `/users`), passé de la 91-1a1 le
   2026-12-06 : il nomme l'adresse que la 91-1a1 redirige.
7 bis. **G3** (`crates/kesh-i18n/src/loader.rs:1127-1158`, et son commentaire l. 1132, qui nomme encore `settings-invoicing-title`, clé que la 91-1a1 retire) : réécrit avec la clé
   `invoice-default-revenue-account-unusable` et son repli `InvoiceForm.svelte` — il exige « Paramètres → Facturation »
   dans les quatre locales (la 91-1a1 ne le touche pas). Les entrées de `SECTIONS_PARAMETRES` que plus aucun texte ne cite
   se retirent ici (la 91-1a1 y a fait entrer les deux onglets manquants et sortir `settings-bank-title`).
8. **« Paramètres → Taux de TVA » et « Paramètres → Rappels débiteurs »** (M-1 et Q9 de la 91-1a1 : « ok ») :
   réécrits en **« Paramètres → Facturation, carte *Taux de TVA* » (ou *Rappels débiteurs*)**, le chemin vrai à la fin
   de l'Epic 91 ; la **97-1** les réécrit ensuite en « Paramètres → TVA » et « Paramètres → Rappels ». Le manuel, chapitre
   *Paramètres* compris, est ici aussi (points 9 et 10). Sites connus : `messages.ftl` fr-CH l. 401, 429, 4926, 4957-4959 et leurs replis
   (`VatPurchaseAssistant.svelte:270`, `FeeAccountMissingNotice.svelte:41`, `failed-proposal-label.ts:560-584`,
   `errors.rs:7094`) ; le test `SettleInvoiceDialog.test.ts:556` épingle l'un d'eux.

9. **Le manuel entier** (décision de Guy du 2026-12-06 ; la 91-1a1 n'en écrit aucune ligne) : toutes les lignes que
   rendent la **commande de relevé** (121 lignes du manuel le 2026-12-06) et la commande R du § *Inventaire du manuel*
   (92 lignes, dont 58 communes : **155 lignes distinctes** à trier), triées une à une (résolue, laissée à la 97-1 ou
   sans objet) ; dont les 37 « Administration → Facturation » (comptes TVA compris : `conformite-legale-suisse.tex:59`,
   `onboarding.tex:51`, `plan-comptable.tex:259`), les « \emph{Administration} → \emph{<entrée que la 91-1b déplace>} »
   (H-1 de la P4 : Comptes bancaires ×10, Exercices comptables ×8, Plan comptable ×3, Soldes de départ ×2, Règles
   d'affectation ×2, Profils bancaires ×2, Export global, Comptes analytiques), les lieux des taux de TVA et des
   rappels, « Paramètres → Clés API » (`securite.tex:69`, `gestion-de-votre-compte.tex:25`) ; **U5 et Q6 de
   `gestion-de-votre-compte.tex`** (l. 4-8 : l'énumération des cartes de *Paramètres*, qui renverra au chapitre
   *Paramètres*) ; **les captures et leurs légendes** : `md-reglage-multi-devises.png` (`premiers-pas.tex:45`) et
   `md-carte-cours-de-change.png` (légende de `comptabilite-multi-devises.tex:100`, « d'Administration → Paramètres »),
   reprises sur l'écran final, ou retirées si ce qu'elles montrent disparaît ; **PDF compris**, aplatis avant de greper
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; la liste des lignes que la 97-1 reprend s'écrit au Dev Agent Record.
10. **Le chapitre *Paramètres* du manuel utilisateur** (Q6 de la 91-1a1, réponse du 2026-12-05 ; passé ici le
   2026-12-06) : `chapitres/utilisateur/parametres.tex`, neuf (ou la réécriture de l'existant si l'Epic 77 en a posé un
   d'ici là), `\input` après *Gestion de votre compte* dans `user-manual.tex`, et sa ligne dans
   `docs/manual/chapitres.txt` (**obligatoire** : la garde G29 de `crates/kesh-api/tests/textes_coherents.rs` la
   contrôle) ; selon `docs/manual/guide-de-redaction.md` (Epic 77). Il décrit **l'état final de l'Epic 91** : les cinq
   onglets, **qui voit et qui modifie chacun** (remise de la T10 de la 91-1a1, relue au code **après** la 91-1b, qui
   élargit la lecture de TVA, Rappels et Facturation : A3), le bouton Enregistrer par onglet, l'avertissement au
   changement d'onglet, l'abandon d'un brouillon dans E-mails (aucune garde), les deux redirections, le déplacement du
   verrou vers *Exercices comptables*, les refus par adresse directe, et l'**état intermédiaire** : les taux de TVA et
   les réglages des rappels s'ouvrent par deux cartes en bas de l'onglet Facturation (Q8), que la 97-1 remplacera. La
   **note de tête de `user-manual.tex`** qui liste les chapitres réécrits (elle n'existe pas encore ; seule l'annexe
   `annexes.tex:73-78` en parle) se pose entre `\clearpage` et le premier `\input` (garde G29 d bis,
   `textes_coherents.rs:33`). Les pages du manuel qui décrivent le menu et le groupe *Administration* (navigation,
   *Intégrations*, *Sauvegarde et restauration*), que le fichier d'epic donnait à la 91-1b, sont aussi écrites ici :
   la 91-1b ne possède aucun texte hors de ses propres écrans.

### Règle de partage et commande de relevé

Principe : les textes sont vrais **à la fin de l'Epic 91** (une seule release), non entre deux stories. Seuls les textes qui dépendent de l'Epic 97 (rappels, taux de TVA) doivent rester vrais au-delà : ils disent le chemin réel à la fin de l'Epic 91, « Paramètres → Facturation, carte… » ; la 97-1 les réécrit.

**Règle de partage** (validation P3 de la 91-1a1, bornée par la décision de Guy du 2026-12-06 ; elle ne vit plus que
dans cette fiche, la 91-1a1 y renvoie et énumère ce qu'elle garde, à son § 12). Un texte appartient à la story qui
possède **le fichier où il est écrit**.

- **91-1a1** : ses propres fichiers de code — `frontend/src/routes/(app)/settings/**` hors `opening-balances/`, `frontend/src/routes/(app)/users/**`, `frontend/src/lib/features/settings/**` — **tout texte qu'ils portent** (libellés, replis, commentaires, JSDoc, noms de tests), et les clés de catalogue que ces écrans demandent. **Aucun fichier de `docs/`, ni le manuel.** Le 2026-12-06 : 35 lignes de la commande de relevé, énumérées au § 12 de la 91-1a1.
- **91-1c** : **tout autre texte**, dans n'importe quel fichier versionné, qui nomme un emplacement du menu ou de *Paramètres* : catalogues (clés demandées hors des écrans ci-dessus) et replis, Rust (production et tests), **le manuel entier** (chapitre *Paramètres* compris, captures et légendes), `.env.example`, READMEs, `docs/api-external.md`, `docs/ci.md`, tests qui épinglent ces textes.
- Une clé de catalogue et son repli se réécrivent **ensemble**, dans la même story, celle qui possède le fichier du repli ; une clé demandée par un écran de la 91-1a1 est à la 91-1a1.
- **La 91-1b** ne possède aucun texte hors de ses propres écrans (fichier d'epic).
- **Texte cible** : le chemin réel **à la fin de l'Epic 91**, d'après le menu cible de la 91-1b (fichier d'epic, § *Menu cible de la 91-1b* ; A6). Forme préférée : le nom de la page sans chemin de menu (« la page Comptes bancaires »), qui survit à la tranche 2 ; à défaut, le chemin ci-dessous.

  | Texte actuel | Texte cible à la fin de l'Epic 91 |
  |---|---|
  | Administration → Facturation / Utilisateurs / Modèles d'e-mail | Paramètres → Facturation / Utilisateurs / E-mails |
  | Administration → Paramètres (, section Session / Comptabilité / Organisation) | Paramètres → Utilisateurs (délai d'inactivité) / Comptabilité / Organisation |
  | Administration → Comptes bancaires / Profils bancaires / Plan comptable / Exercices comptables / Soldes de départ / Comptes analytiques / Règles d'affectation | Référentiels → *même entrée* (groupe d'attente, A6) ; ou « la page … » |
  | Administration → Sauvegarde complète / Restaurer-Importer | Administration → Sauvegarde et restauration |
  | Administration → Serveur MCP / Envois ; Paramètres → Clés API | Administration → Intégrations (onglet Serveur MCP / Envois / Clés API) |
  | Administration → Prompts du serveur MCP | Administration → Intégrations, onglet *Prompts* |
  | Administration → Export global | Administration → Export des données |
  | Paramètres → Exercices comptables / Verrou de période | la page Exercices comptables (verrou en tête) |
  | Paramètres → Comptes bancaires | la page Comptes bancaires |
  | Paramètres → Cours de change | Paramètres → Comptabilité, carte *Cours de change* |
  | Paramètres → Modèles d'e-mail ; Paramètres → E-mail d'essai | Paramètres → E-mails |
  | Paramètres → Taux de TVA / Rappels débiteurs, et les comptes TVA | Paramètres → Facturation, carte *Taux de TVA* / *Rappels débiteurs* (comptes TVA : « Paramètres → Facturation ») ; la **97-1** les réécrit en « Paramètres → TVA » et « Paramètres → Rappels » |

  (L-2 de la P4 : « Paramètres → Cours de change », « Paramètres → Modèles d'e-mail », « Paramètres → E-mail d'essai »
  et « Administration → Prompts du serveur MCP » ajoutés ; sites relevés : `exchange-rates.spec.ts:2`,
  `facturation.tex:657`, `premier-demarrage.tex:211`, deux « Prompts du serveur MCP ». `exchange-rates/+page.svelte:2`
  est à la 91-1a1.)

- **Angles morts assumés** (écrits, non codés) : les migrations appliquées, qui ne se touchent pas (P8), dont le commentaire de `20261104000001_installation_settings.sql:3` ; les entrées par version (CHANGELOG, `mise-a-jour-de-kesh.tex`, annexe « Ce qui a changé » du manuel utilisateur) ; `docs/kesh-specifications.txt`, spécification d'origine non réécrite ; les `Settings →` de GitHub (`docs/ci.md:200`, `website/README.md:38`), qui ne sont pas des lieux de Kesh ; les faux positifs de la forme `Settings>` d'un type TypeScript ou Rust (`Promise<SessionSettings>`).

**Commande de relevé** (part du symptôme, tout le dépôt versionné ; élargie à la validation P4 de la 91-1a1, H-1 : elle
tolère l'accolade et l'espace insécable entre le nom et la flèche — `\emph{Administration} →` —, prend la flèche en fin
de ligne, la flèche `$\rightarrow$` et `\textrightarrow`, et le nom placé après la flèche quand la ligne précédente porte
le début du chemin ; à relancer au T0 et avant chaque passe, sortie écrite dans le journal ; copie exécutable :
`kesh-gate-logs/e91/91-1c/releve-commande.sh`, qui lit `$OUT`) :

```sh
P='(Administration|Amministrazione|Paramètres|Settings|Einstellungen|Impostazioni)\}?[~ ]*(→|->|>|\$\\rightarrow\$|\\textrightarrow(\{\})?)( |~|$)|(→|\$\\rightarrow\$|\\textrightarrow(\{\})?)[~ ]*(\\(emph|textbf)\{)?(Administration|Amministrazione|Paramètres|Settings|Einstellungen|Impostazioni)|(Administration|Amministrazione) → (Paramètres|Settings|Einstellungen|Impostazioni), (section|Abschnitt|sezione)|[Ss]ection \\?(emph|textbf)?\{?(Session|Comptabilité|Organisation)'
git grep -InE "$P" -- . \
  ':(exclude)_bmad-output' ':(exclude)_bmad' ':(exclude).claude' \
  ':(exclude)crates/kesh-db/migrations' ':(exclude)CHANGELOG.md' \
  ':(exclude)docs/known-failures.md' ':(exclude)docs/change_request.md' \
  ':(exclude)docs/manual/*/chapitres/*/mise-a-jour-de-kesh.tex' ':(exclude)docs/manual/*/chapitres/utilisateur/annexes.tex' \
  > "$OUT"
# Sonde positive 1 (ligne réelle du manuel, « \emph{Administration} → » en fin de ligne) : doit rendre 1.
grep -cF 'docs/manual/fr/chapitres/utilisateur/plan-comptable.tex:148:' "$OUT"
# Sonde positive 2 (formes absentes du dépôt à ce jour) : doit rendre 2.
printf '%s\n' '\emph{Paramètres} \textrightarrow{} \emph{X}' '\emph{Administration} $\rightarrow$' | grep -cE "$P"
```

Exclusions motivées : `_bmad-output` et `_bmad` (fiches et cadre, qui citent les chemins sans les promettre) ; migrations (P8) ; historique (CHANGELOG, fichiers archivés, entrées par version). La sortie se trie par **chemin de fichier** (catalogues : par clé, selon qu'un écran de la 91-1a1 la demande).

**Décompte du 2026-12-06** (worktree de l'Epic 91, tête `8450cb3c7`, sortie
`kesh-gate-logs/e91/91-1c/releve-2026-12-06.txt`) : **647 lignes** (la commande de la P3 en rendait 555 : toutes y sont,
plus 92 lignes neuves, dont 86 du manuel), **dont 35 à la 91-1a1 et 612 à la 91-1c**. Sondes : 1 et 2, conformes.

| | 91-1a1 (35) | 91-1c (612) | Total |
|---|---|---|---|
| Catalogues (quatre locales) | 8 | 280 (70 par locale) | 288 |
| Rust, production (`crates/*/src`) | 0 | 99 | 99 |
| Rust, tests (`crates/*/tests`) | 0 | 25 | 25 |
| Svelte et TypeScript, hors tests | 10 | 36 | 46 |
| Tests unitaires du frontend | 17 | 9 | 26 |
| E2E | 0 | 13 | 13 |
| Manuel (`docs/manual/`, français seul) | 0 | 121 | 121 |
| `docs/api-external.md` | 0 | 7 | 7 |
| Autres documents : `docs/kesh-specifications.txt` 7, `docs/user-guide/fr/getting-started.md` 6, `.env.example` 3, `crates/kesh-api/README.md` 1, `website/roadmap.html` 1, `website/README.md` 1, `docs/testing.md` 1, `docs/migrations-idempotence-audit.md` 1, `docs/ci.md` 1 | 0 | 22, dont les angles morts ci-dessus | 22 |

Recompte : 288 + 99 + 25 + 46 + 26 + 13 + 121 + 7 + 22 = 647 ; 8 + 10 + 17 = 35 ; 280 + 99 + 25 + 36 + 9 + 13 + 121 + 7 + 22 = 612. (L-4 de la P4 : le README de `kesh-api` est rangé sous « Autres documents », non sous « Rust, production ».) Un décompte brut, faux positifs compris : il se recompte au T0.

**Sites non résolus** : ce que la commande ne désigne pas (texte qui nomme le lieu sans flèche : « dans les paramètres », « la page Facturation », « section X » sans chemin, début de chemin en fin de ligne dont la flèche est sur la ligne suivante) est l'ensemble que le T0 inventorie, chacun résolu ou écrit comme angle mort. Sites connus le 2026-12-06 (L-5 de la P4) :
- `error-multi-currency-disabled` (fr-CH l. 1298, repli `crates/kesh-api/src/errors.rs:6110`) : « Un administrateur l'active dans Paramètres » — imprécis : le réglage est dans l'onglet *Comptabilité* ;
- `error-invoice-pdf-header-overflow` (fr-CH l. 3225) : « dans les Paramètres » — vrai, l'onglet n'est pas nommé ;
- `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex:143` : « ni dans \emph{Paramètres} » (la liste des comptes quitte *Paramètres*) ;
- `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex:86` : « Corrigé dans \emph{Administration » en fin de ligne (la l. 87, « $\rightarrow$ Paramètres} », est prise par la commande) ;
- les lignes que rend la seule commande R du § *Inventaire du manuel* (34 lignes du manuel qu'elle prend et que la commande de relevé ne prend pas : « Verrou de période », « Taux de TVA », « E-mail d'essai », `\keshpath{/settings…}`…).

### Inventaire du manuel (repris du § 11 de la 91-1a1 le 2026-12-06)

*Texte repris de la 91-1a1 (validation P3), le manuel étant désormais tout entier ici ; le tri porte sur l'union de la
commande de relevé et de la commande R (155 lignes distinctes le 2026-12-06), non sur R seule (H-1 de la P4).*


Le manuel n'a **pas de chapitre « Paramètres »** : la page est décrite par morceaux, dans les chapitres des fonctions,
et par « Gestion de votre compte » (U5, `utilisateur/gestion-de-votre-compte.tex:4-8`).

Commande R (sur la tête fusionnée), **92 lignes candidates**, recomptées le 2026-12-06 sur `8450cb3c7` ; elle complète la commande de relevé par les lieux nommés sans flèche ; toutes ces lignes sont triées ici une à une (résolue, laissée à la 97-1 ou sans objet) :

```sh
R='Paramètres|Administration\}? *(→|\$\\rightarrow\$) *\\?(emph|textbf)?\{?(Facturation|Utilisateurs|Modèles)|[Vv]errou de période|Taux de TVA|Modèles d.e-mail|Rappels débiteurs|keshpath\{/(settings|users)|texttt\{/(settings|users)|E-mail d.essai|section *\\?(emph|textbf)?\{?Session|[Cc]omptes (de )?TVA'
git grep -nE "$R" -- 'docs/manual/fr/*.tex' 'docs/manual/fr/**/*.tex' \
  | grep -vE 'installation.tex:469|sauvegarde-et-restauration.tex:(605|636)|configuration.tex:336|mise-a-jour-de-kesh.tex|utilisateur/annexes.tex' \
  > "$KESH_GATE_LOGS/e91/91-1c/manuel-lignes-R.txt"
```

(recompté le 2026-12-06 sur `5371d3126` : 99 lignes avec les trois exclusions de la 91-1a, **92 avec les deux dernières** — M-5 : `mise-a-jour-de-kesh.tex` et `utilisateur/annexes.tex` sont des **entrées par version**, qui décrivent la version d'alors et ne se réécrivent pas (règle du `CLAUDE.md` : l'annexe porte l'historique). La sortie s'écrit dans un fichier du journal, et la T5 y coche chaque ligne.) **Règle de partage** : celle du § *Règle de partage* (par fichier). Une ligne mêlée (par exemple `plan-comptable.tex:259`, « Administration → Facturation — créance, produit, TVA, … ») prend « Paramètres → Facturation », vrai pendant l'intervalle, et la 97-1 la reprend.

Sites du manuel qui deviennent **faux** (relevé, non exhaustif — les commandes font foi, sortie écrite dans un fichier du journal ; y figurent aussi `facturation.tex:644`, `comptabilite-multi-devises.tex:72`, `premier-demarrage.tex:192` et `securite.tex:69, 120`, à trier à la T5) :
`ecritures-comptables.tex:170` (« Dans Paramètres → Verrou de période » : le verrou part aux Exercices),
`ecritures-comptables.tex:162` (`\label{sec:verrou-periode}`, cible de renvois), `securite.tex:41` et `premiers-pas.tex:28`
(« Administration → Paramètres, section Session » → onglet Utilisateurs), `premier-demarrage.tex:120, 211-212` (« E-mail
d'essai » → onglet E-mails), `comptabilite-multi-devises.tex:10, 98, 100` (section et **carte** Cours de change, capture
`md-carte-cours-de-change.png`), `premiers-pas.tex:45` (capture `md-reglage-multi-devises.png`, « section
Comptabilité »), `facturation.tex:315, 343, 514` (« section Organisation »), `facturation.tex:657` (« Paramètres →
Modèles d'e-mail »), `comptes-bancaires.tex:143, 194` (la liste des comptes dans *Paramètres*),
`gestion-de-votre-compte.tex:4-8, 25`. (`bienvenue-dans-kesh.tex:20`, « Paramètres → Utilisateurs », **devient vraie** :
l'onglet existe pour l'Administrateur ; l'Epic 77 la réécrit sur sa branche, voir § *Recoupements du manuel*.)
**Les lieux des taux de TVA et des rappels sont ici** (règle par fichier), puis la 97-1 les
reprend : `premier-demarrage.tex:333` et `:347` (§ *Rappels débiteurs (réglages)*, que la 90-3 réécrit : le second
arrivé résout) — **la l. 347 saute une étape** : « Administration → Paramètres → Rappels débiteurs → Gérer » devient
« *Paramètres* → onglet *Facturation* → carte *Rappels débiteurs* → *Gérer* » —, `facturation.tex:1017` et la ligne
que la 90-3 y ajoute, `carnet-d-adresses.tex:94` (« Paramètres → Taux de TVA »), et les autres « Paramètres → Taux de
TVA » du manuel : chacun dit **« Paramètres → Facturation, carte *Taux de TVA* »** (ou *Rappels débiteurs*), le chemin
vrai à la fin de l'Epic 91. **Les comptes TVA désignés comme lieu à part** (H-1 de la P3) suivent la même voie : **toute** ligne du manuel qui dit « Administration → Facturation » (37 lignes au `git grep` du 2026-12-06 sur `docs/manual/fr`, dont `conformite-legale-suisse.tex:59` et `onboarding.tex:51`) prend « Paramètres → Facturation » à la 91-1c ; la 97-1 reprend celles qui désignent les comptes TVA, liste écrite au Dev Agent Record de la 91-1c.

**PDF** (`origin/main`, aplatis par `pdftotext … - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`) : manuel utilisateur —
« Administration → Facturation » ×35, « Administration → Paramètres » ×7, « Verrou de période » ×15, « Paramètres → »
vers Organisation, Clés, Modèles, Utilisateurs, Verrou ; manuel d'administration — « Administration → Facturation » ×6,
« Administration → Paramètres » ×3, « section Session » ×2, « Paramètres → E-mail d'essai » ×2 ; brochure : rien. Les
PDF ne se commitent pas dans l'epic : ils se régénèrent à la release, et se recontrôlent alors par la même commande.


### Recoupements du manuel (repris de la 91-1a1 le 2026-12-06)

Contrôle du 2026-12-06 fait par la fiche 91-1a1 (`git diff --name-only origin/main...origin/<branche>`), à relancer au
T0 de cette story contre les branches du jour. Lignes du manuel communes avec d'autres stories (le second arrivé
résout ; aucun ne demande un choix de produit, sauf mention) :

| Fichier | Autre story | Ce qu'elle y fait | Ce qu'y fait la 91-1c | Pour l'éviter |
|---|---|---|---|---|
| `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex:259` | **94-1** (dans `epic/94`) | même ligne : énumération des comptes TVA | « Administration → Facturation » → « Paramètres → Facturation » | même ligne : conflit certain, mécanique |
| `…/utilisateur/plan-comptable.tex:68` et `…/comptabilite-multi-devises.tex:29` | **80-1a** (`story/80-1a-fiche-de-bail`) | mêmes lignes (comptes d'un bail) | idem | mêmes lignes : conflit certain, mécanique |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` (l. 20 ; l. 81 sur la branche de l'Epic 77), `user-manual.tex` (note de tête) | **Epic 77** (`origin/epic/77-documentation-langage-clair`) | réécrit `bienvenue-dans-kesh.tex` et `conseils-d-utilisation-au-quotidien.tex` ; l'exemple devient « *Administration* → *Utilisateurs* », **faux après la 91-1b** ; porte la note de tête et la liste fermée des chapitres mesurés (D16), non posées à ce jour | `bienvenue-dans-kesh.tex` : **la 91-1c ne la touche pas** si l'Epic 77 l'a réécrite, et annonce à l'agent de l'Epic 77 que le chemin devient « Paramètres → Utilisateurs » ; la **note de tête de `user-manual.tex`** est créée ici (point 10), l'Epic 77 la reprend ; le chapitre *Paramètres* entre dans la liste D16 si l'Epic 77 le décide |
| `securite.tex:70, 78`, `comptes-bancaires.tex:125, 138` | **89-1** | ses lignes | lignes voisines (`securite.tex:69`, `comptes-bancaires.tex:143`) | lignes distinctes |
| `premier-demarrage.tex:337-349`, `facturation.tex` (l. 35, 278, 713, 728, 923, 1062, et la ligne ajoutée près de la l. 1017) | **90-3** | § *Rappels débiteurs (réglages)* | l. 347 (« Paramètres → Rappels débiteurs ») | même paragraphe : le second arrivé résout |

**Epic 77** : toute phrase écrite suit `docs/manual/guide-de-redaction.md` ; le Project Lead dit si le chapitre
*Paramètres* compte comme « réécrit » au sens de l'Epic 77 (liste D16). La règle « un terme fixé au glossaire se corrige
aussi dans les chapitres anciens » s'applique aux noms neufs (*Référentiels*, *Intégrations*, onglet *E-mails*).

## Dépendances

- **Après la 91-1a1** (les onglets existent ; les textes de ses propres fichiers sont réécrits par elle).
- **Après la 91-1b** (décision de Guy du 2026-12-06) : elle décrit l'état final, droits de lecture de la 91-1b compris
  (A3) ; la 91-1b retire `nav-invoicing`, `nav-users` et `nav-email-templates` du menu.
- **Avec la 91-1a1 et la 91-1b, ensemble** (validation P2 de la 91-1a1) : la 91-1c ne sort pas de l'Epic 91 si l'une des
  deux y reste, et réciproquement ; les trois partent dans la même release ; la 91-1c ne part jamais dans une release
  ultérieure à celle de la 91-1b.
- **Avant la 97-1** (qui réécrit une seconde fois les comptes TVA, les taux et les rappels, en « Paramètres → TVA » et
  « Paramètres → Rappels », et remplace le paragraphe d'état intermédiaire du chapitre *Paramètres*).
- Indépendante des 91-2, 91-4 et 91-5. **Recoupement** : la 91-5 (textes des refus, manuel des rappels par lot) touche
  aussi `kesh-i18n` et le manuel ; blocs distincts, le second arrivé résout.

## Modules (règle de splitting)

Code de production touché : `kesh-api`, `kesh-db`, `kesh-qrbill`, `kesh-seed`, `kesh-i18n` (catalogues), `frontend`
(replis, plusieurs domaines) : **six modules, au-dessus de la borne de cinq**, plus le **manuel entier** (qui ne compte
pas comme module, mais pèse : 155 lignes à trier, un chapitre neuf, deux captures). **Signal de splitting déclaré au
Project Lead** (règle de splitting préventif). **À la validation de cette fiche, l'orchestrateur proposera de la couper
en deux** (décision de Guy du 2026-12-06) : **91-1c**, les textes du logiciel (catalogues, Rust et ses tests, replis
Svelte, guide de l'API, README, `.env.example`, `docs/ci.md`) ; **91-1d**, le manuel (points 9 et 10). Autre issue
possible, à trancher à la même validation : une **dérogation** pour la partie logicielle (« Dérogation règle de
splitting » : pas de cycle, changements strictement textuels, **un seul motif mécanique** appliqué fichier par fichier,
revue par fichier). **Pas de nouvelle règle métier** : le motif est le même partout.

Taille le 2026-12-06 : 612 lignes du relevé (dont 121 du manuel), plus 34 lignes du manuel que seule R désigne, plus le
chapitre *Paramètres* neuf.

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
   (catalogues, replis, Rust, test, manuel), le chemin vrai à la fin de l'Epic 91 ; la 97-1 les réécrit.
6. `docs/api-external.md` : les 7 lignes du relevé nomment l'onglet qui existe ; `docs/ci.md:153` nomme `/settings/users`.
7. L'ensemble clos des sites du T0 est résolu ou déclaré angle mort ; **la commande de relevé du § *Règle de partage* ne
   rend plus que des lignes vraies et les angles morts assumés** (M-1 de la P4 de la 91-1a1), listées au Dev Agent
   Record avec leur motif ; **ses deux sondes positives rendent 1 et 2** (sans quoi le « vide » ne prouve rien) ; le grep
   de propagation sur `crates/`, `frontend/src`, `docs/`, les manuels (PDF compris, aplatis avant de greper) ne trouve
   plus aucun des lieux disparus.
8. **Manuel** : aucune phrase du manuel ne cite un lieu disparu ou déplacé : les 155 lignes de la commande de relevé et
   de la commande R (point 9) sont triées une à une, PDF compris ; U5 et Q6 de `gestion-de-votre-compte.tex` renvoient
   au chapitre *Paramètres* ; les deux captures montrent l'écran final, et leurs légendes le nomment ; cohérence avec
   les messages réécrits ici.
9. **Chapitre *Paramètres*** (point 10) : décrit onglet par onglet, avec **qui voit et qui modifie chaque onglet et
   chaque carte** à la fin de l'Epic 91 (remise de la T10 de la 91-1a1, relue au code après la 91-1b ; chaque règle
   avec sa ligne de code au Dev Agent Record), le bouton Enregistrer par onglet, l'avertissement au changement
   d'onglet, l'abandon d'un brouillon dans E-mails, les deux redirections, le déplacement du verrou, les refus par
   adresse directe, l'état intermédiaire des taux de TVA et des rappels ; `chapitres.txt` et la note de tête de
   `user-manual.tex` posés, G29 vert ; aucun PDF commité ; l'annexe « Ce qui a changé » et les entrées par version de
   `mise-a-jour-de-kesh.tex` ne sont pas réécrites.

## Tâches

- [ ] **T0 — Relevé** : relancer la **commande de relevé** (vérifier d'abord ses deux sondes) et la commande R, et
  répartir leurs lignes par la règle (une clé et son repli ensemble) ; noter l'écart avec le décompte du 2026-12-06 ;
  **exclure `crates/kesh-db/migrations/` de tout grep de propagation** (le commentaire de
  `20261104000001_installation_settings.sql:3` ne se touche pas : P8) ; relever les sites « (Administration →
  Paramètres, section Comptabilité) » d'`onboarding.rs` (l. 1395, 1987, 1992), qui deviennent « Paramètres →
  Comptabilité », et les commentaires de `session_settings.rs:2` et `lib.rs:432` (L-10 de la P3) ; inventorier les
  **sites non résolus** (liste connue au § *Règle de partage*) ; relancer le contrôle de recoupement du manuel ; lire au
  code les droits posés par la 91-1b ; vérifier qu'aucune issue ne couvre déjà ces textes ; déclarer le signal de
  splitting et proposer la coupe 91-1c / 91-1d.
- [ ] **T1 — Rust et catalogues** : messages, clés des quatre locales, tests Rust (points 1 à 4, 6) ; **G3 réécrit**
  (point 7 bis) ; clés partagées aux textes cibles de la table.
- [ ] **T2 — Replis Svelte** : points 5 et 8.
- [ ] **T3 — Guide de l'API, `.env.example`, README de `kesh-api` et `docs/ci.md`** : point 7.
- [ ] **T4 — Gates** : gate complet, `npm run check`, lint d'ownership i18n, tests unitaires du frontend ; E2E complet
  au dernier commit de code ; recette visuelle sans objet pour le logiciel (aucun contrôle visible neuf ; un texte de
  refus se capture sur un cas réel si le gate le permet) ; captures du manuel au point 9.
- [ ] **T5 — Manuel** : tri des 155 lignes (point 9, AC 8), U5 et Q6, captures et légendes, PDF compris ; liste des
  lignes que la 97-1 reprend, au Dev Agent Record.
- [ ] **T6 — Chapitre *Paramètres*** (point 10, AC 9) : chapitre, `chapitres.txt`, note de tête ; pages du menu et du
  groupe *Administration* ; **ce que la 97-1 devra reprendre** (le paragraphe d'état intermédiaire, remplacé par les
  sections *TVA* et *Rappels* ; les comptes TVA, de « Paramètres → Facturation » vers « Paramètres → TVA »), écrit au
  Dev Agent Record et copié dans la fiche de la 97-1.

## Notes de version

- Les messages et l'aide qui renvoyaient à « Administration → Facturation », « Administration → Utilisateurs » ou
  « Administration → Modèles d'e-mail » nomment désormais l'onglet de *Paramètres* qui porte ces réglages.
- Le manuel utilisateur décrit *Paramètres* onglet par onglet, avec qui voit et qui modifie chacun.

## Décision datée

- **2026-12-06, Guy** (validation P1 de la 91-1a1, H-1) : option « **découper** » ; la story 91-1c est créée, elle part
  dans la même release que la 91-1b. M-1 et Q9 : « ok » (« Paramètres → Taux de TVA » et « Rappels débiteurs »
  réécrits en « Paramètres → Facturation » pour l'intervalle).
- **2026-12-06, Guy** (validation P4 de la 91-1a1, variante simple) : la 91-1a1 ne fait que le code ; la **91-1c reprend
  tous les autres textes, dont le manuel entier** (chapitre *Paramètres* neuf ou réécrit, captures, légendes, U5 et Q6
  de `gestion-de-votre-compte.tex`, légende de `comptabilite-multi-devises.tex:100`) ; elle se fait **après la 91-1b**
  et décrit l'état final en une fois ; les trois stories partent ensemble. L'orchestrateur proposera, à la validation
  de cette fiche, de la couper en 91-1c (textes du logiciel) et 91-1d (manuel).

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
- 2026-12-06 — **Validation P4 de la 91-1a1 (Opus) 0/1/4/5, deuxième recyclage ; décision de Guy du 2026-12-06 : 91-1a1 limitée au code, 91-1c reprend tous les textes dont le manuel ; contenu neuf décidé par Guy : boucle neuve ouverte**, prochaine passe P1' (Sonnet). Remédiation : H-1, commande de relevé élargie (accolade et espace insécable avant la flèche, flèche en fin de ligne, `$\rightarrow$`, `\textrightarrow`, nom après la flèche), deux sondes positives (`plan-comptable.tex:148` ; formes synthétiques), 647 lignes le 2026-12-06 (35 à la 91-1a1, 612 ici, dont 121 du manuel), ventilation recomptée (L-4 : README de `kesh-api` sous « Autres documents ») ; M-1, AC 7 : « ne rend plus que des lignes vraies et les angles morts assumés » ; M-2 et M-3 sans objet (le manuel entier est ici, écrit après la 91-1b) ; M-4 corrigé dans le tableau de la T10 de la 91-1a1 (Cours de change : Comptable et Administrateur) ; L-2, quatre lignes de la table des cibles ; L-5, sites sans flèche nommés. Repris de la 91-1a1 : l'inventaire du manuel (commande R, sites, PDF), les recoupements du manuel, le chapitre *Paramètres* (point 10, AC 9, T6), `docs/ci.md:153`. Coupe 91-1c / 91-1d à proposer à la validation.
- 2026-12-06 — **Ordre voulu par Guy : la TVA du contributeur d'abord** ; relevé à rejouer après son entrée dans `main`, ses textes compris ; release visée à fixer. Deux précisions venues de la P3' de la 91-1a1 (L-3) au point 7 bis.
