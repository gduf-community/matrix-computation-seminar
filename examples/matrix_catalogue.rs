use matrix_algorithms::test_matrices::{small_cases, standard_cases};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 2 {
        return Err("usage: matrix_catalogue [order>=3] [seed]".into());
    }
    let n = args
        .first()
        .map(|x| x.parse())
        .transpose()?
        .unwrap_or(8usize);
    let seed = args.get(1).map(|x| x.parse()).transpose()?.unwrap_or(42u64);
    println!("name,rows,cols,min,max,frobenius_norm");
    for (name, a) in small_cases()?.into_iter().chain(standard_cases(n, seed)?) {
        let (min, max) = if a.as_slice().is_empty() {
            (0.0, 0.0)
        } else {
            a.as_slice()
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &x| {
                    (lo.min(x), hi.max(x))
                })
        };
        let norm = a.as_slice().iter().fold(0.0f64, |norm, &x| norm.hypot(x));
        println!(
            "{name},{},{},{min:.9e},{max:.9e},{norm:.9e}",
            a.rows(),
            a.cols()
        );
    }
    Ok(())
}
