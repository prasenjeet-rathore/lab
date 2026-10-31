// The semicolon changes the result
//
// if you add a semicolon the line becomes a statement
// then the block gives ()

fn main(){
    let z = {
        2 * 3;
    };

    assert_eq!(z,());
}
