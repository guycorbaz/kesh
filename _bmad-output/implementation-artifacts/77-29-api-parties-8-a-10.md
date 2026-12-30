# Story 77-29 : guide de l'API, parties 8 à 10 en langage clair (#1507)

Status: done

*Fiche courte, branche `story/77-29-api-parties-8-a-10`, base `docs/77-6-9-11-reunis` (`4a9cc6d75`). Aucun code, aucune migration, aucun PDF.*

## Motif et périmètre

Le lecteur est un développeur dont l'appel vient d'échouer : il cherche un code et veut savoir quoi faire.
Le § 10 tenait en un seul tableau de plus de 250 lignes sans ordre, avec des cellules de plusieurs milliers de caractères.
`docs/api-external.md` change, du § 8 à la fin. **Les parties 1 à 7 ne changent pas** (comparées par `diff`).
Les titres des § 8, 8 bis et 10 restent mot pour mot ; celui du § 9 perd « (v0.2) » (aucun lien ne visait son ancre).

## Inventaire des règles

« api » : `crates/kesh-api/src/`. État du texte d'origine : juste, faux, absent, périmé. Sort : G gardée, C corrigée, N neuve, R retirée (dite ailleurs).

| Règle | État | Sort | Preuve |
|---|---|---|---|
| § 8 : clé hors du dépôt, expiration conseillée, portée et rôle les plus étroits | juste | G | conseil |
| § 8 : une session web « expire en quelques minutes » | **faux** | C : seul le jeton d'accès est court ; la session se renouvelle, puis se ferme après inactivité | api `config.rs` (`KESH_JWT_EXPIRY_MINUTES`), `routes/auth.rs` |
| § 8 : administration fermée à toute clé | juste | G, renvoi au § 4 | api `lib.rs` (`admin_routes`) |
| § 8 : révocation et désactivation du créateur immédiates | juste | G | api `auth/api_key.rs` |
| § 8 bis : le `PUT` d'un utilisateur remplace ; `email` omis = effacé | juste | G | api `routes/users.rs:51-62` |
| § 8 bis : « tout champ optionnel absent est réinitialisé » pour une facture | **faux** pour deux champs | C : `reverseCharge` omis est gardé ; `dueDate` omis prend la date de la facture | api `routes/invoices.rs:170-189`, `1375-1440` |
| § 8 bis : `paymentTerms` et `lines` d'une facture | absent | N | mêmes lignes |
| § 8 bis : sort d'un champ omis, pour tous les `PUT` et `PATCH` | incomplet | C : tableau clos, 51 routes relevées dans api `lib.rs`, 34 ont un champ facultatif | corps de requête et handlers de api `routes/*.rs` ; `PUT /bank-accounts/{id}` : `kesh-db` `repositories/bank_accounts.rs:788` |
| § 8 bis : `vat` omis d'une ligne d'écriture = code retiré | juste | G ; le compte analytique de la ligne suit la même règle (N) | api `routes/journal_entries.rs` |
| § 8 bis : récupération du mot de passe anonyme, réinitialisation par l'Administrateur fermée aux clés | juste | G | api `lib.rs` |
| § 8 bis : désactivation et réinitialisation ferment les sessions, `500` sans effet | juste | G | api `routes/users.rs:253-370` |
| § 8 bis : jetons d'accès déjà émis valables jusqu'à leur échéance | juste | G | api `middleware/auth.rs` |
| § 9 : portée globale, pas de débit par clé | juste | G ; « v0.2 » périmé, R | aucune portée fine dans api `auth/api_key.rs` |
| § 9 : pas de limite de débit, sans exception | incomplet | C : l'envoi d'e-mails est limité (20 en 15 minutes) | api `lib.rs:259` |
| § 9 : pas de spécification OpenAPI, prévue « v0.3 » | juste ; échéance **périmée** | C | aucun `utoipa` dans les `Cargo.toml` |
| § 9 : dix lignes d'opérations fermées aux clés | juste, répété | R : tableau du § 4 | § 4 |
| § 9 : clés d'Administrateur avant la v0.10.0 | juste | G, une phrase, exigée par une garde (`textes_coherents`) | `la_faille_kf036…` |
| § 9 : OAuth, SSO, webhooks | juste | G | aucune route |
| § 9 : taille des requêtes | absent | N | api `lib.rs:1299-1338`, `config.rs:912`, `routes/bank_statements_manual.rs:257` |
| § 10 : toute erreur est en JSON | **faux** | C : refus de l'extracteur en texte ; adresse inconnue = page de l'interface | extracteur `Json` d'Axum ; api `lib.rs:309-311` |
| § 10 : adresse inconnue | incomplet | C : `200` et HTML en `GET`, `405` pour les autres méthodes | api `lib.rs:310` ; `tower-http` 0.6.11, `serve_dir/mod.rs` |
| § 10 : codes rendus dans `failed[]` | incomplet | C : mention « lot » posée d'après les constructeurs de refus ; N : `RECORD_FAILED_EMAIL_SENT`, `NO_NEXT_LEVEL`, `REMINDER_CONTENT_EMPTY`, `REMINDER_CONTENT_TOO_LONG`, `RECONCILIATION_RULE_MISMATCH`, `RECONCILIATION_RULE_NO_LONGER_MATCHES` | api `routes/invoice_email.rs`, `reconciliation*.rs`, `provider_accept.rs`, `contrepartie_tva.rs`, `vat_recoding.rs`, `accounts.rs` ; `kesh-db` `vat_recoding.rs:1237`, `payment_batches.rs` |
| § 10 : `IDE_ALREADY_EXISTS`, `BANK_IMPORT_HAS_RECONCILED_TRANSACTIONS` | absents | N | api `errors.rs:5447`, `:6342` |
| § 10 : champ `details`, en-tête `Retry-After` | absent | N | api `errors.rs` (`into_response`, `:5350`) |
| § 10 : message dans la langue de l'installation | juste, sauf quelques messages en français fixe | C | api `errors.rs:78-126` |
| § 10 : pas de code marqué comme réservé à une session | incomplet | C : mention « session » | api `lib.rs:339-760` (`admin_routes`), sites d'`ApiKeyOperationForbidden` |
| § 10 : codes, statuts et champs `details` du tableau | justes | G, un tableau par domaine | api `errors.rs:5141-11884`, tous les bras lus |
| § 10 : ligne `ACCOUNT_FROZEN` | **abîmée** (une ligne collée dans l'autre) | C | texte d'origine |
| § 10 : « comparé comme ci-dessus » (`SUPPLIER_INVOICE_DUPLICATE`) | **périmé** : rien au-dessus | C : renvoi au § 7 | texte d'origine |
| § 10 : codes généraux (`FORBIDDEN`, `RATE_LIMITED`, `OPTIMISTIC_LOCK_CONFLICT`, `INTERNAL_ERROR`…) et codes par domaine | absents | N | api `errors.rs` |
| § 10 : ce que chaque code valait avant une version donnée | juste | R | CHANGELOG |
| § 10 : avertissements de TVA, six codes | juste | G | § 7, « Lignes codées TVA » |
| § 10 : interblocage rejoué, trois tentatives | juste (premier essai compris) | C : « deux fois au plus » ; la liste des routes est R, elle ne peut pas être tenue, et la règle « relire l'état avant de renvoyer » suffit | `kesh-db` `retry.rs:72`, appels de `retry_on_deadlock` |
| § 10 : le `500` d'un interblocage se renvoie tel quel | juste, mais ce `500` ne se distingue pas d'un autre | C : une seule règle, relire l'état avant de renvoyer toute écriture, après un `500`, un `503` ou une réponse perdue | api `errors.rs` ; `kesh-db` `errors.rs:4146` (connexion perdue) |
| Voir aussi : issue d'origine | périmé | R | — |

## Angles morts assumés

- Les codes que seules des routes d'administration ou d'installation rendent (sauvegardes, installation, modèles d'e-mail) ne sont pas listés : une clé ne les reçoit pas.
- La réponse à une adresse ou à une méthode inconnue est lue au code, non essayée contre une instance.

- `VAT_RETURN_KIND_MISMATCH`, `VAT_RETURN_PERIOD_MISMATCH` et `VAT_RETURN_REOPEN_REASON_REQUIRED` ne sont pas listés : aucune route ne les rend. La route refuse avant, en `400 VALIDATION_ERROR` (api `routes/vat_returns.rs:170`, `:200-235`), et `corriger` donne à la version sa propre période.
- Certains codes de lot ne figurent qu'au § 7, avec leur geste (rapprochement, lots de paiement, dépôt de documents) ; le § 10 le dit.

- Ordre des refus : le § 10 ne donne que ceux que le code prouve : l'écriture du journal (`kesh-db` `journal_entries.rs`, trois écrivains, `Gel::rank`), les comptes désignés (`check_written`, puis `invoices.rs` pour le rôle) et la libération d'un lot (`release_refusal`). Lu, non essayé.

## Hors périmètre, à signaler

- § 7 compte « neuf exceptions » fermées aux clés : `/settings/api-keys` et `/auth/activity` y manquent.

## Dev Agent Record

- Contrôlé par script jetable : tous les codes du texte d'origine subsistent ; statuts comparés aux bras d'`into_response` ; les 60 codes rendus par une autre fonction (`fx_db_refusal`, `vat_line_db_refusal`, `vat_document_refusal`, `refusal_409`, `RefusComptabilisation::status`…) relus un par un à cette fonction, sans écart ; chaque renvoi « § … » vise un titre existant ; parties 1 à 7 identiques.
- Noms de champs non repris : ceux que le § 7 donne déjà avec leur geste.
- Aucune phrase au-dessus de 25 mots (script jetable, code compté pour un mot).
- Gardes : `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, 139 sur 139, sur la tête du guide réécrit. Gate complet et E2E non joués (texte seul).

## Change Log

- 2026-12-29 : fiche et inventaire.
- 2026-12-29 : parties 8 à 10 et « Voir aussi » réécrites ; revue à lancer.
- 2026-12-29 : revue de code, passe 1 (Sonnet) : 0 CRITICAL, 2 HIGH, 4 MEDIUM, 8 LOW, tous remédiés. Trois codes de M3 écartés, prémisse démentie (§ « Angles morts assumés »). L'ordre des refus annoncé au § 10 est relu au code ; les deux clôtures d'exercice y manquaient en tête.
- 2026-12-29 : revue de code, passe 2 (Opus) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 11 LOW. Remédiés, sauf le LOW 11, démenti : `lib.rs` recompté porte 51 routes (48 `PUT`, dont un écrit `axum::routing::put`, et 3 `PATCH`). LOW 3 : la liste des gestes rejoués est retirée. Axe 2 relu en entier (`provider_accept.rs`, `wise.rs`, `stripe.rs`, `paypal.rs`) : aucun code manquant ; `details` corrigés pour `PROVIDER_PROPOSAL_STALE` et `BANK_ACCOUNT_NOT_CONFIGURED` (2026-12-29 : la correction de `NOT_FOUND`, annoncée ici, était fausse ; voir la passe 3). Axe 5 : l'ordre « type avant imputabilité » est retiré, car l'acceptation d'un prestataire juge dans l'ordre inverse ; l'ordre des gels est limité à l'écriture du journal.
- 2026-12-29 : revue de code, passe 3 (Sonnet, ciblée sur `416cb6cfc`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous remédiés. `NOT_FOUND` ne porte `journalEntryId` qu'au rattachement d'une écriture dans un lot de prestataire.
- 2026-12-29 : revue de code, passe 4 (Haiku, ciblée sur `ccb4d0ec3`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW. Le MEDIUM (« `null` peut aussi effacer », trop général) est reclassé LOW : la phrase renvoyait déjà au paragraphe de la route, elle ne fait plus que cela. Texte seul, vérifié par `grep`. Revue terminée. Tendance au-dessus de LOW : 6, 2, 1, 0 après reclassement.
