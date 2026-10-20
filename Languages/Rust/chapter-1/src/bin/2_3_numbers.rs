// Binary, octal and hex

// You can write numbers in other bases.
// Use _ to make long numbers easy to read.
// Use bit operators to work with single bits.

fn main(){
    let b = 0b1010; // 10 -- binary
    println!("{}",b);

    let o = 0o17; // 15 -- octal
    println!("{}",o);

    let h = 0xff; // 255 - hexa decimal
    println!("{}",h);

    let big = 1_000_000; // use of _ makes long numbers easy to read
    println!("{}",big);

}