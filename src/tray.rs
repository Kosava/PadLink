use crate::{Dashboard, device::State, i18n::Language};
use ksni::{
    Icon, MenuItem, ToolTip, Tray,
    menu::{CheckmarkItem, StandardItem},
};
use resvg::{tiny_skia, usvg};
use slint::ComponentHandle;

pub struct Indicator {
    pub ui: slint::Weak<Dashboard>,
    pub state: State,
    pub language: &'static Language,
    pub notifications: bool,
}

fn icon(color: &str, size: u32) -> Icon {
    let svg = include_str!("../ui/padlink.svg").replace("#95f59f", color);
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
    let mut pixmap = tiny_skia::Pixmap::new(size, size).unwrap();
    let scale = size as f32 / tree.size().width();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let data = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let p = p.demultiply();
            [p.alpha(), p.red(), p.green(), p.blue()]
        })
        .collect();
    Icon {
        width: size as i32,
        height: size as i32,
        data,
    }
}

pub fn show(ui: Dashboard) {
    let _ = ui.show();
    ui.window().set_minimized(false);
}

impl Tray for Indicator {
    fn id(&self) -> String {
        "padlink".into()
    }
    fn title(&self) -> String {
        format!("PadLink · {}", self.language.message(&self.state.status()))
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let color = if self.state.pairing() == Some(true) {
            "#63caff"
        } else if !self.state.devices().is_empty() {
            "#95f59f"
        } else if self.state.0.is_some() {
            "#ffc068"
        } else {
            "#a3b1ba"
        };
        [22, 32, 64]
            .into_iter()
            .map(|size| icon(color, size))
            .collect()
    }

    fn tool_tip(&self) -> ToolTip {
        let mut description = self.language.message(&self.state.status());
        for device in self.state.devices() {
            description.push('\n');
            description.push_str(&self.language.device(device));
            if device.battery.is_some() {
                description.push_str(" · ");
                description.push_str(&self.language.power(device.battery));
            }
        }
        ToolTip {
            title: "PadLink".into(),
            description: description
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;"),
            ..Default::default()
        }
    }

    fn activate(&mut self, _: i32, _: i32) {
        let _ = self.ui.upgrade_in_event_loop(show);
    }

    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        let _ = self.ui.upgrade_in_event_loop(|ui| {
            ui.set_tray(false);
            if !ui.window().is_visible() {
                show(ui);
            }
        });
        true
    }

    fn watcher_online(&self) {
        let _ = self.ui.upgrade_in_event_loop(|ui| ui.set_tray(true));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: self.language.message(&self.state.status()),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: self.language.open.into(),
                activate: Box::new(|s: &mut Self| s.activate(0, 0)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: if self.state.pairing() == Some(true) {
                    self.language.stop_pairing
                } else {
                    self.language.pair
                }
                .into(),
                enabled: self.state.pairing().is_some(),
                activate: Box::new(|s: &mut Self| {
                    let _ = s.ui.upgrade_in_event_loop(|ui| {
                        ui.set_about(false);
                        ui.set_setup(false);
                        ui.invoke_request_pairing();
                        show(ui);
                    });
                }),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: self.language.notifications.into(),
                checked: self.notifications,
                activate: Box::new(|s: &mut Self| {
                    let _ =
                        s.ui.upgrade_in_event_loop(|ui| ui.invoke_toggle_notifications());
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: self.language.quit.into(),
                activate: Box::new(|_| {
                    let _ = slint::quit_event_loop();
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}
