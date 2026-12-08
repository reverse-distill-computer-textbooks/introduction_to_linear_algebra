# Appendix 1 · The Ranks of AB and A + B

## Why and when

Rank measures how many independent directions emerge, not how many entries are nonzero. For compatible matrices, rank(AB) ≤ min(rank(A),rank(B)): the image of B can partly land in the nullspace of A. For equal-size matrices, rank(A+B) ≤ rank(A)+rank(B), because its outputs lie in the sum of the two column spaces. Neither bound guarantees equality; checking alignment and cancellation is the point.

## Worked check

**Question.** Let A=diag(1,0) and B=diag(0,1). Find both ranks.

**Answer.** AB=0, so its rank is zero. A+B is the identity, so its rank is two, despite both summands having rank one.
