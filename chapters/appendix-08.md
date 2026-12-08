# Appendix 8 · Markov Matrices and Perron-Frobenius

## Why and when

Use column-stochastic P when p is a column vector: nonnegative entries and unit column sums preserve total probability in pₖ₊₁=Ppₖ. A finite irreducible chain has a unique stationary distribution; aperiodicity is needed for convergence from arbitrary initial distributions. Positive P is a simpler sufficient condition for both. Verify the convention before identifying left versus right eigenvectors.

## Worked check

**Question.** For P=[[0,1],[1,0]], does iteration from p₀=(1,0) converge to its stationary distribution?

**Answer.** No. The unique stationary distribution is (1/2,1/2), but pₖ alternates between the two pure states. The eigenvalue −1 encodes period two.
