use crate::{company::Company, user::User};

mod company;
mod user;
pub fn add(a: i32, b: i32) -> i32 {
    let u = User {
        name: String::from("name"),
        age: 22,
    };
    let u2 = User::new();
    u.info();
    u2.info();

    let c = Company::new();

    println!("{:?}", c);
    a + b
}

#[test]
fn test() {
    let a = 1;

    assert!(a == 1);
}
