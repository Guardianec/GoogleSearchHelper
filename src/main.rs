#![windows_subsystem = "windows"]
slint::include_modules!();

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]

pub fn main() -> Result<(), slint::PlatformError> {
    /*let pop= Pop::new()?;
    let weak= pop.as_weak();
    pop.on_close(move || weak.unwrap().window().hide().unwrap());*/
    let app = App::new()?;
    let ui_handle = app.as_weak();
    
    app.on_add_to_text_area(move |existing_string, new_string|{

        let app = ui_handle.unwrap();
        match new_string.to_string().as_str(){
            "/Clearsearch/"=> {
                let result = format!("");
                app.set_textarea(result.into());
            },
            "site:"|"intext:"|"intitle:"|"filetype: Normal"|"inurl:"|"related:"|"source:"=>{
                let result = format!("{}",existing_string);
                app.set_textarea(result.into());
            },
            _ => {
                let result = format!("{} {}",existing_string, new_string);
                app.set_textarea(result.into());
            }
        }
    });
    /*app.global::<BackColor>().on_change_style(|mut property , color|{
        property=color;
    });
    let _ = pop.run();*/
    app.run()
}

