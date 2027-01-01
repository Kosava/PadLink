use crate::{Dashboard, tray};
use std::{collections::HashMap, thread};
use zbus::{blocking::Connection, zvariant::Value};

const APP: &str = "io.padlink.PadLink";
const PATH: &str = "/io/padlink/PadLink";

struct Window(slint::Weak<Dashboard>);

#[zbus::interface(name = "io.padlink.PadLink")]
impl Window {
    fn show(&self) {
        let _ = self.0.upgrade_in_event_loop(tray::show);
    }
}

// Keep a single monitor per desktop session, even if launched a second
// time while hidden in the tray. A missing session bus is non-fatal.
pub fn register(ui: slint::Weak<Dashboard>, hidden: bool) -> zbus::Result<Option<Connection>> {
    let bus = Connection::session()?;
    bus.object_server().at(PATH, Window(ui))?;
    match bus.request_name_with_flags(APP, zbus::fdo::RequestNameFlags::DoNotQueue.into()) {
        Ok(_) => Ok(Some(bus)),
        Err(zbus::Error::NameTaken) => {
            if !hidden {
                bus.call_method(Some(APP), PATH, Some(APP), "Show", &())?;
            }
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

pub fn notify(bus: &Connection, changes: Vec<String>) {
    let bus = bus.clone();
    thread::spawn(move || {
        let body = changes
            .join("\n")
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let args = (
            "PadLink",
            0u32,
            "input-gaming",
            "PadLink",
            body,
            Vec::<String>::new(),
            HashMap::<String, Value>::new(),
            4000i32,
        );
        let name = "org.freedesktop.Notifications";
        if let Err(e) = bus.call_method(
            Some(name),
            "/org/freedesktop/Notifications",
            Some(name),
            "Notify",
            &args,
        ) {
            eprintln!("org.freedesktop.Notifications: {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Run in a private session with dbus-run-session"]
    fn single_instance() {
        i_slint_backend_testing::init_integration_test_with_system_time();
        let _first = register(slint::Weak::default(), true).unwrap().unwrap();
        assert!(register(slint::Weak::default(), true).unwrap().is_none());
        assert!(register(slint::Weak::default(), false).unwrap().is_none());
    }
}
