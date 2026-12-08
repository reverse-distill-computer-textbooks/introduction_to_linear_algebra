# Appendix 7 · The Condition Number of a Matrix Problem

## Why and when

Conditioning describes sensitivity inherent in the problem, independent of algorithm choice. In the Euclidean norm, an invertible matrix has κ₂(A)=σmax/σmin. A very small singular value signals that a direction in x changes b only slightly; reversing the map amplifies perturbations in that direction. Compare both conditioning and residual before trusting a computed answer.

## Worked check

**Question.** Let A=diag(1,0.001). What does a 0.0001 perturbation in b₂ do to the solution?

**Answer.** It changes x₂ by 0.0001/0.001=0.1. The condition number is 1000. A perturbation of the same size in b₁ changes x₁ only by 0.0001.
