//! Exercise-sized exact projection via normal equations and cross-product oracle.
type Vec3 = [i64;3];
fn dot(a: Vec3,b: Vec3) -> i64 { a.into_iter().zip(b).map(|(x,y)| x*y).sum() }
fn normal_equations(u: Vec3,v: Vec3,b: Vec3) -> Option<(Vec3,i64)> {
    let (uu,uv,vv) = (dot(u,u),dot(u,v),dot(v,v));
    let d = uu*vv-uv*uv;
    if d==0 { return None; }
    let (ub,vb) = (dot(u,b),dot(v,b));
    let (a,c) = (vv*ub-uv*vb,uu*vb-uv*ub);
    Some((std::array::from_fn(|i| a*u[i]+c*v[i]),d))
}
fn main() {
    let values: Vec<Vec3> = (0..27_i64).map(|w| std::array::from_fn(|i| w/3_i64.pow(i as u32)%3-1)).collect();
    let (mut pass, mut reject) = (0,0);
    for &u in &values {
        for &v in &values {
            let n = std::array::from_fn(|i| u[(i+1)%3]*v[(i+2)%3]-u[(i+2)%3]*v[(i+1)%3]);
            let nn = dot(n,n);
            for &b in &values {
                match normal_equations(u,v,b) {
                    None => { assert_eq!(nn,0); reject+=1; }
                    Some((p,d)) => {
                        assert!(nn>0);
                        let bn = dot(b,n);
                        for i in 0..3 { assert_eq!(p[i]*nn,(nn*b[i]-bn*n[i])*d); }
                        let residual = std::array::from_fn(|i| b[i]*d-p[i]);
                        assert_eq!((dot(u,residual),dot(v,residual)),(0,0));
                        pass+=1;
                    }
                }
            }
        }
    }
    assert_eq!(pass+reject,19683);
    println!("{} exact projections; {},{:03} dependent-column rejections",
        format_args!("{},{:03}",pass/1000,pass%1000),reject/1000,reject%1000);
}
