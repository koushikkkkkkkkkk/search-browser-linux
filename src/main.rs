mod bridge;
mod session;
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

    // A BrowserWindow owns every callback installed on its WebKit views. Keep
    // it alive for the application lifetime instead of relying on GTK widget
    // ownership to retain the Rust controller.
    let browsers = Rc::new(RefCell::new(Vec::new()));
    application.connect_activate(move |application| {
        if browsers.borrow().is_empty() {
            match session::Store::open() {
                Ok(store) => browsers
                    .borrow_mut()
                    .push(window::BrowserWindow::present(application, store)),
                Err(error) => eprintln!("Sable could not open its data directory: {error}"),
            }
        }
    });

    application.run();
}
