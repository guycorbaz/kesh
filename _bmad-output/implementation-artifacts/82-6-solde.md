# Story 82-6 : Solde de l'Epic 82 — trois avis de TVA qui disent vrai

Status: done

<!-- Story de solde de l'Epic 82 (fichier d'epic, § « Story de solde — plafond » : 3 issues). Fiche écrite le 2026-12-07
     par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage` à
     `5aef1ff9c`. Les lignes citées valent à ce commit ; elles se relisent à T0. Statut `drafted` jusqu'à la clôture de
     la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Branche** : `story/82-6-solde`, partie de `epic/82-saisie-recodage`. **Issues** : aucune ouverte — les trois défauts
sont des entrées « Issues à ouvrir » du registre (`epic-82-choix-autonomes.md`, § *Issues à ouvrir*, lignes 400-407),
prises ici au lieu d'être ouvertes. **Migration** : **aucune**. **API** : aucun changement de contrat.
**Type** : correctifs de textes et d'un avis à l'écran, frontend seul.

**Modules touchés : deux** — `frontend` (`lib/features/provider/`, `lib/features/journal-entries/`, tests, une spec E2E
au plus par écran), `kesh-i18n` (textes, quatre locales). S'y ajoute une phrase du manuel utilisateur FR (`.tex`
seulement). Pas de découpage.

## Dépendances

Aucune story à attendre : les trois sites sont au code de `epic/82-saisie-recodage` (82-1b et 82-5b **fusionnées**,
`done`). T0 relit les lignes citées ; un écart s'écrit au Change Log avant la première ligne de code.

## Story

En tant qu'**utilisateur qui accepte une revue de prestataire ou saisit une écriture avec l'Assistant TVA**, je veux que
**les avis disent ce qui va réellement se passer** — un achat qui s'écrira sans code n'est pas annoncé « refusé », un
code n'est pas « à choisir » avant que le sélecteur soit là, et une TVA facturée que je viens de taper ne disparaît pas
sans un mot — afin de **ne pas décider sur la foi d'un texte faux**.

## Contexte — les trois défauts, vérifiés au code

### D1 — revue des prestataires : « l'acceptation sera refusée » pour un achat qui s'écrira sans code (82-5b, revue P2, L1)

- `avisDuStatut(vat)` (`frontend/src/lib/features/provider/vat-proposal.ts:212-243`) rend pour `rate_missing` et
  `vat_account_missing` un avis « … : l’acceptation sera refusée ; choisissez « Aucune » … » (clés
  `provider-vat-rate-missing`, `-rate-missing-no-category`, `-account-missing-payable`, `-account-missing-recoverable`,
  `-account-missing`).
- Il est aussi affiché en forme `proposal-unchosen` (`:291`, `avis` placé en tête de `notices`, `:318`). Or dans cette
  forme rien ne part avec le code : `vatCodeIdToSend` rend `null` quand `vat.explicitChoiceRequired` est vrai et qu'aucun
  choix n'est fait (`:77-81`, `if (!porteUnCode(vat) || vat.explicitChoiceRequired) return null;`) ; « Aucune » est déjà
  la valeur affichée.
- Côté serveur, l'acceptation d'une proposition implicite d'impôt préalable s'arrête **avant** la lecture du taux et du
  compte : `completer_codage` (`crates/kesh-api/src/routes/contrepartie_tva.rs:357-366`) pose
  `Provenance::InputTaxNeedsConfirmation` et `return Ok(())` en `UsageCodage::Ecriture` ; puis `:679` rend `None` (sans
  code). **Rien n'est refusé** : l'achat s'écrit sans code TVA. Le refus n'arrive que si l'utilisateur **choisit** le
  code.
- La même condition (`compte_exige == Some(RoleCompteTva::Prealable)`, `:359`) pose `confirmation_requise` en revue
  (`:367`) : **en forme `proposal-unchosen`, le compte manquant est toujours celui de l'impôt préalable**.
- Effet : texte trompeur, sans écriture fausse (le défaut va dans le sens prudent). Le manuel, lui, dit déjà vrai
  (`docs/manual/fr/chapitres/utilisateur/import-bancaire.tex:667` : « sans ce choix, l'achat s'écrit sans code. Il en va
  de même quand la revue signale un taux absent ou un compte d'impôt préalable non désigné »).

### D2 — revue des prestataires : « choisissez ce code pour l'écrire » pendant le chargement de la liste (82-5b, revue P2, L3)

- Pendant `codesPending` (liste des codes en vol, `vat-proposal.ts:183-190`), `nonOffert` est faux (`:285`,
  `const nonOffert = !offert && ctx.codesPending !== true;`) : la forme `proposal-unchosen` prend alors les textes
  « offerts » — la ligne « … ; choisissez ce code pour l’écrire » (`provider-vat-proposed-input-tax`, `:300-304` ;
  `-no-amount`, `:312-316`) et l'avis « … : elle n’est écrite que si vous choisissez ce code. »
  (`provider-vat-input-tax-notice`, `:321-326`).
- Or le sélecteur n'est pas encore offert : `vatChoiceOffered` exige une liste lue non vide
  (`:158`, `return p.codes.length > 0 && showVatCodeField(…)`), et la liste est `[]` tant qu'elle est en vol.
- Les deux écrans passent `codesPending` : `ProviderReviewPage.svelte:683` (valeur définie à `:261`, `vatRegistrations === 'pending'`), et
  `ReconciliationProposals.svelte` (`codesPending={vatCodesPending}`, sous le candidat de règle, `:907`). Le correctif
  est donc dans `vatLineText` seul et sert les deux.
- Le test actuel de la liste en vol (`vat-proposal.test.ts:351-358`, `VatProposalLine.test.ts:212`) ne vérifie que
  l'absence de « n’est pas offert » et de « rechargez » : il reste vert sur le défaut.
- Effet : transitoire (l'état disparaît à l'arrivée de la liste), cosmétique.

### D3 — Assistant TVA : une TVA facturée tapée disparaît sans avis (82-1b, revue P2, L-2)

- `invoicedShown` (`frontend/src/lib/features/journal-entries/VatAssistant.svelte:195`) vaut
  `invoicedVatOffered(known, chosenCode ?? proposedCode)` ; `invoicedVatOffered`
  (`frontend/src/lib/features/journal-entries/vat-assistant.ts:241-245`) rend faux en méthode non effective
  (`known` lu) et pour un code affiché sans catégorie de taux (choix C-82-1b-19 du registre).
- `proposedCode` (`VatAssistant.svelte:189-193`) n'existe qu'après la réponse asynchrone de la proposition du compte ;
  `known` (`:108`) qu'après la lecture du statut de la date. Une valeur tapée avant reste dans `invoicedVat` (`:95`),
  n'est plus affichée (`{#if invoicedShown}`, `:528`) et n'est pas envoyée (`invoicedVat: invoicedShown ? … : null`,
  `:280`). **Aucun avis ne le dit.** Même silence quand l'utilisateur choisit lui-même un code sans taux après avoir tapé
  la TVA facturée (test existant `VatAssistant.test.ts:548-565`) ou quand la lecture du statut rend une méthode non
  effective.
- La valeur revient si le champ revient (même test, `:561-564`) — comportement à garder. `setKind` la vide (`:178`).
- Effet : aucune écriture faussée (omission), mais un champ saisi qui s'efface.

## Acceptance Criteria

### AC-1 — D1 : en forme `proposal-unchosen`, l'avis du statut dit que l'achat s'écrit sans code

1. `avisDuStatut` reçoit la forme (ou un drapeau « proposition non choisie ») ; en forme `proposal-unchosen`, il rend
   **trois textes neufs** au lieu des textes « sera refusée » :
   - taux absent, catégorie connue : `provider-vat-rate-missing-unchosen` ;
   - taux absent, sans catégorie : `provider-vat-rate-missing-no-category-unchosen` ;
   - compte de TVA manquant : `provider-vat-account-missing-recoverable-unchosen` — **quel que soit `role`** (en forme
     `proposal-unchosen`, le compte exigé est celui de l'impôt préalable, `contrepartie_tva.rs:359` ; commentaire au
     site qui cite cette ligne).
2. Chaque texte neuf **commence comme l'avis qu'il remplace** (« Aucun taux à cette date … », « Aucun compte d’impôt
   préalable utilisable … ») — les assertions existantes par préfixe (`vat-proposal.test.ts:336-345`, E2E
   `provider-vat-review.spec.ts:238`) restent justes —, dit que **sans choix l'achat s'écrit sans code TVA**, et que le
   code **serait refusé** tant que le taux (ou le compte) n'est pas réglé. Il ne contient ni « l’acceptation sera
   refusée » ni « choisissez « Aucune » ». Textes FR au § *Textes*.
3. Hors forme `proposal-unchosen` (forme `proposed` : une vente codée, un achat sans confirmation requise), les cinq
   avis existants sont **inchangés** (le code part, le refus est réel).
4. **Tests qui rougissent sans le correctif** (`vat-proposal.test.ts`) : pour `ACHAT_CALCULE` (`explicitChoiceRequired`)
   en `rate_missing` avec catégorie, sans catégorie, et en `vat_account_missing` (avec `role: 'VatRecoverable'` **et**
   avec `role` absent), sans choix : `notices[0]` ne contient pas « sera refusée », contient « s’écrit sans code TVA » ; et,
   code proposé **absent de la liste lue** (`selectorCodes` sans lui, `codesPending` faux), `notices[0]` est le même texte
   neuf (la phrase « sans votre choix » reste vraie : l'achat s'écrit sans code ; l'avis « non offert » vient après) ;
   et une vente en `rate_missing` (forme `proposed`) garde « l’acceptation sera refusée » (non-régression). Le même
   achat avec le code **choisi** (forme `proposed`) garde aussi l'avis « sera refusée ». `VatProposalLine.test.ts` : l'`it.each`
   du taux absent et du compte non désigné d'un impôt préalable proposé (`:199-208`) vérifie en plus, sur le rendu,
   l'absence de « sera refusée » et la présence de « s’écrit sans code TVA ».

### AC-2 — D2 : liste des codes en vol, aucune invitation à choisir

1. En forme `proposal-unchosen` avec `codesPending` vrai (et le code non encore trouvé dans `selectorCodes`), la ligne
   prend les textes **sans invitation** déjà existants (`provider-vat-proposed-input-tax-not-offered` et
   `-no-amount-not-offered`, textes neutres « Proposé : …, TVA déductible … — à comparer à la pièce »), par la **même**
   condition que le cas non offert (un seul site d'appel par clé ; aucune clé de ligne neuve).
2. L'avis de l'impôt préalable (forme `proposal-unchosen`) prend **trois états** : code offert →
   `provider-vat-input-tax-notice` (inchangé) ; code absent **et** liste en vol → **texte neuf**
   `provider-vat-input-tax-notice-pending`, qui dit que la TVA n'est écrite que sur un code choisi et que la liste des
   codes se charge, sans « choisissez ce code » ni « rechargez » ; code absent de la liste **lue** →
   `provider-vat-input-tax-notice-not-offered` (inchangé, « rechargez la revue »). La condition « sans invitation » des
   **lignes** est `!offert` ; celle de l'avis est à trois branches — ne pas lui appliquer `!offert` seul (le texte
   « se charge » serait faux liste lue).
3. À l'arrivée de la liste (code offert), la ligne et l'avis redeviennent ceux d'aujourd'hui (« choisissez ce code pour
   l’écrire », « elle n’est écrite que si vous choisissez ce code ») ; code absent de la liste lue : textes « non
   offert » d'aujourd'hui.
4. **Tests qui rougissent sans le correctif** : `vat-proposal.test.ts` (cas « liste en vol » étendu) — `tout(r)` ne
   contient ni « choisissez ce code » ni « n’est écrite que si vous choisissez », contient « se charge » ;
   `VatProposalLine.test.ts:212` étendu de même sur le rendu (`role="status"`). Le cas liste lue garde ses assertions
   (`:178`, `:205`).

### AC-3 — D3 : une TVA facturée saisie puis masquée est annoncée

1. Une fonction pure jumelle de `invoicedVatOffered`, dans `vat-assistant.ts` : `invoicedVatHiddenCause(known,
   shownCode)` rend `'method'` (statut lu et `assistantMethod(known) !== 'effective'` : autre méthode, société non
   assujettie ou année non réglée, `vat-assistant.ts:139-141`), `'code'` (code affiché sans catégorie de taux) ou `null`
   (offerte) — **même ordre de tests** que `invoicedVatOffered`, qui s'écrit alors `invoicedVatHiddenCause(…) === null`
   (une seule règle, DRY).
2. Quand le champ est masqué (`!invoicedShown`) **et** que `invoicedVat` n'est pas vide après `trim()`,
   `VatAssistant.svelte` affiche, à la place du champ, un avis `role="status"`, `data-testid="vat-assistant-invoiced-vat-dropped"`,
   texte selon la cause : `journal-entries-vat-assistant-invoiced-vat-dropped-code` ou `…-dropped-method` (§ *Textes*) :
   la TVA facturée saisie n'est pas reprise ni envoyée, et pourquoi.
3. Inchangé : la valeur reste en état et revient avec le champ ; elle n'est pas envoyée tant que le champ est masqué
   (`:280`) ; `setKind` la vide (donc aucun avis après un changement de genre) ; champ vide : aucun avis.
4. **Tests qui rougissent sans le correctif** :
   - `vat-assistant.test.ts` : `invoicedVatHiddenCause` — méthode TDFN lue → `'method'` ; code sans catégorie →
     `'code'` ; méthode effective et code avec taux, ou `known` nul et aucun code → `null` ; méthode TDFN **et** code
     sans catégorie → `'method'` (ordre).
   - `VatAssistant.test.ts` : le test « proposition du compte sans catégorie de taux (vente exonérée) » (`:580-596`)
     vérifie en plus l'avis `vat-assistant-invoiced-vat-dropped` (texte de la cause `code`, `role="status"`) ; le test
     du code choisi sans taux (`:548-565`) vérifie l'avis après `choisirCode(VENTE_EXONEREE.code)` et son **absence**
     après `choisirCode(VENTE.code)` (le champ revient avec `8.15`) ; un test neuf : TVA facturée tapée, puis
     changement de genre → ni champ rempli ni avis.

### AC-4 — Textes, quatre locales, compteurs

1. Six clés neuves (trois de l'AC-1, une de l'AC-2, deux de l'AC-3), chacune dans les quatre catalogues
   (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), placées à côté de leurs sœurs
   (`provider-vat-*` vers `fr-CH:5502-5505` ; `journal-entries-vat-assistant-invoiced-vat-*`), le repli FR du site
   d'appel identique au texte `fr-CH`.
2. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (`:1580`, 4708 à `5aef1ff9c`) **recompté depuis la
   source** par la garde après le changement (+6 attendus si la conception est suivie : six sites neufs, aucun retiré —
   l'AC-2 réemploie les sites de ligne existants) ; la valeur écrite est celle que la garde mesure, non une addition.
3. `npm run lint-i18n-ownership` vert ; la garde « un repli par clé » vert ; la parité des catalogues côté Rust (gate
   `kesh-i18n`) verte.

### AC-5 — Manuel utilisateur FR

1. `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, point « La TVA facturée » (`:49-54`) : ajouter une
   phrase, après « Elle ne s'offre qu'en méthode effective … » (`:53-54`) — « Une TVA facturée déjà saisie qui cesse de
   s'offrir (code sans taux choisi ou proposé, méthode lue non effective) n'est pas envoyée~; l'assistant le dit à la
   place du champ, et la reprend si le champ revient. » (insécable `~;` comme le reste du fichier). La parenthèse
   existante « (vente exonérée ou exportée) » (`:54`) devient « (par exemple une vente exonérée ou exportée, ou un code
   hors champ) » : le champ s'offre aux deux genres (`VatAssistant.svelte:528`, sans condition de genre) et, statut non
   lu, l'assistant offre aussi les codes hors champ (`assistantCodes`, `vat-assistant.ts:204-208`) ; la parenthèse
   d'aujourd'hui portait le symptôme retiré du texte `…-dropped-code` (§ *Textes*).
2. `import-bancaire.tex:667` et `:671` dit déjà vrai pour D1 et D2 : **aucun changement** (relu à la fiche ; T0 le
   relit). Seul le `.tex` change ; aucun PDF commité.
3. Manuels DE, IT, EN : `docs/manual/{de,it,en}/` ne contiennent qu'un `README.md` à `5aef1ff9c` — rien à traduire.

### AC-6 — Captures et gates

1. **Captures d'écran** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/epic-tva/epic-82/e826/`) :
   l'avis de l'AC-1 (achat d'impôt préalable non choisi, taux absent) ; l'état « liste en vol » de l'AC-2 si on peut le
   tenir (sinon déclaré non capturé, avec la raison) ; l'avis de l'AC-3 (code sans taux choisi après saisie). Jointes au
   Dev Agent Record et au prompt de la revue de code.
2. **E2E** : `provider-vat-review.spec.ts` gagne une règle `rate_missing` **avec** `explicitChoiceRequired: true` et
   `role: 'VatRecoverable'` (simulée comme les règles 3 et 5, `:222-226`) et l'assertion du texte neuf ;
   `vat-assistant.spec.ts` gagne, si le jeu de démonstration offre un code de vente sans taux, l'avis de l'AC-3 (sinon
   déclaré au Dev Agent Record, la couverture restant Vitest). Aucun nom de code écrit en dur (consignes de l'epic) :
   les codes se retrouvent par genre et catégorie de taux.
3. **Gates au dernier commit de code** : Vitest ciblé entre les passes (`vat-proposal.test.ts`,
   `VatProposalLine.test.ts`, `vat-assistant.test.ts`, `VatAssistant.test.ts`, `i18n-keys.test.ts`) ; `front.sh 6
   final` (check, lint-i18n-ownership, test:unit, build) ; E2E partiel des deux specs touchées (`e2e.sh 6 final <port>
   provider-vat-review.spec.ts vat-assistant.spec.ts`, port donné par l'orchestrateur) ; nextest ciblée
   `-p kesh-i18n` (catalogues touchés) **et** `-p kesh-api --test textes_coherents` (`--test` ne construit que ce
   binaire, là où un filtre `-E` seul construirait tous ceux de `kesh-api` ; cette garde lit les `.tex` du manuel
   — `textes_coherents.rs:84-86`, `:1629` — et les catalogues : un `.tex` ou un catalogue modifié l'exige), sous
   `mem-guard.sh`, sans le verrou lourd. Aucun Rust de production changé : pas de nextest complète
   exigée par cette story ; la gate-ci et l'E2E complet se font à la fin de l'epic. Ne déclarer que ce qui a tourné,
   avec ses chiffres.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `provider-vat-rate-missing-unchosen` | Aucun taux à cette date pour la catégorie { $category } : sans votre choix, l’achat s’écrit sans code TVA ; ce code serait refusé tant que le taux n’est pas réglé. | Kein Satz der Kategorie { $category } an diesem Datum: Ohne Ihre Wahl wird der Einkauf ohne MWST-Code gebucht; dieser Code würde abgelehnt, solange der Satz nicht festgelegt ist. | Nessuna aliquota a questa data per la categoria { $category }: senza la vostra scelta, l’acquisto è registrato senza codice IVA; questo codice sarebbe rifiutato finché l’aliquota non è impostata. | No rate at this date for category { $category }: without your choice, the purchase is posted without a VAT code; this code would be refused until the rate is set. |
| `provider-vat-rate-missing-no-category-unchosen` | Aucun taux à cette date pour ce code : sans votre choix, l’achat s’écrit sans code TVA ; ce code serait refusé tant que le taux n’est pas réglé. | Kein Satz für diesen Code an diesem Datum: Ohne Ihre Wahl wird der Einkauf ohne MWST-Code gebucht; dieser Code würde abgelehnt, solange der Satz nicht festgelegt ist. | Nessuna aliquota a questa data per questo codice: senza la vostra scelta, l’acquisto è registrato senza codice IVA; questo codice sarebbe rifiutato finché l’aliquota non è impostata. | No rate at this date for this code: without your choice, the purchase is posted without a VAT code; this code would be refused until the rate is set. |
| `provider-vat-account-missing-recoverable-unchosen` | Aucun compte d’impôt préalable utilisable n’est désigné : sans votre choix, l’achat s’écrit sans code TVA ; ce code serait refusé tant qu’un administrateur n’a pas désigné le compte dans Administration → Facturation. | Kein verwendbares Vorsteuerkonto ist festgelegt: Ohne Ihre Wahl wird der Einkauf ohne MWST-Code gebucht; dieser Code würde abgelehnt, bis ein Administrator das Konto unter Administration → Fakturierung festgelegt hat. | Nessun conto d’imposta precedente utilizzabile è designato: senza la vostra scelta, l’acquisto è registrato senza codice IVA; questo codice sarebbe rifiutato finché un amministratore non ha designato il conto in Amministrazione → Fatturazione. | No usable input-VAT account is designated: without your choice, the purchase is posted without a VAT code; this code would be refused until an administrator designates the account in Administration → Invoicing. |
| `provider-vat-input-tax-notice-pending` | TVA déductible calculée du montant payé — à comparer à la pièce : elle n’est écrite que sur un code choisi ; la liste des codes se charge. | Abziehbare MWST aus dem bezahlten Betrag berechnet — mit dem Beleg zu vergleichen: Sie wird nur mit einem gewählten Code gebucht; die Liste der Codes wird geladen. | IVA deducibile calcolata dall’importo pagato — da confrontare con il giustificativo: è registrata solo con un codice scelto; l’elenco dei codici si sta caricando. | Deductible VAT computed from the amount paid — to compare with the voucher: it is posted only with a chosen code; the list of codes is loading. |
| `journal-entries-vat-assistant-invoiced-vat-dropped-code` | TVA facturée saisie non reprise : le code affiché n’a pas de taux ; elle n’est pas envoyée. | Erfasste fakturierte MWST nicht übernommen: Der angezeigte Code hat keinen Satz; sie wird nicht gesendet. | IVA fatturata inserita non ripresa: il codice mostrato non ha aliquota; non è inviata. | Invoiced VAT entered not used: the code shown has no rate; it is not sent. |
| `journal-entries-vat-assistant-invoiced-vat-dropped-method` | TVA facturée saisie non reprise : à cette date, la TVA n’est pas réglée en méthode effective ; elle n’est pas envoyée. | Erfasste fakturierte MWST nicht übernommen: An diesem Datum ist die MWST nicht auf die effektive Methode eingestellt; sie wird nicht gesendet. | IVA fatturata inserita non ripresa: a questa data l’IVA non è impostata sul metodo effettivo; non è inviata. | Invoiced VAT entered not used: at this date, VAT is not set to the effective method; it is not sent. |

Le texte de la cause « code » ne nomme pas « vente exonérée ou exportée » : le champ s'offre aussi à l'achat, et,
statut non lu, l'assistant offre les codes hors champ, sans catégorie de taux (`assistantCodes`,
`vat-assistant.ts:198-210` : jamais le genre opposé ; en méthode effective lue, le seul genre exact, `:208`) — ce texte
restait faux pour eux. Même raison pour la parenthèse du manuel (AC-5.1) et pour celle du commentaire de
`invoicedVatOffered` (`vat-assistant.ts:238`), à aligner quand T3 la réécrit sur `invoicedVatHiddenCause`.

Les traductions suivent le vocabulaire des clés sœurs (`provider-vat-input-tax-notice*`, `provider-vat-rate-missing*`,
`journal-entries-vat-assistant-invoiced-vat*` de chaque catalogue) : T0 aligne un terme qui diffèrerait d'une sœur
(p. ex. le libellé exact du menu *Administration → Facturation* en DE, IT, EN tel que l'écrivent les clés
`provider-vat-account-missing*`), écrit au Change Log.

## Tasks / Subtasks

- [x] T0 — Relire les lignes citées (Contexte, AC-5) ; écarts au Change Log.
- [x] T1 — AC-1 : `avisDuStatut` avec la forme ; trois textes ; tests (`vat-proposal.test.ts`, `VatProposalLine.test.ts`).
- [x] T2 — AC-2 : condition « sans invitation » = non offert **ou** liste en vol ; avis `-pending` ; tests.
- [x] T3 — AC-3 : `invoicedVatHiddenCause` (et `invoicedVatOffered` réécrite sur elle) ; avis dans `VatAssistant.svelte` ;
      tests.
- [x] T4 — AC-4 : quatre catalogues ; `sitesTotal` recompté par la garde ; lint.
- [x] T5 — AC-5 : phrase et parenthèse du manuel FR (`.tex` seul).
- [x] T6 — AC-6 : E2E (règle simulée, avis de l'assistant si possible) ; captures ; gates ; Dev Agent Record ; ajouter
      `82-6-solde.md` à la liste des fiches du registre (`epic-82-choix-autonomes.md`, § *Choix des stories*).

## Dev Notes

- **Aucune règle neuve** : les trois correctifs ne changent ni ce qui part au serveur (`vatCodeIdToSend`, corps de
  l'assistant) ni la façon dont le serveur juge. Seuls des textes et un avis changent. Un test qui vérifiait le corps
  envoyé doit rester vert sans retouche ; s'il rougit, le correctif a changé un comportement — à reprendre.
- **D1, forme et non statut** : la décision « sans code » vient de la forme (`vatLineForm`, `:107-114`), jumelle de la
  fonction d'envoi ; ne pas la recalculer à partir de `explicitChoiceRequired` seul (un code choisi rend la forme
  `proposed` et l'avis « sera refusée » redevient vrai).
- **D2, une condition** : poser par exemple `const sansInvite = !offert;` pour les **lignes** de la forme
  `proposal-unchosen` (l'avis de l'impôt préalable est à trois branches, AC-2.2), et garder `nonOffert` (liste lue,
  code absent) pour l'avis « non offert ; rechargez » et la ligne « TVA : nom (CODE) » de la forme `proposed`. Les clés de ligne `-not-offered` portent un nom plus étroit que leur
  usage : commentaire au site (C-82-6-2).
- **D3, une règle** : `invoicedVatOffered` et `invoicedVatHiddenCause` ne doivent pas diverger — la première s'écrit sur
  la seconde. Son seul appelant de production est `VatAssistant.svelte:195` (`grep -rn invoicedVatOffered frontend/src`,
  hors tests) ; sa signature et son résultat sont inchangés, ses tests existants restent verts sans retouche.
- **Consignes de l'epic** : aucun nom de code du jeu suisse écrit en dur dans un test neuf ; textes en français dans le
  code ; aucune note de version de « limite provisoire ».
- **Fichiers communs** : `vat-proposal.ts` (82-5b, fusionnée) ; `VatAssistant.svelte`, `vat-assistant.ts` (82-1b,
  fusionnée ; 81-5a) ; catalogues i18n (bloc propre à la story, conflit résolu en gardant les deux côtés) ;
  `sitesTotal` recompté après toute fusion.

### References

- Fiches `82-5b-prestataires-regles-codes-ecrans.md` (Change Log, revue de code P2 : L1, L3) et
  `82-1b-assistant-tva-ecran.md` (revue de code P2 : L-2) ; registre, C-82-1b-19 et § *Issues à ouvrir* ; rapports
  hors dépôt `82-5b-review-p2.md`, `82-1b-review-p2.md`.

## Notes de version

*Correction.* **Revue des prestataires et rapprochement** : pour un achat dont la TVA déductible est seulement proposée,
l'avis d'un taux absent ou d'un compte d'impôt préalable non désigné dit désormais que l'achat s'écrit sans code TVA
(il annonçait à tort un refus) ; pendant le chargement de la liste des codes, la revue n'invite plus à choisir un code
qui n'est pas encore offert. **Assistant TVA** : une TVA facturée déjà saisie que le code affiché ou la méthode de la
date ne lit pas n'est plus masquée sans un mot — l'assistant dit qu'elle n'est pas reprise.

## Choix autonomes et questions produit

### Choix

- **C-82-6-1** — D1 : trois textes neufs plutôt qu'une reformulation des cinq existants, qui restent vrais en forme
  `proposed`. Alternative : un seul texte générique « sans code ». Réversible.
- **C-82-6-2** — D2 : réemploi des clés de ligne `-not-offered` (textes neutres) pendant le chargement, plutôt que deux
  clés de ligne neuves au même texte. Alternative : clés `-pending` dédiées. Réversible.
- **C-82-6-3** — D3 : un avis plutôt que garder le champ affiché ou vider la valeur — garder le champ contredirait
  C-82-1b-19 (la route refuserait), le vider perdrait la saisie quand le champ revient. Réversible.
- **C-82-6-4** — D3 : l'avis couvre aussi la cause « méthode » (même silence, même correctif), au-delà de la lettre du
  relevé L-2, qui ne nommait que le code. Coût : une clé. Réversible.
- **C-82-6-9 à C-82-6-11** (revue de code P1 : L1, L4, L5) : au registre de l'epic.

### Questions produit

Aucune.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (`bmad-dev-story`, mode non interactif).

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-82/e826/` : `vitest-rouge.log` (tests d'abord), `vitest-vert.log`,
`i18n-keys-1.log` / `-2.log`, `cible1*.log` et `cible2-i18n.log` (nextest ciblée), `final/` (gate frontend),
`e2e-final/` (E2E partiel), `captures/` (82-6-*.png).

### Completion Notes List

- **Tests d'abord** : tests des AC-1 à AC-3 écrits avant le code ; Vitest ciblé (`vat-proposal.test.ts`,
  `VatProposalLine.test.ts`, `vat-assistant.test.ts`, `VatAssistant.test.ts`) : **12 rouges, 159 verts (171)** avant le
  code — tous les rouges sont les tests neufs ou étendus ; les deux tests de non-régression (vente et code choisi en
  forme `proposed`, liste arrivée, changement de genre) passaient déjà, comme attendu. Après le code : **171/171**.
- **AC-1** : `avisDuStatut(vat, nonChoisi)` ; en forme `proposal-unchosen`, `avisDuStatutNonChoisi` rend les trois
  textes neufs (compte : une seule clé quel que soit `role`, commentaire citant `contrepartie_tva.rs:359`). Forme
  `proposed` : cinq avis d'aujourd'hui, inchangés.
- **AC-2** : lignes de `proposal-unchosen` sur `sansInvite = !offert` (clés `-not-offered` réemployées, commentaire
  C-82-6-2) ; avis de l'impôt préalable à trois branches (offert / en vol → `provider-vat-input-tax-notice-pending` /
  absent de la liste lue). `nonOffert` reste pour l'avis « rechargez » et la ligne « TVA : nom (CODE) » de `proposed`.
- **AC-3** : `invoicedVatHiddenCause` (`'method'` puis `'code'`, sinon `null`) ; `invoicedVatOffered` réécrite sur elle
  (signature et résultat inchangés, tests existants verts sans retouche) ; avis `vat-assistant-invoiced-vat-dropped`
  (`role="status"`) à la place du champ masqué quand la valeur n'est pas vide après `trim()`. Corps envoyé inchangé.
- **AC-4** : six clés, quatre locales (blocs sœurs) ; `sitesTotal` **4708 → 4714**, relevé par la garde (« expected
  4714 to be 4708 ») ; `lint-i18n-ownership` vert.
- **AC-5** : phrase et parenthèse de `ecritures-comptables.tex` ; `import-bancaire.tex:667`, `:671` relus, inchangés ;
  aucun PDF.
- **AC-6** : E2E — `provider-vat-review.spec.ts` gagne la règle 9 (impôt préalable proposé, non choisi, `rate_missing`,
  `role: 'VatRecoverable'`) et un cas « liste des codes en vol » (réponse de `GET /vat-settings` retenue, C-82-6-7) ;
  `vat-assistant.spec.ts` gagne l'avis de l'AC-3 (le jeu de démonstration offre une vente sans taux, retrouvée par
  genre, catégorie nulle et chiffre 220, comme le cas existant). **Captures** (thème clair) :
  `82-6-revue-achat-non-choisi-taux-absent.png`, `82-6-revue-liste-en-vol.png` (l'état a pu être tenu),
  `82-6-assistant-tva-facturee-non-reprise.png`.
- **Gates réellement exécutés, au dernier commit de code (`949394e8c`)** :
  - `front.sh 6 final` : check 0 erreur (31 avertissements préexistants), lint-i18n-ownership vert, **Vitest
    7891/7891 (435 fichiers)**, build vert.
  - E2E partiel (`place.sh 1 e2e.sh 6 e2e-final 3833 provider-vat-review.spec.ts vat-assistant.spec.ts`) : **15
    passés, 0 échec**.
  - `cargo fmt --all -- --check` vert.
  - nextest ciblée (place 1, sans le verrou lourd) : `-p kesh-api --test textes_coherents` **50/50** ;
    `-p kesh-i18n` **38 passés, 2 échecs** sur 43 (40 lancés, arrêt au premier échec), relancé une fois : même
    résultat (39/41). Les deux échecs — `les_prescriptions_de_reouverture_disent_l_ordre` et
    `les_prescriptions_de_reouverture_sont_bornees` — portent sur la clé `vat-recoding-remedy-fiscal-year-closed`
    (« Rouvrez l’exercice pour recoder cette écriture. »), écrite par 82-3c (`00c436163`), que cette story ne touche
    pas (`git diff 02dbea5bd -- crates/kesh-i18n | grep -c vat-recoding` : 0) : **hors périmètre, préexistant sur
    `epic/82-saisie-recodage`**, à tracer (rapport à l'orchestrateur).
  - **Non exécutés** : `cargo clippy` du workspace (aucun Rust changé, seuls des `.ftl`) ; nextest complète (aucun
    patch dans `crates/kesh-db/`, aucun Rust de production ; AC-6.3) ; E2E complet et gate-ci (fin d'epic).
- **Écart de méthode** : deux assertions de `VatProposalLine.test.ts` ont été insérées par un court script Python au
  lieu de l'outil d'édition (contenu identique à ce qu'aurait produit l'outil) ; tout le reste par l'outil d'édition.
- Choix de développement : C-82-6-5 à C-82-6-8 (registre). Questions produit : aucune.

### File List

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`
- `frontend/src/lib/features/provider/vat-proposal.ts`, `vat-proposal.test.ts`, `VatProposalLine.test.ts`
- `frontend/src/lib/features/journal-entries/vat-assistant.ts`, `vat-assistant.test.ts`, `VatAssistant.svelte`,
  `VatAssistant.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/provider-vat-review.spec.ts`, `frontend/tests/e2e/vat-assistant.spec.ts`
- `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md`, `82-6-solde.md`, `sprint-status.yaml`

## Change Log

- 2026-12-07 — **Création** (agent de fiche de l'Epic 82, `bmad-create-story` non interactif, sur `5aef1ff9c`). Plafond
  de la story de solde : 3 issues (fichier d'epic, § *Story de solde*) ; retenues les trois entrées du registre
  désignées par l'orchestrateur (82-5b P2 L1 et L3, 82-1b P2 L-2), chacune relue au code, ligne citée au Contexte. Les
  autres entrées « Issues à ouvrir » du registre restent à ouvrir.
- 2026-12-07 — **Validation P1 (auteur)** — revue adversariale de la fiche contre le code, les fiches 82-1b et 82-5b et
  le `CLAUDE.md`. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**, tous remédiés dans la fiche :
  (M1) l'AC-1 visait d'abord les cinq avis selon `role` : en forme `proposal-unchosen` le compte exigé est toujours
  l'impôt préalable (`contrepartie_tva.rs:359`, `:367`) — une seule clé de compte, quel que soit `role`, et un test
  avec `role` absent ; (M2) les premiers tests de l'AC-2 auraient passé sur le défaut (même faiblesse que
  `vat-proposal.test.ts:351-358`) — assertion positive « se charge » et absence de « choisissez ce code » exigées ;
  (L1) préfixes des textes neufs alignés sur les anciens pour garder justes `vat-proposal.test.ts:336-345` et l'E2E
  `:238` ; (L2) `ReconciliationProposals.svelte` passe aussi `codesPending` (`:907`) — l'AC-2 sert les deux écrans,
  écrit au Contexte ; (L3) `sitesTotal` : « recompté par la garde », non « +6 » ajouté de confiance ; (L4) recette
  visuelle (captures) ajoutée à l'AC-6, exigée par le `CLAUDE.md` pour tout avis visible ; (L5) le texte de la cause
  « méthode » disait « la méthode de la date ne la lit pas », faux pour une société non assujettie ou une année non
  réglée, que `assistantMethod` (`vat-assistant.ts:139-141`) masque aussi — reformulé « la TVA n'est pas réglée en
  méthode effective » ; (L6) traductions DE et EN alignées sur les clés sœurs (« Kein Satz der Kategorie … an diesem
  Datum », « festgelegt », « input-VAT account ») ; appelants de `invoicedVatOffered` et manuels DE, IT, EN relus
  (un seul appelant ; manuels réduits à un `README.md`). Axes exercés : prémisses des
  trois relevés au code (front et serveur), forme `proposal-unchosen` contre fonction d'envoi, tests existants qui
  resteraient verts sur le défaut, sites d'appel de `VatProposalLine`, manuel FR (`import-bancaire.tex:667`, `:671`,
  `ecritures-comptables.tex:49-54`), clés et préfixes i18n, consignes de l'epic (noms de code, notes de version).
  Axes non exercés : traductions DE, IT, EN relues par un locuteur ; PDF du manuel (non régénéré, `.tex` seul) ;
  présence, dans le jeu de démonstration E2E, d'un code de vente sans taux (renvoyée au développement, AC-6.2). Statut `drafted` : la validation
  indépendante suit.
- 2026-12-07 — **Validation P2** (première validation indépendante, passe complète, modèle B ; rapport hors dépôt
  `82-6-validate-p2.md`). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**, origine : conception de
  la fiche, aucun recyclage d'une remédiation de P1. (M1) la gate de l'AC-6.3 ne lançait pas `textes_coherents`
  (`kesh-api`), qui lit le manuel `.tex` et les catalogues : ajoutée ; (M2) le texte de la cause « code » disait « vente
  exonérée ou exportée », faux pour un code hors champ d'un achat (`assistantCodes` ne filtre que le genre opposé,
  `vat-assistant.ts:198-210`) : parenthèse retirée dans les quatre locales, raison écrite sous § *Textes* ; (L1) l'avis
  de l'impôt préalable de l'AC-2 est à trois états explicites (offert, en vol, absent de la liste lue), la condition
  `!offert` des lignes ne s'applique pas à l'avis ; (L2) AC-1 : cas du code absent de la liste lue (l'avis « sans votre
  choix » reste vrai) ajouté aux tests ; (L3) AC-1 : assertion sur le rendu (`VatProposalLine.test.ts:199-208`) ;
  (L4) `ProviderReviewPage.svelte:261` est la définition de `vatCodesPending`, le passage est `:683` ; (L5) phrase du
  manuel : place et insécable précisées ; (L6) la fiche `82-6-solde.md` à ajouter à la liste du registre (T6). Axes
  exercés : les trois défauts relus au code, ligne citée (`vat-proposal.ts:77-81, 212-243, 285-333`,
  `contrepartie_tva.rs:249-262, 357-367, 640-730`, `VatAssistant.svelte:95-197, 280, 528`), forme `proposal-unchosen`
  contre `exige_un_compte_tva` (impôt préalable seul, méthode effective seule), tests existants qui resteraient verts,
  quatre catalogues et leurs sœurs, `sitesTotal` et compteurs de la garde i18n, manuel FR, aucune migration, plafond de 3
  issues, aucune note de limite provisoire, noms et chemins personnels. Axes non exercés : exécution des tests et des
  gates ; relecture des traductions par un locuteur ; PDF du manuel ; Epic 88 (aucune dépendance). Statut `drafted` :
  des MEDIUM ont été rendus, une passe de plus s'impose.
- 2026-12-07 — **Validation P3** (passe ciblée, une lentille : chasseur de régressions, sur la seule remédiation de P2,
  `bb109f026` ; rapport hors dépôt `82-6-validate-p3.md`). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM,
  4 LOW**, origine : la remédiation de P2 (M1, L1, L2) et la fiche d'origine (L3, L4). (M1) AC-5.1 gardait la parenthèse
  du manuel « (vente exonérée ou exportée) », « elle vaut pour une vente » : faux, le champ s'offre aux deux genres
  (`VatAssistant.svelte:528`) et, statut non lu, aux codes hors champ (`vat-assistant.ts:204-208`) — c'est le symptôme
  que M2 de P2 retirait du texte `…-dropped-code` ; la parenthèse devient « (par exemple une vente exonérée ou exportée,
  ou un code hors champ) », T5 suit. (L1) la note sous § *Textes* disait que `assistantCodes` filtre « sur le seul genre
  opposé » : en méthode effective lue, le seul genre exact (`:208`) ; précisé, et le commentaire de `invoicedVatOffered`
  (`vat-assistant.ts:238`, même parenthèse) à aligner en T3. (L2) AC-6.3 : `-E 'binary(textes_coherents)'` construisait
  tous les binaires de test de `kesh-api` : `--test textes_coherents`. (L3) Dev Notes D2 : `sansInvite` vaut pour les
  **lignes**, l'avis est à trois branches (AC-2.2). (L4) notes de version : « il n'annonçait à tort » → « il annonçait à
  tort ». Vérifié sans écart au code : `ProviderReviewPage.svelte:261` (définition) et `:683` (passage),
  `ReconciliationProposals.svelte:907`, `VatProposalLine.test.ts:199-208`, `textes_coherents.rs:84-86` et `:1629`
  (manuel lu assemblé, chapitres compris, `:60-63`), catalogues lus (`:172`, `:537-540`), `vat-assistant.ts:198-210`,
  ordre des avis en forme `proposal-unchosen` (`vat-proposal.ts:320-331` : avis du statut en tête, quel que soit
  `nonOffert`, d'où le cas « absent de la liste lue » de l'AC-1.4, qui rougit sans le correctif), insécable `~;` du
  `.tex`. Aucun ancien nom de code, aucune note de limite provisoire. Axes non exercés : exécution des tests et gates ;
  relecture des traductions par un locuteur ; existence, au jeu de démonstration, d'un code hors champ sans catégorie
  (le type `VatCodeKind` l'admet, `vat-codes.types.ts:9`). Statut `drafted` : un MEDIUM rendu, une passe de plus.
- 2026-12-07 — **Validation P4** (passe ciblée, une lentille : chasseur de régressions, sur la seule remédiation de P3,
  `7ee285f15` ; rapport hors dépôt `82-6-validate-p4.md`). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 1 LOW**. (L1) une ligne de Dev Notes D2 dépassait la largeur du reste de la fiche (remise en forme, sans
  changement de sens). Vérifié sans écart au code de la branche, lignes lues : `ecritures-comptables.tex:54` (parenthèse
  à remplacer), `VatAssistant.svelte:195` et `:528` (champ sans condition de genre), `vat-assistant.ts:198-210`
  (`:207` jamais le genre opposé, `:208` genre exact en méthode effective), `:238` (commentaire de
  `invoicedVatOffered` à aligner), `:242` (`known === null` offre), `vat-assistant.ts` `VatCodeKind` incluant `outside`
  (`vat-codes.types.ts:9`) ; `--test textes_coherents` : `textes_coherents.rs` sans `#[sqlx::test]`, lit les `.tex`
  (`:57-97`) ; copies du symptôme grepées (« vente exonérée », « hors champ », `invoicedVatOffered`, `sansInvite`,
  `binary(textes_coherents)`) dans toute la fiche : seules restent les mentions voulues, dont les entrées passées du
  Change Log, laissées telles quelles. Aucune contradiction entre AC-5.1, § *Textes*, T5 et AC-6.3 ; tests prescrits
  de l'AC-3 qui rougissent sans le correctif ; aucun ancien nom de code, aucune note de limite provisoire. Axes non
  exercés : exécution des tests et gates ; relecture des traductions par un locuteur ; existence, au jeu de
  démonstration, d'un code hors champ sans catégorie de taux ; PDF. Statut `ready-for-dev` : aucun finding au-dessus
  de LOW.
- 2026-12-07 — **T0 (étape 0, agent de développement)** sur `02dbea5bd`. Lignes relues, sans écart :
  `contrepartie_tva.rs:357-366` (« `UsageCodage::Ecriture => { codage.provenance =
  Provenance::InputTaxNeedsConfirmation; return Ok(()); }` »), `:359` (« `&& compte_exige ==
  Some(RoleCompteTva::Prealable)` »), `:367` (« `UsageCodage::Revue => codage.confirmation_requise = true` »), `:679`
  (« `Provenance::None | Provenance::InputTaxNeedsConfirmation => return None` ») ; `vat-proposal.ts:77-81`, `:212-243`,
  `:285` (« `const nonOffert = !offert && ctx.codesPending !== true;` ») ; `ProviderReviewPage.svelte:261` et `:683`,
  `ReconciliationProposals.svelte:907` ; `vat-assistant.ts:139-141`, `:198-210`, `:238` (parenthèse « vente exonérée
  ou exportée », réécrite sur `invoicedVatHiddenCause`), `:241-245` ; `VatAssistant.svelte:95`, `:178`, `:189-195`,
  `:280`, `:528` ; `ecritures-comptables.tex:49-54` ; `import-bancaire.tex:667` (« sans ce choix, l'achat s'écrit sans
  code. Il en va de même quand la revue signale un taux absent ou un compte d'impôt préalable non désigné ») et `:671`,
  vrais, inchangés ; `i18n-keys.test.ts:1580` (`sitesTotal: 4708`). Traductions : vocabulaire des clés sœurs conforme
  (« Fakturierte MWST », « Administration → Fakturierung », « IVA fatturata », « Amministrazione → Fatturazione »,
  « Invoiced VAT », « input-VAT account ») ; aucun alignement nécessaire.
- 2026-12-07 — **Développement** (agent de développement) : T1 à T6 ; tests d'abord (12 rouges), puis code ; gates au
  Dev Agent Record. Commits `e5531c36f` (code, tests unitaires, catalogues), `949394e8c` (E2E, dernier commit de code),
  `cb748cab7` (manuel, registre). Écart à la fiche : aucun sur le produit ; méthode, voir Dev Agent Record. Hors
  périmètre relevé : deux tests de `kesh-i18n` rouges sur `vat-recoding-remedy-fiscal-year-closed` (82-3c). Statut
  `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW**. Avant les
  correctifs, reprise de `epic/82-saisie-recodage` (commit de fusion `c408bd639`, porte `12466b3b1` de la 82-3c) :
  `sitesTotal` recompté par la garde, inchangé à 4714 (`i18n-keys.test.ts`, 11/11) ; `cargo nextest run -p kesh-i18n`
  43/43 vert. Prémisses relues au code ; correctifs en un lot :
  - **L1** (`vat-assistant.ts:256-259`, « `export function invoicedVatOffered(` », sans appelant de production) :
    retirée ; ses cas passent au test de `invoicedVatHiddenCause` (`status(), null` → `null` ajouté) ; commentaire de
    `VatAssistant.svelte` réécrit (C-82-6-9).
  - **L3** (`provider-vat-review.spec.ts`, `lacher();` hors `finally`) : `revuePaypal` et les assertions de la liste en
    vol dans un `try { … } finally { lacher(); }`.
  - **L4** (`vat-proposal.ts:325`, « `const avis = avisDuStatut(v, true);` » quel que soit `nonOffert`) : code absent
    de la liste lue, l'avis « serait refusé » ne se dit plus, seul reste « non offert ; rechargez la revue » ; liste en
    vol, il se dit. Écart à la lettre de l'AC-1.4 (C-82-6-10) ; test `vat-proposal.test.ts` réécrit (une seule notice,
    sans « serait refusé » ; liste en vol, l'avis du statut en tête) — rouge sans le correctif (deux notices).
  - **L5** (`VatAssistant.svelte`, `<p role="status">` inséré déjà rempli dans `{:else if invoicedDropped !== null}`) :
    région `role="status"` (`vat-assistant-invoiced-vat-status`) montée vide avec le panneau, hors flux de la grille
    tant qu'elle est vide (`sr-only`), l'avis s'y insère (C-82-6-11) ; Vitest (même nœud vide puis rempli) et E2E
    (région vide avant la saisie) — rouges sans le correctif (aucune région).
  - **L7** (`vat-assistant.spec.ts:348`, et `:324` du test voisin, « `codeDe(ctx, 'sale', null, 220)` ») : code
    retrouvé par genre et catégorie de taux seulement, sans chiffre de formulaire ni nom de code.
  - **L8** (ligne `invoicedDropped` trop longue) : coupée.
  - **L2** (méthode, assertions insérées par script) et **L6** (`kesh-i18n` rouge, 82-3c) : rien de plus que la reprise
    de l'epic, `kesh-i18n` vert depuis.
  Rejeté : aucun. Renvoyé en issue : aucun (texte proposé au rapport pour le chiffre de formulaire `400` du montage de
  `provider-vat-review.spec.ts:93`, antérieur à la story). Copies du symptôme grepées (`invoicedVatOffered`, « serait
  refusé », `220`, `formBox`) : seules restent les mentions historiques de la fiche et du registre, et les passes
  passées du Change Log, laissées telles quelles ; manuel `import-bancaire.tex:667` toujours vrai. Gates (au commit de
  ce correctif) : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (aucun fichier
  Rust touché) ; Vitest ciblé 6 fichiers, 185/185 ; `npm run check` 0 erreur (31 avertissements, aucun dans les
  fichiers touchés) ; `front.sh 6 review-p1` vert (check, lint-i18n-ownership, test:unit 435 fichiers / 7890 tests,
  build) ; nextest `-p kesh-i18n` 43/43, `-p kesh-api --test textes_coherents` 50/50 ; E2E partiel
  (`provider-vat-review.spec.ts`, `vat-assistant.spec.ts`, port 3833) : 14 passés, 1 échec à `page.goto('/login')`
  (`net::ERR_ABORTED`) sur un test non touché (`vat-assistant.spec.ts:304`), puis `vat-assistant.spec.ts` rejouée
  seule : 10/10. Nextest complète non requise (aucun fichier de `crates/kesh-db/`).
- 2026-12-07 — **Revue de code P2** (passe ciblée, une lentille, modèle C ; sur `ea38f5553`). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW**. (L-P2-1) `vat-proposal.test.ts:41-42` retrouvait encore deux codes par chiffre de
  formulaire : critères ramenés au genre et à la catégorie (test seul ; 54/54). (L-P2-2) la justification de
  C-82-6-10 au registre est récrite (texte seul). Remédiation hors code de production. **Boucle de revue close** :
  P1 0/0/0/8 → P2 ciblée 0/0/0/2. Gates du dernier commit de code (`ea38f5553`) : `front.sh` vert (7890 tests),
  nextest `-p kesh-i18n` 43/43, `textes_coherents` 50/50, E2E partiel 14/15 puis `vat-assistant.spec.ts` 10/10
  (échec de connexion `ERR_ABORTED` hors story). Statut : **`done`**.
