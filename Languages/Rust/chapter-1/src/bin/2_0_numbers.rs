// Integer types

// 1. Signed integers: i8, i16, i32, i64, i128, isize.
// 2. Unsigned integers: u8 to u128, and usize. these cannot be negative only positive. 
// 3. The default integer type is i32.
// 4. usize is the type for indexes and lengths.
fn main(){
let a = 42; //default is i32
let b: u8 = 255; // max of u8
let c = 7u64; // type suffix

println!("{} , {}, {}",a,b,c);

// Key Point : u8 holds 0 to 255. i8 holds -128 to 127.
}
