mod desktop;
mod device;
mod i18n;
mod tray;

use device::{Battery, Kind, Message, PairError, State, System};
use i18n::{LANGUAGES, Language};
use ksni::blocking::TrayMethods;
use slint::{ComponentHandle, Timer, VecModel};
use std::{cell::RefCell, collections::VecDeque, path::PathBuf, rc::Rc, thread, time::Duration};

slint::include_modules!();

const LICENSE: &str = include_str!("../LICENSE");
const NOTICES: &str = include_str!("../THIRD-PARTY-NOTICES.txt");

fn configure_about(ui: &Dashboard) {
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_repository(env!("CARGO_PKG_REPOSITORY").into());
    ui.on_legal_document(|third_party| {
        let text = if third_party { NOTICES } else { LICENSE };
        let lines = text
            .lines()
            .map(slint::SharedString::from)
            .collect::<Vec<_>>();
        Rc::new(VecModel::from(lines)).into()
    });
}

fn language(ui: &Dashboard) -> &'static Language {
    &LANGUAGES[ui.get_language_index() as usize]
}

fn display(ui: &Dashboard, state: &State, system: &System) {
    let lang = language(ui);
    let adapter = state.0.as_ref();
    let bound = adapter.is_some_and(|a| a.bound);
    let pairing = state.pairing() == Some(true);
    ui.set_plugged(adapter.is_some());
    ui.set_bound(bound);
    ui.set_pairing(pairing);
    ui.set_can_pair(state.pairing().is_some());
    ui.set_connected(!state.devices().is_empty());
    ui.set_headline(lang.message(&state.status()).into());
    ui.set_adapter(match adapter {
        None => lang.no_adapter.into(),
        Some(a) => format!("USB  ·  045e:{}", a.product).into(),
    });
    ui.set_driver(
        if bound {
            lang.active
        } else if !system.module {
            lang.missing
        } else if adapter.is_some() {
            lang.inactive
        } else {
            lang.installed
        }
        .into(),
    );
    let devices = state
        .devices()
        .iter()
        .map(|device| DeviceRow {
            kind: match device.kind {
                Kind::Gamepad => DeviceKind::Gamepad,
                Kind::Headset => DeviceKind::Headset,
                Kind::Chatpad => DeviceKind::Chatpad,
                Kind::Guitar => DeviceKind::Guitar,
                Kind::Drums => DeviceKind::Drums,
            },
            label: lang.kind(device.kind).into(),
            name: device.name.as_str().into(),
            power: lang.power(device.battery).into(),
            low: matches!(
                device.battery,
                Some(Battery::Low | Battery::Critical | Battery::Percent(0..=15))
            ),
        })
        .collect::<Vec<_>>();
    ui.set_devices(Rc::new(VecModel::from(devices)).into());
    let hint = if adapter.is_none() {
        if system.module {
            lang.plug_hint
        } else {
            lang.install_hint
        }
    } else if !bound {
        if system.module && system.firmware {
            lang.replug_hint
        } else {
            lang.driver_hint
        }
    } else if pairing {
        lang.pair_hint
    } else if !state.devices().is_empty() {
        lang.connected_hint
    } else if !system.firmware {
        lang.firmware_hint
    } else {
        lang.ready_hint
    };
    ui.set_hint(hint.into());
    ui.set_kernel(system.kernel.as_str().into());
    ui.set_headers(system.headers);
    ui.set_module(system.module);
    ui.set_firmware(system.firmware);
    ui.set_install_command(if system.packages.is_empty() {
        "".into()
    } else {
        format!("sudo pacman -S --needed {}", system.packages.join(" ")).into()
    });
}

struct Monitor {
    state: State,
    system: System,
    // Keep the original events so a language change also updates the history.
    history: VecDeque<(String, Message)>,
}

impl Monitor {
    fn new(state: State, system: System) -> Self {
        let mut monitor = Self {
            state,
            system,
            history: VecDeque::new(),
        };
        monitor.log(monitor.state.status());
        monitor
    }

    fn set_language(&self, ui: &Dashboard, index: usize) {
        ui.set_language_index(index as i32);
        ui.set_tr(LANGUAGES[index].labels());
        ui.set_notice("".into());
        display(ui, &self.state, &self.system);
        self.show_history(ui);
    }

    fn update(&mut self, ui: &Dashboard, next: State, system: System) -> Vec<Message> {
        let changes = next.changes(&self.state);
        self.state = next;
        self.system = system;
        display(ui, &self.state, &self.system);
        if !changes.is_empty() {
            for message in &changes {
                self.log(message.clone());
            }
            self.show_history(ui);
        }
        changes
    }

    fn log(&mut self, message: Message) {
        self.history
            .push_front((chrono::Local::now().format("%H:%M:%S").to_string(), message));
        self.history.truncate(60);
    }

    fn show_history(&self, ui: &Dashboard) {
        let lang = language(ui);
        let events = self
            .history
            .iter()
            .map(|(stamp, message)| Event {
                stamp: stamp.as_str().into(),
                message: lang.message(message).into(),
            })
            .collect::<Vec<_>>();
        ui.set_events(Rc::new(VecModel::from(events)).into());
    }
}

fn configure_languages(
    ui: &Dashboard,
    monitor: Rc<RefCell<Monitor>>,
    path: Option<PathBuf>,
    on_change: impl Fn(&'static Language) + 'static,
) {
    let languages = LANGUAGES.iter().map(|l| l.name.into()).collect::<Vec<_>>();
    ui.set_languages(Rc::new(VecModel::from(languages)).into());
    let weak = ui.as_weak();
    ui.on_choose_language(move |index| {
        let Some(lang) = LANGUAGES.get(index as usize) else {
            return;
        };
        let ui = weak.unwrap();
        monitor.borrow().set_language(&ui, index as usize);
        on_change(lang);
        if i18n::save(path.as_deref(), lang).is_err() {
            notice(&ui, lang.save_failed);
        }
    });
}

fn notice(ui: &Dashboard, text: &'static str) {
    ui.set_notice(text.into());
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_secs(9), move || {
        if let Some(ui) = weak.upgrade()
            && ui.get_notice() == text
        {
            ui.set_notice("".into());
        }
    });
}

fn print_output(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{self, Write};
    // A pager may exit before it has read the entire document.
    match io::stdout().lock().write_all(text.as_bytes()) {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => Ok(result?),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--license") => return print_output(LICENSE),
        Some("--notices") => return print_output(NOTICES),
        Some("--status" | "--tray") | None => (),
        _ => return print_output("padlink [--tray | --status | --license | --notices]\n"),
    }
    let state = State::scan();
    let system = System::check(state.0.as_ref());
    let path = i18n::preference_path();
    let index = i18n::load(path.as_deref());
    let lang = &LANGUAGES[index];
    if arg.as_deref() == Some("--status") {
        use std::fmt::Write;
        let mut report = format!("{}\n", lang.message(&state.status()));
        for device in state.devices() {
            writeln!(
                report,
                "{}  {}",
                lang.device(device),
                lang.power(device.battery)
            )?;
        }
        writeln!(report, "{system:#?}\n{state:#?}")?;
        return print_output(&report);
    }
    let tray_only = arg.as_deref() == Some("--tray");
    let ui = Dashboard::new()?;
    configure_about(&ui);
    let bus = match desktop::register(ui.as_weak(), tray_only) {
        Ok(Some(bus)) => Some(bus),
        Ok(None) => return Ok(()),
        Err(e) => {
            eprintln!("D-Bus: {e}");
            ui.set_notifications(false);
            None
        }
    };
    let tray = tray::Indicator {
        ui: ui.as_weak(),
        state: state.clone(),
        language: lang,
        notifications: ui.get_notifications(),
    }
    .spawn()
    .map_err(|e| eprintln!("{}: {e}", lang.tray))
    .ok()
    .map(Rc::new);
    ui.set_tray(tray.is_some());
    let monitor = Rc::new(RefCell::new(Monitor::new(state, system)));
    let indicator = tray.clone();
    configure_languages(&ui, monitor.clone(), path, move |lang| {
        if let Some(handle) = &indicator {
            handle.update(|t| t.language = lang);
        }
    });
    monitor.borrow().set_language(&ui, index);
    if !tray_only || tray.is_none() {
        ui.show()?;
    }

    let weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        if !weak.unwrap().get_tray() {
            let _ = slint::quit_event_loop();
        }
        slint::CloseRequestResponse::HideWindow
    });
    ui.on_quit(|| {
        let _ = slint::quit_event_loop();
    });

    let weak = ui.as_weak();
    let indicator = tray.clone();
    let can_notify = bus.is_some();
    ui.on_toggle_notifications(move || {
        let ui = weak.unwrap();
        if !can_notify {
            notice(&ui, language(&ui).no_bus);
            return;
        }
        let enabled = !ui.get_notifications();
        ui.set_notifications(enabled);
        if let Some(handle) = &indicator {
            handle.update(|t| t.notifications = enabled);
        }
    });

    let weak = ui.as_weak();
    ui.on_request_pairing(move || {
        let ui = weak.unwrap();
        if ui.get_busy() {
            return;
        }
        let enable = !ui.get_pairing();
        let weak = ui.as_weak();
        ui.set_busy(true);
        ui.set_notice("".into());
        thread::spawn(move || {
            let result = match State::scan().0 {
                Some(a) if a.pairing == Some(!enable) => a.set_pairing(enable),
                _ => Err(PairError::Changed),
            };
            let _ = weak.upgrade_in_event_loop(move |ui| {
                ui.set_busy(false);
                if let Err(message) = result {
                    notice(&ui, language(&ui).pair_error(message));
                }
            });
        });
    });

    let weak = ui.as_weak();
    let installer = Rc::new(RefCell::new(None::<std::process::Child>));
    ui.on_install(move || {
        let ui = weak.unwrap();
        let mut child = installer.borrow_mut();
        if let Some(c) = child.as_mut()
            && matches!(c.try_wait(), Ok(None))
        {
            notice(&ui, language(&ui).terminal_open);
            return;
        }
        let current = System::check(State::scan().0.as_ref());
        match current.install() {
            Ok(c) => {
                *child = Some(c);
                notice(&ui, language(&ui).confirm);
            }
            Err(_) => notice(&ui, language(&ui).terminal_failed),
        }
    });

    let timer = Timer::default();
    let weak = ui.as_weak();
    let mut ticks = 0;
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(1),
        move || {
            let ui = weak.unwrap();
            if ui.get_tray() && tray.as_ref().is_some_and(|t| t.is_closed()) {
                ui.set_tray(false);
                let _ = ui.show();
            }
            let next = State::scan();
            let mut monitor = monitor.borrow_mut();
            let changed = next != monitor.state;
            ticks += 1;
            if !changed && ticks < (if ui.get_setup() { 3 } else { 30 }) {
                return;
            }
            ticks = 0;
            let info = System::check(next.0.as_ref());
            if !changed && info == monitor.system {
                return;
            }
            let changes = monitor.update(&ui, next, info);
            if ui.get_notifications()
                && !changes.is_empty()
                && let Some(bus) = &bus
            {
                let lang = language(&ui);
                desktop::notify(bus, changes.iter().map(|msg| lang.message(msg)).collect());
            }
            if changed && let Some(handle) = &tray {
                handle.update(|t| t.state = monitor.state.clone());
            }
        },
    );
    slint::run_event_loop_until_quit()?;
    Ok(())
}

#[cfg(test)]
mod tests;
