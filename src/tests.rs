use super::*;
use crate::device::{Adapter, Device};
use i_slint_backend_testing::{TestingBackend, TestingBackendOptions};
use ksni::Tray;
use slint::Model;

fn system() -> System {
    System {
        kernel: "7.3.11-zen1-2-zen".into(),
        headers: false,
        module: false,
        firmware: false,
        packages: vec![
            "linux-zen-headers".into(),
            "xone-dkms".into(),
            "xone-dongle-firmware".into(),
        ],
    }
}

#[test]
fn log_only_keeps_last_60_events() {
    let mut monitor = Monitor::new(State::default(), system());
    for i in 0..80 {
        monitor.log(Message::Multiple(i));
    }
    assert_eq!(monitor.history.len(), 60);
    assert_eq!(monitor.history[0].1, Message::Multiple(79));
    assert_eq!(monitor.history[59].1, Message::Multiple(20));
}

#[test]
fn render_dashboard_and_tray() {
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        renderer_name: Some("software".into()),
        ..Default::default()
    })))
    .unwrap();
    let ui = Dashboard::new().unwrap();
    configure_about(&ui);
    let monitor = Rc::new(RefCell::new(Monitor::new(State::default(), system())));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("language");
    let tray = Rc::new(RefCell::new(tray::Indicator {
        ui: ui.as_weak(),
        state: State::default(),
        language: &LANGUAGES[0],
        notifications: true,
    }));
    let indicator = tray.clone();
    configure_languages(&ui, monitor.clone(), Some(path.clone()), move |lang| {
        indicator.borrow_mut().language = lang;
    });
    monitor.borrow().set_language(&ui, 0);
    ui.set_tray(true);
    ui.show().unwrap();
    ui.window().set_size(slint::LogicalSize::new(684., 668.));
    let capture = |name: &str| {
        let snapshot = ui.window().take_snapshot().unwrap();
        assert_eq!((snapshot.width(), snapshot.height()), (684, 668));
        if let Some(out) = std::env::var_os("PADLINK_SNAPSHOTS") {
            let mut pixmap = resvg::tiny_skia::Pixmap::new(684, 668).unwrap();
            pixmap.data_mut().copy_from_slice(snapshot.as_bytes());
            pixmap
                .save_png(std::path::Path::new(&out).join(name))
                .unwrap();
        }
    };
    assert_eq!(ui.get_headline(), "No adapter");
    assert!(!ui.get_connected() && !ui.get_can_pair());
    assert_eq!(ui.get_languages().row_count(), 9);
    capture("overview.png");
    use slint::platform::{Key, PointerEventButton, WindowEvent};
    let click = |x, y| {
        let position = slint::LogicalPosition::new(x, y);
        let button = PointerEventButton::Left;
        ui.window()
            .dispatch_event(WindowEvent::PointerPressed { position, button });
        ui.window()
            .dispatch_event(WindowEvent::PointerReleased { position, button });
    };
    click(590., 36.);
    assert!(ui.get_setup());
    capture("setup.png");
    click(525., 90.);
    for key in [Key::DownArrow, Key::Return] {
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
        ui.window()
            .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    }
    assert_eq!(language(&ui).code, "de");
    assert_eq!(i18n::load(Some(&path)), 1);
    click(590., 36.);
    assert!(!ui.get_setup());
    ui.invoke_choose_language(0);

    let gamepad = Device {
        id: "input0".into(),
        kind: Kind::Gamepad,
        name: "Wireless Gamepad".into(),
        battery: Some(Battery::Normal),
    };
    let headset = Device {
        id: "gip1.0".into(),
        kind: Kind::Headset,
        name: "Stereo Headset".into(),
        battery: Some(Battery::Percent(14)),
    };
    let mut state = State(Some(Adapter {
        product: "02e6".into(),
        interface: "test".into(),
        bound: true,
        pairing: Some(false),
        devices: vec![gamepad],
    }));
    let update = |state: &State| {
        monitor.borrow_mut().update(&ui, state.clone(), system());
        tray.borrow_mut().state = state.clone();
    };
    update(&state);
    assert!(ui.get_connected() && ui.get_can_pair());
    assert_eq!(ui.get_headline(), "Controller connected");
    assert_eq!(
        ui.get_devices().row_data(0).unwrap().power,
        "Battery · Medium"
    );
    capture("connected.png");
    click(213., 36.);
    assert!(ui.get_about());
    assert_eq!(ui.get_version(), env!("CARGO_PKG_VERSION"));
    assert_eq!(ui.get_repository(), env!("CARGO_PKG_REPOSITORY"));
    for (third_party, text) in [(false, LICENSE), (true, NOTICES)] {
        let rows = ui.invoke_legal_document(third_party);
        assert_eq!(rows.row_count(), text.lines().count());
        assert!(rows.iter().zip(text.lines()).all(|(row, line)| row == line));
    }
    capture("about.png");
    click(109., 296.);
    capture("license.png");
    click(85., 90.);
    click(300., 296.);
    capture("notices.png");
    click(213., 36.);
    assert!(!ui.get_about());
    state.0.as_mut().unwrap().devices.extend([
        headset.clone(),
        Device {
            id: "input1".into(),
            kind: Kind::Chatpad,
            name: "Compact QWERTY".into(),
            battery: None,
        },
    ]);
    update(&state);
    let count = ui.get_events().row_count();
    for (index, lang) in LANGUAGES.iter().enumerate() {
        ui.invoke_choose_language(index as i32);
        assert_eq!(i18n::load(Some(&path)), index);
        assert_eq!(ui.get_tr().settings, lang.settings);
        assert_eq!(ui.get_devices().row_count(), 3);
        let row = ui.get_devices().row_data(1).unwrap();
        assert_eq!(row.kind, DeviceKind::Headset);
        assert_eq!(row.label, lang.headset);
        assert!(row.low);
        assert_eq!(row.power, format!("{} 14%", lang.battery));
        assert_eq!(ui.get_devices().row_data(2).unwrap().power, "");
        assert_eq!(ui.get_events().row_count(), count);
        assert!(
            ui.get_events()
                .row_data(0)
                .unwrap()
                .message
                .starts_with(lang.connected)
        );
        assert!(tray.borrow().tool_tip().description.contains(lang.normal));
        assert!(tray.borrow().title().contains(lang.connected));
        capture(&format!("devices-{}.png", lang.code));
        ui.set_setup(true);
        capture(&format!("settings-{}.png", lang.code));
        ui.set_setup(false);
        ui.set_about(true);
        capture(&format!("about-{}.png", lang.code));
        ui.set_about(false);
    }
    assert_eq!(ui.get_tr().settings, "Podešavanje");
    ui.invoke_choose_language(-1);
    assert_eq!(language(&ui).code, "sr-Latn");
    state.0.as_mut().unwrap().devices = vec![headset];
    update(&state);
    assert_eq!(ui.get_headline(), "Slušalice povezane");
    assert!(ui.get_connected() && ui.get_can_pair());
    state.0.as_mut().unwrap().pairing = Some(true);
    update(&state);
    assert!(ui.get_pairing());
    assert_eq!(ui.get_headline(), "Uparivanje u toku");
    let tray = tray.borrow();
    assert_eq!(tray.menu().len(), 7);
    for icon in tray.icon_pixmap() {
        assert_eq!(icon.data.len(), (icon.width * icon.height * 4) as usize);
        assert!(icon.data.as_chunks::<4>().0.iter().any(|p| p[0] == 255));
    }
}
