// 702677 -> ignore this number for now

struct Auth {
    login_sucess: bool,
    login_fail: bool,
}

struct UserData {
    username: String,
    password: String,
    confirm_password: String,
}

trait CheckCredential {
    fn is_valid(&self) -> bool;
}

impl Auth {
    /**
     *  Initiate `new` where login fail and login sucess are respectively set as false and true
     **/
    fn new() -> Self {
        Self {
            // initiate true and false.
            login_fail: false,
            login_sucess: true,
        }
    }

    /**
     * Checks whether `username` matches the expected user.
     *
     * Returns `true` if match else `false`.
     */
    fn check_login(&self, username: &str) -> bool {
        if username == "Sarthak" {
            self.login_sucess
        } else {
            self.login_fail
        }
    }
}

impl CheckCredential for UserData {
    fn is_valid(&self) -> bool {
        !self.password.is_empty() && self.password == self.confirm_password
    }
}

fn main() {
    let auth = Auth::new();
    let ans = auth.check_login("Sarthak");

    println!("The answer is : {ans}")
}
