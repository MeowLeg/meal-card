use uuid::Uuid;

#[test]
fn test_uuid() {
    let u= Uuid::new_v4();
    let s = format!("{}", u).split("-").collect::<String>();
    println!("v4 is {}", s);
    assert!(true);
}

#[test]
fn hex_rev_str_to_digit() {
    use std::i64;
    let h = "220A612C";
    let h_str: String = h.chars().rev().collect();
    let hex_i64 = i64::from_str_radix(&h_str, 16).unwrap();
    println!("i64 value is {:010}", hex_i64);
    assert!(true);
}

#[test]
fn test_sub_str() {
    let s = "37X80917243241322152489811";
    println!("{}", &s[3..s.len()]);
    assert!(true);
}