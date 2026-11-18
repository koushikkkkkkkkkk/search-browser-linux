mod model;
mod storage;
mod theme;
mod window;

use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const APPLICATION_ID: &str = "io.github.koushikkkkkkkkkk.sable";

fn main() {
    let application = gtk::Application::builder()
        .application_id(APPLICATION_ID)
        .build();

    application.connect_startup(|_| theme::install());

    // GTK owns the native window, but the Rust controller must remain alive for
    // the signal handlers that drive navigation, tabs, and persistence.
    let controllers = Rc::new(RefCell::new(Vec::new()));
    application.connect_activate(move |application| {
        if !controllers.borrow().is_empty() {
            return;
        }
        match storage::Store::open() {
            Ok(store) => controllers
                .borrow_mut()
                .push(window::BrowserWindow::present(application, store)),
            Err(error) => {
                eprintln!("Sable could not create its data directory: {error}");
            }
        }
    });

    application.run();
}
