use rocket::fs::{FileServer, Options};
use rocket::{launch, main};
use webbrowser;

const PORT: i32 = 1111;

#[launch]
fn rocket() -> _ {
    let rocket = rocket::build();
    let figment = rocket.figment();
    let config = figment.extract::<rocket::Config>().expect("Figment could not extract config");
    let url = format!("http://{:?}:{:?}", config.address, config.port);
    rocket::custom(figment).mount("/", FileServer::new("./html", Options::default()))
}
