"""Run after `maturin develop --release` (or `pip install .`): pytest python/tests"""
import pytest
import pokerodds


def test_aces_vs_kings():
    r = pokerodds.equity(["AsAh", "KdKc"])
    assert r["boards"] == 1_712_304
    aa, kk = r["players"]
    assert round(100 * aa["equity"], 3) == 81.255
    assert round(100 * kk["equity"], 3) == 18.745
    assert aa["ties"] == kk["ties"]


def test_flop_three_way():
    r = pokerodds.equity(["Ah5h", "QcQd", "JsTs"], board="9h8h2c")
    assert r["boards"] == 903
    assert [round(100 * p["equity"], 3) for p in r["players"]] == [47.065, 39.646, 13.289]


def test_evaluate():
    value, name = pokerodds.evaluate("AsKsQsJsTs9h2c")
    assert name == "straight flush"
    assert pokerodds.evaluate("AcAdKcKdQh2c2d")[0] > pokerodds.evaluate("AcAdKcKdJh2c2d")[0]


def test_errors():
    with pytest.raises(ValueError):
        pokerodds.equity(["AsAh", "AsKd"])
    with pytest.raises(ValueError):
        pokerodds.evaluate("AsKs")
