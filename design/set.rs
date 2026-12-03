// SEED: vilka nedladdade SVG-bibliotek som ingår och i vilken prioritet.
// prio: lägre = föredras. Platta flerfärgade set före siluetter.
pub struct SetInfo { pub id: &'static str, pub kort: &'static str, pub prio: i8, pub mono: bool, pub licens: &'static str }
pub const SET: &[SetInfo] = &[
    SetInfo { id: "twemoji", kort: "tw", prio: 0, mono: false, licens: "CC-BY-4.0 Twitter/X" },
    SetInfo { id: "fluent-emoji-flat", kort: "fl", prio: 1, mono: false, licens: "MIT Microsoft" },
    SetInfo { id: "streamline-emojis", kort: "st", prio: 2, mono: false, licens: "CC-BY-4.0 Streamline" },
    SetInfo { id: "game-icons", kort: "gi", prio: 3, mono: true, licens: "CC-BY-3.0 game-icons.net" },
    SetInfo { id: "noto", kort: "no", prio: 4, mono: false, licens: "Apache-2.0 Google" },
    SetInfo { id: "fa6-solid", kort: "fa", prio: 5, mono: true, licens: "CC-BY-4.0 Font Awesome" },
    SetInfo { id: "mdi", kort: "md", prio: 6, mono: true, licens: "Apache-2.0 Material Design Icons" },
    SetInfo { id: "ph", kort: "ph", prio: 6, mono: true, licens: "MIT Phosphor" },
    SetInfo { id: "healthicons", kort: "hi", prio: 7, mono: true, licens: "MIT Healthicons" },
    // share-alike: verk som bygger på dessa ska delas under CC BY-SA 4.0. Välj bort med "licens: utan sa".
    SetInfo { id: "openmoji", kort: "om", prio: 5, mono: false, licens: "CC-BY-SA-4.0 OpenMoji" },
];
// Rutnät för normaliserade koordinater: största sidan = GRID heltalsenheter (0,2 % precision).
pub const GRID: f32 = 512.0;
