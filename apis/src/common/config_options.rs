use leptos::prelude::Memo;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[derive(Clone)]
pub struct CurrentConfirm(pub Memo<MoveConfirm>);

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum MoveConfirm {
    #[default]
    Double,
    Single,
    Clock,
}

impl fmt::Display for MoveConfirm {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            MoveConfirm::Clock => "Clock",
            MoveConfirm::Double => "Double",
            MoveConfirm::Single => "Single",
        };
        write!(f, "{name}")
    }
}

impl FromStr for MoveConfirm {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Clock" => Ok(MoveConfirm::Clock),
            "Double" => Ok(MoveConfirm::Double),
            "Single" => Ok(MoveConfirm::Single),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum TileRotation {
    #[default]
    No,
    Yes,
}

impl fmt::Display for TileRotation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            TileRotation::Yes => "Yes",
            TileRotation::No => "No",
        };
        write!(f, "{name}")
    }
}

impl FromStr for TileRotation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Yes" => Ok(TileRotation::Yes),
            "No" => Ok(TileRotation::No),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum TileDesign {
    #[default]
    Official,
    Flat,
    ThreeD,
    HighContrast,
    Community,
    Pride,
    Carbon3D,
    Carbon,
    Fantasy,
}

impl fmt::Display for TileDesign {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            TileDesign::Official => "Official",
            TileDesign::Flat => "Flat",
            TileDesign::ThreeD => "ThreeD",
            TileDesign::HighContrast => "HighContrast",
            TileDesign::Community => "Community",
            TileDesign::Pride => "Pride",
            TileDesign::Carbon3D => "Carbon3D",
            TileDesign::Carbon => "Carbon",
            TileDesign::Fantasy => "Fantasy",
        };
        write!(f, "{name}")
    }
}

impl FromStr for TileDesign {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Official" => Ok(TileDesign::Official),
            "Flat" => Ok(TileDesign::Flat),
            "ThreeD" => Ok(TileDesign::ThreeD),
            "HighContrast" => Ok(TileDesign::HighContrast),
            "Community" => Ok(TileDesign::Community),
            "Pride" => Ok(TileDesign::Pride),
            "Carbon3D" => Ok(TileDesign::Carbon3D),
            "Carbon" => Ok(TileDesign::Carbon),
            "Fantasy" => Ok(TileDesign::Fantasy),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum TileDots {
    #[default]
    Vertical,
    Angled,
    No,
}

impl fmt::Display for TileDots {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            TileDots::Vertical => "Vertical",
            TileDots::Angled => "Angled",
            TileDots::No => "No",
        };
        write!(f, "{name}")
    }
}

impl FromStr for TileDots {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Angled" => Ok(TileDots::Angled),
            "Vertical" => Ok(TileDots::Vertical),
            "No" => Ok(TileDots::No),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnimationSpeed {
    #[default]
    Off,
    Slow,
    Normal,
    Fast,
    UltraFast,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationTiming {
    pub step_ms: f64,
}

impl AnimationSpeed {
    pub fn all() -> [Self; 5] {
        [
            Self::Off,
            Self::Slow,
            Self::Normal,
            Self::Fast,
            Self::UltraFast,
        ]
    }

    pub fn timing(self) -> Option<AnimationTiming> {
        let step_ms = match self {
            Self::Off => return None,
            Self::Slow => 300.0,
            Self::Normal => 180.0,
            Self::Fast => 105.0,
            Self::UltraFast => 60.0,
        };
        Some(AnimationTiming { step_ms })
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum HexGrid {
    #[default]
    None,
    Solid,
    FadeOut,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum HexGridStyle {
    #[default]
    WholeHexes,
    Outlines,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum HexGridScope {
    #[default]
    BigBoards,
    Everywhere,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum StackNumberStyle {
    #[default]
    Circles,
    Hexes,
}
