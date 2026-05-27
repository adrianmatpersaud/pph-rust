use ::gf256::*;
use sha2::{Sha256, Digest};
use crate::lagrange::{self, lagrange_polynomial};
use std::time::Instant;
use chacha20::ChaCha20Rng;
use rand_core::{SeedableRng, Rng};
use getrandom;

fn xor(mask: [gf256; 32], hash: [u8; 32]) -> [u8; 32] {
    let mut out = [0u8; 32];

    for i in 0..32 {
        out[i] = mask[i].0 ^ hash[i];
    }
    out
}

fn mod_exp(x: gf256, i: i32) -> gf256 {
    let mut n = i;  
    let mut x = x;
    let mut y = gf256(1);
    while n > 1 {
        if n % 2 != 0 {
            y = x * y;
            n = n - 1;
        }
        x = x * x;
        n = n / 2;
    }
    return x * y
}

pub fn create_account(t: i32, pwd: [u8; 8], salt: [u8; 16], share_no: gf256, coeff_ls: &[Vec<gf256>; 32]) -> [u8; 32] {
    let mut concat = Vec::new();
    concat.extend_from_slice(&pwd);
    concat.extend_from_slice(&salt);

    let salted_hash: [u8; 32] = Sha256::digest(concat).into();

    let mut mask = [gf256(0); 32];

    for i in 0..32 {
        let coeffs = &coeff_ls[i];
        let mut y = coeffs[0];

        for n in 1..t {
            y = y + coeffs[n as usize] * mod_exp(share_no, n);
        }
        
        mask[i] = y;
    };
    
    xor(mask, salted_hash)
}

pub fn verify_account(t: i32, pwd: [u8; 8], salt: [u8; 16], share_no: gf256, coeff_ls: &[Vec<gf256>; 32], sharexorhash: [u8; 32]) -> bool {
    let mut concat = Vec::new();
    concat.extend_from_slice(&pwd);
    concat.extend_from_slice(&salt);

    let salted_hash: [u8; 32] = Sha256::digest(concat).into();

    let mut mask = [gf256(0); 32];

    for i in 0..32 {
        let coeffs = &coeff_ls[i];
        let mut y = coeffs[0];

        for n in 1..t {
            y = y + coeffs[n as usize] * mod_exp(share_no, n);
        }
        mask[i] = y;
    };
    
    xor(mask, sharexorhash) ==  salted_hash
}

pub fn reconstruct(pwds: &Vec<[u8; 8]>, salts: &Vec<[u8; 16]>, share_nos: &Vec<Vec<gf256>>) -> Vec<Vec<gf256>> {
    let mut ys: Vec<Vec<gf256>> = vec![];
    for i in 0..pwds.len() {
        let mut concat = Vec::new();
        concat.extend_from_slice(&pwds[i]);
        concat.extend_from_slice(&salts[i]);

        let salted_hash: [u8; 32] = Sha256::digest(concat).into();
        let mask = [gf256(0); 32];

        let y = xor(mask, salted_hash);
        let gf256mask: Vec<gf256> = y.iter().map(|&x| gf256(x)).collect();
        ys.push(gf256mask);
    };

    let mut coeffs: Vec<Vec<gf256>> = vec![];
    for (y_i, x_i) in ys.iter().zip(share_nos.iter()) {
        coeffs.push(lagrange_polynomial(x_i, y_i));
    };
    coeffs
}

pub fn initialize_db(t: i32) -> Vec<gf256> {
    let mut seed = [32u8; 32];
    getrandom::fill(&mut seed).ok();
    let mut rng = ChaCha20Rng::from_seed(seed);

    let coeffs: Vec<gf256> = (1..t).map(|_| gf256(rng.next_u32() as u8)).collect();
    coeffs
}

