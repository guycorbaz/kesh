//! Story 66-1a (#1771, F8, D10, D11) — l'échec d'un envoi SMTP, en pièces **neutres** :
//! la phase, le genre, la réponse brute du serveur, et la classification d'une erreur
//! de lettre.
//!
//! Ces pièces ne connaissent ni la route de l'e-mail d'essai ni le métier facture : la
//! 66-1a ne les branche que sur l'essai ; #1772 (état et raison de l'envoi d'une facture)
//! les branchera sur `send_email` par [`classify`] **sans phase**, sans règle à réécrire.

use std::error::Error as StdError;
use std::fmt;

use lettre::transport::smtp::Error as SmtpError;
use serde::Serialize;

/// L'étape d'un envoi d'essai, qui ouvre **deux** connexions sur le transport des
/// factures (F7) : la connexion de test, puis l'envoi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpPhase {
    /// Phase A — `test_connection()` : connexion, TLS, authentification, `NOOP`, `QUIT`.
    Connexion,
    /// Phase B — `send()` : nouvelle connexion, authentification, `MAIL FROM`, `RCPT TO`,
    /// `DATA`.
    Envoi,
}

impl SmtpPhase {
    /// Le nom de la phase dans le journal.
    pub fn as_str(self) -> &'static str {
        match self {
            SmtpPhase::Connexion => "connexion",
            SmtpPhase::Envoi => "envoi",
        }
    }
}

/// Le genre d'un échec d'envoi — ensemble clos de sept valeurs, sérialisées en camelCase
/// (contrat F11 de la route d'essai). L'écran de la 66-1b traduit un titre par genre.
///
/// ⚠️ **Sans phase** (envoi unique, chemin de #1772), [`SmtpFailureKind::ServerRejected`]
/// veut dire « refus à une étape inconnue » : le titre de l'essai (« refusé la connexion
/// ou l'ouverture de session ») ne convient pas à un envoi de facture, dont le refus le
/// plus fréquent est celui du destinataire ; #1772 choisit son propre libellé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SmtpFailureKind {
    /// Le serveur n'a pas pu être joint (refus de connexion, DNS, réseau).
    Unreachable,
    /// Le serveur n'a pas répondu à temps (échéance de Kesh, ou délai de connexion de
    /// lettre).
    Timeout,
    /// La connexion sécurisée ou l'authentification a échoué (poignée de main TLS,
    /// STARTTLS absent, aucun mécanisme d'authentification compatible).
    Tls,
    /// L'identifiant ou le mot de passe a été refusé — **le seul code 535** (D11).
    AuthRejected,
    /// Le serveur a refusé la connexion ou l'ouverture de session (phase A, ou phase
    /// inconnue) ; sa réponse dit la cause.
    ServerRejected,
    /// Le serveur a refusé l'expéditeur, le destinataire ou le message (phase B).
    SendRejected,
    /// Une raison inattendue (réponse illisible, connexion fermée, erreur interne de
    /// lettre).
    Other,
}

impl SmtpFailureKind {
    /// La valeur sérialisée (camelCase), pour l'audit et le journal.
    pub fn as_str(self) -> &'static str {
        match self {
            SmtpFailureKind::Unreachable => "unreachable",
            SmtpFailureKind::Timeout => "timeout",
            SmtpFailureKind::Tls => "tls",
            SmtpFailureKind::AuthRejected => "authRejected",
            SmtpFailureKind::ServerRejected => "serverRejected",
            SmtpFailureKind::SendRejected => "sendRejected",
            SmtpFailureKind::Other => "other",
        }
    }
}

/// Un texte venu du serveur SMTP (ou de lettre), **non assaini**.
///
/// Il peut contenir un secret (un serveur qui renvoie la ligne `AUTH` reçue). Il n'a donc
/// **ni `Display`, ni `Serialize`**, et son `Debug` est masqué : rendre ou journaliser ce
/// texte sans passer par [`crate::mail::assainir`] ne compile pas (F9 (e)).
#[derive(Clone, PartialEq, Eq)]
pub struct TexteServeurBrut(String);

impl TexteServeurBrut {
    /// Enveloppe un texte brut (public pour que les tests injectent un `serverReply`).
    pub fn new(texte: String) -> Self {
        Self(texte)
    }

    /// Le texte brut, pour la seule fonction d'assainissement.
    pub(crate) fn brut(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for TexteServeurBrut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "TexteServeurBrut(<{} caractères masqués>)",
            self.0.chars().count()
        )
    }
}

/// Texte fixe de Kesh quand le serveur refuse le `NOOP` de la connexion de test : lettre
/// **avale** l'erreur (`test_connected` = `command(Noop).is_ok()`), si bien que ni code ni
/// réponse ne remontent (F7, M1-P6). Non traduit, comme tout `serverReply`.
pub const TEXTE_NOOP_REFUSE: &str =
    "le serveur a refusé la commande de test (NOOP) sans réponse détaillée";

/// L'échec d'un envoi SMTP (F8). `Clone` : `MockMailer::failing_test_with` le rend à
/// chaque appel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpFailure {
    pub kind: SmtpFailureKind,
    /// Le code de la réponse négative du serveur, s'il y en a une.
    pub smtp_code: Option<u16>,
    /// Une réponse `4xx` (temporaire).
    pub temporary: bool,
    /// La réponse du serveur (ou le texte de lettre), brute ; `None` pour une échéance de
    /// Kesh.
    pub server_reply: Option<TexteServeurBrut>,
    /// La phase où l'échec est survenu (`None` : envoi unique, phase inconnue). Sert au
    /// journal ; ne sort pas dans la réponse HTTP.
    pub phase: Option<SmtpPhase>,
}

impl SmtpFailure {
    /// L'échéance de Kesh est atteinte (F7) : `timeout`, sans code ni réponse.
    pub fn echeance_de_kesh(phase: Option<SmtpPhase>) -> Self {
        Self {
            kind: SmtpFailureKind::Timeout,
            smtp_code: None,
            temporary: false,
            server_reply: None,
            phase,
        }
    }

    /// Le `NOOP` de la connexion de test a été refusé (`test_connection()` = `Ok(false)`).
    pub fn noop_refuse() -> Self {
        Self {
            kind: SmtpFailureKind::ServerRejected,
            smtp_code: None,
            temporary: false,
            server_reply: Some(TexteServeurBrut::new(TEXTE_NOOP_REFUSE.to_string())),
            phase: Some(SmtpPhase::Connexion),
        }
    }
}

/// Classe une erreur de lettre (F8). Ensemble clos, **dans cet ordre** :
///
/// 1. `is_timeout()` → `timeout` (délai de **connexion** de lettre ; l'échéance de Kesh
///    rend `timeout` sans passer par ici) ;
/// 2. `is_tls()`, ou un `rustls::Error` dans la chaîne `source()` (sous un `io::Error`,
///    `get_ref()` puis `downcast_ref`) → `tls` ;
/// 3. `is_client()` dont la chaîne contient `STARTTLS` ou `authentication mechanism` →
///    `tls`, dans toutes les phases et sans phase ;
/// 4. code `535` → `authRejected`, dans toutes les phases et sans phase ;
/// 5. tout autre code : phase A → `serverRejected`, phase B → `sendRejected`, sans phase →
///    `serverRejected` ;
/// 6. `is_response()`, `is_client()` (autre), `is_transport_shutdown()` → `other` ;
/// 7. le reste (genres `Connection` et `Network`, sans prédicat) → `unreachable`.
///
/// **Sites non résolus assumés** :
/// - (a) la règle 7 est le **puits** : un genre d'erreur ajouté demain par lettre y tombera
///   et s'affichera « serveur injoignable » ;
/// - (b) la règle 1 est **inatteignable dans l'essai** tant que le délai de connexion de
///   lettre (60 s) dépasse l'échéance de Kesh (10 s) ; elle reste pour #1772, qui
///   branchera `classify` sur les envois métier (ceux-ci, à #1784, ne l'appellent pas
///   encore : ils rendent `AppError::SmtpSendFailed` ou `SmtpSendTimeout`), sans test (un délai de connexion TCP demande une adresse « trou noir ») ;
/// - une bannière jamais reçue parce que le serveur ferme aussitôt rend « incomplete
///   response » : règle 6, `other`, non « injoignable » ;
/// - un serveur qui ferme la connexion au `QUIT` de la phase A sans répondre `221` rend lui
///   aussi « incomplete response » : `other` en phase A alors que tout a réussi, et la
///   phase B n'est jamais tentée (L2-P6) ;
/// - une adresse à domaine IDN ou à partie locale non ASCII passe les contrôles de la route
///   et rend, en phase B, « Envelope contains non-ascii chars but server does not support
///   SMTPUTF8 » : règle 6, `other` ;
/// - `is_transport_shutdown()` est inatteignable sans la fonctionnalité `pool` de lettre.
///
/// La distinction « expéditeur » / « destinataire » n'est pas faite (lettre ne dit pas
/// quelle commande a échoué) : la réponse du serveur, rendue assainie, le dit d'ordinaire.
pub fn classify(phase: Option<SmtpPhase>, e: &SmtpError) -> SmtpFailure {
    use SmtpFailureKind as K;
    let code = e.status().map(u16::from);
    let temporary = e.is_transient();
    let kind = if e.is_timeout() {
        K::Timeout
    } else if regle_2_tls(e) || regle_3_tls_cote_client(e) {
        K::Tls
    } else if code == Some(535) {
        K::AuthRejected
    } else if code.is_some() {
        match phase {
            Some(SmtpPhase::Envoi) => K::SendRejected,
            Some(SmtpPhase::Connexion) | None => K::ServerRejected,
        }
    } else if e.is_response() || e.is_client() || e.is_transport_shutdown() {
        K::Other
    } else {
        K::Unreachable
    };
    SmtpFailure {
        kind,
        smtp_code: code,
        temporary,
        server_reply: Some(TexteServeurBrut::new(texte_du_serveur(e))),
        phase,
    }
}

/// La source de `serverReply` (F9 (b), M2-P6) : pour une réponse SMTP négative, la seule
/// `source()` de l'erreur de lettre (`message_joined`, **sans** le code que le `Display`
/// préfixerait) ; sinon, le `Display` de la source la plus profonde.
fn texte_du_serveur(e: &SmtpError) -> String {
    if e.status().is_some()
        && let Some(source) = e.source()
    {
        return source.to_string();
    }
    let mut courante: &dyn StdError = e;
    while let Some(suivante) = courante.source() {
        courante = suivante;
    }
    courante.to_string()
}

/// Règle 2 : `is_tls()`, ou un `rustls::Error` dans la chaîne `source()`.
fn regle_2_tls(e: &SmtpError) -> bool {
    e.is_tls() || porte_une_erreur_rustls(e)
}

/// Règle 3 : une erreur **cliente** de lettre qui parle de STARTTLS ou d'un mécanisme
/// d'authentification (D11 : la cause est le réglage TLS, non l'identifiant).
fn regle_3_tls_cote_client(e: &SmtpError) -> bool {
    e.is_client() && {
        let chaine = texte_de_la_chaine(e);
        chaine.contains("STARTTLS") || chaine.contains("authentication mechanism")
    }
}

/// Le `Display` de chaque maillon de la chaîne `source()`, mis bout à bout.
fn texte_de_la_chaine(e: &SmtpError) -> String {
    let mut texte = e.to_string();
    let mut courante = e.source();
    while let Some(err) = courante {
        texte.push_str(" | ");
        texte.push_str(&err.to_string());
        courante = err.source();
    }
    texte
}

/// Un `rustls::Error` est-il dans la chaîne `source()` ? tokio-rustls l'emballe dans un
/// `io::Error` (`InvalidData`) dont la `source()` **saute** l'erreur emballée : il faut
/// `get_ref()` puis `downcast_ref`.
fn porte_une_erreur_rustls(e: &SmtpError) -> bool {
    let mut courante = e.source();
    while let Some(err) = courante {
        if err.downcast_ref::<rustls::Error>().is_some() {
            return true;
        }
        if let Some(io) = err.downcast_ref::<std::io::Error>()
            && io
                .get_ref()
                .is_some_and(|inner| inner.downcast_ref::<rustls::Error>().is_some())
        {
            return true;
        }
        courante = err.source();
    }
    false
}
