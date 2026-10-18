// Destructuring

//  You can split a tuple into many variables in one let

fn main(){
    let (a, mut b) = (1,2);
    b = b + a;
    assert_eq!(b,3);
    println!("Success");
}