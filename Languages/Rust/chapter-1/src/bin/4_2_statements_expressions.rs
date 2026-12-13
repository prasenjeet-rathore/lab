// The semicolon changes the result
//
// if you add a semicolon the line becomes a statement
// then the block gives ()

fn main(){
    let z = {
        2 * 3 // ; //the semi colon creates a new statement
    };
    
    println!("{}",z); //uncomment when removing semi-colon after 2*3
   // assert_eq!(z,()); 
}
