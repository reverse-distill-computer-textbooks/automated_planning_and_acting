"""Finite paper-inspection model. State 0 is inspected (terminal success)."""
from itertools import product
import sys


def winning(rows, fair):
    keep = 7
    while True:
        reach = 1
        while True:
            nxt = reach
            for s, actions in enumerate(rows, 1):
                for a in actions:
                    if a and (a & ~(keep if fair else reach)) == 0 and a & reach:
                        nxt |= 1 << s
            if reach == nxt:
                break
            reach = nxt
        if not fair or reach == keep:
            return reach
        keep = reach


def oracle(rows, start, fair):
    for choices in product(range(2), repeat=2):
        edges = [[], *[[i for i in range(3) if rows[s][choices[s]] & (1 << i)]
                       for s in range(2)]]
        seen, todo = set(), [start]
        while todo:
            s = todo.pop()
            if s not in seen:
                seen.add(s)
                todo.extend(edges[s])
        if any(s and not edges[s] for s in seen):
            continue
        if fair:
            def goal(s, trail):
                return s == 0 or s not in trail and any(
                    goal(t, trail | {s}) for t in edges[s])
            if all(goal(s, set()) for s in seen):
                return True
        else:
            def terminates(s, trail):
                return s == 0 or s not in trail and all(
                    terminates(t, trail | {s}) for t in edges[s])
            if terminates(start, set()):
                return True
    return False


def check():
    for a, b, c, d in product(range(8), repeat=4):
        rows = [[a, b], [c, d]]
        for fair in (False, True):
            w = winning(rows, fair)
            for start in (1, 2):
                assert bool(w & (1 << start)) == oracle(rows, start, fair)
    print("8192 model/start pairs checked under both semantics")


def demo():
    for name, a, b in [("Retry", 3, 0), ("Permanent fault", 7, 0), ("Paper fallback", 7, 1)]:
        rows = [[a, b], [0, 0]]
        print(f"{name}: strong={int(bool(winning(rows, False) & 2))}, fair={int(bool(winning(rows, True) & 2))}")


if __name__ == "__main__":
    check() if "--test" in sys.argv[1:] else demo()
