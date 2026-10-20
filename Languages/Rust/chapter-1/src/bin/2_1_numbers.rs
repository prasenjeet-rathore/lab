// Overflow

// A value that is too large for its type causes overflow.
// In debug builds, overflow makes the program panic.
// Use checked_add or wrapping_add to control it.

fn main(){
    let mut x: u8 = 255;
    x = x - 1;
    // x = x+1 // <--- this will trigger a overflow

    // to control overflow checked_add or wrapping_add can control it

    // example 1 : assert_eq!(x.checked_add(1), None);
    // example 2 : assert_eq!(x.wrapping_add(1), 0);

    println!("{}",x);
}