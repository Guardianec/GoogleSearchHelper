slint::include_modules!();

use slint::{Model, VecModel};
use std::rc::Rc;


fn main() {
    let app = App::new().unwrap();
    app.run().unwrap();
}
