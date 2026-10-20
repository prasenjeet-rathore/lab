// Ranges

// 1..5 gives 1, 2, 3, 4. It does not include 5.
// 1..=5 includes 5.
// Ranges also work with char.

fn main(){

    println!("Numbers");

    for i in 1..=3{
        println!("{}",i);
    }

    println!("---------");

    println!("Alphabets");
    let letters = 'a'..='c';

    for i in letters{
        println!("{}",i);
    }
}