# Prompt de la passe de validation P1 — fiche 77-10b (comptes PayPal, Stripe et Wise)

Passe **complète**, **modèle Opus**, **contexte frais** : première passe pour cette fiche, jamais ciblée. Son inventaire vient de la 77-10 (déjà validée en trois passes avant la scission) : **ne le tiens pas pour acquis**, 33 lignes sur 62 sont encore « à relever ».

## Mission

Valide, comme un relecteur adversarial, `_bmad-output/implementation-artifacts/77-10b-prestataires-paiement.md` et `77-10b-inventaire-regles.md` (branche `story/77-10-import-bancaire`). Elles préparent la réécriture en langage clair des comptes PayPal, Stripe et Wise,
chapitre neuf `comptes-prestataires.tex` que crée la 77-10a (`77-10a-import-bancaire.md`) ; avant cela le texte vit aux lignes 421-502 et 544-672 de `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex`. **Rien ne se réécrit** : aucun fichier de production, aucun chapitre, aucun PDF.
Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, les deux fiches, les deux inventaires, le chapitre actuel.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Chaque ligne R201-R229, R301-R315, R401-R418 : ouvre le fichier et la ligne cités, juge la classe et le sort ; **relève les 33 lignes « (à relever) »** ou conclus qu'elles sont fausses. Sources : `crates/kesh-api/src/routes/{wise,wise_imports,paypal,paypal_imports,paypal_downloads,stripe,stripe_imports,stripe_downloads,provider_accept,provider_imports,bank_accounts}.rs`,
   `crates/kesh-api/src/{provider_download.rs,paypal_api/,stripe/}`, `crates/kesh-import/src/{paypal,stripe,wise}.rs`, `crates/kesh-reconciliation/src/{wise,provider_review}.rs`, le catalogue `messages.ftl`. Recompte : 62 = 29 + 15 + 18 ; 61 vraies, 1 doublon.
2. **Le chapitre contre le code, phrase par phrase.** Reprends au moins : le seuil de cinq jours (Wise), les trois ans, trente jours et six essais (PayPal), les trente ans (Stripe), les 500 par lot, les 64 entrées d'un zip, l'option des frais séparés (Wise), l'ordre des dates (PayPal), les colonnes exigées (Stripe), les refus d'un compte de prestataire à l'import, à la saisie et à la réconciliation générique,
   le compte de versement Stripe (cinq règles), le cours mensuel retenu exigé. Une règle que le chapitre écrit autrement que le code est un finding.
3. **Règles omises et promesses.** Cherche au code les règles visibles que ni le chapitre ni l'inventaire n'écrivent (messages `wise-*`, `paypal-*`, `stripe-*`, droits des pages, bornes) ; rejoue P1 à P5 de la fiche ; cherche « pas encore », « bientôt », « prévu », versions, issues, jargon, noms de tiers. P3 (`FEE-TRANSFER` faux, #1665) : prouve-le (`gh issue view 1665`, lecture seule).
4. **Plan.** Quinze sections, un concept chacune ; tableaux « motif, cause, remède » ; les étiquettes (six) ; la place de `\keshfintroisparties` après W3 ; la dépendance à la 77-10a (chapitre neuf, `chapitres.txt`, G29) : la fiche ne fait-elle rien que la 77-10a fait déjà ? Une tâche a-t-elle un cycle ?
5. **Recoupements.** Tableau complet et juste ? Relis `annexes.tex`, `exercices-comptables.tex`, `reconciliation-bancaire.tex`, `comptabilite-multi-devises.tex` ; `sprint-status.yaml` pour les fiches 77-7, 77-8, 77-11 et les Epics 94 à 98 ; issues #1888 et 96-2.
6. **Gardes.** `crates/kesh-api/tests/textes_coherents.rs` : **G2, G4/G5/G20, G19, G25, G26, G29**. Le plan, les étiquettes et les noms de services les respectent-ils ? Ne lance pas `cargo`.
7. **Mutations.** Chacune des six essais de la fiche rougit-elle la garde annoncée ? Lis la garde, ne l'exécute pas.
8. **Manuel, PDF compris.** `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` **aplati avant de greper** : les chapitres qui parlent de PayPal, Stripe ou Wise disent-ils autre chose que la fiche ?
9. **AC, tâches, décomptes.** Chaque AC se vérifie-t-il par une commande ? Recompte depuis la source (62, 267 phrases, 129 au-dessus du seuil, 3 mentions de version, trois « encaissement », quinze sections, 33 « à relever »).
10. **Questions.** La fiche tranche-t-elle seule une décision de Guy ? Un cas rare est-il codé au lieu d'être écrit ?

## Interdits

Aucun `.tex`, code, PDF ou catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit (`scripts/langage-clair.py` en lecture seule est permis) ; aucune écriture sur GitHub (`gh issue create`, `comment`, `close`, `edit`, `label`) ; pas de sous-agent ;
aucun `git push`, `git merge` ; rien lu dans `~/kesh/` ; aucune donnée réelle dans ton rapport ; aucun fichier écrit hors de ce rapport.

## Rendu

Findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec fichier et ligne de la fiche, preuve citée, correction proposée ; **compte C/H/M/L** ; **liste des axes exercés et non exercés** (sans elle, « 0 finding » ne compte pas). Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF`.
