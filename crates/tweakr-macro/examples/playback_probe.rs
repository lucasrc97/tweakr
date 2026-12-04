//! Manual check on a real Windows machine: plays macros into a text box
//! owned by this program and verifies what was typed.

fn main() {
    #[cfg(windows)]
    win::main();
}

#[cfg(windows)]
mod win {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use tweakr_core::{Macro, MacroStep, StepKind};
    use tweakr_macro::Player;
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    fn text(id: &str, t: &str) -> MacroStep {
        let mut s = MacroStep::new(id, StepKind::Text, 20);
        s.text = Some(t.into());
        s
    }
    fn key(id: &str, k: &[&str]) -> MacroStep {
        let mut s = MacroStep::new(id, StepKind::Key, 20);
        s.keys = Some(k.iter().map(|x| x.to_string()).collect());
        s
    }
    fn mac(steps: Vec<MacroStep>, repeat: u32) -> Macro {
        Macro {
            id: "probe".into(),
            name: "probe".into(),
            hotkey: String::new(),
            repeat,
            speed: 1.0,
            enabled: true,
            steps,
        }
    }

    fn pump_until(rx: &mpsc::Receiver<()>, timeout: Duration) -> bool {
        let end = Instant::now() + timeout;
        let mut msg = MSG::default();
        while Instant::now() < end {
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            if rx.try_recv().is_ok() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    fn read(hwnd: windows::Win32::Foundation::HWND) -> String {
        let mut buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
        String::from_utf16_lossy(&buf[..n as usize])
    }

    fn run(player: &Player, edit: windows::Win32::Foundation::HWND, m: Macro) -> String {
        unsafe {
            let _ = SetForegroundWindow(GetParent(edit).unwrap());
            let _ = SetFocus(Some(edit));
        }
        let (tx, rx) = mpsc::channel();
        player.play(&m, 150, move |_| tx.send(()).unwrap()).unwrap();
        assert!(pump_until(&rx, Duration::from_secs(10)), "macro did not finish");
        let (_, flush) = mpsc::channel::<()>();
        pump_until(&flush, Duration::from_millis(150));
        read(edit)
    }

    pub fn main() {
        unsafe {
            let top = CreateWindowExW(
                WS_EX_TOPMOST,
                w!("STATIC"),
                w!("Tweakr playback probe"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                200,
                200,
                520,
                120,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let edit = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WINDOW_STYLE(0x80), // ES_AUTOHSCROLL
                10,
                10,
                480,
                28,
                Some(top),
                None,
                None,
                None,
            )
            .unwrap();
            let player = Player::new();

            let got = run(
                &player,
                edit,
                mac(vec![text("1", "Olá ação ç 😀"), key("2", &["Home"]), text("3", ">")], 1),
            );
            println!("text + keys: {got:?}");
            assert_eq!(got, ">Olá ação ç 😀");

            let got = run(
                &player,
                edit,
                mac(
                    vec![key("1", &["Home"]), key("2", &["Shift", "End"]), text("3", "novo")],
                    1,
                ),
            );
            println!("select + replace: {got:?}");
            assert_eq!(got, "novo");

            let got = run(&player, edit, mac(vec![key("1", &["End"]), text("2", "x")], 3));
            println!("repeat 3: {got:?}");
            assert_eq!(got, "novoxxx");

            // endless macro, stopped from outside
            let (tx, rx) = mpsc::channel();
            let mut w = MacroStep::new("1", StepKind::Wait, 50);
            w.text = None;
            player.play(&mac(vec![w], 0), 0, move |_| tx.send(()).unwrap()).unwrap();
            assert!(
                player.play(&mac(vec![], 1), 0, |_| {}).is_err(),
                "second macro must be refused"
            );
            std::thread::sleep(Duration::from_millis(200));
            assert_eq!(player.playing().as_deref(), Some("probe"));
            player.stop();
            assert!(pump_until(&rx, Duration::from_secs(2)), "stop did not end the macro");
            assert_eq!(player.playing(), None);
            println!("endless + stop: ok");

            // recorder starts and stops cleanly
            let rec = tweakr_macro::Recorder::start("t".into(), |_| {}).unwrap();
            std::thread::sleep(Duration::from_millis(100));
            println!("recorder: {} steps after idle start/stop", rec.stop().len());

            let _ = DestroyWindow(top);
            println!("OK");
        }
    }
}
