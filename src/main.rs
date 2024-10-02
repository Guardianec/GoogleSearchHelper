slint::include_modules!();

use slint::{Color, Model, VecModel};
use std::{fmt::format, rc::Rc};
use slint::{RgbaColor};

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    let ui_handle = app.as_weak();

    app.on_add_to_text_area(move |existing_string, new_string|{

        let app = ui_handle.unwrap();
        match new_string.to_string().as_str(){
            "/Clearsearch/"=> {
                let result = format!("");
                app.set_textarea(result.into());
            },
            _ => {
                let result = format!("{} {}",existing_string, new_string);
                app.set_textarea(result.into());
            }
        }
    });

    /*app.on_change_style(move|color:Color,style:i32|{
        let app = ui_handle.unwrap();
        match style {
            _ => {
                let result = color;
                app.set_bg(result.into());
            }
        }

    });*/
    /*if style == 1{
        app.set_bg(RgbaColor{red:37, green:150, blue:190, alpha:255}.into());
    }*/
    app.run()
}

