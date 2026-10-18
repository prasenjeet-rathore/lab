// Shadowing 

// You can declare a new variable with the same name.
// The new variable hides the old one.
// The new variable can have a different type.

fn main(){
    let x = 5;
    let x = x * 2; // 10
    println!("{}",x);

    let spaces = "a";
    let spaces = spaces.len(); // now a number
    println!("{}", spaces);
}