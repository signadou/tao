use gtk::{glib::object::Cast, prelude::*, ApplicationWindow, EventBox, HeaderBar, Window};

pub struct WlHeader;

impl WlHeader {
  pub fn setup(window: &ApplicationWindow, title: &str) {
    let header = HeaderBar::builder()
      .show_close_button(true)
      .decoration_layout("menu:minimize,maximize,close")
      .title(title)
      .build();

    let event_box = EventBox::new();
    event_box.set_above_child(true);
    event_box.set_visible(true);
    event_box.set_can_focus(false);
    event_box.add(&header);

    window.set_titlebar(Some(&event_box));
    Self::connect_resize_window(&header, window);
  }

  pub fn set_title(window: &Window, title: &str) {
    if let Some(titlebar) = window.titlebar() {
      if let Ok(event_box) = titlebar.downcast::<EventBox>() {
        if let Some(header) = event_box
          .child()
          .and_then(|child| child.downcast::<HeaderBar>().ok())
        {
          header.set_title(Some(title));
        }
      }
    }
  }

  fn connect_resize_window(header: &HeaderBar, window: &ApplicationWindow) {
    let header_weak = header.downgrade();
    window.connect_resizable_notify(move |window| {
      if let Some(header) = header_weak.upgrade() {
        let is_resizable = window.is_resizable();
        header.set_decoration_layout(if !is_resizable {
          Some("menu:minimize,close")
        } else {
          Some("menu:minimize,maximize,close")
        });
      }
    });
  }
}
