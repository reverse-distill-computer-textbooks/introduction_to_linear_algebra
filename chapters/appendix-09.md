# Appendix 9 · Elimination and Factorization

## Why and when

Elimination records row operations that turn A into upper-triangular U. With pivoting, write PA=LU and apply P to b as part of the solve. A nonzero but tiny pivot may amplify roundoff; pivoting changes the order without changing the underlying system. For symmetric positive-definite problems, Cholesky uses symmetry and needs neither a general LU storage layout nor row exchanges in exact arithmetic.

## Worked check

**Question.** Perform the first partial-pivoting step on A=[[0,2],[3,4]]. What is the new first pivot?

**Answer.** Swap the rows; the first pivot is 3. The remaining first-column entry is already zero, so this elimination multiplier is zero. The same row swap must be applied to b.
