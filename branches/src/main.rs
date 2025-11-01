use std::{char, io, string};
use std::arch::is_aarch64_feature_detected;
use std::io::stdin;
use std::process;

fn main() {

    celcius_stuff();

    let mut x :u64 = 1;
    let mut y : u64 = 0;

    while y < 7540113804746346430
    {
        println!("{y}");
        y = x + y;
        x = y - x;

    }
}




fn celcius_stuff() {

        let mut input_temp = String::new();
        println!("Input: \n>");
        stdin().read_line(& mut input_temp);
        println!("{input_temp}");
        let input_int: i32 =  input_temp.trim().parse().expect("WRONG!");
        let converted = if input_temp.contains("C") {
            farhenheit_converter(input_int)

        }
        else if input_temp.contains("F"){
            celsius_converter(input_int)
        }
        else{
            let mut unit = String::new();
            println!("C or F?");
            stdin().read_line(& mut unit);

            println!("{unit}");
            if unit.trim() == "C" {
                celsius_converter(input_int)
            }
            else if unit.trim() == "F" {
                farhenheit_converter(input_int)
            }
            else {
                println!("STFU");
                process::exit(1);
            }
        };

        println!("{converted}")
}

fn farhenheit_converter(temp: i32) -> i32 {
    (temp - 32) * 5/9

}

fn celsius_converter(temp: i32) -> i32 {
    (temp + 32) * 9/5

}
