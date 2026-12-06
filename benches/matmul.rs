use matrix_algorithms::dense::matmul;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    // 基础计时入口，不替代硬件性能分析或统计基准套件。
    println!("kernel,m,k,n,repeats,median_seconds,min_seconds,max_seconds,gflops");
    for (m, k, n) in [(32, 32, 32), (128, 128, 128), (63, 129, 65)] {
        let a = vec![1.0; m * k];
        let b = vec![0.5; k * n];
        let mut c = vec![0.0; m * n];
        matmul(&a, &b, &mut c, m, k, n).unwrap();
        // 先检查结果，再计时；输入和输出均在计时区间外分配。
        assert!(c.iter().all(|&value| value == k as f64 * 0.5));
        for _ in 0..3 {
            matmul(black_box(&a), black_box(&b), black_box(&mut c), m, k, n).unwrap();
            black_box(&c);
        }
        let repeats = 11;
        let mut samples = Vec::with_capacity(repeats);
        for _ in 0..repeats {
            let start = Instant::now();
            matmul(black_box(&a), black_box(&b), black_box(&mut c), m, k, n).unwrap();
            black_box(&c);
            samples.push(start.elapsed().as_secs_f64());
        }
        samples.sort_by(f64::total_cmp);
        let median = samples[repeats / 2];
        let gflops = 2.0 * m as f64 * k as f64 * n as f64 / median / 1e9;
        println!(
            "scalar_ikj,{m},{k},{n},{repeats},{median:.9},{:.9},{:.9},{gflops:.6}",
            samples[0],
            samples[repeats - 1]
        );
    }
}
