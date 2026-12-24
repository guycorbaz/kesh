//! Le reste ISO 7064 MOD 97-10 d'une chaîne **déjà réarrangée** — la seule
//! écriture du calcul dans `kesh-core` (Story tva4b-3, AC-2), partagée par
//! l'IBAN ([`super::Iban`]) et la référence RF ([`super::CreditorReference`],
//! ISO 11649).
//!
//! Chaque chiffre vaut lui-même, chaque lettre ASCII (casse indifférente) vaut
//! `A = 10 … Z = 35` ; le reste se calcule par pas, sans grand entier.

/// Le reste modulo 97 de `rearrangee` lue comme un nombre (lettres converties),
/// ou `None` si elle porte un caractère qui n'est pas alphanumérique ASCII.
/// Un IBAN ou une référence RF est valide quand ce reste vaut `1`.
pub(crate) fn reste_mod97(rearrangee: &str) -> Option<u32> {
    let mut reste: u32 = 0;
    for c in rearrangee.chars() {
        if c.is_ascii_digit() {
            reste = (reste * 10 + (c as u32 - '0' as u32)) % 97;
        } else if c.is_ascii_alphabetic() {
            let valeur = c.to_ascii_uppercase() as u32 - 'A' as u32 + 10;
            reste = (reste * 100 + valeur) % 97;
        } else {
            return None;
        }
    }
    Some(reste)
}
