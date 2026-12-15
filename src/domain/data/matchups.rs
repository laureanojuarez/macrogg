use crate::domain::models::Role;

pub const HEAVY_HEALERS: &[&str] = &[
    "aatrox", "soraka", "warwick", "drmundo", "vladimir", "sylas", "briar", "swain", "zac",
    "kayn", "yuumi", "fiora", "olaf", "illaoi", "darius", "sona", "nami", "senna", "nilah",
];

pub const HEAVY_CC_CHAMPS: &[&str] = &[
    "nautilus", "leona", "amumu", "sejuani", "lissandra", "morgana", "lux", "thresh", "alistar",
    "rell", "maokai", "zac", "ashe", "varus", "twistedfate", "galio", "malzahar", "skarner",
    "braum", "rakan", "neeko", "veigar", "annie", "pantheon", "vi", "kennen", "ornn", "udyr",
];

pub const HEAVY_SHIELDERS: &[&str] = &[
    "lulu", "janna", "karma", "ivern", "tahmkench", "shen", "sett", "orianna", "nautilus",
    "milio", "lux", "seraphine", "riven", "mordekaiser", "yone", "yasuo", "viktor",
];

pub const RANGED_POKE_CHAMPS: &[&str] = &[
    "lux", "xerath", "velkoz", "hwei", "jayce", "teemo", "kennen", "quinn", "vayne", "caitlyn",
    "ezreal", "varus", "ashe", "syndra", "orianna", "viktor", "karma", "brand", "zyra", "ziggs",
    "mel", "aurora", "corki", "smolder", "jhin", "senna", "missfortune", "sivir", "gnar", "kayle",
];

pub const MELEE_BURST_CHAMPS: &[&str] = &[
    "zed", "talon", "qiyana", "fizz", "akali", "katarina", "ekko", "yasuo", "yone", "riven",
    "renekton", "pantheon", "darius", "sett", "irelia", "camille", "jax", "fiora", "briar",
    "khazix", "rengar", "pyke", "ambessa", "naafiri", "leblanc", "sylas", "diana", "wukong",
];

pub const ROLE_TOP: &[&str] = &[
    "aatrox", "ambessa", "camille", "chogath", "darius", "drmundo", "fiora", "gangplank", "garen",
    "gnar", "gragas", "gwen", "illaoi", "irelia", "jax", "jayce", "kayle", "kennen", "kled",
    "ksante", "malphite", "mordekaiser", "nasus", "olaf", "ornn", "pantheon", "poppy", "quinn",
    "renekton", "riven", "rumble", "sett", "shen", "singed", "sion", "teemo", "trundle",
    "tryndamere", "urgot", "vayne", "volibear", "warwick", "wukong", "yasuo", "yone", "yorick",
];

pub const ROLE_JUNGLE: &[&str] = &[
    "amumu", "belveth", "briar", "diana", "ekko", "elise", "evelynn", "fiddlesticks", "gragas",
    "graves", "gwen", "hecarim", "ivern", "jarvaniv", "jax", "karthus", "kayn", "khazix",
    "kindred", "leesin", "lillia", "maokai", "masteryi", "nidalee", "nocturne", "nunu", "pantheon",
    "poppy", "rammus", "reksai", "rengar", "sejuani", "shaco", "shyvana", "skarner", "taliyah",
    "trundle", "udyr", "vi", "viego", "volibear", "warwick", "wukong", "xinzhao", "zac", "zed",
];

pub const ROLE_MID: &[&str] = &[
    "ahri", "akali", "anivia", "annie", "aurelionsol", "aurora", "azir", "brand", "cassiopeia",
    "corki", "diana", "ekko", "fizz", "galio", "hwei", "irelia", "kassadin", "katarina", "leblanc",
    "lissandra", "lux", "malzahar", "mel", "naafiri", "neeko", "orianna", "pantheon", "qiyana",
    "ryze", "smolder", "sylas", "syndra", "taliyah", "talon", "twistedfate", "veigar", "velkoz",
    "vex", "viktor", "vladimir", "xerath", "yasuo", "yone", "zed", "ziggs", "zoe",
];

pub const ROLE_BOT: &[&str] = &[
    "aphelios", "ashe", "caitlyn", "corki", "draven", "ezreal", "jhin", "jinx", "kaisa", "kalista",
    "kogmaw", "lucian", "missfortune", "nilah", "samira", "senna", "sivir", "smolder", "tristana",
    "twitch", "varus", "vayne", "xayah", "yunara", "zeri", "ziggs",
];

pub const ROLE_SUPPORT: &[&str] = &[
    "alistar", "bard", "blitzcrank", "brand", "braum", "janna", "karma", "leona", "lulu", "lux",
    "maokai", "milio", "morgana", "nami", "nautilus", "neeko", "pantheon", "poppy", "pyke",
    "rakan", "rell", "renata", "senna", "seraphine", "sona", "soraka", "swain", "tahmkench",
    "taric", "thresh", "velkoz", "xerath", "yuumi", "zilean", "zyra",
];

pub fn role_roster(role: Role) -> &'static [&'static str] {
    match role {
        Role::Top => ROLE_TOP,
        Role::Jungle => ROLE_JUNGLE,
        Role::Mid => ROLE_MID,
        Role::Bot => ROLE_BOT,
        Role::Support => ROLE_SUPPORT,
    }
}

pub const DIRECT_COUNTERS: &[(&str, &[&str])] = &[
    // --- TOP ---
    ("darius", &["quinn", "vayne", "kayle", "kennen", "yorick", "jax", "wukong"]),
    ("aatrox", &["irelia", "fiora", "kled", "camille", "malphite", "vayne"]),
    ("garen", &["camille", "kayle", "quinn", "darius", "mordekaiser", "vayne", "gnar"]),
    ("teemo", &["malphite", "ornn", "mordekaiser", "yorick", "olaf", "rumble", "sion"]),
    ("mordekaiser", &["fiora", "olaf", "vayne", "warwick", "gangplank", "jax", "trundle"]),
    ("sett", &["volibear", "jax", "mordekaiser", "quinn", "kennen", "renekton", "malphite"]),
    ("irelia", &["jax", "warwick", "sett", "volibear", "malphite", "poppy", "renekton"]),
    ("jax", &["malphite", "gragas", "garen", "kennen", "poppy", "pantheon", "jayce"]),
    ("fiora", &["malphite", "poppy", "warwick", "kennen", "quinn", "renekton", "jax"]),
    ("camille", &["jax", "renekton", "darius", "poppy", "mordekaiser", "teemo"]),
    ("riven", &["renekton", "poppy", "malphite", "quinn", "kennen", "volibear", "garen"]),
    ("renekton", &["quinn", "illaoi", "kennen", "garen", "jax", "volibear", "ornn"]),
    ("illaoi", &["mordekaiser", "yorick", "vayne", "gwen", "kayle", "quinn", "tryndamere"]),
    ("ornn", &["fiora", "gwen", "camille", "vayne", "darius", "illaoi", "mordekaiser"]),
    ("malphite", &["sylas", "mordekaiser", "gwen", "ornn", "drmundo", "sion", "rumble"]),
    ("drmundo", &["gwen", "fiora", "vayne", "aatrox", "irelia", "trundle", "darius"]),
    ("nasus", &["darius", "garen", "jax", "camille", "olaf", "vayne", "quinn"]),
    ("ambessa", &["renekton", "poppy", "warwick", "jax", "darius", "malphite"]),
    // --- JUNGLE ---
    ("briar", &["jax", "rammus", "amumu", "warwick", "nocturne", "poppy", "vi"]),
    ("masteryi", &["rammus", "jax", "amumu", "vi", "warwick", "pantheon", "nocturne"]),
    ("leesin", &["warwick", "volibear", "nocturne", "amumu", "zac", "poppy", "reksai"]),
    ("viego", &["rammus", "jax", "warwick", "amumu", "kindred", "poppy", "volibear"]),
    ("khazix", &["rammus", "warwick", "vi", "amumu", "elise", "poppy", "reksai"]),
    ("rengar", &["rammus", "warwick", "poppy", "vi", "amumu", "volibear", "jax"]),
    ("kayn", &["warwick", "poppy", "kindred", "nocturne", "vi", "masteryi", "graves"]),
    ("hecarim", &["warwick", "nocturne", "trundle", "poppy", "kindred", "udyr", "amumu"]),
    ("amumu", &["lillia", "gwen", "kindred", "trundle", "nocturne", "belveth", "udyr"]),
    ("zac", &["poppy", "lillia", "kindred", "trundle", "belveth", "vi", "gwen"]),
    ("sejuani", &["trundle", "lillia", "gwen", "kindred", "udyr", "belveth"]),
    ("graves", &["amumu", "lillia", "evelynn", "elise", "diana", "rammus", "ekko"]),
    ("nocturne", &["rammus", "warwick", "amumu", "jax", "volibear", "poppy", "udyr"]),
    ("shaco", &["reksai", "warwick", "amumu", "lillia", "nocturne", "volibear", "graves"]),
    ("warwick", &["lillia", "kindred", "jax", "graves", "olaf", "trundle", "udyr"]),
    ("evelynn", &["reksai", "warwick", "nocturne", "kindred", "leesin", "vi"]),
    // --- MID ---
    ("zed", &["lissandra", "malphite", "pantheon", "diana", "ekko", "ahri", "galio"]),
    ("yasuo", &["vex", "pantheon", "annie", "lissandra", "renekton", "malzahar", "akali"]),
    ("yone", &["vex", "pantheon", "renekton", "annie", "lissandra", "akali", "zed"]),
    ("ahri", &["yasuo", "kassadin", "annie", "syndra", "malzahar", "vex", "lissandra"]),
    ("lux", &["fizz", "zed", "ekko", "kassadin", "yasuo", "katarina", "diana"]),
    ("xerath", &["fizz", "zed", "ekko", "kassadin", "ahri", "yasuo", "diana"]),
    ("katarina", &["kassadin", "pantheon", "lissandra", "diana", "galio", "annie", "vex"]),
    ("fizz", &["lissandra", "galio", "diana", "pantheon", "kassadin", "malzahar", "sylas"]),
    ("akali", &["galio", "vex", "lissandra", "malzahar", "pantheon", "annie", "twistedfate"]),
    ("sylas", &["cassiopeia", "vex", "pantheon", "ahri", "malzahar", "lissandra", "leblanc"]),
    ("syndra", &["fizz", "ekko", "zed", "kassadin", "diana", "xerath", "galio"]),
    ("orianna", &["fizz", "ekko", "zed", "kassadin", "syndra", "xerath", "leblanc"]),
    ("viktor", &["fizz", "kassadin", "ekko", "zed", "xerath", "diana", "sylas"]),
    ("leblanc", &["lissandra", "galio", "vex", "malzahar", "kassadin", "annie", "diana"]),
    ("talon", &["pantheon", "lissandra", "diana", "galio", "annie", "vex", "ekko"]),
    ("veigar", &["fizz", "kassadin", "katarina", "zed", "ekko", "xerath", "syndra"]),
    ("malzahar", &["syndra", "orianna", "viktor", "xerath", "lux", "galio", "hwei"]),
    // --- BOT ---
    ("jinx", &["draven", "lucian", "caitlyn", "tristana", "samira", "ashe", "missfortune"]),
    ("caitlyn", &["ashe", "jhin", "sivir", "varus", "missfortune", "ezreal", "ziggs"]),
    ("kaisa", &["caitlyn", "draven", "missfortune", "ashe", "kogmaw", "varus", "jinx"]),
    ("vayne", &["caitlyn", "draven", "missfortune", "ashe", "varus", "tristana", "jhin"]),
    ("ezreal", &["sivir", "draven", "kaisa", "vayne", "kalista", "lucian", "tristana"]),
    ("jhin", &["tristana", "lucian", "twitch", "kaisa", "sivir", "draven", "samira"]),
    ("samira", &["caitlyn", "nilah", "missfortune", "ashe", "xayah", "draven", "varus"]),
    ("missfortune", &["tristana", "draven", "samira", "lucian", "caitlyn", "yasuo", "sivir"]),
    ("draven", &["caitlyn", "ashe", "varus", "jhin", "nilah", "xayah", "sivir"]),
    ("ashe", &["tristana", "lucian", "sivir", "samira", "draven", "ezreal", "missfortune"]),
    // --- SUPPORT ---
    ("thresh", &["morgana", "braum", "alistar", "taric", "janna", "rell", "zyra"]),
    ("nautilus", &["morgana", "braum", "alistar", "taric", "rell", "janna", "tahmkench"]),
    ("leona", &["morgana", "alistar", "braum", "janna", "thresh", "poppy", "taric"]),
    ("blitzcrank", &["morgana", "alistar", "leona", "nautilus", "braum", "taric", "rell"]),
    ("lulu", &["blitzcrank", "nautilus", "pyke", "leona", "brand", "xerath", "zyra"]),
    ("nami", &["blitzcrank", "nautilus", "pyke", "leona", "thresh", "brand", "zyra"]),
    ("janna", &["blitzcrank", "nautilus", "sona", "nami", "xerath", "brand", "senna"]),
    ("soraka", &["blitzcrank", "nautilus", "pyke", "leona", "thresh", "brand", "zyra"]),
    ("pyke", &["morgana", "nautilus", "leona", "alistar", "rakan", "lulu", "poppy"]),
    ("morgana", &["karma", "zyra", "brand", "senna", "velkoz", "xerath", "lux"]),
    ("lux", &["blitzcrank", "nautilus", "pyke", "leona", "rakan", "thresh", "morgana"]),
    ("brand", &["blitzcrank", "nautilus", "leona", "pyke", "xerath", "velkoz", "nami"]),
];

pub const TANK_SHREDDERS: &[&str] = &[
    "fiora", "gwen", "vayne", "kogmaw", "lillia", "trundle", "brand", "darius", "mordekaiser",
    "varus", "masteryi", "belveth", "camille", "cassiopeia", "velkoz", "vi", "amumu", "kaisa",
];

pub const ANTI_AD_SPECIALISTS: &[&str] = &[
    "malphite", "rammus", "ornn", "sejuani", "braum", "poppy", "taric", "amumu", "ksante",
    "shen", "leona", "nautilus", "alistar", "jax", "nilah",
];

pub const ANTI_AP_SPECIALISTS: &[&str] = &[
    "galio", "kassadin", "drmundo", "maokai", "ornn", "sylas", "zac", "amumu", "kaisa", "morgana",
];

pub const ANTI_DIVE_PEEL: &[&str] = &[
    "lissandra", "poppy", "vex", "lulu", "braum", "janna", "alistar", "xayah", "pantheon",
    "taric", "malzahar", "annie", "morgana", "tahmkench", "gragas", "maokai",
];

pub const ENGAGE_FRONTLINE: &[&str] = &[
    "ornn", "malphite", "amumu", "sejuani", "zac", "jarvaniv", "vi", "maokai", "nautilus",
    "leona", "rell", "alistar", "rakan", "thresh", "sion", "shen", "ksante", "galio", "lissandra",
    "volibear", "wukong", "hecarim", "skarner", "poppy", "sett", "aatrox", "briar", "warwick",
];

pub const HARD_CC_BRINGERS: &[&str] = &[
    "amumu", "sejuani", "nautilus", "leona", "thresh", "alistar", "rell", "lissandra", "annie",
    "malzahar", "galio", "vex", "pantheon", "vi", "maokai", "zac", "ornn", "morgana", "lux",
    "ashe", "varus", "braum", "rakan", "neeko", "twistedfate", "skarner", "poppy", "syndra",
];
