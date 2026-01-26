use rand::Rng;
use reqwest::header::USER_AGENT;

fn getProfileInfo(token) -> String {
    let url = "https://api.minecraftservices.com/minecraft/profile"
    let token = ""
    let client = reqwest::Client::new();
    let res = client
        .get(url)
        .header(Authorization, "Bearer " + token)
        .send()
        .await?;
        .text()
        .await?;

    println!("Body = {:?}", res)
}

pub fn fake_session_login() -> String {
    format!("Player{}", rand::thread_rng().gen_range(1000..9999))
}
