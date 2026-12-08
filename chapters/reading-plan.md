# Reading Plan

Think of a matrix first as a list of columns and then as a function. The rank of the column list tells you whether an output is attainable and how many independent directions the function preserves. Elimination helps find the answer; it does not preserve the original column vectors. The CR lab takes its basis columns from the original matrix.

When an exact solution does not exist, project the data onto the column space. The projected result is one point in data space; different coefficient vectors can describe it if the columns are dependent. A small residual does not by itself establish that any one coefficient is accurate.

![Projection p and perpendicular residual r from the projection to b](../images/projection.svg)

Use the no-dependency [Python](../examples/projection.py) and [Rust](../examples/projection.rs) examples to check two independent formulas on the same exact small fixtures. Then read the SVD chapter to understand what changes when the matrix is nearly rank deficient in floating point.
