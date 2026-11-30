# Story 71-1 : Corrections de la release du 4 décembre — échéance de l'envoi SMTP, délai de rappel, champs vidés, motif de l'assistant, texte « octets », date du verrou (#1784, #949, #1761, #1223, #1769, #1789)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-11-30 (Sonnet 5.5), sur `story/71-1-correction`. Story de correction de la règle (§ Cadence du CLAUDE.md) : un P2, deux P3 réels, une P3 réduite à sa moitié documentaire, deux P4. Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-1-correction`. -->

## Story

En tant que **personne qui envoie une facture ou un rappel par e-mail, Administrateur qui règle les rappels, et lecteur des écrans Paramètres et Format de numéro**,
je veux **qu'un serveur SMTP qui se tait ne bloque plus l'envoi sans fin, qu'un délai absurde ou un champ vidé ne fasse ni paniquer le calcul ni enregistrer 0, et que les textes et la date du verrou disent ce que le code fait**,
afin de **savoir si ma facture est partie, ne plus voir un rappel arriver trop tôt sans l'avoir voulu, et lire des messages exacts**.

- Issues : [#1784](https://github.com/guycorbaz/kesh/issues/1784) (**P2**), [#949](https://github.com/guycorbaz/kesh/issues/949), [#1761](https://github.com/guycorbaz/kesh/issues/1761), [#1223](https://github.com/guycorbaz/kesh/issues/1223) (**P3**, #1223 réduite), [#1769](https://github.com/guycorbaz/kesh/issues/1769), [#1789](https://github.com/guycorbaz/kesh/issues/1789) (**P4**).
- **Aucune migration, aucun changement de contrat de l'API** (un refus de plus sur une valeur déraisonnable n'en est pas un : § Décisions D2), **aucune règle comptable**. Modules touchés : **cinq** (`kesh-api`, `kesh-db`, `kesh-i18n`, `frontend`, `docs/manual/fr`) ; la règle de splitting (plus de cinq) n'est pas atteinte.
- Les fiches font foi sur l'epic (`epic-71…md` : « les fiches rejettent toute issue dont la lecture complète révèle une règle métier ») : verdict au code ci-dessous, aucune issue sortie, une issue réduite (#1223).

## Verdict au code sur les six issues (`0865ab9f7`, `main`)

| Issue | Réelle sur `main` ? | Cache une règle métier, une migration, un changement d'API ? | Décision |
|---|---|---|---|
| **#1784** | **Oui.** `smtp.rs:243-246` (`send_password_reset`) et `:254-257` (`send_email`) appellent `self.transport.send(…).await` **sans** `avec_echeance`. lettre 0.11.23 ne borne que `socket.connect` (`async_net.rs:171-172`, `tokio1_crate::time::timeout(timeout, connect_future)`). La 66-1a a déjà posé l'outil : `mail/echeance.rs:48-62` (`avec_echeance`), `SmtpFailure::echeance_de_kesh` (`echec.rs:136`), et enveloppe seulement `send_test_email` (`smtp.rs:266-292`). Les deux chemins métier (`routes/invoice_email.rs:612` (rappel), `:854` (facture), `:1379` ; `routes/auth.rs:1204`, mot de passe oublié) passent tous par le trait `Mailer` : **un seul site à corriger, dans `SmtpMailer`**. | Non. Pas de migration ; la réponse reste `500 SMTP_SEND_FAILED` (`errors.rs:3434`), code déjà documenté ; seule la durée change. | **Gardée.** |
| **#949** | **Oui.** `dunning_eligibility.rs:130` (`row.due_date + Duration::days((grace + delay_of(1)) as i64)`) et `:136` (`jour_suisse(…) + Duration::days(delay_of(nl) as i64)`) : `chrono` panique à l'addition d'une `NaiveDate` qui sort de sa plage ; en outre `grace + delay_of(1)` (`:130`) est une somme `i32` qui déborde (panique en debug, rebouclage en release). `validate_delay` (`dunning_levels.rs:67-74`) ne refuse que `< 0` ; `company_dunning_settings.rs:69-73` de même pour la grâce. | Non, sous réserve de **D2** : une borne haute purement technique (3 650 jours, dix ans), qu'aucun usage ne frôle, ne change aucune règle de calcul. Si le Project Lead veut une autre borne, c'est la seule constante. | **Gardée**, bornes à la saisie **et** garde au calcul (les lignes déjà en base ne se re-valident pas). |
| **#1761** | **Oui**, mais **le chemin de l'issue est faux** : l'écran est `frontend/src/routes/(app)/settings/dunning/+page.svelte` (non `(app)/dunning/`). `:128` `const delay = Number(fDelay)` et `:189` `const grace = Number(graceInput)` : `Number('')` et `Number('  ')` valent `0`, passent `Number.isInteger(0) && 0 >= 0` (`:129`, `:190`), et `0` part à l'API (`:144`, `:196`). | Non. Le texte d'erreur existe déjà (`dunning-form-error-delay` `:130`, `dunning-grace-error` `:191`), « … doit être un entier positif » : réutilisé, **aucune clé neuve**. | **Gardée.** |
| **#1223** | **Oui**, mais **le motif est l'effet d'une décision plus large, #710** (« les refus `AppError::Validation` sont en français en dur dans les routes », ouverte) : `onboarding.rs:1312-1316` le dit en commentaire (« En français seulement, comme les autres refus de cette route (limite #710, écrite au manuel) »), et le manuel écrit déjà la limite pour les **coordonnées** (`user-manual.tex:234`) mais pas pour l'**échec de la mise en place** (`:246`, « si la mise en place échoue, son motif reste affiché »). Traduire le motif (cinq causes, `onboarding.rs:1323-1345` et ss.) demande de choisir la **langue source** (`state.config.locale` n'est pas la langue d'interface de l'utilisateur) : décision de produit, doublon de #710. | Non pour la moitié documentaire. La traduction relève de #710. | **Gardée, réduite** à la « demi-phrase au manuel » que l'issue propose « à défaut », dans le manuel d'utilisation **français** (les manuels `de`, `en` et `it` n'existent pas encore : `docs/manual/{de,en,it}/` ne portent qu'un `README.md`). L'issue **ne se ferme pas** à la fusion de cette story : le motif reste en français (ouvert sous #710) ; le Project Lead tranche s'il la ferme ou la rattache à #710. |
| **#1769** | **Oui**, et la moitié frontend est **plus large** que l'issue : les quatre catalogues disent « caractères » (`fr-CH:653`, `de-CH:659` « Zeichen », `it-CH:659` « caratteri », `en-CH:659` « character »), repli compris (`invoice-number-format.ts:310`), alors que le backend compte des **octets** (`kesh-core/src/invoice_format.rs:98`, « octets », test `:554`). Et le contrôle du frontend compte les littéraux en **unités UTF-16** (`invoice-number-format.ts:252`, `match[2].length`), de sorte qu'un « é » vaut 1 au frontend et 2 octets au serveur : le frontend laisse passer un format que le serveur refuse. | Non : le texte et le décompte alignent le frontend sur une borne déjà en vigueur (64 octets, `VARCHAR(64)`), sans la changer. | **Gardée** (texte des quatre locales + décompte en octets des littéraux). |
| **#1789** | **Oui.** `settings/+page.svelte:1138-1140` passe `data.company.booksLockedThrough` brut à `settings-books-lock-current` ; `formatSwissDate` existe (`frontend/src/lib/shared/utils/swiss-date.ts:67`) et n'est pas importé dans ce fichier. | Non. | **Gardée.** |

## Décisions

- **D1 — #1784 : une échéance de bout en bout, `ECHEANCE_ENVOI_COMPLET = 45 s`, posée dans `SmtpMailer`.** `avec_echeance` enveloppe `self.transport.send(…)` dans `send_email` **et** `send_password_reset` (`smtp.rs:243`, `:254`) : connexion, TLS, `AUTH`, `MAIL`, `RCPT`, `DATA` et sa réponse finale, **une seule échéance** pour tout l'envoi (le transport de lettre fait tout sous `send`). La durée est une constante de `mail/echeance.rs`, à côté de `ECHEANCE_ENVOI` (15 s, l'essai : `:21`, dont le commentaire L2-P3 renvoyait ce choix « à #1784 »). **45 s** : assez pour un serveur à *greylisting* ou à antispam en ligne (15 à 30 s) et une pièce jointe de PDF, et, **par hypothèse non vérifiée dans le dépôt** (aucun proxy n'y est configuré), sous les 60 s d'un délai de lecture usuel de reverse-proxy, pour que la réponse de Kesh arrive avant sa coupure. Un champ de plus de `Echeances` (`envoi_complet`) la rend injectable par `pour_test`, comme les deux autres.
  - **Pas de duplication** : on réutilise `avec_echeance`, `Echeances`, `SmtpFailure::echeance_de_kesh`, le faux serveur `tests/common/faux_serveur_smtp.rs` (`Reponse::Silence`) et `SmtpMailer::pour_test`. Aucune seconde fonction d'échéance.
  - **Le résultat est un `AppError::SmtpSendFailed("send: timeout (échéance de Kesh : 45 s)")`** — mêmes variante, code et statut qu'un échec de lettre aujourd'hui ; le détail est journalisé, non exposé (`errors.rs:3436`). Le « pourquoi » détaillé à l'écran est #1772, hors de cette story.
  - **Angle mort assumé, écrit au code et au manuel d'administration** : une échéance atteinte après l'acceptation de `DATA` mais avant la réponse finale laisse un e-mail **peut-être parti** alors que Kesh l'annonce en échec (rien n'est enregistré côté rappel, `invoice_email.rs:612-` ; `record_reminder_email` n'est pas appelé). C'est le comportement déjà celui d'une coupure réseau ; l'utilisateur renvoie, au pire un doublon, jamais une écriture fausse.
  - Le transport de lettre garde son délai de connexion de 60 s (`timeout` du builder) ; l'échéance de Kesh (45 s) le précède, donc la règle 1 de `classify` (`echec.rs:160-161`) reste inatteignable pour les envois métier aussi ; le commentaire `:176` est mis à jour (« reste pour #1772 »).
- **D2 — #949 : borne haute technique de 3 650 jours (délai de niveau et période de grâce), garde au calcul.** `DELAY_MAX_DAYS = 3650` (`pub(crate)` dans `routes/dunning_levels.rs`, réemployée par `routes/company_dunning_settings.rs`) ; refus `Validation` en français, comme les messages voisins (#710). Au calcul, `NaiveDate::checked_add_signed` et une somme en `i64` : une ligne déjà en base au-delà de la borne (créée avant le correctif) ne panique plus, **sa facture n'est simplement jamais éligible** (échéance hors plage). Ce n'est pas une règle de relance nouvelle : 10 ans de délai n'a pas de sens, et la valeur reste modifiable à la source. **À confirmer par le Project Lead** (la seule décision de cette fiche) ; sans réponse, 3 650.
- **D3 — #1761 : refus, non conservation de la valeur précédente.** Un champ vide (après `trim()`) est refusé avec le message existant ; l'enregistrement ne part pas. C'est ce que fait le validateur des taux de TVA de la 64-1 (cité par l'issue).
- **D4 — #1223 : moitié documentaire seulement** (verdict ci-dessus). Phrase ajoutée à `docs/manual/fr/user-manual.tex`, à la puce « si la mise en place échoue » : « le motif peut être rédigé en français quelle que soit la langue de l'interface (\#710) », sur le modèle de `user-manual.tex:234`. Aucun PDF commité (§ *Fusions et fichiers communs* du `CLAUDE.md`).
- **D5 — #1769 : dire « octets » et compter en octets.** Message : fr « … un numéro de { $len } octets (max { $max }) », de « … { $len } Bytes … », it « … { $len } byte … », en « … { $len }-byte number … » ; même texte pour le repli de `invoice-number-format.ts:310`. Le décompte des littéraux passe de `match[2].length` à la longueur UTF-8 (`new TextEncoder().encode(match[2]).length`), pour que l'avis du frontend soit celui du serveur. Pas de changement de la borne (64).
- **D6 — #1789 : `formatSwissDate(data.company.booksLockedThrough)`**, comme la 58-4 pour la fiche d'écriture.

## Critères d'acceptation

1. **#1784 — l'envoi d'une facture sous échéance.** Avec un serveur qui accepte la connexion puis se tait (`banniere: Reponse::Silence`), `Mailer::send_email` rend `Err(AppError::SmtpSendFailed(_))` **dans le délai injecté** (300 ms au test) et non après 60 s ; idem quand le silence tombe à l'`AUTH` (`auth: Silence`) et à la réponse finale de `DATA` (`data_fin: Silence`). `send_password_reset` de même (un cas suffit : banniere).
2. **#1784 — un serveur sain n'est pas touché.** Un serveur qui répond (script par défaut) : `send_email` rend `Ok(())` et le faux serveur a reçu le message (`donnees()` non vide). La constante `ECHEANCE_ENVOI_COMPLET` (45 s) est bornée par une assertion de compilation : strictement plus que `ECHEANCE_ENVOI` (15 s).
3. **#1784 — un seul site.** `grep -n "transport\.send(" crates/kesh-api/src/mail/smtp.rs` ne rend aucun appel nu : chacun est sous `avec_echeance` (l'appel de l'essai `:284` et l'assistant commun aux deux envois métier). Le commentaire de `smtp.rs:37-38` et ceux de `echeance.rs:5`, `:19-20` et `echec.rs:176` ne disent plus « #1784 l'enveloppera / n'en ont pas encore ».
4. **#949 — saisie.** `POST`/`PUT /api/v1/dunning-levels` avec `delayDays = 3651` rend `400 VALIDATION_ERROR` ; `3650` passe ; `PUT /api/v1/company/dunning-settings` avec `gracePeriodDays = 3651` rend `400`, `3650` passe.
5. **#949 — calcul.** Avec en base un niveau à `delay_days = 2_000_000_000` (inséré par le dépôt, hors route) et une grâce `2_000_000_000`, le calcul d'éligibilité **ne panique pas** et ne rend pas la facture éligible ; une configuration saine rend le même résultat qu'avant (les tests existants de `dunning_eligibility.rs` restent verts, inchangés).
6. **#1761 — champs vidés.** Sur `/settings/dunning`, vider le champ « Délai » puis enregistrer affiche l'erreur `dunning-form-error-delay` sous le champ et **n'appelle pas** `createDunningLevel`/`updateDunningLevel` ; vider « Grâce » affiche `dunning-grace-error` et n'appelle pas `updateDunningSettings`. Une valeur d'espaces seuls est traitée comme vide. `0` saisi **explicitement** reste accepté (le délai nul est légitime).
7. **#1223 — manuel.** `docs/manual/fr/user-manual.tex` porte la phrase de D4 à la puce « si la mise en place échoue » (`:246`) ; `grep -c '\\#710'` y trouve une occurrence de plus. Aucun manuel de, en, it à mettre à jour (inexistants).
8. **#1769 — texte et décompte.** Les quatre catalogues disent « octets » (ou son équivalent) ; le repli du frontend est identique au catalogue `fr-CH` ; `grep -rn "caractères (max" frontend/src crates` ne trouve plus rien. Un format dont les littéraux accentués dépassent 64 **octets** sans dépasser 64 unités UTF-16 est refusé par le frontend, avec le décompte en octets.
9. **#1789 — date du verrou.** Avec `booksLockedThrough = '2026-03-31'` l'écran affiche « Livres verrouillés jusqu'au 31.03.2026 inclus. » ; aucune forme ISO dans ce paragraphe.
10. **Aucune régression** : les tests de l'essai (`mail_classify.rs`, `email_test_e2e.rs`) restent verts après l'ajout du champ à `Echeances` ; pas de clé i18n neuve (le compteur `sitesTotal` de `i18n-keys.test.ts` ne bouge pas) ; aucune migration ; aucun PDF commité.

## Tâches

- [ ] **T1 — #1784, échéance** (AC 1-3).
  - [ ] `mail/echeance.rs` : `pub const ECHEANCE_ENVOI_COMPLET: Duration = Duration::from_secs(45)` ; champ `envoi_complet` dans `Echeances` (`:34-37`) et son `Default` (`:39-46`) ; assertion de compilation `ECHEANCE_ENVOI_COMPLET > ECHEANCE_ENVOI` ; en-tête `:1-6` et commentaire L2-P3 `:17-20` réécrits (la durée est choisie).
  - [ ] `mail/smtp.rs` : champ `echeances` documenté sans « pas encore » (`:37-38`) ; `send_password_reset` (`:243-246`) et `send_email` (`:254-257`) enveloppent `self.transport.send(…)` dans `avec_echeance(Some(SmtpPhase::Envoi), self.echeances.envoi_complet, …)` ; l'échéance atteinte devient `AppError::SmtpSendFailed("send: timeout (échéance de Kesh : {n} s)")`. Un petit assistant privé commun aux deux fonctions (DRY) : `envoyer_sous_echeance(&self, message: Message) -> Result<(), AppError>`.
  - [ ] `mail/echec.rs:176` : commentaire mis à jour. Tests existants : `Echeances { connexion, envoi }` de `tests/email_test_e2e.rs:1054`, `:1429` et de `tests/mail_classify.rs` (`echeances_courtes`, `:188-` et `:214-`) reçoivent `..Echeances::default()` (ou le champ).
  - [ ] Manuel d'administration : une phrase au chapitre de l'e-mail (« un envoi qui dépasse 45 secondes est annoncé en échec ; un e-mail peut être parti malgré tout », D1), `docs/manual/fr/admin-manual.tex`, paragraphe « E-mails sortants (SMTP) » (`:846`).
- [ ] **T2 — #949, bornes et garde** (AC 4-5).
  - [ ] `routes/dunning_levels.rs:67-74` `validate_delay` : borne haute `DELAY_MAX_DAYS` et message ; `routes/company_dunning_settings.rs:69-73` : idem pour la grâce.
  - [ ] `kesh-db/src/repositories/dunning_eligibility.rs:130` et `:136` : somme en `i64`, `checked_add_signed` ; `None` → non éligible (`false`), avec un commentaire qui dit pourquoi. Aucune autre forme `+ Duration::days` dans le fichier (`grep -n "Duration::days" crates/kesh-db/src/repositories/dunning_eligibility.rs` : zéro site nu à la fin).
  - [ ] Manuel d'utilisation, section des relances : le délai et la grâce vont jusqu'à 3 650 jours (grep `grâce` dans `docs/manual/fr/user-manual.tex` ; si le manuel ne parle pas de la grâce, rien à écrire).
- [ ] **T3 — #1761, champs vidés** (AC 6). `settings/dunning/+page.svelte:128` et `:189` : refus si `fDelay.trim() === ''` (resp. `graceInput.trim() === ''`) avec le message existant, avant `Number(…)`.
- [ ] **T4 — #1223, manuel** (AC 7) : phrase de D4 dans `docs/manual/fr/user-manual.tex` ; l'issue reste ouverte (verdict).
- [ ] **T5 — #1769, octets** (AC 8) : les quatre `messages.ftl` (`fr-CH:653`, `de-CH:659`, `it-CH:659`, `en-CH:659`), le repli `invoice-number-format.ts:310`, le décompte `:252` ; mise à jour du test existant qui cite « caractères » s'il y en a (`grep -rn "caractères" frontend/src/lib/features/invoices/*.test.ts`).
- [ ] **T6 — #1789, date du verrou** (AC 9) : import de `formatSwissDate` et appel à `settings/+page.svelte:1138-1140`.
- [ ] **T7 — Propagation** : grep du symptôme sur tout le dépôt (code, tests, catalogues des quatre locales, manuels, fiches) pour chaque issue, **la valeur et non la formulation** : `\b60\b` (délai SMTP) dans les commentaires de mail, `\b3650\b`, `caractères`/`Zeichen`/`caratteri`/`character` près de `max`, `booksLockedThrough` (autres affichages ISO : relevé en issue s'il en reste, jamais corrigé ici s'il sort du fichier).

## Tests (récapitulatif)

| AC | Test | Fichier |
|---|---|---|
| 1, 2 | `send_email` contre le faux serveur : banniere / `AUTH` / fin de `DATA` en `Silence` → `Err` sous 2 s ; script sain → `Ok`, `donnees()` non vide ; `send_password_reset` sur banniere muette | **nouveau** `crates/kesh-api/tests/mail_echeance_envoi.rs` (sans base ; `FauxServeurSmtp`, `pour_test` avec `envoi_complet: 300 ms`) |
| 2 | assertion de compilation `ECHEANCE_ENVOI_COMPLET > ECHEANCE_ENVOI` | `mail/echeance.rs` |
| 4 | `delayDays` 3650 / 3651 ; `gracePeriodDays` 3650 / 3651 | `crates/kesh-api/tests/dunning_config_e2e.rs` |
| 5 | niveau et grâce à 2 000 000 000 en base : pas de panique, facture non éligible ; une facture saine reste éligible | `crates/kesh-db/tests/dunning_eligibility.rs` |
| 6 | champ « Délai » vidé et « Grâce » vidée (et espaces) : erreur, aucun appel ; `0` explicite accepté | `frontend/src/routes/(app)/settings/dunning/dunning-page.test.ts` |
| 8 | littéral accentué : 33 « é » (33 unités UTF-16, 66 octets) refusé avec « 66 octets » | `frontend/src/lib/features/invoices/invoice-number-format.test.ts` (existant) |
| 9 | `booksLockedThrough = '2026-03-31'` → « 31.03.2026 », jamais « 2026-03-31 » dans le paragraphe | `frontend/src/routes/(app)/settings/settings-page.test.ts` (fixture `:197`) |

Mutations à faire tuer au développement : retirer `avec_echeance` d'`send_email` (le test 1 doit rougir) ; retirer `checked_add_signed` (le test 5 doit paniquer) ; revenir à `Number(…)` sans garde (test 6) ; revenir à `.length` (test 8).

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e71-1/`)

Contrôles visibles touchés : `/settings/dunning` (champ vidé : erreur sous le champ, délai puis grâce) ; `/settings` (verrou de période en format suisse) ; Facturation → format de numéro (message « octets »). Une capture par état, en `fr-CH` ; `de-CH` pour le message « Bytes ».

## Gates et exécution

- **Entre deux passes** : gate ciblé (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(mail_echeance_envoi) | binary(mail_classify) | binary(dunning_config_e2e) | binary(dunning_eligibility)'`, vitest des trois fichiers). **Gate complet** au dernier commit de code, E2E complet une fois à la revue (`docs/testing.md`) ; le gate complet est obligatoire (`kesh-db` touché).
- Le faux serveur n'ouvre qu'un port local : aucune base de production, aucun envoi réel (`~/kesh/` intact).

## Fichiers (rappel, voir l'epic)

`crates/kesh-api/src/mail/{echeance,smtp,echec}.rs` ; `crates/kesh-api/src/routes/{dunning_levels,company_dunning_settings}.rs` ; `crates/kesh-db/src/repositories/dunning_eligibility.rs` ; `crates/kesh-i18n/locales/*/messages.ftl` ; `frontend/src/routes/(app)/settings/dunning/+page.svelte`, `(app)/settings/+page.svelte`, `frontend/src/lib/features/invoices/invoice-number-format.ts` ; `docs/manual/fr/{user,admin}-manual.tex` ; tests ci-dessus.

## Validation P1 (Sonnet 5.5, contexte frais en intention ; passe complète) — 2026-11-30

**Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** (recompté depuis la liste ci-dessous ; périmètre : la fiche seule contre `main` `0865ab9f7`). Tout est remédié dans le même commit.

| # | Gravité | Finding | Remède |
|---|---|---|---|
| M1 | MEDIUM | La fiche mettait à jour « les quatre manuels » (AC7, T1, T2, T4, D4) : `docs/manual/{de,en,it}/` ne portent qu'un `README.md` (`ls`), seul `fr/` existe. Une tâche impossible à clore. | AC, tâches, D4, verdict et fichiers ramenés à `docs/manual/fr/` |
| L1 | LOW | AC3 comptait « 3 appels, 2 nouveaux » : avec l'assistant commun, le décompte est faux. | reformulé |
| L2 | LOW | D1 affirmait un délai de lecture de proxy de 60 s sans source dans le dépôt. | marqué « hypothèse non vérifiée » |
| L3 | LOW | La note de v0.22.1 nomme un numéro provisoire. | déjà dite « ou la release du 2026-12-04 » ; numéro confirmé au tag, aucun changement |

**Axes exercés** (chacun lu au code) : (1) prémisse de chaque issue au code (`smtp.rs:243-257`, `dunning_eligibility.rs:130,136`, `dunning/+page.svelte:128,189`, `onboarding.rs:1310-1316`, `invoice-number-format.ts:252,310`, `settings/+page.svelte:1138-1140`) ; (2) règle métier, migration, API cachées : colonnes `delay_days`/`grace_period_days` sans borne haute mais avec `CHECK >= 0` (migration `20260714000001`), aucune migration requise ; (3) tous les sites d'appel de l'envoi (`invoice_email.rs:612,854,1379`, `auth.rs:1204`, spawn `auth.rs:1029`) : l'échéance dans `SmtpMailer` les couvre ; `NoopMailer` et `MockMailer` non concernés ; (4) test existant qui heurterait la borne de 3 650 (grep `delayDays`/`gracePeriodDays` à quatre chiffres : aucun) ; (5) littéraux `Echeances { … }` à compléter (`email_test_e2e.rs:1054,1429`, `mail_classify.rs`) ; (6) faux serveur `Reponse::Silence` (banniere, `auth`, `data_fin`) existant : réutilisé ; (7) clés i18n neuves : aucune (compteur `sitesTotal` intact) ; (8) manuels : lus (`user-manual.tex:234,246`, `admin-manual.tex:846`), PDF non commités ; (9) autre affichage ISO de `booksLockedThrough` : `+page.svelte:1161` n'est qu'un conditionnel (bouton), pas un affichage ; (10) mots-clés de fermeture : aucun dans le commit.
**Axes non exercés** : exécution (aucun build ni test, par consigne) : les durées de test (300 ms) et le comportement réel de lettre à l'`AUTH` muet restent à prouver au développement ; recette visuelle ; recherche de `\b60\b` et de « caractères » dans toutes les locales hors fichiers cités (T7) ; lecture des PDF des manuels (aucun n'est modifié).

## Questions pour le Project Lead

- **Q1 (D2)** : borne haute de 3 650 jours pour le délai d'un niveau et la période de grâce : confirmée, ou autre valeur ?
- **Q2 (D4)** : #1223 reste ouverte après cette story (le motif reste en français, sous #710) : la fermer en renvoyant à #710, ou la laisser ?

## Notes de version (v0.22.1 ou la release du 2026-12-04)

- **Correction.** Un serveur d'e-mail qui se tait ne bloque plus l'envoi d'une facture ou d'un rappel : au bout de 45 secondes l'envoi est annoncé en échec (un e-mail peut être parti malgré tout : vérifiez avant de renvoyer).
- **Correction.** Un délai de rappel ou une période de grâce au-delà de 3 650 jours est refusé ; un champ de ces réglages vidé n'est plus enregistré comme 0.
- **Texte.** Le refus d'un format de numéro trop long compte et dit des octets ; la date du verrou de période s'affiche au format suisse ; le manuel signale que le motif d'échec de l'assistant peut rester en français.

## Dev Agent Record / Change Log

### Change Log

- 2026-11-30 — Validation P1 (Sonnet 5.5) : 0/0/1/3, remédiée (manuels de, en, it inexistants ; décompte de l'AC3 ; hypothèse du proxy marquée). Prochaine : P2 (Opus, contexte frais).
- 2026-11-30 — Fiche créée (Sonnet 5.5). Verdict au code sur six issues : toutes réelles ; #1223 réduite à sa moitié documentaire (la traduction relève de #710) ; #1769 élargie au décompte du frontend (UTF-16 contre octets) ; chemin de #1761 corrigé (`settings/dunning`). Aucune issue sortie.
