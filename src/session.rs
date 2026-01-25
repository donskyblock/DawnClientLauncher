use rand::Rng;

pub fn fake_session_login() -> String {
    format!("Player{}", rand::thread_rng().gen_range(1000..9999))
}
