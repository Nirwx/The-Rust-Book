pub mod company_records;
use std::collections::HashMap;



fn main() {

    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    for (key, value) in &scores {
        println!("{key}-{value}");

    }
    for (key, value) in scores {
        println!("{key}-{value}");

    }

    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", map);

    median();
    company_records::main();

}

fn median() {
    let meints = vec![1, 2, 3, 4, 5, 6, 7 ,7, 9];
    let mut dict = HashMap::new();
    let mut x = 0;
    


    for i in &meints {
        let myval: &mut i32 = dict.entry(i).or_insert(0);
        *myval += 1;

        x += 1;

        println!("{i} : {myval}");
        if x == &meints.len() / 2 {
            println!("{i}");
        }
        for i in dict.values() {
            println!(
                "{i}"
            )
        }
        
        let mut highvector = Vec::new();
        highvector = dict.values().cloned().collect();
        println!("{:?}", highvector);
        let first_num = highvector[0];
        println!("The highest occurence is: {first_num}") 
    }
}



    
