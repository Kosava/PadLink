use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const PRODUCTS: [&str; 4] = ["02e6", "02fe", "02f9", "091e"];

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn children(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}

fn driver(path: &Path) -> String {
    fs::read_link(path.join("driver"))
        .ok()
        .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gamepad,
    Headset,
    Chatpad,
    Guitar,
    Drums,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Battery {
    Percent(u8),
    Critical,
    Low,
    Normal,
    High,
    Full,
}

fn battery(client: &Path) -> Option<Battery> {
    for supply in children(&client.join("power_supply")) {
        if read(supply.join("present")) == "0" {
            continue;
        }
        if let Ok(n @ 0..=100) = read(supply.join("capacity")).parse::<u8>() {
            return Some(Battery::Percent(n));
        }
        return Some(match read(supply.join("capacity_level")).as_str() {
            "Critical" => Battery::Critical,
            "Low" => Battery::Low,
            "Normal" => Battery::Normal,
            "High" => Battery::High,
            "Full" => Battery::Full,
            _ => continue,
        });
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: PathBuf,
    pub kind: Kind,
    pub name: String,
    pub battery: Option<Battery>,
}

impl Device {
    fn scan(client: PathBuf) -> Option<Self> {
        let kind = match driver(&client).as_str() {
            "xone-gip-gamepad" => Kind::Gamepad,
            "xone-gip-headset" => Kind::Headset,
            "xone-gip-chatpad" => Kind::Chatpad,
            "xone-gip-madcatz-strat" | "xone-gip-pdp-jaguar" => Kind::Guitar,
            "xone-gip-madcatz-glam" => Kind::Drums,
            _ => return None,
        };
        // Headsets register a sound card, not an input node. A wired accessory
        // on a gamepad may not even have a power supply of its own.
        let (id, name) = if kind == Kind::Headset {
            let model = children(&client.join("power_supply"))
                .map(|supply| read(supply.join("model_name")))
                .find(|model| !model.is_empty())
                .unwrap_or_default();
            (client.clone(), model)
        } else {
            children(&client.join("input"))
                .filter_map(|input| {
                    let name = read(input.join("name"));
                    (!name.is_empty()).then_some((input, name))
                })
                .min()?
        };
        Some(Self {
            id,
            kind,
            name,
            battery: battery(&client),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairError {
    Rejected,
    NoPkexec,
    Denied,
    Changed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    pub product: String,
    pub interface: PathBuf,
    pub bound: bool,
    pub pairing: Option<bool>,
    pub devices: Vec<Device>,
}

impl Adapter {
    fn scan(sys: &Path) -> Option<Self> {
        let usb = sys.join("bus/usb/devices");
        let mut adapters = vec![];
        for path in children(&usb) {
            if read(path.join("idVendor")) != "045e" {
                continue;
            }
            let product = read(path.join("idProduct"));
            if !PRODUCTS.contains(&product.as_str()) {
                continue;
            }
            let interface = usb.join(format!("{}:1.0", path.file_name()?.to_str()?));
            let bound = driver(&interface) == "xone-dongle";
            let pairing = if bound {
                match read(interface.join("pairing")).as_str() {
                    "0" => Some(false),
                    "1" => Some(true),
                    _ => None,
                }
            } else {
                None
            };
            let mut devices = vec![];
            if bound {
                // Only inspect GIP clients below this particular dongle.
                for adapter in children(&interface).filter(|p| {
                    p.file_name()
                        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"gip"))
                }) {
                    devices.extend(children(&adapter).filter_map(Device::scan));
                }
                devices.sort_by(|a, b| a.id.cmp(&b.id));
            }
            adapters.push(Self {
                product,
                interface,
                bound,
                pairing,
                devices,
            });
        }
        adapters.into_iter().max_by_key(|a| {
            (
                a.bound,
                a.devices.iter().filter(|d| d.kind == Kind::Gamepad).count(),
                a.devices.len(),
                a.pairing.is_some(),
            )
        })
    }

    pub fn set_pairing(&self, enable: bool) -> Result<(), PairError> {
        let path = self.interface.join("pairing");
        let data: &[u8] = if enable { b"1\n" } else { b"0\n" };
        let failure = PairError::Rejected;
        if !self.bound || self.pairing.is_none() || driver(&self.interface) != "xone-dongle" {
            return Err(failure);
        }
        match fs::OpenOptions::new().write(true).open(&path) {
            Ok(mut f) => return f.write_all(data).map_err(|_| failure),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => (),
            Err(_) => return Err(failure),
        }
        // No shell, and no GUI running as root. The path comes only from sysfs.
        let mut child = Command::new("/usr/bin/pkexec")
            .arg("--disable-internal-agent")
            .arg("/usr/bin/tee")
            .arg(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|_| PairError::NoPkexec)?;
        let write = child.stdin.take().unwrap().write_all(data);
        let status = child.wait().map_err(|_| failure)?;
        match status.code() {
            Some(0) if write.is_ok() => Ok(()),
            Some(126 | 127) => Err(PairError::Denied),
            _ => Err(failure),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    pub kernel: String,
    pub headers: bool,
    pub module: bool,
    pub firmware: bool,
    pub packages: Vec<String>,
}

impl System {
    pub fn check(adapter: Option<&Adapter>) -> Self {
        let kernel = read("/proc/sys/kernel/osrelease");
        let modules = Path::new("/usr/lib/modules").join(&kernel);
        let base = read(modules.join("pkgbase"));
        let headers = modules.join("build/Makefile").exists();
        let module = Path::new("/sys/module/xone_dongle").exists()
            || Command::new("modinfo")
                .args(["-n", "xone_dongle"])
                .output()
                .is_ok_and(|out| out.status.success());
        let firmware = PRODUCTS.iter().any(|id| {
            adapter.is_none_or(|a| a.product == *id)
                && ["", ".zst", ".xz"].iter().any(|ext| {
                    Path::new("/usr/lib/firmware")
                        .join(format!("xone_dongle_{id}.bin{ext}"))
                        .is_file()
                })
        });
        let mut packages = vec![];
        if Path::new("/usr/bin/pacman").exists()
            && base.starts_with("linux")
            && base.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            if !headers && !module {
                packages.push(format!("{base}-headers"));
            }
            packages.extend(["xone-dkms".into(), "xone-dongle-firmware".into()]);
        }
        Self {
            kernel,
            headers,
            module,
            firmware,
            packages,
        }
    }

    pub fn install(&self) -> io::Result<std::process::Child> {
        if self.packages.is_empty() {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        }
        for (terminal, flags) in [
            ("/usr/bin/alacritty", &["--hold", "-e"][..]),
            ("/usr/bin/xfce4-terminal", &["--hold", "-x"]),
            ("/usr/bin/konsole", &["--hold", "-e"]),
            ("/usr/bin/kitty", &["--hold"]),
        ] {
            if Path::new(terminal).exists() {
                return Command::new(terminal)
                    .args(flags)
                    .args(["/usr/bin/sudo", "/usr/bin/pacman", "-S", "--needed"])
                    .args(&self.packages)
                    .spawn();
            }
        }
        Err(io::Error::from(io::ErrorKind::NotFound))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    NoAdapter,
    Inactive,
    Pairing,
    Waiting,
    Connected(Kind),
    Multiple(usize),
    Plugged,
    Unplugged,
    PairingFinished,
    Added(Device),
    Removed(Device),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State(pub Option<Adapter>);

impl State {
    pub fn scan() -> Self {
        Self(Adapter::scan(Path::new("/sys")))
    }

    pub fn devices(&self) -> &[Device] {
        self.0.as_ref().map_or(&[], |a| &a.devices)
    }

    pub fn pairing(&self) -> Option<bool> {
        self.0.as_ref().and_then(|a| a.pairing)
    }

    pub fn status(&self) -> Message {
        match &self.0 {
            None => Message::NoAdapter,
            Some(a) if !a.bound => Message::Inactive,
            Some(a) if a.pairing == Some(true) => Message::Pairing,
            Some(a) => match a.devices.as_slice() {
                [] => Message::Waiting,
                [one] => Message::Connected(one.kind),
                many => Message::Multiple(many.len()),
            },
        }
    }

    pub fn changes(&self, old: &Self) -> Vec<Message> {
        let mut events = vec![];
        if self.0.is_some() != old.0.is_some() {
            events.push(if self.0.is_some() {
                Message::Plugged
            } else {
                Message::Unplugged
            });
        } else if self.0.as_ref().map(|a| a.bound) != old.0.as_ref().map(|a| a.bound)
            && self.pairing() != Some(true)
            && self.devices().is_empty()
        {
            events.push(self.status());
        }
        if self.pairing() == Some(true) && old.pairing() != Some(true) {
            events.push(Message::Pairing);
        } else if self.pairing() == Some(false) && old.pairing() == Some(true) {
            events.push(Message::PairingFinished);
        }
        for (from, to, event) in [
            (old, self, Message::Removed as fn(Device) -> Message),
            (self, old, Message::Added),
        ] {
            for device in from.devices() {
                if !to
                    .devices()
                    .iter()
                    .any(|d| d.id == device.id && d.kind == device.kind)
                {
                    events.push(event(device.clone()));
                }
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn adapter(sys: &Path, id: &str) -> PathBuf {
        let usb = sys.join("bus/usb/devices");
        let dev = usb.join("6-1");
        fs::create_dir_all(&dev).unwrap();
        fs::write(dev.join("idVendor"), "045e\n").unwrap();
        fs::write(dev.join("idProduct"), id).unwrap();
        let interface = usb.join("6-1:1.0");
        fs::create_dir_all(&interface).unwrap();
        interface
    }

    #[test]
    fn ignores_other_usb_devices_and_requires_the_driver() {
        let sys = tempfile::tempdir().unwrap();
        let sys = sys.path();
        let interface = adapter(sys, "02ea");
        assert!(Adapter::scan(sys).is_none());
        for id in PRODUCTS {
            adapter(sys, id);
            let a = Adapter::scan(sys).unwrap();
            assert!(!a.bound);
            assert!(a.set_pairing(true).is_err());
        }
        symlink("/drivers/mt76x2u", interface.join("driver")).unwrap();
        assert!(!Adapter::scan(sys).unwrap().bound);
    }

    #[test]
    fn toggles_pairing_only_when_supported() {
        let dir = tempfile::tempdir().unwrap();
        let sys = dir.path();
        let interface = adapter(sys, "02fe");
        symlink("/drivers/xone-dongle", interface.join("driver")).unwrap();
        assert!(Adapter::scan(sys).unwrap().set_pairing(true).is_err());
        fs::write(interface.join("pairing"), "0\n").unwrap();
        for value in [true, false] {
            Adapter::scan(sys).unwrap().set_pairing(value).unwrap();
            assert_eq!(Adapter::scan(sys).unwrap().pairing, Some(value));
        }
        let old = Adapter::scan(sys).unwrap();
        fs::remove_file(interface.join("driver")).unwrap();
        assert_eq!(old.set_pairing(true), Err(PairError::Rejected));
        assert_eq!(read(interface.join("pairing")), "0");
    }

    #[test]
    fn controller_survives_pairing_and_removal_of_another_controller() {
        let dir = tempfile::tempdir().unwrap();
        let sys = dir.path();
        let interface = adapter(sys, "02e6");
        let scan = || State(Adapter::scan(sys));
        let inactive = scan();
        assert_eq!(inactive.status(), Message::Inactive);
        symlink("/drivers/xone-dongle", interface.join("driver")).unwrap();
        fs::write(interface.join("pairing"), "1").unwrap();
        let pairing = scan();
        assert_eq!(pairing.changes(&inactive), [Message::Pairing]);
        let add = |i| {
            let client = interface.join(format!("gip{i}/gip{i}.0"));
            let input = client.join(format!("input/input{i}"));
            fs::create_dir_all(&input).unwrap();
            fs::write(input.join("name"), "Microsoft Xbox Controller").unwrap();
            symlink("/drivers/xone-gip-gamepad", client.join("driver")).unwrap();
            client
        };
        add(0);
        fs::write(interface.join("pairing"), "0").unwrap();
        let single = scan();
        assert_eq!(single.status(), Message::Connected(Kind::Gamepad));
        assert_eq!(
            single.changes(&pairing),
            [
                Message::PairingFinished,
                Message::Added(single.devices()[0].clone()),
            ]
        );
        single.0.as_ref().unwrap().set_pairing(true).unwrap();
        let again = scan();
        assert_eq!(again.changes(&single), [Message::Pairing]);
        assert_eq!(again.devices(), single.devices());
        let second = add(1);
        fs::write(interface.join("pairing"), "0").unwrap();
        let both = scan();
        assert_eq!(both.status(), Message::Multiple(2));
        let other = both.devices()[1].clone();
        assert_eq!(
            both.changes(&again),
            [Message::PairingFinished, Message::Added(other.clone()),]
        );
        fs::remove_dir_all(second).unwrap();
        assert_eq!(scan(), single);
        assert_eq!(scan().changes(&both), [Message::Removed(other)]);
        assert_eq!(
            State::default().changes(&single),
            [
                Message::Unplugged,
                Message::Removed(single.devices()[0].clone()),
            ]
        );
    }

    #[test]
    fn gamepad_hotplug_keeps_headsets_distinct_and_tracks_power() {
        let dir = tempfile::tempdir().unwrap();
        let sys = dir.path();
        let interface = adapter(sys, "02e6");
        symlink("/drivers/xone-dongle", interface.join("driver")).unwrap();
        let scan = || State(Adapter::scan(sys));
        let add = |name: &str, kind: &str| {
            let client = interface.join("gip0").join(name);
            fs::create_dir_all(client.join("input/input8")).unwrap();
            fs::write(client.join("input/input8/name"), "Xbox Controller\n").unwrap();
            symlink(format!("/drivers/xone-gip-{kind}"), client.join("driver")).unwrap();
            client
        };
        add("gip0.1", "headset");
        let waiting = scan();
        assert_eq!(waiting.devices().len(), 1);
        assert_eq!(waiting.devices()[0].kind, Kind::Headset);
        let client = add("gip0.0", "gamepad");
        let connected = scan();
        assert_eq!(connected.devices().len(), 2);
        let pad = connected.devices()[0].clone();
        assert_eq!(pad.kind, Kind::Gamepad);
        assert_eq!(connected.changes(&waiting), [Message::Added(pad)]);
        let supply = client.join("power_supply/gip0-battery");
        fs::create_dir_all(&supply).unwrap();
        fs::write(supply.join("capacity_level"), "High").unwrap();
        assert_eq!(scan().devices()[0].battery, Some(Battery::High));
        fs::write(supply.join("capacity"), "70\n").unwrap();
        assert_eq!(scan().devices()[0].battery, Some(Battery::Percent(70)));
        assert!(scan().changes(&connected).is_empty());
        add("gip0.2", "gamepad");
        assert_eq!(scan().devices().len(), 3);
        fs::remove_dir_all(client).unwrap();
        assert_eq!(scan().changes(&connected).len(), 2);
        assert_eq!(
            waiting.changes(&connected),
            [Message::Removed(connected.devices()[0].clone())]
        );
    }

    #[test]
    fn headset_needs_neither_input_nor_battery_and_does_not_appear_twice() {
        let dir = tempfile::tempdir().unwrap();
        let sys = dir.path();
        let interface = adapter(sys, "02e6");
        symlink("/drivers/xone-dongle", interface.join("driver")).unwrap();
        fs::write(interface.join("pairing"), "0").unwrap();
        let scan = || State(Adapter::scan(sys));
        let before = scan();
        let client = interface.join("gip0/gip0.1");
        fs::create_dir_all(&client).unwrap();
        symlink("/drivers/xone-gip-headset", client.join("driver")).unwrap();
        let wired = scan();
        assert_eq!(wired.status(), Message::Connected(Kind::Headset));
        assert_eq!(
            wired.changes(&before),
            [Message::Added(wired.devices()[0].clone())]
        );
        assert_eq!(wired.devices()[0].battery, None);
        let supply = client.join("power_supply/gip0.1");
        fs::create_dir_all(&supply).unwrap();
        fs::write(supply.join("model_name"), "Xbox Headset\n").unwrap();
        fs::write(supply.join("capacity_level"), "Normal").unwrap();
        fs::create_dir_all(client.join("sound/card2")).unwrap();
        let ready = scan();
        assert_eq!(ready.devices()[0].name, "Xbox Headset");
        assert_eq!(ready.devices()[0].battery, Some(Battery::Normal));
        assert!(ready.changes(&wired).is_empty());
        assert_eq!(
            before.changes(&ready),
            [Message::Removed(ready.devices()[0].clone())]
        );
        ready.0.unwrap().set_pairing(true).unwrap();
        assert_eq!(scan().status(), Message::Pairing);
    }

    #[test]
    fn only_supported_clients_on_bound_dongle_with_ready_inputs_are_listed() {
        let dir = tempfile::tempdir().unwrap();
        let sys = dir.path();
        let interface = adapter(sys, "02fe");
        let drivers = [
            ("gamepad", Kind::Gamepad),
            ("chatpad", Kind::Chatpad),
            ("madcatz-strat", Kind::Guitar),
            ("madcatz-glam", Kind::Drums),
            ("pdp-jaguar", Kind::Guitar),
        ];
        for (i, name) in drivers
            .iter()
            .map(|d| d.0)
            .chain(["unknown", "gamepad"])
            .enumerate()
        {
            let client = interface.join(format!("gip{i}/gip{i}.0"));
            fs::create_dir_all(&client).unwrap();
            symlink(format!("/drivers/xone-gip-{name}"), client.join("driver")).unwrap();
            if i > drivers.len() {
                continue;
            }
            for index in [1, 0] {
                let input = client.join(format!("input/input{index}"));
                fs::create_dir_all(&input).unwrap();
                fs::write(input.join("name"), format!("Device {i}")).unwrap();
            }
        }
        let stray = interface.join("other/gip7.0");
        fs::create_dir_all(&stray).unwrap();
        symlink("/drivers/xone-gip-headset", stray.join("driver")).unwrap();
        assert!(Adapter::scan(sys).unwrap().devices.is_empty());
        symlink("/drivers/xone-dongle", interface.join("driver")).unwrap();
        let state = State(Adapter::scan(sys));
        assert_eq!(state.status(), Message::Multiple(5));
        for (i, device) in state.devices().iter().enumerate() {
            assert_eq!(device.kind, drivers[i].1);
            assert_eq!(device.name, format!("Device {i}"));
            assert!(device.id.ends_with("input0"));
        }
        assert_eq!(state.pairing(), None);
    }

    #[test]
    fn battery_honors_absent_unknown_and_limits() {
        let dir = tempfile::tempdir().unwrap();
        let supply = dir.path().join("power_supply/battery");
        fs::create_dir_all(&supply).unwrap();
        for (capacity, expected) in [
            ("0", Some(0)),
            ("100", Some(100)),
            ("101", None),
            ("?", None),
        ] {
            fs::write(supply.join("capacity"), capacity).unwrap();
            assert_eq!(battery(dir.path()), expected.map(Battery::Percent));
        }
        fs::write(supply.join("capacity_level"), "Low").unwrap();
        assert_eq!(battery(dir.path()), Some(Battery::Low));
        fs::write(supply.join("present"), "0").unwrap();
        assert_eq!(battery(dir.path()), None);
    }
}
