use matrix_algorithms::test_matrices::{self as tm, MatrixError, TestMatrix};

fn at(a: &TestMatrix, i: usize, j: usize) -> f64 {
    a.as_slice()[i * a.cols() + j]
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(actual.is_finite() && expected.is_finite());
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1.0),
        "actual={actual:e}, expected={expected:e}"
    );
}

fn apply(a: &TestMatrix, x: &[f64]) -> Vec<f64> {
    assert_eq!(a.cols(), x.len());
    (0..a.rows())
        .map(|i| (0..a.cols()).map(|j| at(a, i, j) * x[j]).sum())
        .collect()
}

#[test]
fn fixed_cases_and_catalogue_have_distinct_stable_names() {
    let small = tm::small_cases().unwrap();
    assert_eq!(small.len(), 18);
    let standard = tm::standard_cases(7, 42).unwrap();
    assert_eq!(standard.len(), 40);
    for collection in [&small, &standard] {
        let names: std::collections::BTreeSet<_> =
            collection.iter().map(|(name, _)| name).collect();
        assert_eq!(names.len(), collection.len());
        for (_, a) in collection.iter() {
            assert_eq!(a.as_slice().len(), a.rows() * a.cols());
            assert!(a.as_slice().iter().all(|x| x.is_finite()));
        }
    }
    let (_, pivot) = small
        .iter()
        .find(|(name, _)| *name == "pivot_required")
        .unwrap();
    assert_eq!(pivot.as_slice(), [0.0, 1.0, 1.0, 1.0]);
    let (_, rank_one) = small.iter().find(|(name, _)| *name == "rank_one").unwrap();
    assert_eq!(apply(rank_one, &[2.0, -1.0]), [0.0; 3]);
}

#[test]
fn constructors_check_shapes_and_special_parameters() {
    assert_eq!(
        tm::zeros(usize::MAX, 2),
        Err(MatrixError::DimensionOverflow)
    );
    assert_eq!(
        tm::poisson_2d(usize::MAX),
        Err(MatrixError::DimensionOverflow)
    );
    assert_eq!(
        tm::poisson_3d(usize::MAX),
        Err(MatrixError::DimensionOverflow)
    );
    assert_eq!(
        tm::standard_cases(usize::MAX, 0),
        Err(MatrixError::DimensionOverflow)
    );
    assert_eq!(
        TestMatrix::from_vec(2, 2, vec![1.0]),
        Err(MatrixError::LengthMismatch {
            expected: 4,
            actual: 1
        })
    );
    assert!(tm::permutation(&[0, 0]).is_err());
    assert!(tm::permutation(&[0, 2]).is_err());
    assert!(tm::toeplitz(&[1.0], &[2.0]).is_err());
    assert!(tm::hankel(2, 3, &[1.0; 3]).is_err());
    assert!(tm::arrowhead(&[1.0; 3], &[1.0]).is_err());
    assert!(tm::cauchy(&[1.0], &[-1.0]).is_err());
    assert!(tm::cauchy(&[f64::MAX], &[f64::MAX]).is_err());
    assert!(tm::constant(1, 1, f64::NAN).is_err());
    assert!(tm::diagonal(&[f64::INFINITY]).is_err());
    let nonfinite = TestMatrix::from_vec(1, 1, vec![f64::NAN]).unwrap();
    assert!(tm::kronecker(&nonfinite, &tm::zeros(0, 1).unwrap()).is_err());
    assert!(tm::graph_laplacian(2, &[(0, 1, f64::MAX), (0, 1, f64::MAX)]).is_err());
    assert!(tm::vandermonde(&[2.0], 1025).is_err());
    assert!(tm::lauchli(3, -1.0).is_err());
    assert!(tm::lauchli(usize::MAX, 1.0).is_err());
    for theta in [0.0, -1.0, std::f64::consts::FRAC_PI_2, f64::NAN] {
        assert!(tm::kahan(3, theta).is_err());
    }
    assert!(tm::with_singular_values(2, 2, &[1.0; 3], 0).is_err());
    assert!(tm::with_singular_values(2, 2, &[-1.0], 0).is_err());
    assert!(tm::cycle_laplacian(2).is_err());
    assert!(tm::barbell_laplacian(0, 1.0).is_err());
    assert!(tm::barbell_laplacian(2, 0.0).is_err());
    for edge in [(0, 0, 1.0), (0, 3, 1.0), (0, 1, -1.0), (0, 1, f64::NAN)] {
        assert!(tm::graph_laplacian(3, &[edge]).is_err());
    }
}

#[test]
fn empty_shapes_do_not_iterate_large_zero_length_dimensions() {
    let a = tm::zeros(usize::MAX, 0).unwrap();
    assert_eq!((a.rows(), a.cols()), (usize::MAX, 0));
    let b = tm::block_diagonal(&[a]).unwrap();
    assert!(b.as_slice().is_empty());
    assert_eq!(b.rows(), usize::MAX);
    for a in [
        tm::identity(0),
        tm::poisson_2d(0),
        tm::poisson_3d(0),
        tm::star_laplacian(0),
        tm::complete_laplacian(0),
        tm::grid_laplacian(0, usize::MAX),
        tm::orthogonal(0, 0),
        tm::with_singular_values(usize::MAX, 0, &[], 0),
    ] {
        assert!(a.unwrap().as_slice().is_empty());
    }
    let empty = tm::zeros(0, 3).unwrap();
    assert!(
        tm::kronecker(&empty, &tm::identity(2).unwrap())
            .unwrap()
            .as_slice()
            .is_empty()
    );
}

#[test]
fn explicit_special_values_are_kept_only_when_requested_as_raw_data() {
    let a = TestMatrix::from_vec(
        1,
        4,
        vec![f64::NAN, f64::INFINITY, -0.0, f64::MIN_POSITIVE / 2.0],
    )
    .unwrap();
    assert!(a.as_slice()[0].is_nan());
    assert!(a.as_slice()[1].is_infinite());
    assert!(a.as_slice()[2].is_sign_negative());
    assert!(a.as_slice()[3].is_subnormal());
}

#[test]
fn structured_matrices_match_handwritten_arrays() {
    assert_eq!(
        tm::triangular(2, true).unwrap().as_slice(),
        [2.0, 1.0, 0.0, 2.0]
    );
    assert_eq!(
        tm::triangular(2, false).unwrap().as_slice(),
        [2.0, 0.0, 1.0, 2.0]
    );
    assert_eq!(
        tm::tridiagonal(3, -2.0, 4.0, 1.0).unwrap().as_slice(),
        [4.0, 1.0, 0.0, -2.0, 4.0, 1.0, 0.0, -2.0, 4.0]
    );
    assert_eq!(
        tm::toeplitz(&[1.0, 2.0, 3.0], &[1.0, 4.0])
            .unwrap()
            .as_slice(),
        [1.0, 4.0, 2.0, 1.0, 3.0, 2.0]
    );
    assert_eq!(
        tm::hankel(2, 3, &[1.0, 2.0, 3.0, 4.0]).unwrap().as_slice(),
        [1.0, 2.0, 3.0, 2.0, 3.0, 4.0]
    );
    assert_eq!(
        tm::circulant(&[1.0, 2.0, 3.0]).unwrap().as_slice(),
        [1.0, 2.0, 3.0, 3.0, 1.0, 2.0, 2.0, 3.0, 1.0]
    );
    assert_eq!(
        tm::arrowhead(&[3.0, 4.0, 5.0], &[1.0, 2.0])
            .unwrap()
            .as_slice(),
        [3.0, 1.0, 2.0, 1.0, 4.0, 0.0, 2.0, 0.0, 5.0]
    );
    assert_eq!(
        tm::vandermonde(&[-1.0, 2.0], 3).unwrap().as_slice(),
        [1.0, -1.0, 1.0, 1.0, 2.0, 4.0]
    );
    assert_eq!(
        tm::cauchy(&[1.0, 2.0], &[1.0, 3.0]).unwrap().as_slice(),
        [0.5, 0.25, 1.0 / 3.0, 0.2]
    );
    assert_eq!(
        tm::companion(&[-6.0, 11.0, -6.0]).unwrap().as_slice(),
        [0.0, 0.0, 6.0, 1.0, 0.0, -11.0, 0.0, 1.0, 6.0]
    );
    assert_eq!(
        tm::grcar(3, 1).unwrap().as_slice(),
        [1.0, 1.0, 0.0, -1.0, 1.0, 1.0, 0.0, -1.0, 1.0]
    );
    assert_eq!(
        tm::jordan(3, 2.0).unwrap().as_slice(),
        [2.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 0.0, 2.0]
    );
    assert_eq!(
        tm::lotkin(2).unwrap().as_slice(),
        [1.0, 1.0, 0.5, 1.0 / 3.0]
    );
}

#[test]
fn block_and_kronecker_products_match_handwritten_arrays() {
    let a = TestMatrix::from_vec(1, 2, vec![1.0, 2.0]).unwrap();
    let b = TestMatrix::from_vec(2, 1, vec![3.0, 4.0]).unwrap();
    assert_eq!(
        tm::block_diagonal(&[a, b]).unwrap().as_slice(),
        [1.0, 2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 4.0]
    );
    let a = TestMatrix::from_vec(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
    let b = TestMatrix::from_vec(2, 2, vec![0.0, 5.0, 6.0, 7.0]).unwrap();
    assert_eq!(
        tm::kronecker(&a, &b).unwrap().as_slice(),
        [
            0.0, 5.0, 0.0, 10.0, 6.0, 7.0, 12.0, 14.0, 0.0, 15.0, 0.0, 20.0, 18.0, 21.0, 24.0, 28.0
        ]
    );
}

#[test]
fn random_samples_are_seeded_bounded_and_repeatable() {
    let a = tm::uniform(9, 7, 0).unwrap();
    assert_eq!(a, tm::uniform(9, 7, 0).unwrap());
    assert_ne!(a, tm::uniform(9, 7, 1).unwrap());
    assert!(a.as_slice().iter().all(|&x| (-1.0..1.0).contains(&x)));
    let signs = tm::rademacher(9, 7, u64::MAX).unwrap();
    assert_eq!(signs, tm::rademacher(9, 7, u64::MAX).unwrap());
    assert!(signs.as_slice().iter().all(|&x| x == -1.0 || x == 1.0));
}

#[test]
fn orthogonal_columns_have_unit_gram_matrix() {
    for n in [0, 1, 2, 3, 7, 13] {
        for seed in [0, 42, u64::MAX] {
            let q = tm::orthogonal(n, seed).unwrap();
            for i in 0..n {
                for j in 0..n {
                    let inner: f64 = (0..n).map(|k| at(&q, k, i) * at(&q, k, j)).sum();
                    near(inner, f64::from(i == j), 128.0 * f64::EPSILON * n as f64);
                }
            }
        }
    }
}

// 独立计算幂迹，不调用生产 GEMM，也不复用生成器中的反射或谱构造。
fn power_traces(a: &[f64], n: usize) -> Vec<f64> {
    let mut power = a.to_vec();
    let mut result = Vec::new();
    for _ in 0..n {
        result.push((0..n).map(|i| power[i * n + i]).sum());
        let mut next = vec![0.0; n * n];
        for (index, value) in next.iter_mut().enumerate() {
            let (i, j) = (index / n, index % n);
            *value = (0..n).map(|k| power[i * n + k] * a[k * n + j]).sum();
        }
        power = next;
    }
    result
}

#[test]
fn prescribed_eigenvalues_match_all_small_power_traces() {
    let values = [-2.0, 0.0, 3.0, 5.0];
    for seed in [0, 42, u64::MAX] {
        let a = tm::with_eigenvalues(&values, seed).unwrap();
        for i in 0..4 {
            for j in 0..4 {
                assert_eq!(at(&a, i, j), at(&a, j, i));
            }
        }
        for (actual, expected) in power_traces(a.as_slice(), 4)
            .into_iter()
            .zip([6.0, 38.0, 144.0, 722.0])
        {
            near(actual, expected, 2e-12);
        }
    }
}

#[test]
fn prescribed_singular_values_match_gram_power_traces() {
    for seed in [0, 42, u64::MAX] {
        let a = tm::with_singular_values(7, 4, &[4.0, 2.0, 0.5], seed).unwrap();
        let mut gram = vec![0.0; 16];
        for i in 0..4 {
            for j in 0..4 {
                gram[i * 4 + j] = (0..7).map(|k| at(&a, k, i) * at(&a, k, j)).sum();
            }
        }
        for (actual, expected) in
            power_traces(&gram, 4)
                .into_iter()
                .zip([20.25, 272.0625, 4160.015625, 65792.00390625])
        {
            near(actual, expected, 4e-12);
        }
    }
    assert_eq!(
        tm::with_singular_values(3, 4, &[], 0).unwrap().as_slice(),
        [0.0; 12]
    );
    let a = tm::with_singular_values(7, 5, &[2.0], 99).unwrap();
    for i in 1..7 {
        for j in 1..5 {
            near(
                at(&a, 0, 0) * at(&a, i, j) - at(&a, i, 0) * at(&a, 0, j),
                0.0,
                2e-14,
            );
        }
    }
}

#[test]
fn classical_difficult_cases_have_independent_certificates() {
    let h = tm::hilbert(3).unwrap();
    let inverse = [9.0, -36.0, 30.0, -36.0, 192.0, -180.0, 30.0, -180.0, 180.0];
    for i in 0..3 {
        for j in 0..3 {
            near(
                (0..3).map(|k| at(&h, i, k) * inverse[k * 3 + j]).sum(),
                f64::from(i == j),
                1e-12,
            );
        }
    }
    let a = tm::lauchli(4, 0.25).unwrap();
    for i in 0..4 {
        for j in 0..4 {
            assert_eq!(
                (0..5).map(|k| at(&a, k, i) * at(&a, k, j)).sum::<f64>(),
                if i == j { 1.0625 } else { 1.0 }
            );
        }
    }
    let a = tm::kahan(3, std::f64::consts::FRAC_PI_6).unwrap();
    let c = 3f64.sqrt() / 2.0;
    for (&actual, expected) in
        a.as_slice()
            .iter()
            .zip([1.0, -c, -c, 0.0, 0.5, -0.5 * c, 0.0, 0.0, 0.25])
    {
        near(actual, expected, 1e-15);
    }
    // 无选主元消元下，Wilkinson 难例的末列增长为 2^(n-1)。
    let mut w = tm::wilkinson_growth(6).unwrap().as_slice().to_vec();
    for k in 0..5 {
        for i in k + 1..6 {
            let multiplier = w[i * 6 + k] / w[k * 6 + k];
            for j in k + 1..6 {
                w[i * 6 + j] -= multiplier * w[k * 6 + j];
            }
        }
    }
    assert_eq!(w[35], 32.0);
}

#[test]
fn graph_energy_and_disconnected_nullspace_match_edges() {
    let edges = [(0, 1, 2.0), (1, 2, 3.0), (0, 1, 0.5)];
    let l = tm::graph_laplacian(4, &edges).unwrap();
    assert_eq!(
        l.as_slice(),
        [
            2.5, -2.5, 0.0, 0.0, -2.5, 5.5, -3.0, 0.0, 0.0, -3.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0
        ]
    );
    assert_eq!(apply(&l, &[1.0; 4]), [0.0; 4]);
    assert_eq!(apply(&l, &[0.0, 0.0, 0.0, 1.0]), [0.0; 4]);
    let x = [2.0, -1.0, 4.0, 8.0];
    let energy: f64 = apply(&l, &x).into_iter().zip(x).map(|(a, b)| a * b).sum();
    let expected: f64 = edges
        .iter()
        .map(|&(u, v, w)| w * (x[u] - x[v]).powi(2))
        .sum();
    assert_eq!(energy, expected);
}

#[test]
fn graph_families_preserve_zero_row_sums_and_expected_degrees() {
    for l in [
        tm::path_laplacian(5),
        tm::cycle_laplacian(5),
        tm::star_laplacian(5),
        tm::complete_laplacian(5),
        tm::grid_laplacian(2, 3),
        tm::barbell_laplacian(3, 0.125),
    ] {
        let l = l.unwrap();
        assert_eq!(apply(&l, &vec![1.0; l.cols()]), vec![0.0; l.rows()]);
        for i in 0..l.rows() {
            for j in 0..l.cols() {
                assert_eq!(at(&l, i, j), at(&l, j, i));
            }
        }
    }
    assert_eq!(tm::path_laplacian(1).unwrap().as_slice(), [0.0]);
    assert_eq!(
        tm::star_laplacian(3).unwrap().as_slice(),
        [2.0, -1.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0]
    );
    assert_eq!(
        tm::grid_laplacian(1, 3).unwrap(),
        tm::path_laplacian(3).unwrap()
    );
    assert_eq!(
        tm::barbell_laplacian(1, 2.0).unwrap().as_slice(),
        [2.0, -2.0, -2.0, 2.0]
    );
}

#[test]
fn poisson_matrices_match_analytic_modes_and_boundary_conditions() {
    let n = 7;
    let x: Vec<_> = (1..=n)
        .map(|i| (i as f64 * std::f64::consts::PI / (n + 1) as f64).sin())
        .collect();
    let lambda = 2.0 - 2.0 * (std::f64::consts::PI / (n + 1) as f64).cos();
    for (actual, value) in apply(&tm::poisson_1d(n).unwrap(), &x).into_iter().zip(x) {
        near(actual, lambda * value, 1e-14);
    }
    let p2 = tm::poisson_2d(2).unwrap();
    assert_eq!(
        p2.as_slice(),
        [
            4.0, -1.0, -1.0, 0.0, -1.0, 4.0, 0.0, -1.0, -1.0, 0.0, 4.0, -1.0, 0.0, -1.0, -1.0, 4.0
        ]
    );
    assert_eq!(apply(&p2, &[1.0; 4]), [2.0; 4]);
    assert_eq!(
        apply(&tm::grid_laplacian(2, 2).unwrap(), &[1.0; 4]),
        [0.0; 4]
    );
    assert_eq!(apply(&tm::poisson_3d(2).unwrap(), &[1.0; 8]), [3.0; 8]);
}
