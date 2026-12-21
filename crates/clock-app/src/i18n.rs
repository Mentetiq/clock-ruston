//! Translations for the Clock app in all 11 RustonOS languages.
//!
//! Locale codes match `src/i18n/locales.ts` in the shell. The active locale is
//! supplied by RustonOS (which detects it from the system on first launch), and
//! the runtime also has a system-language fallback when started without one.

use std::collections::BTreeSet;

use rustonos_clock_core::{AlarmRepeat, CivilDate, CivilDateTime, Weekday};

/// All languages available in RustonOS, in the same order as the onboarding
/// language picker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    Ru,
    #[default]
    En,
    De,
    Fr,
    Es,
    PtBr,
    Pl,
    Tr,
    ZhCn,
    JaJp,
    Ar,
}

impl Locale {
    #[cfg(test)]
    pub const ALL: [Locale; 11] = [
        Locale::Ru,
        Locale::En,
        Locale::De,
        Locale::Fr,
        Locale::Es,
        Locale::PtBr,
        Locale::Pl,
        Locale::Tr,
        Locale::ZhCn,
        Locale::JaJp,
        Locale::Ar,
    ];

    pub(crate) const fn index(self) -> usize {
        match self {
            Locale::Ru => 0,
            Locale::En => 1,
            Locale::De => 2,
            Locale::Fr => 3,
            Locale::Es => 4,
            Locale::PtBr => 5,
            Locale::Pl => 6,
            Locale::Tr => 7,
            Locale::ZhCn => 8,
            Locale::JaJp => 9,
            Locale::Ar => 10,
        }
    }

    /// Shell locale code (`ru`, `pt-BR`, `zh-CN`, …).
    #[cfg(test)]
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Locale::Ru => "ru",
            Locale::En => "en",
            Locale::De => "de",
            Locale::Fr => "fr",
            Locale::Es => "es",
            Locale::PtBr => "pt-BR",
            Locale::Pl => "pl",
            Locale::Tr => "tr",
            Locale::ZhCn => "zh-CN",
            Locale::JaJp => "ja-JP",
            Locale::Ar => "ar",
        }
    }

    /// Matches a shell code or a system language tag (`de-AT`, `pt-PT`,
    /// `zh-Hans-CN`, `ja`, …). Unknown languages return `None` so the caller
    /// can try the next system language or fall back to English.
    #[must_use]
    pub fn match_code(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_lowercase().replace('_', "-");
        let base = normalized.split('-').next().unwrap_or_default();
        match base {
            "ru" => Some(Locale::Ru),
            "en" => Some(Locale::En),
            "de" => Some(Locale::De),
            "fr" => Some(Locale::Fr),
            "es" => Some(Locale::Es),
            "pt" => Some(Locale::PtBr),
            "pl" => Some(Locale::Pl),
            "tr" => Some(Locale::Tr),
            "zh" => Some(Locale::ZhCn),
            "ja" => Some(Locale::JaJp),
            "ar" => Some(Locale::Ar),
            _ => None,
        }
    }
}

/// Reads the browser/system preferred languages in order.
#[cfg(target_arch = "wasm32")]
fn system_locale() -> Option<Locale> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;

    let window = web_sys::window()?;
    let navigator = js_sys::Reflect::get(window.as_ref(), &JsValue::from_str("navigator")).ok()?;
    if let Ok(languages) = js_sys::Reflect::get(&navigator, &JsValue::from_str("languages")) {
        if let Ok(languages) = languages.dyn_into::<js_sys::Array>() {
            for language in languages.iter() {
                if let Some(tag) = language.as_string() {
                    if let Some(locale) = Locale::match_code(&tag) {
                        return Some(locale);
                    }
                }
            }
        }
    }
    let language = js_sys::Reflect::get(&navigator, &JsValue::from_str("language"))
        .ok()?
        .as_string()?;
    Locale::match_code(&language)
}

#[cfg(not(target_arch = "wasm32"))]
fn system_locale() -> Option<Locale> {
    None
}

/// Resolves the shell locale, or a full system language tag, to a supported
/// Clock language. Unsupported codes fall through to the system languages and
/// finally to English (the same fallback as the shell).
#[must_use]
pub fn resolve_locale(raw: &str) -> Locale {
    Locale::match_code(raw)
        .or_else(system_locale)
        .unwrap_or(Locale::En)
}

struct Entry {
    key: &'static str,
    /// [ru, en, de, fr, es, pt-BR, pl, tr, zh-CN, ja-JP, ar]
    text: [&'static str; 11],
}

/// Static UI strings keyed by their English source text. Keep this table in
/// sync with `tr(locale, "…", "…")` call sites; tests below verify that every
/// row is complete for all 11 languages.
const STRINGS: &[Entry] = &[
    Entry {
        key: "24-hour clock",
        text: [
            "24-часовой формат",
            "24-hour clock",
            "24-Stunden-Format",
            "Format 24 h",
            "Formato de 24 horas",
            "Formato de 24 horas",
            "Format 24-godzinny",
            "24 saatlik biçim",
            "24 小时制",
            "24時間表示",
            "نظام 24 ساعة",
        ],
    },
    Entry {
        key: "A timer finished while the app was closed.",
        text: [
            "Таймер завершился, пока приложение было закрыто.",
            "A timer finished while the app was closed.",
            "Ein Timer ist abgelaufen, während die App geschlossen war.",
            "Un minuteur s’est terminé pendant que l’application était fermée.",
            "Un temporizador terminó mientras la aplicación estaba cerrada.",
            "Um temporizador terminou enquanto o aplicativo estava fechado.",
            "Minutnik zakończył się, gdy aplikacja była zamknięta.",
            "Uygulama kapalıyken bir zamanlayıcı sona erdi.",
            "应用关闭期间有计时器结束。",
            "アプリが閉じている間にタイマーが終了しました。",
            "انتهى مؤقت بينما كان التطبيق مغلقًا.",
        ],
    },
    Entry {
        key: "Add",
        text: [
            "Добавить",
            "Add",
            "Hinzufügen",
            "Ajouter",
            "Añadir",
            "Adicionar",
            "Dodaj",
            "Ekle",
            "添加",
            "追加",
            "إضافة",
        ],
    },
    Entry {
        key: "Add alarm",
        text: [
            "Добавить будильник",
            "Add alarm",
            "Wecker hinzufügen",
            "Ajouter une alarme",
            "Añadir alarma",
            "Adicionar alarme",
            "Dodaj budzik",
            "Alarm ekle",
            "添加闹钟",
            "アラームを追加",
            "إضافة منبه",
        ],
    },
    Entry {
        key: "Add an alarm for the time you need — it will ring even when the Clock window is closed.",
        text: [
            "Добавьте будильник на нужное время — он сработает, даже если окно «Часы» закрыто.",
            "Add an alarm for the time you need — it will ring even when the Clock window is closed.",
            "Füge einen Wecker für die gewünschte Zeit hinzu – er klingelt auch bei geschlossenem Uhr-Fenster.",
            "Ajoutez une alarme à l’heure souhaitée : elle sonnera même si la fenêtre Horloge est fermée.",
            "Añade una alarma a la hora que necesites: sonará aunque la ventana Reloj esté cerrada.",
            "Adicione um alarme para o horário desejado — ele tocará mesmo com a janela Relógio fechada.",
            "Dodaj budzik na wybraną godzinę — zadzwoni nawet przy zamkniętym oknie Zegar.",
            "İstediğin saat için alarm ekle — Saat penceresi kapalıyken bile çalar.",
            "为需要的时间添加闹钟——即使“时钟”窗口已关闭，它也会响铃。",
            "必要な時刻にアラームを追加しましょう。時計ウィンドウを閉じていても鳴ります。",
            "أضف منبهًا للوقت الذي تريده — سيرن حتى إذا كانت نافذة الساعة مغلقة.",
        ],
    },
    Entry {
        key: "Alarm",
        text: [
            "Будильник",
            "Alarm",
            "Wecker",
            "Alarme",
            "Alarma",
            "Alarme",
            "Budzik",
            "Alarm",
            "闹钟",
            "アラーム",
            "منبه",
        ],
    },
    Entry {
        key: "Alarm is ringing",
        text: [
            "Будильник звонит",
            "Alarm is ringing",
            "Wecker klingelt",
            "L’alarme sonne",
            "La alarma está sonando",
            "O alarme está tocando",
            "Budzik dzwoni",
            "Alarm çalıyor",
            "闹钟正在响铃",
            "アラームが鳴っています",
            "المنبه يرن",
        ],
    },
    Entry {
        key: "Alarm time",
        text: [
            "Время будильника",
            "Alarm time",
            "Weckzeit",
            "Heure de l’alarme",
            "Hora de la alarma",
            "Horário do alarme",
            "Godzina budzika",
            "Alarm saati",
            "闹钟时间",
            "アラーム時刻",
            "وقت المنبه",
        ],
    },
    Entry {
        key: "Alarms",
        text: [
            "Будильники",
            "Alarms",
            "Wecker",
            "Alarmes",
            "Alarmas",
            "Alarmes",
            "Budziki",
            "Alarmlar",
            "闹钟",
            "アラーム",
            "المنبهات",
        ],
    },
    Entry {
        key: "Best",
        text: [
            "Лучший",
            "Best",
            "Beste",
            "Meilleur",
            "Mejor",
            "Melhor",
            "Najlepszy",
            "En iyi",
            "最快",
            "ベスト",
            "الأفضل",
        ],
    },
    Entry {
        key: "By days",
        text: [
            "По дням",
            "By days",
            "Nach Tagen",
            "Par jours",
            "Por días",
            "Por dias",
            "W dni",
            "Günlere göre",
            "按星期",
            "曜日指定",
            "أيام محددة",
        ],
    },
    Entry {
        key: "Cancel",
        text: [
            "Отмена",
            "Cancel",
            "Abbrechen",
            "Annuler",
            "Cancelar",
            "Cancelar",
            "Anuluj",
            "İptal",
            "取消",
            "キャンセル",
            "إلغاء",
        ],
    },
    Entry {
        key: "Clock",
        text: [
            "Часы",
            "Clock",
            "Uhr",
            "Horloge",
            "Reloj",
            "Relógio",
            "Zegar",
            "Saat",
            "时钟",
            "時計",
            "الساعة",
        ],
    },
    Entry {
        key: "Clock sections",
        text: [
            "Разделы часов",
            "Clock sections",
            "Uhr-Bereiche",
            "Sections de l’horloge",
            "Secciones del reloj",
            "Seções do relógio",
            "Sekcje zegara",
            "Saat bölümleri",
            "时钟分区",
            "時計のセクション",
            "أقسام الساعة",
        ],
    },
    Entry {
        key: "Close",
        text: [
            "Закрыть",
            "Close",
            "Schließen",
            "Fermer",
            "Cerrar",
            "Fechar",
            "Zamknij",
            "Kapat",
            "关闭",
            "閉じる",
            "إغلاق",
        ],
    },
    Entry {
        key: "Delete alarm",
        text: [
            "Удалить будильник",
            "Delete alarm",
            "Wecker löschen",
            "Supprimer l’alarme",
            "Eliminar alarma",
            "Excluir alarme",
            "Usuń budzik",
            "Alarmı sil",
            "删除闹钟",
            "アラームを削除",
            "حذف المنبه",
        ],
    },
    Entry {
        key: "Dismiss notification",
        text: [
            "Скрыть уведомление",
            "Dismiss notification",
            "Hinweis ausblenden",
            "Masquer la notification",
            "Descartar notificación",
            "Dispensar notificação",
            "Ukryj powiadomienie",
            "Bildirimi kapat",
            "关闭通知",
            "通知を閉じる",
            "إخفاء الإشعار",
        ],
    },
    Entry {
        key: "Done",
        text: [
            "Готово",
            "Done",
            "Fertig",
            "Terminé",
            "Listo",
            "Concluído",
            "Gotowe",
            "Tamam",
            "完成",
            "完了",
            "تم",
        ],
    },
    Entry {
        key: "Edit alarm",
        text: [
            "Изменить будильник",
            "Edit alarm",
            "Wecker bearbeiten",
            "Modifier l’alarme",
            "Editar alarma",
            "Editar alarme",
            "Edytuj budzik",
            "Alarmı düzenle",
            "编辑闹钟",
            "アラームを編集",
            "تعديل المنبه",
        ],
    },
    Entry {
        key: "Enter a valid time: hours 0–23, minutes 0–59.",
        text: [
            "Укажите время: часы 0–23, минуты 0–59.",
            "Enter a valid time: hours 0–23, minutes 0–59.",
            "Gültige Zeit eingeben: Stunden 0–23, Minuten 0–59.",
            "Saisissez une heure valide : heures 0–23, minutes 0–59.",
            "Introduce una hora válida: horas 0–23, minutos 0–59.",
            "Informe um horário válido: horas 0–23, minutos 0–59.",
            "Podaj prawidłową godzinę: godziny 0–23, minuty 0–59.",
            "Geçerli bir saat girin: saat 0–23, dakika 0–59.",
            "请输入有效时间：小时 0–23，分钟 0–59。",
            "有効な時刻を入力してください：時 0–23、分 0–59。",
            "أدخل وقتًا صالحًا: الساعات 0–23، الدقائق 0–59.",
        ],
    },
    Entry {
        key: "Every day",
        text: [
            "Каждый день",
            "Every day",
            "Jeden Tag",
            "Tous les jours",
            "Todos los días",
            "Todos os dias",
            "Codziennie",
            "Her gün",
            "每天",
            "毎日",
            "كل يوم",
        ],
    },
    Entry {
        key: "For example, “Wake up”",
        text: [
            "Например, «Подъём»",
            "For example, “Wake up”",
            "Zum Beispiel „Aufstehen“",
            "Par exemple « Réveil »",
            "Por ejemplo, «Despertar»",
            "Por exemplo, “Acordar”",
            "Na przykład „Pobudka”",
            "Örneğin “Kalkış”",
            "例如“起床”",
            "例：「起床」",
            "مثال: «استيقاظ»",
        ],
    },
    Entry {
        key: "Hours",
        text: [
            "Часы",
            "Hours",
            "Stunden",
            "Heures",
            "Horas",
            "Horas",
            "Godziny",
            "Saat",
            "小时",
            "時",
            "الساعات",
        ],
    },
    Entry {
        key: "Label",
        text: [
            "Подпись",
            "Label",
            "Bezeichnung",
            "Libellé",
            "Etiqueta",
            "Rótulo",
            "Etykieta",
            "Etiket",
            "标签",
            "ラベル",
            "التسمية",
        ],
    },
    Entry {
        key: "Lap",
        text: [
            "Круг",
            "Lap",
            "Runde",
            "Tour",
            "Vuelta",
            "Volta",
            "Okrążenie",
            "Tur",
            "计次",
            "ラップ",
            "دورة",
        ],
    },
    Entry {
        key: "Local time",
        text: [
            "Местное время",
            "Local time",
            "Ortszeit",
            "Heure locale",
            "Hora local",
            "Hora local",
            "Czas lokalny",
            "Yerel saat",
            "本地时间",
            "現地時刻",
            "الوقت المحلي",
        ],
    },
    Entry {
        key: "Minutes",
        text: [
            "Минуты",
            "Minutes",
            "Minuten",
            "Minutes",
            "Minutos",
            "Minutos",
            "Minuty",
            "Dakika",
            "分钟",
            "分",
            "الدقائق",
        ],
    },
    Entry {
        key: "New alarm",
        text: [
            "Новый будильник",
            "New alarm",
            "Neuer Wecker",
            "Nouvelle alarme",
            "Nueva alarma",
            "Novo alarme",
            "Nowy budzik",
            "Yeni alarm",
            "新建闹钟",
            "新しいアラーム",
            "منبه جديد",
        ],
    },
    Entry {
        key: "No active alarms",
        text: [
            "Нет активных будильников",
            "No active alarms",
            "Keine aktiven Wecker",
            "Aucune alarme active",
            "No hay alarmas activas",
            "Nenhum alarme ativo",
            "Brak aktywnych budzików",
            "Etkin alarm yok",
            "没有启用的闹钟",
            "有効なアラームはありません",
            "لا توجد منبهات نشطة",
        ],
    },
    Entry {
        key: "No alarms yet",
        text: [
            "Будильников пока нет",
            "No alarms yet",
            "Noch keine Wecker",
            "Aucune alarme pour l’instant",
            "Aún no hay alarmas",
            "Nenhum alarme ainda",
            "Nie ma jeszcze budzików",
            "Henüz alarm yok",
            "还没有闹钟",
            "アラームはまだありません",
            "لا توجد منبهات بعد",
        ],
    },
    Entry {
        key: "No upcoming ring",
        text: [
            "Нет ближайшего срабатывания",
            "No upcoming ring",
            "Kein nächstes Klingeln",
            "Aucune sonnerie à venir",
            "Sin próxima alarma",
            "Nenhum toque futuro",
            "Brak nadchodzącego dzwonienia",
            "Yaklaşan çalma yok",
            "没有即将响铃",
            "次回の鳴動なし",
            "لا يوجد رنين قادم",
        ],
    },
    Entry {
        key: "Off",
        text: [
            "Выключен",
            "Off",
            "Aus",
            "Désactivée",
            "Desactivada",
            "Desativado",
            "Wyłączony",
            "Kapalı",
            "已关闭",
            "オフ",
            "متوقف",
        ],
    },
    Entry {
        key: "On",
        text: [
            "Включён",
            "On",
            "Ein",
            "Activée",
            "Activada",
            "Ativado",
            "Włączony",
            "Açık",
            "已开启",
            "オン",
            "مفعل",
        ],
    },
    Entry {
        key: "Once",
        text: [
            "Один раз",
            "Once",
            "Einmalig",
            "Une fois",
            "Una vez",
            "Uma vez",
            "Raz",
            "Bir kez",
            "仅一次",
            "1回のみ",
            "مرة واحدة",
        ],
    },
    Entry {
        key: "Pause",
        text: [
            "Пауза",
            "Pause",
            "Pause",
            "Pause",
            "Pausar",
            "Pausar",
            "Pauza",
            "Duraklat",
            "暂停",
            "一時停止",
            "إيقاف مؤقت",
        ],
    },
    Entry {
        key: "Paused",
        text: [
            "Пауза",
            "Paused",
            "Pausiert",
            "En pause",
            "En pausa",
            "Pausado",
            "Wstrzymany",
            "Duraklatıldı",
            "已暂停",
            "一時停止中",
            "متوقف مؤقتًا",
        ],
    },
    Entry {
        key: "Press “Lap” to record a split. The fastest and slowest laps are highlighted automatically.",
        text: [
            "Нажмите «Круг», чтобы зафиксировать отрезок. Лучший и худший круги подсветятся автоматически.",
            "Press “Lap” to record a split. The fastest and slowest laps are highlighted automatically.",
            "Tippe auf „Runde“, um eine Zwischenzeit zu speichern. Schnellste und langsamste Runde werden automatisch markiert.",
            "Appuyez sur « Tour » pour enregistrer un temps intermédiaire. Le tour le plus rapide et le plus lent sont mis en évidence automatiquement.",
            "Pulsa «Vuelta» para registrar un parcial. La vuelta más rápida y la más lenta se destacan automáticamente.",
            "Pressione “Volta” para registrar um parcial. A volta mais rápida e a mais lenta são destacadas automaticamente.",
            "Naciśnij „Okrążenie”, aby zapisać międzyczas. Najszybsze i najwolniejsze okrążenie zostaną wyróżnione automatycznie.",
            "Ara süre kaydetmek için “Tur”a bas. En hızlı ve en yavaş turlar otomatik vurgulanır.",
            "按“计次”记录分段成绩，最快和最慢的计次会自动高亮。",
            "「ラップ」を押して区間タイムを記録します。最速と最遅のラップは自動で強調表示されます。",
            "اضغط «دورة» لتسجيل زمن جزئي. تتم إبراز أسرع وأبطأ دورة تلقائيًا.",
        ],
    },
    Entry {
        key: "Quick presets",
        text: [
            "Быстрая настройка",
            "Quick presets",
            "Schnellwahl",
            "Préréglages rapides",
            "Ajustes rápidos",
            "Predefinições rápidas",
            "Szybkie ustawienia",
            "Hızlı ön ayarlar",
            "快速预设",
            "クイック設定",
            "إعدادات سريعة",
        ],
    },
    Entry {
        key: "Remaining",
        text: [
            "Осталось",
            "Remaining",
            "Verbleibend",
            "Restant",
            "Restante",
            "Restante",
            "Pozostało",
            "Kalan",
            "剩余时间",
            "残り",
            "المتبقي",
        ],
    },
    Entry {
        key: "Repeat",
        text: [
            "Повтор",
            "Repeat",
            "Wiederholen",
            "Répéter",
            "Repetir",
            "Repetir",
            "Powtarzaj",
            "Tekrar",
            "重复",
            "繰り返し",
            "التكرار",
        ],
    },
    Entry {
        key: "Reset",
        text: [
            "Сброс",
            "Reset",
            "Zurücksetzen",
            "Réinitialiser",
            "Restablecer",
            "Redefinir",
            "Resetuj",
            "Sıfırla",
            "重置",
            "リセット",
            "إعادة ضبط",
        ],
    },
    Entry {
        key: "Restart",
        text: [
            "Заново",
            "Restart",
            "Neu starten",
            "Redémarrer",
            "Reiniciar",
            "Reiniciar",
            "Od nowa",
            "Yeniden başlat",
            "重新开始",
            "やり直す",
            "إعادة البدء",
        ],
    },
    Entry {
        key: "Resume",
        text: [
            "Продолжить",
            "Resume",
            "Fortsetzen",
            "Reprendre",
            "Reanudar",
            "Retomar",
            "Wznów",
            "Devam et",
            "继续",
            "再開",
            "متابعة",
        ],
    },
    Entry {
        key: "Save",
        text: [
            "Сохранить",
            "Save",
            "Speichern",
            "Enregistrer",
            "Guardar",
            "Salvar",
            "Zapisz",
            "Kaydet",
            "保存",
            "保存",
            "حفظ",
        ],
    },
    Entry {
        key: "Seconds",
        text: [
            "Секунды",
            "Seconds",
            "Sekunden",
            "Secondes",
            "Segundos",
            "Segundos",
            "Sekundy",
            "Saniye",
            "秒",
            "秒",
            "الثواني",
        ],
    },
    Entry {
        key: "Select at least one weekday.",
        text: [
            "Выберите хотя бы один день недели.",
            "Select at least one weekday.",
            "Wähle mindestens einen Wochentag aus.",
            "Sélectionnez au moins un jour de la semaine.",
            "Selecciona al menos un día de la semana.",
            "Selecione pelo menos um dia da semana.",
            "Wybierz co najmniej jeden dzień tygodnia.",
            "En az bir hafta günü seçin.",
            "请至少选择一天。",
            "曜日を1つ以上選択してください。",
            "اختر يومًا واحدًا على الأقل من أيام الأسبوع.",
        ],
    },
    Entry {
        key: "Slowest",
        text: [
            "Худший",
            "Slowest",
            "Langsamste",
            "Le plus lent",
            "El más lento",
            "Mais lento",
            "Najwolniejszy",
            "En yavaş",
            "最慢",
            "ワースト",
            "الأبطأ",
        ],
    },
    Entry {
        key: "Snooze for 5 minutes",
        text: [
            "Отложить на 5 минут",
            "Snooze for 5 minutes",
            "5 Min. schlummern",
            "Répéter dans 5 min",
            "Posponer 5 minutos",
            "Adiar por 5 minutos",
            "Drzemka 5 minut",
            "5 dakika ertele",
            "5 分钟后提醒",
            "5分後にスヌーズ",
            "غفوة لمدة 5 دقائق",
        ],
    },
    Entry {
        key: "Start",
        text: [
            "Старт",
            "Start",
            "Start",
            "Démarrer",
            "Iniciar",
            "Iniciar",
            "Start",
            "Başlat",
            "开始",
            "スタート",
            "بدء",
        ],
    },
    Entry {
        key: "Stop",
        text: [
            "Стоп",
            "Stop",
            "Stopp",
            "Arrêter",
            "Detener",
            "Parar",
            "Stop",
            "Durdur",
            "停止",
            "ストップ",
            "إيقاف",
        ],
    },
    Entry {
        key: "Stopwatch",
        text: [
            "Секундомер",
            "Stopwatch",
            "Stoppuhr",
            "Chronomètre",
            "Cronómetro",
            "Cronômetro",
            "Stoper",
            "Kronometre",
            "秒表",
            "ストップウォッチ",
            "ساعة الإيقاف",
        ],
    },
    Entry {
        key: "Stopwatch running",
        text: [
            "Секундомер идёт",
            "Stopwatch running",
            "Stoppuhr läuft",
            "Chronomètre en cours",
            "Cronómetro en marcha",
            "Cronômetro em andamento",
            "Stoper działa",
            "Kronometre çalışıyor",
            "秒表运行中",
            "ストップウォッチ計測中",
            "ساعة الإيقاف تعمل",
        ],
    },
    Entry {
        key: "Stopwatch stopped",
        text: [
            "Секундомер остановлен",
            "Stopwatch stopped",
            "Stoppuhr gestoppt",
            "Chronomètre arrêté",
            "Cronómetro detenido",
            "Cronômetro parado",
            "Stoper zatrzymany",
            "Kronometre durdu",
            "秒表已停止",
            "ストップウォッチ停止中",
            "ساعة الإيقاف متوقفة",
        ],
    },
    Entry {
        key: "The label is longer than 48 characters.",
        text: [
            "Подпись длиннее 48 символов.",
            "The label is longer than 48 characters.",
            "Die Bezeichnung ist länger als 48 Zeichen.",
            "Le libellé dépasse 48 caractères.",
            "La etiqueta supera los 48 caracteres.",
            "O rótulo tem mais de 48 caracteres.",
            "Etykieta ma więcej niż 48 znaków.",
            "Etiket 48 karakterden uzun.",
            "标签超过 48 个字符。",
            "ラベルは48文字以内で入力してください。",
            "التسمية أطول من 48 حرفًا.",
        ],
    },
    Entry {
        key: "Time settings",
        text: [
            "Настройки времени",
            "Time settings",
            "Zeiteinstellungen",
            "Paramètres de l’heure",
            "Ajustes de hora",
            "Configurações de horário",
            "Ustawienia czasu",
            "Saat ayarları",
            "时间设置",
            "時刻設定",
            "إعدادات الوقت",
        ],
    },
    Entry {
        key: "Open time settings",
        text: [
            "Открыть настройки времени",
            "Open time settings",
            "Zeiteinstellungen öffnen",
            "Ouvrir les paramètres de l’heure",
            "Abrir ajustes de hora",
            "Abrir configurações de horário",
            "Otwórz ustawienia czasu",
            "Saat ayarlarını aç",
            "打开时间设置",
            "時刻設定を開く",
            "فتح إعدادات الوقت",
        ],
    },
    Entry {
        key: "Selected time zone",
        text: [
            "Выбранный часовой пояс",
            "Selected time zone",
            "Ausgewählte Zeitzone",
            "Fuseau horaire sélectionné",
            "Zona horaria seleccionada",
            "Fuso horário selecionado",
            "Wybrana strefa czasowa",
            "Seçili saat dilimi",
            "所选时区",
            "選択中のタイムゾーン",
            "المنطقة الزمنية المحددة",
        ],
    },
    Entry {
        key: "System time zone",
        text: [
            "Системный часовой пояс",
            "System time zone",
            "Systemzeitzone",
            "Fuseau horaire du système",
            "Zona horaria del sistema",
            "Fuso horário do sistema",
            "Strefa czasowa systemu",
            "Sistem saat dilimi",
            "系统时区",
            "システムのタイムゾーン",
            "المنطقة الزمنية للنظام",
        ],
    },
    Entry {
        key: "Follow your device time zone",
        text: [
            "Как на устройстве",
            "Follow your device time zone",
            "Zeitzone des Geräts verwenden",
            "Suivre le fuseau horaire de l’appareil",
            "Usar la zona horaria del dispositivo",
            "Seguir o fuso horário do dispositivo",
            "Używaj strefy czasowej urządzenia",
            "Cihazın saat dilimini kullan",
            "跟随设备时区",
            "デバイスのタイムゾーンに従う",
            "اتبع المنطقة الزمنية للجهاز",
        ],
    },
    Entry {
        key: "Country and city",
        text: [
            "Страна и город",
            "Country and city",
            "Land und Stadt",
            "Pays et ville",
            "País y ciudad",
            "País e cidade",
            "Kraj i miasto",
            "Ülke ve şehir",
            "国家与城市",
            "国と都市",
            "الدولة والمدينة",
        ],
    },
    Entry {
        key: "Search country or city",
        text: [
            "Поиск страны или города",
            "Search country or city",
            "Land oder Stadt suchen",
            "Rechercher un pays ou une ville",
            "Buscar país o ciudad",
            "Buscar país ou cidade",
            "Szukaj kraju lub miasta",
            "Ülke veya şehir ara",
            "搜索国家或城市",
            "国または都市を検索",
            "ابحث عن دولة أو مدينة",
        ],
    },
    Entry {
        key: "Nothing found",
        text: [
            "Ничего не найдено",
            "Nothing found",
            "Nichts gefunden",
            "Aucun résultat",
            "No se encontró nada",
            "Nada encontrado",
            "Nic nie znaleziono",
            "Sonuç bulunamadı",
            "未找到结果",
            "見つかりません",
            "لم يتم العثور على نتائج",
        ],
    },
    Entry {
        key: "Alarms use the selected time zone.",
        text: [
            "Будильники используют выбранный часовой пояс.",
            "Alarms use the selected time zone.",
            "Wecker verwenden die ausgewählte Zeitzone.",
            "Les alarmes utilisent le fuseau horaire sélectionné.",
            "Las alarmas usan la zona horaria seleccionada.",
            "Os alarmes usam o fuso horário selecionado.",
            "Budziki używają wybranej strefy czasowej.",
            "Alarmlar seçili saat dilimini kullanır.",
            "闹钟将使用所选时区。",
            "アラームは選択したタイムゾーンを使用します。",
            "تستخدم المنبهات المنطقة الزمنية المحددة.",
        ],
    },
    Entry {
        key: "Now",
        text: [
            "Сейчас",
            "Now",
            "Jetzt",
            "Maintenant",
            "Ahora",
            "Agora",
            "Teraz",
            "Şimdi",
            "当前",
            "現在",
            "الآن",
        ],
    },
    Entry {
        key: "Time zone",
        text: [
            "Часовой пояс",
            "Time zone",
            "Zeitzone",
            "Fuseau horaire",
            "Zona horaria",
            "Fuso horário",
            "Strefa czasowa",
            "Saat dilimi",
            "时区",
            "タイムゾーン",
            "المنطقة الزمنية",
        ],
    },
    Entry {
        key: "Time is up",
        text: [
            "Время вышло",
            "Time is up",
            "Zeit abgelaufen",
            "Temps écoulé",
            "Se acabó el tiempo",
            "O tempo acabou",
            "Koniec czasu",
            "Süre doldu",
            "时间到",
            "時間切れ",
            "انتهى الوقت",
        ],
    },
    Entry {
        key: "Time's up",
        text: [
            "Время вышло",
            "Time's up",
            "Zeit abgelaufen",
            "Temps écoulé",
            "Se acabó el tiempo",
            "O tempo acabou",
            "Koniec czasu",
            "Süre doldu",
            "时间到",
            "時間切れ",
            "انتهى الوقت",
        ],
    },
    Entry {
        key: "Time’s up",
        text: [
            "Время вышло",
            "Time’s up",
            "Zeit abgelaufen",
            "Temps écoulé",
            "Se acabó el tiempo",
            "O tempo acabou",
            "Koniec czasu",
            "Süre doldu",
            "时间到",
            "時間切れ",
            "انتهى الوقت",
        ],
    },
    Entry {
        key: "Timer",
        text: [
            "Таймер",
            "Timer",
            "Timer",
            "Minuteur",
            "Temporizador",
            "Temporizador",
            "Minutnik",
            "Zamanlayıcı",
            "计时器",
            "タイマー",
            "المؤقت",
        ],
    },
    Entry {
        key: "Timer finished",
        text: [
            "Таймер завершён",
            "Timer finished",
            "Timer beendet",
            "Minuteur terminé",
            "Temporizador terminado",
            "Temporizador concluído",
            "Minutnik zakończony",
            "Zamanlayıcı bitti",
            "计时结束",
            "タイマー終了",
            "انتهى المؤقت",
        ],
    },
    Entry {
        key: "Timer paused",
        text: [
            "Таймер на паузе",
            "Timer paused",
            "Timer pausiert",
            "Minuteur en pause",
            "Temporizador en pausa",
            "Temporizador pausado",
            "Minutnik wstrzymany",
            "Zamanlayıcı duraklatıldı",
            "计时器已暂停",
            "タイマーを一時停止しました",
            "تم إيقاف المؤقت مؤقتًا",
        ],
    },
    Entry {
        key: "Timer started",
        text: [
            "Таймер запущен",
            "Timer started",
            "Timer gestartet",
            "Minuteur démarré",
            "Temporizador iniciado",
            "Temporizador iniciado",
            "Minutnik uruchomiony",
            "Zamanlayıcı başladı",
            "计时器已开始",
            "タイマーを開始しました",
            "بدأ المؤقت",
        ],
    },
    Entry {
        key: "Turn off",
        text: [
            "Выключить",
            "Turn off",
            "Ausschalten",
            "Désactiver",
            "Desactivar",
            "Desligar",
            "Wyłącz",
            "Kapat",
            "关闭闹钟",
            "アラームを止める",
            "إيقاف",
        ],
    },
    Entry {
        key: "Turn sound on",
        text: [
            "Включить звук",
            "Turn sound on",
            "Ton einschalten",
            "Activer le son",
            "Activar el sonido",
            "Ativar o som",
            "Włącz dźwięk",
            "Sesi aç",
            "开启声音",
            "音を出す",
            "تشغيل الصوت",
        ],
    },
    Entry {
        key: "Weekdays",
        text: [
            "По будням",
            "Weekdays",
            "Wochentags",
            "En semaine",
            "Entre semana",
            "Dias úteis",
            "Dni robocze",
            "Hafta içi",
            "工作日",
            "平日",
            "أيام العمل",
        ],
    },
    Entry {
        key: "Weekends",
        text: [
            "По выходным",
            "Weekends",
            "Am Wochenende",
            "Le week-end",
            "Fines de semana",
            "Fins de semana",
            "Weekendy",
            "Hafta sonu",
            "周末",
            "週末",
            "عطلة نهاية الأسبوع",
        ],
    },
    Entry {
        key: "hours",
        text: [
            "часы", "hours", "Stunden", "heures", "horas", "horas", "godziny", "saat", "小时",
            "時", "ساعة",
        ],
    },
    Entry {
        key: "minutes",
        text: [
            "минуты",
            "minutes",
            "Minuten",
            "minutes",
            "minutos",
            "minutos",
            "minuty",
            "dakika",
            "分钟",
            "分",
            "دقيقة",
        ],
    },
    Entry {
        key: "now",
        text: [
            "сейчас",
            "now",
            "jetzt",
            "maintenant",
            "ahora",
            "agora",
            "teraz",
            "şimdi",
            "现在",
            "まもなく",
            "الآن",
        ],
    },
    Entry {
        key: "seconds",
        text: [
            "секунды",
            "seconds",
            "Sekunden",
            "secondes",
            "segundos",
            "segundos",
            "sekundy",
            "saniye",
            "秒",
            "秒",
            "ثانية",
        ],
    },
    Entry {
        key: "1 min",
        text: [
            "1 мин",
            "1 min",
            "1 Min.",
            "1 min",
            "1 min",
            "1 min",
            "1 min",
            "1 dk",
            "1 分钟",
            "1分",
            "1 دقيقة",
        ],
    },
    Entry {
        key: "5 min",
        text: [
            "5 мин",
            "5 min",
            "5 Min.",
            "5 min",
            "5 min",
            "5 min",
            "5 min",
            "5 dk",
            "5 分钟",
            "5分",
            "5 دقائق",
        ],
    },
    Entry {
        key: "10 min",
        text: [
            "10 мин",
            "10 min",
            "10 Min.",
            "10 min",
            "10 min",
            "10 min",
            "10 min",
            "10 dk",
            "10 分钟",
            "10分",
            "10 دقائق",
        ],
    },
    Entry {
        key: "25 min",
        text: [
            "25 мин",
            "25 min",
            "25 Min.",
            "25 min",
            "25 min",
            "25 min",
            "25 min",
            "25 dk",
            "25 分钟",
            "25分",
            "25 دقيقة",
        ],
    },
];

fn lookup(locale: Locale, key: &str) -> Option<&'static str> {
    STRINGS
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| entry.text[locale.index()])
}

/// Picks the translation for the active locale. `ru` and `en` are also the
/// safe fallback when a key is missing (caught by debug assertions and tests).
#[must_use]
pub fn tr(locale: Locale, ru: &'static str, en: &'static str) -> &'static str {
    match lookup(locale, en) {
        Some(value) => value,
        None => {
            debug_assert!(false, "missing Clock translation key: {en}");
            if locale == Locale::Ru { ru } else { en }
        }
    }
}

/// Short weekday labels, Monday first.
const WEEKDAY_SHORT: [[&str; 7]; 11] = [
    ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"],
    ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
    ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"],
    ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"],
    ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"],
    ["Pon", "Wt", "Śr", "Czw", "Pt", "Sob", "Ndz"],
    ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"],
    ["周一", "周二", "周三", "周四", "周五", "周六", "周日"],
    ["月", "火", "水", "木", "金", "土", "日"],
    ["إثن", "ثلا", "أرب", "خمي", "جمع", "سبت", "أحد"],
];

/// Long weekday names, Monday first. Russian, French, Spanish, Portuguese
/// and Polish are stored lowercase and capitalised when used at the start of
/// a date; German, English and Turkish nouns keep their capitals.
const WEEKDAY_LONG: [[&str; 7]; 11] = [
    [
        "понедельник",
        "вторник",
        "среда",
        "четверг",
        "пятница",
        "суббота",
        "воскресенье",
    ],
    [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ],
    [
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ],
    [
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ],
    [
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ],
    [
        "segunda-feira",
        "terça-feira",
        "quarta-feira",
        "quinta-feira",
        "sexta-feira",
        "sábado",
        "domingo",
    ],
    [
        "poniedziałek",
        "wtorek",
        "środa",
        "czwartek",
        "piątek",
        "sobota",
        "niedziela",
    ],
    [
        "Pazartesi",
        "Salı",
        "Çarşamba",
        "Perşembe",
        "Cuma",
        "Cumartesi",
        "Pazar",
    ],
    [
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
        "星期日",
    ],
    [
        "月曜日",
        "火曜日",
        "水曜日",
        "木曜日",
        "金曜日",
        "土曜日",
        "日曜日",
    ],
    [
        "الاثنين",
        "الثلاثاء",
        "الأربعاء",
        "الخميس",
        "الجمعة",
        "السبت",
        "الأحد",
    ],
];

/// Genitive/local month names used inside dates.
const MONTHS: [[&str; 12]; 11] = [
    [
        "января",
        "февраля",
        "марта",
        "апреля",
        "мая",
        "июня",
        "июля",
        "августа",
        "сентября",
        "октября",
        "ноября",
        "декабря",
    ],
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ],
    [
        "stycznia",
        "lutego",
        "marca",
        "kwietnia",
        "maja",
        "czerwca",
        "lipca",
        "sierpnia",
        "września",
        "października",
        "listopada",
        "grudnia",
    ],
    [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
        "Kasım", "Aralık",
    ],
    [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],
    [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],
    [
        "يناير",
        "فبراير",
        "مارس",
        "أبريل",
        "مايو",
        "يونيو",
        "يوليو",
        "أغسطس",
        "سبتمبر",
        "أكتوبر",
        "نوفمبر",
        "ديسمبر",
    ],
];

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

#[must_use]
pub fn weekday_short(locale: Locale, weekday: Weekday) -> &'static str {
    WEEKDAY_SHORT[locale.index()][weekday.monday_index() as usize]
}

#[must_use]
pub fn weekday_short_by_index(locale: Locale, index: usize) -> &'static str {
    WEEKDAY_SHORT[locale.index()][index % 7]
}

fn month_name(locale: Locale, month: u8) -> &'static str {
    let index = usize::from(month.saturating_sub(1)).min(11);
    MONTHS[locale.index()][index]
}

/// Localised long date: `Понедельник, 21 декабря 2026`,
/// `Montag, 21. Dezember 2026`, `2026年12月21日 月曜日`, …
#[must_use]
pub fn format_long_date(date: CivilDate, locale: Locale) -> String {
    let weekday_index = date.weekday().monday_index() as usize;
    let weekday = WEEKDAY_LONG[locale.index()][weekday_index];
    let month = month_name(locale, date.month);
    match locale {
        Locale::Ru | Locale::En | Locale::Pl | Locale::Tr => format!(
            "{}, {} {} {}",
            capitalize(weekday),
            date.day,
            month,
            date.year
        ),
        Locale::Fr => format!(
            "{} {} {} {}",
            capitalize(weekday),
            date.day,
            month,
            date.year
        ),
        Locale::De => format!("{}, {}. {} {}", weekday, date.day, month, date.year),
        Locale::Es => format!(
            "{}, {} de {} de {}",
            capitalize(weekday),
            date.day,
            month,
            date.year
        ),
        Locale::PtBr => format!(
            "{}, {} de {} de {}",
            capitalize(weekday),
            date.day,
            month,
            date.year
        ),
        Locale::ZhCn | Locale::JaJp => format!(
            "{}年{}月{}日 {}",
            date.year,
            u32::from(date.month),
            date.day,
            weekday
        ),
        Locale::Ar => format!("{}، {} {} {}", weekday, date.day, month, date.year),
    }
}

/// `Every day`, `Weekdays`, `Weekends`, `Пн, Ср`… for the chosen language.
#[must_use]
pub fn repeat_summary(locale: Locale, repeat: &AlarmRepeat) -> String {
    match repeat {
        AlarmRepeat::Once => lookup(locale, "Once").unwrap_or("Once").to_owned(),
        AlarmRepeat::Days(days) => days_summary(locale, days),
    }
}

fn days_summary(locale: Locale, days: &BTreeSet<Weekday>) -> String {
    if days.len() == 7 {
        return lookup(locale, "Every day")
            .unwrap_or("Every day")
            .to_owned();
    }
    let weekday_set: BTreeSet<Weekday> = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
    ]
    .into_iter()
    .collect();
    if *days == weekday_set {
        return lookup(locale, "Weekdays").unwrap_or("Weekdays").to_owned();
    }
    let weekend_set: BTreeSet<Weekday> = [Weekday::Sat, Weekday::Sun].into_iter().collect();
    if *days == weekend_set {
        return lookup(locale, "Weekends").unwrap_or("Weekends").to_owned();
    }
    let separator = match locale {
        Locale::ZhCn | Locale::JaJp => "、",
        Locale::Ar => "، ",
        _ => ", ",
    };
    days.iter()
        .map(|day| weekday_short(locale, *day))
        .collect::<Vec<_>>()
        .join(separator)
}

/// Relative countdown shown next to an enabled alarm.
#[must_use]
pub fn relative_until(locale: Locale, delta_ms: i64) -> String {
    if delta_ms <= 0 {
        return lookup(locale, "now").unwrap_or("now").to_owned();
    }
    let total_minutes = (delta_ms.saturating_add(59_999)) / 60_000;
    let days = total_minutes / (24 * 60);
    let hours = (total_minutes % (24 * 60)) / 60;
    let minutes = total_minutes % 60;
    match locale {
        Locale::Ru => {
            if days > 0 {
                if hours > 0 {
                    format!("через {days} д {hours} ч")
                } else {
                    format!("через {days} д")
                }
            } else if hours > 0 {
                format!("через {hours} ч {minutes:02} мин")
            } else {
                format!("через {minutes} мин")
            }
        }
        Locale::En => {
            if days > 0 {
                if hours > 0 {
                    format!("in {days} d {hours} h")
                } else {
                    format!("in {days} d")
                }
            } else if hours > 0 {
                format!("in {hours} h {minutes:02} min")
            } else {
                format!("in {minutes} min")
            }
        }
        Locale::De => {
            if days > 0 {
                if hours > 0 {
                    format!("in {days} T {hours} Std")
                } else {
                    format!("in {days} T")
                }
            } else if hours > 0 {
                format!("in {hours} Std {minutes:02} Min")
            } else {
                format!("in {minutes} Min")
            }
        }
        Locale::Fr => {
            if days > 0 {
                if hours > 0 {
                    format!("dans {days} j {hours} h")
                } else {
                    format!("dans {days} j")
                }
            } else if hours > 0 {
                format!("dans {hours} h {minutes:02} min")
            } else {
                format!("dans {minutes} min")
            }
        }
        Locale::Es => {
            if days > 0 {
                if hours > 0 {
                    format!("en {days} d {hours} h")
                } else {
                    format!("en {days} d")
                }
            } else if hours > 0 {
                format!("en {hours} h {minutes:02} min")
            } else {
                format!("en {minutes} min")
            }
        }
        Locale::PtBr => {
            if days > 0 {
                if hours > 0 {
                    format!("em {days} d {hours} h")
                } else {
                    format!("em {days} d")
                }
            } else if hours > 0 {
                format!("em {hours} h {minutes:02} min")
            } else {
                format!("em {minutes} min")
            }
        }
        Locale::Pl => {
            if days > 0 {
                if hours > 0 {
                    format!("za {days} d {hours} godz.")
                } else {
                    format!("za {days} d")
                }
            } else if hours > 0 {
                format!("za {hours} godz. {minutes:02} min")
            } else {
                format!("za {minutes} min")
            }
        }
        Locale::Tr => {
            if days > 0 {
                if hours > 0 {
                    format!("{days} gün {hours} saat sonra")
                } else {
                    format!("{days} gün sonra")
                }
            } else if hours > 0 {
                format!("{hours} saat {minutes:02} dakika sonra")
            } else {
                format!("{minutes} dakika sonra")
            }
        }
        Locale::ZhCn => {
            if days > 0 {
                if hours > 0 {
                    format!("{days} 天 {hours} 小时后")
                } else {
                    format!("{days} 天后")
                }
            } else if hours > 0 {
                format!("{hours} 小时 {minutes:02} 分钟后")
            } else {
                format!("{minutes} 分钟后")
            }
        }
        Locale::JaJp => {
            if days > 0 {
                if hours > 0 {
                    format!("{days}日 {hours}時間後")
                } else {
                    format!("{days}日後")
                }
            } else if hours > 0 {
                format!("{hours}時間{minutes:02}分後")
            } else {
                format!("{minutes}分後")
            }
        }
        Locale::Ar => {
            if days > 0 {
                if hours > 0 {
                    format!("بعد {days} يوم و{hours} ساعة")
                } else {
                    format!("بعد {days} يوم")
                }
            } else if hours > 0 {
                format!("بعد {hours} ساعة و{minutes:02} دقيقة")
            } else {
                format!("بعد {minutes} دقيقة")
            }
        }
    }
}

/// Next-alarm hint: `Сегодня в 07:00`, `Morgen um 07:00`, `今天 07:00`, …
#[must_use]
pub fn next_occurrence_hint(locale: Locale, now: &CivilDateTime, at: &CivilDateTime) -> String {
    let diff = at.date.to_epoch_days() - now.date.to_epoch_days();
    let time = rustonos_clock_core::format_hm(at.hour, at.minute);
    let weekday_index = at.date.weekday().monday_index() as usize;
    let weekday = WEEKDAY_LONG[locale.index()][weekday_index];
    match locale {
        Locale::Ru => {
            const IN_WEEKDAY: [&str; 7] = [
                "понедельник",
                "вторник",
                "среду",
                "четверг",
                "пятницу",
                "субботу",
                "воскресенье",
            ];
            match diff {
                0 => format!("Сегодня в {time}"),
                1 => format!("Завтра в {time}"),
                _ => format!("В {} в {time}", IN_WEEKDAY[weekday_index]),
            }
        }
        Locale::En => match diff {
            0 => format!("Today at {time}"),
            1 => format!("Tomorrow at {time}"),
            _ => format!("{} at {time}", weekday),
        },
        Locale::De => match diff {
            0 => format!("Heute um {time}"),
            1 => format!("Morgen um {time}"),
            _ => format!("Am {weekday} um {time}"),
        },
        Locale::Fr => match diff {
            0 => format!("Aujourd’hui à {time}"),
            1 => format!("Demain à {time}"),
            _ => format!("{} à {time}", capitalize(weekday)),
        },
        Locale::Es => match diff {
            0 => format!("Hoy a las {time}"),
            1 => format!("Mañana a las {time}"),
            _ => format!("El {} a las {time}", weekday),
        },
        Locale::PtBr => match diff {
            0 => format!("Hoje às {time}"),
            1 => format!("Amanhã às {time}"),
            _ => format!("{} às {time}", capitalize(weekday)),
        },
        Locale::Pl => match diff {
            0 => format!("Dzisiaj o {time}"),
            1 => format!("Jutro o {time}"),
            _ => format!("{} o {time}", capitalize(weekday)),
        },
        Locale::Tr => match diff {
            0 => format!("Bugün saat {time}"),
            1 => format!("Yarın saat {time}"),
            _ => format!("{weekday} saat {time}"),
        },
        Locale::ZhCn => match diff {
            0 => format!("今天 {time}"),
            1 => format!("明天 {time}"),
            _ => format!("{weekday} {time}"),
        },
        Locale::JaJp => match diff {
            0 => format!("今日 {time}"),
            1 => format!("明日 {time}"),
            _ => format!("{weekday} {time}"),
        },
        Locale::Ar => match diff {
            0 => format!("اليوم {time}"),
            1 => format!("غدًا {time}"),
            _ => format!("{weekday} {time}"),
        },
    }
}

/// Banner text for an alarm that fired while the page was closed too long ago.
#[must_use]
pub fn format_missed_alarm(locale: Locale, label: &str, time: &str) -> String {
    match locale {
        Locale::Ru => format!("Пропущен будильник «{label}» на {time}."),
        Locale::En => format!("Missed alarm “{label}” at {time}."),
        Locale::De => format!("Wecker „{label}“ um {time} verpasst."),
        Locale::Fr => format!("Alarme « {label} » manquée à {time}."),
        Locale::Es => format!("Alarma «{label}» perdida a las {time}."),
        Locale::PtBr => format!("Alarme “{label}” perdido às {time}."),
        Locale::Pl => format!("Pominięto budzik „{label}” o {time}."),
        Locale::Tr => format!("«{label}» alarmı {time} saatinde kaçırıldı."),
        Locale::ZhCn => format!("已错过闹钟“{label}”（{time}）。"),
        Locale::JaJp => format!("アラーム「{label}」（{time}）を見逃しました。"),
        Locale::Ar => format!("تم تفويت منبه «{label}» في {time}."),
    }
}

/// Subtitle suffix when more than one signal is queued on the ring screen.
#[must_use]
pub fn format_queued_rings(locale: Locale, queued: usize) -> String {
    match locale {
        Locale::Ru => format!("ещё сигналов: {queued}"),
        Locale::En => format!("{queued} more ringing"),
        Locale::De => format!("noch {queued} weitere"),
        Locale::Fr => format!("encore {queued} sonnerie(s)"),
        Locale::Es => format!("{queued} más sonando"),
        Locale::PtBr => format!("mais {queued} tocando"),
        Locale::Pl => format!("jeszcze {queued} sygnałów"),
        Locale::Tr => format!("{queued} alarm daha"),
        Locale::ZhCn => format!("还有 {queued} 个响铃"),
        Locale::JaJp => format!("ほか {queued} 件鳴動中"),
        Locale::Ar => format!("{queued} رنات أخرى"),
    }
}

/// Full header line for the next alarm: `Next: Tomorrow at 07:00 · in 9 h · Wake up`.
#[must_use]
pub fn format_next_alarm(locale: Locale, hint: &str, relative: &str, label: &str) -> String {
    let prefix = match locale {
        Locale::Ru => "Следующий",
        Locale::En => "Next",
        Locale::De => "Nächster",
        Locale::Fr => "Suivant",
        Locale::Es => "Siguiente",
        Locale::PtBr => "Próximo",
        Locale::Pl => "Następny",
        Locale::Tr => "Sıradaki",
        Locale::ZhCn => "下一个",
        Locale::JaJp => "次回",
        Locale::Ar => "التالي",
    };
    let colon = match locale {
        Locale::Fr => " : ",
        Locale::ZhCn | Locale::JaJp => "：",
        _ => ": ",
    };
    format!("{prefix}{colon}{hint} · {relative} · {label}")
}

/// Suffix for the missed-notice banner when several signals were missed.
#[must_use]
pub fn format_more_missed(locale: Locale, extra: usize) -> String {
    match locale {
        Locale::Ru => format!("Ещё пропущено: {extra}."),
        Locale::En => format!("{extra} more missed."),
        Locale::De => format!("Weitere verpasst: {extra}."),
        Locale::Fr => format!("Autres alarmes manquées : {extra}."),
        Locale::Es => format!("También se perdieron: {extra}."),
        Locale::PtBr => format!("Outros perdidos: {extra}."),
        Locale::Pl => format!("Pominięto jeszcze: {extra}."),
        Locale::Tr => format!("Ayrıca kaçırılan: {extra}."),
        Locale::ZhCn => format!("另有 {extra} 个已错过。"),
        Locale::JaJp => format!("ほか {extra} 件を見逃しました。"),
        Locale::Ar => format!("تم تفويت {extra} أخرى."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> CivilDate {
        CivilDate::new(year, month, day).expect("valid date")
    }

    #[test]
    fn all_shell_locales_are_recognised() {
        let codes = [
            "ru", "en", "de", "fr", "es", "pt-BR", "pl", "tr", "zh-CN", "ja-JP", "ar",
        ];
        for (index, code) in codes.iter().enumerate() {
            assert_eq!(Locale::match_code(code), Some(Locale::ALL[index]));
            assert_eq!(Locale::ALL[index].code(), *code);
        }
        // System-style variants and casing resolve to the same languages.
        assert_eq!(Locale::match_code("de-AT"), Some(Locale::De));
        assert_eq!(Locale::match_code("pt_PT"), Some(Locale::PtBr));
        assert_eq!(Locale::match_code("zh-Hans-CN"), Some(Locale::ZhCn));
        assert_eq!(Locale::match_code("ja"), Some(Locale::JaJp));
        assert_eq!(Locale::match_code("ar-EG"), Some(Locale::Ar));
        assert_eq!(Locale::match_code("uk-UA"), None);
    }

    #[test]
    fn static_table_is_complete_and_non_empty() {
        let mut keys = BTreeSet::new();
        for entry in STRINGS {
            assert!(keys.insert(entry.key), "duplicate i18n key: {}", entry.key);
            for locale in Locale::ALL {
                let text = entry.text[locale.index()];
                assert!(
                    !text.trim().is_empty(),
                    "empty translation for {:?} / {}",
                    locale,
                    entry.key
                );
            }
            // English column is the key itself (except for the two apostrophe
            // variants, which are kept identical to their source text).
            assert_eq!(entry.text[1], entry.key);
        }
    }

    #[test]
    fn every_static_key_used_by_the_ui_has_a_translation() {
        // Keep in sync with tr(...) calls in ui/*.rs.
        const USED: &[&str] = &[
            "24-hour clock",
            "A timer finished while the app was closed.",
            "Add",
            "Add alarm",
            "Add an alarm for the time you need — it will ring even when the Clock window is closed.",
            "Alarm",
            "Alarm is ringing",
            "Alarm time",
            "Alarms",
            "Alarms use the selected time zone.",
            "Best",
            "By days",
            "Cancel",
            "Clock",
            "Clock sections",
            "Close",
            "Country and city",
            "Delete alarm",
            "Dismiss notification",
            "Done",
            "Edit alarm",
            "Enter a valid time: hours 0–23, minutes 0–59.",
            "Every day",
            "Follow your device time zone",
            "For example, “Wake up”",
            "Hours",
            "Label",
            "Lap",
            "Local time",
            "Minutes",
            "New alarm",
            "No active alarms",
            "No alarms yet",
            "No upcoming ring",
            "Nothing found",
            "Now",
            "Off",
            "On",
            "Once",
            "Pause",
            "Paused",
            "Press “Lap” to record a split. The fastest and slowest laps are highlighted automatically.",
            "Quick presets",
            "Remaining",
            "Repeat",
            "Reset",
            "Restart",
            "Resume",
            "Save",
            "Search country or city",
            "Seconds",
            "Select at least one weekday.",
            "Selected time zone",
            "Slowest",
            "Snooze for 5 minutes",
            "Start",
            "Stop",
            "Stopwatch",
            "Stopwatch running",
            "Stopwatch stopped",
            "System time zone",
            "The label is longer than 48 characters.",
            "Time is up",
            "Time settings",
            "Time zone",
            "Time's up",
            "Time’s up",
            "Timer",
            "Timer finished",
            "Timer paused",
            "Timer started",
            "Open time settings",
            "Turn off",
            "Turn sound on",
            "Weekdays",
            "Weekends",
            "1 min",
            "5 min",
            "10 min",
            "25 min",
            "hours",
            "minutes",
            "now",
            "seconds",
        ];
        for key in USED {
            for locale in Locale::ALL {
                assert!(
                    lookup(locale, key).is_some(),
                    "missing key {key:?} for {locale:?}"
                );
            }
        }
        assert_eq!(USED.len(), STRINGS.len());
    }

    #[test]
    fn long_dates_in_all_languages() {
        let monday = date(2026, 12, 21);
        assert_eq!(
            format_long_date(monday, Locale::Ru),
            "Понедельник, 21 декабря 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::En),
            "Monday, 21 December 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::De),
            "Montag, 21. Dezember 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::Fr),
            "Lundi 21 décembre 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::Es),
            "Lunes, 21 de diciembre de 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::PtBr),
            "Segunda-feira, 21 de dezembro de 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::Pl),
            "Poniedziałek, 21 grudnia 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::Tr),
            "Pazartesi, 21 Aralık 2026"
        );
        assert_eq!(
            format_long_date(monday, Locale::ZhCn),
            "2026年12月21日 星期一"
        );
        assert_eq!(
            format_long_date(monday, Locale::JaJp),
            "2026年12月21日 月曜日"
        );
        assert_eq!(
            format_long_date(monday, Locale::Ar),
            "الاثنين، 21 ديسمبر 2026"
        );
    }

    #[test]
    fn repeat_summaries_in_all_languages() {
        let all: BTreeSet<Weekday> = Weekday::ALL.into_iter().collect();
        let weekdays: BTreeSet<Weekday> = [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
        ]
        .into_iter()
        .collect();
        let weekend: BTreeSet<Weekday> = [Weekday::Sat, Weekday::Sun].into_iter().collect();
        let custom: BTreeSet<Weekday> = [Weekday::Mon, Weekday::Wed, Weekday::Fri]
            .into_iter()
            .collect();

        assert_eq!(repeat_summary(Locale::De, &AlarmRepeat::Once), "Einmalig");
        assert_eq!(
            repeat_summary(Locale::Fr, &AlarmRepeat::Days(all.clone())),
            "Tous les jours"
        );
        assert_eq!(
            repeat_summary(Locale::Es, &AlarmRepeat::Days(weekdays.clone())),
            "Entre semana"
        );
        assert_eq!(
            repeat_summary(Locale::PtBr, &AlarmRepeat::Days(weekend.clone())),
            "Fins de semana"
        );
        assert_eq!(
            repeat_summary(Locale::Pl, &AlarmRepeat::Days(all.clone())),
            "Codziennie"
        );
        assert_eq!(
            repeat_summary(Locale::Tr, &AlarmRepeat::Days(weekdays.clone())),
            "Hafta içi"
        );
        assert_eq!(
            repeat_summary(Locale::ZhCn, &AlarmRepeat::Days(custom.clone())),
            "周一、周三、周五"
        );
        assert_eq!(
            repeat_summary(Locale::JaJp, &AlarmRepeat::Days(custom.clone())),
            "月、水、金"
        );
        assert_eq!(
            repeat_summary(Locale::Ar, &AlarmRepeat::Days(custom)),
            "إثن، أرب، جمع"
        );
        assert_eq!(
            repeat_summary(Locale::De, &AlarmRepeat::Days(all)),
            "Jeden Tag"
        );
    }

    #[test]
    fn relative_time_in_all_languages() {
        let delta = 2 * 3_600_000 + 5 * 60_000;
        assert_eq!(relative_until(Locale::Ru, delta), "через 2 ч 05 мин");
        assert_eq!(relative_until(Locale::En, delta), "in 2 h 05 min");
        assert_eq!(relative_until(Locale::De, delta), "in 2 Std 05 Min");
        assert_eq!(relative_until(Locale::Fr, delta), "dans 2 h 05 min");
        assert_eq!(relative_until(Locale::Es, delta), "en 2 h 05 min");
        assert_eq!(relative_until(Locale::PtBr, delta), "em 2 h 05 min");
        assert_eq!(relative_until(Locale::Pl, delta), "za 2 godz. 05 min");
        assert_eq!(relative_until(Locale::Tr, delta), "2 saat 05 dakika sonra");
        assert_eq!(relative_until(Locale::ZhCn, delta), "2 小时 05 分钟后");
        assert_eq!(relative_until(Locale::JaJp, delta), "2時間05分後");
        assert_eq!(relative_until(Locale::Ar, delta), "بعد 2 ساعة و05 دقيقة");
        assert_eq!(relative_until(Locale::De, 25 * 3_600_000), "in 1 T 1 Std");
        assert_eq!(relative_until(Locale::JaJp, 0), "まもなく");
        assert_eq!(relative_until(Locale::En, 60_001), "in 2 min");
    }

    #[test]
    fn next_occurrence_hints_in_all_languages() {
        let now = CivilDateTime::new(2026, 12, 21, 13, 0, 0, 0).expect("valid");
        let today = CivilDateTime::new(2026, 12, 21, 19, 30, 0, 0).expect("valid");
        let tomorrow = CivilDateTime::new(2026, 12, 22, 7, 0, 0, 0).expect("valid");
        let wednesday = CivilDateTime::new(2026, 12, 23, 9, 0, 0, 0).expect("valid");

        assert_eq!(
            next_occurrence_hint(Locale::Ru, &now, &today),
            "Сегодня в 19:30"
        );
        assert_eq!(
            next_occurrence_hint(Locale::Ru, &now, &wednesday),
            "В среду в 09:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::En, &now, &tomorrow),
            "Tomorrow at 07:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::De, &now, &wednesday),
            "Am Mittwoch um 09:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::Fr, &now, &today),
            "Aujourd’hui à 19:30"
        );
        assert_eq!(
            next_occurrence_hint(Locale::Es, &now, &wednesday),
            "El miércoles a las 09:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::PtBr, &now, &tomorrow),
            "Amanhã às 07:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::Pl, &now, &today),
            "Dzisiaj o 19:30"
        );
        assert_eq!(
            next_occurrence_hint(Locale::Tr, &now, &wednesday),
            "Çarşamba saat 09:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::ZhCn, &now, &today),
            "今天 19:30"
        );
        assert_eq!(
            next_occurrence_hint(Locale::JaJp, &now, &tomorrow),
            "明日 07:00"
        );
        assert_eq!(
            next_occurrence_hint(Locale::Ar, &now, &wednesday),
            "الأربعاء 09:00"
        );
    }

    #[test]
    fn missed_messages_in_all_languages() {
        assert_eq!(
            format_missed_alarm(Locale::De, "Sport", "07:00"),
            "Wecker „Sport“ um 07:00 verpasst."
        );
        assert_eq!(
            format_missed_alarm(Locale::JaJp, "起床", "07:00"),
            "アラーム「起床」（07:00）を見逃しました。"
        );
        assert_eq!(
            format_missed_alarm(Locale::Ar, "رياضة", "07:00"),
            "تم تفويت منبه «رياضة» في 07:00."
        );
        assert_eq!(format_more_missed(Locale::Ru, 2), "Ещё пропущено: 2.");
        assert_eq!(format_more_missed(Locale::ZhCn, 2), "另有 2 个已错过。");
    }
}
