# Correctif #2372 : les opérations annulées ou en attente d'un relevé CSV

Status: review

*Fiche rédigée le 2026-12-30, avec le correctif. Base : `origin/main` à `5975daf30`. Aucune migration. Décision du mainteneur du 2026-12-30. À part de #2371 (fiche voisine) : la PR portera deux commits, les frais puis l'état.*

## Défaut

Un relevé CSV peut lister des opérations que la banque n'a pas exécutées, avec leur état dans une colonne. Kesh ne lisait pas cette colonne : il importait une opération annulée comme les autres. Une opération en attente, sans date de fin, faisait une ligne invalide.

## Règles retenues

| État lu | Ce que fait Kesh |
|---|---|
| exécuté (`COMPLETED`, `Booked`, `Terminé`, `Gebucht`, `Eseguito`…) | importe l'opération |
| annulé, refusé, en attente (`REVERTED`, `PENDING`, `DECLINED`, `FAILED`, `CANCELLED`…) | la montre à l'aperçu avec son état, ne l'importe pas, la compte dans le compte rendu |
| vide, ou tout autre mot | ligne invalide, code `UNKNOWN_STATE` : l'aperçu et le refus de l'API nomment la ligne et le mot ; rien ne s'importe sans confirmation explicite (case à l'écran, `confirmPartialImport` par l'API), et cette ligne reste dehors |

- La colonne « état » est facultative. Sans elle, rien n'est écarté, mais l'aperçu **avertit** si une colonne non lue comme un état (même lue comme détails ou référence) a un titre d'état (State, Status, Statut, État, Zustand, Stato…) **et** porte au moins un mot connu d'annulation, de refus ou d'attente. Il ne bloque pas (décision du mainteneur, revue P1).
- La casse, les accents et les espaces insécables ne comptent pas (relecture, bas 1).
- L'état se lit **avant** la date et le montant : une ligne en attente sans date n'est pas une ligne invalide. Une ligne qui n'atteint pas la colonne reste « trop courte ».
- La date d'une opération écartée se montre en forme suisse si elle se lit, sinon telle quelle.
- Une opération écartée qui **semble déjà importée** est marquée à l'aperçu, avec un lien vers son import et le geste pour la retirer. Kesh ne supprime rien. Recherche des doublons (date, montant, référence) ; une opération retenue du fichier à la même clé, un paiement refusé puis réussi par exemple, prend d'abord sa transaction. Une transaction rejetée au rapprochement n'est pas signalée.
- Tout est écarté : l'aperçu les montre, *Confirmer l'import* reste inactif ; la création rend `BANK_CSV_EMPTY_FILE` (`all_rows_set_aside`), avec son propre message.
- Le nombre est à la réponse de la création et à l'audit (`rows_set_aside`). Il n'est pas enregistré avec l'import : il aurait fallu une migration.
- Les frais d'une opération écartée ne s'importent pas (avec #2371).

**Hypothèse** : aucun fichier réel n'a été vu. Les mots reconnus sont deux listes fermées, dans quatre langues (`kesh-import/src/csv/state.rs`).

## Autres choix possibles

1. **Importer un état inconnu avec un avertissement** : moins de gestes, mais une opération non exécutée peut entrer.
2. **L'écarter avec un avertissement** : une vraie opération peut manquer.
3. **Laisser le profil lister ses mots** : sûr pour toute banque, un réglage de plus à comprendre. Le plus utile si un mot réel manque aux listes.

Tranché à la revue P1 : pas de liste réglable pour l'instant, un état inconnu reste montré.

## Limites

- Une banque dont le mot « exécuté » manque aux listes : toutes ses lignes sont invalides. Issue, dite au manuel : vider la colonne État (L10).
- Une opération écartée dont la contre-passation est donnée comme exécutée laisse un écart. Le manuel demande de comparer la somme au solde de la banque après le premier import.
- Une opération en attente importée avant le réglage, puis exécutée à une autre date ou à un autre montant, entre deux fois : Kesh ne la reconnaît pas. C'est au manuel.
- Au-delà de cent opérations écartées, seules les cent premières sont cherchées parmi les transactions déjà importées.
- Colonne non réglée : pas d'avertissement sans ligne de titres, ni si la colonne n'emploie que des mots inconnus. C'est au manuel.

## Contrat de l'API : ajouts seulement

- `columnMapping.state` au profil bancaire ;
- `warnings.setAsideRows` à l'aperçu, omis s'il n'y en a pas : `{ rows, total, truncated }`, cent lignes au plus ; chaque ligne porte aussi `bookingDate` et, si elle est déjà en base, `existingImportId` ;
- `warnings.unreadStateColumns` à l'aperçu, omis s'il est vide : `[{ index, title }]` ;
- `setAsideCount` à la réponse de la création, omis s'il est nul, absent de la liste et du détail ;
- code de ligne `UNKNOWN_STATE` ; `details.reason` `all_rows_set_aside` de `BANK_CSV_EMPTY_FILE`.

Bibliothèque `kesh-import` : champ `state` de `ColumnMapping`, champs `set_aside` et `unread_state_columns` d'`ImportedStatement`, types `SetAsideRow` et `SetAsideRows`, variante `UnknownState`. `parse_csv` peut rendre un relevé sans transaction quand tout est écarté.

## Fichiers communs touchés

Quatre catalogues (15 clés neuves chacun), `docs/api-external.md` (un paragraphe), `import-bancaire.tex` (une section), `i18n-keys.test.ts` (`sitesTotal` + 17, relevé par la garde), `kesh-api/src/errors.rs` (un message), `kesh-api/src/routes/bank_imports.rs` et `bank_profiles.rs`.

## Essais

Essais ciblés, les deux corrections réunies, sur les sources de ce commit avant son enregistrement ; pas de suite complète.

- `fmt` et `clippy` du workspace : sans avertissement.
- `kesh-i18n`, `kesh-core`, `kesh-import`, `bank_imports_e2e`, `bank_profiles_e2e`, `textes_coherents` : 1742 passés sur 1743 ; l'échec était un montage de test (deux colonnes au même numéro), corrigé, puis `kesh-import` rejoué, tout passe.
- Vitest, `bank-import` et `lib/shared` : 1398 passés. `npm run check` : 0 erreur. Propriété des clés i18n : conforme.
- `bank-csv-import.spec.ts` : 17 passés. Captures regardées : aperçu des opérations écartées, compte rendu.

### Reprise de la revue P1 et réponse du mainteneur

Essais ciblés, les deux corrections réunies ; pas de suite complète.

- Corrigés ici : M2 et M4, L8, L9, L10 et L11 (part de l'état), l'avertissement d'une colonne non réglée, la date en forme suisse.
- Mot inconnu dans une colonne réglée : l'aperçu et le refus de l'API (`422 BANK_CSV_PARTIAL_FAILURE`) nomment la ligne et le mot, rien n'entre sans confirmation ; vérifié par l'API et à l'écran.
- Chiffres : ceux de la fiche #2371, § *Reprise*. Après l'ajout de cette vérification, `bank_imports_e2e`, `textes_coherents` et `bank-csv-import.spec.ts` rejoués : tout passe. Un essai de `bank-csv-import.spec.ts` a dépassé son délai de 30 s, la machine étant chargée ; rejoué sans changement, 18 passés.
- Captures regardées : colonne d'état non lue, opération déjà importée, état inconnu.
- Revue P2 (0 au-dessus de LOW), corrigés : « semble déjà importée », gestes selon le genre d'import au manuel, transactions rejetées ignorées, colonne d'état lue comme détails ou référence, commentaire de `sitesTotal`.
- Essais après la revue P2 : `kesh-import`, `kesh-i18n`, `bank_imports_e2e` et `textes_coherents`, 411 passés ; Vitest 1401 ; `npm run check` 0 erreur ; `bank-csv-import.spec.ts` 18 passés ; `fmt` et `clippy` sans avertissement.
- Revue P3 (0 au-dessus de LOW), P3-2 : l'avertissement dit « et, s'il y en a une, même référence », en quatre langues.

### Essais complets, sur la 0.33.0 (2026-12-31)

Les deux corrections réunies, au commit `795c37cff` : `gate-ci.sh` 11 385 passés, 0 échec, 46 ignorés ; `fmt` et `clippy` du workspace sans avertissement ; Vitest 13 096 passés ; E2E complet 985 passés, 28 ignorés, 7 échecs, ceux de la KF-029 (#97).

### Relecture du mainteneur

- Bas 1 : cellules d'état repliées comme les titres (« ANNULE », « REFUSE », espace insécable).
- Bas 2 : ajoutés *Posted*, *Effectué*, *Verbucht*, *Durchgeführt*, *Effettuato* aux états exécutés ; *Expired*, *Expiré*, *Abgelaufen*, *Scaduto* aux états écartés. Un mot douteux (*Processed*, *Traité*) reste inconnu : il bloque.
- « Validé », cité par la relecture, reste inconnu lui aussi, avec *Validated*, *Validiert* et *Convalidato* : le mot peut dire approuvé et non encore exécuté, et l'opération entrerait sans avertissement.
- Bas 3 et 9 : aux *Limites* et au manuel.
- Bas 5 : la liste des opérations écartées a l'indice pour clé. Avec des fins de ligne CR seules, le même numéro de ligne arrêtait l'écran ; l'essai échouait avant. Les listes voisines ont l'indice ou une clé unique.
- Bas 8 : « supprimer l'import, puis redéposer avec la colonne d'état » est joué de bout en bout (`import_csv_supprime_puis_redepose_avec_l_etat`). Le geste aboutit : le conseil reste.
- Moyen 2 et chiffres : fiche #2371, même section.

## Notes de version

- **Import de relevés CSV** : un profil peut lire la colonne d'état. Une opération annulée, refusée ou en attente est montrée à l'aperçu et ne s'importe pas ; le compte rendu dit combien ont été écartées. Un état inconnu est signalé, comme une colonne d'état que le profil ne lit pas. Une opération annulée qui semble déjà importée est marquée à l'aperçu ; ne supprimez pas son import, rejetez la ligne en trop (manuel utilisateur, *Une opération en trop ou qui manque*). Ne rejetez pas une opération encore en attente (#2372).
- ⚠️ **Avant de revenir à une version précédente**, videz la colonne État de tous les profils CSV. Un seul profil qui la garde rend la liste des profils illisible pour toute la société (erreur 500 sur `GET /api/v1/bank-profiles`), et les imports par ce profil sont refusés.
