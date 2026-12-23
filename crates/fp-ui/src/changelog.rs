//! Changelog tab data and logic (ui 3.4). The release list is Frostpane's
//! own; texts exist in every UI language (English is the fallback).

use fp_core::effect::Lang;
use fp_text::Key;

/// Kind of a change, in display order (New, Improved, Fixed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    New,
    Improved,
    Fixed,
}

impl Kind {
    pub fn label(self, lang: Lang) -> &'static str {
        fp_text::t(
            lang,
            match self {
                Kind::New => Key::ChangeNew,
                Kind::Improved => Key::ChangeImproved,
                Kind::Fixed => Key::ChangeFixed,
            },
        )
    }

    /// Pill colour (0xRRGGBB).
    pub fn color(self) -> u32 {
        match self {
            Kind::New => 0x73B2FF,
            Kind::Improved => 0x66D18C,
            Kind::Fixed => 0xFFB259,
        }
    }
}

/// One change line: texts in `Lang::ALL` order (en ja es de fr ko ru tr kk); an
/// empty string falls back to English.
#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub kind: Kind,
    pub text: [&'static str; 9],
}

#[derive(Clone, Copy, Debug)]
pub struct Release {
    pub number: &'static str,
    /// `yyyy-MM-dd`.
    pub date: &'static str,
    pub changes: &'static [Change],
}

fn lang_index(lang: Lang) -> usize {
    Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0)
}

impl Change {
    /// Text in `lang`, English when that translation is empty.
    pub fn text(&self, lang: Lang) -> &'static str {
        let t = self.text[lang_index(lang)];
        if t.is_empty() { self.text[0] } else { t }
    }
}

impl Release {
    /// Changes sorted by kind (stable, so the written order holds inside a kind).
    pub fn sorted(&self) -> Vec<&Change> {
        let mut v: Vec<&Change> = self.changes.iter().collect();
        v.sort_by_key(|c| c.kind);
        v
    }
}

const fn c(kind: Kind, text: [&'static str; 9]) -> Change {
    Change { kind, text }
}

static V1_3_3: [Change; 6] = [
    c(
        Kind::Fixed,
        [
            "Snowballs no longer land on the wrong monitor.",
            "雪玉が別のモニターに落ちることがなくなりました。",
            "Las bolas de nieve ya no caen en el monitor equivocado.",
            "Schneebälle landen nicht mehr auf dem falschen Monitor.",
            "Les boules de neige n’atterrissent plus sur le mauvais écran.",
            "눈덩이가 엉뚱한 모니터에 떨어지지 않아요.",
            "Снежки больше не падают на чужой монитор.",
            "Kartopları artık yanlış monitöre düşmüyor.",
            "Қартоптар енді басқа мониторға түспейді.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "The decoration picker and the tree card show all their buttons.",
            "飾りの選択画面とツリーのカードで、すべてのボタンが見えるようになりました。",
            "El selector de adornos y la tarjeta del árbol muestran todos sus botones.",
            "Die Deko-Auswahl und die Baumkarte zeigen alle ihre Knöpfe.",
            "Le choix des décorations et la carte du sapin affichent tous leurs boutons.",
            "장식 선택 창과 나무 카드에 모든 버튼이 보여요.",
            "В окне украшений и карточке ёлки видны все кнопки.",
            "Süs seçici ve ağaç kartı bütün düğmelerini gösteriyor.",
            "Әшекей таңдау терезесі мен шырша картасында барлық түйме көрінеді.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "A damaged settings file is kept as a backup instead of being lost.",
            "壊れた設定ファイルは失われず、バックアップとして残ります。",
            "Un archivo de ajustes dañado se guarda como copia en lugar de perderse.",
            "Eine beschädigte Einstellungsdatei bleibt als Sicherung erhalten, statt verloren zu gehen.",
            "Un fichier de réglages endommagé est conservé en sauvegarde au lieu d’être perdu.",
            "손상된 설정 파일은 사라지지 않고 백업으로 남아요.",
            "Повреждённый файл настроек сохраняется как резервная копия, а не теряется.",
            "Bozulan ayar dosyası kaybolmuyor, yedek olarak saklanıyor.",
            "Бүлінген баптау файлы жоғалмайды, сақтық көшірме болып қалады.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "Quitting is quick, and closing the update card no longer leads to a restart.",
            "すぐに終了し、更新カードを閉じたあとに再起動することもなくなりました。",
            "La app se cierra enseguida, y cerrar la tarjeta de actualización ya no provoca un reinicio.",
            "Beenden geht schnell, und nach dem Schließen der Update-Karte startet nichts mehr neu.",
            "L’app se ferme aussitôt, et fermer la carte de mise à jour ne provoque plus de redémarrage.",
            "앱이 바로 종료되고, 업데이트 카드를 닫으면 다시 시작되지 않아요.",
            "Приложение закрывается сразу, а закрытая карточка обновления больше не ведёт к перезапуску.",
            "Uygulama hemen kapanıyor; güncelleme kartını kapatınca artık yeniden başlamıyor.",
            "Қолданба бірден жабылады, ал жаңарту картасын жапсаң, қайта іске қосылмайды.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "On Linux, the weather pauses while the computer sleeps or is locked.",
            "Linux で、スリープ中や画面ロック中は天気が一時停止します。",
            "En Linux, el clima se pausa mientras el equipo duerme o está bloqueado.",
            "Unter Linux pausiert das Wetter, während der Rechner schläft oder gesperrt ist.",
            "Sous Linux, la météo se met en pause quand l’ordinateur est en veille ou verrouillé.",
            "Linux에서 컴퓨터가 잠자거나 잠겨 있으면 날씨가 멈춰요.",
            "В Linux погода приостанавливается, пока компьютер спит или заблокирован.",
            "Linux’ta bilgisayar uyurken ya da kilitliyken hava duraklıyor.",
            "Linux жүйесінде компьютер ұйықтағанда не құлыпталғанда ауа райы кідіреді.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "On macOS, snow and decorations show in front of the desktop icons.",
            "macOS で、雪と飾りがデスクトップのアイコンの手前に表示されます。",
            "En macOS, la nieve y los adornos se ven delante de los iconos del escritorio.",
            "Unter macOS erscheinen Schnee und Deko vor den Schreibtisch-Symbolen.",
            "Sous macOS, la neige et les décorations s’affichent devant les icônes du bureau.",
            "macOS에서 눈과 장식이 바탕화면 아이콘 앞에 보여요.",
            "В macOS снег и украшения видны перед значками рабочего стола.",
            "macOS’ta kar ve süsler masaüstü simgelerinin önünde görünüyor.",
            "macOS жүйесінде қар мен әшекейлер жұмыс үстелі белгішелерінің алдында көрінеді.",
        ],
    ),
];

static V1_3_2: [Change; 4] = [
    c(
        Kind::Fixed,
        [
            "Snowmen stay while the weather is not known yet and when a monitor is unplugged.",
            "天気がまだ分からないときやモニターを外したときも、雪だるまが残ります。",
            "Los muñecos de nieve se quedan mientras no se conoce el clima y al desconectar un monitor.",
            "Schneemänner bleiben, solange das Wetter noch unbekannt ist und wenn ein Monitor abgezogen wird.",
            "Les bonshommes restent tant que la météo est inconnue et quand un écran est débranché.",
            "날씨를 아직 모르거나 모니터를 분리해도 눈사람이 남아 있어요.",
            "Снеговики остаются, пока погода неизвестна и когда монитор отключён.",
            "Hava henüz bilinmezken ve bir monitör çıkarıldığında kardan adamlar yerinde kalıyor.",
            "Ауа райы әлі белгісіз болса да, монитор ажыратылса да, аққалалар орнында қалады.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "Objects stay on their monitor when your monitors use different scales.",
            "モニターごとに拡大率が違っても、物が元のモニターに留まります。",
            "Los objetos se quedan en su monitor aunque tus monitores usen escalas distintas.",
            "Gegenstände bleiben auf ihrem Monitor, auch wenn deine Monitore verschieden skaliert sind.",
            "Les objets restent sur leur écran même si vos écrans ont des échelles différentes.",
            "모니터마다 배율이 달라도 물건이 제자리 모니터에 남아 있어요.",
            "Предметы остаются на своём мониторе, даже если у мониторов разный масштаб.",
            "Monitörlerin ölçekleri farklı olsa da nesneler kendi monitöründe kalıyor.",
            "Мониторлардың масштабы әртүрлі болса да, заттар өз мониторында қалады.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "After a failed forecast, Frostpane tries again within minutes.",
            "天気予報の取得に失敗しても、数分以内に再試行します。",
            "Si falla el pronóstico, Frostpane lo intenta de nuevo en unos minutos.",
            "Schlägt die Wettervorhersage fehl, versucht Frostpane es nach wenigen Minuten erneut.",
            "Si la météo ne répond pas, Frostpane réessaie en quelques minutes.",
            "날씨 예보를 받지 못하면 몇 분 안에 다시 시도해요.",
            "Если прогноз не загрузился, Frostpane повторит попытку через несколько минут.",
            "Hava tahmini alınamazsa Frostpane birkaç dakika içinde yeniden deniyor.",
            "Болжам жүктелмесе, Frostpane бірнеше минуттан кейін қайта көреді.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "Frostpane starts on 32-bit Windows and needs no extra Microsoft files.",
            "32 ビット版 Windows で起動し、Microsoft の追加ファイルも不要になりました。",
            "Frostpane arranca en Windows de 32 bits y no necesita archivos extra de Microsoft.",
            "Frostpane startet unter 32-Bit-Windows und braucht keine zusätzlichen Microsoft-Dateien.",
            "Frostpane démarre sous Windows 32 bits, sans fichiers Microsoft supplémentaires.",
            "32비트 Windows에서도 실행되고 추가 Microsoft 파일이 필요 없어요.",
            "Frostpane запускается в 32-разрядной Windows и не требует дополнительных файлов Microsoft.",
            "Frostpane 32 bit Windows’ta açılıyor ve ek Microsoft dosyası istemiyor.",
            "Frostpane 32 биттік Windows жүйесінде іске қосылады және қосымша Microsoft файлдарын қажет етпейді.",
        ],
    ),
];

static V1_3_0: [Change; 1] = [c(
    Kind::New,
    [
        "On macOS, snow settles on desktop widgets and follows the real shape of the Dock.",
        "macOS で、雪がデスクトップのウィジェットに積もり、Dock の実際の形に沿うようになりました。",
        "En macOS, la nieve se posa en los widgets del escritorio y sigue la forma real del Dock.",
        "Unter macOS bleibt Schnee auf Schreibtisch-Widgets liegen und folgt der echten Form des Docks.",
        "Sous macOS, la neige se pose sur les widgets du bureau et suit la vraie forme du Dock.",
        "macOS에서 눈이 바탕화면 위젯에 쌓이고 Dock의 실제 모양을 따라가요.",
        "В macOS снег ложится на виджеты рабочего стола и повторяет настоящую форму Dock.",
        "macOS’ta kar, masaüstü araç takımlarında birikiyor ve Dock’un gerçek şeklini izliyor.",
        "macOS жүйесінде қар жұмыс үстелінің виджеттеріне жиналып, Dock тақтасының нақты пішінін қайталайды.",
    ],
)];

static V1_2_0: [Change; 3] = [
    c(
        Kind::New,
        [
            "Frostpane runs on macOS and Linux too.",
            "macOS と Linux でも動くようになりました。",
            "Frostpane también funciona en macOS y Linux.",
            "Frostpane läuft jetzt auch auf macOS und Linux.",
            "Frostpane fonctionne aussi sur macOS et Linux.",
            "이제 macOS와 Linux에서도 실행돼요.",
            "Frostpane теперь работает и в macOS, и в Linux.",
            "Frostpane artık macOS ve Linux’ta da çalışıyor.",
            "Frostpane енді macOS пен Linux жүйелерінде де жұмыс істейді.",
        ],
    ),
    c(
        Kind::New,
        [
            "Install updates from inside the app.",
            "アプリの中から更新をインストールできます。",
            "Instala las actualizaciones desde la propia app.",
            "Installiere Updates direkt in der App.",
            "Installez les mises à jour depuis l’app.",
            "앱 안에서 바로 업데이트를 설치하세요.",
            "Устанавливайте обновления прямо из приложения.",
            "Güncellemeleri uygulamanın içinden yükle.",
            "Жаңартуларды қолданбаның ішінен орнат.",
        ],
    ),
    c(
        Kind::New,
        [
            "Snowflakes with real shapes that tumble gently, and a new app icon.",
            "本物の形をした雪の結晶がゆっくり舞います。アプリのアイコンも新しくなりました。",
            "Copos con formas reales que giran con suavidad y un nuevo icono de la app.",
            "Schneeflocken mit echten Formen, die sanft taumeln, und ein neues App-Symbol.",
            "Des flocons aux vraies formes qui tournoient doucement, et une nouvelle icône.",
            "진짜 모양의 눈송이가 부드럽게 흩날리고, 앱 아이콘도 새로워졌어요.",
            "Снежинки настоящей формы, которые мягко кружатся, и новый значок приложения.",
            "Gerçek biçimli, usulca dönen kar taneleri ve yeni bir uygulama simgesi.",
            "Нақты пішінді, баяу айналатын қар ұшқындары және қолданбаның жаңа белгішесі.",
        ],
    ),
];

static V1_1_4: [Change; 3] = [
    c(
        Kind::New,
        [
            "Two more languages: Turkish and Kazakh.",
            "二つの言語を追加：トルコ語とカザフ語。",
            "Dos idiomas más: turco y kazajo.",
            "Zwei weitere Sprachen: Türkisch und Kasachisch.",
            "Deux langues de plus : le turc et le kazakh.",
            "두 가지 언어 추가: 튀르키예어와 카자흐어.",
            "Ещё два языка: турецкий и казахский.",
            "İki dil daha: Türkçe ve Kazakça.",
            "Тағы екі тіл: түрікше және қазақша.",
        ],
    ),
    c(
        Kind::Improved,
        [
            "Frostpane needs far less graphics memory.",
            "グラフィックメモリの使用量が大幅に減りました。",
            "Frostpane usa mucha menos memoria gráfica.",
            "Frostpane braucht viel weniger Grafikspeicher.",
            "Frostpane utilise bien moins de mémoire graphique.",
            "그래픽 메모리를 훨씬 적게 사용해요.",
            "Frostpane занимает гораздо меньше видеопамяти.",
            "Frostpane çok daha az grafik belleği kullanıyor.",
            "Frostpane графикалық жадты әлдеқайда аз пайдаланады.",
        ],
    ),
    c(
        Kind::Fixed,
        [
            "The window keeps its size when you drag it to another monitor.",
            "ウィンドウを別のモニターへ動かしても、大きさが変わりません。",
            "La ventana conserva su tamaño al arrastrarla a otro monitor.",
            "Das Fenster behält seine Größe, wenn du es auf einen anderen Monitor ziehst.",
            "La fenêtre garde sa taille quand vous la glissez vers un autre écran.",
            "창을 다른 모니터로 옮겨도 크기가 그대로예요.",
            "Окно сохраняет размер, когда вы перетаскиваете его на другой монитор.",
            "Pencereyi başka bir monitöre sürüklediğinde boyutu aynı kalıyor.",
            "Терезені басқа мониторға сүйресең, өлшемі өзгермейді.",
        ],
    ),
];

static V0_1_0: [Change; 8] = [
    c(
        Kind::New,
        [
            "Six effects for your desktop: snow, rain with thunderstorms, cherry blossom, autumn leaves, fireflies and shooting stars.",
            "デスクトップに六つの効果：雪、雷雨つきの雨、桜、紅葉、蛍、流れ星。",
            "Seis efectos para tu escritorio: nieve, lluvia con tormenta, cerezos, hojas de otoño, luciérnagas y estrellas fugaces.",
            "Sechs Effekte für den Desktop: Schnee, Regen mit Gewitter, Kirschblüte, Herbstlaub, Glühwürmchen und Sternschnuppen.",
            "Six effets pour votre bureau : neige, pluie avec orage, cerisiers, feuilles d’automne, lucioles et étoiles filantes.",
            "바탕화면을 위한 여섯 가지 효과: 눈, 천둥을 동반한 비, 벚꽃, 단풍, 반딧불이, 별똥별.",
            "Шесть эффектов для рабочего стола: снег, дождь с грозой, сакура, листопад, светлячки и падающие звёзды.",
            "Masaüstün için altı efekt: kar, fırtınalı yağmur, kiraz çiçeği, sonbahar yaprakları, ateş böcekleri ve kayan yıldızlar.",
            "Жұмыс үстеліне алты әсер: қар, найзағайлы жаңбыр, шие гүлі, күзгі жапырақтар, жарқырауықтар және аққан жұлдыздар.",
        ],
    ),
    c(
        Kind::New,
        [
            "Follow the weather outside with a city you pick, follow the season, or let Frostpane surprise you.",
            "選んだ都市の外の天気や季節に合わせたり、おまかせにしたりできます。",
            "Sigue el clima de fuera con la ciudad que elijas, sigue la estación o deja que Frostpane te sorprenda.",
            "Folge dem Wetter einer Stadt deiner Wahl, der Jahreszeit oder lass dich überraschen.",
            "Suivez la météo d’une ville de votre choix, la saison, ou laissez-vous surprendre.",
            "원하는 도시의 바깥 날씨나 계절을 따라가거나 랜덤으로 즐겨 보세요.",
            "Следуйте погоде выбранного города или времени года, либо доверьтесь случаю.",
            "Seçtiğin bir şehrin havasına ya da mevsime uy, ya da bırak Frostpane seni şaşırtsın.",
            "Таңдаған қалаңның ауа райына не жыл мезгіліне ер, болмаса Frostpane сені таң қалдырсын.",
        ],
    ),
    c(
        Kind::New,
        [
            "Roll snowballs, stack snowmen and dress them up from the style card.",
            "雪玉を転がして雪だるまを作り、スタイルカードで着せ替えができます。",
            "Haz bolas de nieve, apila muñecos y vístelos desde la tarjeta de estilo.",
            "Rolle Schneebälle, baue Schneemänner und kleide sie mit der Stilkarte ein.",
            "Roulez des boules de neige, empilez des bonshommes et habillez-les avec la carte de style.",
            "눈덩이를 굴려 눈사람을 쌓고 스타일 카드로 꾸며 보세요.",
            "Катайте снежки, лепите снеговиков и наряжайте их карточкой стиля.",
            "Kartopu yuvarla, kardan adamlar yap ve onları stil kartından giydir.",
            "Қартоп домалат, аққала жаса және оны стиль картасынан киіндір.",
        ],
    ),
    c(
        Kind::New,
        [
            "Plant and decorate trees, and hang lights, baubles and more anywhere on the desktop.",
            "木を植えて飾り付け、ライトやオーナメントをデスクトップのどこにでも吊るせます。",
            "Planta y decora árboles, y cuelga luces, bolas y más en cualquier parte del escritorio.",
            "Pflanze und schmücke Bäume und hänge Lichter, Kugeln und mehr überall auf den Desktop.",
            "Plantez et décorez des sapins, accrochez guirlandes et boules où vous voulez sur le bureau.",
            "나무를 심어 꾸미고 조명과 장식을 바탕화면 어디든 걸어 보세요.",
            "Сажайте и украшайте ёлки, развешивайте гирлянды и шары где угодно на рабочем столе.",
            "Ağaç dik ve süsle; ışıkları, topları ve daha fazlasını masaüstünde istediğin yere as.",
            "Шырша отырғызып безендір, шамдар мен шарларды жұмыс үстелінің кез келген жеріне іл.",
        ],
    ),
    c(
        Kind::New,
        [
            "Visitors drop by: Santa with a daily gift, the snowplough, the yeti, snowman fights and a little toy train.",
            "サンタ（毎日のプレゼント）、除雪車、イエティ、雪だるま合戦、おもちゃの電車が遊びに来ます。",
            "Llegan visitas: Santa con un regalo diario, la quitanieves, el yeti, peleas de muñecos y un tren de juguete.",
            "Besuch kommt vorbei: der Weihnachtsmann mit Tagesgeschenk, Schneepflug, Yeti, Schneemann-Kämpfe und ein Spielzeugzug.",
            "Des visiteurs passent : le Père Noël et son cadeau du jour, le chasse-neige, le yéti, des combats de bonshommes et un petit train.",
            "산타(매일 선물), 제설차, 예티, 눈사람 싸움, 장난감 기차가 찾아와요.",
            "Приходят гости: Санта с подарком дня, снегоуборщик, йети, бои снеговиков и игрушечный поезд.",
            "Ziyaretçiler uğrar: günlük hediyesiyle Noel Baba, kar küreme aracı, yeti, kardan adam savaşları ve küçük bir oyuncak tren.",
            "Қонақтар келеді: күнделікті сыйлығымен Аяз Ата, қар тазалағыш, йети, аққалалар шайқасы және кішкентай ойыншық пойыз.",
        ],
    ),
    c(
        Kind::New,
        [
            "Wallpapers that change with the time of day.",
            "時間帯で変わる壁紙。",
            "Fondos que cambian con la hora del día.",
            "Hintergründe, die sich mit der Tageszeit ändern.",
            "Des fonds d’écran qui changent au fil de la journée.",
            "하루 시간에 따라 바뀌는 배경화면.",
            "Обои, меняющиеся в течение дня.",
            "Günün saatine göre değişen duvar kâğıtları.",
            "Тәулік мезгіліне қарай өзгеретін тұсқағаздар.",
        ],
    ),
    c(
        Kind::New,
        [
            "Seven languages, a settings window, and a tray menu with everything in reach.",
            "七つの言語、設定ウィンドウ、すべてに手が届くトレイメニュー。",
            "Siete idiomas, una ventana de ajustes y un menú de bandeja con todo a mano.",
            "Sieben Sprachen, ein Einstellungsfenster und ein Tray-Menü mit allem in Reichweite.",
            "Sept langues, une fenêtre de réglages et un menu de zone de notification à portée de main.",
            "일곱 가지 언어, 설정 창, 모든 것이 손닿는 트레이 메뉴.",
            "Семь языков, окно настроек и меню в трее со всем под рукой.",
            "Yedi dil, bir ayarlar penceresi ve her şeyin elinin altında olduğu bir menü.",
            "Жеті тіл, баптаулар терезесі және бәрі қол астында тұратын мәзір.",
        ],
    ),
    c(
        Kind::Improved,
        [
            "Weather pauses on battery and stays out of the way of fullscreen apps.",
            "バッテリー駆動時は一時停止し、全画面アプリの邪魔をしません。",
            "El clima se pausa con batería y no estorba a las apps a pantalla completa.",
            "Das Wetter pausiert im Akkubetrieb und stört keine Vollbild-Apps.",
            "La météo se met en pause sur batterie et ne gêne pas les applis plein écran.",
            "배터리 사용 중에는 멈추고 전체 화면 앱을 방해하지 않아요.",
            "На батарее погода приостанавливается и не мешает полноэкранным приложениям.",
            "Pille çalışırken hava duraklar ve tam ekran uygulamalara engel olmaz.",
            "Батареяда ауа райы кідіреді және толық экранды қолданбаларға кедергі жасамайды.",
        ],
    ),
];

/// Every release users notice has an entry; small ones share the entry of
/// the last of them (1.3.1 is in 1.3.2, 1.1.0 to 1.1.3 are in 1.1.4).
static RELEASES: [Release; 6] = [
    Release { number: "1.3.3", date: "2026-12-23", changes: &V1_3_3 },
    Release { number: "1.3.2", date: "2026-12-23", changes: &V1_3_2 },
    Release { number: "1.3.0", date: "2026-12-04", changes: &V1_3_0 },
    Release { number: "1.2.0", date: "2026-11-18", changes: &V1_2_0 },
    Release { number: "1.1.4", date: "2026-11-18", changes: &V1_1_4 },
    Release { number: "0.1.0", date: "2026-11-17", changes: &V0_1_0 },
];

/// All releases, newest first.
pub fn releases() -> &'static [Release] {
    &RELEASES
}

/// Number of the latest release.
pub fn latest() -> &'static str {
    RELEASES[0].number
}

/// True when the stored `seenChangelog` differs from the latest release.
pub fn unseen(seen: Option<&str>) -> bool {
    seen != Some(latest())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fp_core::version::is_newer;

    #[test]
    fn unseen_and_latest() {
        assert_eq!(latest(), releases()[0].number);
        assert!(unseen(None));
        assert!(unseen(Some("0.1.0")));
        assert!(!unseen(Some(latest())));
    }

    /// The release job bumps the version by itself and runs no tests, so a
    /// release without an entry still ships. A patch release may go without
    /// one; after a bigger one the next CI run fails here until it is written.
    #[test]
    fn the_app_version_has_an_entry() {
        let v = concat!(env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR"), ".0");
        assert!(!is_newer(v, latest()), "write the What's new entry for {v} (the newest is {})", latest());
        for pair in releases().windows(2) {
            assert!(is_newer(pair[0].number, pair[1].number), "{} is out of order", pair[0].number);
        }
    }

    #[test]
    fn every_text_exists_in_every_language() {
        for r in releases() {
            assert!(!r.changes.is_empty());
            for ch in r.changes {
                for l in Lang::ALL {
                    assert!(!ch.text(l).is_empty());
                }
            }
        }
    }

    #[test]
    fn dates_format_in_every_language() {
        for l in Lang::ALL {
            let s = fp_text::format_date(l, releases()[0].date);
            assert!(s.contains("2026"), "{s}");
        }
    }

    #[test]
    fn sorted_is_stable_by_kind() {
        static C: [Change; 4] = [
            c(Kind::Fixed, ["f", "", "", "", "", "", "", "", ""]),
            c(Kind::New, ["n1", "", "", "", "", "", "", "", ""]),
            c(Kind::Improved, ["i", "", "", "", "", "", "", "", ""]),
            c(Kind::New, ["n2", "", "", "", "", "", "", "", ""]),
        ];
        let r = Release { number: "9", date: "2026-01-01", changes: &C };
        let t: Vec<_> = r.sorted().iter().map(|x| x.text(Lang::De)).collect();
        assert_eq!(t, ["n1", "n2", "i", "f"]);
    }

    #[test]
    fn kind_labels_and_colours() {
        assert_eq!(Kind::New.color(), 0x73B2FF);
        assert_eq!(Kind::Improved.color(), 0x66D18C);
        assert_eq!(Kind::Fixed.color(), 0xFFB259);
        for k in [Kind::New, Kind::Improved, Kind::Fixed] {
            assert!(!k.label(Lang::En).is_empty());
        }
    }
}
