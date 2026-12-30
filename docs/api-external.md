# API externe de Kesh — clés d'accès PAT

> Public : développeurs et intégrateurs qui relient un programme à Kesh (script, agent IA, tableau de bord, logiciel tiers).
> Ce guide décrit la v0.32.0. La version de votre installation se lit dans la réponse de `GET /health`, champ `version`.

Un programme accède à Kesh par son API HTTP, avec une **clé d'API** (PAT, *Personal Access Token*). La clé remplace le nom d'utilisateur et le mot de passe. Elle ouvre les données d'une seule société, en lecture ou en lecture et écriture.

**Votre premier appel**, en trois étapes :

1. Créez une clé dans l'interface web (§ 3).
2. Vérifiez-la avec `GET /api/v1/auth/me` (§ 2).
3. Lisez ou créez un contact avec l'un des exemples (§ 6).

---

## 1. Vue d'ensemble

- **L'API est celle de l'interface web.** Un programme appelle les mêmes routes `/api/v1/*`. Seule l'authentification change : un en-tête `Authorization` au lieu du cookie de session. Quelques opérations restent fermées aux clés (§ 4).
- **Une clé ouvre une seule société** (*company*). Kesh limite chaque requête aux données de cette société. Vous n'avez aucun identifiant de société à transmettre.
- **Une clé agit au nom de son créateur**, avec son rôle du moment, relu à chaque requête. Si le rôle change, l'effet est immédiat.
- **Le journal d'audit nomme la clé.** L'entrée porte `actor_type = api_key`, le numéro de la clé et le créateur comme utilisateur. Des entrées anciennes ne portent que le créateur.
- **Le compte analytique s'appelle `project` dans l'API** : route `/api/v1/projects`, champs `projectId` et `defaultProjectId`, codes `PROJECT_ARCHIVED` et `PROJECT_NOT_FOUND`. Dans le lot de réconciliation, le texte `failed[].details.message` d'un refus `PROJECT_ARCHIVED` est un libellé interne en français : fiez-vous au code.

---

## 2. Authentification

Envoyez la clé à chaque requête, dans l'en-tête `Authorization`, schéma `Bearer` :

```
Authorization: Bearer kesh_pat_XXXXXXXXXXXXXXXXXXXXXXXXXXX
```

N'envoyez pas en même temps le cookie de session `kesh_access_token` : Kesh lirait le cookie et ignorerait la clé.

### Format de la clé

Une clé d'API compte **36 caractères** : le préfixe `kesh_pat_`, puis 27 lettres non accentuées ou chiffres. Les majuscules comptent, préfixe compris. Exemple factice :

```
kesh_pat_3kQ9mZ1aB7cD4eF6gH8iJ0kL2mN
```

Une clé `kesh_mcp_…` est une clé du serveur MCP (§ 6.4). L'API la refuse en `401`.

Kesh ne garde qu'une empreinte SHA-256 de la clé. Une clé perdue ne se retrouve pas : révoquez-la et créez-en une autre.

### Vérifier qu'une clé fonctionne

```sh
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     https://kesh.example.ch/api/v1/auth/me
```

Réponse `200` : l'identité du créateur de la clé.

```json
{
  "userId": 2,
  "username": "comptable",
  "role": "Comptable",
  "expiresIn": 2591999,
  "idleTimeoutMinutes": 60,
  "idleExpiresIn": null,
  "rememberDevice": false
}
```

- `role` vaut `Admin`, `Comptable` ou `Consultation`.
- `expiresIn` est le nombre de secondes avant l'expiration de la clé. Pour une clé sans expiration, c'est un entier de dix-neuf chiffres, trop grand pour un nombre JavaScript exact.
- Les trois derniers champs concernent les sessions du navigateur. Ignorez-les.

Une clé inconnue, révoquée ou expirée, ou dont le créateur est désactivé, reçoit `401 UNAUTHENTICATED`. La réponse ne dit pas lequel de ces cas s'applique.

---

## 3. Créer et gérer ses clés (interface web uniquement)

Il faut le rôle Comptable ou Administrateur.

1. Ouvrez *Administration* → *Paramètres*.
2. Dans la section *Clés API*, cliquez sur *Gérer* (adresse `/settings/api-keys`).
3. Cliquez sur *Nouvelle clé*.
4. Donnez un *Nom* qui dit à quoi sert la clé (255 caractères au plus).
5. Choisissez la *Portée* : *Lecture seule* (`read`) ou *Lecture-écriture* (`read-write`).
6. Au besoin, choisissez une date d'*Expiration*.
7. Cliquez sur *Créer la clé*.
8. Copiez la clé. Kesh ne l'affiche qu'une fois.

Pour arrêter une clé, cliquez sur *Révoquer* sur sa ligne, puis confirmez.

- Sans date, la clé n'expire pas. Une clé datée vaut jusqu'à la fin de ce jour, en temps universel (UTC).
- Une révocation agit aussitôt et ne se défait pas.
- La liste montre les clés de toute la société, avec leur statut et leur dernière utilisation. Une requête refusée faute de droits compte comme une utilisation.
- Kesh a pu révoquer lui-même une clé, en réparant une installation dont la société avait été effacée. Créez-en une neuve.

---

## 4. Portées (*scopes*)

| Portée | Méthodes HTTP acceptées |
|--------|--------------------------|
| `read` | `GET`, `HEAD`, `OPTIONS` |
| `read-write` | toutes |

Un appel que le rôle du créateur n'autorise pas reçoit `403 FORBIDDEN`, même avec une clé `read-write`. Les routes d'administration ont leur propre refus (§ 4). Choisissez la portée la plus étroite (§ 8).

Une clé `read` ne modifie pas vos livres, mais certaines lectures laissent une trace. Kesh inscrit au journal d'audit chaque rapport lu ou exporté. Le premier téléchargement du PDF d'une facture fige ce PDF. Le téléchargement du fichier d'un lot de paiement fige ce fichier et ferme l'annulation ordinaire du lot.

### Les opérations fermées aux clés

Certaines opérations refusent **toute** clé, même une clé `read-write` créée par un Administrateur. Une clé volée ne peut donc ni créer un compte administrateur, ni créer d'autres clés : la révoquer suffit. Ces opérations se font dans l'interface web, sauf le changement de mot de passe (ci-dessous).

Les routes des tableaux s'entendent sous `/api/v1`. Une clé `read` qui tente une écriture est arrêtée avant, en `403 API_KEY_READ_ONLY`.

**L'administration** : toute route réservée au rôle Administrateur répond `403 API_KEY_ADMIN_FORBIDDEN` à une clé `read-write`, et à une clé `read` qui ne fait que lire.

| Domaine | Routes fermées |
|---------|----------------|
| Utilisateurs | `/users` et toutes ses sous-routes, lecture comprise |
| Installation | `/admin/*`, lecture comprise : export et import d'installation, sauvegardes, sessions, serveur MCP, modèles d'e-mail, e-mail d'essai, numéros de client à corriger |
| Assistant de configuration | `POST /onboarding/*` |
| Mode d'interface Guidé ou Expert | `PUT /profile/mode` |
| Société | `PUT /companies/current/name`, `/ide`, `/address`, `/email`, `/contact-details` et `/currency-settings` |
| Verrou de période | `POST /companies/current/books-lock/release` |
| Facturation et rappels | `PUT /company/invoice-settings`, `PUT /company/dunning-settings`, écritures sur `/dunning-levels`, `POST /invoices/{id}/reminders/{reminderId}/cancel` |
| TVA | écritures sur `/vat-rates`, `/vat-codes` et `/vat-settings/*`, `POST /vat-returns/{id}/reopen` |
| Factures | `DELETE /invoices/{id}`, `POST /invoices/{id}/pdf/refreeze` |
| Factures fournisseur | `DELETE /supplier-invoices/{id}` |
| Lots de paiement | `POST /payment-batches/{id}/items/{supplierInvoiceId}/release`, `POST /payment-batches/{id}/cancel-declared` |
| Exercices et plan comptable | `POST /fiscal-years/{id}/reopen`, `POST /accounts/{id}/freeze/release` |

Dans ce tableau, hors `/users` et `/admin`, la lecture reste ouverte aux clés : `GET /vat-codes`, `GET /dunning-levels`, `GET /onboarding/state`, etc.

**Les autres opérations fermées** : elles demandent une session, avec le rôle Comptable au moins. Tout rôle peut changer son mot de passe et prolonger sa session.

| Opération | Routes | Code du `403` | Ce qu'une clé peut faire |
|-----------|--------|---------------|--------------------------|
| Gérer les clés d'API | `/settings/api-keys*` | `API_KEY_MANAGEMENT_FORBIDDEN` | — |
| Consulter le journal d'audit | `GET /audit-log`, `/audit-log/vocabulary`, `/audit-log/export.csv` | `API_KEY_MANAGEMENT_FORBIDDEN` | — |
| Prolonger une session | `POST /auth/activity` | `API_KEY_MANAGEMENT_FORBIDDEN` | rien à prolonger : une clé n'a pas de session |
| Changer de mot de passe | `PUT /auth/password` | `API_KEY_OPERATION_FORBIDDEN` | — |
| Télécharger l'export de souveraineté | `GET /exports/global.zip` | `API_KEY_OPERATION_FORBIDDEN` | — |
| Supprimer un import bancaire, même saisi à la main par une clé | `DELETE /bank-imports/{id}` | `API_KEY_OPERATION_FORBIDDEN` | importer un relevé |
| Créer des groupes du plan comptable | `POST /accounts/groups` | `API_KEY_OPERATION_FORBIDDEN` | ranger compte par compte : `POST /accounts`, `PUT /accounts/{id}` |
| Poser en lot les codes TVA par défaut | `POST /accounts/vat-defaults` | `API_KEY_OPERATION_FORBIDDEN` | lire les propositions : `GET /accounts/vat-defaults/proposals` ; poser compte par compte : `PUT /accounts/{id}`, champ `defaultVatCodeId` |
| Télécharger les transactions PayPal | `POST /paypal-downloads`, `GET /paypal-downloads/{jobId}` | `API_KEY_OPERATION_FORBIDDEN` | importer le CSV : `POST /paypal-imports` |
| Télécharger les versements Stripe | `POST /stripe-downloads`, `GET /stripe-downloads/{jobId}` | `API_KEY_OPERATION_FORBIDDEN` | importer le CSV : `POST /stripe-imports` |

- Un refus ne change rien et n'écrit rien au journal d'audit.
- `API_KEY_MANAGEMENT_FORBIDDEN` parle de « gestion de clés » pour des raisons historiques. Sur le journal d'audit, il veut dire qu'aucune clé n'y a accès.
- L'export de souveraineté contient tout le journal d'audit, d'où sa fermeture. Les téléchargements PayPal et Stripe emploient des identifiants que l'Administrateur a confiés au serveur.
- Si le créateur de la clé est devenu Consultation, ces routes répondent `403 FORBIDDEN`. Seule exception : `/auth/password` et `/auth/activity`, ouvertes à tous les rôles, gardent leur code.
- Dans une période close, aucune clé ne change le compte analytique d'une facture, ni le libellé ou le compte analytique d'une écriture. Le code finit par `_CLOSED_PERIOD_ADMIN_ONLY` (§ 10).
- Sur `POST /accounts/vat-defaults`, un corps JSON illisible rend `400 VALIDATION_ERROR` avant le refus de la clé.

### Changer de mot de passe avec une session

`PUT /auth/password` demande une session, ouverte par `POST /auth/login`, jamais une clé. L'interface web n'a pas d'écran pour ce geste : elle propose seulement de réinitialiser le mot de passe.

Le changement se fait d'un bloc : nouveau mot de passe, entrée au journal d'audit, fermeture de toutes les sessions, session neuve. Si une étape échoue, rien n'a changé.

Kesh contrôle dans cet ordre :

| Réponse | Cause | Que faire |
|---------|-------|-----------|
| `400 VALIDATION_ERROR` | le nouveau mot de passe est vide ou trop court | choisissez-en un autre ; le message dit ce qui manque |
| `401 INVALID_CREDENTIALS` | le mot de passe courant est faux, même si le compte est désactivé | corrigez le mot de passe courant |
| `401 UNAUTHENTICATED` | le compte est désactivé | demandez à l'Administrateur de le réactiver |
| `401 UNAUTHENTICATED` | le mot de passe a été changé ou réinitialisé entre-temps | recommencez avec le mot de passe en vigueur |

---

## 5. URL de base et périmètre des données

```
http(s)://<hôte>:<port>/api/v1
```

Exemple : `https://kesh.example.ch/api/v1`. Votre administrateur vous donne l'hôte et le port (manuel d'administration, *Référence des ports*). Employez HTTPS hors d'un réseau de confiance : la clé voyage en clair dans l'en-tête.

Appelez l'API depuis un programme ou un serveur. Une page web d'un autre site ne peut pas l'appeler : Kesh n'envoie pas d'en-têtes CORS.

### Les dates

Une date s'écrit `AAAA-MM-JJ`. Son année va de **1000 à 9999**. Hors de cette plage, rien n'est écrit. Le refus dépend de la route :

| Où | Réponse |
|----|---------|
| La plupart des écritures, le grand livre, la liste des écritures | `400 VALIDATION_ERROR` ; le message contient `1000 à 9999` |
| Paramètres des listes de factures, de l'échéancier et des rapports de compte analytique | `400`, corps en **texte** et non en JSON ; le message contient `1000 à 9999` |
| Corps d'un compte analytique ou de la création d'un lot de paiement | `422`, corps en **texte** ; le message contient `1000 à 9999` |
| Rapports d'un exercice | `400 REPORT_PERIOD_OUT_OF_FISCAL_YEAR` |
| `PUT /journal-entries/{id}` | `400 DATE_OUTSIDE_FISCAL_YEAR` |
| Rappel manuel, date future | `422 REMINDER_DATE_IN_FUTURE` |
| `POST /reconciliation/accept` | `200` ; seule la proposition est refusée, dans `failed[]` (§ « Accepter des propositions de rapprochement ») |

- Le refus de `closedOn` (clôture d'un compte bancaire) et ceux des filtres du journal d'audit disent la plage avec leurs propres mots.
- Sur `POST /reconciliation/accept`, une date **mal formée** refuse tout le lot, en `400`. Le message ne nomme pas le champ : `corps JSON invalide : champ mal formé, ou champ `type` manquant…`.
- Dans un relevé importé, une date hors de la plage est refusée comme une date invalide du format.

---

## 6. Exemples

Les exemples lisent puis créent un contact. Remplacez l'hôte et `kesh_pat_VOTRE_CLE`. Les autres ressources suivent le même schéma (§ 7).

- **Lire** demande une clé `read` ou `read-write`.
- **Créer** demande une clé `read-write`. Pour une entreprise, seuls `contactType` et `name` sont obligatoires. Une personne (`"contactType": "Personne"`) demande aussi `firstName` et `lastName`. Kesh répond `201` avec le contact créé, dont son `id` et sa `version`.
- Chaque création réussie ajoute un contact : ne rejouez pas l'exemple sur des livres réels.

La liste est paginée. `limit` vaut 20 par défaut et 100 au plus ; `offset` saute les premiers contacts. `total` compte tous les contacts trouvés :

```json
{ "items": [ { "id": 1, "name": "Restaurant du Pont SA", "…": "…" } ], "total": 1, "offset": 0, "limit": 20 }
```

### 6.1 `curl`

Lire les clients :

```sh
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     "https://kesh.example.ch/api/v1/contacts?isClient=true&limit=50"
```

Créer un contact :

```sh
curl -X POST \
     -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     -H "Content-Type: application/json" \
     -d '{
           "contactType": "Entreprise",
           "name": "Restaurant du Pont SA",
           "isClient": true,
           "email": "compta@restaurant-du-pont.example"
         }' \
     https://kesh.example.ch/api/v1/contacts
```

### 6.2 Python (`requests`)

```python
import requests

BASE = "https://kesh.example.ch/api/v1"
HEADERS = {"Authorization": "Bearer kesh_pat_VOTRE_CLE"}

# Lecture
resp = requests.get(f"{BASE}/contacts", headers=HEADERS, timeout=30)
resp.raise_for_status()
for contact in resp.json()["items"]:
    print(contact["id"], contact["name"])

# Écriture (clé read-write)
nouveau = {
    "contactType": "Entreprise",
    "name": "Restaurant du Pont SA",
    "isClient": True,
    "email": "compta@restaurant-du-pont.example",
}
resp = requests.post(f"{BASE}/contacts", json=nouveau, headers=HEADERS, timeout=30)
resp.raise_for_status()
print(resp.json()["id"])
```

### 6.3 JavaScript (`fetch`)

À lancer avec Node.js 18 ou plus récent, dans un fichier `.mjs` :

```javascript
const BASE = "https://kesh.example.ch/api/v1";
const HEADERS = { Authorization: "Bearer kesh_pat_VOTRE_CLE" };

async function appeler(chemin, options = {}) {
  const reponse = await fetch(`${BASE}${chemin}`, {
    ...options,
    headers: { ...HEADERS, ...options.headers },
  });
  if (!reponse.ok) {
    throw new Error(`${reponse.status} ${await reponse.text()}`);
  }
  return reponse.json();
}

// Lecture
const { items } = await appeler("/contacts");
console.log(items.map((contact) => contact.name));

// Écriture (clé read-write)
const cree = await appeler("/contacts", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({
    contactType: "Entreprise",
    name: "Restaurant du Pont SA",
    isClient: true,
    email: "compta@restaurant-du-pont.example",
  }),
});
console.log(cree.id);
```

### 6.4 Agent IA / serveur MCP

Pour relier un agent IA, préférez le serveur MCP de Kesh (*Model Context Protocol*), servi sur `/mcp`. Il est désactivé par défaut. Il a ses propres clés `kesh_mcp_…` et des portées fines, et il journalise chaque appel. Une clé à validation requise ne laisse rien partir sans l'accord d'un Administrateur. Le manuel d'administration le décrit, chapitre *Le serveur MCP*.

Quand le serveur MCP est activé et que votre adresse est admise, `/mcp` refuse une clé d'API en `401`. Le corps est une erreur JSON-RPC `-32001` (« Non authentifié. »), avec `"id": null` : Kesh n'a pas lu la requête.

Un agent qui sait appeler une API HTTP peut aussi employer une clé d'API. Il lit alors tout ce que la clé ouvre, sans validation avant envoi ni journal des appels. Donnez-lui une clé `read`.

### 6.5 Quand l'appel échoue

| Réponse | Cause probable | Que faire |
|---------|----------------|-----------|
| `401 UNAUTHENTICATED` | la clé manque ou n'est pas valable (§ 2) | vérifiez l'en-tête, puis le statut de la clé (§ 3) |
| `403 API_KEY_READ_ONLY` | une clé `read` tente une écriture | créez une clé `read-write` |
| `403 FORBIDDEN` | le rôle du créateur ne permet pas l'opération | faites créer la clé par un utilisateur qui a le rôle voulu |
| `403 API_KEY_…_FORBIDDEN` | l'opération est fermée aux clés | faites l'opération avec une session (§ 4) |
| `400 VALIDATION_ERROR` | une valeur est refusée | lisez le champ `message` |
| `400`, `415` ou `422`, corps en texte | le JSON est mal écrit, l'en-tête `Content-Type: application/json` manque, ou un champ manque ou a un mauvais type | corrigez la requête |
| `423 SETUP_REQUIRED` | l'installation n'a encore aucun utilisateur | terminez l'installation dans l'interface web |

Le § 10 décrit le format des erreurs et les principaux codes.

---

## 7. Ressources disponibles

Les principales ressources accessibles via l'API (liste non exhaustive — toute route `/api/v1/*` de l'UI est consommable, **à neuf exceptions près, toutes neuf fermées aux clés API** : les routes d'administration (`403 API_KEY_ADMIN_FORBIDDEN`), **la consultation du journal d'audit** (`/api/v1/audit-log*`, `403 API_KEY_MANAGEMENT_FORBIDDEN`), **la suppression d'un import bancaire** (`DELETE /bank-imports/{id}`, `403 API_KEY_OPERATION_FORBIDDEN`, depuis la v0.13.2), **le changement de mot de passe** (`PUT /auth/password`, `403 API_KEY_OPERATION_FORBIDDEN`, depuis la v0.17.5), **le téléchargement des transactions PayPal par l'API** (`/api/v1/paypal-downloads*`, `403 API_KEY_OPERATION_FORBIDDEN`, depuis la v0.20.0) **le téléchargement des versements Stripe par l'API** (`/api/v1/stripe-downloads*`, même code, depuis la v0.20.0) **la création de groupes du plan** (`POST /accounts/groups`, même code, depuis la v0.20.0), **la pose en lot des codes TVA par défaut** (`POST /accounts/vat-defaults`, même code, depuis la v0.27.0) et **l'export de souveraineté** (`GET /api/v1/exports/global.zip`, même code, depuis la v0.26.0) — cf. §4 pour la fermeture, §10 pour les codes d'erreur) :

| Ressource | Lecture (`read`) | Écriture (`read-write`) |
|-----------|------------------|--------------------------|
| Identité de la clé | `GET /auth/me` | — |
| Plan comptable | `GET /accounts` ¹⁴ ¹⁵, `GET /accounts/export` ¹⁶ | `POST /accounts` ¹⁴, `PUT /accounts/{id}` ³ ¹⁴, `POST /accounts/{id}/freeze` ¹⁵, … |
| Contacts | `GET /contacts`, `GET /contacts/{id}`, `GET /contacts/{id}/account` (le compte d'un client, § « Le compte d'un client ») | `POST /contacts`, `PUT /contacts/{id}` (§ « Modifier un contact »), `PUT /contacts/{id}/archive`, `PUT /contacts/{id}/reactivate` (§ « Archiver et réactiver un contact »), … |
| Produits | `GET /products`, `GET /products/{id}` | `POST /products`, … |
| Factures | `GET /invoices`, `GET /invoices/{id}`, `GET /invoices/{id}/pdf` (`freeze=false` : sans figer, § « Le PDF d'une facture ») | `POST /invoices` (avec `external` : une facture émise ailleurs), `PUT /invoices/{id}`, `PUT /invoices/{id}/original-pdf` (le PDF d'origine, § « Le PDF d'origine d'une facture »), … ² |
| Écritures comptables | `GET /journal-entries`, `GET /journal-entries/{id}`, `GET /journal-entries/{id}/documents` (justificatifs, *depuis la v0.20.1*), `GET /journal-entry-documents` (pièces à rattacher) et `GET /journal-entry-documents/{docId}` (les octets d'une pièce) (*depuis la v0.32.0*, § « Les pièces jointes à une écriture ») | `POST /journal-entries` (refuse une écriture identique à une écriture de la même date, § « Saisir une écriture »), `PUT /journal-entries/{id}` ⁴, `PATCH /journal-entries/{id}/line-attributes` (codes TVA, comptes analytiques et libellé sans réécrire les lignes, *depuis la v0.27.0*, § « Modifier les attributs d'une écriture »), `DELETE /journal-entries/{id}` ⁴, `POST /journal-entries/conversions` (conversion entre devises, refuse une conversion dont une écriture est identique à une écriture de la même date, § « Écritures en devise »), `POST /journal-entries/vat-assistant` (propose les lignes codées d'un achat ou d'une vente sans rien écrire, § « Assistant de TVA », *depuis la v0.27.0*), `POST /journal-entries/{id}/documents` (joindre une pièce), `POST /journal-entry-documents/{docId}/attach` (rattacher) et `DELETE /journal-entry-documents/{docId}` (effacer) (*depuis la v0.32.0*, § « Les pièces jointes à une écriture »), … |
| Lettrages | `GET /letterings/{key}` ⁵ | `POST /letterings` ⁵, `DELETE /letterings/{key}` ⁵ |
| Postes ouverts et rapprochements proposés | `GET /accounts/{id}/open-items` ⁶, `GET /accounts/{id}/lettering-proposals` ⁶ | — (accepter une proposition : `POST /letterings`) |
| Taux de TVA | `GET /vat-rates` ¹ᵇ | — ¹ |
| Codes TVA ¹ᶜ | `GET /vat-codes`, `GET /vat-codes/proposal` (code proposé pour un compte à une date) (*depuis la v0.27.0*) | — ¹ |
| Activités TVA ¹ᶜᵇ | `GET /vat-activities`, `GET /vat-activities/{id}`, `GET /vat-activities/{id}/net-rates` (taux nets par année), `GET /vat-activities/{id}/code-proposal` (codes d'activité proposés), `GET /vat-activities/shares?year=` (parts des activités) (*depuis la v0.32.0*) | — ¹ |
| Paramètres TVA ¹ᵈ | `GET /vat-settings`, `GET /vat-settings/status` (*depuis la v0.27.0*) | — ¹ |
| Décompte de TVA ¹ᵉ | `GET /vat-periods/{year}` (périodes de l'année), `GET /vat-periods/{year}/{period}/form` (formulaire de décompte d'une période), `GET /vat-periods/{year}/{period}/form/export` (le formulaire en PDF, ses lignes comptées en CSV : `format` `pdf` ou `csv`), `GET /vat-periods/{year}/{period}/concordance` (concordance du formulaire et des comptes de TVA), `GET /vat-periods/{year}/{period}/xml` (le décompte au format XML eCH-0217 du portail de l'AFC : `submissionType` `1` ou `2`, `rounding` `cent` ou `fiveCents`) (*depuis la v0.27.0*) | — |
| Décomptes de TVA déposés | `GET /vat-returns?year=` (décomptes de l'année et statut de dépôt de chaque période), `GET /vat-returns/{id}`, `GET /vat-returns/{id}/lines`, `GET /vat-returns/{id}/xml` (le XML de l'instantané), `GET /vat-returns/annual-reconciliation?year=` (la concordance annuelle), `GET /vat-returns/{id}/documents` et `GET /vat-returns/{id}/documents/{docId}` (les pièces du dépôt) (*depuis la v0.27.0* ; § « Les décomptes déposés »), `GET /vat-returns/{id}/settlement` (l'écriture de décompte proposée ou passée, *depuis la v0.27.0* ; § « Comptabiliser un décompte ») | `POST /vat-returns` (brouillon, `kind: "annual"` pour la concordance annuelle), `POST /vat-returns/{id}/file` (dépôt), `DELETE /vat-returns/{id}` (brouillon seulement), `POST /vat-returns/{id}/corrections` (rectificatif), `POST /vat-returns/{id}/documents` (une pièce ; aucune suppression), `POST` et `DELETE /vat-returns/{id}/settlement` (comptabiliser, annuler la comptabilisation ; *depuis la v0.27.0*), `PUT /vat-returns/{id}/payment` (la référence RF et le montant à payer) et `GET /vat-returns/{id}/payment/proposal` (leur proposition d'après le PDF du portail, clés `read` admises ; *depuis la v0.27.0*, § « Référence de paiement et montant ») — Comptable et Administrateur ; `POST /vat-returns/{id}/reopen` (réouverture) — Administrateur, fermée aux clés |
| Échéancier de la TVA | `GET /vat-calendar?year=` (les échéances de l'année : remise et paiement de chaque période, corrections de l'exercice, acomptes, seuil de libération ; *depuis la v0.32.0* ; § « L'échéancier de la TVA ») | — |
| Acomptes de TVA | `GET /vat-instalments?year=` (les acomptes saisis de l'année, les acomptes légaux attendus, le reste à payer du décompte annuel ; *depuis la v0.32.0* ; § « Les acomptes du décompte annuel ») | `POST /vat-instalments`, `PUT /vat-instalments/{id}`, `DELETE /vat-instalments/{id}` — Comptable et Administrateur (*depuis la v0.32.0*) |
| Transition convenu ↔ reçu | `GET /vat-transitions/{year}` (les corrections de l'art. 106 OTVA proposées ; *depuis la v0.32.0* ; § « Transition convenu ↔ reçu ») | `POST /vat-transitions/{year}` (confirmer) — Comptable et Administrateur (*depuis la v0.32.0*) |
| Recodage TVA | `GET /vat-recoding/lines` (lignes sans code TVA et code proposé ; clés d'un Administrateur ou d'un Comptable, § « Recoder les écritures sans code TVA ») (*depuis la v0.27.0*) | `POST /vat-recoding/apply` (lot, `{ accepted, failed }`) (*depuis la v0.27.0*) |
| Appariement TVA | `GET /vat-recoding/pairings` (lignes de TVA sans code et lien base ↔ TVA proposé ; clés d'un Administrateur ou d'un Comptable, § « Apparier les lignes de TVA ») (*depuis la v0.27.0*) | `POST /vat-recoding/pairings/apply` (lot, `{ accepted, failed }`) (*depuis la v0.27.0*) |
| Comptes bancaires | `GET /bank-accounts` ⁹ ¹² | `POST /bank-accounts` ¹¹ ¹², `PUT /bank-accounts/{id}` ⁷ ¹², `PATCH /bank-accounts/{id}` (lien au grand livre) ¹², `DELETE /bank-accounts/{id}` (archivage), `POST /bank-accounts/{id}/close`, `POST /bank-accounts/{id}/reopen` ⁹, `POST /bank-accounts/{id}/opening-balance` ¹¹ |
| Imports bancaires | `GET /bank-imports`, `GET /bank-imports/{id}` | `POST /bank-imports/preview`, `POST /bank-imports` ⁸ ; `POST /bank-imports/manual/preview`, `POST /bank-imports/manual` (relevé saisi à la main, *depuis la v0.17.0*) ; `POST /paypal-imports` (relevé CSV d'un compte PayPal, *depuis la v0.20.0*, § « Le compte PayPal ») ; `POST /wise-imports` (relevés CSV d'un compte Wise, *depuis la v0.20.0*, § « Le compte Wise ») |
| Rapprochement PayPal | `GET /paypal/review` (*depuis la v0.20.0*, § « Rapprocher un compte PayPal ») | `POST /paypal/accept` |
| Exercices comptables | `GET /fiscal-years`, `GET /fiscal-years/{id}`, `GET /fiscal-years/{id}/closing-checks` ¹⁰, `GET /fiscal-years/{id}/exchange-rates` ¹³ | `POST /fiscal-years`, `PUT /fiscal-years/{id}`, `POST /fiscal-years/{id}/close` (la réouverture est fermée aux clés), `POST /fiscal-years/{id}/fx-revaluation/preview` et `POST /fiscal-years/{id}/fx-revaluation` ¹⁰ᵇ, `PUT /fiscal-years/{id}/rate-kinds` ¹³ |
| Cours de change ¹³ | `GET /exchange-rates`, `GET /exchange-rates/status`, `GET /exchange-rates/lookup`, `GET /exchange-rates/notices` (Comptable et Administrateur) | `POST /exchange-rates/fetch`, `PUT /exchange-rates/rates`, `POST /exchange-rates/rates/reset`, `POST /exchange-rates/notices/acknowledge` |
| Rapports | `GET /reports/balance-sheet`, `/reports/income-statement`, `/reports/trial-balance`, `/reports/journals`, `/reports/general-ledger`, `/reports/aged-receivables`, `/reports/project-expenses`, `/reports/project-return`, `/reports/homepage-summary`, et les exports `…/balance-sheet/export`, `…/income-statement/export`, `…/trial-balance/export`, `…/journals/export`, `…/general-ledger/export`, `…/project-expenses/export`, `…/project-return/export` (clés de tous les rôles) et `…/aged-receivables/export` (clés d'un Administrateur ou d'un Comptable) ; période des rapports d'un exercice : § « La période d'un rapport » (la balance âgée, arrêtée au jour même, et la synthèse de l'accueil ont la leur) | — |

*(Préfixe `…/api/v1` omis dans le tableau. Les corps de requête d'écriture peuvent différer des champs renvoyés en lecture : référez-vous aux formulaires correspondants de l'interface web pour les champs attendus.)*

¹³ *Depuis la v0.19.0* — voir « Cours de change » ci-dessous ; société multi-devises seulement (`409 MULTI_CURRENCY_DISABLED` sinon).

¹⁴ *Depuis la v0.23.0* — le **compte miroir** d'un compte (`mirrorAccountId`) : voir « Compte miroir » ci-dessous.

¹⁵ Le **gel d'un compte** (`frozenFullThrough`, `frozenAmountsThrough`) : voir « Geler un compte » ci-dessous. Sa levée, `POST /accounts/{id}/freeze/release`, est une route d'administration, fermée aux clés.

¹⁶ *Depuis la v0.27.0* — le plan imprimé (PDF) ou exporté (CSV) : voir « Imprimer le plan comptable » ci-dessous.

⁴ Depuis la v0.13.0 — voir « Modifier une écriture » et « Supprimer une écriture » ci-dessous.

⁵ Depuis la v0.13.0 — voir « Lettrer des lignes » ci-dessous.

⁶ Depuis la v0.13.0 — voir « Les postes ouverts d'un compte » ci-dessous.

⁷ *Depuis la v0.13.1* : les comptes bancaires portent un champ `description` (optionnel, 60 caractères au plus, `null` si absent) ; `PUT /bank-accounts/{id}` le remplace comme les autres champs — **l'omettre l'efface** ; la description ne peut contenir ni saut de ligne, ni tabulation, ni caractère de contrôle, invisible, de mise en page, d'usage privé ou non attribué : sinon `400 VALIDATION_ERROR` dont le message donne la position (1-based, en points de code, dans le texte reçu) et le point de code `U+XXXX` (au moins quatre chiffres hexadécimaux) du premier caractère fautif ; les blancs de bord retirés par le rognage ne sont pas jugés ; `PATCH` (lien au grand livre) ne le touche pas.

⁸ *Depuis la v0.13.2* : la **suppression** d'un import dont aucune transaction n'est rapprochée existe à l'interface web et n'est **pas** ouverte aux clés (§4). Un import supprimé disparaît des lectures, avec ses transactions ; et une fois **tous** les imports d'un compte bancaire supprimés — s'il ne lui reste aucune transaction —, ce compte peut s'archiver par `DELETE /bank-accounts/{id}`, sous ses autres conditions (`412 BANK_ACCOUNT_HAS_TRANSACTIONS` tant qu'une transaction subsiste). *Depuis la v0.13.3*, un compte qui a servi se retire plutôt de l'usage par sa **clôture** (note ⁹), sans rien supprimer ; la voie de l'archivage reste.

⁹ *Depuis la v0.13.3* — **clôture d'un compte bancaire** (lecture seule, historique conservé ; [#642](https://github.com/guycorbaz/kesh/issues/642)) :

- **Lecture.** Chaque compte porte `closedOn` — la date de clôture `AAAA-MM-JJ`, `null` pour un compte ouvert. `GET /bank-accounts` **n'en rend plus les comptes clos** par défaut ; `includeClosed=true` les ajoute (`includeArchived=true`, inchangé, ajoute les archivés — les deux se combinent). `GET /companies/current` ne rend que les comptes ni archivés ni clos, sans paramètre. Les lectures d'un compte clos restent ouvertes : `GET /bank-imports`, `GET /bank-imports/{id}`, `GET /reconciliation/proposals?bankAccountId=…` (liste vide), l'export global (`bank_accounts.csv`, colonne `closed_on`) et la sauvegarde.
- **`POST /bank-accounts/{id}/close`** — écriture (`read-write`), rôle Comptable, ouverte aux clés. Corps `{ "version", "closedOn"? }` ; `closedOn` absent → la date du jour, **à Zurich** (même entre minuit et deux heures du matin, depuis la v0.17.7) ; une année hors de `1000..=9999` est refusée en `400`. La date est informative : aucune autre borne. Réponse : le compte (`closedOn` posé, `version + 1`). Refus, dans l'ordre : `400` (forme), `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` (inexistant, autre société, **archivé**), `409 OPTIMISTIC_LOCK_CONFLICT`, `409 BANK_ACCOUNT_CLOSED` (déjà clos), `412 BANK_ACCOUNT_CANNOT_CLOSE_PRIMARY`, `412 BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS` (`details.pendingCount` — une transaction **rejetée** compte), `412 BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES` (`details.batchCount`, lots générés). Trace `bank_account.closed`.
- **`POST /bank-accounts/{id}/reopen`** — mêmes droits. Corps `{ "version" }`. Le compte ne redevient pas principal. Refus : `400`, `404` (comme ci-dessus), `409 OPTIMISTIC_LOCK_CONFLICT`, `409 BANK_ACCOUNT_NOT_CLOSED`. Trace `bank_account.reopened`, dont `details.before.closed_on` garde la date levée.
- **Écritures refusées.** Toute écriture qui vise un compte clos est refusée en **`409 BANK_ACCOUNT_CLOSED`** (`details.bankAccountId`), sans rien écrire : aperçu et création d'un import, aperçu et création d'un relevé saisi à la main *(depuis la v0.17.0)*, rapprochement manuel et ventilé, annulation d'un rapprochement, annulation d'un rejet, rattachement d'une transaction à un règlement et liste de ses candidats *(depuis la v0.13.4)*, rattachement d'une transaction à une écriture et liste de ses écritures candidates *(depuis la v0.17.0)*, règlement d'une facture client ou fournisseur par virement et son annulation, annulation d'une facture fournisseur payée par ce compte, création et confirmation d'un lot de paiement, `PUT`, `PATCH` et `DELETE /bank-accounts/{id}`. Pour les lots `POST /reconciliation/accept` et `/reject`, le refus est **par proposition**, dans `failed[]` en `200`, code `BANK_ACCOUNT_CLOSED`. **Exception** : l'**annulation** d'un lot de paiement généré (`POST /payment-batches/{id}/cancel` pour un lot jamais téléchargé, `cancel-declared` sinon) reste permise, comme la libération d'une facture (`…/items/{supplierInvoiceId}/release`) et le téléchargement du fichier.
- *Depuis la v0.13.4* — **une écriture déjà en cours au moment de la clôture** ([#651](https://github.com/guycorbaz/kesh/issues/651)) ne passe pas sur le compte clos : ou bien elle est refusée en `409 BANK_ACCOUNT_CLOSED`, sans rien écrire, ou bien elle se termine avant, et la clôture la voit (elle peut alors être refusée elle-même, par exemple en `412 BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS` si l'écriture a remis une transaction en attente). Pour une intégration, un import peut être refusé **après** l'envoi du fichier (analyse comprise) : rouvrir le compte, puis renvoyer le fichier. La clôture peut **attendre** quelques instants qu'une écriture en cours sur le compte se termine. Réciproquement, l'annulation d'un rapprochement (`POST /reconciliation/transactions/{id}/cancel`) peut attendre une clôture en cours en gardant le verrou de réconciliation du compte : pendant ce temps, les autres gestes de réconciliation sur le même compte (acceptation, rejet, rapprochement manuel ou ventilé, annulation d'un rejet, annulation d'un autre rapprochement, rattachement d'une transaction à un règlement *(depuis la v0.13.4)*) peuvent être refusés en `409 RECONCILIATION_ACCOUNT_LOCKED` au bout de 5 secondes — les renvoyer. *(Jusqu'à la v0.13.3, une telle écriture pouvait encore aboutir sur le compte clos.)*

¹⁰ *Depuis la v0.13.4* — **contrôles préalables à la clôture** (`GET /fiscal-years/{id}/closing-checks`, [#232](https://github.com/guycorbaz/kesh/issues/232)) : lecture seule, **tout rôle**, clés `read` comprises. `404` si l'exercice n'existe pas ou appartient à une autre société. Rien n'est écrit ni verrouillé : toutes les lectures voient la base au même instant, et la réponse ne bloque rien par elle-même — deux contrôles sont `blocking` parce que la clôture (`POST /fiscal-years/{id}/close`) refuse dans ces cas : `409 EARLIER_FISCAL_YEAR_OPEN` et, *depuis la v0.19.0*, `409 FOREIGN_ACCOUNTS_NOT_REVALUED`. Réponse `200` :

```json
{ "fiscalYearId": 7, "fiscalYearName": "Exercice 2026", "startDate": "2026-01-01", "endDate": "2026-12-31",
  "checks": [ { "code": "PENDING_BANK_TRANSACTIONS", "severity": "warning", "status": "attention",
                "count": 4, "details": { "accounts": [ { "bankAccountId": 3, "name": "UBS", "count": 4, "rejectedCount": 1, "provider": null } ] } },
              … ] }
```

- `checks` porte **toujours neuf** contrôles *(sept jusqu'à la v0.17.0, huit jusqu'à la v0.18.0)*, mono-devise compris, dans cet ordre : `EARLIER_FISCAL_YEAR_OPEN` (`blocking` ; `details.fiscalYear` = le plus ancien exercice antérieur ouvert, `{id, name}`, ou `null`), `PENDING_BANK_TRANSACTIONS` (`warning` ; transactions `pending` dont la date de comptabilisation bancaire est dans l'exercice, par compte, `rejectedCount` = celles écartées des propositions, `provider` = le prestataire dont le compte est le solde (`"paypal"`, `"stripe"`, `"wise"`), `null` sinon *(ajout additif, depuis la v0.20.0)*), `BANK_STATEMENT_AT_YEAR_END` (`warning` ; `details.accounts` = comptes en défaut, `reason` `MISSING` \| `ENDS_BEFORE_YEAR_END` \| `GAP`, avec `statementDate`, `statementClosingBalance`, `ledgerBalanceAtStatement`, `gap` ; `details.notCheckable` = comptes examinés mais non vérifiables, `reason` `NOT_COMPARABLE` \| `NO_BALANCE_STATEMENT`, **sans effet sur le statut**), `DRAFT_INVOICES` (`info` ; factures client en brouillon datées dans l'exercice — les avoirs ne sont pas examinés, Kesh les émettant sans brouillon — ; au plus 20 `{id, label, date}`, par date puis par `id`), `IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE` (`info` ; les documents à traiter, avec ou sans QR-code depuis la v0.14.0 ; ⚠️ **non borné à l'exercice** : un document importé n'a que sa date d'import), `INCONSISTENT_ENTRIES` (`anomaly` ; `details.countByReason` par motif `UNBALANCED`, `TOO_FEW_LINES`, `DATE_OUTSIDE_ITS_YEAR`, `OTHER_YEAR_DATED_INSIDE` — une écriture peut compter sous deux motifs — et au plus 20 `{id, entryNumber, entryDate, fiscalYearName, reasons}`), `NEXT_FISCAL_YEAR` (`info` ; `attention` quand aucun exercice ne suit ; `details.fiscalYear` = `{id, name, startDate, status}` du suivant, c'est-à-dire du premier exercice qui commence après la fin de celui-ci, même après un trou d'une année), puis, **en dernier** *(depuis la v0.17.0 — les sept premiers gardent leur rang)*, `DRAFT_SUPPLIER_INVOICES` (`info` ; factures fournisseur en **brouillon** datées dans l'exercice — un brouillon n'est pas au journal, seule la clôture le signale ; même forme que `DRAFT_INVOICES` : au plus 20 `{id, label, date}`, par date puis par `id`, `label` = « numéro — fournisseur », ou le fournisseur seul sans numéro), puis, **en dernier** *(depuis la v0.19.0 — les huit premiers gardent leur rang)*, `FOREIGN_ACCOUNTS_NOT_REVALUED` (`blocking` ; `attention` quand un compte de bilan en devise a, au cours de clôture retenu par la société, un écart non nul — archivé ou non imputable compris —, ou que sa devise n'a pas de cours alors qu'il porte un solde ; `details.accounts` = au plus 20 `{accountId, number, name, currency, delta, reason}`, par numéro, `reason` `NOT_REVALUED` (`delta` = l'écart en débit net, `null` si le calcul sort des bornes) \| `RATE_UNAVAILABLE` (`delta` `null`) \| `NOT_POSTABLE` (compte actif, à solde, devenu non imputable : il ne se réévalue pas tant qu'il ne l'est plus, et bloque la clôture ; `delta` comme pour les deux autres cas) ; exercice mono-devise : toujours `ok`).
- `status` vaut `ok` ou `attention` ; `count` compte les points relevés — **tous**, alors que les listes de `DRAFT_INVOICES`, `INCONSISTENT_ENTRIES`, `DRAFT_SUPPLIER_INVOICES` et `FOREIGN_ACCOUNTS_NOT_REVALUED` s'arrêtent à 20 (le `details` du `409 FOREIGN_ACCOUNTS_NOT_REVALUED` de la clôture porte la même liste, sans le nombre : il se lit sur le contrôle) ; pour `EARLIER_FISCAL_YEAR_OPEN` et `NEXT_FISCAL_YEAR`, `1` en `attention`, `0` sinon. Les codes sont stables ; un contrôle neuf serait un changement de contrat annoncé ici.
- `count` de `FOREIGN_ACCOUNTS_NOT_REVALUED` compte **tous** les comptes concernés ; sa liste s'arrête à 20.
- Montants en chaînes décimales. L'écart `gap` est arrondi au centime (livres et relevé arrondis d'abord, demi loin de zéro) ; c'est le même que `statementGap` de `GET /bank-accounts`, `null` s'il est nul ou ne se calcule pas.

¹⁰ᵇ *Depuis la v0.19.0* — **réévaluation de fin d'exercice des comptes en devise** : écriture (`read-write`), rôles Comptable et Administrateur (Consultation : `403`, aperçu compris — c'est un `POST`), ouvertes aux clés `read-write`. Exercice multi-devises et ouvert seulement.

- **`POST /fiscal-years/{id}/fx-revaluation/preview`** — l'aperçu, **n'écrit rien**. Corps `{ "rates"?: { "USD": "0.91193", … }, "accountIds"?: [ … ] }`, cours **par unité** en chaînes décimales. Réponse `200` : `closingRateKind` (`day` \| `month`, réglé à l'écran *Cours de change* ou par `PUT /fiscal-years/{id}/rate-kinds`), `rates[]` par devise (`currency`, `rate`, `rateKind` `day` \| `month` \| `request`, `rateDate`, `defaultKind`, `defaultRate` et `defaultSource` — le cours **retenu par la société** de la résolution par défaut et sa source brute, `afc`, `manual` ou autre —, `overridden`, `sourceDate` d'un cours journalier `afc`), `lines[]` par compte de bilan en devise (`accountId`, `accountNumber`, `accountName`, `accountType`, `currency`, `archived`, `selectable`, `selected`, `reason` `ACCOUNT_ARCHIVED` \| `ACCOUNT_NOT_POSTABLE` \| `RATE_UNAVAILABLE` \| `null`, `deviseNet` et `chfNet` cumulés depuis l'origine en **débit net**, `rate`, `targetChf`, `delta`, `counterpartAccountId`/`Number`/`Name`, `fxAccountsOrigin` `own` \| `company`, `label` de l'écriture prévue, `previousRevaluationTotal` et `previousEntryIds` — les réévaluations déjà passées dans l'exercice —, `revaluationTotalAfter`), `totals { gains, losses }`, `preselectionTruncated` (sans `accountIds`, au-delà de 498 comptes), `blockers[] { code, message, details }` — ce que la passation refuserait, sans refus ici : `EARLIER_FISCAL_YEAR_OPEN`, `LATER_FISCAL_YEAR_CLOSED`, `PERIOD_LOCKED`, `RATE_UNAVAILABLE` (un compte de `accountIds` dont la devise n'a pas de cours, une fois par devise, `details { currency, month }`), `FX_ACCOUNT_INVALID` (un par compte sélectionné fautif), `FX_VALUE_OUT_OF_RANGE` (un par compte sélectionné dont le calcul sort des bornes, `details { currency, accountId }` : l'aperçu se charge, la passation refuserait).
- **`POST /fiscal-years/{id}/fx-revaluation`** — la passation : `{ "rates"?, "accountIds" }`. Le serveur recalcule, sans se fier à l'aperçu, et passe **une écriture `OD` de deux lignes par compte** à écart non nul, datée du dernier jour de l'exercice (son libellé dit « (réalisé) » quand le compte n'a plus de solde en devise, « (non réalisé) » sinon), toutes dans une transaction : la ligne du compte réévalué à montant en devise `0` et source `revaluation`, la contrepartie sur le compte de gains (écart positif) ou de pertes (écart négatif) — ceux du compte s'il en a de propres, sinon ceux de la société. Réponse `200 { "entryIds": [ … ] }`, par numéro de compte ; aucun écart : `{ "entryIds": [] }`, sans trace. Une devise sélectionnée absente de `rates` prend le cours retenu par la société, selon le genre de clôture (`day` : jour, sinon mois ; `month` : mois seul). Rejouable : un second passage ne passe que le résidu. Trace `fx_revaluation.posted` (écritures, cours, source et genre par devise), au nom de la clé qui appelle.
- **Refus**, une seule raison, la plus bloquante d'abord : `404` (exercice inconnu ou d'une autre société), `409 MULTI_CURRENCY_DISABLED` (`details.fiscalYearId`), `400 FISCAL_YEAR_CLOSED`, `400 FX_RATE_INVALID` (`details.currency` — un cours hors bornes, ou une devise d'aucun compte de `accountIds` ; plus de 100 devises : `details.reason: "tooMany"`), `400 FX_REVALUATION_ACCOUNT_INVALID` de forme (`details.reason` `empty` \| `duplicate` \| `tooMany` — plus de 498 —, `details.accountIds` tels que reçus, vide pour `tooMany`), `404 RATE_UNAVAILABLE` (passation : un compte **admissible** sans cours par défaut ni cours reçu), puis, sous verrou : `400 FISCAL_YEAR_CLOSED` (relu), `409 EARLIER_FISCAL_YEAR_OPEN`, `400 FX_ACCOUNT_INVALID`, `400 FX_REVALUATION_ACCOUNT_INVALID` `notEligible` (compte d'une autre société, inexistant, ou hors des comptes admissibles), `409 OPTIMISTIC_LOCK_CONFLICT` (genre de clôture changé : relire l'aperçu), `404 RATE_UNAVAILABLE` (devise d'un compte devenue sans cours), `400 FX_VALUE_OUT_OF_RANGE` (`details { currency, accountId }`), `400 LATER_FISCAL_YEAR_CLOSED`, `409 ACCOUNT_FROZEN` (gel complet d'un compte d'une écriture prévue, à la date de passation, *depuis la v0.27.0*), `400 PERIOD_LOCKED`, `409 ACCOUNT_FROZEN` (gel des montants). L'aperçu juge `notEligible` sans verrou, aussitôt après `FX_RATE_INVALID` ; ses `blockers[]` **n'annoncent pas** le gel : le refus vient à la passation.
- **Livres tenus ailleurs, importés par l'API** : la réévaluation des livres d'origine ne s'importe pas en écritures (sa ligne à montant en devise nul n'a de forme admise que `revaluation`, refusée par `POST /journal-entries`) ; elle se **repasse** par cette route, à la fin de l'exercice importé, avec les cours de clôture des livres d'origine dans `rates` et les comptes qu'ils réévaluaient dans `accountIds`. Un cours de `rates` différent du cours retenu par la société laisse la clôture refusée (`409 FOREIGN_ACCOUNTS_NOT_REVALUED`) : récupérer le cours du jour de clôture (`POST /exchange-rates/fetch`), ou le saisir comme cours de la société (`PUT /exchange-rates/rates`) — § « Cours de change ».
- Aucun outil MCP ne porte l'aperçu ; les écritures passées se lisent par `kesh_ecritures` et `kesh_ecriture`.

¹¹ *Depuis la v0.17.6* — **solde d'ouverture d'un compte bancaire** ([#533](https://github.com/guycorbaz/kesh/issues/533)), par le mécanisme du complément des soldes de départ (`POST /opening-balances/complete`), qui l'admet ici même dans une société **sans écriture** :

- **`POST /bank-accounts`** accepte `openingBalance: { "amount", "side" }`, facultatif — `amount` chaîne décimale positive d'au plus quatre décimales, `side` `"debit"` (le solde du relevé en votre faveur, porté au débit du compte lié) ou `"credit"` (un découvert, porté au crédit). Absent, `null`, ou de montant vide ou `"0"` : rien ne change, la réponse est celle d'avant. Présent : exige `journalAccountId` (`400 VALIDATION_ERROR` sinon) ; montant mal formé : `400 OPENING_COMPLEMENT_INVALID_AMOUNT` ; `side` absent ou inconnu : `400 VALIDATION_ERROR`. Dans **la même transaction** que le compte, Kesh passe une écriture OD « Solde d'ouverture — *nom du compte* » (langue comptable) : le compte lié au sens donné, la contrepartie sur le compte de rôle `RetainedEarnings`, datée du premier jour du premier exercice s'il est ouvert et hors période verrouillée, sinon du jour, **à Zurich** (même entre minuit et deux heures du matin, depuis la v0.17.7), dans l'exercice ouvert qui le couvre. La réponse `201` est le compte, plus **`openingEntry: { id, entryNumber, entryDate, fiscalYearId }`** (champ additif, absent sans écriture). Un refus du complément sort tel quel (`409 OPENING_COMPLEMENT_ACCOUNT_MOVED`, `…_NO_OPEN_FISCAL_YEAR` — aussi quand aucun exercice n'existe —, `…_DATE_LOCKED`, `…_NO_RETAINED_EARNINGS`, `…_RETAINED_EARNINGS_NOT_POSTABLE` ; `400 …_RETAINED_EARNINGS_LINE` si le compte lié est le compte de report ; `400 LATER_FISCAL_YEAR_CLOSED` si un exercice postérieur à celui de l'écriture est clôturé, cas des seules données antérieures à la v0.13.0) et **rien n'est écrit** : ni compte, ni écriture, ni démotion de l'ancien principal — ni sur une erreur survenue après l'écriture, que la transaction défait aussi. Traces : `journal_entry.created`, et `bank_account.created` porte `details.opening_entry_id`.
- **`POST /bank-accounts/{id}/opening-balance`** — écriture (`read-write`), rôle Comptable, ouverte aux clés. Corps `{ "amount", "side" }` (montant nul refusé). Réponse `201` : `{ id, entryNumber, entryDate, fiscalYearId }`. Refus, dans l'ordre : `400` (forme), `404` (inexistant, autre société, archivé), `409 BANK_ACCOUNT_CLOSED`, `412 BANK_ACCOUNT_NOT_CONFIGURED` (aucun compte lié), `400 BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` (le compte lié est le compte débiteurs ou créanciers désigné), puis ceux du complément ci-dessus — et, le compte lié n'étant pas recontrôlé comme à la création, `400 OPENING_COMPLEMENT_ACCOUNT_INVALID` (compte lié devenu inactif ou non imputable) ou `400 OPENING_COMPLEMENT_NOT_BALANCE_ACCOUNT` (compte lié retypé en compte de résultat). Traces `journal_entry.created` et `bank_account.opening_balance_entered` (`details.opening_entry_id`, `details.journal_account_id`).
- Une fois une telle écriture passée, `POST /opening-balances` est refusé (`409 ILLEGAL_STATE_TRANSITION` ; `GET /opening-balances/status` rend `reason: "ALREADY_HAS_ENTRIES"`) : l'ouverture se poursuit compte par compte, par `POST /opening-balances/complete`.
- **Nom de la banque borné** : un `bankName` de plus de 255 caractères (en caractères, non en octets) est refusé en `400 VALIDATION_ERROR` à la création (`POST /bank-accounts`), au remplacement (`PUT /bank-accounts/{id}`) et à l'étape bancaire de l'assistant (`POST /onboarding/bank-account`, réservée à l'interface) ; il échouait en `500`.

¹² *Depuis la v0.17.6* — **un compte sans IBAN** ([#972](https://github.com/guycorbaz/kesh/issues/972)) :

- **Lecture, changement additif.** Chaque compte de `GET /bank-accounts`, de `GET /companies/current` (`bankAccounts[]`) et de la réponse des écritures (`POST`, `PUT`, `PATCH`, `DELETE`, `close`, `reopen`) porte deux champs neufs : **`accountKind`** (`"bank"` ou `"credit_card"`) et **`cardLast4`** (les quatre derniers chiffres d'une carte, `null` pour un compte bancaire). **`iban` devient nullable** : `null` pour un compte sans IBAN — une carte de crédit. Un client qui lisait `iban` comme une chaîne toujours présente doit tolérer `null`. Tous les comptes existants sont `"bank"` et gardent leur IBAN.
- **Créer une carte de crédit** (*depuis la v0.17.6*). `POST /bank-accounts` reçoit deux champs facultatifs : **`accountKind`** (`"bank"` par défaut — un corps de la v0.17.5 passe inchangé — ou `"credit_card"`) et **`cardLast4`** (quatre chiffres ASCII exactement ; absent, `null` ou `""` valent absent). `iban` devient facultatif dans le corps. Une **carte** : `iban`, `qrIban` absents ou nuls et `isPrimary` faux, sinon **`400 CREDIT_CARD_FIELD_NOT_ALLOWED`** (`details.field` : `iban` \| `qrIban` \| `isPrimary`) ; `journalAccountId` **obligatoire** et de type **passif**, sinon **`400 CREDIT_CARD_LEDGER_MUST_BE_LIABILITY`** (`details.accountId`, `null` sans lien) — sauf une carte **sans** `journalAccountId` qui porte un `openingBalance` non nul : la forme du solde passe avant, et elle reçoit le refus du solde, `400 VALIDATION_ERROR` (note ¹¹) ; `cardLast4` d'une autre forme → `400 VALIDATION_ERROR`. Un **compte bancaire** garde ses règles : IBAN absent ou `null` → `400 VALIDATION_ERROR`, comme en 0.17.5 ; `cardLast4` fourni → **`400 BANK_ACCOUNT_FIELD_NOT_ALLOWED`** (`details.field = "cardLast4"`). Réponse `201` : le compte, `iban` et `qrIban` `null` pour une carte. Trace `bank_account.created` : `account_kind` et `card_last4_present` (jamais les chiffres).
- **Le numéro complet d'une carte n'est jamais accepté.** Pour les deux types, à la création et au `PUT`, un nom (`bankName`) ou une description qui contient un numéro de carte complet est refusé en **`400 CARD_NUMBER_NOT_ALLOWED`** (`details.field` : `bankName` \| `description`) ; à l'assistant (`POST /onboarding/bank-account`), le nom de la banque (`bankName`) ou la description (`description`). Un numéro complet envoyé dans `cardLast4` d'une carte rend le même code, `details.field = "cardLast4"`. Reconnu : une suite entière (ni chiffre ni lettre collés à ses bords) de 13 à 19 chiffres, d'un bloc ou groupés 4-4-4-4, 4-4-4-4-3, 4-6-5 ou 4-6-4 sous un séparateur unique (espace, espace insécable U+00A0 ou U+202F, tiret), au préfixe d'un réseau cohérent avec la longueur, et dont la somme de Luhn est juste. Un IBAN **valide** est écarté d'abord, même écrit `CH 48…` d'un bloc ; une référence QR, un téléphone ou une date passent. La garde protège d'une saisie accidentelle, ce n'est pas un filtre ; passent notamment : un numéro suivi ou précédé d'autres chiffres sous un séparateur unique, même différent (sa date, son CVC, une référence), un autre séparateur (point, tabulation, espaces U+2007, U+2009, U+200B, tiret U+2013), des chiffres pleine chasse, une lettre collée à un bord, un groupement absent de la liste (American Express 4-4-4-3), Diners en seize chiffres, un numéro coupé entre `bankName` et `description` (chaque champ est contrôlé seul).
- **Modifier une carte.** `PUT /bank-accounts/{id}` : `accountKind` facultatif — absent, il vaut le **type courant** ; présent et différent → **`400 BANK_ACCOUNT_KIND_IMMUTABLE`**. Pour **tout** compte, après `version < 1` (`400`), le compte est lu d'abord : un id inconnu, d'une autre société ou archivé rend `404` avant tout refus de forme qui dépend du type — un `PUT` d'un id inconnu au corps mal formé rendait `400` jusqu'à la v0.17.5, il rend `404`. Pour une carte, les mêmes refus qu'à la création ; **remplacement complet** : `cardLast4` absent **efface** les quatre chiffres, comme la description. `PATCH /bank-accounts/{id}` qui délie une carte ou la lie à un compte qui n'est pas un passif (actif — compte débiteurs et actif non imputable compris —, charge, produit) → `400 CREDIT_CARD_LEDGER_MUST_BE_LIABILITY`, rien n'est écrit : le type du compte bancaire est lu avant le contrôle du compte lié, et ce refus vient avant les refus de la transaction ; un passif non imputable ou désigné compte créanciers rend, lui, `ACCOUNT_NOT_POSTABLE` ou `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT`. Seule exception : un retypage concurrent, vu sous verrou, rend le même code **après** `409 OPTIMISTIC_LOCK_CONFLICT` et `409 BANK_ACCOUNT_CLOSED`. Traces `bank_account.updated` : `account_kind` et `card_last4_present` dans `before` et `after`.
- **Retypage d'un compte lié.** `PUT /accounts/{id}` qui change le type d'un compte lié à un compte bancaire **non archivé** vers un type que ce lien n'admet plus (une carte : passif seulement ; un compte bancaire : actif ou passif) → **`409 ACCOUNT_LINKED_TO_BANK_ACCOUNT`** (`details.bankAccountId`, `details.bankAccountName`), rien n'est écrit, `confirmAccountRetype` n'y change rien. *Depuis la v0.17.6*, cette route est rejouée sur interblocage.
- **Règlement client.** `POST /invoices/{id}/settlements` par virement sur une carte → **`400 SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`** (`details.bankAccountId`), rien n'est écrit. Le paiement d'une facture fournisseur depuis une carte (`POST /supplier-invoices/{id}/pay`) est accepté : D créanciers / C passif de la carte. ⚠️ **Rupture du contrat (v0.29.0, provisoire)** : `POST /reconciliation/accept` refuse aussi une transaction de carte pour une facture client, `type: "invoice"` ou `"invoice_group"` : `200`, `failed[]` porte `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` (`details.bankAccountId`), rien n'est écrit ; `GET /reconciliation/proposals` ne propose aucune facture client au crédit d'une carte, et `GET /reconciliation/transactions/{id}/group-candidates` rend `candidates: []`. Les propositions fournisseur d'une carte ne changent pas.
- **Refus nommés, fondés sur l'IBAN du compte** (absent, non suisse, QR-IBAN ; non sur le type) : `POST /payment-batches` sur un compte sans IBAN → **`409 PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN`** (`details.bankAccountId`), rien n'est écrit — un `pain.001` exige l'IBAN du débiteur ; `GET /payment-batches/{id}/pain001` rend le même refus au premier téléchargement (ensuite, le fichier gardé est rendu sans relire le compte). `POST /bank-imports/preview` et `POST /bank-imports` d'un fichier **CAMT.053** sur un compte sans IBAN → **`422 BANK_IMPORT_CAMT_NEEDS_IBAN`** (`details.bankAccountId`), après les refus du compte (`404` archivé, `409 BANK_ACCOUNT_CLOSED` clos) et la détection du format, avant le hash, l'empreinte d'aperçu et l'analyse du fichier ; un **CSV** et un relevé saisi à la main sont acceptés sur le même compte. Dans l'aperçu d'un CSV, `selectedStatement.accountIban` vaut alors `null`. Le fichier désigne la banque du compte débité par son numéro de clearing (IID), lu dans l'IBAN : `POST /payment-batches` sur un compte dont l'IBAN n'est ni suisse ni liechtensteinois → **`409 PAYMENT_BATCH_ACCOUNT_NOT_SWISS`**, sur un compte dont l'IBAN est un QR-IBAN → **`409 PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN`** (`details.bankAccountId` dans les deux cas, rien n'est écrit) ; ces deux refus ne se rendent **qu'à la création** : `GET /payment-batches/{id}/pain001` ne les rend jamais.
- **Empreinte d'aperçu.** Un compte sans IBAN y entre avec un IBAN `null`, distinct de toute chaîne ; l'empreinte d'un compte bancaire est inchangée depuis la v0.13.2 (§ *Importer un relevé — l'empreinte d'aperçu*).
- **Export et sauvegarde.** `bank_accounts.csv` : `iban` vide pour un compte sans IBAN, colonnes `account_kind` et `card_last4` **en fin de ligne**. Une sauvegarde 0.17.6 n'est pas importable dans une version antérieure (`409 IMPORT_VERSION_INCOMPATIBLE`) ; une sauvegarde 0.17.5 s'importe dans la v0.17.6, ses comptes y deviennent `"bank"`.
- **Un compte sans IBAN n'est jamais le compte principal** (celui de la QR-facture) : le schéma le refuse.

**Le plan comptable dit quels comptes se lettrent** *(depuis la v0.13.0)* : chaque compte de `GET /accounts` — archivés compris — et des réponses de `POST /accounts`, `PUT /accounts/{id}`, `PUT /accounts/{id}/archive` et `PUT /accounts/{id}/reactivate` porte `letterable` (booléen) : vrai pour un compte d'actif ou de passif qu'aucun compte bancaire — archivé compris — ne désigne. Le **Grand livre**, `GET /reports/general-ledger`, porte depuis la v0.13.0 `letteringCode` par ligne (le code du groupe de lettrage, `null` si la ligne est ouverte) ; ses exports CSV et PDF sont inchangés.

**La synthèse de l'accueil** *(depuis la v0.17.5, [#918](https://github.com/guycorbaz/kesh/issues/918))* : `GET /reports/homepage-summary`, ouverte à tous les rôles et aux clés en lecture, sans trace au journal d'audit, rend les chiffres des graphiques de la page d'accueil. **Sans paramètre**, c'est pour l'exercice **ouvert** qui couvre la date du jour, **à Zurich** (même entre minuit et deux heures du matin, depuis la v0.17.7 : à 00 h 30 le 1er janvier, l'accueil lit le nouvel exercice). `state` vaut `open`, ou `noOpenFiscalYear` — **toujours en `200`** — quand aucun exercice ne couvre ce jour ou que celui qui le couvre est clos : `fiscalYear` est alors `null`, les listes vides, les montants à `"0"`, sans bascule sur un autre exercice (sans paramètre). **Deux paramètres facultatifs** *(depuis la v0.26.0, [#1951](https://github.com/guycorbaz/kesh/issues/1951))*, exclusifs l'un de l'autre, choisissent l'exercice ; sans eux la réponse est inchangée. `fiscalYearId=N` rend la synthèse de l'exercice `N`, **clos ou ouvert, passé ou à venir** : `state` vaut alors `open` (le mot veut dire « une synthèse est rendue »), les mois sont ceux de l'exercice. `defaultFiscalYear=true` fait appliquer par le serveur la règle de l'accueil : l'exercice qui couvre le jour de Zurich, **clos ou non**, sinon le **dernier exercice terminé** (la `endDate` la plus récente avant le jour) ; si aucun n'existe ou si tous commencent après le jour, `state` vaut `noOpenFiscalYear`, comme sans paramètre. `defaultFiscalYear=false` équivaut à l'absence du paramètre (avec `fiscalYearId`, l'exercice demandé est rendu). Les deux ensemble (`defaultFiscalYear=true` et `fiscalYearId`) : `400 VALIDATION_ERROR`, sans lecture. Refus de `fiscalYearId` : `0` ou négatif, `400 VALIDATION_ERROR` (JSON) ; exercice inconnu **ou d'une autre société**, `404 FISCAL_YEAR_NOT_FOUND`, le même corps pour les deux ; **un paramètre mal formé** (`fiscalYearId=abc`, `defaultFiscalYear=oui`, seules les valeurs `true` et `false` sont lues) est refusé par l'extracteur de requête d'axum en `400` **au corps texte brut**, non en JSON. Dans tous les cas, `asOf` reste le jour de Zurich de la requête : jamais une borne de l'exercice rendu. Aucun refus n'écrit. `months` porte un élément par mois civil touché par l'exercice, y compris les mois à venir (`month` `AAAA-MM`, `from` et `to` bornés à l'exercice, `revenues`, `expenses`) : autant de mois que l'exercice en couvre, et non douze. Les montants sont en chaînes décimales et **signés** : un avoir reste compté, à son mois, en revenus négatifs. Une écriture et sa contre-passation **du même exercice** s'écartent toutes deux ; si l'une porte une date hors des bornes de l'exercice, elle n'est pas lue et l'autre reste comptée ; une paire à cheval sur deux exercices reste comptée de part et d'autre, si bien que `totalRevenues` et `totalExpenses` égalent ceux de `GET /reports/income-statement` pour cet exercice **quand aucun compte miroir ne s'y applique** : l'accueil reste sur les soldes réels, le compte de résultat rend la présentation des comptes miroirs (ci-dessous) ; le résultat net est le même des deux côtés. `expensePosts` porte au plus cinq comptes de charges de solde positif, du plus gros au plus petit, puis par numéro (`accountId`, `number`, `name`, `amount`, `share`, le pourcentage à une décimale, arrondi sans redressement de la somme à 100) ; `otherExpenses` (`amount`, `share`, `accountCount`) réunit les suivants, `null` s'il n'y en a pas ; `expensePostsBase` est la base des pourcentages ; `creditBalanceExpenseAccounts` compte les comptes de charges au solde créditeur, écartés de ces parts. Un compte à solde nul ne paraît nulle part. Kesh ne passe aucune écriture de clôture, il n'y en a donc aucune à écarter.

**Le Grand livre et les fins d'exercice** *(depuis la v0.16.0, [#777](https://github.com/guycorbaz/kesh/issues/777), [#778](https://github.com/guycorbaz/kesh/issues/778))* : sur un compte de produits ou de charges (`accountType` `Revenue` ou `Expense`), `GET /reports/general-ledger` pose une rupture (`fiscalYearBreaks`) à chaque **changement d'exercice** dans la période — entre deux lignes du compte, et aussi avant la première ligne et après la dernière (ci-dessous) —, et le solde progressif y repart de zéro. Il y en a une par changement : un exercice intermédiaire où le compte n'a aucune ligne n'en donne pas (son solde est nul). L'`opening` appartient à l'exercice qui contient `from` : si la première ligne tombe dans un exercice suivant, une rupture la précède, datée du jour de cette ligne, qui clôt l'ouverture. Une fin d'exercice franchie après la dernière ligne de la période donne une rupture rendue sur la seule dernière page (celle qui porte la dernière ligne, ou la première si la période n'en a aucune), datée du **premier jour** de l'exercice en cours à `to`. Quand la période franchit une fin d'exercice, `closing` est le **solde de l'exercice en cours à `to`** — le dernier solde progressif, ruptures comprises, `0` si cet exercice n'a aucune ligne dans la période — et non plus `opening` plus les mouvements ; le cumul de la période reste dans `totalDebit` et `totalCredit`, et, **sur une lecture entière** — toutes les pages réunies, `lineCount` disant combien de lignes ; sans `limit`, une page en porte au plus 500 —, `closing` égale `opening` + mouvements − la somme des `closingBalance` des ruptures. Une page ne porte que les ruptures franchies dans ses propres lignes (plus, sur la dernière, la rupture finale) : l'identité ne se vérifie pas page par page. Un compte d'actif ou de passif n'a jamais de rupture, et sa clôture reste `opening` plus les mouvements. L'export CSV écrit désormais chaque rupture comme une ligne (libellé « Clôture de l'exercice — le solde repart de zéro », sans débit ni crédit, le solde de l'exercice clos dans `SoldeProgressif`).

**Les justificatifs des écritures** *(depuis la v0.20.1, [#1607](https://github.com/guycorbaz/kesh/issues/1607))* : chaque écriture de `GET /reports/journals` (`journals[].entries[]`) et chaque ligne de `GET /reports/general-ledger` (`sections[].lines[]`) porte `hasDocuments: true` quand l'écriture a **au moins un justificatif** — le PDF d'une facture client (son écriture de vente, ou un règlement de cette facture, partiel ou total, groupé compris), celui d'un avoir, le document d'une facture fournisseur (son achat ou son règlement), la facture concernée par une écriture de transition de TVA (client : son PDF ; fournisseur : son document ; *depuis la v0.32.0*), une pièce du dépôt d'un décompte de TVA (son écriture de décompte, *depuis la v0.27.0*), ou un fichier joint à l'écriture elle-même (`entryDocument`, *depuis la v0.32.0*) ; le champ est **absent** sinon, si bien que le JSON d'une écriture sans justificatif ne change pas. Une écriture lue dans plusieurs sections du grand livre le porte dans chacune. Les justificatifs eux-mêmes se lisent par `GET /journal-entries/{id}/documents` (§ « Les justificatifs d'une écriture ») ; `hasDocuments` est vrai **si et seulement si** cette liste est non vide. Les exports CSV et PDF du journal et du grand livre sont inchangés, et l'outil MCP du grand livre ne porte pas le champ.

**Le code TVA des lignes** *(depuis la v0.27.0, [#396](https://github.com/guycorbaz/kesh/issues/396))* : chaque ligne de `GET /reports/journals` (`journals[].entries[].lines[]`) et de `GET /reports/general-ledger` (`sections[].lines[]`) porte `vatCode`, le **code court** (`code` de `GET /vat-codes`) du code TVA de la ligne (§ « Lignes codées TVA — l'objet `vat` d'une ligne d'écriture ») ; le champ est **absent** d'une ligne sans code, si bien que le JSON d'une ligne sans code ne change pas. Il ne se lit que dans les codes de la société du rapport. Les exports CSV et PDF du journal et du grand livre sont inchangés, et l'outil MCP du grand livre ne porte pas le champ.

**La fenêtre autour d'une écriture** *(depuis la v0.23.0)* : `GET /reports/general-ledger` accepte `focusEntryId` (entier) ; quand **un seul** compte est demandé (`accountIds` d'un identifiant) et que l'écriture a une ligne sur ce compte dans la période, la page commence 250 lignes avant la première ligne de l'écriture (`offset` = max(0, rang − 250), le rang compté depuis 0 dans l'ordre du grand livre) et remplace l'`offset` demandé ; sinon — plusieurs comptes, écriture absente du compte, valeur ≤ 0 — il est ignoré. Chaque section porte désormais `offset`, le décalage appliqué (0 sans pagination) ; ouverture, totaux, `lineCount` et solde progressif sont ceux qu'aurait rendus le même `offset` demandé. Les exports CSV et PDF ignorent `focusEntryId` et ne changent pas.

**Les comptes miroirs au bilan et au compte de résultat** *(depuis la v0.23.0)* : ⚠️ **changement de présentation, sans rupture du contrat** (décision du Project Lead du 2026-12-02) — dès qu'un compte désigne un compte miroir (`mirrorAccountId` du plan comptable), `GET /reports/balance-sheet`, `GET /reports/income-statement`, leurs exports PDF et CSV et les outils MCP `kesh_bilan` et `kesh_compte_de_resultat` rendent la **présentation** : un compte dont le solde est de **sens inverse** à sa nature (banque à découvert, dette à solde débiteur, produit à solde débiteur) quitte sa section, et son solde inversé, donc positif, paraît sur la ligne de son compte miroir, dans la section de l'autre côté du même rapport. Aucune écriture n'est passée et rien n'est compensé : un compte de sens normal ne se déplace jamais. Plusieurs sources peuvent se déverser dans un même miroir (leurs soldes inversés s'additionnent) ; un miroir sans source de sens inverse ne paraît pas. Les totaux de section, `equationHolds` et le résultat net sont recalculés sur la présentation : l'équation tient dès qu'elle tenait, `netResult`, `retainedEarnings`, `equityResult` et les fonds propres sont inchangés. La ligne du miroir porte `mirrorOf` — les comptes dont elle présente le solde (`accountId`, `accountNumber`, `accountName`, `balance`, le solde **brut**, signé dans sa nature, donc négatif), triés par numéro —, **champ omis** quand la ligne n'est pas un miroir : un rapport sans compte miroir appliqué rend le même JSON qu'avant. Avec `detailLevel` (par groupes, ci-dessous), la ligne `account` du miroir dans `groupedRows` porte le même `mirrorOf` ; une ligne `group`, `own` ou `subtotal` n'en porte jamais — un groupe fermé ne reprend pas la trace de ses miroirs, qu'on relit sur les sections à plat, toujours rendues. La ligne du miroir est en CHF seulement (ni `currency` ni `balanceCurrency`, quelle que soit la devise de ses sources) et sans rôle ; le champ n'existe ni dans les exports (le miroir y paraît comme un compte ordinaire) ni dans la sortie MCP. Les **soldes réels** restent à `GET /reports/trial-balance` (outil `kesh_balance`), au grand livre et au journal : une intégration qui recalcule depuis les lignes de compte du bilan lit la balance. Exemple (extrait du bilan — les autres lignes et les totaux sont omis —, comptes 1040.1 et 2100.1, miroirs de 2270 et de 1020 ; les montants sont rendus à quatre décimales, comme la base) :

```json
{ "assets": [ { "accountNumber": "1000", "balance": "500.0000" },
              { "accountNumber": "1010", "balance": "12000.0000" },
              { "accountNumber": "1040.1", "balance": "1200.0000",
                "mirrorOf": [ { "accountId": 41, "accountNumber": "2270",
                                "accountName": "AVS/AI/APG", "balance": "-1200.0000" } ] } ],
  "liabilities": [ { "accountNumber": "2100.1", "balance": "800.0000",
                     "mirrorOf": [ { "accountId": 12, "accountNumber": "1020",
                                     "accountName": "Banque", "balance": "-800.0000" } ] } ] }
```

**Le bilan et son résultat reporté calculé** *(depuis le correctif du résultat reporté nul, prochaine release planifiée)* : `GET /reports/balance-sheet` rend **toujours** `retainedEarnings` (cumul des résultats des exercices antérieurs tenus dans Kesh, qu'aucun compte ne porte), **zéro compris** — le champ ne change pas, et l'outil MCP `kesh_bilan` garde de même `report`. L'export `GET /reports/balance-sheet/export`, lui, suit l'écran : la ligne « Résultat reporté (calculé) » n'y figure **que si elle n'est pas nulle une fois arrondie au centime** (l'équidistant loin de zéro ; écrite arrondie de même), au PDF comme au **CSV**, où la ligne `CapitauxPropres;;Résultat reporté (calculé);0.00` disparaît (le CSV est la présentation du bilan, dont les lignes varient déjà avec les comptes à solde non nul ; `Total capitaux propres` et `Total passifs + capitaux propres` sont inchangés). Un lecteur qui cherchait cette ligne dans le CSV la tient pour nulle quand elle manque, ou lit le JSON. La balance (`trial-balance`) garde sa ligne à zéro : elle entre dans son contrôle d'ouverture.

**La période d'un rapport.** `GET /reports/balance-sheet`, `/reports/income-statement`, `/reports/trial-balance`, `/reports/journals` et leurs exports (`…/export`) prennent trois paramètres de période :

| Paramètre | Valeur | Absent |
|---|---|---|
| `fiscalYearId` | identifiant d'un exercice de la société — **obligatoire** | `400` au corps texte (rejet de l'extracteur d'axum, non du JSON), comme une valeur mal formée |
| `periodStart` | date `AAAA-MM-JJ`, **dans l'exercice** | début de l'exercice |
| `periodEnd` | date `AAAA-MM-JJ`, **dans l'exercice** | fin de l'exercice |

Une date mal formée ou vide rend aussi le `400` au corps texte de l'extracteur. Refus en JSON :

- une borne hors de l'exercice : `400 REPORT_PERIOD_OUT_OF_FISCAL_YEAR`, `details: { fyStart, fyEnd, requestedStart, requestedEnd }` (la borne absente y vaut celle de l'exercice ; le `message`, voir plus haut, ne nomme pas la plage : la lire dans `details`) ;
- un début après la fin (les deux bornes données) : `400 VALIDATION_ERROR`, dont le `message` nomme les deux dates ;
- un exercice inconnu ou d'une autre société : `404 FISCAL_YEAR_NOT_FOUND`, `details: { fiscalYearId }`.

**Le rendement d'un compte analytique** — `rendementPct` de `GET /reports/project-return`, en pour cent à deux décimales, arrondi au plus proche, la moitié s'éloignant de zéro (`12.345` donne `12.35`, `-12.345` donne `-12.35`) ; `null` quand le coût investi est nul.

**Le bilan est arrêté à `periodEnd`** : ses soldes sont cumulés depuis l'origine, tous exercices confondus, et `periodStart` est **sans effet sur ses montants** ; il reste pourtant **contrôlé** (hors de l'exercice : `REPORT_PERIOD_OUT_OF_FISCAL_YEAR` ; après `periodEnd` : `VALIDATION_ERROR`). Le grand livre et son export ont leurs propres paramètres : `from` et `to`, dates `AAAA-MM-JJ` obligatoires, sans exercice — le grand livre franchit les fins d'exercice (§ « Le Grand livre et les fins d'exercice ») ; les rapports par compte analytique (`/reports/project-expenses`, `/reports/project-return`) prennent `projectId`, `mode` (`fiscal_year` ou `cumulative`), un `fiscalYearId` requis seulement en `mode=fiscal_year`, et leurs propres `periodStart`/`periodEnd`, dont les refus ne sont pas ceux décrits ici.

*Exemple — la balance d'un trimestre* : `GET /api/v1/reports/trial-balance?fiscalYearId=1&periodStart=2026-04-01&periodEnd=2026-06-30`. La réponse porte `period` (`fiscalYearId`, `startDate`, `endDate` : la période résolue), `rows`, `totalDebit`, `totalCredit` (mouvements de la période), `balanced`, `retainedEarnings`, `openingBalanced` ; chaque ligne de `rows` : `accountId`, `accountNumber`, `accountName`, `accountType`, `active`, `openingBalance` (solde au début de la période), `totalDebit`, `totalCredit`, `balance` (net des mouvements de la période, non un solde), `closingBalance` (`openingBalance + balance`). Les champs en devise d'un compte en devise : § « Les rapports en devise ».

**Le bilan et le compte de résultat par groupes de comptes** *(depuis la v0.20.0)* : `GET /reports/balance-sheet` et `GET /reports/income-statement` acceptent quatre paramètres **facultatifs** ; **sans `detailLevel`, la réponse est celle d'avant, à l'octet** (ni `grouping` ni `groupedRows`), et de même avec `detailLevel=flat`. Les **exports** de ces rapports, eux, sont groupés sans paramètre (*Aux exports*, plus bas).

| Paramètre | Valeurs | Absent |
|---|---|---|
| `detailLevel` | entier de `1` à `20`, `all`, ou `flat` (à plat, sans groupes) | route JSON : réponse d'avant, à plat ; export : `all` |
| `subtotalPosition` | `header` (sous-total sur la ligne du titre du groupe) ou `footer` (ligne de sous-total sous les comptes du groupe) | `header` |
| `open` | identifiants de comptes de groupe ouverts à la main, séparés par des virgules | aucun |
| `closed` | identifiants de comptes de groupe fermés à la main, séparés par des virgules | aucun |

Refus `400 VALIDATION_ERROR`, message qui nomme le paramètre : `detailLevel` qui n'est ni un entier de `1` à `20`, ni `all`, ni `flat` (`0`, `-1`, `21`, `2.5`, `ALL`, `FLAT`, vide) ; `subtotalPosition`, `open` ou `closed` **sans** `detailLevel` (routes JSON) ou **avec** `detailLevel=flat` (routes JSON et exports) ; `subtotalPosition` autre que `header` ou `footer` ; un élément de liste qui n'est pas un entier (élément vide compris, `open=` aussi) ; un même identifiant dans `open` **et** dans `closed` ; plus de 500 identifiants dans une liste ; un de ces quatre paramètres répété (`open=1&open=2` : une liste s'écrit `open=1,2`). Un identifiant inconnu, d'une autre société, ou qui n'est pas un groupe de l'arbre affiché du rapport (un groupe de cet arbre compte, qu'il soit visible ou caché — sous un ancêtre fermé, ou parce que nul) est **ignoré** sans erreur, et retiré de l'écho. La balance (`GET /reports/trial-balance`, plus bas) les lit et les refuse de même ; son export aussi (plus bas) ; les autres routes les ignorent, même répétés : les exports des journaux.

Les groupes sont ceux de l'arbre du plan comptable (le compte parent de chaque compte, jamais son numéro), **dans** chaque section légale : Actifs, Dettes, Fonds propres au bilan, Produits, Charges au compte de résultat. Un groupe dont les comptes à solde tombent dans **plusieurs** sections n'est affiché dans **aucune** : ses enfants remontent d'un cran (au plan PME, `2 Passifs` dès qu'un compte de fonds propres a un solde ; au compte de résultat, `6`, `7`, `70`, `8` et `80` dès que produits et charges y ont un solde). La profondeur `1` est donc celle des racines de chaque section.

**Règle d'ouverture** : le niveau fixe l'état de départ, les listes priment ensuite. Un groupe de profondeur `p` est ouvert si son identifiant est dans `open`, ou bien s'il n'est pas dans `closed` et que `detailLevel` vaut `all` ou dépasse `p`. Un groupe fermé montre son sous-total et cache sa descendance ; un groupe ouvert sous un ancêtre fermé n'est pas montré. Un groupe fermé par le niveau dont le sous-total est nul (en CHF et en devise) n'a pas de ligne dans `groupedRows` — son zéro reste dans le sous-total de son parent ; fermé à la main, il garde sa ligne.

**Réponse**, avec `detailLevel` autre que `flat` seulement : les champs d'avant inchangés (les sections à plat restent rendues), puis

- `grouping` : `{ detailLevel, subtotalPosition, maxDepth, open, closed }` — l'écho des choix **retenus** (listes triées, identifiants ignorés retirés) ; `maxDepth`, la plus grande profondeur de l'arbre affiché, quel que soit l'état d'ouverture (`0` pour un rapport vide, `1` pour un plan sans groupe) ;
- `groupedRows` : `{ assets, liabilities, equity }` au bilan, `{ revenues, expenses }` au compte de résultat. Chaque ligne, déjà dans l'ordre d'affichage : `kind`, `depth`, `accountId`, `accountNumber`, `accountName`, `balance`, et selon le cas `currency`, `balanceCurrency`, `open`, `active`, `role`, `mirrorOf` (sur la ligne `account` d'un compte miroir seulement, comme sur la ligne à plat — *depuis la v0.23.0*). `kind` vaut `group` (un compte de groupe ; `balance` est son sous-total exact ; `open` toujours présent), `account` (un compte de la section ; `active` et `role` présents), `own` (le solde propre d'un compte de groupe qui porte lui-même des écritures, premier enfant de son groupe ; `active` et `role` présents) ou `subtotal` (en `footer` seulement, pour un groupe ouvert : après sa descendance, mêmes `accountId`, `depth` et `balance` que sa ligne `group`). Un groupe porte `currency` et `balanceCurrency` seulement si tous ses comptes à solde sont dans **la même** devise étrangère ; sinon il est en CHF seul. Les totaux de section restent en CHF.

**Règle de rendu** (écran, PDF et CSV la suivent) : une ligne `group` porte son montant si `subtotalPosition` vaut `header` **ou** si le groupe est fermé ; sinon le montant va à sa ligne `subtotal`. La somme des `balance` des lignes de profondeur `1` d'une section, **lignes `subtotal` exclues**, égale le total de la section, à tout niveau et pour tout état d'ouverture. Les lignes calculées du bilan (`retainedEarnings`, `equityResult`) restent hors des groupes. En mode groupé, les fonds propres suivent l'arbre, non l'ordre des rôles.

Le niveau et l'ouverture sont des choix de présentation : chaque demande écrit sa trace `report.generated` comme avant, sans détail de plus. La conformité à l'art. 959a CO tient aux sections légales, que les groupes ne changent pas ; **une présentation à un niveau qui replie les comptes (le niveau 1 en particulier) est un affichage de travail, non des comptes annuels**.

Exemple — bilan du plan PME au niveau 2 (`GET /reports/balance-sheet?fiscalYearId=1&detailLevel=2`), champs ajoutés seulement ; `2 Passifs` y est dissous, si bien que `20`, `24` et `28`, de profondeur 1, sont ouverts :

```json
"grouping": { "detailLevel": 2, "subtotalPosition": "header", "maxDepth": 3, "open": [], "closed": [] },
"groupedRows": {
  "assets": [
    { "kind": "group", "depth": 1, "accountId": 1, "accountNumber": "1", "accountName": "Actifs", "balance": "31050.0000", "open": true },
    { "kind": "group", "depth": 2, "accountId": 10, "accountNumber": "10", "accountName": "Actifs circulants", "balance": "27050.0000", "open": false },
    { "kind": "group", "depth": 2, "accountId": 11, "accountNumber": "14", "accountName": "Actifs immobilisés", "balance": "4000.0000", "open": false }
  ],
  "liabilities": [
    { "kind": "group", "depth": 1, "accountId": 12, "accountNumber": "20", "accountName": "Capitaux étrangers à court terme", "balance": "3000.0000", "open": true },
    { "kind": "account", "depth": 2, "accountId": 40, "accountNumber": "2000", "accountName": "Créanciers", "balance": "3000.0000", "active": true, "role": "Payable" },
    { "kind": "group", "depth": 1, "accountId": 13, "accountNumber": "24", "accountName": "Capitaux étrangers à long terme", "balance": "4000.0000", "open": true },
    { "kind": "account", "depth": 2, "accountId": 47, "accountNumber": "2400", "accountName": "Emprunts bancaires", "balance": "4000.0000", "active": true, "role": null }
  ],
  "equity": [
    { "kind": "group", "depth": 1, "accountId": 14, "accountNumber": "28", "accountName": "Capitaux propres", "balance": "20000.0000", "open": true },
    { "kind": "account", "depth": 2, "accountId": 49, "accountNumber": "2800", "accountName": "Capital social", "balance": "20000.0000", "active": true, "role": "EquityCapital" }
  ]
}
```

**La balance des comptes par groupes** *(depuis la v0.20.0)* : `GET /reports/trial-balance` accepte les mêmes quatre paramètres, avec les mêmes refus (un paramètre répété compris) et la même règle d'ouverture ; sans `detailLevel`, la réponse est celle d'avant, à l'octet, et de même avec `detailLevel=flat`. Avec `detailLevel` autre que `flat`, elle gagne `grouping` (le même écho) et `groupedRows`, qui est ici **un tableau** — la balance n'a pas de sections —, de lignes `{ kind, depth, accountId, accountNumber, accountName, openingBalance, totalDebit, totalCredit, balance, closingBalance }`, et selon le cas `currency`, `openingCurrency`, `totalDebitCurrency`, `totalCreditCurrency`, `balanceCurrency`, `closingCurrency`, `open`, `active` (ni `role` : la balance n'est pas présentée). Chaque groupe porte, colonne par colonne, la somme exacte de sa descendance ; `rows`, à plat, reste rendu, et la ligne calculée du résultat reporté reste hors des groupes. Règles propres à la balance :

- **la partition est la nature du compte, non une section** : débitrice (actifs, charges) ou créditrice (passifs, produits) ; un groupe dont la descendance porte des montants des deux natures est **dissous** (ses enfants remontent), si bien qu'un sous-total n'additionne que des soldes de même signe. **Seules les lignes non nulles comptent** : une ligne dont les cinq montants, et leurs cinq en devise, sont nuls ne dissout rien. Au plan PME, `2 Passifs` reste un groupe (il est dissous au bilan), et `6`, `7`, `70`, `8`, `80` sont dissous dès que des comptes des deux natures y portent un montant ;
- la balance rend les comptes actifs **à zéro** : un groupe ouvert montre toutes ses lignes, même nulles ; un groupe fermé par le niveau dont les dix montants sont nuls n'a pas de ligne ; pour la devise d'un groupe, un compte à zéro ne compte pas ;
- **la ligne propre nulle d'un compte de groupe** (un compte dont un sous-compte est rendu, sans ouverture ni mouvement) n'est pas une ligne `own` : le groupe est montré par sa ligne `group` ; un groupe dissous dont la ligne propre est nulle n'apparaît donc pas en mode groupé. Un compte de groupe dont aucun sous-compte n'est rendu reste une ligne `account` ;
- les totaux (`totalDebit`, `totalCredit`, `balanced`, `retainedEarnings`, `openingBalanced`) ne changent pas ; la somme des `totalDebit` (`totalCredit`) des lignes de profondeur `1`, lignes `subtotal` exclues, égale `totalDebit` (`totalCredit`). Ouverture, net et clôture ne se totalisent pas entre groupes de natures contraires.

**Aux exports** *(depuis la v0.20.0)* : `GET /reports/balance-sheet/export` et `GET /reports/income-statement/export` acceptent les mêmes quatre paramètres, avec les mêmes refus (`400 VALIDATION_ERROR` qui nomme le paramètre, paramètre répété compris), pour `format=pdf` comme `format=csv` ; `format` est contrôlé d'abord. **L'export par l'API rend ce que rend l'export lancé depuis l'écran** : **sans `detailLevel`, il est groupé comme l'écran à sa première visite** — `detailLevel=all` (tous les groupes ouverts), sous-totaux sur la ligne du titre (`header`), aucun groupe ouvert ou fermé à la main —, avec au CSV les colonnes `Niveau;TypeLigne`. `subtotalPosition`, `open` et `closed` s'y appliquent seuls (`subtotalPosition=footer` vaut `detailLevel=all&subtotalPosition=footer`). **`detailLevel=flat` demande l'export à plat**, celui d'avant la v0.20.0 : à l'arrondi au centime près (commun à tous les rapports depuis la v0.20.0, au CSV comme au PDF : voir l'évolution de la v1, plus bas), CSV identique à l'octet à l'ancien export sans paramètre et PDF aux mêmes lignes de texte, sans colonne `Niveau` ni `TypeLigne` ; `subtotalPosition`, `open` ou `closed` y sont refusés. L'export suit l'écran — mêmes lignes, dans l'ordre de `groupedRows` de la route JSON demandée avec les mêmes paramètres (`detailLevel=all` si l'export n'en porte pas), selon la règle de rendu ci-dessus :

- **PDF** : une ligne sous la période dit le niveau (« Niveau 2 », ou « Tous les comptes » pour `all`), suivie de « , détail ajusté à la main » si `open` ou `closed` retient au moins un groupe ; chaque ligne est décalée selon sa profondeur (4 mm par niveau, au plus 20 mm) ; un groupe et sa ligne de sous-total (« Total <nom> », sans numéro) sont en gras ; un solde propre se lit « <nom> (solde propre) », le nom seul abrégé s'il le faut, le suffixe restant entier (sauf dans une colonne plus étroite que lui : la balance au retrait maximal) ; un libellé trop long pour sa place finit par « … » ; le titre d'un groupe ouvert ne reste pas seul en bas de page. Les sous-titres de rôle des fonds propres ne s'impriment qu'à plat. *(depuis la v0.24.0)* Au bilan, dans la section des fonds propres, une ligne qui porte le montant d'un groupe (sous-total en pied, ou titre qui le porte) se lit « Total <nom> (comptes seuls) » ou « <nom> (comptes seuls) », le suffixe restant entier : ce montant ne comprend ni `retainedEarnings` ni `equityResult`. Totaux de section, lignes calculées et équation sont ceux d'avant.
- **CSV** : deux colonnes de plus après `Section`, `Niveau` (la profondeur) et `TypeLigne` (`groupe`, `compte`, `propre`, `soustotal`), soit `Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde`, suivies de `Devise;SoldeDevise` si une ligne groupée porte une devise. Une ligne par ligne groupée : numéro et nom non abrégés (cellules de texte neutralisées comme à plat), `Solde` vide sur le titre d'un groupe ouvert en `footer`. *(depuis la v0.24.0)* Au bilan, section `CapitauxPropres`, la cellule `NomCompte` d'une ligne qui porte le montant d'un groupe se lit « <nom> (comptes seuls) » ; colonnes, nombre de lignes et montants inchangés. Le JSON (`groupedRows`) garde le nom brut. Les lignes de total et les lignes calculées gardent leur contenu, avec deux cellules vides de plus (`Total actifs;;;;;28800.00`).
- **Montants** : arrondis au centime, l'équidistant loin de zéro, au moment de les écrire ; un sous-total est l'arrondi de la somme exacte, non la somme des montants arrondis de ses lignes (10.005 + 5.006 s'écrit 15.01, quand les deux lignes s'écrivent 10.01 et 5.01).

**Depuis l'écran de Kesh**, l'export suit la hiérarchie affichée (par défaut, tous les comptes) : il porte les colonnes `Niveau;TypeLigne` et les sous-totaux. Le CSV groupé (bilan, compte de résultat ou balance) ne s'additionne pas tel quel : le titre d'un groupe (en pied, sa ligne de sous-total) répète les montants de ses comptes, et un groupe fermé n'y porte que son sous-total. Chaque section du bilan et du compte de résultat porte sa ligne de total, la balance sa ligne `Total` ; pour additionner les montants dans un tableur, décocher « Hiérarchie des groupes » (l'export part alors avec `detailLevel=flat`) pour l'export à plat d'avant, qui porte lui aussi ses lignes de total (à filtrer par `Section` au bilan et au compte de résultat, à écarter à la balance : ligne `Total`) et n'a pas de colonne `TypeLigne` ; les montants, groupés ou à plat, sont arrondis au centime.

**L'export de la balance par groupes** *(depuis la v0.20.0)* : `GET /reports/trial-balance/export` accepte les mêmes quatre paramètres, avec les mêmes refus et le même ordre de contrôle (`format`, puis l'accès, puis les groupes) — un paramètre répété, ignoré jusqu'ici, y est désormais refusé (`400 VALIDATION_ERROR`). **Comme au bilan, l'export sans `detailLevel` est groupé** (`detailLevel=all`, `header`), avec `Niveau;TypeLigne` en tête du CSV ; **`detailLevel=flat` rend l'export à plat d'avant** (à l'arrondi au centime près, comme au bilan : CSV à l'octet, PDF aux mêmes lignes de texte). L'export groupé suit les lignes de `groupedRows` de `GET /reports/trial-balance`, selon la même règle de rendu, sur les **quatre** colonnes de la balance (ouverture, débit, crédit, clôture ; le net des mouvements n'est imprimé nulle part) :

- **PDF** : l'en-tête et le rendu des lignes du bilan ci-dessus (niveau, « détail ajusté à la main », retrait, gras, « Total <nom> », « (solde propre) ») ; un libellé plus long que la colonne de l'intitulé (22 caractères, un de moins par 2,5 mm de retrait) finit par « … » ; un sous-total, sans numéro, part de la colonne du numéro et dispose de 30 caractères (un de moins par 2,5 mm de retrait) ; l'un et l'autre s'abrègent plus tôt s'ils touchent le montant ; une ligne en devise — un compte, ou un groupe dont toute la descendance non nulle est dans une même devise — porte en dessous sa seconde ligne en petit (« USD ouverture … · débit … · crédit … · clôture … »), comme un compte à plat. Le résultat reporté, le total des mouvements et l'avertissement d'ouverture suivent les groupes, hors d'eux, comme à plat.
- **CSV** : `Niveau;TypeLigne` en **tête** (la balance n'a pas de colonne `Section`), soit `Niveau;TypeLigne;NumeroCompte;NomCompte;SoldeOuverture;TotalDebit;TotalCredit;SoldeCloture`, suivies des cinq colonnes en devise si une ligne groupée porte une devise ; une ligne par ligne groupée, montants vides sur le titre d'un groupe ouvert en `footer` (colonnes en devise comprises) ; un groupe en devise unique remplit les colonnes en devise comme un compte, les autres lignes les laissent vides. Les lignes du résultat reporté et `Total` gardent leur contenu, avec deux cellules vides en tête (`;;Total;;;8505.00;8505.00;`).
- **Montants** : arrondis au centime au moment de s'écrire, sous-totaux compris, comme au bilan.

**Depuis l'écran de Kesh**, l'export de la balance suit de même la vue affichée (par défaut, tous les comptes), avec `Niveau;TypeLigne` en tête ; ce qui est dit plus haut de l'addition du CSV groupé vaut pour elle.

⚠️ **Évolution de la v1** *(depuis la v0.20.0)* : jusqu'ici, un export du bilan, du compte de résultat ou de la balance **sans paramètre** rendait le rapport à plat, à l'octet près l'export d'avant la v0.20.0. Par dérogation à la règle des versions de l'API, décision du mainteneur du 2026-11-26, ce changement reste sous `/api/v1` : il rend désormais la présentation par groupes de l'écran (`detailLevel=all`, sous-totaux sur le titre, colonnes `Niveau;TypeLigne` au CSV, montants arrondis au centime, ligne du niveau « Tous les comptes » au PDF), pour que l'export par l'API et l'export lancé depuis l'écran rendent la même chose. Un client qui lit le CSV à plat ajoute `detailLevel=flat` à sa requête et retrouve l'export d'avant, à l'octet — à un détail près, commun à tous les rapports depuis la v0.20.0 ([#1245](https://github.com/guycorbaz/kesh/issues/1245)) : un montant qui porte une fraction de centime s'y arrondit au centime, l'équidistant loin de zéro (`10.0050` s'écrit `10.01`, non plus `10.00`), au CSV comme au PDF. Un export qui portait `subtotalPosition`, `open` ou `closed` sans `detailLevel` était ignoré jusqu'ici (la v0.19.1 n'en lisait aucun) ; il est désormais lu, et l'export est groupé au niveau `all`. Les routes JSON (`GET /reports/balance-sheet`, `/income-statement`, `/trial-balance`) et les outils MCP ne changent pas de défaut : sans `detailLevel`, ils restent à plat (la sortie MCP gagne seulement `groupes: null`).

L'export des journaux ignore ces paramètres, même répétés.

**Au serveur MCP** *(depuis la v0.20.0)* : les outils `kesh_bilan` et `kesh_compte_de_resultat` acceptent les mêmes quatre arguments, aux mêmes noms, avec les mêmes refus ; `open` et `closed` y sont des **tableaux JSON** d'entiers (`"open": [1, 2]`), non des listes séparées par des virgules, et `detailLevel` un entier JSON ou la chaîne `"all"`. Tout refus rend le texte fixe « Arguments invalides. », sans nommer l'argument. Avec `detailLevel`, la sortie porte un champ `groupes` — l'écho (`niveau`, `null` pour `all`, `tousLesNiveaux`, `positionSousTotaux`, `profondeurMax`, `ouverts`, `fermes`) et, par section (`actifs`, `passifs`, `fondsPropres` ; `produits`, `charges`), les lignes groupées (`genre` aux valeurs de `kind`, `profondeur`, `compteId`, `numero`, `nom`, `solde`, `devise`, `soldeDevise`, `ouvert`) — et ses listes plates sont **vides** ; sans `detailLevel`, la sortie est celle d'avant au seul champ `groupes` près, qui vaut `null`. Pas de pagination : au-delà d'environ 60 lignes groupées, la réponse est refusée pour sa taille. L'outil `kesh_balance` accepte les mêmes quatre arguments ; avec `detailLevel`, sa sortie porte `groupes` — le même écho, et `groupes.lignes`, les lignes groupées (`genre`, `profondeur`, `compteId`, `numero`, `nom`, `ouverture`, `debit`, `credit`, `solde`, `cloture`, leurs cinq homologues suffixés `Devise`, `devise`, `ouvert`) — et sa liste plate `lignes` est vide ; la **tranche** (`limit`, `offset`) porte alors sur les lignes groupées, que `total` compte, et un groupe et son sous-total en pied peuvent tomber dans deux tranches. Sans `detailLevel`, la sortie est celle d'avant au seul champ `groupes: null` près. Les outils MCP reflètent les routes JSON, non les exports : ils restent **à plat** sans `detailLevel` (le MCP n'exporte pas de fichier), et ne connaissent pas la valeur `flat`, sans objet pour eux.

**Les lignes d'une écriture portent leur lettrage** *(depuis la v0.13.0)* : dans toute réponse qui expose les lignes (`GET /journal-entries`, `GET /journal-entries/{id}`, et les réponses de `POST`, `PUT` et de la contre-passation), chaque ligne porte trois champs, **toujours présents** : `letteringKey` (la clé du groupe de lettrage), `letteringCode` (son code affiché, `AA` pour la clé 27) et `letteringOrigin` (`manual`, posé par les routes du lettrage, ou `reversal`, posé par la contre-passation, ou `document`, posé par Kesh sur les lignes d'une facture client soldée — il suit ses règlements et son avoir, voir « Lettrer des lignes ») — tous trois `null` quand la ligne est **ouverte**.

### Saisir une écriture — `POST /api/v1/journal-entries` : le refus des écritures en double

⚠️ **Changement de contrat, *depuis la v0.21.0*** ([#1355](https://github.com/guycorbaz/kesh/issues/1355)). `POST /api/v1/journal-entries` **refuse** d'enregistrer une écriture **identique** à une écriture déjà enregistrée de la société : une intégration qui passait deux fois la même écriture le même jour reçoit désormais **`409 JOURNAL_ENTRY_PROBABLE_DUPLICATE`**, et rien n'est écrit. Une écriture est identique quand elle porte la **même date** (`entryDate`), le **même journal**, le **même libellé** (`description`, comparé exactement une fois rogné des blancs de ses bords, **casse comprise**) et le **même ensemble de lignes** — l'ordre des lignes n'y compte pas ; chaque ligne se compare par son compte, son débit, son crédit, son compte analytique et, pour une ligne en devise, son **montant en devise** (le cours et la provenance du cours n'y entrent pas). Les écritures **contre-passées** et les **contre-passations** ne sont jamais comparées. Aucune fenêtre de temps : l'écriture existante peut avoir été saisie hier ou l'an dernier, pourvu qu'elle porte la même date.

- **Le refus** : `409 JOURNAL_ENTRY_PROBABLE_DUPLICATE`, `details : { journalEntryId, entryNumber, entryDate, confirmable }` — l'écriture **existante** (s'il y en a plusieurs, celle d'identifiant le plus petit) ; `confirmable` vaut toujours `true`. Il vient **après** tous les autres refus (forme, exercice inexistant ou clos, exercice postérieur clos, période verrouillée, comptes, devises, codage TVA — *depuis la v0.27.0*, § « Lignes codées TVA »).
- **La levée** : `confirmNotDuplicate: true` dans le corps (booléen, facultatif ; un autre type est refusé par le contrôle du corps, `422` — la conversion, dont le corps passe par un autre contrôle, rend `400 VALIDATION_ERROR` pour le même défaut : écart connu, § « Écritures en devise »). L'écriture est enregistrée, et le journal d'audit en garde la trace (`journal_entry.duplicate_confirmed`, dans la même transaction, au nom de la clé quand c'est elle qui appelle, avec l'écriture existante dans les détails). Sans doublon, le champ n'a aucun effet.
- **Ce qui ne change pas** : le `PUT /journal-entries/{id}` **ignore** `confirmNotDuplicate` et ne contrôle pas les doublons — rendre une écriture identique à une autre par une modification reste possible ([#1581](https://github.com/guycorbaz/kesh/issues/1581)) ; `POST /journal-entries/conversions` est soumis à la même règle, **par écriture** (§ « Écritures en devise » ; un `confirmNotDuplicate` dans l'une de ses entrées est ignoré, seul celui du corps compte) ; les écritures que Kesh passe seul (factures, règlements, rapprochements, contre-passations) ne sont pas comparées.
- **Le script des boutiques** (§ « Rapprocher un compte PayPal ») : deux ventes du même montant le même jour passent tant que leurs libellés (`TXN <identifiant>`) diffèrent ; le renvoi à l'octet près d'une même vente, après une réponse perdue, est refusé — c'est le but.

*Si la réponse se perd* (délai, coupure) : ne rejouez pas la requête à l'aveugle ; lisez le journal (`GET /journal-entries?dateFrom=…&dateTo=…`) pour savoir si l'écriture existe, puis, au besoin, renvoyez-la : le doublon que vous auriez créé est refusé.

### Modifier une écriture — `PUT /api/v1/journal-entries/{id}`

**Ouverte aux clés API** en écriture (`read-write`), comme la saisie (`POST /journal-entries`). *(Depuis la v0.13.0 ; de la v0.12.0 à la v0.12.1, ce `PUT` rendait toujours `409 ENTRY_IS_POSTED`.)*

Une écriture se modifie **tant que son exercice est ouvert**, qu'**aucun exercice postérieur n'est clôturé** (le bilan est cumulatif : il reprend l'écriture), qu'**aucune pièce ne la possède**, que sa date — l'ancienne comme la nouvelle — est **postérieure** à la période verrouillée, et qu'**aucune de ses lignes n'est lettrée** (une écriture lettrée se délettre d'abord, `DELETE /api/v1/letterings/{key}`). En pratique : les écritures saisies à la main, l'écriture d'ouverture et les compléments de soldes de départ. Le numéro, l'exercice et la date de création **ne changent jamais** ; la nouvelle date doit rester dans l'exercice **de l'écriture**.

Corps : celui du `POST`, plus la version lue — `{ "entryDate", "journal", "description", "lines": [{ "accountId", "debit", "credit", "projectId"? }], "version" }`. Réponse : `200` et l'écriture, même forme que le `POST`. Un corps identique à l'état présent rend `200` sans rien écrire.

Chaque modification effective est **tracée** au journal d'audit (`journal_entry.updated`), avec l'état **avant et après**, lignes comprises — et **la clé** qui l'a faite, quand c'est une clé.

`GET /journal-entries/{id}` porte de quoi décider avant d'essayer : `modifiable`, et, quand il vaut `false`, `modificationBlockedBy` (le motif) et `modificationBlockedLabel` (numéro de pièce, nom de l'exercice postérieur clos, numéro du compte gelé, borne du verrou ou code de lettrage). `modificationBlockedBy` prend l'une de **quinze** valeurs ; la quatorzième, `ACCOUNT_FROZEN_FULL` *(depuis la v0.27.0)*, dit qu'une ligne porte un compte **gelé complètement** à la date de l'écriture — son étiquette est le numéro du compte, et elle parle juste avant `PERIOD_LOCKED` ; la quinzième, `VAT_TRANSITION_ENTRY` *(depuis la v0.32.0)*, une écriture de transition convenu ↔ reçu (art. 106 OTVA), sans étiquette. ⚠️ Ce motif ne voit que l'état **présent** : le corps, la nouvelle date et la version ne sont contrôlés qu'au `PUT`.

**`editPermission`** *(champ additif, depuis la v0.27.0)* — sur ce `GET` seul (ni la liste, ni les réponses du `POST` et du `PUT`), ce que les **gels** de l'écriture permettent, geste par geste, et la liste des gels actifs :

```json
"editPermission": {
  "amounts":         { "verdict": "refused", "cause": { "code": "ACCOUNT_FROZEN_AMOUNTS", "label": "1020", "details": { "accountId": 12, "accountNumber": "1020", "through": "2026-03-31" } } },
  "vatAttributes":   { "verdict": "allowed", "cause": null },
  "otherAttributes": { "verdict": "allowed", "cause": null },
  "attachDocument":  { "verdict": "allowed", "cause": null },
  "deleteDocument":  { "verdict": "allowed", "cause": null },
  "freezes": [ { "code": "ACCOUNT_FROZEN_AMOUNTS", "label": "1020", "details": { … } } ]
}
```

- `amounts` : créer, supprimer, changer la date, un compte, un montant ou les lignes ; `vatAttributes` : les attributs de TVA d'une ligne ; `otherAttributes` : journal, libellé, comptes analytiques.
- `attachDocument` et `deleteDocument` *(champs additifs, depuis la v0.32.0)* : joindre une pièce justificative à l'écriture, en effacer une. Ces deux champs disent ce que permettent les gels ; les routes de ces gestes sont au § « Les pièces jointes à une écriture ». Leur verdict n'est jamais `needsAcknowledgement`. Joindre n'est refusé que sous gel complet d'un compte ; effacer l'est aussi sous exercice clos, sous exercice postérieur clos et sous verrou de période.
- `verdict` : `allowed`, `needsAcknowledgement` (permis avec l'accusé de l'Administrateur, dans les seuls gestes qui l'offrent — le changement de compte analytique d'une facture ; le `PUT` d'une écriture n'en a pas et refuse) ou `refused`. Pour chaque geste, le verdict **le plus strict** des gels actifs, et sa cause.
- Codes de cause, du plus strict au moins strict : `FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `VAT_RETURN_FROZEN` (l'écriture est comptée par un décompte de TVA déposé, *depuis la v0.27.0*), `VAT_PERIOD_FILED` (sa date est dans la période d'un décompte de TVA déposé et non rouvert, *idem*), `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`, `ACCOUNT_FROZEN_AMOUNTS`. ⚠️ Ce sont des **causes d'écran** : le refus HTTP d'un gel de compte reste `409 ACCOUNT_FROZEN` ; ceux d'un décompte de TVA déposé portent le même code que leur cause ; joindre une pièce ou en effacer une rend `409 JOURNAL_ENTRY_DOCUMENT_FROZEN` pour **tout** gel, sa cause dans `details.cause`. `label` est non traduit (nom de l'exercice, borne `AAAA-MM-JJ`, numéro du compte ; `null` pour un décompte de TVA) ; `details` vaut `{ "accountId", "accountNumber", "through" }` pour un gel de compte, `{ "through" }` pour le verrou de période, `{ "fiscalYearName" }` pour un exercice, `{ "vatReturnId", "periodStart", "periodEnd" }` pour un décompte de TVA déposé, `null` sinon. Sous `VAT_PERIOD_FILED`, une écriture **sans** ligne codée garde `amounts` permis ; `vatAttributes` est refusé (le geste ferait porter un code à une ligne de la période).
- `freezes` : tous les gels actifs, du plus strict au moins strict.

⚠️ `modifiable: true` n'ouvre pas tous les gestes : sous **gel des montants**, l'écriture reste modifiable (journal, libellé, codes TVA, comptes analytiques) et `editPermission.amounts` dit qu'on n'y déplace ni ne supprime rien. Réciproquement, `editPermission` ne décrit que les **gels** : pour les trois gestes d'écriture (`amounts`, `vatAttributes`, `otherAttributes`), un verdict `allowed` n'ouvre pas un geste que `modifiable: false` ferme pour un autre motif (pièce, réévaluation, lettrage, contre-passation). Un tel motif ne ferme ni joindre ni effacer une pièce : parmi les motifs tirés de l'écriture, seul compte le verdict d'`attachDocument` ou de `deleteDocument`, sur toute écriture, celle d'une facture comprise. Les droits de l'utilisateur ou de la clé et les limites propres à la route s'y ajoutent.

Refus, **dans l'ordre où ils parlent** — 21 lignes :

| Refus | Code | Statut |
|---|---|---|
| Corps illisible (JSON invalide, champ manquant) | — (rejet de l'extracteur) | `400` / `422` |
| Écriture déséquilibrée, montant ou libellé invalide | `ENTRY_UNBALANCED`, `VALIDATION_ERROR` | `400` |
| Écriture inconnue ou d'une autre company | `NOT_FOUND` | `404` |
| Exercice de l'écriture clôturé | `FISCAL_YEAR_CLOSED` | `400` |
| Exercice **postérieur** clôturé | `LATER_FISCAL_YEAR_CLOSED` | `400` |
| Écriture contre-passée | `ENTRY_IS_REVERSED` | `409` |
| Écriture qui est elle-même une contre-passation | `IS_A_REVERSAL` | `409` |
| Écriture de transition convenu ↔ reçu (art. 106 OTVA) — elle se contre-passe *(depuis la v0.32.0)* | `VAT_TRANSITION_ENTRY` | `409` |
| Écriture d'une pièce — facture, avoir, facture fournisseur, règlement ou solde, transaction bancaire rapprochée, écriture de décompte d'un décompte de TVA (*depuis la v0.27.0*) | `OWNED_BY_INVOICE`, `OWNED_BY_CREDIT_NOTE`, `OWNED_BY_SUPPLIER_INVOICE`, `OWNED_BY_SETTLEMENT`, `MATCHED_BANK_TRANSACTION`, `OWNED_BY_VAT_RETURN` | `409` |
| Paiement d'une facture fournisseur **annulée** (règlement détaché) | `DETACHED_SUPPLIER_SETTLEMENT` | `409` |
| Version périmée | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Nouvelle date hors de l'exercice de l'écriture | `DATE_OUTSIDE_FISCAL_YEAR` | `400` |
| Compte analytique inconnu / archivé (un compte analytique **déjà présent** sur l'écriture reste toléré) | `NOT_FOUND` / `ILLEGAL_STATE_TRANSITION` | `404` / `409` |
| Compte inconnu, archivé ou d'une autre company — **y compris sur une ligne inchangée** | `INACTIVE_OR_INVALID_ACCOUNTS` | `400` |
| Compte non imputable — **y compris sur une ligne inchangée** | `ACCOUNT_NOT_POSTABLE` | `400` |
| L'écriture est **comptée** par un décompte de TVA déposé, et le `PUT` change la date, un compte, un montant, les lignes ou un attribut de TVA — seuls le journal, le libellé et les comptes analytiques restent modifiables *(depuis la v0.27.0)* | `VAT_RETURN_FROZEN` | `409` |
| L'écriture **avant** ou **après** porte une ligne codée datée de la période d'un décompte de TVA déposé et non rouvert *(idem)* | `VAT_PERIOD_FILED` | `409` |
| Codage TVA impossible à la nouvelle date — dix codes `VAT_*`, § « Lignes codées TVA » (*depuis la v0.27.0* ; seulement si une ligne porte `vat`) | `VAT_CODE_NOT_FOUND` … `VAT_TAX_LINE_WITHOUT_BASE` | `400` |
| L'écriture **avant** (ancienne date, anciens comptes) **ou après** (nouvelle date, nouveaux comptes) touche un compte **gelé complètement** à sa date — tout `PUT`, l'identique compris *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` (`level: "full"`) | `409` |
| Ancienne **ou** nouvelle date dans la période verrouillée (seuil inclusif) | `PERIOD_LOCKED` | `400` |
| L'écriture avant ou après touche un compte dont les **montants** sont gelés à sa date, et le `PUT` change la date, un compte, un montant, la partie en devise ou l'ordre des lignes — seuls le journal, le libellé, les codes TVA et les comptes analytiques restent modifiables *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` (`level: "amounts"`) | `409` |
| Une ligne de l'écriture est **lettrée** — délettrer d'abord | `ENTRY_LETTERED` | `409` |

`ACCOUNT_FROZEN` porte `details { accountId, accountNumber, level, frozenThrough, attempted }` — le compte gelé (le plus petit numéro à niveau égal), le niveau (`full` ou `amounts`), la borne et la date de l'état gelé (l'ancienne date si c'est l'écriture d'avant qui est gelée, la nouvelle sinon), en `AAAA-MM-JJ` ; le `message` dit les dates au format suisse. Chaque niveau se juge sur l'état « avant » puis « après ». Sous gel des montants, un `PUT` identique reste un no-op (`200`).

Les refus `409` d'une pièce portent `details.documentId` (l'identifiant de la pièce — pour `DETACHED_SUPPLIER_SETTLEMENT`, celui de la facture fournisseur annulée) et `details.documentNumber` (son numéro, quand elle en a un) ; `ENTRY_LETTERED` porte sa forme propre, `details.letteringCode` — le **code** du premier groupe de lettrage de l'écriture (ordre `id`) —, **sans** `documentId` ni `documentNumber` (aucune pièce n'est en cause). `LATER_FISCAL_YEAR_CLOSED` porte `details.fiscalYearId` et `details.fiscalYearName` — le plus proche exercice postérieur clos. `PERIOD_LOCKED` porte `details.lockedThrough` (la borne du verrou) et `details.attempted` (la date refusée), en `AAAA-MM-JJ` *(depuis la v0.17.4)*.

`LATER_FISCAL_YEAR_CLOSED` garde **toutes** les écritures du journal *(depuis la v0.13.0, #543)* : ce `PUT`, la suppression (`DELETE`, ci-dessous), la dévalidation d'une facture, et **toute création** d'écriture — saisie (`POST /journal-entries`, clés comprises), conversion entre devises (`POST /journal-entries/conversions`, *depuis la v0.19.0*), contre-passation, validation et règlement d'une facture, solde du reste, avoir, factures fournisseur et leur paiement, lot de paiement, import de facture fournisseur, soldes de départ et leur complément, rapprochements et leurs annulations. Il refuse aussi la création d'un exercice (`POST /fiscal-years`). L'état « exercice ouvert suivi d'un exercice clôturé » ne se forme plus depuis la v0.13.0 (les exercices se clôturent dans l'ordre) ; il ne se rencontre que dans des données antérieures (installation mise à jour, sauvegarde restaurée). Le refus naît de l'écriture elle-même : il se place, dans chaque route, **après** `FISCAL_YEAR_CLOSED` / `FISCAL_YEAR_INVALID` et **avant** `PERIOD_LOCKED`.

⚠️ **Changement de contrat** *(depuis la v0.27.0)* : `409 ACCOUNT_FROZEN` garde de même **toutes** les écritures du journal, sur un compte **gelé** seulement (`POST /accounts/{id}/freeze`, « Geler un compte » ci-dessous) — un geste qui réussissait est refusé. Ce `PUT`, la suppression, la dévalidation d'une facture, le repassage en brouillon d'une facture fournisseur, et **toute création** d'écriture dont une ligne porte un compte gelé à sa date — saisie, conversion, contre-passation datée au plus la borne, validation, règlement et solde d'une facture, avoir, factures fournisseur et leur paiement, lot de paiement, soldes de départ, rapprochements, réévaluation de change, et les **annulations datées de l'écriture d'origine** (règlement ou solde, règlement groupé, paiement ou facture fournisseur, dé-rapprochement), refusées tant que l'origine est gelée : lever le gel d'abord. Pour tout acteur, Administrateur et clés compris. Le **gel complet** se place, dans chaque route, juste **avant** `PERIOD_LOCKED`, le **gel des montants** juste **après** ; seule la contre-passation datée **après** la borne (`/reverse`, datée du jour, `/reverse-at-next-fiscal-year-start`) passe, avec le lettrage qu'elle pose.

⚠️ **Changement de contrat** *(depuis la v0.27.0)* : un **décompte de TVA déposé** garde de même **toutes** les écritures du journal, pour tout acteur (Administrateur et clés compris ; seule la réouverture du décompte les lève) :

- `409 VAT_RETURN_FROZEN`, `details { vatReturnId, periodStart, periodEnd }` (dates `AAAA-MM-JJ`, le `message` au format suisse) — l'écriture est **comptée** par le décompte (une de ses lignes figure à son instantané), **quelle que soit sa date** : refusés le `PUT` qui change ses montants, sa date, ses comptes, ses lignes ou un attribut de TVA, sa suppression (`DELETE`, dévalidation d'une facture, repassage en brouillon d'une facture fournisseur) et le recodage de ses lignes (`PATCH …/line-attributes`, lot de recodage) ; permis le journal, le libellé, les comptes analytiques et le lettrage ;
- `409 VAT_PERIOD_FILED`, `details { vatReturnId, periodStart, periodEnd, attempted }` (`attempted` : la date de l'état refusé) — une ligne **codée** datée de la période déposée et non rouverte : refusées sa création (saisie, conversion, contre-passation datée de l'origine, validation et règlement des pièces, lots, rapprochements — dans les lots en `failed[]`, jamais en erreur de la requête ; *depuis la v0.32.0*, le règlement, le solde et le rapprochement d'une facture écrite en contre-prestations reçues, et leurs annulations, dont le transfert de TVA est codé), sa modification, sa suppression et son recodage. Une écriture **sans** ligne codée reste permise ; une contre-passation datée d'une période ouverte aussi.

Dans chaque route, le décompte se place juste **avant** le gel complet d'un compte (création, suppression) ; au `PUT`, juste **avant** les contrôles de TVA (un état figé parle avant un contenu refusé). Un dépôt, une réouverture ou un rectificatif concurrents se sérialisent avec le geste (le geste attend, puis lit le statut posé).

⚠️ **Une écriture refusée se corrige par contre-passation** (`POST /journal-entries/{id}/reverse`), sauf l'écriture d'une pièce, qui se corrige depuis sa pièce. L'écriture **lettrée** se contre-passe aussi ; pour la **modifier** plutôt, délettrez-la d'abord (`DELETE /api/v1/letterings/{key}`). La contre-passation **lettre** ce qui est libre : chaque ligne de l'origine sur un compte lettrable, non encore lettrée, forme avec son miroir un groupe `reversal` ; la réponse `201` porte ces lignes lettrées (`letteringCode` non nul), et l'origine ne change que par cette marque — montants, comptes, dates et libellés intacts. Une ligne déjà lettrée garde son groupe, et son miroir reste ouvert. ⚠️ **Une écriture sur un compte archivé ou devenu non imputable reste modifiable** — à condition de remplacer ce compte : l'enregistrement refuse tant qu'une ligne le vise. ⚠️ Un interblocage avec une écriture concurrente est rejoué par le serveur ; s'il persiste, la réponse est un `500` — réessayez.

### Lignes codées TVA — l'objet `vat` d'une ligne d'écriture

*Depuis la v0.27.0* ([#396](https://github.com/guycorbaz/kesh/issues/396)). Une ligne de `POST /journal-entries` et de `PUT /journal-entries/{id}` peut porter un **code TVA** : `"vat": { "codeId", "role", "group", "baseAmount"? }`, facultatif (absent ou `null` = ligne sans TVA, qui se comporte exactement comme avant).

- `codeId` (entier) : l'identifiant d'un code de `GET /vat-codes` ;
- `role` (chaîne) : `base` (la ligne de chiffre d'affaires ou de charge) ou `tax` (la ligne de TVA) ; `base_deferred` et `tax_deferred` (mode « contre-prestations reçues ») sont **refusés** à la saisie et aux attributs de ligne : `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`, `details.line` — *(depuis la v0.32.0)* Kesh seul les écrit, à la validation des pièces d'une année en contre-prestations reçues (§ *Les pièces d'une année en contre-prestations reçues*), puis au règlement, au solde et au rapprochement de ces pièces (le transfert) et à la transition convenu ↔ reçu (§ « Règlements d'une facture en contre-prestations reçues », § « Transition convenu ↔ reçu ») ;
- `group` (entier, 1 à 999) : propre à l'écriture, il lie une ligne de TVA à **sa** base ;
- `baseAmount` (chaîne décimale, facultatif) : sur une ligne `tax` seulement, la **base déclarée** quand la base n'est pas dans l'écriture — en CHF, strictement positive (le sens vient du côté de la ligne), quatre décimales au plus, quinze chiffres entiers au plus. Une ligne en devise peut être codée ; `baseAmount` reste en CHF ;
- `activityId` (entier, facultatif) — *depuis la v0.32.0* : l'**activité** (`GET /vat-activities`) dont relève une **ligne d'exportation** en TDFN ou au taux forfaitaire ; absent ou `null` = non ventilée. Il ne se pose que sur la ligne `base` d'un code de vente suisse au chiffre 220 (prestations exonérées, exportations comprises), à une date dont l'année est en TDFN (`net_tax_rate`) ou au taux forfaitaire (`flat_rate`) ; ailleurs, `400 VAT_LINE_ACTIVITY_NOT_ALLOWED` (ci-dessous). Une activité **inactive** est admise (une écriture ancienne se modifie sans perdre son rattachement). Une exportation rattachée compte au chiffre d'affaires de son activité dans les parts des activités (`GET /vat-activities/shares`) ; elle ne change **rien** au formulaire de décompte ni au XML (elle reste au chiffre 220). Les écritures qu'écrit Kesh (factures, avoirs, règlements, recodage, assistant) n'en posent jamais : une exportation facturée se rattache après coup par `PATCH …/line-attributes`. ⚠️ Le `PUT` remplace les lignes : un client qui n'envoie pas `activityId` le **retire**, comme `baseAmount`.

**La réponse** porte `vat` sur chaque ligne codée (`baseAmount` en chaîne à la forme de `debit`, omis sans base déclarée ; `activityId` omis sans activité) et **omet** la clé sur une ligne sans TVA : le JSON d'une écriture sans TVA ne change pas. Le journal d'audit (`journal_entry.created`, `journal_entry.updated`) porte `vat` sur les lignes codées seulement (`activityId` quand il est posé). **Une contre-passation recopie les codes** de l'écriture d'origine (même code, rôle, groupe, base et activité, débit et crédit permutés), sans les contrôler.

**Refus de forme** (`400 VALIDATION_ERROR`, `details.line` — le rang de la ligne, à partir de 1 —, message qui nomme le champ, p. ex. `lines[1].vat.group`) : `codeId`, `role` ou `group` absent ou `null` ; `role` hors des quatre valeurs (la casse compte) ; `group` hors de 1 à 999 ; `baseAmount` non décimal, nul, négatif, de plus de quatre décimales, de plus de quinze chiffres entiers, ou sur un rôle autre que `tax`. Un seul refus, la première ligne fautive, dans l'ordre des champs ci-dessus. Un `codeId` ou un `group` qui n'est **pas un entier JSON** (chaîne, décimal), un `role` ou un `baseAmount` qui n'est **pas une chaîne** (un nombre JSON, `"baseAmount": 100`), ou un `vat` qui n'est pas un objet est un défaut de type : `422` au `POST` et au `PUT`, comme `accountId`.

**Refus de fond.** Dès qu'une ligne porte `vat`, le serveur juge le codage **selon le réglage TVA de la date de l'écriture** (`entryDate` — au `PUT`, la date d'après la modification ; voir `GET /vat-settings/status`) : inscription au registre, méthode de l'année. Au `POST`, il vient après les refus de forme, le verrou de période, les comptes et les devises, et avant la règle anti-doublon ; au `PUT`, après les refus de forme, les comptes et les devises, et avant le verrou de période. Rien n'est écrit en cas de refus. Statut `400`, `details: { line }` (rang de la ligne, à partir de 1 ; pour un refus de **groupe**, la première ligne du groupe, plus `group`), message qui nomme la ligne. Les rangs 1 à 8 se jugent **ligne par ligne** dans l'ordre de la requête (tous les rangs de la première ligne, puis ceux de la deuxième…), puis les rangs 9 et 10 **groupe par groupe** (numéro croissant) ; le premier refus rencontré est rendu.

| Rang | Code | Condition |
|---|---|---|
| 1 | `VAT_CODE_NOT_FOUND` | `codeId` inconnu ou d'une autre société |
| 2 | `VAT_CODE_INACTIVE` | code désactivé — **sauf**, au `PUT`, s'il était déjà porté par une ligne de l'écriture avant la modification |
| 3 | `VAT_CODE_NOT_REGISTERED` | date non assujettie et code imposable ou d'impôt préalable (genre `sale` avec catégorie de taux, `purchase`, `acquisition`, `correction`) ; `details.reason` : `not_registered` (aucune inscription ne couvre la date) ou `year_not_set` (inscrite, mais l'année n'est pas réglée) — deux messages distincts |
| 4 | `VAT_CODE_NOT_VALID_FOR_METHOD` | date assujettie et code non valide pour la méthode de l'année ; au règlement ou au solde d'une facture en attente, `details.reason = "deferred_document"` (rang 5) |
| 5 | `VAT_TAX_LINE_NOT_ALLOWED` | ligne `tax` ou `tax_deferred` d'un code **suisse** (`jurisdiction` `CH`) alors que la méthode de l'année est la TDFN (`net_tax_rate`) ou le taux forfaitaire (`flat_rate`). *(Depuis la v0.32.0)* `tax_deferred` ne s'écrit que par Kesh, au règlement, au solde ou au paiement d'une facture en attente : `details { line, reason: "deferred_document" }`, et un message qui dit la marche à suivre (§ « Règlements d'une facture en contre-prestations reçues ») |
| 6 | `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` | ligne `tax` sur un compte qui n'est pas un compte de TVA de la juridiction du code : pour un code `CH`, ni `VatPayable` ni `VatRecoverable` — *(depuis la v0.32.0)* et, pour une ligne `tax_deferred`, ni `VatPayableDeferred` ni `VatRecoverableDeferred` (une ligne `tax` sur un compte différé, ou `tax_deferred` sur un compte de TVA ordinaire, est refusée ; une ligne `tax_deferred` d'un code d'une autre juridiction l'est toujours, au rang 6 bis sur un compte de TVA suisse) ; pour un code d'une autre juridiction, ni `ForeignVatPayable` ni `ForeignVatRecoverable` — et, dans les deux cas, pas non plus un compte de TVA de l'autre juridiction (rang 6 bis) |
| 6 bis | `VAT_TAX_LINE_JURISDICTION_MISMATCH` | ligne `tax` sur un compte de TVA **de l'autre juridiction** : code `CH` sur un compte `ForeignVatPayable` ou `ForeignVatRecoverable`, code d'une autre juridiction sur un compte de TVA suisse ou différé (*depuis la v0.27.0*) |
| 7 | `VAT_BASE_LINE_ON_VAT_ACCOUNT` | ligne `base` sur un compte de rôle `VatPayable`, `VatRecoverable`, `VatPayableDeferred`, `VatRecoverableDeferred`, `ForeignVatPayable` ou `ForeignVatRecoverable` |
| 8 | `VAT_SALE_CODE_ON_EXPENSE_DEBIT` | code de genre `sale` sur une ligne au débit d'un compte de charges (`Expense`) |
| 9 | `VAT_GROUP_MIXED_CODES` | deux codes différents dans un même groupe ; `details.group` |
| 10 | `VAT_TAX_LINE_WITHOUT_BASE` | ligne `tax` sans `baseAmount` dans un groupe qui n'a aucune ligne `base` ; `details.group` |

**L'activité d'une ligne d'exportation** (`activityId`, *depuis la v0.32.0*) se juge **après** les dix rangs, ligne par ligne dans l'ordre de la requête, sur les seules lignes qui la portent : `400 VAT_LINE_ACTIVITY_NOT_ALLOWED`, `details: { line, reason }`, `reason` : `role` (la ligne n'est pas `base`), `code` (le code n'est pas une vente suisse au chiffre 220 — un code d'activité en est exclu : il a déjà son activité), `method` (l'année de la date n'est ni en TDFN ni au taux forfaitaire, date non assujettie comprise) — dans cet ordre ; puis l'appartenance de l'activité à la société : `404 VAT_ACTIVITY_NOT_FOUND`, `details: { line, id }` (activité absente ou d'une autre société). Ces deux refus ne visent que des corps qui portent ce champ neuf.

Les rangs 4 et 5 ne s'appliquent qu'à une date assujettie ; les autres, dans les deux cas. Un code hors champ (`outside`) ou une vente sans catégorie de taux (exonérée, exclue…) s'emploie aussi à une date non assujettie. **La juridiction du code** (`jurisdiction` de `GET /vat-codes`) : l'assujettissement **suisse** (rang 3) et le rang 5 ne jugent qu'un code `CH` ; un code d'une autre juridiction — qui n'existe pas encore hors des données de test : aucun code étranger ne se crée par l'API — s'emploie à une date non assujettie en Suisse et porte sa ligne de TVA en TDFN comme en taux forfaitaire ; son avertissement base × taux se lit au taux de **sa** juridiction. « Compte de TVA » se lit au **rôle** du compte, jamais à son numéro. Au `PUT`, un code devenu non valide pour la méthode, ou porté à une date devenue non assujettie, est refusé même si seule la description change : l'écriture se corrige alors par contre-passation. Un code supprimé entre ce contrôle et l'enregistrement rend `400 VALIDATION_ERROR` dont le message nomme `lines[].vat.codeId` (sans `details.line`).

**Avertissements — `warnings`.** Kesh ne recalcule pas la TVA (la TVA déductible est celle qui a été facturée) ; il **avertit** quand elle s'écarte de base × taux, sans refuser. La réponse du `POST` et du `PUT` porte `warnings: [ … ]`, **omis** quand il est vide (le JSON d'une écriture sans avertissement ne change pas) ; un `PUT` qui ne change rien rend aussi les avertissements calculés. Le journal d'audit (`journal_entry.created`, `journal_entry.updated`) porte la même liste sous `vatWarnings`, à la **racine** de ses détails, et seulement quand il y en a. Pour chaque groupe dont le code a une catégorie de taux : le taux est celui de la catégorie **à la date de l'écriture** (`GET /vat-rates?date=`) ; la base est le `baseAmount` de la ligne `tax` s'il est posé — la ligne se compare alors seule, avec une tolérance de 0,01 —, sinon la somme des lignes `base` du groupe (en valeur absolue), à laquelle se comparent les lignes `tax` sans `baseAmount` **côté par côté** — celles d'un compte d'impôt préalable (`VatRecoverable`, ou `ForeignVatRecoverable` pour un code étranger) ensemble, celles d'un compte de TVA due (`VatPayable`, ou `ForeignVatPayable` pour un code étranger ; *(depuis la v0.32.0)* un compte différé se compare comme son compte ordinaire, `VatRecoverableDeferred` du côté de l'impôt préalable) ensemble, chaque côté séparément, l'avertissement portant la première ligne du côté —, avec une tolérance de 0,01 par ligne `base` ; l'attendu est la TVA de la base au taux, arrondie au centime, et, du côté de l'impôt préalable, si le code a une part déductible inférieure à 100 %, sa part déductible. Une acquisition (TVA due et impôt préalable dans le même groupe) se compare ainsi des deux côtés : juste, elle n'est pas avertie. En méthode effective, un groupe imposable **sans** ligne `tax` est averti lui aussi (la TVA oubliée, `found` = `"0.00"`) ; son `expected` est celui du seul côté de l'impôt préalable, donc avec la part déductible du code si elle est inférieure à 100 %, même pour une acquisition dont la TVA due, elle, serait entière. Les avertissements se rangent groupe par groupe, puis dans l'ordre des lignes. Cinq codes (tableau au § 10) :

- `{ "code": "VAT_AMOUNT_DEVIATION", "line", "group", "expected", "found" }` — montants en chaînes à deux décimales ;
- `{ "code": "VAT_RATE_MISSING_AT_DATE", "line", "group", "category" }` — aucun taux de la catégorie à la date ;
- `{ "code": "VAT_PURCHASE_CODE_ON_REVENUE", "line", "group" }` — ⚠️ *avertissement neuf, depuis la v0.29.0* : une ligne `base` (ou base différée) d'un compte de produit (`Revenue`), au débit comme au crédit, porte un code de genre `purchase` ou `acquisition` (lu par le genre, jamais par le nom) ; ce montant n'est pas pris en compte au chiffre 200 du décompte, et un code d'acquisition modifie en outre la base des acquisitions (chiffres 382/383). Jamais un refus ; un code `correction` n'est pas averti. Rendu par toutes les routes qui contrôlent une écriture codée (`POST`/`PUT /journal-entries`, assistant TVA, `PATCH /journal-entries/{id}/line-attributes`, vérification à blanc et application du recodage et de l'appariement, acceptation d'un rapprochement ou d'un prestataire de paiement) et retenu à l'audit (`vatWarnings`).
- `{ "code": "VAT_NET_RATE_MISSING", "line", "group", "activityId", "year" }` — ⚠️ *avertissement neuf, depuis la v0.32.0* : en TDFN ou au taux forfaitaire, un groupe dont le code est un **code d'activité** et qui porte une ligne `base` n'a **aucun taux net** de son activité pour l'année civile de la date (`year`) ; `line` est la première ligne `base` du groupe, un avertissement par groupe. L'écriture est enregistrée ; le formulaire de la période ne se calculera pas tant que le taux manque. Rendu par `POST`/`PUT /journal-entries`, l'assistant TVA, `PATCH /journal-entries/{id}/line-attributes` et les acceptations qui créent l'écriture (rapprochement, prestataires de paiement, documents) ; **pas** par le recodage ni l'appariement. Retenu à l'audit (`vatWarnings`).
- `{ "code": "VAT_NET_RATE_METHOD_MISMATCH", "line", "group", "activityId", "year", "rateMethod" }` — ⚠️ *avertissement neuf, depuis la v0.32.0* : même cas, le taux net de l'année est d'une autre méthode (`rateMethod` : `net_tax_rate` ou `flat_rate`) que celle de l'année. Mêmes routes. (La route des taux nets rend le même code sous sa propre forme, `{ code, params }`.)
- `{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line", "group", "year", "method", "reason", "variant" }` — ⚠️ *avertissement neuf, depuis la v0.32.0* : en TDFN ou au taux forfaitaire (`method`), une ligne `base` d'un code suisse que le formulaire de la période ne comptera pas : une **vente sans activité**, sans chiffre, à l'option (205) ou aux diminutions (235) — `reason` vaut toujours `"sale_without_activity"`, `variant` `"taxable"`, `"option"` ou `"reduction"` (même jeu que le formulaire, dont la saisie ne rend que cette raison). Une ligne de TVA (refusée au rang 5) et une contre-passation (non contrôlée) n'en reçoivent pas. L'écriture est enregistrée, jamais refusée ; le formulaire la bloque (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`). Rendu par `POST`/`PUT /journal-entries`, l'assistant TVA, `PATCH /journal-entries/{id}/line-attributes`, la vérification à blanc (`check`) et l'application du recodage et de l'appariement, et les acceptations qui créent l'écriture (rapprochement, prestataires de paiement) ; retenu à l'audit (`vatWarnings`).

**La part non déductible** d'un achat (code d'achat dont la part déductible est inférieure à 100 %) se passe au compte de la charge par une **ligne ordinaire, sans `vat`** ; la ligne `tax` sur le compte d'impôt préalable porte la part déductible, que l'avertissement contrôle.

**La contre-passation** recopie les attributs sans contrôle ni avertissement : elle passe même à une date non assujettie, ou d'une méthode où le code n'est plus valide.

⚠️ **Limites.** (1) **Impôt sur les acquisitions hors assujettissement** : un code `acquisition` est refusé à une date non assujettie (rang 3), alors qu'une personne non inscrite peut être soumise à l'impôt sur les acquisitions au-delà de 10 000 CHF d'acquisitions par année civile (art. 45 al. 2 let. b LTVA) — question ouverte, à trancher avant le formulaire de TVA. (2) **Changement de réglage pendant l'écriture** : le réglage TVA se lit sans verrou, dans l'instantané de la transaction de l'écriture ; une inscription ou une année réglée validée pendant l'enregistrement n'est pas vue, et l'écriture est jugée sur le réglage d'avant, comme si elle avait été enregistrée un instant plus tôt.

**Les doublons** (`409 JOURNAL_ENTRY_PROBABLE_DUPLICATE`, ci-dessus) ignorent les attributs TVA : deux écritures qui ne diffèrent que par le code restent des doublons probables.

**Conversion entre devises** (`POST /journal-entries/conversions`) : une ligne qui porte `vat` est refusée — `400 VALIDATION_ERROR`, `details.entry` (l'écriture, 1 ou 2) et `details.line`, avant tout autre contrôle de la ligne ; un `vat` de mauvaise forme (p. ex. `codeId` non entier) y rend le `400 VALIDATION_ERROR` du contrôle du corps de la conversion, sans `details.entry` ni `details.line`.

⚠️ **Le `PUT` remplace toutes les lignes** : une ligne qui omet `vat` s'écrit **sans code** (§ 8 bis). Relisez l'écriture (`GET /journal-entries/{id}`) et renvoyez `vat` de chaque ligne codée. Pour ne changer **que** des codes, un compte analytique ou le libellé, employez plutôt `PATCH /journal-entries/{id}/line-attributes` (ci-dessous), qui garde les lignes.

### Modifier les attributs d'une écriture — `PATCH /api/v1/journal-entries/{id}/line-attributes`

*(Depuis la v0.27.0.)* **Écriture (`read-write`)**, Comptable et Administrateur ; Consultation et clé `read` → `403`. Corrige le **code TVA, le rôle, le groupe et la base déclarée** d'une ligne, son **compte analytique** et le **libellé** de l'écriture, **sans réécrire l'écriture** : les lignes sont mises à jour **en place** — leurs `id`, leur ordre, leurs comptes, leurs montants, leur partie en devise et leur lettrage ne changent pas, ni la date, le journal, le numéro ou l'exercice de l'écriture. Le geste n'infère jamais un code : il pose ce que vous envoyez.

Corps :

```json
{
  "version": 3,
  "description": "Achat de matériel",
  "lines": [
    { "lineId": 812, "vat": { "codeId": 14, "role": "base", "group": 1 } },
    { "lineId": 813, "vat": { "codeId": 14, "role": "tax", "group": 1 }, "projectId": null }
  ],
  "acknowledgeClosedPeriods": false
}
```

- `version` (entier) **exigé** : celle de l'écriture ; périmée → `409 OPTIMISTIC_LOCK_CONFLICT`.
- `description` : **absent = inchangé** ; une chaîne = le libellé (mêmes règles que la saisie : espaces de tête et de fin retirés, non vide, 500 caractères au plus) ; `null` → `400`.
- `lines` (facultatif ; `null` → `400`) : chaque élément désigne une ligne **de cette écriture** par `lineId` (l'`id` de la ligne dans la réponse d'une écriture). Pour `vat` et `projectId` : **absent = inchangé, `null` = retiré, valeur = posée**. Un `vat` posé **remplace l'objet entier** (même forme et mêmes refus de forme que la saisie, ci-dessus : `{ "role": "tax" }` seul est refusé sur `codeId`) — `activityId` compris (*depuis la v0.32.0*) : un `vat` envoyé sans `activityId` retire l'activité d'une ligne d'exportation, et changer la seule activité est un changement d'attribut de TVA (gels et contrôles ci-dessous, « rien à faire » comparé aussi sur l'activité). C'est le chemin pour rattacher après coup une exportation **facturée** à son activité (une facture écrit ses exportations non ventilées). Une ligne non citée ne change pas.
- `acknowledgeClosedPeriods` (booléen, défaut `false`) : l'accusé de l'avertissement de période close, sans effet hors Administrateur en session.

Tout autre champ — `debit`, `credit`, `accountId`, `foreign`, `lineOrder`, `entryDate`… — est refusé (`400 VALIDATION_ERROR`, message qui nomme le champ) : **les montants, les comptes et la date se modifient par `PUT`**. Sont aussi refusés en forme, avant toute lecture : ni `description` ni élément dans `lines` ; un `lineId` absent ou en double ; plus de 500 éléments ; un élément qui ne porte ni `vat` ni `projectId` ; un rôle différé (`400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`). Un `lineId` qui n'est pas une ligne de l'écriture → `400 VALIDATION_ERROR` (message qui nomme `lines[i].lineId`). Écriture absente ou d'une autre société → `404`.

Réponse : `200` et l'écriture, même forme que le `PUT` (lue dans la transaction, `version` à jour, **mêmes `id` de lignes**), `warnings` omis quand vide. **Rien à faire** — chaque attribut demandé égale déjà l'état présent (en valeur : `"1.0"` égale `"1.00"` ; le libellé comparé après retrait des espaces) — : `200`, rien d'écrit, ni version, ni audit, ni contrôle. Sinon la `version` augmente d'une unité (le libellé seul aussi). Audit : `journal_entry.line_attributes_changed`, `details { before, after, closedPeriodsAcknowledged, vatWarnings? }` (l'instantané du `PUT`, avant et après), au nom de la clé quand une clé agit.

**Les deux sens de `details.line`.** Sur cette route, `details.line` désigne, selon la famille du refus : (1) pour les **refus de forme** (`VALIDATION_ERROR` d'un élément, `lineId` étranger compris, et `VAT_ROLE_DEFERRED_NOT_SUPPORTED`), le **rang de l'élément dans `lines` de la requête** (à partir de 1), celui que nomme le message (`lines[i]`) ; (2) pour les **dix refus de fond** de la TVA (`VAT_CODE_NOT_FOUND` … `VAT_TAX_LINE_WITHOUT_BASE`, ci-dessus) et ceux de l'activité d'une ligne d'exportation (`VAT_LINE_ACTIVITY_NOT_ALLOWED`, `VAT_ACTIVITY_NOT_FOUND`, *depuis la v0.32.0*), le **rang de la ligne dans l'écriture** (`lineOrder`), car ils jugent l'écriture entière, lignes non citées comprises. Les avertissements (`warnings[].line`) suivent le sens (2). Le code dit lequel s'applique : aucun code n'appartient aux deux familles. Un code supprimé entre la lecture et l'enregistrement rend `400 VALIDATION_ERROR` sans `details.line`.

**Les contrôles de TVA** (rangs 1 à 10, ci-dessus) s'appliquent à l'écriture **après** modification, à sa date, **seulement quand le geste change un attribut de TVA** et qu'il reste au moins une ligne codée : une requête de libellé ou de compte analytique seule ne juge pas la TVA de l'écriture, et retirer tous les codes ne contrôle rien. L'exception du rang 2 vaut ici aussi (un code inactif déjà porté par l'écriture reste admis). Une **contre-passation** que l'on recode est contrôlée comme une autre. Le geste ne juge pas la validité des comptes (un compte archivé depuis se recode).

**Gels et périodes closes.** Le geste est jugé contre les gels de l'écriture, après la garde des pièces et des comptes analytiques, avant les contrôles de TVA :

| Gel | Code TVA, rôle, groupe, base, activité | Libellé, compte analytique |
|---|---|---|
| aucun | permis | permis |
| exercice clos, exercice postérieur clos | `400 FISCAL_YEAR_CLOSED` / `LATER_FISCAL_YEAR_CLOSED` | accusé |
| écriture comptée par un décompte de TVA déposé *(depuis la v0.27.0)* | `409 VAT_RETURN_FROZEN` | permis |
| période de TVA déposée et non rouverte, une ligne codée avant ou après le geste *(idem)* | `409 VAT_PERIOD_FILED` | permis |
| gel complet d'un compte | `409 ACCOUNT_FROZEN` | `409 ACCOUNT_FROZEN` |
| période verrouillée | `400 PERIOD_LOCKED`, même accusé *(depuis la v0.27.0 ; accusé avant)* | accusé |
| gel des montants d'un compte | permis | permis |

Sous période verrouillée, le code TVA d'une ligne est **figé** : `acknowledgeClosedPeriods` ne le lève pas, et le refus porte les `details` du verrou (`lockedThrough`, `attempted`).

⚠️ **Changement de contrat** *(depuis la v0.27.0)* : changer le code TVA, le rôle, le groupe ou la base d'une ligne d'une écriture de la période verrouillée rend **`400 PERIOD_LOCKED`** pour tout auteur — là où l'Administrateur en session obtenait `200` avec l'accusé et `409 LINE_ATTRIBUTES_CLOSED_PERIOD` sans lui, et le Comptable ou une clé `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`. Dans le lot de recodage et d'appariement, l'élément refusé porte `PERIOD_LOCKED` au lieu de `LINE_ATTRIBUTES_CLOSED_PERIOD` ou `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`. Le libellé et les comptes analytiques gardent l'accusé. Pour corriger le code, levez le verrou ou reculez-le avant la date de l'écriture.

« Accusé » : réservé à l'**Administrateur en session** (interface web), qui confirme par `acknowledgeClosedPeriods: true` — `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` pour tout autre auteur (Comptable, ou clé d'API quel que soit le rôle de son créateur), accusé ou non ; `409 LINE_ATTRIBUTES_CLOSED_PERIOD` pour l'Administrateur qui n'a pas accusé. `details { entryCount, fiscalYears, lockedThrough }`, comme le changement de compte analytique d'une facture : sous exercice clos et période verrouillée à la fois, les deux sont remplis. Un refus que l'accusé ne lève pas parle avant celui qu'il lève (gel complet et période verrouillée → `ACCOUNT_FROZEN`) ; une requête qui change la TVA et le libellé sous exercice clos est refusée entière.

**Les pièces.** Le libellé et le compte analytique d'une écriture qu'une pièce possède (facture, avoir, facture fournisseur, règlement, transaction rapprochée), d'une écriture contre-passée ou d'une contre-passation sont refusés comme au `PUT` (`409 ENTRY_NOT_MODIFIABLE`, `ENTRY_IS_REVERSED`) ; **leurs attributs de TVA, eux, se recodent** — sauf ceux d'une **écriture de transition convenu ↔ reçu** et de sa contre-passation (*depuis la v0.32.0* : `409 VAT_TRANSITION_ENTRY`, par élément dans le lot du recodage), et ceux de l'**écriture de décompte d'un décompte de TVA** (*depuis la v0.27.0*) : un code posé en ferait une ligne comptée par un décompte suivant, refus `409 OWNED_BY_VAT_RETURN` (par élément dans le lot du recodage : `failed[].errorCode`, `details { documentId, documentNumber }` ; le lot de l'appariement, qui ne propose aucune paire sur ces lignes, refuse l'élément `VAT_PAIRING_NO_LONGER_MATCHES`), et la lecture du recodage ne la propose pas ; de même pour les deux écritures d'une comptabilisation **annulée** (l'écriture de décompte contre-passée et sa contre-passation). Ce refus, définitif, est rendu **avant les gels** : datée d'une période verrouillée, une telle écriture rend `409 OWNED_BY_VAT_RETURN`, non `400 PERIOD_LOCKED` (lever le verrou ne la rendrait pas recodable). Une écriture de réévaluation de fin d'exercice → `409 ENTRY_IS_FX_REVALUATION`. La marque de lettrage n'empêche rien. Un compte analytique **nouveau** sur l'écriture se contrôle (inconnu → `404`, archivé → `409 ILLEGAL_STATE_TRANSITION`, avant les gels) ; un compte analytique déjà présent, même archivé, n'est pas revalidé.

### Assistant de TVA — `POST /api/v1/journal-entries/vat-assistant`

*Depuis la v0.27.0* ([#396](https://github.com/guycorbaz/kesh/issues/396)). Depuis le montant d'une pièce, sa TVA facturée et ses comptes, la route **propose** les lignes codées de l'écriture selon le réglage TVA de la date (`GET /vat-settings/status`). Elle **n'écrit rien** — ni écriture, ni trace d'audit, pas même la ligne de réglages de facturation par défaut d'une société qui n'en a pas — mais, comme tout `POST`, elle est **refusée à une clé en lecture seule** (`403 API_KEY_READ_ONLY`) ; Administrateur et Comptable, clé `read-write` admise, Consultation `403`.

```json
{ "kind": "purchase", "date": "2026-03-10", "accountId": 12, "counterpartyAccountId": 34,
  "vatCodeId": 5, "amount": "108.15", "invoicedVat": "8.15" }
```

- `kind` : `purchase` ou `sale` ; `accountId` : la charge (achat) ou le produit (vente) ; `counterpartyAccountId` : la trésorerie, le débiteur ou le créancier, différent de `accountId` ;
- `vatCodeId` (facultatif) : le code ; absent, il est **proposé** par le compte, comme par `GET /vat-codes/proposal` (le défaut du compte s'il est valide pour la méthode et offert à celle-ci — le code sans impôt préalable ne l'est qu'en méthode effective —, sinon son équivalent) ;
- `amount` : le montant de la pièce, **HT ou TTC selon la convention de l'année** (`pricesIncludeVat` du réglage de l'année ; la réponse le dit dans `amountMode`) ; en TDFN et au taux forfaitaire, toujours TTC ;
- `invoicedVat` (facultatif) : la TVA de la pièce, **prise telle quelle** — jamais recalculée ; son écart à base × taux est averti (`warnings`), non corrigé. Absente, la TVA est calculée au taux de la catégorie du code à la date.

`amount` et `invoicedVat` sont des chaînes décimales (quatre décimales au plus, au plus 1 000 000 000 000), arrondies au centime avant le calcul ; un montant négatif est refusé avant l'arrondi, dans les deux champs (`-0.004` compris), puis `amount` doit rester strictement positif une fois arrondi. La ligne de contrepartie peut dépasser 1 000 000 000 000 (montant HT plus TVA) : `POST /journal-entries` l'accepte, ses montants n'étant bornés que par la colonne (quinze chiffres entiers). Les montants sont abstraits : la route ne connaît pas de devise (une ligne en devise se complète ensuite, § « Écritures en devise ») ; la ligne de TVA reste en CHF.

Réponse `200` :

```json
{ "kind": "purchase", "date": "2026-03-10", "subject": true, "reason": null,
  "method": "effective", "consideration": "agreed", "amountMode": "gross", "pricesIncludeVat": true,
  "vatCodeId": 5, "codeSource": "account", "rate": "8.10", "vatSource": "invoiced",
  "lines": [
    { "accountId": 12, "debit": "100.00", "credit": "0.00", "vat": { "codeId": 5, "role": "base", "group": 1 }, "part": "base" },
    { "accountId": 1170, "debit": "8.15", "credit": "0.00", "vat": { "codeId": 5, "role": "tax", "group": 1 }, "part": "tax" },
    { "accountId": 34, "debit": "0.00", "credit": "108.15", "part": "counterparty" } ],
  "warnings": [ { "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 1, "expected": "8.10", "found": "8.15" } ] }
```

- `subject` / `reason` : le statut de la date (`reason` : `not_registered`, `year_not_set` ou `null`) ; `method`, `consideration`, `amountMode` (`net` \| `gross`) et `pricesIncludeVat` valent `null` hors assujettissement ;
- `codeSource` : `entered`, `account`, `equivalence` ou `null` ; `rate` : le taux tel qu'enregistré, en chaîne d'au moins deux décimales, sans arrondi (`null` sans taux) ; `vatSource` : `invoiced`, `computed` ou `null` ;
- `lines` a **la forme des lignes de `POST /journal-entries`** (`vat` omis sur une ligne sans TVA), plus `part` (`base`, `tax`, `nonDeductible`, `counterparty`), que le `POST` ignore : `lines` **se poste telle quelle** avec une date, un journal et un libellé ; l'écriture est équilibrée, sans ligne à zéro ;
- `warnings` : les avertissements des lignes codées (§ « Lignes codées TVA »), omis quand il est vide.

Les lignes, selon le réglage de la date :

- **méthode effective** : un code est requis, du genre de la pièce (`purchase` pour un achat, `sale` pour une vente). Achat : la charge au débit (`base`), l'impôt préalable au débit (`tax`) sur le compte désigné dans les réglages de facturation (`defaultVatRecoverableAccountId`), la contrepartie au crédit. Vente : la contrepartie au débit, le produit au crédit (`base`), la TVA due au crédit (`tax`) sur le compte désigné (`defaultVatPayableAccountId`). **Scission** : un code d'achat dont la part déductible est inférieure à 100 % porte sa part déductible sur la ligne `tax` et sa part non déductible sur la charge, par une ligne ordinaire, sans `vat` (`part` `nonDeductible`). Un code sans catégorie de taux (vente exonérée, exportée) : deux lignes, sans TVA. Une TVA nulle (taux 0 %, TVA facturée `0.00`) : aucune ligne de TVA, la base reste codée ; une TVA facturée `0.00` sur un code dont le taux à la date n'est pas nul est en outre **avertie** (`VAT_AMOUNT_DEVIATION` sur la ligne `base`, `found` `0.00`), un code à taux 0 % ne l'est pas ;
- **TDFN et taux forfaitaire** : deux lignes au montant TVA comprise, **aucune ligne de TVA**, la base codée si un code est retenu ;
- **hors assujettissement** : deux lignes au montant saisi, sans TVA ; un code saisi est posé tel quel (un code imposable y est refusé, `VAT_CODE_NOT_REGISTERED`).

Une TVA facturée de `0.00` vaut absente là où aucune ligne de TVA n'est possible. ⚠️ **Mode « contre-prestations reçues »** : l'assistant rend **les mêmes lignes**, en rôles `base` et `tax`, et dit le mode dans `consideration` ; une saisie manuelle contre un compte de débiteur ou de créancier compte alors la TVA à la date de l'écriture, et non à celle du paiement — saisissez l'achat ou la vente **à la date du paiement, contre la trésorerie**.

**Refus** (`400`, rien n'est écrit) :

| Code | Condition | `details` |
|---|---|---|
| `VALIDATION_ERROR` | corps mal formé : `kind` absent ou hors liste, `date` absente, mal formée ou d'une année hors 1000-9999, `accountId` ou `counterpartyAccountId` absent, les deux comptes égaux, `amount` absent, non décimal, de plus de quatre décimales, nul ou négatif au centime ou supérieur à 1 000 000 000 000, `invoicedVat` négatif, mal formé, de plus de quatre décimales ou supérieur à 1 000 000 000 000 — le message nomme le champ | — |
| `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` | l'un des deux comptes est le compte de TVA que les réglages de facturation désignent pour le genre (quel que soit son rôle et le statut de la date) | `{ "field": "accountId" \| "counterpartyAccountId" }` |
| `VAT_CODE_NOT_FOUND` | `vatCodeId` inconnu ou d'une autre société | `{ "field": "vatCodeId" }` |
| `VAT_ASSISTANT_CODE_REQUIRED` | méthode effective, aucun code saisi ni proposé | — |
| `VAT_ASSISTANT_CODE_KIND_MISMATCH` | un code de vente sur un achat ou d'achat sur une vente (dans tous les statuts) ; en méthode effective, tout code d'un autre genre que celui de la pièce | `{ "expected": "purchase" \| "sale" }` |
| `VAT_ASSISTANT_NO_TAX_LINE` | `invoicedVat` non nulle alors qu'aucune ligne de TVA n'est possible | `{ "reason": "not_registered" \| "year_not_set" \| "method" \| "no_rate_category" }` |
| `VAT_ASSISTANT_RATE_MISSING` | TVA à calculer, aucun taux de la catégorie du code à la date | `{ "category" }` |
| `VAT_ASSISTANT_VAT_NOT_BELOW_GROSS` | montant TTC, TVA supérieure ou égale au montant | — |
| `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` | une ligne de TVA à poser et aucun compte de TVA désigné pour le genre (ou aucune ligne de réglages de facturation), ou un compte désigné d'un autre rôle (`VatRecoverable` à l'achat, `VatPayable` à la vente) | `{ "reason": "not_configured" \| "wrong_role" }` |
| refus des lignes codées (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`) | les lignes proposées échouent au contrôle de § « Lignes codées TVA » ; le message ne nomme pas de ligne | ceux du contrôle (`line` : le rang dans les lignes que la réponse aurait portées ; `reason`) plus `part` |

Un compte inconnu ou d'une autre société rend `404 NOT_FOUND`, sans dire lequel. Un compte archivé ou non imputable n'est pas refusé ici : c'est `POST /journal-entries` qui le refusera.

### Contre-passer au début de l'exercice suivant — `POST /api/v1/journal-entries/{id}/reverse-at-next-fiscal-year-start`

*Depuis la v0.14.0* ([#232](https://github.com/guycorbaz/kesh/issues/232)) — pour les **transitoires** de fin d'exercice. Écriture (`read-write`), ouverte aux clés comme `/reverse`, **sans corps**. La contre-passation est celle de `/reverse` — mêmes lignes inversées, même liaison (`reversesEntryId`), même lettrage, mêmes refus —, à la date près : elle est datée du **premier jour de l'exercice qui suit** celui de l'écriture (le premier exercice de la société qui commence après la fin du sien, même après un trou), **dans cet exercice**. Réponse `201` et `JournalEntryResponse`, comme `/reverse`. Refus propres, `409` :

- `NEXT_FISCAL_YEAR_MISSING` — aucun exercice ne suit ; `details.fiscalYearName` nomme l'exercice **de l'écriture** ;
- `NEXT_FISCAL_YEAR_CLOSED` — l'exercice qui suit est clôturé ; `details.fiscalYearId`, `details.fiscalYearName` ;
- `VAT_TRANSITION_ENTRY` *(depuis la v0.32.0)* — l'écriture est une transition convenu ↔ reçu : elle se contre-passe à sa propre date, par `/reverse`.

Les autres refus sont ceux de la contre-passation, dont `400 PERIOD_LOCKED` si ce premier jour est dans la période verrouillée et `400 LATER_FISCAL_YEAR_CLOSED` si un exercice postérieur à celui-ci est clôturé. Un interblocage est rejoué par le serveur. L'audit `journal_entry.reversed` porte en plus `"dating": "nextFiscalYearStart"`.

### Supprimer une écriture — `DELETE /api/v1/journal-entries/{id}`

**Ouverte aux clés API** en écriture (`read-write`). *(Depuis la v0.13.0 ; de la v0.12.0 à la v0.12.1, ce `DELETE` rendait toujours `409 ENTRY_IS_POSTED`, code **retiré** depuis.)*

Une écriture se supprime **dans le même cadre qu'elle se modifie** : exercice ouvert, aucun exercice postérieur clôturé, aucune pièce, pas une contre-passation ni une écriture contre-passée, pas le paiement d'une facture fournisseur annulée, date **postérieure** à la période verrouillée, aucune ligne lettrée. Le motif de `GET /journal-entries/{id}` (`modifiable`, `modificationBlockedBy`) vaut aussi pour la suppression — à une exception près : le **gel des montants** d'un compte refuse la suppression (`409 ACCOUNT_FROZEN`) sans fermer la modification d'attributs, si bien que `modifiable` reste `true` ; `editPermission.amounts` le dit (`refused`). Réponse : `204`, sans corps.

La suppression est **tracée** au journal d'audit (`journal_entry.deleted`), avec le **contenu complet** de l'écriture, lignes comprises — et **la clé** qui l'a faite, quand c'est une clé. ⚠️ **Le numéro n'est jamais réattribué** : la suppression laisse un trou dans la numérotation de l'exercice, que la trace d'audit explique.

Refus, **dans l'ordre où ils parlent** — 12 lignes :

| Refus | Code | Statut |
|---|---|---|
| Écriture inconnue ou d'une autre company | `NOT_FOUND` | `404` |
| Exercice de l'écriture clôturé | `FISCAL_YEAR_CLOSED` | `400` |
| Exercice **postérieur** clôturé | `LATER_FISCAL_YEAR_CLOSED` | `400` |
| Écriture contre-passée | `ENTRY_IS_REVERSED` | `409` |
| Écriture qui est elle-même une contre-passation | `IS_A_REVERSAL` | `409` |
| Écriture de transition convenu ↔ reçu (art. 106 OTVA) — elle se contre-passe *(depuis la v0.32.0)* | `VAT_TRANSITION_ENTRY` | `409` |
| Écriture d'une pièce — facture, avoir, facture fournisseur, règlement ou solde, écriture de décompte d'un décompte de TVA (*depuis la v0.27.0*) | `OWNED_BY_INVOICE`, `OWNED_BY_CREDIT_NOTE`, `OWNED_BY_SUPPLIER_INVOICE`, `OWNED_BY_SETTLEMENT`, `OWNED_BY_VAT_RETURN` | `409` |
| Écriture rapprochée d'une transaction bancaire | `MATCHED_BANK_TRANSACTION` | `409` |
| Paiement d'une facture fournisseur **annulée** (règlement détaché) | `DETACHED_SUPPLIER_SETTLEMENT` | `409` |
| Une ligne porte un compte **gelé complètement** à la date de l'écriture *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` (`level: "full"`) | `409` |
| Date dans la période verrouillée (seuil inclusif) | `PERIOD_LOCKED` | `400` |
| Une ligne porte un compte dont les **montants** sont gelés à la date de l'écriture *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` (`level: "amounts"`) | `409` |
| Une ligne de l'écriture est **lettrée** — délettrer d'abord | `ENTRY_LETTERED` | `409` |

Les `details` sont ceux du `PUT` (`documentId`, `documentNumber` ; `fiscalYearId`, `fiscalYearName` ; `letteringCode` ; `ACCOUNT_FROZEN` : `accountId`, `accountNumber`, `level`, `frozenThrough`, `attempted` (la date de l'écriture) ; `PERIOD_LOCKED` : `details.lockedThrough`, `details.attempted` *(depuis la v0.17.4)*, toujours en ISO `AAAA-MM-JJ` ; le texte du `message`, lui, écrit ces dates au format suisse `JJ.MM.AAAA` *(depuis la v0.22.0)* — un client lit les dates dans `details`, jamais dans `message`). ⚠️ Une écriture d'une pièce sous la période verrouillée répond par **sa pièce** (`409`), pas par `PERIOD_LOCKED` : c'est la pièce qui dit où corriger. ⚠️ `ENTRY_LETTERED` parle **après** tous les autres refus, au `PUT` comme au `DELETE` : quand il parle, le délettrage (`DELETE /letterings/{key}`) aboutit, sauf geste concurrent sur les mêmes lignes. ⚠️ Un interblocage est rejoué par le serveur ; s'il persiste, la réponse est un `500` — réessayez.

### Lettrer des lignes — `/api/v1/letterings`

*(Depuis la v0.13.0 ; à l'écran : Mensuel → Postes ouverts.)* Un **lettrage** marque comme se soldant entre elles des lignes d'un **même compte** d'actif ou de passif — une écriture et sa contre-passation, un acompte et sa reprise. Un groupe réunit **de 2 à 200 lignes** dont la somme `débit − crédit` est **exactement nulle** ; pas de lettrage partiel. Sa **clé** est le plus petit identifiant de ses lignes, son **code** cette clé écrite en lettres (`1 → A`, `27 → AA`). L'origine d'un groupe est `manual` quand il est posé par ces routes, `reversal` quand la **contre-passation** l'a posé (une ligne et sa correction — « Modifier une écriture », ci-dessus). L'origine `document` est posée par Kesh sur les lignes d'une **facture client soldée** ou d'une **facture fournisseur payée** ; il suit la pièce et ses règlements. Facture client : dès qu'une facture est soldée — par ses règlements (`POST /invoices/{id}/settlements`, ou un rapprochement accepté), le solde de son reste ou son avoir —, sa ligne de créance et celles de ses règlements, de son solde ou de son avoir **sur le même compte** forment un groupe ; un règlement partiel ne lettre rien, et l'annulation d'un règlement ou du solde (ou le dé-rapprochement) délettre la facture. Le critère est la somme au grand livre : un avoir émis avant la v0.13.0 sur un autre compte que la créance, ou une créance non lettrable, ne forme aucun groupe. Facture fournisseur : le paiement (`POST /supplier-invoices/{id}/pay`, ou la confirmation d'un lot, `POST /payment-batches/{id}/confirm`) lettre sa ligne d'achat et celle du paiement **sur le compte créanciers** ; l'annulation du paiement, ou de la facture payée, la délettre. Le groupe se pose au geste qui solde la pièce ; **à la mise à jour vers la v0.13.0, l'existant est lettré** de la même façon — pièces soldées, contre-passations déjà passées —, sans entrée d'audit, **sauf** une pièce ou une contre-passation dont toutes les lignes sont en période close, qui reste ouverte. Ces routes ne posent ni ne défont un groupe `document`, et l'annulation qui défairait un groupe `document` figé par une période close est refusée (`409 LETTERING_ALL_LINES_IN_CLOSED_PERIODS`, voir les annulations ci-dessous). ⚠️ Une écriture dont une ligne est lettrée ne se modifie ni ne se supprime (`409 ENTRY_LETTERED`) : délettrez d'abord.

**`POST /api/v1/letterings`** — écriture (`read-write`). Corps : `{ "lineIds": [ … ] }`. Réponse `201` : `{ key, code, origin: "manual", accountId, lines: [ { id, entryId, entryNumber, fiscalYearId, fiscalYearName, date, debit, credit } ] }`. ⚠️ Le numéro d'écriture repart à 1 à chaque exercice : il se lit avec `fiscalYearId` / `fiscalYearName`.

**`GET /api/v1/letterings/{key}`** — lecture (`read` suffit, tout rôle). `{key}` est la clé numérique **ou** le code (`27` ou `AA`, minuscules acceptées) ; toute autre valeur, comme un groupe inconnu ou d'une autre company, rend `404`. Réponse `200` — les champs du `POST`, avec l'`origin` réel, plus de quoi **afficher** le groupe et savoir d'avance si `DELETE` aboutira :

```json
{ "key": 27, "code": "AA", "origin": "reversal", "accountId": 7,
  "accountNumber": "2000", "accountName": "Créanciers",
  "manualDissolutionBlockedBy": "LETTERING_LINE_OWNED_BY_DOCUMENT",
  "lines": [ { "id": 27, "entryId": 3, "entryNumber": 12, "fiscalYearId": 1, "fiscalYearName": "2026",
               "date": "2026-03-01", "debit": "0.0000", "credit": "100.0000",
               "journal": "Achats", "description": "…",
               "document": { "type": "supplierInvoice", "id": 9, "number": "FF-12",
                             "internalNumber": "FF-2026-009",
                             "invoiceId": null, "invoiceNumber": null },
               "ownedByDocument": true, "inOpenPeriod": true },
             { "id": 31, "entryId": 5, "entryNumber": 14, "fiscalYearId": 1, "fiscalYearName": "2026",
               "date": "2026-03-20", "debit": "100.0000", "credit": "0.0000",
               "journal": "Achats", "description": "Contre-passation écriture n° 12",
               "document": null, "ownedByDocument": false, "inOpenPeriod": true } ] }
```

- `accountNumber`, `accountName` : le compte du groupe.
- Par ligne, `journal` et `description` : ceux de l'écriture. `document` : la pièce qui possède l'écriture, **même objet et même valeur** que `document` des postes ouverts (ci-dessous) — `null` sans pièce. `ownedByDocument` : la ligne appartient à une pièce — facture, avoir, facture fournisseur, règlement ou solde ; une transaction bancaire seule ne la rend pas possédée (`document` la nomme, `ownedByDocument` reste `false`). `inOpenPeriod` : la ligne est en période ouverte, au sens de la règle des périodes ci-dessous — même valeur que dans les postes ouverts.
- `manualDissolutionBlockedBy` : le code du **premier** refus que rendrait `DELETE`, dans l'ordre du tableau des refus du `DELETE` ci-dessous — `LETTERING_IS_DOCUMENT`, `LETTERING_LINE_OWNED_BY_DOCUMENT`, `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` ou, *depuis la v0.27.0* (valeur additive), `ACCOUNT_FROZEN` (une écriture du groupe est gelée complètement) —, `null` si le délettrage aboutirait. ⚠️ **Indicatif** : il est lu sans verrou, et `DELETE` fait autorité — un geste concurrent (une clôture, un verrou de période, une pièce annulée) peut le démentir. Comme le délettrage, il ne tient pas compte de la lettrabilité du compte : un groupe dont le compte a été retypé depuis se délettre.

Le `POST` garde sa réponse : ces champs n'y figurent pas.

**`DELETE /api/v1/letterings/{key}`** — écriture (`read-write`). Délettre le groupe : ses lignes redeviennent ouvertes. Réponse `204`.

Les deux gestes sont **tracés** au journal d'audit (`lettering.created`, `lettering.removed`), lignes et exercices compris — et **la clé** qui les a faits, quand c'est une clé. Ces mêmes événements sont émis quand Kesh lettre ou délettre une **facture client** — par un règlement, un solde, un avoir, un rapprochement ou une annulation —, avec en plus `documentType` (`"invoice"`), `documentId` et `documentNumber` ; la clé y figure pour le **rapprochement** (`POST /reconciliation/accept`) et, *depuis la v0.17.8*, pour l'**annulation d'un règlement ou d'un solde** (`POST /invoices/{id}/settlements/{settlementId}/cancel`) et le **dé-rapprochement** (`POST /reconciliation/transactions/{id}/cancel`) — délettrage de la pièce et lettrage de la contre-passation ; *depuis la v0.28.0*, un règlement saisi, un solde et un avoir la portent aussi. *Depuis la v0.14.0*, il en va de même d'une **facture fournisseur** réglée par le rapprochement (`documentType` = `"supplierInvoice"`) : la clé figure au lettrage de son paiement ; *depuis la v0.17.8*, aussi à l'annulation de ce paiement (`POST /supplier-invoices/{id}/settlement/cancel`) et à son dé-rapprochement. *Depuis la v0.17.7*, le délettrage des paires de contre-passation quand une facture fournisseur **annulée** repasse en brouillon (`POST /supplier-invoices/{id}/unvalidate`) porte aussi la clé.

**La règle des périodes** : lettrer **comme délettrer** exige qu'**au moins une** ligne du groupe soit en période ouverte — exercice ouvert, aucun exercice postérieur clôturé, date **postérieure** à la période verrouillée (seuil inclusif). Un groupe à cheval sur un exercice clôturé et un exercice ouvert se lettre ; un groupe dont **toutes** les lignes sont en période close ne se lettre ni ne se délettre — le lettrage se fige avec la période.

**Ce qui ne se lettre pas à la main** : les lignes d'une **pièce** (facture, avoir, facture fournisseur, règlement ou solde) — leur lettrage est celui de leur pièce ; et les comptes de charge et de produit, ainsi que les comptes liés à un compte bancaire (archivé compris), qui relèvent du rapprochement bancaire. Une écriture **rapprochée** d'une transaction bancaire, elle, n'est pas une pièce : elle se lettre.

Refus du `POST`, **dans l'ordre où ils parlent** — une requête qui cumule deux causes rend la première :

| Refus | Code | Statut |
|---|---|---|
| Plus de 200 lignes | `LETTERING_TOO_MANY_LINES` | `400` |
| Moins de deux lignes, ou une ligne répétée | `LETTERING_TOO_FEW_LINES` | `400` |
| Une ligne inconnue ou d'une autre company (indiscernables) | `NOT_FOUND` | `404` |
| Lignes de comptes différents | `LETTERING_ACCOUNTS_DIFFER` | `409` |
| Compte non lettrable (charge, produit, compte bancaire) | `LETTERING_ACCOUNT_NOT_LETTERABLE` | `409` |
| Toutes les lignes en période close (exercice clôturé, exercice suivi d'un exercice clôturé, période verrouillée) | `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` | `409` |
| Une écriture du groupe est **gelée complètement** — un compte de **n'importe laquelle** de ses lignes, à sa date *(depuis la v0.27.0 ; le gel des montants n'empêche pas le lettrage)* | `ACCOUNT_FROZEN` | `409`, `details` du `PUT` d'une écriture |
| Une ligne appartient à une pièce | `LETTERING_LINE_OWNED_BY_DOCUMENT` | `409`, `details.documentId` / `details.documentNumber` |
| Une ligne est déjà lettrée | `LETTERING_LINE_ALREADY_LETTERED` | `409`, `details.code` = le code de son groupe |
| La somme n'est pas nulle | `LETTERING_UNBALANCED` | `409`, `details.difference` (décimal en chaîne) |

Refus du `DELETE`, dans l'ordre :

| Refus | Code | Statut |
|---|---|---|
| Clé ou code invalide, groupe inconnu ou d'une autre company | `NOT_FOUND` | `404` |
| Groupe d'origine `document` — il suit sa pièce et ses règlements, et ne se délettre pas à la main | `LETTERING_IS_DOCUMENT` | `409` |
| Groupe `reversal` dont une ligne appartient à une pièce (par exemple l'écriture d'achat d'une facture fournisseur annulée) | `LETTERING_LINE_OWNED_BY_DOCUMENT` | `409` |
| Toutes les lignes en période close | `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` | `409` |
| Une écriture du groupe est **gelée complètement** *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409`, `details` du `PUT` d'une écriture |

Seul le lettrage **à la main** (ces routes) est jugé par le gel : le lettrage que Kesh pose ou défait avec une pièce ou une contre-passation ne l'est pas — il accompagne un geste déjà jugé à la création de son écriture. Le délettrage n'exige pas que le compte soit encore lettrable : un groupe dont le compte a été retypé ou rattaché depuis à un compte bancaire se délettre. ⚠️ `LETTERING_CONCURRENT_CHANGE` (`409`) signale qu'un groupe a changé entre la lecture et l'écriture : réessayez. ⚠️ Un interblocage est rejoué par le serveur ; s'il persiste, la réponse est un `500` — réessayez.

### Les postes ouverts d'un compte — `GET /api/v1/accounts/{id}/open-items`

*(Depuis la v0.13.0 ; à l'écran : Mensuel → Postes ouverts.)* Lecture (`read` suffit, tout rôle). La liste de ce qui reste **ouvert** sur un compte lettrable à une date — de quoi justifier son solde ligne à ligne, aujourd'hui ou à la date de clôture d'un exercice.

**Une ligne est ouverte à la date `X`** si son écriture est datée au plus tard de `X`, et qu'elle n'est pas lettrée, **ou** que son groupe de lettrage contient une ligne datée **après** `X` (le lettrage n'était pas acquis à `X`). « Ouvert » veut dire « non lettré » : **ce qui est listé** ne dépend ni du statut des factures ni de leur date de paiement — ces données ne servent qu'à décrire les lignes listées (`documentState`, ci-dessous). **Invariant** : la somme `débit − crédit` des lignes ouvertes à `X` égale le solde du compte à `X` — toutes ses lignes datées au plus tard de `X`, tous exercices confondus, c'est-à-dire, pour `X` en fin d'exercice, la clôture du compte dans la Balance de cet exercice (au signe près : la Balance donne le solde du côté naturel du compte, cette route `débit − crédit`).

⚠️ **« Au X » n'est pas un instantané** : la vue se calcule sur le lettrage d'**aujourd'hui**. Pour un `X` en période close — dans un exercice clôturé ou suivi d'un exercice clôturé, ou au plus tard à la date de la période verrouillée —, la liste ne change plus, **tant qu'aucun administrateur ne déverrouille la période, ne rouvre un exercice ni ne restaure une sauvegarde**. Au-dessus, elle peut changer : un délettrage, ou l'annulation d'un règlement, fait réapparaître des lignes « au X » ; l'invariant, lui, tient toujours.

Paramètres : `asOf` (`AAAA-MM-JJ`, défaut — y compris `asOf=` vide : la date du jour, à Zurich (depuis la v0.17.7) ; aucune borne métier — une date future rend aussi les écritures datées dans le futur —, mais l'année doit être comprise entre 1000 et 9999), `limit` (défaut 50, ramené entre 1 et 500), `offset` (défaut 0, ramené à 0 s'il est négatif). Réponse `200` :

```json
{ "accountId": 7, "accountNumber": "1100", "asOf": "2026-12-31",
  "balance": "1234.5000", "openTotal": "1234.5000", "total": 42, "offset": 0, "limit": 50,
  "items": [ { "lineId": 1, "entryId": 3, "entryNumber": 12, "fiscalYearName": "2026",
               "date": "2026-03-01", "journal": "Ventes", "description": "…",
               "debit": "100.0000", "credit": "0.0000",
               "document": { "type": "invoice", "id": 9, "number": "F-2026-0009",
                             "internalNumber": null,
                             "invoiceId": null, "invoiceNumber": null },
               "letteringCode": null, "letteringOrigin": null, "letteredOn": null,
               "reason": "unlettered", "documentState": "unpaid", "amountDue": "100.00",
               "manuallyLetterable": false, "inOpenPeriod": true } ] }
```

- `balance` (le solde du compte à `X`), `openTotal` (la somme des lignes ouvertes, égale à `balance`) et `total` (le nombre de lignes ouvertes) portent sur **tout** l'ensemble, non sur la page, et sont lus avec elle dans une même lecture. Les lignes suivent l'ordre du Grand livre : date, exercice, numéro d'écriture, rang de la ligne. ⚠️ Le numéro d'écriture repart à 1 à chaque exercice : il se lit avec `fiscalYearName`.
- `document` : la pièce qui possède l'écriture — `type` parmi `invoice`, `creditNote`, `supplierInvoice`, `settlement` (règlement d'une facture client : `invoiceId` et `invoiceNumber` nomment la facture réglée), `bankTransaction`, `vatReturn` (*depuis la v0.27.0* : l'écriture de décompte d'un décompte de TVA, `id` = le décompte ; la même valeur est la `nature` de l'outil MCP `kesh_postes_ouverts`) ; `number` nul pour un règlement, une transaction, un décompte de TVA et une facture fournisseur saisie sans numéro ; `internalNumber` *(depuis la v0.17.5)* : le numéro interne d'une facture fournisseur, nul pour toute autre pièce, `number` gardant le numéro du fournisseur. Une écriture qui en porte plusieurs (un règlement rapproché) montre la première dans cet ordre. `null` sans pièce. Ces valeurs sont celles de `documentType` au journal d'audit du lettrage.
- `letteringCode`, `letteringOrigin` (`document`, `reversal`, `manual`) et `letteredOn` décrivent le lettrage d'**aujourd'hui** — nuls si la ligne est ouverte aujourd'hui ; `letteredOn` est la date de la ligne la plus tardive du groupe, celle où le lettrage est acquis.
- **Deux champs, deux dates** : `reason` dit pourquoi la ligne est ouverte **à `X`** — `unlettered`, ou `letteredAfterAsOf` (lettrée, mais par un groupe acquis après `X`) ; `documentState` dit où en est **aujourd'hui** la facture client d'une ligne (sa ligne de vente ou un de ses règlements ; `null` pour tout autre ligne, avoir compris) — `paidWithoutSettlementEntry` (marquée payée avant la v0.12.0 sans règlement enregistré : le grand livre porte encore la créance), `nothingDue` (rien à encaisser : réglée, créditée ou soldée), `partiallySettled`, `unpaid`, dans cet ordre de précédence. `amountDue` est son reste dû d'aujourd'hui, **au centime** — deux décimales, quand les montants des lignes en portent quatre — (`null` hors facture client ; négatif en cas de trop-perçu). ⚠️ Pour un `X` passé, `documentState` peut décrire un règlement postérieur à `X` : c'est voulu, l'état de la pièce sert à savoir quoi faire ; le motif **à `X`** est `reason`. Ces deux champs ne filtrent rien.
- `manuallyLetterable` : la ligne est ouverte aujourd'hui et n'est pas celle d'une pièce (facture, avoir, facture fournisseur, règlement) — elle se lettre par `POST /letterings`. Une ligne seulement rapprochée d'une transaction bancaire se lettre. `inOpenPeriod` : la ligne est en période ouverte (exercice ouvert, aucun exercice postérieur clôturé, date postérieure à la période verrouillée) — indicatif, lu sans verrou : un lettrage dont **toutes** les lignes sont hors période ouverte sera refusé.

Refus, **dans l'ordre où ils parlent** :

| Refus | Code | Statut |
|---|---|---|
| `limit` ou `offset` non numérique | (réponse du serveur HTTP, sans `code`) | `400` |
| `asOf` mal formé — rendu avant toute lecture, même pour le compte d'une autre company | `VALIDATION_ERROR` | `400` |
| Compte inconnu ou d'une autre company (indiscernables) | `NOT_FOUND` | `404` |
| Compte non lettrable (charge, produit, compte lié à un compte bancaire) — y compris **devenu** non lettrable : ses groupes restent consultables par `GET /letterings/{key}` | `LETTERING_ACCOUNT_NOT_LETTERABLE` | `409` |

### Les rapprochements proposés — `GET /api/v1/accounts/{id}/lettering-proposals`

*(Depuis la v0.13.0.)* Lecture (`read` suffit, tout rôle). Des **paires** de lignes du compte que Kesh propose de lettrer : ouvertes aujourd'hui, lettrables à la main (`manuallyLetterable`), l'une au débit et l'autre au crédit, **de montants exactement égaux** (aucune tolérance : un règlement amputé de frais bancaires n'est pas une paire), et dont une au moins est en période ouverte (une paire tout entière en période close serait refusée). ⛔ **Kesh n'écrit rien** : accepter une proposition, c'est `POST /letterings` avec ses deux lignes, une à une.

Classement : les paires d'une écriture et de sa **contre-passation** d'abord (`reversalPair`), puis par écart de dates croissant, puis par identifiant de ligne ; **chaque ligne n'apparaît que dans sa meilleure paire**. Pas de proposition à plus de deux lignes.

Paramètre : `limit` (défaut 100, ramené entre 1 et 500) ; **pas d'`offset`** — les paires suivantes se lisent après avoir accepté les premières. Réponse `200` :

```json
{ "accountId": 7, "candidateCount": 340, "total": 12, "limit": 100,
  "items": [ { "amount": "100.0000", "daysApart": 3, "reversalPair": false,
               "debit":  { "lineId": 1, "entryId": 3, "entryNumber": 12, "fiscalYearName": "2026",
                           "date": "2026-03-01", "journal": "Ventes", "description": "…",
                           "document": null, "inOpenPeriod": true },
               "credit": { "lineId": 8, "entryId": 5, "entryNumber": 15, "fiscalYearName": "2026",
                           "date": "2026-03-04", "journal": "Banque", "description": "…",
                           "document": null, "inOpenPeriod": true } } ] }
```

`candidateCount` : les lignes candidates (ouvertes et lettrables à la main) ; `total` : les paires retenues avant `limit`. Chaque ligne d'une paire porte les champs de même nom de la liste des postes ouverts. Un paramètre `offset` est ignoré (la première page est toujours rendue). Refus : ceux des postes ouverts (`400` pour un `limit` non numérique, `404`, `409`), puis, au-delà de **2 000** lignes candidates, `422 LETTERING_PROPOSALS_TOO_MANY_LINES` — jamais une liste tronquée en silence ; les lignes des pièces ne comptent pas.

### Le résumé d'un compte — `GET /api/v1/accounts/{id}/summary`

*(depuis la v0.24.0)* Ce que montre la bulle d'information « i » d'un compte dans l'interface : son nom, son solde
d'ouverture, son solde à une date et ses cinq derniers mouvements. Lecture seule, ouverte à tous les rôles et aux clés
`read`, **sans trace au journal d'audit** (comme la synthèse de l'accueil), jamais servie au serveur MCP.

- `date` (facultatif, `AAAA-MM-JJ`) : la date du résumé ; absente, la date du jour **à Zurich**.
- Le compte : `accountId`, `number`, `name`, `accountType` (`Asset`, `Liability`, `Revenue`, `Expense`), `active` ;
  la période : `date` (celle du résumé), `from` (son premier jour), `fiscalYear` (`id`, `name`, `startDate`, `endDate`).
- La période va du premier jour de l'**exercice en cours à cette date** — le dernier exercice commencé au plus tard ce
  jour-là, que la date tombe dans ses bornes ou après — jusqu'à la date. Sans exercice commencé, elle commence à la
  date même (`fiscalYear` vaut alors `null`).
- `opening` : le solde d'ouverture au premier jour de la période, par la règle du grand livre (compte de bilan :
  cumul depuis l'origine ; compte de résultat : depuis le début de l'exercice) ; `balance` : `opening` plus les
  mouvements de la période. Les deux sont signés du côté naturel du compte (`balanceSide` : `debit` pour un actif ou
  une charge, `credit` pour un passif ou un produit). ⚠️ L'écriture des soldes de départ, datée du premier jour du
  premier exercice, est un **mouvement** de cet exercice : son `opening` y vaut 0, comme au grand livre.
- `movementCount` : le nombre de lignes du compte sur la période ; `lastMovements` : les **cinq dernières**, de la
  plus récente à la plus ancienne, dans l'ordre du grand livre (`lineId`, `entryId`, `entryDate`, `entryNumber` — unique
  par exercice seulement —, `fiscalYearName`, `description`, `debit`, `credit`, et `amount`, signé comme le solde).
- Compte en devise : `currency`, `openingCurrency` et `balanceCurrency` en plus (omis pour un compte en
  devise principale) ; les mouvements restent en devise principale.
- Montants en chaînes décimales à quatre décimales (`"170.0000"`), comme le grand livre.
- Erreurs : date illisible → `400` (rejet de la requête, corps texte, comme les autres rapports) ; date hors des
  années 1000 à 9999 → `400 VALIDATION_ERROR` ; compte inconnu ou d'une autre société → `404 NOT_FOUND`.

```sh
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     "https://kesh.example.ch/api/v1/accounts/12/summary?date=2026-06-30"
```

### Imprimer le plan comptable — `GET /api/v1/accounts/export`

*(Depuis la v0.27.0, [#2056](https://github.com/guycorbaz/kesh/issues/2056) ; ajout, sans rupture : `GET /accounts` et ses réponses ne changent pas.)* Le plan comptable de la société du jeton, en PDF ou en CSV, **sans solde ni période**.

- **Paramètres.** `format=pdf|csv` — minuscules strictes ; absent ou autre (`PDF`, `xml`, vide) : `400 VALIDATION_ERROR`, contrôlé **avant** tout accès. `includeArchived=true|false`, facultatif, `false` par défaut ; une valeur mal formée est refusée par l'extracteur de requête d'axum en `400` au corps texte brut, comme pour `GET /accounts`. Aucun `companyId` : la société est celle du jeton.
- **Droits.** Tous les rôles, Consultation compris, et toute clé d'API, `read` comprise (`401` sans jeton). Jamais servie au serveur MCP. **Aucune trace au journal d'audit** (ni `report.exported`, ni autre) : l'impression du plan n'a pas d'aspect légal.
- **Réponse.** `200`, `application/pdf` ou `text/csv; charset=utf-8`, avec `Content-Disposition: attachment` (`filename` et `filename*` RFC 5987). **Nom** : `kesh-<type>-<société>-<AAAA-MM-JJ>`, où `<type>` est `plan-comptable`, `kontenplan`, `piano-dei-conti` ou `chart-of-accounts` selon la langue de la comptabilité, et la date celle du jour **à Zurich**.
- **Contenu.** Les comptes sortent **dans l'ordre et les groupes de l'écran** : parcours en profondeur depuis les racines, chaque compte suivi de ses sous-comptes, frères par numéro. Un compte dont le parent n'est pas dans la liste (parent archivé, archivés exclus) sort au premier niveau. Par défaut les comptes archivés n'y sont pas ; avec `includeArchived=true`, ils sont à leur place d'arbre, marqués « archivé » (PDF) ou `Etat = archive` (CSV).
- **PDF.** Société, titre, date d'impression, ligne du filtre, puis numéro, libellé et type de chaque compte, l'en-tête des colonnes répété à chaque page. **Tous les libellés suivent `accounting_language` de la société** ; **seul le mot « page » du pied « page X / Y » reste français**, comme dans les autres PDF. Les autres rapports PDF de l'API restent en français.
- **CSV.** UTF-8 avec BOM, `;`, fin de ligne CRLF. Colonnes **fixes, qui ne changent pas avec la langue** : `Niveau;NumeroCompte;NomCompte;Type;Etat` — `Niveau` = profondeur (0 = racine), `Type` = `actif | passif | produit | charge`, `Etat` = `ouvert | archive`. Les noms de comptes sortent tels que saisis, un nom qui commence par `=`, `+`, `-` ou `@` précédé d'une apostrophe. Un plan sans compte : l'en-tête seul.

```sh
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" -OJ \
     "https://kesh.example.ch/api/v1/accounts/export?format=csv&includeArchived=true"
```

### Les factures client codées — code TVA des lignes, articles, contacts

*(Depuis la v0.29.0, [#396](https://github.com/guycorbaz/kesh/issues/396).)*

> ⚠️ **Changements de contrat** : (1) la **validation** d'une facture datée d'une année assujettie en méthode
> effective et en contre-prestations convenues refuse une ligne chiffrée sans code TVA (`400 VAT_CODE_REQUIRED`) —
> étendu par l'Epic 86 aux années en TDFN et au taux forfaitaire (« TDFN et taux forfaitaire », plus bas) ;
> (2) le **taux** d'une ligne codée (et d'un article codé) est **recalculé depuis le code** (avertissement
> `VAT_RATE_FROM_CODE`) ; (3) l'**écriture de vente** d'une telle facture porte des lignes codées : une base par
> (compte de produit, code), **une ligne de TVA par code** (et non plus par taux), liées par `vat_group` ;
> (4) `PUT /products/{id}` **sans `vatCodeId` efface le code** de l'article (remplacement complet) ; (5) un `PUT`
> de brouillon qui ne change que le code ou le type de prix d'une ligne est désormais **enregistré** (il était rendu
> `200` sans rien écrire).

- **Lignes de facture** (`POST /invoices`, `PUT /invoices/{id}`) : chaque ligne accepte `vatCodeId` (le code
  **saisi**, facultatif), `priceType` (`net` ; `gross` → `400 PRICE_TYPE_NOT_SERVED` jusqu'à la prise en charge des
  prix TTC) et `productId` (l'article dont vient la ligne, **transitoire : jamais enregistré**). `productId` sert au
  rang « article » de la proposition et au type de prix (absent : celui de l'article, sinon `net`) ; il **ne fournit
  pas de compte**. Un `productId` inconnu ou d'une autre société → `400 INVOICE_LINE_PRODUCT_NOT_FOUND`,
  `details { line, productId }` (position 1-based de la première ligne refusée), même réponse dans les deux cas ; un
  article archivé est accepté. Une ligne `comment` ou `heading` ne porte ni `vatCodeId` ni `productId` (`400
  VALIDATION_ERROR`, `details { line, field }`). Un code saisi est contrôlé : existe dans la société
  (`VAT_CODE_NOT_FOUND`), code de vente ou hors champ, suisse, **jamais une diminution** (`VAT_SALE_CODE_EXPECTED`),
  `details { line, vatCodeId }` ; son activité, la méthode et l'assujettissement se jugent à la validation. Comme le
  contrôle du taux à la date, ces refus de codage passent **avant le statut** : un `PUT` sur une facture validée dont
  une ligne porte un code refusé rend ce `400`, non `409`.
- **Proposition** (ligne chiffrée sans `vatCodeId`) : le code de l'article (`productId`), filtré comme le défaut du
  compte et remplacé par son équivalent pour la méthode de la date (source `article`) ; sinon le code par défaut du
  **compte de produit effectif** (celui de la ligne, sinon celui des réglages ; source `account`) ou son équivalent
  (`equivalence`). Un code d'achat, de correction, d'acquisition, de diminution ou étranger n'est jamais proposé. La
  proposition n'est **posée que si son taux à la date de la facture égale le `vatRate` envoyé** (ou si sa catégorie
  n'a pas de taux à cette date) ; sinon la ligne reste sans code, taux et montant inchangés, avec l'avertissement
  `VAT_CODE_PROPOSAL_NOT_APPLIED` (`details { proposedVatCodeId, source, sent, codeRate }`). Un champ vidé est
  re-proposé à l'enregistrement suivant. La réponse de `POST` et `PUT` rend, par ligne, `vatCodeId`, `priceType` et
  `vatCodeSource` (`entered`, `article`, `account`, `equivalence`, absent sans code) ; `GET` rend `vatCodeId` et
  `priceType`, jamais `vatCodeSource`.
- **Taux depuis le code** : une ligne codée prend le taux de la catégorie de son code à la date de la facture (0 pour
  un code sans catégorie : exportation, hors champ) ; un `vatRate` envoyé qui diffère est remplacé, avertissement
  `VAT_RATE_FROM_CODE` (`details { sent, applied, vatCodeId }`, taux en nombres). Catégorie sans taux à la date : le
  taux envoyé reste, contrôlé comme avant, avertissement `VAT_RATE_MISSING_AT_DATE` (`{ code, line, category }`). La
  validation ne recalcule pas le taux.
- **`warnings`** : les réponses d'écriture d'une facture (`POST`, `PUT`, `validate`) portent `warnings: [ { code,
  line?, details? } ]` (tableau vide si rien) ; absent de `GET`. `line` est la position 1-based de la ligne de
  facture (absente pour un avertissement de document). Codes : `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`,
  `VAT_CODE_COUNTRY_MISMATCH` (`details.case` : `domestic_customer` — exportation ou prestation à l'étranger, chiffres
  220 ou 221, pour un client suisse ou liechtensteinois ; une prestation exonérée partage le chiffre 220 et avertit
  aussi — ou `foreign_customer_with_vat_number` — ligne imposable pour un client étranger qui a un numéro TVA ; rien
  sans pays connu), `VAT_DOCUMENT_NOT_CODED` (`details.reason` : `received`, pour une année en TDFN ou au taux
  forfaitaire selon les contre-prestations reçues ; ⚠️ `net_tax_rate` et `flat_rate` ne sont plus rendus depuis la
  v0.32.0 — voir « TDFN et taux forfaitaire » ci-dessous —, ni `received` pour une année en
  contre-prestations reçues en méthode effective depuis la v0.32.0 : codée, puis différée),
  `VAT_STATUS_TO_CONFIRM` (validation seulement, *depuis la v0.32.0* ; `details { reason, year,
  vatAmount }`, `reason` : `not_registered` — la facture porte de la TVA à une date sans inscription — ou
  `year_not_set` — la société est inscrite, mais l'année de la facture n'est pas réglée, TVA ou non ; `vatAmount` est
  une chaîne à deux décimales), et ceux de
  l'écriture (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`, forme de l'écriture comptable, `line` = la plus
  petite position des lignes du code du groupe). L'audit de l'enregistrement et de la validation les porte en
  `vatWarnings`.
- **Statut TVA à confirmer** *(depuis la v0.32.0)* : `POST /invoices/{id}/validate` admet un corps
  **facultatif** `{ "acknowledgeVatStatus": true | false }`. Il n'agit que si `VAT_STATUS_TO_CONFIRM` s'applique.
  Absent (sans corps, `{}` ou `null`) : la facture est validée comme avant, et l'avertissement figure dans `warnings`.
  `false` : `409 VAT_STATUS_TO_CONFIRM`, rien n'est écrit, aucun numéro consommé ; Kesh vous rend la main pour
  confirmer. `true` : validée, avertissement compris, et l'accord est à l'audit (`vatStatusAcknowledged`). Une autre
  valeur : `400 VALIDATION_ERROR`. ⚠️ Ici, `false` demande la question ; pour `acknowledgeSettledTransition`
  (contre-passation d'une transition), `false` vaut « absent ». Le jugement suit les contrôles des codes (un `400`
  sur un code passe d'abord) et précède l'exercice et la numérotation.
- **Validation** (`POST /invoices/{id}/validate`) : après les refus existants, les codes des lignes se contrôlent à la
  date de la facture, **sur les positions des lignes** (`details.line`) : `VAT_SALE_CODE_EXPECTED`, puis
  `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`,
  `VAT_BASE_LINE_ON_VAT_ACCOUNT` — en toute année ; puis, en TDFN ou au taux forfaitaire,
  `VAT_CODE_NOT_VALID_FOR_METHOD` avec `details.reason = "activity_missing"` (vente imposable sans activité ;
  contre-prestations convenues seulement) ou `"option_not_allowed"` (code de vente à option ; convenues ou reçues), le premier dans l'ordre des positions (voir « TDFN et taux
  forfaitaire » ci-dessous) ; puis, année servie seulement, **`400 VAT_CODE_REQUIRED`**,
  `details.lines: [ { position, proposedVatCodeId, proposedSource } ]` (la proposition du moment, jamais appliquée par
  le serveur). Rien n'est écrit, aucun numéro consommé. Une ligne à total nul n'est pas exigée. Année servie,
  l'écriture porte : la créance (première ligne, total arrondi compris), une base par (compte, code) — une par ligne
  pour une facture créée avant cette release (`vatRounding = per_line`) —, une ligne de TVA par code au taux non nul
  sur le compte de TVA due, puis l'arrondi (dernière ligne) ; `vat_group` numérote les codes dans l'ordre de leurs
  identifiants. *(Depuis la v0.32.0)* une année en contre-prestations reçues en méthode
  effective est servie : codée, puis écrite en rôles différés sur le compte de TVA due différée (§ *Les pièces d'une
  année en contre-prestations reçues* ; refus `VAT_DEFERRED_ACCOUNT_MISSING`, `…_AMBIGUOUS`). Les années en TDFN ou au
  taux forfaitaire selon les contre-prestations convenues : voir le paragraphe suivant ; selon les contre-prestations
  reçues, elles gardent l'écriture d'avant (lignes sans code), avec `VAT_DOCUMENT_NOT_CODED` (`received`) ; une date
  non assujettie aussi, avec `VAT_STATUS_TO_CONFIRM` s'il y a lieu (ci-dessus). Le gel des
  décomptes déposés tient (`409 VAT_PERIOD_FILED`, et `409 VAT_RETURN_FROZEN` à la dévalidation). Année servie, une
  facture qui porte de la TVA exige un compte de TVA due désigné **au rôle `VatPayable`** : sinon `400
  DESIGNATED_ACCOUNT_WRONG_TYPE` qui nomme le compte (`expectedRole`, `actualRole`), avant l'exercice et la
  numérotation.
- **TDFN et taux forfaitaire** *(depuis la v0.32.0)*. ⚠️ **Changement de contrat** : une
  facture datée d'une année au taux de la dette fiscale nette (`net_tax_rate`) ou au taux forfaitaire (`flat_rate`), en
  contre-prestations **convenues**, est servie en documents codés : la validation refuse une ligne chiffrée sans code
  (`400 VAT_CODE_REQUIRED`, même forme qu'en méthode effective) ; l'écriture porte la créance, **une base par
  (compte, code) TVA comprise** (le montant hors taxe et la TVA légale de la part, telle que le pied la répartit ; une
  par ligne pour une facture `per_line`), **aucune ligne de TVA** et aucun compte de TVA due exigé, puis l'arrondi. Le
  total, le reste dû, la QR-facture et le PDF sont **identiques** à ceux de la même facture en méthode effective ; le
  PDF imprime le **taux légal** de la catégorie du code (jamais le taux net de l'activité, qui ne sert qu'au décompte).
  Les codes sont contrôlés comme toute ligne codée (un code de la seule méthode effective : `400
  VAT_CODE_NOT_VALID_FOR_METHOD`). ⚠️ **Changement de contrat** *(depuis la v0.32.0)* : après les contrôles des codes et avant
  `VAT_CODE_REQUIRED`, une ligne chiffrée dont le code est une **vente imposable** (genre `sale`, sans chiffre du
  formulaire) **sans activité** est refusée — `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode,
  reason: "activity_missing" }` (`vatCode` : le code court ; la première ligne dans l'ordre des positions), message qui
  nomme le code et demande un code d'activité (un code employé, même par un brouillon, n'en change plus) ; rien n'est écrit. Une validation qui réussissait (écriture TVA
  comprise sans code d'activité, code créé avant cette release, importé ou restauré) est désormais refusée. Une
  exportation ou une prestation exonérée (un chiffre posé, sans activité) reste admise. ⚠️ **Changement de contrat**
  *(art. 77 al. 3 OTVA pour la TDFN, art. 97 al. 3 OTVA pour le taux forfaitaire)* : au même contrôle, en
  contre-prestations **convenues ou reçues**, une ligne
  chiffrée au code de vente **à option** (genre `sale`, chiffre 205) est refusée — même code, `details { line,
  vatCodeId, vatCode, reason: "option_not_allowed" }` ; le premier refus des deux raisons, dans l'ordre des positions.
  Un code à option qui n'est plus valide pour la méthode de l'année (installation neuve, ou jeu suisse réinstallé) est
  refusé avant, par le contrôle de la méthode, sans `reason`.
  En contre-prestations reçues, la raison de `VAT_DOCUMENT_NOT_CODED` est `received`,
  quelle que soit la méthode. **Fiche d'une facture validée** (`GET /invoices/{id}`) : `saleForm` — `"tdfn"` (l'écriture
  de vente porte au moins une base codée et aucune ligne de TVA) ou `"separate_vat"` (écriture codée avec TVA, ou non
  codée) — et `saleHasActivityCode` (une base de l'écriture porte un code d'activité) et `saleVatIncluded` (l'écriture
  de vente est TVA comprise — en TDFN, une base porte un code à catégorie de taux) ; absents d'un
  brouillon et des autres réponses.
- **Pays et numéro TVA figés** : la validation fige `supplyCountry` (le pays de l'adresse du contact, `null` s'il n'en
  a pas — jamais un `CH` supposé) et `customerVatNumber` (le numéro TVA du contact) ; une modification du contact ne
  les change plus ; la dévalidation les efface. Lecture : `GET /invoices/{id}` et toute réponse qui rend la facture.
- **Articles** (`POST /products`, `PUT /products/{id}`) : `vatCodeId` (facultatif ; mêmes contrôles qu'une ligne, et
  actif — au `PUT`, contrôlé seulement s'il change) et `priceType` (`net` ; absent : `defaultProductPriceType` des
  réglages à la création, le type de l'article au `PUT`). ⚠️ `PUT` en remplacement complet : **omettre `vatCodeId`
  efface le code**, comme `defaultRevenueAccountId`. Un code posé recalcule le taux de l'article au jour de Zurich
  (`VAT_RATE_FROM_CODE`, ou `VAT_RATE_MISSING_AT_DATE` sans taux) ; le taux enregistré reste contrôlé
  (`VAT_RATE_NOT_VALID_AT_DATE`, un taux désactivé renvoyé reste refusé). `warnings` sur les réponses de `POST` et
  `PUT`. Changer le code d'un article ne touche aucune facture.
- **Contacts** (`POST /contacts`, `PUT /contacts/{id}`) : `vatNumber` (facultatif, remplacement complet au `PUT`) ;
  un numéro qui commence par `CHE` est contrôlé (forme, chiffre de contrôle, suffixe `TVA`/`MWST`/`IVA`/`VAT` accepté)
  et rendu `CHE` + 9 chiffres ; tout autre numéro : 2 à 20 lettres ou chiffres (espaces, points et tirets retirés).
  Refus `400 CONTACT_VAT_NUMBER_INVALID`, `details { field: "vatNumber", reason }` (`swiss_format`,
  `foreign_format`).
- **Réglages** (`GET`/`PUT /company/invoice-settings`) : `defaultProductPriceType` (`net`), absent du corps :
  préservé ; `gross` → `400 PRICE_TYPE_NOT_SERVED`.
- **Proposition par la route** : `GET /vat-codes/proposal?context=sale_document&date=…[&accountId=…][&productId=…]`
  rend la proposition d'une ligne de facture (même calcul que l'enregistrement) : `accountId` facultatif (absent : le
  compte de produit des réglages), `source = "article"` quand l'article l'emporte. `productId` sans `context`, ou un
  `context` inconnu → `400 VALIDATION_ERROR` ; un compte ou un article d'une autre société → `404`. Sans `context`, la
  route rend ce qu'elle rendait.
- **La case « autoliquidation par le preneur »** *(depuis la v0.29.0)* — requêtes `POST /invoices` et `PUT
  /invoices/{id}` : `reverseCharge` facultatif, `true`, `false` ou `null` (« suivre la proposition »). Au `POST`,
  absent = `null`. **Au `PUT`, absent = la valeur enregistrée gardée** (comme l'attribut d'un code TVA : un client qui
  ignore le champ n'efface pas un choix) ; seul un `null` explicite remet la case à la proposition.
  *(L'écran de Kesh envoie toujours le champ, au `POST` comme à chaque `PUT` — `null` tant que la case
  n'est pas touchée ; un client tiers qui l'omet au `PUT` garde le choix enregistré. Aucun changement de contrat.)*
  Toute réponse qui rend une facture porte `reverseCharge` (la valeur enregistrée : `null`, `true`, `false`) ; les
  réponses `POST`, `PUT` et `GET` d'un **brouillon** portent en plus `reverseChargeProposed` (booléen), la proposition
  calculée sur les codes des lignes et le contact du moment (son pays d'adresse `addressCountry` et `vatNumber`) : vraie **si et seulement
  si** une ligne porte un code à l'attribut `reverseCharge` (§ des codes TVA), le pays est dans le territoire TVA de
  l'Union (les vingt-sept États et Monaco, `MC`) et le numéro TVA est présent et non blanc. **Ailleurs le champ est
  absent** (facture validée, dévalidation, autres routes) : non calculé, jamais un `false` supposé. La validation
  **fige** la case (le choix, sinon la proposition sur le pays et le numéro qu'elle fige) : une facture validée porte
  toujours `true` ou `false` — `null` seulement pour une facture validée avant cette story, lue décochée. La
  dévalidation la garde (elle devient le choix du brouillon) ; un avoir lit la case de sa facture. Avertissements
  (`warnings` de `POST`, `PUT` et `validate`, et `vatWarnings` à l'audit ; jamais un refus) : 
  `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` — case effective cochée, `details.case` : `country_unknown` (pays absent),
  `country_not_eu` (pays hors du territoire, Suisse comprise) ou `no_vat_number` (pays du territoire, numéro absent ou
  blanc), un seul cas, dans cet ordre ; `REVERSE_CHARGE_CODE_UNCHECKED` — des lignes portent un code à l'attribut et
  la case effective n'est pas cochée (proposée ou non), `details.lines` (positions 1-based) ;
  `REVERSE_CHARGE_WITH_SWISS_VAT` — case effective cochée et des lignes chiffrées portent un taux de TVA non nul,
  `details.lines`. Ces avertissements n'ont pas de `line`.
- **La mention du PDF** : la mention d'autoliquidation (« Autoliquidation », « Steuerschuldnerschaft
  des Leistungsempfängers », « inversione contabile », « Reverse charge », dans la langue du document) s'imprime sur
  la facture, le rappel et l'avoir **si et seulement si** la case figée est cochée, quels que soient les codes et
  l'assujettissement suisse à la date ; jamais sur un PDF figé avant, ni sur le spécimen de l'e-mail d'essai. Le
  contrôle de place de la validation réserve sa ligne quand la case est cochée, ou à suivre la proposition avec un
  code à l'attribut, quel que soit le client du moment.

### Les factures fournisseur codées — code TVA et TVA facturée des lignes

*(Depuis la v0.29.0, [#396](https://github.com/guycorbaz/kesh/issues/396).)*

> ⚠️ **Changements de contrat** : (1) le **taux de TVA** d'une ligne de facture fournisseur est **contrôlé à la date
> de la pièce** — `400 VAT_RATE_NOT_VALID_AT_DATE` (`details { date, rates, basis: "documentDate" }`, contrat de la
> facture client) — à l'enregistrement (`POST`, `PUT`), à la **complétion** d'une pièce importée **et à la
> validation**, y compris d'un brouillon enregistré avant cette release (ou dont la liste des taux a changé depuis) ;
> (2) la **validation** d'une pièce datée d'une année assujettie en méthode effective, en contre-prestations
> convenues (et, *depuis la v0.32.0*, reçues), refuse une ligne sans code TVA (`400 VAT_CODE_REQUIRED`) ; (3) `lineTotal` est le **montant saisi** :
> net quand `pricesIncludeVat` vaut `false` (comme avant), **brut** quand il vaut `true` ; (4) l'**écriture d'achat**
> d'une telle pièce porte des lignes codées ; (5) `AMOUNT_MISMATCH` de la complétion se juge sur le total des lignes
> **résolues** (code, taux, forme, convention), après les refus de code et de taux.

- **Pièce** : `pricesIncludeVat` (facultatif) — absent à la création, la convention de l'**année** de la date de la
  pièce (`vatYears.pricesIncludeVat`, `false` hors assujettissement), recopiée ; absent au `PUT`, la valeur du
  brouillon est **gardée** (jamais recopiée de l'année, même si la date change d'année). Toute réponse rend
  `pricesIncludeVat`.
- **Lignes** (`POST`, `PUT`, complétion) : `vatCodeId` (facultatif), `vatAmount` (la TVA **facturée**, ≥ 0, au
  centime ; absente : la TVA attendue — net × taux en HT, extraite du brut en TTC ; **`0` est une TVA facturée
  nulle**, non une absence), `declaredBaseAmount` (> 0, au centime). Hors forme : `400 VALIDATION_ERROR`,
  `details { line, field }`. `vatRate` reste requis. **Trois formes de ligne** : *ordinaire* ; *de TVA seule* (TVA
  d'importation facturée par la douane ou le transporteur) — reconnue à la seule présence de `declaredBaseAmount` :
  `quantity` = 1, `vatRate` = 0, sans `vatAmount` (sinon `VALIDATION_ERROR` ou `SUPPLIER_LINE_VAT_NOT_ALLOWED`), le
  `lineTotal` est le montant de la TVA ; *d'acquisition* — code de genre `acquisition` : le fournisseur ne facture
  aucune TVA, le taux de la ligne devient 0 (`VAT_RATE_FROM_CODE`, `applied: 0`), un `vatAmount` > 0 est refusé
  (`400 SUPPLIER_LINE_VAT_NOT_ALLOWED`), la dette envers le fournisseur est le montant facturé. En TTC, une TVA
  saisie égale ou supérieure au brut de la ligne → `400 SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `details.line`.
- **Le code se lit dans la société dès l'enregistrement** : inconnu ou d'une autre société → `400
  VAT_CODE_NOT_FOUND`, `details { line, vatCodeId }`, rien d'écrit (les deux cas sont indistinguables). Les autres
  contrôles du code se jugent à la validation.
- **Taux** : ligne codée (genre `purchase`) → le taux de la catégorie du code à la date de la pièce (0 sans
  catégorie) ; un `vatRate` contraire est remplacé (`VAT_RATE_FROM_CODE`, `details { sent, applied, vatCodeId }`,
  taux en nombres). Ligne sans code, ou code dont la catégorie n'a pas de taux à la date
  (`VAT_RATE_MISSING_AT_DATE`, `{ code, line, category }`) : le `vatRate` envoyé reste et se **contrôle contre la
  liste datée** (0 % compris). **La validation ne remplace jamais un taux** : elle rejoue seulement ce contrôle sur
  les taux enregistrés ; une ligne codée dont le taux enregistré n'est plus celui du code reste telle quelle (le total
  validé est celui du brouillon) et l'écart s'avertit au niveau du groupe.
- **Proposition** (ligne sans `vatCodeId`, à l'enregistrement seulement) : le code par défaut du **compte de charge**
  de la ligne, ou son équivalent pour la méthode de la date ; un code de vente, hors champ, de correction,
  **d'acquisition** ou étranger n'est jamais proposé. Elle n'est posée que si son taux à la date égale le `vatRate`
  envoyé (ou si sa catégorie n'a pas de taux) ; sinon la ligne reste sans code et la réponse porte
  `VAT_CODE_PROPOSAL_NOT_APPLIED` (`details { proposedVatCodeId, source, sent, codeRate }`). Une ligne de TVA seule
  n'est jamais proposée. Les réponses de `POST`, `PUT` et de la complétion rendent par ligne `vatCodeSource`
  (`entered`, `account`, `equivalence`, absent sans code) et, s'il y en a un, `acquisitionCodeId` : le code
  d'acquisition de la famille du code proposé, **rendu seulement**, jamais posé. `GET` ne rend ni l'un ni l'autre.
- **Écart de TVA** : une TVA saisie qui s'écarte de plus d'un centime de l'attendue **avertit** (`VAT_AMOUNT_DEVIATION`,
  `line`, `details { expected, found }`, montants en chaînes), ne refuse jamais.
- **Achat sans impôt préalable** : une ligne d'achat sans TVA à déduire (assurance, frais bancaires, fournisseur non
  assujetti) se code, en année servie, d'un code de genre `purchase` **sans chiffre ni catégorie** (`SANSIP` du jeu
  suisse) : taux 0, aucune ligne de TVA, aucune base déclarée, aucun chiffre du décompte ; il se propose comme tout
  autre code (défaut du compte de charge), jamais sur une ligne qui porte une TVA saisie, ni à une date au taux de la
  dette fiscale nette ou au taux forfaitaire (aucun impôt préalable : ni proposé, ni rendu par
  `GET /vat-codes/proposal?context=purchase_document`, qui rend alors `vatCodeId: null`). ⚠️ **Comportement**
  *(depuis la v0.29.0)* : à une date au taux de la dette fiscale nette ou au taux
  forfaitaire, ce code n'est **proposé par aucun chemin** — `GET /vat-codes/proposal` avec ou sans contexte
  (`vatCodeId: null`, `source: null`), `POST /journal-entries/vat-assistant` (`vatCodeId` et `codeSource` nuls,
  lignes sans code), l'acceptation d'un rapprochement et des frais d'un prestataire (PayPal, Wise, Stripe : la
  ligne de contrepartie s'écrit sans code, la revue n'affiche plus de `vat`, et un `vatCodeId: null` n'écarte plus
  de proposition dans la trace), le recodage (`proposal.reason` = `DEFAULT_NOT_VALID`) ; un code choisi
  explicitement n'est pas refusé pour autant. Hors assujettissement, il reste proposé (il n'exige pas
  l'assujettissement). Jusqu'ici, ces chemins le proposaient en TDFN et au forfait. Une telle ligne ne porte
  **jamais** de TVA : une TVA saisie supérieure à zéro, ou une ligne de TVA seule sous ce code, rend
  `400 SUPPLIER_LINE_VAT_NOT_ALLOWED`, `details { line, field }` (`vatAmount`, ou `vatCodeId` pour la TVA seule), au
  brouillon comme à la validation d'un brouillon enregistré avant. Le pays de l'adresse du fournisseur connu et hors de Suisse et du
  Liechtenstein, une telle ligne **avertit** — l'impôt sur les acquisitions est peut-être dû —
  (`VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`, `line`, sans `details`), au brouillon comme à la validation ; jamais un refus.
- **`warnings`** : `POST`, `PUT`, la complétion et `validate` portent `warnings: [ { code, line?, details? } ]`
  (tableau vide si rien) ; absent de `GET`. Ceux de la validation — `VAT_DOCUMENT_NOT_CODED`,
  `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` et les avertissements de groupe de l'écriture (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`, forme de l'écriture comptable, `line`
  = rang de la ligne d'écriture) — sont aussi dans l'audit `supplier_invoice.validated` (`vatWarnings`).
- **Validation** (`POST /supplier-invoices/{id}/validate`) : après les refus existants (forme, compte analytique, fournisseur,
  comptes de charge), dans cet ordre, **sur les positions des lignes de la pièce** (`details.line`) : taux contre la
  liste datée ; genre et juridiction — un code de genre `purchase` ou `acquisition`, suisse ; une ligne de TVA seule,
  `purchase` seulement — sinon `400 SUPPLIER_LINE_VAT_CODE_KIND`, `details { line, vatCodeId, kind, jurisdiction }` ;
  `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED` (impôt préalable à une date non assujettie),
  `VAT_CODE_NOT_VALID_FOR_METHOD` — en toute année ; puis, **année servie** seulement, `400 VAT_CODE_REQUIRED`,
  `details.lines: [ { position, proposedVatCodeId, proposedSource } ]` (la proposition du moment, jamais appliquée ;
  jamais un code sans impôt préalable sur une ligne qui porte une TVA saisie : `null`).
  Viennent ensuite, **avant l'exercice** (comme le rôle du compte de TVA due d'une facture client) : code
  d'acquisition sans taux à la date → `400 VAT_ACQUISITION_RATE_MISSING`, `details { line, vatCodeId, date }` ;
  compte d'impôt préalable (ou de TVA due, pour une acquisition) que l'écriture codée écrira, présent sans le rôle
  attendu → `400 SUPPLIER_VAT_ACCOUNT_INVALID`, `details { role: "VatRecoverable" | "VatPayable", setting:
  "vatRecoverable" | "vatPayable", reason: "wrong_role" }` (le message nomme le compte et renvoie à un administrateur,
  Administration → Facturation) ; l'impôt préalable se juge avant la TVA due, et un compte d'impôt préalable
  écrit mais **absent** suspend le jugement du rôle de la TVA due : c'est son absence qui se dit, plus loin. Puis
  l'exercice (`FISCAL_YEAR_INVALID`), le compte créanciers, et l'**absence** d'un compte de TVA écrit
  (`400 CONFIGURATION_REQUIRED`, à sa place d'avant). Un refus n'écrit rien, aucun numéro n'est
  consommé. Le gel des décomptes déposés tient (`409 VAT_PERIOD_FILED` ; `409 VAT_RETURN_FROZEN` à la dévalidation
  et à l'annulation).
- **Écriture codée** (année servie) : par ligne, la charge au débit pour sa **base nette** (code, rôle `base`) ; la
  **part non déductible** de sa TVA (selon le code) au débit du même compte, ligne sans code ; par code, une ligne
  `tax` au débit du compte d'impôt préalable pour la somme des parts déductibles ; une ligne de TVA seule écrit une
  ligne `tax` à base déclarée (`vatBaseAmount`), sans ligne de base ; une acquisition écrit sa base, la déduction au
  débit de l'impôt préalable et l'**impôt sur les acquisitions dû au crédit du compte de TVA due** (taux du code à la
  date) ; les créanciers au crédit pour le total, **première ligne au crédit**. `vat_group` numérote les codes dans
  l'ordre de leurs identifiants ; une part nulle n'est jamais écrite. La dette (règlement, lot, règlement groupé,
  lettrage) se lit sur la première ligne au crédit **sans code TVA**.
- **TDFN et taux forfaitaire** *(depuis la v0.32.0)*. ⚠️ **Changement de contrat** : une
  pièce datée d'une année au taux de la dette fiscale nette ou au taux forfaitaire, en contre-prestations convenues,
  n'écrit **aucun impôt préalable** (ni ligne de TVA ni part déductible ; aucun compte d'impôt préalable exigé) :
  chaque ligne est une charge au débit pour son **brut** (`lineGross` : base + TVA facturée saisie, sinon attendue ;
  `lineTotal` d'une pièce `pricesIncludeVat`), codée en rôle `base` si elle porte un code (un code d'acquisition s'y
  écrit sans ligne de TVA : l'impôt sur les acquisitions se calcule au formulaire), sans code sinon ; une ligne de TVA
  seule s'écrit en charge ; les créanciers au crédit pour le total, **identique** à celui de la méthode effective.
  Une ligne peut rester sans code (`VAT_CODE_REQUIRED` ne s'y applique pas) ; un code d'impôt préalable non valide
  pour la méthode est refusé (`400 VAT_CODE_NOT_VALID_FOR_METHOD`). Aucun avertissement de document. Les parts des
  réponses suivent l'écriture : `deductibleVat = 0`, `nonDeductibleVat = lineVat`, `acquisitionTax = 0`, avec ou sans
  code.
- **Contre-prestations reçues en méthode effective** *(depuis la v0.32.0)* : servies — codées, puis
  différées (§ *Les pièces d'une année en contre-prestations reçues*).
- **Années non servies** (TDFN ou taux forfaitaire selon les contre-prestations reçues) : l'écriture d'avant cette
  release (charges, impôt préalable agrégé sans code, créanciers), avec `VAT_DOCUMENT_NOT_CODED` (`details.reason` :
  `received` ; ⚠️ depuis la v0.32.0, `net_tax_rate` et `flat_rate` ne sont plus rendus), et
  `details.uncountedLines: [ { position, form: "acquisition" | "vat_only" } ]` quand la pièce porte des lignes
  d'acquisition ou de TVA seule (écrites en charges ordinaires, sans impôt sur les acquisitions). Date non assujettie :
  même écriture, sans avertissement. Les codes saisis restent sur les lignes.
- **Réponses** : chaque ligne rend `vatCodeId`, `vatAmount`, `declaredBaseAmount` et, calculés à la date de la pièce,
  `lineNet`, `lineVat`, `lineGross`, `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` (`null` s'ils ne se
  calculent pas). ⚠️ Ces parts sont **recalculées à chaque lecture** (codes, part déductible, réglage de l'année et
  taux à la date de la pièce tels qu'ils sont au moment du `GET`), **non lues dans l'écriture** : si la part
  déductible d'un code ou le réglage de l'année change après la validation, elles ne disent plus ce que l'écriture
  d'une pièce validée porte — l'écriture fait foi. La pièce rend `supplierVatNumber` — le numéro TVA du contact, **lu à la lecture** (rien n'est figé)
  —, absent si le contact n'en a pas. Le serveur MCP (`kesh_facture_fournisseur`) rend le **net** de chaque ligne.
- **Complétion** (`POST /imported-supplier-invoices/{id}/complete`) et `PUT` d'un brouillon né de la complétion :
  `AMOUNT_MISMATCH` (`details { expected, actual }`) compare le montant du QR au **brut** des lignes résolues ; une
  acquisition envoyée avec un `vatRate` non nul compte au montant facturé.
- **Proposition par la route** : `GET /vat-codes/proposal?context=purchase_document&accountId=…&date=…` rend la
  proposition de l'enregistrement **sans connaître la TVA de la ligne** : elle peut rendre le code sans impôt
  préalable, que l'enregistrement ne pose pas sur une ligne qui porte une TVA (`400 SUPPLIER_LINE_VAT_NOT_ALLOWED` si
  le client l'y applique) ; `accountId` requis, `productId` refusé (`400 VALIDATION_ERROR`).

### Modifier un contact — `PUT /api/v1/contacts/{id}`

> ⚠️ **Un client qui a des factures émises le reste** *(depuis la v0.28.0)* : `PUT /contacts/{id}` rend **`409 CONTACT_CLIENT_HAS_INVOICES`** (`details.invoiceCount`) quand il décoche `isClient` d'un contact qui a des factures émises (validées, ou annulées par un avoir ; les brouillons ne comptent pas). Rien n'est écrit. Le refus ne porte que sur la décoche : un contact déjà non client se modifie, et se coche, comme avant.
>
> **Le `PUT` est un remplacement complet : un champ omis vaut `false` ou s'efface, `isClient` et `isSupplier` compris.** Une intégration renvoie donc toujours les deux rôles : un `isSupplier` omis retire le rôle de fournisseur, sans refus (`200`) ; un `isClient` omis retire le rôle de client, sauf pour un client qui a des factures émises, refusé en `409 CONTACT_CLIENT_HAS_INVOICES` (une intégration qui omettait `isClient` recevait autrefois `200` et retirait le rôle).

- **`clientInvoiceCount`** : les réponses de `GET /contacts` (une requête groupée pour la page), `GET /contacts/{id}`, `POST /contacts`, `PUT /contacts/{id}`, `PUT /contacts/{id}/archive` et `PUT /contacts/{id}/reactivate` portent le nombre de factures émises du contact. Il est absent des candidats de `…/supplier-candidates`.
- ⚠️ **Nom limité à 70 caractères** *(depuis la v0.32.0, [#2297](https://github.com/guycorbaz/kesh/issues/2297))* : `POST` et `PUT /contacts` refusent en `400 VALIDATION_ERROR` un nom complet de plus de 70 caractères (255 avant), la limite de la QR-facture et du fichier de paiement. Pour une personne, elle porte sur `firstName`, l'espace et `lastName` ensemble. Le compte est celui des points de code Unicode, blancs de bord rognés et accents composés ; le message le donne. Au `PUT`, un nom enregistré plus long est accepté tant qu'il ne change pas.
- **Noms** (`POST` et `PUT /contacts`, `POST /contacts/{id}/persons`, `PUT /contact-persons/{id}`) : un prénom, un nom ou une raison sociale fait seulement de caractères cachés est refusé en `400 VALIDATION_ERROR`, et les accents décomposés d'un nom ou d'une adresse sont enregistrés et rendus composés (NFC), donc différents des octets envoyés.
- **Erreurs** : `409 CONTACT_CLIENT_HAS_INVOICES` comme ci-dessus ; version périmée → `409 OPTIMISTIC_LOCK_CONFLICT` (rendu **avant** le refus) ; contact archivé → `409 ILLEGAL_STATE_TRANSITION`. Une clé `read` reçoit `403`, comme avant.
- Les règles sont celles du manuel d'utilisation, § « Un client qui a des factures émises le reste ».

### Archiver et réactiver un contact — `PUT /api/v1/contacts/{id}/archive` et `…/reactivate`

Corps `{ "version": n }` ; réponse : le contact. `reactivate` *(depuis la v0.31.0)* remet en service un contact archivé, tel qu'il était. Un contact déjà actif est rendu tel quel (`200`).

- **Refus de `archive`** : `409 ILLEGAL_STATE_TRANSITION` (contact déjà archivé, rendu avant le contrôle de la version) ; `409 OPTIMISTIC_LOCK_CONFLICT` (version périmée) ; `404`.
- **Refus de `reactivate`** : `409 OPTIMISTIC_LOCK_CONFLICT` (version périmée) ; `409 CLIENT_NUMBER_ALREADY_EXISTS` quand un contact actif porte son numéro de client, avec `details: { contactId, contactName, clientNumber }` de ce contact (sans `details` si le numéro est pris au même instant) ; `404` ; `400 DATA_LENGTH_OR_RANGE` (numéro de client de plus de 50 caractères une fois normalisé, sur une fiche ancienne).
- **Droits** : Comptable ou Administrateur ; une clé `read` reçoit `403`.

### Le compte d'un client — `GET /api/v1/contacts/{id}/account`

*([#2083](https://github.com/guycorbaz/kesh/issues/2083))* Ce qu'un client doit, et ce qui
l'explique, en une réponse : le solde ventilé, ses factures ouvertes, les frais de rappel non encaissés, le montant à
réclamer et la suite de ses pièces avec un solde courant. Lecture seule, ouverte à **tous les rôles** et aux clés
`read`, **sans trace au journal d'audit**, **jamais servie au serveur MCP** (la balance âgée, elle, lui est servie).

**Paramètres** (facultatifs, ils ne règlent que la chronologie) : `limit` (50 par défaut, ramené entre 1 et 200),
`offset` (0 par défaut, ramené à 0 s'il est négatif), `order` (`desc` par défaut, ou `asc`). **Aucune date** : le
compte est **celui du jour, à Zurich** (`asOf`) ; un règlement daté d'avance y compte déjà, puisque les règlements ne
sont pas filtrés par date.

**Réponse** (montants en chaînes décimales, à quatre décimales au moins ; frais à deux décimales) :

- `asOf` ; `contact` : `id`, `name`, `clientNumber`, `isClient`, `isSupplier`, `active`, tels qu'en base.
- `balance` : `notDue`, `days1To30`, `days31To60`, `days61To90`, `daysOver90`, `total` — **la ligne du contact dans
  la balance âgée** (`GET /reports/aged-receivables`), lue par la même requête ; un client sans reste dû rend six zéros.
- `overdueTotal` = `total − notDue` : tout ce qui est échu.
- `unpaidFees` : la somme des frais de rappel non encaissés des factures de la liste ; `totalToClaim` =
  `balance.total + unpaidFees`.
- `openInvoices` (non paginée) : `invoiceId`, `number`, `date`, `dueDate`, `total` (TTC), `settled`, `amountDue`,
  `unpaidFees`, `status`, `daysOverdue`.
- `chronology` : `total` (nombre de pièces avant pagination), `limit`, `offset`, `order`, `items` — chacune `kind`
  (`invoice`, `creditNote`, `settlement`, `writeOff`, `reminder`), `date`, `documentId`, `invoiceId`, `number` (celui
  de l'avoir pour un avoir, de la facture sinon), `invoiceNumber`, `amount` (signé : `+` augmente le solde ; `null`
  pour un rappel), `feeAmount` (frais d'un rappel, ou part de frais encaissée par un règlement), `levelNumber` (rappel),
  `writeOffNature` (solde d'un reste, en snake_case : `discount`, `bank_fees`…), `runningBalance`.

**Les règles** :

- **Le solde** est la somme des restes dus des factures validées non payées du contact : **sa ligne de la balance
  âgée**, à l'identique. N'y figurent ni une écriture saisie à la main au compte débiteurs (solde d'ouverture,
  journal), ni les frais de rappel. Une facture marquée payée à reste dû non nul (donnée d'avant la v0.12.1) sort du
  solde, et le dernier solde courant de la chronologie s'en écarte de ce reste dû ; le solde fait foi. Le total
  (somme des restes dus bruts) peut différer d'un centime de la somme des restes dus arrondis un à un.
- **Le montant à réclamer** = le solde + les frais de rappel non encaissés ; ces frais sont **hors des livres** tant
  qu'ils ne sont pas encaissés.
- **Les tranches** : non échu (sans échéance, ou échéance aujourd'hui ou plus tard), 1-30, 31-60, 61-90 et plus de 90
  jours de retard ; « en retard » = tout ce qui est échu.
- **La liste des factures ouvertes** porte les factures validées à reste dû non nul (celles que somme la balance âgée)
  et les factures validées dont des frais de rappel restent dus, payées comprises. **Son ordre est celui de
  l'imputation d'un paiement** : la date d'exigibilité (la plus tardive de la date et de l'échéance ; sans échéance, la
  date), puis la date, puis l'ordre d'enregistrement ; une facture d'échéance antérieure peut donc se lire après une
  autre d'échéance plus tardive.
- **Les cinq statuts** (`status`) : `unpaid` (aucun règlement, non échue), `overdue` (aucun règlement, échue),
  `partial` (réglée en partie, non échue), `partialOverdue` (réglée en partie et échue), `feesDue` (frais de rappel
  dus : une facture payée est toujours de ce statut, `amountDue` valant alors zéro même si un reste dû calculé subsiste ;
  une facture ouverte à reste dû nul l'est aussi). « Réglée en partie » = des règlements et un reste dû non nul.
  `daysOverdue` (jours depuis l'échéance) ne vaut que pour `overdue` et `partialOverdue`, `null` sinon. Une facture
  échue aujourd'hui n'est pas en retard ; sans échéance, elle ne l'est jamais. Un reste dû négatif hérité prend le statut
  que ces règles lui donnent.
- **Les frais d'une facture déjà payée** comptent dans le montant à réclamer, au statut `feesDue`, tant qu'ils ne sont
  ni encaissés ni annulés. Une fois une part encaissée, le rappel ne s'annule plus (`ReminderFeeCollected`), et une
  facture payée ne reçoit plus de règlement : pour les solder, annuler d'abord chacun des règlements qui ont encaissé
  une part (la facture se rouvre), puis les rappels ; si l'annulation d'un de ces règlements est refusée (période
  verrouillée, exercice clos…), le refus en donne la cause et les frais restent dus.
- **La chronologie** liste les factures validées (ou annulées par un avoir émis), les avoirs émis, les règlements, les
  soldes d'un reste et les rappels non annulés ; ni les brouillons, ni les rappels annulés. **À date égale** : facture,
  avoir, règlement, solde d'un reste, rappel, puis l'ordre d'enregistrement ; `desc` rend exactement la séquence de `asc`, retournée, et chaque pièce garde son solde
  courant. Un rappel ne
  change pas le solde ; il est daté du jour, à l'heure suisse, de son envoi. **Un règlement montre la part imputée à la
  facture** : dans un règlement groupé, c'est le reste dû entier de la facture, non le montant viré ; l'écart passé au
  compte choisi n'y figure pas, le solde restant juste. Un règlement daté de la veille de sa facture se lit avant elle,
  avec un solde courant négatif.
- **Trois lectures, sans instantané commun** : le solde, la liste des factures ouvertes et la chronologie sont lues l'une
  après l'autre. Un règlement écrit entre deux lectures peut les faire diverger d'une pièce ; cas rare, sans effet sur
  les livres, qu'une nouvelle lecture corrige.
- **Le solde courant** se calcule sur **toute** l'histoire, quelle que soit la page lue : chaque pièce garde le même en
  `asc` et en `desc`.
- **Qui le lit** : tous les rôles ; un contact archivé ou qui n'est pas client se lit aussi (un contact décoché avant la v0.28.0 reste lisible), `contact.isClient`
  étant rendu tel qu'en base.
- **Erreurs** : contact inconnu ou d'une autre société → `404 NOT_FOUND` ; `order` autre que `asc` ou `desc` →
  `400 VALIDATION_ERROR` ; `limit` ou `offset` mal formé (`limit=abc`) → `400` de l'extracteur de requête, au corps
  texte brut. Aucune ne laisse de trace.

```sh
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     "https://kesh.example.ch/api/v1/contacts/42/account?order=asc&limit=100"
```

### Les lignes d'une facture client — le type de ligne (`lineType`)

*(Depuis la v0.20.0, [#1242](https://github.com/guycorbaz/kesh/issues/1242).)* Les lignes d'une facture client portent un type depuis la v0.20.0 : `priced` (ligne chiffrée — la seule forme d'avant, article du catalogue comme saisie libre), `comment` (texte seul) ou `heading` (titre de section). **Toutes les lignes existantes sont `priced`** ; aucune facture ni aucun avoir existant ne change.

- **Création et modification** (`POST /invoices`, `PUT /invoices/{id}`) : chaque ligne accepte un champ optionnel `lineType`, **`"priced"` par défaut** — absent ou `null`, il vaut `"priced"`. Un corps de la v0.19.1, qui ne l'envoie pas, est accepté à l'identique et rend la même réponse, au champ `lineType` près. La valeur **`comment` est acceptée** depuis la v0.20.0 : une ligne de commentaire s'écrit `{"lineType": "comment", "description": "…"}` — texte seul, 1000 caractères au plus, sauts de ligne gardés ; `quantity`, `unitPrice` et `vatRate` **absents ou nuls**, `revenueAccountId` absent ou `null` (un montant non nul ou un compte rend `400 VALIDATION_ERROR` nommant la ligne). La réponse la rend avec des valeurs neutres (`quantity` `"0.0000"`, `lineTotal` `"0.0000"`, `revenueAccountId` `null`). Un commentaire n'entre ni dans les totaux, ni dans le récapitulatif de TVA, ni dans l'écriture de vente ; son taux neutre n'est pas contrôlé contre les taux de TVA en vigueur à la date de la facture ; une facture faite de commentaires seuls s'enregistre en brouillon mais ne se valide pas (total nul). La valeur **`heading` reste réservée** : reconnue, elle est refusée en **`400 VALIDATION_ERROR`** (« Ligne N : le type de ligne heading n'est pas encore disponible »), sans rien écrire. Une valeur **inconnue** (`"subtotal"`, `"product"`) est un rejet de l'extracteur : **`422`**, tel quel.
- **L'ordre des lignes** *(précisé en v0.20.1, [#1756](https://github.com/guycorbaz/kesh/issues/1756), contrat inchangé)* : la `position` d'une ligne est **son rang dans le tableau `lines`** du corps, à partir de 0 ; le client n'envoie aucune position. Réordonner un **brouillon**, c'est renvoyer `PUT /invoices/{id}` avec les mêmes lignes dans le nouvel ordre et la `version` lue (elle passe à `version + 1`) ; les identifiants de ligne changent à chaque `PUT` qui modifie la facture, les lignes étant alors réécrites (un `PUT` sans changement ne réécrit rien : identifiants et `version` restent les mêmes). Les réponses, le PDF et l'export rendent les lignes dans cet ordre ; un avoir reprend l'ordre de sa facture. Le réordonnancement ne change ni les totaux, ni la TVA, ni l'écriture de vente (agrégée par compte et par taux). Une facture **validée** ne se réordonne pas : `PUT` rend `409 ILLEGAL_STATE_TRANSITION`, sans rien écrire. Deux lignes identiques échangées ne changent rien (réponse `200`, même `version`).
- ⚠️ **Changement de contrat** *(depuis la v0.20.0)* : sur une ligne chiffrée, un champ `quantity`, `unitPrice` ou `vatRate` **manquant ou `null`** rend désormais **`400 VALIDATION_ERROR`** nommant la ligne et le champ (« Ligne 2 : la quantité est obligatoire »), **non plus le `422`** d'un champ manquant. Un corps qui envoie les trois champs n'est pas touché.
- **Réponses** : chaque ligne de facture (`POST`, `PUT`, `GET /invoices/{id}`, `validate`, `unvalidate`, règlements) et chaque ligne d'avoir porte `lineType` ; c'est le seul ajout. Un avoir reprend le type et la position de chaque ligne de sa facture.
- **Exports** : les CSV `invoice_lines.csv` et `credit_note_lines.csv` de l'export global gagnent la colonne `line_type`, **en dernière position** — aucune colonne existante ne se décale.
- **Serveur MCP** : la sortie de l'outil `kesh_facture` gagne, sur **chaque** ligne, la clé `typeLigne` (`priced`, `comment` ou `heading`), facture existante comprise — un ajout de clé, sans effet sur un consommateur qui ignore les clés inconnues. ⚠️ **Une exception** : la clé alourdit chaque ligne d'environ 29 octets, et la sortie d'un outil reste plafonnée à 24 576 octets ; une très longue facture qui passait de justesse en v0.19.1 peut être refusée « trop volumineuse ». Sur des lignes minimales, le plafond passe d'environ 94 à 84 lignes ; des descriptions plus longues l'abaissent encore. Les factures courantes (quelques lignes) ne sont pas touchées ; la pagination des lignes est suivie par [#1347](https://github.com/guycorbaz/kesh/issues/1347).

### Les pièces d'une année en contre-prestations reçues — rôles différés

*(Depuis la v0.32.0 ; changement du contrat pour les années réglées en contre-prestations reçues
seulement.)* Une pièce datée d'une année réglée en **contre-prestations reçues** (`consideration: "received"`) en
**méthode effective** est codée comme en convenu (mêmes contrôles, `VAT_CODE_REQUIRED` compris), puis sa validation
écrit la **base** en `base_deferred` et la **TVA** en `tax_deferred` sur le **compte différé** : rôle
`VatPayableDeferred` (*TVA due sur créances ouvertes*) pour `POST /invoices/{id}/validate` et la dette d'une
acquisition, `VatRecoverableDeferred` (*Impôt préalable sur dettes ouvertes*) pour
`POST /supplier-invoices/{id}/validate`. La **TVA d'importation** n'est jamais
différée : toute ligne de TVA seule à base déclarée (sa forme, admise sous tout code `purchase`) reste en `tax` sur le
compte d'impôt préalable, déductible dans la période de la décision de taxation — une TVA seule saisie pour un autre
motif aussi. Le mode se lit **à la date de la pièce**. Montants, comptes de produit et de
charge, codes, groupes, bases déclarées et ordre des lignes sont ceux du convenu ; la créance reste la première ligne,
l'arrondi la dernière. Le formulaire et la concordance ne comptent jamais une ligne différée : c'est le règlement qui
fera naître la TVA dans la période du paiement. Une année en TDFN ou au taux forfaitaire n'est pas concernée :
réglée en reçu, ses pièces s'écrivent sans code (`VAT_DOCUMENT_NOT_CODED`, raison `received`) ; réglée en convenu,
elles s'écrivent TVA comprise (« TDFN et taux forfaitaire », plus haut).

- **Le compte différé** : celui, **unique**, de la société qui porte le rôle, actif, imputable, en CHF. Aucun →
  `400 VAT_DEFERRED_ACCOUNT_MISSING`, `details { accountRole }` ; plusieurs → `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS`,
  `details { accountRole, accountIds }` (triés). Rien n'est écrit, aucun numéro consommé. Une pièce sans TVA
  (exonérée, exportation) n'en demande aucun. Les comptes de TVA due et d'impôt préalable des réglages restent
  exigés et leur **rôle** reste jugé (`CONFIGURATION_REQUIRED`, `DESIGNATED_ACCOUNT_WRONG_TYPE`,
  `SUPPLIER_VAT_ACCOUNT_INVALID`) : le règlement y transférera la TVA. **Ordre des refus** : contrôles des codes,
  rôle du compte de TVA des réglages, exercice, compte de TVA des réglages absent, **puis** le compte différé, puis la
  garde des comptes des réglages écrits.
- **L'avoir** (`POST /credit-notes`). Une vente écrite **en reçu** se contre-passe en rôles différés, sur ses comptes —
  la TVA sur le compte différé **de la vente**, même si le rôle a changé de compte depuis —, **quelle que soit la date
  de l'avoir**, tant que la vente n'a pas été reportée par une transition de mode : sa TVA n'a jamais été déclarée,
  l'avoir la solde là et le formulaire ne compte ni l'une ni l'autre. Une vente codée écrite **en convenu** se contre-passe sur
  ses comptes (TVA due), quelle que soit la date de l'avoir. L'avoir d'une facture
  dont une transition convenu ↔ reçu est vivante corrige la TVA là où elle se trouve (§ « Transition convenu ↔ reçu »). Le repli
  (`VAT_DOCUMENT_NOT_CODED`) s'écrit sans code sur les comptes de la vente tels que lus.
- **Le gel** : une ligne différée est une ligne codée — une pièce datée d'une période de TVA déposée suit la règle
  commune des écritures codées (aujourd'hui `409 VAT_PERIOD_FILED`), sans règle propre au reçu ; les gels de compte
  et d'exercice s'appliquent tels quels. L'annulation d'une facture
  fournisseur recopie les rôles et comptes différés ; la dévalidation supprime les écritures.
- **La saisie** (`POST`/`PUT /journal-entries`, attributs de ligne) refuse toujours les rôles différés
  (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`).
- **Le journal d'audit** *(ajout, toutes années)* : `invoice.validated`, `credit_note.created` et
  `supplier_invoice.validated` portent l'objet **`journalEntry`**, même forme que les détails de
  `journal_entry.created` — `{ id, entryNumber, entryDate, journal, description, version, lines: [{ lineOrder,
  accountId, debit, credit, projectId, foreign?, vat? }] }`, `vat` (`{ codeId, role, group, baseAmount? }`) sur les
  lignes codées seulement. `credit_note.created` et `supplier_invoice.validated` l'**ajoutent** (`journalEntryId`
  reste) ; celui d'`invoice.validated` gagne `version`, `projectId`, `foreign` et `vat`, aucune clé retirée ni
  renommée.
- **`GET /vat-settings`** porte `deferredAccounts` : `{ payable: { status, accountIds }, recoverable: { … } }`,
  `status` = `ok` (un compte, `accountIds: [id]`), `missing` (`[]`) ou `ambiguous` (tous, triés) — le compte que
  retiendrait la validation, quel que soit le réglage des années.

### Le total TVA comprise — tri des factures et TTC d'un avoir

*(Depuis la v0.25.0, [#1874](https://github.com/guycorbaz/kesh/issues/1874) ; ajouts, aucun contrat existant ne change.)*

- **Tri** : `GET /invoices` et `GET /invoices/due-dates` acceptent la valeur de tri `sortBy=TotalTtc`, qui ordonne sur le total TVA comprise, arrondi à 5 centimes compris (`totalTtc` de la réponse) ; départage par identifiant décroissant, comme les autres tris. `sortBy=TotalAmount` trie toujours le hors taxe (`totalAmount`). Une valeur inconnue reste refusée en `400`.
- **Avoirs** : `totalTtc` (total TVA comprise, arrondi recopié de la facture compris) s'ajoute à chaque élément de `GET /credit-notes`, à `GET /credit-notes/{id}` et à la réponse de `POST /credit-notes` ; c'est le total que porte le PDF de l'avoir. `totalAmount` reste le hors taxe.

### L'export CSV de l'échéancier suit le tri

*(Depuis la v0.28.0, [#1929](https://github.com/guycorbaz/kesh/issues/1929).)*

⚠️ **L'ordre des lignes de `GET /invoices/due-dates/export.csv` change** : le fichier suit désormais `sortBy` et `sortDirection`, comme `GET /invoices/due-dates` (jusqu'à la v0.27.0, il était toujours ordonné par échéance, ce que ce guide disait). Sans `sortBy`, l'ordre reste par échéance croissante, factures sans échéance en dernier. À tri égal, les lignes se départagent par identifiant **décroissant**, comme la liste (auparavant croissant). Mêmes route, colonnes, lignes et codes ; une valeur de tri inconnue reste refusée en `400`.

### Filtrer la liste des factures par paiement — `paymentStatus`

*(Depuis la v0.27.0, [#1984](https://github.com/guycorbaz/kesh/issues/1984) ; ajout, aucun contrat existant ne change.)*

- **Paramètre** : `GET /invoices?paymentStatus=all|unpaid|overdue|paid`, facultatif. Absent, ou `all`, la réponse est celle d'avant : aucune facture n'est écartée, brouillons et annulées comprises.
- **Définitions** (les mêmes que `GET /invoices/due-dates?paymentStatus=`) : *payée* = validée dont le reste dû est à zéro (règlement complet, solde par abandon de créance ou par règlement groupé) ; *impayée* = validée non payée, **réglée en partie comprise** ; *en retard* = impayée dont l'échéance est antérieure au jour de Zurich (une échéance égale à aujourd'hui n'est pas en retard ; une facture sans échéance n'est jamais en retard), comme l'indicateur `isOverdue` de chaque élément. `unpaid`, `overdue` et `paid` ne gardent que des factures **validées** ; `all` diffère de l'échéancier, qui ne montre jamais que des factures validées.
- **`total`, `limit`, `offset`** : le `total` compte le filtre.
- **Refus** : une valeur inconnue ou vide (`paymentStatus=bogus`, `paymentStatus=`, casse comprise : `PAID`) rend `400`, au corps texte brut (rejet de l'extracteur d'axum), non en JSON ; un statut `draft` ou `cancelled` associé à un paiement autre que `all` rend `400 VALIDATION_ERROR` (un brouillon ou une annulée n'a pas de paiement), sans rien lire. `status=validated` avec un paiement, et `status=draft` avec `paymentStatus=all`, sont acceptés.
- **Serveur MCP** : l'outil `kesh_factures` n'expose pas ce paramètre (l'outil d'échéancier couvre le paiement).

### Le pied d'une facture ou d'un avoir — `footer` et la règle d'arrondi `vatRounding`

*(Depuis la v0.29.0 ; champs ajoutés en lecture, aucune route neuve.)*

- **La règle, figée sur la pièce** — `vatRounding` : `per_line` (la TVA est arrondie au centime **ligne par ligne**, puis sommée par taux : la règle de toutes les pièces créées avant cette release, dont aucun montant ne change) ou `per_rate` (la TVA est arrondie au centime **une fois par taux**, sur la somme des montants du taux). **Toute facture créée** depuis cette release (`POST /invoices`) prend `per_rate`, sauf une facture émise ailleurs, qui prend celle de son original (`external.vatRounding`) ; la règle est posée à la création et aucune route ne la change — ni `PUT` d'un brouillon, ni validation, ni retour en brouillon. Un avoir prend la règle de sa facture. Elle se lit sur `GET /invoices/{id}` (et toute réponse qui rend une facture : `POST`, `PUT`, `validate`, `unvalidate`, règlements, solde) et sur `GET /credit-notes/{id}` et `POST /credit-notes`.
- **Le pied** — `footer` sur les mêmes réponses : `{ net, vatByRate: [{ rate, net, vat, gross }], gross, rounding, total }`, montants en chaînes. `net` : la somme hors taxe ; `vatByRate` : une entrée par taux **strictement positif**, taux décroissants (`rate` à deux décimales, `"8.10"`), TVA du taux selon `vatRounding` ; `gross` : `net` plus la TVA de tous les taux ; `rounding` : l'arrondi aux 5 centimes, ou, pour une facture émise ailleurs, l'écart avec le total de l'original — **figé** pour une pièce émise, **calculé** d'après le réglage courant, ou d'après l'original tant que l'écart est admis, pour un brouillon (aperçu, comme `roundingAmount` et `roundingIsPreview`) ; `total` : `gross + rounding`, le montant de la QR-facture, du PDF et de `{amount}` de l'e-mail.
- **Les champs existants restent**, tirés du même calcul : `totalTtc` égale `footer.total` pour une pièce émise et `footer.gross` pour un brouillon (l'aperçu d'arrondi n'y entre pas, comme avant) ; `vatBreakdown` (`ratePercent`, `baseHt`, `vatAmount`) reprend `footer.vatByRate`. Un taux dont toutes les lignes valent 0 n'a pas d'entrée, ni dans `footer.vatByRate` ni dans `vatBreakdown`, **y compris sur une pièce existante** (une entrée `0.00` y figurait jusque-là ; aucun montant ne change), et un PDF regénéré ne porte plus cette ligne. Le reste dû (`amountDue`), la liste des factures et des avoirs, l'échéancier et la balance âgée suivent la règle de chaque pièce.
- ⚠️ **Changement de contrat** : le total d'une facture **neuve** peut différer d'un centime par taux de ce que donnait l'arrondi par ligne (deux lignes de 4.995 à 8,1 % : 0.81 de TVA par taux, contre 0.80 par ligne). Une intégration qui recalcule le total doit lire `vatRounding` ; elle peut aussi lire `footer` sans recalculer. L'écriture de vente et la contre-passation de l'avoir portent la TVA du pied, taux par taux.

### Enregistrer une facture émise ailleurs — `external` de `POST /api/v1/invoices`

*(Changement additif, [#1609](https://github.com/guycorbaz/kesh/issues/1609).)* Quand un autre outil facture, il enregistre sa facture dans Kesh avec son numéro et ses montants. Kesh passe l'écriture et la TVA ; il ne renumérote pas la facture et n'en produit pas le PDF. Comptable, Administrateur ou clé `read-write`.

**Deux réglages à faire avant la première facture**, par un administrateur, dans *Administration → Facturation* :

1. **Un format de numéros distinct.** Un numéro sert une fois dans la société. Kesh refuse donc un numéro que son format attribuerait à une prochaine facture (`409 INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE`). Si votre outil numérote comme Kesh, par exemple `F-2026-0012`, donnez un préfixe propre à ses factures, ou changez le format de Kesh, une fois. C'est nécessaire même si vous ne facturez jamais dans Kesh. Un format sans année réserve tous les numéros de sa forme. Kesh juge les exercices existants, l'année de la facture, celle d'avant et celle d'après. Il ne voit pas venir une année plus lointaine, un futur exercice dont le nom n'est pas l'année (`{FY}`), ni un format changé plus tard : si un numéro externe s'y trouve déjà, la facture de Kesh de ce rang ne se valide pas (`400 NUMBER_FORMAT_UNRENDERABLE`) avant un changement de format. Un préfixe propre évite tous ces cas.
2. **Le compte de différences d'arrondi.** Un écart avec l'original, même d'une fraction de centime, y va. Sans ce compte, la validation refuse (`400 ROUNDING_ACCOUNT_NOT_CONFIGURED`).

**Trois gestes** :

```sh
# 1. Créer le brouillon
curl -X POST "$KESH_URL/api/v1/invoices" \
  -H "Authorization: Bearer $KESH_API_KEY" -H "Content-Type: application/json" \
  -d '{
    "contactId": 7, "date": "2026-02-10", "dueDate": "2026-03-12",
    "lines": [ { "description": "Abonnement", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10" } ],
    "external": {
      "number": "WEB-1042", "totalInclVat": "108.10", "vatTotal": "8.10",
      "paymentReference": "RF18539007547034", "vatRounding": "per_line"
    }
  }'
# 2. Joindre le PDF que le client a reçu
curl -X PUT "$KESH_URL/api/v1/invoices/42/original-pdf" \
  -H "Authorization: Bearer $KESH_API_KEY" -F "file=@WEB-1042.pdf"
# 3. Valider, sans corps
curl -X POST "$KESH_URL/api/v1/invoices/42/validate" \
  -H "Authorization: Bearer $KESH_API_KEY"
```

- **Le client** est celui de `contactId` : Kesh n'en crée pas.
- **`external`** : `number` (1 à 64 caractères de la QR-facture suisse, lettres accentuées comprises, sans caractère de contrôle ni invisible, chiffres de 0 à 9), `totalInclVat` et `vatTotal` (positifs ou nuls, au centime, la TVA au plus égale au total) sont obligatoires. `paymentReference` (140 caractères au plus, sans caractère de contrôle ni invisible) et `vatRounding` sont facultatifs. Un autre champ, ou une valeur hors de sa règle, rend `400 VALIDATION_ERROR` ; un numéro hors de sa règle rend `400 INVOICE_EXTERNAL_NUMBER_INVALID`, et le message nomme le signe refusé. Un signe que le code QR remplace est refusé aussi, comme un tiret long (`2026–014`) ou une apostrophe courbe : envoyez un trait d'union ordinaire (`2026-014`), car un rappel de Kesh porte ce numéro dans sa QR-facture. Le message de ces refus nomme le champ comme à l'écran, dans la langue de l'installation ; en français : « Numéro de la facture » pour `number`, « Total TVA comprise » pour `totalInclVat`, « TVA totale » pour `vatTotal`, « Référence de paiement » pour `paymentReference`.
- **Les lignes** sont hors taxe, prix à quatre décimales au plus. Si l'original affiche des prix TVA comprise, donnez une ligne hors taxe par code TVA et par compte de produit.
- **`vatRounding`** est la règle de l'original : `per_line` s'il arrondit la TVA à chaque ligne, `per_rate` s'il l'arrondit une fois par taux. Par défaut `per_rate`, la règle des factures de Kesh.
- **`paymentReference`** est la référence que le client recopie en payant : référence QR, `RF` ou autre. Elle sert au rapprochement bancaire : `GET /reconciliation/proposals` donne `referenceScore = 1` à la facture si la transaction cite cette référence en entier (blancs, casse et accents ignorés, six caractères alphanumériques au moins, ni lettre ni chiffre à côté). À défaut, le numéro de la facture compte de même : `referenceScore = 1` s'il est cité en mot entier, `0.5` s'il ne l'est qu'à une description près. Une description est un mot qui commence par trois lettres au moins, derrière un `-`, un `/` ou un `_` : `RE-2026118` et `RE-2026118-Exemple-Chaise` se reconnaissent donc l'un l'autre, et celle des deux factures dont le numéro complet est cité passe devant. Deux exceptions, quand la facture enregistrée porte le numéro long et que le paiement ne cite que ce qui précède la description : rien si cela finit par une année seule (`RE-2026-Exemple`), ni si une partie faite seulement de chiffres suit la description (`INV-2026-WEB-00118`), à moins que le nombre qui la précède ne compte neuf chiffres au moins. Un chiffre, une ou deux lettres, « bis » ou « ter » désignent une autre pièce : `RE-2026118-2` ne désigne pas `RE-2026118`, ni `AV-RE-2026118`. Kesh cherche dans quatre textes de la transaction, chacun à part : référence, identifiant de bout en bout, identifiant de la banque, motif libre (à défaut, le libellé de la banque). Si la première valeur non vide des trois premiers est une référence QR valide, le numéro ne se cherche pas. Kesh propose, il ne rapproche jamais d'office, et le montant et les dates restent nécessaires.

**Répéter un envoi** ne crée jamais de doublon. La même demande rend `200` et la facture, dans son état du moment, avec `alreadyRecorded: true` ; rien n'est écrit. Après une coupure, renvoyez donc la création, puis reprenez au geste qui manque : `status` dit si la facture est validée, `pdfFrozenAt` si l'original est joint. Renvoyer le même PDF ne change rien. `10.0` et `10.00`, ou des espaces en bord de texte, font la même demande ; tout autre changement rend `409 INVOICE_EXTERNAL_NUMBER_TAKEN`.

**Kesh recalcule** la TVA et le total depuis les lignes, et les compare à l'original, à la création puis à la validation :

- **La TVA** : un centime d'écart au plus par ligne taxée, cinq au plus. L'écriture porte la TVA de Kesh, et l'avertissement `INVOICE_EXTERNAL_VAT_DIFFERENCE` donne les deux montants (`details { vatTotal, computedVat }`). Au-delà : `400 INVOICE_EXTERNAL_VAT_MISMATCH`.
- **Le total** : 5 centimes d'écart au plus, écart de TVA compris. Il va au compte d'arrondi, sans TVA ; le client doit exactement le total de l'original. Au-delà : `400 INVOICE_EXTERNAL_TOTAL_MISMATCH`.
- L'arrondi à 5 centimes et le montant minimum de la société ne s'appliquent pas.

**En lecture**, la facture porte `external { totalInclVat, vatTotal, paymentReference, totalDifference, vatDifference }`, les écarts valant original moins calcul de Kesh ; `pdfOrigin` vaut `external`. Dans `GET /invoices`, la ligne porte `createdAsExternal: true`. Une facture de Kesh n'a ni l'un ni l'autre, même avec un PDF d'origine.

**Corriger.** `PUT /invoices/{id}` corrige les lignes, le client ou la date ; il ignore `external`. Si la correction écarte les montants de l'original, la réponse montre les écarts et la validation refuse. Les champs d'`external` ne se corrigent pas : un administrateur supprime le brouillon, ce qui libère le numéro, puis vous le recréez. Une clé ne peut pas supprimer un brouillon.

**Valider sans l'original** est permis ; l'avertissement `INVOICE_ORIGINAL_PDF_MISSING` le rappelle. Sur un brouillon, un PDF déjà joint ne se remplace pas, même avec `replace=true` : validez d'abord, puis remplacez-le.

⚠️ Kesh ne lit pas le PDF : il ne compare que les montants que vous donnez.

### Valider une facture — un numéro impossible à produire

**`POST /api/v1/invoices/{id}/validate`** attribue à la facture le numéro que produit le format des réglages (*Administration → Facturation*). Si ce numéro ne peut pas être produit — rendu de plus de 64 **octets** (une lettre accentuée en compte deux, « – » ou « € » trois, un emoji quatre), accolade dans le nom de l'exercice sous un format qui le reprend (`{FY}`), numéro **déjà attribué** dans la société, format enregistré illisible —, la validation rend **`400 NUMBER_FORMAT_UNRENDERABLE`** (`details { document: "invoice", cause }`, avec `number` pour un numéro déjà attribué, § 10) ; rien n'est écrit, aucun numéro n'est consommé, la facture reste un brouillon. Réessayer telle quelle rend le même refus : il faut corriger le format (ou le nom de l'exercice, seulement si le format le reprend par `{FY}`). ⚠️ **Changement de contrat** *(depuis la v0.17.7)* : un rendu impossible rendait `500 INTERNAL_ERROR`, un numéro déjà attribué `409 RESOURCE_CONFLICT` — un client qui retentait sur ces codes cesse de le faire. Une facture dévalidée, qui reprend son numéro, n'y est pas exposée.

### Valider une facture — une ligne plus haute qu'une page du PDF

*([#1364](https://github.com/guycorbaz/kesh/issues/1364), [#1374](https://github.com/guycorbaz/kesh/issues/1374).)* Le PDF d'une facture, d'un rappel ou d'un avoir a **autant de pages qu'il en faut** : les lignes continuent d'une page à l'autre, sans jamais se couper ; les totaux suivent la dernière ligne, la section de paiement est en bas de la dernière page. *(Depuis la v0.29.0.)* Le pied de TVA (net, TVA par taux avec sa base, brut, arrondi), le total, les conditions de paiement, les mentions de TVA (autoliquidation comprise) et le bloc d'un rappel s'impriment ensemble sur la dernière page des lignes, **au-dessus de la section de paiement, jamais sur elle** ; s'ils n'y tiennent pas, sur une page de plus ; aucun de ces éléments ne fait refuser une validation ni un rendu. Le seul refus : **une ligne plus haute qu'une page entière** (un commentaire très long, fait surtout de lignes vides, ou une désignation de 45 lignes imprimées ou plus). Kesh le vérifie à la validation : **`POST /api/v1/invoices/{id}/validate`** d'un tel brouillon rend **`400 INVOICE_LINES_DO_NOT_FIT_PDF`**, avant tout le reste, et **rien n'est écrit** — la facture reste un brouillon modifiable, sans numéro neuf ni écriture, à la même version, et aucun numéro n'est consommé ; une facture dévalidée qui se revalide y passe de même. Le `message`, localisé et destiné à l'utilisateur, nomme la ligne (son rang et le début de son texte), ses lignes imprimées et celles d'une page, et ce qu'il faut faire. `details` : `{ "line": <rang, depuis 1>, "rowsNeeded": <lignes imprimées>, "rowsAvailable": <lignes d'une page> }`, lisible par machine. **Ajout** *(depuis la v0.27.0)* : une facture que la version précédente refusait faute de place (au-delà de huit lignes imprimées, moins avec un récapitulatif) se valide désormais, et son PDF a plusieurs pages ; le code ne se rencontre plus que pour une ligne plus haute qu'une page, et `details` s'ajoute à sa réponse. En sens inverse, un brouillon dont une désignation de ligne chiffrée imprimerait 45 lignes ou plus (le refus se compte en lignes imprimées, comme pour un commentaire), que la version précédente validait en la tronquant, est désormais refusé par ce code, et une pièce déjà validée qui en porterait une se refuse au rendu (`400 INVOICE_TOO_MANY_LINES_FOR_PDF`).

*(Depuis la v0.20.0.)* Le PDF d'une facture tenait alors sur une page A4 : huit lignes imprimées au plus, moins avec un récapitulatif, et la validation refusait le surplus, avec un `message` qui disait les lignes demandées et offertes, et **aucun `details`**. Le rappel d'une facture qui remplissait juste sa page pouvait aussi être refusé (`400 INVOICE_TOO_MANY_LINES_FOR_PDF`) : la sortie était d'annuler la facture par un avoir et de la refaire sur deux factures. ⚠️ **Changement de contrat** *(depuis la v0.20.0)* : une facture que la v0.19.1 validait — puis refusait au premier `GET /invoices/{id}/pdf` — était refusée à la validation.

### Le taux de TVA à la date du document

*(Depuis la v0.27.0, [#395](https://github.com/guycorbaz/kesh/issues/395).)* ⚠️ **Changement de contrat** : factures (`POST /invoices`, `PUT /invoices/{id}`, `POST /invoices/{id}/validate`), avoirs (`POST /credit-notes`) et articles (`POST /products`, `PUT /products/{id}`) refusent un taux de TVA qui n'est pas **en vigueur à la date du document** — un taux actif dont `validFrom <= date < validTo`, comme `GET /vat-rates?date=` (note ¹ᵇ du § 7) — en **`400 VAT_RATE_NOT_VALID_AT_DATE`**, `details { date, rates, basis }` (§ 10) ; là où un taux actif à une autre date était accepté (une facture de 2026 à 7,7 %, de 2023 à 8,1 %), et où un taux **inconnu** de la société rendait `400 VALIDATION_ERROR`. Rien n'est écrit : ni brouillon, ni numéro, ni écriture, ni version.

- **Facture** : les taux des **lignes chiffrées** (un commentaire n'est pas contrôlé), à la date reçue ; un `PUT` qui change la date est jugé à la **nouvelle**. Le taux est contrôlé avant le statut : un `PUT` sur une facture validée à un taux hors de sa date rend ce refus, non `409`. La **validation** rejuge les taux à la date de la facture, après la capacité du PDF (`INVOICE_LINES_DO_NOT_FIT_PDF` d'abord) et les réglages, avant les comptes de produit et l'exercice : un brouillon enregistré avant la mise à jour à un taux hors de sa date, ou dont un taux a été désactivé depuis, ne se valide plus tant que le taux n'est pas corrigé. `basis = "documentDate"`.
- **Avoir** : il reprend les taux de la facture créditée et les juge **à la date de cette facture**, non à la sienne (un avoir de 2024 sur une facture de 2023 à 7,7 % est accepté) ; il est refusé si l'un d'eux n'y était pas en vigueur, ou a été **désactivé** depuis la validation. `basis = "invoiceDate"`, `date` = date de la facture. La réactivation d'un taux ne se fait que par `PUT /vat-rates/{id}` avec `active: true`, route d'**administration** (un Administrateur en session ; une clé d'API reçoit `403 API_KEY_ADMIN_FORBIDDEN`), qui **remplace le taux en entier** : renvoyez son `label`, son `validTo` et sa `version` actuels, lus par `GET /vat-rates?history=true` — un `validTo` omis rend le taux valide sans fin. Elle est refusée (`400 VALIDATION_ERROR`, chevauchement) si un autre taux actif de la catégorie couvre déjà la période du taux.
- **Article** : un taux **non échu au jour** (horloge de Zurich) — actif, `validTo` absente ou postérieure à aujourd'hui ; un taux futur est admis —, le prédicat de `GET /vat-rates` sans paramètre ; contrôlé à chaque enregistrement, même pour un changement de nom. `basis = "today"`, `date` = aujourd'hui.
- `rates` : les taux refusés, en chaînes d'au moins deux décimales, sans arrondi (`"8.10"`, `"8.101"`), en ordre croissant.
- **Limites** : les factures fournisseur ne sont pas contrôlées côté serveur (à venir avec les documents codés) ; la saisie d'un achat ou d'une vente passe, *depuis la v0.27.0*, par l'assistant de TVA du serveur (§ « Assistant de TVA »), dont le taux est celui de la catégorie du code à la date de l'écriture. Le taux se juge à la **date de la facture** : une prestation effectuée avant un changement de taux et facturée après ne peut pas porter l'ancien taux (limite du contrôle de la facture : une *écriture* saisie à l'ancien taux, elle, est admise et va au chiffre de l'ancien taux au formulaire de TVA, qui la signale sans bloquer). L'abandon de créance (`POST /invoices/{id}/write-off`) ne contrôle pas les taux.

### Valider une facture — le contact devient client

> ⚠️ **Changement de comportement** *(depuis la v0.28.0)* : **`POST /api/v1/invoices/{id}/validate`** coche la case « Client » (`isClient`) du contact de la facture quand il ne l'avait pas, dans la même transaction que la validation, avec une ligne `contact.updated` au journal d'audit (détails `cause: "invoice.validated"` et `invoiceId`). Le rôle n'est jamais retiré, ni par la dévalidation, ni par la suppression d'un brouillon, ni par un avoir.
>
> **La pose incrémente la `version` du contact** : une intégration qui garde cette `version` reçoit `409 OPTIMISTIC_LOCK_CONFLICT` à son prochain `PUT`. Relisez le contact après une validation qui rend `contactMarkedClient: true`.
>
> **Effet croisé** : après la pose, le contact a une facture émise ; un `PUT` qui envoie `isClient: false`, ou qui omet le champ, est alors refusé en `409 CONTACT_CLIENT_HAS_INVOICES` (voir l'avertissement sur ce code plus haut). Une intégration qui tient ses fournisseurs par `PUT` sans `isClient` échoue donc après leur première facture de vente.

La réponse de la validation porte un champ **`contactMarkedClient`** (booléen) : `true` si la validation vient de cocher la case, `false` si le contact était déjà client. Il n'existe **que** dans cette réponse : ni `GET`, ni `PUT`, ni `POST /invoices`, ni la dévalidation, ni les règlements ne le portent. Une clé `read-write` obtient la même pose et la même réponse ; la ligne d'audit nomme la clé et son créateur, comme `invoice.validated` ([#431](https://github.com/guycorbaz/kesh/issues/431)). Les contacts existants ne sont pas corrigés d'office : ils reçoivent le rôle à la validation de leur prochaine facture. Aucune migration.

### Le PDF d'une facture — `GET /api/v1/invoices/{id}/pdf`

Le PDF d'une facture se **fige** au premier téléchargement après la validation, ou au premier envoi par e-mail : les suivants rendent les mêmes octets. Ce premier `GET` écrit donc, même fait par une clé `read`, et `HEAD` aussi.

**`?freeze=false`** *(changement additif, depuis la v0.32.0, [#1713](https://github.com/guycorbaz/kesh/issues/1713))* lit sans rien écrire : ni fichier, ni colonne, ni trace d'audit.

| État de la facture | Réponse avec `freeze=false` |
|---|---|
| PDF figé ou d'origine, quel que soit le statut | `200`, les mêmes octets que sans le paramètre |
| Fichier perdu, altéré | `410 INVOICE_PDF_GONE`, `500` |
| Brouillon ou annulée, sans PDF | `400 INVOICE_NOT_VALIDATED` |
| Validée, émise hors de Kesh, sans son original | `409 INVOICE_ORIGINAL_PDF_MISSING` |
| Validée, pas encore figée | `409 INVOICE_PDF_NOT_FROZEN` |

Absent ou `true` : le premier téléchargement fige. Toute autre valeur rend `400 VALIDATION_ERROR`. ⚠️ Un Kesh d'une version antérieure **ignore** le paramètre et fige, comme toute version si son nom est mal écrit.

### Le PDF d'origine d'une facture — `PUT /api/v1/invoices/{id}/original-pdf`

*(Changement additif, [#1609](https://github.com/guycorbaz/kesh/issues/1609).)* Quand un autre outil a émis la facture, joignez-lui le PDF que le client a reçu. Kesh le garde tel quel : `GET /invoices/{id}/pdf` et `POST /invoices/{id}/send-email` rendent ces octets, et Kesh ne produit plus jamais le sien pour cette facture. Comptable, Administrateur ou clé `read-write`.

```sh
curl -X PUT "$KESH_URL/api/v1/invoices/42/original-pdf" \
  -H "Authorization: Bearer $KESH_API_KEY" -F "file=@facture.pdf"
```

```json
{ "invoiceId": 42, "sha256": "9f2c…", "sizeBytes": 48213, "duplicate": false, "replaced": false, "replacedDocumentId": null }
```

- **Le fichier** : `multipart/form-data`, un seul champ `file`, un PDF reconnu à ses octets (`%PDF-` en tête), 10 Mio au plus. Kesh ne le lit pas : ni le numéro, ni les montants, ni les mentions ne sont vérifiés. Il est jugé (`400`, `413`) avant que Kesh ne cherche la facture.
- **La facture** : validée ou annulée, ou le brouillon d'une facture émise ailleurs (§ « Enregistrer une facture émise ailleurs »). Un autre brouillon rend `400 INVOICE_NOT_VALIDATED` ; de même un brouillon qui a déjà un autre PDF, avec ou sans `replace=true`.
- **Renvoyer le même PDF** ne change rien : `200`, `duplicate: true`. Si le fichier manquait au dossier des documents, ou y était altéré, il est rétabli.
- **Remplacer** : `?replace=true` remplace un autre PDF déjà présent, de Kesh ou d'origine ; la réponse porte `replaced: true`. Toute autre valeur que `true` ou `false` rend `400 VALIDATION_ERROR`. L'ancien PDF est gardé : il devient une pièce jointe à l'écriture de vente, que `replacedDocumentId` désigne (`GET /journal-entry-documents/{docId}`), et suit la sauvegarde et la restauration. Si l'écriture porte déjà ce contenu, c'est cette pièce-là. `null` : son fichier manquait ou était altéré, même si l'écriture porte déjà ce contenu ; seule son empreinte reste, au journal d'audit. La pièce s'efface comme les autres, avec sa trace à l'audit. Une écriture qui a déjà 50 pièces refuse (`409 JOURNAL_ENTRY_DOCUMENT_LIMIT`), et rien n'est remplacé. Si vous dévalidez ensuite la facture, la pièce passe aux pièces à rattacher ; elle ne revient pas seule sur la nouvelle écriture. L'exercice clôturé, un exercice postérieur clôturé et la période verrouillée refusent le remplacement (`409 JOURNAL_ENTRY_DOCUMENT_FROZEN`) ; un décompte de TVA déposé le permet.
- **Gels** : ceux d'une pièce jointe à l'écriture de vente. Pour joindre, seul le gel complet d'un compte de l'écriture refuse (`409 JOURNAL_ENTRY_DOCUMENT_FROZEN`, sa cause dans `details.cause`). Exercice clôturé, période verrouillée et décompte de TVA déposé le permettent.
- **Ordre des refus** : facture inconnue (`404 NOT_FOUND`), brouillon, gel, puis — après le doublon — facture envoyée par e-mail depuis Kesh (`409 INVOICE_ORIGINAL_PDF_EMAILED`), autre PDF déjà présent sans `replace=true` (`409 INVOICE_ORIGINAL_PDF_DIFFERENT`), gel du remplacement, puis borne de 50 pièces (`409 JOURNAL_ENTRY_DOCUMENT_LIMIT`).
- **`pdfOrigin`**, dans toute réponse qui rend la facture : `kesh` (le défaut) ou `external` (Kesh ne produit pas le PDF de cette facture : elle a été créée avec `external`, ou un PDF d'origine lui a été joint). `external` ne dit pas que le PDF est là : `pdfFrozenAt` à `null` veut dire qu'il manque. `pdfLanguage` d'un PDF d'origine est la langue du client au moment de joindre, Kesh ne lisant pas le fichier.
- **Fichier perdu** : `GET /invoices/{id}/pdf` rend `410 INVOICE_PDF_GONE`. Restaurez le fichier, ou joignez de nouveau le même. `POST /invoices/{id}/pdf/refreeze` rend `409 INVOICE_ORIGINAL_PDF_MISSING` : un original ne se refait pas.
- **Original détaché par une correction** : § « Dévalider une facture ».
- La `version` de la facture, son écriture et sa TVA ne changent pas. Le geste s'inscrit au journal d'audit sur l'entité `invoice` : `invoice.original_pdf_attached`, avec le nom, la taille et l'empreinte du fichier — et, au remplacement, l'empreinte et l'origine de l'ancien PDF, et la pièce qui le garde (`replacedDocumentId`).

### Dévalider une facture — `POST /api/v1/invoices/{id}/unvalidate`

**Ouverte aux clés API** en écriture, comme la validation (`POST /invoices/{id}/validate`).
Elle repasse une facture validée en **brouillon**, **conserve son numéro** et supprime son écriture comptable. Deux sorties ensuite : supprimer le brouillon, ou le corriger et le revalider — la revalidation **reprend le même numéro**, sans consommer de nouveau.

Le PDF figé par Kesh se détache de la facture. Un **PDF d'origine** (`pdfOrigin: "external"`) reste : `GET /invoices/{id}/pdf` le rend pendant le brouillon, et la facture revalidée le garde. ⚠️ Après une correction, vérifiez qu'il correspond encore : Kesh ne le compare pas à la facture. Sinon, remplacez-le (`?replace=true`) une fois la facture revalidée.

**Une correction qui contredit l'original le détache.** Quand `PUT /invoices/{id}` change le client, la date ou un montant (base ou TVA d'un taux) d'un brouillon qui porte un PDF d'origine, Kesh détache ce PDF. `pdfOrigin` reste `external` et `pdfFrozenAt` devient `null` : une fois la facture revalidée, le télécharger ou l'envoyer rend `409 INVOICE_ORIGINAL_PDF_MISSING`, jusqu'à ce que vous joigniez le bon PDF. Le libellé, le compte de produit, l'échéance, les conditions et le compte analytique (`projectId`) ne le détachent pas. ⚠️ À la différence d'un PDF remplacé, le PDF détaché ne devient pas une pièce : il reste sur le disque du serveur et dans les sauvegardes déjà faites, mais sort de la suivante si rien d'autre ne l'emploie. L'empreinte du PDF détaché est au journal d'audit, dans `before.pdfSha256` de `invoice.updated`.

Corps : `{ "version": n }` — le verrou optimiste. Réponse : la facture, même forme que la validation, **sans** le champ `contactMarkedClient` (propre à la validation) ; la dévalidation ne retire jamais le rôle « client ».

| Refus | Code | Statut |
|---|---|---|
| Règlement, même partiel | `INVOICE_HAS_SETTLEMENTS` | `409` |
| Créditée par un avoir | `INVOICE_CREDITED` | `409` |
| Historique de rappels | `INVOICE_HAS_REMINDERS` | `409` |
| Envoyée au client | `INVOICE_EMAILED` | `409` |
| Écriture rapprochée d'une transaction bancaire | `MATCHED_BANK_TRANSACTION` | `409` |
| Exercice clos | `FISCAL_YEAR_CLOSED` | `400` |
| Exercice **postérieur** clôturé *(depuis la v0.13.0)* | `LATER_FISCAL_YEAR_CLOSED` | `400` |
| Écriture contre-passée | `ENTRY_IS_REVERSED` | `409` |
| Écriture **comptée** par un décompte de TVA déposé *(depuis la v0.27.0)* | `VAT_RETURN_FROZEN` | `409` |
| Écriture **codée** datée d'une période de TVA déposée et non rouverte *(idem)* | `VAT_PERIOD_FILED` | `409` |
| Écriture sur un compte **gelé complètement** à sa date *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409` |
| Écriture en période verrouillée | `PERIOD_LOCKED` | `400` |
| Écriture sur un compte dont les **montants** sont gelés à sa date *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409` |
| Version périmée | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Facture qui n'est pas au statut « validée » | `ILLEGAL_STATE_TRANSITION` | `409` |

⚠️ **Le champ `details` est générique : `documentNumber` n'est PAS toujours un numéro de document, et pas toujours celui d'un AUTRE document.** Branchez votre logique sur le **code d'erreur**, qui est stable ; lisez `details` comme un complément d'affichage, motif par motif :

| Code | `documentId` | `documentNumber` |
|---|---|---|
| `INVOICE_HAS_SETTLEMENTS` | l'identifiant du règlement — **`null`** si le refus vient du seul `paid_at`, c'est-à-dire pour une facture réglée **avant la v0.12**, qui a introduit les lignes de règlement | le numéro de **la facture elle-même** |
| `INVOICE_CREDITED` | l'identifiant de l'avoir | le numéro de l'avoir — **`null`** tant que l'avoir est un brouillon |
| `INVOICE_HAS_REMINDERS` | l'identifiant du rappel | le numéro de **la facture elle-même** |
| `INVOICE_EMAILED` | `null` | l'**adresse du destinataire** |
| `MATCHED_BANK_TRANSACTION` | l'identifiant de la transaction bancaire | le numéro de **la facture elle-même** |

`LATER_FISCAL_YEAR_CLOSED` porte sa forme propre — `details.fiscalYearId` et `details.fiscalYearName`, l'exercice postérieur clôturé le plus proche —, **pas** `documentId` / `documentNumber`.

`PERIOD_LOCKED` porte, *depuis la v0.17.4*, `details.lockedThrough` et `details.attempted` (`AAAA-MM-JJ`) — ni `documentId` ni `documentNumber`. `ACCOUNT_FROZEN` porte les `details` du `PUT` d'une écriture (`accountId`, `accountNumber`, `level`, `frozenThrough`, `attempted`).

⛔ Les **quatre autres** codes du tableau des refus — 13 lignes en tout, 9 avec `details` et 4 sans — `FISCAL_YEAR_CLOSED`, `ENTRY_IS_REVERSED`, `OPTIMISTIC_LOCK_CONFLICT`, `ILLEGAL_STATE_TRANSITION` — n'émettent **aucun** `details`. Un message du type « bloquée par le document {documentNumber} » opposerait donc la facture à elle-même dans trois cas sur cinq.

⚠️ **« Envoyée au client » est un refus sec** : il ne se lève par aucune confirmation. Une facture que le client détient se corrige par un **avoir**. La garde ne connaît que ce que Kesh a envoyé lui-même — un PDF téléchargé puis transmis à la main ne laisse aucune trace.

⚠️ **Un brouillon qui porte déjà un numéro ne change pas d'exercice** : `PUT /invoices/{id}` refuse une date hors de l'exercice qui a émis le numéro (`INVOICE_NUMBER_FISCAL_YEAR_MISMATCH`, `409`).

### Règlements d'une facture en contre-prestations reçues

*(Depuis la v0.32.0 ; ⚠️ changement du contrat pour une facture écrite en rôles différés **seulement** —
rien ne change pour une facture en convenu.)* Le règlement d'une facture dont l'écriture de vente porte des lignes
différées (validée dans une année réglée en contre-prestations reçues) fait **naître** sa TVA : l'écriture du
règlement (`POST /invoices/{id}/settlements`), du solde (`POST /invoices/{id}/write-off`), du rapprochement
(`POST /reconciliation/accept`, propositions `invoice` et `invoice_group`) porte, **à la fin** de ses lignes, un
**transfert** par code TVA :

- code imposé : `D compte différé` (`tax_deferred`) / `C compte de TVA due des réglages` (`tax`), même code, un groupe
  par code, **base déclarée** (`vatBaseAmount`) = la base réglée sur les deux lignes, montant = l'impôt réglé ;
- code sans impôt (exonéré, exportation, hors champ) : `D compte de produit` (`base_deferred`) / `C même compte`
  (`base`), même code, même groupe — la base réglée se reclasse.

Les parts se calculent **au prorata du montant réglé sur le reste dû**, appliqué au **reste** différé de la facture
lu au grand livre (vente, avoir, règlements en cours), arrondies au centime ; un règlement qui n'est pas le dernier
laisse au moins un centime de chaque reste ; le **dernier** règlement (celui qui solde la facture) écrit le reste
exact : le différé de la facture revient à zéro. C'est le grand livre de la pièce qui décide, non le mode de l'année
du règlement : une facture en convenu réglée dans une année en reçu n'a pas de transfert ; une facture différée réglée
dans une année en convenu en a un. Un règlement groupé transfère le reste exact de chaque facture différée (groupes
numérotés à la suite) ; l'écart du groupe ne corrige pas la TVA.

- **Le solde** : escompte et perte **éteignent** le différé sans déclarer de TVA (la part n'est jamais reçue) —
  `D nature (montant − impôt éteint)`, `D compte différé` (`tax_deferred`, base déclarée), `C débiteurs`, aucune
  ligne sur la TVA due, aucun avertissement `vatWarnings` ; `writeOffVat` porte, par code, l'impôt et la base
  éteints (`vatCodeId`, `ratePercent` = taux de la ligne de facture du code). Frais bancaires et reste d'arrondi font
  naître le reste (transfert), `writeOffVat` vide. *(Ajout de la même release)* Quand l'historique des taux ne rend pas
  le taux du code à la date de la facture (taux désactivé depuis, par exemple), `ratePercent` se **déduit de la part**
  (impôt / base), **sans être arrondi** au taux légal le plus proche : une petite part peut donner un taux à plusieurs
  décimales ; l'impôt et la base restent exacts (de même dans `vatShares` de `GET /invoices/{id}/settlements`).
- **Les annulations** (règlement, solde, dé-rapprochement d'une facture ou d'un groupe) contre-passent l'écriture,
  transfert compris (transfert inversé) ; datées de l'origine, elles suivent le gel ci-dessous. *(Ajout additif de
  la même release)* : la réponse de `POST /invoices/{id}/settlements/{settlementId}/cancel` porte `warnings` (tableau
  vide si rien) ; `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, `details { tax, year, period, side }`, quand l'annulation
  remet au différé une TVA (`tax`, la part de cette annulation, non le reste différé de la facture) alors qu'une
  transition reçu → convenu d'une année postérieure au règlement est passée (`year`, `period` = 1, la période de la transition) : cette TVA n'est pas
  comptée à cette période ; elle l'est à celle du règlement suivant de la pièce, que Kesh transfère. Une correction
  écrite à la main la ferait compter deux fois.
  L'annulation n'est jamais refusée pour lui ; la concordance de l'année le montre (`remaining_after_transition`)
  tant que la pièce reste ouverte : l'écart s'efface au règlement suivant, qui compte la TVA à sa propre période, et
  rien ne dit alors que la période de la transition la manquait. Limite connue : aucun avertissement quand la
  transition de l'année a été confirmée **sans écriture** (proposition vide) — la concordance signale alors la
  transition comme à passer. Si le paiement annulé n'avait jamais eu lieu, ou si la facture était déjà ouverte au
  1er janvier, sa TVA se déclare à la première période de l'année : contre-passer toutes les écritures de la
  transition et la confirmer de nouveau, si aucune facture reprise n'est réglée, soldée ou annulée par un avoir ;
  sinon, faire vérifier ce point.
  La réponse du **dé-rapprochement** (`POST /reconciliation/transactions/{id}/cancel`, champ `warnings`) et celle de
  l'**annulation du paiement d'une facture fournisseur** (`POST /supplier-invoices/{id}/settlement/cancel`, champ
  `warnings`) le portent de même, tableau vide si rien ; pour un règlement groupé dé-rapproché, `tax` est le total
  de l'écriture du groupe, sans répartition par pièce (`cancelledInvoices` nomme les pièces). `side` dit le côté :
  `sale` (TVA due ; pour une facture fournisseur, l'impôt sur les acquisitions), `purchase` (impôt préalable) ; une
  entrée par côté qui remet de la TVA (montant strictement positif), si bien qu'une facture fournisseur
  d'**acquisition** en rend **deux**, `sale` puis `purchase` — `sale` seul quand l'impôt préalable déductible est
  nul (part déductible à 0 %). Les réponses de **validation** d'une facture client et d'une facture fournisseur le portent
  aussi dans leurs `warnings` (et à l'audit), quand la pièce, datée d'une année en contre-prestations reçues, est
  validée (ou revalidée) après une telle transition : `tax` est la TVA que son écriture porte au compte différé ;
  la validation d'une facture fournisseur d'acquisition rend de même deux entrées, `sale` puis `purchase`, ou `sale`
  seul sans impôt préalable déductible. Une
  lecture impossible ne fait échouer ni l'annulation, ni le dé-rapprochement, ni la validation : l'avertissement
  manque alors.
- **Refus neuf** : `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, `details { invoiceId, vatCodeId, vatCode, taxRemaining,
  baseRemaining, reason }` — le différé de la facture ne permet pas d'écrire un transfert juste (`reason` :
  `negative_remaining`, `tax_without_base`, `base_without_tax`, `several_deferred_accounts`, `wrong_side`,
  `grouped_settlement`) ; il naît d'un compte différé dont le rôle a été retiré ou changé et qui porte encore un solde
  pour la facture (`wrong_side` ; un ancien compte soldé ne bloque plus), de lignes
  différées que Kesh n'a pas écrites ainsi (les attributs de ligne ne les recodent pas), ou (`grouped_settlement`) d'une facture
  encore due qui porte un règlement groupé, un règlement antérieur au groupe ayant été annulé — défaire le
  rapprochement du groupe ; pour ce motif, `vatCodeId` est le premier code de la facture (son code imposé de plus
  petit identifiant, sinon son code sans impôt de plus petit identifiant) et `taxRemaining` /
  `baseRemaining` ses restes **hors règlement groupé** (vente, avoir, règlements unitaires en cours) — le reste réel,
  groupe compris, n'est justement pas calculable. Une facture en convenu dans cet état se règle comme avant. Dans un rapprochement, en
  `failed[]` (`200`), mêmes `details` ; au groupe, refus du groupe de même forme. *(Ajout de la même release)* Le
  message (`error.message`, et le libellé d'un `failed[]` à l'écran) dit la cause et le geste **par motif** :
  `wrong_side`, rendre au compte différé le rôle *TVA due sur créances ouvertes* dans le *Plan comptable* (champ *Rôle*
  du compte), puis régler ; `several_deferred_accounts`, ne laisser ce rôle qu'au compte qui porte le différé des
  autres factures ; `grouped_settlement`, défaire ce règlement de plusieurs factures ; les autres, dévalider puis revalider la
  facture si rien ne l'empêche (les empêchements sont nommés), sinon faire vérifier ce point. `details` ne change pas.
- **Refus existants désormais possibles** pour une telle facture : `409 VAT_PERIOD_FILED` (un règlement ou son
  annulation datés d'une période de TVA déposée — un règlement en convenu, sans ligne codée, passe) ; le compte de
  TVA due des réglages absent, archivé ou non imputable (`400 CONFIGURATION_REQUIRED`), d'un autre type ou sans le rôle
  `VatPayable` (`400 DESIGNATED_ACCOUNT_WRONG_TYPE`, `expectedRole` / `actualRole` pour le rôle), égal à la créance
  (`400 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `details.role = "vat_payable"`) ; dans le `failed[]` d'un
  rapprochement et d'un groupe : `CONFIGURATION_REQUIRED` à `details { role: "VatPayable", context: "vat_transfer" }`,
  `DESIGNATED_ACCOUNT_WRONG_TYPE` à `details { rejected: [ … ] }` ; `400 VAT_CODE_NOT_REGISTERED` (un règlement daté
  d'un jour non assujetti) et, dans une année en TDFN ou au taux forfaitaire, `400 VAT_CODE_NOT_VALID_FOR_METHOD` ou
  `400 VAT_TAX_LINE_NOT_ALLOWED` à `details { line, reason: "deferred_document" }` (voir plus bas), angles morts
  écrits au manuel ; `ACCOUNT_FROZEN` sur le compte différé ou de TVA ; `INACTIVE_OR_INVALID_ACCOUNTS` si le compte
  différé de la vente a été archivé.
- **Fin de l'assujettissement avec des factures ouvertes** (limite connue) : un encaissement — ou, côté fournisseur, un
  paiement (`POST /supplier-invoices/{id}/pay`) — daté après la fin de l'assujettissement est refusé `400
  VAT_CODE_NOT_REGISTERED`. Le chemin éprouvé : **avant le dépôt du dernier décompte**, régler chaque facture ouverte
  **pour tout son reste dû**, `settlementType: "internal_account"`, daté au plus tard du dernier jour assujetti, sur un
  compte de bilan créé pour cela (une créance pour les factures clients, une dette pour les factures fournisseur) : la
  TVA différée passe dans le dernier décompte, la facture est payée et quitte la balance âgée ; puis, quand l'argent
  arrive ou part, une écriture banque contre ce compte, hors facture, à laquelle se rattache la transaction bancaire.
  Le chemin se ferme par `400 PERIOD_LOCKED` (écritures verrouillées à cette date) et `409 VAT_PERIOD_FILED` (dernier
  décompte déposé : le rectifier). Une créance ainsi réglée et jamais encaissée : Kesh n'écrit aucune perte, et après
  la fin de l'assujettissement aucune période ne porte la correction — à faire vérifier.
- **TDFN et taux forfaitaire** (limite connue) : pour une facture en attente **qui porte de la TVA**, client ou
  fournisseur, le règlement, le solde du reste (`write-off`) et le paiement datés d'une année en TDFN ou au taux forfaitaire sont refusés, rien n'est écrit : `400 VAT_CODE_NOT_VALID_FOR_METHOD` quand le code n'est pas valable pour
  la méthode (les codes imposables du jeu suisse, valables en méthode effective seulement), `400
  VAT_TAX_LINE_NOT_ALLOWED` sinon ; dans les deux cas `details { line, reason: "deferred_document" }` et le même
  message. Au rapprochement, seul ou en groupe, le même code et les mêmes `details` dans `failed[]`. La confirmation d'un lot
  (`POST /payment-batches/{id}/confirm`) qui contient une telle facture est refusée **en entier**, avec les mêmes
  `details`, sans nommer la facture. Passent : l'avoir
  de la facture (sans code, `sale_method_differs`), et le règlement ou le solde d'une facture en attente sans TVA
  (exportation, vente exclue). Le chemin éprouvé est celui de la fin de l'assujettissement : régler pour tout le reste
  dû, `settlementType: "internal_account"`, au plus tard le 31 décembre de la dernière année en méthode effective, sur
  un compte de bilan créé pour cela, puis passer l'argent reçu ou payé contre ce compte ; il se ferme de même
  (`PERIOD_LOCKED`, `VAT_PERIOD_FILED`). Une facture prise dans un lot de paiement en sort d'abord : `cancel` si le
  fichier n'a jamais été téléchargé, sinon `release` ou `cancel-declared`, par un administrateur en session.
- **L'audit** : `invoice.paid`, `invoice.partially_settled`, `invoice.written_off`, `reconciliation.accepted` (dans
  l'entrée de chaque facture pour un groupe) portent, **seulement quand un transfert est écrit**, la clé
  `vat_transfer` : `[{ vat_code_id, kind: "transfer" | "reclass" | "extinguished", deferred_account_id?,
  vat_account_id?, account_id?, tax?, base }]`.

**Factures fournisseur** *(depuis la v0.32.0)* — ⚠️ changement de contrat **pour une facture fournisseur
écrite en rôles différés seulement** (validée dans une année en contre-prestations reçues) ; rien ne change en
convenu. Le paiement — fiche (`POST /api/v1/supplier-invoices/{id}/pay`), confirmation d'un lot
(`POST /api/v1/payment-batches/{id}/confirm`), rapprochement (`proposalType: "supplier_invoice"`), paiement groupé —
transfère dans son écriture, par code, l'impôt préalable **déductible** du compte différé
(`VatRecoverableDeferred`) vers le compte d'impôt préalable des réglages : `D impôt préalable` (`tax`) / `C compte
différé` (`tax_deferred`), même code, même groupe, base déclarée ; la part non déductible, écrite à la charge à la
validation, n'est pas touchée. Un code sans impôt reclasse sa base (`D charge` `base` / `C charge` `base_deferred`).
Une **acquisition** différée transfère aussi sa dette, `D compte différé` (`VatPayableDeferred`, `tax_deferred`) /
`C TVA due` (`tax`), même base déclarée. Un paiement fournisseur solde toujours la facture : le transfert est le reste
exact, le différé de la facture revient à zéro ; les lignes de transfert sont ajoutées en fin d'écriture (après
l'arrondi et l'écart d'un groupe). La TVA d'importation (base déclarée) n'est jamais différée : son paiement ne
transfère rien. L'annulation du paiement et le dé-rapprochement contre-passent le transfert.
- **Refus neuf** : `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` à l'annulation d'une facture **payée** dont le
  paiement a transféré l'impôt préalable (`POST /api/v1/supplier-invoices/{id}/cancel`), annoncé par
  `cancelBlockedBy` ; il se lève en annulant d'abord le paiement (son annulation, ou le dé-rapprochement — du groupe
  entier pour un membre d'un paiement groupé), puis la facture. Une facture payée en convenu s'annule comme avant
  (paiement détaché).
- **Refus désormais possibles** au paiement et à son annulation : `409 VAT_PERIOD_FILED` (période de TVA déposée) ;
  `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, `details { supplierInvoiceId, vatCodeId, vatCode, taxRemaining,
  baseRemaining, reason }` (`grouped_settlement` et `wrong_side` ne s'y produisent pas) ; le compte d'impôt préalable
  — ou, pour une acquisition, le compte de TVA due — des réglages absent, archivé ou non imputable
  (`400 CONFIGURATION_REQUIRED`), d'un autre type ou sans son rôle
  (`400 DESIGNATED_ACCOUNT_WRONG_TYPE`), égal au compte créanciers de la facture
  (`400 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `claim: "payable"`, `role: "vat_recoverable"` ou
  `"vat_payable"`) ; `ACCOUNT_FROZEN`. Un compte de TVA n'est lu que si une part imposée existe : une facture dont
  tous les codes sont sans impôt se paie sans compte d'impôt préalable désigné. La confirmation d'un lot est refusée
  **en entier** si une facture l'est. Dans le `failed[]` d'un rapprochement et d'un groupe : `CONFIGURATION_REQUIRED`
  à `details { role: "VatRecoverable" | "VatPayable", context: "vat_transfer" }` (et non
  `BANK_ACCOUNT_NOT_CONFIGURED`), `DESIGNATED_ACCOUNT_WRONG_TYPE` à `details { rejected: [ … ] }`,
  `VAT_DEFERRED_BALANCE_INCONSISTENT` aux `details` ci-dessus, `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` sans
  `bankAccountId` ; au groupe, le groupe entier est refusé, `details.supplierInvoiceId` nommant la facture.
- **L'audit** : `supplier_invoice.paid` porte, **seulement quand un transfert est écrit**, `vatTransfer` (camelCase :
  `[{ vatCodeId, kind: "transfer" | "reclass", deferredAccountId?, vatAccountId?, accountId?, tax?, base }]`), chaque
  membre d'un groupe le sien ; `reconciliation.accepted` d'un groupe porte `vat_transfer`, le total du groupe par code.

### Transition convenu ↔ reçu — `GET|POST /api/v1/vat-transitions/{year}`

*(Depuis la v0.32.0.)* Quand le mode de décompte change d'une année à la suivante (contre-prestations
convenues ↔ reçues, méthode effective les deux années), Kesh **propose** les corrections de l'art. 106 OTVA sur les
créances et les dettes ouvertes au 31 décembre de l'ancienne année, et les **écrit une fois** quand l'utilisateur les
confirme. `year` est la première année du nouveau mode (`N`).

| Changement | Factures client ouvertes | Factures fournisseur ouvertes | Suite |
|---|---|---|---|
| convenu → reçu | la TVA de la part encore due est retirée du compte de TVA de la vente et portée au compte différé (`D` TVA due `tax` / `C` différé `tax_deferred`, base déclarée) ; un code sans impôt reclasse sa base `base → base_deferred` ; au formulaire de la première période de `N` : chiffre 235 | l'impôt préalable déduit est repris et porté au différé (`D` différé / `C` impôt préalable) | le règlement en `N` transfère la TVA, déclarée alors une seule fois au total |
| reçu → convenu | le reste différé **entier** est transféré (`D` différé / `C` TVA due désignée), forme d'un transfert de règlement ; chiffres 200 et 3xx | l'impôt préalable différé est déduit | le règlement en `N` n'écrit aucun transfert |

- **`GET`** — tout rôle, clés d'API comprises ; aucune écriture, aucune trace. Réponse `200` : `{ year, direction,
  reason, entryDate, posted, proposal, blockers, blockingYear, blockingPieces, pendingYears, filedPeriods,
  missingFiscalYearDates }`. `direction` : `agreed_to_received`, `received_to_agreed` ou
  `null` ; `reason` (non nul quand aucune proposition n'est faite) : `year_not_set`, `previous_year_not_set`,
  `same_consideration` (même mode — et, quelle que soit la méthode, même méthode et même mode : rien ne change),
  `method_not_served` (TDFN ou taux forfaitaire dont la méthode ou le mode change, ou changement de méthode : non
  servis). `entryDate`
  vaut le 1er janvier de `N`. `posted` (`{ postedAt, postedBy, entries: [{ journalEntryId, entryNumber, entryDate,
  pieceKind, pieceId, pieceLabel? }] }`, `pieceLabel` le numéro de la pièce, absent si elle n'en a pas — *ajout additif de la
  même release*) est servi dès qu'une transition est active pour l'année, quel que soit `reason` ; `proposal` est
  alors `null`. `proposal` : `{ fingerprint, pieces: [{ kind, id, label, due, lines: [{ accountId, accountNumber,
  debit, credit, vat: { codeId, role, group, baseAmount } }], regularizations: [{ entryDate, settlementJournalEntryId,
  settlementEntryNumber, lines }] }], ignored: [{ kind, id, label, reason }], totals: { taxDue, inputTax },
  regularizationTotals? }` — `kind` `invoice` ou `supplierInvoice` ; `due` : le reste dû à la fin de la première période
  de `N` ; `ignored[].reason` : `not_coded` (pièce sans code, à recoder d'abord), `not_coded_received` (pièce sans code
  d'une année en contre-prestations reçues : ni la transition ni le recodage ne la corrigent, elle ne bloque pas et
  n'entre pas au calcul ; à corriger par une écriture, manuel d'administration, « Les factures déjà écrites sans code
  TVA »), `already_deferred` (toute la TVA du reste dû est déjà au différé), `inconsistent_remaining` (différé incohérent),
  et trois motifs d'une pièce réglée, soldée ou annulée depuis à une date sans TVA par écriture (année en TDFN ou au taux
  forfaitaire, hors inscription), écartée en entier, les autres se corrigeant : `settled_outside_method` (aucune
  TVA à corriger : convenu → reçu, encaissée ou payée ; reçu → convenu, escompte, perte ou avoir ; ou aucun impôt sur
  la pièce), `written_off_outside_method`
  (convenu → reçu, escompte, perte ou avoir : la TVA de sa facturation reste déclarée en trop) et
  `settled_outside_method_undeclared` (reçu → convenu, encaissée ou payée : une part de sa TVA n'est dans aucun décompte) ; ces deux
  derniers portent `taxDue` et `inputTax`, les montants à corriger par une écriture à la première période de `N`, `null`
  pour les autres motifs ;
  `totals` signés, à deux décimales : négatifs pour `agreed_to_received`, positifs pour `received_to_agreed`. Une ligne
  dont le compte cible n'est pas résolu porte `accountId` et `accountNumber` à `null`. `blockers` (liste close ;
  chacun est un refus que la `POST` rendrait) : `year_not_started`, `vat_payable_account_missing`,
  `vat_recoverable_account_missing`, `deferred_account_missing`, `deferred_account_ambiguous`,
  `fiscal_year_unavailable`, `period_filed`, `not_registered_at_date`, `regularization_period_filed` (la date d'une
  régularisation tombe dans une période déposée : `filedPeriods` `[{ from, to }]` les nomme),
  `regularization_fiscal_year_unavailable` (aucun exercice ouvert à cette date : `missingFiscalYearDates`),
  `earlier_transition_pending` et `later_transition_posted` (`blockingYear` : l'année à traiter d'abord ;
  `blockingPieces` `[{ kind, id, label }]` : les pièces communes ; voir *L'ordre des années*). `pendingYears` : les années
  antérieures dont la transition n'est pas passée et qui sont **sans effet** sur celle-ci (information).
- **Les règlements postérieurs à la première période.** La correction se calcule sur les créances et les dettes à la
  **fin de la première période de décompte** de `N` (mois, trimestre, semestre ou année, selon le réglage), comme si la
  transition avait été confirmée à temps. Une facture réglée, soldée, annulée par un avoir ou payée **depuis** est du
  nombre : elle est corrigée au 1er janvier, et chaque geste postérieur reçoit une **régularisation**, l'inverse de la
  part de la correction qu'il a éteinte, écrite à sa date. Chaque période porte ainsi ce qu'elle aurait porté si la
  transition avait été confirmée le 1er janvier. Un geste enregistré pendant une transition de `N`, contre-passée
  depuis, a déjà suivi le mode de `N` : il n'est pas régularisé.
- **L'ordre des années** ne compte que pour une pièce que deux transitions concernent, encore ouverte à la fin de la
  première période de la plus récente : `409 VAT_TRANSITION_OUT_OF_ORDER`, `details { year, blockingYear, reason,
  pieces }`, si celle d'une année antérieure a des corrections à écrire et n'est pas passée
  (`earlier_transition_pending`), ou si celle d'une année postérieure est déjà passée alors que celle-ci a des
  corrections à écrire (`later_transition_posted` : contre-passer la postérieure, confirmer celle-ci, puis la
  postérieure de nouveau). Sans pièce commune, l'ordre est libre.
- **`POST`** — Administrateur et Comptable, clé `read-write` ; corps `{ "proposalFingerprint": "…" }` (l'empreinte
  lue). Dans une transaction, sous les verrous de la société, du réglage de l'année et des pièces : refus `400
  VAT_TRANSITION_NOT_APPLICABLE` (`details { reason }`, les valeurs ci-dessus et `not_registered_at_date`), `409
  VAT_TRANSITION_NOT_YET_DUE` avant le 1er janvier de `N`, au jour de Zurich (`details { year, entryDate }`), `409
  VAT_TRANSITION_ALREADY_POSTED` (`details { year, entries }`), `409 VAT_TRANSITION_OUT_OF_ORDER` (ci-dessus), `409
  VAT_TRANSITION_PROPOSAL_CHANGED` (`details {
  year }` : la proposition recalculée sous les verrous n'a plus la même empreinte — relire) ; puis les refus des
  comptes (`VAT_DEFERRED_ACCOUNT_MISSING`, `VAT_DEFERRED_ACCOUNT_AMBIGUOUS`, `CONFIGURATION_REQUIRED`,
  `DESIGNATED_ACCOUNT_WRONG_TYPE`) et ceux de la création d'écriture (`400 FISCAL_YEAR_INVALID`, `409
  VAT_PERIOD_FILED`, `ACCOUNT_FROZEN`…). Le premier refus annule tout. Sinon : **une écriture par pièce**, datée du
  1er janvier de `N`, et une par régularisation, à la date du geste et dans son exercice, journal OD, libellé « Transition TVA {N} (art. 106 OTVA) — {pièce} » dans la langue comptable ;
  la `version` de chaque pièce corrigée est incrémentée (un geste préparé sur la version d'avant rend `409
  OPTIMISTIC_LOCK_CONFLICT`) ; et une entrée d'audit `vat_transition.posted` (`entity_type = vat_year`, `entity_id = N`, acteur clé comprise ;
  `details { year, direction, fingerprint, entries, totals, regularizationTotals?, ignored }` ; chaque entrée d'`entries` porte `journalEntryId`,
  `entryNumber`, `entryDate`, `pieceKind`, `pieceId` ; elle ne compte plus si l'écriture trouvée n'a pas ce numéro et cette
  date (sauvegarde restaurée) ; une régularisation y
  porte `regularizes`, l'identifiant de l'écriture régularisée). Réponse `201` : la vue relue (`posted`
  rempli) ; une proposition vide rend `200`, rien d'écrit. Rejouée sur interblocage.
- **Plusieurs changements de mode** : une facture passée par plusieurs changements de mode est reprise à chaque
  transition, pour la part encore due — la TVA déjà au compte différé ne bouge pas, celle d'un compte ordinaire en sort,
  du compte où la dernière transition l'a passée.
- **Un compte de TVA qui a perdu son rôle** alors qu'une part à en retirer y reste : la confirmation entière rend `400
  VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, `details { line, accountNumber, pieceLabel }`, rien d'écrit ; rendre le rôle à ce
  compte le temps de confirmer. Limite connue : si des factures ouvertes tiennent leur TVA sur deux comptes successifs,
  un seul peut avoir le rôle ; Kesh ne peut pas confirmer, à faire vérifier.
- **Annulation d'un règlement régularisé** (escompte et perte compris, dé-rapprochement compris) : Kesh contre-passe
  avec lui, dans la même transaction et à la même date, **sa seule** régularisation ; les autres règlements de la pièce
  gardent la leur. Au formulaire, une régularisation, et sa contre-passation, se retirent du chiffre où se trouve ce qu'elles annulent (200 ou 235). La réponse porte dans `warnings` `VAT_TRANSITION_REGULARIZATION_REVERSED`, `details { year, date,
  journalEntryId, entryNumber, reversalJournalEntryId }`, et l'audit `journal_entry.reversed` de la régularisation
  `cancelledSettlementEntryId`. Annuler un règlement que la transition, confirmée après lui, ne régularisait pas (daté
  au plus de la fin de la première période de `N`, ou d'un jour sans TVA par écriture, dont la pièce avait été écartée) rend l'avertissement `VAT_TRANSITION_TO_RECONFIRM`, `details {
  year }` : la part rouverte n'est pas corrigée ; contre-passer toutes les écritures de cette transition, puis la
  confirmer de nouveau. Une pièce contre-passée seule n'est pas reprise tant que la transition reste active. Période déposée ou verrouillée, exercice clos : les refus de l'annulation, rien d'écrit.
- **Annulation** : par la contre-passation ordinaire (`POST /journal-entries/{id}/reverse`) d'une écriture de chaque
  pièce ; les autres écritures vivantes de la même confirmation sur cette pièce (correction du 1er janvier,
  régularisations) sont contre-passées avec elle, chacune à sa date, tout ou rien. Une
  écriture de transition ne se modifie ni ne se supprime, et ses attributs de TVA ne se recodent pas (`PUT`, `DELETE`,
  `PATCH …/line-attributes`, lots du recodage et de l'appariement : `409 VAT_TRANSITION_ENTRY`, par élément dans
  `failed[]` pour un lot ; annoncé par `modificationBlockedBy`) ; sa contre-passation est gelée comme toute
  contre-passation (`IS_A_REVERSAL`), et ses attributs de TVA ne se recodent pas non plus (`VAT_TRANSITION_ENTRY`).
  Une transition dont toutes les écritures sont contre-passées n'est plus active : elle se propose de nouveau, et tient
  compte des règlements enregistrés entre-temps.
- **La date de la contre-passation** *(même release)* : celle de l'écriture de transition (le 1er janvier de l'année, ou la
  date du geste d'une régularisation), dans son exercice, et non le jour (audit `journal_entry.reversed` : `"dating": "originDate"`) — la transition et sa
  contre-passation s'annulent dans la même période. Les refus s'appliquent donc à cette date : `409 VAT_PERIOD_FILED`
  si le décompte de cette période est déposé (le rouvrir, contre-passer, puis déposer un rectificatif),
  `FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `PERIOD_LOCKED`, `ACCOUNT_FROZEN`, `ACCOUNT_ARCHIVED`.
  `POST /journal-entries/{id}/reverse-at-next-fiscal-year-start` d'une écriture de transition rend
  `409 VAT_TRANSITION_ENTRY`. `GET /journal-entries/{id}` porte **`vatTransitionDate`** (`AAAA-MM-JJ`, additif) : la date
  d'une écriture de transition, `null` pour toute autre écriture, sa contre-passation comprise. La contre-passation
  incrémente la `version` de la facture.
- ⚠️ **La contre-passation à confirmer** *(même release)*. Si la facture de l'écriture a, depuis cette transition, un
  geste encore en vigueur — règlement, escompte ou perte, paiement d'achat, avoir, autre transition vivante —,
  `POST /journal-entries/{id}/reverse` rend `409 VAT_TRANSITION_ENTRY_SETTLED` et n'écrit rien : contre-passer cette
  écriture seule ferait compter sa TVA ou son montant deux fois, ou pas du tout. « Depuis » se lit à l'ordre de
  création des écritures, non à leur date. `details { pieceKind, pieceId, pieceLabel, direction, entryDate, period,
  vat, since }` : `direction` `agreed_to_received` ou `received_to_agreed` ; `period` `{ from, to }`, ou `null` sans
  réglage de l'année ; `vat` `[{ accountNumber, accountName, amount }]`, la TVA que la transition a déplacée, par
  compte, en valeur absolue ; `since` `[{ kind, journalEntryId, entryNumber, date }]`, du plus récent au plus ancien,
  `kind` parmi `settlement`, `write_off`, `payment`, `credit_note`, `transition`. Le remède : défaire d'abord ces
  gestes, du plus récent au plus ancien, contre-passer, puis enregistrer de nouveau les paiements à leur date. Pour
  contre-passer quand même : corps **facultatif** `{ "acknowledgeSettledTransition": true }` (absent, vide, `null` ou
  `false` : non confirmé ; autre type : `400`), que l'audit garde sous `settledTransitionAcknowledged`.
- ⚠️ **Gestes refusés sur une pièce transitionnée** : la dévalidation (`POST /invoices/{id}/unvalidate`),
  l'annulation (`POST /supplier-invoices/{id}/cancel`) et le repassage en brouillon
  (`POST /supplier-invoices/{id}/unvalidate`) rendent `409 VAT_TRANSITION_POSTED_FOR_PIECE`, `details { pieceKind,
  pieceId, journalEntryIds }`, dès qu'une écriture de transition de la pièce est vivante — deux transitions qui
  s'annulent en somme (convenu → reçu → convenu) comprises — ou qu'une transition retouchée contribue encore à son
  différé ; la fiche d'une facture fournisseur l'annonce (`cancelBlockedBy`). Pour une facture client, émettre un
  avoir, ou contre-passer d'abord les écritures de transition ; pour un achat, les contre-passer d'abord.
- ⚠️ **Un règlement ou un solde daté d'avant la transition** de sa facture *(même release)* : `409
  VAT_TRANSITION_POSTED_FOR_PIECE`, `details { pieceKind, pieceId, pieceLabel, journalEntryIds, notBefore }`, rien
  d'écrit ; `notBefore` est la date de la dernière transition vivante de la facture, elle-même admise. Vaut pour
  `POST /invoices/{id}/settlements`, `POST /invoices/{id}/write-off` (toute nature), `POST /supplier-invoices/{id}/pay`,
  `POST /payment-batches/{id}/confirm` (refusée en entier) et l'acceptation d'un rapprochement (`failed[]`, propositions
  `invoice`, `supplier_invoice`, `invoice_group` et `supplier_invoice_group`). Contre-passer d'abord l'écriture de transition de la facture, puis
  enregistrer l'opération à sa vraie date. Une date sans exercice ouvert rend `FISCAL_YEAR_INVALID` d'abord.
- **Après la contre-passation**, l'avoir, la dévalidation, l'annulation et le repassage en brouillon suivent leurs
  règles ordinaires.
- **L'avoir** (`POST /credit-notes`) d'une facture sans transition vivante (aucune, ou contre-passée) contre-passe la
  vente sur ses comptes, quelle que soit la date de l'avoir : TVA due pour une vente en convenu, compte différé pour
  une vente en reçu. **Sous une ou plusieurs transitions vivantes**, il corrige la TVA là où elle se trouve, dans le
  groupe de la vente : la part en attente au compte différé (rôles `base_deferred` et `tax_deferred`), la part déjà
  déclarée sur le compte où la transition l'a portée (`base` et `tax`). ⚠️ `409 VAT_TRANSITION_POSTED_FOR_PIECE`, rien
  d'écrit, dans deux cas : daté d'avant la dernière transition vivante (`details` avec `pieceLabel` et `notBefore`, cette
  date étant admise) ; ou si Kesh devait l'écrire **sans code TVA** (code de la vente désactivé, année en taux de la dette
  fiscale nette ou au taux forfaitaire), sans `notBefore`.
- Le **solde** (`POST /invoices/{id}/write-off`, escompte ou perte) d'une facture reprise par une ou plusieurs transitions
  corrige de même les deux parts : la part en attente au compte différé, la part déjà déclarée sur le compte où la
  transition l'a portée (non sur le compte désigné) ; `writeOffVat` les porte toutes deux.
- **Limites** du solde et de l'avoir sous transition : la TVA d'un même code sur **deux** comptes de TVA → `409
  SALE_VAT_NOT_FOUND` au solde ; un compte de TVA de la part déjà déclarée qui n'a **plus le rôle de TVA** → l'avoir est
  refusé (il s'écrirait sans code, ci-dessus) ; le solde l'est aussi si une part est en attente (`400
  VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), sinon il s'écrit sans code avec l'avertissement `VAT_DOCUMENT_NOT_CODED`
  (`code_unusable`). Rendre d'abord ce rôle au compte, le temps du geste (un seul compte peut l'avoir).
- Une pièce de l'ancienne année **validée après la confirmation** reste hors de la transition (valider les pièces de
  l'ancienne année avant de confirmer).
- L'avertissement des réglages TVA `TRANSITION_ENTRIES_NOT_PROPOSED` n'est plus émis pour un changement de **mode**
  entre deux années en méthode effective (Kesh en propose les écritures) ; il l'est toujours pour un changement de
  méthode, et pour un changement de mode dont l'une des deux années n'est pas en méthode effective.

### Enregistrer un règlement

**`POST /api/v1/invoices/{id}/settlements`** — écriture (`read-write`), ouverte aux clés. Corps : `{ "settlementType", "bankAccountId"?, "accountId"?, "amount", "settledOn", "version" }` — `settlementType` vaut `bank_transfer` (avec `bankAccountId`, un compte bancaire lié à un compte du grand livre) ou `internal_account` (avec `accountId`, un compte du plan actif et imputable : caisse, poste, compensation) ; `amount` est positif et au centime ; `settledOn` est la date du règlement (`AAAA-MM-JJ`). Le règlement passe son écriture (`D contrepartie / C débiteurs`, journal *Banque* ou *OD*) et réduit le reste dû ; un paiement égal au reste arrondi au centime solde la facture, l'écart passant au compte de différences d'arrondi. Réponse : `{ invoice, journalEntryId, amountDueAfter, fullySettled }`, où `invoice` est la facture **à jour**, `version` comprise. Pour une facture écrite en contre-prestations reçues, l'écriture porte aussi le transfert de la TVA, et des refus de plus sont possibles : § « Règlements d'une facture en contre-prestations reçues », ci-dessus *(depuis la v0.32.0)*.

⚠️ **`version` est exigée** *(depuis la v0.17.6, [#951](https://github.com/guycorbaz/kesh/issues/951) — changement de contrat)* : la version de la facture lue par le client, par `GET /invoices/{id}` ou dans la réponse du geste précédent. Un corps sans elle est refusé par l'extracteur (`422`), sans rien écrire. Tout règlement incrémente la version, partiel compris : un **second envoi du même règlement sans relecture** — corps renvoyé après une réponse perdue, relance automatique, second onglet ouvert avant le premier règlement, deux envois simultanés — porte l'ancienne et est refusé en `409 OPTIMISTIC_LOCK_CONFLICT`, sans rien écrire. **Relisez la facture par `GET` avant de relancer**, et vérifiez ses règlements (`GET /invoices/{id}/settlements`) : le premier envoi a pu être écrit. Un règlement envoyé avec la version relue est un nouveau règlement, et il est accepté : la version protège du renvoi aveugle, non d'une décision prise après relecture. Deux acomptes successifs restent possibles, le second avec la `version` rendue par le premier ; le refus du trop-perçu borne toujours leur somme. Jusqu'à la v0.17.5, le champ était ignoré, et un second envoi écrivait un second règlement.

Refus, dans l'ordre où ils parlent ; aucun n'écrit rien, et la version reste inchangée :

| Refus | Code | Statut |
|---|---|---|
| Corps illisible, champ manquant (`version` compris) | — (rejet de l'extracteur) | `400` / `422` |
| `settledOn` hors de l'an 1000 à l'an 9999 ; `settlementType` inconnu, ou sans sa référence de contrepartie ; montant à plus de deux décimales | `VALIDATION_ERROR` | `400` |
| Montant nul ou négatif | `INVALID_INPUT` | `400` |
| Facture inconnue ou d'une autre société | `NOT_FOUND` | `404` |
| Facture non validée (brouillon, annulée) — le statut précède la version | `ILLEGAL_STATE_TRANSITION` | `409` |
| `version` qui n'est plus celle de la facture | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Règlement antérieur de plus d'un jour à la date de la facture | `INVALID_INPUT` | `400` |
| Puis la contrepartie, la créance, le trop-perçu, le compte d'arrondi, la dernière transition TVA et l'exercice — ci-dessous | | |

Viennent ensuite, dans cet ordre, les refus de la contrepartie (compte bancaire inconnu, archivé ou clos, ou sans compte du grand livre lié ; compte interne inconnu, archivé ou non imputable), la contrepartie égale à la créance, le trop-perçu (`INVALID_INPUT`, `400`), le compte d'arrondi, la date antérieure à la dernière transition TVA vivante de la facture (`409 VAT_TRANSITION_POSTED_FOR_PIECE`, `details.pieceLabel`, `details.notBefore`, *depuis la v0.32.0*), puis l'exercice qui doit couvrir la date ; ceux qui ont un code propre sont décrits sous « Refus de `POST /api/v1/invoices/{id}/settlements` », plus bas.

### Lister et annuler les règlements d'une facture

**`GET /api/v1/invoices/{id}/settlements`** — lecture (`read` suffit). Les règlements de la facture, du plus ancien au plus récent : `id`, `journalEntryId`, `amount`, `settledOn`, `settlementType` (`bank_transfer` / `internal_account` / `write_off` — un solde, ci-dessous), `writeOffNature` (la nature d'un solde, `null` pour un règlement), **`feeAmount`** *(depuis la v0.29.0 ; ajout)* — la part de frais de rappel que ce règlement a encaissée, en chaîne décimale au centime (`"0.00"` sans frais, et pour un solde) ; elle n'entre pas dans `amount` et un règlement qui en porte une fait refuser l'annulation d'un rappel (`REMINDER_FEE_COLLECTED`) —, et **`cancellable`** — calculé par la fonction même qui refuserait l'annulation. Quand il vaut `false`, `cancelBlockedBy` porte le code du motif, `cancelBlockedLabel` le numéro du compte archivé — ou, *depuis la v0.21.0*, la borne du verrou (`AAAA-MM-JJ`) pour `PERIOD_LOCKED`, le règlement étant dans la période verrouillée, ou, *depuis la v0.29.0*, la période de TVA déposée (`AAAA-MM-JJ/AAAA-MM-JJ`) pour `VAT_PERIOD_FILED` — et `cancelBlockedDocumentId` l'identifiant de la transaction bancaire rapprochée. *Depuis la v0.21.0*, `FISCAL_YEAR_INVALID` (aucun exercice ouvert au jour) n'y est plus produit. ⚠️ `cancellable` ne dit rien des **droits** de la clé : une clé `read` lit `true` et reçoit `403` à l'annulation. ⚠️ **Angle mort assumé** *(v0.13.0)* : `cancellable` ne voit pas qu'un exercice **postérieur** à l'exercice du règlement est clôturé (données antérieures à la v0.13.0 : un exercice ouvert n'est jamais suivi d'un exercice clos depuis) — il vaut alors `true` et l'annulation rend `400 LATER_FISCAL_YEAR_CLOSED` (issue [#568](https://github.com/guycorbaz/kesh/issues/568)).

*Depuis la v0.29.0* (additif) : chaque élément porte **`vatShares`** — la ventilation figée d'un solde, `[{ ratePercent, baseHt, vatAmount, vatCodeId }]` (montants en chaînes décimales ; `vatCodeId` : le code de la vente dont la part hérite, `null` pour une part ventilée par taux — soldes d'avant cette release, repli, facture non codée dont l'écriture de vente n'a pas été recodée ; une facture non codée dont la vente a été recodée et dont l'année du solde est servie porte, elle, le code de la vente quand ce codage réussit ; sinon `null`, avec `origin_not_coded`) ; `[]` pour un règlement, et pour un solde sans TVA corrigée (frais bancaires, reste d'arrondi, part minuscule). Une ventilation illisible rend `[]` et se journalise côté serveur ; elle ne casse pas la liste. La colonne `write_off_vat` de l'export CSV des règlements porte la même clé facultative `vatCodeId` pour les parts neuves.

**`POST /api/v1/invoices/{id}/settlements/{settlementId}/cancel`** — écriture (`read-write`), ouverte aux clés comme `POST /invoices/{id}/settlements`. Sans corps. Annule le règlement par **contre-passation** : une écriture inverse — ⚠️ *depuis la v0.21.0* ([#1752](https://github.com/guycorbaz/kesh/issues/1752)) — **à la date du règlement (ou du solde), dans son exercice** (ouvert, rouvert compris), et non plus à la date du jour : une annulation faite après la fin de l'exercice du règlement ne passe plus rien dans l'exercice courant ; l'audit `journal_entry.reversed` de ce geste porte `"dating": "originDate"` ; un règlement dans une période verrouillée est refusé (`PERIOD_LOCKED`, ci-dessous) ; la ligne de règlement est retirée ; `paidAt` retombe à `null` si le reste dû redevient positif. Réponse : `{ invoice, reversalJournalEntryId }`, la facture relue. *Depuis la v0.17.8*, les traces du geste — `invoice.settlement_cancelled`, la contre-passation (`journal_entry.reversed`, `journal_entry.created`) et le lettrage (`lettering.removed` quand la pièce était lettrée — un règlement partiel n'en écrit pas —, `lettering.created`) — nomment la clé qui l'a fait, quand c'est une clé, qu'il s'agisse d'un règlement ou d'un solde.

| Refus | Code | Statut |
|---|---|---|
| Règlement par virement sur un compte bancaire **clos** — rouvrir d'abord le compte ; vient avant les motifs qui suivent *(depuis la v0.13.3)* | `BANK_ACCOUNT_CLOSED` | `409`, `details.bankAccountId` |
| Facture créditée par un avoir — le règlement reste ouvert au compte débiteurs | `INVOICE_CREDITED` | `409` |
| Un **solde** existe sur la facture — annuler d'abord le solde (le solde lui-même reste annulable) | `INVOICE_WRITTEN_OFF` | `409` |
| Règlement d'un exercice **clos** — un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent | `FISCAL_YEAR_CLOSED` | `409` |
| Règlement (ou solde) lettré avec sa facture dans une période close — un administrateur fait reculer le verrou avant la date la plus récente du lettrage et/ou rouvre les exercices clôturés jusqu'à celui de cette date, selon la cause *(depuis la v0.13.0)* | `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` | `409` |
| Règlement rapproché d'une transaction bancaire | `MATCHED_BANK_TRANSACTION` | `409`, `details.documentId` = la transaction |
| Compte du règlement archivé | `ACCOUNT_ARCHIVED` | `400`, `details.rejected[]` nomme les comptes |
| L'exercice du règlement est suivi d'un exercice clôturé — la contre-passation y changerait son bilan ; état hérité de données antérieures à la v0.13.0 *(depuis la v0.13.0)* | `LATER_FISCAL_YEAR_CLOSED` | `400`, `details.fiscalYearId` / `fiscalYearName` |
| Règlement (ou solde) dont l'écriture porte une ligne **codée** et dont la date tombe dans une **période de TVA déposée** et non rouverte — la contre-passation, qui recopie les attributs de TVA, serait refusée ; annoncé par `cancellable = false`, `cancelBlockedBy = "VAT_PERIOD_FILED"`, `cancelBlockedLabel = "AAAA-MM-JJ/AAAA-MM-JJ"` (la période déposée) ; corriger par une écriture datée d'une période ouverte, ou rouvrir le décompte *(depuis la v0.29.0)* | `VAT_PERIOD_FILED` | `409`, `details { vatReturnId, periodStart, periodEnd, attempted }` |
| Règlement (ou solde) dans une période verrouillée — sa date est au plus tard la borne du verrou ; un administrateur recule le verrou avant sa date *(depuis la v0.21.0 ; avant, la contre-passation était datée du jour)* | `PERIOD_LOCKED` | `400`, `details.lockedThrough` / `attempted` |
| Solde **codé** (escompte ou perte d'une facture dont l'écriture de vente a été recodée, ou solde recodé à la main) dont la date est dans une période de TVA **déposée** et non rouverte — la contre-passation, datée du solde, recopie les codes et est refusée à sa création, après les motifs qui précèdent ; rien n'est écrit ; rouvrir le décompte d'abord *(depuis la v0.28.0 ; non annoncé par `cancellable` ni `cancelBlockedBy`)*. ⚠️ Changement de contrat : depuis la v0.28.0, l'escompte et la perte d'une facture recodée sont codés d'eux-mêmes, si bien que « solde, dépôt de la période, annulation », qui rendait `200`, rend ce refus | `VAT_PERIOD_FILED` | `409`, `details { vatReturnId, periodStart, periodEnd, attempted }` |
| Règlement (ou solde) dont l'écriture touche un compte **gelé** à sa date, l'un ou l'autre niveau — la contre-passation, datée du règlement, est refusée à sa création, après les motifs qui précèdent ; un administrateur lève le gel d'abord *(depuis la v0.27.0 ; non annoncé par `cancellable`)* | `ACCOUNT_FROZEN` | `409`, `details` du `PUT` d'une écriture |
| Facture ou règlement introuvable (ou d'une autre société) | `NOT_FOUND` | `404` |

*Depuis la v0.21.0*, le refus `FISCAL_YEAR_INVALID` (aucun exercice ouvert ne couvre la date du jour) ne se produit plus pour ce geste.

**Refus de `POST /api/v1/invoices/{id}/settlements` (enregistrer un règlement)** — distinct de l'annulation ci-dessus : un règlement dont un compte est **le compte débiteurs de la facture** (celui que son écriture de vente a débité) est refusé en `400 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, sans rien écrire — l'écriture serait `D 1100 / C 1100`, et le reste dû baisserait sans que rien ne bouge au grand livre. `details` : `{ accountId, accountNumber, claim: "receivable", role }`, où `role` vaut `counterparty` (le compte interne choisi, ou le compte comptable lié au compte bancaire du virement — refusé après les refus propres de ce compte, avant le trop-perçu) ou `rounding` (le compte de différences d'arrondi des réglages, quand le paiement solde au centime — à remplacer dans *Administration → Facturation*). *(Depuis la v0.13.0.)*

*Depuis la v0.13.3* : un règlement **par virement** (`settlementType = bank_transfer`) vers un compte bancaire **archivé** est refusé comme vers un compte inexistant — `404 NOT_FOUND`, sans rien écrire ; jusqu'ici, il était accepté. L'annulation d'un règlement ancien de ce compte reste possible. Un virement vers un compte bancaire **clos** est refusé en `409 BANK_ACCOUNT_CLOSED` (`details.bankAccountId`) — lu sous le verrou du compte, sans fenêtre.

### Solder le reste d'une facture

**`POST /api/v1/invoices/{id}/write-off`** — écriture (`read-write`), ouverte aux clés comme `POST /invoices/{id}/settlements`. Corps : `{ nature, settledOn, version }`, `nature` parmi `discount` (escompte accordé), `bank_fees` (frais bancaires retenus par la banque du client), `bad_debt` (perte sur débiteur), `rounding` (reste d'arrondi, moins de 5 centimes). **Sans montant** : le serveur solde **tout** le reste dû, au reste exact, si bien que la facture est payée. La `version` de la facture est exigée — un écran périmé, ou un reste qui a changé depuis la lecture, est refusé en `409 OPTIMISTIC_LOCK_CONFLICT`. L'écriture, au journal OD, débite le compte de la nature (réglé dans *Administration → Facturation*), crédite la créance ; pour `discount` et `bad_debt`, elle débite aussi la **TVA due au prorata des taux** de la facture, **sur le compte de TVA que la vente a crédité** (lu sur l'écriture de vente, non sur le réglage du moment ; *depuis la v0.29.0*). Le solde apparaît dans la liste des règlements (`settlementType = write_off`) et s'annule comme eux. Réponse : `{ invoice, journalEntryId, amount, warnings }`.

**Le solde codé** *(depuis la v0.29.0, additif)*. Pour `discount` et `bad_debt`, quand l'écriture de vente **et** la facture sont codées (chaque ligne chiffrée porte un code), la TVA corrigée est ventilée **par code** de la vente (au prorata du total de la facture, la TVA de chaque code selon la règle d'arrondi de la facture) : une ligne de TVA par code, au débit du compte de TVA de la ligne de vente de ce code (deux comptes de TVA de la vente sont donc servis chacun), avec le code de la vente, le rôle lu sur la ligne de vente, un groupe par couple (code, rôle) propre à l'écriture du solde et une **base déclarée** égale à la base de la part ; le débit du compte de la nature reste sans code pour la part taxée (il peut être une charge), et porte en plus, pour une part sans TVA, la ligne de base codée décrite plus bas. Le décompte compte la part au chiffre 235 et réduit le chiffre de vente de son taux, dans la période du solde ; une vente d'une période ancienne garde son chiffre et son taux anciens. **Repli** : quand ce codage n'est pas possible, le solde s'écrit comme avant (sans code) et **`warnings`** le dit — `VAT_DOCUMENT_NOT_CODED`, `details.reason` : `origin_not_coded` (la vente ou la facture n'est pas codée ; seulement si la société est assujettie en méthode effective à la date du solde ; *depuis la v0.29.0*, quand la facture n'est pas codée mais que son écriture de vente a été **recodée** entièrement, et **seulement si** l'année du solde est servie (méthode effective, à contre-prestations convenues ou, *depuis la v0.32.0*, reçues), le solde reprend les codes de la vente, taux par taux, sans cet avertissement), `received` (année du solde en TDFN ou au taux forfaitaire selon les contre-prestations reçues, non servie ; *depuis la v0.32.0*, plus rendue pour une année en reçu en méthode effective ; une facture non codée se replie avant, sans cet avertissement ; ⚠️ `net_tax_rate` et `flat_rate` ne sont plus rendus depuis la v0.32.0), `sale_method_differs` et `expense_nature_account` (⚠️ *raisons neuves, v0.32.0* : paragraphe « Le solde en TDFN et au taux forfaitaire » ci-dessous), `code_unusable` (un code de la vente n'est plus utilisable à la date du solde ; `details.refusal` = le code du refus, p. ex. `VAT_CODE_INACTIVE`), `purchase_code_on_sale` (⚠️ *raison neuve* : la version codée du solde porterait un code de genre `purchase` ou `acquisition` ; le solde ne recopie jamais un tel code). Une date non assujettie se replie sans avertissement. **La vente recodée** *(depuis la v0.28.0, [#2167](https://github.com/guycorbaz/kesh/issues/2167))* : quand la facture n'est pas codée mais que son écriture de vente a été recodée taux par taux, le repli reprend les codes de la vente — chaque ligne de TVA due d'une part prend le code et le rôle de la ligne de TVA de la vente de son taux, un groupe par part, base déclarée = base de la part —, sans avertissement ; il reste sans code (avec `origin_not_coded`, comme ci-dessus) quand un code n'est plus utilisable à la date du solde, que cette date tombe dans une période de TVA déposée, ou que l'année du solde n'est pas servie (TDFN ou taux forfaitaire), sans jamais être refusé. *Depuis la v0.29.0*, ce codage n'a lieu que si l'année du solde est servie (méthode effective à contre-prestations convenues), et son `write_off_vat` porte, pour chaque part, la clé `vatCodeId` du code de la vente de son taux ; un repli recodé n'est jamais refusé par le gel : daté d'une période déposée, il reste sans code, avec `origin_not_coded`. La part d'un code **sans TVA** (exportation, prestation à l'étranger, opération exclue) s'écrit en **ligne de base codée au débit du compte de la nature** (code de la vente, rôle `base`, un groupe par couple (code, rôle)), pour le montant de sa base au prorata, prélevée sur le débit de la nature : le décompte réduit le chiffre de la vente (200 et 220 pour une exportation) dans la période du solde. **Limite** : quand le compte de la nature est une **charge**, un code de vente n'y est pas admis au débit ; la part n'est alors pas reportée — **le chiffre 200 et le chiffre du code de la vente restent trop élevés de son montant** —, et le solde le dit par `VAT_DOCUMENT_NOT_CODED`, `details.reason = "untaxed_part"`, `details.codeIds` — jamais ajouté à un repli. Correction : un administrateur désigne pour la nature un compte de diminution de produit (*Administration → Facturation*, Solde du reste ; les plans livrés en proposent), puis le solde s'annule et se refait ; ou passer une écriture manuelle codée — débit d'un compte de produit, rôle `base` avec le code de la vente, crédit du compte de charge. Les bases de plusieurs parts sans TVA se répartissent au plus fort reste (règle du pied) : leur somme égale la part sans TVA du solde au centime. Une part taxée dont la TVA s'arrondit à zéro n'écrit pas de ligne et n'est pas signalée. Frais bancaires et reste d'arrondi ne sont jamais codés ni signalés. `warnings` est un tableau (vide si rien), forme `{ code, details }` ; l'audit `invoice.written_off` porte les mêmes sous `vatWarnings` (absent si vide), et `write_off_vat` y prend la clé `vatCodeId` des parts codées (facture codée, ou vente recodée d'une facture non codée, ci-dessus). Les avertissements base × taux de l'écriture (`VAT_AMOUNT_DEVIATION`…) ne sont pas repris. **Le gel des périodes de TVA déposées** juge la version codée quand la décision y arrive (vente et facture codées, année du solde servie) et qu'elle porte une ligne codée (une part de TVA, ou la base d'une part sans TVA) — **même si un code devenu inutilisable ou un code d'achat la replie ensuite** : le solde daté d'une période déposée est alors refusé (`409 VAT_PERIOD_FILED`). Un repli décidé avant (vente ou facture non codée, année non servie, date non assujettie), comme un solde codé sans aucune ligne codée, s'écrit sans code et n'est pas refusé par le gel. **L'annulation** d'un solde codé dont la date tombe dans une période déposée est refusée de même (`409 VAT_PERIOD_FILED`), et la liste des règlements l'annonce (`cancellable = false`, `cancelBlockedBy = "VAT_PERIOD_FILED"`, la période en `cancelBlockedLabel` ; table de l'annulation ci-dessus).

**Le solde en TDFN et au taux forfaitaire** *(depuis la v0.32.0)*. ⚠️ **Changement de contrat.** La forme de la vente se lit sur son écriture : **TDFN** (au moins une base codée, aucune ligne de TVA) ou **à TVA séparée**. (a) Solde (`discount`, `bad_debt`) daté d'une année en TDFN ou au taux forfaitaire (convenu) d'une vente en TDFN : le montant soldé est réparti entre les **codes** de la vente au prorata de leur montant TVA comprise lu sur l'écriture de la vente (plus fort reste, au centime) ; une ligne de débit par code sur le compte de la nature, rôle `base` avec le code de la vente ; **aucune ligne de TVA** ; `write_off_vat` reste `[]`. Compte de la nature de type **charge** : la ligne s'écrit sans code, le solde n'est pas refusé, `VAT_DOCUMENT_NOT_CODED` `details.reason = "expense_nature_account"`. (b) Date en TDFN, vente à TVA séparée : l'écriture d'avant (sans code, TVA de la vente corrigée), `VAT_DOCUMENT_NOT_CODED` `details.reason = "sale_method_differs"`, `details { documentMethod, saleForm, invoiceId }` — **sauf une facture en attente** (écrite en contre-prestations reçues, TVA non encore transférée) : le solde est refusé, rien n'est écrit (tableau ci-dessous). (c) Vente en TDFN **à TVA comprise** (une base porte un code de vente à catégorie de taux, code d'activité ou non), date hors de la TDFN : **aucune correction de TVA** — la nature au montant entier, sans code, `write_off_vat` = `[]` — avec `sale_method_differs` en méthode effective, en contre-prestations convenues comme reçues (`documentMethod = "effective"`, `saleForm = "tdfn"`), `received` en TDFN ou au taux forfaitaire selon les contre-prestations reçues, rien à une date non assujettie. La diminution ainsi écrite sans code n'est pas comptée au décompte de sa date (recodage). Une vente en TDFN sans TVA comprise (bases à codes sans catégorie : exportations, prestations exonérées) suit les règles de l'Epic 85 (HT = TTC) *(une vente TDFN taxée dont le code n'a pas d'activité — code repris d'une version antérieure, importé ou restauré — prend le cas (c) ; son solde hors de la TDFN n'est plus refusé en `409 SALE_VAT_NOT_FOUND`)*.

| Refus | Code | Statut |
|---|---|---|
| Nature inconnue | `VALIDATION_ERROR` | `400` |
| Facture non validée ou annulée par avoir | `ILLEGAL_STATE_TRANSITION` | `409` |
| `version` périmée | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Facture déjà payée, rien à solder, reste d'arrondi de 5 centimes ou plus, date antérieure à la facture | `INVALID_INPUT` | `400` |
| Aucun compte utilisable désigné pour la nature | `WRITE_OFF_ACCOUNT_NOT_CONFIGURED` | `400` |
| Compte de TVA **de la vente** archivé ou introuvable (escompte, perte, quand le solde corrige de la TVA) — un compte non imputable ou retypé **passe** : la contre-passation vise les mêmes comptes que la vente, seule l'inactivité bloque ; aucun réglage de TVA due n'est lu *(depuis la v0.29.0 ; jusqu'à la v0.18.0 : `CONFIGURATION_REQUIRED` pour un réglage absent, archivé ou non imputable)* | `INACTIVE_OR_INVALID_ACCOUNTS` | `400` |
| La TVA de la facture ne se retrouve pas sur son écriture de vente (écriture retouchée : nombre de lignes, montants ou sens ne recoupent pas ; ligne de TVA sur le compte débiteurs ; au repli, vente codée sur plusieurs comptes ; au codage, un code sans ligne de TVA ou dont la TVA ne recoupe pas celle du pied, au centime) — lu seulement quand le solde corrige de la TVA ; rien n'est écrit, corriger par une écriture manuelle *(depuis la v0.29.0)* | `SALE_VAT_NOT_FOUND` | `409`, `details { saleEntryId, expected: [{rate, amount}] }` |
| Escompte ou perte d'une facture et d'une vente codées, dans une année servie, dont la version codée porte une ligne codée, daté d'une période de TVA déposée et non rouverte — y compris quand un code devenu inutilisable le replierait ; non opposé à un repli des autres causes *(depuis la v0.29.0)* | `VAT_PERIOD_FILED` | `409` |
| ~~Compte de TVA due retypé depuis sa désignation~~ : **levé** — le solde ne contrôle plus le type du compte de TVA, qui est celui de la vente ; il ne rend plus `DESIGNATED_ACCOUNT_WRONG_TYPE` *(depuis la v0.29.0 ; l'entrée « depuis la v0.18.0 » reste de l'historique)* | — | — |
| Un compte désigné pour la nature ou le reste d'arrondi est le compte débiteurs de la facture (compte débiteurs changé de type depuis, puis désigné) — l'écriture serait `D 1100 / C 1100` *(depuis la v0.13.0)* ; la TVA de la vente sur la créance n'est plus ce refus : elle rend `SALE_VAT_NOT_FOUND`, ligne précédente *(depuis la v0.29.0)* | `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` | `400`, `details.role` (`write_off_nature`, `rounding` ; *depuis la v0.32.0*, `vat_payable` : le compte de TVA due qui recevrait le transfert d'une facture en contre-prestations reçues, frais bancaires et reste d'arrondi) ; refusés dans cet ordre, le premier nommé |
| Facture **en attente** qui porte de la TVA (écrite en contre-prestations reçues), date d'une année en TDFN ou au taux forfaitaire *(depuis la v0.32.0)* | `VAT_CODE_NOT_VALID_FOR_METHOD` ou `VAT_TAX_LINE_NOT_ALLOWED`, selon les méthodes du code | `400`, `details { line, reason: "deferred_document" }` |
| Date antérieure à la dernière transition TVA vivante de la facture, toute nature *(depuis la v0.32.0)* | `VAT_TRANSITION_POSTED_FOR_PIECE` | `409`, `details.pieceLabel`, `details.notBefore` |
| Aucun exercice ouvert ne couvre la date | `FISCAL_YEAR_INVALID` | `400` |
| L'exercice de la date est suivi d'un exercice clôturé *(depuis la v0.13.0)* | `LATER_FISCAL_YEAR_CLOSED` | `400`, `details.fiscalYearId` / `fiscalYearName` |
| Un compte de l'écriture **gelé complètement** à la date *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409` |
| Date dans une période verrouillée | `PERIOD_LOCKED` | `400` |
| Un compte de l'écriture dont les **montants** sont gelés à la date *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409` |

### Changer le compte analytique d'une facture — `POST /api/v1/invoices/{id}/reassign-project`

*(Depuis la v0.19.0.)* **Écriture (`read-write`)**, Comptable et Administrateur ; ouverte aux clés **en période ouverte** seulement (voir le refus `403` ci-dessous). Change le compte analytique d'une facture client **quel que soit son statut** — brouillon, validée, payée, annulée — **et de toutes ses écritures** : la vente, les règlements (ceux d'un rapprochement bancaire compris) et le solde du reste ; la vente et l'avoir d'une facture annulée. Chaque ligne de ces écritures prend le compte visé. Rien d'autre ne change : ni montant, ni compte du plan, ni date, ni numéro, ni lettrage, ni rapprochement. Un règlement annulé et sa contre-passation, qui ne sont plus reliés à la facture, gardent leur compte. **Une facture réglée dans un groupe** (une transaction qui règle plusieurs factures, `type: invoice_group`) est **refusée** : l'écriture du groupe porte aussi la banque, l'écart éventuel et les créances des autres factures (`409 PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`, ci-dessous). Une fois le rapprochement du groupe annulé (`POST /reconciliation/transactions/{id}/cancel`), la facture redevient réimputable ; l'écriture du groupe et sa contre-passation, qui ne lui sont plus reliées, gardent leur compte. Quand cette annulation est elle-même refusée — exercice de l'écriture du groupe clôturé, lettrage figé par une période close, une des factures du groupe créditée ou dont le reste a été soldé (`POST /api/v1/invoices/{id}/write-off`), et les autres refus de la section « Annuler un rapprochement bancaire » —, la facture garde son compte analytique.

Corps : `{ "projectId": n | null, "version": n, "acknowledgeClosedPeriods"?: bool }`. `projectId` est **exigé** (`null` retire le compte) ; `version` est celle de la facture. Réponse `200` : `{ invoice, journalEntryIds }` — la facture telle qu'un `GET` la rend, `version` comprise, et les écritures qui ont changé. **Rien à faire** — la facture et toutes les lignes portent déjà le compte visé — : `200`, `journalEntryIds: []`, ni version ni audit ; sauf pour une facture réglée dans un groupe, refusée même quand rien ne changerait. Un brouillon n'a pas d'écriture : seule la facture change. Sinon la `version` de la facture augmente d'une unité, comme celle de chaque écriture touchée ; une acceptation de rapprochement lancée avant le geste est alors refusée (`failed[]`, `RECONCILIATION_INVOICE_NOT_ELIGIBLE`, `reason: race_during_update`) et se relance. Audit : `invoice.project_reassigned`, `details { fromProjectId, toProjectId, journalEntryIds, closedPeriodsAcknowledged }`, au nom de la clé quand une clé agit ; et une trace `journal_entry.project_reassigned` **par écriture modifiée** *(depuis la v0.28.0)*, entité l'écriture, `details { invoiceId, lines: [{ entryId, lineId, fromProjectId, toProjectId }], journalEntryIds, closedPeriodsAcknowledged }`, **identiques** dans toutes les traces du geste : `lines` ne porte que les lignes qui changent (`fromProjectId: null` pour une ligne sans compte), `closedPeriodsAcknowledged` vaut pour le geste, comme dans la trace de la facture. Les traces d'écriture précèdent celle de la facture, dans la même transaction, au nom de la clé quand une clé agit. Un brouillon n'a pas d'écriture : aucune trace d'écriture.

**Période close.** Une écriture qui changerait est *exposée* si elle est dans un exercice clos, dans un exercice suivi d'un exercice clos, ou datée au plus tard de la date du verrou des livres. S'il en existe une, le geste est réservé à l'**Administrateur en session** (interface web), qui confirme par `acknowledgeClosedPeriods: true` — comme la réouverture d'un exercice et la levée du verrou. `details` des deux refus : `{ entryCount, fiscalYears, lockedThrough }` — le nombre d'écritures exposées qui changeraient, les noms des exercices clos en cause, la date du verrou (ou `null`). Un refus n'écrit rien.

Refus, **dans cet ordre** :

| Refus | Code | Statut |
|---|---|---|
| Rôle Consultation, ou clé `read` | `FORBIDDEN`, `API_KEY_READ_ONLY` | `403` |
| Facture absente ou d'une autre société | `NOT_FOUND` | `404` |
| `version` périmée — même si le compte ne change pas | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Facture réglée dans un groupe — même si rien ne changerait, et avant tout contrôle du compte visé ou de la période | `PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT` | `409`, `details { invoiceId, journalEntryId }` |
| *(rien à faire : `200`, voir plus haut)* | | |
| Compte visé inconnu (le compte **actuel**, même archivé, n'est pas revalidé) | `NOT_FOUND` | `404` |
| Compte visé archivé | `ILLEGAL_STATE_TRANSITION` | `409` |
| Une écriture qui changerait est **gelée complètement** — un compte de l'une de ses lignes, à sa date ; l'accusé n'y change rien, et le gel des montants ne l'empêche pas *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409`, `details` du `PUT` d'une écriture |
| Écritures exposées, auteur qui n'est pas un Administrateur en session (Comptable, ou clé d'API quel que soit le rôle de son créateur), avec ou sans accusé | `PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY` | `403`, `details` |
| Écritures exposées, Administrateur en session sans `acknowledgeClosedPeriods: true` | `PROJECT_REASSIGNMENT_CLOSED_PERIOD` | `409`, `details` |

### Émettre un avoir — refus de compte

**`POST /api/v1/credit-notes`** — l'avoir contre-passe l'écriture de la facture sur **les comptes que la vente a mouvementés** : il crédite le compte débiteurs que la facture a **débité** et contre-passe l'arrondi sur le compte d'arrondi que la facture a mouvementé, non sur ceux des réglages du moment ; un réglage débiteurs vide ne l'empêche donc plus *(depuis la v0.13.0)*. Le compte de TVA due est celui que la facture a **crédité** (lu sur son écriture de vente), même si le réglage a changé depuis ; l'avoir n'exige plus de réglage de TVA due *(depuis la v0.29.0)*.

**L'avoir codé** *(depuis la v0.29.0, additif)*. Quand l'écriture de vente porte des lignes codées, l'écriture de l'avoir, **datée de l'avoir**, en est le **miroir ligne par ligne** : chaque ligne de la vente, débit et crédit inversés, même compte, même code, même rôle, même groupe, même base déclarée — les taux sont ceux de la vente (un avoir de 2026 d'une vente de 2023 garde 7,7 %). Le décompte compte l'avoir dans sa période : 235 et le chiffre de vente réduit pour une vente imposable, 200 et 220 réduits pour une exportation ; une vente d'une période ancienne garde son chiffre et son taux anciens. Avant d'écrire, le miroir est recoupé avec la vente (TVA de la vente, créance, arrondi, bases par compte égales aux lignes de la facture) : sinon `409 SALE_VAT_NOT_FOUND`. **Repli** : l'avoir s'écrit comme avant (sans code) et la réponse le dit dans **`warnings`** (tableau, vide si rien ; forme `{ code, details }`, absent du `GET`) — `VAT_DOCUMENT_NOT_CODED`, `details.reason` : `origin_not_coded` (vente non codée ; seulement si la société est assujettie en méthode effective à la date de l'avoir), `received` (année de l'avoir en TDFN ou au taux forfaitaire selon les contre-prestations reçues, non servie ; *depuis la v0.32.0*, plus rendue pour une année en reçu en méthode effective ; ⚠️ `net_tax_rate` et `flat_rate` ne sont plus rendus depuis la v0.32.0), `sale_method_differs` (⚠️ *raison neuve, v0.32.0* : paragraphe « L'avoir en TDFN et au taux forfaitaire » ci-dessous), `code_unusable` (un code de la vente n'est plus utilisable à la date de l'avoir — désactivé, non valide pour la méthode, compte de produit devenu une charge… ; `details.refusal` = le code du refus, destiné aux programmes : l'écran n'en montre que la cause), `purchase_code_on_sale` (⚠️ *raison neuve* : une ligne de l'écriture de vente porte un code de genre `purchase` ou `acquisition` — vente retouchée, p. ex. par `PATCH /journal-entries/{id}/line-attributes` ; l'avoir ne recopie jamais un tel code, sans autre champ dans `details`). Une date non assujettie se replie sans avertissement. L'audit `credit_note.created` porte les mêmes sous `vatWarnings` (absent si vide) ; les avertissements base × taux de l'écriture ne sont pas repris. **Le gel des périodes de TVA déposées** juge le miroir quand la décision y arrive (vente codée, année de l'avoir servie) — **même si un code devenu inutilisable ou un code d'achat le replie ensuite** : l'avoir daté d'une période déposée est alors refusé (`409 VAT_PERIOD_FILED`). Un repli décidé avant (vente non codée, année non servie, date non assujettie) s'écrit sans code et n'est pas refusé par le gel. Daté d'une période ouverte, l'avoir est admis même si la facture est d'une période déposée. *(Depuis la v0.32.0.)* Une vente écrite en rôles différés se contre-passe sur son compte différé, avec ses rôles, quelle que soit la date de l'avoir ; une vente codée en convenu se contre-passe de même sur la TVA due, même par un avoir daté d'une année en reçu (§ *Les pièces d'une année en contre-prestations reçues*) ; le repli, sans code, s'écrit sur les comptes de la vente tels que lus ; une facture dont une transition convenu ↔ reçu est vivante refuse l'avoir (`409 VAT_TRANSITION_POSTED_FOR_PIECE`). Les lignes de l'avoir (`GET /api/v1/credit-notes/{id}`, `lines[]`) portent en lecture seule `vatCodeId` et `priceType`, recopiés des lignes de la facture.

**L'avoir en TDFN et au taux forfaitaire** *(depuis la v0.32.0)*. ⚠️ **Changement de contrat.** La forme de la vente (TDFN : au moins une base codée et aucune ligne de TVA ; sinon à TVA séparée) décide avec la date de l'avoir. (a) Date en TDFN ou au taux forfaitaire (convenu), vente en TDFN : **miroir ligne par ligne** de la vente — codes, groupes et montants **TVA comprise relus** —, aucune ligne de TVA ; le recoupement devient « somme des bases = créance − arrondi de la vente » (sinon `409 SALE_VAT_NOT_FOUND`). (b) Date en TDFN, vente à TVA séparée (validée en méthode effective, ou avant cette release) : l'écriture d'avant (sans code, TVA de la vente contre-passée), avec `VAT_DOCUMENT_NOT_CODED` `details.reason = "sale_method_differs"`, `details { documentMethod, saleForm, invoiceId }` — `documentMethod` : la méthode à la date de l'avoir (`net_tax_rate` ou `flat_rate` ici, `effective` au cas (c)), `saleForm` : `separate_vat` ici, `tdfn` au cas (c). Un repli de l'étape 4 (code devenu inutilisable, code d'achat) d'une vente en TDFN à TVA comprise écrit lui aussi le miroir de ses bases **sans code**, TVA comprise, jamais l'écriture hors taxe d'avant. (c) Vente en TDFN **à TVA comprise** (une base porte un code de vente à catégorie de taux, code d'activité ou non), date hors de la TDFN en convenu (méthode effective, TDFN ou taux forfaitaire selon les contre-prestations reçues, non assujettie) : le miroir des bases de la vente **sans code** (montants TVA comprise), aucune ligne de TVA, jamais `409` ; `sale_method_differs` en méthode effective, en contre-prestations convenues comme reçues, `received` en TDFN ou au taux forfaitaire selon les contre-prestations reçues, aucun avertissement à une date non assujettie. Le repli de l'étape 4 d'une telle vente écrit ce même miroir sans code *(la règle lit « à TVA comprise », et non plus « à code d'activité »)*. Une vente en TDFN sans TVA comprise (bases à codes sans catégorie : exportations, prestations exonérées) suit le miroir codé ordinaire. Les avertissements du taux net de l'écriture (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`) sont relayés dans `warnings` et `vatWarnings` de l'avoir et du solde, `line` = la position de la première ligne chiffrée du code (pour le solde : de la facture soldée).

| Refus | Code | Statut |
|---|---|---|
| Taux d'une ligne de la facture créditée non en vigueur à la date de cette facture, ou désactivé depuis sa validation — jugé **avant** les réglages et la numérotation, aucun avoir créé *(depuis la v0.27.0 ; voir § *Le taux de TVA à la date du document*)* | `VAT_RATE_NOT_VALID_AT_DATE` | `400`, `details { date, rates, basis: "invoiceDate" }` |
| Compte débiteurs ou compte d'arrondi de la vente archivé, ou compte de TVA de la vente archivé (si l'avoir porte de la TVA) — contrôlé **avant** l'exercice | `ACCOUNT_ARCHIVED` | `400`, `details.rejected[{accountId, accountNumber}]` |
| Compte de produit d'une ligne archivé | `CREDIT_NOTE_REVENUE_ACCOUNT_ARCHIVED` | `400`, `details.rejected[]` nomme la ligne |
| Compte de produit par défaut non désigné dans les réglages (exigé dans tous les cas) ; la TVA due n'est plus exigée *(depuis la v0.29.0)* | `CONFIGURATION_REQUIRED` | `400` |
| La TVA de la facture ne se retrouve pas sur son écriture de vente (écriture retouchée), ou le miroir d'une vente codée ne recoupe pas la facture — aucun avoir créé, rien d'écrit ; corriger par une écriture manuelle *(depuis la v0.29.0)* | `SALE_VAT_NOT_FOUND` | `409`, `details { saleEntryId, expected: [{rate, amount}] }` |
| Avoir d'une vente codée, dans une année servie, daté d'une période de TVA déposée et non rouverte — y compris quand un code devenu inutilisable le replierait ; non opposé à un repli des autres causes *(depuis la v0.29.0)* | `VAT_PERIOD_FILED` | `409` |
| Numéro de l'avoir impossible à produire par le format des réglages (trop long, accolade dans le nom de l'exercice, déjà attribué, format illisible) — aucun avoir créé, aucun numéro consommé *(depuis la v0.17.7 ; jusqu'à la v0.17.6 : `500`, ou `409 RESOURCE_CONFLICT` pour un numéro déjà attribué)* | `NUMBER_FORMAT_UNRENDERABLE` | `400`, `details { document: "credit_note", cause }`, avec `number` pour un numéro déjà attribué (§ 10) |

⚠️ **Changement** *(v0.13.0)* : un compte débiteurs, d'arrondi ou de TVA due archivé rendait `400 INACTIVE_OR_INVALID_ACCOUNTS` (ou `ROUNDING_ACCOUNT_NOT_CONFIGURED` pour l'arrondi) ; un réglage débiteurs vide rendait `CONFIGURATION_REQUIRED`.

### Le cycle d'une facture fournisseur — brouillon, validée, payée

*(Depuis la v0.17.0, [#849](https://github.com/guycorbaz/kesh/issues/849).)* Une facture fournisseur **naît en brouillon**, sans écriture ; elle se corrige et se supprime librement — *depuis la v0.20.0*, une correction qui change le fournisseur, le numéro du fournisseur, la date ou le total rejoue le refus des doublons (ci-dessous) — ; elle se **valide** quand elle est juste — l'écriture d'achat est alors passée — ; validée, elle peut **revenir au brouillon** tant qu'elle n'est pas payée. Payée, elle ne change plus. Le statut stocké de l'état validé reste **`open`** (« Validée » à l'écran) ; `draft` s'ajoute.

⚠️ **Changement de contrat.** `POST /supplier-invoices` et `POST /imported-supplier-invoices/{id}/complete` créent désormais un **brouillon** : `status: "draft"`, `purchaseJournalEntryId: null`, aucune écriture au journal. Jusqu'à la v0.17.0, ils passaient l'écriture d'achat et rendaient `status: "open"`. **Une intégration qui paie ou rapproche une facture qu'elle vient de créer la valide d'abord** : `POST /supplier-invoices/{id}/validate` avec la `version` reçue. `purchaseJournalEntryId` est **nullable** partout (toujours présent, `null` pour un brouillon).

| Route | Rôle, clés | Corps | Réponse | Effet |
|---|---|---|---|---|
| `POST /api/v1/supplier-invoices` | Comptable+, `read-write` | inchangé, plus `confirmNotDuplicate` facultatif *(depuis la v0.20.0)* | `201`, la facture, `status: "draft"` | Aucune écriture ; refus des doublons |
| `POST /api/v1/imported-supplier-invoices/{id}/complete` | inchangé | inchangé, plus `confirmNotDuplicate` facultatif *(depuis la v0.20.0)* | `200`, la facture telle qu'écrite, `status: "draft"` | Aucune écriture ; document `completed`, lié (`linkOrigin: "completion"`) |
| `PUT /api/v1/supplier-invoices/{id}` | Comptable+, `read-write` | celui de la création (`confirmNotDuplicate` compris) + `version` | `200`, la facture telle qu'écrite | Brouillon seulement ; remplace l'en-tête et **toutes** les lignes ; refus des doublons si le fournisseur, le numéro, la date ou le total change |
| `DELETE /api/v1/supplier-invoices/{id}` | **Administrateur**, fermé aux clés | — | `204` | Brouillon seulement ; son document redevient « à traiter » |
| `POST /api/v1/supplier-invoices/{id}/validate` | Comptable+, `read-write` | `{ "version": n }` | `200`, la facture telle qu'écrite, `status: "open"` | L'écriture d'achat est passée ; *(depuis la v0.32.0)* datée d'une année en contre-prestations reçues, en rôles différés sur le compte d'impôt préalable différé (§ *Les pièces d'une année en contre-prestations reçues* ; refus `VAT_DEFERRED_ACCOUNT_MISSING`, `…_AMBIGUOUS`) |
| `POST /api/v1/supplier-invoices/{id}/unvalidate` | Comptable+, `read-write` | `{ "version": n, "confirmNotDuplicate"?: bool }` (`confirmNotDuplicate` *depuis la v0.20.0*) | `200`, la facture telle qu'écrite, `status: "draft"` | L'écriture d'achat est **supprimée** — et, pour une annulée, sa contre-passation *(depuis la v0.17.2)* |
| `GET /api/v1/supplier-invoices?status=…` | inchangé | — | la liste filtrée ; chaque élément porte `openPaymentBatchId` *(depuis la v0.26.0)* | Filtre optionnel. `openPaymentBatchId` : le numéro du lot de paiement `generated` (« Créé » à l'écran) qui porte la facture, `null` sinon ; **toujours présent**. Un lot confirmé ou annulé ne le pose pas : une facture que ces lots retiennent reste refusée à la création d'un lot (`SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, dans `failed[]`) |

**Le `PUT` et le document.** Si la facture est **née de la complétion** de son document (`sourceDocument.linkOrigin = "completion"`), les règles du QR s'appliquent comme à la complétion : coordonnées de paiement dans le corps refusées (`400 QR_FIELDS_FROM_DOCUMENT`), coordonnées gardées celles du QR, devise (`CURRENCY_NOT_SUPPORTED`), total égal au montant du QR (`400 AMOUNT_MISMATCH`). Un document **joint après coup** (`"attachment"`) ou lié avant la v0.17.0 (`null`) n'impose rien : le `PUT` se juge comme une saisie. Refus propres : `404 NOT_FOUND`, `409 ILLEGAL_STATE_TRANSITION` (pas un brouillon), `409 OPTIMISTIC_LOCK_CONFLICT` ; puis ceux de la création.

**La validation** passe l'écriture que passait la création jusqu'à la v0.17.0 (charges au débit, TVA récupérable, créanciers au crédit, journal *Achats*, datée de la facture), audit `supplier_invoice.validated`. Refus : `409 ILLEGAL_STATE_TRANSITION` (pas un brouillon — c'est aussi ce que reçoit le perdant de deux validations simultanées), `409 OPTIMISTIC_LOCK_CONFLICT`, puis ceux qu'avait la création, rejugés sous verrou au moment de la validation — un compte ou un compte analytique devenu invalide depuis l'enregistrement du brouillon est refusé ici : `400 INACTIVE_OR_INVALID_ACCOUNTS` (compte de charge inconnu, archivé ou d'un autre type), `400 ACCOUNT_NOT_POSTABLE` (compte de charge non imputable ; ou, avec le même détail, compte **désigné** — créanciers, TVA récupérable — devenu non imputable), `400 DESIGNATED_ACCOUNT_WRONG_TYPE` (compte désigné — créanciers, TVA récupérable — retypé depuis sa désignation, *depuis la v0.17.7* ; avant `ACCOUNT_NOT_POSTABLE` pour ces comptes), `409 ILLEGAL_STATE_TRANSITION` (compte analytique archivé), `400 FISCAL_YEAR_INVALID` (aucun exercice ouvert à la date), `400 CONFIGURATION_REQUIRED` (compte créanciers, ou TVA récupérable pour une facture à TVA), `400 LATER_FISCAL_YEAR_CLOSED` (un exercice postérieur est clôturé), `400 PERIOD_LOCKED` (date dans la période verrouillée). Un brouillon s'enregistre hors de tout exercice et dans une période verrouillée ; c'est sa validation qui les refuse. Un refus n'écrit rien.

**La dévalidation** (`POST …/unvalidate`, « Repasser en brouillon » à l'écran) supprime l'écriture d'achat — la règle de la facture client, non une contre-passation ; le trou de numérotation est assumé, le journal d'audit garde l'écriture (`journal_entry.deleted`, puis `supplier_invoice.unvalidated`). *Depuis la v0.17.2*, la route accepte aussi une facture **annulée** : l'écriture d'achat **et** sa contre-passation sont supprimées (la contre-passation d'abord), les paires de lettrage `reversal` de l'annulation dissoutes (`lettering.removed`) ; deux trous de numérotation, deux `journal_entry.deleted` ; `supplier_invoice.unvalidated` porte `previousStatus` (`"open"` ou `"cancelled"`) et, pour une annulée, `reversalJournalEntryId`. *Depuis la v0.17.7*, un appel par clé d'API est attribué **à la clé** dans **toutes** ces traces — `supplier_invoice.unvalidated`, chaque `journal_entry.deleted` et chaque `lettering.removed` — et, *depuis la v0.20.0*, `supplier_invoice.duplicate_confirmed` d'un repassage confirmé — : `actor_type = 'api_key'`, la clé, et son créateur pour l'utilisateur ; avant, elles portaient `'user'` (#892, #431), et celles déjà écrites le gardent. Refus, **dans cet ordre de précédence** — composée **par écriture** pour une annulée : `404 NOT_FOUND` → **`409 SUPPLIER_INVOICE_PAID`** (la facture est payée, règlement non rapproché : annulez d'abord son règlement) ou **`409 SUPPLIER_INVOICE_PAID_RECONCILED`** *(depuis la v0.17.2)* (payée, règlement rapproché : annulez d'abord le rapprochement ; `details.documentId` = la transaction) ou `409 ILLEGAL_STATE_TRANSITION` (brouillon) → `409 OPTIMISTIC_LOCK_CONFLICT` → `409 SUPPLIER_INVOICE_IN_PAYMENT_BATCH` (lot de paiement `generated` ; `details.documentId` = le lot) → **`409 SUPPLIER_INVOICE_DETACHED_PAYMENT`** *(depuis la v0.17.2)* (annulée alors que payée : son paiement existe et n'est pas contre-passé ; `details.documentId` = l'écriture de paiement) → `409 MATCHED_BANK_TRANSACTION` (l'écriture d'achat, puis la contre-passation, est rapprochée ; `details.documentId` = la transaction, qui garde son lien) → (annulée) `FISCAL_YEAR_CLOSED` si l'exercice de l'achat ou de la contre-passation est clos → (annulée, *depuis la v0.20.0*) **`409 SUPPLIER_INVOICE_DUPLICATE`** ou **`409 SUPPLIER_INVOICE_PROBABLE_DUPLICATE`** si une facture équivalente non annulée existe (`details.confirmable: true` ; `confirmNotDuplicate: true` le lève, voir « Le refus des doublons ») → les refus de la suppression pour la **contre-passation**, puis pour l'**achat** : `FISCAL_YEAR_CLOSED` → `LATER_FISCAL_YEAR_CLOSED` → `ENTRY_IS_REVERSED` → `VAT_RETURN_FROZEN` puis `VAT_PERIOD_FILED` (décompte de TVA déposé, *depuis la v0.27.0*) → `ACCOUNT_FROZEN` (gel complet, *depuis la v0.27.0*) → `PERIOD_LOCKED` → `ACCOUNT_FROZEN` (gel des montants) → `ENTRY_LETTERED`. Les refus propres à la pièce portent `details { documentId, documentNumber, batchId, transactionDate, entryId, entryNumber, entryDate }` — les cinq derniers *depuis la v0.17.2*, toujours présents, `null` quand ils ne s'appliquent pas (dates `AAAA-MM-JJ` ; `entryNumber` repart à 1 à chaque exercice, il se lit avec `entryDate`) ; leur `message` nomme l'objet à défaire et ne se suffixe plus du numéro de la facture. Une facture dévalidée qui a fait partie d'un lot de paiement **confirmé** n'est pas refusée : son règlement a été annulé explicitement.

**La suppression d'un brouillon** — Administrateur seul, à l'interface web. Refus : **`409 SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST`** *(neuf)* (facture validée : repassez-la d'abord en brouillon), `409 ILLEGAL_STATE_TRANSITION` (payée, annulée — une annulée se repasse d'abord en brouillon, *depuis la v0.17.2*), **`409 SUPPLIER_INVOICE_HAS_PAYMENT_BATCH_HISTORY`** *(neuf ; `details.paymentBatchId`)* — le brouillon a fait partie d'un lot de paiement, quel qu'en soit le sort ; l'historique du lot de paiement se garde : corrigez-le et validez-le, ou, s'il n'est pas dû, validez-le puis annulez-le.

**Un brouillon ne s'annule pas** : `POST /supplier-invoices/{id}/cancel` rend `409 SUPPLIER_INVOICE_DRAFT`, et la fiche le dit d'avance (`cancellable: false`, `cancelBlockedBy: "SUPPLIER_INVOICE_DRAFT"`). Il ne se paie pas (`pay` : `409 ILLEGAL_STATE_TRANSITION`), n'entre pas dans un lot (`failed[]` `SUPPLIER_INVOICE_NOT_OPEN`), n'est pas proposé à la réconciliation et ne masque aucune règle d'affectation (l'accepter : `failed[]` `RECONCILIATION_INVOICE_NOT_ELIGIBLE`, `reason = "supplier_invoice_not_open"`).

**L'échéance** — *depuis la v0.17.0* ([#853](https://github.com/guycorbaz/kesh/issues/853)), une échéance antérieure à la date de la facture est refusée à la création, à la complétion et au `PUT` : **`400 SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE`**, `details { invoiceDate, dueDate }` (`AAAA-MM-JJ`) — après le contrôle d'échelle des lignes, avant celui des coordonnées de paiement. Une échéance égale ou absente passe ; une facture existante ainsi datée reste lisible et payable.

**Le numéro interne** — *depuis la v0.17.5* ([#926](https://github.com/guycorbaz/kesh/issues/926)), la facture porte **`internalNumber`** (`string | null`, à la fiche et à la liste, toujours présent) : le numéro que Kesh attribue **à la validation**, `FF-2026-001` au format par défaut, unique dans la société. `null` pour un brouillon jamais validé ; **une facture repassée en brouillon le garde** et le reprend à sa revalidation ; un brouillon numéroté supprimé le perd. Aucune route ne l'écrit : `internalNumber` est ignoré dans le corps de la création, du `PUT` et de la complétion. `supplierInvoiceNumber` ne change ni de nom ni de valeur : c'est le numéro **du fournisseur**, facultatif et sans unicité. Les factures validées avant la v0.17.5 ont été numérotées à la mise à jour.

**La recherche et le tri de la liste** — *depuis la v0.17.5*, `GET /supplier-invoices?q=…` cherche dans le numéro interne, le numéro du fournisseur et le nom du fournisseur (`%` et `_` sans valeur de joker, 128 caractères au plus, sinon `400 VALIDATION_ERROR` ; vide ou blanc : aucun filtre ; `total` compte le filtre ; cumulable avec `status`). `?sort=internalNumber` trie par numéro interne, en tri naturel (`FF-2026-999` avant `FF-2026-1000`), `&order=asc` (défaut) ou `desc`, les factures sans numéro à la fin dans les deux sens ; sans `sort`, l'ordre reste celui des dates, et `order` est sans effet. Toute autre valeur : `400 VALIDATION_ERROR`.

**Les refus et le journal d'audit** — depuis la v0.17.5, `details.documentNumber` d'un refus qui nomme une facture fournisseur porte son numéro interne, à défaut celui du fournisseur ; `documentNumber` des **nouvelles** entrées `lettering.created` et `lettering.removed` d'une facture fournisseur porte la forme longue (`FF-2026-001 (ABC-123)`), les entrées passées gardant le seul numéro du fournisseur.

**Le filtre de la liste** — `GET /supplier-invoices?status=draft,open` : une ou plusieurs valeurs parmi `draft`, `open`, `paid`, `cancelled`, séparées par des virgules ; `total` compte le filtre ; sans paramètre, toutes les factures (inchangé) ; une valeur inconnue, ou un filtre vide, → `400 VALIDATION_ERROR`.

### Annuler le règlement d'une facture fournisseur

**`POST /api/v1/supplier-invoices/{id}/settlement/cancel`** — écriture (`read-write`), ouverte aux clés comme `POST /supplier-invoices/{id}/pay`. Sans corps. Contre-passe l'écriture de règlement — ⚠️ *depuis la v0.21.0* ([#1753](https://github.com/guycorbaz/kesh/issues/1753)) **à la date du paiement, dans son exercice**, et non plus à la date du jour (audit `journal_entry.reversed` : `"dating": "originDate"`) — et ramène la facture à `open` : `settlementType`, `settlementJournalEntryId`, `paidAt`… reviennent à `null`. Le lot de paiement confirmé qui l'a éventuellement réglée **n'est pas modifié**. *(Depuis la v0.13.0)* L'annulation défait le lettrage `document` de la facture — la dette redevient ouverte — et la contre-passation lettre le règlement avec son inverse. Réponse : `{ invoice, reversalJournalEntryId }` ; *depuis la v0.32.0*, `warnings` (champ additif, tableau vide si rien : l'avertissement `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` des contre-prestations reçues, une entrée par côté, § *Les annulations*). *Depuis la v0.17.8*, les traces du geste — `supplier_invoice.settlement_cancelled`, la contre-passation et le lettrage — nomment la clé qui l'a fait, quand c'est une clé. Distinct de `POST /supplier-invoices/{id}/cancel`, qui annule la **facture** elle-même (ci-dessous).

`GET /supplier-invoices/{id}` et la réponse de **chacun des neuf gestes qui écrivent** une facture fournisseur (`PUT`, `validate`, `unvalidate`, `pay`, `cancel`, `settlement/cancel` — dans `invoice` —, la complétion d'un document, le rattachement et le détachement d'un document) portent `settlementCancellable`, `settlementCancelBlockedBy` (code du motif ; *depuis la v0.21.0*, `PERIOD_LOCKED` quand le paiement est dans la période verrouillée, et plus jamais `FISCAL_YEAR_INVALID`), `settlementCancelBlockedLabel` (numéro du compte archivé, ou borne du verrou `AAAA-MM-JJ` pour `PERIOD_LOCKED`) et `lastConfirmedBatch` (`{ id, confirmedAt }` du lot confirmé **le plus récent** qui contient la facture — un fait **historique**, qui ne dit pas d'où vient le règlement courant), ainsi que, *depuis la v0.26.0*, `openPaymentBatch` (champ additif) : `{ id, requestedExecutionDate }` du lot **`generated`** (« Créé ») dont une ligne non libérée engage la facture — celui que refuse `POST /supplier-invoices/{id}/pay` (`409 ILLEGAL_STATE_TRANSITION`, inchangé) —, `null` pour un lot confirmé ou annulé, une ligne libérée ou une facture hors lot, ainsi que `heldByConfirmedBatchId` (champ additif) : l'identifiant du lot **confirmé** dont une ligne non libérée **retient** la facture (le plus récent), `null` sinon — dès la libération de cette ligne, pour une facture payée sans lot, ou d'un lot `generated` ou annulé (§ *Lots de paiement : fichier figé, factures retenues*). Ailleurs, ces champs valent `null` : *non calculés*. `settlement/cancel` est **inchangé** (rôles, clés `read-write`, corps facultatif, refus) : une facture d'un lot confirmé dont le règlement est annulé redevient `open` mais **reste retenue** par ce lot — `POST /payment-batches` la refuse (`SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`) jusqu'à sa libération par un administrateur. Un client de l'API ne reçoit pas la mise en garde de l'écran. *Depuis la v0.17.6* (#938), la réponse d'un geste décrit **la facture telle que ce geste l'a écrite** : elle est lue dans la transaction du geste, avant sa validation, et non plus relue après — une erreur de cette seconde lecture rendait un `404` ou un `500` pour un geste réussi. La facture, ses lignes, son statut, sa version et son document sont exacts ; les champs qui dépendent d'autres données (`settlementCancellable`, `cancellable`, leurs motifs, `lastConfirmedBatch`, `openPaymentBatch`) sont **indicatifs** : ils peuvent dater du début du geste, et le geste suivant les recalcule et refuse au besoin. Ils ne se contredisent pas entre eux. Seul `GET` décrit l'état courant, écritures concurrentes comprises.

**Refus de `POST /api/v1/supplier-invoices/{id}/pay` (régler une facture fournisseur)** — distinct de l'annulation : une contrepartie qui est **le compte créanciers de la facture** (celui que son écriture d'achat a crédité) — compte interne, ou compte comptable lié au compte bancaire du virement — est refusée en `400 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, sans rien écrire (`D 2000 / C 2000` passerait la facture « payée » sans paiement) ; `details` : `{ accountId, accountNumber, claim: "payable", role: "counterparty" }`. Les lots de paiement font le même contrôle : `POST /api/v1/payment-batches` place la facture dans `failed[]` (`200`) avec ce code et `details.bankAccountId` en plus — ou avec `SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED` (`details.reason = "no_credit_line_on_purchase_entry"`, `details.purchaseEntryId`) si son écriture d'achat n'a pas de ligne de crédit ; `POST /api/v1/payment-batches/{id}/confirm` refuse la confirmation entière en `400` du même code, `details.paymentBatchId` et `details.supplierInvoiceId` en plus, si le compte bancaire a été relié au compte créanciers depuis la création du lot (le lot reste `generated` : relier le compte bancaire à son propre compte de banque puis confirmer, ou annuler le lot s'il n'a pas été téléchargé — sinon, un administrateur libère la facture du lot). *(Depuis la v0.13.0.)* *Depuis la v0.32.0*, pour une facture écrite en contre-prestations reçues, `role` vaut aussi `vat_recoverable` (le compte d'impôt préalable des réglages, qui recevrait le transfert de l'impôt préalable différé, est le compte créanciers de la facture — un compte créanciers retypé en actif depuis la validation, puis désigné) ou `vat_payable` (le compte de TVA due des réglages, qui recevrait la dette d'une acquisition différée, est le compte créanciers), toujours avec `claim: "payable"` et sans `bankAccountId` — la confirmation d'un lot portant en plus `paymentBatchId` et `supplierInvoiceId` ; remède : désigner un autre compte dans *Administration → Facturation* (voir « Factures fournisseur » sous les contre-prestations reçues).

*Depuis la v0.17.5* : les réponses d'un lot (création, détail, confirmation, annulation) portent à chaque ligne `internalNumber` et `supplierInvoiceNumber`, ceux de la facture. *Depuis la v0.14.0* : `POST /api/v1/payment-batches` refuse plus de **500** identifiants dans `supplierInvoiceIds` — comptés sur la longueur **brute** de la liste, doublons compris — en `400 VALIDATION_ERROR`, sans rien lire ; une liste **vide** rend `200` `{ batch: null, failed: [] }`, sans lot, comme auparavant. Deux créations **simultanées** qui demandent la même facture ne la mettent plus dans deux lots `generated` (deux fichiers pain.001 pour une facture : un double paiement) : la seconde attend la première, puis place la facture dans `failed[]` (`ALREADY_IN_GENERATED_BATCH`). `failed[]` garde l'ordre de la requête.

*Depuis la v0.23.1* ([#1441](https://github.com/guycorbaz/kesh/issues/1441), [#822](https://github.com/guycorbaz/kesh/issues/822)) : le fichier pain.001 d'un lot (`GET /api/v1/payment-batches/{id}/pain001`) écrit chaque montant arrondi au centime, le demi-centime **loin de zéro** (`10.005` → `10.01`, comme l'écran des lots ; jusqu'ici au pair, `10.00`), et son `CtrlSum` est la **somme des montants écrits**. Le `totalAmount` d'un lot créé depuis cette version est cette même somme, celle du fichier ; les lignes (`amount`) gardent le montant exact de la facture. Un lot créé **avant** garde le total enregistré à sa création (la somme exacte des factures) : pour un lot qui porte une facture à plus de deux décimales — un lot ne peut plus en recevoir une neuve : voir ci-dessous —, il peut différer du `CtrlSum` du fichier régénéré d'au plus un demi-centime par facture, dans un sens ou dans l'autre. L'entrée d'audit `payment_batch.generated` trace `totalAmount` à deux décimales (`"300.02"` ; `"0"` pour un lot dont tous les montants s'arrondissent à zéro) pour un lot neuf, non plus à quatre.

⚠️ *Depuis la v0.26.0* ([#1844](https://github.com/guycorbaz/kesh/issues/1844)) : `POST /api/v1/payment-batches` place dans `failed[]` (`200`) une facture dont le `totalAmount` a plus de deux décimales (une facture enregistrée avant la v0.17.0), avec le code constant **`SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`** et `details: { "totalAmount": "100.0040" }` (le total exact, chaîne à quatre décimales) ; l'identifiant métier est `supplierInvoiceId`. Une requête acceptée jusqu'ici l'est donc en partie ou plus du tout : les autres factures entrent dans le lot (sauf si un nom de fournisseur est trop long, voir ci-dessous), et si toutes sont refusées, `batch` vaut `null`. Le refus vient **après** `ALREADY_IN_GENERATED_BATCH` et `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, **avant** `INVALID_IBAN` et `INVALID_QR_IBAN` ; une facture sans coordonnée reçoit `NO_PAYMENT_COORDINATES`, antérieur. Le règlement hors lot (`POST /supplier-invoices/{id}/pay`, réconciliation) est inchangé. Un lot **déjà créé** avec une telle facture n'est pas modifié : sa confirmation écrit le total exact, et l'écart d'au plus un demi-centime par facture reste au compte de la banque. Corriger la facture : la repasser en brouillon (`unvalidate`), corriger ses lignes au centime, la revalider.

⚠️ *Depuis la v0.32.0* ([#2297](https://github.com/guycorbaz/kesh/issues/2297)) : la banque n'admet pas un nom de plus de **70** caractères (points de code Unicode, comptés sur le texte que le fichier écrit : signes invisibles retirés, accents composés, blancs de bord rognés). `POST /api/v1/payment-batches` place la facture d'un fournisseur au nom plus long dans `failed[]` (`200`), code **`SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG`**, `details { contactId, contactName, length, maxLength }`. **Dès qu'il y en a une, aucun lot n'est créé** : `batch` vaut `null`, rien n'est écrit, et les factures valides de la demande ne figurent **ni dans un lot, ni dans `failed[]`**. Toutes les factures sont examinées : tous les fournisseurs en cause sont nommés d'un coup. Raccourcir le nom, puis renvoyer la même demande. Ce contrôle vient en **dernier** : une facture refusée pour un autre motif garde ce motif et n'empêche pas le lot. Pour un lot déjà créé, voir le téléchargement ci-dessous.

### Lots de paiement : fichier figé, factures retenues

([#1873](https://github.com/guycorbaz/kesh/issues/1873), [#1913](https://github.com/guycorbaz/kesh/issues/1913).) Une même facture ne part jamais deux fois à la banque.

- **`GET /api/v1/payment-batches/{id}/pain001`** (et `HEAD`) — lecture, tout rôle, toute clé (`read` comprise), mais **un `GET` qui écrit** : le **premier** appel génère le fichier, le **garde** et date le premier téléchargement ; les suivants rendent **les mêmes octets** (même `MsgId`), sans régénération, même si le nom du créancier, un IBAN ou le nom de la société ont changé. **Chaque** appel, `HEAD` compris, s'inscrit au journal (`payment_batch.pain001_downloaded`, `details.first` vrai pour l'appel qui fige le fichier), au nom de la clé quand elle l'a fait ; Kesh ne borne pas ce volume. La marque et l'audit sont commis avant que le corps sorte. Réponse : `Content-Type: application/xml`, `Content-Disposition`, **`Cache-Control: no-store`**. L'API ne demande aucune confirmation (l’écran avertit dès le second téléchargement, et à chaque téléchargement d’un lot confirmé, dont les paiements sont comptabilisés). Refus, sans rien écrire ni auditer, dans cet ordre : lot annulé → **`409 PAYMENT_BATCH_CANCELLED`** (`details.paymentBatchId`) ; lot dont **au moins une ligne est libérée**, `generated` ou `confirmed` → **`409 PAYMENT_BATCH_FILE_PARTLY_RELEASED`** (`details { paymentBatchId, releasedCount }`) : le fichier de ce lot ne se télécharge plus. Si vous en gardez une copie, elle contient encore ces factures : ne la déposez pas à votre banque. `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN` ne s'y lit plus qu'au premier téléchargement, le fichier étant ensuite gardé. De même, après lui, un nom de plus de 70 caractères : celui de la société, jugé d'abord → **`409 PAYMENT_BATCH_COMPANY_NAME_TOO_LONG`** (`details { paymentBatchId, length, maxLength }`), puis ceux des fournisseurs → **`409 PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG`** (`details { paymentBatchId, maxLength, creditors: [{ contactId, contactName, length }] }`, chaque fournisseur une fois, dans l'ordre du lot) ; le fichier lit le nom du moment, il suffit de le raccourcir et de télécharger de nouveau. Un lot créé avant la version 0.25.0 se fige au premier téléchargement qui la suit.
- **Retenue.** Une ligne de lot **retient** sa facture si elle n'est pas libérée et que son lot est `generated`, `confirmed`, ou `cancelled` alors que son fichier avait été téléchargé ou que son état est inconnu. `POST /api/v1/payment-batches` refuse une facture retenue par un lot autre que `generated` dans `failed[]` (`200`) : **`SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`**, `details { paymentBatchId, releasable }` (le lot le plus récent ; ici, `releasable` dit si la retenue peut se lever : `false` pour un lot annulé par `debit_on_statement`, retenue définitive ; à ne pas confondre avec `items[].releasable` d'un lot, ci-dessous, qui dit si la ligne se libérerait maintenant). Une facture d'un lot `generated` garde `ALREADY_IN_GENERATED_BATCH`. Une facture d'un lot confirmé reste retenue quel que soit son chemin de retour à `open` (annulation du règlement, dé-rapprochement unitaire ou groupé, repassage en brouillon puis validation, annulation de la facture payée puis remise en brouillon).
- **`POST /api/v1/payment-batches/{id}/cancel`** — Comptable+, inchangé pour un lot **jamais téléchargé** (lot créé depuis la version 0.25.0, fichier jamais téléchargé) : ses factures redeviennent libres. ⚠️ Un lot téléchargé ou **inconnu** (créé avant la version 0.25.0, ou tout lot `generated` après la restauration d'un `.keshbackup`) est refusé, quel que soit le rôle : **`409 PAYMENT_BATCH_FILE_DOWNLOADED`**, `details { paymentBatchId, downloadedAt, fileState }`, rien d'écrit.
- **`POST /api/v1/payment-batches/{id}/items/{supplierInvoiceId}/release`** — **Administrateur en session**, refusé à toute clé d'API (`403 API_KEY_ADMIN_FORBIDDEN`), au Comptable et à la Consultation (`403 FORBIDDEN`). Corps `{ "confirmed": true }` (l'administrateur atteste avoir vérifié dans l'e-banking que le paiement a été rejeté ou supprimé ; pour une ligne d'un lot confirmé jamais téléchargé, qui n'a aucun fichier, il confirme seulement la libération) ; absent, mal formé ou `false` → `400 VALIDATION_ERROR`. Pose `releasedAt` sur la ligne : la facture sort du lot pour toutes les gardes, la confirmation ne la règle plus, le fichier gardé ne change pas mais ne se télécharge plus. Libérer la dernière ligne non libérée d'un lot `generated` l'annule (`cancelDeclaration = "payments_rejected"`). Audit `payment_batch.item_released` (`details { supplierInvoiceId, batchStatus, batchCancelled }`). Refus : `404` (ligne inconnue) ; **`409 PAYMENT_BATCH_ITEM_NOT_RELEASABLE`**, `details { paymentBatchId, supplierInvoiceId, reason }`, `reason` dans cet ordre : `already_released`, `not_holding` (la ligne ne retient pas sa facture : lot annulé jamais téléchargé), `file_not_downloaded` (lot `generated` jamais téléchargé : l'annulation ordinaire suffit), `debit_on_statement` (lot annulé par ce motif), `invoice_not_open` (facture payée, en brouillon ou annulée). Une ligne d'un lot `confirmed` se libère quel que soit l'état de son fichier. Une facture retenue par plusieurs lots se libère lot par lot.
- **`POST /api/v1/payment-batches/{id}/cancel-declared`** — **Administrateur en session**, refusé à toute clé d'API. Corps `{ "declaration": "payments_rejected" | "debit_on_statement", "confirmed": true }` ; motif inconnu, corps absent ou `confirmed: false` → `400 VALIDATION_ERROR`. Lot `generated` téléchargé ou inconnu seulement : jamais téléchargé → **`409 PAYMENT_BATCH_FILE_NOT_DOWNLOADED`** (`details.paymentBatchId`) ; autre statut → `409 ILLEGAL_STATE_TRANSITION`. `payments_rejected` libère toutes les lignes non libérées (un `releasedAt` déjà posé reste) et annule le lot ; `debit_on_statement` l'annule **sans libérer** : ses factures sortent de l'état « en cours » (la réconciliation peut les régler) mais restent retenues **définitivement**. Audit `payment_batch.cancelled`, `details { fileState, downloadedAt, declaration }`.
- **Champs** (additifs) : un lot (fiche, liste, réponses de création, confirmation, annulation, libération) porte `pain001DownloadedAt` (date du premier téléchargement, ou `null`), `pain001FileState` (`downloaded` si la date est posée ; sinon `not_downloaded` pour un lot tracé ; sinon `unknown`) et `cancelDeclaration` (`payments_rejected`, `debit_on_statement` ou `null`) ; chaque ligne porte `releasedAt` et `releasable` (`true` si la ligne se libérerait maintenant : aucun des refus de `release` ne s'applique, facture à payer comprise ; une indication pour l'écran, le serveur restant juge ; autre sens que `details.releasable` du refus `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, qui dit seulement si la retenue peut se lever). Aucune réponse ne porte le fichier.
- **Confirmation.** `POST /payment-batches/{id}/confirm` ne règle que les lignes non libérées. Si une transition TVA d'une de ses factures est passée ou contre-passée pendant la confirmation, celle-ci est refusée en entier par `409 OPTIMISTIC_LOCK_CONFLICT`, rien n'est écrit et le lot reste `generated` : confirmez de nouveau le lot *(depuis la v0.32.0)*.
- **Restauration.** L'import d'un `.keshbackup` rend « inconnu » tout lot `generated` ou `confirmed` que la sauvegarde dit jamais téléchargé (`updatedAt` inchangé) : il a pu l'être depuis la sauvegarde. `payment_batches.csv` (export de souveraineté) gagne `pain001_first_downloaded_at` et `cancel_declaration`, `payment_batch_items.csv` gagne `released_at`, en fin de ligne.
- **Rejeu.** Le téléchargement, la libération et `cancel-declared` écrivent sous le verrou du lot et sont rejoués sur interblocage.

*Depuis la v0.13.3* : un paiement **par virement** vers un compte bancaire **archivé** est refusé comme vers un compte inexistant — `404 NOT_FOUND`, sans rien écrire ; jusqu'ici, il était accepté. L'annulation d'un paiement ancien de ce compte reste possible. Un virement vers un compte bancaire **clos** est refusé en `409 BANK_ACCOUNT_CLOSED` (`details.bankAccountId`) — lu sous le verrou du compte, sans fenêtre.

Refus de l'annulation : `SUPPLIER_INVOICE_NOT_PAID` (`409`, la facture n'est pas payée), `BANK_ACCOUNT_CLOSED` (`409`, `details.bankAccountId` : la facture a été payée par virement depuis un compte bancaire **clos** — rouvrir d'abord le compte ; avant les motifs qui suivent ; *depuis la v0.13.3*), `FISCAL_YEAR_CLOSED` (`409`), `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` (`409`, le paiement est lettré avec sa facture dans une période close — un administrateur fait reculer le verrou avant la date la plus récente du lettrage et/ou rouvre les exercices clôturés, selon la cause ; *depuis la v0.13.0*), `MATCHED_BANK_TRANSACTION` (`409`, `details.documentId` = la transaction ; refus défensif — aucun geste de Kesh ne rapproche aujourd'hui l'écriture de règlement d'une facture fournisseur d'une transaction bancaire), `ACCOUNT_ARCHIVED` (`400`, `details.rejected[]`), `LATER_FISCAL_YEAR_CLOSED` (`400`, l'exercice du paiement est suivi d'un exercice clôturé — état hérité de données antérieures à la v0.13.0 ; *depuis la v0.13.0*), `PERIOD_LOCKED` (`400`, `details.lockedThrough` / `attempted` : *depuis la v0.21.0*, le paiement est dans la période verrouillée), `NOT_FOUND` (`404`). *Depuis la v0.21.0*, `FISCAL_YEAR_INVALID` (aucun exercice ouvert au jour) ne se produit plus pour ce geste. ⚠️ **Angle mort assumé** : `settlementCancelBlockedBy` ne prédit pas `LATER_FISCAL_YEAR_CLOSED` ([#568](https://github.com/guycorbaz/kesh/issues/568)) — `settlementCancellable` peut valoir `true` et le clic être refusé. *Depuis la v0.27.0*, `409 ACCOUNT_FROZEN` (`details` du `PUT` d'une écriture) : l'écriture de paiement touche un compte **gelé** à sa date — la contre-passation, datée du paiement, est refusée à sa création, après les motifs qui précèdent ; lever le gel d'abord. Ni `settlementCancellable` ni `settlementCancelBlockedBy` ne l'annoncent.

### Annuler une facture fournisseur

**`POST /api/v1/supplier-invoices/{id}/cancel`** — écriture (`read-write`), ouverte aux clés comme `pay`. Sans corps. Annule la facture, **validée ou payée** : contre-passe l'écriture d'**achat** (liée par `reversesEntryId` — ⚠️ *depuis la v0.21.0*, [#1754](https://github.com/guycorbaz/kesh/issues/1754), **datée de l'achat, dans son exercice**, et non plus du jour : charge et impôt préalable reviennent à zéro dans la période de l'achat ; audit `journal_entry.reversed` : `"dating": "originDate"`) et passe la facture à `cancelled`. Payée, son **règlement reste au grand livre, détaché** : `settlementType`, `settlementJournalEntryId`, `paidAt`… reviennent à `null`, et l'écriture de règlement, qui n'appartient plus à aucune pièce, devient un paiement sans facture — contre-passable depuis sa fiche d'écriture. *(Depuis la v0.13.0)* L'annulation défait le lettrage `document` de la facture payée et lettre l'achat avec sa contre-passation ; le règlement détaché reste **ouvert**, lettrable à la main (`POST /letterings`), et sa contre-passation, une fois passée, le lettre avec son inverse (`reversal`). L'audit `supplier_invoice.cancelled` garde le lien (`settlementJournalEntryId`). Réponse : la facture telle que l'annulation l'a écrite, avec ses champs de lecture (lue avant la validation du geste depuis la v0.17.6).

`GET /supplier-invoices/{id}` et les réponses des neuf gestes qui écrivent (ci-dessus) portent aussi `cancellable`, `cancelBlockedBy` (code du motif ; *depuis la v0.21.0*, `PERIOD_LOCKED` quand l'achat est dans la période verrouillée, et plus jamais `FISCAL_YEAR_INVALID`) et `cancelBlockedLabel` (numéro du compte archivé, borne du verrou `AAAA-MM-JJ` pour `PERIOD_LOCKED`, ou période de TVA déposée `AAAA-MM-JJ/AAAA-MM-JJ` pour `VAT_PERIOD_FILED`, *depuis la v0.29.0*) — même discipline : `null` = *non calculé*.

Refus, dans l'ordre de précédence : `SUPPLIER_INVOICE_DRAFT` (`409`, *depuis la v0.17.0* : la facture est un **brouillon** — rien n'a été passé au journal, il n'y a rien à contre-passer ; un brouillon se corrige ou se supprime), `SUPPLIER_INVOICE_CANCELLED` (`409`, déjà annulée), `BANK_ACCOUNT_CLOSED` (`409`, `details.bankAccountId` : facture **payée** par virement depuis un compte bancaire **clos** — l'annulation détacherait ce paiement du compte ; rouvrir d'abord le compte ; *depuis la v0.13.3*), `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (`409`, *depuis la v0.32.0* : la facture est **payée** et son paiement a transféré l'impôt préalable différé — contre-prestations reçues ; annoncé par `cancelBlockedBy` — qui, lui, n'annonce pas `BANK_ACCOUNT_CLOSED` : pour une telle facture payée par un compte bancaire clos depuis, la fiche montre ce motif et le geste rend d'abord `BANK_ACCOUNT_CLOSED` ; annuler d'abord le paiement, ou le dé-rapprocher — le groupe entier pour un membre d'un paiement groupé —, puis la facture ; une facture payée en convenu s'annule comme avant), `VAT_TRANSITION_POSTED_FOR_PIECE` (`409`, *depuis la v0.32.0* : une écriture de transition convenu ↔ reçu de la facture est vivante — annoncé par `cancelBlockedBy` ; § « Transition convenu ↔ reçu »), `FISCAL_YEAR_CLOSED` (`409`, exercice de l'**achat** clôturé), `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` (`409`, la facture est lettrée avec son paiement dans une période close — un administrateur fait reculer le verrou avant la date la plus récente du lettrage et/ou rouvre les exercices clôturés, selon la cause ; *depuis la v0.13.0*), `MATCHED_BANK_TRANSACTION` (`409`, `details.documentId` = la transaction ; l'écriture d'**achat** est rapprochée — refus défensif, au même titre), `ACCOUNT_ARCHIVED` (`400`, `details.rejected[]`), `VAT_PERIOD_FILED` (`409`, `details { vatReturnId, periodStart, periodEnd, attempted }` : *depuis la v0.29.0*, l'écriture d'achat porte une ligne **codée** et sa date tombe dans une période de TVA déposée et non rouverte — annoncé par `cancelBlockedBy`, la période en `cancelBlockedLabel` `AAAA-MM-JJ/AAAA-MM-JJ` ; corriger par une écriture datée d'une période ouverte, ou rouvrir le décompte), `PERIOD_LOCKED` (`400`, `details.lockedThrough` / `attempted` : *depuis la v0.21.0*, l'achat est dans la période verrouillée — annoncé par `cancelBlockedBy`, **avant** le lot : une facture sous la borne **et** dans un lot en cours se voit refuser pour la période d'abord, le lot ne s'annonçant qu'une fois le verrou reculé ; un administrateur recule le verrou avant la date de l'achat), `SUPPLIER_INVOICE_IN_PAYMENT_BATCH` (`409`, facture dans un lot de paiement en cours — dernier des motifs que la lecture annonce), `LATER_FISCAL_YEAR_CLOSED` (`400`, l'exercice de l'achat est suivi d'un exercice clôturé — état hérité de données antérieures à la v0.13.0 ; *depuis la v0.13.0* ; non prédit par `cancelBlockedBy`, angle mort assumé, [#568](https://github.com/guycorbaz/kesh/issues/568)), `NOT_FOUND` (`404`). *Depuis la v0.21.0*, `FISCAL_YEAR_INVALID` (aucun exercice ouvert au jour) ne se produit plus pour ce geste. *Depuis la v0.27.0*, `409 ACCOUNT_FROZEN` (`details` du `PUT` d'une écriture) : l'écriture d'achat touche un compte **gelé** à sa date — sa contre-passation, datée de l'achat, est refusée à sa création, après les motifs qui précèdent ; lever le gel d'abord ; `cancelBlockedBy` ne l'annonce pas. ⚠️ **Changement** : une facture **payée** était refusée (`409 ILLEGAL_STATE_TRANSITION`) ; une facture validée dont l'achat est dans un exercice clôturé était annulée, elle est désormais refusée.

⚠️ **`FISCAL_YEAR_CLOSED` rend ici `409`**, alors que le repassage en brouillon (`POST …/unvalidate`) le rend en `400` : c'est un refus du **geste** d'annulation, qui porte sur l'exercice de l'écriture annulée (achat ou règlement) ; depuis la v0.21.0, la contre-passation est datée dans ce même exercice, que le geste refuse donc avant elle.

### Accepter des propositions de rapprochement

**`POST /api/v1/reconciliation/accept`** — écriture (`read-write`), rôle Comptable, ouverte aux clés comme les autres routes de réconciliation ; la clé est nommée au journal d'audit (`reconciliation.accepted` et, *depuis la v0.17.7*, `journal_entry.created` de l'écriture que l'acceptation passe, quel qu'en soit le type ; il en va de même de l'écriture de `POST /reconciliation/manual` et `/split`). Corps : `{ bankAccountId, proposals: [...] }`, chaque proposition portant `type` (`invoice`, `split`, `rule` ou, *depuis la v0.14.0*, `supplier_invoice`) et `bankTransactionId` — plus `invoiceId` pour une facture client, `supplierInvoiceId` pour une facture fournisseur (§ *Factures fournisseur pour un débit*, ci-dessous). Chaque élément de `accepted[]` porte `supplierInvoiceId` *(depuis la v0.14.0 ; `null` hors d'une facture fournisseur)* et `invoiceId` (`0` hors d'une facture client). Les propositions viennent de `GET /api/v1/reconciliation/proposals`, où `invoiceAmount` est le **reste dû** de la facture (le TTC tant que rien n'est réglé) et `invoiceTotalTtc` son total d'origine, présent seulement quand les deux diffèrent. *Depuis la v0.27.0* ([#2050](https://github.com/guycorbaz/kesh/issues/2050)), chaque candidate porte aussi `unpaidReminderFees` : pour une facture client, ses **frais de rappel non encaissés**, au centime (`"0.00"` sans rappel) — un paiement égal au reste dû plus ces frais **entiers** s'accepte en `invoice` et encaisse les frais ; pour une facture fournisseur et une règle, `null`. Champ ajouté, sans rupture : un client qui ne le lit pas n'a rien à changer. L'ordre de `candidates` est une **priorité écrite** *(depuis la v0.13.4 ; l'ordre des candidates est celui des versions précédentes, sauf entre factures de même score ; au-delà de 50 factures ouvertes du même montant, l'ensemble des candidates retenues peut aussi changer, [#668](https://github.com/guycorbaz/kesh/issues/668))* : d'abord les candidates `candidateType = "invoice"` qui portent un indice — montant égal au centime (`amountScore = 1`), référence liée à la facture (`referenceScore > 0` : sa référence QR, ou, pour une référence qui n'est pas une référence QR, son numéro ; *depuis la v0.28.0*, une référence QR — 27 chiffres, contrôle juste, blancs ignorés — ne se compare plus au numéro : elle vaut `1` pour la seule facture qu'elle désigne, `0` pour toute autre, [#2076](https://github.com/guycorbaz/kesh/issues/2076)) ou contrepartie liée au nom du client (`contactScore > 0`) —, par score décroissant (à score égal, par **date d'exigibilité** croissante — la plus tardive de la date de la facture (`invoiceDate`) et de son échéance, l'échéance, absente de la réponse, valant la date à défaut —, puis date de facture, puis identifiant ; avant la v0.13.4 : identifiant seul) ; puis la règle d'affectation, une au plus, qui se reconnaît à `candidateType = "rule"` — ses sous-scores valent 0 et son `score.total = 1.0` est **conventionnel**, non comparable au score d'une facture —, présente seulement si aucune facture n'atteint `0.5`, et absente aussi quand une facture que le paiement dépasse de `0,005` à `0,05` CHF (un demi-centime à 5 centimes) — qui n'est plus candidate, voir ci-dessous — porte une référence ou une contrepartie liée *(depuis la v0.13.4, [#665](https://github.com/guycorbaz/kesh/issues/665) ; une telle facture passait auparavant devant la règle)* : `candidates` est alors vide. L'écran affiche et accepte `candidates[0]`.

La réponse est un **succès partiel** en `200` : `{ accepted: [...], failed: [{ bankTransactionId, errorCode, details }] }` — une proposition refusée n'empêche pas les autres. Une erreur de base de données sur une proposition la range en `DATABASE_ERROR` (à rejouer) : son `details.message` est une phrase fixe, qui ne nomme pas la cause — celle-ci est écrite au journal du serveur —, et seul le code fait foi. Pour une facture, le score est recalculé par le serveur, et un montant supérieur au reste dû est refusé (`RECONCILIATION_OVERPAYMENT`, jamais écrit) ; un score recalculé nul est refusé en `RECONCILIATION_SCORE_TOO_LOW` — *depuis la v0.28.0*, c'est aussi le cas d'une facture que la référence QR du paiement ne désigne pas (ni comme référence de l'original, § « Enregistrer une facture émise ailleurs »), dont le montant diffère et dont le contact ne correspond pas au nom de la contrepartie, même si son numéro figure dans les chiffres de la référence ; une telle facture n'est pas proposée, et ce refus ne se voit que pour un couple choisi hors des propositions (soumis directement par un client de l'API), ou pour une proposition lue avant un changement de la facture. `GET /api/v1/reconciliation/proposals` ne propose plus une facture dont le reste dû est inférieur **de plus d'un demi-centime** au montant de la transaction *(depuis la v0.13.4)* : ce refus ne se rencontre plus que pour un couple choisi hors des propositions, ou une facture modifiée entre la lecture et l'acceptation. Contrat inchangé. Une transaction de **débit** ou de montant **nul** ne règle jamais une facture **client** *(« jamais une facture » jusqu'à la v0.13.4 : depuis la v0.14.0, un débit règle une facture **fournisseur**, ci-dessous)* : la proposition `invoice` est refusée en `RECONCILIATION_TRANSACTION_NOT_CREDIT`, avec `details.reason` = `debit_transaction` ou `zero_amount_transaction` et `details.transactionAmount` (même forme que pour `RECONCILIATION_OVERPAYMENT`), **avant** la lecture de la facture — un débit proposé contre une facture inexistante rend ce code, non `INVOICE_NOT_FOUND` —, mais **après** les refus du pré-vol : une transaction introuvable, déjà rapprochée ou déjà rejetée garde son code, et une transaction rapprochée pendant l'attente du verrou du compte rend encore `RECONCILIATION_ALREADY_RECONCILED` *(depuis la v0.13.3)*. ⚠️ **Changement** : pour une facture validée sans règlement, un tel débit rendait auparavant, dans les cas exécutés, `RECONCILIATION_SCORE_TOO_LOW` quand ni sa référence ni sa contrepartie n'étaient reconnues, et **`DATABASE_ERROR`** quand sa référence et sa contrepartie ressemblaient à la facture — la base refusait l'écriture (`details.message` citait la contrainte `chk_jel_debit_credit_exclusive`), rien n'était écrit, mais le code invitait au rejeu ; d'autres montages pouvaient rendre d'autres codes. Une intégration qui rejouait ce refus doit cesser. Les propositions `split` et `rule` admettent un débit (inchangé) ; elles refusent toujours un montant nul en `VALIDATION_ERROR` avec `details.reason = "zero_amount_transaction"` (le rapprochement manuel et ventilé, en `400`) — un client qui ne teste que ce `details.reason` sous `VALIDATION_ERROR` ne verra pas le cas de la facture. Un compte de l'écriture qui serait **le compte débiteurs de la facture** est refusé, lui aussi par proposition, en `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` — `details.role` vaut `counterparty` (le compte bancaire est lié au compte débiteurs ; `details.bankAccountId` est posé, et ce refus précède le trop-perçu) ou `rounding` (le compte de différences d'arrondi des réglages est le compte débiteurs ; sans `bankAccountId`) *(depuis la v0.13.0)*. Si la facture change **pendant** l'acceptation — un règlement, un avoir, une dévalidation enregistrés au même moment —, la proposition est refusée en `RECONCILIATION_INVOICE_NOT_ELIGIBLE` (`details.reason` = `race_during_update`) sans rien écrire : relire les propositions et recommencer. Un interblocage transitoire avec une autre opération est **rejoué** par le serveur, sans être montré ; s'il persiste après trois tentatives, la requête finit en `500 INTERNAL_ERROR` et peut être renvoyée telle quelle — rien n'a été écrit. Refus de la requête entière : `400` (corps invalide), `404` (compte bancaire inconnu), `409 RECONCILIATION_ACCOUNT_LOCKED` (une autre acceptation tient le compte).

**Dates** — la date du paiement est la date de valeur de la transaction, à défaut sa date de comptabilisation. Une facture est refusée en `RECONCILIATION_INVOICE_NOT_ELIGIBLE` avec `details.reason` = `payment_date_before_invoice_date` si le paiement précède **la date de la facture** de plus d'un jour (`details.tolerance_days` = 1, champ ajouté *depuis la v0.14.0* ; 7 pour une facture fournisseur), et avec `payment_date_outside_window` (`details.window_days` = 30) s'il arrive plus de 30 jours après **la plus tardive** de sa date, de son échéance et de son dernier rappel non annulé (le jour de son envoi, à Zurich, *depuis la v0.18.0* ; le jour UTC auparavant : un rappel envoyé entre minuit et 1 h, 2 h en été, gagne un jour). `GET /api/v1/reconciliation/proposals` applique la même règle de dates : une facture proposée n'est refusée pour l'une de ces raisons que si elle a changé entre-temps (facture redatée, rappel annulé). ⚠️ **Changement** *(depuis la v0.13.4)* : **seule la seconde raison change de sens** — elle comptait les 30 jours depuis la seule date de la facture, si bien qu'une acceptation autrefois refusée pour ce motif peut désormais aboutir. Codes, raisons et `window_days` sont inchangés ; les refus de montant (`RECONCILIATION_OVERPAYMENT`) aussi.

**Transaction disparue, rapprochée ou rejetée** *(depuis la v0.13.2)* — pour `accept` comme pour `reject`, une transaction du lot **introuvable** (supprimée avec son import, d'un autre compte bancaire ou d'une autre company), **déjà rapprochée** ou **déjà rejetée** est refusée **par proposition** dans `failed[]`, en `200`, et les autres propositions sont traitées. ⚠️ **Changement de contrat** : le lot entier était refusé en `400 VALIDATION_ERROR` (« bankTransactions […] n'appartiennent pas au bankAccountId ») ; un client qui traitait ce `400` reçoit désormais un `200` à lire ligne par ligne. Au **pré-vol** (avant le verrou du compte), les codes sont `BANK_TRANSACTION_NOT_FOUND` (les trois causes d'absence, indiscernables — rien ne distingue une transaction supprimée d'une transaction d'une autre company), `RECONCILIATION_ALREADY_RECONCILED` et `RECONCILIATION_ALREADY_REJECTED` (code neuf), tous trois avec `details: null`. Une transaction **changée pendant le traitement** rend d'autres codes : sous verrou, une proposition `split` ou `rule` rend `RECONCILIATION_TRANSACTION_NOT_PENDING` (inchangé) ; et `RECONCILIATION_ALREADY_RECONCILED` peut porter **`details.reason = "race_during_update"`** quand la transaction est rapprochée, rejetée ou supprimée entre la relecture et l'écriture (acceptation ; repli défensif du rejet) — un client qui teste `details == null` sur ce code se trompe. Le **rejet**, lui, reclasse sous verrou une transaction changée pendant l'attente et rend les **trois mêmes codes** qu'au pré-vol, `details: null` ; le `race_during_update` n'y est qu'un repli défensif, que rien n'atteint en pratique. **Tous ces refus appellent la même conduite** : relire `GET /api/v1/reconciliation/proposals`. Une transaction refusée en `RECONCILIATION_ALREADY_REJECTED` n'y reparaît pas tant que son rejet n'est pas annulé — par `POST /api/v1/reconciliation/transactions/{id}/unreject`, cf. § *Annuler le rejet d'une transaction bancaire* *(depuis la v0.13.3)*. Un lot dont aucune transaction n'est éligible répond `200` sans prendre le verrou du compte.

**Compte bancaire clos** *(depuis la v0.13.3)* — pour `accept` comme pour `reject`, un lot dont le `bankAccountId` désigne un compte **clos** rend `200` avec **chaque** proposition dans `failed[]`, code `BANK_ACCOUNT_CLOSED` (`details.bankAccountId`), sans rien écrire ni prendre le verrou du compte ; ce pré-vol précède tous les refus **par proposition** ci-dessus (le `400` d'un corps invalide et le `404` d'un compte inconnu, qui refusent la requête entière, le précèdent). Le rapprochement manuel (`POST /reconciliation/manual`) et ventilé (`/split`) sur un compte clos sont refusés en `409 BANK_ACCOUNT_CLOSED`. Un compte clos n'a, par construction, aucune transaction en attente (la clôture le refuse) : ce refus n'est atteint que par une course — un lot préparé avant la clôture —, ou sur un compte clos que la fenêtre de la v0.13.3 a laissé avec une transaction en attente ([#651](https://github.com/guycorbaz/kesh/issues/651)). Rouvrir le compte, puis relire les propositions.

**Compte de prestataire** *(depuis la v0.24.0, [#1468](https://github.com/guycorbaz/kesh/issues/1468))* — ⚠️ **Changement de contrat** : la réconciliation générique servait et écrivait ces comptes, alors que ce guide les en disait écartés ; ce comportement, contraire au contrat documenté, est corrigé. Un client qui appelait ces routes sur un compte de prestataire reçoit désormais les refus ci-dessous, et rien n'est écrit. Un compte bancaire qui est le solde d'un compte PayPal, Wise ou Stripe ne se rapproche que par la revue de son prestataire (§ *Rapprocher un compte PayPal*, plus bas), quelle que soit sa devise ; la réconciliation générique le refuse, avec le code `BANK_ACCOUNT_IS_PROVIDER` (`details.bankAccountId`), rien n'est écrit. `GET /reconciliation/proposals` rend `409` ; `POST /reconciliation/accept` rend `200` avec **chaque** proposition dans `failed[]` sous ce code, sans lire les transactions ni prendre le verrou du compte — la forme du compte clos ci-dessus ; le rapprochement manuel (`POST /reconciliation/manual`) et ventilé (`/split`) rendent `409` ; `POST /reconciliation/transactions/{id}/link` rend `409` et `GET …/link-candidates` une liste vide (§ *Rattacher une transaction à un règlement déjà enregistré*) ; `GET …/group-candidates` rend `409`. Le refus suit « archivé » (`404`) et, sur les routes qui refusent un compte clos, « clos » (`BANK_ACCOUNT_CLOSED`) : un compte de prestataire clos y rend `BANK_ACCOUNT_CLOSED` ; `GET /reconciliation/proposals`, ouverte sur un compte clos, ne juge que « archivé » avant lui, et un compte de prestataire clos y rend `409 BANK_ACCOUNT_IS_PROVIDER`. Il précède les refus de la transaction et de l'opération (déjà rapprochée, contrepartie, devise) ; seuls le précèdent, outre un corps invalide, la transaction introuvable (`404 NOT_FOUND`) des routes `/transactions/{id}/…` et, pour celles-ci, le compte sans compte du grand livre lié (`412 BANK_ACCOUNT_NOT_CONFIGURED` — un compte de prestataire en a toujours un). Un compte **converti** en compte de prestataire pendant l'opération est rejugé sous le verrou de sa ligne : l'opération est refusée de même et tout est défait — un lot d'acceptation rend alors chacune de ses propositions éligibles dans `failed[]`, même code. Restent **ouverts**, parce qu'ils sont le remède ou n'écrivent rien aux livres : `GET …/entry-candidates` et `POST …/link-entry` (rattacher une transaction à une écriture passée à la main), l'annulation d'un rapprochement (`POST …/cancel`) et sa lecture (`GET /reconciliation/transactions/{id}`), le rejet et son annulation (`POST /reconciliation/reject`, `…/unreject`), les règles. Un compte ordinaire qui porte une transaction ou un lot de paiement ne devient plus compte de prestataire : `409 PROVIDER_ACCOUNT_IN_USE` au `PUT /bank-accounts/{id}` *(depuis la prochaine release planifiée)*. ⚠️ Un compte converti **avant** ce refus garde ses rapprochements ([#1476](https://github.com/guycorbaz/kesh/issues/1476)).

**Plafond** *(depuis la v0.13.2)* : un lot de plus de **500** transactions (`proposals` ou `bankTransactionIds`) est refusé en `400 VALIDATION_ERROR` avant toute lecture — il sortait auparavant en `500`. Le **corps** reste borné par la limite par défaut d'Axum (2 Mo) : un lot `accept` de propositions ventilées, jusqu'à 50 lignes chacune, peut être refusé avant 500 propositions, en `400 VALIDATION_ERROR` « requête invalide (corps non-parsable) ».

Une proposition `split` dont la date (`valueDate`, à défaut celle de la transaction) porte une année hors de 1000 à 9999 est refusée dans `failed[]` en `VALIDATION_ERROR`, avec `details: { reason: "value_date_out_of_range", valueDate }`, sans empêcher les autres *(depuis la v0.17.5)*.

Une proposition datée dans un exercice **suivi d'un exercice clôturé** (données antérieures à la v0.13.0) est refusée dans `failed[]` en `LATER_FISCAL_YEAR_CLOSED`, avec `details: { fiscalYearId, fiscalYearName }` — l'exercice clôturé le plus proche — et `projectId` quand le compte analytique de la facture est connu (jamais pour `split` ni `rule`) *(depuis la v0.13.0)*. Le rapprochement manuel et ventilé rendent le même refus en `400`.

Pour une proposition `split` ou `rule`, un compte de contrepartie **non imputable** (compte de regroupement, de résultat ou de clôture) est refusé dans `failed[]` en `ACCOUNT_NOT_POSTABLE`, avec `details.rejected[{accountId, accountNumber}]` — la forme du `400` du § 10. Un compte inconnu, d'une autre company ou archivé reste `ACCOUNT_NOT_FOUND` et **prime**. Une règle dont le compte est devenu non imputable n'est plus proposée par `GET /api/v1/reconciliation/proposals` *(depuis la v0.13.0)*. De même, `GET /api/v1/reconciliation/proposals` ne propose pas une règle dont le compte de contrepartie est tenu en devise : le rapprochement d'un compte bancaire écrit en CHF propose la règle suivante qui correspond (l'acceptation d'une telle règle reste refusée dans `failed[]`, `ACCOUNT_IN_FOREIGN_CURRENCY`).

Une contrepartie qui est **le compte comptable du compte bancaire** lui-même — l'écriture `D banque / C banque` serait nulle — est refusée dans `failed[]` en `VALIDATION_ERROR` avec `details.reason = "counterparty_equals_bank_ledger"`, pour une proposition `split` (une ligne sur ce compte) comme pour une proposition `rule` *(pour `rule`, depuis la v0.13.0)*. Ce refus vient **avant** `ACCOUNT_NOT_FOUND` et `ACCOUNT_NOT_POSTABLE` : un compte de banque devenu non imputable, pris pour contrepartie, rend `VALIDATION_ERROR`. Une règle qui vise ce compte n'est pas proposée par `GET /api/v1/reconciliation/proposals` *(depuis la v0.13.0)*. Si le compte comptable lié au compte bancaire est **archivé**, une proposition `split` ou `rule` est refusée en `BANK_ACCOUNT_NOT_CONFIGURED` avec `details.bankAccountId` — reliez le compte bancaire à un compte actif. ⚠️ **Changement** *(depuis la v0.13.0)* : pour une proposition `rule`, ce refus rendait auparavant `DATABASE_ERROR` (règle ordinaire) ou `ACCOUNT_NOT_FOUND` (règle sur le compte de banque).

**Corps de `POST /api/v1/reconciliation/manual`** : `bankAccountId`, `bankTransactionId` et `counterpartyAccountId` (exigés, strictement positifs) ; `description` (facultative : blancs de tête et de fin retirés — espaces, tabulations, retours à la ligne ; absente, `null` ou vide après ce retrait, Kesh écrit comme libellé le texte de la transaction du relevé, 200 caractères au plus, à défaut « Rapprochement manuel » ; plus de 200 caractères après le retrait : `400 VALIDATION_ERROR` ; *depuis la v0.28.0*, jusque-là, une description absente ou vide était refusée, et une description saisie était écrite avec ses blancs) ; `valueDate` (facultative) ; `projectId` (facultatif). La réponse de succès (`200`) porte `journalEntryId` et `bankTransactionId`. Le libellé écrit est aussi celui de la trace `reconciliation.manual_matched` (`details.description`).

Le rapprochement manuel (**`POST /api/v1/reconciliation/manual`**) et ventilé (**`POST /api/v1/reconciliation/split`**) refusent une contrepartie égale au compte de la banque en `400 VALIDATION_ERROR` — message seul, sans `details.reason` *(pour `manual`, depuis la v0.13.0 ; auparavant l'écriture nulle était passée)* —, **avant** le `404 ACCOUNT_NOT_FOUND`, le non-imputable et l'état de la transaction. Ils refusent de même un compte de contrepartie non imputable, en `400 ACCOUNT_NOT_POSTABLE` qui nomme tous les comptes refusés de la requête — après le `404 ACCOUNT_NOT_FOUND`, qui prime *(depuis la v0.13.0)*. Ces refus de la contrepartie viennent **après** ceux du compte bancaire (inconnu ou archivé, clos, compte de prestataire *(depuis la v0.24.0)*). *Depuis la v0.24.0* (#1596), les deux routes refusent aussi, en `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (`details: { bankTransactionId, journalEntryId }`), une transaction dont la réception est déjà comptabilisée par l'écriture d'un versement de prestataire rapprochée de son côté prestataire (`alreadyBooked.providerPostedCount > 0`, § *Déjà comptabilisée*) : rien n'est écrit, et la transaction se rattache à cette écriture par `…/link-entry`. Ce refus se juge sur la transaction relue sous le verrou du compte : il vient après les refus du pré-vol (compte bancaire, contrepartie, état de la transaction), et avant ceux de l'exercice (clos ou absent), du compte analytique (celui de l'écriture pour `manual`, ceux des lignes pour `split`), du conflit de version et du compte de prestataire rejugé sous le verrou — une transaction qui tomberait sous plusieurs de ces refus rend celui-ci.

Le rejet en lot (**`POST /api/v1/reconciliation/reject`**) traite et rend ses transactions **par identifiant croissant**, quel que soit l'ordre reçu : `rejected[]` et `failed[]` sortent triés — `failed[]` **en entier**, refus du pré-vol et refus sous verrou mêlés *(depuis la v0.13.2)* —, et la trace `reconciliation.rejected` prend le plus petit identifiant rejeté pour `entity_id` *(depuis la v0.13.2 ; auparavant, l'ordre reçu et le premier identifiant du lot)*.

### Le code TVA de la contrepartie à l'acceptation *(depuis la v0.27.0)*

*Depuis la v0.27.0* ([#1605](https://github.com/guycorbaz/kesh/issues/1605)). Pour une proposition **`rule`** de `POST /api/v1/reconciliation/accept`, et pour les propositions **`fee`**, **`rule`** et **`card_group`** de `POST /api/v1/{paypal,stripe,wise}/accept`, la ligne de **contrepartie** (le compte de la règle, le compte de frais, la charge d'un paiement par carte groupé) peut porter un **code TVA** (§ « Lignes codées TVA — l'objet `vat` d'une ligne d'écriture »).

**Le choix du corps — `vatCodeId`, à trois états** : **absent** = la proposition du serveur au moment de l'acceptation (le code TVA par défaut du compte de contrepartie, `defaultVatCodeId`, ou son équivalent pour la méthode de l'année, selon les règles de `GET /vat-codes/proposal`) ; **`null`** = sans code, l'écriture d'avant ; **un nombre** = ce code, qui l'emporte. Un nombre non positif est refusé en `400 VALIDATION_ERROR` (le message nomme `vatCodeId`) ; sur un autre genre (`link_entry`, `conversion`, `withdrawal`, `payout`, facture…), le champ est ignoré comme tout champ inconnu.

**Les lignes écrites.** Le montant d'une transaction est un montant **payé, donc TVA comprise**, quelle que soit la convention de saisie de l'année. TVA = arrondi au centime (demi loin de zéro) de `montant × taux ÷ (100 + taux)` ; **la base absorbe l'arrondi** (`base + TVA = montant` exactement).

| Situation | Lignes à la place de la ligne de contrepartie |
|---|---|
| aucun code (compte sans défaut, `null`, défaut non proposable à la date) | la ligne d'avant, sans code |
| méthode effective, vente à catégorie de taux | ligne de base (code, rôle `base`, groupe 1) + **ligne de TVA due** (même code, rôle `tax`, même groupe) au compte désigné `defaultVatPayableAccountId` des réglages de facturation |
| méthode effective, achat à catégorie de taux | ligne de base + **ligne d'impôt préalable** au compte désigné `defaultVatRecoverableAccountId`, **seulement sur un `vatCodeId` explicite** ; part non déductible (code à `deductiblePct` < 100) : ligne ordinaire, sans code, sur le compte de contrepartie ; part déductible nulle : base et ligne non déductible, sans ligne de TVA |
| TDFN, taux forfaitaire, société non assujettie à la date, code hors champ ou sans catégorie de taux | la ligne, montant entier, codée (rôle `base`), **sans ligne de TVA** |
| TVA nulle (petit montant) | la ligne codée, sans ligne de TVA (aucune ligne à 0.00) |

⚠️ **Impôt préalable calculé** : la ligne d'impôt préalable d'un achat est **calculée du montant payé**, non lue d'une pièce ; un corps **sans** `vatCodeId` ne l'écrit pas (l'achat passe en deux lignes, sans code) : la revue la montre (`taxLine.computed`, `explicitChoiceRequired`), à comparer à la pièce, et l'acceptation ne l'écrit que si le corps renvoie `vatCodeId`.

⚠️ **Changement de contrat** : un client qui accepte **sans** `vatCodeId` reçoit désormais, **dès qu'un code par défaut est posé** sur le compte de contrepartie, une écriture codée et, en méthode effective, une ligne de **TVA due** pour une vente (et, en TDFN ou au taux forfaitaire, une ligne codée sans ligne de TVA) ; un compte sans défaut s'écrit exactement comme avant. Pour garder l'écriture d'avant, envoyer `"vatCodeId": null`.

**La revue montre la proposition — `vat`.** Chaque proposition `fee`, `rule` et `card_group` de `GET /api/v1/{paypal,stripe,wise}/review`, et chaque candidat de type `rule` de `GET /api/v1/reconciliation/proposals`, porte `vat` quand un code est proposé (**omis** sinon : une revue sans aucun défaut est inchangée) : `{ status, vatCodeId, code, label, source, method, taxLine?, explicitChoiceRequired?, nonDeductibleAmount?, baseAmount?, category?, role? }` — `status` ∈ `coded` (ce que l'acceptation écrirait), `foreign_counterparty` (contrepartie en devise, non codée), `rate_missing` (aucun taux à la date pour la catégorie), `vat_account_missing` (compte de TVA désigné absent ou inutilisable ; `role` dit lequel), `kind_not_automated` ; `source` ∈ `account`, `equivalence` ; `method` : la méthode de l'année (absente hors assujettissement) ; `taxLine` : `{ accountId, amount, computed: true }` ; `explicitChoiceRequired` : `true` (omis sinon) sur un impôt préalable calculé proposé, statuts `coded`, `rate_missing` et `vat_account_missing` compris — sans `vatCodeId` renvoyé, l'achat ne s'écrit pas avec sa TVA, même si le taux ou le compte a été réglé entre la revue et l'acceptation ; montants en chaînes à deux décimales ; `category` : la catégorie de taux du code ; `role` : `VatPayable` ou `VatRecoverable`. Le montant d'une transaction en devise y est pris au CHF du cours mensuel (cours absent : `vat` omis). La proposition affichée et celle de l'acceptation peuvent différer si un réglage change entre-temps : renvoyez `vatCodeId` pour écrire ce qui a été montré.

**Refus par proposition** (codes de `failed[]`, en `200`, *Pattern batch* ; rien n'est écrit pour la proposition refusée, les autres passent) : `VAT_RATE_MISSING_AT_DATE` (`details: { vatCodeId, category, date }` — code à catégorie, méthode effective, aucun taux à la date ; à la saisie d'une écriture, la même condition n'est qu'un avertissement) ; `CONFIGURATION_REQUIRED` (`details: { role, reason }`, `reason` ∈ `not_configured`, `wrong_role`, `account_unusable` — compte de TVA désigné absent, d'un autre rôle, archivé ou non imputable) ; `VAT_CODE_NOT_FOUND` (`details: { vatCodeId }`, code choisi inconnu ou d'une autre société) ; `VAT_CODE_KIND_NOT_AUTOMATED` (`details: { vatCodeId, kind }`, code choisi de genre `acquisition` ou `correction` ; proposé, il laisse l'écriture sans code) ; `VALIDATION_ERROR` (`details: { reason: "vat_code_on_foreign_counterparty", vatCodeId }`, code choisi sur une contrepartie en devise) ; les refus de fond d'une écriture codée (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_CODE_NOT_REGISTERED`… avec leurs `details`, § « Lignes codées TVA ») ; `ACCOUNT_FROZEN` sur l'un des comptes de l'écriture, le compte de TVA compris.

**Réponse et audit.** Chaque élément d'`accepted[]` porte `warnings` (omis vide) : les avertissements de TVA de l'écriture, sous la forme de la saisie (`{ code, line, group, expected, found }`). Les traces `provider.proposal_accepted` et `reconciliation_rule.applied` gagnent, à leur racine et seulement quand une ligne est codée, `vat: { vat_code_id, source, tax_line, tax_line_computed? }` (`source` ∈ `account`, `equivalence`, `override`) ; un `null` contre une proposition que l'écriture aurait appliquée s'y écrit `vat: { source: "override_none", proposed_vat_code_id }` — rien quand la proposition n'aurait rien codé (impôt préalable calculé à confirmer, genre non automatisé, contrepartie en devise) ou aurait été refusée (taux absent à la date, compte de TVA non désigné, de mauvais rôle ou inutilisable — archivé ou non imputable).

**Limites** : genres `acquisition` et `correction` non automatisés ; contrepartie en devise jamais codée ; lignes de frais et d'écart de change d'un paiement par carte Wise groupé non codées ; retraits, versements, conversions, rattachements, rapprochement manuel (`POST /reconciliation/manual`), éclatement et règlements de factures (lignes d'écart et de frais de rappel des règlements groupés comprises) non codés. Aucun outil MCP n'expose la revue ni l'acceptation.

### Payer un décompte de TVA par le rapprochement *(depuis la v0.27.0)*

Le débit qui paie l'administration fiscale — ou le crédit qui rembourse un décompte — est **proposé** au rapprochement avec le décompte déposé qu'il vise ; rien n'est jamais rapproché d'office, et aucune route propre n'existe : le paiement suit les routes ordinaires du rapprochement.

**La proposition** (`GET /api/v1/reconciliation/proposals`). Est payable un décompte de la société **déposé** (`filed`, `reopened` ou `superseded`), dont le montant à payer est **confirmé** (`PUT /vat-returns/{id}/payment`) et non nul, et dont le paiement n'est pas encore rapproché ; la référence RF est **facultative** (un remboursement n'en porte pas). Au plus 200 décomptes, les plus récents, sont lus par requête. La candidate porte `candidateType: "vat_liability"`, les champs de facture et de règle à `null`, et un objet `vatLiability` (omis pour les autres types) :

```json
{ "target": { "kind": "vat_return", "id": 12 },
  "direction": "payment",
  "rfReference": "RF18539007547034",
  "amountDue": "1234.55",
  "amountGap": null,
  "referenceMatched": true,
  "vatReturn": { "year": 2026, "period": 3, "periodicity": "quarterly", "kind": "initial",
                 "revision": 1, "status": "filed", "periodStart": "2026-07-01",
                 "periodEnd": "2026-09-30", "settlementPending": false } }
```

`direction` est `payment` (montant dû, positif) ou `refund` (remboursement, négatif) ; les montants sont des chaînes au centime ; `vatReturn.settlementPending` (champ additif) vaut `true` si **cette version** attend sa comptabilisation et peut la recevoir (`POST /vat-returns/{id}/settlement`) : déposée (`filed`, ni rouverte ni remplacée), de méthode effective (la TDFN et le forfait sont refusés `VAT_SETTLEMENT_METHOD_NOT_SERVED`), sans écriture de décompte en vigueur ; `false` sinon — comptabilisée, rouverte, remplacée, ou de méthode non servie. Le décompte reste proposé dans tous les cas, sans refus ; l'écran n'avertit que si `true` ; `amountGap` = `|montant| − |amountDue|`, `null` si les deux égalent. **La note** : le sens est une certitude (un dû ne se propose que pour un débit, un remboursement que pour un crédit ; un montant nul ne reçoit rien) ; la référence RF stockée est cherchée dans la référence structurée, l'identifiant de bout en bout, l'identifiant de transaction et le texte libre de la transaction (groupes de quatre admis, jamais en fragment d'une suite plus longue, jamais par préfixe) — `referenceScore` 1 ou 0, poids **0,60** ; le montant égal, `amountScore` 1 ou 0, poids **0,40** ; `contactScore` vaut toujours 0. Référence et montant : 1,00 ; référence seule (montant différent) : 0,60 ; montant seul : 0,40. À score égal, le décompte le plus ancien d'abord (fin de période, révision, identifiant). Une candidate `vat_liability` se classe comme une facture : elle passe devant la règle d'affectation, et l'ordre de `candidates` est désormais **(rang, score décroissant)** — une `vat_liability` à 1,00 passe devant une facture fournisseur au seul montant (0,50), une `vat_liability` à 0,40 derrière. Une transaction en devise ou de montant nul n'en reçoit aucune, ni une transaction dont la proposition porte l'avis `notice` d'un lot de paiement du compte (§ « Le lot de paiement du compte » : la proposition reste alors sans aucune candidate) ; un compte de prestataire n'a pas de propositions du tout (`409 BANK_ACCOUNT_IS_PROVIDER`).

**L'acceptation** (`POST /api/v1/reconciliation/accept`) : `{ "type": "vat_liability", "bankTransactionId": 41, "target": { "kind": "vat_return", "id": 12 } }`. Une valeur de `target.kind` inconnue est un corps invalide (`400 VALIDATION_ERROR` du lot, comme un `type` inconnu) ; `target.id ≤ 0` aussi. Kesh passe une écriture au journal Banque, à la date de valeur (à défaut de comptabilisation), **au montant de la transaction** : un débit crédite la banque et débite le compte de rôle *Décompte TVA* (la dette diminue), un crédit l'inverse ; aucune ligne codée TVA (l'écriture n'est ni refusée par le gel d'une période déposée, ni comptée). Le libellé est dans la langue comptable (« Paiement TVA 01.07.2026 – 30.09.2026 », « Remboursement TVA … »). Le décompte reçoit `paymentEntryId` (`GET /vat-returns/{id}`) et sa `version` augmente ; tant qu'il est payé, sa référence et son montant ne se changent plus (`409 VAT_RETURN_PAID`) et sa comptabilisation ne s'annule plus (`409 VAT_SETTLEMENT_PAID`). Un décompte n'a qu'**un** paiement accepté : un complément passe par un rapprochement ordinaire (manuel, ventilé, règle) contre le compte de décompte. L'élément d'`accepted[]` porte `invoiceId: 0`, `supplierInvoiceId: null` et un objet additif `vatLiability: { target, direction, amountGap, referenceMatched }` — un montant différent est accepté quand la note l'aurait proposé, et l'écart est signalé.

**Les refus, chacun dans `failed[]` en `200`, dans cet ordre** (§ *Pattern batch*) : transaction introuvable (`BANK_TRANSACTION_NOT_FOUND`), déjà rapprochée (`RECONCILIATION_ALREADY_RECONCILED`), en devise (`RECONCILIATION_CURRENCY_MISMATCH`) ; compte bancaire sans compte du grand livre actif (`BANK_ACCOUNT_NOT_CONFIGURED`, `BANK_ACCOUNT_NOT_FOUND`) ; le décompte — introuvable ou d'une autre société (`VAT_RETURN_NOT_FOUND`, `details: null`), brouillon (`VAT_RETURN_NOT_FILED`), montant non confirmé (`VAT_PAYMENT_NOT_CONFIRMED`), montant confirmé nul (`VAT_RETURN_NOTHING_DUE`), déjà payé (`VAT_RETURN_PAID`, `details { vatReturnId, paymentEntryId }`) ; le sens (`RECONCILIATION_TRANSACTION_NOT_DEBIT` / `…_NOT_CREDIT`) ; la note recalculée au moment de l'acceptation est nulle — la référence ou le montant ont changé depuis la proposition (`VAT_LIABILITY_NO_LONGER_MATCHES`, `details { target, rfReference, amountDue }`) ; aucun compte de rôle *Décompte TVA* utilisable (`VAT_SETTLEMENT_ACCOUNT_MISSING`), ou ce compte est celui de la banque (`VALIDATION_ERROR`, `counterparty_equals_bank_ledger`) ; aucun exercice ouvert à la date (`RECONCILIATION_FISCAL_YEAR_CLOSED`) ; puis les refus de l'écriture, ceux d'une règle d'affectation (`PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN`, gel d'une période déposée, devise). Audit, sous l'acteur de la requête (clé d'API comprise) : `vat_return.paid` (`details` en `snake_case` : `bank_transaction_id`, `bank_account_id`, `payment_entry_id`, `direction`, `transaction_amount`, `amount_due`, `amount_gap`, `rf_reference`, `reference_matched`, `score`), `reconciliation.accepted` (`type: "vat_liability"`, `target { kind, id }`) et le `journal_entry.created` de l'écriture.

**L'annulation** (`POST /api/v1/reconciliation/transactions/{id}/cancel`) : le genre est `kind: "vat_liability"` ; l'écriture de paiement est contre-passée comme une écriture rapprochée seule, et le paiement est retiré du décompte (`paymentEntryId` revient à `null`, `version` augmente). La vue (`GET …/transactions/{id}`) et la réponse portent un objet additif `vatLiability: { target, direction, vatReturn: { year, period, periodicity, kind, revision } }` (`null` hors de ce genre) ; l'audit écrit `vat_return.payment_cancelled` (`bank_transaction_id`, `payment_entry_id`, `reversal_journal_entry_id`) et `reconciliation.cancelled` porte la clé additive `vatLiabilityTarget { kind, id }` (`null` pour les autres genres). Les refus de l'annulation sont ceux d'une écriture rapprochée seule ; refusée, elle n'écrit rien et le paiement reste posé.

**Les acomptes** *(depuis la v0.32.0)* : un acompte non payé de la société (§ « Les acomptes du décompte annuel ») est une cible payable de même forme, `target: { "kind": "vat_instalment", "id" }` — montant toujours positif, donc proposé contre un **débit** seulement, référence RF facultative (la note ne se fait alors que par le montant). Décomptes et acomptes payables se lisent ensemble, au plus 200 par sorte, fusionnés par date décroissante (fin de période d'un décompte, échéance d'un acompte) et bornés à 200 ; à score égal, l'acompte se départage à son échéance (révision 0). L'objet `vatLiability` d'une candidate, de la vue et de la réponse de l'annulation gagne le champ frère `vatInstalment: { year, sequence, dueDate }`, `null` pour un décompte ; `vatReturn` y est `null` pour un acompte. Le libellé de l'écriture est « Acompte TVA 2027 n° 1 » dans la langue comptable ; l'écriture va de la banque au compte de rôle *Décompte TVA*, comme pour un décompte. Refus propres, dans `failed[]` : `VAT_INSTALMENT_NOT_FOUND` (introuvable ou d'une autre société, `details: null`) et `VAT_INSTALMENT_PAID` (déjà payé, `details { vatInstalmentId, paymentEntryId }`). Audit : `vat_instalment.paid` et `vat_instalment.payment_cancelled`, `details` de la forme de `vat_return.paid` et `.payment_cancelled`. Un acompte payé ne se supprime plus et seule sa note se modifie, jusqu'à l'annulation du rapprochement.

**Générique** : la cible porte un `kind` (`vat_return`, `vat_instalment` depuis la v0.32.0) sans route ni type neuf ; ⚠️ un client qui énumérait `vatLiability.target.kind` rencontre la valeur neuve `vat_instalment`. ⚠️ **Valeurs neuves** de listes jusque-là fermées : `candidateType`, `type` d'acceptation et `kind` d'annulation — un client qui les énumérait exhaustivement rencontrera `vat_liability`.

### Rapprocher un compte PayPal — revue et acceptation

*(depuis la v0.20.0)* Le relevé d'un compte PayPal, importé par `POST /api/v1/paypal-imports` (§ *Le compte PayPal et l'import de son relevé*, plus bas), ne se rapproche pas par `GET /reconciliation/proposals` et `POST /reconciliation/accept` (§ ci-dessus) — le serveur les refuse pour ce compte *(depuis la v0.24.0)*, § *Compte de prestataire* ci-dessus —, mais par deux routes propres : une **revue** en lecture, puis une **acceptation** des propositions choisies. Rien ne s'écrit à la lecture ; tout rattachement est une proposition que le client accepte. L'écran *Mensuel* → *PayPal* les appelle. Les codes d'erreur sont génériques (`PROVIDER_*`) : les comptes Wise et Stripe reprennent la même forme.

**`GET /api/v1/paypal/review?account=<libellé>&fiscalYearId=<id>`** — lecture, rôle Comptable, clés d'API admises (`read` suffit), une transaction de lecture. Elle porte sur les transactions **en attente** des comptes bancaires du compte PayPal `account` (libellé comparé sans casse ni accents) dont la date tombe dans l'exercice. Refus : `404 PROVIDER_ACCOUNT_NOT_FOUND` (`details.account`), `404 FISCAL_YEAR_NOT_FOUND`. Réponse `200` : `{ "account", "fiscalYearId", "proposals": [...], "gaps": [...], "toReview": [...], "counts": {…} }`, montants en chaînes décimales ; listes triées par date puis identifiant. Une transaction se montre sous la forme `{ "id", "bankAccountId", "date", "amount", "currency", "providerType", "name", "transactionId", "counterpartyEmail" }` (`counterpartyEmail` : l'e-mail de la contrepartie lu dans le CSV, `null` sans e-mail) (`date` : date de valeur, à défaut de comptabilisation) et une écriture sous la forme `{ "journalEntryId", "entryNumber", "entryDate", "description", "ids" }` (`ids` : identifiants lus dans le libellé). Chaque proposition porte ses champs (ci-dessous, `type` compris), `transaction` (la débitée d'une conversion), `otherTransaction` (l'autre moitié d'une conversion) et `entry` (l'écriture d'un rattachement) ; chaque écart et chaque ligne « à examiner » porte `code` (le genre ou le motif), `transaction` (absente d'une vente sans encaissement), `entries` et `details`.

- `proposals[]`, selon `type` :
  - `link_entry` (`bankTransactionId`, `journalEntryId`) — un encaissement (`Website Payment`, `Express Checkout Payment`, … : montant positif) que **une seule** écriture de vente de l'exercice désigne : écriture non contre-passée, au **débit** du compte du plan du même compte bancaire, dont le libellé porte `TXN <id>` ou `transaction <id>` (identifiant PayPal, 10 à 20 lettres et chiffres, sans casse), mouvement en devise égal au brut, non encore rattachée ; aucune écriture n'est passée, la transaction est rattachée à celle-là ;
  - `fee` (`bankTransactionId`, `feeAccountId`) — les frais d'une ligne (identifiant `<id>:FEE`), négatifs ou positifs (remboursement) ;
  - `rule` (`bankTransactionId`, `ruleId`, `counterpartyAccountId`) — la première règle active qui reconnaît la transaction (critère et filtres, ci-dessous)  ; la contrepartie `counterpartyAccountId` de la règle est un compte en **CHF ou dans la devise de la transaction**, jugée à l'acceptation (`COUNTERPARTY_CURRENCY_MISMATCH`, un refus par proposition) ;
  - `conversion` (`debitTransactionId`, `creditTransactionId`) — les deux côtés d'une conversion de devises du même compte PayPal, de signes opposés, de devises différentes, appariés par leur `Reference Txn ID` ;
  - `withdrawal` (`bankTransactionId`, `counterpartyAccountId` — le compte du plan du compte bancaire principal de la société, ou `null` : à choisir) — un retrait, depuis un solde **CHF** seulement.
- `sameAmountReceived[]` *(depuis la v0.28.0, champ additif de la réponse ; liste vide quand rien ; la règle commune des revues PayPal, Stripe et Wise)* — une entrée par proposition qui **débite un compte bancaire de Kesh** (`rule` dont la contrepartie est un compte bancaire, `withdrawal` à contrepartie préremplie ; pour Stripe, le `payout`), quand une réception de montant identique est déjà comptabilisée sur **un autre compte bancaire** lié au même compte du plan, à **cinq jours au plus** (date comptable), rapprochée d'une écriture qui ne sert qu'à elle et qui n'est ni contre-passée ni elle-même une contre-passation. Forme : `{ proposedTransactionId, bankTransactionId, journalEntryId, entryNumber, bookingDate, bankAccountId, bankAccountLabel, amount }` (`amount` en chaîne à deux décimales, dans la devise de la proposition ; `bookingDate` en date ISO) ; une seule réception par proposition, la plus proche. **Information, non un refus** : l'acceptation n'en tient aucun compte et n'a aucun code d'erreur neuf. Pour la même entrée d'argent, annuler le rapprochement de la réception (`POST /reconciliation/transactions/{id}/cancel`), accepter, puis rattacher la réception à l'écriture du prestataire (`…/link-entry`).
- `gaps[]`, selon `code` : `receipt_without_sale` (encaissement qu'aucune écriture ne désigne), `sale_without_receipt` (écriture de vente dont aucun identifiant n'est celui d'une transaction, en attente ou rapprochée, des comptes bancaires liés au même compte du plan : écriture, numéro, date, identifiant, montant, devise), `amount_or_currency_mismatch` (l'écriture dans `entries` ; `details` : `expectedAmount`, `expectedCurrency`, `foundAmount`, `foundCurrency`, et `alreadyLinked` pour une écriture déjà rattachée — autre compte du plan, autre mouvement, ou écriture déjà rattachée).
- `toReview[]`, selon `code` : `ambiguous_sale` (plusieurs écritures portent l'identifiant), `fee_account_missing` (compte de frais non réglé), `conversion_unpaired`, `withdrawal_foreign_currency` (retrait d'un compte PayPal dont le compte du plan est en devise : jamais proposé, écriture à la main), `no_rule`, `already_posted` (`details: { journalEntryId }`, la première écriture, dans l'ordre de la date la plus proche puis de la plus ancienne, qui nomme la transaction — à défaut, la première du repli prudent ci-dessous — ; transaction **déjà comptabilisée** : une écriture non contre-passée, hors règlement, porte sur le compte du plan du solde un mouvement égal à son montant, est rapprochée d'une transaction d'**un autre compte bancaire** de sens contraire, l'autre côté d'un virement, quels que soient ses autres liens, **et nomme la transaction** — son libellé porte l'identifiant de la transaction (`TXN <id>`, celui qu'écrit l'acceptation ; sous cette forme, les frais, `<id>:FEE`, ne sont pas nommés), ou, pour l'autre moitié d'une conversion en une écriture, l'écriture est rapprochée de sa paire, ou encore, par prudence et à défaut d'une écriture qui la nomme, son libellé ne porte **aucun** identifiant et aucune transaction de ce compte bancaire ne lui est rapprochée (écriture saisie à la main, rattachée des deux côtés puis détachée côté prestataire : elle vaut pour toute transaction de ce montant de ce compte bancaire) ; **ou bien** *(depuis la v0.30.0, #2302)* l'écriture, sans être rapprochée de l'autre côté, porte `TXN <id>` au libellé et n'est rapprochée d'**aucune** transaction de ce compte bancaire — une vente, un retrait ou des frais passés à la main, pas encore rattachés ; pour des frais, `<id>` est celui du paiement, et le mouvement, signe compris, les en distingue ; une telle écriture passe après une écriture de l'autre côté qui nomme la transaction, et avant le repli prudent ; deux transactions du même montant sur le même solde ne se confondent pas : seule celle qu'une écriture à identifiant nomme est `already_posted`, l'autre reste proposée (hors le repli prudent ci-dessus) ; typiquement, une vente passée à la main qu'une règle écrirait de nouveau, ou le côté PayPal d'un retrait, ou d'une règle vers une autre banque ou une carte, détaché par `…/cancel` alors que l'autre côté restait rattaché. Elle remplace, **avant tout autre motif**, la proposition `fee`, `rule`, `conversion` ou `withdrawal` — ou le motif `fee_account_missing`, `conversion_unpaired`, `withdrawal_foreign_currency` ou `no_rule` — qu'aurait reçu la transaction ; jamais `link_entry`, qui n'écrit pas ; plus étroite que les écritures « déjà rapprochées ailleurs » de `GET …/entry-candidates`, par la condition du nom ; la transaction se rattache à cette écriture par `…/link-entry`, **sans** nouvelle écriture — refusé si une autre transaction du solde y a été rattachée par erreur : annuler d'abord ce rattachement par `…/cancel`, qui ne retire que son lien). Toute autre ligne à examiner se traite à la main — écriture, puis rattachement (`…/link-entry`, § *Rattacher une transaction à une écriture déjà passée*, qui admet la devise du compte).

**`POST /api/v1/paypal/accept`** — écriture, rôle Comptable, clés `read-write` (une clé `read` : `403`) ; la clé est nommée au journal d'audit (`provider.proposal_accepted`, une trace par proposition acceptée). Corps : `{ "account": "<libellé>", "proposals": [ { "type": …, … } ] }`, propositions des formes ci-dessus (`withdrawal` exige `counterpartyAccountId`). *Pattern batch* : `400 VALIDATION_ERROR` seulement pour un corps mal formé, vide, de plus de **500** propositions, ou qui porte deux fois la même transaction — les deux transactions d'une conversion comptent ; tout le reste est un refus **par proposition**, HTTP `200` : `{ "accepted": [{ "type", "bankTransactionIds", "journalEntryIds" }], "failed": [{ "bankTransactionId", "errorCode", "details" }] }` (`bankTransactionId` : la transaction **débitée** d'une conversion). Chaque proposition est **rejugée** sous le verrou de ses comptes et des comptes bancaires de ses contreparties (la banque d'un retrait) : une transaction qui n'est plus en attente, une écriture rattachée entre-temps, une règle qui ne correspond plus, des paramètres du compte changés → `PROVIDER_PROPOSAL_STALE` (relire la revue) ; une proposition qui écrit (`fee`, `rule`, `conversion`, `withdrawal`) pour une transaction **déjà comptabilisée** (la règle de `already_posted`, rejugée sous les verrous, pour chaque transaction d'une conversion) → `PROVIDER_TRANSACTION_ALREADY_POSTED` (`details: { journalEntryId }`), rien n'est écrit ; puis les refus d'écriture sous leur code (`RATE_UNAVAILABLE` — `details: { currency, month }`, cours mensuel retenu absent —, `FX_ACCOUNT_INVALID` — compte de conversion de la société absent —, `FX_RATE_INVALID` — `details: { currency, message }`, le `message` étant un **texte constant** (« le cours de change ne peut pas se calculer, détail au journal du serveur »), jamais un détail interne —, `RECONCILIATION_FISCAL_YEAR_CLOSED` — aucun exercice ouvert ne couvre la date, `details: { entryDate }` —, `LATER_FISCAL_YEAR_CLOSED` — un exercice postérieur est clôturé, `details: { fiscalYearId, fiscalYearName }` —, `PERIOD_LOCKED`, `BANK_ACCOUNT_CLOSED`, `OPTIMISTIC_LOCK_CONFLICT`, `RECONCILIATION_ALREADY_RECONCILED`, `RECONCILIATION_TRANSACTION_NOT_PENDING`, `BANK_TRANSACTION_NOT_FOUND`, `ACCOUNT_NOT_FOUND`, `BANK_ACCOUNT_NOT_CONFIGURED`, `COUNTERPARTY_CURRENCY_MISMATCH` — la contrepartie d'une règle est tenue dans une devise qui n'est ni le CHF ni celle de la transaction, `details: { accountId, accountCurrency, transactionCurrency }` —, `ACCOUNT_IN_FOREIGN_CURRENCY` (compte de frais ou de contrepartie en devise là où le CHF est exigé), les refus du rattachement — `RECONCILIATION_ENTRY_NOT_LINKABLE`, `NOT_FOUND` —, les refus du contrôle des lignes en devise — dont `FX_LINE_ROUNDS_TO_ZERO`, `details: { line }` : le montant de la transaction s'arrondit à 0 en devise principale *(depuis le correctif du contrôle des lignes en devise, prochaine release planifiée ; auparavant `DATABASE_ERROR`)* — et, pour une conversion refusée, `VALIDATION_ERROR` avec `details: { reason: "conversion_refused", message }`, le `message` étant un texte constant). Un interblocage est rejoué par le serveur, jamais montré dans `failed[]`. Un compte bancaire du lot change pendant l'acceptation : le serveur rejoue tout le lot, trois fois au plus, puis rend un `409 OPTIMISTIC_LOCK_CONFLICT` **global** *(depuis la prochaine release planifiée)*, sans rien écrire : relisez la revue et renvoyez.

Les écritures vont au journal Banque, à la date de la transaction (sans code TVA, sauf la ligne de contrepartie d'un `fee` ou d'une `rule` *depuis la v0.27.0* : § *Le code TVA de la contrepartie à l'acceptation*), la ligne du compte PayPal **en devise** au cours mensuel retenu (§ *Cours de change*) : `fee`, `rule` et `withdrawal` en deux lignes, compte PayPal et contrepartie ; `conversion` en **une** écriture au CHF réel quand un côté est en CHF (cours `manual` déduit des deux montants ; les deux transactions la pointent), en **deux** écritures au même CHF par le compte de conversion de la société (`fxTransitAccountId`) entre deux devises étrangères. Une transaction rapprochée se dé-rapproche par `POST /reconciliation/transactions/{id}/cancel` : pour une conversion à une écriture, annuler un côté ne retire que son lien, annuler le second contre-passe l'écriture ; pour une conversion à deux écritures, annuler chacune de ses deux transactions (le compte de conversion n'est pas soldé entre les deux).

**Les filtres des règles** *(depuis la v0.20.0)*. `POST /reconciliation/rules` et `PATCH /reconciliation/rules/{id}` prennent trois champs facultatifs, rendus par la lecture : `providerType` (type de la transaction chez le prestataire, exact, sans casse, rogné, 1 à 64 caractères), `counterpartyEmail` (stocké normalisé : blancs retirés, minuscules ; un `@`, un caractère au moins de chaque côté) et `direction` (`"credit"` ou `"debit"`). `null` : pas de filtre ; au `PATCH`, **absent = inchangé, `null` = retiré**. Une forme refusée rend `400 VALIDATION_ERROR`. `matchType` et `matchValue` restent obligatoires : une règle s'applique à une transaction qui satisfait le critère **et** chaque filtre posé. ⚠️ **Limite** : deux règles actives de même critère sont refusées (`409 RECONCILIATION_RULE_DUPLICATE`) **quels que soient leurs filtres**.

**Le script des boutiques.** Les ventes ne viennent pas de PayPal : chaque boutique passe son écriture par `POST /api/v1/journal-entries`, au **débit** du compte du plan du compte PayPal de la devise (ligne en devise : `debit`/`credit` en CHF et `foreign { amount, … }` en devise, § *Écritures en devise*), avec `TXN <identifiant PayPal>` dans le libellé. Exemple, clé `read-write`, identifiants fictifs :

```sh
KEY=kesh_pat_…   # clé read-write
# 1. Importer le relevé (multipart)
curl -s -H "Authorization: Bearer $KEY" \
  -F "file=@paypal-2025.csv" -F "account=PayPal www" \
  https://kesh.example.ch/api/v1/paypal-imports
# 2. Lire la revue de l'exercice 7
curl -s -H "Authorization: Bearer $KEY" \
  "https://kesh.example.ch/api/v1/paypal/review?account=PayPal%20www&fiscalYearId=7"
# 3. Accepter deux propositions
curl -s -H "Authorization: Bearer $KEY" -H "Content-Type: application/json" \
  -d '{"account":"PayPal www","proposals":[
        {"type":"link_entry","bankTransactionId":512,"journalEntryId":88},
        {"type":"fee","bankTransactionId":513,"feeAccountId":64}]}' \
  https://kesh.example.ch/api/v1/paypal/accept
```

### Factures fournisseur pour un débit

*(Depuis la v0.14.0, [#686](https://github.com/guycorbaz/kesh/issues/686).)* **Proposition** — dans `GET /api/v1/reconciliation/proposals`, une transaction de **débit** en CHF reçoit des candidates `candidateType = "supplier_invoice"`, jamais une facture client ; un crédit ne reçoit jamais de facture fournisseur, et un montant nul aucune facture. Une candidate fournisseur porte `supplierInvoiceId`, `invoiceNumber` (le numéro de la facture chez le fournisseur, nullable), `invoiceAmount` (son **total** TTC, au centime), `invoiceDate`, `contactName` (le fournisseur) ; `invoiceId` et `invoiceTotalTtc` y sont `null`. Champs additifs : `supplierInvoiceId` et `contactName` figurent sur **toutes** les candidates (`contactName` = le client d'une facture client, `null` pour une règle), et chaque proposition porte `notice` (`null` sauf le cas ci-dessous). Une facture fournisseur est candidate si elle est **validée** (`open`), de **total exactement égal** à la valeur absolue du débit (le règlement fournisseur est toujours du total ; un total à plus de deux décimales n'est jamais proposé, [#687](https://github.com/guycorbaz/kesh/issues/687) — *depuis la v0.17.0*, cela ne se produit plus que pour une facture enregistrée avant, une ligne sous le centime étant refusée à la création), **hors de tout lot de paiement `generated`**, datée au plus **7 jours après** le paiement et d'exigibilité — la plus tardive de sa date et de son échéance — au plus **365 jours avant** ; la date de saisie ne compte pas. Elle est notée comme une facture client, sauf la référence : `referenceScore = 1` si la référence du paiement est **égale** à sa référence de paiement (`paymentReference`) ou à son numéro, blancs retirés et casse ignorée, sur six caractères alphanumériques au moins — jamais par inclusion ni préfixe. La priorité est celle des factures client (rang des factures à indice, puis la règle) ; à score égal, l'ordre d'imputation.

*(Depuis la v0.17.5, une candidate de facture fournisseur, un avis `notice` et la vue d'une transaction rapprochée portent aussi `internalNumber` ; `invoiceNumber` et `supplierInvoiceNumber` restent le numéro du fournisseur, le seul que compare la réconciliation.)*

**Le lot de paiement du compte** — si une facture fournisseur **validée** (`open`) du montant **exact** est engagée dans un lot `generated` **dont le compte bancaire est celui de la transaction**, la proposition n'a **aucune** candidate, ni facture ni règle, et porte `notice = { code: "supplier_invoice_in_payment_batch", supplierInvoiceId, supplierInvoiceNumber, paymentBatchId }` (`notice` a un second code, `invoice_designated_by_reference`, ci-dessous : distinguer selon `code`). Ce débit est peut-être le paiement du lot : régler une autre facture du même montant (la mensualité suivante) compterait la dépense deux fois. Si c'est le cas, annuler le lot — un lot téléchargé ou inconnu s'annule par `POST /payment-batches/{id}/cancel-declared`, motif `debit_on_statement`, par un administrateur en session ; ne pas le confirmer pour ce débit (le paiement confirmé resterait sans transaction, ci-dessous).

**Déjà comptabilisée** *(depuis la v0.17.6, [#828](https://github.com/guycorbaz/kesh/issues/828))* — chaque proposition porte le champ additif `alreadyBooked` : `null` quand la transaction n'a rien à quoi se rattacher (devise autre que CHF, montant nul), que le compte bancaire n'est relié à aucun compte du grand livre, ou qu'il est **clos** (les deux routes ci-dessous le refusent en `409 BANK_ACCOUNT_CLOSED`) ; sinon `{ settlementCount, entryCount, matchedElsewhereCount, providerPostedCount }`, zéros compris (`providerPostedCount` *depuis la v0.24.0*, champ additif). `settlementCount` et `entryCount` **égalent les longueurs** des listes que rendent `GET /api/v1/reconciliation/transactions/{id}/link-candidates` et `…/entry-candidates` pour la même transaction, lues au même instant (mêmes conditions, même tolérance de 5 centimes pour un règlement client) : un nombre positif garantit une liste non vide. `matchedElsewhereCount` compte, parmi les écritures que compte `entryCount`, celles qui sont **déjà rapprochées** — forcément d'une transaction **de sens contraire** (de montant opposé) d'un **autre** compte bancaire, le seul lien qu'admet une candidate (§ « Rattacher une transaction à une écriture déjà passée ») : l'écriture d'un virement entre deux comptes propres, dont la transaction est le second côté probable. *Depuis la v0.17.6 (#972)*, c'est donc une **partie** d'`entryCount` (`matchedElsewhereCount ≤ entryCount`) ; avant la v0.17.6, ces écritures n'étaient pas candidates. Le compte du grand livre auquel l'autre compte bancaire est relié aujourd'hui n'y entre pas. Chaque nombre vaut **au plus 50** ; aucun ne regarde de date. `providerPostedCount` *(depuis la v0.24.0, #1596)* compte, parmi les écritures que compte `matchedElsewhereCount` (`providerPostedCount ≤ matchedElsewhereCount`), celles dont la transaction rapprochée est sur un **compte de prestataire** (PayPal, Wise, Stripe) : l'écriture d'un versement (un retrait PayPal, un virement Wise, un versement Stripe) passée par la revue de son prestataire, dont la transaction est la **réception** probable. Les trois premiers nombres sont une **indication** : l'écran en tire un avertissement et une demande de confirmation, et le serveur n'en refuse rien. `providerPostedCount`, lui, annonce un **refus** : il est positif **si et seulement si** `POST /reconciliation/manual` et `/split` refusent la transaction en `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (`details: { bankTransactionId, journalEntryId }` — `journalEntryId` est l'écriture du versement, la première par la date la plus proche de celle de la transaction, puis par identifiant) et que `POST /reconciliation/accept` la refuse dans `failed[]` sous le même code (`details: { journalEntryId }`), **quel que soit le type** de la proposition (`invoice`, `supplier_invoice`, `split`, `rule`, groupes compris) ; rien n'est écrit. ⚠️ **Changement de contrat** : ces requêtes réussissaient jusqu'ici. Le refus est jugé sous le verrou du compte, sur la transaction relue ; dans un lot, il précède les refus propres à chaque type (facture introuvable, règle qui ne reconnaît plus, version…) : une proposition sur une telle transaction qui aurait été refusée pour une autre raison sort sous ce code, le remède étant le même. Ce remède est le **rattachement** : l'écriture du versement figure dans `GET …/entry-candidates` de la transaction, et `POST …/link-entry` l'accepte (§ « Rattacher une transaction à une écriture déjà passée ») ; le rejet (`POST /reconciliation/reject`) et le rattachement à un règlement (`…/link`), qui n'écrivent rien, restent ouverts. Une écriture rapprochée de l'autre côté d'un virement entre deux comptes **ordinaires** ne fait pas refuser : seule la confirmation de l'écran la garde. **Limites** — ne sont **pas** refusées, et peuvent donc encore s'écrire une seconde fois : une réception d'un **montant différent** de l'écriture du versement (frais prélevés à la réception, arrondi), ou arrivée sur un **autre compte du grand livre** que celui que débite l'écriture ; une écriture du versement déjà rapprochée de ses deux côtés (la réception rattachée par erreur à une autre transaction) ou contre-passée ; l'ordre inverse — une écriture passée sur la réception **avant** l'acceptation du versement, que la revue du prestataire ne voit pas ; une acceptation concurrente (le verrou du compte n'est rendu qu'avant le commit pour Stripe, et l'acceptation d'un retrait PayPal ou d'un virement Wise ne prend pas le verrou du compte de la banque). À l'inverse, une recette sans rapport, du **montant exact** d'un versement dont la réception n'est pas rattachée, est refusée (aucune date n'est regardée) : passer son écriture au journal (`POST /journal-entries`), puis la rattacher par `…/link-entry`, qui accepte une écriture non rapprochée. La route calcule le champ par **deux lectures de plus par page**, quel que soit le nombre de transactions, sur les mêmes textes SQL que les requêtes des deux listes ; l'égalité des nombres est testée.

**La règle masquée** — pour un débit, la règle d'affectation n'est pas proposée quand une facture fournisseur candidate atteint `0.5` (toujours le cas : son montant est exact), ni quand une facture fournisseur **validée** (`open` ; un brouillon ne masque rien, *depuis la v0.17.0*) de total à `0,05` près du débit, non candidate (hors fenêtre, ou dans le lot d'un autre compte), porte un indice — `referenceScore > 0` ou `contactScore > 0` —, ni quand 200 factures ou plus sont à `0,05` près (par prudence).

**La facture désignée par la référence QR** *(neuf, [#2092](https://github.com/guycorbaz/kesh/issues/2092))* — pour un **crédit** en CHF, hors carte de crédit, la règle d'affectation n'est pas proposée quand la référence QR du paiement désigne une facture client de la société, **quels que soient** le montant, la date et l'état de la facture. La référence se lit dans `reference`, à défaut `endToEndId`, à défaut `transactionId`, blancs retirés ; elle désigne d'abord une facture émise hors de Kesh dont l'original porte cette référence, puis la facture dont Kesh a construit la référence. S'il ne reste **aucune** candidate, la proposition porte `notice = { code: "invoice_designated_by_reference", invoiceId, invoiceNumber, invoiceState }`, qu'une règle ait été écartée ou non : `invoiceNumber` vaut `null` pour un brouillon jamais validé, `invoiceState` vaut `open`, `paid`, `draft` ou `cancelled`. Une **autre** facture candidate reste proposée, sans `notice`. Une référence qui n'est pas une référence QR, ou qui ne désigne aucune facture de la société, ne change rien.

**Acceptation** — `{ "type": "supplier_invoice", "bankTransactionId": …, "supplierInvoiceId": … }`. Kesh passe le **paiement de la fiche** (`POST /supplier-invoices/{id}/pay`, virement), depuis **le compte bancaire de l'import** : écriture `D créanciers / C banque` du total, datée de la date de paiement de la transaction (valeur, à défaut comptabilisation), journal Banque ; la facture passe `paid` à cette date et est lettrée avec son achat ; la transaction passe `reconciled` sur cette écriture. Audits : `reconciliation.accepted` (`details.type = "supplier_invoice"`, `supplier_invoice_id`, `journal_entry_id`, `purchase_journal_entry_id`, `paid_amount` — le total —, `transaction_amount` — tel quel, négatif —, `score`, `batch_size`) et `supplier_invoice.paid` ; la **clé d'API** figure dans les deux, dans `lettering.created` (`documentType = "supplierInvoice"`) et, *depuis la v0.17.7*, dans `journal_entry.created` de l'écriture de règlement (*depuis la v0.28.0*, un paiement fait par une clé depuis la fiche ou par un lot la porte aussi). Refus **par proposition**, dans `failed[]` en `200` :

| `errorCode` | Cause | `details` |
|---|---|---|
| `RECONCILIATION_TRANSACTION_NOT_DEBIT` *(neuf)* | crédit ou montant nul, avant toute lecture de la facture | `reason` = `credit_transaction` ou `zero_amount_transaction`, `transactionAmount` |
| `SUPPLIER_INVOICE_NOT_FOUND` | facture absente ou d'une autre company (indiscernables) | `supplierInvoiceId` |
| `RECONCILIATION_INVOICE_NOT_ELIGIBLE` | facture non validée (brouillon, payée, annulée) ; engagée dans un lot `generated` (tout compte) ; date hors fenêtre ; changée pendant l'acceptation | `reason` = `supplier_invoice_not_open`, `supplier_invoice_in_payment_batch` (+ `paymentBatchId`), `payment_date_before_invoice_date` (+ `tolerance_days` = 7), `payment_date_outside_window` (+ `window_days` = 365), `race_during_update` |
| `RECONCILIATION_SUPPLIER_PAYMENT_HOLD` *(neuf)* | une **autre** facture validée du même montant est dans un lot `generated` de ce compte — un appel direct, ou une page chargée avant la création du lot | `reason = "other_invoice_in_payment_batch"`, `supplierInvoiceId` (celle du lot), `paymentBatchId` |
| `RECONCILIATION_AMOUNT_MISMATCH` *(neuf)* | valeur absolue du débit ≠ total | `amountDue` (le total tel que stocké, **à quatre décimales** — `"10.0000"` —, à comparer en décimal et non en chaîne à `invoiceAmount`), `transactionAmount` (tel quel, au centime) |
| `BANK_ACCOUNT_NOT_CONFIGURED` | compte bancaire sans compte au grand livre | `bankAccountId` |
| `CONFIGURATION_REQUIRED` *(depuis la v0.32.0)* | facture en contre-prestations reçues : le compte d'impôt préalable (ou la TVA due d'une acquisition) des réglages est absent, archivé ou non imputable | `role` (`VatRecoverable`, `VatPayable`), `context = "vat_transfer"` |
| `DESIGNATED_ACCOUNT_WRONG_TYPE` *(depuis la v0.32.0)* | ce compte de TVA n'a plus le type ou le rôle de son réglage | `rejected[]` |
| `VAT_DEFERRED_BALANCE_INCONSISTENT` *(depuis la v0.32.0)* | le différé de TVA de la facture ne se solde pas | `supplierInvoiceId`, `vatCodeId`, `vatCode`, `taxRemaining`, `baseRemaining`, `reason` |
| `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` | le compte bancaire est lié au compte **créanciers** de la facture ; *depuis la v0.32.0*, pour une facture en contre-prestations reçues, le compte de TVA désigné qui recevrait le transfert (impôt préalable ; TVA due d'une acquisition) est le compte créanciers | `claim = "payable"`, `role = "counterparty"`, `bankAccountId` ; `role = "vat_recoverable"` ou `"vat_payable"`, **sans** `bankAccountId` |
| `INACTIVE_OR_INVALID_ACCOUNTS` | le compte créanciers de l'achat, ou le compte de la banque, désactivé depuis | — |
| `VAT_TRANSITION_POSTED_FOR_PIECE` *(depuis la v0.32.0)* | la date de valeur précède la dernière transition TVA vivante de la facture | `pieceKind`, `pieceId`, `pieceLabel`, `journalEntryIds`, `notBefore` |
| `FISCAL_YEAR_INVALID`, `PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED` | comme pour une facture client | comme pour une facture client |
| `ACCOUNT_FROZEN` *(depuis la v0.27.0)* | un compte de l'écriture de paiement est gelé à la date de valeur, comme pour une facture client | `accountId`, `accountNumber`, `level`, `frozenThrough`, `attempted` |

Aucune garde de score : le score est recalculé pour la réponse (≥ `0.5`, le montant étant exact). Il n'y a pas de garde de devise propre (aucune transaction non CHF n'est importée depuis la v0.13.1). Le refus « débit » d'une proposition `invoice` (`RECONCILIATION_TRANSACTION_NOT_CREDIT`) est inchangé. **Annuler** le rapprochement (§ suivant) retire le paiement : la facture redevient `open`.

**L'acceptation d'une règle rejoue le masquage** — ⚠️ **changement de contrat, des deux côtés** : une proposition `rule` autrefois acceptée est refusée en `RECONCILIATION_RULE_MASKED` *(neuf)* quand une facture la défend, relue au moment de l'acceptation (un appel direct, ou une page chargée avant la saisie de la facture) : pour un **débit**, `details.reason = "payment_batch"` (facture du montant exact dans un lot `generated` du compte ; `supplierInvoiceId`, `paymentBatchId`) ou `"invoice_candidate"` (une facture fournisseur candidate ; `supplierInvoiceId`) ; pour un **crédit**, `"invoice_slightly_overpaid"` (une facture client que le paiement dépasse de `0,005` à `0,05` et qui porte une référence ou une contrepartie liée ; `invoiceId`) ou `"invoice_designated_by_reference"` (⚠️ *neuf* : la référence QR du crédit désigne une facture client de la société, candidate ou non, quel que soit son état ; `invoiceId`, `invoiceNumber`, `invoiceState`, comme dans la `notice` ci-dessus). Rien n'est écrit. Les autres formes du masquage de la proposition (facture fournisseur presque au montant ou hors fenêtre portant un indice, lot d'un autre compte, liste pleine ; côté client, une facture **candidate** que la référence QR ne désigne pas) ne sont **pas** rejouées. Le geste attendu est de traiter la facture — accepter la proposition `supplier_invoice` (débit), ou enregistrer le règlement de la facture client puis rattacher la transaction (`POST /api/v1/reconciliation/transactions/{id}/link`, crédit) ; pour une facture désignée par la référence QR, il dépend de ce que le paiement est, et `/manual` comme `/split` restent ouverts. **Sur un compte carte de crédit**, une facture client n'est jamais réglée (§ *Règlement client*) : le rejeu ne lit ni les factures trop payées ni la référence QR, et la règle s'accepte. Sur une carte de crédit, la proposition ne porte non plus aucune facture client candidate : une facture à montant exact ne passe pas devant la règle, qui devient la proposition. Ni une règle acceptée, ni `POST /api/v1/reconciliation/manual`, ni `/split` ne règle une facture : elle resterait due (manuel de l'utilisateur, « Une écriture manuelle ne règle aucune facture »).

⚠️ **Dépense déjà réglée par un autre chemin** — le débit d'une facture fournisseur **déjà payée** (depuis la fiche, par la confirmation d'un lot, ou payée puis annulée, son paiement restant au grand livre), ou d'une dépense passée par une écriture saisie au journal, n'est pas **proposé**, même s'il porte sa référence : la facture n'est plus à payer. Pour ce débit, l'API propose peut-être la règle, ou une **autre** facture validée du même montant, et **rien n'empêche** de les accepter, ni `POST /reconciliation/manual` ni `/split` — chacun compterait la dépense ou le paiement deux fois. *Depuis la v0.17.0*, la transaction se **rattache** à l'écriture déjà passée (`GET …/entry-candidates`, puis `POST …/link-entry`, section suivante) : aucune seconde écriture. Le second côté d'un virement entre deux comptes propres se rattache, *depuis la v0.17.6*, à l'écriture du virement déjà rapprochée de l'autre côté. Restent sans écriture à laquelle se rattacher, à **rejeter** plutôt qu'à affecter : un lot de paiement de plusieurs factures, confirmé (factures payées) puis débité en une ligne — ses factures sont refusées par le règlement groupé (`supplier_invoice_not_open`), comme celles d'un lot encore `generated` (`supplier_invoice_in_payment_batch`) ; ce cas va à une version ultérieure ([#1236](https://github.com/guycorbaz/kesh/issues/1236)) ; un paiement passé sur un ancien compte du grand livre, ou sur un autre compte bancaire à compte du grand livre distinct ([#827](https://github.com/guycorbaz/kesh/issues/827)) ; un paiement qui inclut des frais de rappel ([#401](https://github.com/guycorbaz/kesh/issues/401)). En revanche, plusieurs factures fournisseur **validées (`open`), hors de tout lot**, payées par un seul débit, se règlent *depuis la v0.19.0* par le type `supplier_invoice_group` (§ « Régler des factures par une transaction ») ; un lot `generated` doit d'abord être annulé (par `cancel-declared`, motif `debit_on_statement`, s'il a été téléchargé).

**`paidAt`** — *depuis la v0.14.0*, le `paidAt` d'une facture fournisseur payée est la **date du paiement** à minuit (`AAAA-MM-JJT00:00:00`) — le `paymentDate` de `POST /supplier-invoices/{id}/pay`, celui de `POST /payment-batches/{id}/confirm`, la date de paiement de la transaction acceptée —, et non plus l'heure de l'enregistrement. Les factures déjà payées gardent leur valeur.

### Frais de rappel

*(Depuis la v0.24.0, [#401](https://github.com/guycorbaz/kesh/issues/401).)* Les frais d'un rappel ne sont **comptabilisés qu'à l'encaissement** : l'envoi d'un rappel n'écrit rien au journal, il garde seulement l'instantané de ses frais. Les **frais non encaissés** d'une facture valent, pour chaque niveau de rappel, les frais du **dernier rappel non annulé** de ce niveau (le dernier enregistré, quelle que soit sa date d'envoi : un rappel réémis remplace le précédent du même niveau), sommés sur les niveaux, moins la part déjà encaissée.

- **Encaissement** — un paiement s'impute d'abord au reste dû de la facture ; ce qui dépasse le reste dû arrondi au centime, **jusqu'à hauteur des frais non encaissés**, va au compte de produit des frais de rappel des réglages (sans TVA), sur la même écriture. Au-delà, c'est un trop-perçu, refusé comme avant. Une facture déjà soldée n'encaisse pas de frais seuls. Une part de frais sans compte de produit utilisable désigné est refusée, `400 DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` ; un paiement qui ne dépasse pas le reste dû n'exige aucun compte.
- **Réconciliation** — la proposition d'une facture n'accepte que deux montants **exacts** : le reste dû, ou le reste dû plus les frais non encaissés. Un montant entre les deux reste dans la file (règlement depuis la fiche de la facture) ; à l'acceptation, il est refusé dans `failed[]`, `RECONCILIATION_FEE_AMOUNT_NOT_EXACT` (`details { amountDue, dunningFees, transactionAmount }`), comme l'absence de compte de produit, `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`. L'audit de l'acceptation porte `dunning_fee_amount`, et `rounding_difference` n'y compte jamais les frais. Le règlement groupé : § « Régler des factures par une transaction ».
- **Détail d'une facture** — `GET /api/v1/invoices/{id}` gagne `unpaidReminderFees` (deux décimales, `"0.00"` sans rappel) : les frais non encaissés, la borne d'un règlement avec frais. Le champ n'est rendu que par le détail. **Sur une facture soldée, il peut rester non nul** (par exemple si le groupe a encaissé un centime de frais de moins que les restes arrondis, ou si la facture a été soldée sans les frais) : ces frais ne s'encaisseront plus, le reste dû étant nul, et ne sont plus une borne de règlement — l'interface web les montre alors comme des frais « réclamés, non payés », sans total réclamé ; un client qui ne veut que la borne d'un règlement ne la lit que pour une facture dont le reste dû est positif. Les réponses des gestes (règlement, annulation d'un règlement, solde, réaffectation, envoi) ne portent pas le champ : relisez le détail après un geste pour l'avoir à jour.
- **Réglages des rappels** — `GET /api/v1/company/dunning-settings` (tout rôle) rend `{ gracePeriodDays, feeIncomeAccountId, seededAt, version }` ; `PUT` (Administrateur) prend `{ gracePeriodDays, feeIncomeAccountId?, version }`. `feeIncomeAccountId` désigne le compte de produit des frais de rappel encaissés : **absent, inchangé** ; **`null`, désignation effacée** — refusé, `400 DUNNING_FEE_ACCOUNT_REQUIRED`, quand un compte est désigné (même devenu inutilisable) et qu'un niveau de rappel porte des frais ; sinon le compte doit être un compte de produit actif, imputable, en francs suisses, différent du compte de créance, faute de quoi `400 DUNNING_FEE_ACCOUNT_INVALID`. Un compte ainsi désigné ne s'archive pas sans confirmation (`ACCOUNT_DESIGNATED_IN_SETTINGS`, code `dunningFeeIncome`) et ne passe pas en devise (`ACCOUNT_CURRENCY_IN_USE`).
- **QR du rappel** — elle porte le **reste dû plus les frais non encaissés** (ceux du rappel envoyé compris), avec la même référence que la facture, et le message libre « Rappel *N* de la facture *X* » dans la langue du document. Un paiement de ce montant exact est proposé.
- **Frais d'un rappel** — `GET /api/v1/invoices/{id}/reminder-preview?level=N&feeAmount=F`, le corps de `POST /api/v1/invoices/{id}/reminders/send` et celui du rappel manuel `POST /api/v1/invoices/{id}/reminders/manual` admettent un champ facultatif **`feeAmount`** : les frais de ce rappel, de `0` aux frais du niveau, au centime ; absent, les frais du niveau. Hors de ces bornes, `400 REMINDER_FEE_AMOUNT_INVALID` (`details { levelFee }`), rien n'est envoyé ni enregistré. Réémettre un niveau avec des frais plus bas les abaisse (le dernier rappel du niveau fait foi) ; l'envoi par lot prend toujours les frais du niveau. L'aperçu gagne `levelFee` (les frais du niveau, borne de `feeAmount`) et `feeAmount` (les frais retenus) ; `fees` y vaut les frais non encaissés après l'envoi, ceux que porte la QR.
- **Date d'un rappel manuel** — `sentAt` est un instant **UTC, sans suffixe de fuseau** (`AAAA-MM-JJTHH:MM:SS`). Un rappel manuel dont le **jour de Zurich** de `sentAt` précède celui du dernier rappel non annulé de son niveau est refusé, `422 REMINDER_SENT_BEFORE_LAST`, `details { levelNumber, lastSentAt }` (`lastSentAt` : l'instant stocké, UTC sans fuseau ; le message nomme le jour de Zurich, celui que l'historique affiche). Le même jour, quelle que soit l'heure, est accepté. **Le futur** : un `sentAt` encore à venir *dans la journée de Zurich* est accepté (midi, ce soir) ; le premier instant refusé est le début du jour de Zurich suivant celui du serveur, `422 REMINDER_DATE_IN_FUTURE` (rien n'est enregistré). Un rappel daté d'aujourd'hui est donc accepté à toute heure, y compris entre minuit et 1 h (2 h en été), heure suisse.
- **Délai d'un rappel en lot** — `POST /api/v1/dunning/reminders/send-batch` (`{ invoiceIds }`) envoie à chaque facture son prochain niveau. Une facture dont le rappel n'est pas encore dû est rendue dans `failed[]`, `REMINDER_NOT_DUE_YET`, `details { nextLevel, dueOn }` : `dueOn` est la première date admise (`AAAA-MM-JJ`, jour de Zurich), ou `null` si aucune ne se calcule. Rien n'est envoyé ni décompté du quota. La règle est celle de `GET /api/v1/dunning/reminders`. L'envoi d'un seul rappel et le rappel manuel n'y sont pas soumis. **Si le client coupe la connexion pendant un lot**, le rappel en cours d'envoi part et s'enregistre (sauf si Kesh s'arrête entre-temps), les factures suivantes ne sont pas tentées, et le compte rendu est perdu. Une panne de réseau que Kesh ne voit pas n'arrête pas le lot. Dans les deux cas : attendre deux minutes, relire `GET /api/v1/dunning/reminders`, puis envoyer un lot pour le reste.
- **Annulation d'un rappel** (interface web) — refusée tant que des frais de rappel de la facture sont encaissés, `409 REMINDER_FEE_COLLECTED` : annuler d'abord l'encaissement.

### Régler des factures par une transaction

*(Depuis la v0.19.0, [#823](https://github.com/guycorbaz/kesh/issues/823).)* Une transaction au **crédit** règle **une ou plusieurs factures clients** — de clients quelconques : une banque verse souvent, en un seul montant, ce que plusieurs débiteurs doivent ; une facture **seule** est admise quand le relevé en diffère (détail sous `invoiceIds`). Une seule écriture : la banque, puis une ligne de créance par facture (par identifiant croissant), chaque facture soldée de son reste dû **brut** et lettrée avec sa seule ligne ; s'y ajoutent au plus une ligne d'arrondi et une ligne d'écart (ci-dessous). Les routes sont celles de la réconciliation : rôle Comptable, clés d'API admises (une clé en **lecture** peut chercher, non accepter, `403 API_KEY_READ_ONLY`) ; la clé est nommée au journal d'audit.

**Chercher les factures — `GET /api/v1/reconciliation/transactions/{id}/group-candidates?q=…&limit=…&exclude=…`** (lecture). Un crédit rend les factures clients **validées** à reste dû positif (sauf sur une carte de crédit : liste vide, `direction: client`, voir la puce *Règlement client*) ; un débit, les factures fournisseur **validées** (`open`), hors lot de paiement `generated`. **Tous tiers.** Seules les factures datées au plus tard du lendemain du paiement (une semaine pour une facture fournisseur) sont rendues : la liste n'offre jamais ce que l'acceptation refuserait pour cette raison.

- `q` (facultatif, taillé ; vide : aucun filtre) cherche, au choix : le **nom du tiers** — par préfixe du dernier mot, comme la liste des contacts ; un terme dont aucun mot n'a trois caractères (« BL SA ») est cherché tel quel dans le nom — ; le **numéro** de la facture client ; le **numéro interne**, le **numéro du fournisseur** et la **référence de paiement** d'une facture fournisseur. Les caractères `%`, `_`, `\` et les opérateurs de recherche (`+ - * " ~ @ < > ( )`) ne sont pas interprétés.
- `limit` : 50 par défaut, 100 au plus (au-delà, ramené à 100 ; `≤ 0`, le défaut). `exclude=12,15` : les factures à retirer (déjà imputées par l'écran), 50 au plus, chacune `> 0` — sinon `400 VALIDATION_ERROR`.
- Au plus 500 factures sont lues (les plus anciennes, par date puis identifiant), triées dans l'**ordre d'imputation** (échues d'abord, puis la plus proche de son échéance), puis tronquées à `limit`. `hasMore` vaut `true` si la troncature a coupé ou si plus de 500 factures répondaient.

```json
{ "direction": "client", "transactionAmount": "799.60", "maxDifference": "5.00",
  "candidates": [
    { "kind": "invoice", "id": 12, "number": "F-2026-0012", "contactName": "Exemple SA",
      "date": "2026-10-03", "dueDate": "2026-11-02", "totalTtc": "800.00",
      "amountDue": "500.00", "amountDueRaw": "500.0000", "unpaidReminderFees": "0.00" },
    { "kind": "invoice", "id": 15, "number": "F-2026-0015", "contactName": "Autre Sàrl",
      "date": "2026-10-10", "dueDate": "2026-11-09", "totalTtc": "300.00",
      "amountDue": "300.00", "amountDueRaw": "300.0000", "unpaidReminderFees": "0.00" } ],
  "hasMore": false, "heldByPaymentBatch": null }
```

Une candidate fournisseur : `{ "kind": "supplier_invoice", "id", "internalNumber", "supplierInvoiceNumber", "contactName", "date", "dueDate", "paymentReference", "amountDue", "amountDueRaw" }` (son total, au centime et brut). `amountDue` est au **centime** (affichage) ; `amountDueRaw` est le reste dû **brut**, à quatre décimales, sur lequel le serveur calcule l'écart. *Depuis la v0.24.0* ([#401](https://github.com/guycorbaz/kesh/issues/401)), une candidate client porte aussi `unpaidReminderFees` : ses **frais de rappel non encaissés**, au centime (`"0.00"` sans rappel), la part d'un excédent du groupe qui irait au produit des frais de cette facture (§ « Frais de rappel »). `transactionAmount` est **signé** (`"-1250.00"` pour un débit). `maxDifference` est le plafond de l'écart de la société (réglage `group_settlement_max_difference`, **5.00 par défaut**), à deux décimales. Un **montant nul** ou une transaction **hors CHF** rend `200` avec `direction: null` et une liste vide. Un **débit** dont le montant exact est retenu par une autre facture fournisseur validée (`open`), engagée dans un lot de paiement `generated` **de ce compte bancaire**, rend une liste vide et `heldByPaymentBatch: { "supplierInvoiceId", "paymentBatchId" }` : tout groupe y serait refusé (`RECONCILIATION_SUPPLIER_PAYMENT_HOLD`) ; le champ vaut `null` sinon. Ici, `supplierInvoiceId` désigne la facture **tenue par le lot**, comme dans le refus de l'acceptation d'une facture seule ; dans le refus `RECONCILIATION_SUPPLIER_PAYMENT_HOLD` du `POST` d'un groupe, `details.supplierInvoiceId` désigne la facture **du groupe** refusée, et la facture tenue n'y est pas nommée : seul `paymentBatchId` est commun aux deux ([#1260](https://github.com/guycorbaz/kesh/issues/1260)).

Refus, dans l'ordre de `GET …/link-candidates` : transaction introuvable ou d'une autre société → `404 NOT_FOUND` ; compte bancaire archivé → `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` ; clos → `409 BANK_ACCOUNT_CLOSED` ; sans compte du grand livre → `412 BANK_ACCOUNT_NOT_CONFIGURED` ; compte de prestataire → `409 BANK_ACCOUNT_IS_PROVIDER` (`details.bankAccountId`) *(depuis la v0.24.0 ; là où `…/link-candidates` rend une liste vide)* ; transaction déjà rapprochée → `404 RECONCILIATION_TRANSACTION_NOT_PENDING`. Une transaction **rejetée** est servie (l'acceptation la refuse, `RECONCILIATION_ALREADY_REJECTED`).

**Accepter — `POST /api/v1/reconciliation/accept`**, type `invoice_group` :

```json
{ "bankAccountId": 3, "proposals": [
  { "type": "invoice_group", "bankTransactionId": 41, "invoiceIds": [12, 15], "differenceAccountId": 6940 }
] }
```

`invoiceIds` : 1 à 50 factures — **une facture seule** se juge, comme un groupe, sur l'écart que le serveur recalcule : un écart non nul exige un `differenceAccountId` (sans compte, `RECONCILIATION_GROUP_INVALID`, `reason` = `difference_account_required`) ; sans compte, elle est admise quand ses frais de rappel couvrent tout l'écart (aucune ligne d'écart), et refusée si un écart réapparaît entre la recherche et l'envoi (`difference_account_required`, en `200`, rien d'écrit) ; quand le relevé égale son reste dû, sans frais encaissés, elle est refusée (`reason` = `too_few`, `200`, rien d'écrit), **que `differenceAccountId` soit envoyé ou non** : acceptez-la dans les propositions. Le serveur ne lit pas le seuil du compte d'arrondi, il ne contrôle que le plafond de l'écart, et l'écart va en entier au compte donné, quel qu'il soit, sans correction de la TVA : pour une perte sur débiteur, passez par trois routes existantes (règlement de la facture, `POST /reconciliation/transactions/{id}/link`, solde `bad_debt`), seul chemin qui corrige la TVA ; une intégration qui envoie un moins-payé par ce type en assume la TVA ; `RECONCILIATION_SCORE_TOO_LOW` reste inchangé ; `differenceAccountId` (facultatif) : le compte de l'**écart**, choisi par l'utilisateur, obligatoire dès que l'écart au centime est non nul, ignoré sinon (sauf pour une facture seule sans écart ni frais, refusée même avec ce compte : voir plus haut). Un identifiant `≤ 0` dans `invoiceIds`, ou un `differenceAccountId` `≤ 0`, rend `400 VALIDATION_ERROR` pour le **lot** ; tout autre refus est **par proposition**, dans `failed[]`, en `200` (*Pattern batch* : une proposition refusée n'écrit rien et n'empêche pas les autres). Le message d'un `type` inconnu nomme les types admis.

**Ordre des refus** : (1) le pré-vol du lot — transaction introuvable (`BANK_TRANSACTION_NOT_FOUND`), déjà rapprochée (`RECONCILIATION_ALREADY_RECONCILED`) ou rejetée (`RECONCILIATION_ALREADY_REJECTED`) ; (2) sous le verrou du compte, pour le groupe : aucune facture, plus de 50, doublon (`RECONCILIATION_GROUP_INVALID`) ; (3) la transaction relue : le **sens** (un débit ou un montant nul, `RECONCILIATION_TRANSACTION_NOT_CREDIT`, `details.reason` = `debit_transaction` ou `zero_amount_transaction`), puis la **devise** (autre que CHF, `RECONCILIATION_CURRENCY_MISMATCH`, `details { transactionCurrency, expected: "CHF" }`) ; (3 bis) le compte bancaire, au règlement : non configuré, clos, puis **carte de crédit** (`SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`, `details.bankAccountId`, avant le compte de créance) ; (4) chaque facture, par identifiant croissant ; (5) l'écart et ses comptes, puis la facture seule sans écart ni frais, avec ou sans compte (`too_few`). Une transaction inexistante ou une facture introuvable, proposées avec une seule facture, rendent donc `BANK_TRANSACTION_NOT_FOUND` ou `INVOICE_NOT_FOUND`, non `too_few`.

**Factures fournisseur** — le type `supplier_invoice_group` (`supplierInvoiceIds`, mêmes bornes, même `differenceAccountId`) règle **une ou plusieurs factures fournisseur** validées (`open`) par une transaction au **débit**, chacune de son total ; le refus de sens est alors `RECONCILIATION_TRANSACTION_NOT_DEBIT` (`credit_transaction`, `zero_amount_transaction`), `details` nomme `supplierInvoiceId` et `invoiceNumber` (le numéro interne, à défaut celui du fournisseur), `settledInvoices[]` porte `supplierInvoiceId`, et les `groupedInvoices[].kind` de la vue valent `supplier_invoice` (la vue reste `kind: "grouped_settlement"`). S'y ajoutent `SUPPLIER_INVOICE_NOT_FOUND`, `RECONCILIATION_INVOICE_NOT_ELIGIBLE` (`supplier_invoice_not_open`, `supplier_invoice_in_payment_batch`, `payment_date_before_invoice_date` avec `tolerance_days` = 7) et `RECONCILIATION_SUPPLIER_PAYMENT_HOLD` (une autre facture du même montant est dans un lot `generated` de ce compte). Un débit supérieur aux factures est un écart positif, un débit inférieur un écart négatif.

**Les frais de rappel du groupe** *(depuis la v0.24.0, [#401](https://github.com/guycorbaz/kesh/issues/401))* — un groupe **client** payé au-delà de la somme de ses restes dus porte d'abord cet excédent, **au centime**, aux **frais de rappel non encaissés** de ses factures, dans l'ordre des factures (identifiant croissant), chacune à concurrence de ses frais (`unpaidReminderFees` des candidates) ; ces frais vont en **une ligne** au compte de produit des frais de rappel des réglages, placée après les lignes de créance et avant l'arrondi et l'écart. Seul le reste de l'excédent est l'écart ci-dessous. **La règle du centime** : l'excédent est `payé − Σ restes dus bruts` (à quatre décimales, non la somme des restes arrondis un à un), arrondi **une fois** au centime ; les frais encaissés en sont la part, plafonnée aux frais non encaissés. Le règlement d'**une** facture, lui, encaisse `payé − reste dû arrondi`. Les deux chemins peuvent donc différer d'un centime. Exemple : une facture au reste brut `10.004` (QR `10.00`) avec 20.00 de frais, payée 30.00, encaisse 20.00 de frais au règlement unitaire ; deux factures à `10.004` payées 40.00 en encaissent 19.99 au groupe (l'excédent est `40 − 20.008 = 19.992`), le reste sous le centime allant au compte d'arrondi et 0.01 de frais restant non encaissé sur une facture soldée. Cas inverse : deux factures à `10.006` (QR `10.01` chacune) avec 20.00 de frais, payées 40.02 (la somme des QR), encaissent 20.00 de frais, et **0.01** va au compte d'écart choisi par l'utilisateur. Dans les deux cas l'écriture reste équilibrée. Une part de frais sans compte de produit utilisable désigné est refusée, `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` (`details { fees }`), avant le contrôle de l'écart ; un compte de produit égal au compte de créance d'une facture du groupe, `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`role: "dunning_fee_income"`). Un groupe payé au plus la somme des restes dus ne touche pas aux frais. Un groupe fournisseur n'en a jamais.

**L'écart** — `d = |montant| − Σ restes dus bruts − frais` (les frais de rappel encaissés ci-dessus, nuls le plus souvent) se décompose en **`e`**, `d` arrondi au centime (le demi-centime s'éloigne de zéro), et **`r = d − e`**, la fraction sous le centime (`|r| ≤ 0.005`) :

- `r` va au **compte de différences d'arrondi** des réglages, comme pour le règlement d'une seule facture (aucune ligne si `r = 0`) ;
- `e` va au **compte choisi** (`differenceAccountId`) : moins-payé (`e < 0`, au débit) ou trop-perçu (`e > 0`, au crédit), **les deux sens admis**, dans la limite du **plafond** de la société (`|e| ≤ maxDifference` ; `r` n'y est jamais soumis) ;
- `e = 0` (`|d| < 0.005`) est l'**arrondi automatique** : aucun compte demandé.

Contrôles, dans cet ordre : (1) `|e|` au-delà du plafond → `RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE` (même sans compte choisi) ; (2) `r ≠ 0` sans compte d'arrondi → `ROUNDING_ACCOUNT_NOT_CONFIGURED`, compte d'arrondi égal à un compte de créance des factures → `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`role: "rounding"`) ; (3) `e ≠ 0` sans `differenceAccountId` → `RECONCILIATION_GROUP_INVALID`, `reason: "difference_account_required"` ; (4) le compte choisi : égal au compte de la banque de la transaction → `VALIDATION_ERROR`, `reason: "counterparty_equals_bank_ledger"` (même s'il est aussi non imputable) ; inexistant, archivé ou d'une autre société → `ACCOUNT_NOT_FOUND`, `missingAccountIds` ; non imputable → `ACCOUNT_NOT_POSTABLE`, `rejected[{accountId, accountNumber}]` ; tenu en devise → `ACCOUNT_IN_FOREIGN_CURRENCY`, `details { accountId, currency }` (le règlement groupé s'écrit en CHF, comme le règlement d'une facture seule) ; égal au compte de créance d'une facture du groupe → `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `role: "counterparty"`. Le compte du grand livre d'une **autre** banque est admis (seule celle de la transaction est interdite), comme le compte des créanciers (`2000`) pour un groupe client.

⚠️ **Deux causes pour `role: "counterparty"`** : le compte de créance d'une facture est le compte de la banque (configuration : `details.bankAccountId` présent, `accountId` = ce compte) ; ou le compte choisi pour l'écart est un compte de créance du groupe (`details.bankAccountId` **absent**, `accountId` = le `differenceAccountId` envoyé).

Élément d'`accepted[]` d'un groupe — `invoiceId` vaut `0` (sentinelle), `supplierInvoiceId` `null`, le score est conventionnel (`total` 1.0, sous-scores à 0, comme `rule`) ; six champs **additifs**, absents pour les autres types :

```json
{ "bankTransactionId": 41, "invoiceId": 0, "supplierInvoiceId": null, "journalEntryId": 905,
  "score": { "total": 1.0, "amountScore": 0.0, "referenceScore": 0.0, "contactScore": 0.0 },
  "difference": "-0.4000", "fees": "0.00", "roundingDifference": "0.0000", "gap": "-0.40", "differenceAccountId": 6940,
  "settledInvoices": [ { "invoiceId": 12, "amount": "500.0000", "feeAmount": "0.00" },
                       { "invoiceId": 15, "amount": "300.0000", "feeAmount": "0.00" } ] }
```

`difference` (`d`) et `roundingDifference` (`r`) sont bruts, signés, à quatre décimales ; `gap` (`e`) est au centime, signé (`"0.00"` dans l'arrondi automatique) ; `difference = roundingDifference + gap`, avec `difference = |montant| − Σ apports bruts − fees`. `differenceAccountId` est `null` quand `gap` est nul. `settledInvoices[].amount` : le montant soldé, brut. *Depuis la v0.24.0* : `fees`, le total des frais de rappel encaissés par le groupe, et `settledInvoices[].feeAmount`, la part de chaque facture, au centime (`"0.00"` sans frais et pour un groupe fournisseur).

Refus propres à une facture — `details` nomme la facture (`invoiceId`, et `invoiceNumber`, `null` si elle n'a pas de numéro) :

| `errorCode` | Cause | `details` |
|---|---|---|
| `RECONCILIATION_GROUP_INVALID` *(neuf)* | aucune facture, une seule dont le relevé égale le reste dû (sans frais encaissés, avec ou sans compte), plus de 50, doublon ; écart sans compte | `reason` = `too_few`, `too_many` (+ `count`), `duplicate` (+ `invoiceId`), `difference_account_required` (+ `gap`) |
| `RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE` *(neuf)* | l'écart `e`, en valeur absolue, au-delà du plafond | `transactionAmount`, `sumApplied` (Σ des restes bruts), `gap`, `maxDifference` (le réglage) |
| `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` *(v0.24.0)* | l'excédent porte des frais de rappel, sans compte de produit des frais utilisable désigné | `fees` (la part qui irait au produit) |
| `INVOICE_NOT_FOUND` | facture absente ou d'une autre société | `invoiceId` |
| `RECONCILIATION_INVOICE_NOT_ELIGIBLE` | facture non validée, déjà payée, sans écriture de vente, sans reste dû ; changée pendant l'acceptation ; datée de plus d'un jour après le paiement | `reason` = `invoice_not_validated`, `invoice_already_paid`, `invoice_journal_entry_not_set`, `nothing_due`, `race_during_update`, `payment_date_before_invoice_date` (+ `tolerance_days`) ; `invoiceId`, `invoiceNumber` |
| `INVOICE_SALE_ENTRY_MALFORMED` | l'écriture de vente n'a pas de ligne au débit | `reason`, `saleEntryId`, `invoiceId`, `invoiceNumber` |
| `BANK_ACCOUNT_NOT_CONFIGURED`, `BANK_ACCOUNT_NOT_FOUND`, `BANK_ACCOUNT_CLOSED`, `BANK_ACCOUNT_IS_PROVIDER` *(depuis la v0.24.0)* | le compte bancaire de la transaction | `bankAccountId` (sauf `BANK_ACCOUNT_NOT_FOUND`) |
| `VAT_TRANSITION_POSTED_FOR_PIECE` *(depuis la v0.32.0)* | la date de valeur précède la dernière transition TVA vivante d'une facture du groupe | `pieceKind`, `pieceId`, `pieceLabel`, `journalEntryIds`, `notBefore` |
| `FISCAL_YEAR_INVALID`, `PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED` | comme pour une facture seule | comme pour une facture seule |
| `ACCOUNT_FROZEN` *(depuis la v0.27.0)* | un compte de l'écriture du groupe (banque, créances, écart) est gelé à la date de valeur — le refus de groupe de la création de l'écriture | `accountId`, `accountNumber`, `level`, `frozenThrough`, `attempted` |
| `MULTI_CURRENCY_DISABLED`, `ACCOUNT_REQUIRES_CURRENCY`, et les autres refus du contrôle des devises | défense en profondeur : un état incohérent de la base (un compte de l'écriture passé en devise hors de l'API, qui le refuse dès qu'une ligne le vise) ; le compte d'écart en devise est refusé avant, en `ACCOUNT_IN_FOREIGN_CURRENCY` | comme pour une facture seule |

Un compte analytique archivé après coup ne refuse rien. Il n'y a ni score ni borne basse de dates (la fenêtre de 30 jours après l'échéance de l'acceptation d'une facture seule) : l'utilisateur choisit les factures. Un interblocage est rejoué par le lot ; une erreur de base est rendue dans `failed[]` (`DATABASE_ERROR`, à rejouer ; `INTERNAL_ERROR`, défaut à signaler), jamais en `500` du lot.

**La vue et l'annulation** — `GET /api/v1/reconciliation/transactions/{id}` rend `kind = "grouped_settlement"` pour un groupe, `invoiceId`, `invoiceNumber` et `supplierInvoiceId` à `null`, et quatre champs **additifs** : `groupedInvoices: [{ "kind": "invoice", "id", "number", "amount", "feeAmount" }]` (montant soldé brut ; *depuis la v0.24.0*, `feeAmount`, la part de frais de rappel encaissée, au centime ; vide hors groupe), `gap` (l'écart au centime, signé, recalculé sur les montants du règlement, net des frais de rappel encaissés ; `null` hors groupe), `differenceAccount: { "id", "number", "name" }` (le compte de l'écart ; `null` sans écart ou hors groupe) et `cancelBlockedInvoice: { "kind", "id", "number" }` (la facture qui porte le premier motif d'un refus d'annulation ; `null` sinon). `POST …/cancel` défait le groupe **en entier** — un groupe n'est jamais un retrait seul : `expectUnlinkOnly: true` rend `409 RECONCILIATION_CANCEL_CHANGED`, rien d'écrit — et sa réponse gagne `kind` (pour tout rapprochement) et `cancelledInvoices: [{ "kind", "id", "number" }]` (vide hors groupe).

### Annuler un rapprochement bancaire

**`GET /api/v1/reconciliation/transactions/{id}`** — lecture, rôle Comptable (comme les propositions). La transaction bancaire (mêmes champs que dans le détail d'un import, dont `matchedEntryId`), `kind` (`invoice_settlement` : le rapprochement a réglé une facture client — ou, *depuis la v0.13.4*, la transaction a été rattachée au règlement saisi depuis la fiche, § « Rattacher une transaction à un règlement déjà enregistré » ; *depuis la v0.14.0*, `supplier_settlement` : le rapprochement porte le paiement d'une facture **fournisseur** ; `entry` : une écriture qu'aucune pièce ne possède — éclatement, règle, rapprochement manuel, écriture saisie au journal, ou le paiement d'une facture fournisseur **annulée** après paiement, détaché d'elle ; *depuis la v0.17.6*, l'écriture d'un virement peut être rapprochée de **deux** transactions, une de chaque côté ; *depuis la v0.27.0*, `vat_liability` : l'écriture propre qui **paie un décompte de TVA** — même contre-passation et mêmes motifs qu'`entry`, l'annulation retire en plus le paiement du décompte ; objet additif `vatLiability`, `null` hors de ce genre, § « Payer un décompte de TVA par le rapprochement » ; `null` : la transaction n'est pas rapprochée), `invoiceId` et `invoiceNumber` (la facture **client** — `null` pour un paiement fournisseur), *depuis la v0.14.0* `supplierInvoiceId` et `supplierInvoiceNumber` (la facture fournisseur et le numéro donné par le fournisseur, `null` hors de `supplier_settlement`), et **`cancellable`** — calculé par la fonction même qui refuserait l'annulation, lu **dans un seul instantané**. Quand il vaut `false`, `cancelBlockedBy` porte le code du motif, `cancelBlockedLabel` le numéro du compte archivé — ou, *depuis la v0.21.0*, pour `PERIOD_LOCKED`, la borne du verrou de période (`AAAA-MM-JJ`), et, *depuis la v0.29.0*, pour `VAT_PERIOD_FILED`, la période de TVA déposée (`AAAA-MM-JJ/AAAA-MM-JJ`) — et `cancelBlockedDocumentId` l'**autre** transaction qui pointe la même écriture. *Depuis la v0.21.0* ([#1674](https://github.com/guycorbaz/kesh/issues/1674)), deux champs **additifs** : **`reversalDate`**, la date dont la contre-passation serait datée — celle de l'écriture du rapprochement —, et **`reversalFiscalYearName`**, le nom de l'exercice de cette écriture, où elle serait passée ; `null` tous deux pour une transaction non rapprochée ou un retrait seul ; et la valeur **`PERIOD_LOCKED`** de `cancelBlockedBy` : l'écriture du rapprochement est datée au plus tard de la borne du verrou de période (seuil inclusif) — sa contre-passation, datée d'elle, serait refusée ; un administrateur recule le verrou avant sa date. *Depuis la v0.17.6* ([#972](https://github.com/guycorbaz/kesh/issues/972)), **`unlinkOnly`** (booléen) : `true` quand l'écriture est aussi rapprochée de l'**autre côté** d'un virement — une transaction d'un **autre** compte bancaire, de montant **opposé** ; l'annulation ne retirera alors que le lien de cette transaction, sans contre-passation, et `cancellable` vaut `true` (aucun motif d'exercice, de lettrage, de période verrouillée ni de compte archivé ne s'applique : rien n'est écrit au journal ; un compte bancaire **clos** reste refusé au clic, `409 BANK_ACCOUNT_CLOSED`). ⚠️ Calculé pour **une** transaction : le détail d'un import ne le porte pas. ⚠️ **Angle mort assumé** : `cancellable` ne voit pas qu'un exercice postérieur à l'exercice **de l'écriture** est clôturé (état hérité, [#568](https://github.com/guycorbaz/kesh/issues/568)) — le clic rend alors `400 LATER_FISCAL_YEAR_CLOSED`.

**`POST /api/v1/reconciliation/transactions/{id}/cancel`** — écriture (`read-write`), ouverte aux clés comme les autres routes de réconciliation ; la clé est nommée au journal d'audit (`reconciliation.cancelled` et, *depuis la v0.17.7*, pour une écriture rapprochée seule — `kind = entry` —, `journal_entry.reversed` et le `journal_entry.created` de la contre-passation ; *depuis la v0.17.8*, l'annulation d'un règlement de facture, client ou fournisseur, porte aussi la clé — le geste appelé, sa contre-passation et le lettrage). Corps facultatif (ci-dessous) ; un corps de plus de 2 Mio (2 097 152 octets) est refusé en `413` par le serveur HTTP, au corps **texte**, hors de l'enveloppe d'erreur JSON. Défait le lien, contre-passe l'écriture du rapprochement — ⚠️ *depuis la v0.21.0* ([#1674](https://github.com/guycorbaz/kesh/issues/1674)), **à la date de cette écriture, dans son exercice** (ouvert, rouvert compris), et non plus à la date du jour : une annulation faite après la fin de l'exercice de l'écriture ne passe plus rien dans l'exercice courant ; l'audit `journal_entry.reversed` de ce geste porte `"dating": "originDate"` ; le refus `FISCAL_YEAR_INVALID` (aucun exercice ouvert au jour) ne se produit plus pour ce geste, et une écriture dans une période verrouillée est refusée (`PERIOD_LOCKED`, ci-dessous) — et, pour une facture client, retire son règlement — *depuis la v0.14.0*, pour une facture fournisseur, retire son paiement : la facture revient `open`, à payer, comme par `POST /supplier-invoices/{id}/settlement/cancel` ; la transaction revient `pending` et réapparaît dans `GET /reconciliation/proposals`. Réponse : `{ bankTransaction, reversalJournalEntryId, invoiceId, supplierInvoiceId }` (`supplierInvoiceId` *depuis la v0.14.0*, `null` hors d'un paiement fournisseur) ; *depuis la v0.32.0*, `warnings` (champ additif, tableau vide si rien : l'avertissement `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` des contre-prestations reçues, § *Les annulations*). L'entrée d'audit `reconciliation.cancelled` porte `kind` et, pour un paiement fournisseur, `supplierInvoiceId` (`invoiceId` et `settlementId` y sont alors `null`). **Un seul côté d'un virement** *(depuis la v0.17.6, [#972](https://github.com/guycorbaz/kesh/issues/972))* : quand l'écriture est aussi rapprochée d'une transaction d'un **autre** compte bancaire, de montant **opposé** (`unlinkOnly: true` dans la lecture ci-dessus), l'annulation ne fait que **retirer le lien** de cette transaction — aucune contre-passation, aucun règlement retiré ; l'écriture reste rapprochée de l'autre côté. **`reversalJournalEntryId` vaut alors `null`** (il est toujours un nombre sinon) ; la trace porte `unlinkOnly: true` et `reversalJournalEntryId: null` (`unlinkOnly: false` pour une annulation ordinaire). Ce retrait n'écrit rien au journal : ni un exercice clôturé, ni un lettrage figé, ni une période verrouillée ne le refusent ; un compte bancaire clos, si. L'annulation de l'autre côté, devenu le seul, contre-passe ensuite l'écriture. Deux annulations simultanées des deux côtés se sérialisent sur l'écriture : l'une retire son lien, l'autre contre-passe. Une écriture de **règlement** (facture client ou fournisseur payée) n'a jamais d'autre côté. **Corps facultatif** *(depuis la v0.17.6)* : `{ "expectUnlinkOnly": true | false }`, la décision que le client a montrée (`unlinkOnly` de la lecture) ; si elle ne vaut plus au geste — l'autre côté a été rattaché ou annulé entre-temps —, **`409 RECONCILIATION_CANCEL_CHANGED`**, rien n'est écrit : relire la transaction et redemander. Sans corps, corps vide (quel que soit le `Content-Type`), `null`, `{}`, champ absent ou `null`, ou corps qui n'est pas du JSON : aucun contrôle, comportement d'avant la v0.17.6 ; `expectUnlinkOnly` d'un autre type que booléen : `400 VALIDATION_ERROR`. Un interblocage transitoire avec une autre opération est **rejoué** par le serveur, sans être montré.

| Refus | Code | Statut |
|---|---|---|
| `expectUnlinkOnly` présent mais ni booléen ni `null` — contrôlé **avant tout autre refus**, `404` compris *(depuis la v0.17.6)* | `VALIDATION_ERROR` | `400` |
| La transaction n'est pas rapprochée | `BANK_TRANSACTION_NOT_RECONCILED` | `409` |
| Le compte bancaire de la transaction est **clos** — rouvrir d'abord le compte ; vient avant les motifs qui suivent *(depuis la v0.13.3)* | `BANK_ACCOUNT_CLOSED` | `409`, `details.bankAccountId` |
| Facture créditée par un avoir — son règlement reste ouvert au compte débiteurs | `INVOICE_CREDITED` | `409` |
| Écriture du rapprochement dans un exercice **clos** — l'exercice du **paiement**, jamais celui de la facture | `FISCAL_YEAR_CLOSED` | `409` |
| Rapprochement lettré avec sa facture dans une période close — un administrateur fait reculer le verrou avant la date la plus récente du lettrage et/ou rouvre les exercices clôturés jusqu'à celui de cette date, selon la cause *(depuis la v0.13.0)* ; refusé **avant** que le lien soit défait | `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` | `409` |
| Une autre transaction pointe la même écriture | `MATCHED_BANK_TRANSACTION` | `409` |
| `expectUnlinkOnly` ne vaut plus : l'autre côté du virement a été rattaché ou annulé depuis la lecture — relire et redemander ; vient après le compte clos, avant les motifs d'exercice et de lettrage *(depuis la v0.17.6)* | `RECONCILIATION_CANCEL_CHANGED` | `409` |
| Compte de l'écriture archivé | `ACCOUNT_ARCHIVED` | `400`, `details.rejected[]` nomme les comptes ; `409` sans `details` pour un règlement groupé |
| Écriture du rapprochement portant une ligne **codée**, datée d'une **période de TVA déposée** et non rouverte — la contre-passation, qui recopie les attributs de TVA, serait refusée ; annoncé par `cancelBlockedBy = "VAT_PERIOD_FILED"`, la période en `cancelBlockedLabel` (`AAAA-MM-JJ/AAAA-MM-JJ`) ; corriger par une écriture datée d'une période ouverte, ou rouvrir le décompte *(depuis la v0.29.0)* | `VAT_PERIOD_FILED` | `409`, `details { vatReturnId, periodStart, periodEnd, attempted }` ; `409` sans `details` pour un règlement groupé |
| Écriture du rapprochement dans une période verrouillée — sa date est au plus tard la borne du verrou ; un administrateur recule le verrou avant sa date *(depuis la v0.21.0 ; avant, la contre-passation était datée du jour)* | `PERIOD_LOCKED` | `400`, `details.lockedThrough` / `attempted` ; **`409` sans `details`** pour un règlement groupé (le geste groupé refuse lui-même tous les motifs) |
| Écriture du rapprochement sur un compte **gelé** à sa date, l'un ou l'autre niveau — la contre-passation, datée de l'écriture, est refusée à sa création, après les motifs qui précèdent ; lever le gel d'abord ; `cancelBlockedBy` ne l'annonce pas *(depuis la v0.27.0)* | `ACCOUNT_FROZEN` | `409`, `details` du `PUT` d'une écriture (règlement groupé compris) |
| L'exercice **de l'écriture** est suivi d'un exercice clôturé — état hérité, la contre-passation y changerait son bilan *(depuis la v0.13.0)* | `LATER_FISCAL_YEAR_CLOSED` | `400`, `details.fiscalYearId` / `fiscalYearName` |
| Compte bancaire en cours de réconciliation par une autre opération | `RECONCILIATION_ACCOUNT_LOCKED` | `409` |
| Transaction introuvable (ou d'une autre société) | `NOT_FOUND` | `404` |

**`GET /api/v1/bank-imports/{id}`** : chaque transaction porte désormais `matchedEntryId`, l'écriture liée par son rapprochement (`null` sinon), et — *depuis la v0.13.3* — `autoMatchRejectedAt`, la date de son rejet (cf. § suivant).

### Annuler le rejet d'une transaction bancaire

*(Depuis la v0.13.3.)* **`POST /api/v1/reconciliation/transactions/{id}/unreject`** — écriture (`read-write`), rôle Comptable, ouverte aux clés comme les autres routes de réconciliation ; la clé est nommée au journal d'audit (`reconciliation.unrejected`, dont `details.previouslyRejectedAt` porte la date du rejet annulé). Sans corps ; réponse **`204`**, sans corps. Défait le rejet posé par `POST /api/v1/reconciliation/reject` : le marqueur repasse à `null` et la transaction **redevient proposable** — elle figure de nouveau dans `GET /api/v1/reconciliation/proposals`, où elle peut être acceptée, rejetée, rapprochée manuellement ou éclatée — et rattachée à un règlement déjà enregistré, ce que l'API permet aussi sans annuler le rejet *(depuis la v0.13.4 ; § suivant)*. ⚠️ Cette liste ne rend que les `limit` transactions en attente les plus récentes (100 par défaut, 500 au plus ; `hasMore` vaut `true` s'il en reste) : une transaction plus ancienne dont le rejet est annulé n'y reparaît qu'une fois les plus récentes traitées. Le geste ne passe **aucune écriture** ni aucun règlement ; le statut et le lien de la transaction ne changent pas. Il prend le verrou du compte bancaire, comme les autres gestes de réconciliation, et n'est pas rejoué sur interblocage : le seul cycle connu, avec la remise à zéro d'une installation de démonstration, rend `500` sans rien écrire — la requête peut être renvoyée. Sur un compte bancaire **clos**, le geste est refusé en `409 BANK_ACCOUNT_CLOSED` (`details.bankAccountId`) : rouvrir d'abord le compte. Une transaction rejetée comptant comme en attente, la clôture d'un tel compte est elle-même refusée (`412 BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS`) ; le `409` de l'annulation du rejet n'est donc atteint que sur un compte clos que la fenêtre de la v0.13.3 a laissé dans cet état ([#651](https://github.com/guycorbaz/kesh/issues/651), fermée en v0.13.4 ; note ⁹ du §7).

**`autoMatchRejectedAt`** — champ des transactions bancaires du détail d'un import, de `GET /api/v1/reconciliation/transactions/{id}` et de la réponse de `…/cancel` : la date du rejet, chaîne ISO 8601 UTC (suffixe `Z`), ou `null` si la transaction n'est pas rejetée. C'est la même chaîne que `previouslyRejectedAt` à l'audit de l'annulation.

| Refus | Code | Statut |
|---|---|---|
| La transaction n'est pas rejetée — jamais, ou plus (son rejet a déjà été annulé) —, ou elle est rapprochée | `RECONCILIATION_TRANSACTION_NOT_REJECTED`, `details.bankTransactionId` | `409` |
| Compte bancaire en cours de réconciliation par une autre opération | `RECONCILIATION_ACCOUNT_LOCKED` | `409` |
| Transaction introuvable, d'une autre société, ou supprimée avec son import pendant l'attente du verrou | `NOT_FOUND` | `404` |
| Défensif, inatteignable : la ligne lue sous verrou n'a pas été écrite | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Rôle Consultation ; clé `read` | — ; `API_KEY_READ_ONLY` | `403` |

Aucun refus n'écrit ni ne trace quoi que ce soit.

### Rattacher une transaction à un règlement déjà enregistré

*(Depuis la v0.13.4, [#670](https://github.com/guycorbaz/kesh/issues/670).)* Un règlement client par virement enregistré par `POST /api/v1/invoices/{id}/settlements` passe son écriture sans toucher la transaction du relevé, qui reste `pending`. Le rattachement la passe `reconciled` en pointant l'écriture **existante** du règlement — **aucune** écriture, aucun règlement, aucun lettrage ; l'état produit est celui d'une proposition « facture » acceptée (`kind = invoice_settlement`), et `…/cancel` le défait de même, **règlement compris**.

**La règle.** Un règlement est rattachable à une transaction si et seulement si : la transaction est un **crédit** en CHF, `pending` (rejetée ou non) ; le règlement est de la même société, `settlementType = bank_transfer`, sur le **même compte bancaire** ; son écriture n'est rapprochée d'**aucune** transaction ; soit `M` le mouvement de son écriture sur le compte du grand livre **actuellement** lié au compte bancaire, `M > 0` et `0 ≤ montant de la transaction − M ≤ 0.05`. Aucune condition de date. Un règlement passé sur un ancien compte du grand livre du compte bancaire n'est pas rattachable.

**`GET /api/v1/reconciliation/transactions/{id}/link-candidates`** — lecture, rôle Comptable (comme les propositions). Réponse `200` : `{ bankTransactionId, candidates: [{ settlementId, invoiceId, invoiceNumber, contactName, settledOn, amount, gap, daysApart, journalEntryId }] }` — `amount` = `M` et `gap` = transaction − `M`, chaînes à **deux décimales** ; `daysApart` = nombre de jours, toujours positif, entre `settledOn` et la date de paiement de la transaction (date de valeur, à défaut de comptabilisation). Tri : `gap` croissant, puis `daysApart` croissant, puis `settlementId` ; **50** au plus. Une transaction de débit, nulle ou hors CHF rend `200` et `candidates: []` ; de même, *depuis la v0.24.0*, toute transaction d'un **compte de prestataire** (PayPal, Wise, Stripe), sans lire la transaction — avant le refus « déjà rapprochée » —, puisque `POST …/link` refuse ce compte : la fenêtre de rattachement de la page du prestataire appelle cette route avec `…/entry-candidates`, qui reste ouverte. Kesh ne présélectionne rien : c'est au client de choisir.

**`POST /api/v1/reconciliation/transactions/{id}/link`** — écriture (`read-write`), rôle Comptable, ouverte aux clés comme les autres routes de réconciliation ; la clé est nommée au journal d'audit (`reconciliation.linked`, dont `details` porte `bank_transaction_id`, `settlement_id`, `invoice_id`, `journal_entry_id`, `amount`, `settlement_amount`, `gap` et `was_previously_rejected`). Corps `{ "settlementId": 4 }`. Réponse `200` : `{ bankTransactionId, journalEntryId, invoiceId, settlementId }`. Le marqueur de rejet est remis à `null`. Un interblocage transitoire est **rejoué** par le serveur, sans être montré.

Refus, **dans cet ordre** — ceux que marque « `POST` » ne concernent que le rattachement ; aucun n'écrit ni ne trace quoi que ce soit. Le `GET` s'arrête après la ligne « Transaction déjà rapprochée » de son pré-vol ; le `POST` juge ensuite, **sous le verrou du compte**, la transaction, puis le règlement :

| Refus | Code | Statut |
|---|---|---|
| Clé `read` au `POST` ; rôle Consultation | `API_KEY_READ_ONLY` ; — | `403` |
| `settlementId` absent ou `≤ 0` (`POST`) | `VALIDATION_ERROR` | `400` |
| Transaction introuvable (ou d'une autre société) | `NOT_FOUND` | `404` |
| Compte bancaire de la transaction **archivé** | `BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` | `404` |
| Compte bancaire de la transaction **clos** | `BANK_ACCOUNT_CLOSED`, `details.bankAccountId` | `409` |
| Compte bancaire sans compte du grand livre lié | `BANK_ACCOUNT_NOT_CONFIGURED` | `412` |
| Compte bancaire de la transaction **de prestataire** (PayPal, Wise, Stripe) (`POST` ; le `GET` rend `200` et une liste vide) *(depuis la v0.24.0)* | `BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId` | `409` |
| Transaction déjà rapprochée (`GET` ; au `POST`, voir plus bas) | `RECONCILIATION_TRANSACTION_NOT_PENDING` | `404` |
| Compte bancaire en cours de réconciliation par une autre opération (`POST`) | `RECONCILIATION_ACCOUNT_LOCKED` | `409` |
| Transaction supprimée avec son import pendant l'attente du verrou (`POST`) | `NOT_FOUND` | `404` |
| Transaction déjà rapprochée (`POST`) | `RECONCILIATION_TRANSACTION_NOT_PENDING` | `404` |
| Transaction qui n'est pas un crédit en CHF — jugée **avant** le règlement, quel que soit `settlementId` (`POST`) | `RECONCILIATION_SETTLEMENT_NOT_LINKABLE`, `details.bankTransactionId`, `details.settlementId` | `409` |
| Règlement introuvable ou d'une autre société — annulé depuis la fiche, par exemple (`POST`) | `NOT_FOUND` | `404` |
| Défensif : compte bancaire clos pendant l'attente du verrou — la clôture refuse tant qu'une transaction est en attente (`POST`) | `BANK_ACCOUNT_CLOSED`, `details.bankAccountId` | `409` |
| La règle n'admet pas le règlement — autre type ou autre compte bancaire, montant, écriture déjà rapprochée ou passée sur un ancien compte du grand livre ; la liste a changé : la relire (`POST`) | `RECONCILIATION_SETTLEMENT_NOT_LINKABLE`, `details.bankTransactionId`, `details.settlementId` | `409` |
| Défensif, inatteignable : la ligne lue sous verrou n'a pas été écrite (`POST`) | `OPTIMISTIC_LOCK_CONFLICT` | `409` |
| Compte bancaire **converti** en compte de prestataire pendant le rattachement — jugé **après un rattachement réussi**, sous le verrou de sa ligne, dernier contrôle de l'opération : un refus d'une ligne précédente sort d'abord ; tout est défait (`POST`) *(depuis la v0.24.0)* | `BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId` | `409` |

### Rattacher une transaction à une écriture déjà passée

*(Depuis la v0.17.0, [#671](https://github.com/guycorbaz/kesh/issues/671).)* Un mouvement déjà comptabilisé — facture fournisseur payée depuis la fiche (`POST /supplier-invoices/{id}/pay`) ou par un lot d'**une** facture, écriture saisie par `POST /journal-entries`, règlement client par compte interne sur le compte de la banque — laisse la transaction du relevé `pending`. Le rattachement la passe `reconciled` en pointant l'écriture **existante** — **aucune** écriture, aucun règlement, aucun lettrage. Kesh ne présélectionne rien : c'est au client de choisir. `…/cancel` défait le rattachement selon l'écriture : une écriture saisie est **contre-passée** (`kind = entry`), un règlement client retiré (`invoice_settlement`), un paiement fournisseur annulé (`supplier_settlement`).

**La règle.** Une écriture est rattachable à une transaction si et seulement si : la transaction est dans la devise du compte du grand livre lié à son compte bancaire — en CHF pour un compte ordinaire, dans sa devise pour un compte PayPal (*depuis la v0.20.0* ; auparavant en CHF seulement), le mouvement `M` se comptant alors dans cette devise —, de montant **non nul** (crédit ou débit), `pending` (rejetée ou non) ; l'écriture est de la même société ; son mouvement `M` sur le compte du grand livre **actuellement** lié au compte bancaire (somme des débits moins somme des crédits de ses lignes sur ce compte) **égale exactement** le montant de la transaction, signe compris ; elle n'est rapprochée d'**aucune** transaction — ou, *depuis la v0.17.6* ([#972](https://github.com/guycorbaz/kesh/issues/972)), d'**une seule**, qui est l'**autre côté d'un virement** : une transaction d'un **autre** compte bancaire que celui de la transaction, de montant **opposé** à `M` ; elle ne contre-passe rien et n'est contre-passée par rien ; ce n'est pas l'écriture d'un règlement client **par virement sur ce compte bancaire** (celle-là se rattache par `…/link`, section précédente). Aucune condition de date. Une écriture porte donc **au plus deux** transactions — une de chaque côté d'un virement —, jamais deux du même compte bancaire ni deux du même sens ; la condition ne lit aucun lien de compte bancaire à un grand livre autre que celui de la transaction (un lien se modifie après coup). ⚠️ Deux comptes bancaires qui partagent un compte du grand livre voient chacun les écritures non rapprochées de l'autre — mais pas une écriture que l'autre a déjà rapprochée : leurs transactions iraient dans le même sens.

**`GET /api/v1/reconciliation/transactions/{id}/entry-candidates`** — lecture, rôle Comptable (comme les propositions). Réponse `200` : `{ bankTransactionId, candidates: [{ journalEntryId, entryNumber, fiscalYearId, entryDate, journal, description, amount, daysApart, cancelBlockedBy, cancelBlockedLabel }] }` — `amount` = `M`, chaîne signée à **deux décimales** ; `journal` = code du journal (`Achats`, `Ventes`, `Banque`, `Caisse`, `OD`) ; `daysApart` = nombre de jours, toujours positif, entre `entryDate` et la date de paiement de la transaction (date de valeur, à défaut de comptabilisation). Tri : `daysApart` croissant, puis `journalEntryId` ; **50** au plus. `cancelBlockedBy` : le code du premier motif qui, **au moment de la lecture**, empêcherait d'annuler ce rattachement (`FISCAL_YEAR_CLOSED`, `LETTERING_ALL_LINES_IN_CLOSED_PERIODS`, `ACCOUNT_ARCHIVED`, `PERIOD_LOCKED` — *depuis la v0.21.0*, l'écriture est dans la période verrouillée ; il remplace `FISCAL_YEAR_INVALID`, qui ne se produit plus pour l'annulation d'un rapprochement —, `INVOICE_WRITTEN_OFF`, `INVOICE_CREDITED` — les codes de `GET /reconciliation/transactions/{id}`), ou `null` — un **instantané** : un motif peut apparaître après le rattachement (clôture d'exercice, verrou posé) ou disparaître ; `cancelBlockedLabel` : le numéro du compte archivé (`ACCOUNT_ARCHIVED`), ou la borne du verrou (`PERIOD_LOCKED`, `AAAA-MM-JJ`). *Depuis la v0.17.6*, **`unlinkOnly`** (booléen) : `true` pour l'écriture d'un virement déjà rapprochée de l'autre côté — annuler ce rattachement ne retirerait que son lien, et `cancelBlockedBy` vaut alors `null`, même dans un exercice clôturé. Une transaction nulle ou hors CHF rend `200` et `candidates: []`.

**`POST /api/v1/reconciliation/transactions/{id}/link-entry`** — écriture (`read-write`), rôle Comptable, ouverte aux clés comme les autres routes de réconciliation ; la clé est nommée au journal d'audit (`reconciliation.entry_linked`, dont `details` porte `bank_transaction_id`, `journal_entry_id`, `entry_number`, `fiscal_year_id`, `amount` et `was_previously_rejected`). Corps `{ "journalEntryId": 211 }`. Réponse `200` : `{ bankTransactionId, journalEntryId }`. Le marqueur de rejet est remis à `null`. Un interblocage transitoire est **rejoué** par le serveur, sans être montré.

Refus, **dans cet ordre** — aucun n'écrit ni ne trace quoi que ce soit ; le `GET` suit l'ordre de `…/link-candidates` (introuvable, archivé, clos, non lié, déjà rapprochée), sans le cas du compte de prestataire : `…/entry-candidates` et `…/link-entry` restent ouverts pour ce compte, c'est le remède. Le `POST` juge, **sous le verrou du compte**, la transaction, puis l'écriture :

| Refus | Code | Statut |
|---|---|---|
| Clé `read` au `POST` ; rôle Consultation | `API_KEY_READ_ONLY` ; — | `403` |
| `journalEntryId` absent ou `≤ 0` (`POST`) | `VALIDATION_ERROR` | `400` |
| Transaction introuvable (ou d'une autre société) | `NOT_FOUND` | `404` |
| Compte bancaire de la transaction **archivé** | `BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` | `404` |
| Compte bancaire de la transaction **clos** | `BANK_ACCOUNT_CLOSED`, `details.bankAccountId` | `409` |
| Compte bancaire sans compte du grand livre lié | `BANK_ACCOUNT_NOT_CONFIGURED` | `412` |
| Transaction déjà rapprochée (`GET` ; au `POST`, voir plus bas) | `RECONCILIATION_TRANSACTION_NOT_PENDING` | `404` |
| Compte bancaire en cours de réconciliation par une autre opération (`POST`) | `RECONCILIATION_ACCOUNT_LOCKED` | `409` |
| Transaction supprimée avec son import pendant l'attente du verrou (`POST`) | `NOT_FOUND` | `404` |
| Transaction déjà rapprochée (`POST`) | `RECONCILIATION_TRANSACTION_NOT_PENDING` | `404` |
| Transaction hors de la devise du compte du grand livre (hors CHF pour un compte ordinaire ; *depuis la v0.20.0*) ou de montant nul — jugée **avant** l'écriture, quel que soit `journalEntryId` (`POST`) | `RECONCILIATION_ENTRY_NOT_LINKABLE`, `details.bankTransactionId`, `details.journalEntryId` | `409` |
| Écriture introuvable ou d'une autre société — supprimée entre-temps, par exemple (`POST`) | `NOT_FOUND` | `404` |
| Défensif : compte bancaire clos pendant l'attente du verrou (`POST`) | `BANK_ACCOUNT_CLOSED`, `details.bankAccountId` | `409` |
| La règle n'admet pas l'écriture — mouvement différent, autre compte du grand livre, déjà rapprochée (hors l'autre côté d'un virement, *depuis la v0.17.6*), contre-passée ou contre-passation, règlement client par virement sur ce compte ; la liste a changé : la relire (`POST`) | `RECONCILIATION_ENTRY_NOT_LINKABLE`, `details.bankTransactionId`, `details.journalEntryId` | `409` |
| Défensif, inatteignable : la ligne lue sous verrou n'a pas été écrite (`POST`) | `OPTIMISTIC_LOCK_CONFLICT` | `409` |

### Importer un relevé — l'empreinte d'aperçu

*(Depuis la v0.13.2.)* **`POST /api/v1/bank-imports/preview`** rend, pour un CSV comme pour un CAMT.053, un champ **`previewFingerprint`** : 64 caractères hexadécimaux minuscules, empreinte des entrées de l'aperçu — le compte bancaire (et son IBAN, `null` pour un compte sans IBAN *depuis la v0.17.6*, l'empreinte d'un compte bancaire restant inchangée), le fichier (son hash), son format et, pour un CSV, le **contenu** du profil résolu. Elle n'est pas un secret et n'authentifie rien.

**`POST /api/v1/bank-imports`** accepte ce champ en multipart, **facultatif mais conseillé** : la création recalcule l'empreinte sur ses propres entrées et, si elle diffère, refuse l'import — **`409 BANK_IMPORT_PREVIEW_STALE`**, rien n'est écrit. C'est le cas quand le profil a été modifié (colonnes, sens des débits, séparateurs, nom…), qu'un autre profil ou un autre compte est envoyé, que l'IBAN du compte a changé ou que le fichier n'est plus le même. Refaire l'aperçu, le vérifier, puis créer avec la nouvelle empreinte. Une empreinte mal formée (longueur, majuscules, caractère hors `[0-9a-f]`) ou envoyée deux fois rend `400 VALIDATION_ERROR`. Ni l'état de la base (doublons de fichier ou de lignes, recalculés à la création de toute façon), ni les cases de confirmation, ni le nom du fichier n'y entrent ; un enregistrement du profil sans changement de contenu ne la périme pas.

⚠️ **Angle mort assumé** : une création **sans** `previewFingerprint` n'est pas contrôlée — elle importe avec le profil du moment, comme avant la v0.13.2. L'écran de Kesh envoie toujours l'empreinte.

⚠️ **Envoyez aussi l'id du profil résolu.** Une empreinte envoyée **sans** `bankProfileId` laisse la création résoudre le profil par le nom du fichier : si un **autre** profil à motif concordant a été modifié ou créé entre-temps (il passe en tête, le plus récent l'emportant), ou si l'aperçu portait un `bankProfileId` explicite que la création n'envoie pas, le profil résolu peut différer — `409`, à juste titre — ou manquer — `404 BANK_CSV_NO_PROFILE_MATCH`. Renvoyer `csvProfileMatch.profileId`, l'id que l'aperçu a résolu, l'évite.

**Nom du fichier** : *depuis la v0.32.0* ([#2284](https://github.com/guycorbaz/kesh/issues/2284)), le nom d'un relevé importé, d'un document fournisseur ou d'une pièce du dépôt d'un décompte de TVA ([#2287](https://github.com/guycorbaz/kesh/issues/2287)) est enregistré sans caractère de contrôle, invisible ou de sens d'écriture, en 255 octets au plus ; `/` et `\` y deviennent `_`. Dans le nom d'une entrée du zip de Wise, un caractère de contrôle devient `?`, `/` reste, et un nom trop long perd sa fin, extension comprise.

**Ordre des refus.** Les refus qui précèdent la résolution du profil restent prioritaires : `400` du multipart, `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`, `409 BANK_ACCOUNT_CLOSED` (compte clos, lu au même pré-vol ; *depuis la v0.13.3*), et pour un CSV le `422 BANK_IMPORT_DUPLICATE_FILE` non confirmé puis le `404 BANK_CSV_NO_PROFILE_MATCH`. Le `409` vient ensuite, avant tout parse du fichier (ses octets sont déjà lus : le hash en est tiré) : il précède donc les refus nés du parse, dont ceux de la devise — `422 BANK_IMPORT_UNSUPPORTED_CURRENCY` et, pour un CSV, `422 BANK_CSV_MIXED_CURRENCIES` (depuis la v0.13.2). ⚠️ **Asymétrie CSV / CAMT** : pour un CAMT.053, le `409` **précède** le `422 BANK_IMPORT_DUPLICATE_FILE` ; pour un CSV, il le **suit**. Les deux refusent sans importer.

**Relevé CAMT.053 impossible à relire** *(depuis la v0.17.5)*. `422 BANK_IMPORT_LEGACY_REREAD_FAILED` : Kesh ne sait pas relire le fichier comme la 0.17.3, et ne peut donc pas vérifier qu'il ne reprend pas une ligne déjà importée. `details.cause` vaut `reading` (la lecture héritée échoue), `selection` (aucun de ses relevés ne porte l'IBAN du compte), `line_count` (les deux lectures, ayant choisi deux relevés différents, n'ont pas le même nombre de lignes) ou `misaligned` (même nombre, mais les deux lectures choisissent deux relevés différents, ou, dans le même relevé, une date de comptabilisation ou un montant diffère). Son rang : à la création, après, dans l'ordre, le `422 BANK_IMPORT_DUPLICATE_FILE` non confirmé, la lecture du fichier, la sélection, le `422 BANK_IMPORT_UNSUPPORTED_CURRENCY` et le refus de solde non confirmé, avant toute écriture et **sans contournement par `confirm*`** ; à l'aperçu, d'emblée, solde et devise n'y étant que des avertissements, ou le `422 BANK_IMPORT_DUPLICATE_FILE` si le fichier est déjà importé. ⚠️ **Asymétrie** : un client qui envoie un fichier à solde faux n'obtient ce refus, à la création, qu'après `confirmBalanceMismatch=true`. Un relevé sans ligne n'est pas refusé.

**`warnings.uncertainLegacyLines`** *(depuis la v0.17.5)*, toujours présent à l'aperçu, vide en CSV : `[{ newIndex, existingTransactionId }]`, les lignes dont la référence lue comme en 0.17.3 égale celle d'une ligne existante du même jour et du même montant, sans en porter les textes. **La ligne s'importe, sans choix** ; à la création, la trace `bank_import.created` porte `details.uncertain_legacy_lines_imported`. Une ligne qui porte aussi les mêmes textes est, elle, dans `duplicateLines`.

### Saisir un relevé à la main — `POST /api/v1/bank-imports/manual`

*(Depuis la v0.17.0.)* Pour un compte dont la banque ne fournit ni CAMT.053 ni CSV, le relevé se **saisit** : entête et lignes, en JSON. Il devient un import comme un autre — `sourceFormat` **`MANUAL`**, `filename` **`saisie-manuelle-<du>-<au>`** (dates ISO) dans `GET /bank-imports` et `GET /bank-imports/{id}` —, ses transactions se rapprochent, s'annulent et se suppriment comme celles d'un fichier, et son solde d'arrivée, quand il en porte un, alimente la tuile du tableau de bord et le contrôle K3 de la préparation de clôture. Les valeurs de `sourceFormat` sont `CAMT053_V04`, `CAMT053_V08`, `CSV` et `MANUAL`. Mêmes rôles que l'import (Comptable, Administrateur), ouvert aux clés `read-write`, fermé aux clés `read` ; la trace est **`bank_import.entered_manually`**.

```json
{
  "bankAccountId": 3,
  "periodFrom": "2026-09-01", "periodTo": "2026-09-30",
  "statementNumber": "9/2026",
  "openingBalance": "1250.40", "closingBalance": "980.15",
  "lines": [
    { "bookingDate": "2026-09-03", "valueDate": null, "details": "Prélèvement assurance",
      "counterpartyName": "Assurance Exemple SA", "reference": null,
      "amount": "320.25", "direction": "debit" },
    { "bookingDate": "2026-09-15", "valueDate": "2026-09-15", "details": "Virement reçu",
      "counterpartyName": null, "reference": "F-2026-0042", "amount": "50.00", "direction": "credit" }
  ],
  "confirmDuplicateFile": false, "confirmDuplicateLines": false, "confirmOpeningBalanceGap": false
}
```

Dates, montants, sens et textes sont des **chaînes** ; `statementNumber`, `valueDate`, `counterpartyName` et `reference` sont facultatifs (une chaîne vide ou faite de blancs vaut absence). **`openingBalance` et `closingBalance` sont facultatifs, les deux ou aucun** : absents, `null`, vides ou faits de blancs, ils valent « sans solde » ; un seul des deux est refusé (`400 BANK_STATEMENT_INVALID`, `reason` `balances_incomplete`, `field` = le solde manquant), un solde mal formé reste une erreur de forme, et un `0` saisi est un solde. Sans soldes, le relevé s'enregistre avec deux soldes `null` (`openingBalance` et `closingBalance` de l'import, clés `opening_balance` et `closing_balance` de la trace), **aucun équilibre n'est contrôlé**, et il n'est lu ni par la tuile du tableau de bord, ni par le contrôle K3, ni par le solde de départ attendu (qui retient le relevé précédent *à solde*). Montant d'une ligne **positif**, au plus deux décimales, au plus treize chiffres entiers ; `direction` vaut `credit` (entrée) ou `debit` (sortie) ; soldes signés. De 0 à 500 lignes ; chaque `bookingDate` dans `[periodFrom, periodTo]` ; `details` requis, au plus 500 caractères, les autres textes au plus 255, comptés après suppression des blancs de tête et de fin. Devise : CHF. Quand les deux soldes sont saisis, l'**équilibre est exact** : `openingBalance + Σ crédits − Σ débits = closingBalance`, au centime.

**`POST /api/v1/bank-imports/manual/preview`** prend le même corps (les trois `confirm*` ignorés), **n'écrit rien** et rend `200` : `{ "totalCredits", "totalDebits", "computedClosingBalance" (`null` sans solde de départ), "transactionCount", "warnings": { "duplicateFile": {existingImportId, existingFilename, existingImportedAt} | null, "duplicateLines": [{ "line", "existingTransactionId", "key" }], "openingBalanceGap": { "expected", "entered", "previousImportId", "previousPeriodTo" } | null, "overlappingStatements": [{ "importId", "periodFrom", "periodTo", "sourceFormat" }] } }`. Un relevé invalide ou déséquilibré y rend la même erreur qu'à la création. **`POST /api/v1/bank-imports/manual`** rend `201` et le même objet qu'un import (`BankImportResponse`).

**Ensembles fermés de `BANK_STATEMENT_INVALID`.** `field` ∈ { `periodFrom`, `periodTo`, `statementNumber`, `openingBalance`, `closingBalance`, `lines`, `bookingDate`, `valueDate`, `details`, `counterpartyName`, `reference`, `amount`, `direction` } (`line` non nul pour les sept derniers) ; `reason` ∈ { `required`, `invalid_date`, `invalid_number`, `period_inverted`, `too_many_lines`, `out_of_period`, `too_long`, `not_positive`, `too_many_decimals`, `too_many_digits`, `unknown_direction`, `balances_incomplete` }.

**Ordre des refus**, chacun sans écriture : rôle et portée de la clé (`403`) ; **tout rejet du corps** — JSON illisible, champ d'un autre type JSON que chaîne (`"amount": 50`), `lines` qui n'est pas un tableau, `bankAccountId` absent ou non entier, `Content-Type` absent, corps au-delà de la limite — en **`400 VALIDATION_ERROR`**, sans `field` ni `reason` ; compte absent, d'une autre société ou archivé (`404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`) ou clos (`409 BANK_ACCOUNT_CLOSED`) ; `400 BANK_STATEMENT_INVALID` ; `422 BANK_STATEMENT_UNBALANCED` ; puis, à la création, relevé identique déjà enregistré (`422 BANK_IMPORT_DUPLICATE_FILE`, sans `confirmDuplicateFile`), lignes déjà présentes (`422 BANK_STATEMENT_DUPLICATE_LINES`, sans `confirmDuplicateLines` — elles ne sont **jamais** ignorées : confirmées, toutes s'enregistrent), solde de départ différent de la clôture du relevé précédent à solde (`422 BANK_STATEMENT_OPENING_BALANCE_GAP`, sans `confirmOpeningBalanceGap`). Ces trois contrôles et l'enregistrement se font **sous le verrou du compte bancaire**, celui du rapprochement : deux enregistrements identiques simultanés donnent un relevé et un refus de doublon ; un verrou tenu plus de cinq secondes par une autre opération rend `409 RECONCILIATION_ACCOUNT_LOCKED`, sans écriture.

⚠️ **Limite du corps** : **3 Mio**, propre aux deux routes de saisie et **indépendante** de `KESH_BANK_IMPORT_MAX_MB` (qui borne l'import d'un fichier, 10 Mio par défaut, de 1 à 100) : 500 lignes pleines — libellé de 500 caractères, contrepartie et référence de 255, en caractères de quatre octets — pèsent environ 2,1 Mo. Au-delà, `400 VALIDATION_ERROR`, sans `field`, comme tout rejet du corps ; et au-delà de 501 éléments, `lines` n'est plus retenu à la lecture (le relevé est refusé `too_many_lines`). *(Première rédaction de la v0.17.0 : la limite de l'import ; corrigé à la revue de code P1 de la v016-2a.)*

### Le compte PayPal et l'import de son relevé — `POST /api/v1/paypal-imports`

*(depuis la v0.20.0.)* Un **compte bancaire** de Kesh peut être le **solde, dans une devise, d'un compte PayPal** : `POST /bank-accounts` et `PUT /bank-accounts/{id}` prennent un objet facultatif `paypal: { "account": "PayPal www", "feeAccountId": 42 | null }` (`account` rogné, 1 à 120 caractères ; `feeAccountId` : compte de charge des frais, facultatif ; un champ inconnu de l'objet est refusé, `400 VALIDATION_ERROR` *(depuis la prochaine release planifiée)*). Au `PUT`, `paypal` **absent garde** les réglages, `null` les retire. Un compte PayPal : **IBAN facultatif** (contrôlé s'il est donné), ni QR-IBAN ni principal (`400 BANK_ACCOUNT_FIELD_NOT_ALLOWED`, `field` `qrIban` ou `isPrimary`), **compte du plan obligatoire** (`400 PROVIDER_LEDGER_REQUIRED`) et **admis en devise** — sa devise est celle du solde ; un compte bancaire ordinaire lié à un compte en devise reste refusé (`ACCOUNT_IN_FOREIGN_CURRENCY`). **Un compte bancaire par devise et par compte PayPal** (libellé comparé sans casse ni accents) : `409 PROVIDER_CURRENCY_DUPLICATE` (`details: { account, currency, bankAccountId }`). Le compte de frais est actif, imputable, de type charge, en CHF ou dans la devise du solde, sinon `400 PROVIDER_FEE_ACCOUNT_INVALID` (`details: { accountId, reason }`, `reason` ∈ `not_found`, `not_postable`, `not_expense`, `currency`). Un compte PayPal qui porte déjà des transactions ne change plus de libellé (le réécrire avec d'autres majuscules ou accents reste admis) ni de compte du plan et garde ses réglages (`409 PROVIDER_ACCOUNT_IN_USE`) ; son compte de frais se change. ⚠️ **Changement de contrat** *(depuis la prochaine release planifiée)* : poser `paypal`, `wise` ou `stripe` sur un compte bancaire **ordinaire** qui porte une transaction (importée ou saisie, quel que soit son statut) ou un lot de paiement (quel que soit son statut, annulé compris) est refusé, même code `409 PROVIDER_ACCOUNT_IN_USE`, rien n'est écrit : créez un compte bancaire pour le prestataire. Un compte qui n'a encore ni l'un ni l'autre se convertit comme avant, et les autres modifications d'un compte employé restent admises. Le `PATCH /bank-accounts/{id}` d'un compte PayPal est refusé (`400 BANK_ACCOUNT_FIELD_NOT_ALLOWED`, `field: journalAccountId`). La réponse d'un compte bancaire porte `provider` (`"paypal"`, `"wise"`, `"stripe"` ou `null`), `paypal` et `wise` (`{ account, feeAccountId }` ou `null`), et `stripe` (§ *Le compte Stripe*) ; chaque compte de `GET /companies/current` (`bankAccounts[]`) porte `provider`, changement additif. Chaque compte de la **liste** `GET /bank-accounts` porte aussi `providerApi` — `{ "configured": bool, "mode"?: "live" | "sandbox" }` pour un compte de prestataire (une série d'identifiants de l'environnement porte son libellé ; `mode` absent pour un hôte ni réel ni d'essai), `null` pour un compte ordinaire —, jamais un secret ni l'hôte ; changement additif, absent des réponses d'un seul compte.

Un compte PayPal **ne reçoit ni relevé bancaire ni règlement de facture** : l'aperçu et la création d'un import CAMT ou CSV, la saisie d'un relevé à la main, le règlement d'une facture client (`POST /invoices/{id}/settlements`), le paiement d'une facture fournisseur (`POST /supplier-invoices/{id}/pay`) et la création d'un lot de paiement pain.001 (`POST /payment-batches`, que le compte ait un IBAN ou non) rendent `409 BANK_ACCOUNT_IS_PROVIDER` (`details.bankAccountId`), rien n'est écrit ; l'acceptation d'une proposition « facture fournisseur » de `POST /reconciliation/accept` est refusée dans `failed[]`, même code. La devise du compte du plan lié à un compte PayPal ne change plus (`PUT /accounts/{id}` : `409 ACCOUNT_CURRENCY_PROVIDER_LINKED`, `details.bankAccountId`). ⚠️ **Limite** : une facture fournisseur ne se paie pas depuis un compte PayPal — réglez-la par un compte interne, ou passez l'écriture à la main, puis rattachez la transaction PayPal. *(depuis la v0.24.0, [#1468](https://github.com/guycorbaz/kesh/issues/1468))* Le serveur refuse aussi la **réconciliation générique** d'un compte PayPal, quelle que soit sa devise : `GET /reconciliation/proposals`, `POST /reconciliation/manual`, `POST /reconciliation/split`, `POST /reconciliation/transactions/{id}/link` et `GET …/group-candidates` rendent `409 BANK_ACCOUNT_IS_PROVIDER` ; `POST /reconciliation/accept` rend `200` avec **chaque** proposition dans `failed[]`, même code, quel que soit son type ; `GET …/link-candidates` rend une liste vide (la fenêtre de rattachement de la page du prestataire l'appelle). Restent ouverts, parce qu'ils sont le remède : rattacher une transaction à une écriture passée à la main (`…/entry-candidates`, `…/link-entry`) et annuler un rapprochement ; ainsi que le rejet et les règles (§ *Compte de prestataire*, plus haut). Un compte ordinaire déjà employé ne devient plus compte PayPal *(depuis la prochaine release planifiée)* ; celui qui l'est devenu avant ce refus garde ses rapprochements ([#1476](https://github.com/guycorbaz/kesh/issues/1476)).

**`POST /api/v1/paypal-imports`** (multipart : `file`, le CSV PayPal « Balance affecting transactions » ; `account`, le libellé du compte PayPal) importe le relevé d'un geste, **ventilé par devise** : chaque devise va au compte bancaire de ce compte PayPal dans cette devise. Comptable et Administrateur, clés `read-write` admises ; taille maximale : celle de l'import bancaire. Les lignes dont le statut n'est pas `Completed`, les lignes `Memo` et les paires de retenue neutres (une retenue et sa levée) sont écartées et comptées ; chaque ligne donne une transaction pour son brut et une pour ses frais (identifiant `<id>:FEE`), chacune de son signe. Une ligne dont l'identifiant est déjà sur le compte, ou plus haut dans le fichier, est ignorée : un relevé qui chevauche le précédent s'importe. Une seule transaction de base pour toutes les devises : tout ou rien. **Ordre des refus**, rien d'écrit : `400 VALIDATION_ERROR` (champ manquant) → `404 PROVIDER_ACCOUNT_NOT_FOUND` → `422 PAYPAL_CSV_INVALID` (`details.reason` : code du lecteur, avec `columns` ou `lines`) → `422 PROVIDER_CURRENCY_ACCOUNT_MISSING` (`details.currencies` : toutes les devises sans compte ; un solde n'est jamais créé d'office) → `409 PROVIDER_CURRENCY_DUPLICATE` → `409 BANK_ACCOUNT_CLOSED` → `422 BANK_IMPORT_DUPLICATE_FILE` (même fichier déjà importé). Un verrou de compte tenu rend `409 RECONCILIATION_ACCOUNT_LOCKED`. Réponse `201` : `{ "account", "currencies": [{ "currency", "bankAccountId", "importId" | null, "inserted", "duplicates" }], "skipped": { "notCompleted": [{ "transactionId", "type", "status" }], "memo", "neutralPairs" } }` — `inserted` et `duplicates` comptent des **transactions** (une ligne à frais en compte deux) ; `importId` est `null` pour une devise dont toutes les lignes étaient connues. Chaque entrée créée est un import `CSV` ordinaire (`GET /bank-imports`), tracé `bank_import.created` ; l'import entier est tracé `paypal_import.created` (la trace ne détaille que les cent premières lignes non terminées, textes longs coupés, et en donne le total). Les transactions portent `providerType` (le `Type` PayPal) et `counterpartyEmail`.

### Télécharger le relevé d'un compte PayPal — `POST /api/v1/paypal-downloads`

*(depuis la v0.20.0)* Quand l'Administrateur a posé dans l'environnement du serveur les identifiants d'une application PayPal en lecture seule pour un compte PayPal (`KESH_PAYPAL_<n>_ACCOUNT`, `_CLIENT_ID`, `_SECRET` ; manuel d'administration, *Télécharger les transactions PayPal par l'API*), Kesh télécharge lui-même, par l'API de PayPal, les transactions d'une période, en **tâche de fond**. Les deux routes sont **réservées aux sessions** (§4 : toute clé d'API est refusée en `403 API_KEY_OPERATION_FORBIDDEN`), rôle Comptable et plus ; l'écran *Mensuel* → *PayPal* les appelle. **Ce document les décrit pour qu'on les reconnaisse, non pour qu'un script les appelle.**

**`POST /api/v1/paypal-downloads`** — corps `{ "account": "<libellé>", "from": "AAAA-MM-JJ", "to": "AAAA-MM-JJ" }`. **Ordre des refus**, rien lancé : `403 API_KEY_OPERATION_FORBIDDEN` → `400 VALIDATION_ERROR` (corps mal formé) → `404 PROVIDER_ACCOUNT_NOT_FOUND` → `422 PROVIDER_API_NOT_CONFIGURED` → `400 PROVIDER_PERIOD_INVALID` → `409 PROVIDER_DOWNLOAD_RUNNING` (un seul téléchargement par compte, quelle que soit la période : `details.jobId`, la tâche en cours, à suivre ; `details.from`/`to`, sa période, `AAAA-MM-JJ`, fin lue, qui peut différer de celle demandée). Sinon `202 { "jobId": <entier> }`. Une fin future est ramenée au jour du jour (heure de Zurich) ; la période se lit par fenêtres de 30 jours de Zurich, pages de 500.

**`GET /api/v1/paypal-downloads/{jobId}`** — la tâche de la société de l'appelant (sinon `404 NOT_FOUND`), forme commune aux prestataires : `{ "state": "running" | "done" | "failed", "steps": { "done", "total" }, "pausedUntilSeconds": <secondes> | null, "result": {…} | null, "error": { "code", "message", "details" } | null }` — une étape est une fenêtre (`total` grandit quand une fenêtre trop chargée se coupe en deux) ; `pausedUntilSeconds` : pause commune après une limitation de débit. `result` est la réponse `201` de `POST /paypal-imports` plus `lastRefreshed` (le plus ancien `last_refreshed_datetime` des pages : « données de PayPal à jour jusqu'à ») ; `error.code` est l'un des codes `PROVIDER_*` du §10, ou un refus de l'import (`PROVIDER_CURRENCY_ACCOUNT_MISSING`, `PROVIDER_CURRENCY_DUPLICATE`, `BANK_ACCOUNT_CLOSED`, `RECONCILIATION_ACCOUNT_LOCKED`), ou `INTERNAL_ERROR` ; un échec n'écrit rien. Les tâches vivent en mémoire du serveur, une heure après leur fin, et se perdent au redémarrage (`404`) : relancer la même période est sans risque.

Les transactions passent par la ventilation et les **doublons** de `POST /paypal-imports` (identifiant PayPal, brut ou `:FEE`) : un CSV puis un téléchargement, ou deux téléchargements qui se chevauchent, n'ajoutent rien ; relancer rend « 0 insérée ». Ce qui diffère : le nom de l'import (`PayPal API <du>…<au>`, la période lue), aucun refus `BANK_IMPORT_DUPLICATE_FILE`, la trace `paypal_download.created` (au lieu de `paypal_import.created`, mêmes bornes), et les **dates à l'heure de Zurich** (PayPal les rend en UTC), là où le CSV donne celles du fuseau du compte. Aucun secret ni l'hôte de PayPal ne sort dans une réponse.

### Le compte Wise et l'import de ses relevés — `POST /api/v1/wise-imports`

*(depuis la v0.20.0.)* Un compte bancaire peut être le **solde, dans une devise, d'un compte Wise**, exactement comme d'un compte PayPal (§ précédent) : `POST /bank-accounts` et `PUT /bank-accounts/{id}` prennent un objet facultatif `wise: { "account": "Wise Pro", "feeAccountId": 42 | null }`, **de même forme** que `paypal`, sous les mêmes règles et les mêmes codes `PROVIDER_*` (IBAN facultatif, compte du plan obligatoire et admis en devise, un compte bancaire par devise et par compte Wise — un compte PayPal du même libellé n'en est pas un —, compte de frais, réglages figés dès qu'une transaction existe, `PATCH` refusé, `CARD_NUMBER_NOT_ALLOWED` avec `field: wise.account`). Au `PUT`, `wise` **absent garde** les réglages, `null` les retire (sans effet sur un compte d'un autre prestataire) ; poser `wise` sur un compte PayPal ou Stripe sans transaction le fait passer à Wise (et `stripe` sur un compte Wise, à Stripe). Deux prestataires **ensemble** (`paypal`, `wise`, `stripe`, deux ou trois à la fois) → `400 VALIDATION_ERROR` ; `wise` ne prend pas `payoutBankAccountId`, propre à Stripe (`400 VALIDATION_ERROR`). Un compte Wise **ne reçoit ni relevé bancaire ni règlement de facture**, comme un compte PayPal (`409 BANK_ACCOUNT_IS_PROVIDER`, mêmes chemins), et la réconciliation générique le refuse de même *(depuis la v0.24.0 ; les refus de PayPal valent pour lui)*.

**`POST /api/v1/wise-imports`** (multipart : un ou plusieurs `file`, les relevés CSV de Wise — **un fichier par devise**, Wise exportant un relevé par solde ; `account`, le libellé du compte Wise) importe les relevés d'un geste : chaque fichier va au compte bancaire de ce compte Wise dans sa devise. Comptable et Administrateur, clés `read-write` admises ; taille maximale du **corps entier** : celle de l'import bancaire. Une ligne donne une transaction (les frais sont leurs propres lignes, `FEE-…` ; la colonne `Total fees` n'en crée jamais) ; une ligne dont l'identifiant Wise est déjà sur le compte est ignorée : un relevé qui chevauche le précédent s'importe. Une seule transaction de base pour tous les fichiers : tout ou rien. **Ordre des refus**, rien d'écrit : `400 VALIDATION_ERROR` (champ manquant, aucun fichier) → `404 PROVIDER_ACCOUNT_NOT_FOUND` → `422 WISE_ZIP_INVALID` (la première archive refusée, dans l'ordre du formulaire : `details: { filename, reason, entry? }`, `max` ou `maxBytes` selon la raison) → `422 WISE_CSV_INVALID` (le premier fichier refusé : `details.filename`, `details.archive` = le zip d'où il vient, `null` à part, `details.reason` = code du lecteur, avec `columns`, `lines`, `currencies`, `id`, ou `line`, `expected`, `found`) ou `422 WISE_CSV_FEES_NOT_SEPARATED` (ce premier fichier refusé a été exporté sans les frais séparés : aucune ligne `FEE-` et au moins une ligne dont `Total fees` est non nul, ou deux lignes à frais au moins sans leur ligne `FEE-` ; `details: { filename, archive, lines, count }` ; un relevé sans aucun frais sur la période passe ; limite : un relevé « sans » qui porte une ligne `FEE-` isolée et **une seule** ligne à frais sans sa `FEE-` passe aussi) → `422 WISE_DUPLICATE_CURRENCY_FILE` (deux fichiers de même devise : `details: { currency, filenames }`) → `422 PROVIDER_CURRENCY_ACCOUNT_MISSING` → `409 PROVIDER_CURRENCY_DUPLICATE` → `409 BANK_ACCOUNT_CLOSED` → `422 BANK_IMPORT_DUPLICATE_FILE` (un relevé déjà importé : `details: { existingImportId, existingFilename }`, le premier trouvé dans l'ordre de l'envoi — les autres ne sont pas nommés —, par le nom sous lequel il l'a été — l'entrée CSV pour un relevé venu d'un zip, sans le nom du zip, que `bank_imports` ne garde pas). Un verrou de compte tenu rend `409 RECONCILIATION_ACCOUNT_LOCKED`. Réponse `201` : `{ "account", "files": [{ "filename", "archive" | null, "currency", "bankAccountId", "importId" | null, "rows", "inserted", "duplicates", "openingBalance", "closingBalance", "warnings": [{ "code": "gap", "expected", "found", "previousImportId" }] }], "ignoredEntries": [{ "archive", "entry" }] }` — `rows` = lignes lues du fichier (`inserted + duplicates`), `archive` = le zip d'où il vient (`null` à part), `ignoredEntries` toujours présent (vide sans zip). Un fichier accepté a eu son solde courant contrôlé ligne à ligne (le lecteur refuse sinon, `WISE_CSV_RUNNING_BALANCE_BREAK`). `importId` est `null` pour un fichier dont toutes les lignes étaient connues. L'avertissement **`gap`** dit qu'un relevé ne prolonge pas le précédent du compte : ni chevauchement de son **premier jour** avec un relevé du compte, et la clôture du relevé à solde précédent (`expected`) diffère de son ouverture (`found`) ; l'import passe. Chaque entrée créée est un import `CSV` ordinaire, avec ses soldes d'ouverture et de clôture et la période du fichier, tracé `bank_import.created` ; l'import entier est tracé `wise_import.created`. Les transactions portent `providerType` (le préfixe de l'identifiant Wise : `TRANSFER`, `CARD`, `FEE-TRANSFER`, `CONVERSION_ORDER`…), la contrepartie (`Merchant`, sinon le bénéficiaire d'un débit ou le payeur d'un crédit) et son IBAN quand le numéro de compte en a la forme (sinon le numéro va au libellé).

**Le zip de Wise, tel que téléchargé**. Un champ `file` dont les octets commencent par la signature du zip (`PK\x03\x04`, ou `PK\x05\x06` d'une archive vide) est lu comme une **archive**, quel que soit son nom ou son type annoncé ; les autres restent des CSV. L'archive est remplacée, à sa place dans le formulaire, par ses CSV, qui suivent ensuite le chemin d'un fichier à part (même devise deux fois, compte manquant, doublons, empreinte des octets CSV : un relevé importé à part puis dans son zip est refusé `BANK_IMPORT_DUPLICATE_FILE`). Un zip et des CSV dans la même requête sont admis.
- **Entrées lues** : les fichiers à la racine dont le nom finit par `.csv` (sans casse), par ordre de nom ; un dossier, une entrée dans un dossier, une autre extension (`.pdf`, `.xml`, un zip imbriqué : jamais ouvert) sont ignorés et nommés dans `ignoredEntries`. Aucun CSV : `NO_CSV` (exporter au format CSV).
- **Bornes** : au plus **64 entrées** par archive, **toutes** comptées — dossiers et entrées ignorées comprises (`TOO_MANY_ENTRIES`, `details.max`) ; deux entrées de même nom : la seconde est ignorée, sans avertissement ; taille **décompressée cumulée** de toutes les archives de la requête au plus la taille maximale du corps de l'import bancaire, comptée sur les octets produits et non sur la taille déclarée (`TOO_LARGE`, `details.maxBytes`).
- **Chemins** : un nom absolu, sortant de la racine par `..`, avec une barre oblique inverse ou un deux-points refuse l'archive (`UNSAFE_PATH`, `details.entry`) ; une entrée retenue chiffrée (`ENCRYPTED`) ou d'une méthode autre que *stored* ou *deflate* (`UNSUPPORTED_COMPRESSION`) aussi ; archive illisible ou CRC faux : `UNREADABLE`. Ordre : ouverture, nombre d'entrées, puis entrée par entrée (chemin sur toutes, chiffrement et méthode sur les retenues), puis lecture, puis `NO_CSV`.
- **Tout ou rien** : un relevé refusé dans un zip (`WISE_CSV_INVALID` ou `WISE_CSV_FEES_NOT_SEPARATED`, `details.archive` = le zip) refuse toute la requête.
- **Ce qui se relit** : le compte rendu complet (`archive`, `rows`, `ignoredEntries`) n'est rendu **qu'à l'envoi** ; un nouvel envoi du même zip est refusé `BANK_IMPORT_DUPLICATE_FILE`. Chaque import créé se relit ensuite par `GET /api/v1/bank-imports/{importId}` (clé `read` admise), dont `filename` est le nom de l'entrée CSV — sans le nom de l'archive ni les entrées ignorées. La trace `wise_import.created`, qui porte tout, n'est lisible qu'à l'écran (le journal d'audit est fermé aux clés, § 4).

```sh
# clé read-write requise
curl -X POST \
     -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     -F "account=Wise Exemple" \
     -F "file=@statement_2020-01-01_2020-12-31_csv.zip" \
     https://kesh.example.ch/api/v1/wise-imports
# 201
# { "account": "Wise Exemple",
#   "files": [ { "filename": "statement_1234_CHF_2020-01-01_2020-12-31.csv",
#                "archive": "statement_2020-01-01_2020-12-31_csv.zip",
#                "currency": "CHF", "bankAccountId": 7, "importId": 31,
#                "rows": 10, "inserted": 10, "duplicates": 0, … }, … ],
#   "ignoredEntries": [] }
```

**L'écran Wise** *(depuis la v0.20.0)*. L'écran *Mensuel* → *Wise* appelle cette route : un envoi par geste, avec le zip de Wise tel quel ou plusieurs CSV (un champ `file` chacun), et montre le compte rendu par fichier (`files[]`, `ignoredEntries`) et l'avertissement `gap` ; un refus de doublon s'y dit par `details.existingFilename`. Les réglages Wise d'un compte bancaire se posent à l'écran *Comptes bancaires* par `POST /bank-accounts` et `PUT /bank-accounts/{id}`, objet `wise: { "account", "feeAccountId" | null }` (au `PUT`, `wise: null` les retire). L'écran appelle aussi la revue et l'acceptation des transactions Wise (`GET /api/v1/wise/review`, `POST /api/v1/wise/accept`, ci-dessous) : exercice, propositions à cocher (les lignes d'un `card_group` en sous-lignes, par `lines`), écarts et lignes « à examiner », acceptation par paquets de 500, dont les corps ne portent que les champs du corps de chaque proposition (les champs d'affichage, admis par le serveur, ne sont pas renvoyés ; pas de `transaction`).

### Le rapprochement d'un compte Wise — `GET /api/v1/wise/review`, `POST /api/v1/wise/accept`

*(depuis la v0.20.0.)* Après l'import, **`GET /api/v1/wise/review?account=<libellé>&fiscalYearId=<id>`** (Comptable et Administrateur, toute clé ; lecture seule) propose ce qu'il faut écrire ou rattacher pour les transactions **en attente** des soldes du compte Wise, datées dans l'exercice : `{ account, fiscalYearId, proposals, gaps, toReview, counts }`. Refus : `404 PROVIDER_ACCOUNT_NOT_FOUND`, `404 FISCAL_YEAR_NOT_FOUND`. Rien n'est écrit : une proposition s'accepte, jamais d'office.

- **Propositions** (`type`) : `fee` (ligne `FEE-…` au compte de frais du solde), `conversion` (les deux moitiés d'une conversion, même identifiant Wise : **une** écriture au CHF de Wise quand un côté est en francs, deux par le compte de conversion de la société sinon), `link_entry` (versement Stripe ou virement dont l'autre côté est déjà passé — une seule écriture déjà rapprochée d'une transaction d'un autre compte bancaire, à 5 jours au plus, qui ne nomme pas une **autre** transaction Wise du même genre, ci-dessous), `rule` (première règle d'affectation qui correspond ; contrepartie en CHF ou dans la devise de la transaction), et **`card_group`** : un **paiement par carte converti** (une de ses lignes porte le segment de conversion vers le CHF du relevé), dont les lignes `CARD-<id>` de chaque solde et `FEE-CARD-<id>` sont regroupées en `{ bankTransactionIds, ruleId, counterpartyAccountId }` — **une** écriture : la charge au montant du marchand, chaque solde Wise crédité de sa part, frais compris (cours mensuel retenu pour un solde en devise), le **frais** (`FEE-CARD-<id>`) au débit du **compte de frais** du solde qui le porte (`feeAccountId` du compte bancaire, contrôlé comme pour une proposition `fee` ; au même cours, avec le montant en devise quand le compte de frais est tenu dans la devise du solde), et la seule différence de change sur le compte de perte ou de gain de change de la société. Un paiement dont un solde porte un frais **sans compte de frais** n'est pas proposé (`fee_account_missing`, ci-dessous) : aucun compte n'est deviné. Chaque proposition montre `transaction` (et `otherTransaction`, `entry` selon le genre). Un `card_group` de la revue porte aussi, pour l'affichage, `lines` (le résumé de chaque ligne, de la forme de `transaction`, dans l'ordre de `bankTransactionIds`, la principale en tête) et `merchantAmount` (montant du marchand en CHF, deux décimales, chaîne) ; le corps de l'acceptation n'en a pas besoin et les ignore.
- **À examiner** (`toReview[].code`) : `already_posted` (`details: { journalEntryId }` — la règle commune des prestataires, la même que pour PayPal et Stripe, ci-dessous), `fee_account_missing`, `no_rule`, `ambiguous_link` (plusieurs écritures possibles, nommées dans `entries`), `stripe_payout_unmatched` (versement Stripe sans l'écriture de son versement ; jamais une règle ; quand cette écriture existe au-delà de la fenêtre de 5 jours, le motif est `already_posted`), `card_group_no_rule` (aucune règle de contrepartie en CHF ; `details.merchantAmount`), `card_group_unsupported` (`details.reason`, dont `merchant_scale`), `fee_account_missing` porté par un **paiement groupé** (le motif commun d'un frais sans compte de frais : un solde du paiement porte un `FEE-CARD-<id>` et son compte bancaire n'a pas de `feeAccountId` ; `details.bankAccountIds`, ces soldes, avec `cardId`, `bankTransactionIds`, `lines` et `merchantAmount` comme les motifs `card_group_*` : régler le compte de frais, puis relire la revue), `card_group_statements_missing` (un solde du compte Wise sans ligne dans le paiement peut en avoir une qui n'est pas encore importée : une conversion partielle, sans son autre ligne, ressemble à une conversion totale ; exigé du solde **en CHF** toujours, d'un solde en devise quand ses relevés encadrent la date sans se suivre ; `details.missingBankAccountIds` et `details.missingCurrencies` — la devise de chaque solde, rang pour rang — : importer le relevé de ce solde, ou traiter la ligne à la main). Les cinq motifs `card_group_*` portent `details.cardId`, `details.bankTransactionIds` et `details.lines` (les résumés des lignes, comme `lines` d'un `card_group`). La date est **couverte** quand un relevé du solde la contient, ou quand le premier relevé qui la suit prolonge sans écart le relevé à solde qui la précède (son ouverture égale la clôture de celui-ci) : la période d'un relevé importé va de sa première à sa dernière transaction, et c'est la continuité des soldes qui atteste qu'aucune ligne n'a été sautée entre deux relevés ; un paiement daté après le dernier relevé du solde en CHF reste « à examiner » jusqu'à l'import du suivant. `card_group_partly_posted` (une ligne du paiement, en attente, est déjà comptabilisée : ci-dessous, *Une transaction Wise n'est écrite qu'une fois*), `card_group_partly_reconciled` (une **ligne de carte** du même paiement, `CARD-<id>`, est **déjà rapprochée**, sur un solde du compte Wise — une part importée d'abord et passée seule ; `details.reconciledBankTransactionIds`, `details.journalEntryIds` : défaire ce rapprochement, puis accepter le paiement entier, ou finir à la main). Un frais `FEE-CARD-<id>` déjà rapproché ne bloque rien : passé seul au compte de frais, il n'est pas dans le groupe des lignes en attente, que l'écriture crédite sans lui ; de même, un frais importé après le groupe, par un second fichier du **même** solde que la carte, se propose seul (`fee`), en écriture de frais à part, que le groupe n'a pas comptée. Ce motif ne vaut que pour un **groupe** : la **ligne de carte seule** d'un paiement converti, hors groupe (la part en CHF, sans segment, d'une partielle dont la part en devise a déjà été écrite par un groupe, puis importée par un second export), suit le classement ligne à ligne et se propose par `rule`, au montant de sa seule part — comme une ligne reprise à la main. Ainsi un paiement peut finir en **deux écritures**, mais **aucun montant n'est compté deux fois** : chaque écriture ne porte que les lignes qu'elle rapproche, et, quand seule la ligne CHF est à part, leur somme est celle de l'écriture unique (charge au montant du marchand, parts des soldes, frais au compte de frais, différence de change) ; quand le frais est écrit à part, il va au compte de frais comme dans l'écriture unique, et la conversion en deux morceaux peut ajouter un centime d'arrondi, sans qu'aucune écriture soit fausse ; la revue peut en revanche proposer une **première écriture incomplète**. **Limites** : un solde en devise dont aucun relevé n'encadre la date (rien d'importé après elle, ou rien avant) n'est pas exigé — sinon un solde dormant, ou ouvert après la date, mettrait tout paiement « à examiner » — : une partielle sur **deux soldes en devise** dont l'un n'est pas encore importé se propose sans lui (écriture au montant de la seule part présente), et sa part arrivée ensuite passe « à examiner » (`card_group_partly_reconciled`). La **continuité** des soldes (l'ouverture d'un relevé égale à la clôture du précédent) est tenue pour preuve qu'aucune ligne n'a été sautée : des lignes non importées qui s'annulent (une recharge et une dépense du même montant, ou un solde resté à zéro de part et d'autre) n'y paraissent pas, et le paiement se propose sans elles ; de deux relevés d'un solde commençant le même jour, seul le premier importé est jugé. À l'inverse, un solde en devise dont les relevés **encadrent la date sans se suivre** (exports épars d'un solde peu utilisé) met « à examiner » **tout** paiement daté entre eux, même sans rapport avec ce solde : importer le relevé qui comble l'intervalle, ou traiter la ligne à la main.
- **Une transaction Wise n'est écrite qu'une fois** (règle commune des prestataires) : une transaction **déjà comptabilisée** — une écriture non contre-passée, hors règlement, porte sur le compte du plan de son solde un mouvement égal à son montant (signé : le débit et le crédit d'un même identifiant ne se confondent pas ; dans la devise du solde), est rapprochée d'une transaction d'**un autre compte bancaire** de sens contraire, **et nomme la transaction** — son libellé porte l'identifiant Wise de la transaction (mot entier, casse ramenée aux majuscules), comme celui qu'écrit l'acceptation (`Wise <compte> · <type> · <identifiant>`, `Frais Wise <devise> · <identifiant>` ; les deux moitiés d'une conversion portent le même) ; ou, par prudence et à défaut d'une écriture qui la nomme, son libellé ne porte **aucun** identifiant Wise **du même genre** (le préfixe : `TRANSFER`, `CARD`, `BALANCE`, `FEE-TRANSFER`… ; une carte citée au libellé d'une écriture de virement ne compte pas) et aucune transaction de ce solde ne lui est rapprochée ; **ou bien** *(depuis la v0.30.0, #2302)* une écriture du même mouvement, sans être rapprochée de l'autre côté, porte l'identifiant de la transaction à son libellé et n'est rapprochée d'**aucune** transaction de ce solde (passée à la main, pas encore rattachée ; elle passe avant l'écriture sans identifiant) — passe « à examiner » sous `already_posted` au lieu de la proposition `fee`, `rule`, `conversion` ou `card_group` qui l'écrirait une seconde fois, et avant les motifs `no_rule`, `fee_account_missing` et `stripe_payout_unmatched` ; une moitié de conversion déjà comptabilisée ne reçoit pas non plus l'écart `conversion_half_missing` — deux candidates au rattachement restent `ambiguous_link`, qui n'écrit rien ; une ligne d'un paiement par carte converti déjà comptabilisée retire le groupe des propositions, ses autres lignes allant « à examiner » sous `card_group_partly_posted` (motif porté par la première d'entre elles, la principale si elle n'est pas comptabilisée ; `details` : `cardId`, `bankTransactionIds` et `lines` des autres lignes, `postedBankTransactionIds` les lignes déjà comptabilisées, `journalEntryIds` leurs écritures : rattacher chacune à son écriture, finir les autres à la main). Un virement ou un versement Stripe dont l'écriture déjà passée est la seule candidate de la fenêtre de 5 jours reste proposé en `link_entry` vers elle, sans nouvelle écriture, et vers elle seule : quand l'écriture déjà passée n'est pas la seule candidate de la fenêtre, aucune autre n'est proposée (`already_posted`), et l'acceptation d'un `link_entry` vers une autre écriture est périmée (`PROVIDER_PROPOSAL_STALE`, `entry_changed`) ; la fenêtre de 5 jours borne la proposition, non l'acceptation, qui ne permet rien de plus que `POST /reconciliation/transactions/{id}/link-entry` ; typiquement, un virement Wise vers la banque rattaché des deux côtés puis détaché côté Wise par `…/cancel`. Une écriture qui nomme **un autre** virement (et non celui-ci) n'est jamais l'autre côté de celui-ci, ni à la revue ni à l'acceptation d'un `link_entry` (`PROVIDER_PROPOSAL_STALE`, `details.reason: entry_changed`) : deux virements du même montant ne se confondent pas. **Un virement entre deux comptes Wise** *(depuis la v0.23.0)*, accepté d'abord du côté qui l'envoie, a une écriture qui nomme l'envoi ; quand Wise donne à la réception un **autre** identifiant, celui de l'envoi n'est pas, pour la réception, le nom d'un autre virement : il est la clé d'une transaction rapprochée de l'écriture depuis un autre compte bancaire, et aucune transaction d'un compte bancaire lié au compte du plan de la réception ne le porte. La revue de l'autre compte propose donc `link_entry` vers cette écriture (au-delà des 5 jours, `already_posted`), et une proposition `rule` de la réception, lue avant que l'envoi soit écrit, est refusée `PROVIDER_TRANSACTION_ALREADY_POSTED` sans rien écrire ; jusqu'à la v0.22.0, la revue proposait la règle de la réception, et son acceptation écrivait le virement une seconde fois. Sous deux identifiants, l'écriture ne dit pas laquelle de deux réceptions du même montant, dans la fenêtre de 5 jours, est l'autre côté, ni si une réception venue d'ailleurs l'est : chacune reçoit `link_entry` (la règle de chacune est refusée), et c'est le client qui choisit — vérifier la contrepartie avant d'accepter ; la première acceptée prend la place, l'autre revient à sa règle. Sous le même identifiant des deux côtés, l'écriture nomme la réception, comme avant. Une écriture passée à la main qui cite un identifiant Wise n'est pas une vente : la revue Wise ne rend jamais `sale_without_receipt`. **Limite** : un identifiant Wise qui n'a pas la forme `PRÉFIXE-chiffres` n'est jamais lu au libellé ; sa transaction n'est jamais nommée, et seul le repli prudent la garde.
- **Écarts** (`gaps[].code`) : `conversion_half_missing`, `fee_without_origin` (ligne `FEE-x` sans `x` sur le même solde), `balance_gap` (relevé qui ne prolonge pas le précédent du solde, règle de l'import ; `details: { bankAccountId, importId, date, currency, expected, found, previousImportId }`).
- **`sameAmountReceived[]`** *(depuis la v0.28.0)* : la règle commune des revues de prestataires (forme et conditions, § *Rapprocher un compte PayPal*, plus haut) ; pour Wise, elle porte sur les propositions `rule` dont la contrepartie est un compte bancaire. Les `fee`, `conversion`, `link_entry` et `card_group` n'en portent jamais. Information : rien n'empêche d'accepter.

**`POST /api/v1/wise/accept`** (Comptable et Administrateur, clés `read-write`) : corps `{ "account", "proposals": [ … ] }`, chaque proposition sous la forme de la revue (champs d'affichage facultatifs) ; réponse `200 { accepted: [{ type, bankTransactionIds, journalEntryIds }], failed: [{ bankTransactionId, errorCode, details }] }` (*patron batch*). `400` pour un corps vide, mal formé, de plus de 500 propositions ou portant deux fois la même transaction ; `404 PROVIDER_ACCOUNT_NOT_FOUND`. Un compte bancaire du lot change pendant l'acceptation : le serveur rejoue tout le lot, trois fois au plus, puis rend un `409 OPTIMISTIC_LOCK_CONFLICT` **global** *(depuis la prochaine release planifiée)*, sans rien écrire : relisez la revue et renvoyez. Chaque proposition est **rejugée** sous les verrous : changée depuis la revue → `failed[]` `PROVIDER_PROPOSAL_STALE` (`details.reason`, dont `card_group_changed`, `rule_no_longer_matches`, et `card_group_statements_missing` — avec `details.missingBankAccountIds` et `details.missingCurrencies` — ou `card_group_partly_reconciled` — avec `details.reconciledBankTransactionIds` et `details.journalEntryIds` —, ou `fee_account_missing` — un solde du paiement porte un frais sans compte de frais, `details.bankAccountIds`, rien n'est écrit — : seuls ces champs du motif sont repris de la revue, ni `lines`, ni `cardId`, ni `bankTransactionIds`) ; une proposition `fee`, `rule`, `conversion` ou `card_group` pour une transaction **déjà comptabilisée** (la règle de `already_posted`, rejugée sous les verrous ; pour un `card_group`, chacune de ses lignes) → `PROVIDER_TRANSACTION_ALREADY_POSTED` (`details: { journalEntryId }`, nommée par la première transaction de la proposition), rien n'est écrit ; les autres refus gardent leurs codes (`RATE_UNAVAILABLE`, `FX_ACCOUNT_INVALID`, `FX_LINE_ROUNDS_TO_ZERO` — comme pour PayPal —, `COUNTERPARTY_CURRENCY_MISMATCH`, `PERIOD_LOCKED`, …). Tracée `provider.proposal_accepted` par proposition, sous l'acteur.

**Ce qu'on n'accepte pas se traite à la main**, en plusieurs appels : la proposition reste en attente et reparaît à la revue suivante ; une ligne se traite par une écriture (`POST /journal-entries`, ligne en devise comprise) puis son rattachement (`POST /reconciliation/transactions/{id}/link-entry`), une écriture par ligne. **Annuler** une ligne d'un paiement par carte groupé (`POST /reconciliation/transactions/{id}/cancel`) contre-passe l'écriture et remet en attente **toutes** ses lignes.

### Le compte Stripe et l'import de son rapport — `POST /api/v1/stripe-imports`

*(depuis la v0.20.0.)* Un compte bancaire de Kesh peut être le **solde, dans une devise, d'un compte Stripe**, par les mêmes routes et les mêmes gardes que PayPal : `POST /bank-accounts` et `PUT /bank-accounts/{id}` prennent un objet facultatif `stripe: { "account": "Stripe boutique", "feeAccountId": 42 | null, "payoutBankAccountId": 7 | null }`. `account`, `feeAccountId` et toutes les gardes (compte du plan obligatoire et admis en devise, un compte bancaire par devise et par compte Stripe, compte de frais, compte « en usage ») sont **ceux de PayPal**, avec les mêmes codes `PROVIDER_*` ; deux prestataires ensemble (`stripe` avec `paypal` ou `wise`) sont refusés (`400 VALIDATION_ERROR`), et `payoutBankAccountId` n'existe que pour Stripe (refusé dans `paypal` et dans `wise`, `400 VALIDATION_ERROR`). Au `PUT`, `stripe` **absent garde** les réglages, `null` les retire ; `paypal: null` ou `wise: null` ne retire pas un compte Stripe. ⚠️ Un objet `stripe` **remplace** l'objet entier : un `PUT` dont `stripe` omet `payoutBankAccountId` **efface** la destination (renvoyer l'objet complet pour la garder).

`payoutBankAccountId` désigne le **compte bancaire où Stripe verse** (un compte Wise, une banque…), facultatif : sans lui, les versements attendront d'être examinés. Il doit être un compte de la société, non archivé ni clos, **ni carte de crédit**, **sans prestataire Stripe ni PayPal**, dont le compte du plan est **dans la même devise** que le solde Stripe ; sinon `400 STRIPE_PAYOUT_ACCOUNT_INVALID` (`details: { bankAccountId, reason }`, `reason` ∈ `not_found`, `archived`, `closed`, `credit_card` *(depuis la prochaine release planifiée)*, `stripe`, `paypal`, `currency`). Il se change **même quand le compte Stripe porte des transactions** (il n'agit que sur les écritures à venir) ; le libellé, le compte du plan, le prestataire et le retrait des réglages ne se changent plus alors (`409 PROVIDER_ACCOUNT_IN_USE`). Un `PUT` qui **ne change pas** la destination (ni le compte du plan) ne la rejuge pas : un renommage passe même si la destination a été archivée ou close depuis ; elle se relit à l'usage. Le compte désigné peut changer ensuite (archivé, clos, devenu compte Stripe ou PayPal, relié à un compte du plan d'une autre devise), et ses propres routes ne s'y opposent pas : la revue et l'acceptation des versements le **rejugent** par la même règle (versement « à examiner » sous `payout_account_missing`, au motif nommé ; à l'acceptation, refus `PROVIDER_PROPOSAL_STALE` pour un compte archivé, `BANK_ACCOUNT_CLOSED` pour un compte clos, `STRIPE_PAYOUT_ACCOUNT_INVALID` pour un compte Stripe, PayPal ou d'une autre devise, ci-dessous) ; l'import ne s'en sert pas. La réponse d'un compte bancaire porte `stripe` (`{ account, feeAccountId, payoutBankAccountId }` ou `null`) à côté de `paypal`, et `provider` vaut `"stripe"`.

Un compte Stripe **ne reçoit ni relevé bancaire ni règlement de facture** : les refus `BANK_ACCOUNT_IS_PROVIDER` de PayPal valent pour lui, ceux de la réconciliation générique compris *(depuis la v0.24.0)*, et son solde d'ouverture en devise est refusé comme celui d'un compte PayPal.

**`POST /api/v1/stripe-imports`** (multipart : `file`, le rapport Stripe « Itemized payout reconciliation » en CSV ; `account`, le libellé du compte Stripe) importe le rapport d'un geste, **ventilé par devise**, par le même cœur que l'import PayPal (verrous des comptes, empreinte de fichier, doublons, un seul compte rendu). Comptable et Administrateur, clés `read-write` admises ; **aucune écriture n'est passée**. Chaque ligne donne une transaction pour son **brut** (si non nul) et une pour ses **frais** (si non nuls, de signe opposé au champ `fee` ; identifiant `<balance_transaction_id>:FEE`) ; chaque **versement** donne une transaction de `− Σ net` de ses lignes dans le fichier (identifiant : le versement), quand cette somme n'est pas nulle. ⚠️ Un rapport **filtré** par catégorie dans Stripe donne un versement faux que rien ne contrôle à l'import : ne pas le filtrer. Le **libellé** (`details`) de chaque transaction suit un format fixe, calqué sur les libellés tenus à la main dans un tableur, identifiants cherchables : `<Encaissement si catégorie = charge, sinon la catégorie> Stripe de <brut> <DEVISE> -<frais>=<net> <DEVISE> BRUT - <balance_transaction_id> (<created>- <description>) - <versement>` (montants tels que lus ; le signe de `-<frais>` est littéral) ; la transaction de frais le préfixe par « Frais Stripe · » ; celle du versement dit « Versement Stripe <versement> <Σ net> <DEVISE> ». Une transaction dont l'identifiant est déjà sur le compte est ignorée et comptée : un rapport par devise puis le rapport de toutes les devises de la même période ne doublent rien. **Ordre des refus**, rien d'écrit : `400 VALIDATION_ERROR` → `404 PROVIDER_ACCOUNT_NOT_FOUND` → `422 STRIPE_CSV_INVALID` (`details.reason` : code du lecteur, avec `columns` ou `lines` ; sans `source_id` ni `charge_id`, `columns` vaut `["source_id|charge_id"]` et `details.hint` dit d'ajouter la colonne dans Stripe) → `422 PROVIDER_CURRENCY_ACCOUNT_MISSING` → `409 PROVIDER_CURRENCY_DUPLICATE` → `409 BANK_ACCOUNT_CLOSED` → `422 BANK_IMPORT_DUPLICATE_FILE`. Réponse `201` : `{ "account", "currencies": [{ "currency", "bankAccountId", "importId" | null, "inserted", "duplicates" }], "payouts": [{ "payoutId", "currency", "lines", "net" }] }`. Chaque entrée créée est un import `CSV` ordinaire (soldes d'ouverture et de clôture `null`), tracé `bank_import.created` ; l'import entier est tracé `stripe_import.created`.

**Revue et acceptation Stripe** *(depuis la v0.20.0.)*. **`GET /api/v1/stripe/review?account=<libellé>&fiscalYearId=<id>`** (Comptable et Administrateur, clés `read` admises ; **n'écrit rien**) rend `{ "account", "fiscalYearId", "proposals", "gaps", "toReview", "counts", "sameAmountReceived" }` (ce dernier : voir plus bas) pour les transactions **en attente** des soldes du compte Stripe datées (`booking_date`, jour de la transaction dans le rapport) dans l'exercice ; refus `404 PROVIDER_ACCOUNT_NOT_FOUND`, `404 FISCAL_YEAR_NOT_FOUND`. Propositions (`type`, plus `transaction`, montants en chaînes décimales) : **`link_entry`** `{ bankTransactionId, journalEntryId }` — une charge (`charge`, montant > 0) vers l'**unique** écriture de vente de l'exercice dont le libellé porte son identifiant (`ch_…` ou `py_…`, mot entier, casse comprise ; clé : `source_id`, à défaut `charge_id` ; les identifiants Stripe lus dans un libellé sont les `ch_…`, `py_…` et `po_…`, ce dernier la clé d'un versement), au débit du compte du plan du **même** solde, de mouvement en devise égal au brut, non rattachée — `entry` montre l'écriture ; **`fee`** `{ bankTransactionId, feeAccountId }` — un frais (`<id>:FEE`, ou catégorie `fee`) quand le solde a un compte de frais ; **`payout`** `{ bankTransactionId, payoutBankAccountId, payoutAccountLabel }` — un versement ordinaire, quand le compte de versement réglé est utilisable (non archivé, ouvert, ni carte de crédit, ni Stripe ni PayPal, lié à un compte du plan de la devise du solde : la règle du réglage, **rejugée à chaque revue**, car le compte désigné peut avoir changé depuis). Écarts (`gaps`, `code`, `transaction`, `entries`, `details`) : `receipt_without_sale`, `amount_or_currency_mismatch`, `sale_without_receipt`, `payout_total_mismatch` (`details: { payoutId, expected, found }` — un versement dont les lignes importées ne font pas le montant, typiquement importé en deux fichiers), `payout_without_receipt` (`details: { payoutId, journalEntryId, payoutBankAccountId }` — versement rapproché dont l'écriture n'est pointée par aucune transaction d'un autre compte bancaire : relevé de réception pas encore importé ou rattaché). À examiner (`toReview`) : `ambiguous_sale`, `fee_account_missing`, `refund` et `other_category` (`details.category` : `payout_reversal`, litige…), `payout_reversal` et `payout_not_negative` (versement à retour de versement, ou de montant ≥ 0), `payout_account_missing` (`details: { payoutId, reason }`, `reason` ∈ `not_set` — aucun compte de versement réglé —, `not_found`, `archived`, `closed`, `credit_card`, `stripe`, `paypal`, `currency` — les motifs de `STRIPE_PAYOUT_ACCOUNT_INVALID` —, `not_configured` — sans compte du plan), `already_posted` (`details: { journalEntryId }` — la règle commune des prestataires, la même que pour PayPal : la transaction est **déjà comptabilisée**, une écriture non contre-passée, hors règlement, porte sur le compte du plan du solde un mouvement égal à son montant, signe compris. Cette écriture est la première trouvée dans cet ordre, et, à chaque rang, la plus proche par la date, puis la plus ancienne. **(1)** Elle est rapprochée d'une transaction d'**un autre compte bancaire** de sens contraire, et son libellé porte la clé de la transaction. **(2)** *(depuis la v0.30.0, #2302)* Elle n'est rapprochée d'**aucune** transaction de ce compte bancaire, ni de l'autre côté, et son libellé porte cette clé : un versement ou des frais passés à la main, pas encore rattachés. **(3)** Par prudence, elle est rapprochée de l'autre côté, d'aucune transaction de ce compte bancaire, et son libellé ne porte **aucun** identifiant du genre de la clé : elle vaut alors pour toute transaction de ce montant de ce compte. La **clé** est un mot entier, casse comprise : pour un versement, son `po_…`, qu'écrit l'acceptation (`Versement Stripe po_… <montant> <devise>`) ; pour des frais, l'objet lié de leur ligne — `ch_…` ou `py_…` pour les frais d'une charge ou d'un paiement, `po_…` pour les frais d'un versement —, jamais le `txn_…` ; l'écriture de leur acceptation ne porte pas d'ordinaire le `ch_…` ou le `py_…`. Au rang (3), les identifiants comptés dépendent de la clé : pour une clé `po_…` (un versement, ou les frais d'un versement), seul un `po_…` compte (un `ch_…` ou un `py_…` cité au libellé ne compte pas) ; pour une clé `ch_…` ou `py_…` (les frais d'une charge ou d'un paiement), tout identifiant Stripe compte, `po_…` compris ; pour une transaction sans clé d'un genre connu, aucun identifiant ne compte ; deux versements du même montant sur le même solde ne se confondent donc pas : seul celui que l'écriture nomme est `already_posted`, l'autre reste proposé ; typiquement un versement dont le côté Stripe a été détaché par `…/cancel` alors que la réception restait rattachée. Il remplace, **avant tout autre motif**, la proposition `fee` ou `payout` — ou tout autre motif ou écart du frais ou du versement (`fee_account_missing`, `payout_account_missing`, `payout_reversal`, `payout_not_negative`, `payout_total_mismatch`) — qu'aurait reçu la transaction ; jamais `link_entry`, qui n'écrit pas ; la transaction se rattache à cette écriture par `…/link-entry`, **sans** nouvelle écriture). **`POST /api/v1/stripe/accept`** (Comptable et Administrateur, clés `read-write`) prend `{ "account", "proposals": [ … ] }` — les propositions de la revue, renvoyées telles quelles ; types admis `link_entry`, `fee`, `payout`, tout autre → `400 VALIDATION_ERROR` — et rend `{ "accepted": [{ "type", "bankTransactionIds", "journalEntryIds" }], "failed": [{ "bankTransactionId", "errorCode", "details" }] }` (*Pattern batch* : `400` pour un corps vide, mal formé, de plus de 500 propositions ou portant deux fois la même transaction ; tout le reste par proposition, en `200`). Chaque proposition est **rejugée** sous les verrous des comptes (ceux des transactions, ceux de leurs contreparties et les comptes de versement réglés) : une proposition qui ne tient plus → `PROVIDER_PROPOSAL_STALE` (`details.reason` : `transaction_not_pending`, `kind_changed`, `entry_linked`, `entry_changed`, `provider_settings_changed` — compte de frais ou de versement changé, y compris quand `payoutBankAccountId` du corps n'est plus celui des réglages —, `payout_account_archived`, `payout_total_mismatch`, `payout_reversal`, `payout_not_negative`) ; une proposition `fee` ou `payout` pour une transaction **déjà comptabilisée** (la règle de `already_posted`, rejugée sous les verrous) → `PROVIDER_TRANSACTION_ALREADY_POSTED` (`details: { journalEntryId }`), rien n'est écrit ; compte de versement clos → `BANK_ACCOUNT_CLOSED` ; compte de versement qui est une carte de crédit, devenu un compte Stripe ou PayPal, ou lié à un compte du plan d'une autre devise que le solde → `STRIPE_PAYOUT_ACCOUNT_INVALID` (`details: { bankAccountId, reason }`, `reason` ∈ `credit_card`, `stripe`, `paypal`, `currency`), sans écriture ; cours mensuel absent → `RATE_UNAVAILABLE` ; montant qui s'arrondit à 0 en devise principale → `FX_LINE_ROUNDS_TO_ZERO`, comme pour PayPal. Un compte bancaire du lot change pendant l'acceptation : le serveur rejoue tout le lot, trois fois au plus, puis rend un `409 OPTIMISTIC_LOCK_CONFLICT` **global** *(depuis la prochaine release planifiée)*, sans rien écrire : relisez la revue et renvoyez. Une charge se **rattache** à sa vente, sans écriture ; un frais s'écrit au journal *Banque* (compte de frais contre solde, sens selon le signe) et un versement aussi (compte du plan du compte de versement au débit, solde Stripe au crédit, montant net, deux lignes de même devise au même cours) — en devise au **cours mensuel retenu** par la société, datés de la transaction, au **libellé de la transaction** (borné à 200 caractères, la fin `… - po_…` gardée), sans code TVA (sauf, *depuis la v0.27.0*, la ligne du compte de frais d'un `fee` : § *Le code TVA de la contrepartie à l'acceptation*) ; la transaction passe rapprochée ; une trace `provider.proposal_accepted` par proposition, sous l'acteur (la clé, s'il y en a une). La **réception** d'un versement (banque ou Wise) se rattache à l'écriture du versement par `POST /reconciliation/transactions/{id}/link-entry`, comme l'autre côté d'un virement : même devise et montant opposé ; *depuis la v0.24.0* (#1596), la réconciliation générique refuse de l'**écrire** une seconde fois — écriture manuelle, éclatement, acceptation d'une proposition — tant que l'écriture du versement est rapprochée du versement, en `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (§ *Déjà comptabilisée*), y compris pour une réception détachée par `…/cancel` côté banque ; sur un compte Wise, la revue Wise la propose (`link_entry`, § *Le rapprochement d'un compte Wise*), et l'écran *Mensuel* → *Wise* l'accepte. **Une proposition qu'on n'accepte pas n'est pas perdue** : sa transaction reste en attente et la revue suivante la propose encore ; toute autre ligne à examiner que `already_posted` se traite à la main — écriture (en devise si besoin) par `POST /journal-entries`, puis `POST /reconciliation/transactions/{id}/link-entry`.

**`sameAmountReceived[]` de la revue Stripe** *(depuis la v0.28.0)* : une entrée par `payout` quand un montant identique est déjà comptabilisé sur un autre compte bancaire lié au compte du plan du compte de versement (forme et conditions, § *Rapprocher un compte PayPal*). Information : l'acceptation du versement n'en tient aucun compte, rien n'empêche d'accepter.

**L'écran et le script des boutiques Stripe** *(depuis la v0.20.0)*. L'écran *Mensuel* → *Stripe* appelle ces trois routes (import, revue, acceptation par paquets de 500, chaque proposition cochée réduite aux champs de son corps — `type`, `bankTransactionId` et `journalEntryId`, `feeAccountId` ou `payoutBankAccountId` —, sans les champs d'affichage de la revue) ; les paramètres Stripe d'un compte bancaire se posent à l'écran *Comptes bancaires* par `POST /bank-accounts` et `PUT /bank-accounts/{id}`, objet `stripe: { "account", "feeAccountId" | null, "payoutBankAccountId" | null }` (au `PUT`, absent = inchangé, `null` = retiré). Les ventes ne viennent pas de Stripe : chaque boutique passe son écriture par `POST /api/v1/journal-entries`, au **débit** du compte du plan du compte Stripe de la devise (le compte de transit ; ligne en devise : `debit`/`credit` en CHF et `foreign { amount, … }` en devise, § *Écritures en devise*), avec l'identifiant de la charge (`ch_…` ou `py_…`, celui de la colonne `source_id` du rapport) dans le libellé, mot entier. Le rapport s'exporte dans Stripe, *Rapports* → *Rapprochement des versements* (*Payout reconciliation*), rapport détaillé (*Itemized*), colonne `source_id` ajoutée, **sans filtre de catégorie**. Exemple, clé `read-write`, identifiants fictifs :

```sh
KEY=kesh_pat_…   # clé read-write
# 1. Importer le rapport (multipart)
curl -s -H "Authorization: Bearer $KEY" \
  -F "file=@stripe-2025.csv" -F "account=Stripe boutique" \
  https://kesh.example.ch/api/v1/stripe-imports
# 2. Lire la revue de l'exercice 7
curl -s -H "Authorization: Bearer $KEY" \
  "https://kesh.example.ch/api/v1/stripe/review?account=Stripe%20boutique&fiscalYearId=7"
# 3. Accepter trois propositions (charge, frais, versement)
curl -s -H "Authorization: Bearer $KEY" -H "Content-Type: application/json" \
  -d '{"account":"Stripe boutique","proposals":[
        {"type":"link_entry","bankTransactionId":612,"journalEntryId":95},
        {"type":"fee","bankTransactionId":613,"feeAccountId":64},
        {"type":"payout","bankTransactionId":618,"payoutBankAccountId":12}]}' \
  https://kesh.example.ch/api/v1/stripe/accept
```

### Télécharger les versements d'un compte Stripe — `POST /api/v1/stripe-downloads`

*(depuis la v0.20.0.)* Quand l'Administrateur a posé dans l'environnement du serveur une **clé restreinte en lecture** pour un compte Stripe (`KESH_STRIPE_<n>_ACCOUNT`, `KESH_STRIPE_<n>_KEY` ; manuel d'administration, *Télécharger les versements Stripe par l'API*), Kesh lit lui-même, par l'API de Stripe, les versements d'une période, en **tâche de fond**, sur le même socle que PayPal. Les deux routes sont **réservées aux sessions** (§4 : toute clé d'API est refusée en `403 API_KEY_OPERATION_FORBIDDEN`), rôle Comptable et plus ; l'écran *Mensuel* → *Stripe* les appelle. **Ce document les décrit pour qu'on les reconnaisse, non pour qu'un script les appelle.**

**`POST /api/v1/stripe-downloads`** — corps `{ "account": "<libellé>", "from": "AAAA-MM-JJ", "to": "AAAA-MM-JJ" }`. **Ordre des refus**, rien lancé : `403 API_KEY_OPERATION_FORBIDDEN` → `400 VALIDATION_ERROR` → `404 PROVIDER_ACCOUNT_NOT_FOUND` → `422 PROVIDER_API_NOT_CONFIGURED` → `400 PROVIDER_PERIOD_INVALID` (`reason` ∈ `from_after_to`, `future` — début après le jour de Zurich —, `too_old` — début plus de trente ans en arrière ; `details: { provider, reason, historyYears }`, ici `30`) → `409 PROVIDER_DOWNLOAD_RUNNING` (`details: { provider: "stripe", jobId, from, to }`, comme PayPal). Sinon `202 { "jobId": <entier> }`. Une fin future est ramenée au jour du jour ; **aucun plafond de durée** : la période se lit d'une seule liste, par pages de 100. Elle désigne les versements **payés** (`status=paid`) dont l'**arrivée** (`arrival_date`) tombe dans ses jours de Zurich, puis les transactions de solde de chaque versement **automatique** ; un versement manuel n'est pas lu.

**`GET /api/v1/stripe-downloads/{jobId}`** — la tâche de la société de l'appelant (sinon `404 NOT_FOUND`), forme commune aux prestataires (§ ci-dessus, `GET /paypal-downloads/{jobId}`) : `steps.total` est `null` pendant la lecture de la liste des versements, puis le nombre de versements automatiques, une étape par versement lu ; `pausedUntilSeconds` après une limitation de débit (reprise commune : `Retry-After` borné à 120 s, sinon 5, 10, 20, 40, 60 s ; six essais). `result` est la réponse `201` de `POST /stripe-imports` (`account`, `currencies`, `payouts`) plus `manualPayouts` (identifiants des versements manuels de la période, non lus, à examiner). `error.code` est un code `PROVIDER_*` du §10 — dont `PROVIDER_RESPONSE_INVALID` pour un versement dont les transactions ne font pas le montant (`details: { payoutId, expected, found }`) ou pour une ligne refusée (`details.lines`, forme des erreurs de ligne du rapport CSV, dont un identifiant trop long) —, un refus de l'import, ou `INTERNAL_ERROR` ; un échec n'écrit rien. Tâches en mémoire du serveur, une heure après leur fin, perdues au redémarrage.

Les lignes passent par la ventilation et les **doublons** de `POST /stripe-imports` (identifiant de la transaction de solde, brut ou `:FEE`, et du versement) : un rapport CSV puis un téléchargement de la même période, ou l'inverse, ou deux téléchargements, n'ajoutent rien ; relancer rend « 0 insérée ». Ce qui diffère : le nom de l'import (`Stripe API <du>…<au>`, la période lue), aucun refus `BANK_IMPORT_DUPLICATE_FILE`, la trace `stripe_download.created` (au lieu de `stripe_import.created` ; les deux ne détaillent que les cent premiers versements, et en donnent le total ; de même pour les versements manuels), et la charge liée (`charge_id`), que l'API ne rend pas (la clé du rapprochement reste `source_id`). Dans la liste `GET /bank-accounts`, `providerApi.mode` d'un compte Stripe se lit au **préfixe de la clé** : `live` pour `rk_live_…`, `sandbox` pour `rk_test_…`. Aucune clé ni l'hôte de Stripe ne sort dans une réponse.

### Documents à traiter — l'import du dossier

*(Section créée par la v0.14.0, [#685](https://github.com/guycorbaz/kesh/issues/685).)* Le dossier d'import (`KESH_INBOX_DIR`, unique par instance) se lit à la demande ; ses documents entrent dans une liste de **documents à traiter**, avec ou sans QR-code. Les routes ci-dessous sont réservées au rôle **Comptable** (et Administrateur), ouvertes aux clés selon la portée (§4) ; tout est scopé à la société de l'utilisateur.

**`POST /api/v1/inbox-import`** — écriture (`read-write`), sans corps. Lit le dossier et rend **`200`** avec `{ accepted, failed, skipped, truncatedAt, warnings }` (`skipped` et `truncatedAt` *depuis la v0.17.6*), même si des fichiers échouent (patron *batch*). `409 INBOX_IMPORT_ALREADY_RUNNING` si un import est en cours. **Durée** : la requête est synchrone et traite tout le passage (jusqu'à `KESH_INBOX_MAX_FILES_PER_RUN` fichiers) ; *depuis la v0.17.0*, un PDF dont aucune page ne livre de QR-facture à 72 dpi est rendu une seconde fois (environ 170 dpi pour une A4), soit deux rendus par page. Si le client ferme la connexion avant la réponse, l'import s'arrête au fichier en cours : les fichiers traités sont dans la liste, les autres restent dans le dossier et sont repris au passage suivant (le fichier en cours peut y revenir en `DUPLICATE`) ; depuis la v0.17.0, le verrou de run est rendu à l'abandon.

- **`accepted[]`** : `{ importedSupplierInvoiceId, fileName, qr, qrError?, movedTo? }`. *Depuis la v0.32.0*, `movedTo` n'apparaît que si le disque a signalé une erreur à l'écriture du document archivé : le document est importé, et le fichier déposé est **gardé** dans `failed/` sous ce nom au lieu d'être supprimé. `fileName`, ici comme plus bas, est le nom enregistré (§ *Importer un relevé — l'empreinte d'aperçu*, *Nom du fichier*) ; `details.movedTo` est le nom réel du fichier. *Depuis la v0.14.0*, `qr` dit ce que le document apporte de son QR : **`present`** (données lues et stockées), **`none`** (aucune QR-facture n'a été détectée — le document peut ne porter aucun QR, un QR d'un autre usage, ou une QR-facture que la lecture n'a pas trouvée), **`unreadable`** (un QR trouvé mais inexploitable : le document entre **sans** les données du QR). `qrError` n'apparaît que pour `unreadable` : `INVALID_SPC_PAYLOAD` (QR qui n'est pas un payload SPC valide), `INVALID_IBAN` (IBAN du QR invalide), `PDF_RENDER_ERROR` (PDF que Kesh ne peut pas rendre — y compris quand la bibliothèque PDF manque, ou au-delà de `KESH_INBOX_MAX_PDF_PAGES` pages sans QR), `FIELD_TOO_LONG` (une valeur du QR dépasse la largeur de sa colonne, comptée en caractères), **`QR_AMOUNT_OUT_OF_RANGE`** (montant hors de `0.01..=999999999.99`, ou à plus de deux décimales significatives ; un montant vide reste admis). *Depuis la v0.17.0*, un document **réactivé** — retiré de la liste puis redéposé — est relu s'il n'avait aucune donnée QR : `present`, `none` ou `unreadable` (avec `qrError`) selon cette lecture ; sinon `present`. *(Jusqu'à la v0.16.x, il portait `present` ou `none` selon ce qui avait été stocké, sans être relu.)* Sa trace d'audit, `imported_supplier_invoice.reactivated`, porte `original_filename`, `file_hash` et, *depuis la v0.17.0*, `qr` (la valeur du rapport) et `qr_reread` (`true` si le fichier a été relu).
- **`failed[]`** : `{ fileName, errorCode, details? }`, le fichier déplacé dans `<dossier>/failed/` : `UNSUPPORTED_FILE_TYPE` (extension hors `pdf`/`png`/`jpg`/`jpeg`, octets incohérents avec l'extension, image non décodable), `FILE_TOO_LARGE` (`details.byteSize`, `details.maxBytes`), `SYMLINK_REJECTED`, `DUPLICATE` (même contenu déjà dans la liste ou complété), `FILE_READ_ERROR` (fichier illisible, document impossible à enregistrer, ou copie archivée d'un document retiré impossible à rétablir ; *depuis la v0.32.0*, `details.keepFile: true` : le fichier déposé peut être la seule copie, gardez-le). ⚠️ *Depuis la v0.14.0*, **`NO_QR_CODE_FOUND` n'existe plus**, et `INVALID_SPC_PAYLOAD`, `INVALID_IBAN`, `PDF_RENDER_ERROR` et `FIELD_TOO_LONG` ne sortent plus en `failed[]` — sauf `FIELD_TOO_LONG` et `INVALID_SPC_PAYLOAD`, gardés comme filets d'une insertion refusée par la base, inatteignables tant que le contrôle du QR est juste. *Depuis la v0.17.6*, **toute** entrée `failed[]` porte `details.movedTo`, le nom sous lequel le fichier a été rangé dans `failed/` (`{nom}_{8 caractères}.{ext}` : huit caractères de l'empreinte SHA-256 du contenu, ou tirés au hasard pour un échec survenu avant sa lecture ; un nom de fichier seul, sans chemin), **fusionné** aux autres champs de `details` (`FILE_TOO_LARGE` garde `byteSize` et `maxBytes`) ; et un `DUPLICATE` porte le document déjà importé : `details.existingDocumentId` (son identifiant), `details.existingStatus` (`to_complete` \| `completed` \| `discarded` : l'état lu par l'import, relu après l'échec quand le doublon naît d'une course entre deux imports) et `details.supplierInvoiceId` (la facture du document, ou `null`) ; *depuis la v0.32.0*, il porte aussi `details.keepFile: true` si la copie archivée de ce document manque ou est altérée : gardez le fichier déposé, rien n'est réparé d'office. Si le document n'a pas pu être relu après une course — document disparu entre-temps, ou relecture en erreur (journalisée par le serveur) —, ces trois champs manquent et seul `movedTo` reste. Kesh ne vide jamais `failed/`.
- **`skipped[]`** *(depuis la v0.17.6)* : `{ fileName, reason }`, les fichiers **non traités**, ni importés ni déplacés : `reason` vaut `UNSTABLE` (fichier en cours d'écriture, laissé dans le dossier et repris au passage suivant) ou `VANISHED` (fichier disparu pendant le traitement).
- **`truncatedAt`** *(depuis la v0.17.6)* : `null`, ou la limite de fichiers par passage (`KESH_INBOX_MAX_FILES_PER_RUN`) quand elle a été atteinte ; les fichiers au-delà restent dans le dossier.
- **`warnings[]`** : messages lisibles, en français (fichier en cours d'écriture ou disparu, limite de fichiers par run). ⚠️ **Déprécié depuis la v0.17.6** au profit de `skipped[]` et de `truncatedAt`, qui disent la même chose sous forme structurée ; il reste rendu, inchangé, pour les clients existants, et l'écran de Kesh ne l'affiche plus.

**`GET /api/v1/imported-supplier-invoices?status=`** — lecture. `status` obligatoire, `to_complete` \| `completed` \| `discarded` (sinon `400`). Rend la liste des documents, du plus récent au plus ancien : `id`, `status`, `supplierInvoiceId`, `fileHash`, `storagePath`, `originalFilename`, `mimeType`, `byteSize`, les champs du QR, `version`, `createdAt`, `updatedAt`. ⚠️ *Depuis la v0.14.0*, sept champs du QR deviennent **nullables** — `creditorIban`, `isQrIban`, `creditorAddressType`, `creditorName`, `creditorCountry`, `referenceType`, `currency` — et sont `null` **ensemble** pour un document sans QR (contrainte « tout ou rien » en base) ; `creditorLine1`, `creditorLine2`, `creditorPostalCode`, `creditorTown`, `referenceValue`, `amount`, `unstructuredMessage` et `billingInformation` l'étaient déjà. Un client qui lit les sept premiers comme des chaînes casse. « Le document porte un QR » se lit `creditorIban !== null`.

**`GET /api/v1/imported-supplier-invoices/{id}`** *(depuis la v0.23.1)* — lecture, réservée au rôle **Comptable** (et Administrateur). Rend **un** document, sous la **même forme** qu'un élément de la liste ci-dessus, quel que soit son statut (`to_complete`, `completed`, `discarded`) ; sans corps ni écriture. `404 IMPORTED_INVOICE_NOT_FOUND` pour un identifiant inconnu **ou d'une autre société** (les deux cas sont indistinguables). Un **ajout** : il ne change rien pour un client existant.

**`POST /api/v1/imported-supplier-invoices/{id}/discard`** — écriture (`read-write`), sans corps. **Retire le document de la liste** (`to_complete` → `discarded`), `204`. Le fichier reste conservé ; le redéposer réactive la même ligne et, *depuis la v0.32.0*, rétablit d'abord le fichier conservé s'il manque ou est altéré. Si c'est impossible, l'import le rend en `failed[]` (`FILE_READ_ERROR`, `details.keepFile: true`), le document reste `discarded` et le fichier redéposé est gardé dans `failed/`. Refus : `404 IMPORTED_INVOICE_NOT_FOUND` (inconnu ou d'une autre société), `409 IMPORT_NOT_PENDING_COMPLETION` (`details.currentStatus`). Trace `imported_supplier_invoice.discarded`, avec `iban_present` (jamais l'IBAN).

**`GET /api/v1/imported-supplier-invoices/{id}/source-document`** — lecture. Rend les octets du document, `Content-Type` = type dérivé de l'extension à l'import, `Content-Disposition: attachment` (nom d'origine, RFC 5987) et, *depuis la v0.32.0*, `X-Content-Type-Options: nosniff`. `404 SOURCE_DOCUMENT_NOT_FOUND` si le document est inconnu ou d'une autre société ; **`410 SOURCE_DOCUMENT_GONE`** si la ligne existe mais que le fichier manque ou, ⚠️ *depuis la v0.32.0*, ne correspond plus à son empreinte (`fileHash`) ; il était servi en `200` auparavant. *Depuis la v0.15.0*, un `.keshbackup` de format 2 emporte les documents et les restaure ([#503](https://github.com/guycorbaz/kesh/issues/503)) : le 410 frappe encore une restauration d'une sauvegarde de format 1 (0.14.x et avant) ou d'un dump de base, faite sans le dossier des documents, **et** toute pièce qu'une sauvegarde de format 2 n'a pas emportée — absente, altérée, illisible ou incohérente au moment de l'export, listée au manifeste sous `filesNotIncluded` et comptée par l'import dans `filesMissing`.

**`POST /api/v1/imported-supplier-invoices/{id}/complete`** — écriture (`read-write`) : crée la facture fournisseur du document, dans la même transaction que son passage `completed`. ⚠️ ***Depuis la v0.17.0*, la facture créée est un BROUILLON** (`status: "draft"`, `purchaseJournalEntryId: null`) : aucune écriture n'est passée ; une intégration la **valide** ensuite (`POST /supplier-invoices/{id}/validate`, « Le cycle d'une facture fournisseur », ci-dessous). Le lien du document porte l'origine `completion` : au `PUT` du brouillon, les règles du QR ci-dessous continuent de s'appliquer. ⚠️ *Depuis la v0.14.0*, son corps est **celui de `POST /api/v1/supplier-invoices`** (`contactId`, `supplierInvoiceNumber`, `invoiceDate`, `dueDate`, `creditorIban`, `creditorQrIban`, `paymentReference`, `expectedPaymentAmount`, `projectId`, `lines`, et, *depuis la v0.20.0*, `confirmNotDuplicate`) — le compte analytique est désormais honoré ; un client qui n'envoie pas les champs ajoutés reste accepté. *Depuis la v0.20.0*, la complétion refuse un doublon comme la création (`409 SUPPLIER_INVOICE_DUPLICATE`, `409 SUPPLIER_INVOICE_PROBABLE_DUPLICATE`, voir « Le refus des doublons », ci-dessous) ; le document reste alors à traiter. Un document déjà complété rend toujours `409 IMPORT_NOT_PENDING_COMPLETION`, jamais un refus de doublon. La réponse (`200`) est la facture créée, **mise en forme comme par `GET /supplier-invoices/{id}`**, champs de lecture calculés (lue avant la validation du geste depuis la v0.17.6).

- Document **avec** QR : IBAN ou QR-IBAN, référence et montant attendu viennent du QR. Les refus se jugent dans cet ordre : `CURRENCY_NOT_SUPPORTED` (seul le CHF est admis), `IBAN_REFERENCE_MISMATCH`, les bornes de date (`invoiceDate`, `dueDate`, en `400 VALIDATION_ERROR`), les refus de ligne en `400 VALIDATION_ERROR` (quantité nulle ou négative, prix négatif, quantité ou prix à plus de quatre décimales, taux à plus de deux décimales, plafonds, taux hors de 0 à 100, total de la facture trop élevé ; ⚠️ *depuis la v0.29.0*, ci-dessous), l'échéance antérieure à la date de la facture, puis **`400 QR_FIELDS_FROM_DOCUMENT`** : un corps qui porte l'un de ces quatre champs (non vide) est refusé, sur la ligne du document verrouillée. Viennent ensuite, dans l'ordre exact du dépôt (les contrôles de saisie du brouillon) : le compte analytique (inconnu : `404` ; archivé : `409 ILLEGAL_STATE_TRANSITION`), le fournisseur (introuvable : `404` ; contact qui n'en est pas un : `409 ILLEGAL_STATE_TRANSITION`), **ligne par ligne** (les refus de ligne de la route — quantité, prix négatif, décimales, plafonds, taux — sont déjà jugés pour toutes les lignes ; parmi les refus suivants, le dépôt juge chaque ligne en entier avant la suivante, la première ligne fautive l'emportant) `409 ILLEGAL_STATE_TRANSITION` pour le **prix nul**, `400 SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES` pour le centime (ci-dessous), puis les refus de champ de la ligne, dans cet ordre (voir « Les factures fournisseur codées ») : `400 VALIDATION_ERROR` sur `vatAmount`, puis sur `declaredBaseAmount`, `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `400 VALIDATION_ERROR` sur `vatRate`, puis sur `quantity`, et `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, les comptes de charge (`INACTIVE_OR_INVALID_ACCOUNTS` pour un compte inconnu, inactif ou d'un autre type, puis `ACCOUNT_NOT_POSTABLE` pour les comptes non imputables, nommés ensemble), `ACCOUNT_IN_FOREIGN_CURRENCY` (compte de charge en devise), le code TVA et le taux à la date, et enfin `AMOUNT_MISMATCH`, en `400` : ⚠️ *depuis la v0.29.0*, il compare au montant du QR le **brut des lignes résolues** (code, taux, forme de ligne, convention HT/TTC) — voir « Les factures fournisseur codées » ; même code, mêmes `details`. La devise et le routage IBAN se contrôlent donc avant tous les refus de ligne.
- Document **sans** QR : ni contrôle de devise (la facture est en CHF), ni contrôle de montant ; IBAN, QR-IBAN, référence et montant attendu se prennent dans le corps et se **valident comme pour `POST /supplier-invoices`** (`INVALID_PAYMENT_DETAILS`, ci-dessous).
- Communs aux deux : `404 IMPORTED_INVOICE_NOT_FOUND`, `409 IMPORT_NOT_PENDING_COMPLETION`, et les refus de `POST /supplier-invoices` (compte non imputable, échéance antérieure à la date…, et, *depuis la v0.20.0*, `409 SUPPLIER_INVOICE_DUPLICATE` et `409 SUPPLIER_INVOICE_PROBABLE_DUPLICATE`, après tous les autres). *Depuis la v0.17.0*, l'exercice, les réglages et les comptes désignés se jugent à la **validation** du brouillon, non plus à la complétion.

**Le refus des doublons.** ⚠️ **Changement de contrat, *depuis la v0.20.0*** ([#975](https://github.com/guycorbaz/kesh/issues/975)). `POST /api/v1/supplier-invoices`, le `PUT` d'un brouillon, la complétion d'un document et le repassage en brouillon d'une facture **annulée** refusent d'enregistrer deux fois la même facture fournisseur, comparée aux factures **non annulées** du même fournisseur (`contactId`) de la société :

- **même numéro du fournisseur** (`supplierInvoiceNumber`, comparé sans blancs, caractères invisibles ni casse, tirets typographiques, pleine chasse et accents décomposés ramenés à leur forme ordinaire — `"FA 2026-1"` et `"fa2026-1"` sont le même), **dans la même année civile** de la date de facture → **`409 SUPPLIER_INVOICE_DUPLICATE`**. Deux factures de même numéro de deux années civiles différentes ne sont jamais un doublon ; la limite d'un exercice comptable n'entre pas dans la règle. À la création, au `PUT` et à la complétion, ce refus **n'a pas de sortie** : un fournisseur qui recommence sa numérotation en cours d'année se distingue en ajoutant un caractère au numéro (« 15-b ») ;
- **même date et même total TTC**, quand l'une au moins des deux factures n'a pas de numéro → **`409 SUPPLIER_INVOICE_PROBABLE_DUPLICATE`**, levé par **`confirmNotDuplicate: true`** dans le corps ; deux factures qui portent chacune un numéro différent ne sont jamais un doublon.

Les deux refus portent `details : { supplierInvoiceId, internalNumber, status, confirmable }` — la facture **existante** (s'il y en a plusieurs, celle d'identifiant le plus petit ; au repassage, la facture active qui s'oppose), son numéro interne (`null` pour un brouillon jamais validé), son statut — ; **`confirmable`** dit si `confirmNotDuplicate: true` lève le refus : `false` pour `SUPPLIER_INVOICE_DUPLICATE` à la création, au `PUT` et à la complétion, `true` pour `SUPPLIER_INVOICE_PROBABLE_DUPLICATE` et pour **les deux codes au repassage en brouillon d'une annulée** (`POST …/unvalidate`, corps `{ "version": n, "confirmNotDuplicate": true }`). Une confirmation qui lève un refus s'inscrit au journal d'audit (`supplier_invoice.duplicate_confirmed`, `details : { supplierInvoiceId, internalNumber, rule }`, la règle levée `1` ou `2`) ; `confirmNotDuplicate: true` sans doublon n'écrit rien de plus. Le `PUT` ne rejoue la règle que si le fournisseur, le numéro (normalisé), la date ou le total change, la facture elle-même exclue ; une facture **validée** qui repasse en brouillon n'est pas contrôlée, ni la validation d'un brouillon. Les refus de saisie (lignes, comptes, compte analytique, fournisseur) passent avant le refus de doublon ; un refus n'écrit rien. Les factures déjà enregistrées ne changent pas : la règle ne vaut que pour une nouvelle saisie, une modification ou un repassage. Le message (`error.message`) ne porte pas le numéro de la facture existante : il est dans `details`.

**Les coordonnées de paiement se valident à un seul endroit.** ⚠️ *Depuis la v0.14.0*, `POST /api/v1/supplier-invoices` et la complétion d'un document sans QR refusent en **`400 INVALID_PAYMENT_DETAILS`**, `details: { field, reason }` — `field` ∈ `creditorIban`, `creditorQrIban`, `paymentReference` ; `reason` est l'un de **sept codes** :

| `reason` | `field` | Cas |
|---|---|---|
| `INVALID_IBAN` | `creditorIban` ou `creditorQrIban` | format, code pays absent de la table intégrée de Kesh, longueur pour ce pays ou somme de contrôle MOD-97 invalide |
| `QR_IBAN_IN_IBAN_FIELD` | `creditorIban` | un QR-IBAN (IBAN CH/LI dont le QR-IID est dans 30000-31999) dans `creditorIban` |
| `NOT_A_QR_IBAN` | `creditorQrIban` | un IBAN valide, mais hors de la plage QR |
| `BOTH_IBANS` | `creditorIban` | `creditorIban` et `creditorQrIban` renseignés ensemble |
| `QRR_REQUIRED` | `paymentReference` | un QR-IBAN sans référence |
| `INVALID_QRR` | `paymentReference` | avec un QR-IBAN, une référence qui n'est pas une QRR valide (27 chiffres, somme modulo 10 récursive) |
| `REFERENCE_TOO_LONG` | `paymentReference` | avec un IBAN ordinaire ou sans IBAN, une référence de plus de 64 caractères |

Sont **acceptés** : un IBAN étranger valide d'un pays de la table ; toute référence libre de 64 caractères au plus avec un IBAN ordinaire ou sans IBAN, **27 chiffres compris** (ancienne référence BVR/ESR — jamais de refus « forme QRR »). Les blancs — espace, tabulation, insécables U+00A0 et U+202F, U+0085, U+200B, U+FEFF… — sont retirés des IBAN et de la QRR ; un champ vide ou blanc vaut absent. Les valeurs sont **enregistrées normalisées** (IBAN sans blancs en majuscules, QRR sans blancs, référence libre rognée des mêmes blancs, sa longueur comptée en caractères **après** ce rognage). Les factures existantes ne changent pas. ⚠️ **`expectedPaymentAmount` n'est pas validé** — ni en signe, ni en échelle, ni contre le total des lignes : un client d'API qui le renseigne en répond (angle mort écrit de la v0.14.0, comme avant elle). ⚠️ Un IBAN valide d'un pays **absent de la table** (par exemple `CI`, `BF`, `BJ`, `ML`, `NE`, `TG`, `MG`), accepté avant la v0.14.0, est désormais refusé ; et un IBAN étranger accepté reste refusé à la création d'un lot pain.001 (`POST /payment-batches`, `failed[]` `INVALID_IBAN`), qui n'admet que des IBAN suisses ou liechtensteinois.

**Les lignes d'une facture fournisseur se saisissent au centime.** ⚠️ *Depuis la v0.17.0* ([#687](https://github.com/guycorbaz/kesh/issues/687)), `POST /api/v1/supplier-invoices`, `PUT /api/v1/supplier-invoices/{id}` et la complétion d'un document refusent une ligne dont le montant (`quantity × unitPrice`) n'est pas au centime, une quantité ou un prix à plus de quatre décimales, et — ⚠️ *depuis la v0.24.0* (numéro provisoire, confirmé au tag ; [#826](https://github.com/guycorbaz/kesh/issues/826)) — un `vatRate` à plus de deux décimales :

| Code | Statut | Cas |
|---|---|---|
| `SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES` | `400` | `quantity × unitPrice` a plus de deux décimales significatives ; `details: { line, lineTotal }` — `line` le rang de la ligne (à partir de 1), `lineTotal` le produit sans zéros de fin (`"99.9999"`). La première ligne fautive l'emporte. |
| `VALIDATION_ERROR` | `400` | `quantity` ou `unitPrice` à plus de quatre décimales significatives, ou — ⚠️ *depuis la v0.24.0* — `vatRate` à plus de deux décimales significatives (`8.125` refusé ; `8.1`, `8.10`, `8.100` acceptés), zéros de fin ignorés ; le message nomme la ligne et le champ (`Ligne 1 : le taux de TVA doit avoir au plus 2 décimales`). Vaut pour `POST`, pour `PUT` d'un brouillon et pour la complétion d'un document ; jugé en deux passes sur les lignes, ligne par ligne dans chacune : d'abord les planchers (quantité, prix) puis les échelles (quantité, prix, taux), ensuite les plafonds puis le taux de 0 à 100 ; puis le total de la facture ; le tout **avant** les coordonnées de paiement. Rien n'est écrit, rien n'est arrondi. |
| `VALIDATION_ERROR` | `400` | ⚠️ *depuis la v0.29.0* — sept messages propres à la facture fournisseur, qui nomment la ligne (rang à partir de 1) : `Ligne N : la quantité doit être strictement positive`, `Ligne N : le prix unitaire doit être positif ou nul` (planchers, mêmes textes que la facture client), `Ligne N : quantité trop élevée` (au-delà de 1 000 000), `Ligne N : prix unitaire trop élevé` (au-delà de 1 000 000 000), `Ligne N : total de ligne trop élevé` (`quantity × unitPrice` au-delà de 10^12), `Ligne N : taux de TVA hors bornes (0-100)`, et `Total de la facture trop élevé` (TTC au-delà de 10^14, jugé sur les montants hors taxe et la TVA envoyés — `vatAmount`, sinon au taux envoyé — avant la résolution des codes TVA : quand le taux d'un code remplace le taux envoyé, le total écrit peut s'écarter de ce calcul, dans un sens ou dans l'autre). Les valeurs limites passent ces bornes ; sur une ligne dont le taux ne vient pas d'un code TVA, un taux dans les bornes se contrôle ensuite contre la liste datée des taux suisses, à la date de la pièce (`400 VAT_RATE_NOT_VALID_AT_DATE` : `100` y est refusé). **Le nombre de lignes n'est pas limité.** |

C'est un **changement de contrat** : un client d'API qui envoyait des lignes sous le centime — acceptées jusqu'à la v0.16.x, et enregistrées avec un total à plus de deux décimales — reçoit désormais un `400`. Un prix nul reste refusé en `409 ILLEGAL_STATE_TRANSITION`, jugé avant le centime ; une quantité nulle ou négative et un prix négatif reçoivent le `400 VALIDATION_ERROR` qui nomme la ligne. Les factures existantes ne sont pas modifiées : celles dont le total est sous le centime restent lisibles, annulables et payables **hors lot pain.001** (`POST /api/v1/payment-batches` les refuse : `SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`).

Un `vatRate` envoyé en **nombre** JSON (`8.125`, non `"8.125"`) n'est pas jugé par ce contrôle : l'extracteur le refuse en `422` (corps en texte) et rien n'est écrit, comme une quantité ou un prix envoyé en nombre. Le refus du taux est un **changement de contrat** : un client qui envoyait un taux à plus de deux décimales, accepté jusqu'à la v0.23.x en `201` et arrondi par la base, reçoit un `400`. Un taux négatif ou supérieur à 100 est refusé en `400 VALIDATION_ERROR` (« Ligne N : taux de TVA hors bornes (0-100) »), jugé après le contrôle d'échelle et **avant** celui du centime (une ligne hors centime et à taux hors bornes reçoit le refus du taux). ⚠️ **Changement de contrat** *(v0.29.0)* : ces refus (quantité, prix, taux) étaient des `409 ILLEGAL_STATE_TRANSITION`. Les factures existantes ne changent pas.

**`GET /api/v1/imported-supplier-invoices/{id}/supplier-candidates`** — lecture, *depuis la v0.14.0*. Les fournisseurs **actifs** de la société dont une facture fournisseur **non annulée** porte l'IBAN ou le QR-IBAN du créancier du document (comparaison sans espaces ni insécables, sans casse), la facture la plus récente d'abord, puis par `id` ; **trois au plus**. L'IBAN est lu sur le document : il n'est ni dans l'URL ni dans la réponse. Réponse `200` : `{ candidates: Contact[] }` (même forme que `GET /contacts/{id}`), liste vide pour un document sans QR ; `404 IMPORTED_INVOICE_NOT_FOUND` pour un document inconnu ou d'une autre société. Une **proposition** : Kesh ne rattache rien de lui-même, c'est au client de choisir.

### Le document d'une facture fournisseur

*(Depuis la v0.14.0, [#685](https://github.com/guycorbaz/kesh/issues/685).)* Une facture fournisseur a **au plus un** document. Il naît de la complétion d'un document à traiter, ou se joint après coup ; il se détache.

**`sourceDocument`, à trois états.** La facture — `GET /supplier-invoices/{id}`, les réponses de `pay`, `cancel`, `settlement/cancel` (dans `invoice`), de la complétion d'un document, des deux routes ci-dessous et, *depuis la v0.17.0*, de `PUT /supplier-invoices/{id}`, `validate` et `unvalidate` — porte `sourceDocument` : `{ importedSupplierInvoiceId, originalFilename, mimeType, byteSize, linkOrigin, qr }` si la facture a un document, **`null`** si elle n'en a pas. *Depuis la v0.17.0* : `importedSupplierInvoiceId` (le document), `linkOrigin` — `"completion"` (la facture est née de la complétion du document), `"attachment"` (joint après coup), ou `null` (lien antérieur à la 0.17.0) — et `qr` : `null` pour un document sans QR, sinon `{ creditorIban, isQrIban, referenceType, referenceValue, amount, currency, creditorName, creditorAddressType, creditorLine1, creditorLine2, creditorPostalCode, creditorTown, creditorCountry }` ; jamais le chemin de stockage ni l'empreinte. Ajout de champs, sans retrait. Dans la réponse de **`POST /supplier-invoices`** (création), le champ est **absent** : *non calculé*, jamais « sans document ». Un client lit donc l'absence du champ comme « inconnu », et seul `null` comme « aucun document ».

**`GET /api/v1/supplier-invoices/{id}/source-document`** — lecture. Rend les octets du document (mêmes en-têtes que la lecture d'un document à traiter, ci-dessus). ⚠️ *Depuis la v0.14.0*, **ouverte à tout rôle authentifié** (Consultation compris) et donc aux clés `read` de tout créateur, comme la fiche de la facture ; la lecture d'un document **à traiter** (`GET /imported-supplier-invoices/{id}/source-document`) reste réservée au rôle Comptable. `404 SOURCE_DOCUMENT_NOT_FOUND` pour une facture inconnue, d'une autre société, ou **sans document** ; `410 SOURCE_DOCUMENT_GONE` si le fichier ne correspond plus à son empreinte (⚠️ *depuis la v0.32.0* ; `200` auparavant) ou manque (restauration d'une sauvegarde de format 1 ou d'un dump sans le dossier des documents, ou pièce qu'une sauvegarde de format 2 n'a pas emportée — `filesNotIncluded`, #503).

**`POST /api/v1/supplier-invoices/{id}/source-document`** — écriture (`read-write`), rôle Comptable. Corps : `{ "importedSupplierInvoiceId": <id> }`. Joint un document **à traiter** à une facture existante, quel que soit son statut (brouillon, validée, payée, annulée) ; aucun champ de la facture n'est modifié, aucun montant n'est comparé. Le document passe `completed` et quitte la liste ; trace `imported_supplier_invoice.attached` (`supplier_invoice_id`, `original_filename`). Réponse `200` : la facture, `sourceDocument` renseigné. Refus : `404 IMPORTED_INVOICE_NOT_FOUND` (document inconnu ou d'une autre société), `404 NOT_FOUND` (facture inconnue ou d'une autre société), `409 IMPORT_NOT_PENDING_COMPLETION` (document déjà traité ou retiré, `details.currentStatus`), **`409 SOURCE_DOCUMENT_ALREADY_ATTACHED`** *(neuf)* — la facture a déjà un document : détachez-le d'abord. ⚠️ La demande n'est pas idempotente : renvoyée après un succès dont la réponse s'est perdue (coupure réseau), elle rend `409 IMPORT_NOT_PENDING_COMPLETION` alors que le document est bien joint — relisez la facture (`GET`) avant de conclure à un échec.

**`DELETE /api/v1/supplier-invoices/{id}/source-document`** — écriture (`read-write`), rôle Comptable, sans corps. Détache le document : il redevient **à traiter** (avec ses données de QR) et revient dans la liste ; la facture, ses lignes et ses écritures ne changent pas, aucun fichier n'est supprimé. Tout statut de facture. Trace `imported_supplier_invoice.detached`. Réponse `200` : la facture, `sourceDocument: null`. Refus : `404 SOURCE_DOCUMENT_NOT_FOUND` (facture inconnue, d'une autre société ou sans document) — c'est aussi ce que rend un détachement renvoyé après un succès dont la réponse s'est perdue : relisez la facture avant de conclure. ⚠️ Un document **avec QR** détaché redevient à traiter et peut être complété de nouveau : *depuis la v0.20.0*, un renvoi identique à la première facture est refusé comme doublon (`409 SUPPLIER_INVOICE_DUPLICATE`, ou `SUPPLIER_INVOICE_PROBABLE_DUPLICATE` sans numéro) ; un renvoi modifié, ou confirmé par `confirmNotDuplicate`, passe.

**Le détail d'une écriture** (`GET /journal-entries/{id}`) porte `sourceDocument` : `{ supplierInvoiceId, supplierInvoiceNumber, internalNumber, originalFilename }` (`internalNumber` *depuis la v0.17.5*) si l'écriture est l'**achat** ou le **règlement** d'une facture fournisseur qui a un document, `null` sinon (le champ est toujours présent sur le détail, absent de la liste). Le document se lit alors par `GET /supplier-invoices/{supplierInvoiceId}/source-document`. Une écriture de règlement que la facture ne porte plus rend `null` : règlement **annulé**, ou facture **payée puis annulée** (l'annulation détache le règlement) ; l'écriture d'achat d'une facture annulée garde son document. Il porte aussi `vatTransitionDate` : la date d'une écriture de **transition** convenu ↔ reçu, celle que prendra sa contre-passation, `null` pour toute autre écriture (contre-passation d'une transition comprise).

*Depuis la v0.27.0*, le même détail porte **`vatSettlement`** : si l'écriture est l'**écriture de décompte** d'un décompte de TVA de la société (`settlement_entry_id`, posée par `POST /vat-returns/{id}/settlement`), la référence de ce décompte, de la forme de `settledVatReturn` de la concordance — `{ vatReturnId, year, period, periodicity, kind, revision, periodStart, periodEnd }` (`revision` est le numéro de version du décompte de la période, non le `version` du verrou optimiste ; `period` vaut `0` pour une concordance annuelle) ; **`null`** sinon. Le champ est toujours présent sur le détail, absent de la liste ; il suit les droits du détail (tout rôle, clés `read` comprises) et ne lit que la société du contexte. Une comptabilisation **annulée** (`DELETE /vat-returns/{id}/settlement`) remet `settlement_entry_id` à `NULL` : l'écriture d'origine et sa contre-passation rendent alors `null`, et portent à la place **`vatSettlementCancelledOf`** : `{ vatReturnId, role }`, `role` valant `cancelled` (l'écriture de décompte annulée) ou `reversal` (sa contre-passation), lu dans l'historique des annulations ; `null` pour toute autre écriture (l'écriture de décompte en vigueur comprise). Ce second champ, additif lui aussi, toujours présent sur le détail, mêmes droits, dit pourquoi un attribut de TVA y est refusé (`409 OWNED_BY_VAT_RETURN` de `PATCH …/line-attributes`). Ses justificatifs, dont les pièces du dépôt, se lisent par `GET /journal-entries/{id}/documents` (`kind: "vatReturnDocument"`, ci-dessous). L'outil MCP du détail d'une écriture ne porte aucun des deux champs. Champs additifs : aucun comportement existant ne change.

### Les justificatifs d'une écriture — `GET /api/v1/journal-entries/{id}/documents`

*(depuis la v0.20.1, [#1607](https://github.com/guycorbaz/kesh/issues/1607).)* **Lecture**, ouverte à **tout rôle authentifié** (Consultation compris) et aux clés `read`, comme le détail de l'écriture ; **n'écrit rien** — aucun PDF n'est lu ni figé. Écriture inconnue ou d'une autre société : `404 NOT_FOUND`, comme `GET /journal-entries/{id}`. Réponse `200` : un tableau, **vide** si l'écriture n'a aucun justificatif, trié par genre (`invoice`, `creditNote`, `supplierDocument`, `vatReturnDocument`, `entryDocument`) puis par identifiant, sans doublon :

```json
[
  { "kind": "invoice", "id": 42, "number": "F-2026-0007", "pdfStatus": "frozen" },
  { "kind": "creditNote", "id": 3, "number": "AV-2026-0001" },
  { "kind": "supplierDocument", "id": 18, "number": "FF-2026-004", "fileName": "facture-mai.pdf" },
  { "kind": "vatReturnDocument", "id": 7, "number": null, "fileName": "confirmation.pdf", "vatReturnId": 12, "documentKind": "portal_pdf" },
  { "kind": "entryDocument", "id": 31, "number": null, "fileName": "contrat.docx" }
]
```

- **`invoice`** — une facture client **validée**, ou **annulée** dont le PDF a été figé (une facture annulée jamais figée n'a pas de PDF, elle n'est pas listée), rattachée à l'écriture par sa vente ou par un règlement (règlement groupé : une entrée par facture ; un règlement annulé, supprimé, ne rattache plus rien), ou, *depuis la v0.32.0*, par l'écriture de transition de TVA (art. 106 OTVA) qui la concerne, même contre-passée ; la contre-passation elle-même n'a pas de justificatif déduit. Dévalidée après la contre-passation de sa transition, la facture n'est plus listée (un brouillon n'est pas une pièce). `number` est le numéro de la facture. **`pdfStatus`** dit l'état de son PDF **à la lecture de la liste** : `frozen` (PDF émis, figé : `GET /invoices/{id}/pdf` le sert sans rien écrire) ou `notFrozen` (pas de PDF figé : `GET /invoices/{id}/pdf` **figerait** la facture — c'est le geste d'émission ; l'écran des Rapports ne l'appelle pas et affiche « PDF pas encore émis »), ou, *depuis la v0.32.0*, `missing` (facture émise hors de Kesh, sans son PDF d'origine : `GET /invoices/{id}/pdf` rend `409 INVOICE_ORIGINAL_PDF_MISSING`, sans rien figer ; l'original se joint depuis la facture). ⚠️ **Énumération ouverte** : d'autres valeurs pourront s'ajouter (aperçu) ; un client qui ne veut pas figer ne lit le PDF que pour `frozen`. ⚠️ La valeur peut changer entre la lecture et l'affichage : une facture figée entre-temps reste dite `notFrozen` jusqu'à la lecture suivante ; à l'inverse, une facture lue `frozen` peut ne plus l'être au clic — dévalidée puis revalidée après l'annulation de son règlement, ou restaurée d'une sauvegarde d'avant le gel —, et `GET /invoices/{id}/pdf` la figerait alors : lisez avec `?freeze=false`, qui refuse au lieu de figer (`409 INVOICE_PDF_NOT_FROZEN`). Un Kesh d'une version antérieure ignore ce paramètre : ne lisez que `frozen`, et relisez la liste juste avant. Pour une facture figée, `GET /invoices/{id}/pdf` ne refuse plus que si le fichier figé manque (`410 INVOICE_PDF_GONE`) ou est altéré (`500`). *Depuis la v0.32.0*, ce PDF porte l'en-tête `X-Content-Type-Options: nosniff`.
- **`creditNote`** — un avoir non brouillon, rattaché par son écriture ; `number` est son numéro ; lecture par `GET /credit-notes/{id}/pdf`. Pas de `pdfStatus`. *Depuis la v0.32.0*, ce PDF porte l'en-tête `X-Content-Type-Options: nosniff`.
- **`supplierDocument`** — le document **complété** d'une facture fournisseur dont l'écriture est l'achat ou le règlement (règlement groupé : **tous** les documents — le `sourceDocument` du détail de l'écriture n'en montre qu'un), ou, *depuis la v0.32.0*, la transition de TVA qui concerne cette facture (le `sourceDocument` ne la suit pas ; à la différence d'une facture client, le document reste listé quand la facture fournisseur est repassée en brouillon après la contre-passation de sa transition) ; `id` est celui de la **facture fournisseur**, `number` son numéro interne, à défaut celui du fournisseur, `fileName` le nom du fichier importé ; lecture par `GET /supplier-invoices/{id}/source-document`. Pas de `pdfStatus`.
- **`vatReturnDocument`** *(depuis la v0.27.0)* — une pièce du dépôt d'un décompte de TVA (le PDF du portail, le XML envoyé, une autre pièce : **tous** les genres), justificatif de l'**écriture de décompte** de ce décompte ; `id` est celui de la **pièce**, `number` vaut `null`, `fileName` est le nom d'origine, **`vatReturnId`** le décompte et **`documentKind`** le genre de la pièce (`xml_sent`, `portal_pdf`, `other` — à ne pas confondre avec `kind`) ; lecture par `GET /vat-returns/{vatReturnId}/documents/{id}`. L'écriture de décompte d'une version ne montre **que les pièces de cette version** : une version remplacée garde les siennes (et son écriture de décompte, si elle en a une, les montre), l'écriture du rectificatif ne montre pas celles de la version qu'il remplace. Une écriture de décompte **annulée** et sa contre-passation n'ont pas de pièce **du dépôt** pour justificatif ; l'écriture passée après l'annulation montre les pièces de son décompte. Pas de `pdfStatus`.
- **`entryDocument`** *(depuis la v0.32.0)* — un fichier joint à l'écriture elle-même ; `id` est celui de la **pièce**, `number` vaut `null`, `fileName` est son nom d'origine, toujours présent ; ni `pdfStatus`, ni `vatReturnId`, ni `documentKind`. Lecture par `GET /journal-entry-documents/{id}`. Une pièce à rattacher (son écriture a disparu) n'est le justificatif d'aucune écriture. **Un client qui refuse une valeur inconnue de `kind` doit accepter celle-ci.**

`fileName`, `pdfStatus`, `vatReturnId` et `documentKind` sont **absents** quand ils ne s'appliquent pas. Les mêmes règles donnent `hasDocuments` au journal et au grand livre (§ 7, « Les justificatifs des écritures »).

### Les pièces jointes à une écriture — `POST /api/v1/journal-entries/{id}/documents`

*(Changement additif, depuis la v0.32.0, [#235](https://github.com/guycorbaz/kesh/issues/235).)* Un reçu, un contrat ou tout autre fichier se joint à une écriture. Cinq routes :

| Route | Qui | Réponse |
|-------|-----|---------|
| `POST /journal-entries/{id}/documents` | Comptable, Administrateur, clé `read-write` | `201 { document, duplicate }`, ou `200` si l'écriture porte déjà ce contenu |
| `GET /journal-entry-documents` | tout rôle, clé `read` | `200`, le tableau des pièces **à rattacher**, par `id` |
| `GET /journal-entry-documents/{docId}` | tout rôle, clé `read` | `200`, les octets de la pièce, attachée ou à rattacher |
| `POST /journal-entry-documents/{docId}/attach` | Comptable, Administrateur, clé `read-write` | `200 { document, duplicate }` |
| `DELETE /journal-entry-documents/{docId}` | Comptable, Administrateur, clé `read-write` | `204` |

```sh
curl -X POST "$KESH/api/v1/journal-entries/1234/documents" \
  -H "Authorization: Bearer $KESH_API_KEY" -F "file=@recu.pdf"
```

```json
{
  "document": {
    "id": 17, "journalEntryId": 1234, "fileName": "recu.pdf", "sizeBytes": 48213,
    "contentType": "application/pdf", "sha256": "9f2c…", "uploadedAt": "2026-12-30T09:15:00.123",
    "formerEntry": null
  },
  "duplicate": false
}
```

- **Joindre** : `multipart/form-data`, un seul champ `file`, au plus **10 Mio** par fichier et **50 pièces** par écriture. **Tout type de fichier** est admis. C'est le contenu qui décide du `contentType` : PDF, PNG et JPEG sont reconnus à leurs octets ; tout autre fichier (HTML, SVG et XML compris) est `application/octet-stream`, quels que soient son nom et le type annoncé. Le nom est gardé sans caractère de contrôle, invisible ni de sens d'écriture, en 255 octets au plus ; un nom coupé garde son extension, si elle compte 16 octets au plus ; `/` et `\` y deviennent `_`. Un nom vide, ou fait seulement de points, de `/` et de `\`, devient `piece.<ext>` (`pdf`, `png`, `jpg` selon le contenu, `bin` sinon) ; un nom réduit à son extension est précédé de `piece` (`.pdf` devient `piece.pdf`).
- **Renvoyer le même fichier** à la même écriture n'ajoute rien : `200`, `duplicate: true`, et la pièce existante sous son nom d'origine. Si le fichier manquait au dossier des documents, ou y était altéré, il est rétabli.
- `uploadedAt` est en **UTC**, sans suffixe de fuseau.
- **Lire** : `Content-Disposition: attachment` au nom d'origine et `X-Content-Type-Options: nosniff`. Le fichier absent du dossier des documents, ou altéré, rend `410 JOURNAL_ENTRY_DOCUMENT_GONE`.
- **Pièces à rattacher** : quand une écriture disparaît (suppression, dévalidation d'une facture), ses pièces restent. `journalEntryId` vaut alors `null` et `formerEntry` `{ "number", "date", "description" }`, ce que l'écriture portait. `attach`, corps `{ "journalEntryId": 1240 }`, rattache une telle pièce à une écriture et vide `formerEntry`. Si l'écriture porte déjà ce contenu, la pièce à rattacher disparaît et `document` est celle qui reste, `duplicate: true`.
- **Effacer** retire la pièce de Kesh ; le fichier reste sur le disque du serveur et dans les sauvegardes antérieures. Il sort de la sauvegarde suivante si rien d'autre ne l'emploie. Une pièce à rattacher s'efface toujours.
- **Gels** : `409 JOURNAL_ENTRY_DOCUMENT_FROZEN`, `details.cause` ayant la forme des causes d'`editPermission` (§ « Modifier une écriture »). Joindre et rattacher ne sont refusés que sous gel complet d'un compte de l'écriture cible ; effacer l'est aussi dans un exercice clos, avant un exercice clos et dans une période verrouillée. `editPermission.attachDocument` et `deleteDocument` l'annoncent.
- **Ordre des refus** pour joindre et rattacher : écriture inconnue (`404 NOT_FOUND`), pièce inconnue, pièce déjà rattachée, gel, puis borne de 50 ; un contenu déjà présent rend `200` même à la borne.
- La `version` de l'écriture ne change pas. Chaque geste s'inscrit au journal d'audit sur l'entité `journal_entry_document` : `journal_entry.document_added`, `.document_attached`, `.document_deleted`.
- Effacer une pièce que d'autres gestes changent d'écriture au même moment peut rendre `409 OPTIMISTIC_LOCK_CONFLICT` : relancez.

### Comptabilité multi-devises — réglage, devise des comptes, premier exercice

*(Depuis la v0.19.0.)* Kesh tient ses livres en **CHF** ; le mode multi-devises permet de tenir des comptes dans une autre devise. Cette première étape pose le réglage et la devise des comptes ; la saisie en devise, les cours et la réévaluation viennent ensuite.

**La société.** `GET /companies/current` porte, **toujours présents** : `multiCurrencyEnabled` (booléen), `fxGainAccountId`, `fxLossAccountId`, `fxTransitAccountId` (identifiants de compte, `null` si non désignés) et `baseCurrency` (`"CHF"`, constant).

**`PUT /api/v1/companies/current/currency-settings`** — Administrateur en **session** seulement (cookie de l'écran ou jeton d'un `POST /auth/login`), **jamais par une clé d'API**, comme les autres `PUT /companies/current/*`. Corps `{ "multiCurrencyEnabled", "fxGainAccountId", "fxLossAccountId", "fxTransitAccountId", "version" }` ; les trois identifiants sont présents ou `null` (absents valent `null`) — **remplacement complet**. Réponse `200` : la société. Le mode est **irréversible** : il passe de `false` à `true`, jamais l'inverse (seule la réinitialisation de la société le remet à `false`). En mode multi-devises, les **trois** comptes sont **obligatoires** (gains, pertes, conversion) et ne se vident plus ; en mono-devise, aucun ne se désigne. À l'activation, **tous les exercices ouverts** passent en multi-devises dans la même transaction ; les exercices clos restent mono-devise. Refus, dans l'ordre, une seule raison : `400 FX_ACCOUNT_INVALID` de forme (`reason` `missing` : un compte requis absent ; `unexpected` : un compte posé alors que la société reste mono-devise) ; `409 OPTIMISTIC_LOCK_CONFLICT` ; un corps qui ne change rien rend la société telle quelle, sans incrémenter `version` ni tracer ; `409 MULTI_CURRENCY_IRREVERSIBLE` (`multiCurrencyEnabled: false` sur une société multi-devises, `details: {}`) ; puis `400 FX_ACCOUNT_INVALID` sur les seuls comptes **changés**, gains puis pertes puis conversion. Rejouée sur interblocage. Trace `company.currency_settings_updated`.

**Les comptes.** Chaque compte de `GET /accounts` et des réponses de `POST /accounts`, `PUT /accounts/{id}`, `PUT /accounts/{id}/archive` et `PUT /accounts/{id}/reactivate` peut porter quatre champs neufs, **absents quand ils sont vides** — le JSON d'une société mono-devise ne change pas : `currency` (code ISO 4217 d'une devise étrangère ; absent pour un compte en CHF), `currencyLocked` (`true` quand le compte porte au moins une ligne d'écriture : sa devise ne change plus ; absent sinon), `fxGainAccountId` et `fxLossAccountId` (comptes de différence de change **propres** au compte en devise ; absents pour un compte qui suit ceux de la société).

- **`POST /accounts`** : `currency` facultatif (absent, `null` ou `"CHF"`, toute casse = CHF) ; `fxGainAccountId` et `fxLossAccountId` facultatifs, **les deux ou aucun**, et seulement avec une `currency` étrangère (sinon `400 FX_ACCOUNT_INVALID` `unexpected`).
- **`PUT /accounts/{id}`** : les trois champs sont à **trois états** — **absent = inchangé** (un client qui ne les connaît pas n'efface rien), `null` = CHF ou comptes de la société, valeur = devise ou comptes propres. Les deux comptes propres vont ensemble : absents ensemble, `null` ensemble ou posés ensemble, sinon `400 FX_ACCOUNT_INVALID` `missing` sur le champ manquant.
- Refus de la devise : `400 CURRENCY_UNKNOWN` (code hors de la liste ISO 4217 des monnaies **actives**, `details.value` ; une monnaie **retirée** — `BGN`, `HRK`, `DEM`… — est refusée, même si ses cours se tiennent, ci-dessous § « Cours de change »), avant tout autre contrôle de devise ; `409 MULTI_CURRENCY_DISABLED` (devise étrangère dans une société mono-devise, `details: {}`) ; `409 ACCOUNT_CURRENCY_LOCKED` (changer la devise d'un compte qui porte des écritures, `details: {}`, sans confirmation possible) ; `409 ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES` (`POST` : `parentId` désigne un compte d'actif ou de passif en devise qui porte des écritures — un compte de groupe n'est pas imputable, et la réévaluation de fin d'exercice ne pourrait plus corriger ce solde, que le parent soit déjà compte de groupe ou non ; `details { parentAccountId, parentNumber, currency }`, rien n'est créé) ; `409 ACCOUNT_CURRENCY_IN_USE` (`PUT` : le compte est employé en CHF — `details.site` : `role` avec `role`, `invoiceSettings` avec `setting`, `bankAccount` avec `bankAccountId`, `product` avec `productId`, `reconciliationRule` avec `ruleId` ; le premier site trouvé, dans cet ordre) ; `409 ACCOUNT_CURRENCY_PROVIDER_LINKED` (`PUT` : le compte est lié au solde d'un compte PayPal, dont il porte la devise — elle ne change dans aucun sens, `details.bankAccountId` ; *depuis la v0.20.0*, jugé avant `ACCOUNT_CURRENCY_IN_USE`).
- **Un compte en devise ne sert pas là où Kesh comptabilise en CHF** : le choisir comme rôle d'un compte, dans les réglages de facturation, comme compte lié d'un compte bancaire (sauf avec `paypal`, § *Le compte PayPal*), compte de produit d'un article → `400 ACCOUNT_IN_FOREIGN_CURRENCY` (`details.accountId` — `null` pour un compte en cours de création —, `details.currency`).
- **Un compte de différence de change désigné** — par la société (gains, pertes, conversion) ou comme compte propre d'un compte en devise — ne peut être ni archivé, ni retypé hors de son type, ni rendu non imputable, ni recevoir de devise, de sous-compte, le rôle `DefaultRevenue` ou la désignation de compte de produit par défaut : `409 ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` (`details.designation` : `gain` \| `loss` \| `transit` ; pour un compte propre, `details.holderAccountId` et `details.holderNumber` nomment le compte en devise qui le désigne). Sans recours : désigner d'abord un autre compte.
- **Un compte désigné par un compte bancaire** — son compte du plan, ou le compte de frais d'un compte PayPal, Wise ou Stripe — ne reçoit pas de sous-compte, à `POST /accounts` comme à `PUT /accounts/{id}` (`parentId`) et à `POST /accounts/groups` : `409 ACCOUNT_PARENT_BANK_LINKED` (§ 10), jugé après `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` et avant `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES` et `ACCOUNT_PARENT_HAS_ENTRIES`. Il ne retrouve pas non plus de sous-compte actif par `PUT /accounts/{id}/reactivate` : réactiver un sous-compte archivé dont le parent est ainsi désigné — un groupe repassé imputable après l'archivage de son dernier sous-compte, puis lié à un compte bancaire — rend le même refus, mêmes `details`, après `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` ; le sous-compte reste archivé. Un parent d'actif ou de passif en devise qui porte des écritures y est refusé ensuite, comme à la création : `409 ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`. Une réactivation acceptée rend son parent non imputable (`postable: false`, sans hausse de sa `version`), comme la création d'un sous-compte ; jusqu'ici, un parent repassé imputable pendant l'archivage de son dernier sous-compte le restait, et pouvait alors être lié à un compte bancaire. *(Depuis la v0.20.0.)* ⚠️ **Changement de comportement de `PUT /accounts/{id}/reactivate`** : une réactivation qui répondait `200` peut répondre désormais **`409 ACCOUNT_PARENT_BANK_LINKED`** ou **`409 ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`** ; et une réactivation acceptée **modifie un autre compte** — son parent passe à `postable: false`, **sans hausse de sa `version`** (un client qui garde la `version` du parent n'est pas averti par un `409` de verrou optimiste). C'est la correction d'un comportement contraire à la règle documentée « un compte qui a un sous-compte actif n'est pas imputable ». L'API ne change pas de version.
- **Un parent qui porte des écritures, ou que la facturation emploie, ne reçoit pas de sous-compte actif** *(depuis la v0.22.0, [#1431](https://github.com/guycorbaz/kesh/issues/1431))*, sur les trois chemins qui rendent un compte parent : `POST /accounts` avec `parentId`, `PUT /accounts/{id}/reactivate` d'un sous-compte archivé, et `PUT /accounts/{id}` avec `parentId` (et `POST /accounts/groups`, qui en suit la règle). Un parent qui porte au moins une ligne d'écriture, en CHF compris → **`409 ACCOUNT_PARENT_HAS_ENTRIES`** (`details { parentAccountId, parentNumber }`, le code que rendait déjà le changement de parent) ; un parent désigné dans les réglages de facturation (créance, produit, TVA due, impôt préalable, décompte TVA, créanciers, arrondi, escompte, frais bancaires, pertes sur créances) ou comme compte de produit par défaut d'un article, actif ou archivé → **`409 ACCOUNT_PARENT_DESIGNATED`** (§ 10), code neuf. Devenu parent, un tel compte passerait non imputable : son solde ne se corrigerait plus, ou la validation d'une facture ou d'un règlement qui l'emploie serait refusée (`400 ACCOUNT_NOT_POSTABLE`) sans que rien ne l'ait annoncé. Ordre des refus du parent : `ACCOUNT_IS_MIRROR` `child` (*depuis la v0.23.0*, un parent qui est un compte miroir — § *Compte miroir*), `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT`, `ACCOUNT_PARENT_BANK_LINKED`, `ACCOUNT_PARENT_DESIGNATED`, `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`, `ACCOUNT_PARENT_HAS_ENTRIES`. Ces refus valent aussi pour un parent **déjà compte de groupe** (qui a d'autres sous-comptes actifs), comme au changement de parent et au rattachement d'un groupe depuis la v0.19.1 et la v0.20.0. Rien n'est écrit sur un refus : ni compte créé, ni sous-compte réactivé (il reste archivé, et le message le dit), ni parent rendu non imputable. Rangé comme **membre** d'un groupe, un compte désigné ou mouvementé reste accepté et imputable : seul le parent est contrôlé. ⚠️ **Changement de comportement de `POST /accounts` et de `PUT /accounts/{id}/reactivate`** : une requête qui répondait `200` (ou `201`) sous un tel parent répond désormais **`409 ACCOUNT_PARENT_HAS_ENTRIES`** ou **`409 ACCOUNT_PARENT_DESIGNATED`** ; ⚠️ et de **`PUT /accounts/{id}`** et de **`POST /accounts/groups`**, qui rendent `409 ACCOUNT_PARENT_DESIGNATED` là où ils acceptaient un parent ou un groupe désigné par la facturation. Pour passer outre, désigner d'abord un autre compte (Administration → Facturation, ou l'article), ou choisir un autre compte de groupe. Le message des deux refus renvoie au manuel utilisateur, § « Réorganiser le plan comptable » : un compte mouvementé ne devient pas parent, même à solde nul ; on crée les nouveaux comptes, on reporte le solde par une écriture de reclassement, puis on archive l'ancien compte. L'API ne change pas de version. *(Jusqu'à la v0.21.0, la création et la réactivation passaient le parent à non imputable sans vérifier ce qu'il portait, hors les refus de change, de lien bancaire et de devise.)*

**`FX_ACCOUNT_INVALID`** (`400`) — un compte de différence de change refusé, au réglage de la société comme aux comptes propres. `details.field` : `fxGainAccountId` \| `fxLossAccountId` \| `fxTransitAccountId` ; `details.reason`, **liste close** : `missing`, `unexpected`, `unknown` (introuvable ou d'une autre société, non distingués), `archived`, `notPostable`, `accountType` (charges ou produits attendus pour les gains et les pertes, actif ou passif pour la conversion), `foreignCurrency` (un compte de différence est en CHF), `revenueAccount` (compte de chiffre d'affaires : rôle `DefaultRevenue`, ou compte de produit par défaut des réglages de facturation ou d'un article) ; pour un compte propre, `details.holderAccountId` nomme le compte en devise.

**Les exercices.** Chaque exercice de `GET /fiscal-years`, `GET /fiscal-years/{id}` et des réponses d'écriture porte `multiCurrency` (booléen), `openingRateKind` et `closingRateKind` (`"day"` ou `"month"` : genre du cours d'ouverture et de clôture). `POST /fiscal-years` crée l'exercice dans le mode de la société, le genre d'ouverture repris du genre de clôture de l'exercice qui se termine la veille (`"day"` sans exercice précédent) ; aucune route ne change ensuite ces champs. Dans une société multi-devises, la création d'un exercice **avant** un exercice mono-devise est refusée en **`400 LATER_FISCAL_YEAR_MONO_CURRENCY`** (mêmes `details` que `LATER_FISCAL_YEAR_CLOSED`, jugé après lui).

**Les rapports en devise** *(depuis la v0.19.0)*. Les rapports gardent leurs montants et **tous leurs totaux en devise principale** (`baseCurrency` de `GET /companies/current`) ; un compte en devise y gagne, à côté, ses montants dans **la devise du compte** (jamais celle d'une ligne), champs **absents** pour un compte en devise principale — le JSON d'un rapport sans compte en devise ne change pas. `GET /reports/general-ledger` : par section `currency`, `openingCurrency`, `totalDebitCurrency`, `totalCreditCurrency`, `closingCurrency` (même règle de clôture que `closing`) ; par ligne `debitCurrency`, `creditCurrency` (sans signe, du côté du montant en devise principale), `exchangeRate`, `rateSource` (`afc`, `manual`, `revaluation` — une réévaluation porte `0` des deux côtés), `runningBalanceCurrency` (mêmes remises à zéro que `runningBalance`) ; par rupture `closingBalanceCurrency`. `GET /reports/trial-balance` : par ligne `currency`, `openingCurrency`, `totalDebitCurrency`, `totalCreditCurrency`, `balanceCurrency`, `closingCurrency`. `GET /reports/balance-sheet` et `GET /reports/income-statement` : par compte `currency` et `balanceCurrency` ; un compte à solde nul en devise principale mais non nul en devise y est listé. `GET /reports/journals` : par ligne `currency`, `amountCurrency`, `exchangeRate`, `rateSource`. Les exports CSV du grand livre, de la balance, du bilan et du compte de résultat ajoutent leurs colonnes en devise **seulement** si le rapport contient un compte en devise (sinon, leurs colonnes sont celles d'avant) ; le CSV et le PDF du journal ne changent pas. Montants en devise à quatre décimales dans le JSON (arrondis à deux dans les exports).

**Les exports CSV des rapports, mono-devise compris** *(depuis la v0.19.0)*. Tous les exports CSV des rapports (journal, grand livre, balance, bilan, compte de résultat, balance âgée, rapports par compte analytique) passent leurs cellules **texte** — libellés, numéros et noms de compte, noms de contact et de compte analytique, nom d'exercice — par l'échappement des autres exports CSV de Kesh : une cellule qui commence par `=`, `+`, `-` ou `@` (blancs de tête ignorés) est précédée d'une apostrophe `'`, et une tabulation ou un retour à la ligne y devient une espace. Les montants ne changent pas. Un tel fichier peut donc différer de celui d'avant **même sans compte en devise**, sur ces seules cellules.

**L'export global** (`GET /exports/global.zip`) gagne des colonnes, **avec ou sans activation** du multi-devises (vides, ou `false`, en mono-devise) : `company.csv` quatre (`multi_currency_enabled`, `fx_gain_account_id`, `fx_loss_account_id`, `fx_transit_account_id`), insérées après `is_stub`, avant `version` ; `accounts.csv` trois (`currency`, `fx_gain_account_id`, `fx_loss_account_id`), après `postable`, avant `version` ; `fiscal_years.csv` trois (`multi_currency`, `opening_rate_kind`, `closing_rate_kind`), après `status`, avant `created_at` ; `journal_entry_lines.csv` trois en fin de ligne (`amount_currency`, `exchange_rate`, `rate_source`) ; et un fichier neuf, `exchange_rates.csv` (les cours retenus par la société). ⚠️ Les colonnes insérées au milieu décalent les suivantes : un lecteur qui lit ces fichiers **par position** doit être adapté ; un lecteur qui lit les en-têtes n'a rien à changer.

**L'export global et les codes TVA** *(depuis la v0.27.0)*. Deux fichiers neufs s'ajoutent à `GET /exports/global.zip` : `vat_codes.csv` (les codes TVA de la société : `id`, `company_id`, `code`, `label`, `kind`, `form_box`, `rate_category`, `valid_effective`, `valid_net_tax_rate`, `valid_flat_rate`, `deductible_pct`, `active`, `version`, `created_at`, `updated_at`) et `vat_code_equivalences.csv` (`id`, `code_id`, `method`, `equivalent_code_id`). *Depuis la v0.27.0*, deux fichiers existants gagnent des colonnes, **en fin de ligne** (les colonnes d'avant ne bougent pas) : `accounts.csv` gagne `default_vat_code_id` (le code TVA par défaut du compte, vide = aucun), et `journal_entry_lines.csv` gagne `vat_code_id`, `vat_role`, `vat_group` et `vat_base_amount` (les attributs TVA de la ligne, vides pour une ligne sans TVA ; la base déclarée à quatre décimales).

**L'export global et le règlement groupé** *(depuis la v0.19.0, [#823](https://github.com/guycorbaz/kesh/issues/823))*. Pour toute société, trois autres fichiers gagnent une colonne, **insérée au milieu de la ligne** : `company_invoice_settings.csv`, `group_settlement_max_difference` (le plafond de l'écart, `5.0000` par défaut), avant `version` ; `supplier_invoices.csv`, `settlement_journal_entry_line_id` (la ligne de dette d'un règlement groupé, vide sinon), avant `paid_at` ; `invoice_settlements.csv`, `journal_entry_line_id` (la ligne de créance d'un règlement groupé, vide sinon), avant `created_at`. ⚠️ Même conséquence pour un lecteur par position.

**L'export global et le seuil du compte d'arrondi** *(depuis la v0.27.0, [#2050](https://github.com/guycorbaz/kesh/issues/2050))*. `company_invoice_settings.csv` gagne la colonne `difference_rounding_threshold` (le seuil du compte d'arrondi, `0.0500` par défaut, à quatre décimales comme la colonne), **en dernière colonne, après `updated_at`**. Un lecteur par position n'est pas décalé ; un lecteur qui refuse une colonne inconnue doit être adapté.

**L'export global change de forme : les montants à quatre décimales** *(depuis la v0.20.0, [#1245](https://github.com/guycorbaz/kesh/issues/1245))*. Dans `GET /exports/global.zip`, chaque colonne décimale s'écrit **à l'échelle où Kesh la garde** : quatre décimales pour les montants, prix, quantités et totaux (`150.25` devient `150.2500`), deux pour les taux de TVA, les frais de rappel et les montants des relevés, dix pour les cours de change. Aucune valeur enregistrée ne change : une fraction de centime que l'export coupait jusqu'ici à deux décimales y paraît désormais entière (`10.0050`). ⚠️ Un lecteur qui compare des chaînes ou lit deux décimales fixes doit être adapté ; un tableur ou un lecteur numérique relit le même nombre.

**Le premier exercice de l'assistant.** `POST /api/v1/onboarding/finalize` accepte un corps **facultatif** `{ "fiscalYearStartDate", "fiscalYearEndDate" }` (`AAAA-MM-JJ`, chacun facultatif). Sans corps ni dates : l'année civile du jour du serveur, comme avant. Un début seul : la fin est la **veille du même jour un an plus tard** (01.04.2026 → 31.03.2027 ; un début au 29 février finit le 28 février suivant). Aucune borne de durée. Nom : « Exercice 2026 » si début et fin tombent la même année, « Exercice 2026/2027 » sinon. Refus en `400 VALIDATION_ERROR`, sans rien écrire ni faire avancer l'étape : une année hors de `1000..=9999` (fin calculée comprise), une fin qui ne suit pas strictement le début. Une finalisation déjà faite rend l'état sans regarder les dates. L'exercice est créé mono-devise ; **ses dates ne se modifient plus** (`PUT /fiscal-years/{id}` ne change que le nom).

**Les comptes par défaut de facturation à la finalisation.** Depuis la v0.18.0, `POST /onboarding/finalize` **complète** les réglages de facturation (`GET /company/invoice-settings`) au lieu de les ignorer s'ils existent déjà : le compte débiteurs et le compte de produit par défaut, vides, reçoivent le compte qui porte leur rôle ; créanciers, arrondi, escompte, frais bancaires et pertes, seulement si les réglages n'ont jamais été enregistrés ; un compte déjà choisi n'est jamais remplacé. Un candidat qui ne convient pas n'est pas désigné : pour un réglage facultatif, le réglage reste vide, sans refus ; pour le compte débiteurs ou le compte de produit par défaut, la finalisation est refusée en **`400 VALIDATION_ERROR`**, sans rien écrire ni faire avancer l'étape, avec un `message` qui nomme chaque réglage en défaut (débiteurs d'abord), sa cause et son remède (en français, quelle que soit la langue de l'interface). Causes : aucun compte actif ne porte le rôle ; compte désigné archivé, ou d'une autre société ; compte de rôle non imputable ; compte débiteurs lié à un compte bancaire non archivé ; et, depuis la v0.19.0, **compte de rôle tenu en devise**, ou — au compte de produit par défaut seulement — **compte de gains ou de pertes de change**, de la société ou propre à un compte en devise (le `message` nomme alors ce compte en devise). C'est la règle du `PUT` des réglages (`ACCOUNT_IN_FOREIGN_CURRENCY`, `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT`) : le compte de conversion, comme au `PUT`, n'est pas écarté.

### Cours de change — récupération, cours retenus, tableau annuel

*(Depuis la v0.19.0.)* Kesh récupère les cours **mensuels** (moyennes du mois) et **journaliers** de l'Administration fédérale des douanes et de la sécurité des frontières (« AFC » dans Kesh) et en garde deux choses distinctes : la **valeur publiée** (données de l'installation, communes à toutes les sociétés) et le **cours retenu par la société** — une seule valeur par devise, genre (`month` ou `day`) et date, qui est le cours que Kesh emploie (le *cours effectif*). Un cours retenu a une **source** : `afc` (copie de la valeur publiée, faite par Kesh) ou `manual` (saisi). Les cours sont toujours **par unité** de devise (un cours publié « pour 100 JPY » est divisé), en chaînes décimales d'au plus dix décimales, strictement positifs et au plus 10⁶.

**Droits.** Les lectures (`GET`) sont ouvertes à **tout rôle** et aux clés `read`, sauf `GET /exchange-rates/notices`, réservée, comme les écritures, à l'**Administrateur** et au **Comptable** (Consultation : `403`) ; les écritures sont ouvertes aux clés `read-write`. **Toutes** exigent une société **multi-devises** : sinon `409 MULTI_CURRENCY_DISABLED` (`details: {}`). Ordre des refus, une seule raison : `401`, `403` → `409 MULTI_CURRENCY_DISABLED` → paramètres illisibles ou hors bornes (`400 VALIDATION_ERROR`, dont `CHF`, devise principale sans cours) → devise hors de la liste ISO 4217, lue **telle quelle** (`usd` refusée : `400 CURRENCY_UNKNOWN`, `details.value`) — les routes des cours admettent aussi les **monnaies retirées** dont l'AFC publie les cours (`ATS`, `BEF`, `BGN`, `CYP`, `DEM`, `EEK`, `ESP`, `FIM`, `FRF`, `GRD`, `HRK`, `IEP`, `ITL`, `LTL`, `LVL`, `MTL`, `NLG`, `PTE`, `SIT`, `SKK`, `VEF` ; `WITHDRAWN_CURRENCIES` de `kesh-core`), qu'un compte ne peut pas porter *(depuis le correctif des monnaies retirées, prochaine release planifiée ; refusées auparavant)* → cours hors bornes (`400 FX_RATE_INVALID`, `details.currency`) → absence (`404`) → version (`409 OPTIMISTIC_LOCK_CONFLICT`). Bornes des dates : du `2000-01-01` au `2099-12-31` ; un cours mensuel se date du **1er du mois**.

**La case.** Les lectures et les écritures d'un cours rendent la même forme, une *case* : `{ kind, rateDate, effectiveRate, source, row, published, corrected, acknowledged }`. `effectiveRate` et `source` : le cours retenu par la société et sa source (`null` sans cours retenu) ; `row` : `{ id, version, updatedAt, updatedByKesh }` (`null` sans cours retenu ; `version` est celle à renvoyer pour la modifier ; `updatedByKesh` vrai pour une copie faite par Kesh) ; `published` : la dernière valeur publiée, `{ rate, publishedUnit, publishedRate, sourceDate, fetchedAt, valueChangedAt }` (`rate` par unité, `publishedRate` pour `publishedUnit` unités ; `sourceDate`, date de publication lue d'un cours journalier ; `null` sans valeur publiée) ; `corrected` : le cours retenu est une copie `afc` dont la valeur publiée a changé depuis (une **correction de l'AFC**, que Kesh n'applique pas d'office) ; `acknowledged` : cette correction a été acquittée à la valeur publiée actuelle.

- **`POST /api/v1/exchange-rates/fetch`** — récupère auprès de l'AFC les cours d'un mois, corps `{ "year", "month" }` (de `2000-01` au mois **suivant** le mois courant), ou d'un jour, corps `{ "date": "AAAA-MM-JJ" }` (de `2000-01-01` à **hier**, jour de Zurich : le cours du jour n'est pas publié) ; l'un ou l'autre, sinon `400 VALIDATION_ERROR`. Écrit les valeurs publiées, puis copie l'unité en cours retenus `afc` pour la société de l'appelant (et pour toute société dont un exercice multi-devises ouvert en a besoin) **là où aucun cours n'est encore retenu** — un cours retenu existant n'est jamais remplacé, une valeur publiée qui change devient une correction à annoncer. Réponse `200 { kind, rateDate, sourceDate, count, rejected, corrected }` : `sourceDate`, date de publication lue d'un cours journalier (`null` pour un mois ; un jour sans publication, un week-end, rend la publication antérieure, au plus sept jours avant) ; `count`, devises écrites ; `rejected`, devises écartées de la réponse de l'AFC (illisibles, ou d'un code que Kesh ne connaît pas) ; une monnaie **retirée** que l'AFC publie pour une période où elle avait cours — lev bulgare jusqu'en mars 2026, kuna, monnaies remplacées par l'euro… — est **écrite** comme les autres, et `GET /exchange-rates` la rend *(depuis le correctif des monnaies retirées, prochaine release planifiée ; auparavant écartée et comptée dans `rejected`, d'où `invalid_rates:1` à chaque mois de 2024)* ; `corrected`, devises dont la valeur publiée a changé. Trace `exchange_rates.fetched`. Refus propres : **`404 RATE_NOT_PUBLISHED`** (l'AFC n'a pas encore publié ce mois ou ce jour) ; **`503 RATE_SOURCE_UNAVAILABLE`** (AFC injoignable ou réponse inutilisable ; le motif détaillé n'est écrit qu'au journal du serveur et à l'état ci-dessous). **Freins** : un échec n'est pas redemandé à l'AFC pendant **quinze minutes** pour la même unité — la même réponse est rendue, sans appel ni trace ; une **réussite** non plus — la demande est servie en `200` par ce que Kesh tient déjà de l'unité (copie pour votre société comprise), `count` celui de la dernière récupération, `rejected` et `corrected` à `0`, sans appel, sans trace ni changement de l'état ci-dessous. Une correction publiée par l'AFC dans ce délai se lit donc au plus tard quinze minutes après. La récupération automatique n'est pas freinée par les réussites. Deux récupérations ne tournent jamais en même temps : la seconde attend la première, et, si celle-ci a écrit l'unité demandée entre-temps, rend `200` sans rappeler l'AFC. Rejouée sur interblocage.
- **`GET /api/v1/exchange-rates/status`** — l'état de la **dernière récupération** de l'installation, manuelle ou automatique : `{ trigger, lastRunAt, status, error, kind, rateDate }` — `trigger` `auto` \| `manual`, `lastRunAt` (UTC), `status` `ok` \| `not_published` \| `error`, `error` un code classé (`timeout`, `connect`, `http_status:<n>`, `too_large`, `malformed`, `month_mismatch`, `date_mismatch`, `no_valid_rate`, ou `invalid_rates:<n>` pour une réussite qui a écarté `n` devises), `kind` et `rateDate` de l'unité en cause. Tous `null` tant qu'aucune récupération n'a eu lieu.
- **`GET /api/v1/exchange-rates?month=AAAA-MM`** ou **`?date=AAAA-MM-JJ`**, `&currency=USD` facultatif — les cases d'un mois (`month`) ou d'un jour (`day`) : `{ kind, rateDate, rates: [ { currency, …case } ] }`, une par devise qui a un cours retenu par la société **ou** une valeur publiée, triées ; `currency` restreint à une devise. `month` et `date` : l'un ou l'autre.
- **`GET /api/v1/exchange-rates/lookup?currency=USD&date=AAAA-MM-JJ[&kind=month|day]`** — le **cours effectif** : celui que Kesh proposerait, en lecture seule, sans appel à l'AFC. `kind` absent vaut `month` (`date` peut alors être n'importe quel jour du mois). Réponse `200 { currency, kind, rateDate, effectiveRate, source, publishedRate, publishedUnit, sourceDate }` (les trois derniers pour information, `null` sans valeur publiée ; `sourceDate` d'un jour seulement). Sans cours retenu par la société — même si une valeur publiée existe : **`404 RATE_UNAVAILABLE`**, `details { currency, month }` (`month` = 1er du mois, `AAAA-MM-01`), plus `date` pour un jour.
- **`PUT /api/v1/exchange-rates/rates`** — **saisit** un cours retenu, source `manual`. Corps `{ "currency", "kind", "rateDate", "rate", "version"? }`, tous en chaînes sauf `version` : `version` absent = création (un cours déjà retenu pour la case → `409 OPTIMISTIC_LOCK_CONFLICT`), présent = remplacement de cette version. Un cours égal à la valeur publiée reste `manual`. Réponse `200` : la case. Trace `exchange_rate.created` ou `exchange_rate.updated`, `{ currency, kind, rateDate, before, after, publishedRate }`. **Aucune écriture comptable n'est modifiée** : le cours retenu vaut pour les saisies à venir. Rejouée sur interblocage.
- **`POST /api/v1/exchange-rates/rates/reset`** — **reprend la valeur publiée** (la flèche ↑ de l'écran). Corps `{ "currency", "kind", "rateDate", "version"?, "publishedRate"? }`. Avec une valeur publiée : le cours retenu la prend, source `afc` (créé si absent ; une correction de l'AFC est ainsi reprise). Sans valeur publiée : un cours `manual` est **supprimé** (`effectiveRate` `null` dans la case rendue) ; un cours `afc`, ou aucun cours, → `404`. `version` obligatoire si un cours est retenu (sinon `409 OPTIMISTIC_LOCK_CONFLICT`), **interdite** sinon (`400 VALIDATION_ERROR`). `publishedRate`, facultatif, est la valeur que l'écran a montrée : changée ou disparue depuis → `409 OPTIMISTIC_LOCK_CONFLICT`, rien n'est écrit. Réponse `200` : la case. Trace `exchange_rate.reset`.
- **`GET /api/v1/exchange-rates/notices`** — les **corrections de l'AFC** à annoncer à la société : `{ notices: [ { currency, kind, rateDate, effectiveRate, publishedRate, publishedUnit, valueChangedAt } ] }`, triées par date puis devise, vide sans correction ; une correction acquittée à la valeur publiée actuelle n'y figure plus.
- **`POST /api/v1/exchange-rates/notices/acknowledge`** — acquitte des corrections **sans changer le cours retenu** (ni sa source ni sa version). Corps `{ "notices": [ { "currency", "kind", "rateDate", "publishedRate" } ] }`, de 1 à 500 entrées (sinon `400 VALIDATION_ERROR`), `publishedRate` étant la valeur que l'écran a montrée : une valeur publiée changée depuis n'est pas acquittée (la nouvelle s'annonce), sans refus. Doublons ignorés. Réponse `200 { acknowledged }`, le nombre acquitté. Trace `exchange_rates.corrections_acknowledged` (des seules entrées acquittées ; aucune si rien ne l'est). Une entrée refusée refuse toute la requête, sans rien écrire, et le refus la **nomme** : `details.notice`, son rang (1 pour la première), et, pour un `400 VALIDATION_ERROR`, un `message` qui commence par « Entrée n » ; la forme de toutes les entrées est jugée avant leurs devises (`400 CURRENCY_UNKNOWN`, qui porte aussi `details.value`).
- **`GET /api/v1/fiscal-years/{id}/exchange-rates[?all=true]`** — le **tableau annuel** d'un exercice : `{ fiscalYearId, startDate, endDate, openingRateKind, closingRateKind, openingDate, closingDate, months, rows }`. `months` : le 1er de chaque mois de l'exercice ; `openingDate`, `closingDate` : la date du cours d'ouverture (la **veille** de l'ouverture pour un genre `day`, le 1er du **mois de cette veille** pour `month`) et de clôture (le dernier jour de l'exercice, ou le 1er de son dernier mois) ; `rows` : une ligne par devise, `{ currency, hasAccount, months: [case…], opening: case, closing: case }`. Lignes : les devises des comptes actifs, celles des comptes archivés qui ont un cours retenu dans l'exercice, et celles qui ont un cours `manual` dans l'exercice ; `all=true` y ajoute toute devise qui a un cours retenu ou une valeur publiée pour une case de l'exercice. Refus : `404` (exercice inconnu ou d'une autre société), puis `409 MULTI_CURRENCY_DISABLED` avec `details.fiscalYearId` pour un exercice **mono-devise** (l'exercice est jugé, non la société). C'est la case `opening` que proposent les soldes d'ouverture en devise (§ « Écritures en devise »).
- **`PUT /api/v1/fiscal-years/{id}/rate-kinds`** — règle les **genres** des cours d'ouverture et de clôture d'un exercice multi-devises **ouvert** ; Administrateur ou Comptable, clés `read-write`. Corps `{ "openingRateKind", "closingRateKind", "applyToNextOpening"? }`, genres `"day"` \| `"month"` obligatoires (sinon `400 VALIDATION_ERROR`), `applyToNextOpening` booléen, `false` par défaut : vrai, et le genre de clôture changé, l'exercice **suivant**, s'il existe et est ouvert, prend ce genre pour son ouverture. Réponse `200 { fiscalYear, nextFiscalYear }` : l'exercice réglé (forme de `GET /fiscal-years/{id}`) et `{ id, openingRateKind, applied, reason? }` pour l'exercice suivant — `applied: false`, `reason: "closed"` s'il est clos, laissé tel quel —, `null` si rien ne le concerne. Mêmes genres : `200` sans rien écrire. Refus, dans l'ordre : `400` (corps), `404` (exercice inconnu ou d'une autre société), `409 MULTI_CURRENCY_DISABLED` (`details.fiscalYearId`, exercice mono-devise), `400 FISCAL_YEAR_CLOSED`. Aucune écriture comptable n'est modifiée ; les cases neuves reçoivent la copie des cours déjà récupérés. Trace `fiscal_year.rate_kinds_updated`. Rejouée sur interblocage. Le genre de clôture est celui qu'emploient la réévaluation de fin d'exercice (note ¹⁰ᵇ) et le contrôle de clôture `FOREIGN_ACCOUNTS_NOT_REVALUED`.

**La récupération automatique.** Sans appel, Kesh récupère seul les mois utiles aux exercices multi-devises ouverts (accès sortant HTTPS vers l'AFC, mandataire par `HTTPS_PROXY` ; manuel d'administration) ; son dernier passage se lit par `GET /exchange-rates/status` (`trigger: "auto"`). Les cours journaliers d'ouverture et de clôture se récupèrent par `POST /exchange-rates/fetch` avec `date`.

### Écritures en devise — saisie, soldes d'ouverture, conversion

*(Depuis la v0.19.0.)* Une ligne sur un compte en devise porte `foreign`. Ses `debit`/`credit` restent les montants en **CHF** (devise principale) ; `foreign` dit le montant en devise et le cours.

**La devise d'une ligne est celle de son compte.** `foreign.currency` est **facultatif** à l'envoi ; s'il est donné, il doit égaler la devise du compte (sinon `400 FX_CURRENCY_MISMATCH`, `details { line, expected, provided }`) — un client qui l'omet renonce à cette garde contre un compte dont la devise aurait changé. Une ligne en devise sur un compte CHF rend `400 FX_ACCOUNT_IN_CHF` ; une ligne CHF sur un compte en devise, `400 ACCOUNT_REQUIRES_CURRENCY`. La réponse porte toujours `foreign.currency` (lue sur le compte) ; une ligne CHF n'a **pas** de clé `foreign`.

**Une ligne se passe sans calcul du client** : `foreign { currency?, amount, rate?, chf?, rateSource?, side? }`, décimaux en chaînes.
- `rate` **ou** `chf` : sans `rate`, le serveur déduit le cours du CHF (CHF ÷ montant à dix décimales, ajusté au dernier chiffre pour redonner exactement le CHF ; aucun cours ne convient → `400 FX_AMOUNT_MISMATCH`, `details.provided` = votre CHF, `details.expected` = le CHF du cours arrondi ; le message demande de corriger le CHF ou de donner le cours). Le CHF de référence est `chf`, ou `debit` + `credit` ; s'ils sont donnés tous deux, ils doivent s'égaler (`FX_AMOUNT_MISMATCH`, `details.expected` = `chf`, `details.provided` = `debit` + `credit`). Le message dit lequel des trois cas est refusé : CHF contraire au cours, aucun cours possible, `chf` contraire à `debit`/`credit`.
- `debit`/`credit` **ou** `side` (`"debit"` | `"credit"`) : sans `debit` ni `credit`, le serveur pose le CHF (`chf`, ou `round(montant × cours, 2)` loin de zéro) du côté `side`. Avec `side`, `debit` et `credit` à `"0"` valent des colonnes absentes : le CHF est calculé, sur toutes ces routes, et une telle ligne sans cours ni `chf` rend `400 VALIDATION_ERROR` *(depuis le correctif des colonnes à 0, prochaine release planifiée ; auparavant `FX_AMOUNT_MISMATCH`, ou `FX_VALUE_OUT_OF_RANGE` sans cours)* ; sans `side`, la ligne est refusée (`FX_AMOUNT_MISMATCH`, ou `FX_VALUE_OUT_OF_RANGE` sans cours). ⚠️ **Une ligne CHF sans `debit` ou sans `credit` rend désormais `400 VALIDATION_ERROR`, non plus le `422` d'un champ manquant** — sur `POST`/`PUT /journal-entries` et sur `POST /opening-balances` (la génération) ; le complément `POST /opening-balances/complete` tient toujours une colonne absente pour 0.
- `rateSource` facultatif : `"afc"` ou `"manual"` (`"revaluation"` et toute autre valeur → `400 VALIDATION_ERROR`, sur toutes ces routes). Absent, le serveur qualifie la ligne : `afc` si le cours égale le cours AFC retenu par la société pour le mois de la date, `manual` sinon. Une ligne **sans `rate`**, sans `rateSource` ou à `rateSource: "afc"`, dont le CHF est celui que donne le cours AFC retenu du mois, prend **ce** cours et `afc` ; sinon, sans `rateSource`, le cours déduit et `manual` ; à `"afc"`, `400 FX_RATE_NOT_AFC` (ou `404 RATE_UNAVAILABLE` sans cours retenu pour le mois). À `rateSource: "manual"`, toujours le cours déduit, `manual`.
- `FX_RATE_NOT_AFC` porte `details.expectedRate` (le cours AFC attendu) — `null` quand la société a saisi son propre cours pour ce mois (rien à reprendre ; renvoyez la ligne en `manual`). Bornes : montant > 0, au plus quatre décimales et 10¹³ ; cours > 0, au plus dix décimales et 10⁶ ; CHF arrondi non nul (`FX_LINE_ROUNDS_TO_ZERO`) et au plus 10¹³ (`FX_VALUE_OUT_OF_RANGE`). Chaque refus de ligne porte `details.line`, le rang 1-based dans `lines`.
- **Une seule devise étrangère par écriture** (`400 FX_MULTIPLE_CURRENCIES`, `details.currencies`), sauf l'écriture d'ouverture et son complément. Une écriture datée dans un exercice **mono-devise** (clôturé avant l'activation, même rouvert) refuse toute ligne en devise : `409 MULTI_CURRENCY_DISABLED`, `details.fiscalYearId`.

**Soldes d'ouverture et complément.** `POST /opening-balances` et `POST /opening-balances/complete` acceptent les mêmes champs `foreign`, analysés par la même fonction ; ils admettent plusieurs devises. Chaque refus d'une ligne en devise du complément rend son code en `400`, contrôlé avant l'écriture. ⚠️ *Depuis la v0.21.0* ([#513](https://github.com/guycorbaz/kesh/issues/513)), le refus d'un compte de produits ou de charges dans le bilan d'ouverture se juge sous verrou, au moment de l'écriture, ce qui change la précédence des refus de `POST /opening-balances` : une requête qui porte à la fois un tel compte et un déséquilibre rend `ENTRY_UNBALANCED` (et non plus `VALIDATION_ERROR`), et une partie en devise jugée invalide par la validation de l'écriture (cours **et** débit ou crédit CHF fournis) rend son code `FX_*` ; le statut reste `400`. `GET /opening-balances/status` porte `currency` sur les comptes complétables en devise (absent pour un compte CHF). **Le cours d'ouverture à proposer** est la case `opening` de `GET /fiscal-years/{id}/exchange-rates` (cours retenu par la société à la veille de l'ouverture, ou au dernier mois de l'exercice précédent, selon le genre d'ouverture de l'exercice ; `null` sans cours) — le client ne recalcule ni la date ni le genre (§ « Cours de change »).

**La ligne de différence de change.** Un écart entre débits et crédits CHF d'une écriture en devise se solde par une ligne CHF ordinaire, sur les comptes de différence **du compte en devise** : ses comptes propres (`fxGainAccountId`/`fxLossAccountId` de `GET /accounts`), sinon ceux de la société (`GET /companies/current`) — au crédit du compte de gains si les débits l'emportent, au débit du compte de pertes sinon.

**Achat avec TVA en devise.** Aucune route ne calcule l'écriture : passez les lignes par `POST /journal-entries`. Règle de l'écran : `HT` = montant HT arrondi au centime ; `TVA` = `round(HT × taux ÷ 100, 2)` **en devise**, loin de zéro ; `TTC` = `HT` + `TVA` ; une ligne sur un compte en devise porte `foreign` (montant, cours) et son CHF `round(montant × cours, 2)` — ou omettez `debit`/`credit` avec `side` ; une ligne sur un compte CHF (l'impôt préalable toujours) reçoit `round(montant en devise × cours, 2)` au **même** cours. Un écart d'un centime se solde par une ligne de différence.

**`POST /api/v1/journal-entries/conversions`** — une conversion entre deux devises, par le compte de conversion de la société (`fxTransitAccountId`) : **deux écritures dans une transaction**, tout ou rien. Mêmes rôles que `POST /journal-entries` (clés `read-write` comprises). Corps `{ "entries": [écriture, écriture], "completeDifference"?, "confirmNotDuplicate"? }`, chaque écriture au format de `POST /journal-entries` ; réponse `201 { "entries": [ … ] }` dans l'ordre du corps ; audit `journal_entry.created` ×2.
- Chaque écriture passe tous les contrôles de `POST /journal-entries`. Le compte de conversion est revalidé (`400 FX_ACCOUNT_INVALID`, `details.field: "fxTransitAccountId"`) et doit figurer au **débit net** de l'une et au **crédit net** de l'autre, pour le même CHF (sinon `400 FX_CONVERSION_TRANSIT_UNBALANCED`, `details { entry1, entry2 }` : les soldes nets). Les deux écritures doivent être dans **deux devises différentes**, CHF comprise (les comptes de charge — frais — ne comptent pas quand l'écriture porte un autre compte) : sinon `400 VALIDATION_ERROR`, sans `details.entry` — passez alors deux écritures ordinaires.
- **La ligne de différence** va dans l'écriture où le compte de conversion est au **crédit** net. Elle n'est **calculée par le serveur que sur demande** : `completeDifference: true` ; sans lui, une écriture déséquilibrée rend `400 ENTRY_UNBALANCED`. Avec lui et une ligne de différence déjà portée par l'écriture → `400 VALIDATION_ERROR`. Elle n'est complétée que si elle porte **un seul** compte en devise hors comptes de charge, au **débit** net ; des frais au **débit** de comptes de charge **de la même devise** y sont admis et comptés **avant** la différence, jamais dans elle — un tel frais au crédit rend `400 VALIDATION_ERROR`, un compte d'une autre devise `400 FX_MULTIPLE_CURRENCIES`. Le CHF du compte de conversion est donc celui de l'autre écriture, qui doit s'équilibrer seule. ⚠️ **La ligne calculée absorbe tout écart** de l'écriture complétée — montant, cours, frais oubliés — en gain ou perte de change : relisez-la dans la réponse `201`. Une ligne calculée au-delà de 10¹³ CHF rend `400 FX_VALUE_OUT_OF_RANGE`, `details.line` étant alors le rang qu'elle aurait eu (dernière ligne + 1). Une ligne de différence portée par le corps doit employer les comptes du compte en devise (gains au crédit, pertes au débit), sinon `400 VALIDATION_ERROR`.
- ⚠️ **Le refus des conversions en double, *depuis la v0.21.0*** ([#1365](https://github.com/guycorbaz/kesh/issues/1365)). Chacune des deux écritures passe la règle de `POST /journal-entries` (§ « Saisir une écriture » : même date, même journal, même libellé, mêmes lignes ; contre-passées exclues), **dans l'ordre chronologique** : la **première** écriture identique à une écriture déjà enregistrée fait refuser **toute** la conversion — `409 JOURNAL_ENTRY_PROBABLE_DUPLICATE`, `details : { journalEntryId, entryNumber, entryDate, confirmable, entry }`, `entry` étant son rang (1 ou 2) **dans le corps** —, et rien n'est écrit. **Une seule** écriture identique suffit. Le libellé comparé est celui que vous envoyez : deux conversions de mêmes dates, mêmes comptes et mêmes montants et libellés ne se distinguent que par la confirmation. `confirmNotDuplicate: true` **au niveau du corps** (booléen, facultatif) lève le refus des deux écritures, dont chacune levée s'inscrit au journal d'audit (`journal_entry.duplicate_confirmed`, une entrée par écriture) ; un `confirmNotDuplicate` dans `entries[i]` est **ignoré**. Un `confirmNotDuplicate` non booléen ou `null` rend `400 VALIDATION_ERROR` (alors que `POST /journal-entries` rend `422` : écart connu, deux contrôles de corps différents). Le doublon vient **après** les refus propres à la conversion (compte de conversion, devises, équilibre) ; celui de la première écriture est rendu avant les refus de création de la seconde (exercice, période, comptes). Les conversions que Kesh passe seul (rapprochement de prestataire : PayPal, Stripe, Wise) ne sont pas comparées.
- Un refus qui vise une écriture porte `details.entry` (1 ou 2, son rang dans le corps) en plus de ses `details` ; `FX_ACCOUNT_INVALID` du compte de conversion et `FX_CONVERSION_TRANSIT_UNBALANCED` n'en portent pas. `FX_ACCOUNT_INVALID` d'un compte d'écart de change, lu pour la ligne d'écart d'une écriture, porte `details.entry` (l'écriture qui porte ou reçoit la ligne d'écart), avec `details.field` et `details.reason`, et, seulement quand la paire est propre au compte en devise, `details.holderAccountId`. `entries` d'une autre longueur que 2, ou un `completeDifference` non booléen → `400 VALIDATION_ERROR`. Les deux écritures sont créées dans l'ordre de leurs dates ; un interblocage est rejoué par le serveur.

**La réévaluation** des livres importés se repasse par `POST /fiscal-years/{id}/fx-revaluation` avec `rates`. **L'activation** du multi-devises se fait par une session d'Administrateur en `Authorization: Bearer`, jamais par une clé d'API (ci-dessus).

### Compte miroir

*(Depuis la v0.23.0 ; changement additif.)* Un compte peut désigner un **compte miroir** : un compte de présentation, de l'autre côté du même rapport, sur lequel son solde, quand il est **de sens inverse**, sera présenté dans le bilan ou le compte de résultat — sans écriture ni compensation. L'effet sur les rapports est décrit avec eux (« Les comptes miroirs au bilan et au compte de résultat ») ; ici, le champ et ses règles.

**Le champ.** Chaque compte de `GET /accounts` et des réponses de `POST /accounts`, `PUT /accounts/{id}`, `PUT /accounts/{id}/archive` et `PUT /accounts/{id}/reactivate` porte `mirrorAccountId` (identifiant du compte miroir), **absent** quand le compte n'en a pas. Le sens inverse — les comptes qui désignent un compte comme leur miroir — n'est pas rendu : il se déduit de `GET /accounts` (`includeArchived=true` pour compter les sources archivées).

- **`POST /accounts`** : `mirrorAccountId` facultatif ; un identifiant le pose, `null` ou absent = aucun miroir.
- **`PUT /accounts/{id}`** : à **trois états**, comme `currency` — **absent = inchangé** (un client qui ne connaît pas le champ n'efface rien), `null` = lien retiré, un identifiant = le miroir posé. Reposer le miroir déjà posé est un no-op (ni version, ni trace).
- Trace : `account.created` ou `account.updated` du compte **source**, `mirrorAccountId` dans l'instantané (`before` et `after`). Le compte miroir n'est ni versionné ni tracé par la pose.

**Les règles.** Le compte miroir est un compte de la société, actif, autre que le compte lui-même, **de l'autre côté du même rapport** (un compte de passif pour un compte d'actif et inversement, un compte de charges pour un compte de produits et inversement) et **un compte de présentation** : non imputable (`postable: false`), sans rôle, sans aucune ligne d'écriture. Un compte qui porte un rôle de fonds propres (`EquityCapital`, `EquityOther`, `RetainedEarnings`, `CurrentYearResult`) ne désigne pas de miroir. Les miroirs ne s'enchaînent pas : un compte miroir n'a pas lui-même de miroir, et un compte qui est le miroir d'un autre n'en désigne pas. **Un compte de groupe n'est pas un compte miroir** : le compte demandé n'a aucun sous-compte (archivés compris), et un compte miroir ne reçoit pas de sous-compte tant qu'il est désigné — ni par `POST /accounts` sous lui, ni par un `PUT` qui y range un compte (`parentId`) ; la règle se juge sur l'état après le geste. **Plusieurs comptes peuvent partager un même compte miroir.** Un compte miroir peut être tenu dans une autre devise que sa source.

**`MIRROR_ACCOUNT_INVALID`** (`400`) — le miroir demandé est refusé, rien n'est écrit. `details.reason`, **liste close**, dans l'ordre où les règles sont jugées : `self` (le compte lui-même), `unknown` (introuvable ou d'une autre société, non distingués), `archived`, `accountType` (pas de l'autre côté du même rapport — y compris quand le `PUT` retype le compte source), `equity` (la source porte un rôle de fonds propres), `notPresentationAccount` (le compte demandé est imputable, porte un rôle ou une ligne d'écriture), `hasChildren` (le compte demandé a des sous-comptes, archivés compris, ou le même geste range la source sous lui), `chain` (le compte demandé a lui-même un miroir, ou la source est déjà le miroir d'un autre compte ; `details.linkedAccountNumber` nomme le compte déjà lié). Le `message`, traduit, nomme le compte en cause.

**`ACCOUNT_IS_MIRROR`** (`409`) — un geste refusé sur un compte qui est le miroir d'au moins un compte. `details.reason` : `archive` (l'archiver — `confirmDesignated` ne lève pas ce refus), `postable` (le rendre imputable), `accountType` (le retyper), `role` (lui poser un rôle), `child` (lui donner un sous-compte : `POST /accounts` avec ce compte pour `parentId`, ou `PUT /accounts/{id}` qui y range un compte par `parentId`) ; `details.sources[{ id, number, name, active }]` nomme les comptes qui le désignent. Le remède est de retirer d'abord le lien de chaque source (`PUT` avec `"mirrorAccountId": null`) ; une source **archivée** ne se modifie pas : il faut la réactiver d'abord, ce que le `message` dit alors. Une écriture qui vise un compte miroir est refusée comme sur tout compte non imputable : **`400 ACCOUNT_NOT_POSTABLE`**.

**Un lien hors règle** — écrit par une restauration de sauvegarde ou en SQL — est rendu tel quel par `GET /accounts`, mais ignoré des rapports ; il se corrige par un `PUT` avec `"mirrorAccountId": null`.

**Optimisme.** La version du compte modifié est contrôlée comme pour tout `PUT` (`409 OPTIMISTIC_LOCK_CONFLICT`). La pose et l'archivage concurrents d'un même compte miroir sont sérialisés ; un interblocage entre eux est rejoué par le serveur (le second geste reçoit alors le refus métier, non une erreur `500`).

**L'export global** (`GET /exports/global.zip`) : `accounts.csv` gagne la colonne `mirror_account_id` **en fin de ligne, après `updated_at`** (vide = aucun miroir) ; les colonnes d'avant ne bougent pas. Depuis la v0.27.0, le code TVA par défaut suit, puis, depuis le gel de compte, deux colonnes de plus, **toujours en fin de ligne** (« Geler un compte » ci-dessous). Le fichier compte ainsi **dix-neuf colonnes** (seize depuis la v0.23.0), une ligne par compte du plan, archivés compris (séparateur `;`, fin de ligne CRLF, BOM UTF-8 en tête), dans cet ordre : `id` ; `company_id` ; `number` et `name` (texte : une cellule qui commence par `=`, `+`, `-` ou `@` est précédée d'une apostrophe, et une tabulation ou un saut de ligne devient une espace) ; `account_type` (`Asset`, `Liability`, `Revenue`, `Expense`) ; `parent_id` (vide pour un compte racine) ; `active` (`true` ou `false` ; `false` = archivé) ; `role` (`Receivable`, `DefaultRevenue`, `Payable`, `VatRecoverable`, `VatPayable`, `VatSettlement`, `EquityCapital`, `EquityOther`, `RetainedEarnings`, `CurrentYearResult`, et, *depuis la v0.27.0*, `VatPayableDeferred`, `VatRecoverableDeferred`, `ForeignVatPayable`, `ForeignVatRecoverable` ; vide sans rôle) ; `postable` (`true` ou `false`) ; `currency` (vide = CHF) ; `fx_gain_account_id` et `fx_loss_account_id` (les comptes de différence de change propres au compte, vides = ceux de la société) ; `version` (le verrou optimiste) ; `created_at` et `updated_at` (UTC, `AAAA-MM-JJTHH:MM:SSZ`) ; `mirror_account_id` (l'`id` du compte miroir, vide = aucun) ; *depuis la v0.27.0*, `default_vat_code_id` (le code TVA par défaut, vide = aucun) ; `frozen_full_through` et `frozen_amounts_through` (les bornes du gel complet et du gel des montants, `AAAA-MM-JJ`, vides = aucun gel).

### Code TVA par défaut d'un compte — `defaultVatCodeId`

*Depuis la v0.27.0* ([#396](https://github.com/guycorbaz/kesh/issues/396)). Un compte peut **proposer** un code TVA à la saisie (jamais l'imposer) : `defaultVatCodeId`, l'identifiant d'un code de `GET /vat-codes`.

- **Réponses** (`GET /accounts`, `POST /accounts`, `PUT /accounts/{id}`, archivage, réactivation) : `defaultVatCodeId` est **absent** quand le compte n'a pas de défaut — le JSON d'un compte sans défaut ne change pas.
- **`POST /accounts`** : `defaultVatCodeId` facultatif (absent ou `null` = aucun).
- **`PUT /accounts/{id}`** : **absent = inchangé** (aucune exigence neuve pour un client qui ne connaît pas le champ), `null` = retiré, un entier = posé.
- **Refus**, dans cet ordre, seulement quand le corps pose un code : code inconnu ou d'une autre société → `400 VALIDATION_ERROR` dont le message nomme `defaultVatCodeId` ; code **désactivé** → `400 VALIDATION_ERROR` nommant `defaultVatCodeId`, **sauf** si ce code est déjà le défaut du compte ; puis, que le code soit posé ou gardé, un défaut sur un **compte de TVA** (rôles `VatPayable`, `VatRecoverable`, `VatPayableDeferred`, `VatRecoverableDeferred`, `ForeignVatPayable`, `ForeignVatRecoverable`), y compris quand c'est le **rôle** qui change sur un compte qui porte un défaut → `400 VAT_DEFAULT_ON_VAT_ACCOUNT`, `details.accountId` à la modification (à la création, le compte n'a pas encore d'identifiant : pas de `details`). Un rôle de TVA avec un code inconnu rend donc le premier refus.
- Archiver ou réactiver un compte ne touche pas son défaut ; changer le défaut ne touche **aucune** ligne d'écriture.
- **Trace** : `account.created`, `account.updated` (et `account.retyped`), l'archivage et la réactivation portent `defaultVatCodeId` dans l'instantané, `null` compris.
- **Deux rôles de compte neufs**, `VatPayableDeferred` (TVA due sur créances ouvertes) et `VatRecoverableDeferred` (impôt préalable sur dettes ouvertes), préparent le mode « contre-prestations reçues » ; ils ne sont pas uniques par société, et se posent sur un compte d'actif ou de passif. *(Depuis la v0.32.0.)* La validation des pièces d'une année en reçu écrit sur l'**unique** compte actif, imputable, en CHF de chaque rôle (§ *Les pièces d'une année en contre-prestations reçues*).
- **Deux rôles de TVA étrangère** (*depuis la v0.27.0*), `ForeignVatPayable` (TVA étrangère due) et `ForeignVatRecoverable` (TVA étrangère récupérable), préparent la TVA due à l'étranger : non uniques par société, sur un compte d'actif ou de passif ; ce sont des comptes de TVA (jamais de code par défaut, `VAT_DEFAULT_ON_VAT_ACCOUNT`), et la ligne de TVA d'un code étranger s'y passe (rangs 6 et 6 bis du § « Lignes codées TVA »).

### Les codes TVA par défaut proposés — `GET /api/v1/accounts/vat-defaults/proposals`, `POST /api/v1/accounts/vat-defaults`

*Depuis la v0.27.0.* Kesh **propose** un code TVA par défaut pour chaque compte qui n'en a pas ; l'utilisateur accepte, corrige ou laisse vide, puis pose les défauts retenus en un lot. Rien n'est posé sans l'envoi du lot.

**`GET /accounts/vat-defaults/proposals`** — Administrateur et Comptable (Consultation → `403`) ; **ouverte à toute clé**, `read` comprise. N'écrit rien. Réponse :

```json
{
  "accounts": [
    { "accountId": 41, "number": "3000", "name": "Ventes de marchandises", "accountType": "Revenue",
      "version": 3, "proposal": { "rule": "sale", "source": "type", "vatCodeId": 7 } },
    { "accountId": 52, "number": "5000", "name": "Salaires", "accountType": "Expense",
      "version": 1, "proposal": { "rule": "none", "source": "plan", "vatCodeId": null, "reason": "PLAN" } }
  ],
  "excluded": { "withDefault": 12, "vatAccounts": 3, "notPostable": 9, "archived": 2 }
}
```

- **Comptes listés** : actifs, imputables, sans défaut, hors comptes de TVA, triés par numéro. Les autres sont **comptés** dans `excluded`, chacun dans une seule catégorie, la première qui s'applique dans l'ordre `archived`, `vatAccounts`, `notPostable`, `withDefault`.
- **La règle** (`rule`), d'après le **type** du compte — jamais son numéro : un produit → `sale` (vente au taux normal) ; une charge → `material` (impôt préalable sur le matériel et les services, chiffre 400) ; un actif ou un passif → `none` (`reason: "BALANCE_SHEET"`). Le rôle ne sert qu'à écarter les comptes de TVA, qui n'ont jamais de défaut.
- **L'indication du plan livré** (`source: "plan"`) affine la règle pour un compte **resté tel que le plan l'a posé** — même numéro, même type, et l'un des quatre noms (français, allemand, italien, anglais) du plan : `investment` (immobilisations, chiffre 405), `none` (salaires, charges sociales, loyers, assurances, amortissements, charges et produits financiers, extraordinaires, impôts directs… ; `reason: "PLAN"`), et, pour une association, `excluded` (cotisations des membres, prestations exclues, chiffre 230), `outsideDonation` (dons, chiffre 910) et `outsideSubsidy` (subventions, chiffre 900). Un compte renuméroté, retypé ou renommé reçoit la règle du type.
- **Le code** (`vatCodeId`) se cherche par ses **attributs** — genre, chiffre posé, catégorie de taux —, jamais par son nom : parmi les codes **actifs**, **suisses**, **valides en méthode effective** et **déductibles à 100 %** de la société, celui du jeu suisse s'il y est, sinon le plus petit identifiant. Aucun → `vatCodeId: null`, `reason: "NO_MATCHING_CODE"` (jeu non installé, code désactivé, ou codes d'une autre méthode seulement : choisir alors un code dans la liste).
- La proposition **ne lit ni l'inscription, ni la méthode, ni le mode** de la société : le défaut d'un compte n'est pas daté et se pose dans le référentiel de la méthode effective ; une ligne saisie en TDFN ou aux taux forfaitaires le traduit par son équivalence (§ « Lignes codées TVA »).

**`POST /accounts/vat-defaults`** — Administrateur et Comptable ; **fermée à toute clé** (§4). Corps :

```json
{ "accounts": [ { "accountId": 41, "version": 3, "vatCodeId": 7 }, { "accountId": 60, "version": 1, "vatCodeId": 12 } ] }
```

- `accountId`, `version` (celle de la proposition) et `vatCodeId` **exigés**, entiers. Accepter = renvoyer le code proposé, corriger = en envoyer un autre, **laisser vide = ne pas envoyer le compte**.
- **Ordre des refus globaux** : authentification (clé `read` → `403 API_KEY_READ_ONLY`) → lecture du corps (corps illisible, champ absent ou d'un autre type → `400 VALIDATION_ERROR`, jamais `422`) → clé `read-write` → `403 API_KEY_OPERATION_FORBIDDEN` → forme : `accounts` vide, plus de **500** éléments, `accountId` nul ou négatif, `accountId` en double → `400 VALIDATION_ERROR`. Rien n'est écrit.
- **Le lot** : une transaction, les comptes par `accountId` croissant, **un refus par élément n'annule pas les autres** ; chaque compte est jugé sur l'état validé au moment où il est traité, comme par un `PUT /accounts/{id}` seul. Réponse `200` :

```json
{ "accepted": [ { "accountId": 41, "version": 4, "defaultVatCodeId": 7 } ],
  "failed": [ { "accountId": 60, "errorCode": "OPTIMISTIC_LOCK_CONFLICT", "details": null } ] }
```

- **Refus par élément** (`failed[]`, codes constants, aucun message) : `NOT_FOUND` (compte inconnu ou d'une autre société) ; `OPTIMISTIC_LOCK_CONFLICT` (la `version` a changé) ; `VAT_DEFAULT_ALREADY_SET` (le compte porte déjà un défaut, `details.defaultVatCodeId`) ; `VALIDATION_ERROR` (code inconnu ou d'une autre société, `details.reason: "unknown"` ; code désactivé, `"inactive"`) ; `VAT_DEFAULT_ON_VAT_ACCOUNT` (compte de TVA, `details.accountId`) ; `ILLEGAL_STATE_TRANSITION` (compte archivé entre-temps) ; tout autre refus de base, son code, `details: null`.
- **Trace** : `account.updated` par compte modifié, avec `defaultVatCodeId` dans l'instantané ; un élément refusé n'écrit rien.
- **Ce que le lot ne fait pas** : il ne **retire** ni ne **remplace** un défaut (c'est `PUT /accounts/{id}`), et il ne touche **aucune ligne d'écriture** — une ligne sans code reste sans code, une ligne codée garde son code.
- **Interblocage** : le lot entier est rejoué ; jamais un interblocage dans `failed[]`.

### Recoder les écritures sans code TVA — `GET /api/v1/vat-recoding/lines`, `POST /api/v1/vat-recoding/apply`

*Depuis la v0.27.0.* Les écritures passées avant le codage — factures, avoirs et factures fournisseur validées comprises, **par leurs écritures** — reçoivent leur code TVA **par lots** : Kesh liste les lignes sans code et le code qu'il propose, l'utilisateur confirme. Aucun code n'est posé sans l'envoi du lot, et aucun gel n'est contourné.

En TDFN et au taux forfaitaire, le code proposé est l'équivalent du défaut du compte pour la méthode — pour une vente, le **code d'activité** ; une vente imposable sans activité et une vente à option (chiffre 205) ne sont jamais proposées (*depuis la v0.32.0*). Le recodage ne rend pas `VAT_NET_RATE_MISSING` ni `VAT_NET_RATE_METHOD_MISMATCH` ; sa vérification à blanc (`check`) et son application rendent `VAT_LINE_NOT_SERVED_BY_METHOD` (§ « Lignes codées TVA »).

**`GET /vat-recoding/lines?from=AAAA-MM-JJ&to=AAAA-MM-JJ[&accountIds=…][&cursor=…][&limit=…]`** — Administrateur et Comptable (Consultation → `403`) ; ouverte aux clés d'un Administrateur ou d'un Comptable, `read` comprise. N'écrit rien.

- **Paramètres** : `from` et `to` **exigés** (bornes incluses de la date de l'écriture, plage 1000-9999 ; `from > to` → `400 VALIDATION_ERROR` nommant `to`) ; `accountIds` facultatif, entiers séparés par des virgules, **200 au plus** — absent, les comptes de la société qui portent un **code par défaut**, archivés compris ; un compte inconnu, d'une autre société ou **de TVA** → `400 VALIDATION_ERROR` nommant `accountIds` (les lignes des comptes de TVA se rattachent par l'appariement, non par le recodage) ; `cursor` = le `nextCursor` de la page précédente (mal formé → `400`) ; `limit` = écritures par page, **1 à 200**, défaut 50 — hors bornes, `400 VALIDATION_ERROR` nommant `limit` (jamais écrêté).
- **Borne basse** : le recodage commence au 1er janvier de la **première année de TVA réglée** couverte par une inscription (`firstAssessedYear`). `from` antérieur → `400 VAT_RECODING_BEFORE_FIRST_YEAR`, `details: { "firstAssessedYear": 2024 }`. Aucune année réglée → `200` avec `firstAssessedYear: null` et une liste vide.
- **Lignes candidates** : sans code TVA, d'une écriture de la société datée dans la période, sur un compte retenu (jamais un compte de TVA). Sont listées les écritures qui en portent au moins une, par date puis identifiant, avec **toutes** leurs lignes (`candidate` marque celles du filtre). Une page rend au plus 5000 lignes : elle s'arrête avant l'écriture qui dépasserait, et `nextCursor` reprend à celle-ci ; `nextCursor: null` à la dernière page. `totals.linesWithoutCode` compte les candidates du filtre entier.

```json
{
  "firstAssessedYear": 2024,
  "totals": { "linesWithoutCode": 1834 },
  "entries": [
    { "entryId": 812, "entryNumber": 41, "entryDate": "2024-03-04", "journal": "Achats", "description": "…",
      "version": 2, "reversesEntryId": null, "reversesEntryNumber": null,
      "reversedByEntryId": 950, "reversedByEntryNumber": 77,
      "vatAttributes": { "verdict": "allowed", "cause": null },
      "fxRevaluation": false,
      "lines": [
        { "lineId": 2301, "lineOrder": 1, "accountId": 60, "accountNumber": "4000", "debit": "100.00", "credit": "0.00",
          "candidate": true, "proposal": { "vatCodeId": 12, "source": "account", "group": 1 } },
        { "lineId": 2302, "lineOrder": 2, "accountId": 5, "accountNumber": "1020", "debit": "0.00", "credit": "100.00",
          "candidate": false }
      ],
      "check": { "warnings": [] }
    }
  ],
  "nextCursor": "323032342d30332d30343a383132"
}
```

- **`vat`** d'une ligne : son attribut actuel, forme de l'objet `vat` d'une ligne d'écriture (§ « Lignes codées TVA »), **omis** sans code.
- **La proposition** (`proposal`, candidates seulement) : le **défaut du compte**, s'il est actif, valide pour la méthode de l'année de l'écriture et offert à cette méthode (`source: "account"` ; le code sans impôt préalable n'est offert qu'en méthode effective, *depuis la v0.29.0*), sinon son **équivalent** pour cette méthode (`"equivalence"`) ; à une date non assujettie, seul un défaut hors champ ou une vente sans catégorie se propose. `group` : le groupe que prendrait la ligne (celui d'une **ligne de base** du même code dans l'écriture, sinon le plus petit numéro libre — jamais le groupe d'une ligne de TVA sans base). Sans proposition, `{ "vatCodeId": null, "reason": … }`, et la raison :

| `reason` | Sens |
|---|---|
| `NO_DEFAULT` | le compte ne porte aucun code par défaut |
| `NOT_ASSESSED` | la société n'est pas assujettie à la date de l'écriture |
| `DEFAULT_NOT_VALID` | le défaut est inactif, non valide pour la méthode ou non offert à la méthode (le code sans impôt préalable hors méthode effective), sans équivalent actif, valide et offert |
| `RECEIVED_MODE` | l'année est décomptée selon les contre-prestations **reçues** : la TVA y naît du règlement, et le recodage ne s'y fait pas (refusé à l'application) |
| `NET_RATE_VAT_LINE` | TDFN ou taux forfaitaire, et l'écriture porte une ligne sur un compte de TVA : corrigez-la d'abord (`PUT`), puis recodez-la (refusé à l'application) |
| `VAT_LINE_TO_PAIR` | l'écriture porte une ligne sur un compte de TVA **sans code** : sa base et sa TVA se rattachent ensemble par l'appariement (§ « Apparier les lignes de TVA ») ; un code choisi à la main s'applique |
| `ENTRY_PARTLY_CODED` | l'écriture porte déjà une ligne codée (p. ex. la part non déductible d'une scission) ; un code choisi à la main s'applique |

  Les quatre dernières raisons valent pour **toute** l'écriture : aucune de ses lignes n'est proposée.
- **`vatAttributes`** : ce que les gels permettent au geste « attributs de TVA » (forme `GestureVerdictResponse` du détail d'une écriture) — `refused` (exercice clos ou exercice postérieur clos : rouvrez l'exercice ; décompte de TVA déposé, `VAT_RETURN_FROZEN` ou `VAT_PERIOD_FILED` : rouvrez le décompte ; gel complet d'un compte de l'écriture ; période verrouillée, `PERIOD_LOCKED` : levez le verrou ou reculez-le avant la date de l'écriture), `allowed` (gel des montants compris). *Depuis la v0.27.0*, ce geste ne rend plus `needsAcknowledgement` : la période verrouillée, qui le rendait, est `refused`. **Conseil, non garantie** : la lecture se fait sans verrou ; l'application rejuge.
- **`fxRevaluation`** : `true` pour une écriture de réévaluation de change, refusée à l'application.
- **`check`** : les contrôles de TVA de l'écriture **après** pose des codes proposés (rôle `base`), joués à blanc — `{ "warnings": [ … ] }` (forme des avertissements d'une écriture : en méthode effective, un code imposable sur une écriture sans ligne de TVA rend `VAT_AMOUNT_DEVIATION`, `found: "0.00"`) ou `{ "refusal": { "code": "VAT_…", "line": n, "group": g } }` (`line` = `lineOrder` de la ligne refusée ; `reason` seulement pour le refus de date non assujettie). Toujours présent ; `{ "warnings": [] }` pour une écriture sans proposition, refusée par les gels ou de réévaluation. Des codes, jamais de message.

**`POST /vat-recoding/apply`** — Administrateur et Comptable ; clés `read-write` (une clé `read` → `403`). Corps :

```json
{
  "entries": [
    { "entryId": 812, "version": 2, "lines": [ { "lineId": 2301, "vatCodeId": 12 } ] },
    { "entryId": 950, "version": 1, "lines": [ { "lineId": 2702, "vatCodeId": 12 } ] }
  ],
  "acknowledgeClosedPeriods": false
}
```

- `vatCodeId` **exigé** par ligne : le code proposé (accepter) ou un autre (corriger) ; une ligne non envoyée reste sans code. Le serveur pose le rôle **`base`** et **attribue le groupe** (règle ci-dessus, sur l'état relu sous verrou) : le client n'envoie ni rôle ni groupe.
- **Refus de forme**, avant toute lecture → `400 VALIDATION_ERROR` : `entries` absent ou vide ; plus de **200** écritures ou de **1000** lignes au total ; `entryId`, `lineId` ou `vatCodeId` nul ou négatif ; `entryId` ou `lineId` en double ; écriture sans ligne ; champ absent ou d'un autre type. Rien n'est écrit.
- **Le lot** : une transaction, les écritures par `entryId` croissant — `accepted` et `failed` suivent cet ordre, non celui de la requête ; **un refus par écriture n'annule pas les autres**. Chaque écriture passe par le geste « attributs de ligne » (§ « Modifier les attributs d'une écriture ») : `version`, lignes, gels, accusé et contrôles de TVA y sont jugés ; les montants, les comptes, le lettrage et les identifiants de ligne ne changent pas. L'accusé (`acknowledgeClosedPeriods`, défaut `false`) se donne pour le lot et ne vaut que pour un **Administrateur en session** (jamais une clé), et seulement pour les écritures qui l'exigent. ⚠️ *Depuis la v0.27.0*, aucun gel ne l'exige plus pour un code TVA : le champ est accepté mais **sans effet aujourd'hui**, et une écriture d'une période verrouillée est refusée `PERIOD_LOCKED`. Réponse `200` :

```json
{
  "accepted": [ { "entryId": 812, "version": 3, "lines": [ { "lineId": 2301, "vatCodeId": 12, "group": 1 } ] } ],
  "failed": [ { "entryId": 950, "errorCode": "FISCAL_YEAR_CLOSED", "details": null } ]
}
```

- `warnings` d'une écriture recodée : ceux des contrôles de TVA, **omis** quand vides.
- **Refus par écriture** (`failed[]`, ensemble clos, codes constants, `details` — ceux de la réponse d'erreur du même code —, jamais un message) : `NOT_FOUND` (inconnue ou d'une autre société) ; `OPTIMISTIC_LOCK_CONFLICT` ; `FISCAL_YEAR_CLOSED` ; `LATER_FISCAL_YEAR_CLOSED` ; `ACCOUNT_FROZEN` ; `ENTRY_IS_FX_REVALUATION` ; `OWNED_BY_VAT_RETURN` (l'écriture de décompte d'un décompte de TVA ou l'une des deux écritures d'une comptabilisation annulée — *depuis la v0.27.0* ; `details { documentId, documentNumber }` ; rendu avant les gels, dont `PERIOD_LOCKED`) ; `PERIOD_LOCKED` (période verrouillée : le code TVA y est figé, même accusé — *depuis la v0.27.0* ; `details { lockedThrough, attempted }`) ; `LINE_ATTRIBUTES_CLOSED_PERIOD` et `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` (`details { entryCount, fiscalYears, lockedThrough }` ; ils ne sont plus rendus par le recodage depuis que le verrou fige les codes, aucun autre gel n'y demandant l'accusé) ; `LINE_ATTRIBUTES_UNKNOWN_LINE` (un `lineId` qui n'est pas une ligne de l'écriture, `details.line` = rang dans `lines`) ; les codes `VAT_*` des contrôles de fond (`details.line` = rang de la ligne dans l'écriture) ; `VAT_RECODING_BEFORE_FIRST_YEAR` (`details.firstAssessedYear`, `null` sans année réglée), `VAT_RECODING_LINE_ALREADY_CODED` (`details.lineId`), `VAT_RECODING_RECEIVED_MODE`, `VAT_RECODING_NET_RATE_VAT_LINE` (`details.method`) (§ 10).
- **Trace** : une entrée `journal_entry.line_attributes_changed` par écriture recodée (avant, après), au nom de la clé quand c'est elle qui appelle ; une écriture refusée n'écrit rien.
- **Ce que le recodage ne fait pas** : il ne code pas les lignes des **comptes de TVA** (l'appariement), ni les **lignes de document** (factures, avoirs, factures fournisseur : seules leurs écritures se recodent) ; il ne touche pas un **exercice clos** (rouvrez-le) ; il ne recode pas les années en **contre-prestations reçues**, ni, en **TDFN** ou au **taux forfaitaire**, les écritures qui portent une ligne de TVA.
- **Interblocage** : le lot entier est rejoué ; jamais un interblocage dans `failed[]`.

### Apparier les lignes de TVA — `GET /api/v1/vat-recoding/pairings`, `POST /api/v1/vat-recoding/pairings/apply`

*Depuis la v0.27.0.* Les écritures qui portent la TVA sur un **compte de TVA sans code** — saisies avant le codage, factures et factures fournisseur validées comprises — reçoivent le lien entre chaque ligne de TVA et sa base (code, rôle `tax` et `base`, groupe) **par lots** : Kesh propose un lien quand le montant le prouve, et d'une seule façon ; il laisse « à rattacher », avec la raison, ce qu'il ne peut pas décider seul. Aucun lien n'est posé sans l'envoi du lot, aucun montant ne change.

**`GET /vat-recoding/pairings?from=AAAA-MM-JJ&to=AAAA-MM-JJ[&cursor=…][&limit=…]`** — mêmes rôles, clés (`read` comprise), paramètres, refus de forme, borne basse (`400 VAT_RECODING_BEFORE_FIRST_YEAR`, `details.firstAssessedYear`), pagination (curseur, 1 à 200 écritures, 5000 lignes au plus par page) et enveloppe que `GET /vat-recoding/lines` ; pas de `accountIds`. N'écrit rien.

- **Écritures listées** : celles de la période qui portent au moins une ligne **sans code sur un compte de TVA** (TVA due, impôt préalable, leurs variantes différées et étrangères), avec **toutes** leurs lignes (forme de `lines[]` du recodage, sans `candidate` ni `proposal`). `totals.vatLinesToPair` compte ces lignes sur le filtre entier. Sans année réglée : `firstAssessedYear: null`, `totals.vatLinesToPair: 0`, `entries: []`.

```json
{
  "firstAssessedYear": 2024,
  "totals": { "vatLinesToPair": 312 },
  "entries": [
    { "entryId": 812, "entryNumber": 41, "entryDate": "2024-03-04", "journal": "Achats", "description": "…",
      "version": 2, "reversesEntryId": null, "reversesEntryNumber": null,
      "reversedByEntryId": null, "reversedByEntryNumber": null,
      "vatAttributes": { "verdict": "allowed", "cause": null }, "fxRevaluation": false,
      "lines": [ { "lineId": 2301, "lineOrder": 1, "accountId": 60, "accountNumber": "4000",
                   "debit": "100.00", "credit": "0.00" }, "…" ],
      "pairing": {
        "reason": null,
        "pairs": [ { "taxLineId": 2303, "vatCodeId": 14, "group": 1,
                     "baseLineIds": [2301], "newBaseLineIds": [2301] } ],
        "toAttach": [ { "lineId": 2305, "reason": "AMBIGUOUS" } ]
      },
      "check": { "warnings": [] }
    }
  ],
  "nextCursor": null
}
```

- **La règle** : les **bases candidates** sont, dans une écriture **sans aucune ligne codée**, les lignes hors comptes de TVA dont le code proposé (défaut du compte ou son équivalent, comme au recodage) a une catégorie de taux — un ensemble par code ; dans une écriture **codée en partie**, les **groupes existants** qui ont une ligne de base et aucune ligne de TVA (les lignes sans code n'y entrent pas). Une ligne de TVA et un ensemble **concordent** quand le genre du code va avec le compte (vente ↔ TVA due, achat ↔ impôt préalable, dans la juridiction du code), qu'ils sont du même sens et que la TVA vaut base × taux à la date **à un centime près par ligne de base** — la règle de l'avertissement `VAT_AMOUNT_DEVIATION`, **part déductible** comprise pour l'impôt préalable d'un code à déductibilité partielle. Un lien n'est proposé que si l'ensemble est le **seul** à concorder avec la ligne de TVA **et** si elle est la **seule** ligne de TVA à concorder avec lui ; deux lectures égales ne se départagent jamais. Un lien proposé ne fait donc jamais naître d'avertissement d'écart.
- **`pairing`** : `pairs` — la ligne de TVA, le code, le groupe (celui du groupe existant, ou le plus petit libre), toutes les bases (`baseLineIds`) et celles qui reçoivent le code (`newBaseLineIds`, vide pour un groupe existant) ; `toAttach` — les lignes de TVA laissées à rattacher et leur raison ; `reason` — la raison qui retient **toute** l'écriture (ses lignes de TVA sont alors toutes dans `toAttach` avec elle) :

| `reason` | Sens, et ce qu'il demande |
|---|---|
| `RECEIVED_MODE` | l'année est décomptée selon les contre-prestations **reçues** : l'appariement attend la tenue de la TVA en rôles différés |
| `NET_RATE_VAT_LINE` | TDFN ou taux forfaitaire : la vente s'y écrit TVA comprise, sans ligne de TVA. Une écriture saisie à la main se corrige par `PUT` puis se recode ; l'écriture d'une pièce ou une contre-passation, que le `PUT` refuse, reste à rattacher |
| `NOT_ASSESSED` | la société n'est pas assujettie à la date — hors inscription, ou **année non réglée** (régler l'année la rend appariable) |
| `DEFERRED_VAT_ACCOUNT` | la ligne est passée sur un compte de TVA **différé** |
| `AMBIGUOUS` | plusieurs lectures concordent : aucune n'est choisie |
| `RATE_MISSING` | aucun ensemble ne concorde, et un ensemble compatible a été écarté faute de taux à la date |
| `SEVERAL_CODES` | une ligne de TVA pour plusieurs codes (la somme des attendus concorde) — p. ex. une facture fournisseur à plusieurs taux, qui n'a qu'une ligne d'impôt préalable : seul le geste « attributs de ligne », à la main, la rattache |
| `NO_BASE` | aucun ensemble de genre compatible — p. ex. la TVA à l'importation ou l'impôt sur les acquisitions, dont la base déclarée se saisit à la main par le geste ; ou une écriture codée en partie dont la base est restée sans code (paire non confirmée lors d'un lot précédent) : le geste à la main |
| `NO_MATCH` | des bases compatibles existent, aucune ne concorde (écart de plus d'un centime par ligne, TVA saisie en deux lignes, facture à deux taux sur un même compte de produit) : le geste à la main, qui accepte l'avertissement |

- **`vatAttributes`**, **`fxRevaluation`** : comme au recodage (conseil, non garantie).
- **`check`** : les contrôles de TVA de l'écriture **après** pose de **toutes** ses paires (bases à coder en `base`, lignes de TVA en `tax`), joués à blanc — `{ "warnings": [ … ] }` (tous les avertissements de l'écriture après pose, y compris celui d'un groupe existant resté sans ligne de TVA) ou `{ "refusal": { "code": "VAT_…", "line": n, "group": g } }`. `{ "warnings": [] }` pour une écriture sans paire, refusée par les gels ou de réévaluation.
- **Ce que la lecture ne fait pas** : elle ne propose aucune base déclarée (`baseAmount`), ne scinde aucune ligne, ne touche aucune ligne de TVA déjà codée, ne lit aucune ligne de document.

**`POST /vat-recoding/pairings/apply`** — Administrateur et Comptable ; clés `read-write` (une clé `read` → `403 API_KEY_READ_ONLY`). Corps :

```json
{
  "entries": [
    { "entryId": 812, "version": 2,
      "pairs": [ { "taxLineId": 2303, "vatCodeId": 14, "baseLineIds": [2301] } ] }
  ],
  "acknowledgeClosedPeriods": false
}
```

- Le client **confirme** des paires telles que la lecture les a proposées (ligne de TVA, code, bases) ; il n'envoie ni rôle ni groupe. Une paire non envoyée n'est pas posée — et **n'est plus proposée** ensuite : l'écriture, codée en partie, n'offre plus que ses groupes existants ; elle se rattache alors à la main.
- **Refus de forme**, avant toute lecture → `400 VALIDATION_ERROR` : `entries` absent ou vide ; plus de **200** écritures, ou plus de **1000** lignes **citées** au total (chaque `taxLineId` et chaque élément de `baseLineIds`, bases d'un groupe existant comprises) ; identifiant nul ou négatif ; `entryId` en double ; une même ligne citée deux fois dans le lot ; écriture sans paire ; paire sans base ; champ absent ou d'un autre type.
- **Le lot** : la transaction, l'ordre (`entryId` croissant), l'accusé, la forme `{ accepted, failed }`, la trace (une entrée `journal_entry.line_attributes_changed` par écriture appariée) et le rejeu sur interblocage du recodage. Pour chaque écriture, Kesh vérifie la `version` (`OPTIMISTIC_LOCK_CONFLICT`, avant toute autre chose), puis **recalcule** l'appariement sur l'état relu sous verrou : une paire confirmée qui n'y figure plus **à l'identique** (défaut de compte, code, taux ou réglage changés depuis la lecture, ou ligne étrangère à l'écriture) refuse l'écriture, `VAT_PAIRING_NO_LONGER_MATCHES` (`details.taxLineId`, la première par `taxLineId` croissant), sans rien écrire. Les paires retenues passent ensuite par le geste « attributs de ligne » (gels, accusé, contrôles de TVA, écriture en place) ; les groupes sont attribués sur les seules paires confirmées et peuvent différer de la lecture. L'accusé (`acknowledgeClosedPeriods`) est accepté mais **sans effet aujourd'hui** *(depuis la v0.27.0)* : une écriture d'une période verrouillée est refusée `PERIOD_LOCKED`, accusé ou non. Réponse `200` :

```json
{
  "accepted": [ { "entryId": 812, "version": 3,
                  "pairs": [ { "taxLineId": 2303, "vatCodeId": 14, "group": 1, "baseLineIds": [2301] } ] } ],
  "failed": [ { "entryId": 950, "errorCode": "VAT_PAIRING_NO_LONGER_MATCHES", "details": { "taxLineId": 2702 } } ]
}
```

- `warnings` d'une écriture appariée : ceux des contrôles de TVA, **omis** quand vides.
- **Refus par écriture** (`failed[]`) : l'ensemble clos du recodage (ci-dessus), plus `VAT_PAIRING_NO_LONGER_MATCHES` (§ 10). Une société sans année réglée refuse chaque écriture en `VAT_RECODING_BEFORE_FIRST_YEAR`, `details.firstAssessedYear: null`.
- **Interblocage** : le lot entier est rejoué ; jamais un interblocage dans `failed[]`.

### Geler un compte

*(Changement additif.)* Un compte porte deux **bornes de gel**, indépendantes : le **gel complet** (`frozenFullThrough`) — aucune ligne du compte datée jusqu'à la borne ne se crée, ne se modifie, ne se supprime ni ne se recode — et le **gel des montants** (`frozenAmountsThrough`) — jusqu'à la borne, montant, compte, date, création et suppression figés, le journal, le libellé, les codes TVA, le compte analytique, le lettrage et les justificatifs restant modifiables. Le gel vaut pour le compte qui le porte, non pour ses sous-comptes. *Depuis la v0.27.0*, les bornes **refusent** : une écriture dont une ligne porte un compte gelé à sa date rend `409 ACCOUNT_FROZEN` à sa création, sa modification ou sa suppression (sous gel complet aussi au lettrage manuel et à la réaffectation analytique), sur toutes les routes, lots compris (`failed[]`) — voir « Modifier une écriture » ci-dessus et la table du § 10. *Depuis la v0.32.0*, le gel complet refuse aussi de joindre une pièce à une telle écriture et d'en effacer une (`409 JOURNAL_ENTRY_DOCUMENT_FROZEN`) ; le gel des montants les permet.

**Les champs.** Chaque compte de `GET /accounts` et des réponses qui rendent un compte (`POST /accounts`, `PUT /accounts/{id}`, `PUT /accounts/{id}/archive`, `PUT /accounts/{id}/reactivate` et les deux routes ci-dessous) porte `frozenFullThrough` et `frozenAmountsThrough` (`AAAA-MM-JJ`), **absents quand ils sont vides** : le JSON d'un compte non gelé ne change pas. Ni `POST /accounts` ni `PUT /accounts/{id}` ne les écrivent ; un compte naît sans gel, et sa modification garde ses bornes.

- **`POST /accounts/{id}/freeze`** — pose ou **avance** une borne, ou les deux. Administrateur et Comptable ; clé `read-write` admise (la trace porte la clé), clé `read` refusée (`403 API_KEY_READ_ONLY`). Corps `{ "fullThrough"?: "AAAA-MM-JJ", "amountsThrough"?: "AAAA-MM-JJ" }` : un champ **absent** ne touche pas sa borne ; `null` est refusé (`400 VALIDATION_ERROR`) — lever un gel passe par la route suivante. Réponse `200` avec le compte.
- **`POST /accounts/{id}/freeze/release`** — **recule ou retire** une borne, ou les deux. **Administrateur seul**, fermée aux clés (`403 API_KEY_ADMIN_FORBIDDEN`). Corps `{ "fullThrough"?: "AAAA-MM-JJ" | null, "amountsThrough"?: "AAAA-MM-JJ" | null, "motif": "…" }` : champ absent = garder la borne, `null` = la retirer, une date = la reculer. Réponse `200` avec le compte.

**Les refus.** Une borne posée ou reculée doit être **strictement antérieure au jour** (jour de Zurich) : sinon `400 INVALID_INPUT`, message « La date du gel doit être antérieure à aujourd'hui… » — geler le jour même refuserait la contre-passation du jour. Aucune borne visée : `400 INVALID_INPUT` (« Aucune borne à poser ou à lever… »). Motif absent ou blanc à la levée : `400 INVALID_INPUT` (« Un motif est obligatoire pour lever un gel. »). Les trois portent le même code ; c'est le `message`, traduit, qui les distingue. Une année hors de 1000 à 9999 : `400 VALIDATION_ERROR`. La pose d'une date antérieure ou égale à la borne courante (avancer veut dire avancer), la levée d'une borne absente, ou un recul à une date égale ou postérieure à la borne courante : `409 ILLEGAL_STATE_TRANSITION`. Un compte inconnu ou d'une autre société : `404`. Un refus n'écrit rien.

**Version et trace.** La pose et la levée font avancer la `version` du compte : un `PUT /accounts/{id}` ouvert sur l'ancienne version reçoit `409 OPTIMISTIC_LOCK_CONFLICT` et relit le compte. Les deux routes ne prennent pas de `version`. La pose s'inscrit au journal d'audit sous `account.frozen`, la levée sous `account.unfrozen` (avec le motif), `details` = `{ before: { fullThrough, amountsThrough }, after: { … } }`. Une restauration de sauvegarde qui fait reculer ou disparaître une borne écrit `account.freeze_restored` par compte.

### Notes du tableau des ressources

Renvois ¹, ² et ³ du tableau en tête de ce § 7.

² **Trois opérations sur les factures sont réservées à l'interface web** : `DELETE /invoices/{id}`, `POST /invoices/{id}/reminders/{reminderId}/cancel` (annulation d'un rappel) et, *depuis la v0.17.0*, `DELETE /supplier-invoices/{id}` (suppression d'un brouillon de facture fournisseur) sont des routes d'administration, donc fermées aux clés (`403 API_KEY_ADMIN_FORBIDDEN`, cf. §4). Tout le reste du cycle de facturation reste ouvert.

⚠️ **`DELETE /invoices/{id}` ne supprime plus que des BROUILLONS.** Sur une facture validée, elle rend `409 INVOICE_MUST_BE_UNVALIDATED_FIRST` : dévalidez-la d'abord (`POST /invoices/{id}/unvalidate`, ci-dessous), ce qui la ramène au brouillon et supprime son écriture comptable. **Cette route-là, elle, est ouverte aux clés en écriture** — l'asymétrie est voulue : dévalider est un geste de facturation réversible, effacer ne l'est pas. *Depuis la v0.17.0*, il en va de même d'une facture **fournisseur** : `DELETE /supplier-invoices/{id}` ne supprime qu'un brouillon (`409 SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST` sur une facture validée), et la dévalidation, `POST /supplier-invoices/{id}/unvalidate`, reste ouverte aux clés — *depuis la v0.17.2*, elle vaut aussi pour une facture fournisseur **annulée**, et supprime alors l'écriture d'achat **et** sa contre-passation.

³ **Changer le `accountType` d'un compte qui porte des écritures exige une
confirmation explicite.** Sans elle, `PUT /accounts/{id}` répond **`409
ACCOUNT_HAS_ENTRIES`** et son `details` porte l'ampleur du reclassement :
`entryCount` (écritures concernées), `closedFiscalYears` (exercices **clos**
touchés), `fromType` et `toType`. Pour passer outre, renvoyer la même requête
avec `"confirmAccountRetype": true`. Le champ est facultatif et vaut `false`
s'il est omis — un client existant n'a donc rien à changer tant qu'il ne retype
pas un compte mouvementé. ⚠️ Ce refus est **neuf** : la requête aboutissait
auparavant sans avertir, alors qu'elle reclasse rétroactivement tout
l'historique du compte, exercices clos compris.

**Archiver un compte désigné dans les paramètres de facturation exige aussi une
confirmation** *(depuis la v0.17.5)*. Sans elle, `PUT /accounts/{id}/archive`
répond **`409 ACCOUNT_DESIGNATED_IN_SETTINGS`**, sans rien écrire ni consommer la
version, et `details.settings` nomme les réglages : `receivable`, `revenue`,
`vatPayable`, `vatRecoverable`, `vatDecompte`, `payable`, `rounding`, `discount`,
`bankFees`, `badDebt`. Pour passer outre, renvoyer la même requête avec
`"confirmDesignated": true` : le réglage reste tel quel, et l'entrée d'audit
`account.archived` porte `designatedSettings`. ⚠️ **Changement** pour un client
qui archive un tel compte : la requête aboutissait auparavant. Ordre des refus :
sous-comptes actifs, désignation, version. `PUT /company/invoice-settings` ne
refuse plus un compte archivé reconduit à l'identique ; choisir un compte archivé
reste refusé.

**Ranger un compte sous un autre après sa création** *(depuis la
v0.19.1 ; changement additif)*. `PUT /accounts/{id}` accepte `parentId`, à
**trois états** comme `currency` : **absent = parent inchangé** (un client qui ne
connaît pas le champ ne détache rien), `null` = le compte devient racine, un
identifiant = le nouveau parent. Le parent passe les contrôles de `POST
/accounts` : introuvable ou d'une autre société → `400 VALIDATION_ERROR`
(« parent account not found ») ; archivé → `400 VALIDATION_ERROR` (« parent
account is archived ») ; compte de différence de change, de la société ou propre
à un compte en devise → `409 ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` ; compte d'actif ou
de passif en devise qui porte des écritures → `409
ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES` ; l'un des comptes de différence propres que
le compte garde ou reçoit dans le même `PUT` → `400 FX_ACCOUNT_INVALID`
`notPostable`. Tout autre parent qui porte des
écritures, en CHF compris, → **`409 ACCOUNT_PARENT_HAS_ENTRIES`** (`details {
parentAccountId, parentNumber }`) — un compte de groupe n'est pas imputable, et ce
solde ne pourrait plus être corrigé par une saisie, que le parent soit déjà compte
de groupe ou non ; *depuis la v0.22.0* ([#1431](https://github.com/guycorbaz/kesh/issues/1431)), `POST /accounts`
le refuse aussi. Un compte désigné dans les réglages de facturation ou comme
compte de produit par défaut d'un article → **`409 ACCOUNT_PARENT_DESIGNATED`**
(§ 10 ; *depuis la v0.22.0*, ⚠️ refus neuf sur cette route aussi). **Un
compte désigné par un compte bancaire** — son compte du plan, ou le compte de
frais d'un compte PayPal, Wise ou Stripe, même partagé ; un compte bancaire clos ou
archivé compte aussi — **ne devient pas parent** : **`409
ACCOUNT_PARENT_BANK_LINKED`** (`details { parentAccountId, parentNumber,
bankAccountId, bankName }`, le premier compte bancaire par identifiant ; le message
nomme le compte et le compte bancaire) — il reçoit des écritures automatiques et
passerait non imputable *(depuis la v0.20.0, refus neuf sur cette route ; de même à la
création, `POST /accounts` avec `parentId`)*. Un compte ne se range pas non plus sous lui-même ni sous l'un de ses
sous-comptes, à quelque niveau : **`409 ACCOUNT_PARENT_CYCLE`**, le message nomme
le parent demandé. Rien n'est écrit sur un refus. Comme à la création, le nouveau
parent — forcément sans écriture — devient **non imputable** (compte de
regroupement) ; l'ancien garde son
état — il redevient imputable par un `PUT` avec `postable: true` s'il n'a plus de
sous-compte actif. Le compte déplacé garde son type, sa postabilité, ses écritures
et son solde : seule la hiérarchie change — celle que lisent les rapports par groupes (avec
`detailLevel`, et à l'export sans paramètre), non les rapports à plat. Trace
`account.updated`, `parentId` dans `before` et `after`. Renvoyer le parent en
place est un no-op (ni version, ni trace).

**Créer des groupes et y ranger des comptes, tout ou rien** *(depuis la v0.20.0 ; route neuve, **fermée aux clés d'API**, cf. §4)*. `POST
/accounts/groups` sert l'aide à la création des groupes de l'écran du plan
(Administrateur et Comptable) : `{ "groups": [ … ] }`, de 1 à 100 propositions et
1000 comptes à ranger au plus, chacune `{ "kind": "create", "number", "name",
"parentId"?, "accounts" }` (groupe à créer : numéro et nom aux règles de `POST
/accounts`, type déduit des comptes, devise principale, aucun rôle, non imputable ;
`parentId` absent ou `null` = racine), `{ "kind": "attach", "accountId",
"accounts" }` (compte de groupe existant) ou `{ "kind": "reuse", "accountId",
"accounts" }` (compte actif sans sous-compte, qui devient groupe et passe non
imputable) ; `accounts` liste `{ "id", "version" }`, la `version` lue à l'aperçu.
Réponse `200 { "created", "reused", "moved" }` au format de `GET /accounts` : les
groupes créés, les comptes réutilisés et les comptes réellement déplacés (un compte
déjà sous son groupe n'est ni déplacé ni tracé). **Une seule transaction** : toute
erreur refuse la demande entière, rien n'est créé, déplacé ni rendu non imputable,
aucune trace. Ce n'est pas le motif `{ accepted, failed }` des lots, et c'est voulu :
un plan à moitié rangé ferait mentir l'aperçu que l'utilisateur a confirmé.
Refus : `400 VALIDATION_ERROR` (`groups` vide ; numéro, nom ou `parentId` d'un
groupe à créer, comme `POST /accounts` — ces trois derniers avec `details.groupStep:
{ groupIndex }`, le rang de la proposition) ; `400 ACCOUNT_GROUP_INVALID` (`details {
groupIndex, reason, accountId? }`, §10 ; un même compte visé par deux propositions —
deux `attach`, deux `reuse`, ou l'un et l'autre — est refusé `groupInTwoProposals` :
réunir ses comptes en une seule proposition ; deux créations du même numéro, à la
casse près, `numberTaken`) ; puis, **sous verrou**, les codes de
`POST /accounts` et `PUT /accounts/{id}` pour l'étape qui échoue — un compte inconnu
ou d'une autre société → `404 NOT_FOUND`, un compte archivé → `409
ILLEGAL_STATE_TRANSITION`, une `version` dépassée → `409 OPTIMISTIC_LOCK_CONFLICT`
(recharger l'aperçu), un parent ou un groupe qui porte des écritures → `409
ACCOUNT_PARENT_HAS_ENTRIES` (la règle du `PUT`, celle aussi de `POST /accounts` depuis
la v0.22.0), un compte désigné par un compte bancaire qui
deviendrait groupe — réutilisé, rattaché ou parent d'un groupe créé → `409
ACCOUNT_PARENT_BANK_LINKED` (un tel compte **rangé comme membre** reste accepté et
imputable), un compte désigné par la facturation qui deviendrait groupe → `409
ACCOUNT_PARENT_DESIGNATED` (*depuis la v0.22.0* ; de même, rangé comme membre, il
reste accepté), un compte miroir qui deviendrait groupe — réutilisé ou parent d'un groupe créé → `409
ACCOUNT_IS_MIRROR` `child` (*depuis la v0.23.0*), un cycle → `409 ACCOUNT_PARENT_CYCLE`… — chacun avec
ses propres `details`, **augmentés de `groupStep: { groupIndex, accountId? }`** : le
rang de la proposition dans `groups` et, quand l'étape porte sur un compte, son
identifiant. Traces : `account.created` par groupe créé et `account.updated` par
compte déplacé, aucune action neuve ; un groupe rattaché ou réutilisé n'a pas de
trace propre. La route est rejouée sur interblocage, la transaction entière.

*Depuis la v0.19.0* ([#823](https://github.com/guycorbaz/kesh/issues/823)), `GET` et `PUT /company/invoice-settings`
portent `groupSettlementMaxDifference` : l'**écart admis** (moins-payé ou
trop-perçu, passé au compte choisi) des propositions `invoice_group` et
`supplier_invoice_group` de `POST /reconciliation/accept`, quel que soit le geste
qui les envoie, en chaîne décimale à deux décimales (`"5.00"` par défaut). Une
perte sur débiteur, faite d'un paiement partiel puis d'un solde du reste, n'y est
pas soumise au serveur. Au `PUT`, facultatif (absent : inchangé), de 0 à 100.00 et
au centime, sinon `400 VALIDATION_ERROR` qui nomme le champ. Le `PUT` est une route
d'administration, fermée aux clés d'API ; le `GET` reste ouvert à toute clé.

*Depuis la v0.27.0* ([#2050](https://github.com/guycorbaz/kesh/issues/2050)), ils
portent aussi `differenceRoundingThreshold` : le **seuil du compte d'arrondi**, en
chaîne décimale à deux décimales (`"0.05"` par défaut). Au `PUT`, facultatif
(absent ou `null` : inchangé), de 0 à 1.00 inclus et au centime, sinon `400
VALIDATION_ERROR` qui nomme le champ et ses bornes. **Il ne sert qu'à l'écran** :
il choisit le compte que l'interface propose pour l'écart d'un règlement ; le
serveur ne le lit jamais et ne choisit jamais le compte de l'écart, qu'il reçoit
dans `differenceAccountId`. Le changer ne touche aucune écriture passée. Même
accès que le plafond : `PUT` fermé aux clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`),
`GET` ouvert.

¹ **Les mutations de taux de TVA ne sont pas accessibles via l'API** :
`POST /vat-rates`, `PUT /vat-rates/{id}` et `DELETE /vat-rates/{id}` sont
réservées au rôle **Administrateur**, et l'administration est fermée aux clés
API quel que soit le rôle du créateur (`403 API_KEY_ADMIN_FORBIDDEN`, cf. §4).
Ces opérations se font dans l'interface web. La **lecture** reste ouverte à
toute clé. Il en va de même des mutations de codes TVA (`POST /vat-codes`,
`PUT /vat-codes/{id}`, `DELETE /vat-codes/{id}`, `POST /vat-codes/swiss-set`) et
des mutations des réglages TVA (`POST /vat-settings/registrations`,
`PUT` et `DELETE /vat-settings/registrations/{id}`, `PUT` et
`DELETE /vat-settings/years/{year}`) et, *depuis la v0.32.0*, des
mutations des activités TVA (`POST /vat-activities`, `PUT` et
`DELETE /vat-activities/{id}`, `POST /vat-activities/{id}/codes`, `PUT` et
`DELETE /vat-activities/{id}/net-rates/{year}`).

¹ᵇ **`GET /vat-rates` sans taux échu, à une date sur demande** *(depuis la v0.27.0 ; ⚠️ changement de contrat)*. Sans paramètre, la liste
rend les taux **actifs non échus** (un taux dont `validTo` est passée — horloge
de Zurich — n'y figure plus ; un taux futur, si). `?date=AAAA-MM-JJ` rend les
taux actifs **valides à cette date** (`validFrom <= date < validTo`), ce dont un
document daté d'avant un changement de taux a besoin. `?history=true` est
inchangé (tous les taux). `date` avec `history=true`, ou une date mal formée ou
hors des années 1000 à 9999, ou un paramètre répété ou mal formé (`history=oui`) :
`400 VALIDATION_ERROR`, dont le message nomme le paramètre (« paramètre « date » répété »,
« paramètre « history » invalide »). Le prédicat de `?date=` est celui qui juge les
taux des factures et des avoirs, celui de la liste sans paramètre celui qui juge
le taux d'un article (§ *Le taux de TVA à la date du document*, depuis la même
release). *Depuis la v0.27.0*, chaque taux porte `jurisdiction` (`CH` = décompte suisse).
La liste sans paramètre et `?date=` ne rendent que les taux **suisses**, et seuls
eux jugent les factures, les avoirs et les articles ; `?history=true` les rend tous.
`PUT` et `DELETE /vat-rates/{id}` d'un taux d'une autre juridiction rendent `404` ;
`POST /vat-rates` crée un taux `CH` (le corps ne porte pas de juridiction). Deux
taux de même valeur et de même début peuvent coexister dans deux juridictions, et
le non-chevauchement d'une catégorie se juge par juridiction. *Depuis la v0.27.0 (⚠️ changement de contrat)* : `POST /vat-rates`, `PUT
/vat-rates/{id}` et `DELETE /vat-rates/{id}` refusent en **`409
VAT_RATE_FROZEN`** tout changement qui modifierait le taux résolu à la date d'une
ligne **comptée** par un décompte de TVA déposé (catégorie du taux, juridiction
du formulaire) — création dont la validité la couvre, fin de validité déplacée
par-dessus elle, activation ou désactivation d'un taux qui la couvre ; `details
{ vatRateId, vatReturnId, periodStart, periodEnd, entryDate }` (la ligne comptée
de plus petite date, `vatRateId` `null` à la création). Le libellé seul reste
libre, et raccourcir la validité **après** la dernière ligne comptée aussi (le
geste d'un changement de taux légal).

¹ᶜ **Codes TVA** *(depuis la v0.27.0, [#394](https://github.com/guycorbaz/kesh/issues/394))*.
Un code dit ce qu'est une opération pour le décompte de l'AFC ; le taux en
découle à la date par sa catégorie. `GET /vat-codes` rend les codes actifs de la
société (`?includeInactive=true` : tous ; une autre valeur que `true` ou `false`,
ou le paramètre répété : `400 VALIDATION_ERROR` qui le nomme), triés par genre (`sale`, `purchase`,
`acquisition`, `outside`, `correction`) puis par code ; chaque code porte `id`,
`code`, `label` (clé de traduction `vat-code-std-…` pour le jeu suisse), `kind`,
`formBox` (chiffre **posé** du formulaire ou `null`), `rateCategory` (ou `null`),
`methods` (`effective`, `net_tax_rate`, `flat_rate`, jamais vide),
`deductiblePct` (chaîne décimale), `active`, `version`, `inUse`,
`equivalences` (`[{ method, equivalentCodeId }]`), *depuis la v0.27.0*,
`jurisdiction` (`CH` = décompte suisse ; toujours rendue, jamais acceptée en
écriture : un code créé par l'API est suisse, et un `PUT` garde la juridiction
du code) et, *depuis la v0.29.0*, `reverseCharge` (booléen, toujours rendu) :
l'attribut « autoliquidation par le preneur », qui propose la case d'une
facture (§ *Les factures client codées*). Au corps de `POST` et `PUT
/vat-codes`, `reverseCharge` est un booléen : **absent au `POST` = `false`**,
**absent au `PUT` = la valeur enregistrée gardée** (un client qui ignore le
champ ne l'efface pas) ; `null` ou un autre type → `400 VALIDATION_ERROR` qui
nomme `reverseCharge`. Il n'est admis que sur un code `sale` **sans catégorie**
aux chiffres **220 ou 221** ; ailleurs, `400 VALIDATION_ERROR` qui nomme
`reverseCharge`, levé au `POST`, et au `PUT` après la lecture du code, sur la
valeur effective (un `PUT` qui change le genre ou le chiffre d'un code à
l'attribut sans envoyer `reverseCharge: false` est refusé). Une désactivation
seule compare aussi l'attribut. L'attribut se change même sur un code employé
(il ne sert qu'à la proposition d'un brouillon). *(L'écran des codes
TVA envoie toujours `reverseCharge`, au dialogue comme au `PUT` plein d'une
activation ou d'une désactivation, qui recopie la valeur reçue.)* L'instantané d'audit
(`vat_code.*`) porte `reverse_charge`. `formBox` est, pour **tout** code quelle que soit sa juridiction, le
**chiffre du décompte suisse** ; la liste fermée des chiffres (205 à 910) ne
s'élargit jamais. **Le chiffre à une date** (*depuis la v0.27.0*) : `?date=AAAA-MM-JJ`
(même analyse et mêmes refus que le `?date=` de `GET /vat-rates`) ajoute à chaque
code `atDate: { date, rate, formBox }` — `rate`, le taux de sa catégorie **dans
sa juridiction** à cette date (chaîne décimale, `null` sans catégorie ou sans
taux), `formBox`, le chiffre du décompte suisse à cette date : le chiffre posé,
ou, pour une vente imposable (`formBox` posé `null`) et pour une acquisition (dont
le `formBox` posé est le chiffre de sa **déduction**, jamais celui de sa dette), le
chiffre **déduit du taux** dans la version du formulaire qui couvre la date (302,
312, 342 et 382 jusqu'au 31 décembre 2023 ; 303, 313, 343 et 383 depuis le
1er janvier 2024 ; l'acquisition a un chiffre par version, quelle que soit la
catégorie) ; `null` sans chiffre. Sans `date`, aucun `atDate`. Les règles d'un
code (*depuis la v0.27.0*) : `sale` admet aussi **235** (diminution de la
contre-prestation), catégorie exigée ; `correction` 415 exige une catégorie (410
et 420 n'en admettent pas). **Une acquisition** (*depuis la v0.27.0*) porte un `formBox` **obligatoire**, 400 ou 405 : le chiffre de sa
**déduction** (impôt préalable sur charges ou sur investissements), catégorie
exigée ; le chiffre de sa **dette** (382, puis 383) se déduit toujours de la date
et se lit à `atDate.formBox`. Une acquisition sans chiffre, ou à un autre chiffre
(383 compris), rend `400 VALIDATION_ERROR` qui nomme `formBox`. **Les chiffres
admis par genre** (*depuis la v0.27.0*) : `sale` 205, 220, 221, 225, 230, 235, 280 (ou
aucun) ; `purchase` 400, 405 (ou aucun, *depuis la v0.29.0* : l'achat
sans impôt préalable, catégorie alors interdite) ; `acquisition` 400, 405 ; `outside` 900, 910 ;
`correction` 410, 415, 420. Le
chiffre **200** n'est le chiffre d'aucun code : c'est le total des
contre-prestations que le décompte calcule à partir des autres codes ; un
`POST` ou un `PUT` qui le porte rend `400 VALIDATION_ERROR` qui nomme
`formBox`, comme tout chiffre non admis. Un code de chiffre 200 posé hors des
règles (aucune installation n'en porte : ces routes sont neuves) reste lisible
et se désactive, comme tout code hors des règles ; il ne se modifie ni ne se réactive
sans changer de chiffre, et un code employé ne change pas de chiffre : une fois
désactivé, il le reste. À l'écran : *Paramètres* →
*Codes TVA* (Administrateur). Les mutations, réservées à
l'Administrateur : `POST /vat-codes` (`201`), `PUT /vat-codes/{id}` (avec
`version`), `DELETE /vat-codes/{id}` (corps `{ "version": n }`, `204`, un code
**sans emploi** seulement) et `POST /vat-codes/swiss-set`, qui installe le jeu
suisse **définitif de trente et un codes lisibles** (`TVA`, `TVARED`, `TVAHEB`,
`OPTION`, `DIMCP`, `DIMCPRED`, `DIMCPHEB`, `EXPORT`, `EXONERE`, `PSETR`,
`PSETRUE` (services à un assujetti de l'UE, 221, seul code du jeu à l'attribut
`reverseCharge` ; une société qui a installé le jeu avant la v0.29.0 le
reçoit en relançant l'installation), `TRANSF`, `EXCLU`, `DIVERS`, `APSETRM`, `APSETRMRED` (acquisitions, déduction au
400), `APSETRI`, `APSETRIRED` (acquisitions, déduction au 405), `IPM`, `IPMRED`,
`IPMHEB`, `IPI`, `IPIRED`, `IPIHEB`, `SANSIP` (achat sans impôt préalable, genre
`purchase` sans chiffre ni catégorie, *depuis la v0.29.0*), `DEGR`, `COR`, `CORRED`, `REDDED`, `SUBV`,
`DONS` ; libellé `vat-code-std-<code>`, description
`vat-code-std-<code>-description`) et les taux 2018-2023, n'ajoute que ce qui
manque — un code déjà présent, sans égard à la casse, est ignoré et listé dans
`codesSkipped` —, ne renomme ni ne supprime rien et ne modifie aucun code, **sauf**
les anciens codes d'acquisition `APSETR` et `APSETRRED` des versions de
développement (*depuis la v0.27.0*) : présents tels que l'installation les posait (genre
`acquisition`, aucun chiffre), ils reçoivent le chiffre de déduction 400 (l'effet
qu'ils avaient déjà) et sont **désactivés**, leurs lignes intactes ; un code de
même nom d'une autre forme n'est pas touché ; **et** (*depuis la v0.32.0* ; art. 77 al. 3
OTVA pour la TDFN, art. 97 al. 3 OTVA pour le taux forfaitaire) le code à option `OPTION` (chiffre 205) : le jeu l'installe désormais pour la
seule méthode effective, et un code `OPTION` resté dans la forme que le jeu posait
jusqu'ici (genre `sale`, `CH`, chiffre 205, catégorie `normal`, les trois méthodes)
perd `net_tax_rate` et `flat_rate` (`version` incrémentée ; ni désactivé ni
renommé, libellé, équivalences et lignes intacts) ; modifié par ailleurs, il n'est
pas touché. Aucune migration : une société existante réinstalle le jeu. La route
rend `{ codesInstalled, codesSkipped, codesRetired, codesRestricted,
ratesInstalled, ratesSkipped }` (`codesRetired` : les anciens codes ainsi retirés ;
`codesRestricted` : le code à option ainsi restreint ; vides d'ordinaire ; un taux
ignoré porte `reason` : `exists` ou `overlap`). L'entrée d'audit
`vat_code.swiss_set_installed` porte `codes_restricted`, et s'écrit aussi quand
seule cette correction a eu lieu.
**Ordre du `PUT /vat-codes/{id}`** (*depuis la v0.27.0*) : la **forme** du corps se
contrôle d'abord (`400`), puis l'existence (`404`) et la `version` (`409`) du
code, puis ses règles — un `PUT` dont le corps viole une règle de fond sur un code
absent rend donc `404`, sur une version périmée `409`. **Une seule exception aux
règles** : un `PUT` de **désactivation** — corps égal au code lu (code et
catégorie à l'octet, équivalences comparées comme ensembles), `active` à
`false` — désactive un code qui ne suit plus les règles ; la réactivation d'un tel
code, ou tout autre changement, rend le refus de règle. Refus :
`400 VALIDATION_ERROR` dont le message nomme le champ (`kind`, `methods[0]`,
`rateCategory`, `deductiblePct`, `equivalences[0]`…) ; `409 VAT_CODE_DUPLICATE` ;
`409 VAT_CODE_IN_USE` ; `409 OPTIMISTIC_LOCK_CONFLICT`. Un code d'une autre
société rend `404`. Les refus se jugent dans cet ordre : la forme du corps, puis
l'existence et la `version` du code (`PUT`), puis la catégorie et les
équivalences, puis le doublon — un code en double qui porte aussi une catégorie
inconnue rend donc `400 rateCategory`, non `409 VAT_CODE_DUPLICATE`. La catégorie
se compare sans casse ni accent, comme en base, et s'enregistre dans la graphie
des taux (`"NORMAL"` devient `normal`) ; la catégorie `exempt` est refusée sous
toutes ses graphies. Une équivalence vers un code inactif est refusée si elle est
neuve, gardée si le code la portait déjà ; de même, *depuis la v0.32.0*,
une équivalence neuve vers un code d'un autre genre ou d'une autre juridiction
(`400 VALIDATION_ERROR` nommant l'équivalence), à la création et à la modification
d'un code comme à la confirmation des codes d'activité ; une équivalence déjà portée
est rejugée de même quand le `PUT` change le genre du code. `?includeInactive=` n'admet que `true`
ou `false` (autre valeur : `400 VALIDATION_ERROR`).
**Code d'activité** (*depuis la v0.32.0*) : chaque code porte
`activityId` (nombre, ou `null` sans activité ; toujours rendu). Au `POST`, absent
vaut `null` ; au `PUT`, **absent garde l'activité enregistrée**, `null` la retire,
un nombre la pose (comme `reverseCharge`). L'activité se lit dans la société
(absente, d'une autre société, ou inactive sur un code qui ne la portait pas :
`400 VALIDATION_ERROR` nommant `activityId`) et ne se pose que sur un code suisse
(`CH`). Règles : un code d'activité est une vente sans chiffre (`kind` `sale`,
`formBox` `null` ; sinon `400 activityId`), valide en `net_tax_rate` ou
`flat_rate` seulement (`effective` : `400 methods`). ⚠️ **Changement de contrat** :
une vente sans chiffre d'un code suisse valide en `net_tax_rate` ou `flat_rate`
**sans** activité est refusée (`400 VALIDATION_ERROR` nommant `activityId`) — elle
ne se calcule au décompte qu'au taux net de son activité. Un code **déjà** dans ce
cas reste modifiable tant que le `PUT` ne le rend valide pour aucune de ces deux
méthodes de plus ; la règle ne vise pas un code d'une autre juridiction. Un code
employé ne change pas d'activité (`409 VAT_CODE_IN_USE`).
*Depuis la v0.27.0*, un code est **employé** (`inUse` vrai) s'il est
l'équivalent d'un autre code, s'il est posé sur une ligne d'écriture (`vat.codeId`)
ou s'il est le code par défaut d'un compte (`defaultVatCodeId`) ; *depuis la v0.29.0*,
aussi s'il est posé sur un article ou sur une ligne de facture, d'avoir ou de facture
fournisseur (colonnes `vat_code_id`). Un `DELETE` qui
rencontre un emploi posé entre son décompte et la suppression rend aussi
`409 VAT_CODE_IN_USE` (`details.id`) ; un interblocage avec une écriture qui le
modifie est rejoué par le serveur. Une ligne ou un compte qui vise un code
inexistant ou supprimé entre-temps rend `400 VALIDATION_ERROR`, dont le message
nomme `lines[].vat.codeId` ou `defaultVatCodeId`. ⚠️ **Limite** : les champs
structurants d'un code employé sont gelés **sans verrou** — un `PUT /vat-codes/{id}`
qui change le genre, le chiffre, la catégorie ou les méthodes d'un code pendant
qu'une écriture le pose pour la première fois peut passer (son décompte ne voit
pas la ligne pas encore enregistrée) ; la fenêtre est celle de la transaction
d'écriture, sur un geste d'administration. Défaut tracé :
[#2021](https://github.com/guycorbaz/kesh/issues/2021).
**Le code proposé** *(depuis la v0.27.0, [#396](https://github.com/guycorbaz/kesh/issues/396))* :
`GET /vat-codes/proposal?accountId=…&date=AAAA-MM-JJ` (tout rôle, clés d'API
comprises) rend `{ "vatCodeId", "source", "method", "acquisitionCodeId" }` — le code par défaut du
compte (`source: "account"`) s'il est actif, valide pour la méthode de l'année
de la date et offert à cette méthode (le code sans impôt préalable ne l'est qu'en
méthode effective, *depuis la v0.29.0*), sinon son
équivalent pour cette méthode, actif, valide et offert (`source: "equivalence"`), sinon rien (`vatCodeId` et `source` à `null`) ;
`method` est la méthode de l'année (`effective`, `net_tax_rate`, `flat_rate`),
`null` à une date non assujettie — où le défaut n'est proposé que s'il est actif et
admis hors assujettissement (hors champ, ou vente sans catégorie de taux), jamais
son équivalent. La proposition ne propose donc pas un code que les rangs 1 à 4 de
l'enregistrement (code, assujettissement, méthode) refuseraient ; les rangs 5 à 10
dépendent de la ligne où le code se pose (compte, sens, groupe) et restent jugés à
l'enregistrement. Un compte archivé ou non imputable reçoit la proposition comme un
autre (c'est l'écriture qui le refusera). `accountId` d'une autre société ou
inconnu : `404` ; paramètre absent ou mal formé, date hors des années 1000 à 9999 :
`400 VALIDATION_ERROR` qui le nomme. **Le serveur ne recopie jamais** le défaut
d'un compte sur une ligne reçue sans `vat` : le contrat des intégrations ne change
pas. `acquisitionCodeId` (*depuis la v0.27.0*, champ additif) : quand le code proposé est
un code d'impôt préalable (`purchase`) suisse, le code d'acquisition **actif**,
suisse, valide pour la méthode, de **même chiffre de déduction** (400 ou 405) et de
**même catégorie** — la famille de l'impôt sur les acquisitions qui correspond au
compte (charges ou investissements) ; le plus petit par code s'il y en a plusieurs ;
`null` sinon, et toujours à une date non assujettie. Il n'est jamais le code proposé
lui-même : l'écran le met en tête des acquisitions, sans le choisir.

¹ᶜᵇ **Activités et taux nets — `/api/v1/vat-activities`** *(depuis la
v0.32.0)*. Une **activité** porte le numéro de l'élément `activityID` d'eCH-0217
(cinq chiffres, ou un code technique `T` suivi de quatre chiffres, connu de la
norme) et un libellé ; son **taux net** est le taux que l'AFC applique à
l'activité pour une **année civile**, en méthode des taux de la dette fiscale nette
(`net_tax_rate`) ou des taux forfaitaires (`flat_rate`). Lectures : tout rôle,
clés `read` comprises ; mutations : **Administrateur**, fermées aux clés (¹).

| Route | Corps | Réponse |
|---|---|---|
| `GET /vat-activities?includeInactive=` | — | `200`, activités triées par numéro (à l'octet) ; sans le paramètre, les actives seules ; `true` ou `false`, toute autre valeur `400 VALIDATION_ERROR` |
| `GET /vat-activities/{id}` | — | `200`, `activity` |
| `POST /vat-activities` | `{ activityNumber, label, active? }` (`active` vrai par défaut) | `201`, `{ activity, codeProposal }` |
| `PUT /vat-activities/{id}` | `{ activityNumber, label, active, version }` | `200`, `activity` |
| `DELETE /vat-activities/{id}` | `{ version }` | `204` ; l'activité et ses taux nets |
| `GET /vat-activities/{id}/net-rates` | — | `200`, `[netRate + { warnings }]`, année décroissante |
| `PUT /vat-activities/{id}/net-rates/{year}` | `{ method, rate, ownRate?, grantedOn?, afcReference?, version? }` | `201` (création, `version` omise) ou `200` (remplacement, `version` exigée), `{ netRate, warnings }` |
| `DELETE /vat-activities/{id}/net-rates/{year}` | `{ version }` | `204` |
| `GET /vat-activities/{id}/code-proposal` | — | `200`, `codeProposal` |
| `GET /vat-activities/shares?year=AAAA` | — | `200`, les parts des activités (ci-dessous) ; *depuis la v0.32.0* |
| `POST /vat-activities/{id}/codes` | `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` (de 1 à autant d'entrées que de catégories proposées) | `201`, `{ codes, updatedCodes }` |

`activity` = `{ id, activityNumber, label, active, inUse, version, createdAt,
updatedAt }` (`inUse` : un code TVA porte l'activité). `netRate` = `{ id,
activityId, year, method, rate, ownRate, grantedOn, afcReference, version,
createdAt, updatedAt }` : `rate` est une **chaîne décimale en pour-cent** à deux
décimales (`"7.80"`), comme `deductiblePct` ; `ownRate` vrai par défaut ;
`grantedOn` en `AAAA-MM-JJ` ou `null` ; `afcReference` de 64 caractères au plus ou
`null` (vide refusé). `activityNumber` et `label` sont rognés (numéro de 5,
libellé de 128 caractères au plus). `warnings` est une **liste ouverte** de `{ code,
params }`, jamais bloquante : `VAT_NET_RATE_METHOD_MISMATCH` (`params { year,
method, yearMethod }`) quand le taux est d'une autre méthode que celle que règle
l'année (aucun sans réglage de l'année) ; d'autres codes pourront s'y ajouter, le
client n'en suppose pas un seul.

⚠️ **Le taux net changé après un dépôt** *(ajout au contrat, depuis la
v0.32.0)* : quand un `PUT …/net-rates/{year}` change le `rate` (comparé
normalisé : `"7.8"` et `"7.80"` sont le même taux) ou la `method` du taux, ou le crée,
alors qu'un décompte **déposé** (`filed`) de la société pour cette année — la
concordance annuelle comprise — compte une ligne de l'activité **à un autre taux que le
nouveau** (le taux **déposé** : la méthode du décompte et le taux de sa ligne de
l'activité, comparés normalisés), la réponse porte
`VAT_NET_RATE_CHANGED_AFTER_FILING` (`params { year, vatReturnId, periodStart,
periodEnd }`, le premier tel décompte par début de période, dates `AAAA-MM-JJ`),
après `VAT_NET_RATE_METHOD_MISMATCH` quand les deux sont rendus. Revenir au taux
déposé, ou le recréer après une suppression, n'avertit pas. Le taux s'écrit quand même
(`200` ou `201`) : **le taux net n'est jamais refusé pour ce motif**. Le décompte
déposé reste tel que déposé (ni son statut, ni son instantané, ni sa `version`) ;
l'écart se reprend par un rectificatif ou à la concordance annuelle. `ownRate`,
`grantedOn` et `afcReference` seuls n'avertissent pas, ni un décompte `reopened`,
`superseded` ou `draft`. L'audit `vat_net_rate.set` retient l'avertissement dans
`warnings` ; un `DELETE …/net-rates/{year}` dans le même cas répond toujours `204` sans
corps et écrit l'avertissement à l'audit `vat_net_rate.deleted`, sous une clé
`warnings` (absente quand il n'y a rien).

**Parts des activités — `GET /vat-activities/shares?year=AAAA`** *(ajout au contrat, depuis la v0.32.0)*. Tout rôle, clés `read` comprises ; lecture seule, aucune entrée d'audit ; jamais servi au serveur MCP. `year` est **exigé** : absent, vide ou hors de 1000 à 9999 → `400 VALIDATION_ERROR` nommant `year`. `200` pour **toute** année. **La route informe ; aucun taux n'est ajouté, retiré ni modifié.**

```json
{ "year": 2026, "method": "net_tax_rate", "provisional": true, "thresholdPct": "10.00", "periodsBeforeLapse": 3,
  "years": [ { "year": 2023, "method": "net_tax_rate", "provisional": false, "counted": true,
               "activitiesTurnover": "120000.00", "exemptTurnover": "5000.00", "unallocatedExemptTurnover": "5000.00",
               "notificationProcedureTurnover": "0.00", "total": "125000.00" }, … ],
  "activities": [ { "activityId": 7, "activityNumber": "12345", "label": "…", "active": true,
                    "netRate": { "rate": "6.20", "method": "net_tax_rate", "ownRate": true },
                    "shares": [ { "year": 2023, "turnover": "112500.00", "sharePct": "90.00" }, … ] } ],
  "warnings": [ { "code": "VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD", "activityId": 8, "firstYear": 2023, "lastYear": 2025, "rateRequiredFrom": 2026 },
                { "code": "VAT_NET_RATE_LAPSED", "activityId": 9, "firstYear": 2023, "lastYear": 2025, "lapsedFrom": 2026 } ] }
```

- **Base** (chiffre d'affaires TVA comprise, codes de juridiction `CH`, lignes `base`) : les lignes des **codes d'activité**, des codes de vente au chiffre **220** (exportations, prestations exonérées dont le lieu est en Suisse) et au chiffre **225** (transferts en procédure de déclaration) ; jamais les chiffres 221, 230 (prestations exclues), 205, 235, 280, 900, 910. Crédit moins débit : une diminution au débit réduit le chiffre, une contre-passation l'annule. `total` = `activitiesTurnover` + `exemptTurnover` + `notificationProcedureTurnover`. `turnover` d'une activité = ses lignes de code d'activité **et** ses exportations rattachées (`vat.activityId` de la ligne `base` d'une exportation, cf. « Lignes codées TVA ») ; une exportation non rattachée compte à `unallocatedExemptTurnover`. Σ `turnover` + `unallocatedExemptTurnover` + `notificationProcedureTurnover` = `total`.
- **Années** (`years[]`, ordre croissant) : les trois années civiles qui finissent à l'année demandée si elle est **close** (31 décembre passé au jour de Zurich), sinon à l'année précédente — l'année en cours s'ajoute alors en quatrième, `counted: false`, `provisional: true`. `counted` : l'année compte dans la chaîne (close, réglée en `net_tax_rate`, total positif). `shares[]` d'une activité : une entrée par élément de `years`, même ordre ; `sharePct` `null` quand le total de l'année n'est pas positif ; `netRate` `null` sans taux de l'année demandée. Montants et parts en chaînes à deux décimales, au point (l'API ne formate pas).
- **Avertissements** (`warnings[]`), en **TDFN seulement** (jamais au taux forfaitaire ni en effective), sur une chaîne de **trois années civiles closes consécutives** — jamais pour une ou deux années, l'année en cours jamais comptée : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` — une activité **sans taux propre** (taux absent, d'une autre méthode, ou `ownRate: false`) au-delà de `thresholdPct` chacune des trois années ; le taux est à demander dans le décompte dès le 1.1. de `rateRequiredFrom` (Info TVA 12, ch. 15.4) ; `VAT_NET_RATE_LAPSED` — une activité au **taux propre** sous le seuil chacune des trois années, les activités au même taux additionnées, et seulement si la caducité est **certaine** (le chiffre exonéré non ventilé, le chiffre 225 et les activités de taux inconnu, ajoutés, ne la font pas dépasser) ; caduc dès le 1.1. de `lapsedFrom` (art. 86 al. 4 OTVA). Comparaison stricte sur les valeurs exactes (exactement le seuil ne « dépasse » pas).

**Ordre des contrôles** : la forme du corps (`400 VALIDATION_ERROR`), l'onboarding,
puis l'activité (`404 VAT_ACTIVITY_NOT_FOUND`, absente ou d'une autre société), la
`version` (`409 OPTIMISTIC_LOCK_CONFLICT`), les règles (`400 VAT_ACTIVITY_INVALID`,
`400 VAT_NET_RATE_INVALID`, `400 VAT_NET_RATE_TECHNICAL_MISMATCH`), enfin le doublon
et l'emploi (`409 VAT_ACTIVITY_DUPLICATE`, `409 VAT_ACTIVITY_IN_USE`). L'année du
chemin hors de 1000 à 9999 rend `400 VALIDATION_ERROR` nommant `year` ; un
`DELETE …/net-rates/{year}` sans taux pour l'année rend `404 NOT_FOUND`. Une
activité **inactive** reste lisible, ses taux modifiables, mais elle ne se pose sur
aucun code qui ne la portait pas. Une activité **employée** — par un code TVA, ou par une ligne d'écriture d'exportation de la société (`vat.activityId`) — se
désactive, mais ne se supprime pas et ne change pas de numéro (`409 VAT_ACTIVITY_IN_USE`). Le `DELETE`
d'une activité vérifie d'abord qu'elle appartient à la société courante, puis la
version, puis ses emplois dans la société.

**Kesh propose, vous confirmez.** La réponse du `POST /vat-activities` et le `GET
…/code-proposal` rendent la même **proposition** de codes TVA d'activité, sans rien
créer : un code par catégorie de taux suisse présente parmi `normal`, `reduced`,
`special` (`ACT<numéro>`, `ACT<numéro>RED`, `ACT<numéro>HEB`), vente sans chiffre
valide en `net_tax_rate` et `flat_rate`, libellé « Ventes — <libellé> » dans la
langue comptable de la société, seul `normal` présélectionné (`selected`) ;
`codeTaken` dit si le code court existe déjà. Quand **un seul** code de vente
suisse de la catégorie, sans activité, valide en `effective` et non en TDFN, s'y
prête (`equivalenceCandidates`), la proposition porte l'équivalence `effective →
<ce code>` (`equivalences`) et les équivalences `net_tax_rate` — et `flat_rate`
pour une association seulement — à ajouter à ce code (`reverseEquivalences`) ; une
équivalence que ce code porte déjà n'est jamais remplacée (`existingEquivalences`).
Aucun ou plusieurs candidats : aucune équivalence proposée. Une activité inactive
n'a pas de proposition (`codes: []`). La **confirmation** `POST …/{id}/codes` crée,
dans **une** transaction (tout ou rien), les codes confirmés — éventuellement
renommés ou réduits — avec leurs équivalences, et ajoute les équivalences inverses
confirmées : chaque code de vente touché voit sa `version` incrémentée une fois
(`updatedCodes` la rend : reprenez-la avant un `PUT`). Refus : `codes` vide ou de
plus d'entrées que de catégories proposées (`normal`, `reduced`, `special`), activité inactive (`activityId`) ; le refus d'une entrée
nomme son champ préfixé (`codes[1].label`, `codes[0].reverseEquivalences[0]`) ;
`409 VAT_CODE_DUPLICATE` garde `details.code`. ⚠️ Une équivalence fait de sa cible
un code **employé** : le code d'activité créé et le code de vente rattaché le sont
aussitôt (ni supprimables, ni changeables de genre, chiffre, catégorie, méthodes ou
activité tant que l'équivalence existe).

**Limite** : le taux net est **annuel** ; un changement de taux décidé par l'AFC en
cours de période (art. 81 al. 2 OTVA) n'est pas modélisé
([#2264](https://github.com/guycorbaz/kesh/issues/2264)).

¹ᵈ **Paramètres TVA** *(depuis la v0.27.0)*. L'assujettissement
se date **au jour** par des **inscriptions** au registre (`registeredFrom`, premier
jour assujetti ; `registeredTo`, **dernier jour, inclus**, `null` = en cours ;
`vatNumber`, forme normalisée `CHE109322551`, et `vatNumberFormatted`,
`CHE-109.322.551`) ; chaque **année civile** se règle à part (`year`, `method` :
`effective`, `net_tax_rate` ou `flat_rate` ; `periodicity` : `monthly`,
`quarterly`, `half_yearly` ou `yearly` ; `consideration` : `agreed` ou
`received` ; `receivedAuthorizedOn` et `afcReference`, réservés au mode reçu ;
`pricesIncludeVat` et `roundPayableTo5ct`, conventions ; `version` ; et
`registration`, la couverture de l'année par la réunion des inscriptions :
`full`, `partial` ou `none`). Une date est **assujettie** si une inscription la
couvre et que son année est réglée. `GET /vat-settings` rend `{ registrations,
years, rules, deferredAccounts }`, où `rules` donne les périodicités admises par méthode et
`flatRateAllowed` (une société de type `Association` seulement, cf. `VAT_FLAT_RATE_NOT_ALLOWED`), et
`deferredAccounts` *(depuis la v0.32.0, ajout)* le compte différé de chaque rôle que retiendrait la
validation d'une pièce d'une année en contre-prestations reçues (`{ payable, recoverable }`, chacun
`{ status: "ok" | "missing" | "ambiguous", accountIds }`) ; `GET /vat-settings/status?date=`
rend `{ date, subject, reason, registration, setting }` (sans `date` : le jour de
Zurich ; `reason` : `not_registered` ou `year_not_set`). Les mutations,
réservées à l'Administrateur : `POST /vat-settings/registrations` (`201`),
`PUT /vat-settings/registrations/{id}` (avec `version`),
`DELETE /vat-settings/registrations/{id}` (corps `{ version, reason? }`),
`PUT /vat-settings/years/{year}` (crée l'année si elle est absente, `version`
omise, `201` ; la remplace sinon, `version` exigée, `200`) et
`DELETE /vat-settings/years/{year}` (corps `{ version, reason? }` ; année non
réglée : `404`). Toute réponse de mutation porte `warnings: [{ code, nature,
params }]` ; `nature` vaut `exception` (une règle n'est pas respectée : un
**motif** `reason`, 500 caractères au plus, est exigé), `to_verify` (la règle
dépend de données que Kesh n'a pas) ou `information`. Les avertissements se
jugent **par différence** : seuls ceux que la mutation fait apparaître sont
rendus. **`?dryRun=true`** exécute les mêmes contrôles, n'écrit ni n'audite rien
et rend `200 { warnings }` — sans jamais exiger le motif. Chaque mutation réelle
écrit une entrée `vat_settings.changed` au journal d'audit (avant, après,
avertissements, motif).

**L'export global et les réglages TVA** *(depuis la v0.27.0)*.
Deux fichiers neufs s'ajoutent à `GET /exports/global.zip` :
`vat_registrations.csv` (`id`, `company_id`, `registered_from`, `registered_to`,
`vat_number`, `version`, `created_at`, `updated_at`, `jurisdiction`, `scheme`) et
`vat_years.csv` (`id`,
`company_id`, `year`, `method`, `periodicity`, `consideration`,
`received_authorized_on`, `afc_reference`, `prices_include_vat`,
`round_payable_to_5ct`, `version`, `created_at`, `updated_at`). `scheme` prend
l'une des valeurs `domestic`, `oss_union`, `oss_non_union`, `ioss`,
`foreign_domestic`. `vat_codes.csv` et `vat_rates.csv` gagnent `jurisdiction`,
**en fin de ligne** (les colonnes d'avant ne bougent pas) ; l'export rend **toutes**
les inscriptions, de toute juridiction et de tout régime. `form_box` de
`vat_codes.csv` reste le chiffre posé (un chiffre déduit du taux n'est pas une
donnée).

**L'export global et les décomptes de TVA déposés** *(depuis la v0.27.0)*. Quatre
fichiers de plus s'ajoutent à `GET /exports/global.zip`, soit **huit fichiers de
TVA** avec les quatre ci-dessus (`vat_codes`, `vat_code_equivalences`,
`vat_registrations`, `vat_years`) : `vat_returns.csv` (les décomptes : `id`,
`company_id`, `year`, `period`, `period_start`, `period_end`, `kind`, `revision`,
`status`, `method`, `periodicity`, `consideration`, `figures`, `rounding_5ct`,
`xml_sha256`, `rf_reference`, `amount_due`, `filed_at`, `filed_by`, `supersedes_id`,
`settlement_entry_id`, `payment_entry_id`, `reopened_at`, `reopened_by`,
`reopen_reason`, `version`, `created_at`, `created_by`, `updated_at`),
`vat_return_lines.csv` (leurs lignes comptées : `id`, `vat_return_id`,
`company_id`, `journal_entry_id`, `journal_entry_line_id`, `entry_number`,
`entry_date`, `account_id`, `account_number`, `vat_code_id`, `vat_code`,
`rate_category`, `vat_role`, `line_amount`, `form_box`, `rate`, `amount`,
`base_amount`), `vat_return_documents.csv` (la liste de leurs pièces : `id`,
`vat_return_id`, `company_id`, `kind`, `storage_path`, `original_filename`,
`mime_type`, `size_bytes`, `sha256`, `uploaded_at`, `uploaded_by` ; les fichiers
des pièces ne sont que dans la sauvegarde complète) et
`vat_return_settlement_cancellations.csv` (les comptabilisations de décompte
annulées : `id`, `company_id`, `vat_return_id`, `journal_entry_id`,
`reversal_entry_id`, `cancelled_at`, `cancelled_by`).

**L'export global et les documents codés** *(depuis la v0.29.0)*. Neuf fichiers
de `GET /exports/global.zip` gagnent des colonnes, **en fin de ligne** (les
colonnes d'avant ne bougent pas ; un lecteur par position n'a rien à changer) :
`products.csv` gagne `vat_code_id` (le code TVA proposé, vide = aucun) et
`price_type` (`net` ou `gross`) ; `invoices.csv` gagne `vat_rounding`
(`per_line` ou `per_rate`), `supply_country` (code pays à deux lettres, vide
pour un brouillon et les pièces d'avant) et `customer_vat_number` (vide =
aucun) ; `invoice_lines.csv` et `credit_note_lines.csv` gagnent, après
`line_type`, `vat_code_id` (vide = aucun) et `price_type` ; `credit_notes.csv`
gagne `vat_rounding` ; `supplier_invoices.csv` gagne `prices_include_vat`
(`true` ou `false`) ; `supplier_invoice_lines.csv` gagne `vat_code_id`,
`vat_amount` et `declared_base_amount` (quatre décimales, vides = non saisis) ;
`contacts.csv` gagne `vat_number` (vide = aucun) ; `company_invoice_settings.csv`
gagne `default_product_price_type` et `price_display` (`net` ou `gross`). Les
pièces d'avant la v0.29.0 portent les valeurs par défaut (`net`, `per_line`,
`false`, cellules vides). Les routes décrites plus haut lisent et écrivent ces
champs, sauf l'affichage `price_display`, que le contrat ne sert pas encore.

⚠️ **Changement de contrat** *(depuis la v0.29.0)* : `invoices.csv` gagne
`reverse_charge` après `customer_vat_number` (la case « autoliquidation par le
preneur » : vide = suivre la proposition, ou facture validée avant la story,
sinon `true` ou `false`) et `vat_codes.csv` gagne `reverse_charge` après
`jurisdiction` (l'attribut du code, `true` ou `false`) — toujours **en fin de
ligne**.

⚠️ **Changement de contrat — l'export global et les activités TVA** *(depuis la v0.32.0)* : `vat_codes.csv` gagne `activity_id` après `reverse_charge`, **en fin de
ligne** (l'activité TVA d'un code d'activité en TDFN ou au taux forfaitaire ; vide =
aucune). Deux fichiers neufs s'ajoutent à `GET /exports/global.zip` :
`vat_activities.csv` (`id`, `company_id`, `activity_number` — l'`activityID`
d'eCH-0217, cinq chiffres ou `T` suivi de quatre chiffres —, `label`, `active`,
`version`, `created_at`, `updated_at`), toutes les activités, actives ou non ; et
`vat_net_rates.csv` (`id`, `company_id`, `activity_id`, `year` — année civile —,
`method` — `net_tax_rate` ou `flat_rate` —, `rate` — taux en pour-cent, **deux
décimales**, point décimal —, `own_rate` — `true` ou `false` —, `granted_on` — vide
= non saisie —, `afc_reference` — vide = aucune —, `version`, `created_at`,
`updated_at`), le taux net de chaque activité par année. Une société sans activité
rend les deux fichiers avec leur seul en-tête. Les activités
et leurs taux se lisent et s'écrivent par les routes `/vat-activities`.

**L'export global et les pièces jointes aux écritures** *(depuis la v0.32.0)*. Un
fichier de plus s'ajoute à `GET /exports/global.zip` :
`journal_entry_documents.csv` (la liste des pièces jointes aux écritures : `id`,
`company_id`, `journal_entry_id`, `storage_path`, `original_filename`,
`size_bytes`, `sha256`, `uploaded_at`, `uploaded_by`, `former_entry_number`,
`former_entry_date`, `former_entry_description`). `journal_entry_id` est vide pour
une pièce **à rattacher**, dont l'écriture a disparu : les trois dernières colonnes
donnent alors le numéro, la date et le libellé que l'écriture portait à sa
suppression ; elles sont vides sinon. Les fichiers des pièces ne sont que dans la
sauvegarde complète. `invoices.csv` gagne `pdf_origin`, **en fin de ligne** :
`kesh`, ou `external` pour une facture qui porte son PDF d'origine ; puis quatre
colonnes, vides pour une facture de Kesh, d'une facture créée comme émise ailleurs :
`external_request_sha256` (l'empreinte de la demande de création), `external_total`
et `external_vat_total` (le total TVA comprise et la TVA de l'original),
`external_payment_reference` (sa référence de paiement, vide = aucune).

**Inscriptions au registre suisse** (*depuis la v0.27.0*). `GET /vat-settings`, le statut
à une date et les mutations des inscriptions ne voient que les **inscriptions au
registre suisse des assujettis** (`jurisdiction` `CH`, régime `domestic`) ; leur
réponse ne change pas. Une inscription d'une autre juridiction ou d'un autre régime
(guichet unique…), qui ne se crée pas par l'API, ne rend pas la société assujettie
en Suisse, et sa modification ou sa suppression par ces routes rend `404`. Le
réglage par année (`vat_years`) est celui du **décompte suisse**.

¹ᵉ **Décompte de TVA** *(depuis la v0.27.0,
[#390](https://github.com/guycorbaz/kesh/issues/390),
[#391](https://github.com/guycorbaz/kesh/issues/391),
[#1605](https://github.com/guycorbaz/kesh/issues/1605))*. Le formulaire de décompte
de l'AFC (méthode effective et, ⚠️ *depuis la v0.32.0*, méthode des
taux de la dette fiscale nette — TDFN) se calcule depuis les **lignes codées du grand livre**
(§ « Lignes codées TVA ») : chaque chiffre est une somme de lignes d'écriture datées
de la période, quelle que soit leur provenance (document, journal, saisie) ; le
statut et le type des documents ne sont pas lus. Seules les lignes **codées** et de
juridiction suisse (`jurisdiction` `CH`) comptent ; une diminution de
contre-prestation compte dans la période de son écriture. Lecture seule, tous
rôles, clés d'API comprises ; la société est celle de l'utilisateur.

`GET /vat-periods/{year}` rend la liste des périodes d'une année **réglée**
(§ ¹ᵈ) : `{ year, method, periodicity, consideration, roundPayableTo5ct, periods:
[{ number, calendarFrom, calendarTill, from, till, provisional, available,
unavailableReason }] }`. `number` va de 1 au nombre de périodes de la périodicité
(12, 4, 2 ou 1) ; `calendarFrom` et `calendarTill` sont les bornes calendaires
(incluses) ; `from` et `till`, les premier et dernier jours de la période couverts
par une inscription (`null` si aucun jour ne l'est) ; `provisional` est vrai tant
que le dernier jour de la période (`till`, ou `calendarTill` sans inscription)
n'est pas passé — au jour de Zurich ; `available` dit si le formulaire de la
période est servi, et, s'il ne l'est pas, `unavailableReason` en donne la raison,
celle que rendrait la route du formulaire (`not_registered`, `method_not_served`,
`consideration_not_served`). Aucune entrée au journal d'audit. ⚠️ *Depuis la
v0.32.0*, une année en TDFN selon les contre-prestations convenues porte des
périodes `available: true` (`unavailableReason: null`) : `method_not_served` ne vaut
plus que pour une année au taux forfaitaire. *Depuis la v0.32.0*, une
année en contre-prestations reçues en méthode effective est servie :
`consideration_not_served` ne vaut plus que pour une année en TDFN selon les
contre-prestations reçues.

`GET /vat-periods/{year}/{period}/form` rend le formulaire d'une période : `{
period: { year, number, periodicity, calendarFrom, calendarTill, from, till,
provisional }, method, consideration, roundPayableTo5ct, figures: [{ box, amount
}], suppliesPerRate: [{ box, category, rate, base, tax }], acquisitions: [{ box,
category, rate, base, tax }], totals: { taxDue, inputTax, payable,
payableRounded, acquisitionBase, acquisitionTax }, lines: [{ lineId, entryId,
entryNumber, entryDate, journal, description, accountId, accountNumber,
accountName, vatCodeId, vatCode, vatRole, vatGroup, debit, credit,
declaredBase, contributions: [{ box, rate, part, amount, activityId?,
outsideVatAccounts? }] }], warnings: [{ code, lineId?, category?, date?, box?,
expected?, found?, activityId?, blocking }], suppliesPerActivity?,
uncodedDocuments? }` (les champs
marqués `?` sont omis quand ils sont vides ; `activityId`, `outsideVatAccounts` et
`suppliesPerActivity` n'apparaissent qu'en TDFN, si bien que le JSON d'un
formulaire en méthode effective n'a pas changé). `figures` porte
les chiffres 200 à 910 du formulaire, dans son ordre (en TDFN, ceux du formulaire
TDFN, ci-dessous) ; les ventes imposables et
les acquisitions se détaillent par chiffre et par taux (le chiffre d'une vente ou
d'une acquisition suit la version du formulaire à la date de l'écriture) ;
`lines` liste chaque ligne codée suisse de la période avec ce qu'elle apporte à
chaque chiffre, si bien que le décompte se reproduit depuis le grand livre.
*Depuis la v0.28.0* ([#2168](https://github.com/guycorbaz/kesh/issues/2168)), la
contre-passation d'une diminution de contre-prestation codée (base positive d'un
code de vente imposable sans chiffre fixe ou d'option) contribue au 235 avec le
signe opposé, et non plus au 200 ; et le chiffre 235 de `figures` ne descend
jamais sous zéro : une somme négative est portée à `0` et son excédent ajouté au
200 (le 299 et la TVA due n'en changent pas) — les `contributions` de `lines`
restent celles de chaque ligne, si bien que leur somme au 200 et au 235 diffère
alors du chiffre de cet excédent. Les
montants sont des chaînes décimales en CHF. Les chiffres **500** et **510** de
`figures` portent le solde **exact** (`totals.payable`, positif au 500, son opposé au
510), dans les deux méthodes ; le solde arrondi (au centime, ou aux 5 centimes en
faveur de l'assujetti) est `totals.payableRounded` — en TDFN, l'impôt d'une activité
(base × taux net) a souvent plus de deux décimales, si bien que les deux diffèrent
presque toujours. Un avertissement `blocking` signale
une ligne (ou le solde) que le formulaire ne compte pas. Le côté impôt préalable
d'une acquisition va au **chiffre de déduction de son code** (`formBox` 400 ou 405 ;
400 pour un code de développement antérieur sans chiffre, ou à un chiffre hors
règle), sa dette au chiffre de l'impôt sur les acquisitions de la date (*depuis la v0.27.0*). Une vente dont la TVA correspond à un **ancien taux**, au crédit comme au
débit (diminution), va au chiffre de l'ancien taux (302, 312, 342), non au chiffre
du taux de la date, **tant que la version du formulaire en vigueur porte ce chiffre**
(au-delà, la ligne garde le chiffre de sa date). Le formulaire le **signale sans bloquer** par
`VAT_FORM_RATE_OF_OTHER_PERIOD` (`lineId` : la première ligne de TVA du groupe,
`category`, `date`, `expected` : le taux de la date, `found` : le taux trouvé)
quand une vente (base au crédit) datée d'après un changement de taux porte une TVA
à l'ancien taux, ou quand une ligne datée d'avant un changement porte une TVA au
nouveau taux (elle garde alors le chiffre et le taux de sa date). Une
**contre-passation** n'est jamais signalée : elle reprend à dessein le taux de
l'écriture qu'elle annule ; la diminution d'une vente ancienne à son taux non plus.

**Corrections et part non déductible** (*depuis la v0.27.0*, information **sans effet
sur les chiffres**, toujours présentes, listes vides comprises) :
`corrections: [{ box, entryId, entryNumber, entryDate, vatCodeId, vatCode,
reason, amount }]` liste les corrections de l'impôt préalable (chiffres 410, 415,
420), une entrée par écriture, chiffre et code, triées par chiffre, date, numéro
d'écriture ; `amount` est la somme de ses lignes au chiffre, signée comme lui
(la somme des `amount` d'un chiffre égale ce chiffre) ; **le motif d'une correction
est le libellé de l'écriture** (`reason`). `nonDeductible: [{ vatCodeId, vatCode,
kind, box, category, rate, deductiblePct, base, expectedTax, expectedDeductible,
expectedNonDeductible, deductedTax }]` donne, par code d'achat ou d'acquisition
partiellement déductible et par taux, la base, la TVA attendue (base × taux), sa
part déductible et sa part non déductible attendues, et l'impôt préalable
effectivement déduit (lignes de TVA sur le compte d'impôt préalable) ; montants
signés dans le sens d'un achat (négatifs pour un avoir ou une contre-passation) ;
`box` est le chiffre de l'impôt préalable du code ; `rate` et les trois attendus
valent `null` quand aucun taux de la catégorie n'existe à la date ;
`deductiblePct` est la part déductible **du code aujourd'hui** — la changer après
coup change cette information pour les périodes passées, jamais leurs chiffres.
Deux avertissements **non bloquants** s'y rattachent :
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (`lineId`, `expected` : la part déductible
attendue, `found` : l'impôt préalable déduit — déduit au-delà de la part
déductible, la part non déductible n'a pas été scindée) et
`VAT_FORM_CORRECTION_NEGATIVE` (`box`, `lineId` : un chiffre de correction négatif
sur la période, rendu tel quel). ⚠️ *Avertissement neuf, depuis la v0.29.0* : `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (`lineId`), **non
bloquant**, pour chaque ligne de base de la période, d'un code de genre `purchase`
ou `acquisition`, sur un compte de produit (`Revenue`), au débit comme au crédit
— ce montant n'est pas pris en compte au chiffre 200 ; la base d'un achat n'est comptée à aucun chiffre, celle
d'une acquisition compte, de signe débit − crédit, à la base du chiffre
d'acquisition de sa date (le signal ne change aucune contribution). Une ligne d'un
jour non inscrit n'est pas signalée ; une base différée non plus. Le XML n'est pas
refusé pour lui. Chaque consultation écrit
une entrée `report.generated` au journal d'audit (`report_type` `vat-form`, `year`,
`period`, `period_start` et `period_end` : les bornes calendaires).

**Les factures sans code TVA** *(ajout, depuis la v0.32.0)*. `uncodedDocuments: [{ kind,
id, number, contactName, documentDate, entryId, countedOn }]` liste les factures client
(`kind: "invoice"`) et fournisseur (`"supplierInvoice"`, `number` : le numéro interne) dont
l'écriture (`entryId`) ne porte **aucun** code TVA alors que la période devrait les compter :
surtout celles que Kesh écrivait ainsi jusqu'à la v0.31.0 dans une année en contre-prestations
reçues (méthode effective), ou en TDFN (contre-prestations convenues). `countedOn` est le jour où la facture se compte dans la période : en contre-prestations
reçues, son premier règlement de la période (la date de la facture pour une TVA
d'importation) ; en TDFN, sa date — une facture fournisseur n'y est listée que pour une
acquisition. Le réglage est celui de l'année de la facture. Ni brouillon, ni facture annulée
ou créditée par un avoir (sauf, en TDFN, quand l'avoir est postérieur à la période), ni facture
sans TVA. Triées par `countedOn` ; la clé est **omise**
quand la liste est vide. C'est un **avis** : il ne change aucun chiffre, ne bloque ni le
brouillon ni le dépôt, n'est ni à l'export ni au XML ; une facture déjà corrigée par une
écriture à part y reste, Kesh n'ayant aucun lien entre les deux.

⚠️ **Le formulaire en TDFN** *(depuis la v0.32.0)*. Pour une année
réglée en méthode des taux de la dette fiscale nette (`method: "net_tax_rate"`),
le formulaire suit celui de l'AFC en ligne : `figures` porte, dans cet ordre, les
chiffres 200 (chiffre d'affaires **TVA comprise**), 205, 220, 221, 225, 230, 235,
280, 289, 299, 415, 500, 510, 900 et 910 — aucun impôt préalable (ni 400, ni 405,
ni 410, ni 420) ; le chiffre **323** (« Prestations ») se détaille par activité dans
`suppliesPerActivity: [{ box, activityId, activityNumber, label, rate, ownRate,
base, tax }]` — une ligne par activité qui a au moins une ligne dans la période (base
nulle comprise), chacune `box: 323`, triées par numéro d'activité, `base` la somme
TVA comprise de ses ventes (diminutions déduites), `rate` le taux net de l'année
(`ownRate` : taux propre), `tax = base × rate / 100` exact ; `rate`, `ownRate` et
`tax` valent `null` (jamais omis) quand aucun taux net de l'année n'est de la
méthode ; la ligne 323 du formulaire est leur somme. Les acquisitions (chiffre 383)
restent dans `acquisitions`, base nette et impôt **au taux légal à la date**, sans
déduction (art. 37 et 45 LTVA ; décision du décideur TVA) ; `suppliesPerRate` est
vide. `totals.taxDue` est le chiffre **399** (impôt des activités et des
acquisitions) et `totals.inputTax` le chiffre **479** (total du « Crédit d'impôt »,
qui ne porte que le 415 : `inputTax = −415`) ; ni 399 ni 479 ne figurent dans
`figures`, comme en méthode effective ; `payable = taxDue − inputTax`. Le **415**
(« Corrections en cas de prise en charge dans le cadre de la procédure de
déclaration (art. 38) ») est un **montant d'impôt** : la ligne de base d'un code de
correction au chiffre 415 y porte son montant (débit − crédit), sans taux, et une
correction positive **augmente** le montant à payer ; sa contribution porte
`outsideVatAccounts: true` (elle ne passe par aucun compte de TVA). Le **205** vaut
toujours 0 en TDFN (une vente imposable sans activité n'est pas comptée) et n'est
jamais écrit dans le XML. La vente d'une activité compte au 200 et, au crédit, à sa
ligne par activité (`contributions[].activityId`) ; une diminution (au débit) compte
au 235 et se déduit de l'activité. Trois avertissements neufs : 
`VAT_FORM_LINE_NOT_SERVED_BY_METHOD` (**bloquant**, sauf `remedy: "none"`, `lineId`, `expected` : la
méthode de l'année) pour une ligne que la méthode ne sait pas compter — en TDFN une
ligne de TVA, une vente sans activité (sans chiffre, à l'option 205 ou aux
diminutions 235), une correction d'un autre chiffre que 415, un code d'activité non
valide pour la méthode ; en méthode effective, une ligne d'un code d'activité (qui
n'est plus comptée comme une vente au taux légal). ⚠️ *Ajout au contrat, depuis la
v0.32.0* : l'avertissement porte sa **raison**, liste close, dans
`reason` — `sale_without_activity` (avec `variant` : `taxable`, `option`,
`reduction`), `activity_code_not_valid_for_method`, `activity_code_in_effective`,
`sale_tax_line`, `input_tax_line`, `correction_not_counted` — et, pour les deux
lignes de TVA, `origin` : `entry` (saisie) ou `reversal` (recopiée par une
contre-passation) ; les trois champs sont omis d'un autre avertissement et d'un
décompte déposé avant cette release (l'instantané se relit tel quel). Le même
avertissement nomme l'**écriture** (`entryId`, `entryNumber`), le montant de la ligne
sans signe (`amount`) et le **geste** que Kesh permet sur elle, liste close, dans
`remedy` : `edit_entry` (écriture saisie : `PUT /journal-entries/{id}`, avec les codes
de la méthode et sans ligne de TVA — une vente au montant TVA comprise, au code de son
activité), `unvalidate_invoice` (`POST /invoices/{id}/unvalidate`, corriger, revalider),
`unvalidate_supplier_invoice` (`POST /supplier-invoices/{id}/unvalidate`, de même), ou
`none` : contre-passation ou écriture contre-passée, avoir, règlement, facture qui ne
repasse pas en brouillon, exercice clos, décompte déposé, et **toute** correction de
l'impôt préalable (`correction_not_counted`). Kesh ne prescrit aucun chiffre pour une
telle correction : si elle vient du passage de la méthode effective à la TDFN, elle se
déclare dans la dernière période en méthode effective (art. 79 al. 3 OTVA) ; sinon, son
traitement est à faire vérifier, au besoin par l'AFC. Ce qui empêche ou retient la
correction de l'écriture est dans `obstacles` (tableau, omis s'il est vide), liste
close : `entry_fixed`, `fiscal_year_closed`, `vat_return_filed`, `invoice_emailed`,
`invoice_credited`, `invoice_reminded`, `invoice_settled` (un seul règlement, unitaire,
qui ne règle que cette facture), `invoice_settled_jointly` (plusieurs règlements, ou un
règlement groupé : avec d'autres factures, ou seule avec un écart ou des frais de rappel),
`invoice_paid`,
`supplier_invoice_paid`, `supplier_invoice_in_batch`, `supplier_invoice_cancelled`
(l'achat d'une facture fournisseur annulée et sa contre-passation, de même date et encore
en miroir, ligne pour ligne, mêmes codes et rôles de TVA : les deux lignes se compensent ;
porté par l'une et l'autre ; un recodage d'un seul côté le retire), `bank_matched`, `other_document`,
`period_locked`, `account_frozen`. Pour une ligne de **vente**, `turnoverGap` dit ce que
son absence fait au chiffre d'affaires déclaré : positif, il sera trop bas de ce montant ;
négatif (une diminution, une contre-passation), il n'en sera pas réduit ; le montant est
celui de la ligne (la base et la ligne de TVA d'une vente sont deux lignes, dont la somme
est TVA comprise). Avec un geste, il est
**bloquant** ; avec `none`, il ne l'est pas (`blocking: false`) et porte
`confirmationRequired: true` (omis sinon) : la ligne se confirme au dépôt
et avant le fichier XML de la période (`acknowledgeLinesNotCounted`). Le verrou de période
et le gel d'un compte ne changent pas le geste rendu : `obstacles` les nomme
(`period_locked`, `account_frozen`), et le geste peut être refusé tant qu'ils tiennent
(un gel des seuls montants admet un recodage à montants égaux).
⚠️ Retirer le code d'une vente ou d'une correction la ferait sortir du décompte sans
avertissement ;
`VAT_NET_RATE_MISSING` (**bloquant**, `lineId`, `date`, `expected`, `activityId`) :
aucun taux net de l'année de la méthode pour l'activité — la ligne compte au 200 et
à son activité, sans impôt ; `VAT_NET_RATE_METHOD_MISMATCH` (non bloquant, `found` :
la méthode du taux) quand le taux de l'année est d'une autre méthode, accompagné de
`VAT_NET_RATE_MISSING`. `VAT_FORM_CORRECTION_NEGATIVE` vaut aussi pour un 415
négatif. Les avertissements des parts des activités et de la caducité ne sont pas
au formulaire : `GET /vat-activities/shares`. **Limite** : le numéro des lignes
« anciens taux (jusqu'au 31.12.2023) » du formulaire TDFN n'est pas établi ; Kesh
compte les codes techniques `T0011` à `T0020` au chiffre 323 avec les autres
activités (le XML porte l'activité et le taux, il n'en dépend pas).

`year` : de 1000 à 9999, sinon `400 VALIDATION_ERROR` qui nomme `year`. Le
formulaire n'est servi que pour une période d'une année réglée en méthode
effective ou, ⚠️ *depuis la v0.32.0*, en TDFN, et en contre-prestations convenues, dont au moins un jour est couvert
par une inscription : sinon `409 VAT_FORM_UNAVAILABLE`, `details: { reason, year,
period }` (`period` tel qu'écrit dans le chemin, `null` pour la liste), `reason`
valant `year_not_set` (année non réglée), `not_registered` (aucun jour couvert),
`method_not_served` (méthode des taux forfaitaires, `details.method` en plus ; la
TDFN n'en est plus un motif depuis la v0.32.0) ou `consideration_not_served`
(TDFN selon les contre-prestations reçues ; ⚠️ *depuis la v0.32.0*, une année en reçu en méthode
effective est servie — formulaire, liste, concordance, XML `formOfReporting = 2` et dépôt) ; jamais de formulaire vide, qui se lirait comme
« rien à déclarer ». `period` qui n'est pas une suite de chiffres (signe et blanc
compris ; `01` vaut 1) ou hors de 1 au nombre de périodes : `404
VAT_PERIOD_NOT_FOUND`, `details: { year, period, periodicity, count }`. Les
contrôles se font dans l'ordre : `year`, année réglée, numéro de période, méthode,
mode, couverture ; aucun refus n'écrit au journal d'audit.

`GET /vat-periods/{year}/{period}/form/export?format=pdf|csv` télécharge le
formulaire de la période : en **PDF**, présenté comme le formulaire de l'AFC
(sections I, II et III, période aux bornes assujetties, numéro TVA de
l'inscription qui couvre le dernier jour assujetti, date d'établissement, mention
« provisoire » tant que la période n'est pas terminée, compte des avertissements
et, s'il y en a un bloquant, la mention d'un décompte à corriger avant le dépôt ;
un chiffre d'acquisition qui porte plusieurs lignes (plusieurs taux, ou plusieurs
catégories) y porte, après ses lignes, la ligne unique que le portail reçoit, au
taux le plus élevé, avec la mention « taux différents réunis » quand les taux
diffèrent), puis, après les chiffres et s'ils ne sont pas vides, les
**corrections de l'impôt préalable** (`corrections`, regroupées par chiffre : date,
numéro d'écriture, code, motif et montant) et la **part non déductible**
(`nonDeductible`, information : base, TVA attendue, parts déductible et non
déductible attendues, impôt préalable déduit ; « taux inconnu » au lieu des trois
attendus quand `rate` est `null`) (*depuis la v0.27.0*), **dans la langue de la
comptabilité** de la société ; en **CSV**, les lignes du grand livre comptées,
chiffre par chiffre. `format` vaut `pdf` ou `csv` en minuscules, sinon `400
VALIDATION_ERROR` qui nomme `format` ; il se contrôle **avant** `year`, puis
viennent exactement les refus de la route du formulaire, dans le même ordre.
L'export n'est jamais refusé pour un avertissement, même bloquant. Le fichier se
nomme `kesh-<type>-<société>-<début>_<fin>[-<provisoire>].pdf|csv` : type
traduit (`decompte-tva`, `mwst-abrechnung`, `rendiconto-iva`, `vat-settlement`),
bornes **calendaires** de la période, suffixe traduit (`provisoire`…) si elle n'est
pas terminée ; `Content-Disposition` porte la langue (`filename*=UTF-8'fr-CH'…`).
Le CSV (UTF-8 avec BOM, `;`, fins de ligne CRLF, en-têtes français) a pour
colonnes `Chiffre;Taux;Partie;Montant;Date;Écriture;Journal;Compte;Intitulé;Code
TVA;Rôle;Groupe;Débit;Crédit;Base déclarée;Libellé;Avertissement;ID ligne;ID
écriture;Activité` (⚠️ *depuis la v0.32.0*, la vingtième colonne
`Activité`, **ajoutée en dernière position** : un lecteur qui lit les colonnes par
rang ne change pas) : **un enregistrement par contribution** d'une ligne à un chiffre (une
ligne qui contribue au 200 et à un chiffre de vente en donne deux ; `Partie` vaut
`base` ou `tax`, `Taux` porte le taux de la ligne par taux, ou le taux net de
l'activité d'une contribution d'activité — vide sans taux net —, et il est vide pour
les autres chiffres), dans l'ordre du
formulaire, puis un enregistrement par ligne **sans contribution** (`Chiffre` à
`Montant` vides). Les montants sont **exacts** (deux à quatre décimales, sans
arrondi), si bien que la somme des `Montant` par chiffre, taux et partie redonne
le formulaire (le CSV ne porte pas la catégorie : deux catégories au même taux
et au même chiffre s'y additionnent, là où le PDF les imprime sur deux lignes) ; aucune ligne de total. `Avertissement` porte, sur chaque
enregistrement d'une ligne, les codes des avertissements qui la nomment, séparés
par `, `. Chaque export réussi écrit une entrée `report.exported` au journal
d'audit (mêmes clés que la consultation, plus `format`) ; aucun refus n'en écrit.

*Depuis la v0.32.0*, une période d'une année en **méthode simple**
(TDFN) s'exporte à sa forme : le **PDF** porte le titre de la méthode (« Décompte
TVA — méthode des taux de la dette fiscale nette »), les en-têtes « Taux net » et
« Chiffre d'affaires TVA comprise », une ligne par élément de
`suppliesPerActivity` au chiffre **323** (activité, taux net, chiffre d'affaires TVA
comprise, impôt ; « — » pour un taux net manquant et son impôt), le total 399, le
chiffre 415 sous son libellé du formulaire TDFN (« Corrections en cas de prise en
charge dans le cadre de la procédure de déclaration (art. 38) ») et le total 479
sous « Total du crédit d'impôt » (jamais « impôt préalable »). Au **CSV**,
`Activité` porte le numéro de l'activité (`activityNumber`) d'une contribution
d'activité (celle qui porte `activityId`), vide pour toute autre contribution, pour
une activité absente de `suppliesPerActivity` et pour un enregistrement sans
contribution — si bien qu'**en méthode effective, la colonne existe et reste vide
partout** (l'en-tête a vingt colonnes dans les deux méthodes) ; le `Chiffre` d'un enregistrement d'activité est **323**, la ligne
« Prestations » du formulaire TDFN de l'AFC, dont l'activité donne le détail. Les
enregistrements d'un même chiffre se rangent par activité (dans l'ordre de
`suppliesPerActivity`), puis par taux décroissant ; la somme des `Montant` par
chiffre, activité et partie redonne la base de chaque ligne par activité. L'ordre
d'un formulaire en méthode effective ne change pas. Les taux du PDF s'écrivent dans
la forme de la langue (« 8,1 % » en français, « 8.1 % » ailleurs), le CSV garde le
point.

**Fichier XML pour le portail de l'AFC** (*depuis la v0.27.0*).
`GET /vat-periods/{year}/{period}/xml` télécharge le décompte de la période au
format **eCH-0217 2.0.0** que le portail de l'AFC importe, rempli depuis le
formulaire de la période (aucun chiffre recalculé). ⚠️ *Depuis la
v0.32.0*, une période en TDFN donne la méthode simple `simpleTaxRateMethod` :
un `suppliesPerTaxRate` par ligne de `suppliesPerActivity` (`activityID` : le numéro
de l'activité, `taxRate` : le taux net, `turnover` : la base TVA comprise ; 100
activités au plus, au-delà `422 VAT_XML_REJECTED`), `acquisitionTax` comme en
méthode effective, `inputTaxCorrections` le chiffre 415 (positif quand il augmente
le montant dû) ; ni `opted` (205), ni 399, ni 479 ; une période antérieure au
1er janvier 2025 est refusée (`422`, `SIMPLE_METHOD_BEFORE_2025` : la norme ne sert
la méthode simple qu'à partir de 2025).
Paramètres, facultatifs : `submissionType` — `1` (premier dépôt, défaut) ou `2`
(décompte **rectificatif** : la période entière, qui remplace le dépôt précédent ;
Kesh ne contrôle pas qu'un premier dépôt a eu lieu) ; `3` (concordance annuelle,
un **delta** contre les décomptes déposés) est refusé par cette route, car un delta
ne se tire pas du grand livre d'une période : `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`,
`details: { submissionType: 3, reason: "needs_filed_returns", annualReconciliation }` —
`annualReconciliation` (*depuis la v0.27.0*, présent quand l'année du
chemin se lit) donne la route de la concordance annuelle, qui produit le type 3
(§ « La concordance annuelle ») ; toute autre valeur → `400
VALIDATION_ERROR` qui nomme `submissionType`. `rounding` — `cent` ou `fiveCents`
(arrondi de 500/510 aux 5 centimes en faveur de l'assujetti) ; absent, l'arrondi
réglé pour l'année ; autre valeur → `400` qui nomme `rounding`.
`acknowledgeLinesNotCounted` (*depuis la v0.32.0*) — `true` confirme que le
fichier laisse de côté les lignes que Kesh ne compte pas ; `false` ou absent, non ; autre
valeur → `400` qui nomme le paramètre. **Ordre des
contrôles** : forme des paramètres (`400`, un paramètre répété compris), type 3 (`409`), puis exactement les
refus de la route du formulaire (`400` sur `year`, `409 VAT_FORM_UNAVAILABLE`, `404
VAT_PERIOD_NOT_FOUND`), puis un formulaire qui porte un avertissement **bloquant**
→ `409 VAT_XML_FORM_NOT_FILEABLE`, `details: { warnings: [{ code, title, lineId,
count }] }` (une entrée par code ; `lineId` est la première ligne nommée, `null` si
aucune) ; puis, ⚠️ *depuis la v0.32.0*, des lignes à confirmer
(`confirmationRequired: true`) sans `acknowledgeLinesNotCounted=true` → `409
VAT_RETURN_LINES_NOT_COUNTED`, mêmes `details` qu'au dépôt ; avec la confirmation, le
fichier est produit sans elles et `report.exported` porte `lines_not_counted_acknowledged`,
`turnover_too_low`, `turnover_not_reduced` et `lines_not_counted` ; puis les refus du fichier, **tous réunis** → `422 VAT_XML_REJECTED`,
`details: { errors: [{ code, message, params }], warnings: [...] }`. Les refus de
Kesh (`KESH_AMOUNT_NOT_IN_CENTS` : un chiffre porte des fractions de centime, jamais
arrondi — `params.box` (le numéro du chiffre, `"none"` pour une ligne par taux),
`params.element` (l'élément de la norme), `params.rate` (le taux de la ligne, `"none"`
pour un chiffre), `params.value` ; `KESH_RATE_NOT_IN_HUNDREDTHS` ;
`KESH_UID_FORMAT`) précèdent ceux du contrôle de l'AFC (`FORM`, `TVA-0005`,
`TVA-0006`, `TVA-0007` — taux non publié —, `UID_CHECK_DIGIT`, `ACTIVITY_ID`,
`SIMPLE_METHOD_BEFORE_2025`, `DUPLICATE_RATE`, `CALCULATION_OVERFLOW`) : si Kesh
refuse, le contrôle de l'AFC n'est pas joué, et ses refus ne paraissent qu'une fois
les refus de Kesh corrigés. Les messages sont traduits dans la langue de l'installation. **Succès** :
`200`, corps = le fichier (UTF-8 sans BOM), `Content-Type: application/xml;
charset=utf-8`, nommé `kesh-<type>-<société>-<début>_<fin>[-<provisoire>][-<rectificatif>].xml`
aux bornes **assujetties** de la période (celles que le fichier déclare ; une
inscription commencée en cours de période donne un début au jour de l'inscription,
que le portail signale par `TVA-0003`), suffixes traduits. Le compte rendu voyage
dans l'en-tête **`Kesh-Vat-Xml-Report`** : un objet JSON **encodé en pourcent**
(UTF-8 ; à décoder par `decodeURIComponent`), `{ submissionType, rounding,
payableTax, ledgerPayable, warnings: [{ code, message, params }], notices: [...],
formWarnings: { <code>: <nombre> } }` — `payableTax` le 500 (positif) ou 510
(négatif) du fichier, `ledgerPayable` l'impôt du grand livre au même arrondi,
montants en chaînes à deux décimales ; `warnings` porte ceux du contrôle de l'AFC
(`TVA-0003`, `PORTAL_383_MIXED_RATES` : les acquisitions de taux différents sont
réunies en une seule ligne, au taux le plus élevé, comme au PDF) puis ceux de Kesh
(`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`, `VAT_XML_PERIOD_PROVISIONAL`) ; `notices`
porte **toujours** `PORTAL_500_510_FALSE_DIFFERENCE` ; `formWarnings` décompte les
avertissements non bloquants du formulaire. L'en-tête est borné à 3 072 octets :
au-delà, les `message` des avertissements sont omis (le code reste) — la borne
vaut pour le pire cas des quatre langues, que les tests mesurent, non pour un
compte rendu quelconque. **Le 500 du
fichier n'est pas celui du grand livre** : l'AFC recalcule l'impôt sur les bases
(base × taux), si bien que Kesh écrit le 500 ainsi calculé ; s'il diffère de
l'impôt passé au grand livre (une ligne de TVA d'un centime au-dessus de base ×
taux), le compte rendu l'avertit (`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`, `params:
{ ledger, xml, difference }`, `difference = xml − ledger`), sans refuser le
fichier ; l'écart se lit à la concordance. **Le portail de l'AFC affiche à
l'import un avertissement d'écart sur 500 ou 510 qui est connu et faux** : le
montant du fichier est la somme des chiffres, calculée selon la norme. L'import
des types 2 et 3 par le portail n'est confirmé par aucune page de l'AFC. Chaque
téléchargement réussi écrit une entrée `report.exported` au journal d'audit
(`report_type` `vat-form`, `format` `xml`, `year`, `period`, `period_start`,
`period_end` — bornes calendaires —, `submission_type`, `rounding`,
`payable_tax`) ; aucun refus n'en écrit. Tous rôles, clés d'API comprises ;
aucun outil MCP.

**Concordance** ([#392](https://github.com/guycorbaz/kesh/issues/392), *depuis la v0.27.0*). `GET /vat-periods/{year}/{period}/concordance` met en regard
l'impôt du formulaire de la période et le **mouvement complet** des comptes de TVA
due et d'impôt préalable, et liste chaque ligne d'écriture qui explique la
différence. Paramètres et refus : ceux du formulaire, dans le même ordre et avec
les mêmes corps (`400 VALIDATION_ERROR` pour `year`, `409 VAT_FORM_UNAVAILABLE` et
ses `reason`, `404 VAT_PERIOD_NOT_FOUND`) ; aucun refus n'écrit au journal d'audit.
La concordance lit tout le mouvement des comptes de rôle `VatPayable` et
`VatRecoverable`, et les lignes codées d'un code suisse posées sur tout autre
compte ; les comptes différés (mode reçu) et de TVA étrangère n'entrent pas dans
ses totaux ; pour eux, elle ne lit aucun document (seul le bloc `deferredAccounts` ci-après lit les factures, avoirs, règlements et factures fournisseur, pour rattacher chaque écriture d'un compte différé à sa pièce et en connaître l'état). *(Ajout, depuis la v0.32.0)* : le bloc **`deferredAccounts`**,
présent seulement quand l'année est en contre-prestations reçues ou qu'un compte de rôle `VatPayableDeferred` ou
`VatRecoverableDeferred` a un solde non nul à la fin de la période (sinon la réponse est inchangée), rapproche le solde
des comptes différés des pièces ouvertes : `{ asOf, status, accounts: [{ accountId, number, name, balance,
openPieces, difference }], discrepancies: [{ kind, accountId, amount, entryId?, entryNumber?, fiscalYearName?, lineId?, pieces?: [{ kind, id,
label? }] }] }` — `entryNumber` et `fiscalYearName` : le numéro de l'écriture `entryId` et le nom de son exercice (le
numéro repart à 1 à chaque exercice) ; `pieces[].label` : le numéro de la pièce, absent si elle n'en a pas (*ajouts
additifs de la même release*) ; `status`
propre au bloc (`balanced`, `discrepancies`) ; `openPieces` : somme des restes positifs des pièces (ou groupes de
pièces qui partagent un règlement) ouvertes à `asOf` ; `kind` (liste fermée) : `unattributed_line` (ligne d'une
écriture d'aucune pièce ni transition), `closed_piece_remaining` (pièce soldée dont le reste n'est pas nul),
`negative_remaining` (reste de sens contraire, la partie négative), `reversed_after_date` (écriture contre-passée
après `asOf`), *(ajout de la même release)* `remaining_after_transition` (reste positif d'une pièce ouverte dans une
année au convenu dont la transition reçu → convenu est passée, ou n'est pas due — année précédente déjà au convenu ou
non réglée : TVA portée au différé après la transition, ou restée au différé parce que celle d'une année antérieure
n'a jamais été passée ; le décompte ne la compte pas avant le règlement de la pièce, et ce reste n'entre pas dans `openPieces`) ; `amount` signé comme le solde du compte. **Invariant** : `difference = balance − openPieces = Σ
amount` des écarts du compte. Le rapprochement est structurel : il ne recalcule pas la TVA attendue d'une pièce depuis
son reste dû. La concordance annuelle ne porte pas ce bloc (celle de la dernière période de l'année le porte). Elle lit la période **calendaire**
entière, jours non inscrits compris. Réponse : `{ period, method, status, form: { taxDue,
inputTax }, computedTotals?, ledger: { taxDue, inputTax, accounts: [{ side, accountId,
accountNumber, accountName, debit, credit }] }, difference: { taxDue, inputTax },
discrepancies: [{ kind, reason?, formWarning?, lineId, entryId, entryNumber,
entryDate, journal, description, accountId, accountNumber, accountName,
accountRole, vatCodeId?, vatCode?, vatJurisdiction?, vatRole?, vatGroup?, debit,
credit, effectTaxDue, effectInputTax, expected?, found?, settledVatReturn? }],
designatedAccountMismatches: [{ side, designatedAccountId, roleAccountId }],
settlementEntries: [{ entryId, entryNumber, entryDate, state, settledVatReturn,
effectTaxDue, effectInputTax }] }`
(montants en chaînes décimales, CHF ; les champs marqués `?` sont absents quand ils
ne s'appliquent pas, `accountRole` vaut `null` pour un compte sans rôle). `period`
est celle du formulaire. `form` porte les totaux du formulaire (`taxDue`, l'impôt
dû ; `inputTax`, l'impôt préalable), `ledger` ceux du grand livre
(⚠️ *depuis la v0.32.0* : `method`, la méthode du formulaire, en plus,
**dans les deux méthodes** (`"effective"` ou `"net_tax_rate"`) ;
**en TDFN**, `form` porte ce que le formulaire attend des comptes de TVA — **rien**,
`{ taxDue: "0", inputTax: "0" }` : l'impôt TDFN se calcule au décompte et n'est passé
à aucun compte de TVA avant l'écriture de décompte —, et `computedTotals: { taxDue,
inputTax }` donne, pour information, les totaux calculés du formulaire (chiffre 399 et
chiffre 479 = −415) ; `computedTotals` est omis en méthode effective. En TDFN, toute
ligne d'un compte de TVA due ou d'impôt préalable de la période est donc un écart
— `UNCODED_LINE_ON_VAT_ACCOUNT` sans code, `CODED_LINE_NOT_COUNTED` avec
`formWarning: "VAT_FORM_LINE_NOT_SERVED_BY_METHOD"` pour une ligne de TVA codée —,
les ventes d'activité, les acquisitions et le 415 n'en donnent aucun, ni aucun écart
base × taux) ; `ledger` ceux du grand livre (`taxDue` : la
somme crédit − débit des lignes sur un compte `VatPayable` ; `inputTax` : la somme
débit − crédit des lignes sur un compte `VatRecoverable`), et `ledger.accounts`
une entrée par compte de rôle `VatPayable` (`side` `taxDue`) ou `VatRecoverable`
(`side` `inputTax`) ayant au moins une ligne dans la période, avec les sommes de
ses débits et de ses crédits (ordre : côté, numéro de compte). **Invariant** :
`difference = ledger − form`, et, côté par côté, `difference` est **exactement**
la somme des effets (`effectTaxDue`, `effectInputTax`) des écarts listés ; un
invariant rompu est une erreur `500`, jamais un écart. Les écarts sont dans
l'ordre des écritures (date, numéro, écriture, rang de la ligne) ; une ligne peut
en porter deux (un écart de mouvement, puis un écart de base × taux). `kind`
(liste fermée) : `UNCODED_LINE_ON_VAT_ACCOUNT` (ligne sans code sur un compte de
TVA ; effet : son mouvement entier), `CODED_LINE_NOT_COUNTED` (ligne codée sur un
compte de TVA que le formulaire ne compte pas en impôt ; effet : son mouvement
entier ; `reason`, liste fermée : `foreign_code` — code d'une autre juridiction,
`deferred_role` — rôle `base_deferred` ou `tax_deferred`, `base_role` — rôle `base`
sur un compte de TVA, `form_warning` — ligne nommée par un avertissement du
formulaire qui la laisse hors du compte, bloquant ou à confirmer au dépôt, dont le code
est dans `formWarning`), `TAX_LINE_OFF_VAT_ACCOUNT`
(ligne comptée en impôt au formulaire, sur un compte qui n'est ni `VatPayable` ni
`VatRecoverable` — rôle retiré ou changé après coup ; effet : l'opposé de son
effet au formulaire), `TAX_LINE_ON_OTHER_SIDE` (ligne comptée en impôt sur le
compte de TVA de l'autre côté — TVA d'achat sur la TVA due, ou l'inverse ; effet
sur les deux côtés), `TAX_AMOUNT_DEVIATION` (la TVA d'un groupe s'écarte de base ×
taux au-delà d'un centime par ligne de base, la comparaison de la saisie ; `expected`
et `found` ; aucun effet), `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` (*depuis la v0.27.0* : ligne sans code d'une écriture de décompte datée **hors de la période
de son décompte** ; effet : son mouvement entier ; `settledVatReturn` nomme le
décompte qu'elle porte : `{ vatReturnId, year, period, periodicity, kind, revision,
periodStart, periodEnd }`, `revision` étant le numéro de version du décompte et
`period` `0` pour une concordance annuelle — champ absent pour tout autre genre).
⚠️ Liste fermée qui gagne une valeur : un client qui rejette une valeur inconnue doit
l'accepter. **L'écriture de décompte** (*depuis la v0.27.0*, § «
Comptabiliser un décompte ») : ses lignes sans code sur les comptes de TVA
**n'entrent pas** dans la comparaison — ni dans `ledger`, ni dans
`ledger.accounts`, ni dans les écarts — quand elle est datée dans la période de son
décompte, bornes incluses (celle d'une concordance annuelle, datée du 31 décembre,
est donc écartée de la concordance de la dernière période de l'année), et toujours
quand elle a été **annulée**, avec sa contre-passation. Rien n'est retranché en
silence : `settlementEntries` nomme chaque écriture écartée, une entrée par écriture
dans l'ordre des écritures, avec son `state` (liste fermée : `live` — l'écriture de
décompte en vigueur, de toute version et de tout statut du décompte, `cancelled` —
une comptabilisation annulée, `reversal` — sa contre-passation), le décompte qu'elle
porte (`settledVatReturn`) et la somme des mouvements de ses lignes écartées
(`effectTaxDue`, `effectInputTax`, mêmes signes que `ledger`) ; tableau vide sans
écriture de décompte. L'invariant reste celui ci-dessus. Une ligne **codée** d'une
écriture de décompte suit les règles ordinaires. `status` (liste fermée) : `balanced` (aucun écart),
`amount_deviations_only` (seulement des `TAX_AMOUNT_DEVIATION`), `discrepancies`
(au moins un écart d'un autre genre). `designatedAccountMismatches` signale, sans
effet sur le statut ni les montants, un compte désigné pour la TVA due ou l'impôt
préalable (réglages de facturation) qui n'est pas le compte actif du rôle
(`roleAccountId` `null` si aucun compte ne porte le rôle) ; identifiants seulement.
**Limite** : la part déductible d'un code d'achat est celle du code au jour de la
lecture ; la modifier fait apparaître des écarts base × taux sur les écritures
passées, sans changer aucun chiffre du formulaire. Tant que les factures et les
avoirs ne sont pas codés, leur TVA paraît en `UNCODED_LINE_ON_VAT_ACCOUNT` (elle
n'entre pas au formulaire avant d'être recodée), comme la TVA reportée par
l'écriture d'ouverture. Chaque consultation écrit une entrée `report.generated` au
journal d'audit (`report_type` `vat-concordance`, `year`, `period`, `period_start`
et `period_end` : les bornes calendaires). Aucun outil MCP n'expose la concordance.

**Exemples** (une clé en lecture suffit ; deuxième trimestre 2025) :

```sh
# Les périodes de l'année
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     https://kesh.example.ch/api/v1/vat-periods/2025
# Le formulaire d'une période
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     https://kesh.example.ch/api/v1/vat-periods/2025/2/form
# Son export PDF (ou CSV : format=csv)
curl -OJ -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     "https://kesh.example.ch/api/v1/vat-periods/2025/2/form/export?format=pdf"
# La concordance avec les comptes de TVA
curl -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     https://kesh.example.ch/api/v1/vat-periods/2025/2/concordance
# Le fichier XML pour le portail de l'AFC, avec son compte rendu (en-tête Kesh-Vat-Xml-Report)
curl -OJ -D - -H "Authorization: Bearer kesh_pat_VOTRE_CLE" \
     "https://kesh.example.ch/api/v1/vat-periods/2025/2/xml?submissionType=1"
```

⚠️ **Changement de contrat — l'ancien rapport de TVA par taux est retiré** *(depuis la v0.27.0)*. `GET /reports/vat` et `GET /reports/vat/export` n'existent
plus, sans période de transition ni `/api/v2` : la route absente rend `404`, ou, là où
Kesh sert l'application (l'image publiée), **la page de l'application en `200`
`text/html`** — un client doit lire le corps (et son `Content-Type`), non le seul code
d'état. L'ancien rapport calculait la TVA due depuis les factures validées ; il ne se
reproduisait pas depuis le grand livre
([#390](https://github.com/guycorbaz/kesh/issues/390)) et perdait les avoirs d'une
période déjà passée ([#391](https://github.com/guycorbaz/kesh/issues/391)). Le décompte
qui le remplace lit les **lignes codées du grand livre**, non les factures. Correspondance
des usages : la TVA due par taux → `suppliesPerRate` de `…/form` ; la TVA récupérable →
les chiffres 400 et 405 de `figures`, et `totals.inputTax` ; le solde → les chiffres 500
et 510, et `totals.payable` ; l'export PDF ou CSV → `…/form/export?format=pdf|csv` ; le
fichier à importer au portail de l'AFC → `GET /vat-periods/{year}/{period}/xml`. La
période n'est plus un intervalle libre dans un exercice, mais une période de TVA de
l'année réglée (`GET /vat-periods/{year}`).

### Les sessions « rester connecté » — `POST /auth/login`, `PUT /admin/session-settings`

Le corps de `POST /api/v1/auth/login` accepte un booléen facultatif `rememberDevice` (absent = `false`). Quand l'Administrateur n'a pas coupé la fonction, la session obtenue est **marquée** : son échéance est **absolue** (connexion plus la durée D réglée, 1 à 30 jours, 30 par défaut), jamais prolongée par l'activité ; le renouvellement la recopie, le battement `POST /auth/activity` répond `200` sans rien écrire. Fonction coupée : la demande est ignorée sans erreur. Les réponses de `login`, `refresh` et `GET /auth/me` portent `rememberDevice` (booléen, toujours présent) ; celles de `PUT /auth/password` (toujours `false` : le changement de mot de passe ouvre une session ordinaire) et de l'assistant `/setup/admin` le portent aussi. Pour une session marquée, `idleExpiresIn` court jusqu'à l'échéance absolue (de l'ordre de 2,6 millions de secondes pour 30 jours), alors que `idleTimeoutMinutes` reste la durée d'inactivité N des sessions ordinaires. Une connexion marquée écrit `auth.remember_device_login` au plus une fois par utilisateur et par heure (deux connexions simultanées du même utilisateur peuvent en écrire deux : détails au manuel d'administration, chapitre Sécurité). Un client hors navigateur qui passe `rememberDevice` obtient la même session. Les clés d'API ne sont pas concernées.

`GET` et `PUT /api/v1/admin/session-settings` (Administrateur en session seulement) portent en plus `rememberDeviceEnabled`, `rememberDeviceDays` et leurs bornes `rememberDaysMin` / `rememberDaysMax` ; au `PUT`, les deux champs d'entrée sont facultatifs (absents = inchangés). Une durée hors bornes rend `400`. Passer `rememberDeviceEnabled` de `true` à `false` **ferme** les sessions marquées vivantes : aucune ne se renouvelle plus, mais un jeton d'accès déjà émis reste valable jusqu'à son expiration (`KESH_JWT_EXPIRY_MINUTES`, 15 minutes par défaut), donc la coupure ne vaut qu'au prochain renouvellement (trace `admin.remember_device_disabled`, avec leur nombre) ; changer D seule ne ferme rien. `GET /health` expose `rememberDeviceEnabled`. Une connexion marquée écrit `auth.remember_device_login`, au plus une fois par utilisateur et par heure.

**Le jeton de renouvellement ne voyage que par le cookie** `kesh_refresh_token` (`HttpOnly`, `Path=/api/v1/auth`, en-tête `Set-Cookie`) : les réponses de `POST /auth/login`, `POST /auth/refresh`, `PUT /auth/password` et `POST /setup/admin` ne le portent pas dans leur corps (⚠️ champ `refreshToken` retiré dans la v0.29.0). Un client hors navigateur le lit dans cet en-tête et le renvoie par `Cookie:` ; `POST /auth/refresh` et `POST /auth/logout` acceptent encore le jeton dans le corps (`refreshToken`), lu après le cookie.

**La connexion et la déconnexion** — `POST /auth/login` rend `401 INVALID_CREDENTIALS` quand les identifiants sont faux ou le compte désactivé. `POST /auth/logout` rend `204`, sans exiger de jeton d'accès, et ne ferme que la session présentée ; avec un jeton de renouvellement **déjà renouvelé**, elle ferme **toutes les sessions du compte**. Après un `500` ou un `503` sur l'une de ces deux routes, le client refait la demande : c'est sans danger. En principe rien n'a changé ; un `500` peut toutefois suivre une opération faite, si la réponse de la base se perd.

**Le renouvellement refusé** — `POST /auth/refresh` rend `401 INVALID_REFRESH_TOKEN` quand le jeton est absent, inconnu, échu ou déjà renouvelé, que sa session est fermée, ou que le compte est désactivé ou supprimé : le client se reconnecte. Après un `500` ou un `503` sur cette route, le client refait la demande **aussitôt** ; si elle est alors refusée (`401`), il se reconnecte. En principe rien n'a changé ; un `500` peut toutefois suivre un renouvellement fait, si la réponse de la base se perd. Le jeton est alors déjà renouvelé : présenté de nouveau plus de 30 secondes après ce renouvellement, il ferme toutes les sessions du compte. Le client compte ce délai depuis l'envoi de sa première demande ; une fois passé, ou si le nouvel essai échoue encore, il se reconnecte sans refaire la demande.

### Les décomptes déposés — `/api/v1/vat-returns`

*(depuis la v0.27.0.)* Un décompte de TVA se **fige** dans un brouillon,
se télécharge en XML depuis ce qui a été figé, puis s'enregistre comme **déposé** ;
un dépôt ne se réécrit ni ne se supprime jamais (art. 70 LTVA). Lectures : tous les
rôles, clés d'API `read` comprises ; écritures (`POST`, `DELETE`) : Comptable et
Administrateur, clés `read-write` du même rang (une clé `read` reçoit `403
API_KEY_READ_ONLY`). La société est celle de la session ; un décompte d'une autre
société rend `404 VAT_RETURN_NOT_FOUND`, `details { vatReturnId }`, comme un
identifiant inconnu. Aucun outil MCP.

| Route | Rôle | Effet |
|---|---|---|
| `GET /vat-returns?year=` | tous | `{ year, periodicity, periods, returns }` |
| `GET /vat-returns/{id}` | tous | le décompte |
| `GET /vat-returns/{id}/lines` | tous | les lignes de l'instantané |
| `GET /vat-returns/{id}/xml` | tous | le XML de l'instantané, trace `report.exported` |
| `POST /vat-returns` | Comptable, Administrateur | crée le brouillon d'une période, `201` |
| `POST /vat-returns/{id}/file` | Comptable, Administrateur | « J'ai déposé ce décompte », `200` |
| `DELETE /vat-returns/{id}` | Comptable, Administrateur | supprime un brouillon, `204` |
| `GET /vat-returns/{id}/settlement` | tous, clés `read` comprises | la proposition de l'écriture de décompte, ou l'écriture passée ; aucune trace (*depuis la v0.27.0*, § « Comptabiliser un décompte ») |
| `POST /vat-returns/{id}/settlement` | Comptable, Administrateur (clés `read-write` du même rang) | comptabilise le décompte, `200` (*depuis la v0.27.0*) |
| `DELETE /vat-returns/{id}/settlement` | Comptable, Administrateur (clés `read-write` du même rang) | annule la comptabilisation, `200` (*depuis la v0.27.0*) |
| `PUT /vat-returns/{id}/payment` | Comptable, Administrateur (clés `read-write` du même rang) | enregistre la référence RF et le montant à payer, `200` (*depuis la v0.27.0*, § « Référence de paiement et montant ») |
| `GET /vat-returns/{id}/payment/proposal` | Comptable, Administrateur, clés `read` admises | les propose d'après le PDF du portail ; aucune écriture, aucune trace (*depuis la v0.27.0*) |

**La liste d'une année** (`GET /vat-returns?year=`, `year` obligatoire, `400
VALIDATION_ERROR` sinon) : `periodicity` (`monthly`, `quarterly`, `half_yearly`,
`yearly` ; `null` pour une année non réglée) ; `periods` : les périodes de `GET
/vat-periods/{year}` (mêmes champs), chacune avec `filing: { status, currentReturnId,
revision, filedAt, draftId }` — `status` vaut `filed` ou `reopened` d'après la version
la plus haute non remplacée, `draft` si seul un brouillon existe, `none` sinon ;
`draftId` dès qu'un brouillon existe. Une année non réglée rend `periods: []` (pas de
`409`). `returns` : tous les décomptes de l'année, forme courte `{ id, period, kind,
revision, status, computedAmountDue, amountDue, filedAt, createdAt, version }`, triés
par période puis révision. Lecture sans trace.

**Le décompte** (`GET /vat-returns/{id}`) : `id, year, period, periodStart, periodEnd`
(bornes calendaires), `kind` (`initial`, `correction`, `annual`), `revision` (numéro
de version du décompte de la période), `status` (`draft`, `filed`, `reopened`,
`superseded`), `method, periodicity, consideration, roundPayableTo5ct`, puis
`figures`, `suppliesPerRate`, `acquisitions` et `totals` **à la forme de `GET
/vat-periods/{year}/{period}/form`** — ⚠️ *depuis la v0.32.0*, et `suppliesPerActivity` (même forme) pour un décompte de méthode simple
(présente, éventuellement `[]`, omise en méthode effective) —, `linesNotCounted` (⚠️ *depuis la
v0.32.0* : les lignes que Kesh ne compte pas et qui se confirment au dépôt, forme des avertissements
du formulaire ; omise s'il n'y en a pas), `linesNotCountedTotals` (`{ turnoverTooLow,
turnoverNotReduced }`, les sommes des `turnoverGap` positifs et négatifs, sans signe et
sans compensation ; omise si aucune de ces lignes n'est une vente), `computedAmountDue` (le solde calculé par Kesh :
`totals.payableRounded` de l'instantané, positif pour le 500, négatif pour le 510),
`amountDue` (le montant confirmé par `PUT …/payment`, `null` avant ; positif dû,
négatif remboursé), `xmlSha256`, `rfReference` (la référence RF confirmée, normalisée,
`null` avant ou sans référence),
`filedAt`, `filedBy`, `filedByLabel` (le nom de l'utilisateur, `null` s'il a
disparu), `supersedesId`, `settlementEntryId` (l'écriture de décompte encore passée,
*depuis la v0.27.0*, § « Comptabiliser un décompte »), `settlementPending`
(*depuis la v0.27.0* : `true` si cette version attend sa comptabilisation
et peut la recevoir — déposée, méthode effective, sans écriture de décompte en vigueur —,
la même règle que `vatReturn.settlementPending` d'une candidate de paiement), `paymentEntryId`
(l'écriture de paiement rapprochée, *depuis la v0.27.0* ; `null` tant
qu'aucun paiement n'est rapproché), `paymentDueDate`, `paymentStatus` et `interestFrom`
(l'échéance et le statut du paiement, *depuis la v0.27.0*, § « Échéance
et statut du paiement » ; `null` pour un brouillon), `reopenedAt`, `reopenedBy`,
`reopenedByLabel`, `reopenReason`, `version` (verrou optimiste), `createdAt`,
`createdBy`, `updatedAt`. Montants en chaînes. **Les lignes** (`…/lines`) : une par
(ligne d'écriture comptée, chiffre, taux), `{ journalEntryId, journalEntryLineId,
entryNumber, entryDate, accountId, accountNumber, vatCodeId, vatCode, rateCategory,
vatRole, lineAmount, formBox, rate, amount, baseAmount }` ; une ligne comptée sans
contribution donne une ligne `formBox: null`, montants nuls. Lectures sans trace.

**Créer le brouillon** (`POST /vat-returns`, corps `{ year, period, kind?,
roundPayableTo5ct? }`). Refus, **dans cet ordre** : forme du corps → `400
VALIDATION_ERROR` (`kind` autre qu'`initial` : un rectificatif se crée depuis la
version rouverte ; `period` hors de 1 à 12) ; puis exactement les refus du formulaire
(`409 VAT_FORM_UNAVAILABLE`, dont `method_not_served` pour une année en taux
forfaitaires — ⚠️ *depuis la v0.32.0*, plus pour une année en TDFN ;
`404 VAT_PERIOD_NOT_FOUND`) ; période non
terminée → `409 VAT_RETURN_PERIOD_NOT_ENDED`, `details { year, period, till }` (la
période se dépose dès le lendemain de son dernier jour inscrit) ; une version déjà
déposée de la période → `409 VAT_RETURN_ALREADY_FILED`, `details { existingId, status,
revision }` ; un brouillon existant → `409 VAT_RETURN_DRAFT_EXISTS`, `details {
existingId }` (pour reprendre les chiffres du grand livre, supprimez-le et recréez-le) ;
un formulaire non déposable → `409 VAT_XML_FORM_NOT_FILEABLE`, un fichier que l'AFC
refuserait → `422 VAT_XML_REJECTED` (mêmes corps que `…/xml` d'une période). Réponse
`201`, le décompte, en-tête `Location`. Le brouillon **fige** le formulaire, ses lignes
comptées et l'en-tête du XML (numéro TVA de l'inscription qui couvre le dernier jour
inscrit, nom de la société, instant de la création à la seconde, version de Kesh,
texte du 280). `roundPayableTo5ct` (défaut : le réglage de l'année) fixe l'arrondi du
solde du brouillon et de son fichier. Trace `vat_return.created`.

**Le XML de l'instantané** (`GET /vat-returns/{id}/xml`) : tiré de ce qui a été figé,
**jamais du grand livre courant** — deux téléchargements, avant ou après le dépôt,
rendent les mêmes octets. `typeOfSubmission` `1` pour `initial`, `2` pour
`correction` (nom de fichier suffixé « rectificatif ») ; `businessReferenceId`
`kesh-<du>_<au>-<type>-<id>`. Même réponse que le XML d'une période (type, nom du
fichier, remarque `PORTAL_500_510_FALSE_DIFFERENCE`), le compte rendu
`Kesh-Vat-Xml-Report` augmenté de `vatReturnId`, `status` et `matchesFiledSha256`
(vrai si le SHA-256 du fichier égale celui du dépôt, faux sinon, `null` pour un
brouillon : après une mise à jour de Kesh qui change l'écriture du fichier, les
octets régénérés peuvent différer de ceux déposés ; la pièce `xml_sent` jointe au
dépôt reste la preuve). Chaque téléchargement réussi écrit `report.exported`
(`report_type` `vat-return`, `format` `xml`, `vat_return_id`, `year`, `period`,
`kind`, `revision`, `status`, `submission_type`) ; aucun refus n'en écrit.

**Déposer** (`POST /vat-returns/{id}/file`, corps `{ version, acknowledgeStale?,
acknowledgeLinesNotCounted? }`).
Refus, dans cet ordre : identifiant inconnu → `404 VAT_RETURN_NOT_FOUND` ; décompte qui
n'est plus un brouillon → `409 VAT_RETURN_ALREADY_FILED` (`existingId` = l'id visé) ;
`version` périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ; une autre version déposée de la
période → `409 VAT_RETURN_ALREADY_FILED` ; période non terminée → `409
VAT_RETURN_PERIOD_NOT_ENDED` ; **brouillon périmé** → `409 VAT_RETURN_STALE`. Kesh
recalcule la période et la compare au brouillon : `details { figures: [{ box, snapshot,
ledger }], rates: [{ list, box, category, rate, snapshotBase, ledgerBase, snapshotTax,
ledgerTax }] (⚠️ *depuis la v0.32.0* : `list` vaut aussi
`suppliesPerActivity` pour un décompte TDFN, un élément par activité et par taux, avec
`activityId`, `activityNumber`, `label` et sans `category` ; `rate`, `snapshotTax` et
`ledgerTax` y sont `null` quand l'activité n'a pas de taux net de la méthode ; les
éléments des deux autres listes ne changent pas), linesAdded, linesRemoved, linesChanged, lineIds: { added, removed, changed
} (vingt identifiants de ligne d'écriture au plus chacun), header: { uid,
organisationName } (booléens), settingsChanged, reason?, acknowledgeable }`. Un
recalcul refusé (inscription retirée…) donne `reason: { code, reason? }`. **Un réglage de
l'année changé ou supprimé depuis le brouillon** (méthode, périodicité, mode) donne
`settingsChanged: true`, `reason: { code: "settings_changed" }` et **`acknowledgeable:
false`** : c'est un refus de certitude, que l'accusé ne lève pas — le dépôt rendrait
l'année « déposée » (`VAT_YEAR_FILED`) sur un réglage qu'on ne pourrait plus rétablir.
Rétablissez le réglage (permis tant que rien n'est déposé), puis déposez ; ou supprimez
le brouillon et recréez-le selon le réglage actuel. Sinon, **le dépôt enregistre un
fait** : avec `acknowledgeStale: true`, un brouillon périmé (`acknowledgeable: true`) se
dépose **sur ce qui a été figé** (`staleAcknowledged: true` ; l'audit porte l'accusé et les
écarts) ; une écriture ajoutée depuis le brouillon est alors gelée par la période mais
absente du décompte, qui se corrige par un rectificatif. ⚠️ *Depuis la
v0.32.0* : un brouillon dont des lignes ne sont pas comptées et ne se corrigent pas en
l'état dans Kesh (`confirmationRequired: true`, ci-dessus) → `409 VAT_RETURN_LINES_NOT_COUNTED`,
contrôlé après le brouillon périmé, `details: { lines: [avertissement…], turnoverTooLow,
turnoverNotReduced }` (les avertissements du brouillon : `lineId`, `entryId`,
`entryNumber`, `amount`, `turnoverGap`, `reason`, `origin`, `variant`, `obstacles` ; puis
les deux sommes, `"0"` sans vente) ; rien d'écrit. Montrez ces montants avant de confirmer. Avec `acknowledgeLinesNotCounted: true`, le dépôt se
fait sans ces lignes : l'audit porte `lines_not_counted_acknowledged`,
`turnover_too_low`, `turnover_not_reduced` et `lines_not_counted`, le décompte déposé garde les avertissements. L'accusé est sans effet
quand rien n'est à confirmer, et vaut aussi pour un rectificatif et une concordance
annuelle. Réponse `200` : `{ vatReturn,
staleAcknowledged, booksLock: { current, proposedThrough, canAdvance }, notices }` —
`xmlSha256` est le SHA-256 (hexadécimal minuscule) du fichier de l'instantané ; `notices`
est vide pour un décompte initial. `booksLock` **propose** d'avancer le verrou de période
à la fin de la période (`proposedThrough`) si la borne actuelle est nulle ou antérieure
et que cette fin est passée ; le dépôt **n'écrit pas** la borne : l'avancer est `POST
/companies/current/books-lock` avec `{ "through": proposedThrough }`. Le dépôt **gèle** ce
qu'il compte (`409 VAT_RETURN_FROZEN`, `409 VAT_PERIOD_FILED`, ci-dessus). Trace
`vat_return.filed`. Rejoué sur interblocage.

**Supprimer un brouillon** (`DELETE /vat-returns/{id}`, corps `{ version }`) : `404
VAT_RETURN_NOT_FOUND` ; un décompte déposé, rouvert ou remplacé → `409
VAT_RETURN_IMMUTABLE`, `details { status }` (un dépôt ne se supprime jamais ; il se
rouvre pour être corrigé) ; `version` périmée → `409 OPTIMISTIC_LOCK_CONFLICT`.
Suppression physique du brouillon et de ses lignes, trace `vat_return.draft_deleted`,
`204`. Une nouvelle création de la période est alors admise.

#### Corriger un décompte déposé — réouverture et rectificatif

*(depuis la v0.27.0.)* Une **erreur** dans un décompte déposé ne se reporte
pas au décompte suivant (art. 129 OTVA) : la période se **rouvre**, la correction s'écrit
à sa vraie date, puis un **décompte rectificatif de la période entière** se dépose et
remplace la version précédente, qui reste lisible avec son XML et ses pièces. Un
**ajustement** de contre-prestation (art. 41 LTVA) n'est pas une erreur : il s'écrit dans
la période où il est comptabilisé, sans réouverture.

| Route | Rôle | Effet |
|---|---|---|
| `POST /vat-returns/{id}/reopen` | Administrateur seul, **fermée aux clés d'API** (`403 API_KEY_ADMIN_FORBIDDEN`) | rouvre la dernière version déposée, `200` |
| `POST /vat-returns/{id}/corrections` | Comptable, Administrateur (clés `read-write` du même rang, comme `POST /vat-returns`) | crée le brouillon rectificatif, `201` |

**Rouvrir** (corps `{ version, motif }`). Refus, dans cet ordre : rôle ou clé → `403` ;
identifiant inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (avant le
motif) ; motif vide après `trim()` ou de plus de 500 caractères → `400
VALIDATION_ERROR` ; puis, sous les verrous, la version qui ne se rouvre pas → `409
VAT_RETURN_NOT_REOPENABLE`, `details { reason, year, period, revision }`, `reason` dans
la liste close `not_filed` (un brouillon : il se modifie ou se supprime),
`already_reopened`, `superseded` (seule la dernière version déposée se rouvre),
`annual_not_correctable` (une concordance annuelle ne se corrige plus) ; enfin `version`
périmée → `409 OPTIMISTIC_LOCK_CONFLICT`. Effet : `status` `filed → reopened`,
`reopenedAt` (l'instant du serveur), `reopenedBy`, `reopenReason` (le motif trimé),
`version + 1` ; rien d'autre ne change (chiffres, lignes, pièces, `xmlSha256`,
`filedAt`). La réouverture **dégèle** les écritures que la version comptait et les
lignes codées datées de la période, **et seulement elles** ; un autre gel (verrou de
période, exercice clos, gel de compte) refuse toujours avec sa propre cause. Réponse
`200` : le décompte (forme de `GET /vat-returns/{id}`) et `notices`. Trace
`vat_return.reopened` (`year, period, revision, kind, motif, notices,
replaced_reopened_at, replaced_reopen_reason` — les deux derniers disent la
réouverture précédente d'une version regelée par la concordance, `null` sinon).

**Une période se rouvre même après la concordance annuelle déposée**, jusqu'à la
prescription, avec un avertissement : le rectificatif déclare l'écart **entier** entre le
grand livre et la version remplacée, y compris ce que la concordance a pu déclarer déjà
pour la période — à vous de ne pas déclarer deux fois la même différence.

**Les `notices`** (avertissements, jamais des refus) : `[{ code, params, message }]`,
liste close :

| `code` | `params` | Sens |
|---|---|---|
| `BOOKS_LOCK_COVERS_PERIOD` | `{ booksLockedThrough, periodEnd }` | le verrou de période couvre encore une date de la période ; pour y écrire la correction, un administrateur le lève (`POST /companies/current/books-lock/release`) — Kesh ne le lève pas |
| `FISCAL_YEAR_CLOSED_IN_PERIOD` | `{ fiscalYearNames }` | un exercice qui chevauche la période est clos ; la correction exige sa réouverture |
| `ANNUAL_RECONCILIATION_FILED` | `{ year, annualReturnId, filedAt, declaredDelta }` | une concordance annuelle est déposée pour l'année ; `declaredDelta` = `[{ box, amount }]`, les chiffres qu'elle a déclarés pour la période, lus dans son instantané déposé (§ « La concordance annuelle ») |
| `PRESCRIPTION_LIKELY` | `{ year, prescribedFrom }` | la période fiscale est finie depuis plus de 5 ans : la créance est probablement prescrite (art. 42 al. 1 LTVA), sauf interruption |
| `PRESCRIPTION_ABSOLUTE` | `{ year, absolutelyPrescribedFrom }` | plus de 10 ans : prescription absolue (art. 42 al. 6 LTVA) ; remplace la précédente |

La réouverture rend les cinq ; la création d'un rectificatif et son dépôt rendent les
notices d'état (`ANNUAL_RECONCILIATION_FILED`, `PRESCRIPTION_*`).

**Créer le rectificatif** (corps `{ version }`, la version de la version **rouverte**).
Refus, dans cet ordre : rôle → `403` ; forme du corps → `400` ; identifiant inconnu ou
d'une autre société → `404 VAT_RETURN_NOT_FOUND` ; la version visée n'est pas rouverte →
`409 VAT_RETURN_NOT_CORRECTABLE`, `details { reason: "not_reopened", status, kind,
revision }` ; `version` périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ; puis exactement les
refus de `POST /vat-returns` (formulaire, `VAT_RETURN_DRAFT_EXISTS` si un brouillon
existe, XML). `POST /vat-returns` refuse `kind: "correction"` (`400`) : un rectificatif
naît toujours d'une version rouverte. Effet : un brouillon `kind = correction`,
`revision` = celle de la version rouverte + 1, `supersedesId` = la version rouverte,
**instantané neuf de la période entière** tiré du grand livre, à l'arrondi de la version
rouverte. Réponse `201` : le décompte, son `delta` et `notices`. Trace
`vat_return.created` (+ `supersedes_id`, `notices`). Supprimer le brouillon
rectificatif laisse la période rouverte ; le suivant reprend la même révision. Le
brouillon rectificatif suit le chemin commun (lectures, XML, brouillon périmé,
suppression).

**Le XML d'un rectificatif** (`GET /vat-returns/{id}/xml`) porte `typeOfSubmission = 2`
et le décompte **entier** de la période ; à en-tête égal, il ne diffère du XML de la
version remplacée que par le type, `generationTime`, `businessReferenceId` et les
montants qui ont changé.

**Le dépôt d'un rectificatif** (`POST /vat-returns/{id}/file`, inchangé) passe, dans sa
transaction, la version remplacée `reopened → superseded`, puis le rectificatif `filed` :
la période est de nouveau gelée, et ce que la version remplacée comptait seule (une
écriture dédatée pendant la réouverture, par exemple) n'est plus gelé par elle. Si la
version remplacée n'est plus rouverte → `409 VAT_RETURN_NOT_CORRECTABLE`. Si c'est la
concordance annuelle déposée qui l'a regelée (brouillon rectificatif devenu sans objet, §
« La concordance annuelle »), le refus vient avant le recalcul — jamais `VAT_RETURN_STALE`
pour ce brouillon —, garde `reason: "not_reopened"` et porte en plus
`details.annualReturnId` (l'identifiant de la concordance) et un message qui la nomme
*(depuis la v0.27.0)* : supprimez le brouillon ; rouvrir la période le rend de
nouveau déposable, mais il reprend la période entière, ce que la concordance a déjà déclaré
compris (notice `ANNUAL_RECONCILIATION_FILED`) — un rectificatif neuf est préférable. La réponse porte les `notices` d'état ; la trace `vat_return.filed` ajoute `supersedes_id`,
`notices` et `delta_totals` (`tax_due, input_tax, payable, payable_rounded,
acquisition_base, acquisition_tax`, chacun `{ previous, current, delta }`).

**Le delta** : `GET /vat-returns/{id}` d'un rectificatif (brouillon, déposé ou remplacé)
porte `delta: { supersededId, revision, previousRevision, figures: [{ box, previous,
current, delta }], suppliesPerRate, acquisitions: [{ box, category, rate, previousBase,
currentBase, deltaBase, previousTax, currentTax, deltaTax }], suppliesPerActivity?: [{
box, activityId, activityNumber, label, rate, previousBase, currentBase, deltaBase,
previousTax, currentTax, deltaTax }], totals: { taxDue,
inputTax, payable, payableRounded, acquisitionBase, acquisitionTax } }` — chacun des
totaux `{ previous, current, delta }`, `delta = courant − précédent`, montants exacts en
chaînes ; `delta: null` pour un initial ou une concordance. Calculé à la lecture, jamais
comptabilisé ici. ⚠️ *Depuis la v0.32.0* : en TDFN, les
`figures` sont celles du formulaire TDFN (jamais 400, 405, 410, 420 ; le 205 y figure,
à zéro, et n'est jamais écrit dans le XML) et `suppliesPerActivity` liste un élément
par activité et par taux (un taux net changé donne deux éléments, l'ancien et le
nouveau ; `rate` et les trois impôts `null` sans taux) ; la clé est omise quand elle
est vide (le JSON d'un delta effectif ne change pas). **L'impôt par activité** —
`tax` d'une ligne, `previousTax`, `currentTax`, `deltaTax` du delta, `filedTax`,
`ledgerTax`, `deltaTax` de la concordance annuelle, `snapshotTax`, `ledgerTax` d'un
écart du brouillon périmé — est **exact** (`base × taux / 100`, tel que figé dans
l'instantané) et peut compter plus de deux décimales (`"4.0579"`) : seul le solde
s'arrondit (500 et 510, `payableRounded` ; eCH-0217 § 6.2, contrôle TVA-0006) ; un
client l'arrondit à l'affichage seulement. **Le `rate` des lignes comparées** (delta d'un
rectificatif, concordance annuelle) est rendu **sans zéro final** (`"7.8"`), quand le
formulaire et `net-rates` le rendent à deux décimales (`"7.80"`) : c'est le même taux ;
rapprochez les lignes par `activityId` et comparez les taux comme des nombres.

**L'historique d'une période** : `GET /vat-returns?year=&period=` (`period` de 0 à 12,
`400 VALIDATION_ERROR` sinon) ne rend que les versions de la période (et `periods` que
cette période ; vide pour `0`), brouillon compris, triées par révision. La forme courte
des `returns` (avec ou sans `period`) porte aussi `filedBy`, `filedByLabel`,
`supersedesId`, `supersededById` (la version **déposée** qui la remplace, `null` sinon ; un
brouillon rectificatif n'y figure pas),
`reopenedAt`, `reopenedBy`, `reopenedByLabel`, `reopenReason`. Une version rouverte ou
remplacée se lit (détail, lignes, XML) comme une version déposée.

**Limites** : une concordance annuelle ne se rouvre pas ; une réouverture ne s'annule pas
sans déposer de rectificatif ; les prescriptions sont signalées, non contrôlées. Le
delta d'un rectificatif déposé se comptabilise par `POST /vat-returns/{id}/settlement`
(*depuis la v0.27.0*, § « Comptabiliser un décompte »).

#### La concordance annuelle

*(depuis la v0.27.0.)* À la clôture des comptes, Kesh compare, chiffre par
chiffre, la **dernière version déposée** de chaque période requise de l'année (`filed`
ou `reopened` ; une période requise est une période qu'une inscription couvre au moins
un jour) au **grand livre de l'année entière**, et prépare le **seul delta** en XML
eCH-0217 `typeOfSubmission = 3` (art. 72 LTVA). Une erreur se corrige **à sa date**,
dans sa période rouverte (`POST /vat-returns/{id}/reopen`) ; la concordance la déclare,
sans rectificatif. *Une concordance ne se corrige plus* : ni rectificatif, ni seconde
concordance de l'année.

**`GET /vat-returns/annual-reconciliation?year=`** — tous rôles, clés `read` comprises ;
`year` obligatoire (`400` absent, illisible ou répété) ; lecture sans trace. Refus du
formulaire : `409 VAT_FORM_UNAVAILABLE` (mêmes `reason` que `…/form` : `year_not_set`,
`not_registered`, `method_not_served`, `consideration_not_served`). Réponse `200` :
`{ year, from, till, method, periodicity, consideration, roundPayableTo5ct, ready,
provisional, blocking, notices, deadlines, annual, figures, suppliesPerRate,
suppliesPerActivity?, acquisitions, totals, periods, lines }` (⚠️ *depuis la
v0.32.0* : une année en TDFN est servie — `method_not_served` ne vaut
plus que pour le taux forfaitaire —, ses `figures` sont celles du formulaire TDFN, et
`suppliesPerActivity` `[{ box, activityId, activityNumber, label, rate, filedBase,
ledgerBase, deltaBase, filedTax, ledgerTax, deltaTax }]` y est présente, même `[]`,
omise en méthode effective ; `rate` et les trois impôts sont `null` quand l'activité n'a
pas de taux net, sans `500` ni code de blocage neuf : le brouillon d'une telle période
est refusé à sa création, `409 VAT_XML_FORM_NOT_FILEABLE` ; `totals.inputTax` d'une
année TDFN vaut `−415`) :
- `blocking` `[{ code, params }]` : `period_not_filed` (`periods`), `period_draft_pending`
  (`periods: [{ period, returnId }]`), `annual_draft_exists`, `annual_filed`
  (`returnId`), `year_not_ended` (`till`) ; `ready` = aucun blocage et une différence ;
  `provisional` = année non finie ou période non déposée (comptée pour zéro) ;
- `figures` `[{ box, filed, ledger, delta, declared }]`, tous les chiffres : `filed` = Σ
  des dernières versions déposées, `ledger` = le grand livre de l'année (au 200 et au 235, la somme des périodes requises, le 235 de chacune plafonné à zéro : la somme des `lines` en diffère alors de l'excédent) ; pour 500 et 510,
  chaque colonne est tirée du solde (`max(solde, 0)`, `max(−solde, 0)`), si bien que le
  `delta` de ces deux lignes n'est pas `ledger − filed` (le solde se lit à
  `totals.payable`) ; `suppliesPerRate`, `acquisitions` `[{ box, category, rate,
  filedBase, ledgerBase, deltaBase, filedTax, ledgerTax, deltaTax }]` ; `totals { taxDue,
  inputTax, payable }` (chacun `{ filed, ledger, delta }`) et `payableRounded { delta }`
  (le solde du delta à l'arrondi de l'année, jamais la différence des arrondis) ;
- `periods` `[{ period, from, till, required, filing, figures, linesDelta }]` : `filing`
  est la forme de `GET /vat-returns?year=` ; `figures`, les chiffres non nuls du delta de
  la période ;
- `lines` : les **lignes du delta**, forme de `GET /{id}/lines`, **signées**, agrégées
  par écriture, compte, code, rôle, chiffre et taux (jamais par ligne d'écriture : un
  `PUT` d'attributs qui renouvelle les lignes à montants égaux ne crée pas d'écart) ;
- `deadlines` `[{ fiscalYearId, fiscalYearName, fiscalYearEnd, assumedFiscalYearEnd,
  correctionDay, deadlinePeriod { year, period, from, till, periodicityAssumed },
  filingDue, finalizedOn, finalized, deadlinePassed, status }]` : un délai par exercice
  qui chevauche l'année (sinon la fin de l'année civile, `assumedFiscalYearEnd: true`) ;
  jour de correction = fin + 180 jours, période de dépôt = celle qui le contient,
  `filingDue` = son échéance (60 jours après sa fin ; fin février en périodicité
  annuelle), `finalizedOn` = fin + 240 jours ; `status` : `open`, `finalized`,
  `deadline_passed`. **Signalés, jamais bloquants** ;
- `notices` `[{ code, params, message }]`, dans cet ordre : `PERIOD_REOPENED` (`periods:
  [{ period, declaredDelta }]`), `CORRECTION_DRAFT_ORPHANED` (`periods: [{ period,
  returnId }]` ; au seul dépôt, ci-dessous), `FISCAL_YEAR_OPEN` (`fiscalYearName`),
  `CORRECTION_DEADLINE_PASSED` (`filingDue`), `PERIOD_FINALIZED` (`finalizedOn`),
  `PERIOD_SPLIT_MISMATCH` (`boxes` : la somme des deltas par période ne donne pas celui
  de l'année — celui de l'année fait foi), `PERIOD_OUTSIDE_REGISTRATION` (`periods`),
  `PORTAL_IMPORT_UNCONFIRMED` (toujours : l'import du type 3 n'est confirmé par aucune
  page de l'AFC ; si le portail le refuse, la colonne *Différence* du tableau imprimé de
  l'écran sert de modèle à une saisie manuelle — la concordance n'a pas de PDF propre),
  `NO_DIFFERENCE` (rien à déposer) ;
- `annual` `{ draftId, filedId, filedAt }` ou `null`. **Concordance déposée** : la
  comparaison reste celle du moment et compte encore, dans `delta`, ce que la concordance
  a déjà déclaré ; d'où `figures[].declared` et `totals.payable.declared` (le delta
  déclaré, `null` sans concordance déposée), et, par période, `declaredDelta` (`[{ box,
  amount }]`) et `changedSinceAnnual` (la version courante n'est plus celle que la
  concordance a comptée, ou elle a été rouverte après son dépôt). Kesh ne soustrait rien.

**`POST /vat-returns` avec `kind: "annual"`** — corps `{ year, period: 0, kind: "annual",
roundPayableTo5ct? }` (Comptable et Administrateur, clés `read-write`). `kind = annual`
avec une autre période, ou `period: 0` sans `kind = annual` → `400 VALIDATION_ERROR` qui
nomme `period`. Refus, dans cet ordre : `409 VAT_FORM_UNAVAILABLE` ; `409
VAT_RETURN_PERIOD_NOT_ENDED` (`details { year, period: 0, till }`) ; `409
VAT_RETURN_ALREADY_FILED` (concordance déjà déposée) ; `409 VAT_RETURN_DRAFT_EXISTS` ;
`409 VAT_ANNUAL_RECONCILIATION_NOT_READY` (`details { reason, periods: [{ period, reason,
returnId? }] }`, `reason` : `period_not_filed`, puis `period_draft_pending`, puis
`no_difference`) ; puis les refus du XML d'essai (`VAT_XML_FORM_NOT_FILEABLE`,
`VAT_XML_REJECTED`). Une période **rouverte** sans rectificatif est admise : sa base est la
version rouverte. Réponse `201` : le décompte (`kind: "annual"`, `period: 0`, bornes
1.1–31.12, `figures` = le delta, montants négatifs compris) et `notices` ; `GET /{id}`
d'une concordance porte `annual { basis: [{ period, periodFrom, periodTill, returnId,
revision, status, figures, totals }], reopenedPeriods }` (ce qu'elle a compté, figé à la
création) et `delta: null` ; `GET /{id}/lines`, les lignes du delta. Audit
`vat_return.created` + `basis`, `notices`.

**Déposer : `POST /vat-returns/{id}/file`** — `{ version, acknowledgeIrreversible: true,
acknowledgeStale?, acknowledgeLinesNotCounted? }`. Sans `acknowledgeIrreversible: true` → `409
VAT_ANNUAL_IRREVERSIBLE` (`details { year }`), contrôlé après le statut et la version,
avant le recalcul ; rien d'écrit. Le recalcul (sur la transaction, à l'arrondi du
brouillon) qui diffère rend `409 VAT_RETURN_STALE`, **accusable** (`acknowledgeable:
true`) : les écarts du brouillon périmé (§ « Les décomptes déposés ») plus `basisChanged` (une base comptée a changé, par exemple un
rectificatif déposé entre-temps) et `blocking` (`period_not_filed`,
`period_draft_pending` du recalcul) ; avec `acknowledgeStale: true` le dépôt se fait
**sur l'instantané** (`staleAcknowledged: true`, le fichier est déjà parti au portail).
Sauf le **réglage de l'année changé** depuis le brouillon : refus sans accusé possible
(`acknowledgeable: false`, `reason.code` `settings_changed`). Au dépôt, les périodes de
l'année encore **rouvertes repassent `filed`** (même transaction) : leurs corrections sont
déclarées par la concordance, elles sont gelées comme après un rectificatif ; la notice
`PERIOD_REOPENED` les liste avec le `declaredDelta` de l'instantané déposé, et l'audit
`vat_return.filed` porte `irreversible_acknowledged`, `basis`, `notices`,
`basis_changed`, `refiled_return_ids: [{ return_id, period, revision, reopened_at,
reopen_reason }]`, `orphaned_correction_drafts: [{ return_id, period, supersedes_id }]`.
Un **brouillon rectificatif** d'une période ainsi regelée devient sans objet : la
concordance a déclaré ses corrections. Kesh ne le supprime pas ; la réponse porte la
notice `CORRECTION_DRAFT_ORPHANED` (`periods: [{ period, returnId }]`, `returnId` = le
brouillon), rangée après `PERIOD_REOPENED`, et l'audit le liste dans
`orphaned_correction_drafts` (tableau vide sinon). Son dépôt est refusé (`409
VAT_RETURN_NOT_CORRECTABLE` avec `details.annualReturnId`, § « Corriger un décompte
déposé ») ; supprimez-le, ou rouvrez la période si une correction reste à faire. Le XML (`GET /{id}/xml`) est en `typeOfSubmission = 3`, bornes
assujetties de l'année, nom de fichier au suffixe `-concordance` ; les montants négatifs
s'y écrivent.

**Après la concordance** : la concordance déposée gèle l'année (dates et écritures
comptées, `VAT_PERIOD_FILED`, `VAT_RETURN_FROZEN`), sauf les périodes rouvertes **après**
son dépôt. Rouvrir une période (y compris une période regelée) **reste permis** : la
réponse, comme la création et le dépôt de son rectificatif, porte la notice
`ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt, declaredDelta }`, où
`declaredDelta` (`[{ box, amount }]`) dit ce que la concordance a déjà déclaré pour la
période — le rectificatif, qui reprend la période entière, pourrait le redéclarer
(l'audit `vat_return.reopened` porte `declared_delta`). Refusés : la réouverture d'une
concordance (`409 VAT_RETURN_NOT_REOPENABLE`, `annual_not_correctable`), sa suppression
(`409 VAT_RETURN_IMMUTABLE`), une seconde concordance.

**Limites** : une période déposée hors de Kesh empêche la concordance ; un delta nul ne
se dépose pas. La différence se **comptabilise** comme un décompte, par `POST
/vat-returns/{id}/settlement` (*depuis la v0.27.0*, § « Comptabiliser un
décompte ») ; son **paiement** (motif « J<année> »), dès que son montant est confirmé
(`PUT …/payment`), est **proposé au rapprochement bancaire** (candidate `vat_liability`,
*depuis la v0.27.0*, § « Payer un décompte de TVA par le rapprochement ») :
Kesh n'a pas d'autre fonction de paiement que le rapprochement.

#### Comptabiliser un décompte — `/api/v1/vat-returns/{id}/settlement`

*(depuis la v0.27.0.)* Kesh **propose** l'écriture de décompte d'un
décompte déposé ; l'utilisateur la confirme. Elle passe le **mouvement déclaré** — la TVA
due et l'impôt préalable de l'instantané déposé, par compte — au **compte de décompte**
(compte actif et imputable du rôle *Décompte TVA*), si bien que le solde créditeur de ce
compte est le montant dû (débiteur : un remboursement). Journal `OD`, lignes sans code
TVA, sans compte analytique, en CHF ; libellé « Décompte TVA du … au … », « Décompte TVA
rectificatif n° N du … au … » ou « Concordance annuelle TVA AAAA ». L'écriture
**appartient au décompte** : son `PUT`, son `DELETE`, sa contre-passation directe
(`POST /journal-entries/{id}/reverse`) et la pose d'un code TVA sur ses lignes
(`PATCH …/line-attributes`, lot du recodage) sont refusés en
`409 OWNED_BY_VAT_RETURN` (le lot de l'appariement refuse ces écritures
`VAT_PAIRING_NO_LONGER_MATCHES`) ; `GET /journal-entries/{id}` sert ce code dans
`reversalBlockedBy` et `modificationBlockedBy`. Le lettrage de ses lignes reste permis.
Après une annulation, la pose d'un code TVA sur l'une des deux écritures de la paire
(l'écriture annulée, sa contre-passation) reste refusée en `409 OWNED_BY_VAT_RETURN`.

| Route | Rôles | Effet |
|---|---|---|
| `GET /vat-returns/{id}/settlement` | tous, clés `read` comprises ; jamais au MCP | la proposition, ou l'écriture passée ; aucune trace |
| `POST /vat-returns/{id}/settlement` | Comptable, Administrateur (clés `read-write` du même rang ; une clé `read` reçoit `403 API_KEY_READ_ONLY`) | passe l'écriture, `200` |
| `DELETE /vat-returns/{id}/settlement` | idem | annule la comptabilisation (contre-passation), `200` |

**La proposition** (`GET`, paramètres facultatifs `?date=AAAA-MM-JJ&roundingAccountId=`
pour prévisualiser un choix) : `{ vatReturnId, version, state, proposal, settled }`.
`state` vaut `settled` quand le décompte porte une écriture de décompte (quel que soit
son statut) — `settled: { entry: { id, number, date }, cancellable, cancelBlockedBy }`,
`cancelBlockedBy` ∈ `null`, `VAT_SETTLEMENT_PAID`, `VAT_SETTLEMENT_LATER_VERSION_SETTLED`
(les gels se lisent sur la fiche de l'écriture, `editPermission`) — ; sinon `proposed`,
avec `proposal: { date, defaultDate, dateMoved, periodFrom, periodTill, label, basis,
previousEntries, lines, totals, settlementAmount, rounding, nothingToPost, fingerprint,
warnings, blockers }`. `basis` : `initial`, `correction` ou `annual` ; `lines[]` : `{
accountId, accountNumber, accountName, kind, debit, credit }`, `kind` ∈ `vat` (compte
du mouvement), `settlement` (compte de décompte), `rounding` (compte d'arrondi),
`previous` (compte que seules les versions antérieures portaient : sa ligne contre-passe
ce qu'elles y ont passé) ; `settlementAmount` : le montant que **cette** écriture porte
au compte de décompte, dû positif ; `rounding` (`null` sans arrondi) : `{ amount,
accountId, proposedAccountId }`. `previousEntries[]` : `{ entryId, entryNumber,
entryDate, returnId, revision }`. `fingerprint` : empreinte SHA-256 (hexadécimal) de la
date et des lignes. `blockers[]` (`{ code, params, message }`) : ce que le `POST`
refuserait avec la même proposition — `VAT_SETTLEMENT_ACCOUNT_MISSING`,
`VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID`, `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING`,
`VAT_SETTLEMENT_DATE_UNAVAILABLE`, `VAT_SETTLEMENT_NOTHING_TO_POST`. `warnings[]` (même
forme, liste fermée) : `VAT_SETTLEMENT_DATE_MOVED` (`params` : `reason` ∈
`NO_FISCAL_YEAR`, `FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN`, `PERIOD_LOCKED`, avec `through`,
`accountId`, `accountNumber` selon le motif), `VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD`
(`params { date, periodFrom, periodTill }`), `VAT_SETTLEMENT_LINES_MISMATCH` (`params {
linesTotal, payable }`, en chaînes), `VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED` (`params {
returnId, revision }`), `VAT_SETTLEMENT_AFTER_ANNUAL` (`params { annualReturnId,
declaredDelta }`), `VAT_SETTLEMENT_NON_VAT_ACCOUNT` (`params { accountId, accountNumber
}`). Ordre des refus : `400 VALIDATION_ERROR` (paramètre mal
formé, répété ou date hors de la plage, avant toute lecture) ; `404 VAT_RETURN_NOT_FOUND` ;
`409 VAT_RETURN_NOT_FILED` (brouillon, ou version rouverte ou remplacée jamais
comptabilisée, `details.status`) ; `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` (taux de la dette
fiscale nette ou taux forfaitaire, `details.method`).

**La date** : la fin de la période (le 31 décembre pour une concordance), déplacée à la
première date libre si elle tombe dans un exercice clos (ou avant un exercice postérieur
clos), hors de tout exercice, sous le verrou de période ou sous le gel d'un compte de
l'écriture (`dateMoved`, avertissement). Une période de TVA déposée ne la déplace pas :
l'écriture n'a aucune ligne codée. Une date reçue hors de la période est permise, avec
`VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD`.

**L'arrondi** aux 5 centimes (`payableRounded − payable`) va sur le compte d'arrondi reçu
(`roundingAccountId`), sinon sur le compte de différences d'arrondi des réglages de
facturation s'il convient. Un compte reçu est refusé, `400
VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID { accountId, reason }`, `reason` ∈ `unknown`
(inconnu ou d'une autre société), `archived`, `mirror`, `not_postable`,
`foreign_currency`, `vat_role`, `settlement_role`, `in_movement`.

**Le delta d'un rectificatif ou d'une concordance** : l'écriture d'une version porte la
cible de cette version (mouvement, arrondi, contrepartie) **moins** ce que portent les
écritures de décompte **encore passées** des autres versions de la même période, compte
par compte (arrondi et décompte compris) : r2 sur r1 comptabilisée porte r2 − r1 ; r2 sur
r1 jamais comptabilisée porte tout (`VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED`) ; r3 sur r1 et
r2 comptabilisées porte r3 − r2 ; une version annulée n'est plus déduite. Une concordance
annuelle porte ses propres lignes, qui sont déjà le delta de l'année. Le rectificatif
d'une période déjà couverte par une concordance comptabilisée n'est **pas** réduit de ce
que la concordance a déclaré pour la période : `VAT_SETTLEMENT_AFTER_ANNUAL` donne ce
montant (`declaredDelta`, chaîne signée, dû positif) pour que l'utilisateur juge. Un delta
nul n'a rien à passer (`nothingToPost: true`).

**Comptabiliser** (`POST`, corps `{ version, date?, roundingAccountId?, fingerprint? }`) :
la date reçue, sinon la date proposée. `200 { vatReturn, entry: { id, number, date },
warnings }`, `version` + 1, traces `journal_entry.created` et `vat_return.settled` (clé
d'API comprise ; `details` en `snake_case` : `year`, `period`, `kind`, `revision`,
`entry_id`, `entry_number`, `entry_date`, `default_date`, `date_moved`, `basis`,
`previous_entry_ids`, `settlement_amount`, `rounding_amount`, `rounding_account_id` —
`null` sans arrondi —, `warnings` (les codes) et `fingerprint_checked`). Refus, **dans cet ordre** : `403` ; `400 VALIDATION_ERROR` (corps
illisible, `version` absente, date mal formée ou hors plage — avant le `404`) ; `404
VAT_RETURN_NOT_FOUND` ; `409 OPTIMISTIC_LOCK_CONFLICT` ; `409 VAT_RETURN_ALREADY_SETTLED
{ entryId }` ; `409 VAT_RETURN_NOT_FILED { status }` ; `409
VAT_SETTLEMENT_METHOD_NOT_SERVED { method }` ; `400 VAT_SETTLEMENT_ACCOUNT_MISSING` ;
`400 VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID` ; `400
VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING` ; `409 VAT_SETTLEMENT_DATE_UNAVAILABLE` (date non
reçue, aucune date proposable) ; `409 VAT_SETTLEMENT_NOTHING_TO_POST` ; `409
VAT_SETTLEMENT_PROPOSAL_CHANGED { proposal }` (`fingerprint` reçu différent de la
proposition recalculée au moment d'écrire, ou date proposée changée entre-temps — relire et
confirmer de nouveau ; `fingerprint` est facultatif : sans lui, le client accepte le
recalcul) ; puis les refus de la création d'une écriture, inchangés (`FISCAL_YEAR_CLOSED`,
`PERIOD_LOCKED`, `ACCOUNT_FROZEN`, compte archivé…).

**Annuler la comptabilisation** (`DELETE`, corps `{ version }`, sans motif) :
contre-passation de l'écriture de décompte **datée de l'écriture**, dans son exercice ;
`settlementEntryId` remis à `null`, `version` + 1 ; la paire (écriture, contre-passation)
reste dans l'historique de la société ; traces `journal_entry.reversed` et
`vat_return.settlement_cancelled` (`details` en `snake_case` : `year`, `period`, `kind`,
`revision`, `entry_id`, `reversal_entry_id`, `reversal_date`). `200 { vatReturn,
reversalEntry: { id, number, date } }` ; le décompte redevient comptabilisable. Refus :
`403` ; `400 VALIDATION_ERROR` ; `404` ; `409
OPTIMISTIC_LOCK_CONFLICT` ; `409 VAT_RETURN_NOT_SETTLED` ; `409 VAT_SETTLEMENT_PAID {
paymentEntryId }` (le paiement est rapproché) ; `409 VAT_SETTLEMENT_LATER_VERSION_SETTLED
{ returnId, revision }` (une version plus récente de la période est comptabilisée : on
annule d'abord la dernière) ; puis les refus de la contre-passation, inchangés.

**Limites** : la méthode des taux de la dette fiscale nette et celle des taux
forfaitaires ne sont pas encore comptabilisées ; l'écriture porte l'impôt déclaré, non le
reste à payer après acomptes.

#### Référence de paiement et montant — `/api/v1/vat-returns/{id}/payment`

*(depuis la v0.27.0.)* Le portail de l'AFC rend, au dépôt, un PDF dont
la partie paiement porte l'IBAN de l'AFC, une **référence SCOR « RF… »** et le montant ;
Kesh les enregistre une fois confirmés par l'utilisateur, et les contrôle contre le
décompte.

**Référence de paiement et montant** (`PUT /vat-returns/{id}/payment`, corps `{ version,
rfReference?, amountDue }`) — Comptable et Administrateur, clés `read-write` du même
rang. `amountDue` est une chaîne décimale signée, **positive** pour un montant dû à
l'AFC, **négative** pour un remboursement, au plus deux décimales (zéros de fin ignorés),
le point seul séparateur, valeur absolue inférieure à 10¹⁵ ; ni virgule, ni `+`, ni
séparateur de milliers ; `-0` vaut zéro. `rfReference` est facultative (`null`, vide ou
blanche : aucune — un remboursement n'en a pas) ; sinon elle est normalisée (blancs
retirés, majuscules) et contrôlée selon **ISO 11649**. Statuts admis : `filed`,
`reopened`, `superseded` (le dépôt a été envoyé et peut rester à payer), tous genres.
Refus, dans cet ordre : rôle (`403`) ; corps de forme invalide (`400 VALIDATION_ERROR`
de l'extracteur, avant tout) ; décompte inconnu ou d'une autre société (`404
VAT_RETURN_NOT_FOUND`) ; `amountDue` refusé (`400 VALIDATION_ERROR`, le message nomme
`amountDue`) ; `400 VAT_RF_REFERENCE_INVALID`, `details { reason }` — `format`,
`length`, `check_digits` (chiffres de contrôle `00`, `01` ou `99`), `checksum` ; puis,
sous verrou : `409 VAT_RETURN_NOT_FILED` (brouillon), `409 VAT_RETURN_PAID` (le paiement
est rapproché, `details { paymentEntryId }` : référence et montant ne se changent plus),
`409 OPTIMISTIC_LOCK_CONFLICT`, `409 VAT_RETURN_SUPERSEDED_MISSING` (un rectificatif dont
la version remplacée manque : rien à comparer). `200` : le décompte (forme de `GET /vat-returns/{id}`)
et `notices`, calculées sur les valeurs écrites, qui **signalent sans refuser** :
`VAT_AMOUNT_DUE_DIFFERS` (`params { amountDue, computedAmountDue, difference, basis }` :
le montant diffère du montant calculé ; un signe contraire est un écart),
`VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL` (`params { amountDue, periodTotal,
computedAmountDue }` : un rectificatif saisi au total de la période : seule la différence
avec la version remplacée reste due si celle-ci est payée) et `VAT_RF_REFERENCE_MISSING`
(`params { amountDue }` : montant dû sans référence). Le montant de comparaison est
`totals.payableRounded` de l'instantané (`basis: "return"` ; pour une concordance
annuelle, l'instantané porte déjà la différence), et, pour un rectificatif, la
différence avec la version remplacée (`basis: "delta"`). Des valeurs **identiques** à
celles du décompte n'écrivent rien : ni trace, ni `version` + 1. Sinon `version` + 1 et
trace `vat_return.payment_set` (`previous` et `new` `{ rf_reference, amount_due }`,
`computed_amount_due`, `comparison_basis`, `period_total`, `notices`), au nom de la clé
d'API le cas échéant. Le geste n'écrit aucune écriture comptable.

**La proposition** (`GET /vat-returns/{id}/payment/proposal`) — Comptable et
Administrateur, clés `read` admises ; jamais au MCP. Kesh lit les pièces `portal_pdf` du
décompte (les cinq plus récentes, cinq pages chacune) : le montant d'une **QR-facture en
francs** prime ; sinon les montants du texte des seules pages qui portent une référence
RF (la partie paiement), sur les lignes qui nomment un montant ou la référence. Chaque
valeur a un `status` : `proposed` (une seule trouvée, ou, pour un montant, la seule égale
au montant calculé — `matchesComputed`), `ambiguous` (plusieurs, toutes dans
`candidates`, aucune proposée) ou `not_found`. Deux références écrites sur une même ligne
sont toutes deux lues (`ambiguous`) ; un montant groupé par des espaces ordinaires
(`2 450.00`) se lit aussi par son dernier groupe (`450.00`), l'espace pouvant séparer un
mot de son nombre : les deux candidats sont `ambiguous`, sauf égalité du montant complet
au montant calculé (l'égalité à la seule queue ne départage pas : `ambiguous`). Le groupe
qui commence par `0` n'est pas lu seul (`10 000.00` ne rend pas `0.00`). Le PDF ne porte pas de signe : une
référence proposée vaut paiement (positif) ; sinon le signe du montant calculé
(`direction` : `payment` ou `refund`). `200 { vatReturnId, version, current: {
rfReference, amountDue }, comparison: { basis, computedAmountDue, periodTotal },
rfReference: { status, value, formatted, source, documentId, candidates }, amountDue: {
status, value, direction, source, documentId, matchesComputed, candidates }, documents: [{
documentId, originalFilename, read, reason }], notices }` — `source` : `qr_bill` ou
`text` ; `reason` d'une pièce non lue : `gone` (fichier absent), `altered` (empreinte
différente), `io`, `pdf_unreadable` ; `notices` : celles du montant proposé (sans
`VAT_RF_REFERENCE_MISSING` quand la référence est `ambiguous`), plus
`VAT_PAYMENT_NO_PORTAL_PDF` (aucune pièce du portail, `params {}`) et
`VAT_PAYMENT_DOCUMENT_UNREADABLE` (`params { documentId, reason }`). Refus : `404` ;
`409 VAT_RETURN_NOT_FILED` (brouillon) ; `409 VAT_RETURN_SUPERSEDED_MISSING` (un
rectificatif dont la version remplacée manque). Une pièce illisible ne rend jamais d'erreur. La
proposition **n'écrit rien** : la confirmer est un `PUT …/payment`, avec la `version`
rendue.

**Échéance et statut du paiement** — trois champs du décompte (`GET /vat-returns/{id}`
et toute réponse qui le rend), calculés à la lecture au jour de Zurich, jamais stockés ;
`null` pour un brouillon (et pour un rectificatif dont la version remplacée manque, un
invariant rompu, pour que le détail se rende ; `paymentStatus` y vaut `paid` si le
paiement est rapproché). Le montant qui les fixe est le montant confirmé s'il est posé,
sinon le montant calculé. `paymentDueDate` : pour un montant dû, l'échéance de remise de
la période (60 jours après sa fin, le dernier jour de février de l'année suivante en
périodicité annuelle ; un rectificatif garde celle de sa période) ; pour un remboursement,
60 jours après le jour du dépôt ; `null` pour une concordance annuelle (l'AFC fixe
l'échéance du solde) et pour un montant nul. `paymentStatus` : `paid` (paiement
rapproché), `nothing_due` (montant nul), `overdue` (le jour est après l'échéance),
`open` sinon (le jour de l'échéance compris). `interestFrom` : le premier jour de retard
d'un `overdue`, `null` sinon. **Kesh ne calcule aucun intérêt** : l'AFC l'applique.

**Le décompte annuel avec acomptes** *(depuis la v0.32.0)*. La **version
initiale retenue** d'une année au décompte annuel — `kind: "initial"`, `revision` 1,
période 1, `periodicity: "yearly"` lue à son enregistrement, hors brouillon, quel que soit
son statut (une initiale rouverte ou remplacée reste celle sur laquelle les acomptes
s'imputent) — reçoit les acomptes **payés** de l'année (§ « Les acomptes du décompte
annuel ») : pour elle seule, `computedAmountDue` (détail et liste `GET /vat-returns`)
devient le **reste à payer** — l'impôt de l'instantané moins les montants **payés** des
acomptes payés (le montant de leur écriture de paiement, celui que le grand livre débite
au compte de décompte), signé (négatif : l'AFC rembourse le trop-versé) —, et le montant de
comparaison du `PUT …/payment` et de la proposition (`comparison.computedAmountDue`,
notice `VAT_AMOUNT_DUE_DIFFERS`) aussi, `basis` restant `return`. Tant que le montant
n'est pas confirmé, `paymentDueDate`, `paymentStatus` et `interestFrom` se jugent sur ce
reste (reste nul : `nothing_due` ; négatif : remboursement, échéance 60 jours après le
dépôt) ; une fois confirmé, sur le montant confirmé. Le reste est **calculé à la
lecture**, jamais stocké : un acompte payé ou annulé après la confirmation ne change pas
le montant confirmé, et la notice `VAT_AMOUNT_DUE_DIFFERS` signale l'écart. **Un
rectificatif garde le total de sa période** dans `computedAmountDue`, une concordance le
sien. Le détail de la version retenue porte un champ additif `instalments` : `{
invoicedTotal, paidTotal, annualTax, remainingToPay, count, notices }` (`annualTax` :
l'impôt de l'instantané avant imputation ; `notices` : l'avertissement de révocation
`VAT_INSTALMENTS_TOO_LOW`) ; `null` pour toute autre version, brouillon compris. La trace
`vat_return.payment_set` de cette version porte la clé `instalments_paid` (le total des
acomptes payés, `"0.00"` sans acompte payé) ; elle est absente pour toute autre version. ⚠️ **Changement de valeur
de champs existants** pour cette version, avec acomptes payés : `computedAmountDue`,
`paymentDueDate`, `paymentStatus`, `interestFrom`, `comparison.computedAmountDue` et la
notice d'écart se jugent sur le reste (ils valaient l'impôt entier).

#### Les pièces du dépôt — `/api/v1/vat-returns/{id}/documents`

*(depuis la v0.27.0.)* Chaque dépôt garde ses pièces : le **XML réellement
envoyé** au portail de l'AFC (`xml_sent`), le **PDF rendu par le portail** (`portal_pdf`)
et **toute autre pièce** reçue (`other` : une lettre de l'AFC, un scan). Elles se
conservent avec le décompte pendant le délai légal (dix ans, vingt pour un immeuble :
art. 70 al. 2-3 et 42 al. 6 LTVA) : **aucune route ne les supprime** — un `DELETE` rend
`405` — et la sauvegarde complète (`.keshbackup`) les emporte et les restaure, empreinte
vérifiée. Tout genre de décompte en porte : initial, rectificatif et concordance annuelle.

| Route | Rôle | Effet |
|---|---|---|
| `POST /vat-returns/{id}/documents` | Comptable, Administrateur (clés `read-write` du même rang ; une clé `read` reçoit `403 API_KEY_READ_ONLY`) | joint une pièce, `201` (ou `200` pour une pièce déjà jointe) |
| `GET /vat-returns/{id}/documents` | tous, clés `read` comprises | la liste des pièces |
| `GET /vat-returns/{id}/documents/{docId}` | tous, clés `read` comprises | les octets de la pièce |

**Joindre une pièce** (`multipart/form-data`, deux champs : `kind` — `xml_sent`,
`portal_pdf` ou `other` — et `file`, avec son nom d'origine). Le décompte doit être déposé
(`filed`, `reopened` ou `superseded`) ; refus, dans cet ordre :

- forme : champ manquant, `kind` hors liste, champ inconnu, second `file` ou fichier vide →
  `400 VALIDATION_ERROR`, le message nomme le champ ;
- taille : au-delà de **10 Mio** → `413 VAT_DOCUMENT_TOO_LARGE`, `details { maxBytes }` ;
- type, **jugé au contenu**, jamais au nom ni au `Content-Type` envoyé : `xml_sent` doit être
  un XML **bien formé** (UTF-8, marque d'ordre des octets tolérée, un seul élément racine,
  aucune déclaration `DOCTYPE`, aucune entité non définie) ; `portal_pdf` un PDF (commence
  par `%PDF-`) ; `other` un PDF, une image PNG ou JPEG, ou un XML bien formé → sinon `400
  VAT_DOCUMENT_INVALID_TYPE`, `details { kind, detected }`, `detected` dans `pdf`, `png`,
  `jpeg`, `xml`, `unknown`. Un fichier nommé `x.pdf` qui contient un PNG est refusé en
  `portal_pdf` et admis en `other` comme `image/png` ;
- décompte inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` ; brouillon → `409
  VAT_RETURN_NOT_FILED`, `details { vatReturnId, status }` (une pièce ne se joint pas à un
  brouillon). Aucun fichier n'est écrit sur ces refus.

Le fichier est conservé sous un nom tiré de son empreinte, jamais de son nom d'origine, qui
ne sert qu'à l'affichage ; aucun chemin ne sort par l'API. *Depuis la
v0.32.0*, ce nom suit les règles de celui d'une pièce jointe (*Joindre*, § « Les pièces jointes
à une écriture »), extension gardée comprise ; seul le repli diffère : un XML sans nom lisible
devient `piece.xml`. Réponse :

```json
{
  "document": {
    "id": 7, "kind": "xml_sent", "originalFilename": "decompte-T1.xml",
    "mimeType": "application/xml", "sizeBytes": 4821, "sha256": "…",
    "uploadedAt": "2026-04-10T09:15:02", "uploadedBy": { "id": 1, "username": "admin" },
    "xmlMatchesSnapshot": true
  },
  "duplicate": false,
  "xmlMatchesSnapshot": true,
  "warnings": []
}
```

**Idempotence** : la même pièce (même empreinte SHA-256) déjà jointe au décompte, **quel
que soit son genre**, est rendue telle quelle avec `200` et `duplicate: true`, sans ligne
ni trace neuve — rejouer un envoi dont la réponse s'est perdue ne crée pas de doublon. Si
le genre demandé diffère, la réponse porte l'avertissement `VAT_DOCUMENT_ALREADY_ATTACHED`,
`details { existingKind, requestedKind }` ; la pièce garde son genre.

**Le XML envoyé contre l'instantané** : pour un `xml_sent`, `xmlMatchesSnapshot` vaut
`true` si son empreinte est celle du XML de l'instantané (`xmlSha256` du décompte, le
fichier de `GET /vat-returns/{id}/xml`), `false` sinon, `null` si le décompte n'a pas
d'empreinte ; `null` pour les autres genres. À `false`, la pièce est **enregistrée** et la
réponse porte l'avertissement `VAT_XML_SENT_DIFFERS` : signalé, jamais refusé.

Les avertissements ont la forme `{ code, message, details? }` ; `warnings` est vide s'il
n'y a rien à signaler. Trace `vat_return.document_added` (`document_id, kind,
original_filename, sha256, size_bytes, mime_type` et, pour un `xml_sent` dont le décompte a
une empreinte, `matches_snapshot`), au nom de la clé d'API qui joint la pièce le cas
échéant. Rejoué sur interblocage.

**La liste** (`GET /vat-returns/{id}/documents`) : un **tableau** des pièces sous la forme
de `document` ci-dessus, triées par `uploadedAt` puis `id`, `xmlMatchesSnapshot` recalculé ;
tableau vide pour un brouillon. Décompte inconnu ou d'une autre société → `404
VAT_RETURN_NOT_FOUND`.

**Le téléchargement** (`GET /vat-returns/{id}/documents/{docId}`) : les octets, avec
`Content-Type` (le type enregistré), `Content-Disposition: attachment` (nom d'origine, en
repli ASCII et en `filename*=UTF-8''…`) et `X-Content-Type-Options: nosniff`. Décompte
inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` ; pièce inconnue, d'un autre
décompte ou d'une autre société → `404 VAT_RETURN_DOCUMENT_NOT_FOUND`, `details {
vatReturnId, documentId }` ; fichier absent du dossier des documents, ou dont l'empreinte
n'est plus celle conservée → `410 VAT_RETURN_DOCUMENT_GONE`, `details { documentId }` (la
sauvegarde complète le restaure).

### L'échéancier de la TVA — `GET /api/v1/vat-calendar`

*(depuis la v0.32.0.)* Les échéances d'une année de TVA, **calculées à la lecture**
au jour de Zurich, jamais stockées : lecture **sans trace**, tous rôles, clés `read` comprises ;
aucun outil MCP. La route **signale** : elle ne calcule aucun intérêt (l'AFC le facture), ne
refuse rien et n'écrit rien.

**Paramètres** : `year`, requis, une seule fois, de 1000 à 9999 ; sinon `400 VALIDATION_ERROR`
avec les messages de `GET /vat-returns` (« year : paramètre requis », « year : le paramètre ne
peut être donné qu'une fois », « year : « abc » n'est pas une année de 1000 à 9999 »). Un
paramètre inconnu est ignoré.

**Réponse** (`200`, montants en chaînes au centime, dates `AAAA-MM-JJ`) :

```json
{
  "year": 2027,
  "today": "2028-03-02",
  "setting": { "method": "effective", "periodicity": "quarterly", "consideration": "agreed" },
  "registered": true,
  "periods": [
    { "number": 1, "calendarFrom": "2027-01-01", "calendarTill": "2027-03-31",
      "from": "2027-01-01", "till": "2027-03-31", "provisional": false, "available": true,
      "unavailableReason": null,
      "filing": { "status": "filed", "currentReturnId": 41, "revision": 1, "filedAt": "…", "draftId": null },
      "filingDue": "2027-05-30", "paymentDueDate": "2027-05-30",
      "deadlineStatus": "filed", "filingInterestFrom": null,
      "payment": { "status": "paid", "direction": "payment", "amountDue": "1234.55",
                   "comparison": { "basis": "return", "computedAmountDue": "1234.55", "periodTotal": null },
                   "interestFrom": null } }
  ],
  "correctionDeadlines": [ "…" ],
  "instalments": null,
  "turnover": { "amount": "84500.00", "basis": "vat_codes", "threshold": "100000.00" },
  "notices": [ { "code": "VAT_CALENDAR_DUE_DATE_UNCONFIRMED", "params": {}, "message": "…" } ]
}
```

- `today` : le jour de Zurich de la lecture ; tous les statuts se jugent à ce jour.
- `setting` : `null` pour une année non réglée ; `periods` est alors `[]`, mais
  `correctionDeadlines`, `turnover` et `notices` restent servis (pas de `409`).
- `registered` : `true` si au moins un jour de l'année civile est couvert par une inscription.
- `periods` : les périodes de `GET /vat-returns?year=` (même ordre, mêmes champs, `filing` tel
  quel), augmentées de :
  - `filingDue` — l'échéance de remise (art. 71 LTVA) : **60 jours après la fin de la période**,
    le dernier jour de février de l'année suivante en périodicité annuelle. L'usage par l'AFC
    d'une date arrondie (le 30.11 plutôt que le 29.11) reste à confirmer : la notice
    `VAT_CALENDAR_DUE_DATE_UNCONFIRMED` l'écrit dès qu'au moins une période listée est inscrite et
    que la périodicité est infra-annuelle. L'écran affiche « — » pour les dates d'une période non
    inscrite (`deadlineStatus: "not_registered"`), aucune échéance n'y courant ;
  - `paymentDueDate` — sans version déposée, `filingDue` (art. 86 al. 1 LTVA) ; avec une version
    courante, **l'échéance du détail de cette version** (§ « Échéance et statut du paiement » :
    un remboursement court 60 jours depuis le dépôt ; `null` pour un montant nul) ;
  - `deadlineStatus` — liste close : `not_registered` (aucun jour de la période n'est inscrit,
    `from: null`, quel que soit `unavailableReason`), `filed`, `reopened`, `overdue` (rien de
    déposé et le jour est **après** l'échéance de remise ; un brouillon n'y change rien,
    `draftId` reste servi), `draft`, `to_file` (période terminée, rien de commencé), `upcoming`
    (période en cours ou à venir). Une période inscrite indisponible pour la méthode ou le mode
    garde ses échéances ;
  - `filingInterestFrom` — pour `overdue` seulement, le lendemain de l'échéance de remise : la
    date dès laquelle l'intérêt moratoire court si un impôt est dû (art. 87 LTVA) ; `null` sinon ;
  - `payment` — le paiement de la **version courante** (`currentReturnId`), `null` sans version
    courante : `status` (`open`, `paid`, `overdue`, `nothing_due`), `direction` (`payment`,
    `refund`, ou `null` pour un montant nul ou inconnu et pour un rectificatif dont le montant
    n'est pas confirmé), `amountDue` (le montant confirmé, `null` tant qu'il ne l'est pas),
    `comparison` (le montant de comparaison : `basis` `return` ou `delta`, `computedAmountDue`
    signé — **le delta** pour un rectificatif —, `periodTotal` le total de la période d'un
    rectificatif ; `null` sans version remplacée) et `interestFrom` (le premier jour de retard
    d'un `overdue` : intérêt moratoire pour un paiement, rémunératoire pour un remboursement).
    **Correspondance des noms** avec le détail de la version : `paymentDueDate` ↔
    `paymentDueDate`, `payment.status` ↔ `paymentStatus`, `payment.interestFrom` ↔
    `interestFrom`, `payment.comparison` ↔ `comparison` de `GET …/payment/proposal` ; pour une
    même version et un même jour, les valeurs sont identiques.
- La concordance annuelle (`kind: "annual"`) n'est pas une échéance de remise : ses délais sont
  `correctionDeadlines`.
- `correctionDeadlines` : les délais de correction de l'exercice (art. 72 LTVA), à la forme de la
  concordance annuelle (`fiscalYearId`, `fiscalYearName`, `fiscalYearEnd`,
  `assumedFiscalYearEnd`, `correctionDay` — le 180e jour —, `deadlinePeriod`, `filingDue`,
  `finalizedOn` — le 240e jour —, `finalized`, `deadlinePassed`, `status` : `open`, `finalized`,
  `deadline_passed`). Pour une année non réglée, la périodicité trimestrielle est supposée et
  `deadlinePeriod.periodicityAssumed` vaut `true` quand la période de dépôt tombe dans l'année.
  Une année sans aucun jour inscrit n'a **aucun** délai (`[]`) : aucune échéance de TVA n'y court.
- `instalments` : `null` hors périodicité annuelle (sans acompte saisi) ; pour une année annuelle,
  `source: "legal"` et les acomptes de l'art. 86a LTVA — trois (30 mai, 30 août, 30 novembre,
  `share` `0.25`) en méthode effective et au taux forfaitaire, un (30 août, `share` `0.50`) en
  TDFN —, seulement ceux dont l'échéance tombe dans une inscription, `amount` et `instalmentId` à
  `null`, `status: "expected"` (un acompte légal n'est
  jamais en retard : Kesh ne sait pas si l'AFC l'a facturé). *Depuis la
  v0.32.0*, dès qu'un acompte est saisi pour l'année — quelle que soit sa périodicité —, `source:
  "recorded"` et les **seuls** acomptes saisis (`instalmentId`, `amount`, `share: null`,
  `status` `open`, `paid` ou `overdue` et `interestFrom` jugés sur leur échéance) ; le paiement
  de la version initiale retenue d'une année annuelle suit le reste à payer (§ « Le décompte
  annuel avec acomptes »).
- `turnover` : le **chiffre d'affaires approché** de l'année et le seuil de libération
  (100 000 CHF, art. 10 al. 2 let. a LTVA) ; `null` sans vente codée ni mouvement des produits.
  `basis: "vat_codes"` dès qu'une vente codée existe dans l'année : somme (crédit − débit) des
  bases de vente (rôles `base` et `base_deferred`, codes de genre `sale`), hors chiffre 230
  (prestations exclues), hors TVA ; y comptent les ventes au chiffre 221 (prestations à
  l'étranger, autoliquidation comprise) et un code de vente au chiffre 280. Sinon
  `basis: "revenue_accounts"` quand ce mouvement est positif : le mouvement net des comptes de
  produits de l'année (y entrent les produits financiers et exceptionnels, et la TVA si les produits
  sont saisis TVA comprise ; une écriture manuelle qui virerait les produits à un autre compte au
  31.12 le diminuerait — Kesh n'en passe aucune d'office). Approximations assumées : le seuil des
  organisations sans but lucratif n'est pas servi ; la prévision à douze mois n'est pas calculée ;
  une vente codée **par sa seule ligne de TVA** (base déclarée, sans ligne de base) n'est pas
  comptée, car le règlement d'une vente en mode reçu écrit une telle ligne pour une base déjà comptée
  à la validation ; les deux ne se distinguent pas ligne à ligne, mais par groupe (un groupe
  `tax_deferred` + `tax` sans base au règlement, un groupe `tax` seul pour la vente), lecture que Kesh
  ne fait pas encore. Il ne remplace pas votre propre
  calcul.
- `notices` : liste close, dans cet ordre, `{ code, params, message }`, `message` dans la langue
  de l'installation : `VAT_CALENDAR_THRESHOLD_REACHED` (société non inscrite, chiffre approché
  ≥ seuil : l'assujettissement s'annonce dans les 30 jours, art. 14 al. 3 et 66 LTVA ;
  `params { year, turnover, threshold, basis }`), `VAT_CALENDAR_BELOW_THRESHOLD` (société
  inscrite, année terminée, chiffre approché **et** mouvement des produits sous le seuil : une
  baisse s'annonce, art. 14 al. 5 ; mêmes `params`), `VAT_CALENDAR_YEAR_NOT_SET` (société inscrite,
  année non réglée ; `{ year }`), `VAT_CALENDAR_PERIODICITY_ASSUMED` (société inscrite, un délai de
  correction dont la périodicité est supposée ; `{ year, fiscalYearName, periodicity }` : `year` est
  l'année de la **période de dépôt**, non l'année demandée ; `fiscalYearName` vaut `null` pour une
  fin d'exercice supposée au 31.12 ; `periodicity` est la périodicité supposée — celle de l'année
  demandée, trimestrielle si elle n'est pas réglée), `VAT_CALENDAR_DUE_DATE_UNCONFIRMED` (`{}`).
- **Angle mort** : les périodes et leur statut de dépôt d'une part, les versions d'autre part, se
  lisent sans instantané commun ; un décompte déposé pendant la lecture peut rendre, une fois, une
  période dont `filing` et `payment` ne visent pas la même version. La lecture suivante est juste.

### Les acomptes du décompte annuel — `/api/v1/vat-instalments`

*(depuis la v0.32.0.)* L'AFC facture au décompte annuel des acomptes (art. 86a
LTVA) ; Kesh les **saisit** tels que facturés, les propose au rapprochement bancaire (§ « Payer
un décompte de TVA par le rapprochement ») et impute les acomptes payés sur le décompte annuel.
Jamais servi au MCP.

**La lecture** (`GET /vat-instalments?year=`) — tous rôles, clés `read` comprises, sans trace ;
`year` requis, unique, de 1000 à 9999 (`400 VALIDATION_ERROR`). `200 { year, today, setting,
expected, instalments, summary, notices }` : `today` est la date (de Zurich) qui juge les
statuts ; `setting` `{ method, periodicity }` du réglage de l'année, `null` sans réglage ;
`expected` les acomptes légaux attendus `{ sequence, dueDate, share }` (vide hors
périodicité annuelle) ; `instalments` les acomptes saisis, par séquence, chacun `{ id, year,
sequence, dueDate, amount, rfReference, note, paymentEntryId, paidAmount, status, interestFrom,
version, createdAt, updatedAt, notices }` — `paidAmount` : le montant de l'écriture de paiement,
`null` tant que l'acompte n'est pas payé ; `status` `open`, `paid` (paiement rapproché) ou
`overdue` (non payé après l'échéance, `interestFrom` le lendemain) ; `summary { invoicedTotal,
paidTotal, annualReturnId, annualTax, remainingToPay }` — `paidTotal` : la somme des montants
payés (écritures de paiement) ; `annualReturnId`, `annualTax` et
`remainingToPay` à `null` tant que l'année n'a pas de version initiale retenue déposée
(§ « Le décompte annuel avec acomptes ») ; `notices` : l'avertissement de révocation. Montants
en chaînes au centime.

**La saisie** (`POST /vat-instalments`, corps `{ year, sequence, dueDate, amount,
rfReference?, note? }`, champ inconnu refusé) — Comptable et Administrateur, clés `read-write`
du même rang. `year` de 1000 à 9999 (l'année de TVA, civile) ; `sequence` de 1 à 3 ; `amount`
chaîne décimale **strictement positive**, au centime au plus, le point seul séparateur ;
`rfReference` vide ou blanche : aucune, sinon contrôlée (ISO 11649) et normalisée, refus `400
VAT_RF_REFERENCE_INVALID` ; `note` rognée, 500 caractères au plus. Refus dans cet ordre : rôle
(`403`), corps (`400 VALIDATION_ERROR` ou `VAT_RF_REFERENCE_INVALID`), séquence déjà saisie pour
l'année (`409 VAT_INSTALMENT_SEQUENCE_TAKEN`, `details { year, sequence, existingId }`). `201` :
l'acompte et ses `notices`, qui **signalent sans refuser** (l'AFC peut facturer ce que Kesh ne
prévoit pas) : `VAT_INSTALMENT_YEAR_NOT_YEARLY` (`{ year, periodicity }` : l'année n'est pas au
décompte annuel, ou n'est pas réglée — alors seule cette notice s'émet),
`VAT_INSTALMENT_SEQUENCE_UNEXPECTED` (`{ sequence, expectedCount, method }` : trois acomptes en
méthode effective et au taux forfaitaire, un en TDFN), `VAT_INSTALMENT_DUE_DATE_UNEXPECTED` (`{
dueDate, expectedDueDate }`) et `VAT_INSTALMENT_BELOW_MINIMUM` (`{ amount, minimum, method }` :
500 CHF, 1 000 en TDFN). Trace `vat_instalment.created`.

**La modification** (`PUT /vat-instalments/{id}`, corps `{ version, dueDate, amount,
rfReference?, note? }`) — mêmes rôles. `year` et `sequence` ne changent pas (supprimer et
recréer) ; `rfReference` ou `note` **absents** gardent leur valeur, **présents** à `null`, vides
ou blancs l'effacent. Refus dans cet ordre : corps ; acompte inconnu ou d'une autre société
(`404 VAT_INSTALMENT_NOT_FOUND`, `details { vatInstalmentId }`) ; `409 OPTIMISTIC_LOCK_CONFLICT` ;
acompte **payé** (`409 VAT_INSTALMENT_PAID`, `details { vatInstalmentId, paymentEntryId }`) pour
tout changement de l'échéance, du montant ou de la référence — la note seule reste modifiable.
Des valeurs identiques n'écrivent rien (ni trace, ni `version` + 1). `200` : l'acompte et ses
notices ; trace `vat_instalment.updated` (`previous`, `new`, `notices`).

**La suppression** (`DELETE /vat-instalments/{id}`, corps `{ version }`) — mêmes rôles, mêmes
refus ; un acompte payé ne se supprime pas (`409 VAT_INSTALMENT_PAID`) : annulez d'abord le
rapprochement de son paiement. `204` ; trace `vat_instalment.deleted`.

**L'avertissement de révocation** (`VAT_INSTALMENTS_TOO_LOW`, `params { invoicedTotal,
annualTax, ratio, thresholdPercent }`) : quand la somme des acomptes **saisis** de l'année,
payés ou non, est inférieure à 50 % de l'impôt de la version initiale retenue (35 % en TDFN) —
l'AFC peut alors révoquer le décompte annuel dès la période suivante (Info TVA 15, ch.
2.1.5). Jamais avant le dépôt, jamais pour un impôt nul ou négatif, jamais sans acompte saisi
(Kesh ne sait pas si l'AFC n'a rien facturé). `ratio` et `thresholdPercent` sont des chaînes à
point, sans zéro final, le rapport tronqué vers le bas à deux décimales (`"49.99"`, `"40"`,
`"50"`) ; le message les écrit dans la langue de l'installation (« 49,99 % ») ; un rapport
tronqué à zéro (`"0"`, des acomptes minuscules au regard de l'impôt) s'y écrit « < 0,01 % »,
jamais « 0 % ».

**Un acompte payé pour un autre montant** que son montant saisi est accepté sans refus et
compte **pour le montant payé** : `paidTotal` et le reste à payer suivent l'écriture de
paiement (`paidAmount`), comme le solde du compte de décompte. La notice
`VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` (`params { amount, paidAmount, gap }`, `gap` signé : payé
moins saisi), **purement informative**, accompagne la candidate (`vatLiability.notices`),
l'élément d'`accepted[]` (`vatLiability.notices`) et l'acompte payé (`notices` de la lecture et
des réponses d'écriture). Le champ `vatLiability.notices` est omis quand il est vide.
`invoicedTotal` et l'avertissement de révocation restent jugés sur les montants **saisis**.

**Angles morts** — l'acompte ne se paie que par le rapprochement d'une transaction bancaire
importée (`POST /reconciliation/accept`, cible `vat_instalment`), à cible unique. Restent
**sans chemin** : un acompte réglé par une écriture saisie à la main, par un compte bancaire
non importé, par une transaction déjà rattachée à une écriture existante, ou par un seul
virement qui règle deux acomptes (une écriture paie un acompte au plus). L'acompte reste
alors `open` puis `overdue`, `paidTotal` l'omet et le reste à payer est surévalué ; aucun
geste ne le marque payé. Contournement : rapprocher le virement à l'acompte quand il est
importé ; sinon, le montant confirmé du décompte annuel (`PUT …/payment`) se pose à la
valeur facturée par l'AFC, et la notice `VAT_AMOUNT_DUE_DIFFERS` signale l'écart.

---

## 8. Sécurité & bonnes pratiques

- **Ne committez jamais une clé** dans un dépôt de code, un fichier de config versionné ou un ticket. Stockez-la comme un secret (variable d'environnement, gestionnaire de secrets).
- **Préférez une expiration.** Une clé sans expiration reste valide jusqu'à révocation — c'est plus exposé qu'une session web (qui expire en quelques minutes).
- **Principe du moindre privilège** :
  - utilisez une clé **`read`** dès que la lecture suffit (analyse, reporting, IA d'observation) ;
  - faites créer la clé par un utilisateur au **rôle le plus restreint** possible.
- ✅ **Une clé créée par un Administrateur n'hérite PAS de ses pouvoirs d'administration.** Aucune route réservée au rôle Administrateur n'est atteignable avec une clé API (`403 API_KEY_ADMIN_FORBIDDEN`, cf. §4) — de sorte que **révoquer une clé compromise suffit à arrêter l'incident**. Appliquez néanmoins le moindre privilège pour ce que la clé peut faire : préférez la portée `read` quand la lecture suffit, et un créateur Comptable quand l'intégration n'a pas besoin d'écrire au-delà.
- **Révoquez immédiatement** toute clé suspectée compromise : l'effet est instantané. Désactiver le compte créateur invalide également toutes ses clés.

---

## 8 bis. Endpoints utilisateurs — sémantique du `PUT`

> ⚠️ **Cette section ne concerne PLUS les clés API.** `PUT /api/v1/users/:id` est une route d'administration, donc fermée aux clés (`403 API_KEY_ADMIN_FORBIDDEN`, cf. §4) : ce qui suit vaut pour l'interface web et pour toute intégration en session, pas pour un client à clé. Conservé ici parce que la sémantique de remplacement, elle, n'a pas changé — et que la même règle s'applique aux factures, qui restent accessibles par clé.

⚠️ **`PUT /api/v1/users/:id` a une sémantique de REMPLACEMENT, pas de fusion partielle.** Tout champ optionnel absent du corps JSON est **réinitialisé** côté serveur. En particulier le champ `email` (utilisé par la récupération de mot de passe self-service) : un `PUT` qui envoie seulement `{ "role": …, "active": …, "version": … }` **efface l'adresse email** de l'utilisateur — qui ne pourra plus réinitialiser son mot de passe par email.

Bonne pratique **dans l'interface web ou pour une intégration en session** : lire l'utilisateur (`GET /api/v1/users`), puis renvoyer **tous les champs** dans le `PUT`, y compris `email` (la valeur courante si inchangée, ou `null` pour effacer délibérément).

La même sémantique de remplacement s'applique à **`PUT /api/v1/invoices/:id`** (facture brouillon) : un corps qui omet `projectId` **efface le tag analytique** de la facture (depuis la v0.4.0). Relisez la facture (`GET /api/v1/invoices/:id`) et renvoyez `projectId` (valeur courante ou `null` pour détaguer délibérément).

La même sémantique de remplacement s'applique aux **lignes de `PUT /api/v1/journal-entries/:id`** *(depuis la v0.27.0)* : le `PUT` remplace toutes les lignes, qui n'ont pas d'identifiant ; une ligne qui omet `vat` s'écrit **sans code TVA**, et un client qui ne connaît pas `vat` retire les codes en modifiant une écriture codée. Relisez l'écriture (`GET /api/v1/journal-entries/:id`) et renvoyez `vat` de chaque ligne codée.

> **Note recovery** : les endpoints publics de récupération de mot de passe (`POST /api/v1/auth/forgot-password`, `POST /api/v1/auth/reset-password`) ne sont **pas** des endpoints PAT — ils sont anonymes (pré-connexion). Et **aucune clé API ne peut réinitialiser un mot de passe** : `PUT /api/v1/users/:id/reset-password` est une route d'administration, fermée aux clés (`403 API_KEY_ADMIN_FORBIDDEN`, cf. §4). Cette opération se fait dans l'interface web.
>
> La désactivation d'un compte (`PUT /api/v1/users/:id` avec `active: false`, `PUT /api/v1/users/:id/disable`) et la réinitialisation d'un mot de passe (`PUT /api/v1/users/:id/reset-password`, `POST /api/v1/auth/reset-password`) ferment les sessions du compte dans le même geste. Si la fermeture échoue, la réponse est une erreur `500` et rien n'a changé : le geste se rejoue tel quel. Les jetons d'accès déjà émis restent valables jusqu'à leur échéance ; d'ici là, `PUT /auth/password` est refusé à un compte désactivé (§ 4).

---

## 9. Limitations connues (v0.2)

| Limitation | Détail | Suivi |
|------------|--------|-------|
| **Portée binaire globale** | Pas de permissions fines par ressource (ex. `invoices:read` seul). Une clé est `read` ou `read-write` sur **toute** l'API de sa company. | [#100](https://github.com/guycorbaz/kesh/issues/100) |
| **Pas de limitation de débit (*rate-limiting*) par clé** | Aucun plafond de requêtes par clé en v0.2. Mitigez via l'expiration et la révocation. | [#100](https://github.com/guycorbaz/kesh/issues/100) |
| **Gestion des clés réservée à l'UI web** | Lister/créer/révoquer une clé via l'API est interdit (`403 API_KEY_MANAGEMENT_FORBIDDEN`), même en `read-write` — protection anti-auto-propagation. | DC6 |
| **Administration réservée à l'interface web** | Les fonctions du rôle Administrateur ne sont pas exposées aux clés API (`403 API_KEY_ADMIN_FORBIDDEN`, cf. §4) — par conception, cf. la note ci-dessous. | — |
| **Journal d'audit consultable dans l'interface web seulement** | Les trois routes `/api/v1/audit-log*` refusent toute clé, `read` comprise (`403 API_KEY_MANAGEMENT_FORBIDDEN`, cf. §4). | — |
| **Suppression d'un import bancaire réservée à l'interface web** | `DELETE /bank-imports/{id}` refuse toute clé : `403 API_KEY_OPERATION_FORBIDDEN` pour une clé `read-write`, `403 API_KEY_READ_ONLY` pour une clé `read` (cf. §4). *(Depuis la v0.13.2.)* Un relevé saisi à la main par une clé `read-write` ne se supprime pas davantage par cette clé *(v0.17.0)*. | [#632](https://github.com/guycorbaz/kesh/issues/632) |
| **Téléchargement PayPal réservé aux sessions** | `POST /paypal-downloads` et `GET /paypal-downloads/{jobId}` refusent toute clé : `403 API_KEY_OPERATION_FORBIDDEN` (une clé `read` est arrêtée avant sur le `POST`, en `403 API_KEY_READ_ONLY`) — les identifiants PayPal de l'Administrateur ne servent qu'à une session (cf. §4). *(depuis la v0.20.0.)* | — |
| **Téléchargement Stripe réservé aux sessions** | `POST /stripe-downloads` et `GET /stripe-downloads/{jobId}` refusent toute clé : `403 API_KEY_OPERATION_FORBIDDEN` (une clé `read` est arrêtée avant sur le `POST`, en `403 API_KEY_READ_ONLY`) — la clé restreinte Stripe de l'Administrateur ne sert qu'à une session (cf. §4). *(depuis la v0.20.0.)* | — |
| **Création de groupes du plan réservée à l'interface web** | `POST /accounts/groups` refuse toute clé : `403 API_KEY_OPERATION_FORBIDDEN` pour une clé `read-write`, `403 API_KEY_READ_ONLY` pour une clé `read` (cf. §4). Une clé `read-write` range le plan compte par compte (`POST /accounts`, `PUT /accounts/{id}`). *(Depuis la v0.20.0.)* | — |
| **Pose en lot des codes TVA par défaut réservée à l'interface web** | `POST /accounts/vat-defaults` refuse toute clé : `403 API_KEY_OPERATION_FORBIDDEN` pour une clé `read-write`, `403 API_KEY_READ_ONLY` pour une clé `read` (cf. §4) ; la lecture des propositions reste ouverte aux clés. Une clé `read-write` pose le défaut compte par compte (`PUT /accounts/{id}`). *(Depuis la v0.27.0.)* | — |
| **Changement de mot de passe réservé aux sessions** | `PUT /auth/password` refuse toute clé, même avec le bon mot de passe courant et quel que soit le corps : `403 API_KEY_OPERATION_FORBIDDEN` pour une clé `read-write`, `403 API_KEY_READ_ONLY` pour une clé `read` (cf. §4). L'interface web n'a pas encore d'écran pour ce changement. *(Depuis la v0.17.5 ; la route rendait auparavant à la clé un cookie de session et un jeton neufs.)* | [#435](https://github.com/guycorbaz/kesh/issues/435) |
| **Export de souveraineté réservé au Comptable et à l'Administrateur** | `GET /exports/global.zip` rend `403 FORBIDDEN` au rôle Consultation et refuse toute clé, `read` comprise : `403 API_KEY_OPERATION_FORBIDDEN` (cf. §4). L'archive contient tout le journal d'audit. *(Depuis la v0.26.0 ; la route était ouverte à tous les rôles et à toute clé.)* | [#1982](https://github.com/guycorbaz/kesh/issues/1982) |
| **Pas de spécification OpenAPI** | Aucun schéma OpenAPI/Swagger n'est publié en v0.2 (la base de code n'embarque pas `utoipa`). Documentez vos appels à partir de ce guide. | v0.3 |

> ✅ **Corrigé — auto-propagation des clés Administrateur** ([KF-036 / #167](https://github.com/guycorbaz/kesh/issues/167)). Une clé `read-write` créée par un Administrateur atteignait auparavant les routes réservées aux Administrateurs : elle pouvait donc créer un compte administrateur, ce qui rendait la révocation de la clé inopérante. Ce n'est plus le cas. **Si une intégration existante appelait ces routes, elle reçoit désormais `403 API_KEY_ADMIN_FORBIDDEN`.**
>
> ⚠️ **Dans quelle version ?** Cette fermeture est livrée depuis la **v0.10.0** (entrée [#167](https://github.com/guycorbaz/kesh/issues/167) du [CHANGELOG](../CHANGELOG.md)). Jusqu'à la v0.9.0 incluse, une clé `read-write` créée par un Administrateur atteint les routes d'administration : sur une telle version, traitez une clé d'origine Administrateur comme un secret d'administrateur, et mettez Kesh à jour.

Hors périmètre (non planifié à ce jour) : OAuth/SSO, webhooks.

---

## 10. Gestion des erreurs

Les erreurs sont renvoyées en JSON avec ce format :

```json
{ "error": { "code": "API_KEY_READ_ONLY", "message": "…" } }
```

> Le `message` est localisé selon la **langue configurée sur le serveur** (et non l'en-tête `Accept-Language` du client). Fiez-vous au champ `code`, stable, pour le traitement programmatique.

| HTTP | `code` | Cause |
|------|--------|-------|
| `401` | `UNAUTHENTICATED` | Clé absente, invalide, révoquée, expirée — ou créateur désactivé. |
| `401` | `INVALID_CREDENTIALS` | `POST /auth/login` : identifiants faux ou compte désactivé ; aucune session n'est ouverte, aucun cookie n'est posé, et l'essai compte pour la limite de tentatives. `PUT /auth/password` : mot de passe courant faux. Voir « Les sessions « rester connecté » ». |
| `401` | `INVALID_REFRESH_TOKEN` | `POST /auth/refresh` : jeton de renouvellement absent, inconnu, échu ou déjà renouvelé, session fermée, compte désactivé ou supprimé. Aucun cookie n'est posé ; le client se reconnecte. Voir « Les sessions « rester connecté » ». |
| `403` | `API_KEY_READ_ONLY` | Méthode d'écriture (`POST`/`PUT`/`PATCH`/`DELETE`) avec une clé `read`. |
| `403` | `API_KEY_MANAGEMENT_FORBIDDEN` | Tentative de gérer des clés (`/api/v1/settings/api-keys`) **ou de consulter le journal d'audit** (`/api/v1/audit-log`, `/audit-log/vocabulary`, `/audit-log/export.csv`) via l'API. ⚠️ Le libellé du code parle de « gestion de clés » pour des raisons historiques : sur le journal d'audit, il signifie simplement **qu'une clé API n'y a pas accès**, quel que soit son scope. Ne cherchez pas le défaut dans votre configuration de clé. |
| `403` | `API_KEY_ADMIN_FORBIDDEN` | Route d'**administration** atteinte avec une clé API — quel que soit le rôle du créateur de la clé. Voir §4. |
| `403` | `PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY` | `POST /invoices/{id}/reassign-project` : changer le compte analytique toucherait une écriture d'un exercice clos (ou suivi d'un exercice clos) ou d'une période verrouillée, et l'auteur n'est pas un Administrateur en session — Comptable, ou clé d'API quel que soit le rôle de son créateur ; l'accusé n'y change rien. Rien n'est écrit. `details { entryCount, fiscalYears, lockedThrough }`. *(Depuis la v0.19.0.)* |
| `409` | `PROJECT_REASSIGNMENT_CLOSED_PERIOD` | Même route, même cas, Administrateur en session sans `acknowledgeClosedPeriods: true` : la requête renvoyée avec l'accusé réussit. Rien n'est écrit. Mêmes `details`. *(Depuis la v0.19.0.)* |
| `403` | `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` | `PATCH /journal-entries/{id}/line-attributes` : le geste toucherait une écriture d'une période verrouillée (libellé et compte analytique ; la TVA y est refusée en `400 PERIOD_LOCKED` *depuis la v0.27.0*) ou d'un exercice clos (ou suivi d'un exercice clos : libellé et compte analytique ; la TVA y est refusée en `400`), et l'auteur n'est pas un Administrateur en session — Comptable, ou clé d'API quel que soit le rôle de son créateur ; l'accusé n'y change rien. Rien n'est écrit. `details { entryCount, fiscalYears, lockedThrough }`. *(Depuis la v0.27.0.)* |
| `409` | `LINE_ATTRIBUTES_CLOSED_PERIOD` | Même route, même cas, Administrateur en session sans `acknowledgeClosedPeriods: true` : la requête renvoyée avec l'accusé réussit. Rien n'est écrit. Mêmes `details`. *(Depuis la v0.27.0.)* |
| `409` | `PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT` | Même route : la facture est réglée dans un groupe (une transaction qui règle une ou plusieurs factures par `invoice_group`) ; l'écriture du groupe porte aussi la banque, l'écart éventuel et les autres factures. Refusé même quand rien ne changerait, avant le compte visé et la période close ; annulez d'abord le rapprochement du groupe — quand ce dé-rapprochement est lui-même refusé (exercice clôturé, lettrage figé, facture du groupe créditée ou dont le reste a été soldé par `write-off`…), la facture garde son compte analytique. Rien n'est écrit. `details { invoiceId, journalEntryId }` — `journalEntryId` est l'écriture du groupe. *(Depuis la v0.19.0.)* |
| `403` | `API_KEY_OPERATION_FORBIDDEN` | Opération fermée aux clés, atteinte avec une clé `read-write` ; aujourd'hui, la suppression d'un import bancaire (`DELETE /bank-imports/{id}`), relevé saisi à la main compris *(depuis la v0.13.2)*, qui se fait dans l'interface web, le changement de mot de passe (`PUT /auth/password`, *depuis la v0.17.5*), qui demande une session ouverte dans le navigateur, le téléchargement des transactions PayPal (`POST /paypal-downloads`, `GET /paypal-downloads/{jobId}`, *depuis la v0.20.0*), celui des versements Stripe (`POST /stripe-downloads`, `GET /stripe-downloads/{jobId}`, *depuis la v0.20.0*) — une clé `read` aussi, sur le `GET` —, la création de groupes du plan (`POST /accounts/groups`, *depuis la v0.20.0*), qui se fait dans l'interface web, la pose en lot des codes TVA par défaut (`POST /accounts/vat-defaults`, *depuis la v0.27.0*), qui se fait aussi dans l'interface web, et l'export de souveraineté (`GET /exports/global.zip`, *depuis la v0.26.0*) — une clé `read` aussi ; l'export se télécharge dans l'interface web. Message : « Opération réservée à une session ouverte dans le navigateur ; une clé d'API ne peut pas l'effectuer. » *(jusqu'à la v0.17.4 : « … Utilisez l'interface web. »)*. Voir §4. |
| `400` | `VALIDATION_ERROR` | Corps de requête invalide (champ manquant, valeur hors limites, …). *Depuis la v0.27.0*, aussi un paramètre de requête mal formé ou répété de `GET /vat-returns/{id}/settlement`, et le corps de `POST`/`DELETE /vat-returns/{id}/settlement`, toujours en JSON (§ « Comptabiliser un décompte »). |
| `400` | `INACTIVE_OR_INVALID_ACCOUNTS` | Un compte référencé est inconnu, archivé, d'une autre company ou d'un mauvais type (par exemple un compte de charge qui n'est pas de charge) ; anti-énumération : le compte n'est pas nommé. Un compte **désigné dans les réglages de facturation** — et non choisi dans la requête — qui n'a plus le type de son réglage rend `DESIGNATED_ACCOUNT_WRONG_TYPE`, qui le nomme *(depuis la v0.17.7)* ; absent ou archivé, il reste ici. |
| `400` | `ACCOUNT_NOT_POSTABLE` | Un compte de la company, **actif**, n'est **pas imputable** — compte de regroupement, de résultat ou de clôture, ou un compte miroir (*depuis la v0.23.0*). `details.rejected[{accountId, accountNumber}]` nomme chaque compte refusé, classés selon l'ordre de chaîne de leur numéro (`"10000"` avant `"2000"`), puis par identifiant. Rendu par `POST /journal-entries`, `PUT /journal-entries/{id}` (depuis la v0.13.0 — un compte devenu non imputable est refusé même sur une ligne inchangée), `POST /opening-balances`, `POST /invoices/{id}/settlements` (compte interne), `POST /supplier-invoices`, `PUT /supplier-invoices/{id}`, `POST /imported-supplier-invoices/{id}/complete` et `POST /supplier-invoices/{id}/validate` (compte de charge — *depuis la v0.17.0*, la validation le rejuge), `POST /supplier-invoices/{id}/pay` (compte interne), `POST /reconciliation/manual` et `POST /reconciliation/split` (compte de contrepartie), `POST /reconciliation/rules` et `PATCH /reconciliation/rules/{id}` (compte de contrepartie — au `PATCH`, seulement si le compte change ou si la règle est réactivée), `POST /bank-accounts`, `PUT /bank-accounts/{id}` et `PATCH /bank-accounts/{id}` (compte comptable lié — au `PUT` et au `PATCH`, seulement s'il change). Rendu aussi, avec le même détail, par `POST /invoices/{id}/validate` (créance, ou TVA due si la facture en porte) et `POST /supplier-invoices/{id}/validate` (compte créanciers, ou TVA récupérable si la facture en porte — *jusqu'à la v0.17.0*, par la création et la complétion, qui ne lisent plus les comptes désignés) quand un compte **désigné dans les réglages de facturation** est devenu non imputable depuis sa désignation : le message renvoie alors à *Administration → Facturation*, où un administrateur doit le remplacer (depuis la v0.13.0 ; ce refus vient après tous les autres, exercice compris, et *depuis la v0.17.7* après `DESIGNATED_ACCOUNT_WRONG_TYPE`). Dans `failed[]` de `POST /reconciliation/accept`, le même code et le même détail pour une proposition `split` ou `rule`. Un compte à la fois inconnu, archivé ou d'un mauvais type **et** non imputable rend `INACTIVE_OR_INVALID_ACCOUNTS` — sauf un compte désigné des réglages de facturation, de la company et actif, mais d'un mauvais type, qui rend `DESIGNATED_ACCOUNT_WRONG_TYPE` —, et un compte archivé ou invalide sur une autre ligne de la même écriture prime lui aussi sur un compte non imputable. *(Depuis la v0.13.0 ; ces refus rendaient auparavant `INACTIVE_OR_INVALID_ACCOUNTS`.)* |
| `400` | `DESIGNATED_ACCOUNT_WRONG_TYPE` | `POST /invoices/{id}/validate` (créance, ou TVA due si la facture en porte) et `POST /supplier-invoices/{id}/validate` (compte créanciers, ou TVA récupérable si la facture en porte) : un compte **désigné dans les réglages de facturation**, de la company et actif, n'a plus le type que son réglage exige — retypé dans le plan comptable après sa désignation (créance et TVA récupérable : `Asset` ; TVA due et créanciers : `Liability`). Rien n'est écrit, aucun numéro n'est attribué. `details.rejected[{accountId, accountNumber, setting, expectedType, actualType}]`, `setting` parmi `receivable`, `vatPayable`, `payable`, `vatRecoverable`, les types en valeurs de l'API (`Asset`, `Liability`, `Revenue`, `Expense`), classés selon l'ordre de chaîne de leur numéro (`"10000"` avant `"2000"`), puis par identifiant, puis par réglage dans l'ordre de la liste ci-dessus (`receivable`, `vatPayable`, `payable`, `vatRecoverable`, qui n'est pas l'ordre alphabétique) ; un même compte faux pour deux réglages y figure deux fois. Le `message` nomme chaque compte, son réglage et les deux types, puis dit qu'un administrateur doit corriger le réglage dans *Administration → Facturation*. **Ordre** des refus des comptes désignés : absent ou archivé (`INACTIVE_OR_INVALID_ACCOUNTS`) → type (`DESIGNATED_ACCOUNT_WRONG_TYPE`, tous les comptes de mauvais type) → imputabilité (`ACCOUNT_NOT_POSTABLE`) ; un compte à la fois retypé et non imputable n'est nommé que par ce refus-ci. *(Depuis la v0.17.7 : changement de contrat — une validation qui réussissait sur un tel compte rend désormais ce refus.)* **`POST /invoices/{id}/write-off`** ne rend **plus** ce refus *(depuis la v0.29.0 : changement de contrat, levé ; il avait été ajouté à la v0.18.0)* : la TVA d'un escompte ou d'une perte se corrige sur le compte de TVA de la vente, contre-passé tel qu'il est. Le `message` dit toujours qu'un administrateur doit corriger le réglage ; sa dernière phrase dit « l'opération pourra être relancée telle quelle » *(depuis la v0.18.0 ; « la validation » jusqu'à la v0.17.8)*, sur les trois routes. ⚠️ **Rôle de la TVA due** *(depuis la v0.29.0)* : à la validation d'une facture **codée** (année assujettie en méthode effective et en contre-prestations convenues) qui porte de la TVA, le compte de TVA due désigné doit aussi porter le **rôle** `VatPayable` au plan comptable ; sinon (aucun rôle, ou le rôle d'une TVA étrangère) ce même refus. `details.rejected[{accountId, accountNumber, setting, expectedType, actualType, expectedRole?, actualRole?}]` : les deux derniers champs, **facultatifs**, n'apparaissent que pour ce refus de rôle — `expectedRole` (`"VatPayable"`) et `actualRole` (le rôle porté, `null` sans rôle) ; un refus de type ne les porte pas. **Ordre** : le refus de rôle vient après les contrôles de code de la validation et avant l'exercice, la numérotation et les refus des comptes désignés de l'écriture, `INACTIVE_OR_INVALID_ACCOUNTS` excepté (un compte absent ou archivé n'est pas jugé ici et garde ce refus) ; un compte sans rôle et non imputable est nommé par le refus de rôle, non par `ACCOUNT_NOT_POSTABLE`. Le `message` nomme le compte et dit qu'il ne porte pas le rôle de TVA due ; sa dernière phrase, quand tous les comptes refusés le sont pour leur rôle, conseille de désigner un compte de passif qui porte le rôle de TVA due ou de rendre ce rôle au compte ; un refus de type, ou une liste qui mêle les deux, garde la phrase du type. |
| `400` | `NUMBER_FORMAT_UNRENDERABLE` | `POST /invoices/{id}/validate` et `POST /credit-notes` : le numéro de la pièce ne peut pas être produit par le format des réglages de facturation. Rien n'est écrit, aucun numéro n'est consommé. `details` : `document` (`invoice` \| `credit_note`) et `cause` — `too_long` (rendu de plus de 64 **octets** — une lettre accentuée en compte deux, « – » ou « € » trois, un emoji quatre : un nom d'exercice long sous `{FY}`), `brace_in_fiscal_year_name` (le nom de l'exercice porte une accolade et le format le reprend), `duplicate` (numéro déjà attribué dans la société : format sans compteur, sans exercice sur deux exercices, `{YEAR}` pour deux exercices commençant la même année, numéro attribué sous un format précédent, ou facture émise ailleurs ; *depuis la v0.32.0*, `details.number` et le `message` nomment ce numéro), `invalid_format` (format enregistré illisible, posé hors de l'application). Le `message` nomme le format et l'exercice et dit qu'un administrateur doit corriger, et où. Réessayer tel quel rend le même refus. *(Depuis la v0.17.7 ; jusqu'à la v0.17.6, ces cas rendaient `500 INTERNAL_ERROR`, ou `409 RESOURCE_CONFLICT` pour un numéro déjà attribué.)* Le refus d'un format **sans compteur** à l'enregistrement (`PUT /company/invoice-settings`, `400 VALIDATION_ERROR`) n'est pas décrit ici : route d'administration, fermée aux clés. |
| `400` | `VAT_RATE_NOT_VALID_AT_DATE` | `POST /invoices`, `PUT /invoices/{id}`, `POST /invoices/{id}/validate` (date de la facture), `POST /credit-notes` (date de la facture créditée, un taux désactivé depuis la validation compris), `POST /products`, `PUT /products/{id}` (non échu au jour de Zurich) : un taux de TVA n'est pas en vigueur à la date qui le juge — échu, futur, désactivé ou inconnu de la société. Rien n'est écrit. `details { date, rates, basis }` : `date` en ISO, `rates` les taux refusés en chaînes d'au moins deux décimales, `basis` parmi `documentDate`, `invoiceDate`, `today`. Le `message` dit la date au format suisse et le remède. ⚠️ *(Depuis la v0.27.0, [#395](https://github.com/guycorbaz/kesh/issues/395) : changement de contrat — un taux actif à une autre date était accepté, un taux inconnu rendait `400 VALIDATION_ERROR`.)* Détail : § *Le taux de TVA à la date du document*. |
| `400` | `VAT_CODE_REQUIRED` | *Depuis la v0.29.0.* `POST /invoices/{id}/validate` d'une facture datée d'une année assujettie en méthode effective, en contre-prestations convenues (et, ⚠️ depuis la v0.32.0, reçues), ou, ⚠️ depuis la v0.32.0, en TDFN ou au taux forfaitaire en contre-prestations convenues : une ligne chiffrée n'a pas de code TVA. `details.lines: [ { position, proposedVatCodeId, proposedSource } ]` (la proposition du moment, que le serveur n'applique pas). Rien n'est écrit, aucun numéro consommé. Détail : § *Les factures client codées*. |
| `400` | `VAT_SALE_CODE_EXPECTED` | *Depuis la v0.29.0.* `POST`/`PUT /invoices` (ligne), `POST /invoices/{id}/validate`, `POST`/`PUT /products` : le code n'est pas un code de vente ou hors champ suisse (achat, correction, acquisition, diminution, autre juridiction). `details { line?, vatCodeId }`. |
| `400` | `INVOICE_LINE_PRODUCT_NOT_FOUND` | *Depuis la v0.29.0.* `POST`/`PUT /invoices` : `productId` d'une ligne inconnu ou d'une autre société (même réponse). `details { line, productId }`, première ligne refusée. |
| `400` | `PRICE_TYPE_NOT_SERVED` | *Depuis la v0.29.0.* `priceType` (ligne de facture, article) ou `defaultProductPriceType` (réglages) à `gross` : les prix saisis TVA comprise ne sont pas encore pris en charge. `details { line?, priceType: "gross" }`. |
| `400` | `CONTACT_VAT_NUMBER_INVALID` | *Depuis la v0.29.0.* `POST`/`PUT /contacts` : `vatNumber` mal formé (numéro suisse : forme ou chiffre de contrôle ; autre : 2 à 20 lettres ou chiffres). `details { field: "vatNumber", reason }`, `reason` parmi `swiss_format` et `foreign_format` ; le `message` est celui de la cause, dans la langue de l'installation. |
| `400` | `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` et `PATCH /bank-accounts/{id}` (lien) : le compte comptable lié est le **compte débiteurs** ou le **compte créanciers** désigné dans les réglages de facturation — chaque encaissement ou paiement par ce compte bancaire écrirait une écriture nulle. `details` : `accountId`, `accountNumber`, `claim` (`receivable` \| `payable`). Au `PUT` et au `PATCH`, seulement si le compte lié **change** : un compte bancaire déjà lié ainsi reste modifiable dans ses autres champs. Vient après le `409` de version et après `ACCOUNT_NOT_POSTABLE`. *(Depuis la v0.13.0.)* |
| `400` | `CARD_NUMBER_NOT_ALLOWED` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : le nom, la description ou les quatre chiffres (`cardLast4`) d'une carte portent un numéro de carte complet ; `POST /onboarding/bank-account` : le nom de la banque ou la description — Kesh ne garde que les quatre derniers chiffres. `details.field` (`bankName` \| `description` \| `cardLast4`). Forme reconnue : note ¹² du §7. *(Depuis la v0.17.6.)* |
| `400` | `CREDIT_CARD_LEDGER_MUST_BE_LIABILITY` | `POST /bank-accounts`, `PUT` et `PATCH /bank-accounts/{id}` : une carte de crédit sans compte lié, ou liée à un compte qui n'est pas un passif. `details.accountId` (`null` sans lien), `details.allowedTypes` = `["Liability"]`. *(Depuis la v0.17.6.)* |
| `400` | `CREDIT_CARD_FIELD_NOT_ALLOWED` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : IBAN, QR-IBAN ou `isPrimary` fourni pour une carte de crédit. `details.field`. *(Depuis la v0.17.6.)* |
| `400` | `BANK_ACCOUNT_FIELD_NOT_ALLOWED` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : `cardLast4` fourni pour un compte bancaire. `details.field = "cardLast4"`. *(Depuis la v0.17.6.)* *depuis la v0.20.0* : aussi `qrIban` ou `isPrimary` pour un compte de prestataire (PayPal, Stripe, Wise), et `journalAccountId` au `PATCH /bank-accounts/{id}` d'un compte de prestataire. |
| `400` | `BANK_ACCOUNT_KIND_IMMUTABLE` | `PUT /bank-accounts/{id}` : `accountKind` différent du type du compte — un compte ne change pas de type. *(Depuis la v0.17.6.)* |
| `400` | `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` | `POST /invoices/{id}/settlements` : règlement d'une facture client par virement sur une carte de crédit ; `POST /reconciliation/accept` (`failed[]`, `200`) : proposition `invoice` ou `invoice_group` sur une transaction de carte. Rien n'est écrit. `details.bankAccountId`. *(Depuis la v0.17.6 ; la réconciliation, depuis la v0.29.0.)* |
| `400` | `PROVIDER_LEDGER_REQUIRED` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : un compte de prestataire (PayPal, Wise, Stripe) sans compte du plan lié. *(depuis la v0.20.0.)* |
| `400` | `PROVIDER_FEE_ACCOUNT_INVALID` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : compte de frais d'un compte de prestataire (PayPal, Wise, Stripe) absent ou inactif, non imputable, pas une charge, ou d'une autre devise que CHF et celle du solde. `details: { accountId, reason }`. *(depuis la v0.20.0.)* |
| `400` | `VALIDATION_ERROR` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : réglages de plusieurs prestataires (`paypal`, `wise`, `stripe`) posés ensemble — un compte bancaire n'est le solde que d'un seul prestataire. *(depuis la v0.20.0.)* |
| `409` | `PROVIDER_CURRENCY_DUPLICATE` | `POST /bank-accounts`, `PUT /bank-accounts/{id}`, `POST /paypal-imports`, `POST /wise-imports`, `POST /stripe-imports` : le compte du prestataire (même prestataire, même libellé) a déjà un compte bancaire dans cette devise. `details: { account, currency, bankAccountId }`. *(depuis la v0.20.0.)* |
| `409` | `PROVIDER_ACCOUNT_IN_USE` | `PUT /bank-accounts/{id}` : retirer les réglages, changer le libellé, le compte du plan ou le prestataire d'un compte de prestataire (PayPal, Wise, Stripe) qui porte des transactions. `details.bankAccountId`. *(depuis la v0.20.0.)* Aussi : poser des réglages de prestataire sur un compte bancaire ordinaire qui porte une transaction ou un lot de paiement, quel que soit leur statut *(depuis la prochaine release planifiée)*. |
| `409` | `VAT_CODE_DUPLICATE` | `POST /vat-codes`, `PUT /vat-codes/{id}` : le code est déjà pris dans la société — sans égard à la casse ni aux espaces de fin (`tva` heurte `TVA`). `details.code`. *(depuis la v0.27.0.)* |
| `409` | `VAT_CODE_IN_USE` | `DELETE /vat-codes/{id}` d'un code employé, ou `PUT /vat-codes/{id}` qui change le genre, le chiffre, la catégorie, les méthodes ou, *depuis la v0.32.0*, l'activité (`activityId`) d'un code employé (le code, le libellé, la part déductible, l'état actif et les équivalences restent modifiables ; un code employé se désactive). `details.id`. *(depuis la v0.27.0.)* Employé : équivalent d'un autre code, ou, *depuis la v0.27.0*, posé sur une ligne d'écriture ou code par défaut d'un compte, et, *depuis la v0.29.0*, posé sur un article ou sur une ligne de facture, d'avoir ou de facture fournisseur — y compris un emploi posé pendant le `DELETE`. |
| `400` | `VAT_ACTIVITY_INVALID` | `POST`/`PUT /vat-activities…` : numéro qui n'a pas la forme d'un `activityID`, code technique inconnu de la norme, libellé vide ou de plus de 128 caractères. `details { field, reason }` (`invalid_format`, `unknown_technical_id`, `label_required`, `label_too_long`). *(depuis la v0.32.0.)* |
| `409` | `VAT_ACTIVITY_DUPLICATE` | `POST`/`PUT /vat-activities…` : numéro déjà pris dans la société. `details.activityNumber`. *(depuis la v0.32.0.)* |
| `404` | `VAT_ACTIVITY_NOT_FOUND` | Routes `/vat-activities/{id}…` : activité absente ou d'une autre société. `POST`/`PUT /journal-entries`, `PATCH …/line-attributes` : `vat.activityId` d'une ligne absent ou d'une autre société, `details: { line, id }`. *(depuis la v0.32.0.)* |
| `409` | `VAT_ACTIVITY_IN_USE` | `DELETE /vat-activities/{id}` d'une activité employée par un code TVA ou, depuis la v0.32.0, par une ligne d'écriture de la société (y compris un emploi posé pendant le `DELETE`), ou `PUT` qui change son numéro. `details.id`. *(depuis la v0.32.0.)* |
| `400` | `VAT_NET_RATE_INVALID` | `PUT /vat-activities/{id}/net-rates/{year}` : méthode autre que `net_tax_rate` ou `flat_rate`, taux nul, négatif ou supérieur à 100, ou de plus de deux décimales. `details { field, reason }` (`method_invalid`, `rate_out_of_range`, `rate_too_precise`). *(depuis la v0.32.0.)* |
| `400` | `VAT_NET_RATE_TECHNICAL_MISMATCH` | `PUT /vat-activities/{id}/net-rates/{year}` d'un code technique dont le taux n'est pas celui de la norme, ou `PUT /vat-activities/{id}` qui passe à un code technique alors qu'un taux existant en diffère. `details { activityNumber, expectedRate, rate }` (chaînes décimales en pour-cent, `"3.00"`). *(depuis la v0.32.0.)* |
| `409` | `VAT_FORM_UNAVAILABLE` | `GET /vat-periods/{year}`, `GET /vat-periods/{year}/{period}/form` (et son export, la concordance `…/concordance` et le fichier XML `…/xml`) : le formulaire de décompte n'est pas servi. `details: { reason, year, period }`, `reason` : `year_not_set`, `not_registered`, `method_not_served` (avec `details.method` ; ⚠️ *depuis la v0.32.0*, pour le seul taux forfaitaire : une année en TDFN est servie) ou `consideration_not_served` (*depuis la v0.32.0*, pour la seule TDFN selon les contre-prestations reçues) ; § 7, note ¹ᵉ. *(depuis la v0.27.0.)* |
| `400` | `VAT_TRANSITION_NOT_APPLICABLE` | `POST /vat-transitions/{year}` : aucune transition convenu ↔ reçu ne se confirme pour l'année. `details { reason }` (`year_not_set`, `previous_year_not_set`, `same_consideration`, `method_not_served`, `not_registered_at_date`). *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_NOT_YET_DUE` | `POST /vat-transitions/{year}` avant le 1er janvier de l'année. `details { year, entryDate }`. *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_ALREADY_POSTED` | `POST /vat-transitions/{year}` : une transition est déjà active pour l'année ; la contre-passer d'abord. `details { year, entries }`. *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_PROPOSAL_CHANGED` | `POST /vat-transitions/{year}` : la proposition a changé depuis sa lecture (empreinte différente). `details { year }`. *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_OUT_OF_ORDER` | `POST /vat-transitions/{year}` : la transition de `blockingYear`, qui concerne aussi les `pieces`, se traite d'abord. `details { year, blockingYear, reason, pieces }`, `reason` `earlier_transition_pending` ou `later_transition_posted`. *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_POSTED_FOR_PIECE` | Dévalidation, annulation ou repassage en brouillon d'une pièce dont une écriture de transition convenu ↔ reçu est vivante (ou, retouchée, contribue encore au différé), ou avoir que Kesh écrirait sans code TVA. `details { pieceKind, pieceId, journalEntryIds }`. Aussi un règlement, un solde ou un avoir daté d'avant la transition de sa facture (`409`, ou `failed[]` au rapprochement) ; `details` porte alors en plus `pieceLabel` et `notBefore`. *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_ENTRY_SETTLED` | `POST /journal-entries/{id}/reverse` d'une écriture de transition convenu ↔ reçu dont la facture a été réglée, soldée, annulée ou reprise depuis. `details { pieceKind, pieceId, pieceLabel, direction, entryDate, period, vat, since }` ; levé par le corps `{ "acknowledgeSettledTransition": true }` (§ « Transition convenu ↔ reçu »). Rien n'est écrit. *(depuis la v0.32.0.)* |
| `409` | `VAT_STATUS_TO_CONFIRM` | `POST /invoices/{id}/validate` avec `{ "acknowledgeVatStatus": false }` : la facture porte de la TVA à une date sans inscription, ou l'année de sa date n'est pas réglée. `details { reason, year, vatAmount }`. Levé par `true`. Sans le booléen, un avertissement de `warnings`, non un refus. Rien n'est écrit. *(depuis la v0.32.0.)* |
| `409` | `VAT_TRANSITION_ENTRY` | `PUT` et `DELETE /journal-entries/{id}`, `PATCH /journal-entries/{id}/line-attributes` (attributs de TVA compris), les lots du recodage et de l'appariement (par élément, `failed[]`) d'une écriture de transition convenu ↔ reçu : elle ne se modifie ni ne se supprime, elle se contre-passe ; les attributs de TVA de sa contre-passation ne se recodent pas non plus. Aussi `POST /journal-entries/{id}/reverse-at-next-fiscal-year-start` : elle se contre-passe à sa propre date. *(depuis la v0.32.0.)* |
| `404` | `VAT_PERIOD_NOT_FOUND` | `GET /vat-periods/{year}/{period}/form` (et son export, et `…/concordance`, et `…/xml`) : numéro de période illisible ou hors de 1 au nombre de périodes de la périodicité de l'année. `details: { year, period, periodicity, count }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_XML_SUBMISSION_TYPE_NOT_SERVED` | `GET /vat-periods/{year}/{period}/xml?submissionType=3` : la concordance annuelle (un delta contre les décomptes déposés) ne se tire pas du grand livre d'une période ; elle se produit depuis la concordance annuelle (§ « La concordance annuelle »). Contrôlé avant l'année. `details: { submissionType: 3, reason: "needs_filed_returns", annualReconciliation? }` (`annualReconciliation`, la route de la concordance de l'année du chemin, *depuis la v0.27.0*). *(depuis la v0.27.0.)* |
| `409` | `VAT_XML_FORM_NOT_FILEABLE` | `GET /vat-periods/{year}/{period}/xml` : le formulaire porte au moins un avertissement bloquant (ligne non comptée). `details: { warnings: [{ code, title, lineId, count }] }`, une entrée par code. *(depuis la v0.27.0.)* |
| `422` | `VAT_XML_REJECTED` | `GET /vat-periods/{year}/{period}/xml` : le fichier ne peut pas être produit ; tous les refus réunis, ceux de Kesh (`KESH_AMOUNT_NOT_IN_CENTS`, `KESH_RATE_NOT_IN_HUNDREDTHS`, `KESH_UID_FORMAT`) ou, s'il n'y en a pas, ceux du contrôle de l'AFC (`FORM`, `TVA-0005`, `TVA-0006`, `TVA-0007`, `UID_CHECK_DIGIT`, `ACTIVITY_ID`, `SIMPLE_METHOD_BEFORE_2025`, `DUPLICATE_RATE`, `CALCULATION_OVERFLOW`). `details: { errors: [{ code, message, params }], warnings: [...] }`. *(depuis la v0.27.0.)* |
| `404` | `VAT_RETURN_NOT_FOUND` | `/vat-returns/{id}…` : décompte inconnu ou d'une autre société. `details { vatReturnId }`. *(depuis la v0.27.0.)* *Depuis la v0.27.0*, aussi en `200`, élément de `failed[]` de `POST /reconciliation/accept`, proposition `vat_liability` : la cible est inconnue ou d'une autre société, `details: null`. |
| `409` | `VAT_RETURN_ALREADY_FILED` | `POST /vat-returns` : la période a déjà une version déposée ; `POST /vat-returns/{id}/file` : le décompte n'est plus un brouillon, ou une autre version de la période est déposée. `details { existingId, status, revision }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_DRAFT_EXISTS` | `POST /vat-returns` : un brouillon existe déjà pour la période. `details { existingId }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_PERIOD_NOT_ENDED` | `POST /vat-returns`, `POST /vat-returns/{id}/file` : la période n'est pas terminée. `details { year, period, till }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_STALE` | `POST /vat-returns/{id}/file` : le brouillon diffère du grand livre (accusable : `acknowledgeable: true`, levé par `acknowledgeStale: true`) ou du réglage de l'année, changé ou supprimé depuis le brouillon (refus de certitude : `acknowledgeable: false`, `reason.code` `settings_changed`). `details` : les écarts (§ « Les décomptes déposés ») ; pour une concordance annuelle, aussi `basisChanged` et `blocking` (§ « La concordance annuelle »). *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_IMMUTABLE` | `DELETE /vat-returns/{id}` d'un décompte qui n'est pas un brouillon. `details { status }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_NOT_FILED` | `POST /vat-returns/{id}/documents` sur un brouillon : une pièce ne se joint pas à un brouillon (elle se joint à un décompte déposé, rouvert ou remplacé). `details { vatReturnId, status }`. *(depuis la v0.27.0.)* *Depuis la v0.27.0*, aussi `GET` et `POST /vat-returns/{id}/settlement` d'un décompte qui n'est pas déposé en l'état et n'a jamais été comptabilisé (`status` : `draft`, `reopened` ou `superseded`), et `PUT /vat-returns/{id}/payment` et `GET /vat-returns/{id}/payment/proposal` d'un brouillon (`status: "draft"`) ; le message dit la règle de la route : « seul un décompte déposé se comptabilise » pour la comptabilisation d'un brouillon — et, pour une version rouverte, « ce décompte est rouvert … préparez puis déposez son rectificatif, c’est lui qui se comptabilise », pour une version remplacée, « … c’est le rectificatif déposé qui se comptabilise » (le message suit `status`) —, « ce décompte est un brouillon : une pièce ne se joint qu’à un décompte déposé » pour la pièce d’un brouillon, « ce décompte est un brouillon : sa référence de paiement et son montant se posent une fois déposé » pour le paiement d’un brouillon (même code, un message par route et, pour la comptabilisation, par statut). Aussi en `200`, élément de `failed[]` de `POST /reconciliation/accept`, proposition `vat_liability` visant un brouillon, `details { vatReturnId }`. |
| `409` | `VAT_RETURN_ALREADY_SETTLED` | `POST /vat-returns/{id}/settlement` : le décompte porte déjà une écriture de décompte (même remplacé depuis). `details { entryId }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_NOT_SETTLED` | `DELETE /vat-returns/{id}/settlement` : le décompte n'est pas comptabilisé. `details {}`. *(depuis la v0.27.0.)* |
| `409` | `VAT_SETTLEMENT_PAID` | `DELETE /vat-returns/{id}/settlement` : le paiement du décompte est rapproché. `details { paymentEntryId }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_SETTLEMENT_LATER_VERSION_SETTLED` | `DELETE /vat-returns/{id}/settlement` : une version plus récente de la période est comptabilisée ; on annule d'abord la dernière. `details { returnId, revision }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_SETTLEMENT_METHOD_NOT_SERVED` | `GET` et `POST /vat-returns/{id}/settlement` d'un décompte en méthode des taux de la dette fiscale nette ou des taux forfaitaires. `details { method }`. *(depuis la v0.27.0.)* |
| `400` | `VAT_SETTLEMENT_ACCOUNT_MISSING` | `POST /vat-returns/{id}/settlement` : aucun compte actif, imputable, de rôle *Décompte TVA* et du bon type. `details {}`. *(depuis la v0.27.0.)* Aussi en `200`, élément de `failed[]` de `POST /reconciliation/accept`, proposition `vat_liability` (même cause, `details: null`). |
| `400` | `VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID` | `POST /vat-returns/{id}/settlement` : le compte d'arrondi reçu ne convient pas. `details { accountId, reason }`, `reason` : `unknown`, `archived`, `mirror`, `not_postable`, `foreign_currency`, `vat_role`, `settlement_role`, `in_movement`. *(depuis la v0.27.0.)* |
| `400` | `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING` | `POST /vat-returns/{id}/settlement` : l'arrondi aux 5 centimes laisse un écart, et ni compte reçu ni compte de différences d'arrondi utilisable. `details {}`. *(depuis la v0.27.0.)* |
| `409` | `VAT_SETTLEMENT_DATE_UNAVAILABLE` | `POST /vat-returns/{id}/settlement` sans `date` : aucune date proposable après la fin de la période. `details {}`. *(depuis la v0.27.0.)* |
| `409` | `VAT_SETTLEMENT_NOTHING_TO_POST` | `POST /vat-returns/{id}/settlement` : le delta est nul. `details {}`. *(depuis la v0.27.0.)* |
| `409` | `VAT_SETTLEMENT_PROPOSAL_CHANGED` | `POST /vat-returns/{id}/settlement` : la proposition recalculée au moment d'écrire n'est plus celle qui a été vue (`fingerprint`, ou date proposée changée entre-temps). `details { proposal }` (la nouvelle proposition). *(depuis la v0.27.0.)* |
| `409` | `OWNED_BY_VAT_RETURN` | `PUT`, `DELETE /journal-entries/{id}`, `POST /journal-entries/{id}/reverse`, et un attribut de TVA de `PATCH …/line-attributes` (et du lot du recodage) sur l'écriture de décompte d'un décompte de TVA : elle se corrige par l'annulation de la comptabilisation. Aussi un attribut de TVA sur l'une des deux écritures d'une comptabilisation annulée (l'écriture contre-passée, sa contre-passation). `details { documentId, documentNumber }` (`documentId` = le décompte), aussi dans `failed[]` du lot du recodage (le lot de l'appariement refuse ces écritures `VAT_PAIRING_NO_LONGER_MATCHES`). *(depuis la v0.27.0.)* |
| `400` | `VAT_RF_REFERENCE_INVALID` | `PUT /vat-returns/{id}/payment`, `POST /vat-instalments` et `PUT /vat-instalments/{id}` (depuis la v0.32.0) : la référence RF n'est pas une référence ISO 11649. `details { reason }`, `reason` : `format`, `length`, `check_digits`, `checksum`. *(depuis la v0.27.0.)* |
| `404` | `VAT_INSTALMENT_NOT_FOUND` | `PUT` et `DELETE /vat-instalments/{id}` : l'acompte n'existe pas ou appartient à une autre société. `details { vatInstalmentId }`. Aussi en `200`, élément de `failed[]` de `POST /reconciliation/accept`, cible `vat_instalment`, `details: null`. *(depuis la v0.32.0.)* |
| `409` | `VAT_INSTALMENT_PAID` | `PUT /vat-instalments/{id}` (échéance, montant ou référence) et `DELETE /vat-instalments/{id}` : le paiement de l'acompte est rapproché ; seule sa note se modifie, il ne se supprime pas. `details { vatInstalmentId, paymentEntryId }`. Aussi en `200`, élément de `failed[]` de `POST /reconciliation/accept`, cible `vat_instalment` : l'acompte a déjà un paiement accepté, mêmes `details`. *(depuis la v0.32.0.)* |
| `409` | `VAT_INSTALMENT_SEQUENCE_TAKEN` | `POST /vat-instalments` : l'année porte déjà un acompte de cette séquence. `details { year, sequence, existingId }`. *(depuis la v0.32.0.)* |
| `409` | `VAT_RETURN_PAID` | `PUT /vat-returns/{id}/payment` : le paiement du décompte est rapproché ; sa référence et son montant ne se changent plus. `details { paymentEntryId }`. *(depuis la v0.27.0.)* Aussi en `200`, élément de `failed[]` de `POST /reconciliation/accept`, proposition `vat_liability` : le décompte a déjà un paiement accepté (un seul par décompte), `details { vatReturnId, paymentEntryId }`. |
| `200` (`failed[]`) | `VAT_PAYMENT_NOT_CONFIRMED` | `POST /reconciliation/accept`, proposition `vat_liability` : le montant à payer du décompte n'est pas confirmé (`PUT /vat-returns/{id}/payment`). `details { vatReturnId }`. *(depuis la v0.27.0.)* |
| `200` (`failed[]`) | `VAT_RETURN_NOTHING_DUE` | `POST /reconciliation/accept`, proposition `vat_liability` : le montant confirmé du décompte est nul, il n'y a rien à payer. `details { vatReturnId }`. *(depuis la v0.27.0.)* |
| `200` (`failed[]`) | `VAT_LIABILITY_NO_LONGER_MATCHES` | `POST /reconciliation/accept`, proposition `vat_liability` : la note recalculée au moment de l'acceptation est nulle — la référence ou le montant confirmés ont changé depuis la proposition ; Kesh n'accepte que ce qu'il aurait proposé. `details { target { kind, id }, rfReference, amountDue }`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_SUPERSEDED_MISSING` | `PUT /vat-returns/{id}/payment`, `GET /vat-returns/{id}/payment/proposal` : un rectificatif dont la version remplacée manque (un invariant rompu) n'a pas de montant à comparer. `details { vatReturnId }`. *(depuis la v0.27.0.)* |
| `413` | `VAT_DOCUMENT_TOO_LARGE` | `POST /vat-returns/{id}/documents` : la pièce dépasse 10 Mio. `details { maxBytes }`. *(depuis la v0.27.0.)* |
| `400` | `VAT_DOCUMENT_INVALID_TYPE` | `POST /vat-returns/{id}/documents` : le contenu ne correspond pas au genre (jugé aux octets). `details { kind, detected }`. *(depuis la v0.27.0.)* |
| `404` | `VAT_RETURN_DOCUMENT_NOT_FOUND` | `GET /vat-returns/{id}/documents/{docId}` : pièce inconnue, d'un autre décompte ou d'une autre société. `details { vatReturnId, documentId }`. *(depuis la v0.27.0.)* |
| `410` | `VAT_RETURN_DOCUMENT_GONE` | `GET /vat-returns/{id}/documents/{docId}` : le fichier de la pièce est absent du dossier des documents ou n'a plus l'empreinte conservée. `details { documentId }`. *(depuis la v0.27.0.)* |
| `400` | `INVOICE_EXTERNAL_NUMBER_INVALID` | `POST /invoices` avec `external` : le numéro est vide, dépasse 64 caractères, porte un caractère invisible, un chiffre autre que 0 à 9 ou un signe que la QR-facture refuse ou que son code remplace. Rien n'est créé. Aucun `details` : le message dit la règle. |
| `409` | `INVOICE_EXTERNAL_NUMBER_TAKEN` | `POST /invoices` avec `external` : le numéro est celui d'une facture de Kesh, ou d'une autre demande. Rien n'est créé. `details { invoiceId }`. La même demande rend `200`, § « Enregistrer une facture émise ailleurs ». |
| `409` | `INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE` | `POST /invoices` avec `external` : le format de Kesh attribuerait ce numéro à une prochaine facture. Rien n'est créé. `details { number, format }`. |
| `400` | `INVOICE_EXTERNAL_VAT_MISMATCH` | `POST /invoices` avec `external`, `POST /invoices/{id}/validate` : la TVA de l'original s'écarte trop de celle des lignes. Vérifiez d'abord `vatRounding`, puis les taux. `details { totalInclVat, computedTotal, vatTotal, computedVat }`. |
| `400` | `INVOICE_EXTERNAL_TOTAL_MISMATCH` | Mêmes routes : le total de l'original s'écarte de plus de 5 centimes de celui des lignes. Mêmes `details`. |
| `400` | `INVOICE_ORIGINAL_PDF_INVALID` | `PUT /invoices/{id}/original-pdf` : le fichier n'est pas un PDF (jugé aux octets). Aucun `details`. |
| `409` | `INVOICE_ORIGINAL_PDF_EMAILED` | `PUT /invoices/{id}/original-pdf` : Kesh a déjà envoyé la facture par e-mail ; le PDF envoyé reste celui de la facture. Aucun `details`. |
| `409` | `INVOICE_ORIGINAL_PDF_DIFFERENT` | `PUT /invoices/{id}/original-pdf` : la facture a déjà un autre PDF, et `replace=true` n'est pas donné. Aucun `details`. |
| `409` | `INVOICE_PDF_NOT_FROZEN` | `GET /invoices/{id}/pdf?freeze=false` *(depuis la v0.32.0)* : la facture validée n'a pas encore de PDF figé, et rien n'a été écrit ; `POST /invoices/{id}/pdf/refreeze` : rien à refiger. Aucun `details`. |
| `409` | `INVOICE_ORIGINAL_PDF_MISSING` | `POST /invoices/{id}/pdf/refreeze` : le PDF d'origine est perdu et ne se refait pas ; `GET /invoices/{id}/pdf`, `POST /invoices/{id}/send-email` : la facture a été émise hors de Kesh et n'a pas de PDF, ou son original s'est détaché à une correction : joignez-le. Aucun `details`. |
| `404` | `JOURNAL_ENTRY_DOCUMENT_NOT_FOUND` | `GET` et `DELETE /journal-entry-documents/{docId}`, `POST …/attach` : pièce inconnue ou d'une autre société. `details { documentId }`. *(depuis la v0.32.0.)* |
| `410` | `JOURNAL_ENTRY_DOCUMENT_GONE` | `GET /journal-entry-documents/{docId}` : le fichier de la pièce est absent du dossier des documents ou n'a plus l'empreinte conservée. `details { documentId }`. *(depuis la v0.32.0.)* |
| `409` | `JOURNAL_ENTRY_DOCUMENT_FROZEN` | Un gel refuse de joindre, de rattacher ou d'effacer une pièce, ou de joindre ou remplacer le PDF d'origine d'une facture. `details { cause: { code, label, details } }`, de la forme des causes d'`editPermission`. *(depuis la v0.32.0.)* |
| `409` | `JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED` | `POST /journal-entry-documents/{docId}/attach` : la pièce est déjà jointe à une écriture. `details { documentId, journalEntryId }`. *(depuis la v0.32.0.)* |
| `409` | `JOURNAL_ENTRY_DOCUMENT_LIMIT` | `POST /journal-entries/{id}/documents`, `POST …/attach`, `PUT /invoices/{id}/original-pdf?replace=true` : l'écriture a déjà 50 pièces. `details { limit }`. *(depuis la v0.32.0.)* |
| `413` | `JOURNAL_ENTRY_DOCUMENT_TOO_LARGE` | `POST /journal-entries/{id}/documents`, `PUT /invoices/{id}/original-pdf` : le fichier dépasse 10 Mio. `details { maxBytes }`. *(depuis la v0.32.0.)* |
| `400` | `JOURNAL_ENTRY_DOCUMENT_INVALID` | `POST /journal-entries/{id}/documents`, `PUT /invoices/{id}/original-pdf` : fichier vide, champ `file` absent ou répété, champ inconnu, ou `multipart` absent ou illisible. `details { field }`, `null` si aucun champ n'est en cause. *(depuis la v0.32.0.)* |
| `409` | `VAT_RETURN_NOT_CORRECTABLE` | `POST /vat-returns/{id}/file` d'un rectificatif dont la version remplacée n'est plus rouverte ; `POST /vat-returns/{id}/corrections` sur une version qui n'est pas rouverte. `details { reason: "not_reopened", status, kind, revision }`, plus `annualReturnId` au dépôt d'un rectificatif dont la version remplacée a été regelée par la concordance annuelle déposée (message qui la nomme). *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_NOT_REOPENABLE` | `POST /vat-returns/{id}/reopen` d'une version qui ne se rouvre pas. `details { reason, year, period, revision }`, `reason` : `not_filed`, `already_reopened`, `superseded`, `annual_not_correctable`. *(depuis la v0.27.0.)* |
| `409` | `VAT_ANNUAL_RECONCILIATION_NOT_READY` | `POST /vat-returns` avec `kind: "annual"` : la concordance annuelle ne se prépare pas encore. `details { reason, periods: [{ period, reason, returnId? }] }`, `reason` : `period_not_filed`, `period_draft_pending`, `no_difference`. *(depuis la v0.27.0.)* |
| `409` | `VAT_RETURN_LINES_NOT_COUNTED` | `POST /vat-returns/{id}/file` et `GET /vat-periods/{year}/{period}/xml` : le décompte porte des lignes que la méthode ne compte pas et que Kesh ne permet pas de corriger en l'état ; levé par `acknowledgeLinesNotCounted: true` (paramètre `acknowledgeLinesNotCounted=true` pour le fichier). `details: { lines, turnoverTooLow, turnoverNotReduced }`. *(depuis la v0.32.0.)* |
| `409` | `VAT_ANNUAL_IRREVERSIBLE` | `POST /vat-returns/{id}/file` d'une concordance annuelle sans `acknowledgeIrreversible: true` : une concordance ne se corrige plus. `details { year }`. *(depuis la v0.27.0.)* |
| `400` | `VAT_ROLE_DEFERRED_NOT_SUPPORTED` | `POST` / `PUT /journal-entries` et attributs de ligne : une ligne porte le rôle TVA `base_deferred` ou `tax_deferred`, que Kesh seul écrit (à la validation des pièces d'une année en contre-prestations reçues, puis à leur règlement, à leur solde, à leur rapprochement et à la transition convenu ↔ reçu, *depuis la v0.32.0*). `details.line` (rang 1-based). *(depuis la v0.27.0.)* |
| `400` | `VAT_DEFERRED_ACCOUNT_MISSING` | *Depuis la v0.32.0.* `POST /invoices/{id}/validate`, `POST /supplier-invoices/{id}/validate` : la pièce est d'une année en contre-prestations reçues et aucun compte actif, imputable, en CHF ne porte le rôle différé. `details { accountRole: "VatPayableDeferred" \| "VatRecoverableDeferred" }`. Rien n'est écrit. |
| `400` | `VAT_DEFERRED_ACCOUNT_AMBIGUOUS` | *Depuis la v0.32.0.* Mêmes routes : plusieurs comptes portent le rôle différé. `details { accountRole, accountIds }` (triés). Rien n'est écrit. |
| `400` | `VAT_CODE_NOT_FOUND` | `POST` / `PUT /journal-entries` : le `vat.codeId` d'une ligne est inconnu ou d'une autre société. `details.line`. Refus de fond d'une ligne codée, jugés à la date de l'écriture, dans l'ordre des rangs : § « Lignes codées TVA ». *(depuis la v0.27.0.)* *Depuis la v0.27.0*, aussi `POST /journal-entries/vat-assistant` pour un `vatCodeId` inconnu ou d'une autre société, avec `details.field = "vatCodeId"` et sans `details.line` (§ « Assistant de TVA ») ; les refus de ligne qui suivent y sont rendus avec `details.part` en plus. *Depuis la v0.29.0*, aussi `POST`/`PUT /invoices` (code saisi d'une ligne), `POST /invoices/{id}/validate` et `POST`/`PUT /products` : `details { line, vatCodeId }` pour une ligne de facture (`line` = sa **position**, 1-based), `details { vatCodeId }` pour un article (§ « Les factures client codées »). |
| `400` | `VAT_CODE_INACTIVE` | Idem : code désactivé — sauf, au `PUT`, s'il était déjà porté par l'écriture. `details.line`. *(depuis la v0.27.0.)* *Depuis la v0.29.0*, aussi `POST /invoices/{id}/validate` (`details { line }`, position de la ligne de facture) et `POST`/`PUT /products` quand le code change (`details { vatCodeId }`) ; le brouillon d'une facture ne juge pas l'activité. |
| `400` | `VAT_CODE_NOT_REGISTERED` | Idem : date non assujettie et code imposable ou d'impôt préalable. `details: { line, reason }`, `reason` : `not_registered` ou `year_not_set`. *(depuis la v0.27.0.)* |
| `400` | `VAT_CODE_NOT_VALID_FOR_METHOD` | Idem : code non valide pour la méthode de l'année. `details.line`. *(depuis la v0.27.0.)* À la validation d'une facture d'une année en TDFN ou au taux forfaitaire, aussi, `details { line, vatCodeId, vatCode, reason }` : `"activity_missing"` pour une ligne de vente imposable sans activité (contre-prestations convenues seulement) ; `"option_not_allowed"` pour une ligne au code de vente à option, chiffre 205 (convenues ou reçues) *(depuis la v0.32.0)*. Au règlement, au solde ou au paiement d'une facture en attente dans une telle année, `details { line, reason: "deferred_document" }` *(depuis la v0.32.0)*. |
| `400` | `VAT_TAX_LINE_NOT_ALLOWED` | Idem : ligne `tax` ou `tax_deferred` d'un code suisse en TDFN ou en taux forfaitaire. `details.line`. *(depuis la v0.27.0.)* *Depuis la v0.32.0*, aussi `POST /invoices/{id}/settlements`, `POST /invoices/{id}/write-off`, `POST /supplier-invoices/{id}/pay`, `POST /payment-batches/{id}/confirm` (le lot entier) et `failed[]` du rapprochement, pour une facture en attente : `details { line, reason: "deferred_document" }`. |
| `400` | `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` | Idem : ligne `tax` sur un compte qui n'est pas un compte de TVA de la juridiction du code (`VatPayable` ou `VatRecoverable` pour un code suisse, `ForeignVatPayable` ou `ForeignVatRecoverable` pour un code étranger) ni un compte de TVA de l'autre juridiction. `details.line`. *(depuis la v0.27.0.)* |
| `400` | `VAT_TAX_LINE_JURISDICTION_MISMATCH` | Idem : ligne `tax` sur un compte de TVA de l'autre juridiction (code suisse sur un compte de TVA étrangère, code étranger sur un compte de TVA suisse ou différé). `details.line`. *(depuis la v0.27.0.)* |
| `400` | `VAT_BASE_LINE_ON_VAT_ACCOUNT` | Idem : ligne `base` sur un compte de TVA (six rôles, différés et étrangers compris). `details.line`. *(depuis la v0.27.0.)* |
| `400` | `VAT_SALE_CODE_ON_EXPENSE_DEBIT` | Idem : code de vente au débit d'un compte de charges. `details.line`. *(depuis la v0.27.0.)* |
| `400` | `VAT_GROUP_MIXED_CODES` | Idem : deux codes dans un même groupe. `details: { line, group }`, `line` étant la première ligne du groupe. *(depuis la v0.27.0.)* |
| `400` | `VAT_TAX_LINE_WITHOUT_BASE` | Idem : ligne `tax` sans `baseAmount` dans un groupe sans ligne `base`. `details: { line, group }`. *(depuis la v0.27.0.)* |
| `400` | `VAT_LINE_ACTIVITY_NOT_ALLOWED` | Idem, après les dix rangs : `vat.activityId` posé sur une ligne qui n'est pas la ligne `base` d'une vente suisse au chiffre 220 d'une année en TDFN ou au taux forfaitaire. `details: { line, reason }`, `reason` ∈ `role`, `code`, `method`. *(depuis la v0.32.0 ; ne vise que des corps qui portent ce champ neuf.)* |
| `400` | `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` | `POST /journal-entries/vat-assistant` : l'un des deux comptes est le compte de TVA désigné pour le genre. `details.field` (`accountId` ou `counterpartyAccountId`). § « Assistant de TVA ». *(depuis la v0.27.0.)* |
| `400` | `VAT_ASSISTANT_CODE_REQUIRED` | Idem : méthode effective, aucun code saisi ni proposé. *(depuis la v0.27.0.)* |
| `400` | `VAT_ASSISTANT_CODE_KIND_MISMATCH` | Idem : genre du code incompatible avec la pièce. `details.expected` (`purchase` ou `sale`). *(depuis la v0.27.0.)* |
| `400` | `VAT_ASSISTANT_NO_TAX_LINE` | Idem : TVA facturée non nulle alors qu'aucune ligne de TVA n'est possible. `details.reason` (`not_registered`, `year_not_set`, `method`, `no_rate_category`). *(depuis la v0.27.0.)* |
| `400` | `VAT_ASSISTANT_RATE_MISSING` | Idem : TVA à calculer sans taux de la catégorie du code à la date. `details.category`. *(depuis la v0.27.0.)* |
| `400` | `VAT_ASSISTANT_VAT_NOT_BELOW_GROSS` | Idem : montant TTC, TVA supérieure ou égale au montant. *(depuis la v0.27.0.)* |
| `400` | `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` | Idem : une ligne de TVA à poser sans compte de TVA désigné pour le genre, ou avec un compte désigné d'un autre rôle. `details.reason` (`not_configured`, `wrong_role`). *(depuis la v0.27.0.)* |
| `400` | `VAT_DEFAULT_ON_VAT_ACCOUNT` | `POST /accounts`, `PUT /accounts/{id}` : un code TVA par défaut sur un compte de TVA (`VatPayable`, `VatRecoverable`, `VatPayableDeferred`, `VatRecoverableDeferred`, `ForeignVatPayable`, `ForeignVatRecoverable`), y compris quand c'est le rôle qui change. `details.accountId` à la modification seulement. *(depuis la v0.27.0.)* Aussi par élément, dans `failed[]` de `POST /accounts/vat-defaults` (`details.accountId`). |
| — (`failed[]`) | `VAT_DEFAULT_ALREADY_SET` | `POST /accounts/vat-defaults`, par élément seulement (jamais en réponse globale) : le compte porte déjà un code TVA par défaut ; le lot pose, il ne remplace pas (`PUT /accounts/{id}`). `details.defaultVatCodeId`, le défaut posé. *(Depuis la v0.27.0.)* |
| `400` | `VAT_PERIODICITY_INCOMPATIBLE` | `PUT /vat-settings/years/{year}` : périodicité que la méthode n'admet pas (effective : mensuel, trimestriel, annuel ; TDFN : semestriel, annuel ; art. 35 al. 1 LTVA). `details: { method, periodicity }`. *(depuis la v0.27.0.)* |
| `400` | `VAT_FLAT_RATE_NOT_ALLOWED` | `PUT /vat-settings/years/{year}` : méthode des taux forfaitaires pour une société dont le type (`orgType`) n'est pas `Association`, à la création de l'année ou au passage à cette méthode. La loi réserve cette méthode aux collectivités publiques, aux associations et aux fondations (art. 37 al. 5 LTVA ; art. 97 OTVA) ; Kesh, qui ne modélise pas les deux autres, ne l'offre aujourd'hui qu'aux sociétés de type `Association`. *(depuis la v0.27.0.)* |
| `400` | `VAT_SETTINGS_REASON_REQUIRED` | Mutation réelle d'un réglage TVA dont un avertissement rendu est de nature `exception`, sans `reason` (texte non blanc). Rien n'est écrit. `details.warnings`. Jamais rendu par `?dryRun=true`. *(depuis la v0.27.0.)* |
| `409` | `VAT_REGISTRATION_OVERLAP` | `POST`, `PUT /vat-settings/registrations…` : l'inscription chevauche une autre inscription de la société (bornes incluses). `details.otherRegistrationId`. *(depuis la v0.27.0.)* |
| `409` | `VAT_YEAR_FILED` | Mutation d'un réglage TVA qui toucherait une année portant une période déposée : création ou suppression de l'année, changement de sa méthode, de sa périodicité, de son mode ou de son autorisation, ou d'une inscription qui change sa couverture (les deux conventions restent modifiables). `details.year`. L'année est « déposée » dès qu'un de ses décomptes a été déposé, qu'il soit depuis rouvert ou remplacé (§ « Les décomptes déposés »). *(depuis la v0.27.0.)* |
| `400` | `VAT_RECODING_BEFORE_FIRST_YEAR` | Recodage : `GET /vat-recoding/lines` dont `from` précède le 1er janvier de la première année de TVA réglée (réponse de la requête), ou écriture du lot `POST /vat-recoding/apply` datée avant elle (élément de `failed[]`, la réponse restant `200`). `details.firstAssessedYear` (`null` dans `failed[]` quand aucune année n'est réglée). *(Depuis la v0.27.0.)* |
| `409` | `VAT_RECODING_LINE_ALREADY_CODED` | Recodage, élément de `failed[]` (la réponse reste `200`) : une ligne citée porte déjà un code TVA. `details.lineId`. *(Depuis la v0.27.0.)* |
| `409` | `VAT_RECODING_RECEIVED_MODE` | Recodage, élément de `failed[]` : l'année de l'écriture est décomptée selon les contre-prestations reçues. *(Depuis la v0.27.0.)* |
| `409` | `VAT_RECODING_NET_RATE_VAT_LINE` | Recodage, élément de `failed[]` : TDFN ou taux forfaitaire, et l'écriture porte une ligne sur un compte de TVA — elle se corrige d'abord (`PUT`). `details.method`. *(Depuis la v0.27.0.)* |
| `409` | `VAT_PAIRING_NO_LONGER_MATCHES` | Appariement, élément de `failed[]` de `POST /vat-recoding/pairings/apply` (la réponse reste `200`) : une paire confirmée n'est plus, à l'identique, celle que Kesh propose sur l'état relu (défaut de compte, code, taux ou réglage changés depuis la lecture, ou ligne étrangère à l'écriture) ; rien n'est écrit. `details.taxLineId`. *(Depuis la v0.27.0.)* |
| `409` | `BANK_ACCOUNT_IS_PROVIDER` | Imports CAMT et CSV (aperçu, création), relevé saisi à la main (aperçu, création), `POST /invoices/{id}/settlements`, `POST /supplier-invoices/{id}/pay`, `POST /payment-batches` : le compte est le solde d'un compte de prestataire (PayPal, Wise, Stripe). Rien n'est écrit. `details.bankAccountId`. Aussi en `failed[]` de `POST /reconciliation/accept` (proposition « facture fournisseur »). *(depuis la v0.20.0.)* Et *(depuis la v0.24.0)* la réconciliation générique — `GET /reconciliation/proposals`, `POST /reconciliation/manual`, `POST /reconciliation/split`, `POST /reconciliation/transactions/{id}/link`, `GET …/group-candidates` en `409` ; chaque proposition de `POST /reconciliation/accept` en `failed[]`, quel que soit son type. |
| `200` (`failed[]`) | `COUNTERPARTY_CURRENCY_MISMATCH` | `POST /paypal/accept`, `POST /wise/accept`, proposition `rule` : la règle désigne un compte tenu dans une devise qui n'est ni le CHF ni celle de la transaction. `details: { accountId, accountCurrency, transactionCurrency }`. Choisir un compte en CHF ou dans la devise de la transaction. *(depuis la v0.20.0.)* |
| `200` (`failed[]`) | `PROVIDER_PROPOSAL_STALE` | `POST /paypal/accept`, `POST /wise/accept`, `POST /stripe/accept` : la proposition, rejugée sous verrou, ne vaut plus (transaction rapprochée, écriture rattachée, seconde écriture de vente ou seconde moitié de conversion possible, règle ou paramètres du compte changés entre la revue et l'acceptation ; pour Stripe, `details.reason`, dont le compte de versement changé, archivé ou le versement rejugé). Relire la revue. *(depuis la v0.20.0.)* |
| `200` (`failed[]`) | `PROVIDER_TRANSACTION_ALREADY_POSTED` | `POST /paypal/accept`, propositions `fee`, `rule`, `conversion`, `withdrawal` ; `POST /wise/accept`, propositions `fee`, `rule`, `conversion`, `card_group` ; `POST /stripe/accept`, propositions `fee`, `payout` : la transaction est déjà comptabilisée — une écriture non contre-passée porte son mouvement sur le compte du plan du solde, et soit nomme la transaction, rapprochée de l'autre côté ou d'aucune transaction de ce solde, soit, par prudence, ne porte aucun identifiant, rapprochée de l'autre côté seulement (motif `already_posted` de la revue) ; rien n'est écrit. `details: { journalEntryId }`. Rattacher la transaction à cette écriture (`…/link-entry`). *(Correctif des prestataires.)* |
| `404` | `PROVIDER_ACCOUNT_NOT_FOUND` | `POST /paypal-imports`, `POST /paypal-downloads`, `GET /paypal/review`, `POST /paypal/accept`, `POST /wise-imports`, `GET /wise/review`, `POST /wise/accept`, `POST /stripe-imports`, `GET /stripe/review`, `POST /stripe/accept` : aucun compte bancaire non archivé n'est le solde de ce compte. `details.account`. *(depuis la v0.20.0.)* |
| `400` | `STRIPE_PAYOUT_ACCOUNT_INVALID` | `POST /bank-accounts`, `PUT /bank-accounts/{id}` : compte de versement d'un compte Stripe inconnu, archivé, clos, qui est une carte de crédit, d'un prestataire Stripe ou PayPal, ou d'une autre devise que le solde. `details: { bankAccountId, reason }`. Aussi un `errorCode` de `failed[]` de `POST /stripe/accept` (en `200`), quand le compte de versement est devenu Stripe, PayPal ou d'une autre devise depuis son réglage (`reason` ∈ `credit_card`, `stripe`, `paypal`, `currency`). *(depuis la v0.20.0.)* |
| `422` | `WISE_CSV_INVALID` | `POST /wise-imports` : un fichier n'est pas un relevé CSV de Wise lisible. `details.filename`, `details.archive` (le zip d'où vient le fichier, `null` pour un fichier à part), `details.reason` (`WISE_CSV_MISSING_COLUMNS`, `WISE_CSV_LINES`, `WISE_CSV_MIXED_CURRENCIES`, …) et le détail du motif. Rien n'est importé. *(depuis la v0.20.0.)* |
| `422` | `WISE_ZIP_INVALID` | `POST /wise-imports` : un zip du formulaire n'est pas un zip de relevés Wise lisible. `details: { filename, reason, entry? }` (`max`, `maxBytes` selon la raison) ; `reason` ∈ `UNREADABLE`, `TOO_MANY_ENTRIES`, `TOO_LARGE`, `UNSAFE_PATH`, `ENCRYPTED`, `UNSUPPORTED_COMPRESSION`, `NO_CSV`. Rien n'est importé. *(depuis la v0.20.0.)* |
| `422` | `WISE_CSV_FEES_NOT_SEPARATED` | `POST /wise-imports` : un relevé a été exporté de Wise sans l'option « frais indiqués séparément » (ses montants comprennent les frais). `details: { filename, archive, lines, count }` (`archive` : le zip d'où vient le fichier, `null` pour un fichier à part ; `lines` : les lignes à frais sans leur ligne `FEE-`, au plus 100). Réexporter en cochant l'option. Rien n'est importé. *(depuis la v0.20.0.)* |
| `422` | `WISE_DUPLICATE_CURRENCY_FILE` | `POST /wise-imports` : deux fichiers de même devise. `details: { currency, filenames }`. *(depuis la v0.20.0.)* |
| `422` | `STRIPE_CSV_INVALID` | `POST /stripe-imports` : le fichier n'est pas un rapport Stripe lisible. `details.reason` (`STRIPE_CSV_MISSING_COLUMNS`, `STRIPE_CSV_LINES`, …), `columns` ou `lines`, et `hint` si l'objet lié manque. *(depuis la v0.20.0.)* |
| `422` | `PAYPAL_CSV_INVALID` | `POST /paypal-imports` : le fichier n'est pas un CSV PayPal lisible. `details.reason` (`PAYPAL_CSV_MISSING_COLUMNS`, `PAYPAL_CSV_LINES`, …), `columns` ou `lines`. *(depuis la v0.20.0.)* |
| `422` | `PROVIDER_CURRENCY_ACCOUNT_MISSING` | `POST /paypal-imports`, `POST /wise-imports`, `POST /stripe-imports` : des devises du fichier n'ont pas de compte bancaire de ce compte de prestataire. `details.currencies`. Rien n'est importé. *(depuis la v0.20.0.)* Aussi l'issue `failed` d'un téléchargement (`GET /paypal-downloads/{jobId}`, `GET /stripe-downloads/{jobId}`, `error.code`). |
| `422` | `PROVIDER_API_NOT_CONFIGURED` | `POST /paypal-downloads`, `POST /stripe-downloads` : aucune série d'identifiants de l'environnement ne porte ce libellé. `details: { provider, account }`. L'import du CSV reste possible. *(depuis la v0.20.0.)* Pour Stripe : aucune clé de l'environnement ne porte ce libellé. *(depuis la v0.20.0.)* |
| `400` | `PROVIDER_PERIOD_INVALID` | `POST /paypal-downloads`, `POST /stripe-downloads` : période refusée. `details: { provider, reason, historyYears }` (`historyYears` : la profondeur d'historique du prestataire, 3 pour PayPal, 30 pour Stripe, que l'écran dit au refus `too_old`), `reason` ∈ `from_after_to`, `future` (début après le jour de Zurich ; une fin future est ramenée au jour du jour, non refusée), `too_old` (début avant le jour, à Zurich, de l'instant d'il y a trois ans, plus une heure ; ce jour-là est admis, sa lecture commence à cet instant). *(depuis la v0.20.0.)* Pour Stripe, même règle, avec trente ans au lieu de trois : le début est refusé avant le jour, à Zurich, de l'instant d'il y a trente ans, plus une heure ; ce jour-là est admis, sa lecture commence à cet instant. *(depuis la v0.20.0.)* |
| `409` | `PROVIDER_DOWNLOAD_RUNNING` | `POST /paypal-downloads`, `POST /stripe-downloads` : un téléchargement tourne déjà pour ce compte de prestataire (même société, libellé sans casse ni accents), quelle que soit sa période. `details: { provider, jobId, from, to }` : suivre cette tâche ; `from`/`to` (`AAAA-MM-JJ`) disent sa période, fin lue (une fin future ramenée au jour du jour), qui peut différer de celle demandée. *(depuis la v0.20.0.)* De même pour un compte Stripe. *(depuis la v0.20.0.)* |
| tâche `failed` | `PROVIDER_AUTH_FAILED`, `PROVIDER_PERMISSION_DENIED`, `PROVIDER_RATE_LIMITED`, `PROVIDER_UNAVAILABLE`, `PROVIDER_RESPONSE_INVALID`, `PROVIDER_API_ERROR` | `GET /paypal-downloads/{jobId}`, `GET /stripe-downloads/{jobId}`, `error.code` d'une tâche en échec (jamais une réponse HTTP d'erreur) : identifiants refusés (jeton refusé, ou `401` après un renouvellement) ; application sans la fonction de lecture (`403` de PayPal) ; six essais limités en débit (`429`) ; six essais en `5xx` ou délai dépassé ; réponse illisible, trop grande, ou dont les transactions sont refusées (`details.lines`, forme des erreurs de ligne du CSV, ou `details.transactionId` d'un identifiant rendu deux fois à montants différents) ; tout autre refus. `details: { provider, window?, page? }` — jamais le texte de PayPal ni son URL. Rien n'est écrit. *(depuis la v0.20.0.)* Stripe : clé refusée (`401`), droits de la clé insuffisants (`403` ; un droit manquant peut aussi rendre `PROVIDER_API_ERROR` : vérifier d'abord les droits), versement dont les transactions ne font pas le montant (`PROVIDER_RESPONSE_INVALID`, `details.payoutId`). *(depuis la v0.20.0.)* |
| `400` | `INVALID_PAYMENT_DETAILS` | `POST /supplier-invoices`, `PUT /supplier-invoices/{id}` (*depuis la v0.17.0* ; sauf un brouillon né de la complétion d'un document à QR, dont les coordonnées viennent du QR) et `POST /imported-supplier-invoices/{id}/complete` (document sans QR) : IBAN, QR-IBAN ou référence refusés. `details` : `field` (`creditorIban` \| `creditorQrIban` \| `paymentReference`) et `reason` (sept codes — § *Documents à traiter*). *(Depuis la v0.14.0.)* |
| `400` | `QR_FIELDS_FROM_DOCUMENT` | `POST /imported-supplier-invoices/{id}/complete` : le document porte un QR, et le corps porte IBAN, QR-IBAN, référence ou montant attendu — ils viennent du QR. *(Depuis la v0.14.0.)* *Depuis la v0.17.0*, aussi `PUT /supplier-invoices/{id}` d'un brouillon né de la complétion d'un document à QR. |
| `400` | `SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE` | `POST /supplier-invoices`, la complétion d'un document, `PUT /supplier-invoices/{id}` : l'échéance précède la date de la facture. `details` : `invoiceDate`, `dueDate` (`AAAA-MM-JJ`). *(Depuis la v0.17.0.)* |
| `400` | `INVOICE_NOT_PDF_READY` | `GET /invoices/{id}/pdf`, `POST /invoices/{id}/pdf/refreeze`, `POST /invoices/{id}/send-email`, `POST /invoices/{id}/reminders/send`, `GET /credit-notes/{id}/pdf` : la QR-facture ou le PDF ne peut pas être produit — un caractère, une longueur, un champ vide ou un code pays refusés dans l'adresse du client ou de l'entreprise ou dans le numéro de facture, un IBAN ou un QR-IBAN invalides, un client sans adresse, aucun compte principal, un contact introuvable. Le `message` est **localisé et destiné à l'utilisateur** : il nomme le champ et le caractère à corriger ; **son texte a changé à la v0.17.7** et ne se lit pas par machine. La réponse `400` de **ce code** n'a aucun `details` (`INVOICE_TOO_MANY_LINES_FOR_PDF`, des mêmes routes, en porte un) (un contrat lisible par machine est à venir, issue [#1045](https://github.com/guycorbaz/kesh/issues/1045)). Le lot `POST /dunning/reminders/send-batch` rend ce code par facture, dans `failed[]`, avec `details = { message }` *(depuis la v0.17.7)* : la même phrase, localisée dans la langue de l'installation, destinée à l'utilisateur et à ne pas lire par machine ; `message` en est le seul champ à ce jour. Le lot rend aussi sous ce code, chacun avec sa phrase, les refus que la route unitaire nomme `INVOICE_TOO_MANY_LINES_FOR_PDF` et `INVOICE_PDF_HEADER_OVERFLOW`. Le `details.message` d'autres lots (la réconciliation) est un texte technique : même nom, autre nature ; celui de `DATABASE_ERROR` y est une phrase fixe (§ *Accepter des propositions de rapprochement*). |
| `400` | `INVOICE_TOO_MANY_LINES_FOR_PDF` | Mêmes routes que `INVOICE_NOT_PDF_READY` : une ligne du document est plus haute qu'une page entière ; le PDF, qui a sinon autant de pages qu'il en faut, ne peut pas être produit. `message` localisé, destiné à l'utilisateur, phrase neutre sans nombre ; `details` : `{ "line", "rowsNeeded", "rowsAvailable" }` (rang de la ligne depuis 1, ses lignes imprimées, celles d'une page) *(`details` : ajout de la v0.27.0)*. Au lot de rappels : `INVOICE_NOT_PDF_READY`, la même phrase dans `details.message`, seul champ. La validation refuse déjà une telle facture (`INVOICE_LINES_DO_NOT_FIT_PDF`) : ce refus ne se rencontre que pour une pièce validée avant ce contrôle, un avoir, ou un brouillon modifié entre le contrôle et la validation. |
| `400` | `INVOICE_LINES_DO_NOT_FIT_PDF` | `POST /invoices/{id}/validate` : une ligne du brouillon est plus haute qu'une page entière de son PDF. Rien n'est écrit, la facture reste un brouillon. `message` localisé, destiné à l'utilisateur, qui nomme la ligne (rang et début de son texte), ses lignes imprimées et celles d'une page ; `details` : `{ "line", "rowsNeeded", "rowsAvailable" }` *(ajout de la v0.27.0)*. *(Depuis la v0.20.0, changement de contrat ; étendu depuis par un ajout : § *Valider une facture — une ligne plus haute qu'une page du PDF*.)* |
| `400` | `INVOICE_PDF_HEADER_OVERFLOW` | Mêmes routes que `INVOICE_NOT_PDF_READY` : l'en-tête du document (coordonnées de l'entreprise, adresse du destinataire) ne tient pas sur la page. `message` localisé, destiné à l'utilisateur ; aucun `details`. Au lot de rappels : `INVOICE_NOT_PDF_READY`, la même phrase dans `details.message`. |
| `400` | `REMINDER_FEE_AMOUNT_INVALID` | *(Depuis la v0.24.0.)* `GET /invoices/{id}/reminder-preview`, `POST /invoices/{id}/reminders/send`, `POST /invoices/{id}/reminders/manual` : `feeAmount` négatif, au-delà des frais du niveau ou au-delà du centime. `details: { levelFee }`. Rien n'est envoyé ni enregistré (§ *Frais de rappel*). |
| `422` | `REMINDER_DATE_IN_FUTURE` | `POST /invoices/{id}/reminders/manual` : le jour de Zurich de `sentAt` est postérieur au jour de Zurich du serveur (premier instant refusé : le début du jour suivant). Rien n'est enregistré. |
| `422` | `REMINDER_SENT_BEFORE_LAST` | *(Depuis la v0.24.0.)* `POST /invoices/{id}/reminders/manual` : le jour de Zurich de `sentAt` précède celui du dernier rappel non annulé du même niveau. `details: { levelNumber, lastSentAt }` (`lastSentAt` : instant UTC sans fuseau). Rien n'est enregistré. |
| `400` | `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` | *(Depuis la v0.24.0.)* `POST /invoices/{id}/settlements` (et, par proposition, `POST /reconciliation/accept`) : le paiement porte des frais de rappel à encaisser, mais aucun compte de produit des frais de rappel utilisable n'est désigné. |
| `400` | `DUNNING_FEE_ACCOUNT_INVALID` | *(Depuis la v0.24.0.)* `PUT /company/dunning-settings` : `feeIncomeAccountId` désigne un compte qui ne peut pas recevoir les frais de rappel (inactif, non imputable, hors produits, en devise ou égal au compte de créance). Rien n'est enregistré. |
| `400` | `DUNNING_FEE_ACCOUNT_REQUIRED` | *(Depuis la v0.25.0.)* Routes d'administration, écran web seulement (§ 4) : un niveau de rappel aux frais supérieurs à 0.00 est créé ou modifié sans compte de produit des frais de rappel utilisable désigné, ou `PUT /company/dunning-settings` efface (`feeIncomeAccountId: null`) le compte désigné alors qu'un niveau porte des frais. Rien n'est enregistré. |
| `409` | `DUNNING_LEVEL_IN_USE` | *(Depuis la v0.27.0.)* Routes d'administration, écran web seulement (§ 4) : `DELETE /dunning-levels/{id}` d'un niveau dont dépend un modèle d'e-mail de rappel propre à ce niveau ou à un niveau suivant configuré, ou une facture validée impayée (suspendue comprise) déjà rappelée à ce niveau ou à un niveau suivant, le dernier niveau excepté ; `details: { templateCount, invoiceCount }`. Rien n'est supprimé. |
| `409` | `REMINDER_FEE_COLLECTED` | *(Depuis la v0.24.0.)* Annulation d'un rappel (interface web) : des frais de rappel de la facture sont encaissés ; annuler d'abord l'encaissement. |
| `409` | `SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST` | `DELETE /supplier-invoices/{id}` (interface web) : la facture est validée — repassez-la d'abord en brouillon. *(Depuis la v0.17.0.)* |
| `409` | `SUPPLIER_INVOICE_HAS_PAYMENT_BATCH_HISTORY` | `DELETE /supplier-invoices/{id}` (interface web) : le brouillon a fait partie d'un lot de paiement, dont l'historique se garde. `details.paymentBatchId`. *(Depuis la v0.17.0.)* |
| `409` | `SUPPLIER_INVOICE_PAID` | `POST /supplier-invoices/{id}/unvalidate` : la facture est payée, règlement non rapproché — annuler d'abord son règlement. `details` : `documentId` (`null`), `documentNumber`, et, *depuis la v0.17.2*, `batchId`, `transactionDate`, `entryId`, `entryNumber`, `entryDate` (tous `null` ici). *(Depuis la v0.17.0.)* |
| `409` | `SUPPLIER_INVOICE_PAID_RECONCILED` | `POST /supplier-invoices/{id}/unvalidate` : la facture est payée et son écriture de règlement est rapprochée d'une transaction bancaire — annuler d'abord ce rapprochement (la facture redevient validée). `details.documentId` = la transaction, `details.transactionDate` sa date. *(Depuis la v0.17.2.)* |
| `409` | `SUPPLIER_INVOICE_DETACHED_PAYMENT` | `POST /supplier-invoices/{id}/unvalidate` d'une facture **annulée alors qu'elle était payée** : son paiement, détaché, existe et n'est pas contre-passé — s'il n'a pas eu lieu, le contre-passer d'abord (ou, rapproché, annuler le rapprochement). `details.documentId` et `details.entryId` = l'écriture de paiement, `entryNumber`, `entryDate`, `transactionDate` (ou `null`). *(Depuis la v0.17.2.)* |
| `409` | `SUPPLIER_INVOICE_DUPLICATE` | `POST /supplier-invoices`, `PUT /supplier-invoices/{id}`, `POST /imported-supplier-invoices/{id}/complete` : une facture non annulée du même fournisseur porte le même numéro du fournisseur (comparé comme ci-dessus) dans la même année civile — aucune sortie, sauf au repassage en brouillon d'une annulée (`POST /supplier-invoices/{id}/unvalidate`, après `FISCAL_YEAR_CLOSED`), où `confirmNotDuplicate: true` le lève. `details` : `supplierInvoiceId`, `internalNumber`, `status` de la facture existante, `confirmable` (`false` à la saisie, `true` au repassage). Rien n'est écrit. *(Depuis la v0.20.0.)* |
| `409` | `SUPPLIER_INVOICE_PROBABLE_DUPLICATE` | Mêmes routes : une facture non annulée du même fournisseur porte la même date et le même total TTC, l'une au moins des deux sans numéro. `confirmNotDuplicate: true` le lève (inscrit au journal d'audit, `supplier_invoice.duplicate_confirmed`). `details` : ceux de `SUPPLIER_INVOICE_DUPLICATE`, `confirmable: true`. *(Depuis la v0.20.0.)* |
| `409` | `JOURNAL_ENTRY_PROBABLE_DUPLICATE` | `POST /journal-entries` et `POST /journal-entries/conversions` (par écriture, `details.entry` en plus, § « Écritures en devise ») : une écriture de la société, ni contre-passée ni contre-passation, porte la même date, le même journal, le même libellé et les mêmes lignes (§ « Saisir une écriture »). `confirmNotDuplicate: true` le lève (inscrit au journal d'audit, `journal_entry.duplicate_confirmed`). `details` : `journalEntryId`, `entryNumber`, `entryDate`, `confirmable: true`. *(Depuis la v0.21.0.)* |
| `409` | `SUPPLIER_INVOICE_DRAFT` | `POST /supplier-invoices/{id}/cancel` : la facture est un brouillon, rien n'a été passé au journal ; aussi la valeur de `cancelBlockedBy` d'un brouillon. *(Depuis la v0.17.0.)* |
| `409` | `VAT_DEFERRED_BALANCE_INCONSISTENT` | *Depuis la v0.32.0.* `POST /invoices/{id}/settlements`, `POST /invoices/{id}/write-off`, `POST /reconciliation/accept` (en `failed[]`, propositions `invoice` et `invoice_group`) : le différé de TVA d'une facture écrite en contre-prestations reçues ne permet pas d'écrire le transfert de son règlement (`reason` : `negative_remaining`, `tax_without_base`, `base_without_tax`, `several_deferred_accounts`, `wrong_side`, `grouped_settlement`). `details { invoiceId, vatCodeId, vatCode, taxRemaining, baseRemaining, reason }`. Rien n'est écrit. Le message dit le geste : `wrong_side`, rendre le rôle au compte ; `grouped_settlement`, défaire le règlement de plusieurs factures ; sinon, dévalider puis revalider la facture si rien ne l'empêche (`several_deferred_accounts` : après avoir laissé le rôle à un seul compte), ou faire vérifier ce point. Les attributs de ligne ne corrigent pas une ligne différée. |
| `409` | `SALE_VAT_NOT_FOUND` | *Depuis la v0.29.0.* `POST /credit-notes` et `POST /invoices/{id}/write-off` (quand le solde corrige de la TVA) : la TVA de la facture ne se retrouve pas sur son écriture de vente (écriture retouchée, ligne de TVA sur le compte débiteurs, vente codée sur plusieurs comptes). `details { saleEntryId, expected: [{rate, amount}] }`. Rien n'est écrit ; corriger par une écriture manuelle. |
| `400` | `LATER_FISCAL_YEAR_CLOSED` | `PUT` et `DELETE /journal-entries/{id}` : un exercice **postérieur** à celui de l'écriture est clôturé ; son bilan, cumulatif, reprend l'écriture. `POST /fiscal-years` : un exercice postérieur à la date de début demandée est clôturé — un exercice ne se crée pas avant un exercice clôturé (message propre à la création). `details.fiscalYearId` / `details.fiscalYearName` nomment le plus proche. Depuis le correctif #543, aussi **toute création** d'écriture dans un tel exercice — `POST /journal-entries`, contre-passation, validation, règlement et dévalidation d'une facture, factures fournisseur, soldes de départ, rapprochements et leurs annulations — et, dans `failed[]` de `POST /reconciliation/accept`, la proposition concernée (`200`). ⚠️ Angles morts assumés : les champs qui annoncent un geste possible ne le prédisent pas — `cancellable` / `cancelBlockedBy` / `settlementCancelBlockedBy` des annulations ([#568](https://github.com/guycorbaz/kesh/issues/568)) et `canComplete` / `completeReason` de `GET /opening-balances/status` ; le refus vient alors au `POST`. *(Depuis la v0.13.0.)* |
| `400` | `PERIOD_LOCKED` | La date d'une écriture (ou, au `PUT`, son ancienne date) est dans la période verrouillée — seuil inclusif. *Depuis la v0.27.0*, aussi le changement du code TVA d'une ligne par `PATCH /journal-entries/{id}/line-attributes`, même accusé, et l'élément `failed[]` du lot de recodage et d'appariement (`POST /vat-recoding/apply`, `…/pairings/apply`), avec les mêmes `details`. `details.lockedThrough` (la borne du verrou) et `details.attempted` (la date refusée), en `AAAA-MM-JJ` *(depuis la v0.17.4)*. Dans `failed[]` de `POST /reconciliation/accept`, la proposition concernée porte déjà ces deux noms, et `projectId`. *Depuis la v0.21.0*, `POST /reconciliation/transactions/{id}/cancel` rend aussi ce code quand l'écriture du rapprochement est dans la période verrouillée — en **`409`, sans `details`**, pour un règlement groupé (§ « Annuler un rapprochement bancaire »). |
| `409` | `VAT_RETURN_FROZEN` | *Depuis la v0.27.0.* L'écriture est **comptée** par un décompte de TVA déposé, quelle que soit sa date : ni ses montants, ni sa date, ni ses comptes, ni ses lignes, ni ses attributs de TVA ne changent (`PUT`, `PATCH …/line-attributes`, lot de recodage), et elle ne se supprime pas (`DELETE`, dévalidation d'une facture, repassage en brouillon d'une facture fournisseur) ; journal, libellé, comptes analytiques et lettrage restent modifiables. `details { vatReturnId, periodStart, periodEnd }` en `AAAA-MM-JJ`. Pour tout acteur ; seule la réouverture du décompte le lève. Dans `failed[]` des lots, la proposition ou l'écriture porte les mêmes `details`, en `200`. ⚠️ Changement de contrat. |
| `409` | `VAT_PERIOD_FILED` | *Depuis la v0.27.0.* Une ligne **codée** datée de la période d'un décompte de TVA déposé et non rouvert serait créée, modifiée, supprimée ou recodée ; une écriture sans ligne codée reste permise. `details { vatReturnId, periodStart, periodEnd, attempted }` en `AAAA-MM-JJ` (`attempted` : la date de l'état refusé). Il parle juste avant `ACCOUNT_FROZEN` (gel complet) ; au `PUT`, juste avant les contrôles de TVA. Dans `failed[]` de `POST /reconciliation/accept`, des acceptations des prestataires et du lot de recodage, en `200`. ⚠️ Changement de contrat. *Depuis la v0.29.0*, les annulations par contre-passation (règlement ou solde client, paiement et facture fournisseur, dé-rapprochement) l'annoncent : `cancellable = false`, `cancelBlockedBy = "VAT_PERIOD_FILED"`, `cancelBlockedLabel` = la période déposée `AAAA-MM-JJ/AAAA-MM-JJ`, pour une écriture codée datée de cette période. `blockers[]` de la réévaluation ne l'annonce pas encore. |
| `409` | `VAT_RATE_FROZEN` | *Depuis la v0.27.0.* `POST /vat-rates`, `PUT` et `DELETE /vat-rates/{id}` : le changement modifierait le taux résolu à la date d'une ligne comptée par un décompte de TVA déposé. `details { vatRateId, vatReturnId, periodStart, periodEnd, entryDate }`. ⚠️ Changement de contrat. |
| `409` | `ACCOUNT_FROZEN` | *Depuis la v0.27.0.* Une ligne de l'écriture porte un compte **gelé** à sa date (borne incluse) : `level: "full"` — l'écriture est en lecture seule (création, modification même identique, suppression, lettrage manuel, réaffectation analytique) — ou `level: "amounts"` — création, suppression et modification de la date, d'un compte ou d'un | `409` | `ACCOUNT_FROZEN` | *Depuis la v0.27.0.* Une ligne de l'écriture porte un compte **gelé** à sa date (borne incluse) : `level: "full"` — l'écriture est en lecture seule (création, modification même identique, suppression, lettrage manuel, réaffectation analytique) — ou `level: "amounts"` — création, suppression et modification de la date, d'un compte ou d'un montant refusées, journal, libellé, codes TVA et comptes analytiques modifiables. `details { accountId, accountNumber, level, frozenThrough, attempted }` en `AAAA-MM-JJ` (`attempted` : la date de l'état gelé — au `PUT`, l'ancienne date si l'écriture d'avant est gelée, la nouvelle sinon). Le gel complet parle juste avant `PERIOD_LOCKED`, le gel des montants juste après. Dans `failed[]` de `POST /reconciliation/accept` (règlement groupé compris) et des acceptations des prestataires, la proposition porte les mêmes `details`, en `200`. ⚠️ Changement de contrat : un geste qui réussissait est refusé, sur un compte gelé seulement. Les lectures qui annoncent un refus (`cancellable`, `cancelBlockedBy`, `blockers[]` de la réévaluation, `manuallyLetterable` des postes ouverts) ne l'annoncent pas encore, sauf `manualDissolutionBlockedBy`. |
| `409` | `EARLIER_FISCAL_YEAR_OPEN` | `POST /fiscal-years/{id}/close` : un exercice **antérieur** est encore ouvert — les exercices se clôturent dans l'ordre, le bilan étant cumulatif. `details.fiscalYearId` / `details.fiscalYearName` nomment le **plus ancien** antérieur ouvert, à clôturer d'abord. ⚠️ **Changement de contrat** : une intégration qui clôturait hors d'ordre reçoit désormais ce refus. Un exercice déjà clos rend `409 ILLEGAL_STATE_TRANSITION`, qui parle d'abord. *(Depuis la v0.13.0.)* |
| `409` | `ACCOUNT_PARENT_HAS_ENTRIES` | `PUT /accounts/{id}` : le `parentId` demandé porte au moins une ligne d'écriture ; il ne reçoit pas de sous-compte, car un compte de groupe n'est pas imputable et ce solde ne pourrait plus être corrigé par une saisie — que le parent soit déjà compte de groupe ou non. `details: { parentAccountId, parentNumber }`. Rien n'est écrit. Un parent désigné par un compte bancaire rend d'abord `ACCOUNT_PARENT_BANK_LINKED`. Un compte d'actif ou de passif en devise mouvementé rend `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`. *(Depuis la v0.19.1.)* Vaut aussi pour `POST /accounts/groups` — parent d'un groupe créé, groupe rattaché ou réutilisé —, avec `details.groupStep` *(depuis la v0.20.0)*. ⚠️ *Depuis la v0.22.0* ([#1431](https://github.com/guycorbaz/kesh/issues/1431)), aussi pour `POST /accounts` (le parent du compte créé) et `PUT /accounts/{id}/reactivate` (le parent du sous-compte archivé, qui reste archivé ; le message le dit), qui l'acceptaient : mêmes `details`. |
| `409` | `ACCOUNT_PARENT_DESIGNATED` | `POST /accounts`, `PUT /accounts/{id}`, `POST /accounts/groups` et `PUT /accounts/{id}/reactivate` : le parent demandé (ou le groupe réutilisé, rattaché, ou le parent d'un groupe créé, ou le parent du sous-compte réactivé) est employé par la facturation — désigné dans les réglages de facturation, ou compte de produit par défaut d'un article, actif ou archivé. Devenu groupe, il passerait non imputable, et la validation d'une facture ou d'un règlement qui l'emploie serait refusée. `details: { parentAccountId, parentNumber, designation, … }` : `designation` vaut `invoiceSettings`, avec `setting` (`receivable`, `revenue`, `vatPayable`, `vatRecoverable`, `vatDecompte`, `payable`, `rounding`, `discount`, `bankFees`, `badDebt` — les codes de `ACCOUNT_DESIGNATED_IN_SETTINGS`), ou `product`, avec `productId` et `productName` ; la première désignation trouvée, les réglages avant les articles (le premier par identifiant). Jugé après `ACCOUNT_PARENT_BANK_LINKED`, avant `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES` et `ACCOUNT_PARENT_HAS_ENTRIES` ; avec `details.groupStep` pour `POST /accounts/groups`. Rien n'est écrit : à la réactivation, le sous-compte reste archivé, et le message le dit. Rangé comme **membre**, un tel compte reste accepté. ⚠️ Refus neuf sur les quatre routes. *(Depuis la v0.22.0, [#1431](https://github.com/guycorbaz/kesh/issues/1431).)* |
| `409` | `ACCOUNT_PARENT_BANK_LINKED` | `POST /accounts`, `PUT /accounts/{id}`, `POST /accounts/groups` et `PUT /accounts/{id}/reactivate` : le parent demandé (ou le groupe réutilisé, rattaché, ou le parent d'un groupe créé, ou le parent du sous-compte réactivé) est désigné par un compte bancaire — son compte du plan, ou le compte de frais d'un compte PayPal, Wise ou Stripe ; un compte bancaire clos ou archivé compte aussi (il peut être rouvert ou désarchivé). Il reçoit des écritures automatiques : devenu groupe, il passerait non imputable. `details: { parentAccountId, parentNumber, bankAccountId, bankName }` (le premier compte bancaire par identifiant), avec `details.groupStep` pour `POST /accounts/groups`. Rien n'est écrit : à la réactivation, le sous-compte reste archivé, et le message le dit. Rangé comme **membre**, un tel compte reste accepté. *(Depuis la v0.20.0.)* |
| `400` | `ACCOUNT_GROUP_INVALID` | `POST /accounts/groups` : une proposition refusée pour un motif que ni la création ni la modification d'un compte ne contrôlent. `details: { groupIndex, reason, accountId? }`, `reason` parmi `mixedTypes` (comptes de types différents), `groupTypeMismatch` (groupe rattaché ou réutilisé d'un autre type), `numberTaken` (numéro déjà porté, archivé compris, ou demandé deux fois, sans casse), `notAGroup` (rattachement d'un compte archivé ou sans sous-compte actif), `notReusable` (réutilisation d'un compte archivé ou qui a des sous-comptes actifs), `accountInTwoGroups` (un compte deux fois dans la demande), `groupIsMember` (le groupe d'une proposition est aussi un compte à ranger), `groupInTwoProposals` (le groupe d'un rattachement ou d'une réutilisation déjà visé par une proposition précédente), `memberIsOwnGroup` (un compte rangé sous lui-même), `empty` (proposition sans compte), `tooMany` (plus de 100 propositions ou de 1000 comptes). Rien n'est écrit. Le refus d'un code existant de `POST /accounts` ou `PUT /accounts/{id}` sur cette route garde son code et ses `details`, augmentés de `groupStep: { groupIndex, accountId? }` — de même le `VALIDATION_ERROR` du numéro, du nom ou du `parentId` d'un groupe à créer. *(Depuis la v0.20.0.)* |
| `409` | `ACCOUNT_PARENT_CYCLE` | `PUT /accounts/{id}` : le `parentId` demandé est le compte lui-même ou l'un de ses sous-comptes, à quelque niveau — le ranger dessous fermerait un cycle. Rien n'est écrit. *(Depuis la v0.19.1.)* |
| `409` | `FOREIGN_ACCOUNTS_NOT_REVALUED` | `POST /fiscal-years/{id}/close` : un compte de bilan en devise n'est pas réévalué au cours de clôture retenu par la société, ou sa devise n'a pas de cours alors qu'il porte un solde. `details` = ceux du contrôle `FOREIGN_ACCOUNTS_NOT_REVALUED` (`accounts[]`, au plus 20). Vient après `ILLEGAL_STATE_TRANSITION`, `EARLIER_FISCAL_YEAR_OPEN` et `OPTIMISTIC_LOCK_CONFLICT` (genre de clôture changé). Exercice mono-devise : jamais. ⚠️ **Changement de contrat** *(depuis la v0.19.0)*. |
| `400` | `FX_REVALUATION_ACCOUNT_INVALID` | `POST /fiscal-years/{id}/fx-revaluation[/preview]` : `accountIds` vide, en double, de plus de 498 identifiants, ou hors des comptes admissibles (de bilan, en devise, actifs, imputables, de la société — même réponse pour un compte inexistant et d'une autre société). `details { reason, accountIds }`. Note ¹⁰ᵇ. *(Depuis la v0.19.0.)* |
| `409` | `NEXT_FISCAL_YEAR_MISSING` | `POST /journal-entries/{id}/reverse-at-next-fiscal-year-start` : aucun exercice ne suit celui de l'écriture — créez l'exercice suivant, puis recommencez. `details.fiscalYearName` nomme l'exercice **de l'écriture**. *(Depuis la v0.14.0.)* |
| `409` | `NEXT_FISCAL_YEAR_CLOSED` | `POST /journal-entries/{id}/reverse-at-next-fiscal-year-start` : l'exercice qui suit celui de l'écriture est clôturé — la contre-passation ne peut pas y être datée. `details.fiscalYearId` / `details.fiscalYearName` le nomment. *(Depuis la v0.14.0.)* |
| `409` | `ENTRY_LETTERED` | `PUT` et `DELETE /journal-entries/{id}` : une ligne de l'écriture est lettrée — délettrez-la d'abord (`DELETE /letterings/{key}`). `details.letteringCode` porte le code du premier groupe (ni `documentId` ni `documentNumber`). Rendu en dernier : quand il parle, le délettrage suffit. *(Depuis la v0.13.0.)* |
| `409` | `DETACHED_SUPPLIER_SETTLEMENT` | `PUT` et `DELETE /journal-entries/{id}` : l'écriture est le paiement d'une facture fournisseur annulée — une sortie de banque réelle, qui se corrige par contre-passation. `details.documentId` est l'identifiant de la facture. *(Depuis la v0.13.0.)* |
| `409` | `BANK_ACCOUNT_CLOSED` | Écriture qui vise un compte bancaire **clos** (liste des routes : note ⁹ du §7) ; dans `failed[]`, en `200`, pour `POST /reconciliation/accept` et `/reject`. `details.bankAccountId`. Rouvrir d'abord le compte (`POST /bank-accounts/{id}/reopen`). Rendu aussi par `POST /bank-accounts/{id}/close` sur un compte déjà clos. *(Depuis la v0.13.3.)* |
| `409` | `BANK_ACCOUNT_NOT_CLOSED` | `POST /bank-accounts/{id}/reopen` : le compte n'est pas clos. *(Depuis la v0.13.3.)* |
| `409` | `ACCOUNT_LINKED_TO_BANK_ACCOUNT` | `PUT /accounts/{id}` : retypage d'un compte lié à un compte bancaire non archivé vers un type que ce lien n'admet plus (carte : passif seulement ; compte bancaire : actif ou passif). Rien n'est écrit ; la confirmation du retypage n'y change rien. `details.bankAccountId`, `details.bankAccountName`. *(Depuis la v0.17.6.)* |
| `409` | `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN` | `POST /payment-batches` et `GET /payment-batches/{id}/pain001` : le compte source n'a pas d'IBAN (carte de crédit) — un `pain.001` exige l'IBAN du débiteur. Rien n'est écrit. `details.bankAccountId`. Au téléchargement, seulement au premier : le fichier est ensuite gardé. *(Depuis la v0.17.6.)* |
| `409` | `PAYMENT_BATCH_ACCOUNT_NOT_SWISS` | `POST /payment-batches` : l'IBAN du compte source n'est ni suisse ni liechtensteinois — le fichier `pain.001` nomme la banque du compte débité par l'IID lu dans l'IBAN. Rien n'est écrit. `details.bankAccountId`. Jamais rendu au téléchargement. |
| `409` | `PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN` | `POST /payment-batches` : le compte source a un QR-IBAN, que le schéma SIX n'admet pas comme compte débité ; saisir l'IBAN ordinaire du compte. Rien n'est écrit. `details.bankAccountId`. Jamais rendu au téléchargement. |
| `409` | `PAYMENT_BATCH_FILE_DOWNLOADED` | `POST /payment-batches/{id}/cancel` : le fichier du lot a été téléchargé, ou son état est inconnu — un administrateur libère ses factures ou l'annule par `cancel-declared`. Rien n'est écrit. `details { paymentBatchId, downloadedAt, fileState }`. |
| `409` | `PAYMENT_BATCH_FILE_NOT_DOWNLOADED` | `POST /payment-batches/{id}/cancel-declared` : le fichier du lot n'a jamais été téléchargé — l'annulation ordinaire suffit. Rien n'est écrit. `details.paymentBatchId`. |
| `409` | `PAYMENT_BATCH_CANCELLED` | `GET /payment-batches/{id}/pain001` (et `HEAD`) : le lot est annulé, son fichier ne se télécharge plus. Rien n'est écrit ni audité. `details.paymentBatchId`. |
| `409` | `PAYMENT_BATCH_FILE_PARTLY_RELEASED` | `GET /payment-batches/{id}/pain001` (et `HEAD`) : au moins une ligne du lot est libérée — le fichier gardé la contient encore. Rien n'est écrit ni audité. `details { paymentBatchId, releasedCount }`. |
| `409` | `PAYMENT_BATCH_COMPANY_NAME_TOO_LONG` | `GET /payment-batches/{id}/pain001` (et `HEAD`), premier téléchargement : le nom de la société dépasse 70 caractères. Rien n'est écrit ni audité. `details { paymentBatchId, length, maxLength }`. |
| `409` | `PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG` | `GET /payment-batches/{id}/pain001` (et `HEAD`), premier téléchargement : le nom d'au moins un fournisseur du lot dépasse 70 caractères. Rien n'est écrit ni audité. `details { paymentBatchId, maxLength, creditors[] }`. |
| `409` | `PAYMENT_BATCH_ITEM_NOT_RELEASABLE` | `POST /payment-batches/{id}/items/{supplierInvoiceId}/release` : `details { paymentBatchId, supplierInvoiceId, reason }`, `reason` ∈ `already_released`, `not_holding`, `file_not_downloaded`, `debit_on_statement`, `invoice_not_open` (premier motif qui s'applique, dans cet ordre). Rien n'est écrit. |
| `409` | `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` | `POST /reconciliation/manual` et `POST /reconciliation/split` : la transaction est la réception d'un versement de prestataire (PayPal, Wise, Stripe) déjà comptabilisée — une écriture du compte du grand livre de la banque, du montant de la transaction, rapprochée de la transaction d'un compte de prestataire, et rattachable à la transaction. Rien n'est écrit. `details: { bankTransactionId, journalEntryId }` ; rattacher la transaction à cette écriture (`…/link-entry`). En `200`, dans `failed[]` de `POST /reconciliation/accept` (`details: { journalEntryId }`), quel que soit le type de la proposition. Annoncé par `alreadyBooked.providerPostedCount > 0` de `GET /reconciliation/proposals` (§ *Déjà comptabilisée*). ⚠️ **Changement de contrat** *(depuis la v0.24.0, #1596)*. |
| `409` | `RECONCILIATION_SETTLEMENT_NOT_LINKABLE` | `POST /reconciliation/transactions/{id}/link` : le règlement n'est pas rattachable à la transaction — transaction qui n'est pas un crédit en CHF, règlement qui n'est pas un virement sur ce compte bancaire (autre compte bancaire, compte interne, solde), montant qui ne correspond pas, écriture déjà rapprochée ou passée sur un ancien compte du grand livre ; un seul code pour toutes ces causes. Relire `GET …/link-candidates`. `details.bankTransactionId`, `details.settlementId`. *(Depuis la v0.13.4.)* |
| `409` | `RECONCILIATION_ENTRY_NOT_LINKABLE` | `POST /reconciliation/transactions/{id}/link-entry` : l'écriture n'est pas rattachable à la transaction — transaction hors de la devise du compte du grand livre de la banque (hors CHF pour un compte ordinaire ; *depuis la v0.20.0*) ou de montant nul, mouvement de l'écriture sur le compte du grand livre de la banque différent du montant, écriture déjà rapprochée (sauf de l'autre côté d'un virement : une seule transaction, d'un autre compte bancaire, de montant opposé — *depuis la v0.17.6*), contre-passée ou contre-passation, règlement client par virement sur ce compte bancaire (à rattacher par `…/link`) ; un seul code pour toutes ces causes. Relire `GET …/entry-candidates`. `details.bankTransactionId`, `details.journalEntryId`. *(Depuis la v0.17.0.)* |
| `409` | `RECONCILIATION_CANCEL_CHANGED` | `POST /reconciliation/transactions/{id}/cancel` avec `expectUnlinkOnly` : la décision attendue (retrait du seul lien, ou contre-passation) ne vaut plus — l'autre côté du virement a été rattaché ou annulé entre-temps. Rien n'est écrit ; relire `GET /reconciliation/transactions/{id}` et redemander. *(Depuis la v0.17.6.)* |
| `412` | `BANK_ACCOUNT_CANNOT_CLOSE_PRIMARY` | `POST /bank-accounts/{id}/close` : le compte est le compte **principal** (celui de la QR-facture) — en désigner d'abord un autre. *(Depuis la v0.13.3.)* |
| `412` | `BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS` | `POST /bank-accounts/{id}/close` : le compte porte des transactions de relevés, importés ou saisis à la main, non rapprochées, rejetées comprises. `details.pendingCount`. *(Depuis la v0.13.3.)* |
| `412` | `BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES` | `POST /bank-accounts/{id}/close` : un lot de paiement généré sur le compte n'est ni confirmé ni annulé. `details.batchCount`. *(Depuis la v0.13.3.)* |
| `400` | `LETTERING_TOO_FEW_LINES`, `LETTERING_TOO_MANY_LINES` | `POST /letterings` : moins de deux lignes distinctes, ou plus de 200. *(Depuis la v0.13.0.)* |
| `409` | `LETTERING_ACCOUNTS_DIFFER`, `LETTERING_ACCOUNT_NOT_LETTERABLE`, `LETTERING_ALL_LINES_IN_CLOSED_PERIODS`, `LETTERING_LINE_OWNED_BY_DOCUMENT`, `LETTERING_LINE_ALREADY_LETTERED`, `LETTERING_UNBALANCED`, `LETTERING_IS_DOCUMENT`, `LETTERING_CONCURRENT_CHANGE` | `POST` et `DELETE /letterings` : refus du lettrage — voir « Lettrer des lignes ». `LETTERING_ACCOUNT_NOT_LETTERABLE` est aussi le refus de `GET /accounts/{id}/open-items` et `GET /accounts/{id}/lettering-proposals` sur un compte non lettrable. `LETTERING_ALL_LINES_IN_CLOSED_PERIODS` est aussi le refus de l'annulation d'un règlement, d'un solde, d'un rapprochement, d'un paiement ou d'une facture fournisseur dont le lettrage est figé par une période close (§ des annulations) ; le texte rendu diffère selon la route — celui du lettrage, ou celui de la famille d'annulation. *(Depuis la v0.13.0.)* |
| `422` | `LETTERING_PROPOSALS_TOO_MANY_LINES` | `GET /accounts/{id}/lettering-proposals` : plus de 2 000 lignes candidates (ouvertes et lettrables à la main) sur le compte — Kesh ne propose rien plutôt qu'une liste tronquée. Lettrer d'abord une partie à la main (`POST /letterings`). *(Depuis la v0.13.0.)* |
| `400` | `BANK_STATEMENT_INVALID` | `POST /bank-imports/manual` et `/manual/preview` : une chaîne requise absente, vide ou mal formée (les deux soldes sont facultatifs), un solde saisi sans l'autre (`balances_incomplete`), ou une règle du relevé violée. `details` : `line` (rang 1-based dans `lines`, `null` pour l'entête), `field`, `reason` — ensembles fermés, voir « Saisir un relevé à la main » (§7). *(Depuis la v0.17.0.)* |
| `422` | `BANK_STATEMENT_UNBALANCED` | Saisie d'un relevé **à deux soldes** : `openingBalance + crédits − débits ≠ closingBalance`, au centime, sans confirmation possible (jamais rendu sans soldes). `details` : `opening`, `closing`, `computedClosing`, `diff`. *(Depuis la v0.17.0.)* |
| `422` | `BANK_STATEMENT_DUPLICATE_LINES` | `POST /bank-imports/manual` sans `confirmDuplicateLines` : des lignes ont une transaction existante de même empreinte. `details.lines[{line, existingTransactionId}]`. *(Depuis la v0.17.0.)* |
| `422` | `BANK_STATEMENT_OPENING_BALANCE_GAP` | `POST /bank-imports/manual` sans `confirmOpeningBalanceGap` : le solde de départ diffère du solde d'arrivée du relevé précédent à solde. `details` : `expected`, `entered`, `previousImportId`, `previousPeriodTo`. *(Depuis la v0.17.0.)* |
| `422` | `BANK_IMPORT_CAMT_NEEDS_IBAN` | `POST /bank-imports/preview` et `POST /bank-imports` d'un fichier CAMT.053 sur un compte sans IBAN : le relevé se choisit par l'IBAN du compte. Un CSV ou un relevé saisi à la main sont acceptés sur le même compte. `details.bankAccountId`. *(Depuis la v0.17.6.)* |
| `409` | `BANK_IMPORT_PREVIEW_STALE` | `POST /bank-imports` : l'empreinte d'aperçu envoyée (`previewFingerprint`) ne correspond plus au profil, au compte ou au fichier — refaire l'aperçu. Voir « Importer un relevé — l'empreinte d'aperçu » (§7). *(Depuis la v0.13.2.)* |
| `400` | `FX_ACCOUNT_INVALID` | `PUT /companies/current/currency-settings`, `POST /accounts`, `PUT /accounts/{id}` : un compte de différence de change refusé. `details.field`, `details.reason` (liste close), `details.holderAccountId` pour un compte propre. Voir « Comptabilité multi-devises » (§7). *(Depuis la v0.19.0.)* |
| `400` | `MIRROR_ACCOUNT_INVALID` | `POST /accounts`, `PUT /accounts/{id}` : le compte miroir demandé est refusé. `details.reason` (liste close : `self`, `unknown`, `archived`, `accountType`, `equity`, `notPresentationAccount`, `hasChildren`, `chain`), `details.linkedAccountNumber` pour `chain`. Voir « Compte miroir » (§7). *(Depuis la v0.23.0.)* |
| `400` | `CURRENCY_UNKNOWN` | `POST /accounts`, `PUT /accounts/{id}` : code de devise hors de la liste ISO 4217 des monnaies actives (une monnaie retirée, `BGN`, est refusée) ; routes des cours de change : code qui n'est ni une monnaie active ni une monnaie retirée publiée par l'AFC. `details.value`. *(Depuis la v0.19.0 ; monnaies retirées admises par les routes des cours depuis le correctif des monnaies retirées.)* |
| `400` | `ACCOUNT_IN_FOREIGN_CURRENCY` | Un compte en devise choisi là où Kesh comptabilise en CHF (rôle, réglages de facturation, compte bancaire — sauf un compte PayPal, *depuis la v0.20.0* —, article). `details.accountId`, `details.currency`. Une règle de rapprochement peut désigner un compte en devise ; appliquée par le rapprochement bancaire (qui écrit en CHF), elle est refusée par proposition, dans `failed[]`, sous ce même code. *(Depuis la v0.19.0.)* |
| `400` | `LATER_FISCAL_YEAR_MONO_CURRENCY` | `POST /fiscal-years`, société multi-devises : un exercice postérieur est mono-devise. Mêmes `details` que `LATER_FISCAL_YEAR_CLOSED`. *(Depuis la v0.19.0.)* |
| `409` | `MULTI_CURRENCY_IRREVERSIBLE` | `PUT /companies/current/currency-settings` : `multiCurrencyEnabled: false` sur une société multi-devises — le mode ne se désactive pas. `details: {}`. *(Depuis la v0.19.0.)* |
| `409` | `MULTI_CURRENCY_DISABLED` | `POST /accounts`, `PUT /accounts/{id}` : une devise étrangère dans une société mono-devise, `details: {}` ; toute route des cours de change (`/exchange-rates…`) dans une société mono-devise, `details: {}` ; `POST /journal-entries/conversions` dans une société mono-devise, `details: {}` ; `GET /fiscal-years/{id}/exchange-rates`, `PUT /fiscal-years/{id}/rate-kinds`, la réévaluation et une écriture en devise datée dans un exercice **mono-devise**, `details.fiscalYearId`. *(Depuis la v0.19.0.)* |
| `404` | `RATE_NOT_PUBLISHED` | `POST /exchange-rates/fetch` : l'AFC n'a pas encore publié ce mois ou ce jour. Non redemandé à l'AFC pendant quinze minutes (une réussite non plus : servie sans appel). Voir « Cours de change » (§7). *(Depuis la v0.19.0.)* |
| `503` | `RATE_SOURCE_UNAVAILABLE` | `POST /exchange-rates/fetch` : l'AFC est injoignable ou a rendu une réponse inutilisable ; le motif classé se lit à `GET /exchange-rates/status` (`error`). Non redemandé pendant quinze minutes ; saisir le cours (`PUT /exchange-rates/rates`) reste possible. *(Depuis la v0.19.0.)* |
| `404` | `RATE_UNAVAILABLE` | Aucun cours retenu par la société pour la devise et le mois (ou le jour) : `GET /exchange-rates/lookup`, une ligne d'écriture à `rateSource: "afc"`, la passation de la réévaluation (et dans `blockers[]` de son aperçu). `details { currency, month }` (`AAAA-MM-01`), plus `date` pour un cours journalier. Récupérer les cours ou en saisir un. *(Depuis la v0.19.0.)* |
| `400` | `FX_RATE_INVALID` | `PUT /exchange-rates/rates` et `rates` de la réévaluation : un cours nul ou négatif, de plus de dix décimales ou au-delà de 10⁶, ou (réévaluation) d'une devise d'aucun compte choisi. `details.currency` ; plus de 100 devises dans la réévaluation : `details.reason: "tooMany"`. *(Depuis la v0.19.0.)* |
| `400` | `FX_CURRENCY_MISMATCH`, `FX_ACCOUNT_IN_CHF`, `ACCOUNT_REQUIRES_CURRENCY`, `FX_AMOUNT_MISMATCH`, `FX_RATE_NOT_AFC`, `FX_LINE_ROUNDS_TO_ZERO`, `FX_VALUE_OUT_OF_RANGE`, `FX_MULTIPLE_CURRENCIES` | Une ligne en devise refusée par `POST`/`PUT /journal-entries`, `POST /journal-entries/conversions` et les routes des soldes d'ouverture ; `details.line` (rang 1-based) et les champs propres à chaque code. Voir « Écritures en devise » (§7). *(Depuis la v0.19.0.)* |
| `400` | `FX_CONVERSION_TRANSIT_UNBALANCED` | `POST /journal-entries/conversions` : le compte de conversion n'est pas au débit net de l'une et au crédit net de l'autre écriture pour le même CHF. `details { entry1, entry2 }` (soldes nets). *(Depuis la v0.19.0.)* |
| `409` | `ENTRY_IS_FX_REVALUATION` | `PUT /journal-entries/{id}` : l'écriture est une réévaluation de fin d'exercice — elle ne se modifie pas ; la supprimer et réévaluer de nouveau. `details: {}` ; c'est aussi la valeur de `modificationBlockedBy`. *(Depuis la v0.19.0.)* |
| `409` | `ACCOUNT_CURRENCY_LOCKED` | `PUT /accounts/{id}` : la devise d'un compte qui porte des écritures ne change plus. `details: {}`. *(Depuis la v0.19.0.)* |
| `409` | `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES` | `POST /accounts` et, depuis la v0.19.1, `PUT /accounts/{id}` : le compte parent (`parentId`) est un compte d'actif ou de passif en devise qui porte des écritures ; il ne reçoit pas de sous-compte, car un compte de groupe n'est pas imputable et son solde serait hors d'atteinte de la réévaluation de fin d'exercice — que le parent soit déjà compte de groupe ou non. `details: { parentAccountId, parentNumber, currency }`. *(Depuis la v0.19.0.)* Vaut aussi, depuis la v0.20.0, pour `PUT /accounts/{id}/reactivate` : le parent du sous-compte archivé est un tel compte ; le sous-compte reste archivé. |
| `409` | `ACCOUNT_CURRENCY_IN_USE` | `PUT /accounts/{id}` : une devise posée sur un compte employé en CHF. `details.site` (`role`, `invoiceSettings`, `bankAccount`, `product`, `reconciliationRule`) et l'identifiant du site. *(Depuis la v0.19.0.)* |
| `409` | `ACCOUNT_CURRENCY_PROVIDER_LINKED` | `PUT /accounts/{id}` : changer (retirer, poser, remplacer) la devise d'un compte du plan lié au solde d'un compte de prestataire (PayPal, Stripe, Wise). `details.bankAccountId`. *(depuis la v0.20.0.)* |
| `409` | `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` | Archivage, retypage, `postable: false`, devise, sous-compte, rôle `DefaultRevenue` ou désignation de produit par défaut d'un compte de différence de change désigné. `details.designation` (`gain` \| `loss` \| `transit`), `details.holderAccountId` et `details.holderNumber` pour un compte propre. *(Depuis la v0.19.0.)* |
| `409` | `ACCOUNT_IS_MIRROR` | `PUT /accounts/{id}` (`postable: true`, retypage, rôle) et `PUT /accounts/{id}/archive` d'un compte qui est le miroir d'au moins un compte ; `POST /accounts` et `PUT /accounts/{id}` dont le `parentId` est un tel compte, et `POST /accounts/groups` (groupe réutilisé, ou parent d'un groupe créé, qui est un tel compte ; avec `details.groupStep`). `details.reason` (`archive` \| `postable` \| `accountType` \| `role` \| `child`), `details.sources[{ id, number, name, active }]`. Le refus `child` est jugé **avant** les autres refus du parent (`ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT`, `ACCOUNT_PARENT_BANK_LINKED`, `ACCOUNT_PARENT_DESIGNATED`, `ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES`, `ACCOUNT_PARENT_HAS_ENTRIES`) ; au `PUT` et à `POST /accounts/groups`, après `ACCOUNT_PARENT_CYCLE`. Voir « Compte miroir » (§7). *(Depuis la v0.23.0.)* |
| `404` | `NOT_FOUND` | Ressource absente ou appartenant à une autre company (anti-énumération). Certaines ressources renvoient un code spécifique (ex. `ACCOUNT_NOT_FOUND`). |
| `500` | `SMTP_SEND_FAILED` | `POST /invoices/{id}/send-email`, `POST /invoices/{id}/reminders/send` : l'envoi de l'e-mail a échoué, ou n'a pas reçu de réponse du serveur d'envoi dans les **45 secondes** que Kesh lui laisse (le détail n'est pas exposé ; un e-mail peut être parti malgré l'échec : vérifier avant de renvoyer). Une requête d'envoi reçue va à son terme et s'enregistre même si le client coupe la connexion, sauf si Kesh s'arrête entre-temps : attendre deux minutes et relire la facture avant de recommencer. Le lot `POST /dunning/reminders/send-batch` rend ce code par facture, dans `failed[]` : pour une facture **non tentée** parce que le lot a atteint son budget de **60 secondes** ou une première échéance d'envoi, `details = { "skipped": true }` *(ajout, sans rupture)* ; les factures non tentées ne consomment pas le quota d'envoi et sont à renvoyer. *(Les 45 et 60 secondes, et `details.skipped`, depuis la v0.23.0.)* |
| `400` | `REPORT_PERIOD_OUT_OF_FISCAL_YEAR` | Rapport à exercice : `periodStart` ou `periodEnd` hors de l'exercice ; `details: { fyStart, fyEnd, requestedStart, requestedEnd }`. Voir § « La période d'un rapport ». |
| `404` | `FISCAL_YEAR_NOT_FOUND` | Exercice inconnu ou d'une autre société ; `details: { fiscalYearId }`. |

**Avertissements de TVA — ce ne sont pas des erreurs** *(depuis la v0.27.0)*. Une écriture codée est enregistrée, et sa réponse (`POST` et `PUT /journal-entries`, `201` ou `200`) porte `warnings`, omis quand il est vide ; le journal d'audit les garde sous `vatWarnings`. § « Lignes codées TVA ».

| `code` | Champs | Cause |
|---|---|---|
| `VAT_AMOUNT_DEVIATION` | `line`, `group`, `expected`, `found` (chaînes à deux décimales) | La TVA d'un groupe — côté TVA due et côté impôt préalable comparés séparément — s'écarte de base × taux au-delà de la tolérance (0,01 par ligne de base) ; ou, en méthode effective, un groupe imposable n'a pas de ligne de TVA (`found` = `"0.00"`). |
| `VAT_RATE_MISSING_AT_DATE` | `line`, `group`, `category` | Aucun taux de la catégorie du code à la date de l'écriture : rien n'est comparé. |
| `VAT_PURCHASE_CODE_ON_REVENUE` | `line`, `group` | *Depuis la v0.29.0.* Une ligne de base d'un compte de produit porte un code d'achat ou d'acquisition, au débit comme au crédit : ce montant n'est pas pris en compte au chiffre 200 du décompte, et un code d'acquisition modifie en outre la base des acquisitions (chiffres 382/383). Le décompte le signale aussi (`VAT_FORM_PURCHASE_CODE_ON_REVENUE`). |
| `VAT_NET_RATE_MISSING` | `line`, `group`, `activityId`, `year` | *Depuis la v0.32.0.* En TDFN ou au taux forfaitaire, l'activité du code d'une ligne `base` n'a pas de taux net pour l'année de la date. |
| `VAT_NET_RATE_METHOD_MISMATCH` | `line`, `group`, `activityId`, `year`, `rateMethod` | *Depuis la v0.32.0.* Le taux net de l'activité pour l'année est d'une autre méthode que celle de l'année. |
| `VAT_LINE_NOT_SERVED_BY_METHOD` | `line`, `group`, `year`, `method`, `reason`, `variant` | *Depuis la v0.32.0.* En TDFN ou au taux forfaitaire, une vente sans activité (sans chiffre, 205, 235) que le formulaire ne comptera pas (`reason` : `sale_without_activity`). |

**Interblocages : les écritures au journal sont rejouées.** Toute route qui écrit au journal comptable rejoue d'elle-même un interblocage transitoire avec une autre opération, sans le montrer. Ouvertes aux clés `read-write`, ce sont : `POST /journal-entries`, `POST /journal-entries/conversions`, `PUT` et `DELETE /journal-entries/{id}`, `POST /journal-entries/{id}/reverse`, `POST /journal-entries/{id}/reverse-at-next-fiscal-year-start` (depuis la v0.14.0), `POST /opening-balances`, `POST /opening-balances/complete`, `POST /invoices/{id}/validate`, `POST /invoices/{id}/unvalidate`, `POST /invoices/{id}/settlements`, `POST /invoices/{id}/settlements/{settlementId}/cancel`, `POST /invoices/{id}/write-off`, `POST /invoices/{id}/reassign-project` (depuis la v0.19.0), `PATCH /journal-entries/{id}/line-attributes`, le lot du recodage `POST /vat-recoding/apply` et celui de l'appariement `POST /vat-recoding/pairings/apply` (depuis la v0.27.0 ; le lot entier est rejoué, jamais un interblocage dans `failed[]`), `POST /credit-notes`, `POST /supplier-invoices/{id}/validate` et `POST /supplier-invoices/{id}/unvalidate` (depuis la v0.17.0), `POST /supplier-invoices/{id}/pay`, `POST /supplier-invoices/{id}/cancel`, `POST /supplier-invoices/{id}/settlement/cancel`, `POST /payment-batches/{id}/confirm`, `POST /reconciliation/accept`, `POST /reconciliation/manual`, `POST /reconciliation/split`, `POST /reconciliation/transactions/{id}/cancel`, les acceptations des prestataires `POST /paypal/accept`, `POST /stripe/accept` et `POST /wise/accept` (depuis la v0.20.0), `POST /letterings` et `DELETE /letterings/{key}` — ainsi que la création et la clôture d'un exercice, `POST /fiscal-years` et `POST /fiscal-years/{id}/close`, qui n'écrivent pas au journal mais forment des interblocages avec la contre-passation (depuis la v0.13.0), et son renommage, `PUT /fiscal-years/{id}`, qui peut former un interblocage avec une clôture ou la validation d'une facture fournisseur et rend alors son vrai refus, `400` pour un nom déjà pris, au lieu d'un `500` (depuis la v0.17.6), et le rattachement d'une transaction à un règlement, `POST /reconciliation/transactions/{id}/link`, qui n'écrit pas au journal mais verrouille le règlement et son écriture comme leur annulation (depuis la v0.13.4), et le rattachement d'une transaction à une écriture, `POST /reconciliation/transactions/{id}/link-entry`, qui n'écrit pas au journal mais verrouille l'écriture comme sa contre-passation (depuis la v0.17.0), et — *depuis la v0.17.0*, où elles n'écrivent plus au journal — la création d'une facture fournisseur, `POST /supplier-invoices`, la complétion d'un document, `POST /imported-supplier-invoices/{id}/complete`, et la modification d'un brouillon, `PUT /supplier-invoices/{id}`, dont l'insertion des lignes peut former un interblocage avec une validation aux comptes croisés — et, *depuis la v0.20.0*, le verrou de leur fournisseur (refus des doublons), avec la création ou la modification d'une facture client à ce même contact — (la restauration d'une sauvegarde, réservée à l'interface d'administration, ne rejoue pas ; l'effacement des données de démonstration, réservé lui aussi à l'interface d'administration, rejoue depuis la v0.13.0). *(Depuis la v0.13.4.)* *Depuis la v0.20.0*, rejouent aussi la création et la modification d'une facture client, `POST /invoices` et `PUT /invoices/{id}` : elles n'écrivent pas au journal, mais, avec un compte analytique, tiennent la société et ce compte analytique avant de demander le contact, quand une facture fournisseur au même contact tient ce contact avant de demander la société ou le compte analytique. Rejouent aussi, *depuis la v0.20.0*, les imports des prestataires, `POST /paypal-imports`, `POST /wise-imports` et `POST /stripe-imports` : ils n'écrivent pas au journal, mais peuvent former un interblocage avec un geste sur un compte bancaire du même prestataire ; les téléchargements `POST /paypal-downloads` et `POST /stripe-downloads`, fermés aux clés, rejouent de même leur import dans la tâche de fond. Rejouent aussi les routes du compte bancaire, qui n'écrivent pas au journal mais peuvent former un interblocage avec un import, un lot de paiement ou une annulation en cours sur le même compte : `POST /bank-accounts`, `PUT`, `PATCH` et `DELETE /bank-accounts/{id}`, `POST /bank-accounts/{id}/close` et `POST /bank-accounts/{id}/reopen` (*depuis la v0.17.6*, `POST /bank-accounts` écrit au journal quand il porte un solde d'ouverture, et `POST /bank-accounts/{id}/opening-balance`, qui y écrit, rejoue de même) — ainsi que la suppression d'un import, `DELETE /bank-imports/{id}` (depuis la v0.13.2), réservée à l'interface web. Rejoue de même, *depuis la v0.17.6*, la modification d'un compte du plan, `PUT /accounts/{id}` : elle n'écrit pas au journal, mais, en changeant le type d'un compte, prend sa ligne puis lit les comptes bancaires qui lui sont liés, contre une création ou une modification de compte bancaire qui relit ce type (note ¹²). Rejouent de même l'archivage d'un compte du plan, `PUT /accounts/{id}/archive` *(depuis la v0.23.0)*, et sa réactivation, `PUT /accounts/{id}/reactivate` *(depuis le correctif de la réactivation, prochaine release planifiée ; auparavant `500` transitoire)* : elles n'écrivent pas au journal, mais verrouillent le compte et son parent, qu'une écriture peut tenir. Rejoue aussi, *depuis la v0.20.0*, la création de groupes du plan, `POST /accounts/groups`, réservée à l'interface web : elle n'écrit pas au journal, mais verrouille tous les comptes de la demande et les numéros des groupes à créer, la transaction entière à chaque tentative. Rejoue de même, *depuis la v0.27.0*, la pose en lot des codes TVA par défaut, `POST /accounts/vat-defaults`, réservée à l'interface web : elle n'écrit pas au journal comptable, mais verrouille les comptes du lot un à un ; le lot entier est rejoué, jamais un interblocage dans `failed[]`. *Depuis la v0.14.0*, la création d'un lot de paiement, `POST /payment-batches`, rejoue elle aussi : elle n'écrit pas au journal, mais peut former un interblocage avec une autre opération sur les mêmes factures ou le même compte. Rejouent de même le rattachement et le détachement du document d'une facture fournisseur, `POST` et `DELETE /supplier-invoices/{id}/source-document` *(depuis la v0.14.0)* : ils n'écrivent pas au journal, mais le rattachement verrouille le document, la facture puis la société, et peut former un interblocage avec toute opération qui règle plusieurs factures fournisseur dans une même transaction — l'acceptation d'un lot de rapprochement, la confirmation d'un lot de paiement. L'import d'un relevé (`POST /bank-imports`) et la saisie d'un relevé à la main (`POST /bank-imports/manual`) ne sont pas rejoués (voir le paragraphe suivant). Si l'interblocage persiste après trois tentatives, la requête finit en `500 INTERNAL_ERROR` ; rien n'a été écrit, et elle peut être renvoyée telle quelle.

Une autre route peut, rarement, rendre `500` sur un conflit transitoire d'accès concurrent ; rien n'est alors écrit et la requête peut être renvoyée.

---

## Voir aussi

- Manuel d'administration : section « Sécurité → Clés API (PAT) ».
- Issue d'origine : [#100](https://github.com/guycorbaz/kesh/issues/100).
