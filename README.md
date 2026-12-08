# Introduction to Linear Algebra: study companion

Original college-level notes keyed to Gilbert Strang’s *Introduction to Linear Algebra*, sixth edition (Wellesley–Cambridge Press, 2023; ISBN 9781733146678). The guide follows the author’s chapter and section numbering, with editorial headings, original examples and worked review. The original book is the source for its complete proofs, figures and problem sets.

## Read and run

Clone this repository, run `python3 -m http.server 8000` at the repository root, and open <http://localhost:8000>. The reader has a chapter index, chapter search, section deep links and syntax-highlighted previews. The raw notes are under [chapters/](chapters/).

```sh
for lab in column_row projection; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/$lab"
  "/tmp/$lab"
done
```

- **CR factorization** checks 729 exact matrices against ranks of column prefixes computed from minors. It reconstructs each original matrix, not just an elimination-equivalent one.
- **Least-squares projection** checks 16,848 projections against the cross-product normal and verifies residual orthogonality. Its full-column-rank method explicitly rejects the 2,835 dependent-column cases in the fixture. Use QR or SVD rather than deliberately forming normal equations in typical floating-point software.

## Sources and license

- [Author’s sixth-edition page](https://math.mit.edu/~gs/linearalgebra/ila6/indexila6.html) and [printed table of contents](https://math.mit.edu/~gs/linearalgebra/ila6/Introduction%20to%20Linear%20Algebra%206th%20edition_02.pdf).
- See the bonus for comparisons with fifth-edition material the author posts separately. The [MIT license](LICENSE) applies only to original materials in this repository.
