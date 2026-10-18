// Topic : Variables are immutable by default

fn main(){

        let x = 5;
        //x = 6; // this will cause this error : " cannot assign twice to immutable variable"
        println!("printing the assigned x value : {}",x);
}