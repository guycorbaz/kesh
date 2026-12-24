# Story 77-1a — inventaire des règles du chapitre de la facturation (F6, AC7)

Annexe du Dev Agent Record de `77-1a-guide-gabarit-glossaire-pilote.md`. Chaque règle visible du chapitre
réécrit porte son identifiant en commentaire (`% R###`) à sa ligne d'arrivée, dans la partie « Règles et
limites » de sa section. Les sites du code sont lus à la base de la branche (`34e48cb25`), par quatre relevés
en lecture seule (un par tranche du texte de départ : 1722-1784, 1785-1904, 1906-2098, 2100-2349), puis
contrôlés au besoin.

**Abréviations.** INV `crates/kesh-db/src/repositories/invoices.rs` · RINV `crates/kesh-api/src/routes/invoices.rs`
· IF `frontend/src/lib/components/invoices/InvoiceForm.svelte` · PG `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
· FTL `crates/kesh-i18n/locales/fr-CH/messages.ftl` · QR `crates/kesh-qrbill/src/pdf.rs` · VAL `crates/kesh-qrbill/src/validation.rs`
· TXT `crates/kesh-qrbill/src/texte.rs` · PDFS `crates/kesh-api/src/routes/invoice_pdf_service.rs`
· ISS `crates/kesh-api/src/routes/issued_invoice_pdf.rs` · IE `crates/kesh-api/src/routes/invoice_email.rs`
· CIS `crates/kesh-db/src/repositories/company_invoice_settings.rs` · RCIS `crates/kesh-api/src/routes/company_invoice_settings.rs`
· SET `frontend/src/routes/(app)/settings/invoicing/+page.svelte` · BAL `frontend/src/lib/features/journal-entries/balance.ts`
· UP `frontend/src/lib/features/invoices/unit-price.ts` · AI `crates/kesh-api/src/address_input.rs` · COMP `crates/kesh-api/src/routes/companies.rs`
· CT `crates/kesh-api/src/routes/contacts.rs` · CTDB `crates/kesh-db/src/repositories/contacts.rs` · TEXT `crates/kesh-core/src/text.rs`
· IFMT `crates/kesh-core/src/invoice_format.rs` · ISW `crates/kesh-db/src/repositories/invoice_settlements_write.rs`
· IS `crates/kesh-db/src/repositories/invoice_settlements.rs` · SCAN `crates/kesh-db/src/repositories/settlement_cancellation.rs`
· CN `crates/kesh-db/src/repositories/credit_notes.rs` · LET `crates/kesh-db/src/repositories/letterings.rs`
· JE `crates/kesh-db/src/repositories/journal_entries.rs` · LIB `crates/kesh-api/src/lib.rs` · DR `crates/kesh-api/src/routes/dunning_reminders.rs`
· REC `crates/kesh-db/src/repositories/reconciliation.rs` · ERR `crates/kesh-api/src/errors.rs`.

« Avant » donne la ligne du texte de départ (`34e48cb25`) ; « ajoutée » marque une règle du code que le texte
omettait (règle du Project Lead du 2026-12-01).

## Sections d'arrivée

| § | Section | Règles |
|---|---|---|
| 1 | La facture et ses états | R001-R010, R416 |
| 2 | Créer une facture | R011-R021, R417-R420 |
| 3 | Les lignes de facture | R022-R028 |
| 4 | L'ordre des lignes | R029-R035 |
| 5 | Le prix et le taux de TVA d'une ligne | R036-R045 |
| 6 | Le compte de produit d'une ligne | R046-R052 |
| 7 | Une facture tient sur une page | R053-R059 |
| 8 | Valider une facture | R060-R075 |
| 9 | Le total arrondi à 5 centimes | R076-R082 |
| 10 | Le montant minimum d'une facture | R083-R090 |
| 11 | Vos coordonnées sur la facture (`sec:coordonnees-emetteur`) | R091-R101 |
| 12 | Corriger l'adresse et le nom de votre entreprise | R102-R122 |
| 13 | Une modification de la société faite entre-temps | R123-R130 |
| 14 | Le numéro de client (`sec:numero-client`) | R131-R142 |
| 15 | La numérotation des factures et des avoirs | R143-R161 |
| 16 | Le PDF et sa QR-facture | R162-R168 |
| 17 | Les caractères admis par la QR-facture | R169-R179 |
| 18 | Ce que le PDF imprime | R180-R188 |
| 19 | La section de paiement | R189-R205 |
| 20 | Le PDF figé (`sec:pdf-fige`) | R206-R226 |
| 21 | Envoyer une facture par e-mail (`sec:envoi-email`) | R227-R243 |
| 22 | Les modèles d'e-mail | R244-R253, R456-R458 |
| 23 | La langue et la civilité du contact | R254-R257 |
| 24 | L'échéancier | R258-R264 |
| 25 | Enregistrer un règlement (`sec:reglement-client`) | R265-R283, R421, R423-R425 |
| 26 | Un règlement refusé ou incertain | R284-R290 |
| 27 | Solder le reste | R291-R304, R422 |
| 28 | Annuler un règlement ou un solde | R305-R320 |
| 29 | Le lettrage d'une facture soldée | R321-R333 |
| 30 | Rappeler les débiteurs (`sec:relances-user`) | R334-R346, R426-R429 |
| 31 | Ce que réclame un rappel | R347-R357, R360 (R358-R359 retirées à la fusion de l'Epic 67) |
| 32 | Suspendre les rappels d'une facture | R361-R364 |
| 33 | L'historique des rappels (`sec:historique-rappels`) | R365-R367, R430-R434 |
| 33a | Les frais de rappel dans les livres (`sec:frais-de-rappel`) | R435-R446 |
| 34 | L'avoir (`sec:avoirs`) | R368-R382, R391 |
| 35 | Un avoir refusé pour un compte archivé (`sec:avoir-compte-archive`, revue P1, M11) | R383-R390 |
| 36 | Supprimer un brouillon | R392-R397 |
| 37 | Dévalider une facture (`sec:suppression-facture`) | R398-R415 |

## Règles gardées ou ajoutées (421)

| R | Règle | Avant | Site dans le code |
|---|---|---|---|
| R001 | Brouillon absent des rapports | 1764 | pas d'écriture avant `validate_invoice` (INV ~2197) ; rapports TVA sur `status='validated'` (`vat_report.rs:135`) |
| R002 | Brouillon sans numéro, sauf dévalidé (garde et reprend le sien) | 1764 | INV:~1740, 2484-2486 |
| R003 | Écriture de validation 1100 / 3000 (+ 2200), avec les comptes par défaut (revue P2, L11) | 1765 | INV ~2530-2550 |
| R004 | Facture validée non modifiable (serveur) | 1765 | INV:1263-1268 |
| R005 | Colonne *Compte de produit* : compte ou tiret | 1765 | PG:1432-1440, 304-325 |
| R006 | « (défaut) » sur brouillon seul | 1765 | PG:314-319 ; FTL:3150 |
| R007 | Compte en lien vers le grand livre, exercice de la date | 1765 | PG:1432-1440 (`AccountLink at=date`) |
| R008 | Lignes surlignées ; brouillon sans surlignage | 1765 | PG:1433-1438 |
| R009 | Tiret sans lien | 1765 | PG:350-355 |
| R010 | Réglée en partie : reste validée ; payée à zéro | 1766-1769 | ISW:~397-410 (`paid_at`) |
| R011 | Client choisi dans la liste ; texte non choisi bloque | 1731 | IF:656 |
| R012 | Message « Choisissez le client dans la liste », texte gardé | 1731 | FTL:3148 ; IF:175, 207-212 |
| R013 | Champ vidé puis quitté réaffiche le client | 1731 | IF:931-938 (`keepDraftOnBlur`) |
| R014 | Filtres : texte non choisi abandonné | 1731 | `ContactPicker` des filtres de listes — **non relu au code dans cette story** (à vérifier en revue) |
| R015 | Client absent : créer dans le carnet ; contact archivé non proposé | 1731 | RINV ~678-692 (`ensure_contact_belongs_to_company`) — ajoutée (archivé) |
| R016 | Date de facture par défaut : le jour | 1732 | IF:192 |
| R017 | Échéance selon les conditions, modifiable | 1733 | IF:487-489 |
| R018 | Échéance antérieure refusée | ajoutée | IF:660 ; RINV `due_date_before_date_error` |
| R019 | Au moins une ligne, 200 au plus | ajoutée | RINV:62 (`MAX_LINES`) ; IF:635, 663 |
| R020 | QR-facture sur le compte principal | 1740 | PDFS:307 (`find_primary`) ; FTL:2040 |
| R021 | Numéro attribué à la validation | 1734 | INV:2486-2503 |
| R022 | Chaque bouton ajoute en fin de tableau | 1735 | IF ~490-545 (`lines.push`) ; FTL:678, 679, 4556 |
| R023 | Type de ligne fixe | 1735 | IF (aucun sélecteur de type) |
| R024 | Commentaire vide bloque, message nomme la ligne | 1735 | IF:683-690 ; FTL:4559 |
| R025 | Description de 1000 caractères au plus | ajoutée | RINV:58, 515-519 |
| R026 | Commentaire imprimé sur autant de lignes que son texte | 1735 | QR:926-937 |
| R027 | Commentaires seuls : brouillon oui, validation non (total nul) | 1735 | RINV:644-656 ; INV:2313-2316 ; FTL:411 |
| R028 | Quantité strictement positive | ajoutée | RINV:538-543 |
| R029 | ↑ ↓ à côté de la poubelle, sur chaque ligne | 1735 | IF:1046-1076 |
| R030 | ↑ grisé en tête, ↓ en fin | 1735 | IF:1048, 1062 |
| R031 | Focus suit ; position annoncée | 1735 | IF:583-592, 1084-1091 |
| R032 | Déplacement efface l'erreur | 1735 | IF:580 |
| R033 | Ordre gardé à l'enregistrement ; celui du PDF et de l'avoir | 1735 | INV:456, ~552-560 ; CN:106 |
| R034 | Ordre sans effet sur total, TVA, écriture | 1735 | INV `compute_total` |
| R035 | Validée : pas de boutons, serveur refuse | 1735 | IF (`verrouille`) ; INV:1263-1268 |
| R036 | Prix : point ou virgule, 4 décimales, apostrophe | 1735 | UP:25-28 ; BAL:90 |
| R037 | Exposant, `.5`, `5.`, signe non lus | 1735 | BAL:90, 113 |
| R038 | `1.250` ambigu | 1735 | BAL:119 ; FTL:3145 |
| R039 | Prix ambigu ou illisible bloque, nomme la ligne | 1735 | IF:695-696 ; FTL:3145-3146 |
| R040 | Prix ambigu au plus court rouvert sur 4 décimales | 1735 | UP ~47-49 |
| R041 | Autre prix au plus court, 2 décimales au moins | 1735 | UP ~47-49 (`readableUnambiguousAmount(raw, 2)`) |
| R042 | Quantité hors de cette lecture | 1735 | IF:697-704 |
| R043 | Taux désactivé affiché « (désactivé) » | 1735 | IF:1148-1154 ; FTL:3143 |
| R044 | Taux actifs seulement, message nomme la ligne | 1735 | IF:709-721 ; FTL:3144 ; `routes/vat.rs:79-110` |
| R045 | *Taux de TVA* : pas de réactivation à l'écran | 1735 | `settings/vat-rates/+page.svelte:310-323` |
| R046 | Ligne du catalogue : copie du compte de l'article | 1736 | IF:521-540 |
| R047 | Copie unique | 1736 | IF:521-540 |
| R048 | Champ vidé : défaut de la société | 1736 | IF:1189 |
| R049 | Champ vide : « (défaut société) » (le texte disait « entre parenthèses », reformulé) | 1736 | IF:307-327 ; FTL:3142 |
| R050 | Lignes sans compte regroupées sur le défaut | 1757 | INV ~2415-2445, 2530-2550 |
| R051 | Compte modifiable en brouillon, figé à la validation | 1736 | INV:1263-1268, ~2415-2445 |
| R052 | TVA due passée si une ligne porte un taux | 1757 | INV ~2540 |
| R053 | Huit lignes au plus sans récapitulatif | 1735 | QR:896-952 ; PDFS:93-94 |
| R054 | Récapitulatif réduit la place | 1735 | QR:918-922 |
| R055 | Arrondi seul fait paraître le récapitulatif | 1735 | QR:2152-2175 |
| R056 | Ligne chiffrée = 1 ; commentaire = son texte | 1735 | QR:930-936 |
| R057 | Contrôle à la validation, lignes demandées et offertes | 1735 | RINV:979-992 ; PDFS:140-161 ; FTL:4553 |
| R058 | Refus sans numéro ni écriture | 1735 | RINV:979-992 |
| R059 | Limite : rappel d'une facture pleine peut être refusé | 1735 | QR:972-977 |
| R060 | Validation : Comptable et Administrateur | ajoutée | LIB:858-871 |
| R061 | Créance et produit par défaut désignés exigés | ajoutée | INV:2269-2275 |
| R062 | Total nul refusé | ajoutée | INV:2290-2293 |
| R063 | Compte de produit actif, imputable, de type produit | ajoutée | INV ~2362-2395 |
| R064 | Facture dont le compte analytique (porté par la facture, non par la ligne) est archivé : ne se valide pas (revue P1, M1) | ajoutée | INV:2244-2261 (`invoice_before.project_id`) |
| R065 | Compte désigné non imputable : refus, compte nommé | 1776 | CIS:1299-1301 ; FTL:371-375 |
| R066 | Compte désigné à sous-comptes non imputable ; création refusée | 1776 | ERR:5556 ; FTL:281-282 |
| R067 | Créance = actif ; TVA due = passif | 1778 | CIS:981-988 |
| R068 | Changé de type : refus, rien écrit, pas de numéro | 1778 | CIS:1290-1309 ; FTL:377 |
| R069 | Message : compte, réglage, type, type attendu | 1778 | FTL:376-383 |
| R070 | Exemple de message | 1778 | FTL:376, 378, 382-383 |
| R071 | TVA due contrôlée si la facture porte de la TVA | 1776 | INV ~2540 ; CIS:957 |
| R072 | Page des paramètres refuse, un champ à la fois | 1783 | RCIS:240-282 |
| R073 | Avoir hors de ces contrôles | 1783 | CN:655-668 |
| R074 | Comptes désignés : Administrateur seul | 1776 | LIB:344-352 |
| R075 | Rejeu automatique, échec après trois | 1849 | RINV:995 ; `crates/kesh-db/src/retry.rs:72` |
| R076 | Case cochée par défaut | 1772 | migration `20261001000001_invoice_rounding_5_centimes.sql:26` ; FTL:777 |
| R077 | Ligne « Arrondi » avec écart signé | 1772 | PG:1473-1482 ; FTL:832, 1031 ; QR:2152-2200 |
| R078 | QR-facture au montant arrondi | 1772 | PDFS:424, 510 |
| R079 | Brouillon : « Arrondi (estimé) » | 1772 | PG:1476-1486 ; FTL:1032 ; RINV:333-347 |
| R080 | Arrondi figé malgré un changement de réglage | 1772 | INV ~2425-2430 |
| R081 | Avoir reprend et annule l'arrondi | 1772 | CN:492-503 |
| R082 | Sans compte d'arrondi, total non rond non validable | 1772 | INV:2333-2345 ; FTL:394 |
| R469 | *(ajoutée par la 85-3)* TVA d'une facture nouvelle arrondie par taux ; facture plus ancienne par ligne, montants inchangés ; l'avoir suit sa facture | — | `kesh-core/src/accounting/pied.rs` (`pied`, `VatRounding::POUR_UNE_PIECE_NEUVE`) ; RINV `create_invoice` ; INV `INVOICE_TTC_SUBQUERY_SQL` |
| R083 | Seuil comparé au total arrondi | 1774 | INV:2300-2311 |
| R084 | Inférieur : refus, deux montants | 1774 | INV:2311-2319 ; FTL:399 |
| R085 | Égal accepté | 1774 | INV:2315 |
| R086 | Brouillon enregistrable | 1774 | INV:2311 (validation seule) |
| R087 | Seuil vide par défaut | 1774 | migration `20261001000002_invoice_minimum_amount.sql:14` |
| R088 | Avoirs hors seuil | 1774 | CN (aucune lecture de `minimum`) |
| R089 | Seuil : deux décimales, positif | 1774 + ajoutée | SET:80-91 ; RCIS:515-523 |
| R090 | `1.250` ambigu, message sous le champ, *Enregistrer* inactif ; seuil saisi avant la 0.19.1 à relire (repère conservé, revue P1, L2) | 1774 | SET:91, 822-827, 897-902 ; FTL:3 |
| R091 | Coordonnées : Administrateur | 1789 | LIB:520-546 |
| R092 | Champ facultatif, vide sans ligne | 1792 | QR:576-604 |
| R093 | E-mail imprimé et adresse de réponse | 1795 | PDFS ~574 ; IE:845 |
| R094 | E-mail 320, téléphone 50, site 255 | 1795 + ajoutée | COMP:148-152, 225-226 |
| R095 | Trop long refusé, jamais coupé, maximum dit | 1795, 1799 | COMP:253-270 |
| R096 | Avoirs : mêmes coordonnées | 1797 | `routes/credit_notes.rs:243, 255` |
| R097 | Coordonnées sur les PDF non figés | 1805 | ISS (`get_or_freeze`) |
| R098 | Coordonnée longue raccourcie « … » | 1808 | QR:322, 2264 |
| R099 | En-tête trop haut : document refusé | 1810 | QR:681-683 ; PDFS:651-656 |
| R100 | Adresse de destinataire longue en cause | 1810 | FTL:3194 |
| R101 | Message invite à supprimer une coordonnée | 1812 | FTL:3194 ; QR:594-603 |
| R102 | Adresse et nom : Administrateur | 1799, 1801 | LIB:520-546 |
| R103 | NPA et localité obligatoires ; invisible = vide | 1799 | AI:108-120 |
| R104 | Pays ISO connu | 1799 | AI:73-88 |
| R105 | Nom 70 | 1801 | COMP:515-540 |
| R106 | Rue 70 | 1799 | AI:14, 63 |
| R107 | Numéro, NPA 16 | 1799 | AI:15-16, 64-65 |
| R108 | Localité 35 | 1799 | AI:17, 66 |
| R109 | Trop long refusé, champ et nombre nommés | 1799 | AI:67-72 |
| R110 | Saisie gardée à l'écran | 1799 | `settings/+page.svelte` ~855-870 |
| R111 | Caractère refusé, champ et caractère nommés | 1799 | AI:127-150 |
| R112 | Message possiblement en français | 1799 | AI:134-146 ; COMP:515-540 |
| R113 | Nom vide refusé | 1801 | COMP:519-538 |
| R114 | Pays inconnu : avis, pas de QR-facture | 1799 | COMP:89-90 ; PDFS:1036-1043 ; FTL:3189 |
| R115 | Pays inconnu refusé même inchangé | 1799 | COMP:365-375 |
| R116 | Ancien texte d'adresse affiché, remplacé | 1799 | `settings/+page.svelte:838-841` |
| R117 | Ancien texte au journal d'audit | 1799 | COMP ~410-425 |
| R118 | PDF : d'autres données exigées, renvoi à `sec:pdf-qr-facture` (R166 ; revue P2, L7) | 1799 | PDFS:372-375 |
| R119 | Nom corrigé valable pour tous les documents | 1801 | PDFS `entete_de_la_societe` |
| R120 | PDF figé inchangé | 1801 | ISS:350-368 |
| R121 | Personne physique : prénom et nom inchangés | 1801 | COMP ~551-575 |
| R122 | IDE non modifiable ici | 1801 | COMP ~565 |
| R123 | Conflit : refus et relecture | 1803 | COMP:195, 330, 404, 579 ; `settings/+page.svelte:121-150` |
| R124 | « Enregistré entre-temps » | 1803 | FTL:3183 ; `CompanyConflictNotice.svelte:44-60` |
| R125 | « (vide) » | 1803 | FTL:3188 |
| R126 | Saisie gardée, avis de remplacement | 1803 | FTL:3185 |
| R127 | « Repris de l'enregistrement entre-temps » | 1803 | FTL:3184 |
| R128 | « Ces valeurs étaient déjà enregistrées. » | 1803 | FTL:3187 |
| R129 | Données rechargées sans écrasement | 1803 | `settings/+page.svelte:325-335` ; FTL:2974 |
| R130 | Bloc par bloc | 1803 | `settings/+page.svelte:177-197` |
| R131 | Aucun numéro généré ni format imposé | 1824 | CT:102-106 |
| R132 | Facultatif, sans ligne au PDF | 1824 | CT:315-324 ; QR ~456-462 |
| R133 | 50 caractères au plus | ajoutée | CTDB:459-483 |
| R134 | Sur factures et avoirs non figés | 1821 | PDFS:505 ; `routes/credit_notes.rs:268` |
| R135 | Unique parmi les actifs ; doublon refusé | 1828 | migration `20260814000001`:37-47 ; CTDB:566-590 ; FTL:571 |
| R136 | Casse indifférente | 1828 | TEXT:167-174 |
| R137 | Composition d'accent et invisibles ignorés | 1828 | TEXT:169-170 |
| R138 | Accent distingue | 1828 | TEXT:215 ; migration `20260814000001`:13-16 |
| R139 | Valeur gardée, blancs de bord retirés | 1828 | CTDB:238-251 ; CT:315-324 |
| R140 | Archivage libère le numéro ; l'ancien le garde | 1830 | migration `20260814000001`:44-47 ; CTDB:653 |
| R141 | *Inclure archivés* : deux contacts | 1830 | CTDB:158 ; FTL:558 |
| R142 | Numéro long raccourci, une vingtaine imprimée | 1834 | QR:345-361, 413-421 |
| R143 | `{YEAR}` = année de début de l'exercice | 1843 | INV:2470-2479 |
| R144 | `{FY}` = nom de l'exercice | 1843 | IFMT:9-12 |
| R145 | `{SEQ:NN}`, NN 1 à 10 | 1843 | IFMT:34, 147-156 |
| R146 | Caractères admis du texte | 1843 | IFMT:111-117 |
| R147 | Ni mois ni société | 1843 | IFMT:159 |
| R148 | Compteur obligatoire | 1844 | IFMT:185-190 ; CIS:373-383 |
| R149 | Ancien format sans compteur toléré, avertissement | 1844 | IFMT:200-205 ; SET:209-215, 489-492 |
| R150 | Format des avoirs, même règle | 1845 | SET:503 ; migration `20260627000001`:102 ; CIS:384-388 |
| R151 | Numéros attribués inchangés | 1845 | INV:2484 |
| R152 | Compteur à 1 par exercice | 1846 | INV:2489 ; `credit_note_number_sequences.rs:23` |
| R153 | Unicité dans la société ; Kesh n'impose que le compteur ; `{FY}`, ou `{YEAR}` si deux exercices ne commencent jamais la même année (revue P1, M3) | 1846 | migrations `20260417000001`:57, `20260627000001`:55 ; IFMT:185-190 |
| R154 | Numéro impossible : refus, rien consommé | 1847 | INV:2488-2503 ; FTL:387-388 |
| R155 | 64 octets, accolade, doublon | 1847 | IFMT:39-41 ; `kesh-db/src/errors.rs:1305, 2978-3010` |
| R156 | Poids en octets | 1847 | IFMT:39 ; FTL:389 |
| R157 | Code et message, avoir compris | 1847 | ERR:2632-2700 ; CN:615 |
| R158 | Administrateur corrige | 1847 | FTL:389-392 |
| R159 | Ordre, jamais réattribué (CO art. 957a) | 1848 | `credit_note_number_sequences.rs:59` |
| R160 | Trou après suppression d'un brouillon numéroté | 1848 | INV:1475-1490 |
| R161 | Compteur verrouillé, unicité en base | 1849 | INV:2124 (`FOR UPDATE`) ; migration `20260417000001`:57 |
| R162 | PDF dans la langue du client, sinon des documents | 1861 | IE:70-72 ; ISS:340-347 |
| R163 | PDF identique d'un téléchargement à l'autre | 1865 | ISS:35-39 |
| R164 | QR-IBAN et référence QRR | 1868 | PDFS:390-410 |
| R165 | Sinon IBAN sans référence | 1868 | PDFS:406 |
| R166 | Compte principal, adresses complètes exigés | 1799, 1871 | PDFS:372-375, 536-560 |
| R167 | Adresse incomplète : champ nommé | 1871 | PDFS:1017-1032 ; FTL:1077 |
| R168 | Pays hors ISO : partie et code | 1871 | PDFS:1036-1043 ; FTL:1096 |
| R169 | Ș ș Ț ț admis | 1871 | VAL:231 |
| R170 | Apostrophe et cadratin convertis au code QR | 1871 | TXT:27-37 |
| R171 | Espace insécable, trait d'union conditionnel, blancs de bord | 1871 | TXT:34-36 |
| R172 | Guillemets, demi-cadratin, points de suspension refusés | 1871 | VAL:226-237 |
| R173 | Exemple de message | 1871 | FTL:1069 |
| R174 | Nom d'entreprise : renvoi aux paramètres | 1871 | FTL:1060-1064 |
| R175 | Invisible échappé avec point de code | 1871 | PDFS ~740-745 |
| R176 | Nom et adresse du client et de l'entreprise | 1871 | VAL:296-340 |
| R177 | Numéro de facture contrôlé | 1871 | PDFS:429 ; FTL:1070 |
| R178 | Même refus à l'envoi, au rappel, à *Refiger le document* (revue P2, L3, L5) | 1871 | IE:1845 ; PDFS:442-450 ; ISS:238-260 |
| R179 | Lot : « Facture non imprimable en PDF » | 1871 | FTL:3095 |
| R180 | 125 lettres absentes de la police | 1873 | TXT:59, 230 |
| R181 | Repli au reçu et à la section de paiement | 1873 | TXT:48-56 ; QR:1311-1345 |
| R182 | Repli des noms et adresses au corps | 1873 | QR:535-549, 649-652 |
| R183 | Reste du corps sans repli | 1873 | QR:594, 2264 |
| R184 | Commentaire : repli et typographie gardée | 1873 | QR:1391-1428 |
| R185 | Commentaire : tout caractère hors WinAnsi retiré (« − », grec sauf µ, flèches, émojis, invisibles) ; tout autre blanc imprimé comme une espace (revue P1, L3) | 1873 | QR:1393-1430 (`texte_de_commentaire` : `is_whitespace` → espace, filtre `largeur_mm > 0`) ; TXT:58-61 |
| R186 | Espaces multiples réduits aux adresses ; le code QR les garde | 1873 | QR:1466-1480 (`split(' ').filter`) ; TXT:19-26 (`texte_code` ne rogne que les bords) |
| R187 | Apostrophe et cadratin droits au corps | 1873 | QR:535-549 |
| R188 | Limite : aucun réglage ne rend les lettres absentes de la police (état présent ; revue P2, L6) | 1873 | TXT:16 |
| R189 | Nom, rue et numéro, NPA et localité imprimés | 1877 | QR:1319-1345 |
| R190 | Pays avant le NPA hors de Suisse | 1877 | QR:1323-1328 |
| R191 | Ligne vide non imprimée, coupe entre mots | 1877 | QR:1319, 1343, 1446-1466 |
| R192 | Référence au reçu | 1877 | QR:1572 |
| R193 | Largeur mesurée | 1879 | QR:1427-1437 |
| R194 | *Payable par* dans la section d'information | 1879 | QR:1566-1600 |
| R195 | Montant à même hauteur | 1879 | QR:1255 |
| R196 | Espace libre de 5 mm | 1879 | QR:1218, 1237-1242 |
| R197 | Message coupé, raccourci, entier au code | 1873 | QR:1440-1460, 1643-1646 |
| R198 | Reçu : rue et numéro retirés ensemble | 1881 | QR:1509-1513 |
| R199 | Puis nom et localité seuls | 1881 | QR:1546-1550 |
| R200 | Section de paiement : une ligne chacun | 1881 | QR:1557-1560 |
| R201 | Code QR complet ; seul un code trop dense échoue | 1881 | QR:178-185 ; TXT (`texte_code`) |
| R202 | Deux lignes pointillées | 1883 | QR:1028-1120 |
| R203 | Ciseaux | 1883 | QR:1107, 1120 |
| R204 | Point de dépôt à droite, 5 mm | 1883 | QR:44, 1847-1849 |
| R205 | PDF figé : mise en page d'émission ; sinon actuelle | 1885 | ISS:350-368 ; PDFS:442 |
| R206 | Langue du client quand le PDF a été figé | 1889 | ISS:151 |
| R207 | Modifications sans effet sur une facture figée | 1892 | ISS:350-368 |
| R208 | Premier téléchargement fige, quel qu'en soit l'auteur | 1893 | LIB:1347-1349 ; ISS (`PdfContext`) |
| R209 | PDF figé inscrit au journal d'audit | 1893 | INV:2960-2972 |
| R210 | Annulée : PDF gardé, sans mention | 1894 | ISS (`Usage::Download`) ; QR (aucune mention) |
| R211 | Annulée jamais figée : pas de PDF | 1894 | ISS:101-106 |
| R212 | Validée sans PDF figé : figée au prochain téléchargement | 1895 | ISS:95-110 |
| R213 | *Document figé le* postérieur à *Envoyée le* : PDF pas forcément celui reçu (critère visible, revue P1, L1) | 1894-1895 | ISS:95-110 |
| R214 | Restauration antérieure au PDF figé : nouveau document | 1896 | ISS:325 |
| R215 | Ancien fichier et empreinte gardés | 1896 | INV ~1773-1779 |
| R216 | Dévalidation détache ; après la revalidation, le prochain téléchargement ou envoi fige | 1897 | INV:1784 |
| R217 | Rappels non figés | 1898 | IE:594 ; PDFS:442 |
| R218 | Rapports ne figent pas ; « PDF pas encore émis » | 1899 | `reports/entry-documents.ts:1-52` ; FTL:4701 |
| R219 | État à l'ouverture de la visionneuse | 1899 | `EntryDocumentsViewer.svelte:39` |
| R220 | Fichier disparu : refus, fichier nommé | 1903 | ERR:3292-3317 |
| R221 | Causes : dump, sauvegarde d'avant la version 0.15.0 | 1903 | `admin_backup/export.rs:25` (repère de version conservé, F7) |
| R222 | Jamais régénéré d'office | 1903 | ISS:21-26, 380-384 |
| R223 | *Refiger le document* : Administrateur, après refus | 1903 | PG:1060 ; LIB:574-582 |
| R224 | Document refigé : données du jour | 1903 | ISS:238-300 ; FTL:2930 |
| R225 | Deux empreintes au journal | 1903 | INV:3035-3045 |
| R226 | Annulée non refigeable | 1903 | ISS:252-254 |
| R227 | Envoi : Comptable et Administrateur | ajoutée | LIB:945-952 ; PG:1144 |
| R228 | Bouton sur validée ; annulée non envoyable | 1910 + ajoutée | PG:1115 ; IE:808 ; ISS:101 |
| R229 | Destinataire verrouillé | 1914 | IE:76 ; `SendEmailDialog.svelte:79-83` |
| R230 | Contact sans e-mail ou archivé : pas d'envoi | ajoutée | IE:99, 813 ; `SendEmailDialog.svelte:79-96` |
| R231 | Objet et message dans la langue du client | 1918 | IE:70, 299 |
| R232 | Ce qui est vu part ; vide refusé | 1922 + ajoutée | IE:814-818 |
| R233 | Pièce jointe = PDF figé | 1924 | IE:836, 846-850 |
| R234 | Premier envoi fige même en échec | 1926 | IE:821-836 |
| R235 | Langue changée : message nouveau, pièce jointe ancienne | 1928 | IE:825-826 ; ISS:338-346 |
| R236 | *Envoyée le*, date et adresse | 1932 | PG:1383-1390 ; FTL:2926 ; INV:2843 |
| R237 | *Renvoyer par e-mail*, chaque renvoi audité | 1933 | PG:1153-1155 ; INV:2843, 2868-2878 |
| R238 | « Envoyée » = remis au serveur, rebond invisible | 1937 | IE:854-860 |
| R239 | Échec immédiat : non marquée, réessai | 1940 | IE:854 ; FTL:2813 |
| R240 | Limite du nombre d'envois | ajoutée | IE:776-785 |
| R241 | Bouton grisé sans SMTP | 1945 | PG:1145, 1163-1181 ; IE:792 ; FTL:4842 |
| R242 | Adresse de réponse = e-mail de la société | 1983 | IE:845 ; FTL:2970 |
| R243 | Adresse de réponse : Administrateur | 1983 | LIB:519-522 |
| R244 | Modèles : Administrateur | 1956 | LIB:507-515 |
| R245 | Modèle par défaut par langue | 1969 | `kesh-db/.../email_templates.rs:80, 126-128` |
| R246 | Variable inconnue ou vide refusée | ajoutée | `routes/email_templates.rs:166-190` |
| R247 | Variables du modèle de facture | 1959 | `entities/email_template.rs:51-58` ; IE:209-225 |
| R248 | `{amount}` = total même en rappel | 1968 | IE:275 |
| R249 | `{reminderLevel}` | 1962 | `entities/email_template.rs:63-79` |
| R250 | `{reminderFee}` du seul niveau | 1963 | IE:277, 431-433 |
| R251 | `{totalDue}` = reste + frais cumulés | 1964 | IE:352-354 |
| R252 | `{daysOverdue}` | 1965 | IE:230 |
| R253 | `{feeNotice}` vide sans frais | 1966 | IE:242-256 |
| R254 | Sans langue : langue des documents | 1977 | IE:70 |
| R255 | Langue du PDF figée au premier rendu | 1980 | ISS:338-346 |
| R256 | Civilité pour une Personne | 1981 | `contacts/+page.svelte:944, 969-977` |
| R257 | Entreprise : formule neutre | 1982 | IE:129 |
| R258 | En retard dès le lendemain, jour de Zurich | 1996 | RINV:353-360 ; `kesh-core/src/horloge.rs:10` |
| R259 | Total TTC et reste dû | 2001 | DD ~590-607 ; FTL:890-891 |
| R260 | « Partiellement payée » | 2002 | `invoice-helpers.ts:149-157` ; FTL:902 |
| R261 | Totaux = restes dus | 2003 | INV:1056-1086 |
| R262 | *Régler* pré-rempli au reste dû | 2003 | DD:624 ; `SettleInvoiceDialog.svelte:98` |
| R263 | Export CSV « Reste dû » | 2004 | FTL:1047 ; INV:1789 |
| R264 | Suspendue reste dans l'échéancier | 2007 | INV:199-205 |
| R265 | Règlement : Comptable et Administrateur | ajoutée | LIB (`comptable_routes`, 621-1245) |
| R266 | Montant lu comme une écriture | 2049 | BAL:90 ; `SettleInvoiceDialog.svelte:165` |
| R267 | Deux décimales, zéros de fin libres | 2051 | `SettleInvoiceDialog.svelte:199` ; RINV:1287-1292 |
| R268 | `10.000`, `1.250` ambigus | 2052 | `amount-ambiguity.ts:38-44` |
| R269 | Exposant, plus de 4 décimales non lus | 2054 | BAL:90 |
| R270 | Positif, pas de trop-perçu | 2046 + ajoutée | ISW:127-129, 318-322 |
| R271 | Partiel : validée ; payée à zéro | 2045 | ISW:323, 397-410 |
| R272 | Total à plus de deux décimales : reste au centime | 2057 | `SettleInvoiceDialog.svelte:98` ; IS:140 |
| R273 | 10.01 pour 10.0050 : solde, écart sur l'arrondi | 2059 | IS:179-188, 237-265 |
| R274 | Sans compte d'arrondi : refus ; acompte passe | 2061 | ISW:323-335 |
| R275 | Compte archivé ou clos non proposé, refusé | 2032-2034 | ISW:224-229 ; `bank_accounts.rs:244-252` |
| R276 | Annulation : compte bancaire archivé oui ; clos après réouverture (revue P1, M2) | 2033-2035 | ISW:1096-1101 |
| R277 | Carte de crédit, prestataire non proposés | ajoutée | ISW:230-235 ; `SettleInvoiceDialog.svelte:117-123` |
| R278 | Contrepartie ≠ compte débiteurs | 2035 | ISW:302-309 ; ERR:7665 |
| R279 | Non proposé si rôle de créances ; sinon refus | 2038 | `SettleInvoiceDialog.svelte:113-160` ; ISW:302 |
| R280 | Choisir un autre compte ou relier la banque | 2041 | FTL:926 |
| R281 | Compte d'arrondi : Administrateur | 2043 | ISW:336-344 ; FTL:38 |
| R282 | Compte interne actif, imputable, en francs | ajoutée | ISW:245-293 |
| R283 | Date dans un exercice ouvert | ajoutée | ISW:349-351 |
| R284 | Envoi sans relecture : rien écrit, dialogue fermé | 2011 | ISW:160-162 ; FTL:912, 914 |
| R285 | Acompte légitime refusé aussi, relancer | 2016 | ISW:160 |
| R286 | Réponse perdue : issue inconnue | 2019 | FTL:907 ; PG:1268-1283 |
| R287 | Clic après relecture : nouveau règlement | 2022 | ISW:160 |
| R288 | Indisponible tant que la relecture échoue ; *Relire* | 2023 | FTL:908-909 ; DD:112, 426-432 |
| R289 | Page rechargée : nouveau règlement | 2024 | ISW:160 |
| R290 | Délai dépassé : le serveur peut encore écrire | 2026 | `retry_on_deadlock` |
| R291 | Solde : Comptable et Administrateur | 2069 | PG:104-106 ; LIB:900-903 |
| R292 | Montant = reste dû exact, 4 décimales | 2071 | RINV:1372-1377 ; `WriteOffDialog.svelte:146` |
| R293 | Payée ou non validée : pas de solde | ajoutée | ISW:601, 609 |
| R294 | Escompte et perte corrigent la TVA | 2072 | `invoice_settlement.rs:154-156` ; `kesh-core/src/accounting/vat.rs:184-209` |
| R295 | Frais et arrondi sans TVA | 2073 | `invoice_settlement.rs:154-156` |
| R296 | Compte de nature manquant signalé | 2074 | `WriteOffDialog.svelte:86-87, 179-195` |
| R297 | Reste d'arrondi sous 5 centimes | 2076 | ISW:508, 627 ; `write-off.ts:21, 47-49` |
| R298 | Fraction de centime au compte d'arrondi | 2077 | ISW ~680-715 |
| R299 | « Solde --- escompte accordé » ; *Déjà réglé* / *Soldé* | 2079 | FTL:948-949, 903 |
| R300 | Compte de nature, d'arrondi, de TVA = débiteurs : refus | 2081 | ISW:645-659, 706-738 |
| R301 | Administrateur désigne un autre compte | 2083 | FTL:38 |
| R302 | *(réécrite par la 85-1)* TVA de la vente introuvable : escompte et perte refusés ; le type de la TVA due n'est plus contrôlé | 2084 | RCIS/CIS:855-891 ; FTL:376-377 |
| R303 | Hors frais, arrondi, part de TVA nulle | 2091 | ISW ~654, 722-728 ; `vat.rs:194-199` |
| R304 | Client qui ne paiera pas : solde, non avoir | 2230 | CN:410-436 |
| R305 | Annulation : Comptable et Administrateur | 2101 | LIB:897 |
| R306 | Facture plus payée ; reste validée (« repasse validée » reformulé) | 2103 | ISW:1150, 1169-1171 |
| R307 | Geste au journal d'audit | 2105 | ISW:1211 ; FTL:3840 |
| R308 | Soldes de la période changent, pas la TVA | 2107 | FTL:944 |
| R309 | Rien dans l'exercice courant | 2106 | ISW:1263-1280 (`OriginDate`) |
| R310 | Escompte, perte : correction de TVA dans la période du solde | 2096 | FTL:953 |
| R311 | Frais, arrondi : aucun décompte changé | 2097 | FTL:954 |
| R312 | Refus : créditée (repère de version retiré, revue P1, L1) | 2115 | ISW:943-946 ; FTL:946 |
| R313 | Refus : reste soldé | 2119 | ISW:951-954 ; FTL:947 |
| R314 | Refus : exercice clôturé | 2121 | SCAN:141 ; FTL:976 |
| R315 | Refus : lettrage figé | 2124 | SCAN:155 ; LET:604-609 ; FTL:977 |
| R316 | Refus : rapproché ; *Annuler le rapprochement* | 2131 | SCAN:192 ; `InvoiceSettlements.svelte:108-118` |
| R317 | Refus : compte comptable archivé, numéro indiqué (revue P1, M2) | 2134 | SCAN:202 ; FTL:979 |
| R318 | Refus : compte bancaire clos | ajoutée | ISW:1100 |
| R319 | Refus : période verrouillée, borne indiquée | 2135 | SCAN:233 ; FTL:982-983 |
| R320 | Remède du lettrage figé | 2126-2130 | FTL:977 ; ERR:970-976 |
| R321 | Facture soldée lettrée d'office | 2142 | LET:1734 ; ISW:446, 812 ; CN:861 |
| R322 | Fiche, échéancier, rappels le disent | 2147 | LET:1553-1633 |
| R323 | Partiel ne lettre rien | 2147 | LET `sync_document_in_tx` |
| R324 | Annulation délettre | 2147 | ISW:1127 |
| R325 | Règlement annulé lettré avec sa contre-passation | 2149 | LET:1845, 1939 |
| R326 | Lettrage si les lignes se soldent | 2161 | LET ~1724 |
| R327 | Avoir d'avant la version 0.13 sur un autre compte (repère conservé) ; facture à la fois créditée et réglée (repère retiré, revue P1, L1) : non lettrés | 2162 | LET ~1724 |
| R328 | Compte non lettrable : règlement enregistré sans lettrage | 2164 | LET:363 ; ISW:432 |
| R329 | Lettrage antérieur subsiste, annulation le défait | 2166 | LET `dissolve_document_in_tx` |
| R330 | Annulation défaisant un lettrage figé refusée | 2168 | SCAN:155 ; ISW:1111 |
| R331 | Pièces d'avant la version 0.13 lettrées par la mise à jour, sans audit | 2153 | historique de migration ; non relu au code (repère conservé, F7) |
| R332 | En période close : restées ouvertes, non lettrables à la main | 2156 | LET:1699-1712 |
| R333 | Marquée « payée » sans règlement à la liste : rien à annuler (critère visible, revue P1, L1) | 2171 | INV:1686 |
| R334 | *Rappels* : Comptable et Administrateur | 2177 | LIB:915 ; FTL:3047 |
| R335 | Niveaux : Administrateur | 2177 | LIB:363-373 |
| R336 | Destinataire verrouillé | 2182 | IE:76, 562 |
| R337 | Rappel PDF joint | 2182 | IE:489, 1340 |
| R338 | Lot de 20 au plus, prochain niveau | 2183 | IE:945, 1151, 1252 |
| R339 | Compte-rendu du lot | 2183 | IE:1134 ; FTL:3061-3062 |
| R340 | PDF refusé : même motif | 2183 | IE:1088 |
| R341 | Rappel PDF produit à chaque envoi | 2183 | IE:1340 |
| R342 | Manuel : saut de niveau ; date future refusée | 2184 + ajoutée | DR (`record_manual_reminder`, `ReminderDateInFuture`) ; `ManualReminderDialog.svelte:8` |
| R343 | Sans e-mail : badge, manuel possible | 2185 | `reminders/+page.svelte:325-326, 367, 374` ; FTL:3058 |
| R344 | Double clic bloqué à l'écran (le serveur ne l'interdit pas : nuance du relevé) | 2186 | `reminders/+page.svelte:196-197, 404` |
| R345 | Dernier niveau : badge ; ne disparaît jamais en silence (revue P1, L12) | 2186 | FTL:3059 ; `reminders/+page.svelte:351` |
| R346 | Non validée, payée, suspendue : pas de rappel e-mail | ajoutée | IE:534-548 |
| R347 | Rien payé : montant total | 2189 | PDFS:229-257 |
| R348 | Frais nuls : pas de mention | 2189 | QR:2239 (PDF) ; gabarit d'e-mail non relu |
| R349 | Règlement entre aperçu et envoi : refus | 2189 | IE:587, 1100 ; ERR:3179 |
| R350 | Rappel PDF : titre et numéro | 2189 | QR:614-618 |
| R351 | *Déjà réglé*, *Reste à payer* après un règlement | 2189 | QR:2219-2236 ; FTL:820-821 |
| R352 | Frais hors QR-facture, ligne à part | 2189 | QR:2239-2250 ; FTL:822-823 |
| R353 | Rapprochement sur le reste dû seul | 2189 | `reconciliation.rs:684, 733` |
| R354 | 30 jours après la plus tardive des dates | 2189 | `reconciliation.rs:125, ~230` |
| R355 | Rappel annulé hors délai | 2189 | `reconciliation.rs:165` |
| R356 | Rappel PDF seulement par e-mail | 2196 | IE:489, 1134 ; DR |
| R357 | Reste nul : pas de rappel | ajoutée | PDFS:208 |
| R358 | Frais non comptabilisés ; versement non proposé ; trop-perçu | 2192 | ISW:311-320 ; `reconciliation.rs:684` |
| R359 | Transaction de plus de 5 centimes non rattachée, compte non clôturable | 2192 | `reconciliation.rs:86` ; `reconciliation_link.rs:193-196` ; `bank_accounts.rs:1284, 1422-1424` |
| R360 | PDF de facture au montant total | 2196 | PDFS:441 |
| R361 | Suspension : Comptable et Administrateur, validée non payée | 2203 | PG:1208-1213 |
| R362 | Motif facultatif, 500 caractères | 2203 + ajoutée | DR (`PAUSE_NOTE_MAX`) ; FTL:3120 |
| R363 | Badge « Suspendu », motif au survol | 2203 | FTL:706 ; `DunningPausedBadge.svelte` |
| R364 | Suspendue : échéancier et balance âgée | 2206 | INV:440-460 ; `aged_receivables.rs:25` |
| R365 | Historique : date, niveau, canal, frais, destinataire | 2209 | `ReminderHistory.svelte` ; FTL:3108-3114 |
| R366 | Rappel annulé barré | 2209 | `ReminderHistory.svelte:54` ; LIB:395 |
| R367 | Rappel annulé : niveau redescend | ajoutée | `invoice_reminders.rs` (MAX des non annulés) |
| R368 | Avoir : Comptable et Administrateur | 2214 | LIB:772 ; PG:1198-1205 |
| R369 | Toutes les lignes, commentaires compris | 2217 | CN:802 |
| R370 | Numéro propre | 2217 | CN ~603 |
| R371 | Contre-passation, une ligne de TVA par taux | 2218 | CN:183, 259 |
| R372 | Compte débiteurs débité par la facture | 2218 | CN ~485 |
| R373 | Arrondi sur le compte mouvementé | 2218 | CN ~495, 722-740 |
| R374 | *(limite levée par la 85-1)* Limite : TVA sur le compte désigné aujourd'hui ; le fait n'est dit qu'au concept du § 11.35, R374 et R388 y renvoient (revue P3, L2) | 2218 | CN:314, 721 |
| R375 | Facture « annulée », écriture intacte | 2219 | CN:843, 861 |
| R376 | PDF « Avoir », référence, sans section de paiement | 2222 | FTL:809 ; `routes/credit_notes.rs` ~242-300 |
| R377 | Comptes en lien, contre-passation surlignée | 2222 | `credit-notes/[id]/+page.svelte:201-209` |
| R378 | Décompte TVA sans la facture annulée | 2222 | `vat_report.rs:135, 277` |
| R379 | Avoir total | 2265 | CN:649 |
| R380 | Un avoir par facture | ajoutée | CN:448 |
| R381 | Refus si un règlement existe | 2225 | CN:410-436 ; ERR:6384 |
| R382 | Solde en perte plutôt qu'un avoir | 2230 | LIB:900 |
| R383 | Refus : compte de produit archivé, ligne et compte nommés | 2235 | CN:660-707 ; ERR:7008 ; FTL:409 |
| R384 | Pas de repli sur le défaut | 2237 | CN:660-675 |
| R385 | Refus : débiteurs, arrondi, TVA archivés | 2255 | CN:545-588 |
| R386 | Message « Impossible d'émettre l'avoir… » | 2255 | FTL:410 ; ERR:7699 |
| R387 | Ces comptes contrôlés d'abord | 2261 | CN:588 puis 707 |
| R388 | *(réécrite par la 85-1 : compte de la vente)* TVA due contrôlée et débitée : le compte désigné au jour de l'avoir ; le geste (désigner un compte actif) est dans « Comment faire » seul (revue P2, M6) | 2259 | CN:314, 545-551 (`settings.default_vat_payable_account_id`), 571-581 |
| R389 | Réactivation refusée : parent archivé ; rôle repris : dialogue *Réactiver sans le rôle* (revue P2, M2) | 2248, 2257 | `accounts/+page.svelte:568-575, 1078-1091` ; FTL:298-299 ; `accounts.rs` (kesh-db) 2244-2257, 2348-2357 (`clear_role`) |
| R390 | Compte réactivé dans tous les sélecteurs ; en cabinet, un collègue pourrait y imputer (revue P1, L12) | 2248 | comportement du plan comptable (non relu ici) |
| R391 | Date de l'avoir dans un exercice ouvert | ajoutée | CN:598 |
| R392 | Suppression : Administrateur | 2272 | LIB:382-383 ; PG:113, 1105 |
| R393 | Validée ou annulée non supprimable | 2286 + ajoutée | INV:1522, 1527-1531 |
| R394 | Brouillon dévalidé numéroté : trou définitif | 2275 | INV:2485 |
| R395 | Fenêtre nomme le numéro | 2277 | FTL:4023 ; PG:1653-1663 |
| R396 | Jamais de réattribution | 2280 | INV:2485 |
| R397 | Suppression auditée avec instantané | 2338 | INV:1560 |
| R398 | Dévalidation : Comptable et Administrateur | 2289 | LIB:870 ; PG:1240 |
| R399 | Une seule transaction | 2290 | INV:1782, 1812 |
| R400 | Numéro gardé, compteur non consommé | 2296 | INV:1782, 2485 |
| R401 | PDF figé détaché, empreinte au journal | 2326 | INV:1782-1784 |
| R402 | Dévalidation auditée sous son nom | 2306 | INV:1827 ; FTL:3831 |
| R403 | Brouillon dévalidé : pas de changement d'exercice | ajoutée | INV:1292-1300 |
| R404 | Seule une validée ; version périmée refusée | ajoutée (P2) | INV:1658-1669 |
| R405 | Refus : réglée | 2314 | INV:1686 ; FTL:32 |
| R406 | Refus : créditée | 2317 | INV:1704 ; FTL:44 |
| R407 | Refus : rappels | 2319 | INV:1720 ; FTL:45 |
| R408 | Refus : envoyée par e-mail | 2321 | INV:1733-1735 ; FTL:46 |
| R409 | Refus : rapprochée | 2328 | INV:1743-1752 ; FTL:47 |
| R410 | Refus : exercice clôturé | 2329 | JE:2456 |
| R411 | Refus : suivi d'un exercice clôturé | 2330 | JE:2462 |
| R412 | Refus : contre-passée | 2332 | JE:2475 |
| R413 | Refus : période verrouillée | 2333 | JE:2508 |
| R415 | Remise à la main : se dévalide | 2323 | INV:1727-1733 (seul `emailed_at`) |
| R416 | Brouillon hors exercice : comptes en texte | 1765 | `frontend/src/lib/features/reports/AccountLink.svelte:87-102` |
| R417 | *Conditions de paiement* : texte libre, 255 caractères au plus, repris de la fiche du client si vide (revue P1, L4) | ajoutée | RINV:59, 659-662 ; IF:194, 483-485, 950-957 |
| R418 | Conditions imprimées en bas du tableau des lignes ; champ vide sans ligne (revue P1, L4) | ajoutée | QR:864-873 ; FTL:834 |
| R419 | *Compte analytique (optionnel)* : visible s'il existe des comptes analytiques ; vaut pour la facture (revue P1, M1) | ajoutée | IF:255, 960-990 ; FTL:3138 ; RINV:125-129 |
| R420 | Compte analytique archivé non proposé ; affiché « Compte analytique archivé » (revue P1, M1) | ajoutée | IF:973-981 ; FTL:3139 |
| R421 | Règlement : le dialogue refuse toute date antérieure à la date de facture ; le rapprochement bancaire et l'API tolèrent un jour (revue P1, L13 ; revue P2, M1 ; revue P3, M1 ; écart tracé par #1842) | ajoutée | ISW:166-175 ; ERR:7078-7081 ; FTL:1018 ; `reconciliation.rs:288, 547` (`PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS = 1`) ; `SettleInvoiceDialog.svelte:180-185, 344` |
| R422 | Solde : le dialogue refuse toute date antérieure ; l'API tolère un jour ; le rapprochement ne solde pas (revue P1, L13 ; revue P2, M1 ; revue P3, M1 ; #1842) | ajoutée | ISW:616-619 ; `WriteOffDialog.svelte:103-108, 202-210` |

## Règles écartées (6) et reformulées

| Texte de départ | Ligne | Sort | Preuve |
|---|---|---|---|
| « une facture envoyée au client **ou déjà remise (papier compris)** […] ne se dévalide pas » | 1735 | écartée (contradiction tranchée) ; la ligne 2323 est juste et devient R415 | INV:1733 : `if current.emailed_at.is_some()` est le seul critère « envoyée » ; `emailed_at` n'est posé que par `mark_emailed` (INV:2843) |
| « **Remarques** : texte libre apparaissant en bas de facture » | 1737 | écartée : le champ n'existe pas | aucun champ notes dans IF (champs : contact, dates, conditions de paiement, compte analytique, lignes), ni dans la table `invoices`, ni dans QR |
| Échéancier : « Factures à échoir (dans les **30 prochains jours**) » | 1995 | écartée : aucune fenêtre de 30 jours ; filtres *Toutes*, *Impayées*, *En retard*, *Payées* | INV:183-189 ; FTL:877-880 |
| « Contacts » donné comme nom du menu des contacts | 1731, 1917 | écartée : le menu s'appelle *Carnet d'adresses* | FTL:122 (`nav-contacts`) |
| « l'écran *Factures → Rappels* » (sous-menu) | 2177 | écartée : *Rappels* est une entrée du menu *Quotidien*, sœur de *Factures* | `+layout.svelte:107-109` ; FTL:127 |
| R414, refus « une écriture dont une ligne est lettrée » (ligne de tableau de « Dévalider une facture ») | ajoutée, puis écartée (passe ciblée) | écartée : inatteignable par la dévalidation | `invoices.rs:1611-1620` (le doc-comment tient `ENTRY_LETTERED` pour inatteignable : une facture lettrée a un règlement ou un avoir, refusés avant, `INVOICE_HAS_SETTLEMENTS` et `INVOICE_CREDITED`) ; `journal_entries.rs:1719-1721` et `letterings.rs:1100-1112`, `1752-1790` (une ligne n'est lettrée que par un règlement ou un avoir) |

Reformulées (le fait demeure, la forme suit le code) : « exercice déclaré » → « exercice clôturé » (JE:2456 ;
1735, 2345) ; « il affiche ce compte entre parenthèses » → « suivi de « (défaut société) » » (IF:321-327) ; « la
facture repasse « validée » » → « n'est plus payée, reste validée » (ISW:1171) ; « valeur *enregistrée
entre-temps* » → libellé « Enregistré entre-temps » (FTL:3183).

Retirées comme historique pur (F7, D17), sans règle : « depuis la version 0.20.0 » (commentaire), « depuis la
version 0.17.5 / 0.17.7 / 0.18.0 / 0.19.0 / 0.19.1 / 0.21.0 », « Jusqu'à la 0.17.6, ces cas finissaient en
erreur interne », « Avant, `1.250` était lu un franc vingt-cinq », « La partie paiement s'imprime depuis la
version 0.17.5 », les deux limites de la 0.18.0 levées en 0.19.0, « Depuis la version v0.6, Kesh peut aussi
l'envoyer par e-mail », « Depuis la version 0.7, l'écran Rappels », « Jusqu'à la version 0.12, supprimer une
facture validée effaçait son écriture », « avoir partiel prévu pour une version ultérieure ». La revue P1 (L12) a
rendu, sans leur repère de version, l'encadré « Pourquoi deux gestes » (§ 37), l'encadré de l'avoir partiel et le
renvoi `sec:paiements-fournisseurs` (§ 34), et cinq remèdes ou critères (R010 état payée, R065, R142, R345, R390).

## Passe de concision (2026-12-02)

Décision du Project Lead du 2026-12-02 (guide, point 15). Aucune règle n'est retirée ni changée sur le fond ; les
422 marqueurs restent, chacun une fois. Deux formes de regroupement :

**Puces fusionnées** (une puce ou une ligne de tableau, plusieurs marqueurs, chaque fait gardé ; 91 groupes, dont 10
déjà présents avant la passe) : R007+R008 · R009+R416 · R011+R012 ·
R016+R017 · R018+R019 · R419+R420 · R029+R030 · R033+R034 · R040+R041 · R048+R049 · R053+R054 · R060+R074 ·
R067+R071 · R069+R070 · R077+R078 · R079+R080 · R084+R085 · R086+R088 · R094+R095 · R096+R097 · R099+R101 ·
R109+R110 (ligne de tableau) · R116+R117 · R119+R120 · R124+R125 · R132+R133 · R136+R137 · R140+R141 · R146+R147 · R148+R149 ·
R151+R152 · R154+R155 · R157+R158 · R159+R160 · R164+R165 · R167+R168 · R170+R171 · R176+R177 · R180+R181 ·
R189+R190 · R191+R193 · R195+R196 · R198+R199 · R202+R203 · R206+R207 · R208+R209 · R210+R211 · R214+R215 ·
R218+R219 · R224+R225 · R227+R243 · R229+R230 · R231+R232 · R233+R234 · R236+R237 · R244+R245 · R254+R255 ·
R256+R257 · R259+R261+R263 · R266+R267 · R278+R280 (ligne de tableau) · R287+R289 · R292+R298 · R294+R295 ·
R300+R301 (ligne de tableau) · R302+R303 (ligne de tableau) · R305+R307 · R310+R311 · R321+R322+R323 · R324+R325 · R328+R329 · R331+R332 · R334+R335 ·
R336+R337 · R338+R339+R340 · R347+R348+R357 · R350+R351 · R353+R354+R355 · R362+R363 · R366+R367 · R369+R370 ·
R372+R373 · R379+R380 · R381+R382 · R383+R384 · R385+R386 · R392+R393 · R394+R395 · R399+R400 · R401+R402 ·
R410+R411 (ligne de tableau).

**Refus en tableau** (`keshrefus`, « Kesh refuse… / Pourquoi / Que faire », une ligne par refus, marqueur en fin de
ligne) : § 5 R037-R039, R044 · § 8 R062, R064, R065, R068 · § 12 R109-R111, R113, R115 · § 25 R268-R270, R274,
R275, R278, R280-R283 · § 27 R300-R303, R422 · § 28 R312-R319 · § 37 R404-R413.

Précisions faites à la lecture du code pendant la passe : R281, le refus vise le compte de différences d'arrondi
**qui est le compte débiteurs de la facture** (`invoice_settlements_write.rs:336-344`, `refuse_if_claim_account`) ;
R381, le renvoi pour annuler un règlement va à `sec:annuler-reglement` (et non `sec:reglement-client`) ; R242
renvoie à `sec:coordonnees-emetteur` (R093) plutôt que de redire le champ ; R336 renvoie au destinataire verrouillé
de `sec:envoi-email` (R229). Les colonnes « Que faire » vides (« — ») marquent un refus dont le texte vérifié ne
donnait pas de remède (R312, R406, R407, R409, R412, R413) : aucun remède n'y est inventé.

## Remédiation de la revue P4 de la concision (2026-12-02)

Revue P4 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW ; un seul lot. Aucune règle retirée ; les 422 marqueurs restent,
chacun une fois. Ce relevé remplace, pour l'état courant, la liste des puces fusionnées de la passe de concision.

**Fusions défaites** (guide, point 15 : au plus deux marqueurs, jamais deux sujets ni deux rôles) :
- les cinq lignes à trois marqueurs : R259 · R263 · R261 ; R321+R323 · R322 ; R338 · R339+R340 ;
  R347+R357 · R348 ; R353 · R354+R355 ;
- les fusions à rôles différents : R060 · R074 ; R227 · R243 (R243 rejoint R242, adresse de réponse, en
  puce à part) ; R244 · R245 ; R305 · R307 ; R334 · R335 ; R392 · R393 ;
- les fusions à sujets différents : R016 · R017+R018 · R019 ; R067 · R071 ; R077 · R078 ; R086 · R088 ;
  R151 · R152 ; R157 · R158 ; R195 · R196 ; R336 · R337 ; R369 · R370 ; R381 · R382 ; R401 · R402 ;
  R410 · R411 (ligne de tableau).

**Puces ou lignes à deux marqueurs restantes (72)** : R007+R008 · R009+R416 · R011+R012 · R017+R018 ·
R419+R420 · R029+R030 · R033+R034 · R040+R041 · R048+R049 · R053+R054 · R069+R070 · R079+R080 · R084+R085 ·
R094+R095 · R096+R097 · R099+R101 · R109+R110 (tableau) · R116+R117 · R119+R120 · R124+R125 · R132+R133 ·
R136+R137 · R140+R141 · R146+R147 · R148+R149 · R154+R155 · R159+R160 · R164+R165 · R167+R168 · R170+R171 ·
R176+R177 · R180+R181 · R189+R190 · R191+R193 · R198+R199 · R202+R203 · R206+R207 · R208+R209 · R210+R211 ·
R214+R215 · R218+R219 · R224+R225 · R229+R230 · R231+R232 · R233+R234 · R236+R237 · R254+R255 · R256+R257 ·
R266+R267 · R278+R280 (tableau) · R287+R289 · R292+R298 · R294+R295 · R300+R301 (tableau) · R302+R303
(tableau) · R310+R311 · R321+R323 · R324+R325 · R328+R329 · R331+R332 · R339+R340 · R347+R357 · R350+R351 ·
R354+R355 · R362+R363 · R366+R367 · R372+R373 · R379+R380 · R383+R384 · R385+R386 · R394+R395 · R399+R400.
Aucune ligne à trois marqueurs.

**Remèdes écrits** (colonnes « — » dont le remède était au catalogue ou au chapitre) :
- R409 : annulez d'abord le rapprochement (`sec:annuler-rapprochement`) — FTL:47
  `error-invoice-unvalidate-blocked-matched` ; ERR:6357-6360.
- R413 : un administrateur recule le verrou avant la date de l'écriture (`sec:verrou-periode`), comme R319.
- R414 : remède écrit d'abord (délettrer, FTL:497), puis **règle écartée** par la passe ciblée : le refus est
  inatteignable par la dévalidation (voir *Règles écartées*, preuve : INV:1611-1620, JE:1719-1721, LET:1100-1112
  et 1752-1790). Elle ne figure plus ni au chapitre ni au tableau des règles gardées.
- R411 : corrigez par un avoir, ou un administrateur rouvre les exercices clôturés suivants, du plus récent
  au plus ancien — FTL:493 `journal-entries-modify-blocked-later-fiscal-year-closed`, comme R314.

Restent sans remède vérifié : R312, R406, R407, R412.

**Motifs (« Pourquoi ») réécrits** : une raison, jamais le contenu du message, qui passe à « Que faire » :
R039, R044, R065, R068, R109+R110, R111, R275, R282, R302+R303, R317, R319, R408 (« le client l'a reçue »,
FTL:46), R410 (l'exercice clôturé la fige, FTL:492), R411 (le bilan de l'exercice suivant la reprend, FTL:493),
R422 ; R270 donne un motif à chaque cas (nul ou négatif ; au-delà du reste dû).

**Autres corrections** : R062, remède du catalogue (FTL:411, « au moins une ligne avec un prix unitaire
supérieur à zéro ») ; R281 sans « idem », avec sa condition (seulement s'il y a un écart d'arrondi, ISW:324-344)
et le lieu *Administration* → *Facturation*, lieu repris pour R300+R301, R061 et R158 ; R300+R301, les comptes
d'arrondi et de TVA due ne sont contrôlés que quand le solde s'en sert (ISW:698-731) ; R157 et R158 autonomes ;
R040+R041 avec leur verbe ; R090 retrouve « sans avertissement » ; l'exemple `1'250` (R036, R266), le libellé
« Compte principal » (R020, FTL:2040) et la colonne « Reste dû » (R263, FTL:1047) reviennent ; R304 ne redit plus
le refus d'avoir de R381, et R382 renvoie à `sec:solder-reste` (étiquette ajoutée) ; la phrase « Chaque refus
nomme son motif. » devient la dernière puce de la § 37, rattachée au tableau.

## Recompte (AC7)

- Avant : 421 règles gardées ou ajoutées (tableau ci-dessus) + 6 écartées = 427 lignes d'inventaire (422 + 5
  avant la passe ciblée, qui écarte R414).
- Après : `grep -o '% R[0-9]\{3\}'` sur le chapitre extrait entre ses bornes = 422 marqueurs, 422 distincts
  (remédiation de la revue P1 : six règles ajoutées, R417 à R422 ; des puces fusionnées portent deux marqueurs).
- Ajoutées (règles du code que le texte omettait) : voir le décompte `grep '^| R[0-9]\{3\} |' | grep -c ajoutée`
  au Change Log de la fiche, dont plusieurs complètent une règle déjà présente (« 1774 + ajoutée »).
- Contrôle croisé : la liste des identifiants du chapitre et celle de ce tableau sont identiques (`diff` vide).
  Recompté après la passe de concision (2026-12-02) : 422 marqueurs, 422 distincts, `diff` vide
  (`kesh-gate-logs/e77/77-1a/marqueurs-diff-concis.txt`).
  Recompté après la remédiation de la revue P4 (2026-12-02), chapitre de sa ligne 1722 à 2817 : 422 marqueurs,
  422 distincts, `diff` vide avec ce tableau ; 72 puces ou lignes à deux marqueurs, aucune à trois
  (`kesh-gate-logs/e77/77-1a/marqueurs-diff-p4.txt`).
  Recompté après la passe ciblée (2026-12-02) : 421 marqueurs, 421 distincts (R414 écartée), `diff` vide avec le
  tableau ; motifs variés pour R275 (on n'encaisse plus sur un tel compte), R317 (le plan comptable ne l'accepte
  plus en imputation) et R413 (la dévalidation supprime l'écriture, que le verrou protège).
- Chaque bloc de l'inventaire de la validation P1 a au moins une règle au tableau (blocs 1726-1731 → R011-R015 ;
  1735 → R022-R045, R053-R059 ; 1736 → R046-R051 ; 1737-1740 → R020, écartée « Remarques » ; 1742-1757 → R050,
  R052 ; 1761-1770 → R001-R010 ; 1772 → R076-R082 ; 1774 → R083-R090 ; 1776-1783 → R065-R074 ; 1785-1813 →
  R091-R101 ; 1799-1803 → R102-R130 ; 1815-1835 → R131-R142 ; 1837-1850 → R143-R161, R075 ; 1852-1869 →
  R162-R168 ; 1871-1873 → R169-R188 ; 1875-1885 → R189-R205 ; 1887-1904 → R206-R226 ; 1906-1951 → R227-R243 ;
  1953-1972 → R244-R253 ; 1974-1986 → R254-R257 ; 1988-2007 → R258-R264 ; 2009-2027 → R284-R290 ; 2029-2064 →
  R265-R283 ; 2067-2098 → R291-R304, R310-R311 ; 2100-2140 → R305-R320 ; 2142-2172 → R321-R333 ; 2175-2187 →
  R334-R346 ; 2189-2201 → R347-R360 ; 2203-2209 → R361-R367 ; 2211-2266 → R368-R391 ; 2268-2283 → R392-R397 ;
  2285-2349 → R398-R415).

## Report de la 67-1b (#401) dans le chapitre réécrit — fusion de l'Epic 67 dans release/2026-12-05 (2026-12-04)

La 67-1b (frais de rappel, l'écran) avait écrit ses règles dans l'ancienne rédaction du chapitre ; la v0.23.1 a
publié la réécriture. À la fusion, ses règles sont reportées dans la nouvelle forme (concept, mise en œuvre, règles),
sans « depuis la version », et contrôlées par `scripts/langage-clair.py` (`structure`, `mesure`, `glossaire` :
aucun écart). Source : le diff de l'epic sur `user-manual.tex` (`kesh-gate-logs/rel1205/e67-user-manual.diff`).

| Règle | Énoncé court | Section |
|---|---|---|
| R250 | `{reminderFee}` : frais du seul **rappel** envoyé (était « niveau ») | 22 |
| R251 | `{totalDue}` : reste dû + frais **non encaissés**, montant de la QR | 22 |
| R352 | la QR du rappel porte le reste dû + frais non encaissés (était « jamais dans la QR ») | 31 |
| R353 | le rapprochement propose aussi le reste dû + frais, au centime | 31 |
| R358, R359 | **retirées** : « Kesh ne comptabilise pas les frais de rappel », devenu faux | 31 |
| R270 | refus au-delà du reste dû **plus les frais non encaissés** | 25 |
| R423-R425 | règlement : frais affichés et encaissés, avis sans compte, refus sans compte utilisable | 25 |
| R426-R429 | rappels : date d'un rappel manuel (D29), champ « Frais de ce rappel », texte retouché (D36) | 30 |
| R430-R434 | annuler un rappel (D30) : Administrateur, sans écriture, rappel précédent refait foi, refus si frais encaissés, note | 33 |
| R435-R446 | frais dans les livres (D27, D28, D31, D34) : à l'encaissement, cumul, réémission, TVA, fiche | 33a |
| R456-R458 | modèles d'e-mail (94-5, #1927) : un modèle enregistré garde son texte et *Restaurer le défaut* le remplace ; texte par défaut du niveau 3 sans mise en demeure ; la mise en demeure s'envoie hors de Kesh | 22 |

Marqueurs distincts du chapitre après report : **443** (421 + 24 − 2) à la date du report ; **recomptés le 2026-12-08 : 455** (`grep -hoE "% R[0-9]+[a-z]?" facturation.tex | sort -u | wc -l`), dont R456-R458 de la 94-5 ; R447 à R455 viennent d'autres stories.
