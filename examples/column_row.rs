//! Exact rank factorization for bounded 2x3 integer fixtures.
type Matrix = [[i64;3];2];

fn factors(a: Matrix) -> (Vec<usize>, Matrix) {
    let mut rows = a;
    let mut pivots = Vec::new();
    for col in 0..3 {
        let i = pivots.len();
        if let Some(j) = (i..2).find(|&j| rows[j][col] != 0) {
            rows.swap(i,j);
            let pivot = rows[i][col];
            let k = 1-i;
            let q = rows[k][col];
            if q != 0 {
                rows[k] = std::array::from_fn(|l| pivot*rows[k][l]-q*rows[i][l]);
            }
            pivots.push(col);
        }
    }
    // Divide each returned row by its final pivot to obtain the R row.
    (pivots,rows)
}
fn minor_rank(a: Matrix, n: usize) -> usize {
    for i in 0..n {
        for j in i+1..n {
            if a[0][i]*a[1][j] != a[0][j]*a[1][i] { return 2; }
        }
    }
    usize::from((0..n).any(|j| a[0][j] != 0 || a[1][j] != 0))
}
fn main() {
    let mut ranks = [0;3];
    for word in 0..729_i64 {
        let a = std::array::from_fn(|i| std::array::from_fn(|j| word/3_i64.pow((3*i+j) as u32)%3-1));
        let (pivots,r) = factors(a);
        let expected: Vec<_> = (0..3).filter(|&j| minor_rank(a,j+1)>minor_rank(a,j)).collect();
        assert_eq!(pivots,expected);
        let d: i64 = pivots.iter().enumerate().map(|(i,&col)| r[i][col]).product();
        for i in 0..2 {
            for j in 0..3 {
                let numerator: i64 = pivots.iter().enumerate().map(|(k,&col)|
                    a[i][col]*r[k][j]*(d/r[k][col])).sum();
                assert_eq!(numerator,a[i][j]*d);
            }
        }
        ranks[pivots.len()] += 1;
    }
    assert_eq!(ranks.iter().sum::<usize>(),729);
    assert!(ranks.into_iter().all(|n| n>0));
    println!("729 exact CR cases, with prefix ranks from minors and full reconstruction");
}
