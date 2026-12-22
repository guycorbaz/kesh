# Story 112-1 — inventaire des règles reportées (#1862) et du chapitre de migration (#1801)

Annexe du Dev Agent Record de `112-1-manuels-et-site.md`. Chaque règle porte son marqueur `% R###` en commentaire
à la fin de sa puce ; les marqueurs partent de R1815 (le plus grand marqueur du manuel était R1774 ; R1775 à R1814
sont réservés aux autres stories de l'Epic 112). Sites du code lus sur `epic/112-nettoyage` (`969ef04e5`).

**Abréviations.** IF `frontend/src/lib/components/invoices/InvoiceForm.svelte` · PG `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
· SIN `frontend/src/lib/features/supplier-invoices/SupplierInvoiceNotice.svelte` · SIF `frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts`
· VAL `crates/kesh-qrbill/src/validation.rs` · ECH `crates/kesh-api/src/mail/echeance.rs` · IE `crates/kesh-api/src/routes/invoice_email.rs`
· SET `frontend/src/routes/(app)/settings/invoicing/+page.svelte` · LIB `crates/kesh-api/src/lib.rs` · API `docs/api-external.md`

## A. Les 34 puces `% report` de `facturation.tex` (aucune n'était démentie par le code)

| Marqueur | Ligne du `.tex` | Règle | Site du code |
|---|---|---|---|
| R1815 | 114 | Réponse perdue à la création d'une facture : elle a peut-être été créée | IF:906-910 (`!invoice && isSettlementOutcomeUnknown(err)`) |
| R1816 | 115 | La saisie se fige, « Créer la facture » disparaît, Entrée sans effet | IF:1035 (`disabled={unknownOutcome}`), IF:1448 (`{#if !unknownOutcome}`), IF:811 (`if (unknownOutcome \|\| created) return`) |
| R1817 | 116 | Un avis dit que la création a peut-être abouti | IF:1419-1425 (`invoice-form-unknown-outcome`) |
| R1818 | 117 | Le lien ouvre, dans un nouvel onglet, les factures du client envoyé, la plus récente en tête | IF:1426-1430 (`contactId=${lostContactId}&sortBy=CreatedAt&sortDirection=Desc`), SIN `target="_blank"` |
| R1819 | 118 | La saisie reste à l'écran pour la comparaison | IF:906-910 (rien n'est vidé), SIN (en-tête : « la saisie reste à l'écran ») |
| R1820 | 119 | Ce qui est tapé pendant l'envoi reste affiché sans partir ; le lien suit le client envoyé | IF:1148 (`verrouille`), IF:909 (`lostContactId = payload.contactId`) |
| R1821 | 120 | Un bandeau d'échec ou de réessai peut s'afficher ; l'avis fait foi | `frontend/src/lib/shared/components/DegradedBanner.svelte` ; IF:909 (ni message ni notification, l'avis suffit) |
| R1822 | 121 | « Annuler » quitte le formulaire sans rien envoyer | IF:1447 (`goto('/invoices')`) |
| R1823 | 122 | « J'ai vérifié, elle n'existe pas » rend la saisie modifiable sans rien envoyer | IF:943-946 (`resumeEntry`), IF:1432-1442 |
| R1824 | 123 | Pas de reconnaissance de doublon de facture client | IF:904-910 (aucun contrôle de doublon avant `createInvoice`) |
| R1825 | 124 | Le doublon est un brouillon : rien aux comptes avant la validation, numéro propre | IF:904 (`createInvoice` crée un brouillon) |
| R1826 | 125 | Un refus expliqué n'est pas une réponse perdue : le formulaire reste modifiable | IF:911-922 (`isApiError` → `errorMsg`) |
| R1827 | 126, 127 | Création réussie, ouverture en échec : « Facture créée », bouton grisé, « Annuler » est la sortie | IF:904 (`created = true`), IF:931-937, IF:1451 (`disabled={... \|\| created ...}`) |
| R1828 | 128 | À la modification d'un brouillon, une réponse perdue s'annonce comme un échec | IF:906 (`!invoice` : la modification n'entre pas dans l'issue inconnue), IF:917-926 |
| R1829 | 129 | Un nouvel enregistrement ouvre l'avis de conflit de version | IF:912-915 (`OPTIMISTIC_LOCK_CONFLICT` → `conflictOpen`) |
| R1830 | 130 | La facture fournisseur porte la même forme d'avis | SIN (en-tête : issue inconnue E6), SIF:625 |
| R1831 | 1162 | Réponse perdue à « Créer un avoir » : l'avoir a peut-être été écrit ; le dialogue se ferme, la facture est relue | PG:161-172 (`isSettlementOutcomeUnknown` → `rereadAfterCreditNote`) |
| R1832 | 1163 | Facture annulée : l'avoir existe ; « Voir les avoirs » mène à la liste | PG:1499-1502 (`credit-notes-unknown-outcome-created`), PG:1473-1475 |
| R1833 | 1164, 1165 | Facture encore validée : « aucun avoir n'est enregistré pour l'instant » ; cliquer sur « Relire » avant de recommencer | PG:1504-1507, PG:1515-1519 |
| R1834 | 1166 | Facture ni validée ni annulée : aucun avoir créé | PG:1509-1512 (`credit-notes-unknown-outcome-not-validated`) |
| R1835 | 1167 | Pendant la relecture : « Relecture en cours… », « Créer un avoir » inactif | PG:1491-1492, PG:1407 |
| R1836 | 1168 | Relecture en échec : « Créer un avoir » reste inactif, « Relire » seul geste | PG:1493-1498, PG:1515 |
| R1837 | 1169 | L'avis « encore validée » reste à la réouverture du dialogue ; il s'efface à l'envoi d'une nouvelle demande | PG:1408-1412 (commentaire), PG:154 (`creditNoteOutcome = 'known'` dans `confirmCreateCreditNote`) |
| R1838 | 1170 | Un essai refusé parce que la facture n'est plus validée déclenche la relecture | PG:165-171 (`ILLEGAL_STATE_TRANSITION`) |
| R1839 | 1171 | Un double clic n'envoie la demande qu'une fois | PG:150 (`if (creditNoteSubmitting) return`) |
| R1840 | 530 | L'aperçu du format prend l'année du jour à l'heure de Zurich ; les numéros portent l'année de début de l'exercice | SET:44-50 (`todayInZurich`, `previewYear`), SET:257 |
| R1841 | 562 | Un IBAN étranger bien formé est refusé avec le nom du pays (CH et LI seulement) | VAL:53-64 (`IbanPaysNonAdmis`) |
| R1842 | 563 | Un QR-IBAN saisi dans le champ IBAN est refusé | `crates/kesh-api/src/routes/invoice_pdf_service.rs:989` (`invoice-pdf-error-iban-is-qr-iban`) |
| R1843 | 564 | Le pays se contrôle avant la forme ; un IBAN suisse faux reste « pas valable » ; dans la plage des QR-IBAN, le message demande le champ QR-IBAN | VAL:53-75, VAL:79-95 |
| R1844 | 707 | Envoi d'une facture sans réponse en 45 s : annoncé en échec, facture non marquée envoyée | ECH:27 (`ECHEANCE_ENVOI_COMPLET` = 45 s) |
| R1845 | 1001 | Envoi seul sans réponse en 45 s : échec, rien d'enregistré | ECH:27 |
| R1846 | 1002 | Un lot s'arrête après 60 s ou à la première attente de 45 s ; les suivantes sont des échecs d'envoi | ECH:31 (`ECHEANCE_LOT`), IE:1281-1295 (`ArretDuLot::doit_s_arreter`) |

Décompte : 34 puces, 32 marqueurs (R1815 à R1846) : deux paires de puces partagent un marqueur (126-127, 1164-1165),
chacune étant la suite de sa voisine. Aucune puce démentie par le code, aucune corrigée.

## B. Les règles du chapitre « Migrer depuis un autre logiciel » (`migrer-depuis-un-autre-logiciel.tex`)

| Marqueur | Règle | Site (code ou guide de l'API) |
|---|---|---|
| R1847 | Kesh ne garantit pas la reprise complète ; seule la balance comparée le montre | principe du chapitre (aucun import générique : décision du Project Lead du 2026-11-29) |
| R1848 | Clé `read` ou `read-write` sur toute l'API ; droit = rôle du créateur croisé avec la portée ; `read` refuse l'écriture (`403 API_KEY_READ_ONLY`) | API:71-76, API:3650 ; `securite.tex` (`sec:api-keys`) |
| R1849 | Une clé se crée à l'écran, jamais par l'API | API:3651 (`API_KEY_MANAGEMENT_FORBIDDEN`) |
| R1850 | L'administration est fermée aux clés (utilisateurs, taux et codes de TVA, réglages de facturation, réouverture d'un exercice) | API:78-83 (`API_KEY_ADMIN_FORBIDDEN`) |
| R1851 | La création de groupes du plan refuse toute clé (`403 API_KEY_OPERATION_FORBIDDEN`) | LIB:693-698 (`/api/v1/accounts/groups`), API:94 |
| R1852 | Aucune limite de débit par clé | API:3614 (limitation connue) |
| R1853 | Une clé `read-write` Comptable ou Administrateur crée exercices, comptes, contacts, écritures | LIB:692 (`POST /accounts`), LIB:755-757 (`POST /journal-entries`), LIB:907 (`POST /contacts`), LIB:1137 (`POST /fiscal-years`, Comptable+) |
| R1854 | `POST /opening-balances` : premier exercice ouvert et société sans écriture ; ensuite `/complete` compte par compte | `crates/kesh-api/src/routes/opening_balances.rs:228-250` (`ALREADY_HAS_ENTRIES`, `FIRST_YEAR_CLOSED`), LIB:894-905 ; API:311-312 |
| R1855 | Écriture identique refusée (`409 JOURNAL_ENTRY_PROBABLE_DUPLICATE`) sauf `confirmNotDuplicate: true` ; relire avant de renvoyer | API:433-443 |
| R1856 | Refus hors exercice (`NO_FISCAL_YEAR`), exercice clôturé (`FISCAL_YEAR_CLOSED`), compte non imputable (`ACCOUNT_NOT_POSTABLE`), déséquilibre (`ENTRY_UNBALANCED`) | `crates/kesh-api/src/routes/journal_entries.rs:1278-1320`, API:3661 |
| R1857 | Le serveur MCP n'écrit rien dans les livres ; clé MCP ≠ clé d'API ; validation requise attend un Administrateur | `le-serveur-mcp.tex` (`sec:mcp`, `sec:mcp-cles`, `sec:mcp-validation`) |
| R1858 | L'API ne joint aucune pièce justificative à une écriture | LIB:1482 (seule route : `GET /journal-entries/{id}/documents`) ; les seuls `POST` de pièces : LIB:825 (décompte de TVA), LIB:1028 (document source d'une facture fournisseur) |
| R1859 | Ne donner à l'agent que les droits nécessaires, révoquer après | API §8 (moindre privilège) |
| R1860 | Le chapitre ne décrit pas la reprise des factures émises, rappels, pièces, historique | principe du chapitre |
