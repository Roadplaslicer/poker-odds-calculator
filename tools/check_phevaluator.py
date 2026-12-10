"""Independent cross-check: exact equity with phevaluator (pip install phevaluator).

python tools/check_phevaluator.py AsAh KdKc
python tools/check_phevaluator.py Ah5h QcQd JsTs --board 9h8h2c
Prints [boards, [[win %, tie %, equity %], ...]]. Slow (pure Python loop), about a minute preflop.
"""
import sys, itertools, json
from phevaluator import evaluate_cards
RANKS="23456789TJQKA"; SUITS="cdhs"
def split(s): return [s[i:i+2] for i in range(0,len(s),2)]
def run(hands, board=""):
    hands=[split(h) for h in hands]; b=split(board)
    used=set(sum(hands,[])+b)
    deck=[r+s for r in RANKS for s in SUITS if r+s not in used]
    n=len(hands); win=[0]*n; tie=[0]*n; eq=[0.0]*n; tot=0
    for extra in itertools.combinations(deck,5-len(b)):
        full=b+list(extra)
        v=[evaluate_cards(*(h+full)) for h in hands]
        best=min(v); k=v.count(best); tot+=1
        for i in range(n):
            if v[i]==best:
                eq[i]+=1/k
                if k==1: win[i]+=1
                else: tie[i]+=1
    return tot,[(round(100*win[i]/tot,3),round(100*tie[i]/tot,3),round(100*eq[i]/tot,3)) for i in range(n)]
if __name__=="__main__":
    args=sys.argv[1:]; board=""
    if "--board" in args:
        j=args.index("--board"); board=args[j+1]; args=args[:j]+args[j+2:]
    print(json.dumps(run(args,board)))
