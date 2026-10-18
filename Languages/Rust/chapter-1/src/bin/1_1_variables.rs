// Use mut to change a value and make a variabel mutable

fn main(){
    let mut x = 5;
    x = x + 1;
    assert_eq!(x,6);
    println!("Success!");
}

// Key point : Use mut only when the value must change.