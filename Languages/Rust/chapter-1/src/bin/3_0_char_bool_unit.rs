// Char

// A char is one Unicode value.
// Use single quotes for a char.
// A char always uses 4 bytes.

fn main(){
    let c = 'c';
    let heart = '♥';

    println!("Variables : {} , {}", c, heart);

    println!("size in bytes for c : {}", std::mem::size_of_val(&c));
    println!("size in bytes for heart : {}", std::mem::size_of_val(&heart));
}

// KEY POINT : Single quotes make a char. Double quotes make a string.