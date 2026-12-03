mod app;
mod config;
mod model;
mod view;

use crate::app::App;
use crate::config::Config;

fn main() {
    let mut app = match App::new(Config::default()) {
        Ok(app) => app,
        Err(err) => {
            eprintln!("{}", err);
            std::process::exit(1);
        }
    };

    app.run();
}
