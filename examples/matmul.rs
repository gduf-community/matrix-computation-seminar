use matrix_algorithms::dense::matmul;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let b = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
    let mut c = [0.0; 4];
    matmul(&a, &b, &mut c, 2, 3, 2)?;
    println!("[{}, {}]", c[0], c[1]);
    println!("[{}, {}]", c[2], c[3]);
    Ok(())
}
