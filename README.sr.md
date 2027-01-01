# <img src="ui/padlink.svg" width="36" alt=""> PadLink

[English](README.md) · **Srpski (latinica)**

Upari Xbox kontrolere i dodatke na Linuxu, pa iz sistemske trake prati vezu i stanje baterije svakog uređaja. PadLink koristi [drajver xone](https://github.com/dlundqvist/xone) i Microsoft Xbox Wireless Adapter.

**PadLink je nezavisan, nezvaničan projekat.** Nije povezan sa kompanijom Microsoft Corporation, koja ga ne sponzoriše niti ga je zvanično odobrila.

<p align="center">
  <a href="docs/images/devices-sr-Latn.png"><img src="docs/images/devices-sr-Latn.png" width="49%" alt="PadLink prikazuje kontroler, slušalice sa slabom baterijom i mini tastaturu"></a>
  <a href="docs/images/settings-sr-Latn.png"><img src="docs/images/settings-sr-Latn.png" width="49%" alt="Podešavanje jezika, provera drajvera i uputstvo za uparivanje"></a>
</p>

*Slike prikazuju dve simulirane konfiguracije. Klikni na sliku za uvećan prikaz.*

## Mogućnosti

- Pokreni ili prekini uparivanje iz prozora aplikacije ili iz sistemske trake. Za uparivanje možeš da koristiš i fizičko dugme na adapteru.
- Prati više uređaja na jednom adapteru. Za svaki uređaj vidiš naziv i, kada je podatak dostupan, procenat ili opisni nivo baterije koji prijavljuje drajver.
- Primaj obaveštenja o povezivanju i prekidu veze ili ih isključi i pregledaj poslednjih 60 događaja u aplikaciji.
- Proveri zaglavlja kernela, modul `xone_dongle` i datoteku firmvera za svoj adapter.

| Uređaj | Povezivanje |
| --- | --- |
| Xbox One, Xbox Series X/S i drugi kompatibilni kontroleri | Upari preko veze Xbox Wireless. |
| Bežične slušalice | Upari direktno ako model podržava Xbox Wireless i drajver xone ga prepoznaje. |
| Žične slušalice i Xbox Chatpad | Priključi dodatak na povezani kontroler. |
| Podržane gitare i bubnjevi za Rock Band 4 | Upari kompatibilnu gitaru Mad Catz Stratocaster ili PDP Jaguar, odnosno bubnjeve Mad Catz. |

PadLink prati uređaje povezane preko **Xbox Wireless Adaptera**. Bluetooth uređaji, USB kontroleri priključeni direktno na računar i prijemnici za Xbox 360 nisu obuhvaćeni. Za konkretan model pogledaj [spisak uređaja koje podržava xone](https://github.com/dlundqvist/xone#supported-devices).

Prepoznavanje kontrolera provereno je na CachyOS-u uz xone 0.6.2 i adapter `045e:02e6`. Ostali tipovi dodataka testirani su pomoću simuliranih Linux uređaja. Kada se slušalice pojave na listi, drajver ih je prepoznao. Zvuk i mikrofon izaberi i isprobaj u sistemskim podešavanjima zvuka.

## Instalacija

Za izradu su potrebni aktuelna stabilna verzija Rust-a sa Cargo alatom, Git, C kompajler i prateći alati, pkg-config i razvojne datoteke za Fontconfig. Za bežičnu vezu instaliraj xone, firmver adaptera i zaglavlja za aktivni kernel. PadLink je napisan u Rust-u i Slint-u i pokreće se kao običan korisnik.

### Izrada i pokretanje

```sh
git clone https://github.com/Kosava/PadLink.git
cd PadLink
cargo build --release --locked
./target/release/padlink
```

### Dodavanje u meni aplikacija

Posle izrade izaberi jedan način instalacije.

| Način | Komanda iz glavnog direktorijuma projekta |
| --- | --- |
| Instalacija za trenutnog korisnika uz proveru zavisnosti drajvera na CachyOS-u | `./install-local.sh` |
| Instalacija za trenutnog korisnika ako već imaš podešen drajver | `./install-local.sh --app-only` |
| Sistemski paket za CachyOS ili kompatibilne Arch instalacije | `(cd arch && makepkg -si)` |

Lokalna skripta kopira program u `~/.local/bin/padlink` i postavlja prečicu i ikonicu. Pokreni je bez `sudo`. Administratorsku dozvolu traži samo za instalaciju paketa koji nedostaju preko pacmana. Poruke instalacione skripte su na srpskom.

[Lokalni PKGBUILD](arch/PKGBUILD) koristi izvorni kod iz projekta i bira zaglavlja za kernel aktivan na računaru na kom se paket pravi. Za oba načina instalacije koja koriste pacman, podešeni repozitorijumi moraju da sadrže `xone-dkms`, `xone-dongle-firmware` i odgovarajuća zaglavlja kernela. Na drugim distribucijama prati [uputstvo za instalaciju drajvera xone](https://github.com/dlundqvist/xone#installation) i koristi `--app-only`.

## Prvo uparivanje

1. Priključi adapter. Za srpski izaberi **Settings → Language → Srpski (latinica)**. U odeljku **Podešavanje** proveri drajver i firmver. Ako nedostaju paketi, pregledaj komandu pre nego što izabereš **Instaliraj u terminalu**.
2. Kada DKMS završi, izvadi adapter i ponovo ga priključi. Ako je kernel upravo ažuriran, prvo ponovo pokreni računar sa novim kernelom.
3. Kada na pregledu vidiš **xone · Aktivan**, izaberi **Upari uređaj**. Ako se pojavi sistemski dijalog, potvrdi zahtev za uparivanje. Možeš i da pritisneš dugme na adapteru dok lampica ne zatreperi.
4. Uključi bežični uređaj i drži njegovo dugme za uparivanje dok lampica ne počne brzo da treperi. Sačekaj da se uređaj pojavi na listi.
5. Za sledeći uređaj izaberi **Upari još jedan uređaj**. Prethodno upareni kontroler se obično ponovo poveže čim ga uključiš.

## Svakodnevna upotreba

| Komanda | Šta radi |
| --- | --- |
| `padlink` | Otvara pregled ili prikazuje postojeći prozor. |
| `padlink --tray` | Pokreće program u sistemskoj traci. Ako okruženje ne podržava StatusNotifier, otvara prozor. |
| `padlink --status` | Ispisuje dijagnostiku bez otvaranja prozora. |
| `padlink --license` | Ispisuje ceo tekst licence GNU GPL verzije 3. |
| `padlink --notices` | Ispisuje obaveštenja i licence drugih autora. |

Ako `~/.local/bin` nije u promenljivoj `PATH`, koristi `~/.local/bin/padlink` ili pokreni PadLink iz menija aplikacija.

Ikonica je siva bez adaptera, narandžasta kada nema povezanih uređaja, plava tokom uparivanja i zelena kada postoji veza. Kada je ikonica dostupna, praćenje se nastavlja i posle zatvaranja prozora. Opcija **Izađi** gasi PadLink i ostavlja bežičnu vezu aktivnom.

U meniju **Podešavanje → Jezik** odmah menjaš jezik prozora, istorije događaja i menija u sistemskoj traci. Podrazumevani jezik je engleski. Dostupni su i nemački, francuski, portugalski, španski, poljski, češki, mađarski i srpski (latinica). Izbor se čuva u `$XDG_CONFIG_HOME/padlink/language`, odnosno u `~/.config/padlink/language` ako XDG putanja nije postavljena.

## Rešavanje problema

| Problem | Šta da proveriš |
| --- | --- |
| Nema adaptera | Proveri USB vezu. PadLink prepoznaje Microsoft oznaku proizvođača `045e` i modele `02e6`, `02fe`, `02f9` i `091e`. |
| Drajver nije aktivan | Proveri DKMS i zapis kernela komandama ispod. Posle instalacije ponovo priključi adapter. Ako ga i dalje koristi `mt76x2u`, ponovo pokreni računar. |
| Firmver je pronađen, ali uparivanje ne uspeva | Provera potvrđuje samo da datoteka postoji. U zapisu kernela potraži greške pri učitavanju firmvera. |
| Dugme za uparivanje nije dostupno ili je pristup odbijen | Koristi fizičko dugme na adapteru. Za softversko uparivanje drajver mora da izloži atribut `pairing`, a može biti potreban i `pkexec`. |
| Obaveštenja ne stižu | Proveri D-Bus sesiju i servis za obaveštenja radnog okruženja. |

```sh
padlink --status
dkms status
modinfo xone_dongle
journalctl -k -b | grep -i xone
```

Ako [prijavljuješ problem](https://github.com/Kosava/PadLink/issues), navedi distribuciju, kernel, oznaku adaptera, model uređaja i korake kojima se problem može ponoviti. Pre objavljivanja proveri da li dijagnostički ispis sadrži privatne podatke.

## Razvoj i provera

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
dbus-run-session -- cargo test --locked -- --include-ignored
python3 tools/notices.py --check
```

Testovi koriste privremeno sysfs stablo, izolovanu D-Bus sesiju i Slint softversko iscrtavanje. Proveravaju detekciju uređaja, stanje uparivanja, podatke o bateriji, dnevnik događaja, promenu jezika i rad jedne instance programa. Za snimke prozora na svih devet jezika postavi `PADLINK_SNAPSHOTS` na postojeći direktorijum pre pokretanja testova.

Provera licenci koristi Python 3 i lokalni Cargo keš za `x86_64-unknown-linux-gnu`. Posle izmene zavisnosti pokreni `cargo fetch --locked --target x86_64-unknown-linux-gnu`, obnovi obaveštenja komandom `python3 tools/notices.py` i pregledaj izmene pre izrade programa.

## Licenca i žigovi

Autorska prava © 2027 pripadaju autorima projekta PadLink. Program možeš da menjaš i deliš pod uslovima [GNU opšte javne licence, isključivo verzije 3](LICENSE) (`GPL-3.0-only`). Program se pruža bez garancije u meri u kojoj zakon to dozvoljava.

PadLink koristi [Slint pod licencom GPLv3](https://slint.dev/pricing). [Obaveštenja i licence drugih autora](THIRD-PARTY-NOTICES.txt) obuhvataju Rust biblioteke za Linux x86-64, uključujući alate za izradu i testiranje. Oba dokumenta su dostupna bez interneta u odeljku [O programu](docs/images/about-sr-Latn.png). Drajver xone i firmver adaptera instaliraju se zasebno, pod sopstvenim uslovima. PadLink ih ne sadrži.

Ako nudiš gotov program za preuzimanje, obezbedi pristup kompletnom izvornom kodu te verzije, uključujući potreban kod zavisnosti i skripte za izradu i instalaciju. Pogledaj [odeljak 6 licence GPL](LICENSE#L245).

Microsoft i Xbox su žigovi grupe kompanija Microsoft. Nazivi proizvoda služe za označavanje kompatibilnog hardvera. Ostali žigovi pripadaju svojim vlasnicima.
