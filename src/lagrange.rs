use ::gf256::*;

fn lj_denom(x_j: gf256, xs: &Vec<gf256>) -> gf256 {
    let mut acc = gf256(0x1);
    for x_k in xs {
       if x_j != *x_k {
            acc = acc * (x_j - x_k)
       } 
    }
    acc
}

fn lj_num(x_j: gf256, xs: &Vec<gf256>) -> Vec<gf256> {
    let mut acc = vec![gf256(1)];

    for x_k in xs {
       if x_j != *x_k {
            acc = multiply_polynomials(acc, vec![*x_k, gf256(1)]);
       } 
    }

    acc
}

pub fn lagrange_polynomial(xs: &Vec<gf256>, ys: &Vec<gf256>) -> Vec<gf256> {
    let mut acc = vec![gf256(0); xs.len()];

    for (y_j, x_j) in ys.iter().zip(xs.iter()) {
        let numer = lj_num(*x_j, &xs); // poly
        let denom = lj_denom(*x_j, &xs); //scalar
        let temp = divide_vec(numer, denom); // poly
        let basis_vector = multiply_vec(temp, *y_j);
        acc = add_polynomials(acc, basis_vector);
    }
    acc
}

fn add_polynomials(a: Vec<gf256>, b: Vec<gf256>) -> Vec<gf256> {
    let mut result: Vec<gf256> = vec![];

    for i in 0..a.len() {
        result.push(a[i] + b[i]);
    }

    result
}

fn divide_vec(v: Vec<gf256>, scalar: gf256) -> Vec<gf256> {
    v.into_iter().map(|x| x / scalar).collect()
}

fn multiply_vec(v: Vec<gf256>, scalar: gf256) -> Vec<gf256> {
    v.into_iter().map(|x| x * scalar).collect()
}

fn multiply_polynomials(a: Vec<gf256>, b: Vec<gf256>) -> Vec<gf256> {
    let mut result = vec![gf256(0); a.len() + b.len() - 1];

    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            result[i + j] += ai * bj;
        }
    }
    result
}
