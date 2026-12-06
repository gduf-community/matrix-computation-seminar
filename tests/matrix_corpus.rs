use matrix_algorithms::dense::matmul;
use matrix_algorithms::test_matrices::{self as tm, TestMatrix};

// 使用整数域独立累加，避免以同一个浮点乘法实现充当自己的正确性参考。
#[test]
fn integer_gemm_matches_exact_products_across_tile_boundaries() {
    for (m, k, n) in [
        (0, 3, 4),
        (3, 0, 4),
        (3, 4, 0),
        (1, 1, 1),
        (2, 3, 5),
        (31, 7, 33),
        (32, 8, 32),
        (33, 9, 31),
        (63, 5, 65),
        (64, 6, 64),
        (65, 7, 63),
        (127, 3, 129),
    ] {
        let ai: Vec<i64> = (0..m * k).map(|i| (i % 13) as i64 - 6).collect();
        let bi: Vec<i64> = (0..k * n).map(|i| (i % 11) as i64 - 5).collect();
        let a: Vec<_> = ai.iter().map(|&x| x as f64).collect();
        let b: Vec<_> = bi.iter().map(|&x| x as f64).collect();
        let mut c = vec![f64::NAN; m * n];
        matmul(&a, &b, &mut c, m, k, n).unwrap();
        for (index, actual) in c.into_iter().enumerate() {
            let (i, j) = (index / n, index % n);
            let expected: i128 = (0..k)
                .map(|p| ai[i * k + p] as i128 * bi[p * n + j] as i128)
                .sum();
            assert_eq!(
                actual, expected as f64,
                "shape=({m},{k},{n}), index={index}"
            );
        }
    }
}

fn check_against_diagonal_and_permutation(name: &str, a: &TestMatrix) {
    let (m, n) = (a.rows(), a.cols());
    let diag: Vec<_> = (0..n)
        .map(|i| if i % 2 == 0 { 2.0 } else { -0.5 })
        .collect();
    let d = tm::diagonal(&diag).unwrap();
    let mut result = vec![f64::NAN; m * n];
    matmul(a.as_slice(), d.as_slice(), &mut result, m, n, n).unwrap();
    for i in 0..m {
        for j in 0..n {
            let expected = a.as_slice()[i * n + j] * diag[j];
            assert_eq!(result[i * n + j], expected, "diagonal: {name} at {i},{j}");
        }
    }
    let order: Vec<_> = (0..n).rev().collect();
    let p = tm::permutation(&order).unwrap();
    matmul(a.as_slice(), p.as_slice(), &mut result, m, n, n).unwrap();
    for i in 0..m {
        for j in 0..n {
            assert_eq!(
                result[i * n + j],
                a.as_slice()[i * n + n - 1 - j],
                "permutation: {name} at {i},{j}"
            );
        }
    }
}

#[test]
fn all_small_and_standard_fixtures_exercise_the_existing_kernel() {
    for (name, a) in tm::small_cases()
        .unwrap()
        .into_iter()
        .chain(tm::standard_cases(7, 42).unwrap())
    {
        check_against_diagonal_and_permutation(name, &a);
    }
}

#[test]
fn floating_products_respect_a_componentwise_roundoff_bound() {
    for (m, k, n) in [(3, 7, 5), (17, 33, 9), (7, 65, 11)] {
        for scale in [1e-100, 1.0, 1e100] {
            let a: Vec<_> = tm::uniform(m, k, 42)
                .unwrap()
                .as_slice()
                .iter()
                .map(|x| x * scale)
                .collect();
            let b = tm::uniform(k, n, 77).unwrap();
            let mut c = vec![0.0; m * n];
            matmul(&a, b.as_slice(), &mut c, m, k, n).unwrap();
            for i in 0..m {
                for j in 0..n {
                    // 补偿点积减少参考累加误差；界中仍包含乘法、累加和参考舍入。
                    let (mut sum, mut compensation, mut magnitude) = (0.0f64, 0.0f64, 0.0f64);
                    for p in 0..k {
                        let product = a[i * k + p] * b.as_slice()[p * n + j];
                        magnitude += product.abs();
                        let next = sum + product;
                        compensation += if sum.abs() >= product.abs() {
                            (sum - next) + product
                        } else {
                            (product - next) + sum
                        };
                        sum = next;
                    }
                    let reference = sum + compensation;
                    let bound = 8.0 * k as f64 * f64::EPSILON * magnitude;
                    assert!(c[i * n + j].is_finite());
                    assert!(
                        (c[i * n + j] - reference).abs() <= bound,
                        "shape=({m},{k},{n}), scale={scale:e}"
                    );
                }
            }
        }
    }
}

#[test]
#[ignore = "release 扩展语料；由 Linux CI 单独执行"]
fn extended_corpus() {
    let mut checked = 0;
    for n in [31, 32, 33, 63, 64, 65, 127, 128, 129] {
        for seed in [0, 42, u64::MAX] {
            for (name, a) in tm::standard_cases(n, seed).unwrap() {
                check_against_diagonal_and_permutation(name, &a);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 1080);
    eprintln!("validated {checked} matrix cases, 9 orders, 3 seeds, 2 multiplication oracles");
}

#[test]
#[ignore = "手动 stress CI；不进入普通 cargo test"]
fn stress_corpus() {
    let mut checked = 0;
    for n in [257, 513] {
        for (name, a) in tm::standard_cases(n, 2026).unwrap() {
            check_against_diagonal_and_permutation(name, &a);
            checked += 1;
        }
    }
    let tall = tm::with_singular_values(4097, 17, &[4.0, 2.0, 1.0], 42).unwrap();
    check_against_diagonal_and_permutation("tall_low_rank", &tall);
    assert_eq!(checked, 80);
    eprintln!("validated {checked} matrix cases at orders 257/513 plus a 4097x17 low-rank case");
}
