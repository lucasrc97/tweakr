//! Windows implementation. Every public function initializes COM on the
//! calling thread (multithreaded apartment; repeated calls are harmless).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, MAX_PATH};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, DEVICE_STATE_ACTIVE, EDataFlow, IAudioSessionControl2,
    IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, eCapture, eConsole,
    eRender,
};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, STGM_READ,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{GUID, HSTRING, Interface, PWSTR};

use crate::{AppItem, AudioSnapshot, Device, group_toggle, simple_name};

fn com() {
    // S_FALSE / RPC_E_CHANGED_MODE just mean COM is already set up on this thread.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    com();
    Ok(unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? })
}

fn devices(e: &IMMDeviceEnumerator, flow: EDataFlow) -> Result<Vec<IMMDevice>> {
    unsafe {
        let col = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
        (0..col.GetCount()?).map(|i| Ok(col.Item(i)?)).collect()
    }
}

fn endpoint(d: &IMMDevice) -> Result<IAudioEndpointVolume> {
    Ok(unsafe { d.Activate(CLSCTX_ALL, None)? })
}

fn device_id(d: &IMMDevice) -> Result<String> {
    unsafe {
        let p = d.GetId()?;
        let s = p.to_string();
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(s?)
    }
}

fn device_name(d: &IMMDevice) -> String {
    unsafe {
        d.OpenPropertyStore(STGM_READ)
            .and_then(|s| s.GetValue(&PKEY_Device_FriendlyName))
            .map(|v| v.to_string())
            .unwrap_or_default()
    }
}

fn read_device(d: &IMMDevice) -> Result<Device> {
    let v = endpoint(d)?;
    unsafe {
        Ok(Device {
            id: device_id(d)?,
            name: device_name(d),
            volume: pct(v.GetMasterVolumeLevelScalar()?),
            muted: v.GetMute()?.as_bool(),
        })
    }
}

fn pct(scalar: f32) -> u8 {
    (scalar.clamp(0.0, 1.0) * 100.0).round() as u8
}

fn scalar(v: u8) -> f32 {
    f32::from(v.min(100)) / 100.0
}

const NO_CONTEXT: *const GUID = std::ptr::null();

// ---------- sessions ----------

struct Session {
    exe: String,
    vol: ISimpleAudioVolume,
}

fn sessions(e: &IMMDeviceEnumerator, flow: EDataFlow, only_active: bool) -> Result<Vec<Session>> {
    let mut out = Vec::new();
    for d in devices(e, flow)? {
        unsafe {
            let Ok(mgr) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let en = mgr.GetSessionEnumerator()?;
            for i in 0..en.GetCount()? {
                let Ok(ctl) = en.GetSession(i) else { continue };
                let state = ctl.GetState()?;
                if state == AudioSessionStateExpired || (only_active && state != AudioSessionStateActive) {
                    continue; // app already closed / not capturing now
                }
                let ctl2: IAudioSessionControl2 = ctl.cast()?;
                let pid = ctl2.GetProcessId().unwrap_or(0);
                if pid == 0 {
                    continue; // system sounds
                }
                let Some(path) = process_path(pid) else { continue };
                let exe = path.rsplit('\\').next().unwrap_or(&path).to_lowercase();
                remember_path(&exe, &path);
                out.push(Session { exe, vol: ctl.cast()? });
            }
        }
    }
    Ok(out)
}

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; MAX_PATH as usize * 2];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

// exe -> friendly name, so the version resource is read once per app.
fn names() -> &'static Mutex<HashMap<String, String>> {
    static N: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    N.get_or_init(Default::default)
}

fn remember_path(exe: &str, path: &str) {
    let mut n = names().lock().unwrap();
    if !n.contains_key(exe) {
        let name = file_description(path)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| simple_name(exe));
        n.insert(exe.to_string(), name);
    }
}

fn friendly(exe: &str) -> String {
    names()
        .lock()
        .unwrap()
        .get(exe)
        .cloned()
        .unwrap_or_else(|| simple_name(exe))
}

/// FileDescription from the executable's version resource.
fn file_description(path: &str) -> Option<String> {
    unsafe {
        let path = HSTRING::from(path);
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, buf.as_mut_ptr().cast()).ok()?;

        let mut p = std::ptr::null_mut();
        let mut n = 0u32;
        if !VerQueryValueW(
            buf.as_ptr().cast(),
            &HSTRING::from("\\VarFileInfo\\Translation"),
            &mut p,
            &mut n,
        )
        .as_bool()
            || n < 4
        {
            return None;
        }
        let t = p as *const u16;
        let key = format!("\\StringFileInfo\\{:04X}{:04X}\\FileDescription", *t, *t.add(1));
        if !VerQueryValueW(buf.as_ptr().cast(), &HSTRING::from(key), &mut p, &mut n).as_bool() || n <= 1 {
            return None;
        }
        let s = std::slice::from_raw_parts(p as *const u16, n as usize);
        let end = s.iter().position(|c| *c == 0).unwrap_or(s.len());
        Some(String::from_utf16_lossy(&s[..end]).trim().to_string())
    }
}

// ---------- public API ----------

pub fn snapshot() -> Result<AudioSnapshot> {
    let e = enumerator()?;
    let output = unsafe { e.GetDefaultAudioEndpoint(eRender, eConsole) }
        .ok()
        .and_then(|d| read_device(&d).ok());
    let mics = devices(&e, eCapture)?
        .iter()
        .filter_map(|d| read_device(d).ok())
        .collect();

    // one row per exe, in first-seen order
    let mut apps: Vec<AppItem> = Vec::new();
    for s in sessions(&e, eRender, false)? {
        let (muted, volume) = unsafe { (s.vol.GetMute()?.as_bool(), pct(s.vol.GetMasterVolume()?)) };
        match apps.iter_mut().find(|a| a.id == s.exe) {
            Some(a) => {
                a.muted &= muted;
                a.volume = a.volume.max(volume);
            }
            None => apps.push(AppItem {
                name: friendly(&s.exe),
                id: s.exe,
                volume,
                muted,
            }),
        }
    }

    let mut mic_apps: Vec<String> = Vec::new();
    for s in sessions(&e, eCapture, true)? {
        let n = friendly(&s.exe);
        if !mic_apps.contains(&n) {
            mic_apps.push(n);
        }
    }
    Ok(AudioSnapshot {
        output,
        apps,
        mics,
        mic_apps,
    })
}

pub fn set_output(volume: Option<u8>, mute: Option<bool>) -> Result<()> {
    let e = enumerator()?;
    let d = unsafe { e.GetDefaultAudioEndpoint(eRender, eConsole) }.context("no output device")?;
    set_endpoint(&endpoint(&d)?, volume, mute)
}

pub fn set_mic(id: &str, volume: Option<u8>, mute: Option<bool>) -> Result<()> {
    let e = enumerator()?;
    for d in devices(&e, eCapture)? {
        if device_id(&d)? == id {
            return set_endpoint(&endpoint(&d)?, volume, mute);
        }
    }
    anyhow::bail!("microphone not found")
}

pub fn set_app(exe: &str, volume: Option<u8>, mute: Option<bool>) -> Result<()> {
    let e = enumerator()?;
    for s in sessions(&e, eRender, false)?.iter().filter(|s| s.exe == exe) {
        unsafe {
            if let Some(v) = volume {
                s.vol.SetMasterVolume(scalar(v), NO_CONTEXT)?;
            }
            if let Some(m) = mute {
                s.vol.SetMute(m, NO_CONTEXT)?;
            }
        }
    }
    Ok(())
}

fn set_endpoint(v: &IAudioEndpointVolume, volume: Option<u8>, mute: Option<bool>) -> Result<()> {
    unsafe {
        if let Some(x) = volume {
            v.SetMasterVolumeLevelScalar(scalar(x), NO_CONTEXT)?;
        }
        if let Some(m) = mute {
            v.SetMute(m, NO_CONTEXT)?;
        }
    }
    Ok(())
}

/// Mutes all microphones if any is live, otherwise unmutes all.
/// Returns the new state, or None when there is no microphone.
pub fn toggle_mics() -> Result<Option<bool>> {
    let e = enumerator()?;
    let vols: Vec<_> = devices(&e, eCapture)?.iter().filter_map(|d| endpoint(d).ok()).collect();
    let states: Vec<bool> = vols
        .iter()
        .map(|v| unsafe { v.GetMute().map(|b| b.as_bool()).unwrap_or(false) })
        .collect();
    let Some(mute) = group_toggle(&states) else {
        return Ok(None);
    };
    for v in &vols {
        unsafe { v.SetMute(mute, NO_CONTEXT)? };
    }
    Ok(Some(mute))
}

/// Same rule for the sound of the apps accepted by `filter` (exe name).
pub fn toggle_apps(filter: impl Fn(&str) -> bool) -> Result<Option<bool>> {
    let e = enumerator()?;
    let list: Vec<_> = sessions(&e, eRender, false)?
        .into_iter()
        .filter(|s| filter(&s.exe))
        .collect();
    let states: Vec<bool> = list
        .iter()
        .map(|s| unsafe { s.vol.GetMute().map(|b| b.as_bool()).unwrap_or(false) })
        .collect();
    let Some(mute) = group_toggle(&states) else {
        return Ok(None);
    };
    for s in &list {
        unsafe { s.vol.SetMute(mute, NO_CONTEXT)? };
    }
    Ok(Some(mute))
}

/// Some(true) when every microphone is muted, None when there is none.
pub fn mics_muted() -> Result<Option<bool>> {
    let e = enumerator()?;
    let states: Vec<bool> = devices(&e, eCapture)?
        .iter()
        .filter_map(|d| endpoint(d).ok())
        .map(|v| unsafe { v.GetMute().map(|b| b.as_bool()).unwrap_or(false) })
        .collect();
    Ok(if states.is_empty() {
        None
    } else {
        Some(states.iter().all(|m| *m))
    })
}
