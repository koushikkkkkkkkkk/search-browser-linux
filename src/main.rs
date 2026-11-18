mod model;
mod storage;
mod theme;
mod window;

use gtk::prelude::*;

const APPLICATION_ID: &str = "io.github.koushikkkkkkkkkk.sable";

fn main() {
    let application = gtk::Application::builder()
        .application_id(APPLICATION_ID)
        .build();

    application.connect_startup(|_| theme::install());

    application.connect_activate(|application| match storage::Store::open() {
        Ok(store) => {
            window::BrowserWindow::present(application, store);
        }
        Err(error) => {
            eprintln!("Sable could not create its data directory: {error}");
        }
    });

    application.run();
}
