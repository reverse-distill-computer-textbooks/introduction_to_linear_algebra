# Appendix 4 · Codes and Algorithms for Numerical Linear Algebra

## Why and when

Distinguish the mathematical problem, a stable algorithm, and an efficient library implementation. Use a linear solve rather than forming an inverse when all you need is Ax=b. For dense matrices, use established factorizations; for sparse matrices, check storage and fill-in before choosing one. Independently inspect a scale-aware residual. A small residual signals a nearby solved problem, not necessarily a small error in x if A is ill-conditioned.

## Worked check

**Question.** Which factorization can efficiently handle one general nonsingular A with 20 right-hand sides?

**Answer.** Compute one pivoted LU, apply the permutation to each right-hand side, and reuse the lower- and upper-triangular solves. This avoids factoring A 20 times.
