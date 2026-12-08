# Appendix 3 · Counting Parameters in the Basic Factorizations

## Why and when

Count free parameters after constraints, not array entries. In a thin m×r orthonormal frame Q, QᵀQ=I imposes r(r+1)/2 independent constraints, so its dimension is mr−r(r+1)/2. A QR factorization with positive diagonal trades those constraints for the same number of free upper-triangular entries in R. In a rank-r product CR, replacing C by CS and R by S⁻¹R leaves the matrix unchanged for any invertible r×r S. Remove those r² redundancies to get r(m+n−r) dimensions.

## Worked check

**Question.** How many local degrees of freedom does a rank-2 real 5×4 matrix have?

**Answer.** 2(5+4−2)=14. Counting both factor arrays yields 10+8=18, but a change of basis in the two-dimensional intermediate space costs four redundant parameters.
