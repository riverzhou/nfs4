//! Option-list tables recovered from the retail executable.
//!
//! The menu code resolves a `.MNU` `listname` through a 20-byte-entry table at
//! `0x5B4C8C` (`{name*, u16 ids*, 0, 0, value*}`); each `ids` array holds
//! `TEXT.<LANG>` string indices terminated by 0. This module keeps the names
//! and ids as a small index (the exe itself is not redistributed).

/// `(listname, TEXT ids)` pairs taken from the executable table.
pub const OPTION_LISTS: &[(&str, &[u16])] = &[
    ("tripplebuffer", &[793, 792]),
    ("carchrome", &[793, 792]),
    ("carlight", &[793, 792]),
    ("cardetail", &[753, 752, 751]),
    ("sfxlevel", &[753, 751, 793]),
    ("hrzlevel", &[753, 751, 793]),
    ("viewlevel", &[750, 749, 748, 747]),
    ("zbuffer", &[793, 792]),
    ("viewangle", &[836, 837]),
    ("projtex", &[835, 834]),
    ("tbuffer", &[793, 792]),
    ("perspect", &[793, 792]),
    ("widescreen", &[793, 792]),
    ("foglist", &[793, 792, 444]),
    ("lensflare", &[793, 792]),
    ("hudplayerlist", &[965, 966]),
    ("hudonofflist", &[793, 792]),
    ("presetlist", &[258, 257, 793, 633, 634]),
    ("speedolist", &[793, 640, 641, 642, 643]),
    ("tachlist", &[793, 638, 639, 264]),
    ("maplist", &[793, 263, 262, 261, 260]),
    ("splittimelist", &[793, 633, 634, 635, 636]),
    ("huddmagelist", &[793, 267, 268, 266]),
    ("opponentlist", &[793, 792, 795, 794]),
    ("copradarlist", &[793, 792, 795, 794]),
    ("rearviewlist", &[793, 792, 795, 794]),
    ("hudonofflist", &[793, 792, 795, 794]),
    ("speedolist", &[793, 640, 641, 642, 643, 264]),
    ("tachlist", &[793, 638, 639, 264]),
    ("maplist", &[793, 263, 262, 261, 260]),
    ("femapList", &[793, 792]),
    ("splittimelist", &[793, 633, 634, 635, 636, 637]),
    ("huddmagelist", &[793, 267, 268, 266]),
    ("opponentlist", &[793, 792]),
    ("copradarlist", &[793, 792]),
    ("rearviewlist", &[793, 792]),
    ("enginesound", &[708, 709]),
    ("musictype", &[672, 673]),
    ("audiomode", &[668, 669, 671]),
    ("loads", &[1156, 1157, 1158, 1159]),
    ("camera1", &[760, 661, 660, 665, 663, 662, 664]),
    ("camera2", &[760, 661, 660, 665, 663, 662, 664]),
    ("camera3", &[760, 661, 660, 665, 663, 662, 664]),
    ("camera4", &[760, 661, 660, 665, 663, 662, 664]),
    (
        "rectrk",
        &[301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312],
    ),
    ("reclap", &[2641, 2643, 2647]),
    ("posttitle", &[625, 627, 960, 627]),
    ("compare", &[942, 941, 943, 944, 945, 946]),
    ("compcat", &[937, 938, 939, 940]),
];

/// Look up the TEXT ids for a `listname` (case-insensitive).
pub fn option_ids(name: &str) -> Option<&'static [u16]> {
    let lower = name.to_ascii_lowercase();
    OPTION_LISTS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(&lower))
        .map(|(_, ids)| *ids)
}

/// `config.dat` offset for lists whose variable lives in that struct.
pub fn option_offset(name: &str) -> Option<usize> {
    use crate::savedata::offset;
    let lower = name.to_ascii_lowercase();
    Some(match lower.as_str() {
        "tripplebuffer" | "tbuffer" => offset::TRIPLE_BUFFER,
        "perspect" | "widescreen" => offset::WIDESCREEN,
        "foglist" => offset::FOG,
        "lensflare" => offset::LENS_FLARE,
        "viewlevel" => offset::VIEW_LEVEL,
        "zbuffer" => offset::Z_BUFFER,
        "viewangle" => offset::VIEW_ANGLE,
        "projtex" => offset::PROJ_TEX,
        "cardetail" => offset::CAR_DETAIL,
        "carlight" => offset::CAR_LIGHT,
        "carchrome" => offset::CARCHROME,
        "sfxlevel" => offset::SFX_LEVEL,
        "hrzlevel" => offset::HRZ_LEVEL,
        "hudplayerlist" => offset::HUD_PLAYER_LIST,
        "enginesound" => offset::SFX_LEVEL,
        "musictype" => offset::SFX_LEVEL,
        "audiomode" => offset::SFX_LEVEL,
        "camera2" => offset::CAMERA_2,
        "camera3" => offset::CAMERA_3,
        "camera4" => offset::CAMERA_4,
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_lists_case_insensitively() {
        assert_eq!(option_ids("tbuffer"), Some(&[793u16, 792][..]));
        assert_eq!(option_ids("SpeedoList").unwrap().len(), 6);
        assert_eq!(option_ids("nope"), None);
        assert_eq!(option_offset("FogList"), Some(crate::savedata::offset::FOG));
        assert_eq!(option_offset("hudOnOffList"), None);
    }
}
