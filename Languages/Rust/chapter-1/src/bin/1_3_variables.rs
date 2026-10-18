// Scope

// A variable is valid only inside its block { }.
// At the end of the block, the variable is gone.

fn main(){
    let x = 10;
    {
        let y = 5;
        println!("value of x : {} , value of y : {}", x, y);

    }

    // println!("{}",y); // error[E0425]: cannot find value `y` in this scope
}