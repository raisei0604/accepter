use std::sync::Arc;

use crate::{config::SharedConfig, status::SharedStatus, watcher::Watcher};

use nwg::Event as E;
use nwg::{CheckBox, CheckBoxState, Font, Label, Notice, Window};

#[derive(Default)]
pub struct App {
    // config: SharedConfig,
    // status: SharedStatus,
}

impl App {
    pub fn build(config: SharedConfig, status: SharedStatus) {
        nwg::init().expect("Failed to init Native Windows GUI");

        let mut data = include_bytes!("../Ubuntu-Light.ttf").to_vec();
        let mem_font = Font::add_memory_font(&mut data).expect("Failed to load font");
        Self::set_font(20, "Ubuntu Light");

        let window = Self::window();

        let connection_label = Self::connection_label(&window, (12, 12));
        let phase_label = Self::phase_label(&window, (12, 36));

        let checkbox = Self::checkbox(&window, (12, 60), config.lock().unwrap().auto_accept);

        let notice = Self::notice(&window);
        let sender = notice.sender();
        Watcher::start(Arc::clone(&config), Arc::clone(&status), sender);

        let config_clone: Arc<std::sync::Mutex<crate::config::Config>> = Arc::clone(&config);

        let handler =
            nwg::full_bind_event_handler(&window.handle, move |evt, _data, handle| match evt {
                E::OnWindowClose => nwg::stop_thread_dispatch(),

                E::OnNotice => {
                    let status = status.lock().unwrap().clone();

                    let connection = if status.connected {
                        "Connected"
                    } else {
                        "Disconnected"
                    };
                    connection_label.set_text(connection);

                    let phase = status.phase.as_deref().unwrap_or("-");
                    phase_label.set_text(&format!("Phase: {phase}"));
                }

                E::OnButtonClick => {
                    if handle == checkbox {
                        config.lock().unwrap().auto_accept =
                            checkbox.check_state() == CheckBoxState::Checked;
                    }
                }

                _ => {}
            });

        nwg::dispatch_thread_events();
        nwg::unbind_event_handler(&handler);
        Font::remove_memory_font(mem_font);
        
        if let Err(e) = config_clone.lock().unwrap().save() {
            eprintln!("failed to save config: {e}");
        }
    }

    fn set_font(size: u32, name: &str) {
        let mut font: nwg::Font = nwg::Font::default();
        Font::builder()
            .family(name)
            .size(size)
            .build(&mut font)
            .unwrap();
        Font::set_global_default(Some(font));
    }

    fn window() -> Window {
        let mut window = Window::default();
        Window::builder()
            .size((200, 120))
            .title("auto accepter")
            .flags(nwg::WindowFlags::WINDOW | nwg::WindowFlags::VISIBLE)
            .build(&mut window)
            .unwrap();
        window
    }

    fn connection_label(window: &Window, pos: (i32, i32)) -> Label {
        let mut label = Label::default();
        Label::builder()
            .text("Disconnected")
            .position(pos)
            .size((200, 20))
            .parent(window)
            .build(&mut label)
            .unwrap();
        label
    }

    fn phase_label(window: &Window, pos: (i32, i32)) -> Label {
        let mut label = Label::default();
        Label::builder()
            .text("Phase: -")
            .position(pos)
            .size((200, 20))
            .parent(window)
            .build(&mut label)
            .unwrap();
        label
    }

    fn checkbox(window: &Window, pos: (i32, i32), toggle: bool) -> CheckBox {
        let mut checkbox = CheckBox::default();
        CheckBox::builder()
            .text("Enabled")
            .position(pos)
            .check_state(if toggle {
                CheckBoxState::Checked
            } else {
                CheckBoxState::Unchecked
            })
            .parent(window)
            .build(&mut checkbox)
            .unwrap();
        checkbox
    }

    fn notice(window: &Window) -> Notice {
        let mut notice = Notice::default();
        Notice::builder().parent(window).build(&mut notice).unwrap();
        notice
    }
}
