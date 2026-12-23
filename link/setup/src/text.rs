//! The setup's texts, in the seven languages of the mixer.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ja,
    Sc,
    De,
    Fr,
    Es,
    It,
}

impl Lang {
    pub const ALL: [Lang; 7] = [Lang::En, Lang::Ja, Lang::Sc, Lang::De, Lang::Fr, Lang::Es, Lang::It];

    /// The language chosen in the add-on's overlay, or the system's.
    pub fn detect(settings: Option<&Path>) -> Self {
        let chosen = settings
            .and_then(|dir| std::fs::read_to_string(dir.join("config.json")).ok())
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|config| Self::from_code(config.get("language")?.as_str()?));
        chosen.or_else(|| Self::from_code(&sys_locale::get_locale()?)).unwrap_or(Lang::En)
    }

    /// The language of a code such as `de`, `sc` or `zh-CN`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_ascii_lowercase().split(['-', '_']).next()? {
            "en" => Some(Lang::En),
            "ja" => Some(Lang::Ja),
            "zh" | "sc" => Some(Lang::Sc),
            "de" => Some(Lang::De),
            "fr" => Some(Lang::Fr),
            "es" => Some(Lang::Es),
            "it" => Some(Lang::It),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Sc => "sc",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::It => "it",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ja => "日本語",
            Lang::Sc => "简体中文",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::It => "Italiano",
        }
    }

    pub fn text(self) -> &'static Text {
        match self {
            Lang::En => &EN,
            Lang::Ja => &JA,
            Lang::Sc => &SC,
            Lang::De => &DE,
            Lang::Fr => &FR,
            Lang::Es => &ES,
            Lang::It => &IT,
        }
    }
}

pub struct Text {
    /// The window title and heading.
    pub title: &'static str,
    pub intro: &'static str,
    pub mics: &'static str,
    pub mics_note: &'static str,
    pub outputs: &'static str,
    pub outputs_note: &'static str,
    pub how_many: &'static str,
    /// Under a device that is switched off.
    pub off: &'static str,
    /// `{max}` is filled in.
    pub too_long: &'static str,
    pub bad_character: &'static str,
    pub no_driver: &'static str,
    /// Beside the main button.
    pub admin_hint: &'static str,
    pub install: &'static str,
    pub update: &'static str,
    pub apply: &'static str,
    pub uninstall: &'static str,
    pub uninstall_ask: &'static str,
    pub uninstall_text: &'static str,
    pub purge: &'static str,
    pub cancel: &'static str,
    pub looking: &'static str,
    pub working: &'static str,
    pub removing: &'static str,
    pub done: &'static str,
    pub done_text: &'static str,
    /// Shown when the SteamVR entry could not be made.
    pub steamvr_hint: &'static str,
    pub removed: &'static str,
    pub removed_text: &'static str,
    pub failed: &'static str,
    pub failed_text: &'static str,
    pub back: &'static str,
    pub close: &'static str,
}

const EN: Text = Text {
    title: "Frame Audio Link Setup",
    intro: "Choose which sound devices this PC gets and what they are called.",
    mics: "Microphones",
    mics_note: "From the headset mixer, for Discord, OBS or a game",
    outputs: "Outputs",
    outputs_note: "What plays on them arrives in the headset mixer",
    how_many: "How many",
    off: "Off · does not show up in Windows",
    too_long: "Too long: at most {max} characters",
    bad_character: "These characters are not allowed: \" \\ { }",
    no_driver: "Steam's streaming audio drivers are missing. Stream to the headset once, then start this setup again.",
    admin_hint: "Windows asks once for permission. Steam's own devices are not changed.",
    install: "Install",
    update: "Update",
    apply: "Apply changes",
    uninstall: "Uninstall",
    uninstall_ask: "Uninstall Frame Audio Link?",
    uninstall_text: "This removes its sound devices, the SteamVR entry and the program. Steam's own devices stay.",
    purge: "Also delete the settings",
    cancel: "Cancel",
    looking: "Looking at the sound devices…",
    working: "Setting up the sound devices. This can take half a minute.",
    removing: "Removing Frame Audio Link…",
    done: "Frame Audio Link is ready",
    done_text: "It starts with SteamVR. Pick the devices in your apps; Frame Audio Mixer on the headset takes over their names. Open this setup from the Start menu to change them.",
    steamvr_hint: "SteamVR was not found. Start it once, then open this setup and press the button again.",
    removed: "Frame Audio Link is removed",
    removed_text: "Its sound devices are gone from Windows.",
    failed: "That did not work",
    failed_text: "Nothing is lost. Try again; the setup continues where it stopped.",
    back: "Back",
    close: "Close",
};

const JA: Text = Text {
    title: "Frame Audio Link セットアップ",
    intro: "この PC に作るサウンドデバイスと、その名前を選びます。",
    mics: "マイク",
    mics_note: "ヘッドセットのミキサーから Discord、OBS、ゲームへ",
    outputs: "出力",
    outputs_note: "ここで再生した音がヘッドセットのミキサーに届きます",
    how_many: "個数",
    off: "オフ · Windows に表示されません",
    too_long: "長すぎます（最大 {max} 文字）",
    bad_character: "次の文字は使えません: \" \\ { }",
    no_driver: "Steam のストリーミング用オーディオドライバーがありません。一度ヘッドセットへストリーミングしてから、もう一度起動してください。",
    admin_hint: "Windows が一度だけ許可を求めます。Steam のデバイスは変更しません。",
    install: "インストール",
    update: "更新",
    apply: "変更を適用",
    uninstall: "アンインストール",
    uninstall_ask: "Frame Audio Link をアンインストールしますか？",
    uninstall_text: "サウンドデバイス、SteamVR の登録、プログラムを削除します。Steam のデバイスは残ります。",
    purge: "設定も削除する",
    cancel: "キャンセル",
    looking: "サウンドデバイスを確認しています…",
    working: "サウンドデバイスを設定しています。30 秒ほどかかることがあります。",
    removing: "Frame Audio Link を削除しています…",
    done: "Frame Audio Link の準備ができました",
    done_text: "SteamVR と一緒に起動します。アプリでデバイスを選んでください。名前はヘッドセットの Frame Audio Mixer にも反映されます。変更するときはスタートメニューからこのセットアップを開きます。",
    steamvr_hint: "SteamVR が見つかりません。一度起動してから、このセットアップを開き直してください。",
    removed: "Frame Audio Link を削除しました",
    removed_text: "サウンドデバイスは Windows からなくなりました。",
    failed: "うまくいきませんでした",
    failed_text: "失われたものはありません。もう一度実行すると、続きから再開します。",
    back: "戻る",
    close: "閉じる",
};

const SC: Text = Text {
    title: "Frame Audio Link 安装程序",
    intro: "选择要在这台 PC 上创建哪些声音设备，以及它们的名称。",
    mics: "麦克风",
    mics_note: "来自头显混音器，用于 Discord、OBS 或游戏",
    outputs: "输出",
    outputs_note: "在其上播放的声音会进入头显混音器",
    how_many: "数量",
    off: "关闭 · 不会出现在 Windows 中",
    too_long: "太长：最多 {max} 个字符",
    bad_character: "不允许使用这些字符：\" \\ { }",
    no_driver: "缺少 Steam 的串流音频驱动程序。请先向头显串流一次，然后重新启动此安装程序。",
    admin_hint: "Windows 会请求一次权限。Steam 自己的设备不会更改。",
    install: "安装",
    update: "更新",
    apply: "应用更改",
    uninstall: "卸载",
    uninstall_ask: "要卸载 Frame Audio Link 吗？",
    uninstall_text: "这会删除其声音设备、SteamVR 注册和程序。Steam 自己的设备会保留。",
    purge: "同时删除设置",
    cancel: "取消",
    looking: "正在检查声音设备…",
    working: "正在设置声音设备，可能需要半分钟。",
    removing: "正在卸载 Frame Audio Link…",
    done: "Frame Audio Link 已就绪",
    done_text: "它会随 SteamVR 启动。请在应用中选择这些设备；头显上的 Frame Audio Mixer 会采用它们的名称。要更改时，请从开始菜单打开此安装程序。",
    steamvr_hint: "未找到 SteamVR。请先启动一次，然后重新打开此安装程序。",
    removed: "Frame Audio Link 已卸载",
    removed_text: "其声音设备已从 Windows 中移除。",
    failed: "操作未成功",
    failed_text: "没有任何丢失。请重试，安装程序会从中断处继续。",
    back: "返回",
    close: "关闭",
};

const DE: Text = Text {
    title: "Frame Audio Link Setup",
    intro: "Wähle, welche Audiogeräte dieser PC bekommt und wie sie heißen.",
    mics: "Mikrofone",
    mics_note: "Vom Mixer im Headset, für Discord, OBS oder ein Spiel",
    outputs: "Ausgänge",
    outputs_note: "Was darauf läuft, kommt im Mixer im Headset an",
    how_many: "Anzahl",
    off: "Aus · erscheint nicht in Windows",
    too_long: "Zu lang: höchstens {max} Zeichen",
    bad_character: "Diese Zeichen sind nicht erlaubt: \" \\ { }",
    no_driver: "Die Streaming-Audiotreiber von Steam fehlen. Streame einmal zum Headset und starte dieses Setup dann erneut.",
    admin_hint: "Windows fragt einmal um Erlaubnis. Steams eigene Geräte bleiben unverändert.",
    install: "Installieren",
    update: "Aktualisieren",
    apply: "Änderungen übernehmen",
    uninstall: "Deinstallieren",
    uninstall_ask: "Frame Audio Link deinstallieren?",
    uninstall_text: "Das entfernt die Audiogeräte, den SteamVR-Eintrag und das Programm. Steams eigene Geräte bleiben.",
    purge: "Auch die Einstellungen löschen",
    cancel: "Abbrechen",
    looking: "Audiogeräte werden gelesen…",
    working: "Audiogeräte werden eingerichtet. Das kann eine halbe Minute dauern.",
    removing: "Frame Audio Link wird entfernt…",
    done: "Frame Audio Link ist bereit",
    done_text: "Es startet mit SteamVR. Wähle die Geräte in deinen Apps aus; Frame Audio Mixer auf dem Headset übernimmt ihre Namen. Zum Ändern öffnest du dieses Setup im Startmenü.",
    steamvr_hint: "SteamVR wurde nicht gefunden. Starte es einmal, öffne dann dieses Setup und drücke den Knopf erneut.",
    removed: "Frame Audio Link ist entfernt",
    removed_text: "Die Audiogeräte sind aus Windows verschwunden.",
    failed: "Das hat nicht geklappt",
    failed_text: "Es ist nichts verloren. Versuche es noch einmal, das Setup macht dort weiter, wo es aufgehört hat.",
    back: "Zurück",
    close: "Schließen",
};

const FR: Text = Text {
    title: "Installation de Frame Audio Link",
    intro: "Choisissez les périphériques audio de ce PC et leurs noms.",
    mics: "Micros",
    mics_note: "Du mixeur du casque, pour Discord, OBS ou un jeu",
    outputs: "Sorties",
    outputs_note: "Ce qui y est joué arrive dans le mixeur du casque",
    how_many: "Nombre",
    off: "Désactivé · n'apparaît pas dans Windows",
    too_long: "Trop long : {max} caractères au plus",
    bad_character: "Caractères non autorisés : \" \\ { }",
    no_driver: "Les pilotes audio de streaming de Steam manquent. Streamez une fois vers le casque, puis relancez cette installation.",
    admin_hint: "Windows demande une fois l'autorisation. Les périphériques de Steam ne changent pas.",
    install: "Installer",
    update: "Mettre à jour",
    apply: "Appliquer",
    uninstall: "Désinstaller",
    uninstall_ask: "Désinstaller Frame Audio Link ?",
    uninstall_text: "Cela supprime ses périphériques audio, l'entrée SteamVR et le programme. Ceux de Steam restent.",
    purge: "Supprimer aussi les réglages",
    cancel: "Annuler",
    looking: "Lecture des périphériques audio…",
    working: "Configuration des périphériques audio. Cela peut prendre une demi-minute.",
    removing: "Suppression de Frame Audio Link…",
    done: "Frame Audio Link est prêt",
    done_text: "Il démarre avec SteamVR. Choisissez les périphériques dans vos applis ; Frame Audio Mixer sur le casque reprend leurs noms. Pour les changer, ouvrez cette installation depuis le menu Démarrer.",
    steamvr_hint: "SteamVR est introuvable. Lancez-le une fois, puis rouvrez cette installation et appuyez à nouveau.",
    removed: "Frame Audio Link est supprimé",
    removed_text: "Ses périphériques audio ont disparu de Windows.",
    failed: "Cela n’a pas fonctionné",
    failed_text: "Rien n'est perdu. Réessayez : l'installation reprend où elle s'est arrêtée.",
    back: "Retour",
    close: "Fermer",
};

const ES: Text = Text {
    title: "Instalador de Frame Audio Link",
    intro: "Elige qué dispositivos de sonido tendrá este PC y cómo se llaman.",
    mics: "Micrófonos",
    mics_note: "Del mezclador del visor, para Discord, OBS o un juego",
    outputs: "Salidas",
    outputs_note: "Lo que suena en ellas llega al mezclador del visor",
    how_many: "Cantidad",
    off: "Apagado · no aparece en Windows",
    too_long: "Demasiado largo: máximo {max} caracteres",
    bad_character: "Caracteres no permitidos: \" \\ { }",
    no_driver: "Faltan los controladores de audio de streaming de Steam. Haz streaming al visor una vez y vuelve a abrir este instalador.",
    admin_hint: "Windows pide permiso una vez. Los dispositivos de Steam no cambian.",
    install: "Instalar",
    update: "Actualizar",
    apply: "Aplicar cambios",
    uninstall: "Desinstalar",
    uninstall_ask: "¿Desinstalar Frame Audio Link?",
    uninstall_text: "Esto quita sus dispositivos de sonido, la entrada de SteamVR y el programa. Los de Steam se quedan.",
    purge: "Borrar también los ajustes",
    cancel: "Cancelar",
    looking: "Leyendo los dispositivos de sonido…",
    working: "Configurando los dispositivos de sonido. Puede tardar medio minuto.",
    removing: "Quitando Frame Audio Link…",
    done: "Frame Audio Link está listo",
    done_text: "Se inicia con SteamVR. Elige los dispositivos en tus apps; Frame Audio Mixer en el visor toma sus nombres. Para cambiarlos, abre este instalador desde el menú Inicio.",
    steamvr_hint: "No se encontró SteamVR. Inícialo una vez, abre este instalador y pulsa el botón de nuevo.",
    removed: "Frame Audio Link se ha quitado",
    removed_text: "Sus dispositivos de sonido ya no están en Windows.",
    failed: "No ha funcionado",
    failed_text: "No se ha perdido nada. Inténtalo otra vez; el instalador sigue donde se quedó.",
    back: "Atrás",
    close: "Cerrar",
};

const IT: Text = Text {
    title: "Installazione di Frame Audio Link",
    intro: "Scegli quali dispositivi audio avrà questo PC e come si chiamano.",
    mics: "Microfoni",
    mics_note: "Dal mixer del visore, per Discord, OBS o un gioco",
    outputs: "Uscite",
    outputs_note: "Ciò che vi suona arriva nel mixer del visore",
    how_many: "Quanti",
    off: "Spento · non compare in Windows",
    too_long: "Troppo lungo: al massimo {max} caratteri",
    bad_character: "Caratteri non consentiti: \" \\ { }",
    no_driver: "Mancano i driver audio di streaming di Steam. Fai streaming verso il visore una volta, poi riavvia questa installazione.",
    admin_hint: "Windows chiede il permesso una volta. I dispositivi di Steam non cambiano.",
    install: "Installa",
    update: "Aggiorna",
    apply: "Applica modifiche",
    uninstall: "Disinstalla",
    uninstall_ask: "Disinstallare Frame Audio Link?",
    uninstall_text: "Rimuove i dispositivi audio, la voce di SteamVR e il programma. Quelli di Steam restano.",
    purge: "Elimina anche le impostazioni",
    cancel: "Annulla",
    looking: "Lettura dei dispositivi audio…",
    working: "Configurazione dei dispositivi audio. Può richiedere mezzo minuto.",
    removing: "Rimozione di Frame Audio Link…",
    done: "Frame Audio Link è pronto",
    done_text: "Si avvia con SteamVR. Scegli i dispositivi nelle app; Frame Audio Mixer sul visore ne riprende i nomi. Per cambiarli, apri questa installazione dal menu Start.",
    steamvr_hint: "SteamVR non trovato. Avvialo una volta, poi riapri questa installazione e premi di nuovo il pulsante.",
    removed: "Frame Audio Link è stato rimosso",
    removed_text: "I suoi dispositivi audio non sono più in Windows.",
    failed: "Non ha funzionato",
    failed_text: "Non è andato perso nulla. Riprova: si continua da dove si era fermata.",
    back: "Indietro",
    close: "Chiudi",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_should_be_found_by_its_code() {
        assert_eq!(Lang::ALL.map(|lang| Lang::from_code(lang.code())), Lang::ALL.map(Some));
    }

    #[test]
    fn regional_locale_should_find_its_language() {
        assert_eq!((Lang::from_code("de-AT"), Lang::from_code("zh-CN"), Lang::from_code("pt-BR")), (Some(Lang::De), Some(Lang::Sc), None));
    }

    #[test]
    fn length_hint_should_keep_its_placeholder() {
        assert!(Lang::ALL.iter().all(|lang| lang.text().too_long.contains("{max}")));
    }
}
