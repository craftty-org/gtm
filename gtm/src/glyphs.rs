#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconFont {
    #[default]
    Spotify,
    Lineto,
}

impl IconFont {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "lineto" | "line" => Self::Lineto,
            _ => Self::Spotify,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Spotify => "spotify",
            Self::Lineto => "lineto",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GlyphSet {
    pub play: &'static str,
    pub pause: &'static str,
    pub next: &'static str,
    pub prev: &'static str,
    pub shuffle: &'static str,
    pub repeat: &'static str,
    pub repeat_one: &'static str,
    pub volume: &'static str,
    pub mute: &'static str,
    pub music: &'static str,
    pub queue: &'static str,
    pub search: &'static str,
    pub heart: &'static str,
    pub heart_empty: &'static str,
    pub download: &'static str,
    pub radio: &'static str,
    pub podcast: &'static str,
    pub playlist: &'static str,
    pub artist: &'static str,
    pub album: &'static str,
    pub folder: &'static str,
    pub settings: &'static str,
    pub spotify: &'static str,
    pub youtube: &'static str,
}

pub const SPOTIFY: GlyphSet = GlyphSet {
    play: "▶",
    pause: "⏸",
    next: "⏭",
    prev: "⏮",
    shuffle: "🔀",
    repeat: "🔁",
    repeat_one: "🔂",
    volume: "🔊",
    mute: "🔇",
    music: "♫",
    queue: "≡",
    search: "⌕",
    heart: "♥",
    heart_empty: "♡",
    download: "⇩",
    radio: "◉",
    podcast: "◎",
    playlist: "☰",
    artist: "☺",
    album: "◔",
    folder: "▣",
    settings: "⚙",
    spotify: "●",
    youtube: "▶",
};

pub const LINETO: GlyphSet = GlyphSet {
    play: "►",
    pause: "❚❚",
    next: "»",
    prev: "«",
    shuffle: "⤮",
    repeat: "↻",
    repeat_one: "↺",
    volume: "♪",
    mute: "ø",
    music: "♪",
    queue: "≣",
    search: "/",
    heart: "❤",
    heart_empty: "♡",
    download: "↓",
    radio: "◍",
    podcast: "◌",
    playlist: "▤",
    artist: "⚇",
    album: "◑",
    folder: "▥",
    settings: "⚒",
    spotify: "◉",
    youtube: "▷",
};

pub fn set(font: IconFont) -> &'static GlyphSet {
    match font {
        IconFont::Spotify => &SPOTIFY,
        IconFont::Lineto => &LINETO,
    }
}
