# Appendix 6 · Tensors

## Why and when

A data tensor can organize measurements across several indices, such as day × sensor × feature, rather than combining axes prematurely. Matricization exposes a selected axis to ordinary matrix tools, but different flattenings answer different questions. A rank-one outer product a⊗b⊗c describes separable variation along three axes; tensor rank is not generally recovered by one matrix SVD.

## Worked check

**Question.** A 4×3×2 data cube has one row per sensor after unfolding the second axis. What is the matrix size?

**Answer.** There are 3 sensors and 4·2=8 day-feature positions, so it is 3×8. Swapping the column order does not change this size, but the mapping back to data must be recorded.
