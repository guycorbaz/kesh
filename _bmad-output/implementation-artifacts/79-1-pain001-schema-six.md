# Story 79-1-pain001-schema-six : Le fichier pain.001 valide contre le schéma SIX (#1843)

Status: drafted (2026-12-03 ; validation à venir, à partir de la P1)

## Story

En tant que **comptable qui téléverse un fichier de paiement dans son e-banking**,
je veux que **le fichier pain.001 de Kesh soit conforme au schéma SIX en vigueur**,
afin qu'une banque qui valide strictement le XSD ne le refuse pas.

- Issue : [#1843](https://github.com/guycorbaz/kesh/issues/1843) (P2, `bug` : conformité du format de paiement, sans erreur dans les livres). **Epic 79**, release qui suit la v0.23.1 (numéro provisoire).
- **Aucune migration.** Pas de règle métier changée ; une règle de refus nouvelle (D1) pour un compte débiteur non suisse, à confirmer.
- **Recouvrement** : la story 75-1 (#1441, Epic 75, v0.23.1) modifie le même fichier `crates/kesh-payment/src/pain001/mod.rs` (arrondi des montants, signature de `write_tx`, `CtrlSum`), `payment_batches.rs`, le manuel utilisateur § pain.001 et `docs/api-external.md`. **Cette story se développe après l'entrée de la 75-1 dans `main`** et reprend `main` avant son premier `Edit`.

## Constat, vérifié au code de `origin/main` (fb291efc2)

- `crates/kesh-payment/src/pain001/mod.rs:202-209` : le débiteur est écrit `DbtrAgt/FinInstnId/Othr/Id = NOTPROVIDED` (décision DC3 de la 12-3, « SIX autorise pour le domestique sans BIC »).
- Le schéma SIX présent dans le dépôt, `docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/pain.001.001.09.ch.03.xsd` (suivi par git, sans `import` ni `include` : validable hors réseau) :
  - l. 1207 : dans `PmtInf`, `DbtrAgt` est de type `BranchAndFinancialInstitutionIdentification6_pain001_ch_2`, **obligatoire** (pas de `minOccurs="0"`) ;
  - l. 123-130 : ce type impose `FinInstnId` de type `FinancialInstitutionIdentification18_pain001_ch_2` ;
  - l. 717-727 : ce type n'admet **que** `BICFI` (l. 103-107 : `[A-Z0-9]{4}[A-Z]{2}[A-Z0-9]{2}([A-Z0-9]{3})?`), `ClrSysMmbId` ou `LEI`, tous `minOccurs="0"`. `Othr` n'y figure pas : le fichier de Kesh est invalide ;
  - l. 316-324 et 301-309 : `ClrSysMmbId` = `ClrSysId/Cd` (1 à 5 caractères, l. 615-620) facultatif + `MmbId` (Max35Text) obligatoire.
- Aucun BIC n'est stocké (`bank_accounts` n'a pas de colonne BIC ; `payment_batches.rs:892` ne lit que `iban`). Pour un IBAN **CH/LI**, l'IID (numéro de clearing de la banque) se lit dans l'IBAN, aux positions 5 à 9 (5 chiffres) : le `ClrSysMmbId` se déduit sans nouvelle saisie.
- Le test unitaire `mod.rs:336` (`xml.contains("<Othr><Id>NOTPROVIDED</Id></Othr>")`), les deux fixtures `tests/fixtures/pain001_sample.xml` et `pain001_special_chars.xml` et `examples/gen_golden.rs` figent l'écart : ils changent avec le correctif. Ni `docs/six-references` ni les journaux ne contiennent d'autre copie du XSD (`/home/gcorbaz/devel/kesh-gate-logs/751/xsd/` ne porte que `derive-montants-arrondis.xml`, un fichier produit, pas le schéma).
- Le dépôt ne contient pas la valeur de `ClrSysId/Cd` pour le clearing suisse : le XSD accepte toute chaîne de 1 à 5 caractères, et aucun exemple de `docs/six-references` n'écrit `CHBCC`. **À confirmer contre le guide d'implémentation SIX (pain.001 CH) avant le développement** : le code ISO 20022 externe attendu est `CHBCC`.

## Décisions à prendre avant le développement (Project Lead)

- **D1 — compte débiteur qui n'est pas CH/LI.** Sans BIC stocké et sans IID dans l'IBAN, aucun `DbtrAgt` valide n'est possible et l'élément est obligatoire. Proposition : refus nommé à la création du lot et à la génération (nouveau code d'erreur `409`, additif, quatre locales), à côté de `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN` (`payment_batches.rs:200` et `:900`). Alternative : ajouter un champ BIC au compte bancaire (migration : hors périmètre de l'epic, à écarter). Tant que D1 n'est pas tranchée, la fiche reste `drafted`.
- **D2 — le test XSD ne se saute pas.** Proposition : le test appelle `xmllint --noout --schema` ; **s'il est absent, il échoue** (message nommant le paquet `libxml2-utils`), jamais un `ignore` silencieux. Prérequis à contrôler : `xmllint` sur les runners de la CI, sur le serveur d'exécution et dans l'environnement fermé de `scripts/gate-ci.sh` (`docs/ci.md`). Alternative sans binaire externe : une crate de validation XSD (nouvelle dépendance, à justifier).

## Critères d'acceptation

- **AC-1** — Le `DbtrAgt` d'un fichier pour un compte débiteur IBAN suisse ou liechtensteinois s'écrit `DbtrAgt/FinInstnId/ClrSysMmbId` avec `ClrSysId/Cd` = `CHBCC` (sous réserve de la confirmation ci-dessus) et `MmbId` = les 5 caractères d'indice 4 à 8 de l'IBAN normalisé (sans espaces, majuscules). Plus aucun `Othr` ni `NOTPROVIDED` dans le fichier.
- **AC-2** — Chaque fichier produit par `generate_pain001` valide contre le XSD officiel du dépôt (`xmllint --schema`, sans accès réseau) : lot d'une transaction, lot de plusieurs, type 1 (`Ustrd`), type 3 (QR-IBAN, `Strd/CdtrRefInf`), débiteur liechtensteinois, caractères spéciaux (`pain001_special_chars`), noms de 70 caractères, montant à deux décimales.
- **AC-3** — Les fixtures `pain001_sample.xml` et `pain001_special_chars.xml` sont régénérées par `examples/gen_golden.rs` et **valident** contre le XSD ; le test de golden file reste vert.
- **AC-4** — Si le test XSD révèle un autre écart du même module (`pain001/mod.rs`), il se corrige dans la story et se consigne au Change Log ; un écart hors du module s'ouvre en issue (une issue par problème), sans élargir la story.
- **AC-5** — Selon D1 : un compte débiteur dont l'IBAN n'est ni CH ni LI rend le refus nommé (409), au contrat documenté dans `docs/api-external.md` (code d'erreur nouveau : ajout, donc `c`), sans fichier produit ni lot créé ; message traduit en FR, DE, IT, EN.
- **AC-6** — Le manuel utilisateur (§ *Paiements par fichier pain.001*, `docs/manual/fr/user-manual.tex` l. 2927 et suivantes, et DE, IT, EN) dit en une phrase de 25 mots au plus que le fichier suit le schéma SIX et que le compte débiteur doit être suisse ou liechtensteinois ; le PDF n'est pas commité (régénéré à la release). Le prompt de chaque passe de revue nomme le manuel et le lit **PDF compris**, aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Tests, à écrire en rouge d'abord

1. `crates/kesh-payment/tests/pain001_xsd.rs` (nouveau), rouge sur `main` : valide chaque fichier d'AC-2 contre le XSD ; il échoue à cause du `Othr`. Chemin du XSD par `env!("CARGO_MANIFEST_DIR")` + `../../docs/six-references/...`. Sonde de contrôle : le test **rejette** un fichier volontairement invalide (le `Othr` d'origine), pour prouver que le validateur valide vraiment.
2. Tests unitaires de `mod.rs` : IID extrait pour `CH93 0076 2011 6238 5295 7` (IID `00762`), pour un IBAN LI, avec espaces et minuscules ; le test de la ligne 336 est réécrit pour attendre `ClrSysMmbId`.
3. Selon D1 : test d'intégration `payment_batches_repository.rs` (refus d'un débiteur non suisse, aucun lot créé) et test de route.
4. Les tests `kesh-i18n` de parité des catalogues si une clé est ajoutée.

## Mutations à jouer (restaurer, puis `touch` le fichier avant de relancer)

- M1 : remettre le bloc `Othr`/`NOTPROVIDED` : `pain001_xsd` rouge.
- M2 : IID lu aux indices 3 à 7 ou 5 à 9 : le test unitaire d'IID rouge.
- M3 : omettre `ClrSysId/Cd` ou le mettre hors ordre : le test XSD rouge (ordre `ClrSysId`, `MmbId`).
- M4 : ne pas normaliser l'IBAN (espaces) : test d'IBAN avec espaces rouge.
- M5 : retirer le refus de D1 : le test de refus rouge.

## Manuel, API, captures, notes de version

- **Manuel** : voir AC-6 (quatre langues). **`docs/api-external.md`** : le fichier produit change (`DbtrAgt`) et, selon D1, un code d'erreur `409` s'ajoute au tableau des erreurs (l. 1732 et suivantes).
- **Captures** : aucun élément visible ne change (un refus, s'il existe, s'affiche par le mécanisme d'erreur existant ; une capture du message si D1 est retenue).
- **Notes de version** (pour le CHANGELOG, assemblé à l'intégration) : « Les fichiers de paiement pain.001 respectent le schéma SIX : la banque du débiteur est identifiée par son numéro de clearing, tiré de l'IBAN du compte. » + une ligne sur le refus d'un compte débiteur non suisse si D1 est retenue.

## Hors périmètre

`CdtrAgt` (facultatif, omis) ; types de paiement 2 et 2.2 ; champ BIC sur le compte (migration).

## Décisions du Project Lead (2026-12-03)

- **D1, format** : accord pour remplacer `NOTPROVIDED` par le numéro de clearing lu dans l'IBAN, mais les fichiers actuels passent chez la banque. Le nouveau fichier doit être contrôlé à la validation de la banque, ou envoyé sans signature, avant tout usage réel. Les notes de version et le manuel le disent.
- **D2, compte débiteur hors CH et LI** : pas de champ BIC pour l'instant. Refus nommé (409, quatre locales), écrit au manuel.
- **D3, `xmllint`** : installé sur le serveur d'exécution le 2026-12-03 (paquet `libxml2-utils`, accord du Project Lead). Le test XSD échoue, il ne se saute pas, si l'outil manque. La CI installe le paquet dans la story.
