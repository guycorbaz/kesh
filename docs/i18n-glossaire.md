# Glossaire de traduction — fr-CH → de-CH / it-CH / en-CH

*Établi le 2026-08-19 au kickoff de l'**Epic 23 « Dette i18n »** (issues [#316] et [#283]).*

Ce glossaire existe parce que l'epic 23 fait entrer **352 clés** au catalogue et écrit
**1056 messages** en trois langues — dont **20 clés livrées** par la story 23-1b (soit 60 messages : le décompte porte sur les **trois langues cibles**, les libellés `fr-CH` étant la source). Sans terminologie figée d'avance, trois cents décisions
lexicales se prennent une par une, au fil des stories de rollout, et le produit finit par
dire deux mots différents pour la même chose selon l'écran.

⚠️ **Les équivalences de la partie A ne sont pas des propositions : elles sont RELEVÉES
dans les catalogues existants**, sur les **1216 clés alignées sur les quatre locales au kickoff de l'epic** (2026-08-19 ; le pilote en a depuis ajouté 20).
La colonne « précédent » nomme la clé où l'équivalence est attestée.** Les changer, c'est
désaligner le nouveau du déjà-livré — ce que cet epic vient précisément corriger.

⚠️ **AUCUNE relecture par un locuteur natif n'est prévue, et c'est un choix.** Arbitrage de Guy,
2026-08-20 : *« le jour où un germanophone ou un italophone utilisera Kesh, il annoncera les erreurs
de traduction et nous prendrons les mesures à ce moment-là »*. Le coût d'une relecture
professionnelle est sans commune mesure avec celui d'une correction signalée, tant que le logiciel
n'a pas d'utilisateur dans ces langues.

**Ce que cette décision impose en retour, et qui n'est pas facultatif** : puisque rien ne rattrape
une erreur au moment où elle est écrite, **le relevé devient la seule discipline qui limite la
dérive**. Un terme déjà présent au catalogue se reprend tel quel ; un terme neuf se cherche d'abord
ailleurs dans les catalogues avant d'être proposé. ⚠️ **Le relevé n'est pas infaillible** — il
*propage* une erreur dont la première occurrence était fausse, et deux passes de revue en ont
attrapé de cette nature (`Aufwandkonto` pour `Aufwandskonto`, `Nr. Lieferantenrechnung` qui juxtapose
deux substantifs sans composition). Mais il borne le risque là où l'invention le laisse ouvert.

⚠️ **En cas de doute sur une langue cible, suivre le FRANÇAIS.** Arbitrage de Guy, 2026-08-19,
rendu sur `fattura fornitore` contre `fattura fornitori` : les deux étaient de l'italien correct, donc
rien ne permettait de trancher sans parler la langue. Le français, lui, est vérifiable — et il tranche
(`Facture fournisseur` au singulier, `Factures fournisseurs` au pluriel). **La ligne du glossaire
était bancale** : lemme français au singulier, italien au pluriel, une forme hybride correspondant à
ni l'un ni l'autre. Les catalogues, eux, étaient déjà justes.

⚠️ **Les termes sont donnés en forme de LEMME — minuscule et singulier —, les catalogues portant des
libellés d'interface.** `facture` relève `Factures`, `avoir` relève `Avoir`, `rappel` relève
`Rappels` : la mise au singulier et en minuscule est **uniforme** et ne constitue pas un écart. Ce
qui doit correspondre, c'est **le mot**, pas sa casse ni son nombre.

⚠️ **Cette convention a dû être écrite après coup, et elle a coûté deux erreurs symétriques.** La
passe 4 a marqué `personne de contact` comme « dérivé » parce que la clé citée porte le pluriel —
**sur-correction** : c'est la règle du document, pas une exception, et trente autres lignes font de
même sans mention. La passe 5 a ensuite rapporté la minuscule de `localité` et `prénom` comme un
écart — **même erreur en sens inverse**, sur deux lignes, après en avoir validé trente identiques.
Une convention tacite se fait donc prendre pour un défaut par qui la relit, et un défaut réel devient
indiscernable d'elle. C'est précisément ce que la ligne `field-city` avait révélé : là, l'écart était
**un autre mot** (`city` contre `Town/city`), et c'est ce genre d'écart, et lui seul, qui compte.

*(Revue de code 23-1b, passes 4 et 5.)*

La partie B, elle, appelle un arbitrage : **ces termes n'ont AUCUN précédent** dans les
catalogues. Ce qui y est écrit est une proposition, pas un relevé.

---

## Registre — mesuré, pas supposé

| Locale | Registre | Mesure |
|---|---|---|
| `fr-CH` | vouvoiement | 44 messages avec « vous / votre » |
| `de-CH` | **Sie-Form** | 115 **messages** avec « Sie » (117 *lignes* — les multi-lignes comptent double) |
| `it-CH` | **2ᵉ personne du singulier** (« Configura », « Scegli ») | 31 impératifs au singulier contre **11 messages** au registre de courtoisie (2 « Aggiungete » + 10 lignes en `vostro`) |
| `en-CH` | impératif neutre, sans pronom | — |

⚠️ **L'italien tutoie et l'allemand vouvoie.** Ce n'est pas une incohérence à corriger :
c'est l'usage courant des interfaces dans ces deux langues.

⚠️ **En revanche l'italien N'EST PAS homogène, et la première rédaction de ce § le sous-estimait.**
Elle annonçait « **unique** occurrence » du pluriel de courtoisie, à savoir
`accounts-create-description` (« Aggiungete un conto al piano dei conti. »). Recompté en passe 1 de
`validate` de la story 23-1, puis **re-recompté en passe 3** : **2 occurrences de « Aggiungete »** —
la seconde est `homepage-bank-empty-guided`, qui cumule l'impératif ET le possessif de politesse
(« Aggiungete **il vostro** conto ») — et **10 lignes** employant `vostro`/`vostra`/`vostri`/`vostre`,
soit **11 messages distincts** au registre de courtoisie.
⚠️ *La ligne du tableau ci-dessus a porté « 31 contre 1 » pendant deux passes APRÈS que cet encadré
l'eut réfutée : la passe 1 avait corrigé la prose et laissé le tableau, à dix lignes de distance.
Corrigé en passe 3.* *Une
affirmation portant le titre « mesuré, pas supposé » et qui ne l'était qu'à moitié : qui corrigerait
sur la foi de la version précédente croirait le défaut borné à une ligne.* L'alignement se fait au
passage des rollouts qui touchent ces domaines, pas ici.

---

## A. Termes attestés — équivalences relevées dans le catalogue

| fr-CH | de-CH | it-CH | en-CH | précédent |
|---|---|---|---|---|
| facture | Rechnung | fattura | invoice | `Factures` / `Rechnungen` |
| facture fournisseur | Lieferantenrechnung | **fattura fornitore** *(pluriel : `fatture fornitori`)* | supplier invoice | `supplier-invoices-detail-title` (sing.) / `supplier-invoices-title` (plur.) |
| avoir | **Gutschrift** | **nota di credito** | credit note | `Avoir` / `N° d'avoir` |
| brouillon | Entwurf | bozza | draft | `Brouillon` — Story v017-4b : aussi l'état `draft` d'une facture fournisseur (`supplier-invoices-status-draft`) |
| ouverte (facture) | offen | aperta | open | `Factures ouvertes` — ⚠️ **ne nomme plus l'état d'une facture fournisseur** (Story v017-4b, décision Q4, C-v017-4-24) : son état stocké `open` se dit « validée », ligne suivante. « Ouvert » reste pour le poste ouvert d'un compte, un exercice ouvert, une facture client ouverte de l'accueil |
| **validée (facture fournisseur)** | **validiert** | **convalidata** | **validated** | `invoice-status-validated` (`Validée` / `Validiert` / `Convalidata` / `Validated`), repris par `supplier-invoices-status-open` (Story v017-4b) : l'état `open` d'une facture fournisseur — validée, à payer |
| **valider** | **validieren** | **convalidare** *(bouton : `Convalida`)* | **validate** | `invoice-validate-button` (`Valider` / `Validieren` / `Convalida` / `Validate`), repris par `supplier-invoices-validate` (Story v017-4b) |
| **dévalider** | **Freigabe aufheben** | **annullare la convalida** *(bouton : `Annulla convalida`)* | **unvalidate** | `invoice-unvalidate-button` (`Dévalider` / `Freigabe aufheben` / `Annulla convalida` / `Unvalidate`) — factures **clientes** seulement depuis la Story v0172-annulees (#868) : la facture fournisseur dit « repasser en brouillon », ligne suivante. *(Repris par `supplier-invoices-unvalidate` de la Story v017-4b à la 0.17.1.)* |
| **repasser en brouillon** | **in den Entwurf zurücksetzen** *(bouton : `In den Entwurf zurücksetzen`)* | **riportare in bozza** *(bouton : `Riporta in bozza`)* | **return to draft** *(bouton : `Return to draft`)* | `supplier-invoices-unvalidate` (`Repasser en brouillon` / `In den Entwurf zurücksetzen` / `Riporta in bozza` / `Return to draft`), Story v0172-annulees (#868, C-v0172a-20) : le geste fournisseur — validée **ou annulée** — et tous ses textes (`supplier-invoices-unvalidate-*`, `error-supplier-invoice-unvalidate-blocked-*`, `error-supplier-invoice-must-be-unvalidated-first`, `audit-log-action-supplier-invoice-unvalidated`). Le nom de code et de route reste `unvalidate` |
| payée / impayée | bezahlt / unbezahlt | pagata / non pagata | paid / unpaid | `Payées` / `Impayées` |
| **annulé(e)** | **storniert** | **annullato / annullata** | **cancelled** | `invoice-status-cancelled` (story 23-3b) — ⚠️ la clé atteste `Annulée` / `Storniert` / `Annullata` / `Cancelled` : **`Annulé` (masc.) et `annullato` sont des accords DÉRIVÉS**, relevé en passe 3. ⚠️ **L'ACCORD suit la langue, pas le français** : un *lot* est masculin (`annullato`), une *nota di credito* féminine (`annullata`) ; l'allemand est invariable |
| **créé(e)** | **erstellt** | **creato / creata** | **created** | `imported-supplier-invoices-completed` (story 23-3b, arbitrage de Guy du 2026-08-20) — ⚠️ **relevé au participe**, contrairement à `confirmé` et `émis` : la clé dit « Facture **créée**. / Rechnung **erstellt**. / Fattura **creata**. / Invoice **created**. » ; seul le masculin `creato` est un accord dérivé. ⚠️ **Le français a CHANGÉ** : le statut de lot disait « Généré ». Le verbe *créer* est désormais uniforme dans le domaine — `Créer une facture`, `Facture créée.`, un lot `Créé` — soit un mot de moins à retenir pour l'utilisateur. *(Annoté le 2026-10-31, Story v017-4b : la clé dit désormais « Brouillon enregistré. » — la complétion d'un document crée un brouillon ; l'attestation ci-dessus vaut pour les catalogues antérieurs à la 0.17.0.)* |
| **confirmé(e)** | **bestätigt** | **confermato / confermata** | **confirmed** | ⚠️ **DÉRIVÉ, non relevé** (story 23-3b, passe 1 de revue). `demo-reset-confirm-ok` porte l'**infinitif** — `Confirmer` / `Bestätigen` / `Conferma` / `Confirm` —, pas le participe. **Aucune forme participiale n'existait dans les catalogues avant cette story** : ces quatre valeurs sont une transformation grammaticale, pas un relevé. La première rédaction citait cette clé comme *attestante*, ce qui était faux |
| **émis(e)** | **ausgestellt** | **emesso / emessa** | **issued** | `credit-note-revenue-account-archived` (story 23-3b) — ⚠️ **relevé pour l'ALLEMAND SEUL** : la clé porte bien `ausgestellt` en participe (tournure passive), mais l'italien et l'anglais y sont à l'**infinitif** (`emettere`, `issue`), de même que le français (`émettre`). **`emesso`/`emessa`/`issued`/`Émis` sont donc DÉRIVÉS.** ⚠️ **Ne pas confondre avec *validé***, qui désigne l'acte d'immuabilité d'une facture : émettre un avoir et valider une facture sont deux actes distincts, dont un seul est irréversible |
| **lot (de paiement)** | **Stapel** | **lotto** | **batch** | `reminders-batch-cap` (story 23-4). ⚠️ **Employé et FIGÉ au catalogue par la 23-3b sans être promu** — `Bereits in einem erstellten Stapel` : exactement le défaut que ce glossaire documente sur lui-même, resté ouvert une story entière |
| **NPA** | **PLZ** | **NPA** | **Postal code** | `field-postal-code` (story 23-4). ⚠️ Terme suisse ; l'italien de Suisse garde `NPA`, l'allemand dit `PLZ` |
| **compte analytique parent** | **übergeordnetes analytisches Konto** | **conto analitico superiore** | **parent analytical account** | `projects-field-parent` (Story 36-15, arbitrage de Guy du 2026-11-16, CR #1161 — la ligne disait « projet parent / übergeordnetes Projekt / progetto superiore / parent project » jusque-là) ; l'idiome suit `account-field-parent` — « Compte parent / Übergeordnetes Konto / Conto superiore ». ⚠️ **L'idiome n'est PAS un calque** : jamais *Eltern-Konto*. ⚠️ **Le catalogue porte DEUX formes en italien** (`conto superiore` et `conto padre`) ; `superiore` est retenu, la divergence est relevée. **Racine** : `projects-parent-none` porte depuis la 36-15 « compte analytique racine / analytisches Hauptkonto / conto analitico radice / root analytical account » |
| **clôture (d'exercice)** | **Abschluss** | **chiusura** | **closing** | ⚠️ **POSÉ par la 23-4, sans antécédent au catalogue** — la première rédaction citait `closing`, c'est-à-dire la clé qu'elle écrivait elle-même. ⚠️⚠️ **NE PAS confondre avec « fermer »** (`Schliessen` / `Chiudi` / `Close`), verbe générique réservé à la fermeture d'un panneau. La confusion (**[KF-041 (#323)](https://github.com/guycorbaz/kesh/issues/323)**) est **corrigée** : l'action de clôture s'écrit **Abschliessen** / **Chiudi l’esercizio** / **Close fiscal year** (`fiscal-year-close-button`, `fiscal-year-close-confirmation-action`), et l'état atteint se dit **abgeschlossen** en allemand |
| **clore / clos (un compte bancaire)** | **auflösen / aufgelöst** | **chiudere il conto / chiuso** | **close the account / closed** | `bank-accounts-errors-closed`, `bank-accounts-errors-cannot-close-primary` (story 28-4a), `bank-accounts-actions-close`, `bank-accounts-labels-closed-badge` (story 28-4b). ⚠️ **POSÉ par la 28-4 (#642), sans antécédent** : un compte **en lecture seule**, historique conservé, réversible — **ni l'archivage** (`archivieren` / `archiviare` / `archive`), **ni la clôture d'exercice** ci-dessus. ⚠️⚠️ **Le verbe NU du panneau est exclu ici aussi** (KF-041) : l'action s'écrit **Clore** / **Auflösen** / **Chiudi il conto** / **Close account**, jamais `Schliessen` / `Chiudi` / `Close` seuls ; l'allemand prend le vocabulaire bancaire d'un compte soldé (C-28-4-32), car `geschlossen` est réservé aux panneaux (garde G11). L'adjectif (`Clos le …`, `Chiuso il …`, `Closed on …`) n'est pas un verbe de panneau et reste nu. Garde : `la_cloture_d_un_compte_bancaire_ne_parle_pas_comme_un_panneau` (`kesh-i18n/src/loader.rs`) |
| **rouvrir (un compte bancaire)** | **wieder eröffnen** | **riaprire** (`Riapri`) | **reopen** | `bank-accounts-actions-reopen`, `audit-log-action-bank-account-reopened` (story 28-4a/28-4b). ⚠️ **Autre objet que la réouverture d'un exercice** : ni ordre ni borne à prescrire (exemptions de G8 / G8-bis, C-28-4-32, C-28-4-39) |
| **modèle (d'e-mail)** | **Vorlage** | **modello** | **template** | `reminders-error-content-empty` — « Modèle de rappel vide / Mahnvorlage leer / Modello di sollecito vuoto ». ⚠️ **La première rédaction citait `email-templates-title`, une clé que cette story CRÉE** : une clé qu'on écrit n'est pas un précédent |
| **objet (d'un e-mail)** | **Betreff** | **oggetto** | **subject** | `invoice-send-email-subject-label` (story 23-4) |
| **relevé (bancaire)** | **Kontoauszug** | **estratto conto** | **statement** | `homepage-bank-empty-guided` (story 23-3b). Relevé en cours de route, hors des trois statuts qu'AC6 exigeait : `nav-bank-import` l'emploie et le fige, donc il monte |
| en retard | **überfällig** | in ritardo | overdue | `En retard` |
| échéance | **Fälligkeit** | scadenza | due date | `Échéance` |
| conditions de paiement | Zahlungsbedingungen | condizioni di pagamento | payment terms | `Conditions de paiement` |
| écriture (comptable) | **Buchung** / Buchungssatz | registrazione / scrittura contabile | entry / journal entry | `Dernières écritures` |
| compte | Konto | conto | account | `Comptes bancaires` |
| compte bancaire | Bankkonto | conto bancario | bank account | `Comptes bancaires` |
| solde | Saldo | saldo | balance | `Soldes de départ` / `Anfangssaldi` |
| montant | **Betrag** | **importo** | amount | `Montant trop élevé` |
| montant HT | Betrag exkl. MWST | importo IVA esclusa | amount excl. VAT | `Montant HT` |
| **montant TTC** | **Betrag inkl. MWST** | **importo IVA inclusa** | **amount incl. VAT** | `supplier-invoices-field-expected-amount` (story 23-3, passe 4). ⚠️ **Le pendant exact de *montant HT*, et il n'était protégé par rien** alors que celui-ci l'était — asymétrie relevée en passe 4. `credit-notes-col-total` et `-col-line-total`, encore à la dette, porteront la forme opposée |
| **compte de charge** | **Aufwandskonto** | **conto di costo** | **expense account** | `journal-entries-vat-assistant-account-purchase` (story 82-1b ; relevé d'abord sur `vat-purchase-charge-account`, story 23-3, passe 4, clé retirée avec l'ancien assistant d'achat). ⚠️ **Le SEUL terme du domaine dont on ait la PREUVE qu'il dérive** : la passe 1 a dû corriger `Aufwandkonto` et `conto costi`, écrits trois fois chacun. ⚠️ **L'anglais s'en tire par coïncidence** (terme monolithique) — un contrôle mené sur lui seul ne l'aurait pas vu |
| exercice (comptable) | **Geschäftsjahr** | esercizio contabile | fiscal year | `Exercices comptables` |
| résultat de l'exercice | Jahresergebnis | risultato dell'esercizio | current year result | `Résultat de l'exercice` |
| bilan | Bilanz | bilancio | balance sheet | `Bilan` |
| compte de résultat | **Erfolgsrechnung** | **conto economico** | income statement | `Compte de résultat` |
| journal | Journal | **giornale** | journal | `Journal` |
| TVA | **MWST** | IVA | VAT | `Taux TVA` / `MWST-Satz` |
| taux (TVA) | Satz | aliquota | rate | `Taux TVA` |
| décompte TVA | MWST-Abrechnung | rendiconto IVA | VAT settlement | `Décompte TVA` |
| TVA due | geschuldete MWST | IVA dovuta | VAT payable | `TVA due` |
| produit (compte de) | **Ertrag** | **ricavo** | revenue | `Produit` / `Produit par défaut` |
| créances clients | Forderungen aus Lieferungen und Leistungen | crediti verso clienti | trade receivables | `Créances clients` |
| dettes fournisseurs | Verbindlichkeiten aus Lieferungen und Leistungen | debiti verso fornitori | trade payables | `Dettes fournisseurs` |
| client | Kunde | cliente | client | `Client` |
| numéro de client | Kundennummer | numero cliente | client number | `Numéro de client` |
| contact | Kontakt | contatto | contact | `Nouveau contact` |
| **localité** | **Ort** | **località** | **Town/city** | `field-city` (story 23-1b) |
| **prénom** | **Vorname** | **nome** | **first name** | `field-first-name` (story 23-1b) |
| **personne de contact** | **Kontaktperson** | **persona di contatto** | **contact person** | `contact-persons-title` — au pluriel dans les quatre catalogues (`Personnes de contact`, `Kontaktpersonen`, `Persone di contatto`, `Contact persons`), mis au singulier comme partout ailleurs ici (story 23-1b) |
| **immuable** | **unveränderlich** | **immutabile** | **immutable** | `invoice-validate-confirm-body` (story 23-2). *(2026-12-08, Story 95-2 : le terme n'a plus de clé qui l'emploie pour une facture ; l'allemand garde « unveränderlich » pour un règlement, dans `journal-entries-modify-blocked-detached-settlement` ; le dialogue de validation dit « ne se modifie qu'après dévalidation » et aucun libellé des catalogues ne promet plus une facture « immuable ».)* |
| **validité** | **Gültigkeit** | **validità** | **validity** | `vat-rates-subtitle` (story 23-2) |
| **bascule** (*changement de taux*) | **Umstellungsdatum** | **data di cambiamento** | **changeover date** | `vat-rates-field-switch-date` (story 23-2). ⚠️ **HOMONYME** — rien à voir avec la bascule-interrupteur de la partie B |
| **virement** | **Überweisung** (`Banküberweisung` si le mode de paiement) | **bonifico** | **bank transfer** | `supplier-invoices-pay-transfer` (story 23-3). Usage bancaire suisse standard |
| **image** | **Bild** | **immagine** | **image** | `supplier-invoices-scan-failed` (story 23-3). Scan de QR-facture |
| **compléter** | **vervollständigen** | **completare** | **complete** | `imported-supplier-invoices-complete` (story 23-3) |
| **écarter / écartée** (une pièce) | **verwerfen / verworfen** | **scartare / scartata** | **discard / discarded** | `imported-supplier-invoices-discard` (story 23-3). S'oppose à « compléter » dans la file d'import. ⚠️ En italien, **ne pas employer `scarto` pour un ÉCART de montant** sur le même écran — dire `differenza`. *(2026-10-15, Story 30-2a : la clé dit désormais « Retirer de la liste » / « Aus der Liste entfernen » / « Togli dall'elenco » / « Remove from list » — le fichier reste conservé ; le terme n'a plus de clé qui l'emploie.)* |
| **justificatif** | **Beleg** | **documento giustificativo** | **supporting document** | `imported-supplier-invoices-view-doc` (story 23-3). `Beleg` est le terme du CO art. 957a ; « Buchungsbeleg » si le contexte est l'écriture. *(2026-10-15, Story 30-2a : la clé dit désormais « Télécharger » / « Herunterladen » / « Scarica » / « Download » ; l'écran parle de « document », et aucun libellé des catalogues n'emploie plus « justificatif ».)* |
| **pièce** (*jointe à une écriture ou à un décompte*) | **Beleg** | **documento** | **document** | `vat-returns-documents-none` (story 41-4a). Le fichier lui-même ; *joindre* une pièce : `anhängen`, `allegare`, `attach` |
| **PDF d'origine** (*d'une facture*) | **Original-PDF** | **PDF originale** | **original PDF** | `error-invoice-original-pdf-invalid` (story 115-1). Le PDF que le client a reçu quand un autre outil a émis la facture ; le joindre : `anhängen`, `allegare`, `attach`. Le PDF que Kesh a rendu et gardé est le « PDF émis » |
| **facture émise ailleurs** (*émise hors de Kesh*) | **ausserhalb von Kesh ausgestellte Rechnung** | **fattura emessa fuori da Kesh** | **invoice issued outside Kesh** | `invoices-warning-original-pdf-missing` (story 115-3b). La facture d’un autre outil, enregistrée à l’écran ou par l’API avec son numéro et ses montants. Ses montants sont ceux de la « facture d’origine » (`Originalrechnung`, `fattura originale`, `original invoice`). Sur la case et le bloc de *Nouvelle facture*, la forme courte : `Anderswo ausgestellte Rechnung`, `Fattura emessa altrove`, `Invoice issued elsewhere` (story 115-4) |
| **à rattacher / rattacher** (une pièce) | **zuzuordnen / zuordnen** | **da collegare / collegare** | **to link / link** | d’après `reconciliation-link-button-label` (story 41-4a). Une pièce dont l’écriture a disparu ; à ne pas confondre avec *joindre*, qui apporte un fichier |
| **QR-facture** *(fém.)* | **QR-Rechnung** | **fattura QR** | **QR-bill** | `supplier-invoices-scan` (story 23-3). ⚠️ Terminologie **officielle SIX**. ⚠️ **FÉMININ en français** — « une QR-facture », « QR-facture lue » : quatre libellés l'accordaient au masculin, et les trois cibles avaient bon |
| **restauré** | **wiederhergestellt** | **ripristinato** | **restored** | `imported-supplier-invoices-doc-gone` (story 23-3). Le document qu'une restauration de sauvegarde n'a pas ramené *(« justificatif » jusqu'à la Story 30-2a, 2026-10-15)* |
| **règlement** (*d'une facture*) | **Zahlung** (`Zahlungsdatum`) | **pagamento** | **payment** | `supplier-invoices-pay-date` (story 23-3). ⚠️ **Le français seul distingue** *règlement* de *paiement* ; les trois cibles n'ont qu'un mot et disent **paiement**. Ne PAS écrire `Begleichung` / `settlement` — deux mots pour un concept déjà couvert |
| carnet d'adresses | **Kontakte** | **contatti** | contacts | `Carnet d'adresses` |
| adresse | Adresse | indirizzo | address | `Adresse` |
| rappel / relance | **Mahnung** | **sollecito** | reminder | `Rappels` / `Mahnungen` |
| paiement | Zahlung | pagamento | payment | `Paiements fournisseurs` |
| réconciliation | **Abstimmung** (manuelle : Abgleich) | riconciliazione | reconciliation | `Réconciliation` |
| import bancaire | Bankimport | importazione bancaria | bank import | `Import bancaire` (`audit-log-entity-bank-imports`) |
| sauvegarde | Sicherung | backup | backup | `Sauvegarde complète` |
| archiver / archivé | archivieren / archiviert | archiviare / archiviato | archive / archived | `Archiver` / `Archivé` |
| invalide | ungültig | non valido | invalid | `Valeur invalide` |
| référence | Referenz | riferimento | reference | `Référence` |
| utilisateur | Benutzer | utente | user | `Utilisateurs` |
| rôle | Rolle | ruolo | role | `Rôle` |
| paramètres | **Einstellungen** | **impostazioni** | settings | `Paramètres` |
| rapport | Bericht | rapporto | report | `Rapports comptables` |
| banque | Bank | banca | bank | `Banque` |
| devise | Währung | valuta | currency | `Devise non supportée : seul le franc suisse (CHF) est pris en charge. Devise du relevé :` |
| **compte analytique** | **analytisches Konto** (n.) | **conto analitico** (m.) | **analytical account** | arbitrage de Guy du 2026-11-16 (CR #1161, Story 36-15), qui prolonge celui du 2026-08-19 — cf. les notes ci-dessous ; `projects-title` (« Comptes analytiques / Analytische Konten / Conti analitici / Analytical accounts »). ⚠️ **Toujours en entier** : « Konto », « conto », « account » seuls désignent le compte du plan. Sous-compte : `analytisches Unterkonto` / `sottoconto analitico` / `analytical sub-account`. ⚠️ Après *pro*, l'**accusatif** : « Ausgaben **pro analytisches Konto** », jamais *pro analytischem Konto* (arbitrage de Guy du 2026-11-16, revue P1 de la 36-15, B1-4) |
| **compte analytique par défaut** | **Analytisches Standardkonto** | **conto analitico predefinito** | **default analytical account** | `reconciliation-rules-labels-default-project` (Story 36-15 ; composé gardé par arbitrage de Guy du 2026-11-16, revue P1 B1-5). ⚠️ C'est le **compte analytique** qu'une règle d'affectation pose par défaut, **pas un compte du plan** : *Standardkonto* ne s'emploie ici qu'avec l'adjectif |
| **compte analytique racine** | **analytisches Hauptkonto** | **conto analitico radice** | **root analytical account** | `projects-parent-none` (Story 36-15 ; composé gardé par arbitrage de Guy du 2026-11-16, revue P1 B1-5). ⚠️ Le compte analytique **sans parent** (premier des deux niveaux), **pas un compte principal ni collectif du plan** : *Hauptkonto* ne s'emploie ici qu'avec l'adjectif |
| dépenses | Ausgaben | spese | expenses | `reports-filename-project-expenses` ⚠️ *slug de nom de fichier, pas un libellé* |

⚠️ **« Projet analytique » se rend simplement par `Projekt` / `progetto` / `project`** — arbitrage
de Guy du 2026-08-19, et il mérite sa justification parce que la proposition initiale de ce
glossaire était **fausse**.

Elle suggérait `Kostenstelle` / `centro di costo` / *cost center*. Or une **Kostenstelle** répond à
« **où** le coût est-il né ? » — un service, un atelier, une unité permanente de l'organisation.
Ce que Kesh appelle projet répond à « **pour quoi ?** » : la table `projects`
(`20260702000001_projects_analytics.sql`) porte un code, un nom, deux niveaux de hiérarchie et des
dates de début et de fin. C'est un objet **temporaire porteur de coûts** — un `Kostenträger` en
allemand, une `commessa` en italien. **Le terme proposé désignait le mauvais concept.**

Le choix retenu n'est pourtant ni l'un ni l'autre : **on ne traduit pas « analytique »**. Motifs —
`Projekt` est **déjà attesté** au catalogue (`supplier-invoices-detail-project`, et avant lui le slug `reports-filename-project-expenses`) ; l'utilisateur lit ce que le
logiciel fait réellement ; et une étiquette de champ n'est pas l'endroit où faire de la terminologie
comptable. `Kostenträger` et `commessa` ont leur place dans le **manuel**, pas dans l'interface.

Concerne quatre libellés, tous portés par les rollouts 23-3 et 23-5 : « Projet analytique »,
« Projet analytique (optionnel) », « Projet analytique par défaut », « Projets analytiques ».

*(Annoté le 2026-11-16 : note **prolongée le 2026-11-16 par l'arbitrage de Guy sur le CR #1161**,
ci-dessous. Elle reste comme historique ; ce qu'elle établit contre `Kostenstelle` tient toujours.)*

⚠️ **« Compte analytique » se rend par `analytisches Konto` / `conto analitico` / `analytical
account`** — arbitrage de Guy du 2026-11-16 (option A), sur le CR #1161 qui renomme l'axe
analytique en français : « projet » ne disait que le cas du projet, alors qu'on suit aussi un
immeuble, un véhicule, une activité. **Motif** : en cas de doute, **suivre le français** (règle de
la tête de ce glossaire) — le français dit « compte analytique », les trois cibles le calquent ;
*analytical* était déjà l'adjectif du catalogue anglais. L'arbitrage du 2026-08-19 n'est **pas
défait** : `Kostenstelle` / `centro di costo` / *cost centre* restent écartés (ils répondent à
« où le coût est-il né ? », et le rendement compte aussi des revenus), de même que `Kostenträger` /
`commessa` (trop étroits pour un immeuble). « On ne traduit pas « analytique » » devient « on suit
le français ». ⚠️ Le terme s'écrit **toujours en entier** : `Konto`, `conto`, `account` seuls
désignent le compte du plan comptable (`reports-project-expenses-col-account`). Les identifiants
(`projects-*`, `project`, `projectId`) ne changent pas. *(Partie A : la ligne « projet » —
attestée par `supplier-invoices-detail-project`, qui ne la porte plus — est retirée ; la partie A
compte **82** lignes de tableau, 83 avant cette story, recomptées le 2026-11-16 par
`awk '/^## A\./{a=1;next} /^## B\./{a=0} a && /^\| / && !/^\| fr-CH/ && !/^\|---/' docs/i18n-glossaire.md | wc -l` ; le « 76 » écrit
plus bas vaut pour la story 23-4. *Annoté le 2026-11-16, remédiation de la revue P1* : **84** lignes, par la même
commande, après l'ajout de « compte analytique par défaut » et « compte analytique racine » (arbitrage B1-5).)*
| **journal d'audit** | **Audit-Protokoll** | **registro di audit** | **audit log** | `export-global-content-excludes` (story 25-5-a, **conforme dans les quatre langues**) ; `fiscal-year-reopen-confirmation-body` en allemand. Arbitrage du Project Lead du 2026-09-15 (story 25-1c-b2, #378) ; l'italien n'avait **aucun** précédent. ⚠️ Ne PAS employer « piste d'audit », « audit-trail », « pista di audit », « audit trail » : alignés par la 25-1c-b2. ⚠️ `nav-audit-log` et les clés de l'écran naissent dans la même PR : **pas** des précédents |

---

## B. Termes SANS précédent — arbitrage requis

⚠️ **Aucune de ces équivalences n'est attestée dans le catalogue.** Elles sont proposées,
avec leur motif. Une fois tranchées, elles remontent en partie A et deviennent
contraignantes pour tout le rollout.

| fr-CH | de-CH proposé | it-CH proposé | en-CH proposé | motif / réserve |
|---|---|---|---|---|
| personne physique / morale | natürliche / juristische Person | persona fisica / giuridica | individual / legal entity | |
| **réglages de facturation** | **Fakturierungseinstellungen** | **impostazioni di fatturazione** | **invoicing settings** | story 25-1c-a (#378), libellé d'audit `company_invoice_settings.updated`. ⚠️ **COMPOSÉ, non relevé** : `Fakturierung` est attesté (`settings-invoicing-title`) et `Einstellungen` l'est en partie A, mais leur composition n'a **aucun précédent hors des clés que cette story crée** — c'est-à-dire qu'il s'atteste lui-même, le défaut que ce glossaire documente sur son entrée « lot ». À trancher avant qu'un rollout ne le fige. *(Son voisin `Mahneinstellungen`, lui, a un précédent : `dunning-load-error`.)* |
| bascule (**interrupteur**) | Umschalter | interruttore | toggle | élément d'interface. ⚠️ **NE PAS employer pour « date de bascule »**, qui est un changement de taux et vit en partie A |
| **spécimen** (*filigrane et numéro d'un document d'essai*) | **Muster** | **facsimile** | **specimen** | story 66-1a (#1771), clés `invoice-pdf-specimen` (en capitales : « SPÉCIMEN », « MUSTER », « FACSIMILE », « SPECIMEN ») et `email-test-specimen-number`. ⚠️ **Aucun précédent** : « spécimen », « Muster » et « facsimile » ne sont attestés nulle part au catalogue avant cette story, qui les crée — le terme s'atteste lui-même (décision de Guy du 2026-08-20 : aucune relecture par un locuteur natif, le relevé dans les catalogues est la seule discipline). |

---

✅ **Treize de ces termes ONT ÉTÉ tranchés et promus en partie A**, chacun portant désormais la clé
qui l'atteste : **localité**, **prénom** et **personne de contact** par la story 23-1b ; **immuable**
et **validité** par la 23-2 ; **QR-facture**, **justificatif**, **écarter/écartée**, **compléter**,
**image** et **virement** par la 23-3, puis **restauré** et **règlement** par sa passe 2 de revue.

⚠️ **`bascule` reste en partie B, et sa ligne y porte un avertissement** — la 23-2 a révélé qu'il
s'agit de **deux termes sous un seul mot**. L'entrée de partie B est l'**interrupteur** d'interface ;
« date de bascule », qui désigne le **changement d'un taux de TVA**, est monté en partie A avec une
traduction sans rapport. Traduire la seconde d'après la première aurait donné un contresens plein —
et c'est le glossaire lui-même qui aurait induit en erreur, ce qui est pire qu'un glossaire muet.

**Quatre** termes restent ouverts. *(La partie B comptait 16 entrées, 15 après l'arbitrage sur
« analytique », 12 après la 23-1b, 10 après la 23-2, 4 après la 23-3, 2 après sa passe 2, 3 après la
25-1c-a (« réglages de facturation ») et **4** après la 66-1a (« spécimen »). La partie A compte
**84** entrées. Les deux nombres sont **recomptés depuis les tableaux**, comme l'exige la
§ « Recompter ses propres comptes rendus » ; la story 66-1a les a recomptés le 2026-11-28, la phrase
disant encore « deux » et « 76 ».)*

⚠️ **70 → 76 à la story 23-4** : `lot (de paiement)`, `NPA`, `projet parent / racine`,
`clôture (d'exercice)`, `modèle (d'e-mail)` et `objet (d'un e-mail)`. ⚠️ **Aucun n'est un
arbitrage** — tous sont RELEVÉS sur une clé attestante ; ils manquaient à la partie A, ce qui les
laissait libres de dériver. ⚠️ **`lot` était employé et figé au catalogue depuis la 23-3b sans y
être** : le défaut que ce glossaire décrit sur lui-même, resté ouvert une story entière.

⚠️ **65 → 70 à la story 23-3b**, et le périmètre de la promotion se déclare avec le nombre :
**trois** entrées l'étaient par son AC6 — `créé`, `confirmé`, `émis`, les statuts que le relevé
ne couvrait pas et que Guy a tranchés le 2026-08-20 — et **deux** ont été relevées en chemin,
`annulé(e)` et `relevé (bancaire)`. Ces deux-là illustrent le défaut que le paragraphe suivant
décrit : elles étaient **attestées au catalogue et absentes de la partie A**, donc libres de
dériver. `annulé(e)` est le cas net — la spec de cette story le donnait pour « ✅ attesté » sans
que personne ne remarque qu'il n'était protégé par rien.

⚠️ **« Relevé » et « dérivé » ne sont PAS la même chose, et la colonne de droite doit le dire.**
Un terme est **relevé** quand la clé citée porte *exactement* la forme écrite. Il est **dérivé**
quand il a fallu une transformation — accord de genre, ou passage de l'infinitif au participe.
La distinction n'est pas cosmétique : le préambule pose le relevé comme **la seule discipline qui
borne la dérive**, faute de relecture par un locuteur natif. Un terme dérivé présenté comme relevé
retire ce garde-fou tout en donnant l'apparence de l'avoir appliqué.

⚠️ **Le défaut a été commis puis corrigé DANS CETTE MÊME STORY** : `confirmé` et `émis` citaient
des clés qui portent l'**infinitif**, et les Completion Notes affirmaient « aucun terme n'a été
inventé ». Relevé en passe 1 de revue, vérifié au grep — aucune forme participiale n'existait dans
les catalogues avant. C'est le troisième précédent de cette famille sur ce dossier, après le
`city`/`Town/city` de la 23-1b et le « personne de contact » de sa passe 4 : **le glossaire se
fait réfuter par les clés qu'il cite comme preuves**, et seule une vérification au catalogue le
détecte.

⚠️ **Les six codes d'échec de `failedItemLabel` ne montent PAS en partie A** — décision de Guy :
ce sont des libellés d'erreur, pas des termes métier. Le glossaire porte le vocabulaire que
l'utilisateur lit et reconnaît d'un écran à l'autre ; y verser des messages techniques le
diluerait sans rien protéger.

⚠️ **Les deux dernières entrées de la partie A n'y sont PAS montées depuis la partie B** — `montant TTC`
et `compte de charge` n'y ont jamais figuré : ils étaient « attestés au catalogue », ce que la spec de
la 23-3 tenait pour suffisant. **Ça ne l'est pas.** La règle d'immuabilité ne couvre que la partie A,
si bien qu'un terme attesté mais non promu dérive sans que rien ne rougisse — et `compte de charge`
en est la **preuve** : la passe 1 a dû corriger `Aufwandkonto` et `conto costi`, trois fois chacun.
D'où le critère, désormais : **un terme que le rollout emploie et fige va en partie A**, qu'il vienne
de la partie B ou du catalogue. *(Passe 4 de la 23-3 ; la partie A passe de 63 à 65.)*

⚠️ **La 23-3 avait d'abord OUBLIÉ cette promotion, en cochant sa tâche.** Elle a employé et figé
**huit** de ces termes dans 460 lignes de catalogue **sans les faire monter en partie A** — or la
règle d'immuabilité ne protège **que** la partie A. Un rollout suivant aurait pu écrire
`Buchungsbeleg` ou `Quittung` pour « justificatif » sans que rien ne rougisse : le mécanisme
anti-dérive que cet epic existe pour poser, contourné par la story censée s'en servir.

⚠️ **Et le correctif de la passe 1 n'en a promu que SIX sur huit** — `restauré` et `règlement`
étaient employés eux aussi, sur trois clés, et sont restés en partie B une passe de plus. Le défaut
d'un patch de remédiation est du même genre que celui qu'il corrige : **la question n'était pas
« ai-je promu les termes que j'ai listés ? » mais « quels termes de partie B ce catalogue
emploie-t-il ? »** — c'est-à-dire un grep du symptôme, et non du site. Trouvé en passe 2.

## Comment s'en servir

1. **Avant d'écrire une traduction**, chercher le terme ici. S'il y est, l'employer — sans
   variante « qui sonne mieux ».
2. **S'il n'y est pas et qu'il est récurrent**, l'ajouter en partie B plutôt que de trancher
   dans une story : le prochain rollout retrouvera la décision au lieu de la reprendre.
3. **Un terme de la partie A ne se change pas dans une story de rollout.** Il se change dans
   une story qui met AUSSI à jour toutes ses occurrences déjà livrées — sinon le produit
   dit deux mots pour une chose, ce que ce fichier existe pour empêcher.

[#316]: https://github.com/guycorbaz/kesh/issues/316
[#283]: https://github.com/guycorbaz/kesh/issues/283
