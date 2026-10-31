// The unit type ()

// () is the unit type. It is an empty tuple.
// It has a size of 0 bytes.
// A function with no return value gives ().

fn main(){

    fn say_hi() { 
        println!("hi");
    }

    let v: () = say_hi();
    assert_eq!(v,());
    
}


