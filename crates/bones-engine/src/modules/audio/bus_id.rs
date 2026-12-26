/// A mixer bus. Everything passes through `Master`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BusId {
    Master,
    Music,
    Sfx,
    Voice,
}

impl BusId {
    pub const ALL: [Self; 4] = [Self::Master, Self::Music, Self::Sfx, Self::Voice];

    pub fn name(self) -> &'static str {
        match self {
            Self::Master => "master",
            Self::Music => "music",
            Self::Sfx => "sfx",
            Self::Voice => "voice",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|bus| bus.name() == name)
    }
}
