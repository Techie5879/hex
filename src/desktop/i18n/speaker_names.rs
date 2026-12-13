//! Speaker names in Meetings › Settings and the Microsoft Teams lab.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Speaker names", ["Imiona rozmówców", "发言人姓名", "話者名", "Sprechernamen", "Nombres de quienes hablan", "Імена мовців"]),
    ("Read who is speaking from Slack huddles to name remote speakers in meeting transcripts", ["Odczytuje z huddle w Slacku, kto mówi, i podpisuje zdalnych rozmówców w transkrypcjach spotkań", "从 Slack 语音小组会读取谁在发言，并在会议转写中标出远端发言人的姓名", "Slack ハドルで誰が話しているかを読み取り、会議の文字起こしでリモートの話者に名前を付けます", "Liest aus Slack-Huddles, wer gerade spricht, und benennt entfernte Sprecher in Meeting-Transkripten", "Lee quién habla en los huddles de Slack para poner nombre a los interlocutores remotos en las transcripciones de reuniones", "Зчитує з хадлів у Slack, хто говорить, і називає віддалених мовців у транскриптах зустрічей"]),
    ("Microsoft Teams speaker names", ["Imiona rozmówców w Microsoft Teams", "Microsoft Teams 发言人姓名", "Microsoft Teams の話者名", "Sprechernamen in Microsoft Teams", "Nombres de quienes hablan en Microsoft Teams", "Імена мовців у Microsoft Teams"]),
    ("With Speaker names on, read who's speaking in the Teams app to label transcripts. Requires Teams in English.", ["Gdy opcja „Imiona rozmówców” jest włączona, Hex odczytuje z aplikacji Teams, kto mówi, i oznacza rozmówców w transkrypcjach. Wymaga angielskiej wersji językowej Teams.", "开启“发言人姓名”后，从 Teams 应用读取当前发言人的姓名并在转写中标注。需将 Teams 语言设为英语。", "「話者名」がオンの場合、Teams アプリから誰が話しているかを読み取り、文字起こしに話者名を表示します。Teams の言語を英語に設定する必要があります。", "Wenn „Sprechernamen“ aktiviert ist, liest Hex in der Teams-App ab, wer spricht, und kennzeichnet die Beiträge im Transkript. Teams muss auf Englisch eingestellt sein.", "Con «Nombres de quienes hablan» activado, Hex lee en la app de Teams quién habla para identificar a cada persona en las transcripciones. Teams debe estar en inglés.", "Коли ввімкнено «Імена мовців», Hex зчитує із застосунку Teams, хто говорить, і позначає мовців у транскриптах. Мову Teams має бути встановлено на англійську."]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Speaker names", "Noms des intervenants"),
    (
        "Read who is speaking from Slack huddles to name remote speakers in meeting transcripts",
        "Lit qui parle dans les huddles Slack pour nommer les intervenants distants dans les transcriptions de réunion",
    ),
    (
        "Microsoft Teams speaker names",
        "Noms des intervenants dans Microsoft Teams",
    ),
    (
        "With Speaker names on, read who's speaking in the Teams app to label transcripts. Requires Teams in English.",
        "Si « Noms des intervenants » est activé, Hex lit dans l’app Teams qui parle pour identifier les intervenants dans les transcriptions. Teams doit être en anglais.",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Speaker names", "Nomes de quem fala"),
    (
        "Read who is speaking from Slack huddles to name remote speakers in meeting transcripts",
        "Lê quem está falando nos huddles do Slack para dar nome aos participantes remotos nas transcrições de reunião",
    ),
    (
        "Microsoft Teams speaker names",
        "Nomes de quem fala no Microsoft Teams",
    ),
    (
        "With Speaker names on, read who's speaking in the Teams app to label transcripts. Requires Teams in English.",
        "Com “Nomes de quem fala” ativado, o Hex lê no app Teams quem está falando para identificar os participantes nas transcrições. O Teams precisa estar em inglês.",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Speaker names", "Имена говорящих"),
    (
        "Read who is speaking from Slack huddles to name remote speakers in meeting transcripts",
        "Считывает из созвонов в Slack, кто говорит, и подписывает удалённых собеседников в расшифровках встреч",
    ),
    (
        "Microsoft Teams speaker names",
        "Имена говорящих в Microsoft Teams",
    ),
    (
        "With Speaker names on, read who's speaking in the Teams app to label transcripts. Requires Teams in English.",
        "Если включена настройка «Имена говорящих», Hex считывает из приложения Teams, кто говорит, и подписывает собеседников в расшифровках. В Teams должен быть выбран английский язык.",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Speaker names", "Beszélők neve"),
    (
        "Read who is speaking from Slack huddles to name remote speakers in meeting transcripts",
        "A Slack-hívásokból kiolvassa, ki beszél, és névvel jelöli a távoli beszélőket a megbeszélések átirataiban",
    ),
    (
        "Microsoft Teams speaker names",
        "Beszélők neve a Microsoft Teamsben",
    ),
    (
        "With Speaker names on, read who's speaking in the Teams app to label transcripts. Requires Teams in English.",
        "Ha a „Beszélők neve” be van kapcsolva, a Hex a Teams alkalmazásból kiolvassa, ki beszél, és feltünteti a nevét az átiratban. A Teams nyelvét angolra kell állítani.",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Speaker names", "Konuşmacı adları"),
    (
        "Read who is speaking from Slack huddles to name remote speakers in meeting transcripts",
        "Toplantı dökümlerinde uzaktaki konuşmacıları adlandırmak için Slack huddle'larında kimin konuştuğunu okuyun",
    ),
    (
        "Microsoft Teams speaker names",
        "Microsoft Teams konuşmacı adları",
    ),
    (
        "With Speaker names on, read who's speaking in the Teams app to label transcripts. Requires Teams in English.",
        "“Konuşmacı adları” açıkken Hex, Teams uygulamasından kimin konuştuğunu okur ve dökümlerde konuşmacıların adlarını gösterir. Teams dili İngilizce olmalıdır.",
    ),
];
