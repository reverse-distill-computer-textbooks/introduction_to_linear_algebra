"""Exact rank factorization for tiny two-row matrices, C from the original A."""
from itertools import product, combinations
from math import prod


def factors(a):
    rows = [list(row) for row in a]
    pivots = []
    for col in range(3):
        i = len(pivots)
        j = next((j for j in range(i, 2) if rows[j][col]), None)
        if j is None:
            continue
        rows[i], rows[j] = rows[j], rows[i]
        pivot = rows[i][col]
        for k in range(2):
            if k != i and rows[k][col]:
                q = rows[k][col]
                rows[k] = [pivot*u-q*v for u,v in zip(rows[k],rows[i])]
        pivots.append(col)
    c = [[row[j] for j in pivots] for row in a]
    # The nonzero reduced rows are represented as numerator lists / denominators.
    return pivots, c, [(rows[i],rows[i][j]) for i,j in enumerate(pivots)]


def minor_rank(a, n):
    if any(a[0][i]*a[1][j] != a[0][j]*a[1][i]
           for i,j in combinations(range(n), 2)):
        return 2
    return int(any(a[i][j] for i in range(2) for j in range(n)))


def main():
    cases = 0
    ranks = [0]*3
    for t in product((-1,0,1), repeat=6):
        a = [t[:3],t[3:]]
        pivots,c,r = factors(a)
        assert pivots == [j for j in range(3) if minor_rank(a,j+1)>minor_rank(a,j)]
        d = prod(q for _,q in r)
        for i,j in product(range(2),range(3)):
            assert sum(c[i][p]*row[j]*(d//q) for p,(row,q) in enumerate(r)) == a[i][j]*d
        ranks[len(pivots)] += 1
        cases += 1
    assert cases == 729 and all(ranks)
    print("729 exact CR cases, with prefix ranks from minors and full reconstruction")


if __name__ == "__main__":
    main()
