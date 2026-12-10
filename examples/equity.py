"""python examples/equity.py  (after maturin develop --release or pip install .)"""
import pokerodds

spots = [
    (["AsAh", "KdKc"], ""),
    (["AhKh", "QsQd"], ""),
    (["AhKh", "QsQd"], "Qh7h2c3d"),
]
for hands, board in spots:
    r = pokerodds.equity(hands, board=board)
    line = "  ".join(f"{p['hand']} {100 * p['equity']:.3f}%" for p in r["players"])
    print(f"{' vs '.join(hands):<14} board {board or '-':<9} {r['boards']:>9} boards  {line}")
