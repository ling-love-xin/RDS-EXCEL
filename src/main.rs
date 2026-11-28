//! RDS-EXCEL application entry point.

use gpui_kit::*;

use rds_excel::app::AppView;

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from("RDS-EXCEL")),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..WindowOptions::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            let view = cx.new(|cx| AppView::new(cx));
            window.focus(&view.read(cx).focus_handle(), cx);
            view
        })
        .expect("failed to open window");
    });
}
