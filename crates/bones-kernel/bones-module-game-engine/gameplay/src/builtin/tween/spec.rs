use serde::Deserialize;
use serde_json::Value;

use super::ease::Ease;
use super::property::Property;
use super::repeat::Repeat;

/// One tween as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spec {
    pub property: Property,
    /// A number, or an array as wide as the property.
    #[serde(default)]
    from: Option<Value>,
    to: Value,
    pub duration: f32,
    #[serde(default)]
    pub ease: Ease,
    /// Seconds before the first pass.
    #[serde(default)]
    pub delay: f32,
    #[serde(default)]
    pub repeat: Repeat,
    /// Every second pass runs backwards.
    #[serde(default)]
    pub yoyo: bool,
    /// Announces `tween.done` with this name, and labels `tween.value`.
    #[serde(default)]
    pub name: Option<String>,
}

impl Spec {
    /// The ends as numbers; `from` is `None` to start from the rest value.
    pub fn ends(&self) -> Result<(Option<Vec<f32>>, Vec<f32>), String> {
        if !(self.duration.is_finite() && self.duration > 0.0) {
            return Err("a tween needs a `duration` above 0".into());
        }
        if !(self.delay.is_finite() && self.delay >= 0.0) {
            return Err("a tween's `delay` is 0 or more".into());
        }
        let numbers = |value: &Value| -> Result<Vec<f32>, String> {
            let width = self.property.width();
            let list = match value {
                // One factor scales both axes.
                Value::Number(n) if width == 1 || self.property == Property::Scale => {
                    vec![n.as_f64(); width]
                }
                Value::Array(items) if items.len() == width => {
                    items.iter().map(Value::as_f64).collect()
                }
                _ => Vec::new(),
            };
            list.into_iter()
                .map(|n| n.map(|n| n as f32))
                .collect::<Option<Vec<_>>>()
                .filter(|list| list.len() == width)
                .ok_or_else(|| format!("{:?} takes {width} number(s)", self.property))
        };
        let from = self.from.as_ref().map(numbers).transpose()?;
        Ok((from, numbers(&self.to)?))
    }
}
