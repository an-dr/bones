use serde::Deserialize;
use serde_json::{json, Value};

use crate::modules::game_engine::input::{Binding, Modifier};

/// How one named action is driven.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Action {
    /// On or off.
    Button {
        /// The inputs that press it.
        bindings: Vec<Binding>,
        /// When a press counts, such as only after a hold.
        modifier: Option<Modifier>,
    },
    /// A vector from the bindings of its four directions: left, right, up,
    /// down.
    Axis([Vec<Binding>; 4]),
}

/// The direction names, in the order [`Action::Axis`] holds them.
pub const DIRECTIONS: [&str; 4] = ["left", "right", "up", "down"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModifiedForm {
    keys: Vec<String>,
    hold: Option<f32>,
    tap: Option<f32>,
    double_tap: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
#[derive(Default)]
struct AxisForm {
    left: Vec<String>,
    right: Vec<String>,
    up: Vec<String>,
    down: Vec<String>,
}

fn bindings(texts: &[String]) -> Result<Vec<Binding>, String> {
    texts.iter().map(|text| Binding::parse(text)).collect()
}

fn texts(bindings: &[Binding]) -> Vec<String> {
    bindings.iter().map(Binding::text).collect()
}

impl Action {
    /// Reads a list of bindings, `{"keys": [...], "hold": s}` (or `tap`,
    /// `double_tap`), or `{"left": [...], "right": [...], "up": [...],
    /// "down": [...]}`.
    pub fn from_json(value: &Value) -> Result<Self, String> {
        let error = |error: serde_json::Error| error.to_string();
        if value.is_array() {
            let list = Vec::<String>::deserialize(value).map_err(error)?;
            return Ok(Self::Button {
                bindings: bindings(&list)?,
                modifier: None,
            });
        }
        if value.get("keys").is_none() {
            let form = AxisForm::deserialize(value).map_err(error)?;
            return Ok(Self::Axis([
                bindings(&form.left)?,
                bindings(&form.right)?,
                bindings(&form.up)?,
                bindings(&form.down)?,
            ]));
        }
        let form = ModifiedForm::deserialize(value).map_err(error)?;
        let modifiers: Vec<Modifier> = [
            form.hold.map(Modifier::Hold),
            form.tap.map(Modifier::Tap),
            form.double_tap.map(Modifier::DoubleTap),
        ]
        .into_iter()
        .flatten()
        .collect();
        let [modifier] = modifiers[..] else {
            return Err("give one of `hold`, `tap`, and `double_tap`".into());
        };
        let (Modifier::Hold(time) | Modifier::Tap(time) | Modifier::DoubleTap(time)) = modifier;
        if !(time.is_finite() && time > 0.0) {
            return Err("a modifier's time is above 0".into());
        }
        Ok(Self::Button {
            bindings: bindings(&form.keys)?,
            modifier: Some(modifier),
        })
    }

    /// The form [`Self::from_json`] reads.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Button {
                bindings,
                modifier: None,
            } => json!(texts(bindings)),
            Self::Button {
                bindings,
                modifier: Some(modifier),
            } => {
                let (name, time) = match modifier {
                    Modifier::Hold(time) => ("hold", time),
                    Modifier::Tap(time) => ("tap", time),
                    Modifier::DoubleTap(time) => ("double_tap", time),
                };
                json!({"keys": texts(bindings), name: time})
            }
            Self::Axis(directions) => Value::Object(
                DIRECTIONS
                    .iter()
                    .zip(directions)
                    .map(|(name, list)| ((*name).to_string(), json!(texts(list))))
                    .collect(),
            ),
        }
    }
}
