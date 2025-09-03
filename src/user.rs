use serde::{Deserialize, Serialize};
use std::fmt::Display;

#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct User {
    pub username: String,
    /**
     * The password is salted using BCrypt
     */
    pub password_hash: String,
    pub teams: Vec<String>,
    pub admin: bool,
}

impl Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = format!(
            "User {{ username: {}, password_hash: XXXX, teams: {:?}, admin: {} }}",
            self.username, self.teams, self.admin
        );
        write!(f, "{}", str)
    }
}
