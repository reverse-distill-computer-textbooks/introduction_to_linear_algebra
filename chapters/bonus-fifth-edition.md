# Bonus · Fifth-edition topics on the author’s website

The [sixth-edition companion site](https://math.mit.edu/~gs/linearalgebra/ila6/indexila6.html) posts the five fifth-edition readings below. The [sixth-edition preface and contents](https://math.mit.edu/~gs/linearalgebra/ila6/Introduction%20to%20Linear%20Algebra%206th%20edition_02.pdf) explain that several earlier sections moved online and that the new Chapter 9 develops optimization for learning. They do not give a separate reason or technical replacement for every reading. In particular, online availability is not evidence that a topic disappeared from print.

## Fifth-edition §10.5: Fourier series as projections

Orthogonal functions let you project a periodic waveform onto sinusoidal components in much the same way as projecting a vector onto orthogonal directions. Unlike a finite coordinate vector, the full series can need infinitely many terms; a truncated expansion is an approximation. Use this reading to connect finite-dimensional orthogonality to function spaces. Distinguish it from the retained sixth-edition finite Fourier matrix identified in its preface. [Author’s fifth-edition §10.5](https://math.mit.edu/~gs/linearalgebra/ila6/ila5fourierseries.pdf)

## Fifth-edition §11.2: Norm choice and sensitivity

An operator norm measures the largest amplification over unit inputs in its chosen vector norm. For an invertible matrix and the Euclidean norm, κ₂(A)=σ_max/σ_min quantifies sensitivity to certain relative perturbations. Conditioning is about the problem; backward stability is about the algorithm. The sixth edition retains a dedicated condition-number treatment in Appendix 7, so use the older section as broader context, not a missing topic. [Author’s fifth-edition §11.2](https://math.mit.edu/~gs/linearalgebra/ila6/ila5conditionnumbers.pdf)

## Fifth-edition §11.3: Iteration and preconditioning

For very large sparse systems, a method using matrix-vector products may be more practical than forming a full factorization. Preconditioning changes the system the iteration sees while preserving the solution of the original problem; useful choices balance better convergence against setup and application cost. Compare residual histories rather than only the labels of methods. This separately posted section is not a like-for-like replacement for the sixth edition's chapter on optimization. [Author’s fifth-edition §11.3](https://math.mit.edu/~gs/linearalgebra/ila6/ila5preconditioners.pdf)

## Fifth-edition §10.7: Linear structures over a finite field

The mathematical idea is to change the scalar system and ask which linear algebra laws continue to hold. Over the field with five elements, 3 has inverse 2 because 3×2≡1 modulo 5. Over a general residue ring, nonzero does not always imply invertible, so elimination has to respect the domain. Such algebraic examples are for mathematical practice, not cryptographic design or key analysis. [Author’s fifth-edition §10.7](https://math.mit.edu/~gs/linearalgebra/ila6/ila5cryptography.pdf)

## Fifth-edition §10.4: A supplement to retained linear programming

Linear programming uses linear objectives and constraints. A feasible point plus a matching dual bound certifies an optimum without relying on a picture. The older reading supplies extra exposition; the sixth edition still covers linear programming alongside game theory and duality in §9.4. [Author’s fifth-edition §10.4](https://math.mit.edu/~gs/linearalgebra/ila6/ila6-10.4a.pdf)

## Worked check

Why can two equivalent linear systems have different condition numbers?

**Answer:** Let A=diag(1,0.01), so κ₂(A)=100. Multiply both sides of Ax=b by P=diag(1,100); the new coefficient matrix PA=I has κ₂=1 but the same exact x. The transformed right-hand side is Pb, not b. In a real numerical problem this does not erase input uncertainty, and a preconditioner must also be affordable to apply.
