use ::gf256::*;
use std::time::Instant;
mod lagrange;
mod setpass;
use rand::prelude::*;


#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn create_account_performance() {
        for t in [2, 4, 6, 8, 10, 12, 14, 16] {
            let pwd: [u8; 8] = *b"password";

            let salt: [u8; 16] = [6; 16];

            let n = 1000;

            let coeff_ls: [Vec<gf256>; 32] = std::array::from_fn(|_| vec![gf256(3);t]);
            let start = Instant::now();
            for _ in 1..n {
                   setpass::create_account(t as i32, pwd, salt, gf256(3), &coeff_ls);
            }
            let duration = start.elapsed()/n;
            println!("account creation took: {:?} for t={:?}", duration, t);
        }
    }

    #[test]
    fn verify_account_performance() {
        for t in [2, 4, 6, 8, 10, 12, 14, 16] {
            let pwd: [u8; 8] = *b"password";
            let salt: [u8; 16] = [6; 16];
            let sharexorhash: [u8; 32] = [8; 32];

            let n = 1000;

            //let t = 16;
            let coeff_ls: [Vec<gf256>; 32] = std::array::from_fn(|_| vec![gf256(3);t]);
            let start = Instant::now();
            for _ in 1..n {
                   setpass::verify_account(t as i32, pwd, salt, gf256(3), &coeff_ls, sharexorhash);
            }
            let duration = start.elapsed()/n;
            println!("account verification took: {:?} for t={:?}", duration, t);
        }
    }

    #[test]
    fn account_create_and_verify() {
        let t = 4;
        let pwd: [u8; 8] = *b"password";
        let salt: [u8; 16] = [6; 16];

        let coeff_ls: [Vec<gf256>; 32] = std::array::from_fn(|_| vec![gf256(3);t]);
        let sharexorhash = setpass::create_account(t as i32, pwd, salt, gf256(3), &coeff_ls);
        let result = setpass::verify_account(t as i32, pwd, salt, gf256(3), &coeff_ls, sharexorhash);
        assert_eq!(result, true);
    }

    #[test]
    fn reconstruct_performance() {
        for shares in [2, 4, 6, 8, 10, 12, 14, 16] {
            let pwds: Vec<[u8; 8]> = vec![*b"password"; shares];
            let salts: Vec<[u8; 16]> = vec![[6; 16]; shares];
            let nos: Vec<gf256> = (1..32).into_iter().map(|x| gf256(x as u8)).collect();
            let share_nos: Vec<Vec<gf256>> = vec![nos; shares];

            let n = 1000;
            let start = Instant::now();
            for _ in 1..n {
                setpass::reconstruct(&pwds, &salts, &share_nos);
            }
            let duration = start.elapsed()/n;
            println!("reconstruction took: {:?} for t={:?}", duration, shares);
        }
    }

    #[test]
    fn init_db_performance() {
        for t in [2, 4, 6, 8, 10, 12, 14, 16] {
            let n = 1000;

            let start = Instant::now();
            for _ in 1..n {
                setpass::initialize_db(t);
            }
            let duration = start.elapsed()/n;
            println!("init_db took: {:?} for t={:?}", duration, t);
        }
    }

    fn eval_poly(coeffs: &[gf256], x: gf256) -> gf256 {
        let mut result = gf256(0);
        let mut power = gf256(1);

        for coeff in coeffs {
            result += *coeff * power;
            power *= x;
        }
        result
    }

    #[test]
    fn test_lagrange_reconstruction1() {
        let xs = vec![gf256(1), gf256(2), gf256(3)];

        let ys: Vec<gf256> = xs
            .iter()
            .map(|&x| {gf256(5) + gf256(7)*x + gf256(3)*x*x})
            .collect();

        let poly = lagrange::lagrange_polynomial(&xs, &ys);

        for (&x, &expected_y) in xs.iter().zip(ys.iter()) {
            let actual_y = eval_poly(poly.as_slice(), x);
            assert_eq!(actual_y, expected_y);
        }
    }

    #[test]
    fn test_lagrange_reconstruction2() {
        let expected = vec![gf256(9), gf256(4), gf256(2)];

        let xs = vec![gf256(1), gf256(2), gf256(3)];
        let ys: Vec<gf256> = xs.iter().map(|&x| eval_poly(&expected, x)).collect();

        let reconstructed = lagrange::lagrange_polynomial(&xs, &ys);

        assert_eq!(reconstructed, expected);
    }
}
