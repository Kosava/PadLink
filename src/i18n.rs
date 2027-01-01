use crate::{
    Labels,
    device::{Battery, Device, Kind, Message, PairError},
};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

// Each catalog must define every field. The compiler checks missing or duplicate keys.
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub wireless: &'static str,
    pub license: &'static str,
    pub notices: &'static str,
    pub source: &'static str,
    pub back: &'static str,
    pub rights: &'static str,
    pub independent: &'static str,
    pub notifications_on: &'static str,
    pub notifications_off: &'static str,
    pub settings: &'static str,
    pub overview: &'static str,
    pub pending: &'static str,
    pub pair_help: &'static str,
    pub setup_adapter: &'static str,
    pub stop_pairing: &'static str,
    pub pair: &'static str,
    pub pair_more: &'static str,
    pub devices: &'static str,
    pub empty: &'static str,
    pub activity: &'static str,
    pub language: &'static str,
    pub kernel: &'static str,
    pub headers: &'static str,
    pub module: &'static str,
    pub firmware: &'static str,
    pub available: &'static str,
    pub missing: &'static str,
    pub installation: &'static str,
    pub manual_install: &'static str,
    pub install: &'static str,
    pub confirm: &'static str,
    pub first_pairing: &'static str,
    pub step_one: &'static str,
    pub step_two: &'static str,
    pub step_three: &'static str,
    pub step_four: &'static str,
    pub tray_hint: &'static str,
    pub quit_hint: &'static str,
    pub quit: &'static str,
    pub no_adapter: &'static str,
    pub inactive: &'static str,
    pub pairing: &'static str,
    pub waiting: &'static str,
    pub pad_connected: &'static str,
    pub headset_connected: &'static str,
    pub connected: &'static str,
    pub disconnected: &'static str,
    pub plugged: &'static str,
    pub unplugged: &'static str,
    pub finished: &'static str,
    pub controller: &'static str,
    pub headset: &'static str,
    pub chatpad: &'static str,
    pub guitar: &'static str,
    pub drums: &'static str,
    pub battery: &'static str,
    pub critical: &'static str,
    pub low: &'static str,
    pub normal: &'static str,
    pub high: &'static str,
    pub full: &'static str,
    pub active: &'static str,
    pub installed: &'static str,
    pub plug_hint: &'static str,
    pub install_hint: &'static str,
    pub replug_hint: &'static str,
    pub driver_hint: &'static str,
    pub pair_hint: &'static str,
    pub connected_hint: &'static str,
    pub firmware_hint: &'static str,
    pub ready_hint: &'static str,
    pub open: &'static str,
    pub notifications: &'static str,
    pub no_bus: &'static str,
    pub terminal_open: &'static str,
    pub terminal_failed: &'static str,
    pub rejected: &'static str,
    pub no_pkexec: &'static str,
    pub denied: &'static str,
    pub changed: &'static str,
    pub save_failed: &'static str,
    pub tray: &'static str,
}

pub static LANGUAGES: [Language; 9] = [
    include!("i18n/en.rs"),
    include!("i18n/de.rs"),
    include!("i18n/fr.rs"),
    include!("i18n/pt.rs"),
    include!("i18n/es.rs"),
    include!("i18n/pl.rs"),
    include!("i18n/cs.rs"),
    include!("i18n/hu.rs"),
    include!("i18n/sr-Latn.rs"),
];

impl Language {
    pub fn labels(&self) -> Labels {
        Labels {
            about: self.about.into(),
            wireless: self.wireless.into(),
            license: self.license.into(),
            notices: self.notices.into(),
            source: self.source.into(),
            back: self.back.into(),
            rights: self.rights.into(),
            independent: self.independent.into(),
            notifications_on: self.notifications_on.into(),
            notifications_off: self.notifications_off.into(),
            settings: self.settings.into(),
            overview: self.overview.into(),
            pending: self.pending.into(),
            pair_help: self.pair_help.into(),
            setup_adapter: self.setup_adapter.into(),
            stop_pairing: self.stop_pairing.into(),
            pair: self.pair.into(),
            pair_more: self.pair_more.into(),
            devices: self.devices.into(),
            empty: self.empty.into(),
            activity: self.activity.into(),
            language: self.language.into(),
            kernel: self.kernel.into(),
            headers: self.headers.into(),
            module: self.module.into(),
            firmware: self.firmware.into(),
            available: self.available.into(),
            missing: self.missing.into(),
            installation: self.installation.into(),
            manual_install: self.manual_install.into(),
            install: self.install.into(),
            confirm: self.confirm.into(),
            first_pairing: self.first_pairing.into(),
            step_one: self.step_one.into(),
            step_two: self.step_two.into(),
            step_three: self.step_three.into(),
            step_four: self.step_four.into(),
            tray_hint: self.tray_hint.into(),
            quit_hint: self.quit_hint.into(),
            quit: self.quit.into(),
        }
    }

    pub fn kind(&self, kind: Kind) -> &'static str {
        match kind {
            Kind::Gamepad => self.controller,
            Kind::Headset => self.headset,
            Kind::Chatpad => self.chatpad,
            Kind::Guitar => self.guitar,
            Kind::Drums => self.drums,
        }
    }

    pub fn power(&self, battery: Option<Battery>) -> String {
        let value = match battery {
            Some(Battery::Percent(n)) => return format!("{} {n}%", self.battery),
            Some(Battery::Critical) => self.critical,
            Some(Battery::Low) => self.low,
            Some(Battery::Normal) => self.normal,
            Some(Battery::High) => self.high,
            Some(Battery::Full) => self.full,
            None => return String::new(),
        };
        format!("{} · {value}", self.battery)
    }

    pub fn device(&self, device: &Device) -> String {
        let kind = self.kind(device.kind);
        if device.name.is_empty() || device.name == kind {
            kind.into()
        } else {
            format!("{kind} · {}", device.name)
        }
    }

    pub fn message(&self, message: &Message) -> String {
        match message {
            Message::NoAdapter => self.no_adapter,
            Message::Inactive => self.inactive,
            Message::Waiting => self.waiting,
            Message::Pairing => self.pairing,
            Message::Connected(Kind::Gamepad) => self.pad_connected,
            Message::Connected(Kind::Headset) => self.headset_connected,
            Message::Connected(_) => self.connected,
            Message::Multiple(n) => return format!("{} · {n}", self.connected),
            Message::Plugged => self.plugged,
            Message::Unplugged => self.unplugged,
            Message::PairingFinished => self.finished,
            Message::Added(d) => return format!("{} · {}", self.connected, self.device(d)),
            Message::Removed(d) => return format!("{} · {}", self.disconnected, self.device(d)),
        }
        .into()
    }

    pub fn pair_error(&self, error: PairError) -> &'static str {
        match error {
            PairError::Rejected => self.rejected,
            PairError::NoPkexec => self.no_pkexec,
            PairError::Denied => self.denied,
            PairError::Changed => self.changed,
        }
    }
}

pub fn preference_path() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".config"))
        })
        .map(|p| p.join("padlink/language"))
}

pub fn load(path: Option<&Path>) -> usize {
    path.and_then(|p| fs::read_to_string(p).ok())
        .and_then(|code| {
            LANGUAGES
                .iter()
                .position(|language| language.code == code.trim())
        })
        .unwrap_or(0)
}

pub fn save(path: Option<&Path>, language: &Language) -> io::Result<()> {
    let path = path.ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    fs::write(path, language.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_english_and_each_choice_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("padlink/language");
        assert_eq!(LANGUAGES[load(None)].code, "en");
        assert_eq!(load(Some(&path)), 0);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "xx").unwrap();
        assert_eq!(load(Some(&path)), 0);
        for (index, language) in LANGUAGES.iter().enumerate() {
            save(Some(&path), language).unwrap();
            assert_eq!(load(Some(&path)), index);
            assert!(!language.power(Some(Battery::Normal)).contains('%'));
            assert!(language.power(Some(Battery::Percent(57))).ends_with("57%"));
            assert_eq!(language.power(None), "");
        }
        assert!(save(None, &LANGUAGES[0]).is_err());
    }
}
