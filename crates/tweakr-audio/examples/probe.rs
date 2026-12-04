//! Manual check on a real Windows machine:
//! reads the audio state, then toggles the microphones twice and checks
//! they are back where they started. Run: `tweakr-audio/examples/probe.exe`.

fn main() -> anyhow::Result<()> {
    let snap = tweakr_audio::snapshot()?;
    println!("{}", serde_json::to_string_pretty(&snap)?);

    let before = tweakr_audio::mics_muted()?;
    println!("mics muted before: {before:?}");
    if before.is_some() {
        let a = tweakr_audio::toggle_mics()?;
        let mid = tweakr_audio::mics_muted()?;
        let b = tweakr_audio::toggle_mics()?;
        let after = tweakr_audio::mics_muted()?;
        println!("toggle 1 -> {a:?} (read {mid:?}), toggle 2 -> {b:?} (read {after:?})");
        assert_eq!(a, mid, "first toggle state mismatch");
        // live -> muted -> live; muted -> live -> muted (mixed states end live)
        if before == Some(false) {
            assert_eq!(after, Some(false), "microphones not restored");
        }
    }

    if let Some(out) = &snap.output {
        tweakr_audio::set_output(Some(out.volume), None)?;
        let again = tweakr_audio::snapshot()?.output.unwrap();
        assert_eq!(again.volume, out.volume, "output volume changed");
        println!("output volume set/read ok: {}", again.volume);
    }
    if let Some(app) = snap.apps.first() {
        tweakr_audio::set_app(&app.id, Some(app.volume), None)?;
        println!("app volume set ok: {} {}", app.id, app.volume);
    }
    println!("OK");
    Ok(())
}
