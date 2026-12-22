use std::cmp::Ordering;
use std::fmt;

use crate::keyboards::{CommandSet, KeyboardIdentification, KeyboardIdentity, UsbIdentity};

/// Which keyboard a keyboard's options belong to — as far as the keyboard tells. A 884x keyboard that answers
/// identification is its USB ID and its answer, the 1189:8890 its USB ID and the report ID its descriptor declares
/// (the firmware's branch), and a 884x keyboard that doesn't answer its USB ID alone. Two keyboards that tell the same
/// share their options: these keyboards carry no serial number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyboardModel {
    K8890 { usb: UsbIdentity, report_id: u8 },
    Identified { usb: UsbIdentity, identity: KeyboardIdentity },
    Unidentified { usb: UsbIdentity },
}

impl KeyboardModel {
    pub fn new(usb: UsbIdentity, identification: &KeyboardIdentification) -> Self {
        match (identification.commands, identification.identity) {
            (CommandSet::Packets { report_id }, _) => Self::K8890 { usb, report_id },
            (_, Some(identity)) => Self::Identified { usb, identity },
            (CommandSet::Records(_), None) => Self::Unidentified { usb },
        }
    }

    pub fn usb(&self) -> UsbIdentity {
        match *self {
            Self::K8890 { usb, .. } | Self::Identified { usb, .. } | Self::Unidentified { usb } => usb,
        }
    }

    /// Whether any option applies — none does to a keyboard that doesn't answer.
    pub fn has_options(&self) -> bool {
        !matches!(self, Self::Unidentified { .. })
    }

    /// How it is kept: "1189:8890/r3", "1189:8840/3-1-77", "1189:8840" ([`Display`](fmt::Display)).
    pub fn storage_key(&self) -> String {
        self.to_string()
    }

    pub fn from_storage_key(key: &str) -> Option<Self> {
        let mut parts = key.split('/');
        let (vendor, product) = parts.next()?.split_once(':')?;
        let usb = UsbIdentity::new(u16::from_str_radix(vendor, 16).ok()?, u16::from_str_radix(product, 16).ok()?);
        let Some(rest) = parts.next() else {
            return Some(Self::Unidentified { usb });
        };
        if parts.next().is_some() {
            return None;
        }
        if let Some(report_id) = rest.strip_prefix('r') {
            return Some(Self::K8890 { usb, report_id: report_id.parse().ok()? });
        }
        let numbers: Vec<u8> = rest.split('-').map(str::parse).collect::<Result<_, _>>().ok()?;
        let [keys, knobs, kind] = numbers[..] else {
            return None;
        };
        Some(Self::Identified { usb, identity: KeyboardIdentity::new(keys, knobs, kind) })
    }

    fn order(&self) -> (UsbIdentity, u8, usize, u8, u8, u8) {
        match *self {
            Self::K8890 { usb, report_id } => {
                let place = [3, 0, 2].iter().position(|id| *id == report_id).unwrap_or(usize::from(report_id) + 3);
                (usb, 0, place, 0, 0, 0)
            }
            Self::Identified { usb, identity } => (usb, 1, 0, identity.key_count, identity.knob_count, identity.kind),
            Self::Unidentified { usb } => (usb, 2, 0, 0, 0, 0),
        }
    }
}

impl fmt::Display for KeyboardModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::K8890 { usb, report_id } => write!(f, "{usb}/r{report_id}"),
            Self::Identified { usb, identity } => {
                write!(f, "{usb}/{}-{}-{}", identity.key_count, identity.knob_count, identity.kind)
            }
            Self::Unidentified { usb } => write!(f, "{usb}"),
        }
    }
}

/// By USB ID, then the 8890's report IDs 3, 0, 2 as the simulator lists them, then by answer.
impl Ord for KeyboardModel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.order().cmp(&other.order())
    }
}

impl PartialOrd for KeyboardModel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// How a 884x keyboard that answers identification is talked to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RecordFormatChoice {
    /// By its type: 10 and above the standard records, below 10 the legacy ones (the cross-platform app's later builds'
    /// rule). A type the app hasn't been tried on is asked in that format first and, when it doesn't answer, in the
    /// other.
    #[default]
    Automatic,
    Legacy,
    Standard,
}

impl RecordFormatChoice {
    pub const ALL: [Self; 3] = [Self::Automatic, Self::Legacy, Self::Standard];

    /// How it is kept: "automatic", "legacy", "standard".
    pub fn storage_name(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Legacy => "legacy",
            Self::Standard => "standard",
        }
    }

    pub fn from_storage_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.storage_name() == name)
    }
}

/// What a 1189:8890 can be given beyond what the vendor's Windows tool offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum K8890Extension {
    /// F13–F24 (0x68–0x73): the key packet carries the key's usage as it is.
    FunctionKeys,
    /// The cross-platform app's other fifteen media keys: report ID 3 takes any consumer usage in two bytes. The
    /// other report IDs take codes of their own, known for six keys only.
    MediaKeys,
}

/// Whether a [`K8890Extension`] works on a report ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Availability {
    /// Seen to work on a keyboard of this report ID.
    Tested,
    /// It can be written, but nobody has seen it work on this report ID.
    Untested,
    /// What to write isn't known.
    Unavailable,
}

impl K8890Extension {
    pub const ALL: [Self; 2] = [Self::FunctionKeys, Self::MediaKeys];

    /// F13–F24 and the media keys were seen to work on a report ID 3 keyboard — the media keys' usages arrive as
    /// written, with a second byte of 01 or 02.
    pub fn availability(self, report_id: u8) -> Availability {
        match (self, report_id) {
            (Self::FunctionKeys, 3) | (Self::MediaKeys, 3) => Availability::Tested,
            (Self::FunctionKeys, _) => Availability::Untested,
            (Self::MediaKeys, _) => Availability::Unavailable,
        }
    }
}

/// The 1189:8890's extensions turned on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct K8890Extensions {
    pub function_keys: bool,
    pub media_keys: bool,
}

impl K8890Extensions {
    pub const NONE: Self = Self { function_keys: false, media_keys: false };

    pub fn contains(&self, extension: K8890Extension) -> bool {
        match extension {
            K8890Extension::FunctionKeys => self.function_keys,
            K8890Extension::MediaKeys => self.media_keys,
        }
    }

    pub fn set(&mut self, extension: K8890Extension, on: bool) {
        match extension {
            K8890Extension::FunctionKeys => self.function_keys = on,
            K8890Extension::MediaKeys => self.media_keys = on,
        }
    }

    /// Without what `report_id` can't take.
    pub fn available_on(mut self, report_id: u8) -> Self {
        for extension in K8890Extension::ALL {
            if extension.availability(report_id) == Availability::Unavailable {
                self.set(extension, false);
            }
        }
        self
    }
}

/// The options of one keyboard ([`KeyboardModel`]). Each applies to the keyboards it names; the rest are kept as
/// they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyboardOptions {
    /// A 884x keyboard that answers identification.
    pub record_format: RecordFormatChoice,
    /// The 1189:8890: after a lighting save, one more save with no key in it, which stops the key repeat that save
    /// leaves.
    pub prevents_lighting_key_repeat: bool,
    /// The 1189:8890: F13–F24 and the other media keys.
    pub extensions: K8890Extensions,
}

impl KeyboardOptions {
    /// What a keyboard starts with: the format by its type, the workaround on, and what was seen to work on its
    /// report ID.
    pub fn defaults(model: &KeyboardModel) -> Self {
        let mut extensions = K8890Extensions::NONE;
        if let KeyboardModel::K8890 { report_id, .. } = *model {
            for extension in K8890Extension::ALL {
                extensions.set(extension, extension.availability(report_id) == Availability::Tested);
            }
        }
        Self { record_format: RecordFormatChoice::Automatic, prevents_lighting_key_repeat: true, extensions }
    }

    pub fn is_on(&self, extension: K8890Extension) -> bool {
        self.extensions.contains(extension)
    }

    pub fn set(&mut self, extension: K8890Extension, on: bool) {
        self.extensions.set(extension, on);
    }
}
