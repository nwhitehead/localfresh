use rocket::fs::{FileServer, Options};
use rocket::{launch, main, Build, Rocket};
use webbrowser;

const PORT: i32 = 5700;

#[rocket::main]
async fn main() {
    let (rock, url) = rock();
    println!("Starting server: {}", url);
    if webbrowser::open(&url).is_ok() {
        let _ = rock.launch().await;
    } else {
        println!("Problem opening browser, exiting.");
    }
}

fn rock() -> (Rocket<Build>, String) {
    let rocket = rocket::build();
    let figment = rocket.figment();
    let config = figment.extract::<rocket::Config>().expect("Figment could not extract config");
    let url = format!("http://{:?}:{:?}", config.address, config.port);
    (rocket::custom(figment).mount("/", FileServer::new("./html", Options::default())), url)
}
