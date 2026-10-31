// Expressions

// An expression gives a value
// A block {} is an expression. 
// The last line without a semicolon is the value of the block. 

fn main(){
    let y = {
        let x = 3;
        x + 1
    };

    assert_eq!(y,4);
    println!("True");
}
