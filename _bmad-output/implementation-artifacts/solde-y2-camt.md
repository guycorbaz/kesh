# CAMT.053 : montants, contreparties et doublons d'un relevé

Status: review

Un commit par comportement, au-dessus de la PR 2380. Ni migration, ni route neuves ; un code d'erreur neuf (`422 BANK_IMPORT_TOO_MANY_LINES`) ; deux champs d'API ajoutés (`previousReading`, `existingImportId`), un refus étendu (`422 BANK_IMPORT_UNSUPPORTED_CURRENCY`, pour une écriture dans une autre devise que le compte) et un emploi plus large de `uncertainLegacyLines`, qui vaut aussi pour un CSV ; aucune dépendance changée.

## Comportements

| Commit | Défaut | Correction | Essai |
|---|---|---|---|
| date | une date avec fuseau (`2026-10-05+02:00`) refusait tout le relevé | elle se lit, au jour écrit | `une_date_avec_fuseau_se_lit` |
| période | une ligne hors de la période annoncée, déjà importée, entrait une seconde fois | la recherche des doublons s'étend aux dates des lignes | `camt_une_ligne_hors_periode_…` |
| comptage (**CSV compris**) | une ligne en base écartait toutes les lignes neuves de même clé | elle n'en écarte qu'une, celle de mêmes textes d'abord ; le surplus entre et se signale | `une_ligne_en_base_n_ecarte_…`, `les_textes_passent_avant_…`, `csv_une_ligne_en_base_…` |
| `NOTPROVIDED` | deux paiements égaux du même jour passaient pour un doublon | la référence de la banque les distingue ; égal en tout sauf elle, un paiement entre et se signale | `notprovided_…`, `camt_notprovided_…` |
| montants | 56 pour 54.20 francs (devise étrangère) ; un groupe sans montant compté autant de fois que de détails ; une somme de détails fausse importée telle quelle | la somme des lignes est celle de l'écriture ; sinon une seule ligne, dont le libellé cite les détails | `un_groupe_…`, `un_detail_en_devise_etrangere_…`, `des_details_dont_la_somme_…`, `un_lot_au_detail_incomplet_…`, `une_ecriture_sans_signe_…` |
| contrepartie | ce pouvait être le titulaire du compte | la partie dont l'IBAN n'est pas celui du relevé, à défaut celle que le sens désigne ; pour une extourne (`RvslInd`), celle de l'opération d'origine | `la_contrepartie_…`, `la_001_08_…` |
| reconnaissance | un montant corrigé faisait entrer une seconde fois une opération déjà importée | les lignes que la 0.33.0 enregistrait se recalculent et servent à la reconnaître ; elle est un doublon, avec ce que la base en porte | `camt_une_operation_lue_autrement_…`, `un_groupe_de_la_0330_…` |
| libellé d'un groupe | l'identifiant de bout en bout se perdait à côté d'une référence de créancier, et la coupe à 500 caractères ne disait pas ce qui manquait | toutes les références ; 2000 caractères, des détails entiers, puis `… (+n)` | `le_libelle_d_un_groupe_…` |
| état (`Sts`) | une écriture en attente ou pour information s'importait comme comptabilisée ; sans date, elle refusait le relevé | elle est écartée et montrée à l'aperçu, comme une opération d'un CSV | `une_ecriture_non_comptabilisee_…`, `une_ecriture_en_attente_…`, `camt_une_ecriture_en_attente_…` |
| groupe | deux groupes de même total, le même jour, passaient pour un doublon, et le second se perdait | un groupe réduit à son total se reconnaît à son libellé, qui cite ses détails ; dans le doute il entre et se signale | `camt_deux_groupes_de_meme_total_…` |
| extourne | l'argent rendu le jour même passait pour le paiement annulé, et manquait | il entre et se signale | `camt_une_extourne_du_meme_jour_…` |
| frais retenus | 98.00 reçus pour un détail de 100.00 francs, sans trace des 100.00 | le libellé dit le montant d'origine dès qu'il diffère | `un_montant_d_origine_different_se_lit_au_libelle` |
| devise d'une écriture | 56.00 euros entraient comme 56.00 francs | l'aperçu le dit, l'import est refusé | `camt_une_ecriture_en_autre_devise_…` |
| compte des écartées | un groupe en attente comptait une fois par détail | il compte pour une écriture ; la liste montre ses détails | `un_groupe_en_attente_compte_pour_une_ecriture` |
| aperçu | pas de période pour un relevé sans transaction ; une colonne « Ligne » pour un rang d'écriture ; un numéro de transaction sans lien | la période ; « Écriture n° » ; un lien vers l'import de la ligne existante | `BankImportUpload.test.ts` |
| lignes | aucun maximum de lignes par fichier | un fichier compte au plus 20 000 lignes, détails et écritures écartées compris ; au-delà, même refus à l'aperçu et à la création | `un_releve_compte_au_plus_…`, `les_lignes_de_tous_les_releves_…`, `la_lecture_s_arrete_…`, `camt_un_releve_compte_…` |
| lien | avec deux imports de la même opération, le lien d'une opération écartée ouvrait l'un ou l'autre | il ouvre le plus ancien (le plus petit `id`), comme pour un doublon ; si le fichier porte aussi l'opération comptabilisée, celle-ci prend d'ordinaire le plus ancien et l'opération écartée le suivant ; les deux liens peuvent mener au même import si les textes désignent une autre ligne, ou si la plus ancienne est rejetée | `camt_le_lien_d_une_ecriture_ecartee_…` |

⚠️ Les commits « montants » et « reconnaissance » se livrent ensemble : sans le second, une opération corrigée entrerait deux fois.

## Revue P2

- P2-1 : une opération n'est écartée par son ancienne clé que si la ligne en base a ses textes, ou si cette clé porte la référence entière. La référence tronquée de la 0.17.3, ou aucune référence, ne suffit plus : l'opération entre et se signale. Une opération reconnue par ses textes ne prend plus une seconde ligne. Essais : `une_ancienne_cle_seule_…`, `une_ligne_reconnue_…`, `camt_un_detail_a_reference_tronquee_…`.
- P2-2 : toutes les égalités de textes passent avant les égalités de clé seule.
- P2-4 : le détail seul d'un lot garde sa référence s'il porte déjà tout le montant.
- P2-5 et P2-6 : manuel corrigé. P2-7 : voir les notes de version. P2-8 : essais ajoutés, 001.08 comprise.

## Revue P3

- P3-1 : l'ancien montant s'arrondit au centime, comme la base l'a fait (constaté par la route d'import : 12.345 s'enregistre 12.35, et -12.345 s'enregistre -12.35). Un paiement `NOTPROVIDED` se cherche aussi à son montant d'origine. Essais : `camt_une_operation_lue_autrement_…`, `notprovided_au_montant_d_origine_…`.
- P3-2 : un groupe n'est écarté par ses anciennes lignes que si la base les porte toutes ; sinon il entre et se signale. Essai : `un_groupe_incomplet_…`.
- P3-3 : la lecture qui retrouve toutes les lignes l'emporte, et l'avis sur l'ancien montant reste. Essais : `la_lecture_qui_retrouve_tout_…`, `une_ligne_rendue_…`.
- P3-4 : de deux opérations égales à l'ancien montant, pour une seule en base, la seconde entre sans être signalée. C'est écrit au guide de l'API et aux limites.

Reste de C9 : `InstdAmt` et `CntrValAmt` ne sont pas lus. Quand la banque écrit le détail en francs et la devise d'origine seulement dans `InstdAmt`, le libellé ne la garde pas. La référence figée `v04_amtdtls_foreign_currency` porte ce cas, et une référence ne se régénère pas.

Comparaison avec les références figées (`camt053_golden`) : aucune régénérée.

## Questions au mainteneur

- **Écriture sans signe, total égal au brut des détails.** Le schéma exige le signe d'une écriture (`CdtDbtInd`). S'il manque, avec 60 reçus, 40 payés et un total écrit de 100, Kesh enregistre +60 et -40 : le compte bouge de 20, non de 100. Kesh le faisait déjà, et la référence figée `v04_ntry_sign_fallback` le fixe ; ses soldes (1000, puis 1020) donnent raison aux détails. Si le relevé n'a pas ses deux soldes, rien ne confirme cette lecture et l'aperçu n'avertit pas. Choix : (a) garder ; (b) accepter seulement si les deux soldes la confirment, sinon refuser le relevé. Proposition : (b). Le code reste à (a).
- **`NOTPROVIDED`** : un tel paiement, égal à une ligne en base en tout sauf la référence de la banque, entre avec un avertissement. Faut-il plutôt l'écarter par défaut ?
- **État inconnu** : une écriture d'un état que Kesh ne connaît pas s'importe, comme avant. Faut-il plutôt l'écarter et la montrer ?
- **`NtryRef`** passe avant la référence de la banque : deux paiements `NOTPROVIDED` sous le même `NtryRef` ont la même clé. Faut-il changer cet ordre ?

## Règles visibles

À l'aperçu d'un CAMT.053 :

1. Les écritures non comptabilisées sont listées avec leur état et ne s'importent pas.
2. Une opération écartée qui semble déjà dans Kesh est marquée, avec un lien vers son import. Le texte dit de la rejeter si la banque l'a annulée, et de ne pas la rejeter si elle est en attente.
3. Un doublon enregistré à un autre montant ou découpage porte « Déjà dans Kesh : … ». Le texte déconseille *Importer quand même* et renvoie au manuel.
4. Une ligne qui ressemble à une ligne du même jour s'importe et est signalée. Le texte dit de rejeter la ligne en trop.

5. Les écritures écartées portent leur rang, « Écriture n° ». Un groupe en attente compte pour une écriture.
6. Un doublon ou une ligne qui ressemble à une autre a un lien, « Ouvrir l'import n° … ».
7. Une écriture dans une autre devise que le compte est annoncée, avec ce qu'il faut demander à la banque, et l'import est refusé.
8. La période se montre même si aucune écriture ne s'importe.
9. Les liens vers un import déjà enregistré s'ouvrent dans un nouvel onglet : l'aperçu reste.

Dans le détail d'un import :

10. Un import dont une transaction est rapprochée ne se supprime pas. Le texte renvoie au manuel, et ne conseille plus d'annuler le rapprochement : un règlement serait retiré, et la facture pourrait être payée deux fois.
11. La boîte de suppression ne promet plus que le fichier se réimporte : elle dit de le vérifier d'abord.

Au manuel utilisateur, chapitre *Import bancaire* :

- **Écriture groupée** : une transaction par détail si leur somme est juste, sinon une seule, dont le libellé cite les détails.
- **Écriture sans signe** : tout le relevé est refusé si les détails ne permettent pas de le savoir.
- **Devise étrangère et frais retenus** : le montant est celui porté au compte en francs. Une écriture dans une autre devise que le compte fait refuser le relevé ; à défaut d'un relevé en francs, on le saisit à la main.
- **Contrepartie** : l'autre partie que le titulaire.
- **Doublons** : une ligne en base n'écarte qu'une ligne du fichier. Un montant faux d'autrefois est d'ordinaire un doublon ; si Kesh n'en a qu'une partie, l'opération s'importe et se signale.
- **Annulation du même jour** : deux transactions.
- **État** : seules les écritures comptabilisées s'importent.
- **Supprimer un import** : seulement si aucune transaction des imports à supprimer n'est rapprochée, et si chaque fichier, déposé d'abord sans confirmer, donne une prévisualisation, sans ligne invalide ni devise non supportée. Sinon, rien ne se supprime : un montant faux se rejette et se ressaisit, le reste se demande au comptable. Un fichier déjà importé se dépose sans confirmer : l'aperçu s'affiche, avec « Ce fichier a déjà été importé ». Si Kesh ne sait plus le relire, seule l'erreur s'affiche. Essais : `la_marche_supprimer_un_import_…`, `un_fichier_refuse_au_depot_…`.
- **Une opération en trop ou qui manque** : on compare par mouvement de la banque ; les lignes d'un paiement groupé dont la somme fait son montant comptent pour une. En trop, elle se rejette ; qui manque, elle se saisit à la main. **Un montant faux**, si aucune ligne de ce mouvement n'est rapprochée : les rejeter toutes, saisir le mouvement une fois dans un relevé sans soldes, le rapprocher. Essais, l'achat en euros sur une ligne puis sur deux : `un_montant_faux_non_rapproche_…`, `un_montant_faux_sur_deux_lignes_…`.

Captures prises : une opération écartée « semble déjà importée », « Déjà dans Kesh » à un autre montant, une ligne qui ressemble à une autre, l'import ouvert par le lien, une écriture dans une autre devise, la période sans transaction, la boîte de suppression, le détail d'un import dont une transaction est rapprochée.

## Limites

- **Un montant faux dont une ligne de l'opération est rapprochée, même à un montant juste, reste sans marche au manuel**, comme un fichier entier faux dont un import suivant porte un rapprochement : « demandez à votre comptable ».
- **Un montant faux rejeté puis ressaisi** laisse une ligne rejetée : elle empêche de clore le compte bancaire, et *Préparer la clôture* la signale sans bloquer.
- **Refaire un import qui portait des opérations en attente.** Redéposer seulement le relevé suivant, sans supprimer son import, rend d'ordinaire l'opération perdue, mais pas toujours : un groupe de 195, dont la base garde une ancienne ligne de 100 sur deux, entre en entier, avec l'avertissement « ressemble à une ligne déjà importée », et la base porte 295. Pour un CSV, un profil changé entre-temps (frais, référence) ferait aussi entrer des lignes de trop. Le manuel donne donc une seule règle, pour un montant faux ou un mauvais profil : si rien n'y est rapproché et si tous les fichiers se relisent, tout supprimer à partir du premier import touché, tout refaire dans l'ordre. « À partir de » suit l'ordre des imports, non celui des périodes. Essais : `camt_supprimer_l_import_d_une_attente_…`, `un_montant_faux_se_refait_…`, `refaire_suit_l_ordre_des_imports_…`.
- **Une opération en trop se rejette**, sans rien supprimer. Le rejet d'une opération encore en attente la ferait manquer, si la banque l'exécute à la même date : la ligne rejetée compte toujours dans les doublons. *Annuler le rejet* la rend. Une ligne rejetée empêche de clore le compte bancaire.
- **La marque « semble déjà importée » ne voit pas** une opération en devise étrangère ou groupée que la v0.33.0 a enregistrée à un autre montant, ni une transaction rejetée, ni une opération au-delà des cent premières écartées.
- **Refaire un import peut perdre un second paiement réel** entré par *Importer quand même* : au nouvel import, il redevient un doublon. Le manuel le fait saisir à la main (`refaire_un_import_perd_un_second_paiement_…`).
- **Ôté du manuel, faute de signe visible pour l'utilisateur ou pour l'abréger** :
  - une ligne déjà importée reste reconnue même avec un caractère spécial, sauf si sa référence en porte un et que la banque change l'un de ses textes : l'aperçu la signale alors comme ressemblante ;
  - un relevé sans aucune ligne n'est pas refusé par la relecture, et un fichier déjà importé reste « déjà importé » ;
  - au-delà de cent opérations écartées, la marque « semble déjà importée » n'est pas cherchée ;
  - la liste complète des états et des titres de colonne reconnus (`kesh-import/src/csv/state.rs`) ;
  - un changement du compte autre que l'IBAN ne bloque pas l'import ;
  - une ligne CSV écartée ne révèle pas sa devise.
- La relecture de la 0.17.3 suit le nouveau calcul des lignes et des montants : sans cela, Kesh refuserait le relevé. Elle garde son ancienne contrepartie.
- Une ligne déjà importée avec un montant faux n'est pas corrigée : Kesh la reconnaît et le dit.
- Si une opération neuve a les mêmes textes qu'une ligne en base, lus à l'ancienne, rien ne les distingue : elle reste un doublon. *Importer quand même* importerait tous les doublons du fichier : si un seul manque, il se saisit à la main (`un_second_paiement_dit_doublon_…`).
- De deux opérations égales à l'ancien montant, pour une seule en base, l'une est reconnue et l'autre entre sans être signalée.
- Un groupe dont la base ne porte qu'une partie des anciennes lignes entre, avec un avertissement : ces lignes restent en base, et l'utilisateur vérifie.
- Un relevé saisi à la main garde l'ancienne règle : une ligne en base y signale toutes les lignes de même clé, et n'en écarte aucune. La clé, elle, change : une ligne en base `NOTPROVIDED` sans autre référence a maintenant une référence vide, et une ligne saisie sans référence, du même jour et du même montant, demande une confirmation qu'elle ne demandait pas.
- **Deux opérations différentes de même jour, même montant et même référence** (une QR-facture payée deux fois le même jour, par exemple), chacune dans son import : après la suppression du premier import, redéposer son fichier écarte son opération, prise pour l'autre. L'aperçu la montre comme doublon. La 0.33.0 faisait de même.
- **Un fichier de plus de 20 000 lignes déjà importé par une version antérieure** est refusé à l'aperçu. À la création, le refus « déjà importé » passe avant.
- **Un texte d'écriture de plus de 2000 octets** (la norme en permet 500 caractères) est coupé là pour chacun de ses détails, s'ils sont plusieurs. Une ligne déjà en base avec le texte entier se reconnaît à sa clé ; un groupe de la 0.33.0 sans aucun identifiant s'importe et se signale (`camt_une_ligne_au_texte_long_…`). Si les détails d'une telle écriture sont `NOTPROVIDED`, sans autre référence, et que la banque a aussi changé l'identifiant de l'écriture, ni la clé ni les textes ne sont plus égaux : les lignes s'importent une seconde fois sans avertissement.
- **L'état d'une opération écartée** se montre sur 255 octets au plus, en CAMT.053 comme en CSV ; Kesh le lit en entier pour décider (`l_etat_montre_tient_…`, `the_shown_state_…`).

## Notes de version

- **Relevés CAMT.053 : montants justes pour les écritures groupées et en devise étrangère.** Une écriture groupée sans montant par détail ne compte plus son total plusieurs fois. Une opération en devise étrangère prend le montant en francs porté au compte ; le libellé garde le montant d'origine, si la banque l'écrit comme montant du détail. De même si la banque a retenu des frais : 98.00 reçus sur 100.00. Une opération déjà importée avec l'ancien montant est d'ordinaire reconnue si un autre fichier la reprend : l'aperçu la signale et ne l'importe pas d'office. Si Kesh n'en a qu'une partie, elle s'importe, et l'aperçu dit qu'elle ressemble à une ligne déjà importée. Kesh ne corrige pas l'ancienne ligne. Pour corriger ce montant, il faut souvent refaire aussi les imports suivants, et cela ne se fait que si aucune de leurs transactions n'est rapprochée : suivez le manuel utilisateur, *Supprimer un import*. Sinon, si aucune ligne de ce mouvement n'est rapprochée, rejetez-les toutes et saisissez le mouvement une fois à la main : *Une opération en trop ou qui manque*. Si l'une l'est, demandez à votre comptable.
- **Un relevé CAMT.053 peut maintenant être refusé** si une écriture n'a pas de signe (`CdtDbtInd`), que ses détails mêlent entrées et sorties et que leur somme ne correspond pas à son montant. Il s'importait avec des montants faux. Demandez à la banque un fichier corrigé.
- **Doublons, CAMT.053 et CSV.** Une transaction enregistrée n'écarte plus qu'une ligne du fichier : de deux paiements égaux, le second s'importe, et l'aperçu le signale.
- **Doublons CAMT.053.** Deux paiements égaux du même jour, sans identifiant du payeur, ne se confondent plus si la banque leur donne une référence. Si seule cette référence a changé d'un fichier à l'autre, le paiement s'importe et l'aperçu le signale. Une ligne datée hors de la période du relevé est reconnue si elle est déjà importée.
- **Paiements groupés CAMT.053.** Deux groupes de même total, le même jour, ne passent plus pour un doublon : le second s'importe, et l'aperçu signale qu'il ressemble à l'autre.
- **Opération annulée par la banque.** L'argent rendu le jour même du paiement s'importe, et l'aperçu le signale. Kesh le prenait pour le paiement lui-même.
- ⚠️ **Changement de l'API : un relevé CAMT.053 dont une écriture est dans une autre devise que le compte est refusé**, `422 BANK_IMPORT_UNSUPPORTED_CURRENCY`. Kesh importait ce montant comme des francs. L'aperçu le dit avant l'import. Un achat en devise étrangère que la banque a porté au compte en francs s'importe comme avant.
- **Aperçu d'un import.** Un lien ouvre l'import où se trouve la ligne déjà enregistrée, pour un doublon comme pour une ligne qui ressemble à une autre ; l'API le donne par `existingImportId`. Un CAMT.053 sans transaction montre sa période. Ses écritures écartées portent leur numéro dans le relevé.
- **Contrepartie CAMT.053.** Ce n'est plus le titulaire du compte quand la banque nomme les deux parties ; pour une opération annulée, c'est celle de l'opération d'origine.
- Une date CAMT.053 avec fuseau se lit.
- **Écritures CAMT.053 en attente.** Kesh n'importe plus que les écritures comptabilisées ; les autres sont montrées à l'aperçu. Un paiement groupé en attente y compte pour une écriture. Une écriture en attente déjà importée reste en base : si elle a été comptabilisée à une autre date, elle y est deux fois. Déposez l'ancien fichier sans confirmer : l'aperçu la marque. Ne supprimez pas l'import pour cela : rejetez la ligne en trop dans *Réconciliation* (manuel utilisateur, *Une opération en trop ou qui manque*). Ne rejetez pas une opération encore en attente.
- **Supprimer un import.** Kesh refuse maintenant des relevés qu'il acceptait. Avant de supprimer un import pour le refaire, déposez son fichier sans confirmer. Kesh ne conseille plus d'annuler des rapprochements pour supprimer un import.
- ⚠️ **Changement de l'API : un fichier CAMT.053 compte au plus 20 000 lignes**, `422 BANK_IMPORT_TOO_MANY_LINES`, `details.max`. Chaque détail d'une écriture est une ligne, une écriture sans détail aussi, même si elle ne s'importe pas. Le refus est le même à l'aperçu et à la création. Demandez à votre banque des relevés sur une période plus courte.
