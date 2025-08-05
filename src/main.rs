mod matrix;
use matrix::Matrix;

mod xf32;
use xf32::Xf32;

use rand::prelude::*;

fn main() {
    let mut r = SmallRng::from_os_rng(); // :seed_from_u64(0);
    let max_sz = 8;
    let c = (r.random::<u32>() as usize) % max_sz + 1;
    let l = (r.random::<u32>() as usize) % max_sz + 1;
    let k = (r.random::<u32>() as usize) % max_sz + 1;
    let sa = c * l;
    let sb = l * k;
    let v: Vec<_> = r
        .clone()
        .random_iter()
        .take(sa + sb)
        .map(|f| Xf32::new(f))
        .collect();
    println!("allocated {} floats", sa + sb);

    let a = Matrix::<_>::from(&v[0..sa], c, l);
    let da = a.dim();
    println!("\nmatrix A = {} x {}", da.0, da.1);
    println!("{}", a);

    let b = Matrix::<_>::from(&v[sa..sa + sb], l, k);
    let db = b.dim();
    println!("\nmatrix B = {} x {}", db.0, db.1);
    println!("{}", b);

    let c = a * b;
    let dc = c.dim();
    println!("\nmatrix C = {} x {}", dc.0, dc.1);
    println!("{}", c);

    let s = Xf32::stats();
    println!("\nmatrix A = {} x {} -> {}", da.0, da.1, da.0 * da.1);
    println!("matrix B = {} x {} -> {}", db.0, db.1, db.0 * db.1);
    println!("matrix C = {} x {} -> {}", dc.0, dc.1, dc.0 * dc.1);
    println!("\nf32::adds: {}", s.adds);
    println!("f32::muls: {}", s.muls);

    let s = Matrix::<Xf32>::stats();
    println!("\nmatrix::loads: {}", s.loads);
    println!("matrix::stores: {}", s.stores);
    println!("matrix::muls: {}", s.muls);
}
