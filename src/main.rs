use std::io;

fn main() {
    let mut input_value = String::new();
    println!("Welcome to Palindrome checker app, Enter your letter to continue!");
    io::stdin()
        .read_line(&mut input_value)
        .expect("Failed to read line");

    // The input is an iterator converted to a vector of characters
    let list_input_val: Vec<char> = input_value.trim().to_lowercase().chars().collect();

    // the list_input_val is a vector converted to iterator to be reversed then collected back to a vector
    let reversed_list: Vec<char> = list_input_val.iter().rev().cloned().collect();

    let mut k = 0;

    while k < reversed_list.len() {
        if list_input_val[k] != reversed_list[k] {
            println!("The input value is not a palindrome");
            return;
        }
        k += 1;
    }
    println!("The input value is a palindrome");
}
