# Appendix 2 · Matrix Factorizations

## Why and when

Choose a decomposition by the expected operation. LU with row permutations handles general square solves and reuses work across right-hand sides. QR makes projections and least squares transparent. The SVD exposes rank and the directions least well observed by A, including on rectangular data. The spectral theorem instead uses an orthogonal eigenbasis for real symmetric matrices. Rank factorization CR preserves selected original columns and is useful when those columns have an interpretation.

## Worked check

**Question.** A full-column-rank 8×3 system has inconsistent observations. How can a thin QR solve it?

**Answer.** With A=QR and QᵀQ=I, project b using QQᵀb and solve Rx=Qᵀb. The residual is orthogonal to every column of A.
