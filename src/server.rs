use rocket::fs::{FileServer, Options};
use rocket::launch;
use webbrowser;

#[launch]
fn rocket() -> _ {
    let figment = rocket::Config::figment().merge(("port", 1111));
    println!("Hello\n{:?}", figment);
    rocket::build().mount("/", FileServer::new("./html", Options::default()))
}
