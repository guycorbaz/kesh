# Story 87-6b : Solde de l'Epic 87, textes, documentation et notes de version

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Fiche courte issue du découpage de 87-6 (`split`, ajout du
coordinateur du 2026-12-24 au relevé `kesh-gate-logs/epic-tva/epic-87/87-6-releve.md`, « relevé n° k ») : 87-6a1
(serveur), 87-6a2 (écrans), 87-6c (avertissement des autres annulations) portent le code ; **cette fiche porte les
textes et part en dernier : elle dit l'état final**. Sources : la liste n° 1, 2, 5, 6, 17 à 28 du relevé ; les entrées
`87-6b` et « 87-6 » de nature texte de `reprises-croisees.md` (même dossier) ; la table « Hors 87-6a » de
`87-6a2-solde-ecrans.md` et la table « laissé ouvert » de `87-6a1-solde-serveur.md` ; les AC-7 à AC-15 de la fiche
d'origine `87-6-solde.md`, **qui s'appliquent ici telles quelles** sauf ce que cette fiche précise. Hors plafond (le
plafond de trois issues est tenu par 87-6a2, AC-8). Aucune migration, aucune route, aucun contrat neuf. Choix sous
« Choix » (C-6b-k).*

## Story

En tant que **lecteur du manuel, intégrateur de l'API, ou utilisateur qui lit un message de Kesh**,
je veux **que le manuel, le contrat de l'API, les pages de présentation et les messages disent ce que fait le code final
de l'epic, limites comprises, et que les notes de version soient prêtes**,
afin de **ne rien découvrir au geste que le texte aurait dû dire**.

## Modules (cinq, et trois fichiers de commentaires seuls, dans deux crates)

Documentation (`docs/manual/fr/` et `docs/manual/en/`, `.tex` seuls ; `docs/api-external.md` ; `website/index.html` et
`website/en/index.html` ; `README.md`) ; `kesh-i18n` (**les catalogues changent** : AC-1, AC-2) ; `kesh-api` (replis
serveur de `errors.rs`, AC-1) ; `frontend` (replis d'écran, tests qui affirment un texte changé, un commentaire de test) ;
fiches `_bmad-output/` (AC-9). **Commentaires seuls**, sans logique : `kesh-core` (`vat_received.rs`, AC-3) et `kesh-db`
(`vat_transfert.rs`, `tests/migrations_upgrade_path.rs`, AC-3). Dérogation de coût à la règle de splitting **acceptée par
le coordinateur** (C-6b-1), sous un contrôle écrit au Change Log (validation P2, M-1) : **pour chacun des trois
fichiers**, les sources **dépouillées de leurs commentaires**, avant et après, sont identiques —
`diff <(git show <base>:F | grep -vE '^\s*//' | grep -vE '^\s*$') <(grep -vE '^\s*//' F | grep -vE '^\s*$')` vide —, ce
qui admet un bloc de code déplacé sans changement ; **aucun bloc de code (```) dans un `///` ajouté ou modifié** (un
doctest est du code), relevé par `git diff <base> -- F | grep -nE '^\+\s*///.*```'` vide. Choix retenu pour le n° 25 : on
déplace **le prédicat** `est_tva_d_importation` au-dessus de la doc de `differer` (le contrôle par sources dépouillées le
tient). Si un des deux contrôles rend quelque chose, C-6b-1 tombe pour ce fichier : la story le dit au Change Log et le
signale au coordinateur.

## Acceptance Criteria

### A. Messages (catalogues et replis)

*(Les numéros de ligne ci-dessous valent dans `e87-6a2` au 2026-12-25 ; `790251f46` n'est pas un ancêtre de
`619ebb965`, ils bougent à la fusion : l'étape 0 les relit — par exemple `vat-settings-deferred-missing` 5922,
`-cancel-confirm` 7025 au code final.)*

1. **Textes du relevé** : (n° 1) `vat-settings-deferred-missing` (fr-CH:5921 ; quatre locales ; repli
   `VatDeferredAccounts.svelte:156`) dit ventes et avoirs pour la TVA due, achats pour l'impôt préalable, comme le manuel ;
   même correction pour `vat-settings-deferred-ambiguous` (fr-CH:5920 ; repli `VatDeferredAccounts.svelte:130`), qui dit
   aussi « la validation sera refusée » pour les deux rôles. **« en CHF » reste** partout où il nomme le critère du compte
   (validation P2, H-1) : le code choisit le compte différé sur la devise (`currency IS NULL`,
   `kesh-db/src/repositories/vat_received.rs:42-45`) et un compte ne porte pas de juridiction (`87-1b-recu-ecrans.md:44-49`) ;
   les textes du compte différé nomment les quatre critères (actif, imputable, en CHF, rôle). (n° 2) apostrophes typographiques « ’ » dans les **valeurs** des clés
   `reconciliation-vat-liability-instalment-*` (fr-CH, dont `-cancel-confirm`:7023) et leurs replis. (n° 5) les refus
   fournisseur de la transition (`VAT_TRANSITION_REVERSED_FOR_PIECE`, `VAT_TRANSITION_POSTED_FOR_PIECE` : clés
   `*-vat-transition-reversed`, `*-vat-transition-posted-for-piece`, quatre locales ; replis serveur
   `vat_transition_reversed_for_piece_text`, `vat_transition_posted_for_piece_text` et
   `supplier_invoice_cancel_blocked_text` (`errors.rs:10350`) ; replis d'écran mot pour mot
   `supplier-invoices/invoice-cancel.ts:133` et `supplier-invoice-unvalidate.ts:136`) disent, **en termes génériques**
   (C-6b-5 : les `details` de ces refus ne portent ni code ni montant, aucun ajout au contrat), le sens et le code de
   l'écriture codée (« au code TVA de chaque ligne », pour l'impôt préalable et, s'il y en a, la TVA due sur les
   acquisitions), « avant de reconfirmer la transition », le motif, et lèvent l'ambiguïté du « compte de charge » d'un
   achat à plusieurs comptes (« le compte de charge de chaque ligne »). Libellés DE des clés `vat-settings-delete` (« Löschen ») et `vat-settings-transition-open`
   (« Übergang ») relus (87-3b P3), **verdict écrit au Change Log**, corrigés au besoin. Chaque texte reste un geste prouvé
   (C-6a1-11), sinon « faites vérifier ce point ». **Test** : un test `kesh-api` par refus réécrit (texte fr-CH rendu par
   la route, repli compris), et les tests d'écran qui affirment l'ancien texte mis à jour.
2. **Texte de l'avertissement du différé remis** (L-4 de la revue P2 de 87-6a2 ; clé
   `invoices-warning-deferred-restored-after-transition`, quatre locales, repli `invoice-warnings.ts:83`) : il vaut pour
   les trois gestes (annulation, dé-rapprochement, annulation d'un paiement fournisseur, 87-6c) : **sujet neutre**, non
   plus « L'annulation remet… » ; **il ne nomme pas le côté** — `details.side` et son affichage sont portés par **87-6c**
   (décision du coordinateur, validation P2, M-2 ; C-6b-6) ; il dit ce qu'il faut faire, sans prescrire d'écriture, et
   renvoie au manuel **par le titre** de la section de la limite (g) de l'AC-5 (un message d'écran ne porte pas de
   `\S\ref`). **Un seul texte** (validation P3 : les variantes de 87-6c sont retirées), pour une transition active, **juste
   aussi quand la période est déjà déposée** (aucun « avant de déposer »). Les manuels n'étant pas traduits, les locales
   DE, IT et EN citent le **titre français** et le disent, selon la convention des catalogues (`error-account-parent-has-entries`,
   en-CH:335 « user manual (in French), § “…” », de-CH « Benutzerhandbuch (auf Französisch), § «…» », it-CH « manuale
   utente (in francese), § «…» »). Le nom de la transition s'aligne sur le bouton et les refus (« Übergang »,
   « Transizione », « Transition »). `‹titre›` = le titre français de la section (g), fixé par cette story :
   - fr-CH : « Ce geste remet { $tax } de TVA au compte différé après la transition vers les contre-prestations convenues
     de { $year } : le décompte de la période { $period } de { $year } ne la compte pas. Faites vérifier ce point (manuel
     utilisateur, § « ‹titre› »). »
   - de-CH : « Dieser Vorgang bucht { $tax } MWST nach dem Übergang zu vereinbarten Entgelten von { $year } auf das Konto
     der aufgeschobenen MWST zurück: Die Abrechnung der Periode { $period } von { $year } erfasst sie nicht. Lassen Sie
     dies prüfen (Benutzerhandbuch (auf Französisch), § «‹titre›»). »
   - it-CH : « Questa operazione riporta { $tax } di IVA sul conto differito dopo la transizione alle controprestazioni
     convenute del { $year }: il rendiconto del periodo { $period } del { $year } non la conta. Fate verificare questo
     punto (manuale utente (in francese), § «‹titre›»). »
   - en-CH : « This action puts { $tax } of VAT back on the deferred account after the transition to agreed consideration
     of { $year }: the return for period { $period } of { $year } does not count it. Have this checked (user manual (in
     French), § “‹titre›”). »
   Tests Vitest (`invoice-warnings.test.ts:69`,
   `invoice-settlements-page.test.ts:201`) et E2E qui affirment l'ancienne phrase mis à jour (AC-11).

### B. Commentaires

3. (n° 6) commentaire de `vat_transfert.rs:334` : définir le « premier code » du refus `grouped_settlement` ; (n° 25)
   remettre le prédicat `est_tva_d_importation` avant sa doc et rendre sa doc à `differer` (`vat_received.rs` ~156-190) ;
   (n° 24) rétablir les annotations historiques effacées par une fusion — le pas 75 → 76 de la première reprise
   (`migrations_upgrade_path.rs` ~321-331) et le commentaire « 590 » (`i18n-un-repli-par-cle.test.ts`) —, relues à
   l'historique (`git log -S`), sans réécrire un relevé daté (« recompter n'est pas réécrire l'historique »).

### C. Contrat de l'API (`docs/api-external.md`)

4. L'AC-9 d'origine s'applique (ensemble clos des sites de contrat, recontrôlé au code final, table des droits relue
   contre la table de l'AC-10), **plus** : (n° 6) « premier code » défini (~1418-1421) ; (n° 17) les rôles différés écrits aussi au
   règlement, au solde, au rapprochement et à la transition, non « à la validation » seulement (l.526, l.4531 au
   2026-12-24) ; (n° 18) la section « Règlements d'une facture en contre-prestations reçues » après « Enregistrer un
   règlement », ou un renvoi ; (n° 19) la précédence de l'annulation d'un paiement fournisseur (~1760) cite
   `VAT_TRANSITION_POSTED_FOR_PIECE` et `VAT_TRANSITION_REVERSED_FOR_PIECE` à leur rang, lu dans `cancel_in_tx`
   (`supplier_invoices.rs`) ; (n° 23) `VAT_TRANSITION_REVERSED_FOR_PIECE` et `VAT_TRANSITION_ENTRY` dans la liste des refus
   neufs ; **le code final de 87-6a1, 87-6a2 et 87-6c** : `warnings` des trois annulations (la phrase « Le
   dé-rapprochement … ne porte pas cet avertissement », ~1417, devient fausse), `details.side`, l'écart
   `remaining_after_transition`, le motif `redeferral_required` d'`ignored[]` et `toReverse` (`{ side, vatCodeId,
   vatAccountId, base, tax }`, recalculé à chaque lecture tant que rien n'est confirmé, figé à la confirmation, hors
   empreinte : un paiement entre l'aperçu et la confirmation change le montant figé sans
   `VAT_TRANSITION_PROPOSAL_CHANGED` ; à l'arrondi près, `toReverse` peut différer d'un centime, et un écart négatif n'est
   pas signalé, C-6a1-9), `ratePercent` de `writeOffVat` déduit de la part quand l'historique des taux ne le rend pas,
   **non arrondi** au taux légal (C-6a1-12), `posted.redeferrals[]` (relu de l'audit `vat_transition.posted`, qui porte `label`
   et `toReverse`), les textes de `VAT_DEFERRED_BALANCE_INCONSISTENT` par motif dont `wrong_side` (rendre le rôle au compte
   au *Plan comptable*) ; **« la 85-5 » → « depuis la v0.29.0 »** (sept lignes au 2026-12-25 : 1593, 1609, 1758, 1760,
   2029, 2044, 4627 dans `e87-6a2`, à relire) ; les ajouts portent « *(depuis la release de l'Epic 87)* » (marqueur
   remplacé au tag, AC-7). **Limites que voit un intégrateur** (H-1 de la validation P1 ; 87-6a1 AC-9 (2), table « Hors »
   de 87-6a2), dites à leur route, **toutes**, mêmes énoncés que l'AC-5 : (a) la pièce déjà transitionnée non re-différée
   (`redeferral_required`, signalée, non corrigée) ; (b) la limite symétrique (correction à la main vue d'aucune transition
   ultérieure) ; (c) le solde d'une pièce à deux transitions vivantes refusé `SALE_VAT_NOT_FOUND` ; (d) la fin
   d'assujettissement avec des factures ouvertes, **clients et fournisseur** — encaissement ou paiement
   (`POST /supplier-invoices/{id}/pay`) daté après la fin refusé `400 VAT_CODE_NOT_REGISTERED`, et le chemin éprouvé
   (règlement `settlementType = internal_account` pour tout le reste dû, sur un compte de créance ou de dette, daté au plus
   tard du dernier jour assujetti, avant le dépôt du dernier décompte ; puis l'encaissement ou le paiement hors facture ;
   fermé par `PERIOD_LOCKED` et `VAT_PERIOD_FILED`) ; (e) la créance jamais encaissée (aucune écriture de Kesh) ; (f) le
   montant de `toReverse` figé à la confirmation ; (g) la TVA remise au différé par une annulation après une transition
   active (`warnings` des trois gestes ; écart `remaining_after_transition` effacé au règlement suivant) ; (h) la pièce
   d'origine au convenu non signalée et le règlement en TDFN refusé ; (i) **aucun avertissement** quand la transition de
   l'année a été passée **sans écriture** (proposition vide) : la concordance le signale (transition redevenue à passer).

### D. Manuel FR (`.tex` ; PDF régénéré pour contrôle, non commité)

5. L'AC-7, l'AC-8 (six pièges) et l'AC-10 (gardes) d'origine s'appliquent, **plus** : `facturation.tex:1121` et
   `factures-fournisseurs-et-paiements.tex:667` ne conseillent plus les « attributs de ligne » (remède impossible) : ils
   reprennent les textes serveur réécrits par 87-6a1, par motif ; l'avertissement du différé remis (trois gestes, AC-2),
   l'écart `remaining_after_transition` de la concordance, et le signalement des pièces à re-différer à l'écran de la
   transition (avant et après la confirmation, signal en tête de liste) sont décrits là où vivent le règlement, la
   concordance (`sec:recu-transition`) et la transition. **Limites nommées**, dans une sous-section repérée par un
   `\label` et un titre que l'AC-2 cite : (a) pièce déjà transitionnée non re-différée — Kesh la signale, ne la corrige
   pas ;
   (b) limite symétrique : une correction faite à la main après le signalement n'est vue d'aucune transition reçu →
   convenu ultérieure ; (c) solde (escompte, perte) d'une pièce à deux transitions vivantes refusé `SALE_VAT_NOT_FOUND` ;
   (d) **fin d'assujettissement avec des factures ouvertes, clients et fournisseur** : le chemin éprouvé par 87-6a1 (AC-9,
   `fin_d_assujettissement_le_chemin_par_compte_interne`, `vat_mode_transitions_e2e.rs:2959` ; texte du Change Log de
   `87-6a1-solde-serveur.md`, « Texte pour 87-6b ») — règlement par compte interne pour tout le reste dû au dernier jour
   assujetti, sur un compte de bilan créé pour cela (une créance pour les factures clients, une dette pour les factures
   fournisseur), avant le dépôt du dernier décompte, puis l'encaissement ou le paiement hors facture, rapproché ; la
   facture devient payée et quitte la balance âgée (éprouvé) ; **les rappels** ne se disent que si la ligne de code est
   citée au Change Log (`dunning_eligibility.rs:101`, `paid_at IS NULL`, lue par 87-6a1, non éprouvée) — sinon l'énoncé
   s'en tient à la balance âgée ; fermé par `PERIOD_LOCKED` et `VAT_PERIOD_FILED` (rectificatif) ; (e) Q-6a1-2 :
   une créance ainsi réglée et jamais encaissée — Kesh n'écrit aucune perte seul, et après la fin de l'assujettissement
   aucune période ne porte la correction : « faites vérifier ce point » (aucun geste prescrit, C-6a1-11) ; (f) montant
   figé à la confirmation (AC-4) ; (g) **TVA remise au différé par une annulation, un dé-rapprochement ou l'annulation
   d'un paiement fournisseur après une transition active** (l'avertissement de l'AC-2 ; l'écart
   `remaining_after_transition` le montre **tant que la pièce reste ouverte** — il s'efface au règlement suivant, qui fait
   repasser la TVA dans **sa** période, et rien ne dit alors que la période de la transition la manquait ; texte et cas
   repris de 87-6c **à la fin** de cette story, son code final relu) ; **(i)** en une phrase : « l'annulation n'avertit pas
   quand la transition de l'année a été passée sans écriture ; la concordance le signale » ; (h) les deux limites
   P2 relevées par la validation P1 (M-3), vérifiées au code de 87-6a1 à l'étape 0 (ligne lue au Change Log) : pièce
   d'origine **au convenu** (convenu → reçu → convenu) dont un encaissement de l'année en reçu est annulé ensuite —
   visible à la concordance, **non signalée** `redeferral_required` (table « laissé ouvert » de 87-6a1) ; facture
   différée réglée dans une année en TDFN ou au taux forfaitaire, **refusée** (87-2a A-2, table « laissé ouvert » de
   87-6a2) ; si le manuel dit déjà A-2, la phrase existante est reprise, non doublée. Les trois autres entrées P3 de la
   table « laissé ouvert » de 87-6a1 (refus `ACCOUNT_NOT_POSTABLE` non annoncé à l'aperçu de la transition ; écart passager
   `closed_piece_remaining` après une annulation antidatée ; `tax_without_base` refusé au dernier règlement seulement) **ne
   sont pas des limites à écrire** (L-3) : ce sont des défauts d'annonce ou de données anormales, qui vont en issues
   proposées par 87-6a1 ; écartés avec cette raison au Change Log.
   (n° 20) `administration/mise-a-jour-de-kesh.tex` : paragraphe de la migration `20261219000001_vat_instalments` (DDL seul,
   non breaking, sauvegarde d'avant la mise à jour), total recompté (`ls crates/kesh-db/migrations/*.sql | wc -l` : 113 au
   2026-12-25 ; « 112 au total », `:85`, reste vrai de la 0.29.0) ; (n° 22) le « ↔ » sans glyphe au PDF,
   `reconciliation-bancaire.tex:20` (deux occurrences), et tout autre site rendu sans glyphe que le contrôle du PDF montre ;
   (n° 28) le filet des sites de `ecritures-comptables.tex` pris par 87-1b ; la reprise 88-4 P1
   (`ecritures-comptables.tex:639`, `api-external.md:3087`) contrôlée. Captures en allemand (concordance, « Différences par
   chiffre », colonne qui ne passe pas à la ligne) et en italien (colonne Mode) demandées par la P3 de 87-3b, prises hors
   dépôt ; un défaut de mise en page vu sur elles s'ouvre en issue (C-6b-4).

### E. Pages qui disent le reçu non servi, et identifiants de story

6. **Les phrases devenues fausses** avec l'epic. **Règle du coordinateur (2026-12-25)** : n'écrire que ce que l'Epic 87
   rend vrai — la méthode effective sert les contre-prestations convenues **et reçues** ; la TDFN (et le taux forfaitaire)
   restent « à venir », sans deviner l'Epic 86 ; phrases communes écrites à la jonction 86×87, par l'orchestrateur (C-6b-3). Texte de
   référence de 86-9 pour `datasheet.tex:93` : celui de l'entrée « 87-6b (décisions du coordinateur du 2026-12-25) » de
   `reprises-croisees.md`, lu sans l'adopter (il dit encore le reçu « à venir », vrai pour l'Epic 86 seul).
   **Lignes exactes à reprendre** (au 2026-12-25, relues à l'étape 0) : FR — `utilisateur/bienvenue-dans-kesh.tex:30`,
   `utilisateur/annexes.tex:191` et `:206` (« :185 » au relevé), `administration/presentation-de-kesh.tex:42`,
   `administration/conformite-legale-suisse.tex:135` (« … ni les contre-prestations reçues »), `datasheet.tex:93`,
   `marketing-brochure.tex:90` et `:318`, `website/index.html:112` et `:186` ; EN — `website/en/index.html:186`,
   `docs/manual/en/datasheet.tex:92`, `docs/manual/en/marketing-brochure.tex:317` ; `README.md:60` ne dit rien du reçu (il
   n'est pas faux : complété au plus, L-2). **Aux deux pages publiques** (`website/index.html:186`,
   `website/en/index.html:186`, et `origin/main` les porte aussi), la proposition « les factures codées dès la saisie
   restent à venir » / « invoices coded as they are entered are still to come » **se retire** : le codage dès la saisie
   est servi depuis l'Epic 85 (la l. 112 de la même page le dit). Puis **grep de la valeur** sur tout le dépôt hors
   `_bmad-output/` : `contre-prestations reçues`, `pas encore servi`, `Restent à venir`, `restent à venir`,
   `ni les contre-prestations`, `codées dès la saisie`, `consideration received`, `still to come`, `cannot yet`,
   `coded as they are entered` ; DE `vereinnahmten Entgelten`, `noch nicht` ; IT `controprestazioni ricevute`,
   `non ancora` (les catalogues en portent : chaque valeur attribuée) ; chaque occurrence attribuée au Change Log (vraie,
   ou corrigée).
7. **Aucun identifiant de story dans un texte pour l'utilisateur** : `grep -nE '\b8[5-7]-[0-9]'` sur `docs/api-external.md`,
   `docs/manual/` (`.tex`) et `website/` ; chaque occurrence remplacée par la release qui l'a publiée (ou retirée).
   Les commentaires LaTeX (`%`, non rendus : deux au 2026-12-25, `facturation.tex:1057`, `:1335`) sont admis (C-6b-2).
   Même grep, avant la clôture, sur les **valeurs des messages** des catalogues (lignes `clé = …`, hors commentaires `#`).
   Le marqueur « *release de l'Epic 87* » (57 fois, sur 53 lignes, dans `docs/api-external.md` de la branche, et
   `sauvegarde-et-restauration.tex:811`, `rapports-comptables.tex:842`, `:862`, `reconciliation-bancaire.tex:20`) reste
   tel quel, grepable (`git grep -n "release de l'Epic 87"`) : **le coordinateur le remplace par le numéro de version au
   tag** (C-6b-7) ; le Change Log en donne le décompte final.

### F. Notes de version, fiches, réalignement, compteurs

8. **Notes de version assemblées** (AC-11 d'origine) dans le fichier d'epic § « Notes de version », depuis les fiches 87-1a
   à 87-5b, **87-6a1, 87-6a2, 87-6c** et celle-ci : en tête la sauvegarde, puis le changement de contrat en reçu, puis les
   changements indépendants du mode ; rubriques *Ajouté / Modifié / Corrigé / Sécurité* ; **une rubrique « Limites
   connues »** avec (a) à (i) de l'AC-5, la fin d'assujettissement nommée avec son contournement ; chaque limite dite telle
   qu'elle est, **sans numéro de story ni promesse** (ni « 87-7 », ni comportement non livré ; au plus « une prochaine
   version », M-4). **La phrase de l'AC-11 d'origine sur le compte différé « de juridiction suisse » ne s'applique pas** :
   les notes disent « le compte actif, imputable, en CHF, qui porte le rôle » (validation P3, M-5 ; code
   `currency IS NULL`). Texte prêt ; `CHANGELOG.md` **non** écrit.
9. **Fiches** : (n° 26) lignes vides en fin de `87-1a` et `87-5a` ; (n° 27) renvois périmés (« le fichier d'epic dit 85-4 »,
   87-2a l.8 et l.499 ; « porté par 87-1a et 87-2 », notes de 87-1b), par annotation datée, sans réécrire un relevé daté.
   La note de 87-1a « en CHF » (`87-1a-…md:856`) **reste** : elle est juste au code (validation P2, H-1 ; le relevé n° 27
   se lit à l'inverse, écarté avec cette raison au Change Log).
10. **Réalignements et transverses** : AC-12 d'origine (Epic 85), AC-13 (Epic 104), AC-14 (table RBAC, multi-société, audit, une ligne
    par route de l'epic, remplie à la section « Inventaire RBAC » des Dev Notes) et AC-15 (compteurs : `sitesTotal` recompté
    par la garde, parité des catalogues, lint de propriété ; migrations à `docs/migrations-idempotence-audit.md`, en-tête,
    « Total », partitions) d'origine, relus au code final. **Aucune correction de code ici** (L-4) : un écart de code ou
    une ligne RBAC sans test d'isolation se signale au coordinateur (issue proposée) ; seules les fiches et les textes se
    corrigent.
11. **Gates** : `cargo fmt --check` et clippy (replis Rust) ; **nextest complète** par `nextest.sh`, sans dispense
    (`CLAUDE.md`, exception `kesh-db` : `crates/kesh-db/src/repositories/vat_transfert.rs` est un dépôt, même pour un
    commentaire), qui couvre les binaires `kesh-api` des refus réécrits (AC-1, tests neufs compris), `textes_coherents`
    (G19…), `dates_recues_garde`, `kesh-i18n` ; `front.sh`
    complet (catalogues, replis, tests d'écran) ; **E2E partiel** par `e2e.sh`, sur un port libre de l'epic (3866 à
    3870) : `vat-mode-transition.spec.ts` (sa phrase de l'avertissement, `:477`), les specs de 87-6c si elles sont
    fusionnées, et **toute spec qui affirme un texte changé**, relevée avant par `grep -rnF '<ancienne phrase>'
    frontend/tests/e2e` (liste au Change Log) ; ces E2E prennent aussi les captures de l'AC-2 et, en `de_CH` et `it_CH`,
    celles de l'AC-5 (L-8). **Tous les PDF dont un `.tex` change** se régénèrent par `leger.sh` (`make` de chaque manuel
    touché : utilisateur, administration, fiche technique, brochure, FR et EN), contrôlés aplatis
    (`pdftotext … | tr '\n' ' ' | tr -s ' '`), **non commités**. Contrôles enchaînés en un seul lancement. `gate-ci.sh` et
    E2E complet au coordinateur, fin d'epic.

### G. Les tests qui dépendent de la date du jour (la release vise le 7 janvier)

12. **Inventaire, correction et preuve en janvier** (demande du coordinateur, validation P3). Seule exception à « aucune
    correction de code ici » : des **tests** (jamais du code de production ; un défaut de production trouvé se signale au
    coordinateur).
    (a) **Les deux specs connues, corrigées dans tous les cas** : (a1) l'E2E de 87-3b « période déposée entre l'aperçu et
    la confirmation » (`frontend/tests/e2e/vat-mode-transition.spec.ts:333-343` dans `e87-6a2`, `:316` dans `e87-epic`,
    `fileVatReturnViaApi(ctx, annee, 1)`) rougit du 1.1 au 31.3 : la période `annee`/1 n'est pas finie et son dépôt est
    refusé `409 VAT_RETURN_PERIOD_NOT_ENDED` (`controler_periode_finie`, `depots_tva.rs:1415`). Correction **locale** : un
    montage propre au test sur le patron de l'E2E de 87-6a2 (`:404` et suivantes : `registeredFrom: ${annee - 2}-01-01`,
    `annee − 2` en reçu, `annee − 1` au convenu, transition de `annee − 1`, `fileVatReturnViaApi(ctx, annee - 1, 1)`,
    `vat-mode-transition-open-${annee - 1}`) ; **`monter` ne change pas** (il sert aussi `:182`, `:304`, `:349`).
    (a2) `vat-instalments.spec.ts:269`, `:285-286` (lignes de `e87-epic` ; `:272`, `:288-289` dans `e87-6a2`) rougissent
    du 1.1 au 15.1 : l'acompte « En retard » a l'échéance
    `${ANNEE}-01-15`, et le statut `overdue` est calculé par le serveur à sa date (`acomptes_tva.rs:522`). Correction :
    échéance en `${PREC}-…` (toujours passée ; Y−1 est réglée et inscrite, `:104-116`) ou relative au jour
    (`ajouterJoursIso(todayInZurich(), -k)`), et l'en-tête de la spec (`:13-15`, « Indépendant de la date du jour »)
    corrigé.
    (b) **Inventaire statique, versionné** (pas de rejeu) : tous les tests **neufs ou modifiés de l'epic** —
    `git diff --name-only $(git merge-base origin/main HEAD)..HEAD -- 'crates/*/tests/*' 'crates/*/src/**/*tests*'
    '*.test.ts' 'frontend/tests/e2e/*.spec.ts'`, plus les modules `#[cfg(test)]` des sources du même diff
    (`grep -ln '#\[cfg(test)\]'`) —, puis `grep -niE` (insensible à la casse) de
    `todayInZurich|getFullYear\(\)|new Date\(|Date\.now|Utc::now|Local::now|aujourd_hui|horloge|annee|prec\b|suiv\b|currentYear|fileVatReturnViaApi|NOT_ENDED|NOT_YET_DUE|asOf`
    **et des littéraux d'années** : ``grep -nE "['\"\`]20[2-3][0-9]-"`` (guillemets simples, doubles et accents graves,
    TypeScript et Rust), plus pour le Rust `grep -nE '\b20[2-3][0-9]\b|from_ymd_opt\(20'` (années passées en nombre :
    `d(2027, 1, 20)`, `year: 2027`), et les dates par gabarit, `grep -nE '\$\{[^}]+\}-[01][0-9]-[0-3][0-9]'` ; sortie
    triée au classement. **Contrôle du motif** : `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.vat.test.ts`
    (dates `'2026-06-15'` ; son composant lit `todayLocal()`, `SupplierInvoiceForm.svelte:259`) doit sortir des
    littéraux, et `vat-instalments.spec.ts` et `vat-mode-transition.spec.ts` (sans date littérale, dates par gabarit
    `${…}-MM-JJ`) du motif par gabarit ; sinon le motif est faux. **L'étape 0 du développement rejoue ces commandes** et
    cite au Change Log les lignes qui en sortent. Chaque site classé : **année en cours**, **fin d'exercice ou trimestre non fini**, **période à venir**,
    **année littérale à horloge réelle**, **sans dépendance** (horloge fixée dans le test, ou fonction pure à date en
    paramètre). **Lecture de l'horloge** (L-1 de la P5) : seuls les tests dont l'horloge **effective** — celle qu'ils n'ont
    pas remplacée (`state.horloge = …`, `avec_horloge`, `HorlogeReglable`) — vient de
    `new_for_tests`/`horloge_de_test`/`aujourd_hui_test()` se rejouent sous `KESH_TEST_INSTANT` ; un test qui lit une autre
    horloge réelle (`Utc::now`, `NOW()` de la base, `todayLocal()` du navigateur) ou aucune va à l'**inventaire
    statique**, avec sa raison (et, s'il dépend d'une horloge réelle, le rejeu au 2.1 du coordinateur). Candidats déjà
    nommés (lignes de `e87-epic`, sauf mention) : `vat_received_e2e.rs`, `vat_transfert_client_e2e.rs`,
    `vat_transfert_fournisseur_e2e.rs`, `diminutions_codees_e2e.rs` (tous montent `common::tva::setup`, état par
    `AppState::new_for_tests`, `common/tva.rs:113` : ils lisent la variable) ; `vat-mode-transition.spec.ts:234-235`
    (concordance de la période 1 de l'année du jour ; `:251-252` dans `e87-6a2`), `:242` (écriture datée
    `${annee}-01-20` ; `:259` dans `e87-6a2`), la période 1 de l'année du jour dans l'E2E de 87-6a2 (~`:518`, dans
    `e87-6a2`). Méthode, décompte et classement au Change Log et à la table (d) ; un site jugé rouge en janvier se
    corrige comme en (a).
    (c) **Le rejeu, sous le 7.1** (`<N+1>-01-07`, l'année qui suit le développement), **limité** (décision du
    coordinateur, les places de test étant rares) à : les **binaires Rust qui lisent l'horloge de test** — les quatre
    nommés et ceux que (b) classe ainsi — par `nextest.sh` ciblé sous `KESH_TEST_INSTANT=<N+1>-01-07T10:00:00Z` (relu au
    code à l'étape 0 : la variable ne vaut que pour les tests qui la lisent, `horloge_de_test`, `aujourd_hui_test()`,
    `docs/testing.md:118` ; un rejeu sous la variable d'un test qui ne la lit pas ne prouve rien) ;
    un Vitest corrigé, s'il y en a, sous `scripts/date-decalee.mjs` (`KESH_TEST_INSTANT_JS=… NODE_OPTIONS="--import
    <chemin absolu>/scripts/date-decalee.mjs"`, après sa sonde positive) ; **toute spec E2E corrigée** (le même ensemble que celui de la décision du coordinateur,
    qui ne fait rejouer que les specs corrigées : les deux de (a), plus celles que (b) ferait corriger) sous libfaketime,
    chargé par `LD_PRELOAD` selon le mode d'emploi `outils/faketime/LISEZMOI.md` du dossier des gates (hors dépôt) et la
    recette de `docs/testing.md:126-136` (binaire et frontend construits à l'heure réelle ; backend et runner sous
    l'horloge décalée, chacun borné par `timeout` ; jamais `cargo` ni `rustc` dessous ; script `locale` en tête du `PATH`
    du runner), **la sonde `tests/e2e/horloge-sonde.spec.ts` jouée d'abord, seule, avec `KESH_SONDE_JOUR_ATTENDU=<N+1>-01-07`,
    verte avant tout résultat**. MariaDB reste à l'heure réelle : un rouge ne s'y rattache que prouvé. `KESH_TEST_INSTANT`
    ne décale **pas** le binaire servi (`kesh-api/src/horloge.rs:7-8`, `main.rs:508`), et `page.clock.install` ne décale
    que le navigateur, non les années que le runner calcule. **Le rejeu des suites entières** (nextest, Vitest, toutes les
    specs `vat-*`) n'est **pas** fait ici : le coordinateur le fait une fois, à la jonction 86×87, au 2.1, pour les deux
    epics.
    (d) **La liste contrôlée se versionne dans cette fiche** (Dev Notes, « Tests et date du jour ») : test, dépendance,
    correction, résultat au 7.1 (ou « inventaire statique » pour un site non rejoué).
    **Modules** : `frontend` (specs E2E, Vitest) et `kesh-api` (tests d'intégration) sont déjà dans la liste ; une
    correction dans les tests d'un autre crate (`kesh-db`, `kesh-core`, `kesh-report`) ferait sauter la borne de cinq
    modules et le contrôle de C-6b-1 : elle s'arrête et se signale au coordinateur avant d'être écrite.

## Tasks / Subtasks

- [x] **T0 — Étape 0** : branche partie de l'epic après la fusion de 87-6a1 et 87-6a2 ; lignes citées relues au code
  final, citées au Change Log ; limites (h) vérifiées au code de 87-6a1.
- [x] **T1 — Messages et commentaires** (AC-1 à AC-3), tests de l'AC-2 vus rouges.
- [x] **T2 — API et manuel** (AC-4, AC-5), puis **pages et identifiants** (AC-6, AC-7).
- [x] **T3 — Notes, fiches, réalignements, compteurs** (AC-8 à AC-10).
- [x] **T3 bis — Tests et date du jour** (AC-12).
- [x] **T4 — Reprise de 87-6c, à la fin** : le code final de 87-6c fusionné, son avertissement (AC-2), son contrat (AC-4 :
  `warnings` des deux réponses, `details.side`) et les limites (g), (i) relus et écrits ; **T5 — Gates** (AC-11) au
  dernier commit de code.

## Dev Notes

- Une seule voix : noms d'écrans et de boutons lus dans les catalogues ; codes lus dans `errors.rs` ; chaque énoncé du
  manuel adossé à un test ou une ligne citée au Change Log (AC-7 d'origine).
- Les points de l'origine que l'epic a rendus sans objet (plafond, registre de la dette, AC-1 à AC-6, AC-16) sont tenus par
  87-6a2 et par le coordinateur ; ne pas les refaire.

### Tests et date du jour (AC-12, à remplir au développement)

| Test (fichier:ligne) | Dépendance | Correction | Résultat au 7.1 (ou « inventaire statique ») |
|---|---|---|---|
| `vat-mode-transition.spec.ts:333` (`e87-6a2` ; `:316` dans `e87-epic` ; `:337` corrigé) | dépôt de `annee`/1, période non finie avant le 1.4 | montage local en `annee − 1`, `monter` inchangé | vert (libfaketime, 2027-01-07) |
| `vat-instalments.spec.ts:269`, `:285-286` (`e87-epic` ; `:274`, `:290` corrigés) | échéance `${ANNEE}-01-15`, non passée avant le 16.1 | échéance `${PREC}-01-15`, en-tête `:13-16` | vert, les cinq cas de la spec |
| `vat-mode-transition.spec.ts:182`, `:304`, `:374` (période 1 de l'année du jour `:189`, `:251` ; écriture du `${annee}-01-20`, `:259`) | année en cours, trimestre non fini : lecture seule, aucun dépôt | aucune | vert |
| `vat-mode-transition.spec.ts:429`, `:610` | années N − 2 et N − 1 ; `:429` lit la période 1 de N (`:543`) | aucune ici | vert, après la fusion `7b2c9fbda` (libfaketime, 2027-01-07 ; Debug Log) |
| `vat-calendar.spec.ts:107` | dépôts de `annee − 1` et `annee − 2`, périodes finies | aucune | inventaire statique |
| `vat-received-screens.spec.ts:25`, `vat-received-settlement.spec.ts:123`, `vat-received-supplier-payment.spec.ts:102` | pièces et règlements au jour même, aucun dépôt | aucune | inventaire statique |
| `vat-settings.spec.ts:166` | bornes `${ANNEE}-06-…` d'une inscription refusée pour chevauchement | aucune | inventaire statique |
| `sidebar-navigation.spec.ts:630`, `:637` | instants d'une réponse simulée | aucune | inventaire statique, sans dépendance |
| `kesh-api`, horloge de test lue (`AppState::new_for_tests`, `common/tva.rs:113`) : `vat_received_e2e`, `vat_transfert_client_e2e`, `vat_transfert_fournisseur_e2e`, `diminutions_codees_e2e`, `vat_concordance_e2e`, `vat_form_e2e`, `vat_write_off_e2e`, `reconciliation_vat_liability_e2e`, `invoice_vat_codes_e2e`, `supplier_invoice_vat_codes_e2e`, `services_motif`, `admin_full_export_e2e`, `admin_full_import_e2e`, `exports_global_e2e`, `onboarding_audit_e2e` | année littérale ou jour du test, horloge de test | aucune | vert (`KESH_TEST_INSTANT=2027-01-07T10:00:00Z`) |
| `kesh-db`, `aujourd_hui_test()` : `invoice_settlement`, `journal_entries_modification`, `migrations_upgrade_path` | jour du test | aucune | vert (même rejeu) |
| `vat_mode_transitions_e2e.rs:55`, `vat_instalments_e2e.rs:68`, `vat_calendar_e2e.rs:32` | horloge remplacée (`HorlogeReglable`) | aucune | sans dépendance ; rejoués avec les autres, ce qui ne prouve rien de plus |
| `vat_xml_xsd.rs:136` | horloge remplacée ; cas ignorés sans les schémas | aucune | inventaire statique, sans dépendance |
| Autres tests `kesh-api`, `kesh-core`, `kesh-db`, `kesh-reconciliation`, `kesh-i18n` de l'inventaire | fonctions pures à date en paramètre, gardes de source, ou dépôts à dates données | aucune | inventaire statique, sans dépendance |
| `kesh-db`, modules de tests de `repositories/invoices.rs:6322`, `:6383`, `:6472`, `:6535` et `journal_entries.rs:5295` | horloge réelle (`Utc::now`) : date de paiement et jour suisse du montage | aucune | inventaire statique ; à couvrir au rejeu du 2.1 |
| Vitest dont le composant lit l'horloge du navigateur : `SupplierInvoiceForm.vat.test.ts` (`SupplierInvoiceForm.svelte:259`), `InvoiceForm.vat-codes.test.ts` (`InvoiceForm.svelte:213`), `VatSettingsScreen.test.ts` (`.svelte:104`), `VatInstalmentsScreen.test.ts` (`.svelte:85`), `VatCalendarScreen.test.ts` (`.svelte:82`), pages facture, facture fournisseur et écriture | dates littérales de 2026 à côté d'une horloge réelle | aucune | inventaire statique ; à couvrir au rejeu du 2.1 |
| `VatCalendarScreen.tz.test.ts:39`, `VatFormScreen.test.ts:128` | horloge figée ; jour passé en propriété | aucune | inventaire statique, sans dépendance |
| Autres Vitest de l'inventaire | aucune date, ou dates de réponses simulées | aucune | inventaire statique, sans dépendance |

### Inventaire RBAC / multi-société / audit (AC-10, à remplir au développement)

| Route | Lecture | Écriture | Scoping `company_id` | Test d'isolation | Audit | Clés d'API |
|---|---|---|---|---|---|---|
| `GET /api/v1/vat-calendar` | tous rôles (`authenticated_routes`, `lib.rs:1668`) | — | société de la session | `vat_calendar_e2e.rs` `t22_deux_societes` | aucune trace (lecture) | `read` suffit (`t26_roles_et_cles`) |
| `GET /api/v1/vat-transitions/{year}` | tous rôles (`lib.rs:1618`) | — | société de la session | `vat_mode_transitions_e2e.rs` `droits_et_societes` | aucune trace (lecture) | `read` suffit (même test) |
| `POST /api/v1/vat-transitions/{year}` | — | Admin, Comptable (`lib.rs:827`) | verrous et lectures par `company_id` | `droits_et_societes` | `vat_transition.posted` (`audit_labels.rs:298`), acteur clé comprise | `read-write` ; `read` → `403 API_KEY_READ_ONLY` |
| `GET /api/v1/vat-instalments` | tous rôles (`lib.rs:1674`) | — | société de la session | `vat_instalments_e2e.rs` `t29_societes_roles_et_cles` | aucune trace (lecture) | `read` suffit (même test) |
| `POST /api/v1/vat-instalments`, `PUT`/`DELETE /api/v1/vat-instalments/{id}` | — | Admin, Comptable (`lib.rs:874`, `:878`) | `company_id` ; acompte d'une autre société → `404 VAT_INSTALMENT_NOT_FOUND` | `t29_societes_roles_et_cles` | `vat_instalment.created`, `.updated`, `.deleted` (`audit_labels.rs:268-272`) | `read-write` |
| Paiement d'un acompte au rapprochement (`POST /reconciliation/accept`, cible `vat_instalment`) et son annulation | — | rôle des routes de rapprochement, inchangé | `company_id` de la proposition | `vat_instalments_e2e.rs` `t22_a_t25_paiement_par_le_rapprochement` | `vat_instalment.paid`, `.payment_cancelled` | inchangé |
| Routes existantes modifiées (validation, règlements et paiements, annulations, `GET /vat-settings`, concordance, formulaire, XML, dépôt) | inchangé | inchangé | inchangé | tests des stories 87-1a à 87-3a | actions existantes, clés ajoutées (`vat_transfer`, `vatTransfer`, `warnings`) | inchangé |

## Dépendances

- **Après la fusion de 87-6a1 et de 87-6a2 ; en parallèle de 87-6c** (décision du coordinateur du 2026-12-25) : ce qui
  vient de 87-6c (avertissement des deux gestes, `side`, limite (g)) se reprend **à la fin** (T4), sur son code fusionné ;
  la story se clôt la dernière de l'epic. La dépendance « toutes » de la table du fichier d'epic **n'attend pas 87-7**
  (règle de l'avoir tranchée, C-0-30 du 2026-12-25 ; 87-7 reste planifiée après la release).
- Textes fournis : le chemin A-1 et les effets de l'AC-10 au Change Log de 87-6a1 ; la limite symétrique à la table
  « Hors » de 87-6a2 ; le comportement des témoins de 87-6c (son AC-7).

## Notes de version

Rien de propre hors de l'assemblage (AC-8) ; lignes visibles de cette story :
- *Modifié* : les messages de la transition, des comptes différés manquants et des acomptes disent plus exactement la
  cause et le geste.
- *Modifié* : le manuel et les pages de présentation disent que le décompte selon les contre-prestations reçues est servi
  en méthode effective, et nomment ses limites.

## Choix

- **C-6b-1** (choix, **accepté par le coordinateur le 2026-12-25**) — Dérogation de coût : sept répertoires touchés, dont
  deux par des commentaires seuls ; aucun ne reçoit de logique. Motif : les trois commentaires (AC-3) sont des reprises
  versées au solde ; les renvoyer en issue coûterait une issue de plus pour trois lignes sans effet. Contrôle écrit
  (section Modules) : le diff de `kesh-core` et de `kesh-db` ne touche aucune ligne de code ; sinon la dérogation tombe pour
  le fichier en cause.
- **C-6b-2** (choix) — Un commentaire LaTeX n'est pas un texte pour l'utilisateur ; il peut citer une story, comme un
  doc-comment.
- **C-6b-3** (décision du coordinateur, 2026-12-25) — Les pages de présentation ne disent que ce que l'Epic 87 rend vrai
  (méthode effective : convenu et reçu ; TDFN à venir) ; phrases communes écrites à la jonction 86×87, par l'orchestrateur.
- **C-6b-4** (choix) — Les captures allemandes et italiennes contrôlent, elles ne corrigent pas une mise en page : un défaut
  d'écran vu sur elles s'ouvre en issue proposée (titre et label au Change Log).
- **C-6b-5** (choix, M-5) — Les refus fournisseur de la transition restent génériques : aucun ajout de montant ni de code
  aux `details` (ce serait un contrat neuf et une logique, hors de cette story).
- **C-6b-6** (décision du coordinateur, validation P2, M-2) — L'avertissement du différé remis porte ici un texte neutre
  sur le geste, un seul texte (AC-2 ; variantes retirées à la validation P3) ; le côté (`details.side` et son affichage, nom du côté pour une facture à impôt
  sur les acquisitions) est porté par 87-6c.
- **C-6b-7** (choix, M-4) — Le marqueur « release de l'Epic 87 » reste jusqu'au tag, où le coordinateur le remplace par le
  numéro de version ; il est inscrit à « Non placés ».

### Questions produit

Aucune.

## Dev Agent Record

### Agent Model Used

Modèle B (étapes 1 et 2).

### Debug Log References

Étape 1 (2026-12-25), journaux hors dépôt, dossier des gates de l'epic, `e876b/` :
- `ac12-reel/` : E2E des deux specs corrigées, à l'heure réelle : 9 passés, 2 échecs.
- `ac12-ft/` : les mêmes sous libfaketime, `@2027-01-07 11:00:00`, la sonde d'abord (serveur, runner et navigateur au
  2027-01-07, verte) : 9 passés, les 2 mêmes échecs.
- `ac12-instant.log` : nextest ciblée, 21 binaires, `KESH_TEST_INSTANT=2027-01-07T10:00:00Z` : 628 passés, 3 ignorés.
- `etape1-textes.log` : `textes_coherents`, `kesh-i18n`, `audit_label_registry`, `date_du_jour_garde`,
  `dates_recues_garde` : 157 passés, au commit `4ed8f87ef`.
- `etape1-front2/` : front au même commit : `check`, `lint-i18n-ownership` et `build` verts ; Vitest 11226 passés, 8 échecs.

**Rouges levés par la fusion `7b2c9fbda`** (`af1ecaab6`, textes de 87-6a1, sans rien réécrire ici ; `lot-fusion.out`,
`fusion-vitest.log`, `fusion-reel/`, `fusion-ft/`) : les Vitest rouges, avec `VatDeferredConcordance` et `i18n-keys`,
137 passés en 6 fichiers ; les deux E2E verts à l'heure réelle, puis au 2027-01-07, sonde verte. Rien d'autre n'a été rejoué
après la fusion. Relevé d'avant la fusion :
- l'avertissement `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, réécrit par `a7272e08e`, est encore attendu dans son ancienne
  forme par `vat-mode-transition.spec.ts:429` et `:610`, `invoice-settlements-page.test.ts`,
  `invoice-validate-page.test.ts` et `supplier-invoice-draft-page.test.ts` (2 E2E, 3 Vitest) ;
- `failed-proposal-label-serveur.test.ts` (5 Vitest) : les textes du différé incohérent de l'écran ne suivent plus ceux du
  serveur.
La base n'a pas été rejouée sans les commits de cette story : l'antériorité se déduit de leur diff, qui ne touche aucune de
ces clés ni aucun de ces fichiers, sauf la spec E2E, à d'autres lignes.

Étape 2 (2026-12-25), au commit `587b12896`, un seul lancement (`lot-final.out`, journaux `final-*`) :
- `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` : verts.
- nextest complète : 10211 passés, 41 ignorés.
- Front : `check`, `lint-i18n-ownership`, `build` verts ; Vitest 11234 passés (628 fichiers).
- E2E **partiel** (`vat-mode-transition`, `vat-instalments`, `vat-received-screens`) : 12 passés. La suite E2E complète et
  `gate-ci.sh` n'ont pas tourné.
- PDF régénérés sur une copie hors du worktree, aplatis et relus par recherche : limites connues, factures à faire vérifier,
  « Passer à la release de l'Epic 87 » et « ↔ » présents, aucun « ?? », ni glyphe manquant ni référence non définie au
  journal du manuel utilisateur.
- Captures allemandes et italiennes (`captures-de/`, `captures-it/`) : `vat-mode-transition.spec.ts:182` rejouée sous
  `KESH_LANG`. Page du décompte prise dans les deux langues, sans défaut de mise en page vu. La spec s'arrête ensuite, dans
  les deux langues, au contrôle de largeur de la table des années (`:208`), avant la capture des réglages : celle de
  l'italien vient de la trace, celle de l'allemand manque (seule la mesure est relevée). « Différences par chiffre »
  n'a été vue que sans écart.

Remédiation P1 et T4 (2026-12-25), au commit `bce428b71`, un seul lancement (`lot-remed1.out`, journaux `remed1-*`) :
- `fmt` et `clippy` verts ; nextest **ciblée** (`textes_coherents`, `kesh-i18n`, `vat_mode_transitions_e2e`,
  `audit_label_registry`, `migrations_upgrade_path`) : 234 passés. La suite complète n'a pas été rejouée après la fusion de
  `fe5fab5dc`.
- Front complet : Vitest 11255 passés (629 fichiers), `check`, `lint-i18n-ownership` et `build` verts.
- E2E partiel (`vat-mode-transition`, `vat-instalments`, `vat-received-screens`, `vat-received-settlement`,
  `vat-received-supplier-payment`, `reconciliation-cancel`, `vat-settings`) : 23 passés.
- PDF français régénérés hors du worktree, textes neufs retrouvés, aucune référence non définie.
- Largeur des tables aux réglages TVA (`lot-mesure2.out`) : 942 px pour un cadre de 942 px, en allemand et en italien, années
  et transition ; la spec s'arrête ensuite sur une assertion en français, comme attendu.

### Completion Notes List

- Étape 2 : AC-1 à AC-5, AC-7 à AC-10, reste de l'AC-6 ; C-6b-1 étendu, avec l'accord du coordinateur, au doc-comment de
  `vat_concordance_differes.rs` (quatre fichiers, commentaires seuls, contrôlés contre `af1ecaab6`).
- Pour T4 : la validation d'une facture fournisseur d'**acquisition** après la transition rend **deux** entrées
  `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, `side = sale` puis `side = purchase` (relevé du coordinateur, à contrôler au code
  de 87-6c) : API et manuel. Et `vat-form-concordance-deferred-transition-pending` (IT) dit « formulario » là où les autres
  textes de l'écran disent « modulo » : à aligner avec T4, avant les gates finaux.
- Étape 1 : AC-12 ; AC-6 pour les pages publiques et les lignes « reste à venir » ; termes DE, IT et EN de la transition ;
  libellé de l'écart `remaining_after_transition`. Le reste attend le signal du coordinateur.

### File List

- `frontend/tests/e2e/vat-mode-transition.spec.ts`, `frontend/tests/e2e/vat-instalments.spec.ts`
- `frontend/src/lib/features/vat-form/VatDeferredConcordance.svelte`, `VatDeferredConcordance.test.ts`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `website/index.html`, `website/en/index.html`
- `docs/manual/fr/` : `datasheet.tex`, `marketing-brochure.tex`, `chapitres/utilisateur/bienvenue-dans-kesh.tex`,
  `chapitres/utilisateur/annexes.tex`, `chapitres/administration/presentation-de-kesh.tex`,
  `chapitres/administration/conformite-legale-suisse.tex`
- `docs/manual/en/` : `datasheet.tex`, `marketing-brochure.tex`
- Étape 2 : `crates/kesh-api/src/errors.rs`, `tests/textes_coherents.rs`, `tests/vat_mode_transitions_e2e.rs` ;
  `crates/kesh-core/src/accounting/vat_received.rs`, `vat_concordance_differes.rs` (commentaires) ;
  `crates/kesh-db/src/repositories/vat_transfert.rs`, `tests/migrations_upgrade_path.rs` (commentaires) ;
  `frontend/src/lib/features/supplier-invoices/invoice-cancel.ts`, `supplier-invoice-unvalidate.ts`,
  `features/vat-settings/VatDeferredAccounts.svelte`, `features/invoices/invoice-warnings.ts` (et test),
  `features/reconciliation/vat-liability-label.ts` (et test), `CancelReconciliationDialog.test.ts`,
  `shared/i18n-un-repli-par-cle.test.ts`, `routes/(app)/invoices/[id]/invoice-settlements-page.test.ts`,
  `invoice-validate-page.test.ts`, `routes/(app)/supplier-invoices/[id]/supplier-invoice-draft-page.test.ts`,
  `tests/e2e/vat-mode-transition.spec.ts`, `vat-instalments.spec.ts` ; `docs/api-external.md` ;
  `docs/manual/fr/chapitres/utilisateur/` : `rapports-comptables.tex`, `facturation.tex`,
  `factures-fournisseurs-et-paiements.tex`, `reconciliation-bancaire.tex`, `ecritures-comptables.tex` ;
  `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex` ;
  `_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md` (notes de version) ;
  `_bmad-output/implementation-artifacts/87-1a-recu-validation-differee-serveur.md`, `87-5a-acomptes-serveur.md`
  (dernière ligne vide).

## Issues proposées (C-6b-4)

- Aucune. La table des années des réglages TVA, d'abord proposée en issue, est corrigée à la remédiation P1 (Change Log).

## Change Log

- 2026-12-25 — Fiche créée (`ready-for-dev`) par l'agent de fiche, depuis le relevé du 2026-12-24 et son ajout du
  coordinateur, `reprises-croisees.md`, les tables « Hors » de 87-6a2 et « laissé ouvert » de 87-6a1, et les AC-7 à
  AC-15 de `87-6-solde.md` ; lignes relues dans `e87-6a2` (`619ebb965`). Relue par son auteur, sans passe de validation.
  **Non placés ici** : relevé § 3 « à la release » (PDF, `CHANGELOG.md`, lignes d'attribution du message de squash) et
  « à l'intégration avec l'Epic 86 » (`t7_quater`, commentaire `invoice_settlements_write.rs` ~1085) — coordinateur ;
  LOW-2 de la revue d'intégration de la reprise v0.29.0 (sans action, ni texte) ; n° 23 en tant qu'amendement de
  `87-6-solde.md` (fiche `split` : son contenu passe aux AC-4 et Dépendances ci-dessus).
- 2026-12-25 — **Validation P1** (`87-6b-validate-p1.md`) : 0 CRITICAL, 3 HIGH, 5 MEDIUM, 9 LOW, tous remédiés dans ce lot,
  avec les décisions du coordinateur du même jour (C-6b-1 acceptée et son contrôle ; phrases « reste à venir » ; 87-6b en
  parallèle de 87-6c). H-1 : limites et chemin de fin d'assujettissement à l'AC-4. H-2 : AC-11, E2E partiel des specs qui
  affirment un texte changé, tests `kesh-api` des refus réécrits, nextest complète si `vat_transfert.rs` porte plus que des
  commentaires. H-3 : pages EN et `conformite-legale-suisse.tex:135` à l'AC-6, `docs/manual/en/` et `website/en/` aux
  modules, tous les PDF touchés. M-1 : « en CHF », toute la classe (grep et liste). M-2 : renvoi par titre, limite (g),
  côté non nommé (C-6b-6). M-3 : limites (h). M-4 : notes sans numéro de story ni promesse, marqueur au tag (C-6b-7). M-5 :
  refus génériques (C-6b-5), replis d'écran fournisseur et `supplier_invoice_cancel_blocked_text`. LOW : L-1 (lignes à
  relire), L-2 (README), L-3 (limite (e)), L-4 (aucune correction de code, table RBAC), L-5 (dépendance 87-7), L-6
  (valeurs des messages), L-7 (clés DE et verdict), L-8 (captures par les E2E), L-9 (motif de C-6b-1). Une passe de plus
  est due (la remédiation rend des MEDIUM).
  **Non placés (ajout)** : le remplacement du marqueur « release de l'Epic 87 » au tag — coordinateur (C-6b-7).
- 2026-12-25 — **Validation P2** (`87-6b-validate-p2.md`) : 0 CRITICAL, 1 HIGH, 4 MEDIUM, 6 LOW, remédiés dans ce lot,
  avec les décisions du coordinateur. H-1 (né de la remédiation de M-1 de la P1) : « en CHF → de juridiction suisse »
  retiré de l'AC-1 et de l'AC-9 — le code choisit le compte sur la devise (`currency IS NULL`, `vat_received.rs:42-45`) et
  un compte n'a pas de juridiction ; « en CHF » reste, la note de 87-1a aussi. M-1 : contrôle de C-6b-1 par sources
  dépouillées de leurs commentaires, fichier par fichier ; le prédicat se déplace. M-2 : texte neutre sur le geste, trois
  variantes dans les quatre locales (dont la transition vide à reconfirmer et la période déjà déposée, décisions du
  coordinateur sur H-1 de la P2 de 87-6c) ; le côté va à 87-6c (C-6b-6). M-3 : « au code TVA de chaque ligne », les deux
  côtés. M-4 (corrigé par le coordinateur) : la jonction 86×87 se fait avant toute PR, par l'orchestrateur ; ni constat
  d'ordre de fusion ni définition dans la fiche. LOW : L-1 (trois fichiers, doctest), L-2 (57 occurrences), L-3 (trois
  entrées P3 de 87-6a1 écartées, raison écrite), L-4 (côté fournisseur de la fin d'assujettissement), L-5 (rappels :
  ligne citée ou retirés), L-6 (AC-4 liste (a) à (h)). Une passe de plus est due.
- 2026-12-25 — **Validation P3** (`87-6b-validate-p3.md`) : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 4 LOW, avec la simplification de
  87-6c décidée par le coordinateur (variantes retirées). **H-1 tombe** avec les variantes (ii) et (iii). M-1 : un seul
  texte neutre, juste aussi quand la période est déposée (plus de « avant de déposer ») ; limite (i) nommée en une phrase
  (« l'annulation n'avertit pas quand la transition de l'année a été passée sans écriture ; la concordance le signale »).
  M-2 : DE, IT, EN citent le titre français du manuel et le disent (convention de `error-account-parent-has-entries`).
  M-3 : `details.transition` retiré de l'AC-4 et de T4. M-4 : limite (g) réécrite, l'écart s'efface au règlement
  suivant. M-5 : « en CHF » à l'AC-8. M-6 : pages publiques FR et EN (l. 186) — le codage dès la saisie n'est plus « à
  venir ». LOW : L-1 (« Übergang », « Transizione », « Transition »), L-2 (formes DE et IT à greper), L-3 (nextest
  complète sans dispense), L-4 (C-6a1-9 et C-6a1-12 placées à l'AC-4). **AC-12 neuve** (coordinateur) : tests qui
  dépendent de la date du jour, avec le cas connu `vat-mode-transition.spec.ts:333`, l'inventaire (grep et méthode), la
  preuve sous janvier (`KESH_TEST_INSTANT` et horloge Playwright) et la table versionnée ; borne des cinq modules tenue si
  les corrections restent dans `frontend` et `kesh-api`, sinon signal. Une passe de plus est due.
- 2026-12-25 — **Validation P4** (`87-6b-validate-p4.md`) : 0 CRITICAL, 2 HIGH, 2 MEDIUM, 3 LOW, avec la réduction de
  l'AC-12 décidée par le coordinateur (places de test rares). H-1 : (c) réécrite sur les recettes du projet — le binaire
  servi ne lit pas `KESH_TEST_INSTANT` (`horloge.rs:7-8`, `main.rs:508`), `page.clock.install` ne décale que le
  navigateur ; E2E sous libfaketime par `LD_PRELOAD` (mode d'emploi du dossier des gates, `docs/testing.md:126-136`),
  sonde `horloge-sonde.spec.ts` avec `KESH_SONDE_JOUR_ATTENDU` d'abord ; Rust par `KESH_TEST_INSTANT` ; Vitest par
  `scripts/date-decalee.mjs`. H-2 : `vat-instalments.spec.ts:269`, `:285-286` (échéance du 15.1) et son en-tête `:13-15`
  ajoutés à (a). M-1 (réduit par le coordinateur) : grep insensible à la casse, littéraux et dates dérivées, binaires
  Rust à horloge réelle nommés et rejoués au 7.1 ; le reste en **inventaire statique** versionné ; les suites entières
  au 2.1, à la jonction 86×87, par le coordinateur. M-2 : montage local pour `:333`, `monter` inchangé. L-1 :
  `#[cfg(test)]` des sources dans l'inventaire. L-2 : retiré (la nuit du 31.12 est couverte par les tests d'horloge du
  projet, décision du coordinateur). L-3 : rien à faire. Borne des modules et clause d'arrêt inchangées. Passe ciblée
  sur l'écart à suivre.
- 2026-12-25 — **Validation P5 ciblée** (`87-6b-validate-p5.md`, sur `dbcb2702b..3bdc63967`) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 3 LOW, corrigés. M-1 : motif des littéraux ``['"`]20[2-3][0-9]-`` (TypeScript et Rust) et
  `\b20[2-3][0-9]\b|from_ymd_opt\(20` (Rust), avec un contrôle du motif sur `SupplierInvoiceForm.vat.test.ts` (sorti
  par le motif, vérifié en lecture : `'2026-06-15'`, l. 49). L-1 : seuls les tests qui lisent l'horloge de test se
  rejouent sous `KESH_TEST_INSTANT` ; les autres vont à l'inventaire statique avec leur raison. L-2 : « toute spec E2E
  corrigée ». L-3 : l'arbre de chaque numéro de ligne (`e87-epic` ou `e87-6a2`) est dit. Une passe de plus est due (la
  P5 rend un MEDIUM).
- 2026-12-25 — **Validation P6 ciblée** (`87-6b-validate-p6.md`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW, corrigés. M-1 :
  motif des dates par gabarit `\$\{[^}]+\}-[01][0-9]-[0-3][0-9]` ajouté à l'AC-12 (b) et à son contrôle (les deux specs
  connues doivent en sortir), commandes rejouées à l'étape 0 avec les lignes citées. L-1 : horloge **effective**. L-2 :
  « toute spec E2E corrigée », même ensemble que la décision du coordinateur. **Trend** P1 0/3/5/9, P2 0/1/4/6,
  P3 0/1/6/4, P4 0/2/2/3, P5 0/0/1/3, P6 0/0/1/2 (CRITICAL/HIGH/MEDIUM/LOW). **Clôture à la P6** sur la règle du
  coordinateur appliquée aux fiches de 87-6a : le MEDIUM restant, sans effet sur un montant, se recontrôle à l'étape 0 du
  développement (commandes de l'AC-12 (b) rejouées, lignes citées au Change Log), sans passe de plus. Statut
  `ready-for-dev`.
- 2026-12-25 — **Développement, étape 1** (AC-12, AC-6 en partie, termes, libellé de l'écart). Gates et rouges ouverts au
  Debug Log ; PDF non régénérés à cette étape.
  **AC-12.** Les deux specs corrigées, vertes au 7.1. Recontrôle de la P6 : commandes de (b) rejouées depuis
  `3d809959e` ; 161 fichiers (102 `.rs`, 51 `.test.ts`, 8 `.spec.ts`), 129 ont au moins une occurrence, 32 aucune.
  Contrôle des motifs tenu, avant correction : littéraux, `SupplierInvoiceForm.vat.test.ts:49` (33 lignes) ; gabarits,
  `vat-instalments.spec.ts:272` et `vat-mode-transition.spec.ts:136`, `:152`, `:259`. Classement par fichier, à la table
  des Dev Notes ; aucun autre site jugé rouge en janvier, mais les sites « rejeu du 2.1 » ne sont lus qu'en statique, et la
  fin des cas `:429` et `:610` n'est pas éprouvée au 7.1.
  **AC-6.** Corrigées : les lignes de la fiche, et `website/en/index.html:112` par parité. `annexes.tex:191` (nouveautés
  de la 0.3.0) garde son relevé, annoté. `marketing-brochure.tex:91` (FR) et `:90` (EN) restent vraies. Preuve du reçu
  servi : `vat_form.rs:407-416`, `vat_lines_documents.rs:167-169`. Occurrences gardées : `CHANGELOG.md:35`, `:124`
  (historique) ; `vat-recoding-*-received-mode` (le recodage refuse encore ces années, `vat_recoding.rs:186`) ;
  `invoices-not-coded-received` (TDFN et taux forfaitaire) ; « pas encore servi » en commentaires de code et
  `facturation.tex:270` (année non servie, sens général). **À la jonction 86×87** :
  `error-vat-form-unavailable-consideration-not-served` (quatre locales, repli `errors.rs:3428`) dit le reçu non pris en
  charge ; faux, mais inatteignable tant que la méthode est jugée d'abord (`vat_form.rs:407`), et atteint par l'Epic 86.
  **Termes.** `vat-settings-delete` (« Löschen ») et `vat-settings-transition-open` (« Übergang ») : justes, gardés.
  « Wechsel » et « cambiamento » nomment le changement de mode, « Übergang » et « transizione » les corrections : gardés.
  Alignés : le libellé d'audit de la transition (DE « Wechsel » ; IT « metodo » et EN « method », qui nomment la méthode et
  non le mode) et le titre EN du panneau. Restent « Wechsel » et « passaggio » dans l'avertissement du différé remis, à
  prendre avec l'AC-2. Convention du manuel cité en français : tenue par sept clés dans chaque locale ; seule
  `supplier-invoices-subcentime-total-warning` cite un titre français sans le dire (DE, IT, EN), antérieure à l'epic :
  **issue proposée**, `documentation`, P4.
  **Libellé de l'écart** (demande du coordinateur) : « …, que le décompte ne compte qu’au règlement de la pièce ». Lu au
  code : l'écart n'est posé que si l'unité est ouverte (`vat_concordance_differes.rs:213-215`), et une unité n'est ouverte
  que si l'une de ses pièces l'est (`vat_mode_transitions.rs:2171`). Les lignes 207-209 et 2170-2173 du message de
  `4ed8f87ef` sont inexactes : celles-ci font foi. Quatre locales, repli d'écran, Vitest et E2E ; le manuel ne cite pas ce
  libellé, rien à y changer avant l'AC-5. Le doc-comment de `vat_concordance_differes.rs:102` garde l'ancienne formule
  (hors des trois fichiers de C-6b-1).
- 2026-12-25 — **Fusion de l'epic** (`7b2c9fbda`, `af1ecaab6`, 87-6a1 et 87-6a2 finales). Un conflit, la ligne 87-7 du
  fichier d'epic, résolu avec la version de l'epic, plus récente. Rejoué, seulement ce qui était rouge : Vitest ciblés
  (137 passés, 6 fichiers) et les E2E `:429` et `:610`, verts à l'heure réelle et au 2027-01-07 ; la fin de ces deux cas est
  donc éprouvée au 7.1. Ni la nextest, ni le front complet, ni clippy ne l'ont été depuis la fusion.
- 2026-12-25 — **Étape 2** (signal du coordinateur : AC-1 à AC-5, AC-7 à AC-11, hors la reprise de 87-6c). Base : la
  branche de l'epic à `af1ecaab6` (87-6a1 et 87-6a2 finales), déjà fusionnée (`7b2c9fbda`).
  **AC-1.** (n° 5) Les cinq refus fournisseur d'une pièce transitionnée (`VAT_TRANSITION_POSTED_FOR_PIECE` à
  l'annulation et au brouillon, `VAT_TRANSITION_REVERSED_FOR_PIECE` à l'écran, à l'annulation et au brouillon) disent le
  motif (« ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la
  contre-passation »), les deux gestes dans l'ordre, « faits avant de reconfirmer la transition », « au code TVA de
  chaque ligne (charge au débit, impôt préalable au crédit, base sur la charge) ». Écart à la lettre de l'AC, motivé par
  C-6a1-11 : le seul chemin éprouvé est celui d'un achat à un compte de charge, sans acquisition
  (`fournisseur_le_chemin_apres_contre_passation`, `vat_mode_transitions_e2e.rs`, lignes du règlement et de l'écriture
  lues) ; « le compte de charge de chaque ligne » n'est pas un geste possible (un règlement par compte interne n'a qu'un
  `accountId`, `PaySupplierInvoiceRequest`, `routes/supplier_invoices.rs`), et le sens de la correction d'une
  acquisition n'est pas éprouvé : les deux cas disent « faites vérifier ce point ». Quatre locales ; replis serveur
  (`errors.rs`, cinq) et d'écran (`invoice-cancel.ts`, `supplier-invoice-unvalidate.ts`), mot pour mot ; garde G9 de
  `textes_coherents.rs` étendue aux cinq clés ; test de route : `convenu_vers_recu_gestes_sur_une_piece_transitionnee`
  compare le message entier des quatre refus rendus par la route (FTL ou repli, égaux par G9). Aucun test ne portait
  l'ancien texte (`git grep`). (n° 1) `vat-settings-deferred-missing` et `-ambiguous` : « la validation d’une pièce de
  l’année qui en a besoin (ventes et avoirs pour la TVA due, achats pour l’impôt préalable) sera refusée », comme
  `rapports-comptables.tex:530` ; « en CHF » gardé ; repli de `VatDeferredAccounts.svelte`. (n° 2)
  `reconciliation-vat-liability-instalment-cancel-confirm`, seule valeur de la famille à apostrophes droites : « ’ »
  en fr-CH, it-CH et en-CH, repli `vat-liability-label.ts`, tests `vat-liability-label.test.ts`,
  `CancelReconciliationDialog.test.ts` et E2E `vat-instalments.spec.ts:317`. Libellés DE `vat-settings-delete`
  (« Löschen ») et `vat-settings-transition-open` (« Übergang ») : justes, gardés (étape 1).
  **AC-2.** Le texte de 87-6a1 (revue P3, sujet neutre « Cette opération », période du règlement, aucune correction à
  la main) est gardé : il est plus juste que le gabarit de l'AC-2, écrit avant lui, et le coordinateur l'a figé. Ajoutés :
  le renvoi au manuel par le titre « Limites connues des contre-prestations reçues » (DE, IT, EN : titre français cité,
  « Benutzerhandbuch (auf Französisch) », « manuale utente (in francese) », « user manual (in French) ») ; DE « Wechsel »
  → « Übergang », IT « passaggio » → « transizione », EN « switch » → « transition ». Repli `invoice-warnings.ts`, quatre
  Vitest et deux sites de `vat-mode-transition.spec.ts` (`:502`, `:657`). Le côté (`details.side`) reste à 87-6c.
  **AC-3.** `vat_transfert.rs` : « premier code » défini (premier côté qui porte un reste, vente avant achat ; code
  imposé de plus petit identifiant, sinon code sans impôt). `vat_received.rs` : le prédicat et sa doc remontés avant la
  doc de `differer`. `migrations_upgrade_path.rs` : les deux pas de la première reprise de l'Epic 85 (« = 110 » et
  « 75 → 76 ») et `i18n-un-repli-par-cle.test.ts` : le commentaire « 590 », rétablis d'après `a3e000764`, chaque fois
  annotés. `vat_concordance_differes.rs:102` (admis par le coordinateur dans C-6b-1) : « que le décompte ne compte
  qu'au règlement de la pièce (le règlement suivant, à sa période) ». **Contrôle de C-6b-1**, fichier par fichier contre
  `af1ecaab6` : sources dépouillées des commentaires identiques pour les quatre fichiers (`diff … | wc -l` = 0), aucun
  bloc de code dans un `///` ajouté (0). C-6b-1 tient.
  **AC-4.** `docs/api-external.md` : (n° 6) premier code défini ; (n° 17) rôles différés écrits aussi au règlement, au
  solde, au rapprochement et à la transition (`role` des lignes codées et `VAT_ROLE_DEFERRED_NOT_SUPPORTED`) ; (n° 18)
  renvoi depuis « Enregistrer un règlement » ; (n° 19) précédence de l'annulation fournisseur : les deux codes après
  `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`, lu dans `supplier_invoice_cancel_blocker` (`supplier_invoices.rs`, rangs
  Draft, Cancelled, PaidWithVatTransfer, VatTransitionPostedForPiece, VatTransitionReversedForPiece, puis la chaîne
  commune) ; (n° 23) les deux codes figurent à la table des erreurs (`VAT_TRANSITION_REVERSED_FOR_PIECE`,
  `VAT_TRANSITION_ENTRY`), rien à ajouter. Contrat de 87-6a1 et 87-6a2 : `redeferral_required`, `toReverse` (forme lue
  à `PartSignalee`, `vat_mode_transitions.rs`), `posted.redeferrals[]` (toujours sérialisé), audit figé, hors
  empreinte, centime, écart négatif non signalé ; `ratePercent` déduit de la part, non arrondi (C-6a1-6, C-6a1-12) ;
  messages de `VAT_DEFERRED_BALANCE_INCONSISTENT` par motif (textes fr-CH relus) ; limites (a) à (i) à leur route.
  « la 85-5 » → « v0.29.0 » : sept occurrences, toutes remplacées. Ensemble clos des sites de contrat de l'AC-9
  d'origine : chaque route, refus, avertissement et action d'audit de la liste se trouve au document (`grep -cF`, au
  moins une occurrence chacun) ; table des droits relue contre `lib.rs` (`:827`, `:874`, `:878`, `:1618`, `:1668`,
  `:1674`) et la table RBAC des Dev Notes. Restent pour 87-6c : `warnings` du dé-rapprochement et de l'annulation d'un
  paiement fournisseur, `details.side` (la phrase « Le dé-rapprochement … ne porte pas cet avertissement » reste vraie
  jusqu'à sa fusion).
  **AC-5.** Manuel FR : sous-section neuve « Limites connues des contre-prestations reçues » (`\label{sec:recu-limites}`,
  `rapports-comptables.tex`), (a) à (i) ; « Les factures à faire vérifier » (signal en tête, texte de la pièce, avant et
  après la confirmation) ; écart `remaining_after_transition` à la concordance ; refus `keshrefus` de
  `facturation.tex` et `factures-fournisseurs-et-paiements.tex` réécrits par motif, sans « attributs de ligne » ;
  chemin fournisseur aligné sur les messages ; fin d'assujettissement renvoyée aux limites. (d) dit la balance âgée et
  non les rappels (`dunning_eligibility.rs:101`, `AND i.paid_at IS NULL`, lu par 87-6a1, non éprouvé). (h) vérifié au
  code de 87-6a1 : « laissé ouvert », ligne M-3 de la revue P1 (sortie du différé lue pour une écriture d'origine
  différée seulement) ; A-2 était déjà dit à `facturation.tex`, repris. Les trois entrées P3 de 87-6a1 (annonce
  `ACCOUNT_NOT_POSTABLE`, écart passager `closed_piece_remaining`, `tax_without_base`) écartées : défauts d'annonce ou de
  données anormales, en issues proposées par 87-6a1. (n° 20) `mise-a-jour-de-kesh.tex` : « Passer à la release de
  l'Epic 87 » et le paragraphe de la migration (113 au total, `ls … | wc -l`). (n° 22) les deux « ↔ » de
  `reconciliation-bancaire.tex:20` → `$\leftrightarrow$` (comme `ecritures-comptables.tex:628`). (n° 28) filet de
  `ecritures-comptables.tex` : les trois « non offert ici » disent aussi la transition ; plus aucun « pas encore pris en
  charge » dans le fichier (reprise 88-4 P1 contrôlée, et `api-external.md` de `VAT_ROLE_DEFERRED_NOT_SUPPORTED`
  complété). AC-7 d'origine, greps : « version ultérieure » (trois, hors epic : tableau de bord, MCP, test de
  restauration), « pas encore pris en charge » (`facturation.tex:273`, prix TTC, vrai), « Ni les comptes de TVA
  différée » (zéro), taux à point (`facturation.tex:727`, taux en allemand, vrai). AC-8 d'origine, pièges : (a)
  `facturation.tex` « C'est la facture qui décide » ; (b) même liste, dernier règlement ; (c) code sans impôt, §
  `sec:reglement-recu` ; (d) `comptes-prestataires.tex:251` ; (e) `rapports-comptables.tex` « L'intérêt est signalé, non
  calculé » ; (f) « Des acomptes trop bas ».
  **AC-6** (reste). Valeurs regreppées hors `_bmad-output/` et `CHANGELOG.md` : « pas encore servi » (quatre :
  commentaires de code et `facturation.tex:270`, vrais), « restent à venir » / « Restent à venir » / « still to come »
  (brochures, pages : l'Epic 86 ; EN `:320` « first closing », hors sujet), « consideration received » (catalogue EN :
  recodage refusé, vrai ; et `error-vat-form-unavailable-consideration-not-served`, à la jonction), DE et IT (37 et 19
  occurrences : seules les mêmes clés disent « noch nicht » / « non ancora », mêmes attributions).
  **AC-7.** `\b8[5-7]-[0-9]` : zéro dans `docs/api-external.md`, `website/` et les valeurs des quatre catalogues ;
  deux dans `docs/manual/`, les commentaires LaTeX `facturation.tex:1057`, `:1338` (C-6b-2). Marqueur « release de
  l'Epic 87 » : 60 occurrences sur 54 lignes de `docs/api-external.md`, 7 dans `docs/manual/`
  (`mise-a-jour-de-kesh.tex` : 2, neuves ; `sauvegarde-et-restauration.tex`, `annexes.tex`, `rapports-comptables.tex` :
  2, `reconciliation-bancaire.tex`), à remplacer au tag (C-6b-7).
  **AC-8.** Notes de version assemblées au fichier d'epic § « Notes de version » (sauvegarde, contrat en reçu,
  contrat hors mode, rubriques, limites connues) ; la ligne de 87-6c s'y ajoute avec T4.
  **AC-9.** (n° 26) dernière ligne vide retirée de 87-1a et 87-5a ; (n° 27) déjà faits, constatés : 87-2a ne dit plus
  « le fichier d'epic dit 85-4 » (son Change Log, l. 862, l'a retiré), et les notes de 87-1b disent « porté par 87-1a,
  87-2a et 87-2b » ; la note « en CHF » de 87-1a reste (H-1 de la P2).
  **AC-10.** Table RBAC des Dev Notes remplie. Epic 85 : `vat_payable_account_for_write` — une occurrence,
  doc-comment historique de `company_invoice_settings.rs:905` (« l'accesseur … que la Story 85-1 a supprimé ») : hors
  des fichiers de C-6b-1, **signalé au coordinateur**, non corrigé ; noms d'epic dans les identifiants : deux noms de
  tests (`absences_admises_epic_37_sont_gardees`, `les_ecarts_aux_references_sont_ceux_de_l_epic_85`), hors epic 87.
  Compteurs : migrations 113, lignes du tableau 113, en-tête et `Total` 113, partitions 14 + 99 + 0 ; `sitesTotal`, parité
  et lint : par `front.sh` (Debug Log).
- 2026-12-25 — **Revue de code P1** (`87-6b-review-p1.md`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW ; remédiation, fusion de
  `fe5fab5dc` (87-6c) et **T4**. M-1 : la note de version dit `method_not_served` hors méthode effective. L-1 : limite (g),
  `facturation.tex` et `factures-fournisseurs-et-paiements.tex` disent l'avertissement au dé-rapprochement et au paiement
  fournisseur annulé, ce que 87-6c rend vrai. L-2 : les acquisitions citées, quatre locales et repli. L-3 : « ou antérieur à
  un exercice clos » et « ou si Kesh refuse ce geste », côté client et, même symptôme, côté fournisseur. L-4 : « premier
  côté qui a une entrée de reste, même nulle ». L-5 : laissé à la jonction 86×87.
  **Doc-comment** de `company_invoice_settings.rs` : l'accesseur supprimé n'est plus cité (cinquième fichier de C-6b-1, à la
  demande du coordinateur), ni dans le commentaire de `group-settlement.ts`. Les cinq fichiers de `kesh-core` et `kesh-db`
  sont identiques à `fe5fab5dc` une fois les commentaires retirés.
  **Tables des réglages TVA** : cause dans l'Epic 87 (colonne *Mode* à largeur réservée, *Autorisation*, bouton
  *Transition*). Largeurs réservées au français seul, colonnes serrées de 12 à 8 px ; à la table de la transition, vue en
  corrigeant (23 px de trop en allemand), « Base déclarée » se coupe à une espace.
  **T4** : `docs/api-external.md` (`warnings` des deux annulations, `details.side`, total du groupe, deux entrées `sale` puis
  `purchase` d'une acquisition, C-6c-8), manuel, notes de version, « modulo » en italien. Conflits de la fusion : texte de
  87-6b gardé, clés de côté de 87-6c ajoutées.
  **Signalé, non corrigé** : en allemand, le même bloc s'intitule « Übergangskonten » aux réglages et « Aufgeschobene
  Konten » à la concordance, alors que « Übergang » y désigne la transition. Une passe ciblée est due.
- 2026-12-25 — **Revue de code P2 ciblée** (`02eae0e40..3b8f0480a`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, tous corrigés.
  L-1 : une acquisition ne rend que `sale` quand l'impôt préalable déductible est nul (filtre `*tax > Decimal::ZERO`,
  `vat_mode_transitions.rs:1799`) — API, manuel (deux chapitres), notes de version. L-2 : phrase de la limite (g) coupée.
  L-3 : en italien, « acquisti soggetti all'imposta sull'acquisto ». L-4 (terme tranché par le coordinateur) : en
  allemand, « Aufgeschobene Konten » aux réglages comme à la concordance ; aucun repli ni manuel ne citait l'ancien terme.
  Contrôles ciblés : Vitest (`shared`, `vat-settings`, `vat-form`) et `lint-i18n-ownership` verts, nextest
  `textes_coherents` et `kesh-i18n` verts, 122 passés ; tables dans leur cadre en allemand, capture à l'appui ; PDF français
  régénérés hors du worktree et relus. Un premier lancement de Vitest, rouge, partait du mauvais dossier ; rejoué vert.
- 2026-12-25 — **Fin d'epic** (coordinateur) : la story est fusionnée dans l'epic, dont la revue du code d'intégration de 87-6b et 87-6c rend 0/0/0/4. Le gate de fin d'epic est vert au commit `5b6153266` (journaux `e87epic/fin-*`) :
  - nextest : 10224 passés, 41 ignorés ;
  - XSD eCH-0217 : 3/3 ;
  - gate-ci : 10246 passés, 0 échec, 45 ignorés ;
  - front : vert, Vitest 11255 (629 fichiers) ;
  - E2E complet fr_CH : 901 passés, 28 ignorés, 9 échecs. Ce sont les sept de la KF-029 et deux de pollution d'état, `supplier-invoice-vat-codes.spec.ts:323` et `vat-assistant.spec.ts:373`, verts au rejeu isolé (17/17).
  Revue d'intégration : L-1, L-3 et L-4 corrigés au commit de documentation de fin d'epic ; L-2 (test « `sale` seul » d'une acquisition à part déductible nulle) écrit à la jonction 86×87. Statut `done`.
