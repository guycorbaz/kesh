# Story 121-5 : multi-devises, écrans

Status: review

*Fiche du 2026-12-28. Code lu à `2e3df367f`. Douze issues P3 et P4. Écrans et textes seulement : ni migration, ni route, ni code d'erreur, ni règle comptable.*

## Issues

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #1314 | corrigée | l'écriture ou la conversion abandonnée pendant l'attente d'un cours le dit (avis et message au pied) | `JournalEntryForm.fx.test.ts`, `ConversionAssistant.test.ts` (AC-9 b) |
| #1315 | corrigée | le refus d'un solde de départ s'efface quand on corrige sa ligne | `opening-balances-page.test.ts` |
| #1317 | corrigée | quitter une écriture modifiée demande confirmation, par la garde partagée `guardUnsavedChanges` | `JournalEntryForm.unsaved.test.ts` |
| #1306 | corrigée | la ligne en devise du grand livre se place par une constante nommée ; aucun changement à l'écran | `GeneralLedgerView.test.ts` |
| #1485 | corrigée | la liste des comptes d'une règle dit la devise du compte | `RuleFormModal.test.ts` |
| #1318 | corrigée | la page Conversion renvoie le rôle Consultation aux écritures | `conversion-page-guard.test.ts` |
| #1312 | corrigée | un refus de cours offre *Récupérer le mois*, *Reprendre le cours attendu*, *Garder mon cours* ; aucun n'envoie seul, car la différence de change peut bouger | `ConversionAssistant.test.ts` |
| #1930 | corrigée | dialogue de correction, condition et cinq clés retirés | tests du dialogue retirés, `textes_coherents.rs` |
| #1286 | corrigée | « AFC corrigé : 0.8850 » sur une ligne, la date sur la suivante | `ExchangeRatesScreen.test.ts` |
| #1316 | corrigée | « Cours, ligne 2 (numéro et nom du compte) » ; soldes de départ, cours de change et colonnes de la conversion de même | les quatre fichiers de ces écrans |
| #1320 | corrigée | en société mono-devise, le message dit que le multi-devises n'est pas activé ; cas écrit au guide de l'API | `fx-support.test.ts` |
| #1324 | corrigée | tests manquants : date changée juste avant l'envoi, ligne retirée, cours d'une ligne relue, rang d'un frais refusé, liste des comptes en échec | `JournalEntryForm.fx.test.ts`, `ConversionAssistant.test.ts`, `conversion-page.test.ts` |

## Essais joués

- Rouge : production du départ remise sous les tests neufs, 23 échecs attendus sur 249 ; les trois tests de #1317 rouges sans la garde ; quatre mutations pour #1324, 5 échecs sur 41. #1306 et l'erreur de chargement de la page Conversion (#1324) couvrent un comportement déjà juste : non vus rouges.
- Vert : 761 sur 761 (27 fichiers : ceux touchés et les gardes i18n) à `52e95964f` ; les soldes de départ rejoués après la correction d'un type de test. Un commentaire seul a changé depuis (`afdd09870`).
- `npm run check`, `npm run lint-i18n-ownership` : 0 erreur ; la première passe en rendait une, un type dans un test de #1315, corrigée.
- Rust : `textes_coherents` : 81 sur 82 à `52e95964f` ; le rouge, un numéro de compte cité dans un commentaire, corrigé, ce test rejoué seul est vert.
- E2E et captures : non joués par lot ; ils se jouent sur la réunion des lots.

## Relecture P1

Trois MEDIUM et six LOW, tous confirmés au code et corrigés.

- **M1** : SvelteKit garde le composant quand la navigation reste sur la même route. Le défaut touchait toutes les pages qui emploient la garde ; il est corrigé dans la garde partagée. *Quitter sans enregistrer* remonte la page, puis rejoue la navigation. Sur la page des écritures, Ctrl+N pendant une saisie passe par `?new=1`, retiré aussitôt de l'adresse.
- **M2** : *Valider* pendant *Récupérer le mois* : un seul envoi, aucun message d'abandon.
- **M3** : formulaire ou assistant Conversion quitté pendant l'attente d'un cours : rien ne part. Dialogue ouvert, l'envoi attend le choix.
- **L1** : requête partie ou réponse perdue, le dialogue reprend la phrase de l'issue inconnue et le bouton dit *Quitter la page*. Une saisie enregistrée entre-temps ferme le dialogue.
- **L2** : Ctrl+S sans effet sous le dialogue.
- **L3** : une ligne vide ne compte plus ; l'Assistant TVA non inséré et un CHF sans cours comptent.
- **L4**, **L5** : le message d'abandon ne revient plus ; « Aucun cours n'est disponible » ne vise que la devise et la date demandées.
- **L6** : figure notée ci-dessous.

Essais au commit `4d4bc39e1`, essais ciblés seulement :

- Les fichiers de test de la relecture : 310 sur 310.
- Preuve rouge : le code de `2a181baf7` sous les mêmes tests rend 17 échecs sur 212, au moins un par défaut. Celui de « l'envoi attend le choix » (M3) rougit parce que la fonction manque, non sur un comportement.
- Les suites des pages qui emploient la garde et de la saisie : 2172 sur 2172 (93 fichiers).
- `npm run check` : 0 erreur, 32 avertissements ; `lint-i18n-ownership` vert ; `textes_coherents` 82 sur 82 ; `kesh-i18n` 46 sur 46.
- Aucun E2E ni capture : à jouer sur la réunion (« 4 bis » de `fx-entries`, `journal-entries`, `mode-expert`, `account-links-k9`).

## À jouer sur la réunion des lots

- `fx-entries.spec.ts` : test « 4 bis » neuf (#1317, #1316) ; il couvre aussi le menu *Écritures* et Ctrl+N pendant une saisie.
- `exchange-rates.spec.ts` : mention sur une ligne et date dessous (#1286).
- Captures : saisie en devise (message au pied, dialogue de sortie) ; Conversion (refus de cours et ses boutons, conversion abandonnée) ; Cours de change (case corrigée) ; règle d'affectation (liste des comptes) ; grand livre d'un compte en devise ; dialogue de sortie pendant une issue inconnue.
- Figure du manuel à refaire : `docs/manual/fr/screenshots/md-afc-corrige.png` montre l'ancienne mention sur trois lignes (#1286).

## Après la reprise de la 0.32.0

Relecture des interactions avec l'Epic 120 et les epics 41, 86, 87 et 115 (0/0/1/2) :

- **M1, corrigée** : la garde de #1317 ne relevait pas l'activité d'une ligne d'exportation, ajoutée par la 86-3b. Cette seule modification se perdait à la sortie de la page, sans dialogue. Test « en modification, l'activité seule changée retient la sortie de la page » (`JournalEntryForm.vat.test.ts`), rouge sans la correction, vert avec.
- Les deux LOW portent sur les commentaires des verrous (121-2), corrigés.

## Limites

- L'assistant Conversion n'a pas de garde de saisie non enregistrée : hors de #1317.
- *Annuler* du formulaire d'écriture perd la saisie sans demander, comme avant ; le manuel le dit.

## Notes de version

- Une écriture ou une conversion que Kesh n'enregistre pas, parce qu'un cours a changé entre-temps, le dit.
- Quitter une écriture en cours de saisie demande confirmation. Le menu *Écritures* rend alors la liste, et Ctrl+N un formulaire vierge.
- *Quitter sans enregistrer* vers la page où l'on est déjà (Paramètres, Comptes bancaires, Exercices, Facturation) oublie vraiment la saisie.
- L'assistant Conversion propose quoi faire quand un cours est refusé, et n'est plus ouvert au rôle Consultation.
- Le refus d'un solde de départ s'efface quand vous corrigez sa ligne.
- La mention d'un cours corrigé par l'AFC tient sur une ligne.
- Les règles d'affectation montrent la devise des comptes.
- Les champs « Cours » et « CHF » ont un nom distinct pour les lecteurs d'écran.
