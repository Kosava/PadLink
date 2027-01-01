# <img src="ui/padlink.svg" width="36" alt=""> PadLink

**English** · [Srpski (latinica)](README.sr.md)

Pair Xbox controllers and accessories on Linux, then check their battery levels and connection status from the system tray. PadLink uses the [xone driver](https://github.com/dlundqvist/xone) and a Microsoft Xbox Wireless Adapter.

**PadLink is an independent, unofficial project.** It is not affiliated with, endorsed by or sponsored by Microsoft Corporation.

<p align="center">
  <a href="docs/images/devices-en.png"><img src="docs/images/devices-en.png" width="49%" alt="PadLink showing a controller, a headset with low battery and a mini keyboard"></a>
  <a href="docs/images/settings-en.png"><img src="docs/images/settings-en.png" width="49%" alt="Settings with the language selector, driver checks and pairing instructions"></a>
</p>

*The screenshots show two simulated setups. Click either image to enlarge it.*

## What works

- Start and stop pairing from the window or tray menu. You can also use the adapter’s physical button.
- Monitor multiple devices on one adapter. Each row shows the name and, when available, a battery percentage or a level reported by the driver.
- Get connection and disconnection notifications, or turn them off and review the last 60 events in the app.
- Check kernel headers, the `xone_dongle` module and the firmware file for your adapter.

| Device | How to connect |
| --- | --- |
| Xbox One, Xbox Series X/S and other compatible gamepads | Pair over Xbox Wireless. |
| Xbox Wireless headsets | Pair directly if the model supports Xbox Wireless and xone recognizes it. |
| Wired headsets and Xbox Chatpad | Plug the accessory into a connected controller. |
| Supported Rock Band 4 guitars and drums | Pair a compatible Mad Catz Stratocaster, PDP Jaguar or Mad Catz drum kit. |

PadLink monitors devices attached to the **Xbox Wireless Adapter**. Bluetooth devices, USB gamepads plugged directly into the computer and Xbox 360 receivers are outside its scope. Check the [xone compatibility list](https://github.com/dlundqvist/xone#supported-devices) for model support.

Controller detection was verified on CachyOS with xone 0.6.2 and adapter `045e:02e6`. The other accessory types were tested with simulated Linux devices. A headset appearing in PadLink confirms driver detection. Select and test the speakers and microphone in your desktop’s sound settings.

## Install

Use a current stable Rust toolchain with Cargo, Git, a C toolchain, pkg-config and Fontconfig development files. For wireless connections, install xone, the adapter firmware and headers matching your running kernel. PadLink is written in Rust and Slint and runs as your regular desktop user.

### Build and run

```sh
git clone https://github.com/Kosava/PadLink.git
cd PadLink
cargo build --release --locked
./target/release/padlink
```

### Add PadLink to your application menu

After building, choose one installation method.

| Method | Command from the project root |
| --- | --- |
| Per-user installation on CachyOS, including a driver dependency check | `./install-local.sh` |
| Per-user installation with an existing driver setup | `./install-local.sh --app-only` |
| System-wide package on CachyOS or compatible Arch installations | `(cd arch && makepkg -si)` |

The local installer copies the binary to `~/.local/bin/padlink` and installs a desktop entry and icon. Run it without `sudo`. It requests elevation only for missing packages via pacman. The installer’s terminal messages are in Serbian.

The [local PKGBUILD](arch/PKGBUILD) builds from the checkout and selects headers for the kernel running on the build machine. Both pacman installation methods require `xone-dkms`, `xone-dongle-firmware` and the matching kernel headers in your configured repositories. On other distributions, follow the [xone installation guide](https://github.com/dlundqvist/xone#installation) and use `--app-only`.

## Pair a device

1. Plug in the adapter. Open **Settings** to check the driver and firmware. If packages are missing, review the command before selecting **Install in terminal**.
2. Once DKMS finishes, unplug and reconnect the adapter. If the kernel was just updated, reboot into the new kernel first.
3. When the overview shows **xone · Active**, select **Pair device**. If asked, authorize the pairing request through polkit. You can also press the button on the adapter until its light flashes.
4. Turn on the wireless device and hold its pairing button until the light flashes rapidly. Wait for the device to appear in the list.
5. To connect another device, select **Pair another device**. A previously paired controller usually reconnects when you turn it on.

## Everyday use

| Command | Result |
| --- | --- |
| `padlink` | Open the dashboard or bring the existing window forward. |
| `padlink --tray` | Start in the system tray. If the desktop lacks StatusNotifier support, open the window. |
| `padlink --status` | Print a diagnostic report without opening a window. |
| `padlink --license` | Print the full GNU GPL version 3. |
| `padlink --notices` | Print the third-party software notices. |

If `~/.local/bin` is outside your `PATH`, use `~/.local/bin/padlink` or launch PadLink from the application menu.

The tray icon is gray when the adapter is absent, orange when there is no connected device, blue while pairing and green when connected. With a tray icon available, closing the window keeps monitoring active. **Quit** stops PadLink and leaves the wireless connection intact.

**Settings → Language** switches the interface, event history and tray menu immediately. English is the default. German, French, Portuguese, Spanish, Polish, Czech, Hungarian and Serbian (Latin) are also available. The selection is saved in `$XDG_CONFIG_HOME/padlink/language`, falling back to `~/.config/padlink/language`.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| No adapter | Check the USB connection. PadLink recognizes Microsoft vendor ID `045e` with product IDs `02e6`, `02fe`, `02f9` and `091e`. |
| Driver inactive | Check DKMS and the kernel log below. Reconnect the adapter after installation. If `mt76x2u` still owns it, reboot. |
| Firmware detected but pairing fails | The file check only confirms that the file exists. Check the kernel log for firmware loading errors. |
| Pairing button unavailable or permission denied | Use the physical button on the adapter. Software pairing requires the driver's `pairing` attribute and may need `pkexec`. |
| Missing notifications | Check your desktop’s D-Bus session and notification service. |

```sh
padlink --status
dkms status
modinfo xone_dongle
journalctl -k -b | grep -i xone
```

If you [report an issue](https://github.com/Kosava/PadLink/issues), include your distribution, kernel, adapter ID, device model and steps to reproduce. Review diagnostic output for personal information before posting.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
dbus-run-session -- cargo test --locked -- --include-ignored
python3 tools/notices.py --check
```

The tests use a temporary sysfs tree, an isolated D-Bus session and Slint’s software renderer. They cover device detection, pairing state, battery reporting, the event log, language switching and single-instance behavior. To capture screenshots in all nine languages, set `PADLINK_SNAPSHOTS` to an existing directory before running the tests.

The Python 3 check uses Cargo’s local cache for `x86_64-unknown-linux-gnu`. After changing dependencies, run `cargo fetch --locked --target x86_64-unknown-linux-gnu`, regenerate the notices with `python3 tools/notices.py` and review the changes before building.

## License and trademarks

Copyright © 2027 PadLink contributors. You may modify and redistribute PadLink under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). PadLink comes without warranty to the extent permitted by law.

PadLink uses [Slint under its GPLv3 option](https://slint.dev/pricing). The [third-party notices](THIRD-PARTY-NOTICES.txt) cover the Rust dependencies for the Linux x86-64 build, including build and test tools. Both documents are available offline in [About](docs/images/about-en.png). The xone driver and adapter firmware are installed separately, under their own terms. Neither is included in PadLink.

If you distribute downloadable binaries, provide access to the complete corresponding source for that exact build, including required dependency sources and build and installation scripts. See [section 6 of the GPL](LICENSE#L245).

Microsoft and Xbox are trademarks of the Microsoft group of companies. Product names identify compatible hardware. All other trademarks belong to their respective owners.
