//! Every parser gets damaged versions of what it expects. None may panic or run for long: what
//! they read comes from the network, from other programs and from people.
use smooth_core::date::Date;
use smooth_core::*;

/// Small and repeatable (xorshift).
struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

fn damage(seed: &str, d: &mut Dice) -> String {
    const BITS: &[&str] = &["€", "ż", "😀", "\u{0}", "\u{301}", "-", "9999999999999999999", "\"", ":", ";", "=", ",", "\n", "", " ", "0", "{", "[", "(", "^", "e", "."];
    let mut c: Vec<char> = seed.chars().collect();
    for _ in 0..1 + d.roll(4) {
        let at = d.roll(c.len() + 1);
        match d.roll(4) {
            0 => c.truncate(at),
            1 if at < c.len() => drop(c.remove(at)),
            2 if at < c.len() => {
                let to = (at + d.roll(12)).min(c.len());
                let piece: Vec<char> = c[at..to].to_vec();
                c.splice(at..at, piece);
            }
            _ => drop(c.splice(at..at, BITS[d.roll(BITS.len())].chars())),
        }
    }
    c.into_iter().collect()
}

fn feed(seeds: &[&str], mut f: impl FnMut(&str)) {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15);
    for s in seeds {
        f(s);
        for _ in 0..4000 {
            f(&damage(s, &mut d));
        }
    }
}

#[test]
fn calendars() {
    let (from, to) = (Date::new(2026, 12, 1), Date::new(2027, 2, 1));
    feed(
        &[
            "BEGIN:VEVENT\nUID:a\nSUMMARY:Stand\\, up\nDTSTART;TZID=Europe/Warsaw:20261130T093000\nDTEND:20261130T100000Z\nRRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,-1FR;UNTIL=20270101\nEXDATE:20261225T093000\nEND:VEVENT",
            "BEGIN:VEVENT\nSUMMARY:x\nDTSTART;VALUE=DATE:19900315\nDURATION:P1DT2H\nRRULE:FREQ=MONTHLY;COUNT=400;BYDAY=2TU\nRECURRENCE-ID:20261223T093000\nEND:VEVENT",
            "BEGIN:VEVENT\nDTSTART:20260101\nRRULE:FREQ=DAILY\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20240229\nRRULE:FREQ=YEARLY\nEND:VEVENT",
            "BEGIN:VCALENDAR\nBEGIN:VTIMEZONE\nTZID:A\nBEGIN:STANDARD\nDTSTART:16010101T020000\nTZOFFSETFROM:-0400\nTZOFFSETTO:-0500\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\nEND:STANDARD\nBEGIN:DAYLIGHT\nDTSTART:19700308T020000\nTZOFFSETFROM:-0500\nTZOFFSETTO:-0400\nRDATE:20260308T020000\nEND:DAYLIGHT\nEND:VTIMEZONE\nBEGIN:VEVENT\nDTSTART;TZID=\"A\":20261130T093000\nRRULE:FREQ=WEEKLY;UNTIL=20270101T000000Z\nEND:VEVENT",
        ],
        |t| drop(ics::events(t, from, to, &|x| x + 3600)),
    );
}

#[test]
fn network_answers() {
    feed(&[r#"{"results":[{"name":"London","latitude":51.5,"longitude":-0.1,"country":"UK","admin1":"England"}]}"#], |t| drop(feeds::towns(t, "London")));
    feed(
        &[
            r#"{"current":{"time":"2026-12-24T11:15","temperature_2m":1.5,"apparent_temperature":-2,"relative_humidity_2m":80,"wind_speed_10m":12,"weather_code":3,"is_day":1},"hourly":{"time":["2026-12-24T00:00"],"temperature_2m":[1],"weather_code":[61],"precipitation_probability":[40]},"daily":{"time":["2026-12-24"],"temperature_2m_min":[0],"temperature_2m_max":[4],"weather_code":[0],"sunrise":["2026-12-24T07:40"],"sunset":["2026-12-24T15:29"]}}"#,
        ],
        |t| assert!(feeds::weather(t).is_none_or(|w| w.hours(0).len() <= 7 && w.sun().is_none_or(|s| s.1 < 1440))),
    );
    feed(&[r#"{"current":{"european_aqi":44,"us_aqi":63}}"#], |t| assert!(feeds::air(t).is_none_or(|v| v.iter().all(|v| v.is_finite()))));
    feed(&[r#"<td data-date="2026-12-24" id="c-1" data-level="2"></td><tool-tip for="c-1">13 contributions on December 24th.</tool-tip>"#], |t| drop(feeds::contributions(t)));
    feed(&["\"libraryfolders\"\n{\n \"0\"\n {\n  \"path\"\t\t\"C:\\\\Games\"\n }\n}"], |t| assert!(feeds::vdf(t, "path").len() < 100));
}

#[test]
fn releases() {
    feed(
        &[
            r##"{"tag_name":"v0.3.0","html_url":"https://github.com/fursonek/smooth/releases/tag/v0.3.0","body":"Hi\n## New\n- **a** [b](c) `d`\n  e","assets":[{"name":"smooth.exe","size":3000000,"digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","url":"https://api.github.com/repos/fursonek/smooth/releases/assets/1","browser_download_url":"https://github.com/fursonek/smooth/releases/download/v0.3.0/smooth.exe"}]}"##,
        ],
        |t| drop(release::read(t)),
    );
}

#[test]
fn copilot_sessions() {
    feed(
        &[
            r#"{"type":"assistant.message","data":{"content":"x","toolRequests":[{"name":"view"}]},"id":"a","agentId":"b"}"#,
            r#"{"type":"tool.execution_start","data":{"toolCallId":"q","toolName":"ask_user"},"id":"c"}"#,
        ],
        |t| {
            let mut s = copilot::Session::new(true);
            t.lines().for_each(|l| s.read(l));
            let _ = (s.phase(true), s.phase(false));
        },
    );
    feed(&["name: |-\n  Dark theme\ncwd: C:\\notes\nrepository: 'me/notes'", "name: \"a\\n\"\ncwd: '"], |t| drop(copilot::about(t)));
}

#[test]
fn plan_limits() {
    let look = |p: usage::Plan| {
        for w in &p.windows {
            let _ = (w.current(1_782_290_000), w.runs_out(1_782_290_000), w.gone(1_782_290_000));
        }
        let _ = p.main(Default::default(), 1_782_290_000);
        let money = p.balance.into_iter().chain(p.windows.iter().filter_map(|w| w.money(0.3)));
        money.for_each(|m| assert!(m.text().len() < 60));
    };
    feed(&[r#"{"rate_limits":{"five_hour":{"used_percentage":58.2,"resets_at":1782300000},"seven_day":{"used_percentage":34,"resets_at":1782900000}},"model":{"display_name":"x"}}"#], |t| {
        usage::claude(t, 1_782_290_000).into_iter().for_each(look)
    });
    feed(&[r#"{"version":2,"samples":[{"t":1782280000000,"org":"x","u":{"fh":9,"sd":28}},{"t":1782289000000,"org":"x","u":{"fh":12,"sd":28}}]}"#], |t| {
        usage::claude_app(t, 1_782_290_000).into_iter().for_each(look)
    });
    feed(
        &[
            r#"{"displayName":"Work","driver":"cursor","instanceId":"cursor_work","enabled":true,"usageLimits":{"checkedAt":"2026-12-24T21:05:33.309Z","windows":[{"label":"Overall","usedPercent":66.6,"resetsAt":"2027-01-16T12:10:54.000Z","windowDurationMins":44640}],"resetCredits":{"availableCount":1}}}"#,
            r#"[{"name":"Budget","windows":[{"label":"Tokens","used":40,"of":200,"resets_at":"2027-02-01T00:00:00+02:00","minutes":43200,"currency":"USD"}],"balance":12.5,"currency":"EUR"}]"#,
            r#"{"is_available":true,"balance_infos":[{"currency":"CNY","total_balance":"110.00"}]}"#,
            r#"{"data":{"total_credits":100.5,"total_usage":25.75}}"#,
            r#"{"status":"SUCCESS","command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"window":"5h","remaining_fraction":0.76,"reset_time":"2026-12-26T17:53:51Z"}]}]}}}"#,
        ],
        |t| usage::own(t, "file", 0).into_iter().for_each(look),
    );
    feed(
        &[
            r#"{"usage_report":{"rate_limits":{"limits":[{"group":"session","percent":32,"resets_at":"2026-12-24T21:05:33+00:00","scope":null},{"group":"weekly","percent":7,"scope":{"model":{"display_name":"Opus"}}}]}}}"#,
            r#"{"usage_report":{"rate_limits":{"limits":[],"extra_usage":{"is_enabled":true,"monthly_limit":100000,"used_credits":25000,"utilization":25.0,"currency":"USD"}}}}"#,
        ],
        |t| {
            if let usage::Report::Limits(p) = usage::claude_report(t, 0) {
                look(p)
            }
        },
    );
    feed(
        &[
            r#"{"rateLimits":{"limitId":"codex","primary":{"usedPercent":19,"windowDurationMins":300,"resetsAt":1782300000},"individualLimit":{"unit":"usd","used":"12.5","limit":"50","resetsAt":1782300000}}}"#,
        ],
        |t| {
            if let Ok(usage::Report::Limits(p)) = serde_json::from_str(t).map(|v| usage::codex_report(&v, 0)) {
                look(p)
            }
        },
    );
    feed(
        &[
            r#"{"version":1,"series":{"local|claude|me|fableWeekly":{"windowMinutes":10080,"points":[[1782280000000,1,1782300000000]]},"local|antigravity|default|3p-5h":{"points":[[1782280000000,34.5,null]]}}}"#,
        ],
        |t| usage::orca(t).into_iter().for_each(look),
    );
    feed(&[r#"<toast><visual><image placement="appLogoOverride" hint-crop="circle" src="file:///C%3A/a%C4%85.png"/></visual></toast>"#], |t| drop(smooth_core::toast::face(t)));
    feed(&[r#"<toast><visual><text>a</text><text placement="attribution">www.a.example</text></visual></toast>"#], |t| drop((smooth_core::toast::lines(t, &[]), smooth_core::toast::source(t, &[]))));
    feed(&[r#"<toast activationType="protocol" launch="ms-settings:a&amp;b"><visual/></toast>"#], |t| drop(smooth_core::toast::click(t)));
    feed(&[r#"<Application Id="App"><a:ToastNotificationActivation ToastActivatorCLSID="849d5497-0c74-4be8-a4e0-6f1b2a4f2c11"/></Application>"#], |t| drop(smooth_core::toast::listener(t, "App")));
    feed(
        &[
            r#"{"timestamp":"2026-12-24T10:00:00Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":81.0,"window_minutes":300,"resets_at":1782300000},"secondary":{"used_percent":61.0,"window_minutes":10080,"resets_in_seconds":4000},"plan_type":"plus"}}}"#,
        ],
        |t| drop(usage::codex(t, 0)),
    );
}

#[test]
fn typed_text() {
    let today = Date::new(2026, 12, 24);
    i18n::set_typed(&["ja", "ko", "vi", "es", "fr"].map(String::from));
    feed(
        &[
            "Dentist at 3 pm tomorrow",
            "Dentysta jutro o 15:30",
            "Obiad w czwartek 12.00",
            "1h 30m",
            "Dentist on Tuesday, the 5th of January 2027",
            "Trip 2027-05-05",
            "2028年1月5日に歯医者",
            "1월 5일 오후 3시",
            "Nha sĩ ngày 5 tháng 1 năm 2028",
            "5 de enero",
        ],
        |t| {
            let _ = (quickadd::parse(t, today, today), quickadd::duration(t));
        },
    );
    feed(&["tomorrow + 90 days", "24.12. - 2026-01-01", "friday - today"], |t| {
        let _ = quickadd::sum(t, today);
    });
    feed(&["2*(3+4)^2/sqrt(2)", "15% of 80", "-2^-3^2", "1,234.5+1,00,000"], |t| {
        drop((calc::eval(t, false, false).map(|v| calc::show(v, false)), calc::eval(t, true, true).map(|v| calc::show(v, true))))
    });
    feed(&["Your code is 482 913", "Kod: 4829-13, ważny 5 minut", "G-482913 is your verification code"], |t| drop(codes::find(t)));
    feed(&["yt lo fi", "github.com/x?a=b", "wiki Łódź"], |t| {
        let _ = (search::score(t, "Visual Studio Code"), search::score("code", t), search::shortcut(t), search::as_url(t), search::encode(t));
    });
    let text = toml_of(&config::Config::default());
    let default = config::Config::default();
    assert_config_invariants(&default, true);
    feed(&[&text], |t| {
        let c = config::Config::parse(t);
        assert_config_invariants(&c, c != default);
        if let Some(changed) = config::Config::changed(t) {
            assert_eq!(changed, c);
        }
        if let Some(given) = config::Config::given(t) {
            assert_eq!(given, c);
        }
    });
}

fn assert_config_invariants(c: &config::Config, round_trip: bool) {
    use config::{Bar, Calendar, General, Island};
    use std::collections::HashSet;

    assert!(c.general.language == i18n::AUTO || i18n::find(&c.general.language).is_some());
    assert!(Calendar::MAIN.contains(&c.general.calendar));
    assert!(c.general.size.is_finite() && (General::SIZE_MIN..=General::SIZE_MAX).contains(&c.general.size));

    let all_islands: Vec<Island> = c.bar.islands().collect();
    let unique_islands: HashSet<Island> = all_islands.iter().copied().collect();
    assert_eq!(all_islands.len(), unique_islands.len());
    for fixed in [Island::Pill, Island::Status, Island::Apps] {
        assert!(unique_islands.contains(&fixed));
    }

    for s in c.bar.screens.values() {
        assert_ne!(*s, config::OnScreen::default());
        assert!(!s.without.contains(&Island::Pill));
        let unique: HashSet<Island> = s.without.iter().copied().collect();
        assert_eq!(unique.len(), s.without.len());
    }

    let unique_tiles: HashSet<config::Tile> = c.quick.tiles.iter().copied().collect();
    assert_eq!(unique_tiles.len(), c.quick.tiles.len());

    for (i, sym) in c.status.hidden.iter().enumerate() {
        assert!(!c.status.hidden[i + 1..].contains(sym));
    }

    for list in [&c.bar.tray_pins, &c.bar.tray_order, &c.bar.tray_hidden] {
        let unique: HashSet<&str> = list.iter().map(String::as_str).collect();
        assert_eq!(unique.len(), list.len());
    }
    assert!(c.bar.tray_hidden.iter().all(|k| !c.bar.tray_pins.contains(k)));

    assert!(c.bar.distance.is_finite() && (0.0..=Bar::DISTANCE_MAX).contains(&c.bar.distance));
    assert!(c.bar.growth.is_finite() && (Bar::GROWTH_MIN..=Bar::GROWTH_MAX).contains(&c.bar.growth));
    assert!(c.bar.icon_size.is_finite() && (Bar::ICON_SIZE_MIN..=Bar::ICON_SIZE_MAX).contains(&c.bar.icon_size));
    assert!(c.bar.recent <= Bar::RECENT_MAX);

    assert!(c.look.tint.is_finite() && (0.3..=0.95).contains(&c.look.tint));
    assert!(c.look.shadows.is_finite() && (0.0..=100.0).contains(&c.look.shadows));
    assert!(c.look.corners.is_finite() && (0.0..=100.0).contains(&c.look.corners));
    assert!(matches!(c.look.accent.as_str(), "" | "windows") || color::Color::parse(&c.look.accent).is_some());

    if let Some(town) = &c.weather.town {
        assert!(town.lat.is_finite() && (-90.0..=90.0).contains(&town.lat));
        assert!(town.lon.is_finite() && (-180.0..=180.0).contains(&town.lon));
    }

    assert!((2..=60).contains(&c.alerts.seconds));
    assert!((1..=240).contains(&c.home.focus_minutes));
    assert!((0..=60).contains(&c.home.break_minutes));
    assert!((0..=1440).contains(&c.home.remind_minutes));
    assert!(c.home.timers.iter().all(|m| (1..=180).contains(m)));
    assert!((10..=1000).contains(&c.feeds.remember));

    if round_trip {
        let serialized = c.text().unwrap();
        assert_eq!(config::Config::parse(&serialized), *c);
        assert_eq!(config::Config::changed(&serialized), Some(c.clone()));
    }
}

#[test]
fn config_hot_reload_and_repair_properties() {
    let default = config::Config::default();
    let seeds = [
        "\u{feff}[bar]\nedge = \"top\"\ndistance = nan\ngrowth = inf\nicon_size = -5.0\n[bar.screens.tv]\noff = true\nhide = \"later\"\nwithout = [\"disk\", \"disk\", \"pill\", \"future\"]\n[weather.town]\nname = \"Rome\"\nregion = \"IT\"\nlat = nan\nlon = 12.5\n[status]\nhidden = [\"sound\", \"sound\", \"clock\"]\n",
        "[general]\nsize = 999.9\ncalendar = \"chinese\"\nlanguage = \"xx\"\n[look]\ntint = -inf\nshadows = nan\ncorners = 150.0\naccent = \"#gggggg\"\n[home]\nfocus_minutes = -5\nbreak_minutes = 999\nremind_minutes = -1\ntimers = [0, 999]\n[alerts]\nseconds = 0\n[feeds]\nremember = 1\n",
        "[bar]\norder = [\"cpu\", \"cpu\", \"unknown\"]\nleft = [\"disk\", \"disk\"]\nright = [\"status\", \"show-desktop\"]\ntray_pins = [\"app:a:999999\", \"app:a:888888\"]\ntray_hidden = [\"app:a:777777\", \"app:b:1\"]\n[quick]\ntiles = [\"sound\", \"sound\", \"bad\"]\n",
        "# comment only\n",
        "[unknown]\nfoo = 1\n",
    ];
    let mut d = Dice(0x517C_C1B7_2722_0A95);
    for s in seeds {
        for i in 0..800 {
            let input = if i == 0 { s.to_string() } else { damage(s, &mut d) };
            let c = config::Config::parse(&input);
            assert_config_invariants(&c, c != default);
            if let Some(changed) = config::Config::changed(&input) {
                assert_eq!(changed, c);
            }
            if let Some(given) = config::Config::given(&input) {
                assert_eq!(given, c);
            }
        }
    }
}

fn toml_of(c: &config::Config) -> String {
    let p = std::env::temp_dir().join(format!("smooth-garbage-{}.toml", std::process::id()));
    c.save(&p).unwrap();
    let t = std::fs::read_to_string(&p).unwrap();
    let _ = std::fs::remove_file(p);
    t
}

#[test]
fn text_fields() {
    use edit::{Move, TextBox};
    let mut d = Dice(7);
    let mut t = TextBox::new("zażółć 😀 gęślą\u{301} jaźń");
    for _ in 0..20_000 {
        let m = [Move::Left, Move::Right, Move::WordLeft, Move::WordRight, Move::Start, Move::End][d.roll(6)];
        match d.roll(6) {
            0 => t.insert(["a", "", "😀\u{301}", "x y\nz", "ż"][d.roll(5)]),
            1 => t.delete(m),
            2 => t.place(d.roll(60), d.roll(2) == 0),
            3 => t.select_all(),
            _ => t.go(m, d.roll(2) == 0),
        }
        let (a, b) = t.selection();
        assert!(a <= b && b <= t.len());
        let _ = (t.selected(), t.before(b));
    }
}
