use crate::Rgba;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccentColor {
    Blue,
    Teal,
    Green,
    Yellow,
    Orange,
    Magenta,
    Purple,
    Violet,
}

impl AccentColor {
    pub fn all() -> [AccentColor; 8] {
        [
            AccentColor::Blue,
            AccentColor::Teal,
            AccentColor::Green,
            AccentColor::Yellow,
            AccentColor::Orange,
            AccentColor::Magenta,
            AccentColor::Purple,
            AccentColor::Violet,
        ]
    }
    pub fn name(&self) -> &'static str {
        match self {
            AccentColor::Blue => "blue",
            AccentColor::Teal => "teal",
            AccentColor::Green => "green",
            AccentColor::Yellow => "yellow",
            AccentColor::Orange => "orange",
            AccentColor::Magenta => "magenta",
            AccentColor::Purple => "purple",
            AccentColor::Violet => "violet",
        }
    }
    pub fn palette(&self) -> BTreeMap<String, Rgba> {
        match self {
            AccentColor::Blue => blue_palette(),
            AccentColor::Teal => teal_palette(),
            AccentColor::Green => green_palette(),
            AccentColor::Yellow => yellow_palette(),
            AccentColor::Orange => orange_palette(),
            AccentColor::Magenta => magenta_palette(),
            AccentColor::Purple => purple_palette(),
            AccentColor::Violet => violet_palette(),
        }
    }
}

fn blue_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(247, 248, 254, 255));
    m.insert("Accent_150".to_string(), Rgba::new(233, 239, 252, 255));
    m.insert("Accent_140".to_string(), Rgba::new(214, 227, 249, 255));
    m.insert("Accent_130".to_string(), Rgba::new(168, 198, 244, 255));
    m.insert("Accent_120".to_string(), Rgba::new(113, 163, 239, 255));
    m.insert("Accent_110".to_string(), Rgba::new(75, 141, 236, 255));
    m.insert("Accent_100".to_string(), Rgba::new(42, 125, 235, 255));
    m.insert("Accent_90".to_string(), Rgba::new(8, 112, 228, 255));
    m.insert("Accent_80".to_string(), Rgba::new(24, 104, 203, 255));
    m.insert("Accent_70".to_string(), Rgba::new(29, 97, 186, 255));
    m.insert("Accent_60".to_string(), Rgba::new(34, 80, 144, 255));
    m.insert("Accent_50".to_string(), Rgba::new(34, 66, 113, 255));
    m.insert("Accent_40".to_string(), Rgba::new(30, 52, 85, 255));
    m.insert("Accent_30".to_string(), Rgba::new(24, 38, 60, 255));
    m.insert("Accent_20".to_string(), Rgba::new(17, 25, 38, 255));
    m.insert("Accent_10".to_string(), Rgba::new(6, 9, 15, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(8, 112, 228, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(8, 112, 228, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(8, 112, 228, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(8, 112, 228, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(8, 112, 228, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(8, 112, 228, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(8, 112, 228, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(8, 112, 228, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(8, 112, 228, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(17, 25, 38, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(233, 239, 252, 255),
    );
    m.insert("AccentBackgroundDark".to_string(), Rgba::new(6, 9, 15, 255));
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(247, 248, 254, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(24, 38, 60, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(247, 248, 254, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(24, 38, 60, 255));
    m
}

fn teal_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(246, 249, 250, 255));
    m.insert("Accent_150".to_string(), Rgba::new(232, 240, 242, 255));
    m.insert("Accent_140".to_string(), Rgba::new(210, 227, 231, 255));
    m.insert("Accent_130".to_string(), Rgba::new(169, 203, 209, 255));
    m.insert("Accent_120".to_string(), Rgba::new(113, 172, 182, 255));
    m.insert("Accent_110".to_string(), Rgba::new(76, 152, 165, 255));
    m.insert("Accent_100".to_string(), Rgba::new(41, 138, 153, 255));
    m.insert("Accent_90".to_string(), Rgba::new(9, 127, 142, 255));
    m.insert("Accent_80".to_string(), Rgba::new(25, 116, 129, 255));
    m.insert("Accent_70".to_string(), Rgba::new(31, 107, 119, 255));
    m.insert("Accent_60".to_string(), Rgba::new(36, 87, 96, 255));
    m.insert("Accent_50".to_string(), Rgba::new(35, 70, 76, 255));
    m.insert("Accent_40".to_string(), Rgba::new(31, 55, 60, 255));
    m.insert("Accent_30".to_string(), Rgba::new(25, 40, 43, 255));
    m.insert("Accent_20".to_string(), Rgba::new(17, 27, 28, 255));
    m.insert("Accent_10".to_string(), Rgba::new(6, 9, 10, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(9, 127, 142, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(9, 127, 142, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(9, 127, 142, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(9, 127, 142, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(9, 127, 142, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(9, 127, 142, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(9, 127, 142, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(9, 127, 142, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(9, 127, 142, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(17, 27, 28, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(232, 240, 242, 255),
    );
    m.insert("AccentBackgroundDark".to_string(), Rgba::new(6, 9, 10, 255));
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(246, 249, 250, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(25, 40, 43, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(246, 249, 250, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(25, 40, 43, 255));
    m
}

fn green_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(245, 250, 245, 255));
    m.insert("Accent_150".to_string(), Rgba::new(230, 242, 234, 255));
    m.insert("Accent_140".to_string(), Rgba::new(210, 231, 219, 255));
    m.insert("Accent_130".to_string(), Rgba::new(163, 206, 184, 255));
    m.insert("Accent_120".to_string(), Rgba::new(105, 176, 144, 255));
    m.insert("Accent_110".to_string(), Rgba::new(64, 157, 120, 255));
    m.insert("Accent_100".to_string(), Rgba::new(22, 144, 104, 255));
    m.insert("Accent_90".to_string(), Rgba::new(20, 131, 94, 255));
    m.insert("Accent_80".to_string(), Rgba::new(30, 120, 87, 255));
    m.insert("Accent_70".to_string(), Rgba::new(33, 111, 82, 255));
    m.insert("Accent_60".to_string(), Rgba::new(37, 90, 68, 255));
    m.insert("Accent_50".to_string(), Rgba::new(35, 73, 57, 255));
    m.insert("Accent_40".to_string(), Rgba::new(31, 57, 45, 255));
    m.insert("Accent_30".to_string(), Rgba::new(24, 41, 33, 255));
    m.insert("Accent_20".to_string(), Rgba::new(17, 27, 22, 255));
    m.insert("Accent_10".to_string(), Rgba::new(6, 10, 8, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(20, 131, 94, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(20, 131, 94, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(20, 131, 94, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(20, 131, 94, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(20, 131, 94, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(20, 131, 94, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(20, 131, 94, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(20, 131, 94, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(20, 131, 94, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(17, 27, 22, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(230, 242, 234, 255),
    );
    m.insert("AccentBackgroundDark".to_string(), Rgba::new(6, 10, 8, 255));
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(245, 250, 245, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(24, 41, 33, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(245, 250, 245, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(24, 41, 33, 255));
    m
}

fn yellow_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(255, 248, 239, 255));
    m.insert("Accent_150".to_string(), Rgba::new(252, 237, 220, 255));
    m.insert("Accent_140".to_string(), Rgba::new(245, 222, 194, 255));
    m.insert("Accent_130".to_string(), Rgba::new(229, 191, 140, 255));
    m.insert("Accent_120".to_string(), Rgba::new(205, 152, 77, 255));
    m.insert("Accent_110".to_string(), Rgba::new(189, 129, 40, 255));
    m.insert("Accent_100".to_string(), Rgba::new(176, 114, 3, 255));
    m.insert("Accent_90".to_string(), Rgba::new(159, 104, 12, 255));
    m.insert("Accent_80".to_string(), Rgba::new(145, 96, 18, 255));
    m.insert("Accent_70".to_string(), Rgba::new(134, 90, 21, 255));
    m.insert("Accent_60".to_string(), Rgba::new(108, 75, 24, 255));
    m.insert("Accent_50".to_string(), Rgba::new(87, 61, 24, 255));
    m.insert("Accent_40".to_string(), Rgba::new(67, 48, 22, 255));
    m.insert("Accent_30".to_string(), Rgba::new(48, 36, 18, 255));
    m.insert("Accent_20".to_string(), Rgba::new(32, 24, 12, 255));
    m.insert("Accent_10".to_string(), Rgba::new(12, 8, 5, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(159, 104, 12, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(159, 104, 12, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(159, 104, 12, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(159, 104, 12, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(159, 104, 12, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(159, 104, 12, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(159, 104, 12, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(159, 104, 12, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(159, 104, 12, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(32, 24, 12, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(252, 237, 220, 255),
    );
    m.insert("AccentBackgroundDark".to_string(), Rgba::new(12, 8, 5, 255));
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(255, 248, 239, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(48, 36, 18, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(255, 248, 239, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(48, 36, 18, 255));
    m
}

fn orange_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(255, 245, 237, 255));
    m.insert("Accent_150".to_string(), Rgba::new(255, 236, 224, 255));
    m.insert("Accent_140".to_string(), Rgba::new(255, 218, 195, 255));
    m.insert("Accent_130".to_string(), Rgba::new(246, 183, 144, 255));
    m.insert("Accent_120".to_string(), Rgba::new(228, 141, 85, 255));
    m.insert("Accent_110".to_string(), Rgba::new(212, 116, 50, 255));
    m.insert("Accent_100".to_string(), Rgba::new(200, 98, 22, 255));
    m.insert("Accent_90".to_string(), Rgba::new(187, 86, 4, 255));
    m.insert("Accent_80".to_string(), Rgba::new(171, 80, 12, 255));
    m.insert("Accent_70".to_string(), Rgba::new(156, 76, 17, 255));
    m.insert("Accent_60".to_string(), Rgba::new(125, 64, 21, 255));
    m.insert("Accent_50".to_string(), Rgba::new(99, 53, 22, 255));
    m.insert("Accent_40".to_string(), Rgba::new(78, 43, 20, 255));
    m.insert("Accent_30".to_string(), Rgba::new(56, 32, 17, 255));
    m.insert("Accent_20".to_string(), Rgba::new(37, 21, 12, 255));
    m.insert("Accent_10".to_string(), Rgba::new(14, 7, 4, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(187, 86, 4, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(187, 86, 4, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(187, 86, 4, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(187, 86, 4, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(187, 86, 4, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(187, 86, 4, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(187, 86, 4, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(187, 86, 4, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(187, 86, 4, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(37, 21, 12, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(255, 236, 224, 255),
    );
    m.insert("AccentBackgroundDark".to_string(), Rgba::new(14, 7, 4, 255));
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(255, 245, 237, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(56, 32, 17, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(255, 245, 237, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(56, 32, 17, 255));
    m
}

fn magenta_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(255, 246, 250, 255));
    m.insert("Accent_150".to_string(), Rgba::new(255, 234, 244, 255));
    m.insert("Accent_140".to_string(), Rgba::new(255, 213, 232, 255));
    m.insert("Accent_130".to_string(), Rgba::new(250, 174, 212, 255));
    m.insert("Accent_120".to_string(), Rgba::new(237, 125, 186, 255));
    m.insert("Accent_110".to_string(), Rgba::new(225, 93, 169, 255));
    m.insert("Accent_100".to_string(), Rgba::new(215, 68, 158, 255));
    m.insert("Accent_90".to_string(), Rgba::new(203, 52, 147, 255));
    m.insert("Accent_80".to_string(), Rgba::new(183, 53, 133, 255));
    m.insert("Accent_70".to_string(), Rgba::new(168, 53, 123, 255));
    m.insert("Accent_60".to_string(), Rgba::new(133, 49, 98, 255));
    m.insert("Accent_50".to_string(), Rgba::new(104, 43, 78, 255));
    m.insert("Accent_40".to_string(), Rgba::new(81, 37, 61, 255));
    m.insert("Accent_30".to_string(), Rgba::new(58, 28, 44, 255));
    m.insert("Accent_20".to_string(), Rgba::new(38, 19, 29, 255));
    m.insert("Accent_10".to_string(), Rgba::new(14, 7, 10, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(203, 52, 147, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(203, 52, 147, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(203, 52, 147, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(203, 52, 147, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(203, 52, 147, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(203, 52, 147, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(203, 52, 147, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(203, 52, 147, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(203, 52, 147, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(38, 19, 29, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(255, 234, 244, 255),
    );
    m.insert(
        "AccentBackgroundDark".to_string(),
        Rgba::new(14, 7, 10, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(255, 246, 250, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(58, 28, 44, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(255, 246, 250, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(58, 28, 44, 255));
    m
}

fn purple_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(253, 246, 253, 255));
    m.insert("Accent_150".to_string(), Rgba::new(246, 234, 249, 255));
    m.insert("Accent_140".to_string(), Rgba::new(237, 220, 245, 255));
    m.insert("Accent_130".to_string(), Rgba::new(216, 185, 236, 255));
    m.insert("Accent_120".to_string(), Rgba::new(192, 143, 224, 255));
    m.insert("Accent_110".to_string(), Rgba::new(177, 116, 217, 255));
    m.insert("Accent_100".to_string(), Rgba::new(166, 96, 212, 255));
    m.insert("Accent_90".to_string(), Rgba::new(157, 79, 207, 255));
    m.insert("Accent_80".to_string(), Rgba::new(144, 73, 190, 255));
    m.insert("Accent_70".to_string(), Rgba::new(134, 70, 174, 255));
    m.insert("Accent_60".to_string(), Rgba::new(106, 61, 136, 255));
    m.insert("Accent_50".to_string(), Rgba::new(85, 52, 106, 255));
    m.insert("Accent_40".to_string(), Rgba::new(65, 43, 80, 255));
    m.insert("Accent_30".to_string(), Rgba::new(47, 33, 57, 255));
    m.insert("Accent_20".to_string(), Rgba::new(30, 21, 36, 255));
    m.insert("Accent_10".to_string(), Rgba::new(11, 8, 13, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(157, 79, 207, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(157, 79, 207, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(157, 79, 207, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(157, 79, 207, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(157, 79, 207, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(157, 79, 207, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(157, 79, 207, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(157, 79, 207, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(157, 79, 207, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(30, 21, 36, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(246, 234, 249, 255),
    );
    m.insert(
        "AccentBackgroundDark".to_string(),
        Rgba::new(11, 8, 13, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(253, 246, 253, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(47, 33, 57, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(253, 246, 253, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(47, 33, 57, 255));
    m
}

fn violet_palette() -> BTreeMap<String, Rgba> {
    let mut m = BTreeMap::new();
    m.insert("Accent_160".to_string(), Rgba::new(249, 247, 254, 255));
    m.insert("Accent_150".to_string(), Rgba::new(238, 237, 253, 255));
    m.insert("Accent_140".to_string(), Rgba::new(222, 223, 252, 255));
    m.insert("Accent_130".to_string(), Rgba::new(189, 192, 250, 255));
    m.insert("Accent_120".to_string(), Rgba::new(149, 153, 249, 255));
    m.insert("Accent_110".to_string(), Rgba::new(127, 128, 249, 255));
    m.insert("Accent_100".to_string(), Rgba::new(114, 108, 249, 255));
    m.insert("Accent_90".to_string(), Rgba::new(104, 90, 251, 255));
    m.insert("Accent_80".to_string(), Rgba::new(96, 78, 243, 255));
    m.insert("Accent_70".to_string(), Rgba::new(89, 76, 221, 255));
    m.insert("Accent_60".to_string(), Rgba::new(72, 67, 168, 255));
    m.insert("Accent_50".to_string(), Rgba::new(58, 57, 130, 255));
    m.insert("Accent_40".to_string(), Rgba::new(46, 46, 97, 255));
    m.insert("Accent_30".to_string(), Rgba::new(34, 35, 66, 255));
    m.insert("Accent_20".to_string(), Rgba::new(23, 23, 43, 255));
    m.insert("Accent_10".to_string(), Rgba::new(8, 8, 16, 255));
    m.insert("AccentTint_60".to_string(), Rgba::new(104, 90, 251, 153));
    m.insert("AccentTint_50".to_string(), Rgba::new(104, 90, 251, 128));
    m.insert("AccentTint_40".to_string(), Rgba::new(104, 90, 251, 102));
    m.insert("AccentTint_30".to_string(), Rgba::new(104, 90, 251, 77));
    m.insert("AccentTint_25".to_string(), Rgba::new(104, 90, 251, 64));
    m.insert("AccentTint_20".to_string(), Rgba::new(104, 90, 251, 51));
    m.insert("AccentTint_15".to_string(), Rgba::new(104, 90, 251, 38));
    m.insert("AccentTint_10".to_string(), Rgba::new(104, 90, 251, 26));
    m.insert("AccentTint_5".to_string(), Rgba::new(104, 90, 251, 13));
    m.insert(
        "AccentIslandLight".to_string(),
        Rgba::new(255, 255, 255, 255),
    );
    m.insert("AccentIslandDark".to_string(), Rgba::new(23, 23, 43, 255));
    m.insert(
        "AccentBackgroundLight".to_string(),
        Rgba::new(238, 237, 253, 255),
    );
    m.insert("AccentBackgroundDark".to_string(), Rgba::new(8, 8, 16, 255));
    m.insert(
        "AccentBackgroundSecondaryLight".to_string(),
        Rgba::new(249, 247, 254, 255),
    );
    m.insert(
        "AccentBackgroundSecondaryDark".to_string(),
        Rgba::new(34, 35, 66, 255),
    );
    m.insert(
        "AccentPopupLight".to_string(),
        Rgba::new(249, 247, 254, 255),
    );
    m.insert("AccentPopupDark".to_string(), Rgba::new(34, 35, 66, 255));
    m
}
