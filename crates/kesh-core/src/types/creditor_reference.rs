//! La référence de créancier structurée **RF** (ISO 11649, « référence SCOR »)
//! — Story tva4b-3 (AC-1, AC-3) : la référence avec laquelle l'AFC demande le
//! paiement d'un décompte de TVA.
//!
//! **Une seule règle** de contrôle ([`CreditorReference::parse`]) et **une
//! seule** de recherche dans un texte ([`CreditorReference::trouver_dans`]),
//! publiques : la lecture du PDF du portail et le rapprochement du paiement
//! (tva4b-4) les emploient, sans seconde règle. Le calcul MOD-97 est celui de
//! l'IBAN ([`super::mod97::reste_mod97`]).

use std::fmt;
use std::str::FromStr;

use super::mod97::reste_mod97;

/// Longueur normalisée minimale : `RF`, deux chiffres de contrôle, un caractère.
const LONGUEUR_MIN: usize = 5;
/// Longueur normalisée maximale (ISO 11649).
const LONGUEUR_MAX: usize = 25;

/// Pourquoi une référence RF est refusée — raison stable, rendue par l'API
/// (`400 VAT_RF_REFERENCE_INVALID`, `details.reason`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusReferenceRf {
    /// Ne commence pas par `RF`, caractère autre qu'alphanumérique ASCII, ou
    /// positions 3-4 non numériques.
    Format,
    /// Moins de 5 ou plus de 25 caractères normalisés.
    Longueur,
    /// Chiffres de contrôle `00`, `01` ou `99` (ISO 11649 les calcule
    /// `98 − reste` : de 02 à 98).
    ChiffresDeControle,
    /// Le reste MOD-97 ne vaut pas 1.
    Somme,
}

impl RefusReferenceRf {
    /// La raison stable : `format`, `length`, `check_digits`, `checksum`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Format => "format",
            Self::Longueur => "length",
            Self::ChiffresDeControle => "check_digits",
            Self::Somme => "checksum",
        }
    }
}

impl fmt::Display for RefusReferenceRf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Une référence RF valide, **normalisée** (sans blanc, en majuscules) : la
/// forme que la contrainte `chk_vat_returns_rf_reference` admet.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CreditorReference(String);

impl CreditorReference {
    /// Contrôle et normalise une référence RF : blancs Unicode retirés
    /// (`char::is_whitespace`), majuscules ASCII, puis, dans cet ordre, la
    /// forme, la longueur, les chiffres de contrôle et la somme MOD-97.
    pub fn parse(brut: &str) -> Result<Self, RefusReferenceRf> {
        let s: String = brut
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_uppercase())
            .collect();
        if !s.starts_with("RF")
            || !s.chars().all(|c| c.is_ascii_alphanumeric())
            || !s.chars().skip(2).take(2).all(|c| c.is_ascii_digit())
        {
            return Err(RefusReferenceRf::Format);
        }
        if !(LONGUEUR_MIN..=LONGUEUR_MAX).contains(&s.len()) {
            return Err(RefusReferenceRf::Longueur);
        }
        if matches!(&s[2..4], "00" | "01" | "99") {
            return Err(RefusReferenceRf::ChiffresDeControle);
        }
        let rearrangee = format!("{}{}", &s[4..], &s[..4]);
        if reste_mod97(&rearrangee) != Some(1) {
            return Err(RefusReferenceRf::Somme);
        }
        Ok(Self(s))
    }

    /// La forme normalisée (`RF18539007547034`).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// La forme imprimée, par groupes de quatre (`RF18 5390 0754 7034`).
    pub fn formatted(&self) -> String {
        self.0
            .as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).expect("une référence RF est ASCII"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Les références RF valides d'un texte, **normalisées**, dédoublonnées,
    /// dans l'ordre d'apparition — la **seule** règle de recherche (AC-3).
    ///
    /// À chaque `RF` (casse indifférente) en début de texte ou après un
    /// caractère non alphanumérique : lire les groupes alphanumériques ASCII
    /// qui suivent, séparés par **un seul** blanc autre qu'un saut de ligne,
    /// jusqu'au premier autre caractère, deux blancs, un saut de ligne, ou le
    /// groupe qui porterait le total au-delà de 25 caractères (non lu). Toutes
    /// les concaténations des groupes `1..k` que [`Self::parse`] accepte sont
    /// rendues — un groupe n'est jamais coupé, et aucune n'est choisie : une
    /// référence suivie de chiffres peut valider une concaténation plus longue
    /// par hasard (une fois sur 97), l'appelant dit alors l'ambiguïté. Un
    /// groupe lu qui commence par `RF` est aussi essayé comme début d'une
    /// autre référence.
    pub fn trouver_dans(texte: &str) -> Vec<CreditorReference> {
        let car: Vec<char> = texte.chars().collect();
        let mut trouvees: Vec<CreditorReference> = Vec::new();
        let mut i = 0;
        while i + 1 < car.len() {
            let debut_de_mot = i == 0 || !car[i - 1].is_alphanumeric();
            if !(debut_de_mot
                && car[i].eq_ignore_ascii_case(&'R')
                && car[i + 1].eq_ignore_ascii_case(&'F'))
            {
                i += 1;
                continue;
            }
            let mut groupes: Vec<String> = Vec::new();
            let mut total = 0usize;
            let mut j = i;
            loop {
                let g_debut = j;
                while j < car.len() && car[j].is_ascii_alphanumeric() {
                    j += 1;
                }
                let longueur = j - g_debut;
                if longueur == 0 || total + longueur > LONGUEUR_MAX {
                    break;
                }
                total += longueur;
                groupes.push(car[g_debut..j].iter().collect());
                // Un seul blanc (hors saut de ligne), suivi d'un groupe.
                if j + 1 < car.len() && est_separateur(car[j]) && car[j + 1].is_ascii_alphanumeric()
                {
                    j += 1;
                } else {
                    break;
                }
            }
            let mut concat = String::new();
            for g in &groupes {
                concat.push_str(g);
                if let Ok(r) = Self::parse(&concat)
                    && !trouvees.contains(&r)
                {
                    trouvees.push(r);
                }
            }
            // La recherche reprend juste après ce `RF`, non après les groupes
            // lus : un groupe lu qui commence lui-même par `RF` (une seconde
            // référence sur la même ligne) est essayé à son tour (revue de
            // code P1, L3) — deux références rendues, l'appelant dit
            // l'ambiguïté.
            i += 2;
        }
        trouvees
    }
}

/// Un blanc qui sépare deux groupes d'une référence : tout blanc Unicode sauf
/// un saut de ligne (ni `\n`, `\r`, tabulation verticale, saut de page, ni les
/// séparateurs de ligne et de paragraphe).
fn est_separateur(c: char) -> bool {
    c.is_whitespace()
        && !matches!(
            c,
            '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
}

impl fmt::Display for CreditorReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for CreditorReference {
    type Err = RefusReferenceRf;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

#[cfg(test)]
#[path = "creditor_reference_tests.rs"]
mod tests;
