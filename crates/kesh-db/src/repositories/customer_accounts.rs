//! Le compte d'un client (Story 72-1, #2083) : ses factures ouvertes et la
//! chronologie de ses pièces.

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use kesh_core::listing::SortDirection;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    fn jour(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn ligne(
        kind: ChronologyKind,
        date: NaiveDate,
        document_id: i64,
        amount: Option<Decimal>,
    ) -> ChronologyRow {
        ChronologyRow {
            kind,
            date,
            document_id,
            invoice_id: 1,
            number: None,
            invoice_number: None,
            amount,
            fee_amount: None,
            level_number: None,
            write_off_nature: None,
        }
    }

    /// Toutes les permutations de `v` (algorithme de Heap).
    fn permutations<T: Clone>(v: Vec<T>) -> Vec<Vec<T>> {
        fn heap<T: Clone>(k: usize, a: &mut Vec<T>, out: &mut Vec<Vec<T>>) {
            if k <= 1 {
                out.push(a.clone());
                return;
            }
            heap(k - 1, a, out);
            for i in 0..k - 1 {
                if k % 2 == 0 {
                    a.swap(i, k - 1);
                } else {
                    a.swap(0, k - 1);
                }
                heap(k - 1, a, out);
            }
        }
        let mut a = v;
        let mut out = Vec::new();
        let n = a.len();
        heap(n, &mut a, &mut out);
        out
    }

    fn cles(lignes: &[ChronologyLine]) -> Vec<(ChronologyKind, i64, Decimal)> {
        lignes
            .iter()
            .map(|l| (l.row.kind, l.row.document_id, l.running_balance))
            .collect()
    }

    /// Six pièces du même jour, dont deux factures.
    fn meme_jour() -> Vec<ChronologyRow> {
        let x = jour(3, 10);
        vec![
            ligne(ChronologyKind::Settlement, x, 3, Some(dec!(-40))),
            ligne(ChronologyKind::Invoice, x, 10, Some(dec!(100))),
            ligne(ChronologyKind::Reminder, x, 2, None),
            ligne(ChronologyKind::CreditNote, x, 5, Some(dec!(-100))),
            ligne(ChronologyKind::WriteOff, x, 1, Some(dec!(-10))),
            ligne(ChronologyKind::Invoice, x, 4, Some(dec!(100))),
        ]
    }

    /// AC 6 — à date égale : `invoice`, `creditNote`, `settlement`, `writeOff`,
    /// `reminder`, puis identifiant croissant ; **toute** permutation de l'entrée
    /// rend la même sortie. Un règlement du jour d'émission passe après sa
    /// facture : aucun solde courant négatif à cause de l'ordre. *Mutation M13.*
    #[test]
    fn ac6_ordre_a_date_egale_independant_de_l_entree() {
        let attendu = vec![
            (ChronologyKind::Invoice, 4, dec!(100)),
            (ChronologyKind::Invoice, 10, dec!(200)),
            (ChronologyKind::CreditNote, 5, dec!(100)),
            (ChronologyKind::Settlement, 3, dec!(60)),
            (ChronologyKind::WriteOff, 1, dec!(50)),
            (ChronologyKind::Reminder, 2, dec!(50)),
        ];
        let perms = permutations(meme_jour());
        assert_eq!(perms.len(), 720);
        for p in perms {
            let sortie = build_chronology(p, SortDirection::Asc);
            assert_eq!(cles(&sortie), attendu);
            assert!(sortie.iter().all(|l| l.running_balance >= Decimal::ZERO));
        }
    }

    /// AC 6 — un règlement daté de la **veille** de sa facture passe avant elle,
    /// avec un solde courant négatif (cas figé, écrit au manuel, non codé).
    #[test]
    fn ac6_un_reglement_de_la_veille_passe_avant_sa_facture() {
        let sortie = build_chronology(
            vec![
                ligne(ChronologyKind::Invoice, jour(3, 10), 7, Some(dec!(100))),
                ligne(ChronologyKind::Settlement, jour(3, 9), 8, Some(dec!(-100))),
            ],
            SortDirection::Asc,
        );
        assert_eq!(
            cles(&sortie),
            vec![
                (ChronologyKind::Settlement, 8, dec!(-100)),
                (ChronologyKind::Invoice, 7, dec!(0)),
            ]
        );
    }

    /// AC 4 — le solde courant se calcule dans l'ordre chronologique, toutes
    /// pièces comprises ; le sens `desc` rend la séquence **exactement inverse**,
    /// chaque pièce gardant son solde courant ; un rappel ne change pas le solde.
    /// *Mutations M5, M6.*
    #[test]
    fn ac4_le_sens_inverse_garde_le_solde_de_chaque_piece() {
        let mut rows = meme_jour();
        rows.push(ligne(
            ChronologyKind::Invoice,
            jour(1, 5),
            20,
            Some(dec!(30)),
        ));
        rows.push(ligne(
            ChronologyKind::Settlement,
            jour(4, 1),
            21,
            Some(dec!(-25)),
        ));
        let asc = build_chronology(rows.clone(), SortDirection::Asc);
        let desc = build_chronology(rows, SortDirection::Desc);
        assert_eq!(asc.len(), 8);
        assert_eq!(asc[0].row.document_id, 20, "le plus ancien d'abord");
        assert_eq!(asc[0].running_balance, dec!(30));
        assert_eq!(
            asc.last().unwrap().running_balance,
            dec!(55),
            "Σ des montants"
        );
        let mut inverse = cles(&desc);
        inverse.reverse();
        assert_eq!(inverse, cles(&asc), "desc = asc retourné, soldes compris");
        // Le rappel garde le solde de la pièce qui le précède.
        let r = asc
            .iter()
            .position(|l| l.row.kind == ChronologyKind::Reminder)
            .unwrap();
        assert_eq!(asc[r].running_balance, asc[r - 1].running_balance);
    }
}
