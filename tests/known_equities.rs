//! Equities checked against an independent enumeration with the
//! phevaluator Python package (same boards, different evaluator).
//! Figures are percentages rounded to three decimals: (win, tie, equity).

use pokerodds::{equity, parse_cards};

fn check(hands: &[&str], board: &str, boards: u64, expected: &[(f64, f64, f64)]) {
    let hs: Vec<_> = hands.iter().map(|h| parse_cards(h).unwrap()).collect();
    let r = equity(&hs, &parse_cards(board).unwrap(), &[], 0).unwrap();
    assert_eq!(r.boards, boards, "{:?}", hands);
    for (i, &(w, t, e)) in expected.iter().enumerate() {
        let close = |a: f64, b: f64| (100.0 * a - b).abs() < 0.0006;
        assert!(close(r.win(i), w), "{} win {}", hands[i], 100.0 * r.win(i));
        assert!(close(r.tie(i), t), "{} tie {}", hands[i], 100.0 * r.tie(i));
        assert!(close(r.equity(i), e), "{} equity {}", hands[i], 100.0 * r.equity(i));
    }
    let total: f64 = (0..hands.len()).map(|i| r.equity(i)).sum();
    assert!((total - 1.0).abs() < 1e-12);
}

#[test]
fn aces_vs_kings_different_suits() {
    check(&["AsAh", "KdKc"], "", 1_712_304, &[(81.065, 0.382, 81.255), (18.554, 0.382, 18.745)]);
}

#[test]
fn aces_vs_kings_same_suits() {
    check(&["AhAs", "KhKs"], "", 1_712_304, &[(82.365, 0.544, 82.637), (17.092, 0.544, 17.363)]);
}

#[test]
fn suited_ace_king_vs_queens() {
    check(&["AhKh", "QsQd"], "", 1_712_304, &[(46.018, 0.393, 46.214), (53.589, 0.393, 53.786)]);
}

#[test]
fn small_pair_vs_suited_overcards() {
    check(&["7c7d", "AsKs"], "", 1_712_304, &[(51.951, 0.340, 52.121), (47.709, 0.340, 47.879)]);
}

#[test]
fn three_way_preflop() {
    check(
        &["AhKd", "8c8s", "6h5h"],
        "",
        1_370_754,
        &[(38.054, 0.221, 38.128), (42.475, 0.221, 42.549), (19.250, 0.221, 19.324)],
    );
}

#[test]
fn turn_flush_draw_vs_set() {
    check(&["AhKh", "QsQd"], "Qh7h2c3d", 44, &[(15.909, 0.0, 15.909), (84.091, 0.0, 84.091)]);
}

#[test]
fn three_way_on_the_flop() {
    check(
        &["Ah5h", "QcQd", "JsTs"],
        "9h8h2c",
        903,
        &[(47.065, 0.0, 47.065), (39.646, 0.0, 39.646), (13.289, 0.0, 13.289)],
    );
}

#[test]
fn river_is_a_single_board() {
    let hs = vec![parse_cards("AhKh").unwrap(), parse_cards("AdKd").unwrap()];
    let r = equity(&hs, &parse_cards("2c7s9dJcQs").unwrap(), &[], 0).unwrap();
    assert_eq!(r.boards, 1);
    assert_eq!(r.equity(0), 0.5);
    assert_eq!(r.players[0].ties, 1);
}

#[test]
fn dead_cards_shrink_the_deck() {
    let hs = vec![parse_cards("AsAh").unwrap(), parse_cards("KdKc").unwrap()];
    let r = equity(&hs, &[], &parse_cards("Ac").unwrap(), 0).unwrap();
    assert_eq!(r.boards, pokerodds::choose(47, 5));
}

#[test]
fn thread_count_does_not_change_the_answer() {
    let hs = vec![parse_cards("JcTc").unwrap(), parse_cards("9s9d").unwrap()];
    let one = equity(&hs, &[], &[], 1).unwrap();
    let many = equity(&hs, &[], &[], 8).unwrap();
    assert_eq!(one, many);
}

#[test]
fn bad_input_is_rejected() {
    let aa = parse_cards("AsAh").unwrap();
    assert!(equity(&[aa.clone()], &[], &[], 0).is_err());
    assert!(equity(&[aa.clone(), aa.clone()], &[], &[], 0).is_err());
    let kk = parse_cards("KdKc").unwrap();
    assert!(equity(&[aa.clone(), kk.clone()], &parse_cards("2c3c").unwrap(), &[], 0).is_err());
    assert!(equity(&[aa, kk], &[], &parse_cards("Kd").unwrap(), 0).is_err());
}
