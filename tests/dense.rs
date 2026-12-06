use matrix_algorithms::dense::{MatmulError, matmul};

#[test]
fn multiplies_rectangular_matrices_and_overwrites_output() {
    let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let b = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
    let mut c = [f64::NAN; 4];
    matmul(&a, &b, &mut c, 2, 3, 2).unwrap();
    assert_eq!(c, [58.0, 64.0, 139.0, 154.0]);
}

#[test]
fn matches_independent_dot_products_across_shapes() {
    for m in 0..6 {
        for k in 0..6 {
            for n in 0..6 {
                let a: Vec<_> = (0..m * k).map(|i| (i % 11) as f64 - 5.0).collect();
                let b: Vec<_> = (0..k * n).map(|i| (i % 7) as f64 - 3.0).collect();
                let mut c = vec![f64::NAN; m * n];
                matmul(&a, &b, &mut c, m, k, n).unwrap();
                for i in 0..m {
                    for j in 0..n {
                        // 小整数乘积与和可精确表示，用独立点积检查布局及索引。
                        let expected: f64 = (0..k).map(|p| a[i * k + p] * b[p * n + j]).sum();
                        assert_eq!(c[i * n + j], expected, "shape=({m}, {k}, {n})");
                    }
                }
            }
        }
    }
}

#[test]
fn respects_identity_with_non_integer_entries() {
    let a = [0.1, -2.75, 1e-30, 1e30, 3.125, -0.25];
    let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut c = [0.0; 6];
    matmul(&a, &identity, &mut c, 2, 3, 3).unwrap();
    for (actual, expected) in c.into_iter().zip(a) {
        assert!((actual - expected).abs() <= f64::EPSILON * expected.abs());
    }
}

#[test]
fn accepts_empty_dimensions_and_zeroes_empty_products() {
    matmul(&[], &[1.0; 6], &mut [], 0, 2, 3).unwrap();
    matmul(&[1.0; 6], &[], &mut [], 3, 2, 0).unwrap();
    let mut c = [f64::NAN; 6];
    matmul(&[], &[], &mut c, 2, 0, 3).unwrap();
    assert_eq!(c, [0.0; 6]);
}

#[test]
fn rejects_each_wrong_buffer_length_before_mutating_output() {
    for (a_len, b_len, c_len, matrix) in [
        (3, 4, 4, "A"),
        (5, 4, 4, "A"),
        (4, 3, 4, "B"),
        (4, 5, 4, "B"),
        (4, 4, 3, "C"),
        (4, 4, 5, "C"),
    ] {
        let mut c = vec![42.0; c_len];
        let error = matmul(&vec![1.0; a_len], &vec![1.0; b_len], &mut c, 2, 2, 2);
        let actual = match matrix {
            "A" => a_len,
            "B" => b_len,
            _ => c_len,
        };
        assert_eq!(
            error,
            Err(MatmulError::LengthMismatch {
                matrix,
                expected: 4,
                actual
            })
        );
        assert_eq!(c, vec![42.0; c_len]);
    }
}

#[test]
fn rejects_overflow_in_each_shape_product() {
    for (m, k, n) in [(usize::MAX, 2, 0), (0, usize::MAX, 2), (usize::MAX, 0, 2)] {
        let mut c = [42.0];
        assert_eq!(
            matmul(&[], &[], &mut c, m, k, n),
            Err(MatmulError::DimensionOverflow)
        );
        assert_eq!(c, [42.0]);
    }
}
