use std::io;

fn main() {
    println!("Press 1 for Converting to Celsuis");
    println!("Press 2 for Converting to Fahrenheit");

    let mut navigator = String::new();

    io::stdin()
      .read_line(&mut navigator)
      .expect("Failed To Read Line");

    let navigator: u32 = navigator.trim().parse().expect("Not a Number, Please Enter A Number");
    
    if navigator == 1 {
        println!(" Please Enter Fahrenheit Number");

        let mut fahrenheit = String::new();

        io::stdin()
          .read_line(&mut fahrenheit)
          .expect("Couldn't Read Line");

        let fahrenheit: f32 = fahrenheit.trim().parse().expect("Not a number, Please enter a Number");

        convert_celsuis(fahrenheit);
        
    } else if navigator == 2 {
        println!(" Please Enter Celsuis Number");

        let mut celsuis = String::new();

        io::stdin()
          .read_line(&mut celsuis)
          .expect("Couldn't Read Line");

        let celsuis: f32 = celsuis.trim().parse().expect("Not a number, Please enter a Number");

        convert_fahrenheit(celsuis);
    }

    if navigator > 2 {
          println!( "Please Enter 1 or 2 for Celsuis Or Fahrenheit");
    }
}

// Celsuis Converter
fn convert_celsuis(Fahrenheit: f32) {

    let first_step = Fahrenheit - 32.0;
    
    let second_step = 5.0 / 9.0;

    let Celsuis = first_step * second_step;
    
    println!("{Fahrenheit}.f is equal to {Celsuis}c");
}

// Fahrenheit Converter
fn convert_fahrenheit(Celsuis: f32) {

    let first_step = Celsuis * 9.0 / 5.0;

    let Fahrenheit = first_step + 32.0;

    println!("{Celsuis}.C is equal to {Fahrenheit}f");
}
