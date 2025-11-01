use std::io::{stdin, BufRead};
use std::collections::HashMap;



fn add_new_employee(employee: String, department : String) {

}


pub fn main() {

    let mut record = HashMap::new();
    let mut sales_employees: Vec<String> = Vec::new();
    let mut eng_employees: Vec<String> = Vec::new();

    record.insert("Engineering" , eng_employees);
    record.insert("Sales", sales_employees);

 
    

    loop {
        
        let mut new_emp = String::new();
        println!("Employee name, department");
        stdin()
            .read_line(& mut new_emp)
            .expect("WRONG TYPE");

        let parts: Vec<&str> = new_emp.split(", ").collect();
  

                                                //  get_mut has to be used in order to push to x inside match
        let tmp = record.get_mut(parts[1].trim()); // .push(parts[0])
        match tmp {
            //Some(x) => &x.push(parts[0].to_string()),
            Some(x) => x.push(parts[0].to_string()),
            _ => println!("Woops")
        }

        // You can't do following line because eng_employee is no longer in scope, recod has ownership
        // eng_employees.push("And the Mail Man".to_string());
        println!("{record:?}")
      Zuz@Cle   *Ri247T7*i47@

        //tmp.push(parts[0])
    
    }   
}




