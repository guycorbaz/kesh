# Story 85-8b : Solde de l'Epic 85

Status: done

*Epic 85 « Les documents codés » (TVA-5). Story découpée de la fiche cadre `85-8-solde.md` (décision du coordinateur,
2026-12-16, règle de splitting préventif) : la cadre porte tout le solde ; la **85-8a**, elle-même découpée (`split`)
en **85-8a1** (code d'achat sur une vente : avertissement, et avoir et solde qui ne recopient plus un code d'achat ou d'acquisition) et
**85-8a2** (rappel jamais refusé au rendu par la garde de géométrie quand sa facture se rend, `offert_a_la_methode` sans genre), prend les correctifs de code décidés en
cours d'epic, hors plafond de dette (la concordance M-2 n'est plus un correctif : une issue, 85-8a1 AC-12) ;
**cette fiche garde le solde proprement dit** : les trois entrées de dette du plafond, le manuel
d'administration, le manuel utilisateur et `docs/api-external.md` relus d'un tenant, les notes de version assemblées,
registre, statuts et clôture de l'epic. Elle est écrite à la fin de l'epic, sur le contenu réel (la cadre l'annonçait :
« se complète quand 85-1 à 85-7b sont terminées »).*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder les trois entrées de dette que les stories de l'Epic 85 laissent dans leur périmètre, et relire d'un
tenant le manuel d'administration, le manuel utilisateur, le contrat de l'API et les notes de version de l'epic**,
afin que **l'epic entre dans `main` sans dette connue dans son périmètre, avec une documentation d'une seule voix qui
dit, en tête, les deux migrations et la sauvegarde complète exigée, et passe `ready-for-release`**.

## Contexte

### Ce que cette fiche reprend de la cadre, et ce qu'elle en écarte

La fiche cadre `85-8-solde.md` (validée P1 à P4, statut `ready-for-dev`) reste le **texte de référence des contrôles
d'un tenant** ; cette fiche en **reprend** sans les réécrire : AC-2 (recoupements Epics 70 et 101), AC-3 (interface avec
la story 8.3 de l'Epic 88), AC-8 (règles transversales a à g), AC-9 (questions à confirmer) et AC-10 (gates et statut),
avec leurs tâches T2, T3 et T6 — le développeur les lit **là**, à l'état de `main` au jour du développement, et en
inscrit les résultats au Change Log de **cette** fiche. Elle **réécrit** (parce que le contenu a changé depuis le
kickoff) : AC-1 (les trois entrées sont connues, AC-1 à AC-3 ci-dessous), AC-4 (manuel, ci-dessous AC-5 à AC-7), AC-5
(contrat de l'API, AC-8 ci-dessous, **recompte corrigé**), AC-6 (notes de version, AC-9 ci-dessous : treize fiches de story et non
neuf, deux migrations et non une) et AC-7 (registre, statuts, compteurs, AC-10 ci-dessous). Elle reprend aussi le
**C-8-7** de la cadre (« issues peu coûteuses des modules touchés », en plus du plafond) : la liste n'était pas arrivée à
la rédaction (fichier d'epic, § Issues peu coûteuses des modules touchés, l. 233-235), **aucune n'est donc prise** ; si
elle arrive avant le développement, l'orchestrateur décide d'en prendre une ou deux (P3, P4 des factures, avoirs,
articles, factures fournisseur), déclarées en tête de cette fiche et revalidées avant le développement ; l'état se dit au
Change Log. Les points AC-1 (a) à (e) de la cadre (sources de la relève, ce qui compte, ordre de choix, ce qu'une entrée
porte, entrées non retenues) valent pour les trois entrées retenues (C-8b-1) et pour l'AC-11.

Deux **corrections** de la cadre, relevées au code du worktree (étape de contexte de cette fiche) :

1. **Le recompte des codes de refus ne se fait pas dans `crates/kesh-api/src/errors.rs`** : les codes de l'epic
   (`VAT_CODE_REQUIRED`, `PRICE_TYPE_NOT_SERVED`, `VAT_SALE_CODE_EXPECTED`, `CONTACT_VAT_NUMBER_INVALID`,
   `INVOICE_LINE_PRODUCT_NOT_FOUND`, `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `VAT_ACQUISITION_RATE_MISSING`…) sont définis par
   `error_code()` de `crates/kesh-db/src/errors.rs` (seul `SALE_VAT_NOT_FOUND` figure aussi dans le fichier de l'API) ;
   les **avertissements** (`VAT_AMOUNT_DEVIATION`, `VAT_CODE_COUNTRY_MISMATCH`, `VAT_DOCUMENT_NOT_CODED`,
   `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`) sont des chaînes de
   `kesh-core/src/accounting/vat_lines.rs` et de `kesh-db/src/repositories/{sale_documents_vat,supplier_documents_vat,
   diminutions_tva}.rs`, absentes des deux fichiers d'erreurs. La commande du recompte vise donc ces fichiers (AC-8).
2. **Le jeu suisse compte trente et un codes**, non trente : la note de version de 85-7a écrit « trente » (avant
   l'ajout de `PSETRUE` par 85-6b1) ; le manuel (`rapports-comptables.tex` l. 843) et `docs/api-external.md` l. 2504
   disent déjà « trente et un ». Les notes assemblées disent trente et un, avec `SANSIP` et `PSETRUE`.

### Règles qui gouvernent la fiche

- Fichier d'epic, § « Story de solde — plafond » : **3 issues** de dette des stories de l'epic ; le reste s'ouvre en
  issue (« on trace toujours »). Les trois entrées de ce plafond sont : (a) le test « `SANSIP` jamais hérité par un avoir
  ou un solde » (revue d'intégration de 85-7a, L2 ; Q-5-3 de 85-5) ; (b) « type » → « rôle » dans le texte du refus de
  rôle de `DESIGNATED_ACCOUNT_WRONG_TYPE` (rôle `VatPayable`, 85-4a, arbitrage du coordinateur du 2026-12-12) ; (c) les
  guillemets `«~…~»` (espaces insécables) des manuels FR qui y ont encore `« … »` (`facturation.tex`,
  `rapports-comptables.tex`, antérieurs à l'epic, revue d'intégration de 85-6, L-1).
- Un P1 n'attend jamais la fin d'un epic (il part par une release dédiée, il ne se solde pas ici) ; aucune des trois
  entrées n'est un P1. Choix et ordre : C-8b-1.
- `CLAUDE.md` : § *Priorités des défauts* (« tarir la source, puis solder » ; l'étiquette `bug` décrit un comportement
  faux visible) ; § *Travailler à plusieurs développeurs* (CHANGELOG assemblé à la release depuis les notes des fiches,
  PDF des manuels non commités, « Ordre des releases » : un epic est terminé quand ses stories sont closes et que le
  gate complet et l'E2E complet sont verts sur la tête poussée) ; § *Versions de l'API* (⚠️ en tête des notes) ;
  § *Migration breaking policy* (P1 : toute migration rend le retour dépendant de la sauvegarde d'avant la mise à jour).
- **Modèle** : la 84-7 (`84-7-solde.md`) : contenu retenu en tête, tests d'abord, mutations relevées, relecture du
  manuel et du contrat d'un tenant, notes assemblées dans le fichier d'epic, gates au dernier commit de code.
- **Ce que la story ne fait pas** : aucune migration (les deux de l'epic sont celles de 85-2 et de 85-6b1) ; aucun PDF
  de manuel commité ; pas de `CHANGELOG.md` ; pas de tag, de bump de version ni de recette de montée (release) ; pas de
  revue du code d'intégration avec `main` (PR de release) ; pas d'édition des fiches des Epics 70, 86, 87, 88 et 101 ;
  **pas de remplacement de la formule « depuis la release de l'Epic 85 »** par un numéro de version (liste de contrôle
  de la release, au tag : quinze occurrences dans `docs/api-external.md`, et le titre « Passer à la release de l'Epic 85 »
  de `mise-a-jour-de-kesh.tex`, formule voisine que `grep` sur la première ne trouve pas) ; **pas
  les correctifs de 85-8a1 et de 85-8a2** (code d'achat sur une vente, avoir et solde, rappel, `offert_a_la_methode`) :
  chacune écrit son manuel, son contrat et sa note de version, que cette fiche **relit d'un tenant et assemble** (AC-6 à
  AC-9) sans les réécrire ; pas la concordance M-2 (issue, 85-8a1 AC-12) ; pas la reprise des issues déjà décidées « au-delà du plafond » (AC-11).

### État relevé au code (worktree de l'epic, tête `669a40528`)

- `ls crates/kesh-db/migrations/*.sql | wc -l` = **109** ; les deux migrations de l'epic sont
  `20261214000001_vat_documents.sql` (85-2, dix-sept colonnes, DDL seul) et `20261217000001_invoice_reverse_charge.sql`
  (85-6b1, deux colonnes), toutes deux **non breaking**, `kesh_version_min_required` inchangé (`0.17.6`), lignes
  `tracked-by-sqlx` à `docs/migrations-idempotence-audit.md` (l. 130 et 131). La branche porte aussi
  `20261211000001_vat_returns.sql` (Epic 84, `ready-for-release`).
- Stories : 85-1 à 85-5, 85-6, 85-6b1, 85-7a, 85-7b `done` (85-3 porte `Status: review` dans son en-tête de fiche mais
  `done` au registre d'avancement : écart à relever au développement) ; **85-6b2 `ready-for-dev`** ; 85-8a `split` (fiche
  mère `85-8a-correctifs-code.md`, qui ne porte plus rien), **85-8a1** (`85-8a1-code-achat-sur-vente.md`) et **85-8a2**
  (`85-8a2-rappel-et-methode.md`) `drafted`, 85-8b = cette fiche ; ordre de développement 85-8a1, 85-8a2, 85-8b.
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`, section `sec:maj-epic-85` (l. 79-82) : **un seul
  paragraphe**, « Pour les intégrations » (85-1) ; ni les migrations, ni la sauvegarde exigée, ni le contrat des
  stories suivantes (P-2 de la revue d'intégration de 85-4a, jamais traité).
- Refus de rôle : `error-designated-account-wrong-role` (`crates/kesh-api/src/errors.rs` l. 3934, catalogues fr-CH
  l. 6325 et leurs trois voisins) est correct (« ne porte pas le rôle de TVA due ») ; c'est la **phrase d'action**
  `error-designated-account-wrong-type-action` (`errors.rs` l. 3955 ; fr-CH l. 417), jointe à toute liste de refus, qui
  dit « désigner un compte du **bon type**, ou rendre au compte son **type** d'origine » — un conseil faux pour un compte
  de passif qui manque seulement de son rôle. Le refus de rôle vient de
  `controler_le_role_de_la_tva_due` (`crates/kesh-db/src/repositories/sale_documents_vat.rs` l. 688) : une liste d'**un**
  compte, `role: Some(RoleRefuse)` (`crates/kesh-db/src/errors.rs` l. 1313).
- Aucun test ne nomme `SANSIP` côté vente : `grep -nE "SANSIP" crates/kesh-api/tests/*.rs` ne rend que `vat_codes_e2e.rs`
  (l. 347, inventaire du jeu) ; `supplier_invoice_vat_codes_e2e.rs` l. 2241 monte un code d'achat « sans chiffre ni
  catégorie » (`("SI","CH")`, genre `purchase`). `crates/kesh-db/src/repositories/diminutions_tva.rs` décide le codage
  d'une diminution (`decider_codage_diminution`, l. 258) : étapes pures, puis `controler_sans_ecrire` (l. 321) →
  repli `code_unusable` pour un refus de rang 2 à 8.
- Guillemets : `grep -cE '« | »' facturation.tex rapports-comptables.tex` = 30 lignes à relever (4 et 26, recomptées à la
  validation P1), à recompter au développement ; la convention du dépôt est `«~…~»` (cinquante-quatre `«~` dans `facturation.tex`).

## Acceptance Criteria

### A. Dette retenue (plafond : trois entrées)

1. **AC-1 — `SANSIP` jamais hérité par une facture client, un avoir ou un solde** (entrée 1 ; priorité P3, étiquette
   `technical-debt` si elle avait été ouverte en issue ; origine : revue d'intégration de 85-7a L2, Q-5-3 de 85-5,
   `issues-a-ouvrir.md` « 85-5 … (4) »). Critère de fin testable : **trois tests** de `crates/kesh-api/tests/`, sur le
   montage de `diminutions_codees_e2e.rs` (société assujettie en méthode effective, 2023-2026) auquel on ajoute le code
   `SANSIP` par `code(&pool, cid, ("SANSIP","CH"), "purchase", None, None)` (`common/tva.rs` l. 201) :
   a. **Facture client** : la **création** d'un brouillon (`POST`) et sa **modification** (`PUT`) portant
      `vatCodeId = SANSIP` sur une ligne rendent `400 VAT_SALE_CODE_EXPECTED` (genre `purchase` sur une vente :
      `controler_code_de_vente`, `crates/kesh-db/src/repositories/vat_lines.rs` l. 368, prédicat
      `code_de_vente_admis` de `kesh-core`) ; la **validation** se teste sur un brouillon valide dont la ligne est
      **retouchée en base** (`UPDATE invoice_lines SET vat_code_id = <SANSIP> …` — l'API ne permet pas de poser ce code)
      et rend le même refus (`controler_validation`, `sale_documents_vat.rs` l. 613-633) ; dans les trois cas rien n'est
      écrit (aucun numéro consommé, aucune écriture, `version` inchangée).
   b. **Avoir** : sur une facture codée valide à **deux lignes de codes différents**, l'une de vente imposable (`VN`,
      avec sa ligne de TVA) et l'une d'**exportation à taux 0** (`EX`, **aucune ligne de TVA** ; montage existant,
      `diminutions_codees_e2e.rs` l. 383-391), l'écriture de vente est **retouchée** pour que la ligne de base `EX` porte
      `SANSIP` (`UPDATE journal_entry_lines SET vat_code_id = <SANSIP> …` sur cette ligne, comme le font déjà les
      retouches de code du même fichier, l. 513 et 943) : le groupe de `EX` reste **un code, une base, sans ligne de TVA**.
      **Pourquoi ce montage et pas deux bases d'un même code** (relevé à la validation P2) : un groupe est **un code**
      (`groupes_des_codes`, `vat_lines_documents.rs` l. 336-342) ; retoucher **une** de deux bases `VN` le rend mixte, et
      le contrôle de rang 9 (`GroupMixedCodes`, `kesh-core/src/accounting/vat_lines.rs` l. 888, **non repliable**,
      `refus_repliable`, `diminutions_tva.rs`) rend `DbError::Invariant`, soit `500` : le test rougirait pour cette cause,
      non pour la recopie du code, et ne passerait après 85-8a1 que par l'**ordre** de ses gardes. Retoucher l'unique base
      d'un code **taxé** (`VN` seul, ou `VR`) laisserait sa ligne de TVA orpheline : recoupement (`409
      SALE_VAT_NOT_FOUND`) ou rang 9 ou 10. La base `EX` retouchée ne change ni compte, ni montant, ni ligne de TVA : le
      recoupement (`miroir_de_la_vente`, `credit_notes.rs` l. 370-440 : lignes de TVA, créance, bases par compte) passe.
      **Le test asserte que la réponse n'est ni `SALE_VAT_NOT_FOUND` ni `500`** (sinon le montage est à reprendre, il ne
      prouve rien), puis : l'avoir est créé (`201`), **aucune ligne** (écriture, miroir, lignes d'avoir) ne porte
      `SANSIP`, **l'écriture de l'avoir est entièrement non codée** (le repli est celui d'une écriture, 85-8a1 AC-1 : aucune de
      ses lignes, `VN` comprise, ne porte de `vat_code_id`), la réponse porte l'**avertissement du repli** sous la forme
      que fixe 85-8a1 (C-8a1-7) — `warnings` **contient l'objet**
      `{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "purchase_code_on_sale" } }` (sans autre champ dans
      `details`) — et l'audit de l'avoir le retient (`vatWarnings`, même objet). **Le montage tient dans une période non
      déposée** : le jugement du gel par le repli (85-8a1 C-8a1-11) est prouvé par son test de dépôt (AC-2 b, mutation
      M-S3), non dupliqué ici ; l'étape 0 relit au code que `juger_gel_version_codee` est bien appelée dans le repli
      (AC-4 d). Sans ces deux dernières assertions, « aucune ligne `SANSIP` » serait vrai à vide d'un avoir
      qui n'aurait été codé d'aucune façon.
   c. **Solde** (escompte et perte, deux factures) : **la version codée d'un solde se construit sur les lignes de la facture**
      (`invoice_settlements_write.rs` l. 768-810 : `entrees_par_code(&pied.par_taux)`, `bases_codees`), **non sur celles de
      l'écriture de vente**, qui ne sert qu'au recoupement et à `ecriture_de_vente_codee` : retoucher l'écriture seule ne
      ferait jamais recopier `SANSIP` par le solde, et le test passerait sur le code actuel comme sur le correctif
      (**vide**, mutation M3 sans effet). Le montage retouche donc, sur la facture à `VN` et `EX`, **la ligne `EX` de
      `invoice_lines` et la base `EX` de l'écriture de vente** (`vat_code_id = <SANSIP>` des deux, sans changer ni
      montant ni taux : la part `EX` est « sans TVA », `parts_sans_tva`, et s'écrit en ligne de base codée au débit du
      compte de la nature quand celui-ci n'est pas une charge, `nature_est_une_charge`). **Le compte de la nature doit
      être un compte de produit** (relevé à la validation P3) : le montage `monter` désigne `4000`, une **charge**, pour
      l'escompte et la perte (`diminutions_codees_e2e.rs` l. 69-79) ; pour une nature de charge, `bases_codees` rend une
      liste vide (`invoice_settlements_write.rs` l. 1183-1185), la version codée n'a **aucune** ligne `SANSIP`, le test
      serait vert sur la tête sans correctif (vide) **et rouge après 85-8a1** (aucun repli : `Coder` et l'avertissement
      `untaxed_part`, dont `codeIds` porte l'identifiant de `SANSIP`, l. 997-1000). T-3 appelle donc
      `nature_de_produit(&m)` (même fichier, l. 1050 : compte `3800` de type `Revenue` désigné pour l'escompte **et** la
      perte) avant de solder. **Deux factures** (un solde clôt le reste : l'escompte et la perte ne se jouent pas sur la
      même facture), chacune `VN` + `EX`, retouchée et réglée en partie. Mêmes assertions que b : réponse
      ni `409 SALE_VAT_NOT_FOUND` ni `500`, solde créé, **aucune** ligne de l'écriture du solde ni part de `write_off_vat`
      (`vatShares`) ne porte `SANSIP`, avertissement du repli rendu (même objet qu'en b, réponse et `vatWarnings`), et
      **aucun** `untaxed_part` (preuve que la base codée de la part `EX` a bien été construite, puis repliée). **À l'étape 0**, le développeur joue ce montage sur
      la tête **avant** le correctif de 85-8a1 si son état le permet (sinon sur son commit parent, en lecture) et écrit au
      Change Log si le test est rouge (attendu) ou vert ; **vert sur le code sans correctif = test vide** : le montage se
      reprend, ou le test est remplacé par le test de dépôt de 85-8a1 (AC-2 b) cité, et le Change Log le dit.
   **Lecture du code à la validation de la fiche** : aucun contrôle de rang 1 à 8 n'écarte un code de genre `purchase`
   sur une ligne de base à **crédit d'un produit** — le seul contrôle de genre des rangs est le rang 8, code de **vente**
   au **débit d'une charge** (`crates/kesh-core/src/accounting/vat_lines.rs` l. 646-647) ; `SANSIP` est valide pour toutes
   les méthodes (`crates/kesh-core/src/accounting/vat_codes.rs` l. 738-745, `TOUTES`), si bien que `controler_sans_ecrire` (`diminutions_tva.rs` l. 303)
   rend `None` et que `decider_codage_diminution` rend `Coder(lignes)` : **sur la tête sans correctif, les tests b et c
   rougissent** (recopie de `SANSIP`) — le test c **seulement** parce que son montage retouche la ligne de
   `invoice_lines` et prend une nature de produit (AC-1 c ; aucun chemin de l'API n'expose le solde, 85-8a1 Contexte
   point 3) — c'est un **défaut comptable de l'epic** (85-5), ni de la dette ni une issue.
   **Son correctif est celui de 85-8a1 (AC-1)**, développée **avant** cette story (décision du coordinateur, 2026-12-16 ;
   ordre 85-8a1, 85-8a2, 85-8b) : le repli signalé de l'avoir et du solde pour une version codée d'un code d'achat ou
   d'acquisition, par un prédicat de `kesh-core` qui lit le **genre sur les codes** de la version codée (`purchase` ou
   `acquisition`, C-8a1-4 : `correction` exclu) — ce n'est **pas** la négation de `code_de_vente_admis` (C-8a1-3). **Cette story ne garde que les preuves de bout en
   bout** : T-2 et T-3 sont **verts dès leur écriture** (85-8a1 est fusionnée dans la branche de l'epic, D-2), et leur
   rouge se démontre par la mutation M3 (= M-S1 de 85-8a1) et par l'essai de l'étape 0 ci-dessus ; **aucun `#[ignore]`**
   n'est admis (AC-12). Si 85-8a1 a déjà écrit un test HTTP minimal de l'avoir (son AC-2 c) dans
   `diminutions_codees_e2e.rs`, **T-2 le reprend et le complète** sous le nom prescrit, sans en laisser deux copies (DRY).
   Si T-2 ou T-3 reste rouge après 85-8a1, le défaut n'est pas corrigé : le développeur le signale à l'orchestrateur, ne
   modifie pas le code de production de 85-8a1 et laisse la story en `in-progress`.
2. **AC-2 — « rôle » au lieu de « type » dans le refus de rôle** (entrée 2 ; P4, `bug` cosmétique : texte faux visible ;
   origine : LOW de la reprise de main, arbitrage du coordinateur du 2026-12-12). Critère de fin : quand **toutes** les
   entrées de `details.rejected` sont des refus de rôle (`role: Some`), la dernière phrase du `message` de
   `DESIGNATED_ACCOUNT_WRONG_TYPE` est la **phrase d'action de rôle** (clé neuve
   `error-designated-account-wrong-role-action`, quatre locales, texte au § Dev Notes) et ne contient plus « type » ;
   dans tous les autres cas (refus de type seul, ou liste mêlée — non atteignable aujourd'hui, C-8b-3), la phrase
   existante `error-designated-account-wrong-type-action` est inchangée. **Le code d'erreur, le statut `400` et
   `details` ne changent pas** (contrat inchangé : `DESIGNATED_ACCOUNT_WRONG_TYPE`, `expectedRole`, `actualRole`).
   Tests d'abord : (i) test d'intégration `un_compte_de_tva_due_sans_le_role_est_refuse_en_le_nommant`
   (`invoice_vat_codes_e2e.rs`) étendu : pour chaque cas (sans rôle, `ForeignVatPayable`) le `message` contient le mot
   « rôle » dans sa **dernière phrase** et ne contient ni « bon type » ni « type d’origine » ; (ii) test d'intégration
   `designated_account_type_e2e.rs` (refus de type) : le `message` garde la phrase de type, **sans** « rôle » ; (iii)
   test unitaire de `designated_account_wrong_type_response` (module `tests` de `crates/kesh-api/src/errors.rs`) sur les
   trois entrées : rôle seul → phrase de rôle ; type seul → phrase de type ; mêlée → phrase de type (cas verrouillé par
   C-8b-3). **Garde G9** (`crates/kesh-api/tests/textes_coherents.rs`, l. 1108) : ajouter la clé neuve avec son nombre de
   sites (1) et, pour mémoire, `error-designated-account-wrong-role` (jamais inscrite) avec `{ $account }` et
   `{ $setting }`.
3. **AC-3 — Guillemets `«~…~»` des deux manuels** (entrée 3 ; P4, `documentation`; origine : revue d'intégration de
   85-6, L-1). Critère de fin : dans `docs/manual/fr/chapitres/utilisateur/facturation.tex` et
   `rapports-comptables.tex`, **aucune** ouverture `«` n'est suivie d'une espace ordinaire et **aucune** fermeture `»`
   n'est précédée d'une espace ordinaire, y compris sur une fin ou un début de ligne :
   `grep -nP '«(?!~)' <fichier>` et `grep -nP '(?<!~)»' <fichier>` ne rendent **rien** (hors environnements verbatim ou
   `lstlisting`, vérifiés à la main, listés au Change Log). Chaque remplacement garde le texte : `« 3 factures »` →
   `«~3 factures~»`. **Inventaire des sites non résolus** (§ Dev Notes) : liste close des lignes avant et après,
   recomptée à la source ; les autres fichiers du manuel (même défaut, hors plafond) sont tracés en issue (AC-11), non
   corrigés ici. Pas de PDF commité ; le PDF se régénère **localement** (`make fr`) pour constater que la compilation
   passe, sans le commiter. **Coordination avec 85-8a1 et 85-8a2** (développées avant) : elles écrivent des phrases dans
   `rapports-comptables.tex` (85-8a1 AC-11) et `facturation.tex` (85-8a2 AC-5, ligne `% R059`) ; les numéros de ligne de
   cet AC se **relèvent au développement**, après leurs fusions, et leurs phrases neuves doivent déjà être en `«~…~»`
   (sinon elles entrent dans l'inventaire, listées à part). Aucune phrase de leurs fiches n'est réécrite pour autre chose
   que la convention.

### B. Documentation d'un tenant

4. **AC-4 — Recontrôles repris de la cadre** : AC-2 (recoupements Epics 70 et 101), AC-3 (interface 8.3), AC-8
   (règles transversales a à g, une ligne de Change Log par règle avec la commande lancée et son résultat) et AC-9
   (questions « à confirmer ») de `85-8-solde.md`, à l'**état de `main` et des branches distantes au jour du
   développement**. Compléments propres à cette fiche : (a) AC-8 (b), **l'inventaire fermé des chemins d'écriture** inclut
   désormais la **case d'autoliquidation** de 85-6b1 (route de la facture, validation, avoir) ; (b) AC-8 (c), aucun nom de
   code du jeu suisse en dur : la liste des noms recherchés comprend **`SANSIP` et `PSETRUE`**, hors tests et hors
   données du jeu ; (c) AC-8 (e), règle d'interface : si 85-6b2 est fusionnée à ce moment, la case et le dialogue du code
   s'y relisent ; sinon le Change Log le dit (D-1) ; (d) **le gel tient** (AC-8 (b) de la cadre) : l'inventaire relit au
   code que le repli d'un code d'achat ou d'acquisition (85-8a1) **juge le gel** avant de rendre `ReplierSignale`
   (`grep -nF "juger_gel_version_codee" crates/kesh-db/src/repositories/diminutions_tva.rs` : un appel dans ce repli, ligne
   citée) et que son test de dépôt « période déposée » existe ; un appel absent est un défaut de 85-8a1 (chemin d'écriture
   sans gel), signalé à l'orchestrateur, non corrigé ici. Les écarts ne se corrigent pas ici s'ils touchent le code d'une
   story : ils sont une entrée de dette **du plafond déjà plein** (donc une issue, AC-11) ou, pour un P1, un signal à
   l'orchestrateur.
5. **AC-5 — Manuel d'administration** (`docs/manual/fr/chapitres/administration/`, `.tex` seulement) :
   a. **`mise-a-jour-de-kesh.tex`, section `sec:maj-epic-85`** (titre « Passer à la release de l'Epic 85 », formule
      remplacée au tag) : réécrite sur le modèle de `sec:maj-0-27-0` (l. 85-92). Elle dit **en tête** : (1) « Prenez avant
      la mise à jour la sauvegarde complète — la base, un `.keshbackup` et le dossier des documents » ; la sauvegarde
      que Kesh écrit seul dans `backup/pre-upgrade/` (`sec:sauvegarde-avant-maj`) ne la remplace pas ; (2) la release
      porte **deux migrations de l'epic**, de structure seule, **non breaking** : `20261216000001_vat_documents` (colonnes
      neuves sur articles, lignes de facture, d'avoir et de facture fournisseur, factures, avoirs, contacts, réglages de
      facturation ; aucune ligne réécrite) et `20261217000001_invoice_reverse_charge` (la case d'autoliquidation d'une
      facture et l'attribut d'un code) ; `kesh_version_min_required` **reste à `0.17.6`** ; (3) le retour à la version
      précédente passe **par la sauvegarde** (l'image précédente ne démarre pas sur une base migrée, § `sec:revenir-version-precedente`),
      et tout ce qui a été saisi depuis la mise à jour est alors perdu ; (4) dans l'autre sens, une sauvegarde d'avant la
      mise à jour s'importe : chaque colonne neuve reprend son défaut (type de prix `net`, règle d'arrondi `per_line`,
      case d'autoliquidation vide, `NULL`, lue non cochée ; attribut `reverse_charge` des codes à faux) — le comportement
      des pièces existantes ; (5) **« Ce qu'il faut faire »** : un administrateur
      relance l'installation du jeu suisse (*Paramètres → Codes TVA → Installer le jeu suisse*) pour recevoir `SANSIP` et
      `PSETRUE` ; (6) le paragraphe « Pour les intégrations » existant est **complété**, une phrase par changement de contrat
      de l'epic, renvoyant à `docs/api-external.md` (liste au § Dev Notes). Les nombres (« 109 au total », « deux
      migrations de l'epic ») sont **recomptés à la source** et déclarés avec leur périmètre. **La section ne cite que les
      deux migrations de l'Epic 85** (Q-8b-1, tranchée) : l'Epic 84 part dans la release précédente ; pour une installation
      plus ancienne, une phrase dit l'ordre, sans citer les migrations de la release précédente ni lui donner un numéro
      de version avant le tag (formule remplacée au tag, C-8b-6). **Relevé à la validation P2** : la section
      d'administration de l'Epic 84 **n'existe pas** dans la branche (`grep -nE "Epic 84|vat_returns"
      docs/manual/fr/chapitres/administration/*.tex` ne rend rien ; la plus proche est `sec:maj-0-27-0`). **Précisé à la
      validation P3** : la phrase ne renvoie donc **à aucune section absente**, ni par `\ref` (un `\ref` pendant imprime
      « ?? ») ni par le texte (« la mise à jour de la release précédente, à appliquer d'abord » enverrait l'administrateur
      chercher une section qui n'existe pas) ; elle suit la formule de `sec:maj-0-27-0` (l. 88), qui renvoie aux sections
      **existantes** : « elle se pose sur la release précédente ; depuis une version antérieure, appliquez d'abord les
      sections suivantes, dans l'ordre ». **Au développement**, un `grep` de l'étiquette de la section de l'Epic 84 : si
      elle existe alors, la phrase la nomme par `\ref` (« elle se pose sur … (\S\ref{…}) »). Le
      total « 109 » **compte la migration de l'Epic 84** (`20261211000001_vat_returns`, 107e ; les deux de l'Epic 85, 108e
      et 109e) : il se déclare comme total de la base de code à la release, périmètre dit, sans citer cette migration ; les
      « deux migrations de l'epic » sont, elles, celles de l'Epic 85. Le manque de la section de l'Epic 84 se signale à
      l'orchestrateur (« À reprendre ailleurs » du rapport P2 ; le Change Log de cette fiche le répète au développement
      si l'état n'a pas changé).
   b. **`sauvegarde-et-restauration.tex`** : la liste des colonnes du `.keshbackup` n'est pas réécrite, mais la phrase de
      compatibilité dit qu'une sauvegarde d'avant les deux migrations s'importe (colonnes absentes admises, liste close
      `kesh-db::backup`) et qu'une version antérieure refuse une sauvegarde qui les porte
      (`INVALID_BACKUP_STRUCTURE`) ; les dix-sept colonnes de 85-2 et les deux de 85-6b1 sont **recomptées** contre
      `crates/kesh-db/src/backup.rs` avant d'être citées.
   c. **`conformite-legale-suisse.tex`** : les mentions de l'art. 26 LTVA imprimées (exportation, prestation à l'étranger,
      exclusion, procédure de déclaration, autoliquidation) et le numéro TVA du client et de la société ; marquées
      **« à confirmer »** là où l'AC-9 de la cadre le veut (langue des mentions, texte d'autoliquidation).
   d. Une seule voix : mêmes noms d'écrans et de boutons que les catalogues fr-CH, mêmes codes que `errors.rs` ; aucune
      phrase contredite par une autre.
6. **AC-6 — Manuel utilisateur relu d'un tenant** (`docs/manual/fr/chapitres/utilisateur/`) : `facturation.tex`
   (factures, avoirs, soldes, pied, code de ligne, type de prix, case d'autoliquidation, mise en page), `carnet-d-adresses.tex`
   (numéro TVA du contact), `factures-fournisseurs-et-paiements.tex` (code par ligne, TVA facturée, convention HT ou
   TTC, TVA d'importation, `SANSIP`), `rapports-comptables.tex` (« les trente et un codes », attribut d'autoliquidation,
   ce qui reste à coder). **Contrôles** : (a) aucune phrase ne dit qu'une mention d'autoliquidation « n'est pas encore
   imprimée d'office » (formule de 85-6, périmée par 85-6b1 : `facturation.tex` l. 706-717 la décrit déjà ; chercher les
   restes avec `grep -nE "pas encore|à ajouter par une ligne de commentaire" facturation.tex`) ; (b) les points « à
   confirmer » (AC-9 de la cadre) y sont marqués tels ; (c) les noms d'écrans, de boutons, de champs sont ceux des
   catalogues ; (d) **ce que 85-8a2 et 85-8a1 écrivent** (85-8a2 : la limite du rappel, ligne l. ~332 de `facturation.tex`,
   marque `% R059`, remplacée par la règle de repli ; 85-8a1 : l'avertissement d'un code d'achat sur un compte de
   produit, son effet au chiffre 200, la phrase du décompte et celle de l'avoir et du solde, dans
   `rapports-comptables.tex`, **et** la phrase de saisie codée de `ecritures-comptables.tex`, à côté de la règle du rang 8,
   85-8a1 AC-11) est relu **après** leurs fusions, d'une seule voix avec le reste, et n'est pas réécrit ici
   (D-2) ; seul un **écart avec le code ou avec une autre phrase** se corrige, au Change Log ; (e) **ce que la 85-6b2 réécrit** (case à
   l'écran, dialogue du code) est relu après sa fusion, sinon marqué au Change Log. Le PDF de chaque manuel touché se
   **régénère localement** (`make fr` sous `docs/manual/`), s'aplatit (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`)
   et se grep pour chaque phrase neuve ; **aucun PDF n'est commité**. Chaque écart corrigé est listé au Change Log
   (fichier, phrase avant et après, en une ligne). Périmètre : les sections écrites ou changées par l'Epic 85 ; le
   chapitre TVA entier et le guide de l'API de la TVA relèvent de la story 8.4 de l'Epic 88 (#1692).
7. **AC-7 — `docs/api-external.md` relu d'un tenant** : chaque champ, refus et avertissement neuf de l'epic (fichier
   d'epic, § Contrat de l'API et § Noms partagés) est décrit **une fois**, au bon endroit (sections « Les factures client
   codées », « Les factures fournisseur codées », « Le pied d'une facture ou d'un avoir », « Solder le reste d'une
   facture », « Émettre un avoir », tableau des erreurs § 10), ⚠️ pour chaque changement de contrat. Recompte contre le code,
   en **deux listes closes** que la fiche signe :
   a. **Codes de refus** — pour chacun : présent dans `crates/kesh-db/src/errors.rs` (`error_code()`) ou
      `crates/kesh-api/src/errors.rs`, **et** au document ; liste de départ : `VAT_CODE_REQUIRED`,
      `PRICE_TYPE_NOT_SERVED`, `SALE_VAT_NOT_FOUND`, `VAT_SALE_CODE_EXPECTED`, `CONTACT_VAT_NUMBER_INVALID`,
      `INVOICE_LINE_PRODUCT_NOT_FOUND`, `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `VAT_ACQUISITION_RATE_MISSING`,
      `VAT_PERIOD_FILED` (annulations), `DESIGNATED_ACCOUNT_WRONG_TYPE` (refus de rôle), et ceux que les fiches ont ajoutés
      depuis (relevé : `git diff` des fichiers d'erreurs depuis la tête de l'Epic 84, déclaré).
   b. **Avertissements** (`warnings[].code`) — chacun dans le code (`"CODE"` entre guillemets : `grep -rn '"VAT_…"' crates
      --include=*.rs` hors tests) et au document : `VAT_AMOUNT_DEVIATION`, `VAT_CODE_COUNTRY_MISMATCH`,
      `VAT_DOCUMENT_NOT_CODED` (et ses raisons), `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`,
      `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`, les trois avertissements de la case d'autoliquidation (lus au code de 85-6b1 :
      `REVERSE_CHARGE_CODE_UNCHECKED`, `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT`, `REVERSE_CHARGE_WITH_SWISS_VAT`, chacun déjà
      au document), et **ceux de 85-8a1** : `VAT_PURCHASE_CODE_ON_REVENUE` (écritures, `warnings` et `vatWarnings`) et
      `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (liste des avertissements du formulaire), plus le **repli signalé** de l'avoir et
      du solde pour un code d'achat ou d'acquisition (`VAT_DOCUMENT_NOT_CODED`, raison neuve `details.reason = "purchase_code_on_sale"`,
      fixée par 85-8a1 C-8a1-7). Les noms de 85-8a1 sont **relus au code** une fois la story fusionnée, non supposés ;
      un écart avec C-8a1-7 se signale à l'orchestrateur.
   **Aucun code retiré ou renommé en cours d'epic ne reste décrit** ; réciproquement chaque code de l'epic existe dans le
   code (liste des écarts au Change Log). **Champs** : `vatCodeId`, `priceType`, `vatNumber`, `supplyCountry`,
   `customerVatNumber`, `vatRounding`, `footer`, `defaultProductPriceType`, `pricesIncludeVat`, `declaredBaseAmount`,
   `vatShares`, `warnings`, valeur neuve `cancelBlockedBy = "VAT_PERIOD_FILED"` (les champs `cancellable`, `cancelBlockedBy`, `cancelBlockedLabel` existaient avant l'epic : seule la valeur est neuve), `reverseCharge`, `reverseChargeProposed`, `details.rejected[].expectedRole` et `actualRole` (facultatifs, refus de rôle
   de la TVA due, point 17), colonne `reverse_charge` des exports CSV `invoices` et
   `vat_codes`. **Comportements de 85-8a2** : `GET /vat-codes/proposal` (sans contexte) et `POST /journal-entries/vat-assistant` rendent
   `null` au lieu du code « sans impôt préalable » dans une année en dette fiscale nette ou au taux forfaitaire (jamais
   hors inscription ; les autres chemins de proposition — rapprochement, frais de prestataire, recodage — ne le proposent
   plus non plus, sans changement de champ), et le **rappel** d'une facture validée **dont la facture se rend** ne rend plus
   `400 INVOICE_TOO_MANY_LINES_FOR_PDF` (85-8a2 AC-1 et AC-10 : le refus faute de place disparaît pour un tel rappel ;
   **il reste rendu, sous ce code, pour le rappel d'une pièce de plus de neuf lignes** — pré-filtre
   `depasse_le_prefiltre`, `invoice_pdf_service.rs`, appliqué à la facture comme au rappel — **et pour une pièce validée
   avant la v0.20.0 (contrôle `INVOICE_LINES_DO_NOT_FIT_PDF`, borne de 85-8a2 AC-10) ou modifiée entre le contrôle et la
   validation** ; `INVOICE_PDF_HEADER_OVERFLOW` vaut encore
   pour le rappel ; la phrase de `docs/api-external.md` l. 1119 et la ligne de ce code au tableau des erreurs, l. 3577,
   se relisent contre ce texte, tel que 85-8a2 l'écrit : **jamais « le rappel n'est plus jamais refusé »**). **Routes et rôles** contre
   `crates/kesh-api/src/lib.rs`. Le texte du refus de rôle (l. ~3483 du tableau des
   erreurs) dit, **après** AC-2, que la phrase d'action de ce refus nomme le rôle. Le contrat **ne change pas** du fait de
   cette fiche (AC-2 : texte seul).
8. **AC-8 — Recompte unique des codes de l'epic** : cet AC regroupe la commande de recompte de l'AC-7 et fixe qu'elle est
   **rejouée au dernier commit de doc** ; son résultat (deux listes, effectifs, écarts) est écrit au Change Log avec son
   périmètre (commit de départ, fichiers). [Fusionné avec AC-7 a et b : un seul recompte, deux listes.]
9. **AC-9 — Notes de version assemblées** au fichier d'epic (`epic-85-documents-codes.md`, § « Notes de version »,
   remplacer le texte « À assembler à la release »), depuis les sections « Notes de version » des fiches **85-1, 85-2,
   85-3, 85-4a, 85-4b, 85-5, 85-6, 85-6b1, 85-6b2, 85-7a, 85-7b, 85-8a1, 85-8a2** (treize) et de cette fiche (quatorze ;
   la fiche mère 85-8a, `split`, n'a pas de note), **dédoublonnées, en une seule
   voix**, rangées *Ajouté / Modifié / Corrigé / Sécurité* ; **en tête, dans cet ordre** : (1) ⚠️ **sauvegarde complète
   avant la mise à jour** (base, `.keshbackup`, dossier des documents), **deux migrations** de l'epic
   (`20261216000001_vat_documents` et `20261217000001_invoice_reverse_charge`), DDL seul, non breaking,
   `kesh_version_min_required` inchangé, retour par la sauvegarde ; (2) ⚠️ **changements de contrat de l'API**, chacun classé
   selon § *Versions de l'API* (**ajout** : champ ou code neuf, dont les avertissements `VAT_PURCHASE_CODE_ON_REVENUE` et
   `VAT_FORM_PURCHASE_CODE_ON_REVENUE` de 85-8a1 ; **rupture ou correction d'un comportement contraire au contrat** :
   refus neuf sur une validation qui réussissait — dont la capacité plus étroite du PDF d'une facture codée, `INVOICE_LINES_DO_NOT_FIT_PDF`, et le refus de rôle de la TVA due, `DESIGNATED_ACCOUNT_WRONG_TYPE` (point 17) —, `409 VAT_PERIOD_FILED` à l'annulation d'une écriture codée d'une période déposée, `PUT /products` sans `vatCodeId` qui efface le code, totaux des pièces
   neuves arrondis par taux, lignes de TVA par code dans l'écriture, `SALE_VAT_NOT_FOUND` et fin du refus de TVA due du
   solde, **proposition `null` du code sans impôt préalable en dette fiscale nette et au taux forfaitaire** de 85-8a2,
   **rappel qui ne rend plus `INVOICE_TOO_MANY_LINES_FOR_PDF` faute de place** de 85-8a2 (nuancé : le refus subsiste au-delà de
   neuf lignes, pour une pièce validée avant la v0.20.0 ou modifiée entre le contrôle et la validation, § Dev Notes, point 13), **avoir et solde qui replient** au lieu de
   recopier un code d'achat ou d'acquisition de 85-8a1, avec l'avertissement `VAT_DOCUMENT_NOT_CODED` de raison neuve
   `purchase_code_on_sale`) ; (3) **limites** : documents des années en TDFN, taux forfaitaire ou contre-prestations reçues non
   codés (Epics 86, 87) ; prix TTC non servis (Epic 88, story 8.3) ; textes « à confirmer » (AC-9 de la cadre).
   **Contradictions à résoudre dans l'assemblage** (relevées à la lecture des notes) : (i) 85-6 dit la mention
   d'autoliquidation « pas encore imprimée d'office » — **remplacée** par 85-6b1 (imprimée quand la case est cochée) ;
   (ii) 85-7a dit « trente codes » — **trente et un** avec `PSETRUE` ; (iii) 85-6b1 dit la case « visible à l'écran avec
   85-6b2 » — dire qu'elle l'est, 85-6b2 étant de la même release ; (iv) la formule « 85-6 : pièce ancienne qui ne
   tiendrait pas … conditions réduites à une ligne » se combine avec la règle de repli du **rappel** (85-8a2) : une seule
   phrase, écrite telle que la fiche 85-8a2 la dit (« le rappel d'une facture validée se rend dès que la facture se
   rend »), **sans** la formule absolue « une facture validée se réimprime toujours » de 85-6, que le pré-filtre à neuf
   lignes et le refus d'en-tête contredisent ; (v) la limite
   « `PRICE_TYPE_NOT_SERVED` » de 85-4a et « prix saisis hors taxe » de 85-4b : une seule phrase ; (vi) 85-5 dit que
   l'avoir et le solde « héritent du code » de la vente : **complété** par 85-8a1 (jamais un code d'achat ou
   d'acquisition : repli signalé) — une phrase ; (vii) toute phrase de 85-7a ou 85-7b qui dit le code « sans impôt
   préalable » proposé sans réserve de méthode est **corrigée** par 85-8a2 (non proposé en dette fiscale nette ni au taux
   forfaitaire ; resté proposé hors inscription) ; (viii) les notes de 85-4a et de 85-7a, qui n'énoncent pas tous leurs refus
   neufs, sont **complétées** par les points 15, 17 et 18 du § Dev Notes, tels que `docs/api-external.md` les écrit : refus de rôle
   de la TVA due (`expectedRole`, `actualRole`), `CONTACT_VAT_NUMBER_INVALID`, `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE` et
   `VAT_CODE_IN_USE` étendus aux factures et articles, `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`,
   `SUPPLIER_LINE_VAT_CODE_KIND` (l'assemblage lit la liste close des points 15, 17 et 18, non les seules notes). Les issues que la PR de
   release ferme (#525, #1198, #396) se disent à la PR par `closes`, jamais dans un message de commit ; #391 est citée
   par `refs`. **Le `CHANGELOG.md` n'est pas écrit.** La note d'**85-6b2** (fiche `ready-for-dev` au moment de cette
   rédaction) est assemblée **telle qu'elle est écrite** et **relue à la fusion** de 85-6b2 : si cette story n'est pas
   close à la fin de l'assemblage, le Change Log le dit et la ligne reste marquée « provisoire ».
10. **AC-10 — Registre, statuts, compteurs** : (a) registre `epic-85-choix-autonomes.md` complet **par union** : toutes les
    entrées `C-` et `Q-` des fiches (`grep -ohE '^- \*\*[CQ]-[0-9a-z]+-[0-9]+' _bmad-output/implementation-artifacts/85-*.md
    | sort | uniq -d` ne rend aucun doublon, et la même liste sans `-d`, comparée par `comm -23` à celle du registre, ne rend
    aucune entrée absente du registre ; les entrées de 85-8b, de 85-8a1 et de 85-8a2 y sont reportées **par l'orchestrateur**,
    cette story vérifie seulement qu'elles y sont) ; (b) fiches des stories `done` (dont 85-8a1 et 85-8a2 ; 85-6b, 85-8-solde et 85-8a sont `split`, déjà au registre d'avancement),
    ligne `epic-85` de `sprint-status.yaml` à jour (`ready-for-release` quand l'AC-12 est tenu) ; (c) **compteurs recomptés à la source**,
    jamais incrémentés : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (relevé par la garde ; la clé neuve
    de l'AC-2 est une clé de **catalogue serveur**, elle ne le fait pas bouger ; les clés d'écran de 85-8a1 (AC-5, AC-8) le
    relèvent déjà : à constater, non à supposer),
    `ls crates/kesh-db/migrations/*.sql | wc -l` et `grep -c '^| `20' docs/migrations-idempotence-audit.md` contre les
    **deux sites du total** et les **trois compteurs de partition** de l'audit (P5), `migrations.sha384`.
11. **AC-11 — Issues à ouvrir (au-delà du plafond)** : la fiche **vérifie** que chacune est écrite au fichier d'issues
    de l'epic (`kesh-gate-logs/epic-tva/epic-85/issues-a-ouvrir.md`, hors dépôt) avec priorité et étiquette, une issue par
    problème, **et n'en reprend aucune** : recodage partiel à deux codes de même taux (P3 `bug`) ; solde replié d'une vente
    à deux comptes de TVA (P3 `bug`) ; avoir sans contrôle de capacité du PDF à sa création (P3 `bug`) ; deux codes de
    refus pour le même compte de TVA due mal désigné, client et fournisseur (P4 `bug`) ; trois constructeurs du JSON
    d'année non servie et « chiffre 200 » et « chiffre 235 » en dur (P4 `technical-debt`) ; manuel fournisseur
    (rapprochement absent de la liste d'annulation, puce du repassage, phrase de ~35 mots ; P4 `documentation`). **À vérifier au fichier d'issues** (déjà écrit par l'orchestrateur, `issues-a-ouvrir.md`, ligne « (P4, documentation) Guillemets » ; sinon à ajouter par cette fiche, une issue chacune) : (i) *Guillemets `« … »` à espace ordinaire dans les autres chapitres du manuel
    FR* (P4 `documentation` ; comptage par fichier de `grep -cE '« | »'`, chapitres hors `facturation.tex` et
    `rapports-comptables.tex`) ; (ii) tout écart de l'AC-4 qui n'est pas un P1 et ne tient pas dans le plafond.
12. **AC-12 — Epic terminé** : repris de l'AC-10 de la cadre. Après le dernier commit de **code** de l'epic (celui de
    cette fiche pour AC-1 et AC-2, ou celui de 85-8a1 / 85-8a2 / 85-6b2 s'ils sont plus tardifs), le **gate complet**
    (`scripts/gate-ci.sh`, nextest comprise) et l'**E2E complet** (`fr_CH`) sont verts sur la tête de la branche, poussée ;
    chiffres déclarés **tels qu'ils ont tourné** (périmètre et commit nommés) ; les sept échecs attendus de la KF-029 jugés
    fichier par fichier (`docs/testing.md`) ; **les deux régressions de l'epic déjà connues** sont vérifiées : `journal-entry-line-attributes.spec.ts`
    (corrigée par 85-4b P2) et les specs `vat-concordance` et `vat-recoding` (« validate failed: 400 » relevé à 85-4b P2) —
    toute autre spec qui valide une facture non codée après une inscription à la TVA est relevée. Puis `epic-85` passe
    `ready-for-release`. Un commit qui ne porte que des comptes rendus ou de la documentation après l'E2E ne l'oblige pas à
    repasser ; un commit de code, si. Les modifications de cette fiche (production : AC-2 ; tests : AC-1) et les correctifs
    de 85-8a1 (dont le repli de l'avoir et du solde) et de 85-8a2 sont du code : le gate complet et l'E2E complet passent
    **après** eux, les tests T-2 et T-3 verts **sans** `#[ignore]`.

## Tâches

- [x] T0 — Étape 0 (§ Dépendances) : lire au code l'état des treize stories (85-1 à 85-7b, 85-8a1, 85-8a2), des Epics 70, 101, 88 ; relever pour chacun
      des trois items le texte exact à corriger (AC-3 : inventaire des sites) ; recontrôler le § « Recontrôle à l'étape 0 ».
- [x] T1 — **Tests d'abord** : (AC-1) les trois tests `SANSIP` (montage `VN` + `EX`, AC-1 b et c), sur la tête qui porte
      déjà 85-8a1 : ils y sont **verts**, leur rouge se démontre par l'essai de l'étape 0 (AC-1 c) et par M3 ; (AC-2) les
      trois tests du refus de rôle : les voir **rougir** avant tout correctif ; inscrire les résultats au Change Log.
- [x] T2 — AC-2 : clé `error-designated-account-wrong-role-action` ×4 locales ; branchement dans
      `designated_account_wrong_type_response` ; garde G9 ; `docs/api-external.md` (tableau des erreurs).
- [x] T3 — AC-3 : guillemets des deux manuels, inventaire avant et après, compilation locale des deux manuels.
- [x] T4 — Recontrôles de la cadre : AC-2, AC-3, AC-8, AC-9 (§ Contexte), résultats au Change Log.
- [x] T5 — AC-5, AC-6, AC-7 : manuel d'administration, manuel utilisateur, `docs/api-external.md`.
- [x] T6 — AC-9 : notes de version assemblées au fichier d'epic.
- [x] T7 — AC-10, AC-11 : registre, statuts, compteurs, issues vérifiées.
- [x] T8 — Mutations (§ Mutations prescrites), puis gates (AC-12) et statut `ready-for-release`. *(Fait : mutations
      M1 à M4, nextest complète et gate frontend au dernier commit de code. Reste à l'orchestrateur, en fin d'epic :
      `scripts/gate-ci.sh`, l'E2E complet sur la tête poussée et le passage d'`epic-85` à `ready-for-release` au
      registre d'avancement, que cette story ne touche pas.)*

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

| # | Test | Fichier | Rougit sans… |
|---|---|---|---|
| T-1 | `sansip_refuse_sur_une_ligne_de_facture_client` (création, validation) | `crates/kesh-api/tests/diminutions_codees_e2e.rs` | le refus `VAT_SALE_CODE_EXPECTED` (genre `purchase`) |
| T-2 | `sansip_jamais_herite_par_un_avoir` (montage `VN` + `EX` ; ni `SALE_VAT_NOT_FOUND` ni `500` ; avoir non codé sur `EX`, avertissement du repli rendu et audité) | idem | le repli de 85-8a1 (AC-1) : **rouge sur la tête sans lui** |
| T-3 | `sansip_jamais_herite_par_un_solde` (ligne `EX` retouchée sur la facture **et** l'écriture ; nature de produit, `nature_de_produit` ; deux factures, escompte et perte, parts `vatShares` comprises) | idem | idem ; **vide si seule l'écriture est retouchée ou si la nature est une charge** (AC-1 c) |
| T-4 | `un_compte_de_tva_due_sans_le_role_est_refuse_en_le_nommant` (étendu : dernière phrase du `message`) | `crates/kesh-api/tests/invoice_vat_codes_e2e.rs` | la phrase d'action de rôle |
| T-5 | `le_refus_de_type_garde_sa_phrase` (pas de « rôle ») | `crates/kesh-api/tests/designated_account_type_e2e.rs` | la sélection de la phrase par le rôle |
| T-6 | trois cas unitaires de `designated_account_wrong_type_response` (rôle seul, type seul, mêlé) | `crates/kesh-api/src/errors.rs` (`mod tests`) | idem, et verrouille C-8b-3 |
| T-7 | garde G9 étendue (clés `…-wrong-role-action`, `…-wrong-role`) | `crates/kesh-api/tests/textes_coherents.rs` | une clé sans site ou sans littéral de repli |
| T-8 | parité des quatre catalogues (garde existante `i18n`) | `crates/kesh-i18n` | une locale oubliée |

Les contrôles de **documentation** n'ont pas de test automatisé (la convention du manuel est vérifiée par des `grep`
écrits au Change Log) ; une garde sur **tous** les chapitres du manuel est écartée (C-8b-5).

## Mutations prescrites (relevées au Change Log : le test nommé rougit, puis la mutation est rétablie)

- **M1** (AC-2) : faire choisir toujours `error-designated-account-wrong-type-action` → T-4 et T-6 rougissent.
- **M2** (AC-2) : faire choisir toujours la phrase de rôle → T-5 et T-6 rougissent.
- **M3** (AC-1) : la mutation qui retire le repli d'un code d'achat ou d'acquisition là où 85-8a1 l'a posé (`decider_codage_diminution`
  ou `controler_sans_ecrire`, au choix de son développement, relevé à son Change Log) — celui du correctif de 85-8a1
  (AC-1) ; **c'est la M-S1 de 85-8a1** → T-2 et T-3 rougissent. Rejouée **ici** (journal sous `e858b/`) parce
  que T-2 et T-3 sont à cette fiche : elle prouve que les tests de bout en bout voient le repli, non seulement les tests
  de dépôt de 85-8a1. Si T-3 reste verte sous M3, son montage est vide (AC-1 c) et se reprend.
- **M4** (AC-1) : faire rendre `true` au prédicat `code_de_vente_admis` (`kesh-core`, appelé par `controler_code_de_vente`,
  `vat_lines.rs` l. 385, et par `controler_validation`, `sale_documents_vat.rs` l. 625) → T-1 rougit, création et
  validation.

## Dev Notes

### Texte de la phrase d'action de rôle (AC-2), quatre locales

Une clé neuve **`error-designated-account-wrong-role-action`**, après `error-designated-account-wrong-type-action`
(catalogues fr-CH, de-CH, it-CH, en-CH, `crates/kesh-i18n/locales/*/messages.ftl`), **dans le bloc de l'Epic 85**, juste
après `error-designated-account-wrong-role` (fr-CH l. 6325, de-CH l. 6225, it-CH l. 6226, en-CH l. 6231), non près de la
phrase de type (l. 417, bloc antérieur : § *Fichiers communs*, chaque epic écrit dans son bloc) ; propositions,
à confronter aux libellés du catalogue du *Plan comptable* avant écriture (le mot « Rôle » de la fiche d'un compte) :

- fr-CH : « Rien n’a été enregistré. Un administrateur doit corriger le réglage concerné — désigner un compte de passif
  qui porte le rôle de TVA due, ou rendre ce rôle au compte, au plan comptable —, puis l’opération pourra être relancée
  telle quelle. »
- de-CH : « Es wurde nichts gespeichert. Eine Administratorin oder ein Administrator muss die betreffende Einstellung
  korrigieren – ein Passivkonto mit der Rolle geschuldete MWST festlegen oder dem Konto diese Rolle im Kontenplan
  zurückgeben –, danach kann der Vorgang unverändert erneut ausgeführt werden. »
- it-CH : « Nulla è stato registrato. Un amministratore deve correggere l’impostazione interessata — designare un conto del
  passivo che abbia il ruolo di IVA dovuta, oppure restituire al conto questo ruolo nel piano dei conti —, poi l’operazione
  potrà essere rilanciata così com’è. »
- en-CH : « Nothing has been saved. An administrator must correct the setting concerned — designate a liability account
  that carries the VAT payable role, or give the account that role back in the chart of accounts — and the operation can
  then be run again as it is. »

Site unique : `designated_account_wrong_type_response` (`crates/kesh-api/src/errors.rs` l. 3914-3965), qui pousse la phrase
d'action : `phrases.push(t("error-designated-account-wrong-type-action", …))`. Le branchement : `let tous_role =
accounts.iter().all(|a| a.role.is_some());` puis le choix de la clé et de son **littéral de repli entier** (la garde G9
ne compare que des littéraux, comme le rappelle le commentaire de `designated_setting_label`). Le nom du **code
d'erreur** (`…_WRONG_TYPE`) et le contrat de `details` ne changent pas (C-8b-4).

### Inventaire des sites non résolus (AC-3, guillemets), à compléter et signer à T3

Liste close, recomptée au développement : `grep -nE '« | »|«$|^ *»' docs/manual/fr/chapitres/utilisateur/facturation.tex`
et `…/rapports-comptables.tex`. Relevé de départ (étape de contexte) : `facturation.tex` l. 47, 48, 52, 640 ;
`rapports-comptables.tex` : trente lignes au total pour les deux fichiers (quatre et vingt-six, recomptées à la validation
P1 par `grep -cP '«(?!~)'` et `grep -cP '(?<!~)»'`, mêmes nombres), dont vingt-six pour ce dernier (dont l. 74,
143-144, 176-182, 260-262, 313, 326-327, 380-388, 397, 430 à recompter). Pour chaque ligne : *traitée* (`«~…~»`),
*verbatim ou `lstlisting` laissé tel quel* (justifié), ou *guillemet imbriqué* (`«~…~«…~»…~»` : cas de `facturation.tex`
l. 640, dont le **second** guillemet, imbriqué, est déjà conforme — seul le premier, `« Adresse du client incomplète~: …
»`, est à traiter). Un guillemet fermant en **début de ligne** (césure) se traite avec son
ouvrant. Rien d'autre que ces deux fichiers (C-8b-5).

### Contenu à écrire à la section `sec:maj-epic-85` — changements de contrat (AC-5 a, point 6)

Une phrase chacune, dans l'ordre de leur gravité pour un client de l'API (les formulations exactes viennent de
`docs/api-external.md`, relue AC-7) : (1) `400 VAT_CODE_REQUIRED` à la validation d'une ligne sans code (année assujettie en
méthode effective) ; (2) `400 VAT_SALE_CODE_EXPECTED` ; `400 PRICE_TYPE_NOT_SERVED` (`gross`) ; (3) taux d'une ligne codée
recalculé depuis le code (`VAT_RATE_FROM_CODE`) ; (4) `PUT /products` sans `vatCodeId` **efface** le code ; (5) totaux
des pièces neuves arrondis par taux (`vatRounding`, `footer`) ; (6) écritures : **une ligne de TVA par code** ; (7) avoir et
solde : TVA corrigée sur le compte de la vente (`409 SALE_VAT_NOT_FOUND`, fin du refus du compte de TVA due au solde,
déjà écrite) ; (8) avoir et solde codés comptent au décompte, `409 VAT_PERIOD_FILED` sur période déposée ; (9) facture
fournisseur : `VAT_RATE_NOT_VALID_AT_DATE` à la saisie, à la complétion et à la validation d'un brouillon, `lineTotal` selon
`pricesIncludeVat`, `VAT_ACQUISITION_RATE_MISSING`, `POST /vat-codes` admet un code `purchase` sans `formBox` ; (10) factures :
`reverseCharge` et `reverseChargeProposed`, colonne `reverse_charge` des exports CSV `invoices` et `vat_codes` ; (11) **85-8a1** :
avertissement `VAT_PURCHASE_CODE_ON_REVENUE` (écritures, assistant, recodage, `vatWarnings`), avertissement
`VAT_FORM_PURCHASE_CODE_ON_REVENUE` du formulaire, avoir et solde qui replient (écriture non codée, repli signalé) au lieu
de recopier un code d'achat ou d'acquisition (`VAT_DOCUMENT_NOT_CODED`, raison `purchase_code_on_sale`) ; (12) **85-8a2** :
`GET /vat-codes/proposal` et assistant TVA rendent `null` pour le code sans impôt préalable en dette fiscale nette et au
taux forfaitaire ; (13) **85-8a2** : le rappel d'une facture validée dont la facture se rend ne rend plus `400 INVOICE_TOO_MANY_LINES_FOR_PDF`
faute de place ; **le refus subsiste** au-delà de neuf lignes (pré-filtre), pour une pièce validée avant la v0.20.0 ou modifiée entre
le contrôle et la validation, et `INVOICE_PDF_HEADER_OVERFLOW` vaut encore (85-8a2 AC-10) ; (14) **85-5** : `409
VAT_PERIOD_FILED` à l'**annulation** d'une écriture codée dont la date tombe dans une période déposée (règlement ou solde
d'une facture client, dé-rapprochement, annulation d'un paiement ou d'une facture fournisseur) ; les lectures l'annoncent par
les champs existants (`cancellable = false`, **valeur neuve** `cancelBlockedBy = "VAT_PERIOD_FILED"`, la période en
`cancelBlockedLabel`) — aucun champ neuf (`docs/api-external.md` l. 3600) ; (15) **85-4a** : un `PUT` de brouillon ou d'article qui ne change que le
code ou le type de prix est désormais enregistré (il rendait `200` sans rien écrire) ; refus neufs `400
INVOICE_LINE_PRODUCT_NOT_FOUND` (`productId` inconnu), `400 CONTACT_VAT_NUMBER_INVALID` (85-4a) et `400
SUPPLIER_LINE_VAT_NOT_ALLOWED` (85-7a), sur des champs ou des cas neufs ; (16) **85-6** : la capacité du PDF d'une facture
codée est plus étroite (pied complet, mentions, conditions sur la ligne du total) : `400 INVOICE_LINES_DO_NOT_FIT_PDF` à la
validation d'une facture codée que l'ancienne mise en page aurait acceptée (relu à `docs/api-external.md` l. 1119, places
par cas) ; (17) **85-4a** : à la validation d'une facture codée qui porte de la TVA, le compte de TVA due désigné doit
porter le rôle `VatPayable` — sinon `400 DESIGNATED_ACCOUNT_WRONG_TYPE`, champs facultatifs neufs `expectedRole`,
`actualRole` (refus neuf sur une validation qui réussissait ; `docs/api-external.md` l. 3483, Q-4a-3) ; `VAT_CODE_NOT_FOUND`
et `VAT_CODE_INACTIVE` rendus aussi par `POST`/`PUT /invoices`, `POST /invoices/{id}/validate` et `POST`/`PUT /products`
(l. 3526, 3527) ; `409 VAT_CODE_IN_USE` aussi pour un code posé sur un article ou une ligne de facture, d'avoir ou de
facture fournisseur (l. 3504) ; (18) **85-7a** : refus neufs `400 SUPPLIER_LINE_VAT_NOT_BELOW_GROSS` et `400
SUPPLIER_LINE_VAT_CODE_KIND` sur les lignes codées d'une facture fournisseur (l. 1003, 1042). Cette liste est **close** : un changement trouvé ailleurs lors de la relecture s'y ajoute avec sa source.

### Sécurité, RBAC, multi-société, audit

Aucune route neuve. AC-2 ne change qu'un texte renvoyé à l'administrateur par un refus déjà existant : mêmes rôles (validation
d'une facture : Comptable ou Administrateur, ou clé d'API d'écriture), même société de la session, rien n'est écrit au refus,
**aucune entrée d'audit** (le refus n'écrit pas). Les tests d'AC-1 s'exécutent sur la société du jeton ; **aucune donnée
d'une autre société** n'est lue. Aucun texte ne nomme une personne ni une entreprise : les jeux d'essai sont fictifs.

### Pas de dérogation à la règle de splitting

Modules touchés : `kesh-api` (réponse d'erreur, tests, garde), `kesh-i18n` (catalogues), manuels FR (`.tex`),
`docs/api-external.md`, fichier d'epic et `_bmad-output/` ; **`kesh-db` n'est pas touché**
(il ne l'est pas : le correctif d'un défaut découvert est celui de 85-8a1, AC-1). Cinq modules ou moins en régime normal ; la fiche est large en
**documentation**, non en code. Signal de splitting (rapport) : aucun.

### Project Structure Notes

Aucune migration, aucun PDF, aucun `CHANGELOG.md`. Les captures, rapports de passe et fichiers d'issues vivent hors du dépôt
(`kesh-gate-logs/`). **Captures d'écran** : **aucun contrôle visible n'est ajouté ni modifié** (le texte d'un refus
s'affiche dans un bandeau existant) ; si le développement constate que le texte du refus de rôle est montré à l'écran de
validation de la fiche d'une facture (`invoice-validate-error`), **une capture** du bandeau (thème clair, base de démonstration)
est prise, hors dépôt, sous `kesh-gate-logs/epic-tva/epic-85/`.

### Recontrôle à l'étape 0 du développement

- **AC-8 (d) de la cadre, écriture des taux** : relire le § « Écriture des taux » du fichier d'epic et les AC des fiches (85-4a
  AC-6, 85-4b AC-18, 85-6 AC-2, 85-7a AC-14) avant de contrôler l'epic contre eux ; citer la ligne lue au Change Log.
- **Statut de 85-3** (en-tête `review`, registre `done`) : relever l'écart, ne pas le corriger sans l'orchestrateur.
- **Annonce de 85-8a1 et de 85-8a2** : lire leurs fiches (`85-8a1-code-achat-sur-vente.md`,
  `85-8a2-rappel-et-methode.md`, **pas** la fiche mère `85-8a-correctifs-code.md`, `split`) et leurs Change Logs avant
  d'écrire quoi que ce soit des correctifs ; ne rien prescrire qu'elles ne disent ; vérifier au code que le repli
  signalé a la forme de C-8a1-7 (AC-1 b) et relever les avertissements neufs (AC-7) ; noter où le prédicat est posé (M3).
- **Épic 84** : vérifier si le manuel d'administration y a ajouté sa section (`grep -n "Epic 84\|vat_returns"
  docs/manual/fr/chapitres/administration/*.tex`) ; l'absence est l'état de la branche à la rédaction de cette fiche.

### References

- Fichier d'epic `epic-85-documents-codes.md` (§ Stories, Interface avec l'Epic 88, Règles transversales, Contrat de
  l'API, Story de solde — plafond, Recoupements, Notes de version) ; registre `epic-85-choix-autonomes.md` ; fiche cadre
  `85-8-solde.md` ; modèle `84-7-solde.md` ; Q-5-3 de `85-5-diminutions-codees.md` ; `docs/ci.md` ; `docs/testing.md`.
- `CLAUDE.md` § Priorités des défauts, § Travailler à plusieurs développeurs, § Versions de l'API, § Migration breaking
  policy (P1, P5, P8), § Review Iteration Rule.

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 85-1 à 85-7b, 85-6b1 | `done`, fusionnées dans la branche de l'epic, chacune avec son Dev Agent Record, ses Notes de version et ses choix reportés au registre. **85-6b2** (`ready-for-dev` à la rédaction) : fusionnée avant la clôture de cette story, sinon l'AC-6 (e), l'AC-9 (ligne provisoire) et l'AC-12 le disent ; l'epic n'est pas `ready-for-release` tant qu'elle manque. |
| **D-2** | **85-8a1** (d'abord), **85-8a2**, fusionnées avant le développement | **85-8a1** (`85-8a1-code-achat-sur-vente.md`) : (i) le repli de l'avoir et du solde pour un code d'achat ou d'acquisition (son AC-1), sous la forme de son C-8a1-7 (`VAT_DOCUMENT_NOT_CODED`, `details.reason = "purchase_code_on_sale"`), **avec M-S1**, et **jugeant le gel** avant de replier (C-8a1-11, mutation M-S3) ; (ii) les avertissements `VAT_PURCHASE_CODE_ON_REVENUE` et `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (AC-4, AC-6) ; (iii) la concordance M-2 : **issue P2 `bug`** ouverte par l'orchestrateur, rien dans la fiche (son AC-12) ; (iv) sa section « Notes de version » ; (v) ses sites du manuel (`rapports-comptables.tex`) et de `docs/api-external.md`, listés à son Change Log. **85-8a2** (`85-8a2-rappel-et-methode.md`) : (vi) la règle de repli du rappel et la phrase du manuel qui la dit (ligne ~332 de `facturation.tex`, remplace « peut être refusé ») ; (vii) `offert_a_la_methode` pour tout genre de document, **exception** du fournisseur de paiement d'une société non inscrite, un test par chemin ; (viii) sa « Notes de version » et ses sites du manuel et de l'API. Les deux fiches sont `ready-for-dev` puis `done` à l'étape 0 de cette story ; **si l'une manque, cette story ne démarre pas** (T-2 et T-3 en dépendent). |
| **D-3** | 85-3, 85-4b | Signature de la fonction du pied et de la branche `gross` au Dev Agent Record de 85-3 et au fichier d'epic (l. « Signature livrée par 85-3 ») ; constante `TYPES_DE_PRIX_SERVIS` (85-4b, AC-12), sous ces noms (AC-4, contrôle de l'interface 8.3). |
| **D-4** | 85-4a, 85-5, 85-7a | Le prédicat unique « année servie en documents codés » (`service_documents_codes`) sous un nom unique, et leurs inventaires des chemins d'écriture au Dev Agent Record (AC-4 (a)). |
| **D-5** | 85-4a, 85-6, 85-7a, 85-6b1 | Les questions « à confirmer » sous leurs numéros de registre (C-0-9, Q-4a-2, Q-6-1, Q-6-2, Q-7a-1, **Q-6b-1 à Q-6b-4**) ; la liste unique des questions à confirmer (AC-9 de la cadre) y ajoute celles de 85-6b1 et de 85-6b2. |
| **D-6** | 85-4a | Le refus de rôle de la TVA due (`DESIGNATED_ACCOUNT_WRONG_TYPE` avec `expectedRole`, `actualRole`, Q-4a-3) **tel qu'il est au code** : `controler_le_role_de_la_tva_due` (`sale_documents_vat.rs` l. 688) pose `role: Some(RoleRefuse)` et une liste d'un seul compte ; l'AC-2 repose sur ce fait. Si 85-4a l'a changé, l'AC-2 se recontrôle. |
| **D-7** | 85-5, 85-7a, 85-8a1 | Q-5-3 (« `SANSIP` non atteignable par une facture client ; test direct renvoyé à 85-8 ») et le refus `VAT_SALE_CODE_EXPECTED` à la création et à la validation d'une ligne de facture ; `controler_sans_ecrire` rendant un repli `code_unusable` pour un refus de rang 2 à 8, et le repli de 85-8a1 appliqué **avant** lui (AC-1 b : un groupe mixte, rang 9, n'est pas repliable). |
| **D-8** | Epics 70, 101, 88 | État relevé à T0 (AC-2 et AC-3 de la cadre) : entrés ou non dans `main`, fiches 101-4 à 101-6 et 8.3 présentes ou non, story 8.4 présente ou non. Aucune n'est un prérequis : l'absence se traite par la branche « non entrés » de l'AC-2 de la cadre et par son AC-3. |
| **D-9** | Epic 84 | `ready-for-release`, repris par la branche (gel `VAT_PERIOD_FILED`, migration `20261211000001_vat_returns`), publié par la **release précédente** ; son manuel d'administration (section de mise à jour) est tenu **par lui-même** : cette story ne le réécrit pas et n'en cite pas la migration (Q-8b-1, tranchée). |

## Notes de version

*(Cette fiche n'ajoute aucune ligne propre aux notes assemblées de l'epic. Revue de code P1, L-1 (2026-12-17) : la
phrase d'action du refus de rôle de la TVA due, d'abord écrite ici au rang « Corrigé », est fondue dans la ligne du
refus de rôle (85-4a, *Ruptures*) : ce refus est neuf dans l'epic, aucune version publiée n'a porté l'ancienne phrase.)*

## Choix autonomes et questions produit

### Choix

- **C-8b-1** — **Les trois entrées du plafond et leur ordre** : AC-1 (`SANSIP`, test de dette), AC-2 (« rôle », P4 `bug`
  cosmétique), AC-3 (guillemets, P4 `documentation`). Contexte : le plafond du fichier d'epic est 3 ; la décision du
  coordinateur (2026-12-16) nomme ces trois. Option retenue : les prendre telles quelles, aucune autre entrée, quelle que
  soit la dette relevée ensuite (elle s'ouvre en issue, AC-11). Alternatives : prendre « recodage partiel » ou « solde replié »
  (P3, plus gros, plus risqué, décidés « au-delà du plafond ») ; prendre les LOW de l'intégration de 85-5. Réversible tant que la
  fiche n'est pas développée.
- **C-8b-2** — **Le test `SANSIP` épingle le comportement réel** du repli ou du refus, relevé à l'étape 0, et ne le prescrit
  pas d'avance. Contexte : la fiche 85-5 (Q-5-3) dit « non atteignable » ; `controler_lignes` ne refuse pas par genre une
  ligne de base à crédit d'un compte de produit portant un code `purchase` (aucun rang 1 à 8 ne vise ce cas, lu à la
  validation P1) : le test rougissait sur la tête sans correctif, défaut comptable de l'epic dont le correctif est celui de
  85-8a1 (décision du coordinateur du 2026-12-16 : repli signalé, C-8a1-3) ; cette story garde les tests. Le critère des
  tests (aucune ligne `SANSIP`, avoir et solde créés, repli signalé) est fixé par 85-8a1. Alternative : prescrire d'emblée
  un refus ; écartée (le geste a été décidé : ne pas bloquer une opération légitime sur une vente déjà passée).
- **C-8b-3** — **Phrase de rôle seulement quand tous les refus sont des refus de rôle**, sinon la phrase de type. Contexte : le
  refus de rôle est jugé seul (une liste d'un compte) et avant les refus de type ; une liste mêlée n'existe pas aujourd'hui.
  Alternatives : phrase mêlée composée (deux phrases d'action) ; une phrase neutre pour les deux (« corriger le réglage ou le
  compte »). Écartées : la neutre perd l'information que le mot « rôle » apporte. Réversible (une clé, un test).
- **C-8b-4** — **Le code d'erreur `DESIGNATED_ACCOUNT_WRONG_TYPE` ne change pas de nom** pour un refus de rôle. Contexte : le
  nom est un contrat de l'API publié (v0.17.7) ; le refus de rôle y est une extension déjà documentée (`expectedRole`). Option :
  texte seul. Alternative : un code neuf `DESIGNATED_ACCOUNT_WRONG_ROLE` ; écartée (rupture de contrat pour un libellé).
- **C-8b-5** — **Guillemets : deux fichiers, pas de garde générale.** Contexte : la convention `«~…~»` est suivie par
  cinquante-quatre sites de `facturation.tex` et dans la plupart des chapitres, mais une trentaine de chapitres ont des sites
  non conformes ; une garde sur tout le manuel échouerait sur des centaines de lignes hors plafond. Option : corriger les deux
  fichiers nommés, tracer le reste (AC-11 (i)). Alternative : garde sur les deux fichiers seulement (rend la dette des autres
  invisible, donne une fausse impression de couverture) ; écartée.
- **C-8b-6** — **Formule « depuis la release de l'Epic 85 » conservée** dans les manuels et `docs/api-external.md` : son
  remplacement par le numéro de version est un geste de la release (liste de contrôle, F3), le numéro n'étant acquis qu'au
  tag. Contexte : décision du coordinateur (REPRISE). Réversible au tag.
- **C-8b-7** — **Le recompte des codes de refus se fait dans `kesh-db/src/errors.rs`** et non dans le fichier de l'API (§
  Contexte, correction 1), et celui des avertissements dans le code qui les construit. Corrige l'AC-5 de la cadre.
- **C-8b-8** — **La note de 85-6b2 est assemblée telle qu'écrite** (fiche `ready-for-dev`), relue à sa fusion ; une ligne
  provisoire vaut mieux qu'une note omise (la note de version est l'entrée de la release). Alternative : attendre la fusion
  pour tout assembler ; écartée (bloque l'AC-9 sur une story d'écran).
- **C-8b-9** — **La fiche cadre n'est pas réécrite** : elle reste le texte des contrôles d'un tenant (AC-2, AC-3, AC-8, AC-9,
  AC-10) que cette fiche reprend ; la fiche 85-8-solde passe `superseded` **en partie** — son statut est `split` au registre
  d'avancement (fait le 2026-12-16 par l'orchestrateur ; rien à faire ici). Motif : DRY, et la cadre a subi
  quatre passes de validation. Alternative : recopier ; écartée.

- **C-8b-10** — **Les tests T-2 et T-3 se montent sur une ligne d'exportation à taux 0 (`EX`), non sur deux bases d'un même
  code** (validation P2). Contexte : un groupe d'écriture est un code ; deux bases `VN` dont une retouchée font un groupe
  mixte (rang 9, non repliable, `500`), et l'unique base d'un code taxé laisse une ligne de TVA orpheline ; seule la base
  d'un code sans ligne de TVA se retouche sans autre effet. Pour le solde, les codes viennent des lignes de la facture : le
  montage retouche la facture **et** l'écriture. Option retenue : montage `VN` + `EX`, assertions de garde (ni 409 ni 500).
  Alternative écartée : deux bases `VN` (préférée par la validation P1) : elle ne prouve la recopie que par accident de
  l'ordre des gardes de 85-8a1. Réversible : un montage de test.
- **C-8b-11** — **T-2 reprend le test HTTP minimal de 85-8a1 (son AC-2 c) s'il existe** : un seul test de bout en bout
  de l'avoir, enrichi ici (validations, audit), pas deux (DRY, validation P2). Réversible.
- **C-8b-12** — **T-3 solde sur un compte de nature de produit** (`nature_de_produit`, `3800` `Revenue`, validation P3).
  Contexte : sur la nature de charge du montage (`4000`), la base de la part sans TVA ne s'écrit pas codée
  (`bases_codees` vide) : le test ne verrait jamais `SANSIP` et le repli ne se déclencherait pas. Option retenue : la
  nature de produit, déjà employée par les tests H1 de 85-5 du même fichier, deux factures (escompte, perte) et
  l'assertion « aucun `untaxed_part` ». Alternative écartée : garder la charge et asserter `untaxed_part` (ne prouve
  rien du repli). Réversible : un montage de test.

### Questions produit

- **Q-8b-1** — La section du manuel d'administration « Passer à la release de l'Epic 85 » doit-elle dire aussi la migration de
  l'Epic 84 (`20261211000001_vat_returns`, sauvegarde exigée, import d'une sauvegarde antérieure qui vide les décomptes
  déposés), si les deux epics partent dans **une même release** ? **Tranchée par le coordinateur (2026-12-16) : non.**
  L'Epic 84 part dans la release précédente ; la section de l'Epic 85 ne cite que **ses** deux migrations et, pour une
  installation plus ancienne, renvoie à la section de la release précédente (à appliquer d'abord), sans en citer les
  migrations ; aucun numéro de version avant le tag (formule remplacée au tag). Le report au registre est le geste de
  l'orchestrateur. *(Annoté à la validation P3 : cette section n'existant pas dans la branche, le « renvoi » s'écrit
  selon la formule de `sec:maj-0-27-0`, vers les sections existantes, AC-5 a ; la décision n'en est pas changée.)*
- **Q-8b-2** — La phrase de rôle (AC-2) doit-elle aussi dire **où** se pose le rôle (« au plan comptable ») ? Choix provisoire :
  oui, par la formule « au plan comptable » (déjà employée par le refus de rôle lui-même) ; sans lien ni nom de bouton, qui
  changeraient avec la charte d'interface. Réversible. **Réponse provisoire acquise** (coordinateur, 2026-12-16).
- **Q-8b-3** — Faut-il que la section « Passer à la release de l'Epic 85 » nomme les **conséquences pour les années non
  servies** (documents des années en TDFN, en taux forfaitaire, en reçu non codés) pour un administrateur qui change de
  méthode ? Choix provisoire : oui, deux phrases, renvoyant aux limites de la note de version (Epics 86 et 87). Réversible.
  **Réponse provisoire acquise** (coordinateur, 2026-12-16).

## Dev Agent Record

### Agent Model Used

Agent de développement (mode non interactif), 2026-12-17.

### Completion Notes List

- **AC-1** : trois tests de bout en bout dans `diminutions_codees_e2e.rs`. T-1 `sansip_refuse_sur_une_ligne_de_facture_client`
  (création, `PUT`, validation d'un brouillon retouché en base : `400 VAT_SALE_CODE_EXPECTED`, rien écrit, version et
  numéro intacts). T-2 `sansip_jamais_herite_par_un_avoir` : **reprise** du test HTTP de 85-8a1
  (`s8a1_l_avoir_ne_recopie_pas_un_code_d_achat`, son AC-2 c), renommé et passé au code `SANSIP` (C-8b-11, DRY ; renvoi
  de `journal_entry_line_attributes_e2e.rs` mis à jour) — **écart** : la ligne `EX` y est recodée par le geste
  « attributs de ligne » de l'API (montage de 85-8a1) et non par un `UPDATE` SQL ; le chemin réel est plus fort que la
  retouche en base, l'effet (base `EX` seule recodée, sans ligne de TVA) est le même. T-3
  `sansip_jamais_herite_par_un_solde` : `invoice_lines` **et** écriture de vente retouchées, nature de produit
  (`nature_de_produit`), escompte puis perte sur deux factures ; repli signalé (réponse et audit), aucun `untaxed_part`,
  aucune ligne ni part `vatShares` `SANSIP`. Verts dès l'écriture (85-8a1 fusionnée) ; rouges sous M3 (T-2, T-3) et M4 (T-1).
- **AC-2** : clé `error-designated-account-wrong-role-action` (quatre locales, bloc de l'Epic 85, après
  `error-designated-account-wrong-role`) ; `designated_account_wrong_type_response` choisit la phrase de rôle quand
  **tous** les comptes refusés le sont pour leur rôle (C-8b-3) ; garde G9 étendue aux deux clés de rôle. Tests T-4
  (étendu), T-5 (neuf), T-6 (unitaire, trois cas) ; T-4 et T-6 vus rouges avant le code (`e858b/rouge-ac1-ac2.log`),
  T-5 vert dès l'écriture (il épingle la phrase de type existante ; sa valeur se prouve par M2).
- **AC-3** : guillemets `«~…~»` — inventaire clos au Change Log ; 4 + 26 lignes traitées, 0 restante.
- **AC-5 à AC-9** : manuel d'administration (section `sec:maj-epic-85`, compatibilité du `.keshbackup`, conformité),
  manuel utilisateur (« à confirmer » des mentions), `docs/api-external.md` (phrase d'action du refus de rôle), fichier
  d'epic (§ Contrat de l'API complété, § Recoupements, ligne 85-8a2 du § Stories, § Notes de version assemblées).
- **Gates réellement exécutés** : `cargo fmt --all -- --check` vert ; clippy `--workspace --all-targets -D warnings`
  vert (`e858b/clippy.log`) ; nextest **complète** (profil ci, base `kesh_e858b_gate` remise à zéro, place 2) sur le
  code de `656ecbcba` et la documentation de la story (que `textes_coherents` lit) : **9116 / 9116**, 31 ignorés
  (`e858b/final.log`) ; gate frontend (`front.sh`) : check, lint-i18n-ownership, test:unit **527 fichiers, 9322 tests**,
  build — verts (`e858b/final/`). E2E partiel : aucune spec touchée ni neuve, non lancé. `scripts/gate-ci.sh` et E2E
  complet : non lancés (fin d'epic, orchestrateur).
- **Captures** : aucune — aucun contrôle visible ajouté ou modifié ; le texte du refus s'affiche dans le bandeau
  existant (§ Project Structure Notes).

### File List

- `crates/kesh-api/src/errors.rs` (production : choix de la phrase d'action ; test T-6)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `crates/kesh-api/tests/diminutions_codees_e2e.rs`, `invoice_vat_codes_e2e.rs`, `designated_account_type_e2e.rs`,
  `textes_coherents.rs`, `journal_entry_line_attributes_e2e.rs` (renvoi au test renommé)
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/{mise-a-jour-de-kesh,sauvegarde-et-restauration,conformite-legale-suisse}.tex`
- `docs/manual/fr/chapitres/utilisateur/{facturation,rapports-comptables}.tex`
- `_bmad-output/planning-artifacts/epic-85-documents-codes.md`
- `_bmad-output/implementation-artifacts/85-8b-solde.md`

## Change Log

- 2026-12-16 — **Fiche créée** (agent de fiche, mode non interactif ; statut `drafted`). Reprend ce qui vaut de
  `85-8-solde.md` (AC-2, AC-3, AC-8, AC-9, AC-10 de la cadre, par renvoi) et réécrit AC-1 (trois entrées connues), AC-4 à
  AC-7 (contenu réel : douze fiches, deux migrations, manuel d'administration à compléter). Contexte lu au code (`grep -nF`,
  `sed -n`) : migrations (109 fichiers, lignes d'audit 130 et 131), section `sec:maj-epic-85` (un paragraphe),
  `errors.rs` l. 3869-3965 et catalogues (`error-designated-account-*`), `sale_documents_vat.rs` l. 691, `diminutions_tva.rs`
  l. 258-321, `common/tva.rs` l. 201, `diminutions_codees_e2e.rs`, `invoice_vat_codes_e2e.rs` l. 1319-1390, `textes_coherents.rs`
  l. 1108, `facturation.tex` et `rapports-comptables.tex` (guillemets), les douze sections « Notes de version ». Constats de
  la rédaction : recompte de l'AC-5 de la cadre mal ciblé (C-8b-7) ; « trente » codes à lire « trente et un » ; la double
  notification de `VAT_CODE_REQUIRED` est déjà corrigée (85-4b P1, L6) ; contradictions de notes à résoudre (AC-9).
  Aucune écriture au registre (l'orchestrateur reporte C-8b-1 à C-8b-9 et Q-8b-1 à Q-8b-3).
- 2026-12-16 — **Validation P1** (passe complète, modèle A ; contexte frais) : **0 CRITICAL, 1 HIGH, 4 MEDIUM, 8 LOW**
  avant remédiation. Lu au code (`grep -nF`, `sed -n`) : `diminutions_tva.rs` l. 197-345 (`refus_repliable`,
  `decider_codage_diminution`, `controler_sans_ecrire`), `kesh-core/src/accounting/vat_lines.rs` l. 585-649 (rangs 2 à 8 :
  seul le rang 8 juge le genre, code de vente au débit d'une charge), `vat_codes.rs` l. 738-745 (`SANSIP`, `TOUTES`
  méthodes), `vat_lines.rs` l. 368-391 et `sale_documents_vat.rs` l. 613-633 (`code_de_vente_admis`, création et
  validation), `errors.rs` l. 3919-3965, catalogues l. 417 et 6225-6325, `textes_coherents.rs` l. 1095-1134, les deux
  migrations (dix-sept et deux colonnes, recomptées), `backup.rs` l. 332-383, `mise-a-jour-de-kesh.tex` l. 79-92, guillemets
  recomptés (4 + 26). **Remédié** : H1 — le montage de l'avoir retouché (AC-1 b) retouchait l'unique base d'un code, ce qui
  mesure le recoupement ou le rang 10 et rend le test vert à vide : deux bases `VN` dont une retouchée, et assertion que la
  réponse n'est ni `SALE_VAT_NOT_FOUND` ni `500` ; M1 — risque « code d'achat sur une ligne de base de vente retouchée »
  confirmé au code (aucun rang ne l'écarte) : rouge attendu, **correctif en priorité dans la 85-8a** (décision du
  coordinateur), cette story garde les tests ; retirés le correctif « de trente lignes » et l'issue P2 (AC-1, AC-12, D-2 (vi),
  C-8b-2, Mutations, splitting) ; M2 — la validation d'une ligne `SANSIP` n'est pas constructible par l'API : brouillon
  retouché en base, `PUT` ajouté (AC-1 a) ; M3 — le C-8-7 de la cadre (issues peu coûteuses) et les points AC-1 (a)-(e)
  repris (§ Contexte) ; M4 — Q-8b-1 tranchée « non » par le coordinateur : la section d'administration ne cite que les deux
  migrations de l'epic et renvoie à la release précédente (AC-5 a, Q-8b-1, D-9) ; Q-8b-2 et Q-8b-3 marquées acquises.
  LOW remédiés : M4 sur le prédicat partagé `code_de_vente_admis` (deux sites) ; clé neuve placée dans le bloc de l'Epic 85 ;
  guillemets retirés de la proposition de-CH (alignée sur `error-designated-account-wrong-role`) ; la formule du titre de
  `mise-a-jour-de-kesh.tex` ; la l. 640 précisée ; complétude du registre par `comm -23` ; case d'autoliquidation `NULL`
  lue non cochée ; décomptes de guillemets exacts. Valeurs grepées après chaque patch (`trente lignes`, `l. 606`,
  `Q-8b-1`, `#[ignore]`, `issue P2`). Statut laissé `drafted` (findings au-dessus de LOW : une passe de plus).
- 2026-12-16 — **Validation P2** (passe complète, modèle B ; contexte frais) : **0 CRITICAL, 3 HIGH, 3 MEDIUM, 3 LOW**
  avant remédiation. Lu au code (`grep -nF`, `sed -n`) : `diminutions_tva.rs` l. 180-345 (`refus_repliable`,
  `decider_codage_diminution`, `controler_sans_ecrire`), `kesh-core/src/accounting/vat_lines.rs` l. 850-910 (rang 9
  `GroupMixedCodes`, l. 888), `vat_lines_documents.rs` l. 336-342 et 406-417 (un groupe par code), `credit_notes.rs`
  l. 355-440 (`miroir_de_la_vente` : recoupement des lignes de TVA, de la créance et des bases par compte),
  `invoice_settlements_write.rs` l. 725-1010 (version codée du solde bâtie sur `invoice_lines`), `diminutions_codees_e2e.rs`
  l. 61-128, 383-391, 560-700, `invoice_vat_codes_e2e.rs` l. 1321-1383, `errors.rs` l. 3919-3965, `textes_coherents.rs`
  l. 1095-1134, `sale_documents_vat.rs` l. 608-700, `mise-a-jour-de-kesh.tex` l. 79-95, fiches 85-8a1 et 85-8a2 en entier,
  fichier d'epic et registre (stories `split`, ordre 85-8a1, 85-8a2, 85-8b), `sprint-status.yaml` l. 1684-1688, notes de
  version de 85-5 et 85-7a. **Remédié** : H1 — la fiche s'appuyait encore sur la fiche mère `85-8a-correctifs-code.md`
  comme porteuse du correctif, du rappel, de la méthode et de la concordance (statut `split`, découpage `a3995dd87`) :
  références, D-2, D-7, étape 0, AC-1, AC-6 (d), AC-9, AC-10, AC-12, M3 et C-8b-2 portées sur 85-8a1 (code d'achat, avoir
  et solde, M-2 = issue) et 85-8a2 (rappel, méthode) ; H2 — le montage de T-2 (deux bases `VN` dont une retouchée) fait un
  groupe mixte, rang 9, non repliable : `500` sur la tête sans correctif, vert après 85-8a1 par le seul ordre de ses gardes ;
  montage remplacé par `VN` + `EX` (ligne d'exportation à taux 0 sans ligne de TVA), avec assertions de garde et de repli
  signalé (C-8b-10) ; H3 — T-3 ne pouvait pas rougir : le solde bâtit ses codes sur les lignes de la facture, non sur
  l'écriture de vente retouchée ; montage retouchant la ligne `EX` de la facture **et** de l'écriture, essai de l'étape 0
  et M3 comme preuves du rouge ; plus de `#[ignore]` ni de tests « rouges en attente » (85-8a1 passe avant), T-2 reprend le
  test minimal de 85-8a1 s'il existe (C-8b-11) ; M1 — liste des changements de contrat, AC-7 et AC-9 complétées des
  avertissements `VAT_PURCHASE_CODE_ON_REVENUE` et `VAT_FORM_PURCHASE_CODE_ON_REVENUE`, du repli de l'avoir et du solde
  et de la proposition `null` de 85-8a2 ; M2 — AC-9 : treize fiches de story (et non douze), contradictions (vi) 85-5
  « héritent du code » et (vii) notes 85-7a/85-7b sur la proposition du code sans impôt préalable ; M3 — le renvoi à « la
  section de la release précédente » (AC-5 a) visait une section d'administration de l'Epic 84 qui n'existe pas
  (`grep` vide) : phrase sans `\ref`, total « 109 » dit avec son périmètre. LOW remédiés : coordination des numéros de ligne
  des guillemets avec les manuels de 85-8a1 et 85-8a2 (AC-3) ; `sitesTotal` relevé aussi par 85-8a1 (AC-10 c) ; C-8b-9 et
  statut de 85-8-solde déjà `split`. Valeurs grepées après patch (`85-8a` isolé, `douze`, `#[ignore]`, `trois correctifs`,
  `deux bases`). Statut laissé `drafted` (findings au-dessus de LOW : une passe de plus).
- 2026-12-16 — **Validation P3** (passe complète, modèle A ; contexte frais) : **0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW**
  avant remédiation. Lu au code (`grep -nF`, `sed -n`) : `invoice_settlements_write.rs` l. 760-815, 900-1045 et
  1175-1210 (`bases_codees` vide pour une nature de charge, décision, `untaxed_part`), `diminutions_codees_e2e.rs`
  l. 55-128 (`monter` : escompte et perte sur `4000`), 375-395, 505-525, 641-655, 1040-1075 (`nature_de_produit`),
  1400-1425, `kesh-core` `vat_lines_documents.rs` l. 110-118 et 334-344, `vat_lines.rs` l. 640-650 et 880-892,
  `kesh-core` `vat_codes.rs` l. 736-746, `kesh-db` `vat_lines.rs` l. 365-390, `sale_documents_vat.rs` l. 610-635 et
  686-695, `kesh-api` `errors.rs` l. 3914-3966, catalogues l. 416-417 et 6225-6325, `textes_coherents.rs` l. 1095-1110,
  `mise-a-jour-de-kesh.tex` l. 18-24 et 75-92, `docs/api-external.md` l. 1119, 3481-3483, 3577 (et 15 occurrences de
  la formule de release), guillemets recomptés (4 + 4 ; 26 + 26), fiches 85-8a1 (en entier, validée P1, `f45d427a0`)
  et 85-8a2 (AC-5, AC-10, notes), fichier d'epic (l. 121-133, 228-235), `sprint-status.yaml` l. 1670-1689,
  `issues-a-ouvrir.md`. **Remédié** : H1 — T-3 sur la nature de charge du montage (`4000`) : `bases_codees` vide, la
  version codée du solde ne porte aucune ligne `SANSIP` ; le test serait vide sur la tête et **rouge après 85-8a1**
  (`Coder`, `untaxed_part`) : nature de produit (`nature_de_produit`), deux factures, assertion « aucun
  `untaxed_part` » (AC-1 c, lecture du code de l'AC-1, T-3, C-8b-12) ; M1 — forme du repli alignée sur 85-8a1 C-8a1-7
  (`VAT_DOCUMENT_NOT_CODED`, `reason = "purchase_code_on_sale"`) et prédicat dit lu par le genre sur les codes, non la
  négation de `code_de_vente_admis` (AC-1 b, AC-7 b, D-2 (i), étape 0) ; M2 — changement de contrat de 85-8a2 omis :
  le rappel ne rend plus `400 INVOICE_TOO_MANY_LINES_FOR_PDF` (AC-7, AC-9 (2), liste close du § Dev Notes, point 13) ;
  M3 — AC-5 a renvoyait encore, par le texte, à une section d'administration de l'Epic 84 absente : formule de
  `sec:maj-0-27-0` vers les sections existantes (AC-5 a, annotation de Q-8b-1). LOW remédiés : M3 posée là où 85-8a1
  met le prédicat ; chemin `kesh-core` de `vat_codes.rs` ; 85-6b `split` (AC-10 b) ; précédent de retouche de code
  (l. 513 et 943, non l. 645) ; autres chemins de proposition de 85-8a2 cités sans changement de champ. Valeurs grepées
  après patch (`forme et motif`, `motif que 85-8a1`, `l. 645`, `à appliquer d'abord`, `escompte, puis perte`,
  `purchase_code_on_sale`). Statut laissé `drafted` (findings au-dessus de LOW : une passe de plus).
- 2026-12-16 — **Validation P4** (passe complète, modèle B ; contexte frais) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**
  avant remédiation. Lu au code (`grep -nF`, `sed -n`) : `errors.rs` l. 3919-3965 (phrase d'action jointe à toute liste),
  catalogues fr-CH l. 417 et 6325 (et trois voisins), `sale_documents_vat.rs` l. 688-720, `textes_coherents.rs` l. 1095-1110
  (la clé `…-wrong-role` jamais inscrite), `invoice_vat_codes_e2e.rs` l. 1321, les codes de refus (`kesh-db/src/errors.rs`) et
  d'avertissement (chaînes des dépôts et de `mentions_tva.rs`), `PSETRUE` (seul site de `src/` : `mod tests` de
  `invoice_pdf_service.rs`), `diminutions_tva.rs` l. 223-278 (jugement du gel), migrations (109 fichiers, 109 lignes d'audit,
  l. 130 et 131), `mise-a-jour-de-kesh.tex` l. 79-95, guillemets (4 + 26 ; 4 + 26), `docs/api-external.md` l. 1119, 3576, 3577,
  `issues-a-ouvrir.md`, les fiches 85-8a1 (en entier : C-8a1-7, -11, -13, AC-1, AC-2, AC-8, AC-11) et 85-8a2 (AC-1, AC-5,
  AC-10, notes), les sections « Notes de version » des onze fiches de story, le fichier d'epic (Stories, Contrat de l'API).
  **Remédié** : M1 — AC-7, AC-9 (2), (iv) et point 13 des Dev Notes disaient que le rappel « se rend toujours » / « ne rend
  plus `INVOICE_TOO_MANY_LINES_FOR_PDF` » : faux au regard de 85-8a2 AC-10 (le pré-filtre à neuf lignes, une pièce validée
  avant 85-6 ou modifiée entre le contrôle et la validation, et `INVOICE_PDF_HEADER_OVERFLOW` gardent le refus) ; formule
  nuancée, phrase de 85-6 « une facture validée se réimprime toujours » écartée de l'assemblage ; M2 — la liste close des
  changements de contrat (Dev Notes, treize puis seize points) omettait ce que les notes des fiches disent : `409
  VAT_PERIOD_FILED` à l'annulation et champs `cancellable`, `cancelBlockedBy`, `cancelBlockedLabel` (85-5), `PUT` de
  brouillon ou d'article enfin enregistré, refus neufs `INVOICE_LINE_PRODUCT_NOT_FOUND`, `CONTACT_VAT_NUMBER_INVALID`,
  `SUPPLIER_LINE_VAT_NOT_ALLOWED` (85-4a, 85-7a), capacité plus étroite du PDF d'une facture codée
  (`INVOICE_LINES_DO_NOT_FIT_PDF`, 85-6) : points 14 à 16, AC-7 (champs) et AC-9 (2) complétés. LOW remédiés : « code d'achat »
  → « code d'achat ou d'acquisition » (C-8a1-13) au repli de l'avoir et du solde (AC-7 b, AC-9 (2)) ; le gel jugé dans le repli
  (C-8a1-11, M-S3) : D-2 (i), AC-1 b (montage en période non déposée, preuve renvoyée au test de dépôt) et AC-4 (d)
  (relecture du `grep` du jugement du gel) ; AC-1 b : l'écriture de l'avoir est **entièrement** non codée et `warnings`
  « contient l'objet » (non « exactement ») ; AC-6 (d) : phrase de `ecritures-comptables.tex` de 85-8a1 relue aussi ; AC-11 (i)
  déjà écrite au fichier d'issues (« à vérifier ») ; ligne de `controler_le_role_de_la_tva_due` 691 → 688. Valeurs grepées
  après patch (`se réimprime toujours`, `se rend toujours`, `ne rend plus`, `code d'achat` isolé, `l. 691`, `exactement`).
  Statut laissé `drafted` (findings au-dessus de LOW : une passe de plus).
- 2026-12-16 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle A ; contexte frais ; une lentille : la
  remédiation de `bc7026daf`) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 2 LOW** avant remédiation. Lu au code et aux fiches :
  `85-8a2-rappel-et-methode.md` l. 26, 60-64 (AC-1), 116, 216-219 (AC-10) ; `invoice_pdf_service.rs` l. 181
  (`MAX_LINES_PER_PDF = 9`), 198, 277, 432 ; `docs/api-external.md` l. 1119, 1363, 3483, 3504, 3526, 3527, 3576-3579, 3600,
  1003, 1042 ; `grep -nF "juger_gel_version_codee" diminutions_tva.rs` (l. 223, 278, 290 ; l'appel du repli neuf est à
  85-8a1, `ready-for-dev`) ; `controler_le_role_de_la_tva_due` l. 688 ; `SupplierLineVatNotAllowed` (`kesh-db/src/errors.rs`
  l. 1600, 1661) ; `origin/main` : `cancelBlockedLabel` déjà présent dans `invoices.rs`, `reconciliation.rs`,
  `supplier_invoices.rs` ; Notes de version de 85-4a, 85-5, 85-6, 85-7a ; 85-8a1 AC-1, AC-2. **Remédié** : M1 — le point 14
  et l'AC-7 (champs) donnaient `cancellable`, `cancelBlockedBy`, `cancelBlockedLabel` pour des champs ajoutés par l'epic :
  ils existent avant lui (l. 1363, `origin/main`) ; seule la valeur `cancelBlockedBy = "VAT_PERIOD_FILED"` est neuve
  (85-5 Notes de version, l. 3600) ; le paiement fournisseur annulé ajouté à la liste des annulations ; M2 — la liste
  close n'était pas close au regard de `docs/api-external.md` : refus de rôle de la TVA due à la validation
  (`DESIGNATED_ACCOUNT_WRONG_TYPE`, `expectedRole`, `actualRole`, l. 3483), `VAT_CODE_NOT_FOUND` et `VAT_CODE_INACTIVE` sur
  les factures et articles (l. 3526-3527), `VAT_CODE_IN_USE` étendu (l. 3504), `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS` et
  `SUPPLIER_LINE_VAT_CODE_KIND` (l. 1003, 1042) → points 17 et 18 ; M3 — la nuance du rappel bornait la pièce ancienne à
  « avant la release de 85-6 » (AC-7, AC-9 (2), point 13) : la borne de 85-8a2 AC-10 et de `docs/api-external.md` l. 3577
  est la v0.20.0 (contrôle `INVOICE_LINES_DO_NOT_FIT_PDF`) → corrigé aux trois sites. LOW remédié : en-tête, « rappel
  jamais refusé au rendu » précisé (garde de géométrie, facture qui se rend). LOW non remédié : 85-8a1 AC-2 (c) dit
  « exactement la forme », 85-8b AC-1 b « contient l'objet » — compatibles (l'objet est fixe, la liste peut en porter
  d'autres). Remédiations P4 justes : nuance du pré-filtre et de `INVOICE_PDF_HEADER_OVERFLOW` (85-8a2 AC-1, AC-10),
  gel C-8a1-11 en AC-4 (d) et D-2, AC-1 b (écriture entièrement non codée), ligne 688, « ou d'acquisition ». Valeurs
  grepées après patch (`INVOICE_TOO_MANY_LINES_FOR_PDF`, `avant 85-6`, `release de 85-6`, `pièce ancienne`, `(ajout)`,
  `cancellable`). Statut laissé `drafted` (findings au-dessus de LOW : une passe de plus).
- 2026-12-16 — **Validation P6 (ciblée sur la P5)** (passe ciblée, modèle B ; contexte frais ; une lentille : la remédiation de
  `e527de655`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW** avant remédiation. Lu au code : `docs/api-external.md` l. 1003, 1042,
  1119, 1363, 3483, 3504, 3526-3527, 3577, 3600 ; `origin/main` : `cancelBlockedBy`/`cancelBlockedLabel` déjà présents dans
  `invoices.rs`, `reconciliation.rs`, `supplier_invoices.rs`, et `expectedRole`, `actualRole`, `VAT_CODE_*`,
  `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `SUPPLIER_LINE_VAT_CODE_KIND` absents de l'api-external de main (introduits par l'epic :
  `b449c02c4` pour 85-7a, 85-4a Q-4a-3). Remédiations P5 justes : M1 (valeur neuve seule, paiement fournisseur), points 17 et 18
  (lignes citées exactes), borne « avant la v0.20.0 » aux trois sites (AC-7, AC-9 (2), point 13 ; l'occurrence « avant 85-6 » de
  l'entrée P4 du Change Log est un relevé daté, laissé), liste des « Changement de contrat » de l'api-external sans changement
  de l'epic oublié. **Remédié** : M1 — les points 17 et 18 ajoutés en P5 n'étaient pas repris par l'assemblage des notes de
  version : AC-9 ne prescrivait de corriger que les notes de 85-6 (iv), non celles de 85-4a et de 85-7a, qui n'énoncent pas
  leurs refus ; ajout de (viii) à l'AC-9, du refus de rôle à l'AC-9 (2), et de `expectedRole`, `actualRole` à la liste des
  champs de l'AC-7. Valeurs grepées après patch (`expectedRole`, `actualRole`, `(viii)`, `v0.20.0`, `avant 85-6`). Statut laissé
  `drafted` (un MEDIUM : une passe de plus).
- 2026-12-16 — **Validation P7 (ciblée sur la P6)** (passe ciblée, modèle C ; contexte frais ; une lentille : la remédiation de
  `8190b59e4`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** avant remédiation. Lu au code : `crates/kesh-db/src/errors.rs` l. 1308-1321
  (`RoleRefuse`, champ `role`, « Story 85-4a (Q-4a-3) ») ; `crates/kesh-api/src/errors.rs` l. 3929 (phrase de rôle), l. 3960
  (`DESIGNATED_ACCOUNT_WRONG_TYPE`) ; `docs/api-external.md` l. 925, 3483 (`expectedRole`, `actualRole`, facultatifs, refus de rôle
  seul), l. 1003, 1042, 3504, 3526 (`VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, étendus aux factures et articles, « depuis la release
  de l'Epic 85 »), 3527. Les `expectedRole`/`actualRole` ne sont pas dans `kesh-api/src` mais dans `kesh-db/src/errors.rs`, mappés
  par `kesh-api` via `details()` : l'AC-7 et l'AC-9 (2) restent justes. Notes de version de 85-4a (l. 756-773) : sans
  `expectedRole`, `CONTACT_VAT_NUMBER_INVALID`, `VAT_CODE_NOT_FOUND` ; de 85-7a (l. 631-648) : sans `SUPPLIER_LINE_VAT_NOT_ALLOWED`,
  `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `SUPPLIER_LINE_VAT_CODE_KIND` : le (viii) est fondé et testable. Points 17 et 18 de la liste
  close (`§ Dev Notes`, « Contenu à écrire ») exacts aux lignes citées. Aucun nom de personne ni de modèle, aucun chemin de station.
  - L1 (LOW) : le (viii) disait « par les points 17 et 18 » tout en énumérant `CONTACT_VAT_NUMBER_INVALID` et
    `SUPPLIER_LINE_VAT_NOT_ALLOWED`, qui sont au point 15, et sa parenthèse disait « points 14 à 18 » : **remédié** en « points 15,
    17 et 18 » aux deux endroits. Valeurs grepées après patch (`points 15, 17 et 18`, `points 17 et 18`, `14 à 18`).
  - Statut passé à `ready-for-dev` (0 finding au-dessus de LOW). Axes exercés : code (`grep -nF`), `docs/api-external.md`,
    notes sœurs, liste close. Non exercés : compilation, tests, origine/main (déjà relevé en P6).
- 2026-12-17 — **Développement** (agent de développement, mode non interactif ; statut `review`). Base : tête de l'epic
  `9b7e0b4c8` (85-8a1 et 85-8a2 fusionnées). Commit de code `656ecbcba` (tests et production) ; documentation au commit
  suivant.
  - **Étape 0, lu au code et cité** :
    - D-2 / AC-4 (d) : `grep -nF "juger_gel_version_codee" crates/kesh-db/src/repositories/diminutions_tva.rs` → l. 230
      (définition), 290 (replis des étapes), **302** (repli d'un code d'achat : `if porte_un_code_d_achat(…) {
      juger_gel_version_codee(…)…; return Ok(ReplierSignale(avertissement_code_d_achat())) }`), 308 (contrôles) : le
      repli de 85-8a1 juge le gel avant de replier ; son test de dépôt « période déposée » existe (85-8a1, M-S3). Forme
      du repli relue au test de 85-8a1 (`repli_code_d_achat()` : `VAT_DOCUMENT_NOT_CODED`, `details.reason =
      "purchase_code_on_sale"`, seul champ) : conforme à C-8a1-7. Prédicat posé par 85-8a1 : `porte_un_code_d_achat`
      (`diminutions_tva.rs` l. 301), lu par le genre (`est_code_d_achat`) — lieu de M3.
    - Essai de l'AC-1 c « sur le code sans correctif » : joué par M3 (le repli de 85-8a1 retiré) → T-2 et T-3
      **rouges** (T-3 : « repli signalé » absent, le solde recopie `SANSIP`) ; les tests ne sont pas vides.
    - D-6 : `controler_le_role_de_la_tva_due` pose toujours une liste d'un compte, `role: Some(RoleRefuse)`
      (`kesh-db/src/errors.rs` l. 1313-1323) : l'AC-2 tient.
    - Statut de 85-3 : en-tête de fiche `Status: review`, registre d'avancement `done` (l. 1674) — écart relevé, non
      corrigé (orchestrateur).
    - Epic 84 : `grep -n "Epic 84\|vat_returns" docs/manual/fr/chapitres/administration/*.tex` ne rend rien — la
      section d'administration de l'Epic 84 manque toujours (déjà signalé, `issues-a-ouvrir.md`) ; la section de
      l'Epic 85 suit la formule de `sec:maj-0-27-0` sans renvoi à une section absente.
    - § « Écriture des taux » du fichier d'epic relu (l. 186-197) ; AC-8 (d) contrôlé ci-dessous.
    - `issues-a-ouvrir.md` (« À transmettre ») : entrées pour 85-8 relues — « type » → « rôle » (fait, AC-2) ; P-2 de
      la revue d'intégration 85-4a (section d'administration, fait, AC-5) ; test SANSIP (fait, AC-1) ; L7 de 85-7a
      (issue 4 du registre des issues) ; `offert_a_la_methode` et rappel (faits par 85-8a2).
    - `REPRISE.md` (85-8b) : § Contrat de l'API complété (85-5 `VAT_PERIOD_FILED`, 85-6 capacité, 85-6b1, 85-8a1,
      85-8a2) ; § Stories relu (« dix … douze … quatorze » exact : 10 au kickoff, +85-6b1/6b2, 85-8 → 8a1/8a2/8b) et la
      ligne de 85-8a2 précisée (« jamais refusé » → faute de place quand sa facture se rend) ; notes de 85-6 (« se
      réimprime toujours ») écartées, notes de 85-4a et 85-7a complétées (AC-9 (iv), (viii)) ; textes neutres de 85-8a1
      (« ce montant ne sera pas pris en compte au chiffre 200 ») repris tels quels.
    - Message de l'orchestrateur (revue d'intégration de 85-8a2) : le marqueur `% R059` figure à
      `facturation.tex:335`, `installation.tex:235`, `import-bancaire.tex:278` et `presentation-de-kesh.tex:62`.
      **Aucune garde ne les veut uniques** : `scripts/langage-clair.py` ne fait que les compter (commande `structure`),
      `textes_coherents.rs` ne les lit pas ; le manuel en compte 225 en double sur 622 distincts
      (`grep -rhoE "% R[0-9]{3}" docs/manual/fr | sort | uniq -d | wc -l`). Laissé tel quel.
  - **Tests d'abord** : `e858b/rouge-ac1-ac2.log` — 6 tests, 4 verts, 2 rouges (T-4, T-6 : la phrase de type) ;
    T-1, T-2, T-3 verts (85-8a1 fusionnée), T-5 vert (phrase de type existante). Après le code : `e858b/vert-ac1-ac2.log`
    — 137/137 (les six, `kesh-i18n`, `designated_account_type_e2e`, `textes_coherents` dont G9, les tests `s8a1_`).
  - **Mutations** (rétablies, `git diff` vide sur le code après) : `e858b/mut-M1-M4.log` — M1 (phrase de type toujours)
    → T-4 et T-6 rouges ; M4 (`code_de_vente_admis` rend `true`) → T-1 rouge, T-2 et T-3 verts (le repli de 85-8a1 ne
    dépend pas de ce prédicat, C-8a1-3). `e858b/mut-M2-M3.log` — M2 (phrase de rôle toujours) → T-5 et T-6 rouges ;
    M3 (`if false && porte_un_code_d_achat(…)`, `diminutions_tva.rs` l. 301) → T-2 et T-3 rouges.
  - **AC-3, inventaire des sites non résolus** (`grep -nP '«(?!~)|(?<!~)»'`, avant → après) : `facturation.tex` l. 47,
    48, 52, 643 (4 lignes, 4 paires ; l. 643 : seul le premier guillemet, le second imbriqué était conforme) → 0 ;
    `rapports-comptables.tex` l. 74, 182, 260 (ouvrant) et 262 (fermant, césure), 313, 397, 474, 480, 518, 530, 544
    (phrase antérieure à 85-8a1 ; la phrase neuve de 85-8a1 était conforme), 548, 550, 574, 588, 590, 606, 620, 628,
    654, 666, 672, 676, 686, 700, 716 (26 lignes, 30 paires) → 0. Aucun site en `lstlisting` ni `verbatim` ; aucun
    guillemet en début ou fin de ligne (`grep -nE '«$|^ *»'` vide). La phrase neuve de 85-8a2 (`facturation.tex:335`)
    était déjà conforme. Guillemets des autres chapitres : issue déjà au fichier d'issues (AC-11 (i)).
  - **AC-4, recontrôles de la cadre** : AC-2 (recoupements) — ni l'Epic 70 ni l'Epic 101 dans `main` (`origin/main`
    `9d8340f3d`, aucune migration `product_prices`, `main` non repris par la branche) : liste (a) à (g) écrite au
    fichier d'epic, § Recoupements, pour le second arrivé. AC-3 (interface 8.3) — aucune fiche 8.3 dans la branche ;
    (1) `price_type`/`price_display` `net`|`gross` posés par 85-2 (`CHECK`, migration l. 84 et 94) ; (2) `pied(lignes,
    regle, arrondi_5ct)` et `pied_des_lignes_ttc(lignes, regle)` (`kesh-core/src/accounting/pied.rs` l. 433 et 332),
    conformes à la signature du fichier d'epic ; (3) `TYPES_DE_PRIX_SERVIS = ['net']`
    (`frontend/src/lib/features/products/price-type.ts` l. 19) ; (4) et (5) non relus au-delà des tests de 85-3 et 85-5
    (règle figée sur la pièce, avoir qui reprend le type) : aucun écart. AC-8 (cadre) : (a) une définition de
    `service_documents_codes` (`kesh-core/src/accounting/vat_lines_documents.rs` l. 203), appelée par
    `sale_documents_vat.rs`, `supplier_documents_vat.rs`, `diminutions_tva.rs`, `supplier_invoices.rs` ; (b) chemins
    d'écriture des documents (factures, avoirs, soldes, factures fournisseur, pièces importées, annulations) : tous les
    dépôts concernés appellent `journal_entries::create_in_tx` (`grep -rln "create_in_tx(" crates/kesh-db/src/repositories` :
    `invoices`, `credit_notes`, `invoice_settlements_write`, `diminutions_tva`, `supplier_invoices`,
    `imported_supplier_invoices`, `settlement_cancellation`, …) ; la case d'autoliquidation (85-6b1) n'écrit pas
    d'écriture à part : elle passe par la validation et l'avoir ; le repli de 85-8a1 juge le gel (ci-dessus) ;
    (c) noms du jeu suisse hors tests (`SANSIP`, `PSETRUE` compris, script de recherche hors `#[cfg(test)]`) : 18 sites,
    tous dans les données du jeu (`kesh-core/src/accounting/vat_codes.rs`), la fixture de `kesh-qrbill` ou le suffixe
    « TVA » d'un numéro IDE — aucun dans la logique ; (d) `formatVatRate` : seule la garde
    `ecriture-des-taux.test.ts` le nomme ; `format_vat_rate` unique (`vat_lines_documents.rs` l. 239) ; (e) règle
    d'interface : 85-6b2 fusionnée, case et dialogue du code relus au manuel (`facturation.tex` R1534, R1535) ; (f) aucune
    route ni geste d'écriture neufs dans cette story ; (g) quatre catalogues à 5880 clés chacun après l'ajout (5879
    avant). AC-9 (cadre) : questions « à confirmer » — C-0-9 (langue des mentions), Q-4a-2 (Liechtenstein), Q-6-1,
    Q-6-2 (textes des mentions) marquées « à confirmer » au manuel utilisateur (`facturation.tex`, § pied et mentions)
    et d'administration (conformité) ; Q-7a-1 (38x) déjà marqué (`rapports-comptables.tex` l. 905-912).
  - **AC-5** : `sec:maj-epic-85` réécrite (sauvegarde en tête, deux migrations recomptées — dix-sept et deux colonnes,
    109 fichiers au total à cette release, périmètre dit —, `kesh_version_min_required` 0.17.6, retour par la
    sauvegarde, défauts à l'import, jeu suisse à relancer, paragraphe d'intégration complété de onze points) ;
    `sauvegarde-et-restauration.tex` : phrase de compatibilité — **écart à la fiche** : le refus d'une colonne inconnue
    est `IMPORT_SCHEMA_MISMATCH` (depuis la 0.20.0, même paragraphe), non `INVALID_BACKUP_STRUCTURE` (refus des tables) ;
    les dix-neuf colonnes recomptées contre `backup.rs` (dix-neuf `AbsenceAdmise` aux migrations `20261214000001` et `20261217000001`, l. 309-384) ;
    `conformite-legale-suisse.tex` : rôle de la TVA due et indications de l'art. 26 LTVA, « à confirmer ».
  - **AC-6** : (a) `grep -nE "pas encore|à ajouter par une ligne de commentaire" facturation.tex` : trois restes
    légitimes (prix TTC, année non servie, facture sur plusieurs pages), aucune phrase d'autoliquidation périmée ;
    (b) fait (ci-dessus) ; (d) phrases de 85-8a1 (`rapports-comptables.tex` l. 544, `ecritures-comptables.tex` l. 226,
    « ce montant n'est pas pris en compte au chiffre 200 ») et de 85-8a2 (`facturation.tex` l. 335) relues : d'une voix
    avec les catalogues (`journal-entries-vat-warning-purchase-code-on-revenue`, `vat-form-warning-…`) ; (e) 85-6b2
    fusionnée, relue. PDF régénérés localement (`make admin user`, 3 passes, stables, journal `8b-make-fr.log`), aplatis
    et grepés : chaque phrase neuve présente ; PDF restaurés, non commités.
  - **AC-7 / AC-8, recompte** (au commit de documentation, fichiers `docs/api-external.md`, `crates/*/src`) — codes de
    refus (11) : `VAT_CODE_REQUIRED`, `PRICE_TYPE_NOT_SERVED`, `SALE_VAT_NOT_FOUND`, `VAT_SALE_CODE_EXPECTED`,
    `CONTACT_VAT_NUMBER_INVALID`, `INVOICE_LINE_PRODUCT_NOT_FOUND`, `SUPPLIER_LINE_VAT_NOT_ALLOWED`,
    `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `SUPPLIER_LINE_VAT_CODE_KIND`, `VAT_ACQUISITION_RATE_MISSING`,
    `INVOICE_LINES_DO_NOT_FIT_PDF` (+ `VAT_PERIOD_FILED`, `DESIGNATED_ACCOUNT_WRONG_TYPE` étendus) : chacun au code et
    au document. Avertissements (12) : `VAT_AMOUNT_DEVIATION` (antérieur, étendu), `VAT_CODE_COUNTRY_MISMATCH`,
    `VAT_DOCUMENT_NOT_CODED` (`purchase_code_on_sale` compris), `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`,
    `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`, `REVERSE_CHARGE_CODE_UNCHECKED`, `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT`,
    `REVERSE_CHARGE_WITH_SWISS_VAT`, `VAT_PURCHASE_CODE_ON_REVENUE`, `VAT_FORM_PURCHASE_CODE_ON_REVENUE` : chacun au
    code et au document ; aucun code retiré ou renommé resté décrit. Champs (`vatCodeId` … `reverse_charge`) tous au
    document. Ligne du refus de rôle complétée (phrase d'action). Formule « depuis la release de l'Epic 85 » gardée (C-8b-6).
  - **AC-9** : notes assemblées au fichier d'epic (en tête : sauvegarde et migrations, contrat — ajouts puis ruptures —,
    limites ; puis Ajouté, Modifié, Corrigé, Sécurité). Contradictions (i) à (viii) résolues ; 85-6b2 étant fusionnée,
    sa ligne n'est pas provisoire.
  - **AC-10** : (a) union du registre — doublons de déclaration entre fiches (`uniq -d`) : C-2-14, C-3-27, C-3-29, C-5-21,
    C-6b-1, C-6b-2, C-6b-6, C-6b-8, C-6b-10, C-7a-19 (les C-6b-* sont « communs » à 85-6b1 et 85-6b2 ; C-2-14 et C-3-27
    rappelés par 85-4a) ; **entrées absentes du registre** (`comm -23`, `LC_ALL=C`) : 106, dont C-2-10 à C-2-14, C-3-15 à
    C-3-29, C-4b-18 à C-4b-29, C-5-16 à C-5-20, C-6-16 à C-6-21, C-6b-*, C-6b2-*, C-7b-14 à C-7b-20, C-8a-*, C-8a1-*,
    C-8a2-*, C-8b-1 à C-8b-12, Q-5-3, Q-7b-3, Q-8a-2, Q-8a2-2, Q-8b-1 à Q-8b-3 — **à reporter par l'orchestrateur**
    (non écrit ici). (b) statuts au registre d'avancement : tenus par l'orchestrateur. (c) compteurs recomptés :
    migrations 109 fichiers = 109 lignes d'audit = en-tête « 109 migrations » = `Total` 109 ; partition `yes` 14 +
    `tracked-by-sqlx` 95 + `no` 0 = 109 ; `migrations.sha384` 109 entrées (vérifié par `test_schema_guard`) ;
    `sitesTotal` 5340 inchangé (clé serveur seulement).
  - **AC-11** : au fichier d'issues, toutes présentes (section « Issues retenues au-delà du plafond » : recodage partiel
    P3, solde replié P3, capacité de l'avoir P3, deux codes de refus P4, trois constructeurs et « chiffre » en dur P4,
    manuel fournisseur P4, guillemets des autres chapitres P4) ; aucune reprise.
  - **Gates au dernier commit de code** (`656ecbcba`) : voir Dev Agent Record (nextest complète, front). E2E partiel :
    **aucune spec touchée ni neuve** (aucun changement d'écran), non lancé. `scripts/gate-ci.sh` et E2E complet : fin
    d'epic, orchestrateur.
- 2026-12-17 — **Revue de code P1** (passe complète, modèle A ; périmètre `9b7e0b4c8...ea82e6dc9`) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 7 LOW**. Prémisses lues au code avant correctif. **Corrigé** : M-1 — § *Contrat de l'API* du
  fichier d'epic complété en liste close (entrées « 85-4a (suite) », « 85-5 (suite) », « 85-7a (suite) » :
  `VAT_SALE_CODE_EXPECTED`, `VAT_RATE_FROM_CODE`, `PUT /products` sans `vatCodeId`, `PUT` qui ne change que le code ou
  le type de prix, `context=sale_document`/`productId`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_CODE_COUNTRY_MISMATCH`,
  `VAT_DOCUMENT_NOT_CODED` et ses raisons, `lineTotal`, `AMOUNT_MISMATCH`, code `purchase` sans `formBox`,
  `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`), chacune recoupée à `docs/api-external.md` (l. 862-873, 884-914, 940-947,
  984-990, 1040-1050, 1241, 1288, 2496-2505, 3509) et au code (`errors.rs` de kesh-db l. 1654,
  `sale_documents_vat.rs` l. 120, 141, 154, 159, `supplier_documents_vat.rs` l. 109, `diminutions_tva.rs` l. 76-101,
  `routes/vat_codes.rs` l. 626, `kesh-core/.../vat_codes.rs` l. 1201) ; L-1 — refus de rôle présenté comme neuf :
  rubrique *Corrigé* des notes vidée (« aucune correction d'un comportement publié »), phrase d'action fondue dans la
  ligne du refus de rôle (*Ruptures* et § Contrat, 85-4a), « et non plus de corriger un « type » » retiré de
  `api-external.md` (ligne `DESIGNATED_ACCOUNT_WRONG_TYPE`), § Notes de version de cette fiche annoté ; L-2 —
  `sec:maj-epic-85` : « convention de prix des factures fournisseur et affichage des prix hors taxe »
  (`prices_include_vat = 0`, `price_display = 'net'`, migration `20261214000001` l. 55 et 79 hors commentaires) ; L-3 —
  le refus de `VAT_SALE_CODE_EXPECTED` vaut à la création, à la modification et à la validation d'une facture, et à la
  création et à la modification d'un article ; L-4 — « une pièce ancienne qui ne tiendrait pas **au format neuf** » ;
  L-5 — la phrase de rôle se choisit sur `RoleRefuse.expected == AccountRole::VatPayable.as_str()` (et non plus
  `role.is_some()`), cas « autre rôle » ajouté à `la_phrase_d_action_suit_la_nature_des_refus` ; L-6 — mutations de
  T-3, une par assertion, rétablies par l'outil d'édition : (a) repli qui écrit la version codée
  (`invoice_settlements_write.rs`, bras `ReplierSignale`) → T-3 rouge à « aucune ligne SANSIP » seule
  (`diminutions_codees_e2e.rs:1878`, après le repli signalé ; `e858b/remed-p1-mut-L6a-L5.log`), et, au même run, la
  condition de L-5 ramenée à `role.is_some()` → test unitaire rouge au cas « autre rôle » (`errors.rs:11755`) ; (b)
  repli qui porte `parts_codees` → **vert** (`remed-p1-mut-L6b.log` : les parts codées n'ont pas de part à 0 %, mutation
  sans effet sur cette assertion) ; (b') repli dont les parts reçoivent les parts sans TVA codées → T-3 rouge à
  `vatShares` seule (`diminutions_codees_e2e.rs:1885` ; `remed-p1-mut-L6b2.log`). Code rétabli (`git diff` de kesh-db
  vide). **Hors périmètre** : L-7 — rien ici ; la section d'administration de l'Epic 84 arrive avec la reprise de `main`
  (`ec1949a46`). **Imposé par le coordinateur** : registre `epic-85-choix-autonomes.md` complété par union (section
  « Report de la revue de code P1 de 85-8b ») des 106 entrées absentes, chacune sous sa fiche d'origine, aucune entrée
  existante réécrite ; recompte `LC_ALL=C` : 310 entrées déclarées par les fiches, `comm -23` 0, `comm -12` 310 ;
  en-tête de la fiche 85-3 passé à `done` (annotation datée). Aucune issue. **Gates** : `cargo fmt --check` vert ;
  clippy workspace `-D warnings` vert (`e858b/clippy-p1.log`) ; nextest ciblée (SANSIP, phrase d'action,
  `designated_account_type_e2e`, `textes_coherents`) **81/81** (`remed-p1-vert.log`) ; nextest complète (place 2)
  **9116/9116**, 31 ignorés (`remed-p1-final.log`). Front non lancé : aucun `.ts` ni catalogue touché.
- 2026-12-17 — **Revue de code P2** (passe ciblée sur `0ca41d615`, modèle B) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, remédiés par l'orchestrateur, hors production : M-1 — `GET /vat-codes/proposal?context=purchase_document` (85-7a ; `vat_codes.rs:627`, `docs/api-external.md` l. 1032 et 1092) manquait au § Contrat de l'API du fichier d'epic : ajouté à l'entrée de la proposition et à la liste des notes de version du fichier d'epic ; valeur grepée (`context=sale_document`) : ne reste seule que dans l'entrée P1 de ce Change Log, relevé passé. L-1 — le refus neuf de l'avoir et du solde nommé : `409 SALE_VAT_NOT_FOUND`. L-2 — recompte du registre : `grep -cE '^- \*\*[CQ]-'` rend 23 (entrées détaillées) ; les 106 entrées reportées sont des noms en liste ; le total de 310 se recompte par les fiches (`comm -23` des identifiants `C-`/`Q-` des fiches 85-* contre ceux du registre : vide). Une passe ciblée P3 suit.
- 2026-12-17 — **Revue de code P3** (passe ciblée sur `c0f1eed78`, modèle C) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**, remédiés par l'orchestrateur, hors production : M-1 — l'entrée de `GET /vat-codes/proposal` du § Contrat ne disait pas les refus de `context=purchase_document` : réécrite d'après le code (`vat_codes.rs` l. 682-700) — `400 VALIDATION_ERROR` pour un `context` inconnu, un `productId` hors de `context=sale_document`, un `accountId` absent avec `context=purchase_document` (requis comme il l'était déjà sans `context`, relu à `39f581cf0:crates/kesh-api/src/routes/vat_codes.rs:563`). L-1 — commande du recompte à 310 (celle de l'AC-10, rejouée) : `LC_ALL=C grep -ohE '^- \*\*[CQ]-[0-9a-z]+-[0-9]+' _bmad-output/implementation-artifacts/85-*.md | sed 's/^- \*\*//' | sort -u | wc -l` → 310 ; `comm -23` contre `grep -ohE '\b[CQ]-[0-9a-z]+-[0-9]+\b' …/epic-85-choix-autonomes.md | sort -u` → 0. Une passe ciblée P4 suit.
- 2026-12-17 — **Revue de code P4** (passe ciblée sur `d79fb7347`, modèle B) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, laissés (facultatifs, documentaires) : le § Contrat ne dit ni le `404` d'un `productId` inconnu, ni `accountId` facultatif avec `context=sale_document` ; « sans `context`, la route rend ce qu'elle rendait » ne précise pas qu'un `productId` sans `context`, ignoré avant l'epic, rend désormais `400` (écrit dans la même entrée). Recompte rejoué : 310 et 0. **Boucle close** : P1 0/0/1/7 → P2c 0/0/1/2 → P3c 0/0/1/1 → P4c 0/0/0/2. Statut `done`.
- 2026-12-17 — **Revue d'intégration : contrat de l'API inventorié.** Après trois passes qui ont chacune trouvé un oubli
  au § Contrat de l'API, inventaire mécanique (hors dépôt, `kesh-gate-logs/…/epic-85/integ-8b-inventaire.md`) : codes
  `"[A-Z][A-Z0-9_]{5,}"` de `crates/` présents à la tête et absents au kickoff `39f581cf0`, codes existants émis par un
  chemin de plus (lignes ajoutées par les quatorze fusions de stories, variantes de `kesh-db/src/errors.rs` comparées
  aux appelants du kickoff), routes (aucune fusion 85 ne touche `lib.rs`) et champs neufs ; écartés avec leur motif les
  codes de l'Epic 84 (`git log -S` : `f114dc031`, `01bd14028`) et de la v0.26.0 (`e2a8c9f53`). **47 lignes**, dont
  **18 complétées** au § Contrat et aux notes de version du fichier d'epic : `SUPPLIER_VAT_ACCOUNT_INVALID` ;
  `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_BASE_LINE_ON_VAT_ACCOUNT` à la validation des
  factures et des factures fournisseur ; `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE` sur les factures fournisseur ;
  `VAT_RATE_MISSING_AT_DATE` et `VAT_AMOUNT_DEVIATION` sur les documents ; `INACTIVE_OR_INVALID_ACCOUNTS` et
  `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` du solde (§ Contrat) ; `CONFIGURATION_REQUIRED` d'une acquisition sans
  compte de TVA due ; `VALIDATION_ERROR` `details { line, field }` ; `AMOUNT_MISMATCH` (notes) ; champs
  `vatCodeSource`, `acquisitionCodeId`, `lineNet` à `acquisitionTax`, `supplierVatNumber` ; et, dans *Modifié*, la
  nuance du rappel « ou modifiée entre le contrôle et la validation ». Documentation seule, aucun code touché.
- 2026-12-18 — Annotation (décision du coordinateur) : la migration de 85-2 est renommée de `20261214000001` en
  `20261216000001_vat_documents.sql`, avant publication, après la migration `20261215000001` publiée par la v0.27.0
  (registre, C-0-18). Les AC portent le nouveau nom ; l'état relevé au code (Contexte, tête `669a40528`) et les entrées
  passées de ce Change Log gardent l'ancien. Les absences admises de `backup.rs` portent la nouvelle version.
- 2026-12-18 — Annotation (reprise de `main` v0.27.0, décisions du coordinateur) : la release compte désormais
  **112** migrations (110 de la v0.27.0 + les deux de l'Epic 85, 111e et 112e) ; le manuel d'administration
  (`sec:maj-epic-85`) dit « 112 au total ». Les « 109 » de cette fiche sont des relevés datés. Le refus de capacité du
  PDF (85-6) et le repli du rappel (85-8a2) sont retirés par la reprise (pagination de main, fix-1374) : le point
  (11) et la fin du point (6) du paragraphe « Les documents codés, pour les intégrations » du manuel d'administration
  sont retirés ; le pied, les mentions et l'autoliquidation au PDF reviennent avec la story 85-11.
