# Correctif #2371 : les frais donnés à part dans un relevé CSV

Status: review

*Fiche rédigée le 2026-12-30, avec le correctif. Base : `origin/main` à `5975daf30`. Aucune migration. Décision du mainteneur du 2026-12-30. Indépendant de #2372 (fiche voisine) : la PR portera deux commits, les frais puis l'état.*

## Défaut

Un relevé CSV peut donner ses frais dans une colonne à part, hors du montant. Le profil ne connaissait pas cette colonne : les frais manquaient, sans rien dire, et le solde de Kesh ne rejoignait pas celui de la banque.

## Règles retenues

| Point | Règle |
|---|---|
| Réglage | colonne « frais », facultative : `columnMapping.fee`. Un profil existant se lit comme avant |
| Transaction | des frais non nuls en ajoutent une, juste après leur opération : même date, même devise, montant opposé à la cellule. Des frais négatifs sont une entrée |
| Libellé | « titre de la colonne – libellé de l'opération », sans les mots qui contiennent un chiffre ; à défaut la contrepartie, sinon le titre seul ; « Frais » si le fichier n'a pas de titres |
| Cellule | vide ou nulle : rien. Illisible : ligne invalide (`INVALID_AMOUNT`), jamais l'opération sans ses frais |
| Doublons | identifiant dans `transaction_id`, tiré du contenu : date, montant et référence de l'opération, frais, et rang parmi les lignes qui ont ces quatre valeurs |
| Avertissement | titre qui ressemble à des frais, colonne non réglée, un montant non nul au moins. Il ne bloque pas |

**Pourquoi `transaction_id` et non `reference`.** La clé de doublon prend le premier des trois identifiants non vide : `transaction_id` suffit. Les écrans montrent `reference` ; le rapprochement y cherche les numéros de facture. Y recopier celle de l'opération ferait passer les frais pour un règlement. L'identifiant n'a que des lettres : aucun numéro de facture ne peut s'y trouver par hasard. Les fichiers de réconciliation ne sont pas touchés.

**Pourquoi le libellé perd ses mots à chiffre** (revue P1, M1). Deux recherches lisent aussi `details` : le paiement d'une dette ou d'un acompte de TVA (`vat_liability.rs`) et, pour une entrée, la facture client émise ailleurs (`matching.rs`). Un libellé recopié avec sa référence RF faisait proposer les frais comme paiement de la dette entière. Toute référence RF, QR ou SCOR et tout numéro de facture à chiffres sont maintenant hors du libellé. Prouvé par la vraie recherche : `les_frais_d_un_paiement_de_tva_ne_le_reglent_pas`. Les factures fournisseur et les règles ne lisent pas `details`.

**Pourquoi le libellé n'est pas dans l'identifiant.** La clé d'une opération ne le contient pas non plus. S'il change d'un export à l'autre, l'opération reste un doublon ; ses frais doivent le rester aussi.

**L'empreinte est figée** (FNV-1a, 64 bits) : elle est stockée. Un test en fixe la valeur.

## Relevé déjà importé sans ses frais

Essayé par `reimporter_un_releve_avec_ses_frais_n_ajoute_que_les_frais` : profil complété, même fichier refusé (`BANK_IMPORT_DUPLICATE_FILE`), puis confirmé ; les trois opérations sont signalées en double et ignorées, la ligne de frais entre seule ; la somme passe de 40.00 à 38.50. Un import de plus n'ajoute rien. Le geste est au manuel (§ *Régler la colonne des frais*).

## Limites

- Sans ligne ignorée, pas de titres, donc pas d'avertissement. C'est au manuel.
- Deux opérations vraiment distinctes, sans référence, de même date et de même montant, réparties sur **deux fichiers** : la seconde est prise pour un doublon, comme avant ; ses frais, au rang 1 dans les deux fichiers, le sont aussi s'ils sont égaux.
- Même cas, réparti autrement : un premier fichier porte une opération, un second la même et une pareille. Kesh prend les deux opérations du second pour des doublons, comme avant, mais importe les frais de la deuxième (revue P1, L5). Avec une colonne de référence, le cas n'existe pas.
- Des frais plus fins que le centime : la base arrondit à deux décimales et la clé d'un nouvel import ne correspond plus. Le même défaut existe, d'avant, pour les montants (L4). À tracer à part : le corriger touche tous les imports.
- Un rapprochement par le **montant seul** reste possible, comme pour toute transaction : des frais de 1.50 et une facture de 1.50.
- Une facture émise ailleurs dont la référence n'aurait **aucun chiffre** pourrait encore être citée, pour des frais remboursés seulement.
- L'avertissement n'est qu'à l'aperçu, comme les autres avertissements de colonnes. Un client de l'API qui crée sans aperçu ne le voit pas (L7).
- Une opération de montant nul s'importe comme avant ; ses frais s'y ajoutent.
- Kesh ne peut pas savoir si un montant comprend déjà les frais : l'aide du champ et le manuel demandent de le vérifier.

## Contrat de l'API : ajouts seulement

- `columnMapping.fee` au profil bancaire (facultatif ; `deny_unknown_fields` reste) ;
- `warnings.unreadFeeColumns` à l'aperçu, omis s'il est vide : `[{ index, title }]`.

Bibliothèque `kesh-import` : champ `fee` de `ColumnMapping`, champ `unread_fee_columns` d'`ImportedStatement`, type `UnreadColumn`. Ses structures n'étant pas `non_exhaustive`, un appelant qui les construit doit ajouter ces champs.

## Fichiers communs touchés

Quatre catalogues (5 clés neuves chacun), `docs/api-external.md` (un paragraphe), `import-bancaire.tex` (une section), `i18n-keys.test.ts` (`sitesTotal` + 5, relevé par la garde), `kesh-api/src/routes/bank_imports.rs` et `bank_profiles.rs`.

## Essais

Essais ciblés, sur les sources de ce commit avant son enregistrement ; pas de suite complète.

- `fmt` et `clippy` du workspace : sans avertissement.
- `kesh-import`, `bank_imports_e2e`, `bank_profiles_e2e` : 284 passés. Avant un dernier remaniement de la seule boucle de lecture : `kesh-i18n`, `kesh-core`, `kesh-import` et `textes_coherents`, 1622 passés ; `bank-csv-import.spec.ts`, 16 passés.
- Vitest, `bank-import` et `lib/shared` : 1393 passés. `npm run check` : 0 erreur.
- Captures regardées : avertissement, champ du profil, aperçu avec la ligne de frais.

### Reprise de la revue P1 (0 CRITICAL, 0 HIGH, 4 MEDIUM, 12 LOW, les deux corrections réunies)

Essais ciblés, les deux corrections réunies ; pas de suite complète.

- Corrigés ici : M1, M2, M3, L1, L2, L3, L6, L11 (part des frais), L12. Expliqués aux *Limites* : L4, L5, L7.
- `kesh-import`, `kesh-core`, `kesh-i18n`, `bank_imports_e2e`, `bank_profiles_e2e`, `reconciliation_vat_liability_e2e`, `textes_coherents` : 1772 passés. `fmt` et `clippy` : sans avertissement.
- Vitest, `bank-import` et `lib/shared` : 1401 passés. `npm run check` : 0 erreur. `bank-csv-import.spec.ts` : 18 passés.
- Revue P2 (0 au-dessus de LOW) : un titre de date ou de centre de coûts n'avertit plus, une cellule illisible non plus, sauf un montant écrit avec sa devise.
- Revue P3 (0 au-dessus de LOW), P3-1 : tout montant non nul avertit de nouveau, quelle que soit son écriture (« 1.50 € », « Fr. 1.50 », « 1.50- »). Ni une date ni un mot suivi d'un numéro n'avertit. Essais : ceux de la fiche #2372, même reprise.

### Essais complets, sur la 0.33.0 (2026-12-31)

Les deux corrections réunies, au commit `795c37cff` : `gate-ci.sh` 11 385 passés, 0 échec, 46 ignorés ; `fmt` et `clippy` du workspace sans avertissement ; Vitest 13 096 passés ; E2E complet 985 passés, 28 ignorés, 7 échecs, ceux de la KF-029 (#97).

## Notes de version

- **Import de relevés CSV** : un profil peut lire la colonne des frais. Des frais donnés à part deviennent une transaction de plus, retranchée du compte. L'aperçu avertit quand une colonne semble contenir des frais que le profil ne lit pas. Un relevé déjà importé sans ses frais se complète en le redéposant ; si vous aviez déjà ajouté ces frais vous-même, lisez d'abord le manuel, *Régler la colonne des frais* (#2371).
- ⚠️ **Avant de revenir à une version précédente**, videz la colonne Frais de tous les profils CSV. Un seul profil qui la garde rend la liste des profils illisible pour toute la société (erreur 500 sur `GET /api/v1/bank-profiles`), et les imports par ce profil sont refusés.
