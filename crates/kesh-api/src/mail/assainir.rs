//! Story 66-1a (#1771, F9, D10) — l'assainissement d'un texte de serveur SMTP avant de le
//! rendre ou de le journaliser.
//!
//! Neutre, comme [`crate::mail::echec`] : réemployable par #1772 (raison d'un échec d'envoi
//! de facture). La protection des secrets est **l'assainissement**, non l'omission (D11) :
//! le détail est toujours rendu, débarrassé de ce qui pourrait trahir l'identifiant SMTP.

use crate::config::Config;
use crate::mail::echec::TexteServeurBrut;

/// Longueur maximale d'un texte assaini, en caractères.
pub const ASSAINI_MAX_CHARS: usize = 500;

/// Longueur en deçà de laquelle un mot de passe n'est **pas** retiré à l'état nu : un secret
/// de trois lettres retiré partout détruirait le texte (« 535 5.7.8 … »). Ses encodages
/// base64 sont, eux, toujours retirés (L13-P5).
pub const MOT_DE_PASSE_NU_MIN_CHARS: usize = 6;

/// Ce qui tient lieu d'un secret retiré.
const MASQUE: &str = "***";

/// Les secrets SMTP de l'installation, pour l'assainissement : l'utilisateur et le mot de
/// passe (`KESH_SMTP_USER`, `KESH_SMTP_PASSWORD`).
///
/// `Debug` masqué : la structure ne se journalise pas.
#[derive(Clone, Default)]
pub struct SecretsSmtp {
    utilisateur: Option<String>,
    mot_de_passe: Option<String>,
}

impl std::fmt::Debug for SecretsSmtp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretsSmtp(<masqués>)")
    }
}

impl SecretsSmtp {
    /// Les secrets de la configuration.
    pub fn from_config(config: &Config) -> Self {
        Self::new(
            config.smtp_user.clone(),
            config.smtp_password().map(str::to_string),
        )
    }

    /// Des secrets donnés (tests).
    pub fn new(utilisateur: Option<String>, mot_de_passe: Option<String>) -> Self {
        Self {
            utilisateur: utilisateur.filter(|u| !u.is_empty()),
            mot_de_passe: mot_de_passe.filter(|p| !p.is_empty()),
        }
    }

    /// Les chaînes à retirer, de la plus longue à la plus courte : base64 de l'échange
    /// `AUTH PLAIN` (`\0user\0pass`), base64 du mot de passe et de l'utilisateur
    /// (`AUTH LOGIN`), chacun avec et sans son remplissage `=`, puis le mot de passe nu
    /// s'il est assez long.
    fn motifs(&self) -> Vec<String> {
        let mut motifs = Vec::new();
        let mut encodes = |octets: &[u8]| {
            let b64 = base64(octets);
            let sans_remplissage = b64.trim_end_matches('=').to_string();
            motifs.push(b64);
            if sans_remplissage.len() >= 4 {
                motifs.push(sans_remplissage);
            }
        };
        if let (Some(u), Some(p)) = (&self.utilisateur, &self.mot_de_passe) {
            encodes(format!("\0{u}\0{p}").as_bytes());
        }
        if let Some(p) = &self.mot_de_passe {
            encodes(p.as_bytes());
        }
        if let Some(u) = &self.utilisateur {
            encodes(u.as_bytes());
        }
        if let Some(p) = &self.mot_de_passe
            && p.chars().count() >= MOT_DE_PASSE_NU_MIN_CHARS
        {
            motifs.push(p.clone());
        }
        motifs.retain(|m| !m.is_empty());
        motifs.sort_by_key(|m| std::cmp::Reverse(m.len()));
        motifs
    }
}

/// Assainit un texte de serveur (F9 (b)) : retrait de toute occurrence des secrets
/// ([`SecretsSmtp::motifs`]), puis des caractères de contrôle (remplacés par une espace),
/// puis coupe à [`ASSAINI_MAX_CHARS`] caractères.
///
/// Les secrets se retirent **avant** les contrôles : un CR/LF glissé dans un secret
/// encodé ne le soustrait pas au retrait.
pub fn assainir(texte: &TexteServeurBrut, secrets: &SecretsSmtp) -> String {
    let mut sortie = texte.brut().to_string();
    for motif in secrets.motifs() {
        sortie = sortie.replace(&motif, MASQUE);
    }
    let sans_controles: String = sortie
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    sans_controles
        .trim()
        .chars()
        .take(ASSAINI_MAX_CHARS)
        .collect()
}

/// L'encodage base64 standard (RFC 4648, alphabet `A–Z a–z 0–9 + /`, remplissage `=`) —
/// celui de lettre pour `AUTH PLAIN` et `AUTH LOGIN`. Public pour que les tests cherchent
/// les mêmes formes que l'assainissement retire.
pub fn base64(octets: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut sortie = String::with_capacity(octets.len().div_ceil(3) * 4);
    for bloc in octets.chunks(3) {
        let b = [
            bloc[0],
            bloc.get(1).copied().unwrap_or(0),
            bloc.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        sortie.push(ALPHABET[(n >> 18) as usize & 63] as char);
        sortie.push(ALPHABET[(n >> 12) as usize & 63] as char);
        sortie.push(if bloc.len() > 1 {
            ALPHABET[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        sortie.push(if bloc.len() > 2 {
            ALPHABET[n as usize & 63] as char
        } else {
            '='
        });
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secrets() -> SecretsSmtp {
        SecretsSmtp::new(
            Some("kesh-user".to_string()),
            Some("motDePasse-Tres-Secret".to_string()),
        )
    }

    fn brut(s: &str) -> TexteServeurBrut {
        TexteServeurBrut::new(s.to_string())
    }

    #[test]
    fn base64_suit_la_rfc_4648() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(b"\0u\0p"), "AHUAcA==");
    }

    #[test]
    fn le_mot_de_passe_et_ses_encodages_sont_retires() {
        let s = secrets();
        let plain = base64(b"\0kesh-user\0motDePasse-Tres-Secret");
        let login_u = base64(b"kesh-user");
        let login_p = base64(b"motDePasse-Tres-Secret");
        let texte = format!(
            "535 refusé : AUTH PLAIN {plain} ; LOGIN {login_u} {login_p} ; nu motDePasse-Tres-Secret \
             et encore motDePasse-Tres-Secret"
        );
        let a = assainir(&brut(&texte), &s);
        for secret in [
            plain.as_str(),
            login_u.as_str(),
            login_p.as_str(),
            "motDePasse-Tres-Secret",
        ] {
            assert!(!a.contains(secret), "« {secret} » reste dans « {a} »");
        }
        assert!(a.contains("535 refusé"), "le reste du texte demeure : {a}");
        // Occurrences multiples : toutes retirées.
        assert_eq!(a.matches(MASQUE).count(), 5, "{a}");
    }

    #[test]
    fn les_controles_sont_retires() {
        let a = assainir(&brut("ligne 1\r\nligne 2\t\u{0}fin\u{7f}"), &secrets());
        assert!(!a.chars().any(char::is_control), "{a:?}");
        assert!(a.contains("ligne 1") && a.contains("ligne 2") && a.contains("fin"));
    }

    #[test]
    fn le_texte_est_coupe_a_500_caracteres() {
        let a = assainir(&brut(&"é".repeat(800)), &secrets());
        assert_eq!(a.chars().count(), ASSAINI_MAX_CHARS);
    }

    /// Bord (L13-P5) : un mot de passe de moins de six caractères n'est pas retiré nu (il
    /// détruirait le texte), mais ses encodages base64 le sont toujours.
    #[test]
    fn un_mot_de_passe_court_n_est_retire_que_sous_ses_encodages() {
        let s = SecretsSmtp::new(Some("u".to_string()), Some("535".to_string()));
        let plain = base64(format!("\0u\0{}", "535").as_bytes());
        let texte = format!("535 5.7.8 refus ; AUTH PLAIN {plain} ; {}", base64(b"535"));
        let a = assainir(&brut(&texte), &s);
        assert!(
            a.starts_with("535 5.7.8 refus"),
            "le code reste lisible : {a}"
        );
        assert!(!a.contains(&plain), "{a}");
        assert!(!a.contains(&base64(b"535")), "{a}");
    }

    #[test]
    fn sans_secrets_le_texte_n_est_que_nettoye() {
        let a = assainir(&brut("  550 non\n"), &SecretsSmtp::default());
        assert_eq!(a, "550 non");
    }

    #[test]
    fn le_debug_des_secrets_et_du_texte_brut_est_masque() {
        for d in [
            format!("{:?}", secrets()),
            format!("{:?}", brut("motDePasse-Tres-Secret")),
        ] {
            assert!(!d.contains("Tres-Secret"), "{d}");
            assert!(!d.contains("kesh-user"), "{d}");
        }
    }
}
