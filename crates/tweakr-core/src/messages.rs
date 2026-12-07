//! Text the backend shows: tray menu and tooltip, on-screen notices and command errors.
//! The interface has its own texts in `ui/src/lib/i18n`.

use crate::language::Language;

/// Every language provides the same texts.
pub struct Messages {
    // tray
    pub open_tweakr: &'static str,
    pub mute_microphones: &'static str,
    pub quit: &'static str,
    pub tray_mic_muted: &'static str,
    pub tray_mic_live: &'static str,
    pub tray_no_mic: &'static str,
    // on-screen notice
    pub notice_title: &'static str,
    pub apps_muted: &'static str,
    pub apps_unmuted: &'static str,
    pub no_checked_app: &'static str,
    pub mic_muted: &'static str,
    pub mic_live: &'static str,
    pub no_mic: &'static str,
    pub macro_stopped: &'static str,
    pub audio_error: fn(&str) -> String,
    // hotkeys
    pub hotkey_mute_mic: &'static str,
    pub hotkey_mute_apps: &'static str,
    pub macro_label: fn(&str) -> String,
    pub hotkey_label: fn(&str) -> String,
    pub hotkey_in_use: fn(&str, &str) -> String,
    pub not_a_hotkey: fn(&str) -> String,
    pub mouse_hotkeys_windows_only: &'static str,
    pub mouse_hook_refused: &'static str,
    pub hotkey_taken: &'static str,
    pub unknown_hotkey: fn(&str) -> String,
    // settings
    pub startup_error: fn(&str) -> String,
    pub save_error: fn(&str) -> String,
    // macros
    pub already_recording: &'static str,
    pub stop_macro_first: &'static str,
    pub cant_play_while_recording: &'static str,
    pub macro_no_steps: &'static str,
    pub macro_not_found: &'static str,
    pub another_macro_running: &'static str,
    pub step_no_keys: fn(usize) -> String,
    pub step_unknown_key: fn(usize, &str) -> String,
    // snippets
    pub trigger_too_short: fn(usize) -> String,
    pub trigger_too_long: fn(usize) -> String,
    pub trigger_whitespace: &'static str,
    pub trigger_duplicate: fn(&str) -> String,
    pub trigger_hides: fn(&str, &str) -> String,
}

static EN: Messages = Messages {
    open_tweakr: "Open Tweakr",
    mute_microphones: "Mute microphones",
    quit: "Quit",
    tray_mic_muted: "Tweakr — microphone muted",
    tray_mic_live: "Tweakr — microphone live",
    tray_no_mic: "Tweakr — no microphone",
    notice_title: "Tweakr notice",
    apps_muted: "Apps muted",
    apps_unmuted: "Apps unmuted",
    no_checked_app: "No checked app is playing sound",
    mic_muted: "Microphone muted",
    mic_live: "Microphone live",
    no_mic: "No microphone found",
    macro_stopped: "Macro stopped",
    audio_error: |e| format!("Audio error: {e}"),
    hotkey_mute_mic: "Mute microphone",
    hotkey_mute_apps: "Mute app sound",
    macro_label: |name| format!("macro \"{name}\""),
    hotkey_label: |label| format!("\"{label}\""),
    hotkey_in_use: |keys, owner| format!("{keys} is already used by {owner}"),
    not_a_hotkey: |keys| format!("\"{keys}\" can't be used as a hotkey"),
    mouse_hotkeys_windows_only: "Mouse buttons can only be hotkeys on Windows",
    mouse_hook_refused: "Windows didn't allow Tweakr to watch the mouse buttons",
    hotkey_taken: "This hotkey is already taken by another program",
    unknown_hotkey: |id| format!("Unknown hotkey {id}"),
    startup_error: |e| format!("Could not change the startup setting: {e}"),
    save_error: |e| format!("Could not save settings: {e}"),
    already_recording: "Already recording",
    stop_macro_first: "Stop the running macro first",
    cant_play_while_recording: "Can't play while recording",
    macro_no_steps: "This macro has no steps",
    macro_not_found: "Macro not found",
    another_macro_running: "Another macro is running",
    step_no_keys: |n| format!("Step {n} has no key set"),
    step_unknown_key: |n, k| format!("Step {n}: unknown key \"{k}\""),
    trigger_too_short: |n| format!("A trigger needs at least {n} characters"),
    trigger_too_long: |n| format!("A trigger can have at most {n} characters"),
    trigger_whitespace: "A trigger can't contain spaces or line breaks",
    trigger_duplicate: |t| format!("Another snippet already uses {t}"),
    trigger_hides: |first, second| format!("{first} would expand before {second} is fully typed"),
};

static PT_BR: Messages = Messages {
    open_tweakr: "Abrir o Tweakr",
    mute_microphones: "Silenciar microfones",
    quit: "Sair",
    tray_mic_muted: "Tweakr — microfone silenciado",
    tray_mic_live: "Tweakr — microfone ativo",
    tray_no_mic: "Tweakr — nenhum microfone",
    notice_title: "Aviso do Tweakr",
    apps_muted: "Apps silenciados",
    apps_unmuted: "Som dos apps ativado",
    no_checked_app: "Nenhum app marcado com som",
    mic_muted: "Microfone silenciado",
    mic_live: "Microfone ativo",
    no_mic: "Nenhum microfone encontrado",
    macro_stopped: "Macro interrompida",
    audio_error: |e| format!("Erro de áudio: {e}"),
    hotkey_mute_mic: "Silenciar microfone",
    hotkey_mute_apps: "Silenciar som dos apps",
    macro_label: |name| format!("pela macro \"{name}\""),
    hotkey_label: |label| format!("pelo atalho \"{label}\""),
    hotkey_in_use: |keys, owner| format!("{keys} já está em uso {owner}"),
    not_a_hotkey: |keys| format!("\"{keys}\" não pode ser usado como atalho"),
    mouse_hotkeys_windows_only: "Botões do mouse só podem ser atalhos no Windows",
    mouse_hook_refused: "O Windows não permitiu que o Tweakr monitorasse os botões do mouse",
    hotkey_taken: "Este atalho já está sendo usado por outro programa",
    unknown_hotkey: |id| format!("Atalho desconhecido {id}"),
    startup_error: |e| format!("Não foi possível alterar a inicialização com o Windows: {e}"),
    save_error: |e| format!("Não foi possível salvar as configurações: {e}"),
    already_recording: "Já está gravando",
    stop_macro_first: "Pare a macro em execução primeiro",
    cant_play_while_recording: "Não é possível reproduzir durante a gravação",
    macro_no_steps: "Esta macro não tem passos",
    macro_not_found: "Macro não encontrada",
    another_macro_running: "Outra macro está em execução",
    step_no_keys: |n| format!("O passo {n} não tem tecla definida"),
    step_unknown_key: |n, k| format!("Passo {n}: tecla desconhecida \"{k}\""),
    trigger_too_short: |n| format!("O gatilho precisa de pelo menos {n} caracteres"),
    trigger_too_long: |n| format!("O gatilho pode ter no máximo {n} caracteres"),
    trigger_whitespace: "O gatilho não pode ter espaços nem quebras de linha",
    trigger_duplicate: |t| format!("Outro snippet já usa {t}"),
    trigger_hides: |first, second| format!("{first} seria expandido antes de terminar de digitar {second}"),
};

pub fn messages(lang: Language) -> &'static Messages {
    match lang {
        Language::En => &EN,
        Language::PtBr => &PT_BR,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(m: &Messages) -> Vec<&'static str> {
        vec![
            m.open_tweakr,
            m.mute_microphones,
            m.quit,
            m.tray_mic_muted,
            m.tray_mic_live,
            m.tray_no_mic,
            m.notice_title,
            m.apps_muted,
            m.apps_unmuted,
            m.no_checked_app,
            m.mic_muted,
            m.mic_live,
            m.no_mic,
            m.macro_stopped,
            m.hotkey_mute_mic,
            m.hotkey_mute_apps,
            m.mouse_hotkeys_windows_only,
            m.mouse_hook_refused,
            m.hotkey_taken,
            m.already_recording,
            m.stop_macro_first,
            m.cant_play_while_recording,
            m.macro_no_steps,
            m.macro_not_found,
            m.another_macro_running,
            m.trigger_whitespace,
        ]
    }

    #[test]
    fn every_text_is_filled() {
        for l in Language::ALL {
            assert!(plain(messages(l)).iter().all(|s| !s.trim().is_empty()), "{l:?}");
        }
    }

    #[test]
    fn portuguese_is_translated() {
        let (en, pt) = (plain(messages(Language::En)), plain(messages(Language::PtBr)));
        for (e, p) in en.iter().zip(&pt) {
            assert_ne!(e, p, "not translated: {e}");
        }
    }

    #[test]
    fn formatted_texts_keep_their_values() {
        for l in Language::ALL {
            let m = messages(l);
            let s = (m.hotkey_in_use)("Ctrl+F8", "macro \"X\"");
            assert!(s.contains("Ctrl+F8") && s.contains("macro \"X\""), "{s}");
            assert!((m.not_a_hotkey)("Q+Q").contains("Q+Q"));
            assert!((m.audio_error)("E_FAIL").contains("E_FAIL"));
            assert!((m.save_error)("disk full").contains("disk full"));
            assert!((m.startup_error)("denied").contains("denied"));
            assert!((m.unknown_hotkey)("x.y").contains("x.y"));
            assert!((m.macro_label)("Copy").contains("Copy"));
            assert!((m.hotkey_label)("Open").contains("Open"));
            assert!((m.step_no_keys)(3).contains('3'));
            let s = (m.step_unknown_key)(2, "Banana");
            assert!(s.contains('2') && s.contains("Banana"), "{s}");
            assert!((m.trigger_too_short)(2).contains('2'));
            assert!((m.trigger_too_long)(64).contains("64"));
            assert!((m.trigger_duplicate)(":hi").contains(":hi"));
            let s = (m.trigger_hides)(":em", ":email");
            assert!(s.find(":em") < s.find(":email"), "{s}");
        }
        let pt = messages(Language::PtBr);
        assert_eq!(
            (pt.hotkey_in_use)("F8", &(pt.hotkey_label)("Abrir o Tweakr")),
            "F8 já está em uso pelo atalho \"Abrir o Tweakr\""
        );
        assert_eq!(
            (pt.hotkey_in_use)("F9", &(pt.macro_label)("Copiar")),
            "F9 já está em uso pela macro \"Copiar\""
        );
    }
}
