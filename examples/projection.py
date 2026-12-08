"""Exact least-squares projection onto a two-vector plane."""

from itertools import product
from fractions import Fraction


def dot(a,b):
    return sum(x*y for x,y in zip(a,b))


def normal_equations(u,v,b):
    uu,uv,vv = dot(u,u),dot(u,v),dot(v,v)
    d = uu*vv-uv*uv
    if not d:
        return None
    ub,vb = dot(u,b),dot(v,b)
    a,c = Fraction(vv*ub-uv*vb,d),Fraction(uu*vb-uv*ub,d)
    return tuple(a*x+c*y for x,y in zip(u,v))


def main():
    vs = list(product((-1,0,1),repeat=3))
    passed = rejected = 0
    for u,v in product(vs,repeat=2):
        n = tuple(u[(i+1)%3]*v[(i+2)%3]-u[(i+2)%3]*v[(i+1)%3] for i in range(3))
        nn = dot(n,n)
        for b in vs:
            p = normal_equations(u,v,b)
            if not nn:
                assert p is None
                rejected += 1
            else:
                # Independent geometric oracle: remove b's normal component.
                assert p == tuple(x-Fraction(dot(b,n)*y,nn) for x,y in zip(b,n))
                residual = tuple(x-y for x,y in zip(b,p))
                assert dot(u,residual) == dot(v,residual) == 0
                passed += 1
    assert passed+rejected == 19683
    print(f"{passed:,} exact projections; {rejected:,} dependent-column rejections")


if __name__ == "__main__":
    main()
