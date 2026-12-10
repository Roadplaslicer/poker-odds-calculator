//! Python bindings (build with `maturin develop --release --features python`).

use crate::card::parse_cards;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

fn cards(text: &str) -> PyResult<Vec<crate::Card>> {
    parse_cards(text).map_err(|e| PyValueError::new_err(e.0))
}

/// equity(hands, board="", dead="", threads=0) -> dict
///
/// Exact equity of two to ten Hold'em hands. `hands` is a list such as
/// ["AhKh", "QsQd"]; `board` holds 0, 3, 4 or 5 cards.
#[pyfunction]
#[pyo3(signature = (hands, board="", dead="", threads=0))]
fn equity<'py>(
    py: Python<'py>,
    hands: Vec<String>,
    board: &str,
    dead: &str,
    threads: usize,
) -> PyResult<Bound<'py, PyDict>> {
    let parsed: Vec<_> = hands.iter().map(|h| cards(h)).collect::<PyResult<_>>()?;
    let board = cards(board)?;
    let dead = cards(dead)?;
    let r = py
        .detach(|| crate::equity(&parsed, &board, &dead, threads))
        .map_err(|e| PyValueError::new_err(e.0))?;
    let out = PyDict::new(py);
    out.set_item("boards", r.boards)?;
    let mut players = Vec::new();
    for (i, h) in hands.iter().enumerate() {
        let d = PyDict::new(py);
        d.set_item("hand", h)?;
        d.set_item("win", r.win(i))?;
        d.set_item("tie", r.tie(i))?;
        d.set_item("equity", r.equity(i))?;
        d.set_item("wins", r.players[i].wins)?;
        d.set_item("ties", r.players[i].ties)?;
        players.push(d);
    }
    out.set_item("players", players)?;
    Ok(out)
}

/// evaluate(cards) -> (value, category)
///
/// Strength of 5 to 7 cards; a larger value is a stronger hand.
#[pyfunction]
fn evaluate(text: &str) -> PyResult<(u32, &'static str)> {
    let v = crate::evaluate(text).map_err(|e| PyValueError::new_err(e.0))?;
    Ok((v, crate::category_name(v)))
}

#[pymodule]
fn pokerodds(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(equity, m)?)?;
    m.add_function(wrap_pyfunction!(evaluate, m)?)?;
    Ok(())
}
