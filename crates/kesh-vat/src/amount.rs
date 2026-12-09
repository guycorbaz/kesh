//! Montants et taux, en entiers : jamais de flottant.
//!
//! Un montant est un nombre entier de **centimes** (`amountType` d'eCH-0217 : `xs:decimal`, deux
//! décimales au plus). Un taux est un nombre entier de **centièmes de pour cent** (`percentType` :
//! 0 à 100, deux décimales au plus).

use std::fmt;

/// Erreur de lecture d'un montant ou d'un taux écrit en texte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

/// Montant en centimes (`amountType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(i64);

impl Amount {
    /// Zéro.
    pub const ZERO: Amount = Amount(0);

    /// Montant à partir d'un nombre de centimes.
    pub const fn from_cents(cents: i64) -> Amount {
        Amount(cents)
    }

    /// Nombre de centimes.
    pub const fn cents(self) -> i64 {
        self.0
    }

    /// Lit `"-1234.5"`, `"0.05"`, `"12"`. Refuse plus de deux décimales, les séparateurs de
    /// milliers, l'exposant, le signe `+`, les blancs et un nombre de plus de quinze chiffres
    /// entiers.
    pub fn parse(s: &str) -> Result<Amount, ParseError> {
        let invalid = || ParseError(format!("montant invalide : {s:?}"));
        let (neg, body) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };
        let (int, dec) = match body.split_once('.') {
            Some((i, d)) => {
                if d.is_empty() {
                    return Err(invalid());
                }
                (i, d)
            }
            None => (body, ""),
        };
        if int.is_empty() || !int.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid());
        }
        if !dec.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid());
        }
        if dec.len() > 2 {
            return Err(ParseError(format!(
                "montant à plus de deux décimales : {s:?}"
            )));
        }
        if int.len() > 15 {
            return Err(ParseError(format!("montant trop grand : {s:?}")));
        }
        let i: i64 = int.parse().map_err(|_| invalid())?;
        let d: i64 = match dec.len() {
            0 => 0,
            1 => dec.parse::<i64>().map_err(|_| invalid())? * 10,
            _ => dec.parse::<i64>().map_err(|_| invalid())?,
        };
        let v = i * 100 + d;
        Ok(Amount(if neg { -v } else { v }))
    }
}

impl fmt::Display for Amount {
    /// Toujours deux décimales, point décimal, sans séparateur : `-1234.50`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let a = self.0.unsigned_abs();
        write!(f, "{sign}{}.{:02}", a / 100, a % 100)
    }
}

/// Taux en centièmes de pour cent (`percentType` : de 0 à 100 inclus).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaxRate(u32);

impl TaxRate {
    /// Taux maximal : 100 %.
    pub const MAX_HUNDREDTHS: u32 = 10_000;

    /// Taux à partir de centièmes de pour cent (`810` pour 8,1 %). Refuse au-delà de 100 %.
    pub fn from_hundredths(h: u32) -> Result<TaxRate, ParseError> {
        if h > Self::MAX_HUNDREDTHS {
            return Err(ParseError(format!("taux hors de 0 à 100 : {h} centièmes")));
        }
        Ok(TaxRate(h))
    }

    /// Taux pour une constante connue juste (`810` pour 8,1 %), utilisable en `const`.
    ///
    /// Réservé aux constantes : si `h` dépasse 100 %, l'évaluation d'une constante échoue à la
    /// compilation, et un appel hors contexte constant **panique**. Hors constante, employer
    /// [`TaxRate::from_hundredths`].
    pub const fn new_const(h: u32) -> TaxRate {
        assert!(h <= Self::MAX_HUNDREDTHS, "taux hors de 0 à 100");
        TaxRate(h)
    }

    /// Centièmes de pour cent.
    pub const fn hundredths(self) -> u32 {
        self.0
    }

    /// Lit `"8.1"`, `"8.10"`, `"0"`, `"100"`.
    pub fn parse(s: &str) -> Result<TaxRate, ParseError> {
        let m = Amount::parse(s).map_err(|_| ParseError(format!("taux invalide : {s:?}")))?;
        if m.0 < 0 || m.0 > i64::from(Self::MAX_HUNDREDTHS) {
            return Err(ParseError(format!("taux hors de 0 à 100 : {s:?}")));
        }
        Ok(TaxRate(m.0 as u32))
    }
}

impl fmt::Display for TaxRate {
    /// Forme la plus courte : `8.1`, `2.6`, `0`, `10`, `3.75`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (i, d) = (self.0 / 100, self.0 % 100);
        if d == 0 {
            write!(f, "{i}")
        } else if d % 10 == 0 {
            write!(f, "{i}.{}", d / 10)
        } else {
            write!(f, "{i}.{d:02}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_read_and_written() {
        for (input, shown) in [
            ("0", "0.00"),
            ("1.2", "1.20"),
            ("-27014", "-27014.00"),
            ("4207.31", "4207.31"),
            ("-0.05", "-0.05"),
            ("0.5", "0.50"),
            ("999999999999999.99", "999999999999999.99"),
        ] {
            assert_eq!(Amount::parse(input).unwrap().to_string(), shown, "{input}");
        }
        assert_eq!(Amount::parse("-0.05").unwrap(), Amount::from_cents(-5));
        assert_eq!(Amount::from_cents(-123_450).to_string(), "-1234.50");
        for bad in [
            "1.234",
            "1'234.00",
            "1,5",
            "+1",
            "1e3",
            "",
            ".5",
            "5.",
            "-",
            "--1",
            "1.2.3",
            " 1",
            "1 ",
            "1234567890123456",
        ] {
            assert!(Amount::parse(bad).is_err(), "{bad:?} aurait dû être refusé");
        }
    }

    #[test]
    fn rates_shortest_form() {
        for (input, shown) in [
            ("8.1", "8.1"),
            ("8.10", "8.1"),
            ("2.6", "2.6"),
            ("0", "0"),
            ("100", "100"),
            ("3.75", "3.75"),
            ("0.1", "0.1"),
        ] {
            assert_eq!(TaxRate::parse(input).unwrap().to_string(), shown);
        }
        assert!(TaxRate::parse("100.01").is_err());
        assert!(TaxRate::parse("-1").is_err());
        assert!(TaxRate::parse("8.125").is_err());
        assert!(TaxRate::from_hundredths(10_001).is_err());
        assert_eq!(
            TaxRate::from_hundredths(810).unwrap(),
            TaxRate::new_const(810)
        );
    }
}
