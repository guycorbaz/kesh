# Story 87-7 : Pièces déjà transitionnées : re-différer, avoir, escompte

Status: split

> **Scindée le 2026-12-26 en trois fiches, qui font foi** (le texte ci-dessous est gardé comme origine) :
> `87-7a-contre-passer-transition-apres-reglement.md` (objet 4), `87-7b1-re-differer-piece-transitionnee.md` (objet 1, et la
> table des états et des gestes), `87-7b2-solde-et-avoir-sous-transition.md` (objets 2 et 3). Ordre : 87-7a, 87-7b1, 87-7b2.
> Aucune migration.

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Fiche minimale de backlog, créée le 2026-12-24.
**Priorité P1** à son inscription (erreur de déclaration de TVA, `CLAUDE.md` § *Priorités des défauts*). **Planifiée
juste après la release de l'Epic 87.** Elle part de la **table des états d'une pièce et des gestes** de la fiche 87-3a
(`87-3a-transition-concordance-differes-serveur.md`). L'avoir sous transition vivante est **tranché** (décision du décideur TVA du 2026-12-25, C-0-30 :
l'avoir est autorisé et corrige le compte où la TVA se trouve réellement ; d'ici là, le refus actuel reste avec un texte
juste) ; le re-différer n'attend rien (l'art. 106 OTVA fait foi, décision du coordinateur du 2026-12-24).*

## Objet

Écrire elle-même, dans Kesh, les corrections que la release de l'Epic 87 ne fait que **signaler** (87-6a1, AC-10 :
motif `redeferral_required`, `toReverse`, `posted.redeferrals[]`) ou **refuse** :

1. **Re-différer** une pièce écrite en reçu, transitionnée reçu → convenu, encore ouverte à la transition convenu →
   reçu suivante ; et, symétriquement, la déclarer à une transition reçu → convenu ultérieure si elle a été re-différée.
2. **L'avoir** d'une pièce sous transition vivante (ex-D-16 de 87-3a : contre-passation d'une transition qui porte un
   avoir, reconfirmation) — **règle tranchée, C-0-30** : autorisé, il corrige le compte où la TVA se trouve réellement.
3. **L'escompte et la perte** d'une pièce déjà transitionnée, et le solde d'une pièce à plusieurs transitions vivantes.
4. **La contre-passation d'une transition après un règlement** (décision de l'orchestrateur du 2026-12-25, scission de
   l'issue 4 de la liste finale de l'Epic 87). Après l'encaissement ou le paiement d'une pièce transitionnée,
   contre-passer l'écriture de transition déclare la TVA deux fois (convenu → reçu) ou la perd (reçu → convenu), et le
   geste reste admis. Cette issue P1 à part s'ouvre à la jonction 86×87. Elle se traite ici par un **avertissement
   confirmé** avant la contre-passation : montant et période de la TVA en cause, puis confirmation explicite. Il n'y a
   pas de blocage, selon le principe « signaler, jamais bloquer ». Les autres cas de l'issue 4 (gestes autour d'une
   transition) restent une issue P2.

## Le calcul (versé par 87-6a1 le 2026-12-24)

Facture client de 1081 (1000 + 81), écrite en 2026, année en reçu : validation en rôles différés (`base_deferred` 1000,
`tax_deferred` 81 sur le compte différé) ; transition 2027 (reçu → convenu) : la TVA passe sur le compte ordinaire, +81
déclarés en (2027, 1), reste différé nul ; transition 2028 (convenu → reçu) : la loi veut −81 en (2028, 1) et +81 au
paiement ; payée en 2029 (reçu) : 2028 −81, 2029 +81 ; jamais payée : 2027 +81, 2028 −81, rien ensuite. Sans
correction : répartition par période fausse, année fausse si le paiement tombe après 2028, total faux tant que la
créance n'est pas soldée.

## Les pièges (validations P3 à P5 de 87-6a, lus au code de `c6ca54fdd`)

1. **Base dans `vat_base_amount`** : un transfert imposé n'écrit que `tax_deferred` et `tax`, sa base en
   `vat_base_amount` (`kesh-db/src/repositories/vat_transfert.rs:586`) ; `lots_convenu_vers_recu` (`vat_mode_transition.rs:401`) ne lit la base
   que des lignes `Base` : relire les écritures de transition par ce chemin donne une base nulle, des lots vides, et la
   pièce disparaît des deux listes.
2. **Faux import** : la lecture de `pieces_ouvertes_in` écarte comme TVA d'importation toute ligne `tax` à base déclarée
   (`vat_mode_transitions.rs:795`, `est_tva_d_importation`, `vat_received.rs:179-180`) : toute ligne `tax` de transition
   le serait.
3. **Double prorata** : les montants d'une transition valent pour le reste dû à sa date ; `au_prorata(x, ttc, du)` sur
   eux donne 20.25 au lieu de 40.50 après 540.50 payés en 2026. Le calcul juste (celui du signalement de 87-6a1) part des
   lignes différées de l'écriture d'origine, prorata **une seule fois au reste dû** ; ensuite, toute part éteinte se
   rapporte à ce reste dû, non au TTC.
4. **Perte et escompte déjà réduits par Kesh** : le solde du reste d'une pièce au reste différé nul écrit la réduction de
   TVA ordinaire (`invoice_settlements_write.rs:966-972`, `tva_de_la_transition_in`) ; toute reprise doit en tenir
   compte, sans quoi la part éteinte est déduite deux fois (facture jamais encaissée : net −81 au lieu de 0).
5. **Persistance après la confirmation** : `transition_tva.rs:137` ne sert plus de proposition une fois la transition
   passée ; 87-6a1 fige le signalement dans l'audit `vat_transition.posted` et le relit ; les corrections écrites ici
   s'y raccordent.
6. **Côté d'une acquisition** : deux lignes d'impôt, deux comptes ; chaque correction suit le côté de son entrée (TVA
   due : comme une vente ; impôt préalable : l'inverse), la base une seule fois, du côté de la ligne `base_deferred`.
7. **`SALE_VAT_NOT_FOUND`** : `tva_de_la_transition_in` n'admet qu'une seule écriture vivante
   (`vat_mode_transitions.rs:393`) : le solde d'une pièce à deux transitions vivantes est refusé.
8. Les transitions vivantes se somment **en signe** ; une facture fournisseur ouverte n'a pas de paiement partiel
   (`du = ttc`) ; un centime d'écart par règlement est possible (angle mort A-8 de `vat_concordance_differes.rs`).

## À couvrir

Client et fournisseur, acquisition, codes sans impôt, TVA d'importation exclue ; paiements partiels avant et entre les
transitions ; escompte, perte, avoir ; contre-passation d'une transition puis nouvelle proposition ; retour au convenu
avant le paiement ; concordance des différés sans écart ; totaux par période au formulaire.

## Change Log

- 2026-12-24 — Fiche minimale créée (`backlog`) ; paragraphes versés par 87-6a1 (validations P3 et P4).
- 2026-12-24 — Objet renommé « Pièces déjà transitionnées : re-différer, avoir, escompte », P1, planifiée juste après la
  release de l'Epic 87 ; pièges des P3 à P5 repris (décision du coordinateur, validation P5 de 87-6a).
- 2026-12-24 — Citation précisée (`kesh-db/src/repositories/vat_transfert.rs:586`, validation P6 de 87-6a, L-6).
- 2026-12-25 — Objet 4 ajouté : la contre-passation d'une transition après un règlement, cas 2 de l'issue 4 scindé en
  P1 (décision de l'orchestrateur), à traiter par un avertissement confirmé.
- 2026-12-26 — Scindée en 87-7a, 87-7b1 et 87-7b2 (`split`).
