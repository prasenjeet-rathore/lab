// Floating-point numbers

// Rust has f32 and f64.
// The default is f64.
// Floats are not always exact.

fn main(){
    let _f = 3.14; // default float type is f64
    assert!(0.1 + 0.2 != 0.3); // true
    println!("Success");
    
    assert!(0.1 + 0.2 == 0.3); // assertion failed:
    
}

// KEY POINT !! : Do not compare floats with == when exact values are important.