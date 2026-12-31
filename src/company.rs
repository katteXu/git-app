use crate::user::User;

#[derive(Debug)]
pub struct Company {
    pub user: User,
    pub title: String,
}

impl Company {
    pub fn new() -> Self {
        let user = User::new();
        Self {
            user,
            title: String::from("company"),
        }
    }
}
