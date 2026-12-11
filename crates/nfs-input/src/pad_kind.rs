/// PORT-DEVIATION D64: which icon set a pad's menu icons take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PadKind {
    /// letters A B X Y; Start, View, LB, RB (Xbox pads, and the standard pads SDL has no brand for)
    #[default]
    Xbox,
    /// cross, circle, square, triangle; Options, Share, L1, R1 (PS3 / PS4 / PS5)
    PlayStation,
    /// letters by the labels SDL reports; + and − , L, R (Switch Pro, Joy-Cons, GameCube)
    Nintendo,
}

impl PadKind {
    /// The kind named by `NFS_PAD_KIND` (TEST GLUE): `xbox`, `ps`, `nintendo`.
    pub fn from_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "xbox" => Some(Self::Xbox),
            "ps" | "playstation" => Some(Self::PlayStation),
            "nintendo" | "switch" => Some(Self::Nintendo),
            _ => None,
        }
    }
}
