//! Pure-Rust multi-zone JRPG world model: Village (Lantern Courtyard, Hearth Square,
//! Clockwork Mod Forge, Excuses Garden) + Grand Grimoire Library (all 12 skill family alcoves),
//! NPC dialogue scripts, fast-travel warps, collision, fade transitions, and persistent Codex.

use atelier_core::model::categories;

use super::atlas::Outfit;

pub const MOD_SLUGS: [&str; 7] = [
    "climb", "watch", "orders", "claim", "rest", "meter", "moves",
];

pub const MOD_LABELS: [&str; 7] = [
    "climb", "watch", "orders", "claim", "rest", "meter", "moves",
];

pub const MOD_SUMMARIES: [&str; 7] = [
    "Runs a loop until your real check passes.",
    "Watches long commands and reports exit facts.",
    "Tracks standing orders across sessions.",
    "Coordinates exclusive edits across agents.",
    "Pauses and resumes work without losing context.",
    "Measures tool budgets and context pressure.",
    "Closes a run with a report and one next move.",
];

/// Matches `--graph-cat-1..12` in dark (`crust`) mode so crystals match the Grimoire & /graph/.
pub const FAMILY_COLORS: [[f32; 3]; 12] = [
    [0.784, 0.388, 0.365], // 1  UI and design
    [0.000, 0.608, 0.671], // 2  Judgment and meta
    [0.929, 0.588, 0.345], // 3  Planning and delegation
    [0.678, 0.412, 0.694], // 4  Reading code
    [0.196, 0.784, 0.663], // 5  Landing changes
    [0.706, 0.612, 0.969], // 6  Testing
    [0.667, 0.494, 0.000], // 7  Debugging and performance
    [0.290, 0.729, 0.957], // 8  Designing systems
    [0.671, 0.718, 0.310], // 9  Security (defensive)
    [0.933, 0.541, 0.698], // 10 Finishing and proving
    [0.306, 0.604, 0.322], // 11 Communicating
    [0.373, 0.514, 0.831], // 12 Environment and tooling
];

pub const FAMILY_SHORT_LABELS: [&str; 12] = [
    "UI & Design",
    "Judgment",
    "Planning",
    "Reading Code",
    "Landing",
    "Testing",
    "Debugging",
    "Systems",
    "Security",
    "Finishing",
    "Communicating",
    "Tooling",
];

pub const MOD_COLORS: [[f32; 3]; 7] = [
    [0.953, 0.702, 0.298], // climb — warm gold
    [0.290, 0.729, 0.957], // watch — sky cyan
    [0.929, 0.588, 0.345], // orders — amber orange
    [0.196, 0.784, 0.663], // claim — jade teal
    [0.706, 0.612, 0.969], // rest — lavender
    [0.671, 0.718, 0.310], // meter — mossy lime
    [0.933, 0.541, 0.698], // moves — blossom pink
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapId {
    Village,
    Library,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum District {
    Courtyard = 0,
    HearthSquare = 1,
    ModForge = 2,
    ExcusesGarden = 3,
    GrandLibrary = 4,
}

impl District {
    pub fn name(self) -> &'static str {
        match self {
            Self::Courtyard => "Lantern Courtyard",
            Self::HearthSquare => "Hearth Square",
            Self::ModForge => "Clockwork Mod Forge",
            Self::ExcusesGarden => "Excuses Garden",
            Self::GrandLibrary => "Grand Grimoire Library",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Courtyard => "The Atelier Plaza",
            Self::HearthSquare => "Fresh Updates & Install Desk",
            Self::ModForge => "7 Harness Mods & Climb Steps",
            Self::ExcusesGarden => "Red Flags & Baker Wardrobe",
            Self::GrandLibrary => "104 Skills · 12 Families",
        }
    }

    pub fn bit(self) -> u8 {
        1 << (self as u8)
    }

    pub fn from_pos(map: MapId, x: f32, z: f32) -> Self {
        match map {
            MapId::Library => Self::GrandLibrary,
            MapId::Village => {
                if z >= 4.5 {
                    Self::ExcusesGarden
                } else if x <= -4.4 {
                    Self::HearthSquare
                } else if x >= 4.9 {
                    Self::ModForge
                } else {
                    Self::Courtyard
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcId {
    Master,
    Pip,
    Cog,
    Karen,
    Sage,
}

impl NpcId {
    #[allow(dead_code)]
    pub fn name(self) -> &'static str {
        match self {
            Self::Master => "Master TBaguette",
            Self::Pip => "Apprentice Pip",
            Self::Cog => "Blacksmith Cog",
            Self::Karen => "Scribe Karen",
            Self::Sage => "Archivist Sage",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interactable {
    Cat,
    EnterLibrary,
    ExitLibrary,
    CrumbSigil,
    HearthBoard,
    InstallCounter,
    ExcusesBoard,
    WardrobeChest,
    WorldMap,
    Npc(NpcId),
    FamilyShelf(usize),
    ModPedestal(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarpTarget {
    pub map: MapId,
    pub x: f32,
    pub z: f32,
    pub facing_right: bool,
}

pub const WARP_COURTYARD: WarpTarget = WarpTarget { map: MapId::Village, x: 0.9, z: 1.5, facing_right: false };
pub const WARP_DOOR_OUT: WarpTarget = WarpTarget { map: MapId::Village, x: 0.65, z: -2.4, facing_right: false };
pub const WARP_HEARTH: WarpTarget = WarpTarget { map: MapId::Village, x: -7.2, z: 1.0, facing_right: false };
pub const WARP_INSTALL: WarpTarget = WarpTarget { map: MapId::Village, x: -7.8, z: 3.1, facing_right: false };
pub const WARP_FORGE: WarpTarget = WarpTarget { map: MapId::Village, x: 6.8, z: 0.9, facing_right: true };
pub const WARP_GARDEN: WarpTarget = WarpTarget { map: MapId::Village, x: 0.2, z: 6.8, facing_right: false };
pub const WARP_LIBRARY: WarpTarget = WarpTarget { map: MapId::Library, x: 0.0, z: 5.0, facing_right: false };

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub min_x: f32,
    pub max_x: f32,
    pub min_z: f32,
    pub max_z: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub id: Interactable,
    pub x: f32,
    pub z: f32,
    pub approach_x: f32,
    pub approach_z: f32,
    pub radius: f32,
    pub label: &'static str,
    pub prompt: &'static str,
    pub marker_y: f32,
}

/// Family bookshelf position inside `MapId::Library` (index `0..12`).
pub const fn shelf_pos(i: usize) -> (f32, f32, f32, f32) {
    // Returns (shelf_cx, shelf_cz, approach_x, approach_z)
    let side = if i < 6 { -1.0 } else { 1.0 };
    let row = (i % 6) as f32;
    let cx = side * 6.8;
    let cz = -4.2 + row * 1.9;
    let ax = side * 4.85;
    (cx, cz, ax, cz)
}

/// Mod pedestal position inside `MapId::Village` Mod Forge (index `0..7`).
pub const fn mod_pos(i: usize) -> (f32, f32, f32, f32) {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    if i == 6 {
        // Crown pedestal at the top of the climb steps ("moves")
        (10.1, -3.5, 9.0, -2.5)
    } else {
        let cx = 8.4 + col * 1.95;
        let cz = -1.6 + row * 2.55;
        (cx, cz, cx - 1.1, cz + 0.85)
    }
}

pub const VILLAGE_BOUNDS: (f32, f32, f32, f32) = (-12.8, 12.6, -5.2, 10.2);
pub const LIBRARY_BOUNDS: (f32, f32, f32, f32) = (-9.0, 9.0, -5.4, 7.2);

pub const VILLAGE_OBSTACLES: &[Obstacle] = &[
    // Atelier Cottage footprint
    Obstacle { min_x: -4.2, max_x: 5.2, min_z: -7.5, max_z: -3.9 },
    // Hearth Brick Oven
    Obstacle { min_x: -11.9, max_x: -9.5, min_z: -1.9, max_z: 0.4 },
    // Hearth Notice Board
    Obstacle { min_x: -11.0, max_x: -9.4, min_z: -3.8, max_z: -2.9 },
    // Install Scroll Counter
    Obstacle { min_x: -9.6, max_x: -7.6, min_z: 3.6, max_z: 4.5 },
    // Bread Barrel near oven
    Obstacle { min_x: -9.3, max_x: -8.3, min_z: 0.8, max_z: 1.7 },
    // Bench outside cottage
    Obstacle { min_x: -1.8, max_x: -0.1, min_z: -3.95, max_z: -3.2 },
    // Excuses Board
    Obstacle { min_x: -0.9, max_x: 1.3, min_z: 8.4, max_z: 9.2 },
    // Wardrobe Chest
    Obstacle { min_x: -4.5, max_x: -3.3, min_z: 7.3, max_z: 8.1 },
    // Mod pedestal bases (small tight boxes so player walks smoothly between them)
    Obstacle { min_x: 7.9, max_x: 8.9, min_z: -2.1, max_z: -1.1 },
    Obstacle { min_x: 9.85, max_x: 10.85, min_z: -2.1, max_z: -1.1 },
    Obstacle { min_x: 11.8, max_x: 12.8, min_z: -2.1, max_z: -1.1 },
    Obstacle { min_x: 7.9, max_x: 8.9, min_z: 0.45, max_z: 1.45 },
    Obstacle { min_x: 9.85, max_x: 10.85, min_z: 0.45, max_z: 1.45 },
    Obstacle { min_x: 11.8, max_x: 12.8, min_z: 0.45, max_z: 1.45 },
    Obstacle { min_x: 9.6, max_x: 10.6, min_z: -4.0, max_z: -3.0 },
];

pub fn library_obstacles() -> Vec<Obstacle> {
    let mut obs = vec![
        // Central Archivist Desk
        Obstacle { min_x: -1.5, max_x: 1.5, min_z: -3.6, max_z: -2.5 },
        // Back wall margin
        Obstacle { min_x: -10.0, max_x: 10.0, min_z: -6.8, max_z: -5.45 },
    ];
    for i in 0..12 {
        let (sx, sz, _, _) = shelf_pos(i);
        obs.push(Obstacle {
            min_x: sx - 1.15,
            max_x: sx + 1.15,
            min_z: sz - 0.55,
            max_z: sz + 0.55,
        });
    }
    obs
}

pub fn village_spots() -> Vec<Spot> {
    let mut spots = vec![
        Spot {
            id: Interactable::EnterLibrary,
            x: 0.75,
            z: -3.75,
            approach_x: 0.75,
            approach_z: -3.0,
            radius: 1.65,
            label: "Grimoire Library",
            prompt: "Enter Library",
            marker_y: 2.35,
        },
        Spot {
            id: Interactable::CrumbSigil,
            x: -0.35,
            z: -0.45,
            approach_x: -0.35,
            approach_z: -0.45,
            radius: 1.75,
            label: "The Crumb",
            prompt: "Gaze at Graph",
            marker_y: 0.85,
        },
        Spot {
            id: Interactable::Cat,
            x: 2.25,
            z: 0.95,
            approach_x: 1.4,
            approach_z: 1.2,
            radius: 1.45,
            label: "Mochi",
            prompt: "Pet Mochi",
            marker_y: 1.25,
        },
        Spot {
            id: Interactable::Npc(NpcId::Master),
            x: -2.1,
            z: -2.4,
            approach_x: -1.4,
            approach_z: -1.8,
            radius: 1.7,
            label: "Master TBaguette",
            prompt: "Talk to Master",
            marker_y: 1.95,
        },
        Spot {
            id: Interactable::WorldMap,
            x: 3.7,
            z: 3.6,
            approach_x: 2.9,
            approach_z: 3.2,
            radius: 1.5,
            label: "Signpost",
            prompt: "Open Map",
            marker_y: 1.85,
        },
        Spot {
            id: Interactable::HearthBoard,
            x: -10.2,
            z: -2.7,
            approach_x: -9.0,
            approach_z: -2.2,
            radius: 2.1,
            label: "Fresh & Notes",
            prompt: "Read Oven Board",
            marker_y: 2.3,
        },
        Spot {
            id: Interactable::Npc(NpcId::Pip),
            x: -7.5,
            z: -0.2,
            approach_x: -6.7,
            approach_z: 0.4,
            radius: 1.7,
            label: "Pip",
            prompt: "Talk to Pip",
            marker_y: 1.9,
        },
        Spot {
            id: Interactable::InstallCounter,
            x: -8.6,
            z: 3.3,
            approach_x: -8.0,
            approach_z: 2.6,
            radius: 1.85,
            label: "Install Scroll",
            prompt: "Open Workbench",
            marker_y: 1.95,
        },
        Spot {
            id: Interactable::Npc(NpcId::Cog),
            x: 6.3,
            z: 1.6,
            approach_x: 5.8,
            approach_z: 1.2,
            radius: 1.7,
            label: "Cog",
            prompt: "Talk to Cog",
            marker_y: 1.9,
        },
        Spot {
            id: Interactable::ExcusesBoard,
            x: 0.2,
            z: 8.15,
            approach_x: 0.2,
            approach_z: 7.35,
            radius: 1.9,
            label: "Excuses Board",
            prompt: "Inspect Red Flags",
            marker_y: 2.25,
        },
        Spot {
            id: Interactable::Npc(NpcId::Karen),
            x: 2.8,
            z: 7.5,
            approach_x: 2.0,
            approach_z: 7.0,
            radius: 1.7,
            label: "Scribe Karen",
            prompt: "Talk to Karen",
            marker_y: 1.95,
        },
        Spot {
            id: Interactable::WardrobeChest,
            x: -3.9,
            z: 7.2,
            approach_x: -3.0,
            approach_z: 6.7,
            radius: 1.6,
            label: "Wardrobe",
            prompt: "Open Codex & Outfits",
            marker_y: 1.35,
        },
    ];

    for (i, label) in MOD_LABELS.iter().enumerate() {
        let (mx, mz, ax, az) = mod_pos(i);
        spots.push(Spot {
            id: Interactable::ModPedestal(i),
            x: mx,
            z: mz,
            approach_x: ax,
            approach_z: az,
            radius: 1.55,
            label,
            prompt: match i {
                0 => "Inspect climb",
                1 => "Inspect watch",
                2 => "Inspect orders",
                3 => "Inspect claim",
                4 => "Inspect rest",
                5 => "Inspect meter",
                _ => "Inspect moves",
            },
            marker_y: 2.15,
        });
    }

    spots
}

pub fn library_spots() -> Vec<Spot> {
    let mut spots = vec![
        Spot {
            id: Interactable::ExitLibrary,
            x: 0.0,
            z: 6.8,
            approach_x: 0.0,
            approach_z: 6.2,
            radius: 1.5,
            label: "Courtyard Exit",
            prompt: "Step Outside",
            marker_y: 1.1,
        },
        Spot {
            id: Interactable::Npc(NpcId::Sage),
            x: 0.0,
            z: -3.85,
            approach_x: 0.0,
            approach_z: -1.75,
            radius: 2.35,
            label: "Archivist Sage",
            prompt: "Talk to Sage",
            marker_y: 2.0,
        },
    ];
    let cats = categories();
    for (i, cat) in cats.iter().enumerate() {
        let (sx, sz, ax, az) = shelf_pos(i);
        spots.push(Spot {
            id: Interactable::FamilyShelf(i),
            x: sx,
            z: sz,
            approach_x: ax,
            approach_z: az,
            radius: 2.15,
            label: cat.title,
            prompt: "Open Shelf",
            marker_y: 2.55,
        });
    }
    spots
}

pub fn spots_for(map: MapId) -> Vec<Spot> {
    match map {
        MapId::Village => village_spots(),
        MapId::Library => library_spots(),
    }
}

pub fn warp_for_family(idx: usize) -> WarpTarget {
    let (_, _, ax, az) = shelf_pos(idx.min(11));
    WarpTarget {
        map: MapId::Library,
        x: ax,
        z: az,
        facing_right: idx >= 6,
    }
}

pub fn warp_for_mod(idx: usize) -> WarpTarget {
    let (_, _, ax, az) = mod_pos(idx.min(6));
    WarpTarget {
        map: MapId::Village,
        x: ax,
        z: az,
        facing_right: true,
    }
}

pub fn collides_on(map: MapId, x: f32, z: f32) -> bool {
    let r = 0.25;
    let check = |o: &Obstacle| x + r > o.min_x && x - r < o.max_x && z + r > o.min_z && z - r < o.max_z;
    match map {
        MapId::Village => VILLAGE_OBSTACLES.iter().any(check),
        MapId::Library => library_obstacles().iter().any(|o| check(o)),
    }
}

pub fn bounds_for(map: MapId) -> (f32, f32, f32, f32) {
    match map {
        MapId::Village => VILLAGE_BOUNDS,
        MapId::Library => LIBRARY_BOUNDS,
    }
}

pub fn nearest_spot(map: MapId, x: f32, z: f32) -> Option<Spot> {
    spots_for(map)
        .into_iter()
        .filter_map(|s| {
            let d = ((x - s.x).powi(2) + (z - s.z).powi(2)).sqrt();
            (d <= s.radius).then_some((s, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(s, _)| s)
}

#[derive(Clone, Copy, Debug)]
pub enum GameAction {
    OpenGrimoire(Option<usize>),
    OpenMod(usize),
    OpenModsHub,
    OpenHearth,
    OpenInstall,
    OpenGettingStarted,
    OpenVerifyInstall,
    OpenExcuses,
    OpenCrumb,
    OpenMap,
    OpenCodex,
    Warp(WarpTarget),
    Close,
}

#[derive(Clone, Copy, Debug)]
pub struct DialogueChoice {
    pub label: &'static str,
    pub action: GameAction,
}

#[derive(Clone, Copy, Debug)]
pub struct DialogueScript {
    pub speaker: &'static str,
    pub role: &'static str,
    /// Pixel-space `(x, y, w, h)` rect inside `atelier-atlas.png` for the crisp portrait.
    pub portrait: (f64, f64, f64, f64),
    pub text: &'static str,
    pub choices: &'static [DialogueChoice],
}

pub fn dialogue_for(npc: NpcId) -> DialogueScript {
    use super::atlas::{PORTRAIT_COG, PORTRAIT_KAREN, PORTRAIT_MASTER, PORTRAIT_PIP, PORTRAIT_SAGE};
    match npc {
        NpcId::Master => DialogueScript {
            speaker: "Master TBaguette",
            role: "Head Baker of the Atelier",
            portrait: PORTRAIT_MASTER,
            text: "Welcome to the Atelier! Walk the grounds or step straight through my cottage door into the Grand Grimoire Library — all 104 skills wait on those shelves.",
            choices: &[
                DialogueChoice { label: "Enter the Library", action: GameAction::Warp(WARP_LIBRARY) },
                DialogueChoice { label: "Open Install Scroll", action: GameAction::OpenInstall },
                DialogueChoice { label: "Show World Map", action: GameAction::OpenMap },
                DialogueChoice { label: "Just wandering", action: GameAction::Close },
            ],
        },
        NpcId::Pip => DialogueScript {
            speaker: "Apprentice Pip",
            role: "Hearth & Fresh Batches",
            portrait: PORTRAIT_PIP,
            text: "Warm out of the brick oven! We track every fresh skill, release note, and update right on the Hearth Board. Need help setting up your first session?",
            choices: &[
                DialogueChoice { label: "Read Oven Board", action: GameAction::OpenHearth },
                DialogueChoice { label: "Getting Started", action: GameAction::OpenGettingStarted },
                DialogueChoice { label: "What Install Touches", action: GameAction::OpenVerifyInstall },
                DialogueChoice { label: "See you, Pip", action: GameAction::Close },
            ],
        },
        NpcId::Cog => DialogueScript {
            speaker: "Blacksmith Cog",
            role: "Keeper of the Mod Forge",
            portrait: PORTRAIT_COG,
            text: "Skills teach your agent judgment. Mods reforge the harness itself! Climb these seven pedestals to inspect each standalone plugin.",
            choices: &[
                DialogueChoice { label: "Meet All 7 Mods", action: GameAction::OpenModsHub },
                DialogueChoice { label: "Inspect climb", action: GameAction::OpenMod(0) },
                DialogueChoice { label: "Inspect moves", action: GameAction::OpenMod(6) },
                DialogueChoice { label: "Keep forging!", action: GameAction::Close },
            ],
        },
        NpcId::Karen => DialogueScript {
            speaker: "Scribe Karen",
            role: "Guardian of Red Flags",
            portrait: PORTRAIT_KAREN,
            text: "Before any agent skips a skill, it whispers an excuse. Our garden board pins every red flag beside the skill that refutes it. Care to check your stamps too?",
            choices: &[
                DialogueChoice { label: "Read Excuses Board", action: GameAction::OpenExcuses },
                DialogueChoice { label: "Codex & Outfits", action: GameAction::OpenCodex },
                DialogueChoice { label: "Back to Plaza", action: GameAction::Warp(WARP_COURTYARD) },
                DialogueChoice { label: "Carry on", action: GameAction::Close },
            ],
        },
        NpcId::Sage => DialogueScript {
            speaker: "Archivist Sage",
            role: "Grand Grimoire Curator",
            portrait: PORTRAIT_SAGE,
            text: "Twelve families, 104 bound skills, and every cross-reference humming through The Crumb outside. Choose a wing to walk to — or search the whole spellbook at once.",
            choices: &[
                DialogueChoice { label: "Search All 104 Skills", action: GameAction::OpenGrimoire(None) },
                DialogueChoice { label: "Open The Crumb", action: GameAction::OpenCrumb },
                DialogueChoice { label: "Step Outside", action: GameAction::Warp(WARP_DOOR_OUT) },
                DialogueChoice { label: "Keep browsing", action: GameAction::Close },
            ],
        },
    }
}

pub fn cat_dialogue(pets: u32) -> DialogueScript {
    let text = if pets <= 1 {
        "Mrrp! Mochi kneads the warm cobblestones and blinks at your lantern. *You earned the Cat Whisperer stamp!*"
    } else if pets % 3 == 0 {
        "Prrrr... Mochi curls tighter beside the Crumb glow and dreams of zero-warning builds."
    } else {
        "Mrrrow~ Mochi bumps your boot for another head scritch."
    };
    DialogueScript {
        speaker: "Mochi",
        role: "Courtyard Tabby",
        portrait: super::atlas::PORTRAIT_CAT,
        text,
        choices: &[
            DialogueChoice { label: "View Stamps", action: GameAction::OpenCodex },
            DialogueChoice { label: "Good kitty", action: GameAction::Close },
        ],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StampDef {
    #[allow(dead_code)]
    pub id: &'static str,
    pub title: &'static str,
    pub hint: &'static str,
}

pub const STAMPS: [StampDef; 8] = [
    StampDef { id: "first", title: "First Steps", hint: "Explore 2 Atelier districts." },
    StampDef { id: "cat", title: "Cat Whisperer", hint: "Pet Mochi in the courtyard." },
    StampDef { id: "library", title: "Library Explorer", hint: "Enter the Grand Grimoire Library." },
    StampDef { id: "scholar", title: "Atelier Scholar", hint: "Read 5 skills inside the Grimoire." },
    StampDef { id: "mod", title: "Mod Inspector", hint: "Inspect any harness mod pedestal." },
    StampDef { id: "install", title: "Ready to Bake", hint: "Copy the Atelier install scroll." },
    StampDef { id: "crumb", title: "Star Gazer", hint: "Gaze into The Crumb star-sigil." },
    StampDef { id: "excuses", title: "Curse Banisher", hint: "Read the Board of Excuses." },
];

/// Persistent player progress stored compactly in `localStorage` without serde/JSON overhead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodexState {
    pub discovered_skills: Vec<String>,
    pub discovered_mods: Vec<String>,
    pub visited_districts: u8,
    pub cat_pets: u32,
    pub install_copied: bool,
    pub crumb_gazed: bool,
    pub excuses_read: bool,
    pub outfit: Outfit,
}

impl Default for CodexState {
    fn default() -> Self {
        Self {
            discovered_skills: Vec::new(),
            discovered_mods: Vec::new(),
            visited_districts: District::Courtyard.bit(),
            cat_pets: 0,
            install_copied: false,
            crumb_gazed: false,
            excuses_read: false,
            outfit: Outfit::Pumpkin,
        }
    }
}

impl CodexState {
    pub fn mark_district(&mut self, d: District) -> bool {
        let before = self.visited_districts;
        self.visited_districts |= d.bit();
        self.visited_districts != before
    }

    pub fn mark_skill(&mut self, slug: &str) -> bool {
        if slug.is_empty() || self.discovered_skills.iter().any(|s| s == slug) {
            return false;
        }
        self.discovered_skills.push(slug.to_string());
        true
    }

    pub fn mark_mod(&mut self, slug: &str) -> bool {
        if slug.is_empty() || self.discovered_mods.iter().any(|s| s == slug) {
            return false;
        }
        self.discovered_mods.push(slug.to_string());
        true
    }

    pub fn districts_count(&self) -> u32 {
        self.visited_districts.count_ones()
    }

    pub fn stamp_unlocked(&self, index: usize) -> bool {
        match index {
            0 => self.districts_count() >= 2,
            1 => self.cat_pets > 0,
            2 => (self.visited_districts & District::GrandLibrary.bit()) != 0,
            3 => self.discovered_skills.len() >= 5,
            4 => !self.discovered_mods.is_empty(),
            5 => self.install_copied,
            6 => self.crumb_gazed,
            7 => self.excuses_read,
            _ => false,
        }
    }

    pub fn stamps_mask(&self) -> u8 {
        let mut m = 0u8;
        for i in 0..STAMPS.len() {
            if self.stamp_unlocked(i) {
                m |= 1 << i;
            }
        }
        m
    }

    pub fn stamps_count(&self) -> u32 {
        self.stamps_mask().count_ones()
    }

    pub fn encode(&self) -> String {
        let skills = self.discovered_skills.join(",");
        let mods = self.discovered_mods.join(",");
        format!(
            "v1|{}|{}|{}|{}|{}|{}|{}|{}",
            self.visited_districts,
            self.cat_pets,
            u8::from(self.install_copied),
            u8::from(self.crumb_gazed),
            u8::from(self.excuses_read),
            self.outfit as u8,
            skills,
            mods
        )
    }

    pub fn decode(raw: &str) -> Self {
        let mut st = Self::default();
        let parts: Vec<&str> = raw.split('|').collect();
        if parts.len() < 9 || parts[0] != "v1" {
            return st;
        }
        st.visited_districts = parts[1].parse().unwrap_or(District::Courtyard.bit()) | District::Courtyard.bit();
        st.cat_pets = parts[2].parse().unwrap_or(0);
        st.install_copied = parts[3] == "1";
        st.crumb_gazed = parts[4] == "1";
        st.excuses_read = parts[5] == "1";
        st.outfit = Outfit::from_u8(parts[6].parse().unwrap_or(0));
        for s in parts[7].split(',') {
            st.mark_skill(s);
        }
        for m in parts[8].split(',') {
            st.mark_mod(m);
        }
        st
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_shelves_and_mod_pedestals_match_catalog_counts() {
        assert_eq!(categories().len(), 12);
        assert_eq!(MOD_SLUGS.len(), 7);
        assert_eq!(FAMILY_COLORS.len(), 12);
        assert_eq!(MOD_COLORS.len(), 7);
        let lib = library_spots();
        let shelves = lib.iter().filter(|s| matches!(s.id, Interactable::FamilyShelf(_))).count();
        assert_eq!(shelves, 12);
        let vil = village_spots();
        let mods = vil.iter().filter(|s| matches!(s.id, Interactable::ModPedestal(_))).count();
        assert_eq!(mods, 7);
    }

    #[test]
    fn all_warps_and_spot_approaches_are_collision_free() {
        for w in [
            WARP_COURTYARD,
            WARP_DOOR_OUT,
            WARP_HEARTH,
            WARP_INSTALL,
            WARP_FORGE,
            WARP_GARDEN,
            WARP_LIBRARY,
        ] {
            let (min_x, max_x, min_z, max_z) = bounds_for(w.map);
            assert!(w.x >= min_x && w.x <= max_x && w.z >= min_z && w.z <= max_z, "{w:?}");
            assert!(!collides_on(w.map, w.x, w.z), "warp collides: {w:?}");
        }
        for map in [MapId::Village, MapId::Library] {
            let (min_x, max_x, min_z, max_z) = bounds_for(map);
            for s in spots_for(map) {
                assert!(
                    s.approach_x >= min_x && s.approach_x <= max_x && s.approach_z >= min_z && s.approach_z <= max_z,
                    "approach OOB: {map:?} {s:?}"
                );
                assert!(!collides_on(map, s.approach_x, s.approach_z), "approach collides: {map:?} {s:?}");
            }
        }
    }

    #[test]
    fn codex_round_trips_and_unlocks_stamps() {
        let mut c = CodexState::default();
        assert_eq!(c.stamps_count(), 0);
        c.mark_district(District::GrandLibrary);
        c.cat_pets = 1;
        c.install_copied = true;
        c.crumb_gazed = true;
        c.excuses_read = true;
        c.mark_mod("climb");
        c.mark_mod("climb");
        assert_eq!(c.discovered_mods.len(), 1);
        for s in ["a", "b", "c", "d", "e"] {
            c.mark_skill(s);
        }
        c.outfit = Outfit::Berry;
        assert_eq!(c.stamps_count(), 8);
        let decoded = CodexState::decode(&c.encode());
        assert_eq!(decoded, c);
    }
}
