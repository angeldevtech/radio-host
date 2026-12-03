use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GenreFamily {
    LatinUrban,
    AsianScreen,
    RockAlt,
    HiphopRnb,
    ElectronicDance,
    Pop,
    Other,
}

// Priority is independent of the order in which genres are tagged.
const GENRE_FAMILIES: &[(GenreFamily, &[&str])] = &[
    (
        GenreFamily::LatinUrban,
        &[
            "Latin Music",
            "Latin Pop",
            "Reggaeton",
            "Dembow",
            "Trap Latino",
            "Bachata",
            "Salsa",
            "Cumbia",
            "Regional Mexican",
        ],
    ),
    (
        GenreFamily::AsianScreen,
        &[
            "Asian Music",
            "J-Pop",
            "K-Pop",
            "City Pop",
            "Anime",
            "Films/Games",
            "Film Scores",
            "Soundtrack",
        ],
    ),
    (
        GenreFamily::RockAlt,
        &[
            "Rock",
            "Hard Rock",
            "Metal",
            "Alternative",
            "Punk",
            "Grunge",
        ],
    ),
    (
        GenreFamily::HiphopRnb,
        &[
            "Rap/Hip Hop",
            "Hip-Hop",
            "Trap",
            "Grime",
            "R&B",
            "Contemporary R&B",
            "Soul & Funk",
        ],
    ),
    (
        GenreFamily::ElectronicDance,
        &[
            "Dance",
            "Electro",
            "Techno/House",
            "House",
            "Electro House",
            "Big Room House",
            "EDM",
            "Disco",
            "Drum & Bass",
            "Dubstep",
            "Trance",
            "Hardstyle",
        ],
    ),
    (
        GenreFamily::Pop,
        &["Pop", "International Pop", "Indie Pop", "Indie Pop/Folk"],
    ),
];

pub fn genre_family<'a>(genres: impl IntoIterator<Item = &'a str>) -> Option<GenreFamily> {
    let genres: Vec<_> = genres
        .into_iter()
        .map(str::trim)
        .filter(|genre| !genre.is_empty())
        .collect();
    if genres.is_empty() {
        return None;
    }
    Some(
        GENRE_FAMILIES
            .iter()
            .find(|(_, labels)| {
                labels
                    .iter()
                    .any(|label| genres.iter().any(|genre| label.eq_ignore_ascii_case(genre)))
            })
            .map_or(GenreFamily::Other, |(family, _)| *family),
    )
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TempoBand {
    Slow,
    Mid,
    Fast,
}

pub fn tempo_band(bpm: Option<f64>) -> Option<TempoBand> {
    bpm.filter(|bpm| bpm.is_finite() && *bpm > 0.0).map(|bpm| {
        if bpm < 90.0 {
            TempoBand::Slow
        } else if bpm < 125.0 {
            TempoBand::Mid
        } else {
            TempoBand::Fast
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{GenreFamily::*, TempoBand::*, *};

    #[test]
    fn recognized_genres_and_fallbacks() {
        for (family, labels) in GENRE_FAMILIES {
            for label in *labels {
                assert_eq!(genre_family([*label]), Some(*family), "{label}");
            }
        }
        for (label, expected) in [
            ("  trap latino ", LatinUrban),
            ("Films/Games", AsianScreen),
            ("Grunge", RockAlt),
            ("Contemporary R&B", HiphopRnb),
            ("  DRUM & BASS  ", ElectronicDance),
            ("Indie Pop/Folk", Pop),
            ("Jazz", Other),
        ] {
            assert_eq!(genre_family([label]), Some(expected));
        }
        assert_eq!(genre_family([]), None);
        assert_eq!(genre_family(["", "  "]), None);
    }

    #[test]
    fn family_priority_ignores_tag_order() {
        let labels = ["Jazz", "Pop", "House", "Trap", "Rock", "J-Pop", "Bachata"];
        let priority = [
            Other,
            Pop,
            ElectronicDance,
            HiphopRnb,
            RockAlt,
            AsianScreen,
            LatinUrban,
        ];
        for (index, family) in priority.into_iter().enumerate() {
            let labels = &labels[..=index];
            assert_eq!(genre_family(labels.iter().copied()), Some(family));
            assert_eq!(genre_family(labels.iter().rev().copied()), Some(family));
        }
    }

    #[test]
    fn tempo_uses_unrounded_bpm_and_requires_a_valid_tag() {
        for (bpm, expected) in [
            (None, None),
            (Some(0.0), None),
            (Some(-1.0), None),
            (Some(f64::NAN), None),
            (Some(f64::INFINITY), None),
            (Some(89.99), Some(Slow)),
            (Some(90.0), Some(Mid)),
            (Some(124.99), Some(Mid)),
            (Some(125.0), Some(Fast)),
        ] {
            assert_eq!(tempo_band(bpm), expected);
        }
    }
}
